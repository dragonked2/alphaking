//! Parties belong to one authenticated host process. Offers, rosters and runs
//! expire with their connection IDs. Only individual earned rewards persist.
use lantern_vale::{
    expedition::SilkRun,
    wire::{
        PARTY_CAP, PARTY_INVITE_TICKS, PARTY_RESULT_TICKS, PartyAction, PartyInvite, PartyView,
    },
    world::{School, World},
};
use std::collections::BTreeMap;

struct Player {
    name: String,
    school: School,
    notice: String,
}

struct Group {
    // Stable join order. The oldest connected member leads.
    members: Vec<u64>,
    ready: Vec<u64>,
    enrolled: Vec<u64>,
    run: Option<SilkRun>,
    result_ticks: u16,
}
impl Group {
    fn active(&self) -> bool {
        self.run.is_some()
    }

    fn end(&mut self, world: &mut World) {
        for id in self.enrolled.drain(..) {
            world.set_in_silk(id, false);
        }
        self.run = None;
        self.result_ticks = 0;
    }

    fn exit(&mut self, world: &mut World, id: u64) {
        if self.enrolled.contains(&id) {
            if let Some(run) = &mut self.run {
                run.leave(id);
            }
            world.set_in_silk(id, false);
            self.enrolled.retain(|&m| m != id);
            if self.enrolled.is_empty() {
                self.end(world);
            }
        }
    }
}

#[derive(Default)]
pub struct Parties {
    online: BTreeMap<u64, Player>,
    offers: Vec<PartyInvite>,
    groups: Vec<Group>,
}

impl Parties {
    pub fn connect(&mut self, id: u64, name: String, school: School) {
        self.online.insert(
            id,
            Player {
                name,
                school,
                notice: String::new(),
            },
        );
    }

    pub fn disconnect(&mut self, world: &mut World, id: u64) {
        self.leave(world, id);
        self.online.remove(&id);
    }

    fn group(&self, id: u64) -> Option<usize> {
        self.groups.iter().position(|g| g.members.contains(&id))
    }

    fn offer(&self, id: u64) -> Option<usize> {
        self.offers
            .iter()
            .position(|o| o.target == id || o.leader == id)
    }

    fn can_invite(&self, id: u64) -> bool {
        self.offer(id).is_none()
            && self.group(id).is_none_or(|i| {
                let group = &self.groups[i];
                group.members[0] == id && group.members.len() < PARTY_CAP && !group.active()
            })
    }

    fn available(&self, id: u64, target: u64) -> bool {
        id != target
            && self.online.contains_key(&target)
            && self.offer(target).is_none()
            && self.group(target).is_none()
    }

    pub fn view(&self, id: u64) -> Option<PartyView> {
        let me = self.online.get(&id)?;
        let group = self.group(id).map(|i| &self.groups[i]);
        let members = group.map(|g| g.members.clone()).unwrap_or_default();
        let offer = self.offer(id).map(|i| self.offers[i]);
        Some(PartyView {
            leader: members.first().copied(),
            names: members
                .iter()
                .map(|&m| (m, self.online[&m].name.clone()))
                .collect(),
            schools: members
                .iter()
                .map(|&m| (m, self.online[&m].school))
                .collect(),
            members,
            ready: group.map(|g| g.ready.clone()).unwrap_or_default(),
            running: group.is_some_and(Group::active),
            result_ticks: group.map_or(0, |g| g.result_ticks),
            available: if self.can_invite(id) {
                self.online
                    .keys()
                    .copied()
                    .filter(|&other| self.available(id, other))
                    .collect()
            } else {
                Vec::new()
            },
            incoming: offer.filter(|o| o.target == id),
            outgoing: offer.filter(|o| o.leader == id),
            notice: me.notice.clone(),
            run: group
                .filter(|g| g.enrolled.contains(&id))
                .and_then(|g| g.run.as_ref())
                .map(SilkRun::view),
        })
    }

    fn note(&mut self, id: u64, text: &str) {
        if let Some(p) = self.online.get_mut(&id) {
            p.notice = text.into();
        }
    }

    pub fn action(&mut self, world: &mut World, id: u64, action: PartyAction) {
        if !self.online.contains_key(&id) {
            return;
        }
        if let Err(reason) = self.apply(world, id, action) {
            self.note(id, reason);
        }
    }

    fn apply(
        &mut self,
        world: &mut World,
        id: u64,
        action: PartyAction,
    ) -> Result<(), &'static str> {
        match action {
            PartyAction::Invite { target } => {
                if !self.can_invite(id) || !self.available(id, target) {
                    return Err("That invitation is unavailable.");
                }
                self.offers.push(PartyInvite {
                    leader: id,
                    target,
                    ticks_left: PARTY_INVITE_TICKS,
                });
                self.note(id, "Invitation sent. It expires in 30 seconds.");
                self.note(target, "Party invitation received.");
            }
            PartyAction::Accept { leader } | PartyAction::Decline { leader } => {
                let offer = self
                    .offers
                    .iter()
                    .position(|o| o.target == id && o.leader == leader)
                    .ok_or("That invitation is no longer active.")?;
                self.offers.swap_remove(offer);
                if matches!(action, PartyAction::Decline { .. }) {
                    self.note(id, "Invitation declined.");
                    self.note(leader, "Invitation declined.");
                    return Ok(());
                }
                if !self.online.contains_key(&leader)
                    || !self.can_invite(leader)
                    || !self.available(leader, id)
                {
                    return Err("That party is no longer available.");
                }
                if let Some(index) = self.group(leader) {
                    let g = &mut self.groups[index];
                    g.ready.clear();
                    g.members.push(id);
                } else {
                    self.groups.push(Group {
                        members: vec![leader, id],
                        ready: Vec::new(),
                        enrolled: Vec::new(),
                        run: None,
                        result_ticks: 0,
                    });
                }
                self.note(id, "Joined the party. Ready up to enter Silk Gate.");
                self.note(leader, "Traveler joined your party.");
            }
            PartyAction::Leave => self.leave(world, id),
            PartyAction::Ready => {
                let index = self.group(id).ok_or("You are not in a party.")?;
                let group = &mut self.groups[index];
                if group.active() {
                    return Err("Wait for the expedition to end.");
                }
                if group.members[0] == id {
                    return Err("The leader uses Start once everyone is ready.");
                }
                let ready = if let Some(i) = group.ready.iter().position(|&m| m == id) {
                    group.ready.swap_remove(i);
                    false
                } else {
                    if !world.can_enter_silk(id) {
                        return Err("Leave combat before readying up.");
                    }
                    group.ready.push(id);
                    true
                };
                let leader = group.members[0];
                let all = group.ready.len() == group.members.len() - 1;
                self.note(
                    leader,
                    if all {
                        "Everyone is ready. Open Silk Gate."
                    } else {
                        "Waiting for companions to ready up."
                    },
                );
                self.note(
                    id,
                    if ready {
                        "Ready for Silk Gate."
                    } else {
                        "Readiness withdrawn."
                    },
                );
            }
            PartyAction::Return => {
                let index = self.group(id).ok_or("You are not in a party.")?;
                let group = &mut self.groups[index];
                if !group.enrolled.contains(&id) {
                    return Err("Not in an expedition.");
                }
                group.exit(world, id);
                self.note(id, "Back in the valley. You are still in the party.");
            }
            PartyAction::Start => {
                let index = self.group(id).ok_or("Form a party of 2 to 4 first.")?;
                let group = &self.groups[index];
                if group.members[0] != id {
                    return Err("Only your leader can open Silk Gate.");
                }
                if group.active() {
                    return Err("Silk Gate is already active.");
                }
                if self.offer(id).is_some() {
                    return Err("Resolve the pending invitation first.");
                }
                if !group.members[1..].iter().all(|m| group.ready.contains(m)) {
                    return Err("Every companion must ready up before entry.");
                }
                if !group.members.iter().all(|&m| world.can_enter_silk(m)) {
                    return Err("Every member must leave combat before entering.");
                }
                let members = group.members.clone();
                let run = SilkRun::new(&members)?;
                // The room lock covers validation and enrolment as one step.
                for (i, &member) in members.iter().enumerate() {
                    if !world.set_in_silk(member, true) {
                        for &entered in &members[..i] {
                            world.set_in_silk(entered, false);
                        }
                        return Err("A party member could not enter.");
                    }
                }
                let group = &mut self.groups[index];
                group.ready.clear();
                group.enrolled = members.clone();
                group.run = Some(run);
                group.result_ticks = 0;
                for member in members {
                    self.note(member, "Silk Gate opened. Coordinate the two seals.");
                }
            }
            PartyAction::Expedition(input) => {
                let index = self.group(id).ok_or("You are not in a party.")?;
                let run = self.groups[index]
                    .run
                    .as_mut()
                    .ok_or("No active Silk Gate.")?;
                if run.finished() {
                    return Err("This expedition has ended.");
                }
                run.input(id, input)?;
            }
        }
        Ok(())
    }

    fn cancel_offer(&mut self, id: u64) {
        if let Some(index) = self.offer(id) {
            let offer = self.offers.swap_remove(index);
            self.note(offer.leader, "Invitation closed.");
            self.note(offer.target, "Invitation closed.");
        }
    }

    fn leave(&mut self, world: &mut World, id: u64) {
        self.cancel_offer(id);
        let Some(index) = self.group(id) else { return };
        let group = &mut self.groups[index];
        group.exit(world, id);
        group.ready.clear();
        group.members.retain(|&member| member != id);
        let leader = group.members[0];
        if group.members.len() < 2 {
            self.groups.swap_remove(index).end(world);
            self.note(leader, "Party disbanded. Two travelers are required.");
        } else {
            self.note(leader, "A traveler left. You lead the remaining party.");
        }
        self.note(id, "You left the party.");
    }

    pub fn step(&mut self, world: &mut World) {
        for index in (0..self.offers.len()).rev() {
            self.offers[index].ticks_left -= 1;
            if self.offers[index].ticks_left == 0 {
                let offer = self.offers.swap_remove(index);
                self.note(offer.leader, "Invitation expired.");
                self.note(offer.target, "Invitation expired.");
            }
        }
        for group in &mut self.groups {
            if group.result_ticks > 0 {
                group.result_ticks -= 1;
                if group.result_ticks == 0 {
                    group.end(world);
                }
                continue;
            }
            let Some(run) = &mut group.run else { continue };
            run.step();
            if run.finished() {
                group.result_ticks = PARTY_RESULT_TICKS;
                for &member in &group.enrolled {
                    self.online.get_mut(&member).unwrap().notice = "Expedition ended.".into();
                }
                for id in run.take_rewards() {
                    if group.enrolled.contains(&id) {
                        let notice = if world.silk_reward(id) {
                            "First clear: Silk Gate Sigil, 60 XP and 30 silver."
                        } else {
                            "Silk Gate cleared. This character already earned the Sigil."
                        };
                        self.online.get_mut(&id).unwrap().notice = notice.into();
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use PartyAction::*;

    fn online(n: usize) -> (World, Parties, Vec<u64>) {
        let (mut world, mut party) = (World::shared(), Parties::default());
        let ids = (1..=n)
            .map(|slot| {
                let name = format!("Player {slot}");
                let id = world.join(&name, School::JadeBlade).unwrap();
                party.connect(id, name, School::JadeBlade);
                id
            })
            .collect();
        (world, party, ids)
    }

    fn pair(world: &mut World, party: &mut Parties, leader: u64, target: u64) {
        party.action(world, leader, Invite { target });
        party.action(world, target, Accept { leader });
    }

    #[test]
    fn private_offers_are_exclusive_expire_once_and_cannot_be_accepted_late() {
        let (mut world, mut party, ids) = online(4);
        let (a, b, c, d) = (ids[0], ids[1], ids[2], ids[3]);
        party.action(&mut world, a, Invite { target: b });
        party.action(&mut world, c, Invite { target: d });
        party.action(&mut world, c, Invite { target: b });
        party.action(&mut world, b, Accept { leader: c });
        assert_eq!(party.view(b).unwrap().incoming.unwrap().leader, a);
        assert_eq!(party.view(d).unwrap().incoming.unwrap().leader, c);
        assert_eq!(party.offers.len(), 2);
        for _ in 1..PARTY_INVITE_TICKS {
            party.step(&mut world);
        }
        assert_eq!(party.view(a).unwrap().outgoing.unwrap().ticks_left, 1);
        party.step(&mut world);
        assert!(party.offers.is_empty());
        party.action(&mut world, b, Accept { leader: a });
        assert!(party.groups.is_empty());
        assert!(party.view(b).unwrap().incoming.is_none());
        assert!(party.view(a).unwrap().available.contains(&b));
    }

    #[test]
    fn group_capacity_oldest_successor_and_dropped_pending_offers() {
        let (mut world, mut party, ids) = online(5);
        for &target in &ids[1..] {
            pair(&mut world, &mut party, ids[0], target);
        }
        assert_eq!(party.view(ids[0]).unwrap().members, &ids[..4]);
        assert!(party.view(ids[4]).unwrap().members.is_empty());
        party.disconnect(&mut world, ids[0]);
        assert_eq!(party.view(ids[3]).unwrap().leader, Some(ids[1]));
        party.action(&mut world, ids[1], Invite { target: ids[4] });
        assert!(party.view(ids[4]).unwrap().incoming.is_some());
        party.disconnect(&mut world, ids[1]);
        assert!(party.view(ids[4]).unwrap().incoming.is_none());
        assert_eq!(party.view(ids[3]).unwrap().leader, Some(ids[2]));
        party.action(&mut world, ids[2], Leave);
        assert!(party.groups.is_empty());
        assert_eq!(party.view(ids[3]).unwrap().leader, None);
    }

    #[test]
    fn concurrent_instances_do_not_share_members_or_lifetimes() {
        let (mut world, mut party, ids) = online(4);
        for duo in ids.chunks_exact(2) {
            pair(&mut world, &mut party, duo[0], duo[1]);
            party.action(&mut world, duo[1], Ready);
            party.action(&mut world, duo[0], Start);
        }
        assert!(ids.iter().all(|&id| !world.can_enter_silk(id)));
        party.disconnect(&mut world, ids[0]);
        assert!(world.can_enter_silk(ids[1]));
        assert!(party.view(ids[1]).unwrap().run.is_none());
        for &other in &ids[2..] {
            assert!(party.view(other).unwrap().run.is_some());
            assert_eq!(party.view(other).unwrap().members, &ids[2..]);
            assert!(!world.can_enter_silk(other));
        }
        party.action(&mut world, ids[3], Leave);
        assert!(ids.iter().all(|&id| world.can_enter_silk(id)));
    }
}

#[cfg(test)]
mod result_tests {
    use super::*;
    use lantern_vale::expedition::{SILK_SEAL_LIMIT, SilkPhase};

    #[test]
    fn timeout_keeps_players_isolated_until_expiry_then_requires_new_consent() {
        let mut world = World::shared();
        let mut parties = Parties::default();
        let mut connect = |name: &str| {
            let id = world.join(name, School::MistFan).unwrap();
            parties.connect(id, name.into(), School::MistFan);
            id
        };
        let (leader, member, other) = (connect("Jade"), connect("Mist"), connect("Other"));
        parties.action(&mut world, leader, PartyAction::Invite { target: member });
        parties.action(&mut world, member, PartyAction::Accept { leader });
        parties.action(&mut world, member, PartyAction::Ready);
        parties.action(&mut world, member, PartyAction::Ready);
        parties.action(&mut world, leader, PartyAction::Start);
        assert!(
            world.can_enter_silk(leader),
            "Withdrawal should cancel consent."
        );
        parties.action(&mut world, member, PartyAction::Ready);
        parties.action(&mut world, leader, PartyAction::Start);
        for _ in 0..SILK_SEAL_LIMIT {
            parties.step(&mut world);
        }
        let result = parties.view(leader).unwrap();
        assert_eq!(result.run.unwrap().phase, SilkPhase::Failed);
        assert_eq!(result.result_ticks, PARTY_RESULT_TICKS);
        parties.action(&mut world, leader, PartyAction::Invite { target: other });
        assert!(parties.view(other).unwrap().incoming.is_none());
        for _ in 1..PARTY_RESULT_TICKS {
            parties.step(&mut world);
        }
        assert!(!world.can_enter_silk(member));
        assert!(world.view(member).foes.is_empty());
        assert_eq!(parties.view(leader).unwrap().result_ticks, 1);
        parties.step(&mut world);
        assert!(world.can_enter_silk(leader) && world.can_enter_silk(member));
        assert!(!world.view(member).foes.is_empty());
        parties.action(&mut world, leader, PartyAction::Start);
        assert!(parties.view(leader).unwrap().run.is_none());
        assert!(!world.progress(member).unwrap().silk_sigil);
    }
}
