//! In-flight invitations belong to this host process only. The durable
//! directory uses stable slots; projection replaces all of them with public
//! names or current connection IDs. No raw roster is sent over the wire.
use super::{Host, TICK_MS, now_ms};
use lantern_vale::{
    companies::Directory,
    guild::{
        GuildAction, GuildMember, GuildOffer, GuildSummary, GuildView, StewardView, TERM_TICKS,
    },
    wire,
    world::{TICK, World},
};
use std::{collections::BTreeMap, io};

const INVITE_TICKS: u16 = (30. / TICK) as u16;
const SEND_DELAY: u16 = (2. / TICK) as u16;
const UNAVAILABLE: &str = "That invitation is unavailable.";

#[derive(Default)]
pub struct Council {
    pending: Vec<GuildOffer>,
    notices: BTreeMap<u64, &'static str>,
    cooldown: BTreeMap<u64, u16>,
}

impl Council {
    fn index(&self, id: u64) -> Option<usize> {
        self.pending.iter().position(|o| o.from == id || o.to == id)
    }

    fn close(&mut self, index: usize, text: &'static str) {
        let o = self.pending.swap_remove(index);
        self.notices.insert(o.from, text);
        self.notices.insert(o.to, text);
    }

    pub fn disconnect(&mut self, id: u64) {
        if let Some(i) = self.index(id) {
            self.close(i, "Traveler disconnected. Invitation closed.");
        }
        self.notices.remove(&id);
        self.cooldown.remove(&id);
    }

    pub fn prune(&mut self, world: &World) {
        for i in (0..self.pending.len()).rev() {
            let o = &self.pending[i];
            if o.ticks_left == 0 {
                self.close(i, "Company invitation expired.");
            } else if !world.company_available(o.from) || !world.company_available(o.to) {
                self.close(i, "Traveler unavailable. Invitation closed.");
            }
        }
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
}

impl Host {
    pub(super) fn sync_steward(&self, world: &mut World, now: u64) {
        world.set_steward(self.ledger.companies.steward(now).map(|(company, end)| {
            StewardView {
                company: company.into(),
                ticks_left: end
                    .saturating_sub(now)
                    .div_ceil(TICK_MS)
                    .min(u64::from(TERM_TICKS)) as u16,
            }
        }));
    }

    pub fn guild_view(&self, world: &World, player: u64) -> Option<GuildView> {
        let slot = self.active.get(&player)?;
        if !world.company_available(player) {
            return None;
        }
        let directory = &self.ledger.companies;
        let company = directory.company(slot).map(|c| GuildSummary {
            name: c.name.clone(),
            marks: c.lanterns,
            qualifying_members: c.contributors(),
            members: c
                .members
                .iter()
                .map(|s| GuildMember {
                    name: self.ledger.slots[s].name.clone(),
                    online: self.active.values().any(|active| active == s),
                    own: s == slot,
                    leader: s == c.leader(),
                    contributed: c.pledge.as_ref() == Some(s),
                })
                .collect(),
        });
        let offer = self.council.index(player).map(|i| &self.council.pending[i]);
        let mut available = Vec::new();
        if offer.is_none() && directory.company(slot).is_some_and(|c| c.leader() == slot) {
            for (&id, other) in &self.active {
                if self.council.index(id).is_none()
                    && world.company_available(id)
                    && directory.can_invite(slot, other).is_ok()
                {
                    available.push((id, self.ledger.slots[other].name.clone()));
                }
            }
        }
        Some(GuildView {
            company,
            available,
            incoming: offer.filter(|o| o.to == player).cloned(),
            outgoing: offer.filter(|o| o.from == player).cloned(),
            notice: self
                .council
                .notices
                .get(&player)
                .copied()
                .unwrap_or_default()
                .into(),
        })
    }

    pub fn guild(&mut self, world: &mut World, player: u64, action: GuildAction) -> io::Result<()> {
        self.council.prune(world);
        if !self.active.contains_key(&player) || !world.company_available(player) {
            return Ok(());
        }
        let mut directory = self.ledger.companies.clone();
        if let Err(reason) = self.guild_action(world, player, action, &mut directory) {
            self.council.notices.insert(player, reason);
            return Ok(());
        }
        if directory != self.ledger.companies {
            let now = now_ms()?;
            directory.expire(now);
            let mut pending = self.ledger.clone();
            pending.companies = directory;
            self.install(pending)?;
            self.sync_steward(world, now);
        }
        Ok(())
    }

    fn guild_action(
        &mut self,
        world: &World,
        player: u64,
        action: GuildAction,
        directory: &mut Directory,
    ) -> Result<(), &'static str> {
        use GuildAction::*;
        let slot = self.active.get(&player).ok_or(UNAVAILABLE)?;
        let council = &mut self.council;
        match action {
            Create { name } => {
                if council.index(player).is_some() {
                    return Err("Resolve the pending invitation first.");
                }
                directory.create(slot, &name)?;
                council
                    .notices
                    .insert(player, "Company chartered. Invite your first member.");
            }
            Invite { to } => {
                if council.cooldown.contains_key(&player) {
                    return Err("Wait two seconds between invitations.");
                }
                let recipient = self.active.get(&to).ok_or(UNAVAILABLE)?;
                if player == to
                    || !world.company_available(to)
                    || council.index(player).is_some()
                    || council.index(to).is_some()
                {
                    return Err(UNAVAILABLE);
                }
                directory
                    .can_invite(slot, recipient)
                    .map_err(|_| UNAVAILABLE)?;
                let company = directory.company(slot).ok_or(UNAVAILABLE)?.name.clone();
                let id = wire::random_nonce()
                    .map(|bytes| u64::from_le_bytes(bytes[..8].try_into().unwrap()))
                    .map_err(|_| UNAVAILABLE)?;
                if id == 0 || council.pending.iter().any(|o| o.id == id) {
                    return Err(UNAVAILABLE);
                }
                council.pending.push(GuildOffer {
                    id,
                    from: player,
                    to,
                    company,
                    ticks_left: INVITE_TICKS,
                });
                council.cooldown.insert(player, SEND_DELAY);
                council
                    .notices
                    .insert(player, "Invitation sent. Expires in 30 seconds.");
                council.notices.insert(to, "Company invitation received.");
            }
            Accept { id } | Decline { id } | Cancel { id } => {
                let index = council.index(player).ok_or(UNAVAILABLE)?;
                let o = &council.pending[index];
                if o.id != id || matches!(action, Cancel { .. }) != (player == o.from) {
                    return Err(UNAVAILABLE);
                }
                if matches!(action, Accept { .. }) {
                    let leader = self.active.get(&o.from).ok_or(UNAVAILABLE)?;
                    if directory
                        .company(leader)
                        .is_none_or(|c| c.name != o.company)
                    {
                        return Err(UNAVAILABLE);
                    }
                    directory.add(leader, slot)?;
                    council.close(index, "Company membership confirmed.");
                } else if matches!(action, Cancel { .. }) {
                    council.close(index, "Invitation canceled.");
                } else {
                    council.close(index, "Invitation declined.");
                }
            }
            Leave => {
                let notice = match directory.company(slot) {
                    Some(c) if c.members.len() == 1 => "Company dissolved.",
                    Some(c) if c.leader() == slot => "You left. The next member now leads.",
                    _ => "You left the company.",
                };
                directory.leave(slot)?;
                if let Some(i) = council.index(player) {
                    council.close(i, "Leader left. Invitation closed.");
                }
                council.notices.insert(player, notice);
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Room;
    use lantern_vale::{guild::GuildAction::*, world::School};
    use std::fs;

    fn pair(test: impl FnOnce(&mut Room, u64, u64)) {
        let nonce = wire::random_nonce().unwrap();
        let path = std::env::temp_dir().join(format!(
            "vale-council-{:016x}",
            u64::from_le_bytes(nonce[..8].try_into().unwrap())
        ));
        fs::create_dir(&path).unwrap();
        let mut host = Host::open(path.clone(), true).unwrap();
        let mut world = World::shared();
        host.restore_world(&mut world).unwrap();
        let [a, b] = [("west_slot", "Jun"), ("east_slot", "Lian")].map(|(slot, name)| {
            let invite = wire::Invite::issue(
                slot.into(),
                name.into(),
                School::JadeBlade,
                wire::DEFAULT_ADDR.into(),
            )
            .unwrap();
            host.create(&invite).unwrap();
            host.join(&mut world, slot).unwrap()
        });
        let mut room = Room {
            world,
            host: Some(host),
            failed: false,
        };
        room.guild(
            a,
            Create {
                name: "Quiet River".into(),
            },
        );
        assert!(!room.failed);
        test(&mut room, a, b);
        drop(room);
        fs::remove_dir_all(path).unwrap();
    }

    fn view(room: &Room, id: u64) -> GuildView {
        room.host
            .as_ref()
            .unwrap()
            .guild_view(&room.world, id)
            .unwrap()
    }

    #[test]
    fn consent_is_private_timed_and_cancelled_on_disconnection_or_silk_entry() {
        pair(|room, a, b| {
            room.guild(a, Invite { to: b });
            let first = view(room, b).incoming.unwrap();
            let id = first.id;
            room.guild(a, Decline { id });
            room.guild(b, Cancel { id });
            assert_eq!(view(room, a).outgoing, Some(first));
            room.guild(b, Decline { id });
            room.guild(a, Invite { to: b });
            assert!(view(room, b).incoming.is_none());
            for _ in 0..SEND_DELAY {
                room.step();
            }
            room.guild(a, Invite { to: b });
            let id = view(room, b).incoming.unwrap().id;
            room.guild(a, Cancel { id });
            room.guild(b, Accept { id });
            assert!(view(room, b).company.is_none());
            for _ in 0..SEND_DELAY {
                room.step();
            }
            room.guild(a, Invite { to: b });
            let id = view(room, b).incoming.unwrap().id;
            for _ in 1..INVITE_TICKS {
                room.step();
            }
            assert_eq!(view(room, b).incoming.unwrap().ticks_left, 1);
            room.step();
            room.guild(b, Accept { id });
            assert!(view(room, b).company.is_none());
            room.guild(a, Invite { to: b });
            let id = view(room, b).incoming.unwrap().id;
            assert!(room.world.set_in_silk(b, true));
            room.guild(b, Accept { id });
            assert!(
                room.host
                    .as_ref()
                    .unwrap()
                    .guild_view(&room.world, b)
                    .is_none()
            );
            assert!(room.world.set_in_silk(b, false));
            room.guild(b, Accept { id });
            assert!(view(room, b).company.is_none());
            for _ in 0..SEND_DELAY {
                room.step();
            }
            room.guild(a, Invite { to: b });
            room.leave(b);
            assert!(view(room, a).outgoing.is_none());
            assert!(!room.failed);
        });
    }

    #[test]
    fn invitation_is_not_saved_and_missing_member_slots_are_rejected_on_restore() {
        pair(|room, a, b| {
            room.guild(a, Invite { to: b });
            let id = view(room, b).incoming.unwrap().id;
            let path = room.host.take().unwrap().dir;
            let mut host = Host::open(path.clone(), false).unwrap();
            let mut world = World::shared();
            host.restore_world(&mut world).unwrap();
            let fresh_a = host.join(&mut world, "west_slot").unwrap();
            let fresh_b = host.join(&mut world, "east_slot").unwrap();
            assert_eq!((a, b), (fresh_a, fresh_b));
            host.guild(&mut world, b, Accept { id }).unwrap();
            assert!(host.guild_view(&world, b).unwrap().company.is_none());
            drop(host);
            let file = path.join("progress.json");
            let mut invalid: serde_json::Value =
                serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
            invalid["companies"]["entries"][0]["members"][0] = "unconfigured".into();
            fs::write(&file, serde_json::to_vec(&invalid).unwrap()).unwrap();
            assert!(Host::open(path, false).is_err());
        });
    }

    #[test]
    fn failed_membership_save_stops_room_and_preserves_unjoined_slot() {
        pair(|room, a, b| {
            room.guild(a, Invite { to: b });
            let id = view(room, b).incoming.unwrap().id;
            let host = room.host.as_mut().unwrap();
            let file = host.dir.join("progress.json");
            let prior = fs::read(&file).unwrap();
            host.dir = file.clone();
            room.guild(b, Accept { id });
            assert!(room.failed);
            assert!(
                room.host
                    .as_ref()
                    .unwrap()
                    .ledger
                    .companies
                    .company("east_slot")
                    .is_none()
            );
            assert_eq!(fs::read(file).unwrap(), prior);
        });
    }
}
