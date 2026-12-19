//! Windglass, a connected second expedition. Positions are shared by simulation,
//! atlas, environmental art and tests rather than duplicated in the client.
use crate::world::Point;
use serde::{Deserialize, Serialize};

pub const KEEPER: Point = Point::new(1450., 860.);
pub const SENTINEL: Point = Point::new(1510., 980.);
pub const BEACON: Point = Point::new(1510., 1050.);
pub const ENTRY: Point = Point::new(1418., 836.);
pub const DUEL_ENTRY: Point = Point::new(1494., 939.);
/// x min, z min, x max, z max, height. Both the movement/combat map and
/// the chase camera use the same solid envelope for the two stone arcades.
pub const ARCADES: [(f32, f32, f32, f32, f32); 2] = [
    (1385., 931., 1412., 1082., 85.),
    (1608., 931., 1635., 1082., 85.),
];
pub const REGION_X: (f32, f32) = (1330., 1730.);
pub const REGION_Z: (f32, f32) = (825., 1140.);

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum Expedition {
    #[default]
    Dormant,
    Hunt,
    Attune,
    Claim,
    Complete,
}
impl Expedition {
    pub fn objective(self) -> &'static str {
        match self {
            Self::Dormant => "Speak to Archivist Suyin at Windglass Observatory.",
            Self::Hunt => "Defeat the Windglass Sentinel.",
            Self::Attune => "Approach the beacon and press E to relight it.",
            Self::Claim => "Return to Archivist Suyin and claim Windglass Resonance.",
            Self::Complete => "Windglass secure. Resonance increases your qi recovery.",
        }
    }
    pub fn destination(self) -> Point {
        match self {
            Self::Dormant | Self::Claim | Self::Complete => KEEPER,
            Self::Hunt => DUEL_ENTRY,
            Self::Attune => BEACON,
        }
    }
}
pub fn is_observatory(p: Point) -> bool {
    (REGION_X.0..=REGION_X.1).contains(&p.x) && (REGION_Z.0..=REGION_Z.1).contains(&p.z)
}

// Silk Gate is an instanced party challenge, separate from the open-world
// Windglass quest above. World positions, HP, gear and quest state never
// enter the encounter. The host provides authenticated IDs and awards the
// durable, first-clear-only prize after draining eligible IDs from the run.

use crate::world::TICK;

pub const SILK_DEFENDER: &str = "Silk Gate Custodian";
pub const SILK_PARTY_MIN: usize = 2;
pub const SILK_PARTY_MAX: usize = 4;
pub const SILK_HP: u16 = 100;
pub const SEAL_HOLD_TICKS: u16 = (2. / TICK) as u16;
pub const SILK_SEAL_LIMIT: u16 = (45. / TICK) as u16;
pub const SILK_FIGHT_LIMIT: u16 = (60. / TICK) as u16;
pub const SILK_ATTACK_COOLDOWN: u8 = 9;
pub const SILK_DEFENSE_COOLDOWN: u8 = 32;
pub const SILK_DODGE_TICKS: u8 = 10;
pub const SILK_PARRY_TICKS: u8 = 6;
pub const SILK_WINDUP: u8 = 26;
pub const SILK_FOCUS_WINDUP: u8 = 19;
pub const SILK_FOCUS_DAMAGE: u16 = 55;
pub const SILK_STAGGER: u8 = 22;
pub const SILK_HIT_TICKS: u8 = 5;
pub const SILK_STRIKE: u16 = 20;
pub const SILK_WAVE_DAMAGE: u16 = 35;
const SILK_HP_PER_MEMBER: u16 = 440;
const SILK_FIRST_WAVE_DELAY: u8 = 20;
const SILK_RECOVERY: u8 = 30;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SilkAction {
    LeftSeal,
    RightSeal,
    Approach,
    Strike,
    Dodge,
    Parry,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SilkPlace {
    Entrance,
    LeftSeal,
    RightSeal,
    Gate,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum SilkPhase {
    Seals,
    Defender,
    Victory,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SilkMember {
    pub id: u64,
    pub hp: u16,
    pub place: SilkPlace,
    pub contributed: bool,
    pub eligible: bool,
    pub dodge_ticks: u8,
    pub parry_ticks: u8,
    pub attack_cooldown: u8,
    pub defense_cooldown: u8,
}

impl SilkMember {
    fn new(id: u64) -> Self {
        Self {
            id,
            hp: SILK_HP,
            place: SilkPlace::Entrance,
            contributed: false,
            eligible: false,
            dodge_ticks: 0,
            parry_ticks: 0,
            attack_cooldown: 0,
            defense_cooldown: 0,
        }
    }

    fn decay(&mut self) {
        self.dodge_ticks = self.dodge_ticks.saturating_sub(1);
        self.parry_ticks = self.parry_ticks.saturating_sub(1);
        self.attack_cooldown = self.attack_cooldown.saturating_sub(1);
        self.defense_cooldown = self.defense_cooldown.saturating_sub(1);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SilkWarning {
    pub ticks: u8,
    pub initial: u8,
    /// A wave covers the party. A slash locks onto one announced member.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<u64>,
}

impl SilkWarning {
    pub fn targets(self, id: u64) -> bool {
        self.target.is_none_or(|target| target == id)
    }

    pub fn damage(self) -> u16 {
        if self.target.is_some() {
            SILK_FOCUS_DAMAGE
        } else {
            SILK_WAVE_DAMAGE
        }
    }

    pub fn name(self) -> &'static str {
        if self.target.is_some() {
            "Focused Slash"
        } else {
            "Silk Wave"
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct SilkView {
    pub phase: SilkPhase,
    pub ticks_left: u16,
    pub hold_ticks: u16,
    pub defender_hp: u16,
    pub defender_max_hp: u16,
    pub warning: Option<SilkWarning>,
    pub stagger_ticks: u8,
    pub hit_ticks: u8,
    pub members: Vec<SilkMember>,
}

impl SilkView {
    pub fn both_lit(&self) -> bool {
        [SilkPlace::LeftSeal, SilkPlace::RightSeal]
            .iter()
            .all(|place| self.members.iter().any(|m| m.hp > 0 && m.place == *place))
    }

    fn alive(&self) -> usize {
        self.members.iter().filter(|m| m.hp > 0).count()
    }
}

/// Server-owned, single-use instance. A retry starts with a new instance;
/// snapshots are deliberately not convertible into authoritative state.
#[derive(Debug)]
pub struct SilkRun {
    state: SilkView,
    queued: [Option<SilkAction>; SILK_PARTY_MAX],
    recovery: u8,
    focus_next: bool,
    focus_cursor: usize,
    rewards_taken: bool,
}

impl SilkRun {
    pub fn new(members: &[u64]) -> Result<Self, &'static str> {
        if !(SILK_PARTY_MIN..=SILK_PARTY_MAX).contains(&members.len()) {
            return Err("Silk Gate requires 2 to 4 players.");
        }
        for (i, id) in members.iter().enumerate() {
            if *id == 0 || members[..i].contains(id) {
                return Err("Silk Gate requires distinct players.");
            }
        }
        let max_hp = members.len() as u16 * SILK_HP_PER_MEMBER;
        Ok(Self {
            state: SilkView {
                phase: SilkPhase::Seals,
                ticks_left: SILK_SEAL_LIMIT,
                hold_ticks: 0,
                defender_hp: max_hp,
                defender_max_hp: max_hp,
                warning: None,
                stagger_ticks: 0,
                hit_ticks: 0,
                members: members.iter().copied().map(SilkMember::new).collect(),
            },
            queued: [None; SILK_PARTY_MAX],
            recovery: 0,
            focus_next: false,
            focus_cursor: 0,
            rewards_taken: false,
        })
    }

    pub fn view(&self) -> SilkView {
        self.state.clone()
    }

    pub fn finished(&self) -> bool {
        matches!(self.state.phase, SilkPhase::Failed | SilkPhase::Victory)
    }

    /// Actions are intent only: no client clocks, damage values or position
    /// claims. Validate against the next simulation tick (cooldowns decay
    /// first). Repeating a packet never causes two actions in one tick.
    pub fn input(&mut self, id: u64, action: SilkAction) -> Result<(), &'static str> {
        use SilkAction::*;
        if self.finished() {
            return Err("The expedition has ended.");
        }
        let i = self
            .state
            .members
            .iter()
            .position(|m| m.id == id)
            .ok_or("You are not in this expedition.")?;
        let m = self.state.members[i];
        if m.hp == 0 {
            return Err("You are out of this fight.");
        }
        match action {
            LeftSeal | RightSeal if self.state.phase != SilkPhase::Seals => {
                return Err("The lantern seals have opened.");
            }
            LeftSeal | RightSeal => {}
            _ if self.state.phase != SilkPhase::Defender => {
                return Err("Hold both lantern seals first.");
            }
            Strike if m.place != SilkPlace::Gate => {
                return Err("Approach the gate before striking.");
            }
            Strike if m.attack_cooldown > 1 => return Err("Your strike is recovering."),
            Dodge | Parry if m.defense_cooldown > 1 => {
                return Err("Your defense is recovering.");
            }
            _ => {}
        }
        if self.queued[i].is_some_and(|pending| pending != action) {
            return Err("One action per turn. Try again.");
        }
        self.queued[i] = Some(action);
        Ok(())
    }

    pub fn leave(&mut self, id: u64) {
        let Some(i) = self.state.members.iter().position(|m| m.id == id) else {
            return;
        };
        self.state.members.remove(i);
        if i < self.focus_cursor {
            self.focus_cursor -= 1;
        }
        // A locked slash must never switch targets without a fresh warning.
        if self.state.warning.is_some_and(|w| w.target == Some(id)) {
            self.state.warning = None;
            self.recovery = SILK_RECOVERY;
        }
        // Keep pending commands attached to the correct member after removal.
        self.queued[i..].rotate_left(1);
        self.queued[SILK_PARTY_MAX - 1] = None;
        if self.finished() {
            return;
        }
        if self.state.alive() < SILK_PARTY_MIN {
            self.end(SilkPhase::Failed);
        } else if self.state.phase == SilkPhase::Seals {
            if !self.state.both_lit() {
                self.state.hold_ticks = 0;
            }
            // Lock the difficulty only once the party opens the gate.
            self.state.defender_max_hp = self.state.members.len() as u16 * SILK_HP_PER_MEMBER;
            self.state.defender_hp = self.state.defender_max_hp;
        }
    }

    /// Advance once per world tick. A valid move on the last visible tick
    /// takes precedence over timeout, and a lethal blow cancels the wave.
    pub fn step(&mut self) {
        if self.finished() {
            return;
        }
        let previous = self.state.phase;
        match previous {
            SilkPhase::Seals => self.step_seals(),
            SilkPhase::Defender => self.step_defender(),
            _ => return,
        }
        if self.state.phase == previous {
            self.state.ticks_left = self.state.ticks_left.saturating_sub(1);
            if self.state.ticks_left == 0 {
                self.end(SilkPhase::Failed);
            }
        }
    }

    fn step_seals(&mut self) {
        for (m, action) in self.state.members.iter_mut().zip(&mut self.queued) {
            match action.take() {
                Some(SilkAction::LeftSeal) => m.place = SilkPlace::LeftSeal,
                Some(SilkAction::RightSeal) => m.place = SilkPlace::RightSeal,
                _ => {}
            }
        }
        if !self.state.both_lit() {
            self.state.hold_ticks = 0;
            return;
        }
        self.state.hold_ticks += 1;
        if self.state.hold_ticks == SEAL_HOLD_TICKS {
            self.state.phase = SilkPhase::Defender;
            self.state.ticks_left = SILK_FIGHT_LIMIT;
            self.recovery = SILK_FIRST_WAVE_DELAY;
        }
    }

    fn step_defender(&mut self) {
        let s = &mut self.state;
        let empowered = s.stagger_ticks > 0;
        s.stagger_ticks = s.stagger_ticks.saturating_sub(1);
        s.hit_ticks = s.hit_ticks.saturating_sub(1);
        // Resolve the whole frame together. An overkill frame is independent
        // of who pressed first or who occupies the first party slot.
        let mut damage = 0;
        for (m, action) in s.members.iter_mut().zip(&mut self.queued) {
            m.decay();
            match action.take() {
                Some(SilkAction::Approach) => m.place = SilkPlace::Gate,
                Some(SilkAction::Strike) => {
                    m.attack_cooldown = SILK_ATTACK_COOLDOWN;
                    damage += if empowered {
                        SILK_STRIKE * 3 / 2
                    } else if s.warning.is_some_and(|w| !w.targets(m.id)) {
                        // A focused attack leaves a 25% opening for allies.
                        SILK_STRIKE * 5 / 4
                    } else {
                        SILK_STRIKE
                    };
                    m.contributed = true;
                    m.eligible = true;
                }
                Some(SilkAction::Dodge) => {
                    m.dodge_ticks = SILK_DODGE_TICKS;
                    m.defense_cooldown = SILK_DEFENSE_COOLDOWN;
                }
                Some(SilkAction::Parry) => {
                    m.parry_ticks = SILK_PARRY_TICKS;
                    m.defense_cooldown = SILK_DEFENSE_COOLDOWN;
                }
                _ => {}
            }
        }
        if damage > 0 {
            s.hit_ticks = SILK_HIT_TICKS;
            s.defender_hp = s.defender_hp.saturating_sub(damage);
            if s.defender_hp == 0 {
                self.end(SilkPhase::Victory);
                return;
            }
        }
        let Some(mut warning) = s.warning.take() else {
            self.recovery = self.recovery.saturating_sub(1);
            if self.recovery == 0 {
                let mut target = None;
                if self.focus_next {
                    // Rotate in stable party order, skipping fallen players.
                    for _ in 0..s.members.len() {
                        let i = self.focus_cursor % s.members.len();
                        self.focus_cursor = i + 1;
                        if s.members[i].hp > 0 {
                            target = Some(s.members[i].id);
                            break;
                        }
                    }
                }
                self.focus_next = !self.focus_next;
                let ticks = if target.is_some() {
                    SILK_FOCUS_WINDUP
                } else {
                    SILK_WINDUP
                };
                s.warning = Some(SilkWarning {
                    ticks,
                    initial: ticks,
                    target,
                });
            }
            return;
        };
        warning.ticks -= 1;
        if warning.ticks > 0 {
            s.warning = Some(warning);
            return;
        }
        self.recovery = SILK_RECOVERY;
        for m in s
            .members
            .iter_mut()
            .filter(|m| m.hp > 0 && warning.targets(m.id))
        {
            if m.parry_ticks > 0 {
                // Personal protection, shared opening; two parries never stack.
                s.stagger_ticks = SILK_STAGGER;
            } else if m.dodge_ticks == 0 {
                m.hp = m.hp.saturating_sub(warning.damage());
                m.eligible = m.hp > 0 && m.contributed;
            }
        }
        if s.alive() < SILK_PARTY_MIN {
            self.end(SilkPhase::Failed);
        }
    }

    fn end(&mut self, phase: SilkPhase) {
        self.state.phase = phase;
        // Freeze the remaining time. Zero distinguishes timeout from a wipe.
        self.state.warning = None;
        self.state.hold_ticks = 0;
        self.state.stagger_ticks = 0;
        self.state.hit_ticks = 0;
        self.queued.fill(None);
        self.recovery = 0;
        for m in &mut self.state.members {
            m.dodge_ticks = 0;
            m.parry_ticks = 0;
            m.defense_cooldown = 0;
            m.attack_cooldown = 0;
            m.eligible = phase == SilkPhase::Victory && m.hp > 0 && m.contributed;
            if phase == SilkPhase::Failed {
                m.place = SilkPlace::Entrance;
            }
        }
        if phase == SilkPhase::Failed {
            self.state.defender_hp = self.state.defender_max_hp;
        }
    }

    /// Host must also check its permanent player ledger: a fresh instance
    /// may contain the same winners as an older one.
    pub fn take_rewards(&mut self) -> Vec<u64> {
        if self.state.phase != SilkPhase::Victory || self.rewards_taken {
            return Vec::new();
        }
        self.rewards_taken = true;
        self.state
            .members
            .iter()
            .filter(|m| m.eligible)
            .map(|m| m.id)
            .collect()
    }
}

#[cfg(test)]
mod silk_tests {
    use super::*;
    use SilkAction::*;

    fn advance(run: &mut SilkRun, ticks: u16) {
        for _ in 0..ticks {
            run.step();
        }
    }

    fn open(ids: &[u64]) -> SilkRun {
        let mut run = SilkRun::new(ids).unwrap();
        run.input(ids[0], LeftSeal).unwrap();
        run.input(ids[1], RightSeal).unwrap();
        advance(&mut run, SEAL_HOLD_TICKS);
        assert_eq!(run.view().phase, SilkPhase::Defender);
        assert_eq!(run.view().ticks_left, SILK_FIGHT_LIMIT);
        run
    }

    fn approach_all(run: &mut SilkRun) {
        for m in run.view().members {
            run.input(m.id, Approach).unwrap();
        }
        run.step();
    }

    #[test]
    fn bound_roster_only_and_snapshots_are_not_commands() {
        for invalid in [&[][..], &[1], &[1, 1], &[0, 2], &[1, 2, 3, 4, 5]] {
            assert!(SilkRun::new(invalid).is_err());
        }
        let mut run = SilkRun::new(&[9, 3, 7, 8]).unwrap();
        assert!(run.input(99, LeftSeal).is_err());
        assert!(run.input(9, Strike).is_err());
        assert!(run.input(3, Approach).is_err());
        let view = run.view();
        let wire = serde_json::to_vec(&view).unwrap();
        assert_eq!(serde_json::from_slice::<SilkView>(&wire).unwrap(), view);
        assert!(serde_json::from_slice::<SilkAction>(&wire).is_err());
        let mut copy = run.view();
        copy.members[0].hp = 0;
        copy.phase = SilkPhase::Victory;
        assert_eq!(run.view(), view);
        assert!(run.take_rewards().is_empty());
    }

    #[test]
    fn two_distinct_occupants_must_hold_both_seals_continuously() {
        let mut run = SilkRun::new(&[5, 8]).unwrap();
        run.input(5, LeftSeal).unwrap();
        assert!(run.input(5, RightSeal).is_err());
        run.input(8, LeftSeal).unwrap();
        advance(&mut run, SEAL_HOLD_TICKS);
        assert_eq!(run.view().hold_ticks, 0);
        run.input(8, RightSeal).unwrap();
        advance(&mut run, SEAL_HOLD_TICKS - 1);
        assert_eq!(run.view().hold_ticks, SEAL_HOLD_TICKS - 1);
        run.input(5, RightSeal).unwrap();
        run.step();
        assert_eq!(run.view().hold_ticks, 0);
        run.input(8, LeftSeal).unwrap();
        advance(&mut run, SEAL_HOLD_TICKS);
        assert_eq!(run.view().phase, SilkPhase::Defender);
        assert!(run.input(5, RightSeal).is_err());
        assert!(run.input(8, Strike).is_err());
        assert!(!run.view().members.iter().any(|m| m.contributed));
    }

    #[test]
    fn departure_cancels_hold_without_reassigning_queued_moves_to_other_players() {
        let mut run = SilkRun::new(&[1, 2, 3, 4]).unwrap();
        run.input(1, LeftSeal).unwrap();
        run.input(2, RightSeal).unwrap();
        advance(&mut run, 20);
        run.leave(1);
        assert_eq!(run.view().hold_ticks, 0);
        assert_eq!(run.view().defender_hp, 3 * SILK_HP_PER_MEMBER);
        run.input(2, LeftSeal).unwrap();
        run.input(3, RightSeal).unwrap();
        run.input(4, LeftSeal).unwrap();
        run.leave(2);
        run.step();
        let s = run.view();
        assert_eq!(
            (s.members[0].id, s.members[0].place),
            (3, SilkPlace::RightSeal)
        );
        assert_eq!(
            (s.members[1].id, s.members[1].place),
            (4, SilkPlace::LeftSeal)
        );
        assert_eq!(s.hold_ticks, 1);
        advance(&mut run, SEAL_HOLD_TICKS - 1);
        assert_eq!(run.view().phase, SilkPhase::Defender);
        run.leave(3);
        assert_eq!(run.view().phase, SilkPhase::Failed);
        assert!(run.take_rewards().is_empty());
    }

    #[test]
    fn exact_windows_protect_individually_and_parry_buffs_the_whole_group() {
        let mut run = open(&[1, 2, 3, 4]);
        approach_all(&mut run);
        advance(&mut run, u16::from(SILK_FIRST_WAVE_DELAY) - 1);
        assert_eq!(run.view().warning.unwrap().ticks, SILK_WINDUP);
        advance(&mut run, u16::from(SILK_WINDUP - SILK_DODGE_TICKS - 1));
        run.input(1, Dodge).unwrap(); // one tick too early
        run.step();
        assert!(run.input(1, Parry).is_err());
        run.input(2, Dodge).unwrap();
        advance(&mut run, u16::from(SILK_DODGE_TICKS - SILK_PARRY_TICKS - 1));
        run.input(3, Parry).unwrap(); // one tick too early
        run.step();
        run.input(4, Parry).unwrap();
        advance(&mut run, u16::from(SILK_PARRY_TICKS) - 1);
        assert!(run.view().members.iter().all(|m| m.hp == SILK_HP));
        assert_eq!(run.view().warning.unwrap().ticks, 1);
        run.step();
        let v = run.view();
        assert_eq!(
            v.members.iter().map(|m| m.hp).collect::<Vec<_>>(),
            [65, 100, 65, 100]
        );
        assert_eq!(v.stagger_ticks, SILK_STAGGER);
        assert!(!v.members.iter().any(|m| m.eligible));
        run.input(1, Strike).unwrap();
        run.step();
        let after = run.view();
        assert_eq!(after.defender_hp, v.defender_hp - 30);
        assert_eq!(after.hit_ticks, SILK_HIT_TICKS);
        advance(&mut run, u16::from(SILK_STAGGER) - 1);
        assert_eq!(run.view().stagger_ticks, 0);
        run.input(1, Strike).unwrap();
        run.step();
        assert_eq!(run.view().defender_hp, after.defender_hp - SILK_STRIKE);
    }

    #[test]
    fn simultaneous_parries_do_not_multiply_the_bonus_or_bypass_cooldowns() {
        let mut run = open(&[9, 7]);
        approach_all(&mut run);
        advance(&mut run, u16::from(SILK_FIRST_WAVE_DELAY + SILK_WINDUP) - 2);
        assert_eq!(run.view().warning.unwrap().ticks, 1);
        run.input(7, Parry).unwrap();
        run.input(9, Parry).unwrap();
        run.step();
        assert_eq!(run.view().stagger_ticks, SILK_STAGGER);
        let full = run.view().defender_max_hp;
        for _ in 0..3 {
            run.input(7, Strike).unwrap();
        }
        assert!(run.input(7, Dodge).is_err());
        assert_eq!(run.view().defender_hp, full);
        run.step();
        assert_eq!(run.view().defender_hp, full - 30);
        assert!(run.input(7, Strike).is_err());
        advance(&mut run, u16::from(SILK_ATTACK_COOLDOWN) - 2);
        assert!(run.input(7, Strike).is_err());
        run.step();
        run.input(7, Strike).unwrap();
        run.step();
        assert_eq!(run.view().defender_hp, full - 60);
        assert_eq!(run.view().members[1].attack_cooldown, SILK_ATTACK_COOLDOWN);
    }

    /// Play via public inputs only. Supports testing guests who remain at
    /// the gate but never strike, and contributors who fall during the run.
    fn fight(run: &mut SilkRun, attack: &[u64], defend: &[u64]) {
        for _ in 0..SILK_FIGHT_LIMIT {
            if run.finished() {
                return;
            }
            let s = run.view();
            for m in s.members.into_iter().filter(|m| m.hp > 0) {
                if defend.contains(&m.id) && s.warning.is_some_and(|w| w.ticks == 4) {
                    run.input(m.id, if m.id.is_multiple_of(2) { Dodge } else { Parry })
                        .unwrap();
                } else if attack.contains(&m.id) && m.attack_cooldown <= 1 {
                    run.input(m.id, Strike).unwrap();
                }
            }
            assert!(run.take_rewards().is_empty());
            run.step();
        }
        assert!(run.finished());
    }

    #[test]
    fn two_three_and_four_player_clears_drain_exactly_once_after_the_winning_step() {
        for ids in [&[4, 8][..], &[3, 2, 1], &[4, 3, 2, 1]] {
            let mut run = open(ids);
            approach_all(&mut run);
            fight(&mut run, ids, ids);
            let result = run.view();
            assert_eq!(result.phase, SilkPhase::Victory);
            assert_eq!(result.defender_hp, 0);
            assert_eq!(&run.take_rewards(), ids);
            assert!(run.take_rewards().is_empty());
            assert!(run.input(ids[0], Strike).is_err());
            advance(&mut run, 50);
            assert_eq!(run.view(), result);
        }
    }

    #[test]
    fn dead_contributors_and_living_spectators_never_receive_loot() {
        let mut run = open(&[1, 2, 3, 4]);
        approach_all(&mut run);
        run.input(4, Strike).unwrap();
        run.step();
        fight(&mut run, &[1, 2], &[1, 2, 3]);
        let result = run.view();
        assert_eq!(result.phase, SilkPhase::Victory);
        let spectator = result.members[2];
        assert!(spectator.hp > 0 && !spectator.contributed && !spectator.eligible);
        let fallen = result.members[3];
        assert!(fallen.hp == 0 && fallen.contributed && !fallen.eligible);
        assert_eq!(run.take_rewards(), [1, 2]);
    }

    #[test]
    fn wipe_and_timeouts_yield_nothing_and_retry_starts_clean() {
        let roster = [1, 2];
        let mut failed = SilkRun::new(&roster).unwrap();
        advance(&mut failed, SILK_SEAL_LIMIT);
        assert_eq!(failed.view().phase, SilkPhase::Failed);
        assert!(failed.take_rewards().is_empty());
        for (attacking, guarding) in [(&roster[..], &[][..]), (&[][..], &roster[..])] {
            let mut run = open(&roster);
            approach_all(&mut run);
            fight(&mut run, attacking, guarding);
            let s = run.view();
            assert_eq!(s.phase, SilkPhase::Failed);
            assert!(s.warning.is_none() && s.hold_ticks == 0 && s.defender_hp == s.defender_max_hp);
            assert!(
                s.members
                    .iter()
                    .all(|m| !m.eligible && m.place == SilkPlace::Entrance)
            );
            assert!(run.take_rewards().is_empty());
        }
        let fresh = SilkRun::new(&roster).unwrap().view();
        assert!(
            fresh
                .members
                .iter()
                .all(|m| m.hp == SILK_HP && !m.contributed && !m.eligible)
        );
    }

    #[test]
    fn final_frame_accepts_valid_seal_hold_and_simultaneous_lethal_strikes() {
        let mut run = SilkRun::new(&[1, 2]).unwrap();
        advance(&mut run, SILK_SEAL_LIMIT - SEAL_HOLD_TICKS);
        run.input(1, LeftSeal).unwrap();
        run.input(2, RightSeal).unwrap();
        advance(&mut run, SEAL_HOLD_TICKS);
        assert_eq!(run.view().ticks_left, SILK_FIGHT_LIMIT);
        approach_all(&mut run);
        run.state.defender_hp = 1;
        run.state.ticks_left = 1;
        run.state.warning = Some(SilkWarning {
            ticks: 1,
            initial: SILK_WINDUP,
            target: None,
        });
        run.input(2, Strike).unwrap();
        run.input(1, Strike).unwrap();
        assert!(!run.finished() && run.take_rewards().is_empty());
        run.step();
        assert_eq!(run.view().phase, SilkPhase::Victory);
        assert!(run.view().members.iter().all(|m| m.hp == SILK_HP));
        assert_eq!(run.take_rewards(), [1, 2]);
    }

    fn first_focus() -> SilkRun {
        let mut run = open(&[91, 17, 38]);
        approach_all(&mut run);
        advance(
            &mut run,
            u16::from(SILK_FIRST_WAVE_DELAY + SILK_WINDUP + SILK_RECOVERY) - 1,
        );
        let w = run.view().warning.unwrap();
        assert_eq!(w.name(), "Focused Slash");
        assert_eq!(
            (w.target, w.ticks, w.initial),
            (Some(91), SILK_FOCUS_WINDUP, SILK_FOCUS_WINDUP)
        );
        run
    }

    #[test]
    fn slash_is_locked_to_one_member_and_exposes_custodian_to_their_allies() {
        let mut run = first_focus();
        let hp = run.view().defender_hp;
        for id in [91, 17, 38] {
            run.input(id, Strike).unwrap();
        }
        run.step();
        assert_eq!(run.view().defender_hp, hp - (20 + 25 + 25));
        advance(&mut run, u16::from(SILK_FOCUS_WINDUP) - 2);
        assert_eq!(run.view().warning.unwrap().ticks, 1);
        assert!(run.view().members.iter().all(|m| m.hp == 65));
        run.input(17, Parry).unwrap();
        run.step();
        let v = run.view();
        assert_eq!(
            v.members.iter().map(|m| m.hp).collect::<Vec<_>>(),
            [10, 65, 65]
        );
        assert_eq!(
            v.stagger_ticks, 0,
            "a non-target cannot parry for other players"
        );
        advance(&mut run, u16::from(SILK_RECOVERY));
        assert_eq!(run.view().warning.unwrap().name(), "Silk Wave");
        advance(&mut run, u16::from(SILK_WINDUP) - 1);
        run.input(91, Dodge).unwrap();
        run.step();
        advance(&mut run, u16::from(SILK_RECOVERY));
        assert_eq!(run.view().warning.unwrap().target, Some(17));
    }

    #[test]
    fn focused_parry_opens_team_damage_and_departures_never_retarget_a_live_slash() {
        let mut run = first_focus();
        advance(&mut run, u16::from(SILK_FOCUS_WINDUP) - 1);
        run.input(91, Parry).unwrap();
        run.step();
        let v = run.view();
        assert!(v.members.iter().all(|m| m.hp == 65));
        assert_eq!(v.stagger_ticks, SILK_STAGGER);
        run.input(17, Strike).unwrap();
        run.step();
        assert_eq!(run.view().defender_hp, v.defender_hp - 30);
        let mut abandoned = first_focus();
        advance(&mut abandoned, u16::from(SILK_FOCUS_WINDUP) - 1);
        abandoned.leave(91);
        assert!(abandoned.view().warning.is_none());
        advance(&mut abandoned, u16::from(SILK_RECOVERY));
        let v = abandoned.view();
        assert!(v.members.iter().all(|m| m.hp == 65));
        assert_eq!(v.warning.unwrap().target, None);
        assert_eq!(v.warning.unwrap().ticks, SILK_WINDUP);
    }
}
