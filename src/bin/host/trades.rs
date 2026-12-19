//! Private, in-memory consent only. A proposal never changes or reserves a
//! stack. Only the target can hand its exact terms to the host for settlement.
//! The host checkpoints the two resulting receipts before reporting success.
use lantern_vale::{
    trade::{OFFER_TICKS, TradeAction, TradeOffer, TradeView},
    wire,
    world::World,
};
use std::collections::BTreeMap;

const SEND_DELAY: u16 = (2. / lantern_vale::world::TICK) as u16;

#[derive(Default)]
pub struct Trades {
    // At most one per connected pair. Entries never outlive a connection.
    pending: Vec<TradeOffer>,
    notices: BTreeMap<u64, &'static str>,
    cooldown: BTreeMap<u64, u16>,
}

impl Trades {
    fn index(&self, id: u64) -> Option<usize> {
        self.pending.iter().position(|o| o.from == id || o.to == id)
    }

    pub fn view(&self, world: &World, id: u64) -> TradeView {
        let offer = self.index(id).map(|i| self.pending[i]);
        let mut available = world.trade_candidates(id);
        // While reviewing a proposal the peer's display name stays available.
        // Third parties receive no counterparty IDs, amounts or trade notices.
        available.retain(|(other, _)| match offer {
            Some(o) => o.from == *other || o.to == *other,
            None => self.index(*other).is_none(),
        });
        TradeView {
            available,
            offer,
            notice: self.notices.get(&id).copied().unwrap_or_default().into(),
        }
    }

    pub fn finish(&mut self, offer: TradeOffer, message: &'static str) {
        self.notices.insert(offer.from, message);
        self.notices.insert(offer.to, message);
    }

    pub fn disconnect(&mut self, id: u64) {
        if let Some(index) = self.index(id) {
            let offer = self.pending.swap_remove(index);
            self.finish(offer, "A traveler disconnected. Nothing exchanged.");
        }
        self.notices.remove(&id);
        self.cooldown.remove(&id);
    }

    pub fn step(&mut self, world: &World) {
        self.cooldown.retain(|_, ticks| {
            *ticks = ticks.saturating_sub(1);
            *ticks > 0
        });
        for offer in &mut self.pending {
            offer.ticks_left = offer.ticks_left.saturating_sub(1);
        }
        self.prune(world);
    }

    pub fn prune(&mut self, world: &World) {
        for i in (0..self.pending.len()).rev() {
            let o = self.pending[i];
            let reason = if o.ticks_left == 0 {
                "Offer expired. Nothing exchanged."
            } else if !world.trade_eligible(o.from, o.to) {
                "Exchange interrupted. Both travelers must stay nearby and safe."
            } else {
                continue;
            };
            self.pending.swap_remove(i);
            self.finish(o, reason);
        }
    }

    /// Return a consumable authorized settlement to the host, never a public
    /// acknowledgment. Invalid roles or stale IDs cannot change a live offer.
    pub fn action(&mut self, world: &World, actor: u64, action: TradeAction) -> Option<TradeOffer> {
        self.prune(world);
        match self.apply(world, actor, action) {
            Ok(accepted) => accepted,
            Err(reason) => {
                self.notices.insert(actor, reason);
                None
            }
        }
    }

    fn apply(
        &mut self,
        world: &World,
        actor: u64,
        action: TradeAction,
    ) -> Result<Option<TradeOffer>, &'static str> {
        use TradeAction::*;
        match action {
            Offer { to, give, want } => {
                if self.cooldown.contains_key(&actor) {
                    return Err("Wait two seconds between offers.");
                }
                if !give.valid() || !want.valid() || give.item == want.item {
                    return Err("Choose two different items, 1 to 6 of each.");
                }
                if actor == to
                    || !world.trade_eligible(actor, to)
                    || self.index(actor).is_some()
                    || self.index(to).is_some()
                {
                    return Err("That exchange is unavailable.");
                }
                // Never probe the target's holdings. Their inventory is only
                // relevant when they explicitly consent to this offer.
                let me = world.progress(actor).ok_or("Traveler unavailable.")?;
                if me.works.quantity(give.item) < give.qty {
                    return Err("Not enough in your bag for that offer.");
                }
                let id = wire::random_nonce()
                    .map(|n| u64::from_le_bytes(n[..8].try_into().unwrap()))
                    .map_err(|_| "Cannot open an offer right now.")?;
                if id == 0 || self.pending.iter().any(|o| o.id == id) {
                    return Err("Please submit a new offer.");
                }
                self.pending.push(TradeOffer {
                    id,
                    from: actor,
                    to,
                    give,
                    want,
                    ticks_left: OFFER_TICKS,
                });
                self.cooldown.insert(actor, SEND_DELAY);
                self.notices
                    .insert(actor, "Offer sent. Nothing is reserved.");
                self.notices
                    .insert(to, "Review the offer before accepting.");
            }
            Accept { id } | Decline { id } | Cancel { id } => {
                let index = self
                    .index(actor)
                    .filter(|&i| {
                        let o = self.pending[i];
                        o.id == id
                            && if matches!(action, Cancel { .. }) {
                                actor == o.from
                            } else {
                                actor == o.to
                            }
                    })
                    .ok_or("No matching offer.")?;
                let offer = self.pending.swap_remove(index);
                match action {
                    Accept { .. } => return Ok(Some(offer)),
                    Decline { .. } => self.finish(offer, "Offer declined."),
                    _ => self.finish(offer, "Offer canceled."),
                }
            }
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Room, host::Host};
    use lantern_vale::{
        trade::{Item, Stack, TradeAction::*},
        wire::Invite,
        works::{Gathering, NODES, WorkAction},
        world::School,
    };
    use std::fs;

    const REED: Stack = Stack {
        item: Item::Reed,
        qty: 1,
    };
    const CLAY: Stack = Stack {
        item: Item::Clay,
        qty: 1,
    };

    fn with_pair(test: impl FnOnce(&mut Room, u64, u64)) {
        let nonce = wire::random_nonce().unwrap();
        let path = std::env::temp_dir().join(format!(
            "vale-exchange-{:016x}",
            u64::from_le_bytes(nonce[..8].try_into().unwrap())
        ));
        fs::create_dir(&path).unwrap();
        let mut host = Host::open(path.clone(), true).unwrap();
        let mut world = World::shared();
        host.restore_world(&mut world).unwrap();
        let [a, b] = [("jun", "Jun", 0), ("lian", "Lian", 2)].map(|(slot, name, node)| {
            let invite = Invite::issue(
                slot.into(),
                name.into(),
                School::MistFan,
                wire::DEFAULT_ADDR.into(),
            )
            .unwrap();
            host.create(&invite).unwrap();
            let id = host.join(&mut world, slot).unwrap();
            let mut profile = world.progress(id).unwrap();
            let mut hp = 100;
            Gathering::default()
                .apply(
                    &mut profile.works,
                    NODES[node].at,
                    &mut hp,
                    100,
                    &mut profile.coins,
                    WorkAction::Gather(node as u8),
                )
                .unwrap();
            assert!(world.restore_progress(id, profile));
            world.start_exchange_preview(id);
            id
        });
        host.checkpoint(&world).unwrap();
        let mut room = Room {
            world,
            host: Some(host),
            failed: false,
        };
        test(&mut room, a, b);
        drop(room);
        fs::remove_dir_all(path).unwrap();
    }

    fn pending(room: &Room, player: u64) -> Option<TradeOffer> {
        room.host
            .as_ref()
            .unwrap()
            .trades
            .view(&room.world, player)
            .offer
    }

    fn propose(room: &mut Room, a: u64, b: u64) -> TradeOffer {
        room.trade(
            a,
            Offer {
                to: b,
                give: REED,
                want: CLAY,
            },
        );
        pending(room, b).expect("proposal")
    }

    #[test]
    fn consent_roles_decline_cooldown_expiry_and_disconnect() {
        with_pair(|room, a, b| {
            let before = room.world.progress(a);
            for (give, want) in [
                (Stack { qty: 0, ..REED }, CLAY),
                (REED, Stack { qty: 7, ..CLAY }),
                (REED, REED),
                (Stack { qty: 2, ..REED }, CLAY),
            ] {
                room.trade(a, Offer { to: b, give, want });
                assert!(pending(room, b).is_none());
            }
            let offer = propose(room, a, b);
            let id = offer.id;
            room.trade(a, Accept { id });
            room.trade(a, Decline { id });
            room.trade(b, Cancel { id });
            room.trade(
                b,
                Offer {
                    to: a,
                    give: CLAY,
                    want: REED,
                },
            );
            assert_eq!(pending(room, a), Some(offer));
            room.trade(b, Decline { id });
            assert!(pending(room, a).is_none());
            for _ in 1..SEND_DELAY {
                room.step();
            }
            room.trade(
                a,
                Offer {
                    to: b,
                    give: REED,
                    want: CLAY,
                },
            );
            assert!(pending(room, b).is_none());
            room.step();
            let id = propose(room, a, b).id;
            for _ in 1..OFFER_TICKS {
                room.step();
            }
            assert_eq!(pending(room, b).unwrap().ticks_left, 1);
            room.step();
            assert!(pending(room, b).is_none());
            room.trade(b, Accept { id });
            let id = propose(room, a, b).id;
            room.leave(b);
            assert!(pending(room, a).is_none());
            room.trade(b, Accept { id });
            assert!(!room.failed);
            assert_eq!(room.world.progress(a), before);
        });
    }

    #[test]
    fn unmet_terms_close_the_offer_and_silk_entry_withdraws_consent() {
        with_pair(|room, a, b| {
            let before = [a, b].map(|id| room.world.progress(id));
            // Don't disclose the other bag before acceptance.
            room.trade(
                a,
                Offer {
                    to: b,
                    give: REED,
                    want: Stack { qty: 2, ..CLAY },
                },
            );
            let id = pending(room, b).unwrap().id;
            room.trade(b, Accept { id });
            assert!(pending(room, a).is_none());
            room.trade(
                b,
                Offer {
                    to: a,
                    give: CLAY,
                    want: REED,
                },
            );
            let id = pending(room, a).unwrap().id;
            assert!(room.world.set_in_silk(b, true));
            room.trade(a, Accept { id });
            assert!(pending(room, a).is_none());
            assert!(room.world.set_in_silk(b, false));
            room.trade(a, Accept { id });
            assert_eq!(before, [a, b].map(|id| room.world.progress(id)));
            assert!(!room.failed);
        });
    }

    #[test]
    fn checkpoint_requires_both_inverse_receipts_and_the_exact_offer() {
        with_pair(|room, a, b| {
            let offer = propose(room, a, b);
            let host = room.host.as_mut().unwrap();
            let file = host.dir.join("progress.json");
            let before = fs::read(&file).unwrap();
            let original_b = room.world.progress(b).unwrap();
            room.world.settle_trade(a, b, REED, CLAY, offer.id).unwrap();
            assert!(host.checkpoint(&room.world).is_err());
            let wrong = TradeOffer {
                give: CLAY,
                want: REED,
                ..offer
            };
            assert!(host.save(&room.world, Some(wrong)).is_err());
            assert!(room.world.restore_progress(b, original_b));
            assert!(host.save(&room.world, Some(offer)).is_err());
            assert_eq!(fs::read(file).unwrap(), before);
        });
    }

    #[test]
    fn write_failure_stops_room_before_success_and_preserves_both_bags() {
        with_pair(|room, a, b| {
            let id = propose(room, a, b).id;
            let host = room.host.as_mut().unwrap();
            let file = host.dir.join("progress.json");
            let before = fs::read(&file).unwrap();
            // Test-only destination: a file cannot be a directory.
            host.dir = file.clone();
            room.trade(b, Accept { id });
            assert!(room.failed);
            let host = room.host.as_ref().unwrap();
            for slot in ["jun", "lian"] {
                assert_eq!(host.ledger.slots[slot].progress.works.seq(), 1);
            }
            for player in [a, b] {
                let view = host.trades.view(&room.world, player);
                assert!(!view.notice.contains("complete"));
            }
            assert_eq!(fs::read(file).unwrap(), before);
        });
    }
}
