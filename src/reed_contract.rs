//! Three optional, standalone local runs on the Reed road. The encounter
//! director selects patrol slots, never a second combat or reward model.
//! No field in this module is part of the multiplayer view or a save.
use super::{Foe, Point, REED_ENTRY, SparringOutcome, World, notice};

const INTERMISSION: u8 = 36;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReedContract {
    Sweep,
    Crossfire,
    Reinforcements,
}

impl ReedContract {
    pub const ALL: [Self; 3] = [Self::Sweep, Self::Crossfire, Self::Reinforcements];

    pub fn name(self) -> &'static str {
        match self {
            Self::Sweep => "Sweep",
            Self::Crossfire => "Crossfire",
            Self::Reinforcements => "Reinforcements",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Sweep => "Clear the road. Break a Sapper's wind-up with J up close.",
            Self::Crossfire => "Two Lancers flank the road. Sidestep their lanes.",
            Self::Reinforcements => "Two waves. Save an art for the second group.",
        }
    }

    pub fn goal(self) -> u8 {
        match self {
            Self::Sweep => 3,
            Self::Crossfire => 4,
            Self::Reinforcements => 5,
        }
    }

    /// Identities stay fixed across the run. Each number is one of the
    /// eight real Reed patrol slots, whose role is derived from its ID.
    fn formation(self, wave: u8) -> &'static [(usize, Point)] {
        match (self, wave) {
            (Self::Sweep, 1) => &[
                (0, Point { x: 1100., z: 670. }),
                (1, Point { x: 1160., z: 755. }),
                (2, Point { x: 1220., z: 600. }),
            ],
            (Self::Crossfire, 1) => &[
                (1, Point { x: 1110., z: 648. }),
                (4, Point { x: 1128., z: 768. }),
                (3, Point { x: 1194., z: 704. }),
                (2, Point { x: 1212., z: 622. }),
            ],
            (Self::Reinforcements, 1) => &[
                (0, Point { x: 1121., z: 687. }),
                (1, Point { x: 1176., z: 766. }),
            ],
            (Self::Reinforcements, 2) => &[
                (3, Point { x: 1154., z: 647. }),
                (4, Point { x: 1200., z: 725. }),
                (5, Point { x: 1155., z: 789. }),
            ],
            _ => &[],
        }
    }

    fn deploy(self, wave: u8, foes: &mut [Foe]) {
        for &(slot, home) in self.formation(wave) {
            let foe = &mut foes[slot];
            debug_assert!(foe.raider_role().is_some());
            foe.at = home;
            foe.home = home;
            foe.hp = foe.max_hp;
            foe.respawn = 0;
            foe.strike = 0;
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ReedStatus {
    pub contract: ReedContract,
    pub outcome: SparringOutcome,
    pub kills: u8,
    /// Time from the first simulation step, including the wave break.
    pub elapsed: u64,
    pub wave: u8,
    pub next_wave_in: u8,
    pub hits_taken: u16,
    pub parries: u16,
}

impl ReedStatus {
    /// An ephemeral result, not an inventory item, currency or unlock.
    pub fn medal(self) -> &'static str {
        match self.outcome {
            SparringOutcome::Won if self.hits_taken == 0 => "Untouched",
            SparringOutcome::Won if self.parries >= 2 => "Countermaster",
            SparringOutcome::Won => "Road clear",
            _ => "",
        }
    }

    pub(super) fn advance(&mut self, foes: &mut [Foe]) {
        self.elapsed = self.elapsed.saturating_add(1);
        if self.next_wave_in != 0 {
            self.next_wave_in -= 1;
            if self.next_wave_in == 0 {
                self.wave = 2;
                self.contract.deploy(self.wave, foes);
            }
        }
    }

    pub(super) fn settle(&mut self, foes: &mut [Foe]) {
        if self.kills == self.contract.goal() {
            self.outcome = SparringOutcome::Won;
        } else if self.outcome == SparringOutcome::Fighting
            && self.contract == ReedContract::Reinforcements
            && self.wave == 1
            && self.kills == 2
            && self.next_wave_in == 0
        {
            self.next_wave_in = INTERMISSION;
        }
        for foe in foes {
            // Never count a respawn as a second kill or replay a stale tell
            // over the result card when an enemy survives the player.
            if foe.hp == 0 {
                foe.respawn = u16::MAX;
            }
            if self.outcome != SparringOutcome::Fighting {
                foe.telegraph = None;
                foe.raider_drive = None;
            }
        }
    }
}

impl World {
    /// Start only on a fresh, one-player local world, exactly like patrol
    /// preview. Retrying or switching contracts constructs a fresh World.
    pub fn start_reed_contract(&mut self, id: u64, contract: ReedContract) -> bool {
        if self.reed_contract.is_some() || !self.start_reed_patrol_preview(id) {
            return false;
        }
        self.expedition_allowed = false;
        self.vault_allowed = false;
        for foe in &mut self.foes {
            foe.hp = 0;
            foe.respawn = u16::MAX;
            foe.telegraph = None;
        }
        contract.deploy(1, &mut self.foes);
        let hero = &mut self
            .players
            .get_mut(&id)
            .expect("checked local player")
            .hero;
        hero.at = REED_ENTRY;
        hero.face_point(contract.formation(1)[0].1);
        notice(hero, contract.hint());
        self.reed_contract = Some(ReedStatus {
            contract,
            outcome: SparringOutcome::Fighting,
            kills: 0,
            elapsed: 0,
            wave: 1,
            next_wave_in: 0,
            hits_taken: 0,
            parries: 0,
        });
        true
    }

    pub fn reed_contract_status(&self) -> Option<ReedStatus> {
        self.reed_contract
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{ART, BLADE, GUARD, Input, Quest, School, walkable};

    fn begin(contract: ReedContract, school: School) -> (World, u64) {
        let mut world = World::new();
        let id = world.join("Qin", school).unwrap();
        assert!(world.start_reed_contract(id, contract));
        (world, id)
    }

    #[test]
    fn contracts_are_solo_unsaved_and_separate_from_patrol_and_story() {
        let mut w = World::shared();
        let id = w.join("Lin", School::JadeBlade).unwrap();
        let progress = w.progress(id).unwrap();
        let before = serde_json::to_vec(&w.view(id)).unwrap();
        assert!(!w.start_reed_contract(id, ReedContract::Sweep));
        assert_eq!(serde_json::to_vec(&w.view(id)).unwrap(), before);
        let mut patrol = World::new();
        let id = patrol.join("Lin", School::JadeBlade).unwrap();
        assert!(patrol.start_reed_patrol_preview(id));
        assert!(!patrol.start_reed_contract(id, ReedContract::Sweep));
        assert!(patrol.reed_contract_status().is_none());
        assert_eq!(patrol.progress(id).unwrap().quest, Quest::Hunt(0));
        for c in ReedContract::ALL {
            let (mut world, id) = begin(c, School::JadeBlade);
            assert!(world.join("Second", School::MistFan).is_none());
            assert!(!world.start_quay_sparring(id));
            assert!(!world.start_reed_contract(id, c));
            assert!(!world.restore_progress(id, progress.clone()));
            assert!(world.progress(id).is_none());
            let v = world.view(id);
            let json = serde_json::to_value(&v).unwrap();
            assert!(json.get("reed_contract").is_none());
            assert_eq!(v.heroes[0].at, REED_ENTRY);
            let mut slots = Vec::new();
            for wave in 1..=2 {
                for &(slot, p) in c.formation(wave) {
                    assert!(walkable(p) && !crate::city::contains(p));
                    assert!(crate::navigation::clear_path(REED_ENTRY, p));
                    assert!(p.distance(REED_ENTRY) < 200.);
                    assert!(!slots.contains(&slot));
                    slots.push(slot);
                    let f = &v.foes[slot];
                    assert!(f.raider_role().is_some());
                    assert_eq!(f.hp, if wave == 1 { 64 } else { 0 });
                }
            }
            assert_eq!(slots.len(), c.goal() as usize);
        }
    }

    #[test]
    fn nine_starter_runs_win_by_normal_inputs_without_respawns_or_story_rewards() {
        for school in School::ALL {
            for c in ReedContract::ALL {
                let (mut w, id) = begin(c, school);
                let mut breaks = 0;
                let mut last = 0;
                for tick in 0..320 {
                    let status = w.reed_contract_status().unwrap();
                    assert_eq!(status.elapsed, tick);
                    assert!(last <= status.kills && status.kills <= c.goal());
                    last = status.kills;
                    if status.outcome != SparringOutcome::Fighting {
                        break;
                    }
                    let view = w.view(id);
                    let h = &view.heroes[0];
                    let mut input = Input::default();
                    if status.next_wave_in != 0 {
                        assert_eq!(c, ReedContract::Reinforcements);
                        assert_eq!((status.wave, status.kills), (1, 2));
                        assert_eq!(status.next_wave_in + breaks, INTERMISSION);
                        assert!(view.foes.iter().all(|f| f.hp == 0));
                        breaks += 1;
                    } else {
                        let f = view
                            .foes
                            .iter()
                            .filter(|e| e.hp > 0)
                            .min_by(|a, b| h.at.distance(a.at).total_cmp(&h.at.distance(b.at)))
                            .unwrap();
                        let d = h.at.distance(f.at);
                        if d > 42. {
                            (input.x, input.z) =
                                crate::navigation::axes(f.at.x - h.at.x, f.at.z - h.at.z);
                        }
                        if d <= 52. && h.cooldowns[0] == 0 {
                            input.actions = BLADE;
                            input.target = Some(f.id);
                        }
                    }
                    w.input(id, input);
                    w.step();
                }
                let final_status = w.reed_contract_status().unwrap();
                assert_eq!(
                    final_status.outcome,
                    SparringOutcome::Won,
                    "{school:?} {c:?}: {final_status:?}"
                );
                assert_eq!(final_status.kills, c.goal());
                assert!(!final_status.medal().is_empty());
                assert_eq!(
                    breaks,
                    if c == ReedContract::Reinforcements {
                        INTERMISSION
                    } else {
                        0
                    }
                );
                let h = &w.players[&id].hero;
                assert_eq!((h.xp, h.coins, h.tonics, h.level), (0, 0, 3, 1));
                let at = h.at;
                for _ in 0..260 {
                    w.input(
                        id,
                        Input {
                            x: 1,
                            actions: ART | BLADE,
                            ..Input::default()
                        },
                    );
                    w.step();
                }
                assert_eq!(w.reed_contract_status(), Some(final_status));
                assert_eq!(w.players[&id].hero.at, at);
                assert!(w.foes.iter().all(|e| e.hp == 0 && e.hit == 0));
            }
        }
    }

    #[test]
    fn a_lost_run_stays_lost_and_never_teleports_to_the_campaign_shrine() {
        let (mut w, id) = begin(ReedContract::Crossfire, School::MistFan);
        for _ in 0..400 {
            w.step();
        }
        let result = w.reed_contract_status().unwrap();
        assert_eq!(result.outcome, SparringOutcome::Lost);
        assert_eq!(
            (result.hits_taken, result.parries, result.medal()),
            (12, 0, "")
        );
        let h = &w.players[&id].hero;
        assert_eq!((h.at, h.hp), (REED_ENTRY, 0));
        assert!(w.foes.iter().all(|f| f.telegraph.is_none()));
        for _ in 0..60 {
            w.step();
        }
        assert_eq!(w.reed_contract_status(), Some(result));
    }

    #[test]
    fn perfect_guard_is_a_singular_counter_not_damage_or_an_early_medal() {
        let (mut w, id) = begin(ReedContract::Sweep, School::StoneStaff);
        for _ in 0..28 {
            if w.foes[0].telegraph.is_some_and(|t| t.ticks == 1) {
                w.input(
                    id,
                    Input {
                        actions: GUARD,
                        ..Input::default()
                    },
                );
                w.step();
                break;
            }
            w.step();
        }
        let mut score = w.reed_contract_status().unwrap();
        assert_eq!((score.parries, score.hits_taken, score.medal()), (1, 0, ""));
        score.outcome = SparringOutcome::Won;
        assert_eq!(score.medal(), "Untouched");
        score.hits_taken = 1;
        assert_eq!(score.medal(), "Road clear");
        score.parries = 2;
        assert_eq!(score.medal(), "Countermaster");
    }
}
