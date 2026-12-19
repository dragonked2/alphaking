//! Lantern Wolf progression and solo duel records. Commands express intent
//! only. All timing and rewards are resolved on the world's simulation clock.
use crate::world::{Hero, Point, TICK};
use serde::{Deserialize, Serialize};

pub const FOX_COOLDOWN_TICKS: u16 = (14.0 / TICK) as u16;
pub const FOX_ASSIST_TICKS: u8 = 12;
pub const FOX_POUNCE_TICKS: u8 = 20;
pub const FOX_POUNCE_IMPACT: u8 = 8;
pub const FOX_LEVEL_2_XP: u16 = 22;
pub const FOX_LEVEL_3_XP: u16 = 54;
pub const FOX_MAX_LEVEL: u8 = 120;

/// Total bond XP. The first three ranks match older profiles. Each later
/// rank costs one more than the previous, from 36 through 152 XP.
pub const fn fox_level_xp(level: u8) -> u16 {
    let bounded = if level > FOX_MAX_LEVEL {
        FOX_MAX_LEVEL
    } else {
        level
    };
    match bounded {
        0 | 1 => 0,
        2 => FOX_LEVEL_2_XP,
        _ => {
            let n = (bounded - 3) as u16;
            FOX_LEVEL_3_XP + n * (n + 71) / 2
        }
    }
}

pub const FOX_MAX_XP: u16 = fox_level_xp(FOX_MAX_LEVEL);
pub const FOX_RAIDER_XP: u8 = 12;
pub const FOX_MARK_DAMAGE: u16 = 6;
pub const FOX_MARK_TICKS: u8 = 66;
pub const FOX_WARD_TICKS: u8 = 80;
pub const FOX_WARD_CAST_TICKS: u8 = 18;
pub const FOX_WARD_RECOVERY: u16 = 240;
pub const FOX_WARD_LIMIT: u16 = 22;
pub const FOX_GUARD_TICKS: u8 = 16;
pub const FOX_GUARD_RECOVERY: u16 = 200;
pub const FOX_SENTINEL_RECOVERY: u16 = 160;
pub const FOX_STANCE_RECOVERY: u16 = 80;
pub const FOX_REACH: f32 = 90.;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum FoxMove {
    Pounce,
    Guard,
    Ward,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct FoxMark {
    pub foe: usize,
    pub ticks: u8,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
pub struct FoxGain {
    pub amount: u8,
    pub ticks: u8,
    pub leveled: bool,
}

pub(crate) fn legacy_fox_xp(wins: u16) -> u16 {
    match wins {
        0..=2 => 0,
        3..=5 => FOX_LEVEL_2_XP,
        _ => FOX_LEVEL_3_XP,
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct FoxBeat {
    pub kind: FoxMove,
    pub at: Point,
    pub foe: Option<usize>,
    pub ticks: u8,
}

impl FoxBeat {
    pub fn age(self) -> f32 {
        let span = match self.kind {
            FoxMove::Pounce => FOX_POUNCE_TICKS,
            FoxMove::Guard => FOX_GUARD_TICKS,
            FoxMove::Ward => FOX_WARD_CAST_TICKS,
        };
        (1. - f32::from(self.ticks) / f32::from(span)).clamp(0., 1.)
    }
}

pub(crate) fn no_cooldown(ticks: &u16) -> bool {
    *ticks == 0
}

pub const WARDEN_XP: u32 = 130;
pub const WARDEN_SILVER: u32 = 50;
pub const GOLD_TICKS: u32 = (8.0 / TICK) as u32;
pub const SILVER_TICKS: u32 = (18.0 / TICK) as u32;

pub const fn warden_grade(ticks: u32) -> &'static str {
    if ticks <= GOLD_TICKS {
        "Gold"
    } else if ticks <= SILVER_TICKS {
        "Silver"
    } else {
        "Bronze"
    }
}

/// An explicit trade-off, not an extra level multiplier. Older profiles
/// have no posture entry and keep the original Balanced behavior.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum FoxStance {
    #[default]
    Balanced,
    Assault,
    Guard,
}

impl FoxStance {
    pub const fn is_balanced(&self) -> bool {
        matches!(self, Self::Balanced)
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Balanced => "Balanced",
            Self::Assault => "Assault",
            Self::Guard => "Guard",
        }
    }

    pub const fn description(self) -> &'static str {
        match self {
            Self::Balanced => "Pounce and passive protection at normal recovery.",
            Self::Assault => "20% shorter pounce recovery; no passive protection.",
            Self::Guard => "Blocks more damage with faster recovery; no pounce.",
        }
    }

    const fn next(self) -> Self {
        match self {
            Self::Balanced => Self::Assault,
            Self::Assault => Self::Guard,
            Self::Guard => Self::Balanced,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum CompanionCommand {
    Toggle,
    Assist,
    Ward,
    CycleStance,
}

impl Hero {
    /// Formerly Warden victories set the fox level. Only pre-XP data
    /// derives it from those victories; named saves migrate on restore.
    pub fn fox_experience(&self) -> u16 {
        if self.seal_unlocked {
            self.fox_xp
                .unwrap_or_else(|| legacy_fox_xp(self.warden_wins))
        } else {
            0
        }
    }

    /// Current cumulative XP and cumulative threshold of the next rank.
    pub fn fox_progress(&self) -> Option<(u16, u16)> {
        let level = self.companion_level();
        (1..FOX_MAX_LEVEL)
            .contains(&level)
            .then(|| (self.fox_experience(), fox_level_xp(level + 1)))
    }

    pub fn companion_level(&self) -> u8 {
        if !self.seal_unlocked {
            return 0;
        }
        let xp = self.fox_experience();
        let (mut low, mut high) = (1, FOX_MAX_LEVEL);
        while low < high {
            let mid = low + (high - low).div_ceil(2);
            if fox_level_xp(mid) <= xp {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        low
    }

    pub fn fox_can_pounce(&self) -> bool {
        self.companion_active && self.seal_unlocked && !matches!(self.fox_stance, FoxStance::Guard)
    }

    pub fn fox_pounce_recovery(&self) -> u16 {
        let base = match self.companion_level() {
            0 | 1 => 60,
            2 => 52,
            level => 46 - u16::from(level / 12),
        };
        if self.fox_stance == FoxStance::Assault {
            (base * 4).div_ceil(5)
        } else {
            base
        }
    }

    pub fn fox_mark_damage(&self) -> u16 {
        match self.companion_level() {
            0 | 1 => 0,
            2 | 3 => FOX_MARK_DAMAGE,
            level => FOX_MARK_DAMAGE + 1 + u16::from((level - 4) / 12),
        }
    }

    /// Resonance: a landed Strike that consumes this handler's Mark
    /// refunds qi, once, even if another player is attacking the same foe.
    pub fn fox_mark_qi(&self) -> u16 {
        match self.companion_level() / 30 {
            0 => 0,
            tier => 2 + 2 * u16::from(tier),
        }
    }

    pub fn fox_ward_limit(&self) -> u16 {
        match self.companion_level() {
            0..=2 => 0,
            level => FOX_WARD_LIMIT + u16::from(level / 12),
        }
    }

    pub fn fox_ward_percent(&self) -> u16 {
        match self.companion_level() {
            0..=2 => 0,
            level => 65 + 5 * u16::from(level / 30) / 2,
        }
    }

    pub(super) fn reward_fox(&mut self, xp: u8) {
        if self.companion_active {
            self.reward_bond_contract(xp);
        }
    }

    pub(crate) fn reward_bond_contract(&mut self, xp: u8) {
        if !self.seal_unlocked || xp == 0 {
            return;
        }
        let previous = self.fox_experience();
        let level = self.companion_level();
        let next = previous.saturating_add(u16::from(xp)).min(FOX_MAX_XP);
        if next == previous {
            return;
        }
        self.fox_xp = Some(next);
        let leveled = self.companion_level() > level;
        let current = self.fox_xp_gain;
        self.fox_xp_gain = Some(FoxGain {
            amount: current
                .map_or(0, |g| g.amount)
                .saturating_add((next - previous) as u8),
            ticks: 88,
            leveled: leveled || current.is_some_and(|g| g.leveled),
        });
    }

    pub(crate) fn apply_fox_mark(&mut self, foe: usize) -> u16 {
        if self.fox_can_pounce()
            && self
                .fox_mark
                .is_some_and(|mark| mark.foe == foe && mark.ticks > 0)
        {
            self.fox_mark = None;
            self.fox_mark_damage()
        } else {
            0
        }
    }

    pub fn companion_heal(&self) -> u16 {
        match self.companion_level() {
            0 => 0,
            level @ 1..=3 => 12 + u16::from(level) * 6,
            level => 30 + u16::from(level / 5),
        }
    }

    pub fn fox_bite_damage(&self) -> u16 {
        match self.companion_level() {
            0 => 0,
            level @ 1..=3 => 6 + 3 * u16::from(level),
            level => 15 + u16::from(level / 9),
        }
    }

    pub fn fox_guard_limit(&self) -> u16 {
        let base = match self.companion_level() {
            0 => 0,
            level @ 1..=3 => 8 + 3 * u16::from(level),
            level => 17 + u16::from(level / 24),
        };
        match self.fox_stance {
            FoxStance::Assault => 0,
            FoxStance::Guard if base > 0 => base + 4,
            _ => base,
        }
    }

    /// Called only when real monster damage bypassed the traveler's guard.
    pub(crate) fn fox_protect(&mut self, incoming: u16, at: Point) -> u16 {
        if !self.companion_active || incoming < 2 {
            return 0;
        }
        let ward = self.fox_ward_ticks > 0 && self.companion_level() >= 3;
        let (blocked, recovery) = if ward {
            self.fox_ward_ticks = 0;
            let absorbed = (u32::from(incoming) * u32::from(self.fox_ward_percent()) / 100) as u16;
            (absorbed.min(self.fox_ward_limit()), FOX_GUARD_RECOVERY)
        } else if self.fox_guard_cooldown == 0 {
            let (absorbed, recovery) = match self.fox_stance {
                FoxStance::Balanced => (incoming / 2, FOX_GUARD_RECOVERY),
                FoxStance::Assault => return 0,
                FoxStance::Guard => ((u32::from(incoming) * 2 / 3) as u16, FOX_SENTINEL_RECOVERY),
            };
            (absorbed.min(self.fox_guard_limit()), recovery)
        } else {
            return 0;
        };
        if blocked == 0 {
            return 0;
        }
        // Consuming Ward also puts the passive guard into recovery.
        self.fox_guard_cooldown = self.fox_guard_cooldown.max(recovery);
        self.fox_move = Some(FoxBeat {
            kind: FoxMove::Guard,
            at,
            foe: None,
            ticks: FOX_GUARD_TICKS,
        });
        blocked
    }

    /// Stable loadout estimate, not a multiplier, a leaderboard or live HP.
    /// Value an entire three-hit chain, one primary cast and its qi economy.
    /// The pendant's 20% mitigation translates to 1.25x effective HP against
    /// telegraphs. The fox contributes one available heal, not a flat rank.
    pub fn power_rating(&self) -> u32 {
        let hp = u32::from(self.max_hp);
        let defense = if self.ward_pendant { hp * 5 / 4 } else { hp };
        let chain: u32 = (1..=3).map(|i| u32::from(self.strike_damage(i))).sum();
        let cast = u32::from(self.art_damage());
        let qi_saved = 25u32.saturating_sub(u32::from(self.art_cost()));
        let qi_recovered = 3 * u32::from(self.gear.strike_qi());
        let support = if self.companion_active {
            u32::from(self.companion_heal())
        } else {
            0
        };
        defense + chain + cast + 2 * (qi_saved + qi_recovered) + support
    }

    pub(crate) fn companion_step(&mut self, command: Option<CompanionCommand>) {
        self.companion_cooldown = self.companion_cooldown.saturating_sub(1);
        self.companion_assist_ticks = self.companion_assist_ticks.saturating_sub(1);
        self.fox_strike_cooldown = self.fox_strike_cooldown.saturating_sub(1);
        self.fox_stance_cooldown = self.fox_stance_cooldown.saturating_sub(1);
        self.fox_guard_cooldown = self.fox_guard_cooldown.saturating_sub(1);
        self.fox_ward_cooldown = self.fox_ward_cooldown.saturating_sub(1);
        self.fox_ward_ticks = self.fox_ward_ticks.saturating_sub(1);
        if let Some(mark) = &mut self.fox_mark {
            mark.ticks = mark.ticks.saturating_sub(1);
            if mark.ticks == 0 {
                self.fox_mark = None;
            }
        }
        if let Some(gain) = &mut self.fox_xp_gain {
            gain.ticks = gain.ticks.saturating_sub(1);
            if gain.ticks == 0 {
                self.fox_xp_gain = None;
            }
        }
        if let Some(beat) = &mut self.fox_move {
            beat.ticks = beat.ticks.saturating_sub(1);
            if beat.ticks == 0 {
                self.fox_move = None;
            }
        }
        let Some(command) = command else {
            return;
        };
        if !self.seal_unlocked {
            self.notice = "Earn the Warden Seal to befriend the Lantern Wolf.".into();
            return;
        }
        match command {
            CompanionCommand::Toggle => {
                self.companion_active = !self.companion_active;
                self.notice = if self.companion_active {
                    "Lantern Wolf joined you.".into()
                } else {
                    self.companion_assist_ticks = 0;
                    self.fox_move = None;
                    self.fox_mark = None;
                    self.fox_ward_ticks = 0;
                    "Lantern Wolf is resting.".into()
                };
            }
            CompanionCommand::CycleStance if !self.companion_active || self.hp == 0 => {
                self.notice = "Call your Lantern Wolf before changing its stance.".into();
            }
            CompanionCommand::CycleStance if self.fox_stance_cooldown > 0 => {
                self.notice = "Your Lantern Wolf is still adjusting its stance.".into();
            }
            CompanionCommand::CycleStance if self.fox_move.is_some() => {
                self.notice = "Wait for the Lantern Wolf to finish its move.".into();
            }
            CompanionCommand::CycleStance => {
                self.fox_stance = self.fox_stance.next();
                self.fox_stance_cooldown = FOX_STANCE_RECOVERY;
                if self.fox_stance == FoxStance::Guard {
                    self.fox_mark = None;
                }
                self.notice = format!(
                    "Lantern Wolf: {}. {}",
                    self.fox_stance.label(),
                    self.fox_stance.description()
                );
            }
            CompanionCommand::Ward if !self.companion_active || self.companion_level() < 3 => {
                self.notice = "Ember Ward requires an active Level 3 Lantern Wolf.".into();
            }
            CompanionCommand::Ward if self.fox_ward_cooldown > 0 => {
                self.notice = "Ember Ward is recovering.".into();
            }
            CompanionCommand::Ward => {
                self.fox_ward_ticks = FOX_WARD_TICKS;
                self.fox_ward_cooldown = FOX_WARD_RECOVERY;
                self.fox_move = Some(FoxBeat {
                    kind: FoxMove::Ward,
                    at: self.at,
                    foe: None,
                    ticks: FOX_WARD_CAST_TICKS,
                });
                self.notice = "Ember Ward ready. It protects your next unguarded hit.".into();
            }
            CompanionCommand::Assist if !self.companion_active => {
                self.notice = "Call your Lantern Wolf before requesting aid.".into();
            }
            CompanionCommand::Assist if self.companion_cooldown > 0 => {
                self.notice = "Lantern Wolf is recovering.".into();
            }
            CompanionCommand::Assist if self.hp == 0 || self.hp >= self.max_hp => {
                self.notice = "Lantern Wolf can only heal a wounded traveler.".into();
            }
            CompanionCommand::Assist => {
                let healed = self.companion_heal().min(self.max_hp - self.hp);
                self.hp += healed;
                self.companion_cooldown = FOX_COOLDOWN_TICKS;
                self.companion_assist_ticks = FOX_ASSIST_TICKS;
                self.notice = format!("Lantern Wolf restored {healed} HP.");
            }
        }
    }
}

/// A solo record requires the same single player for the entire engagement.
/// Tying eligibility to the encounter, not the player, prevents an assisted
/// or abandoned fight becoming a fresh solo run at a fraction of boss HP.
#[derive(Default)]
pub(crate) enum SoloTrial {
    #[default]
    Ready,
    Running {
        owner: u64,
        ticks: u32,
    },
    Unrated,
}

impl SoloTrial {
    pub(crate) fn abandon(&mut self) {
        if matches!(self, Self::Running { .. }) {
            *self = Self::Unrated;
        }
    }

    pub(crate) fn tick(&mut self, solo: Option<&mut Hero>, engaged: bool, won: bool) {
        if matches!(self, Self::Ready) && !engaged && !won {
            return;
        }
        let next = match (&*self, solo) {
            (Self::Ready, Some(hero)) => Some((hero, 1)),
            (Self::Running { owner, ticks }, Some(hero)) if *owner == hero.id => {
                Some((hero, ticks.saturating_add(1)))
            }
            _ => None,
        };
        if let Some((h, ticks)) = next {
            if won {
                h.warden_result = Some(ticks);
                h.warden_best = Some(h.warden_best.map_or(ticks, |best| best.min(ticks)));
            } else {
                h.warden_result = None;
                h.warden_time = Some(ticks);
                *self = Self::Running { owner: h.id, ticks };
            }
        } else {
            *self = Self::Unrated;
        }
        if won {
            *self = Self::Ready;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{ART, BLADE, CAMP, Input, Progress, School, View, World};

    fn fresh() -> (World, u64) {
        let mut w = World::new();
        let id = w.join("Lian", School::JadeBlade).unwrap();
        (w, id)
    }

    fn hero(w: &World, id: u64) -> Hero {
        w.view(id).heroes.into_iter().find(|h| h.id == id).unwrap()
    }

    fn command(c: CompanionCommand) -> Input {
        Input {
            companion: Some(c),
            ..Default::default()
        }
    }

    fn fight(w: &mut World, id: u64) -> Hero {
        for _ in 0..120 {
            w.input(
                id,
                Input {
                    actions: BLADE | ART,
                    ..Default::default()
                },
            );
            w.step();
            let h = hero(w, id);
            if h.warden_wins > 0 {
                return h;
            }
        }
        panic!("the Warden did not fall");
    }

    #[test]
    fn old_profiles_load_with_no_fox_or_record_and_cannot_use_unearned_aid() {
        let (mut w, id) = fresh();
        let raw = serde_json::to_string(&w.progress(id).unwrap()).unwrap();
        assert!(!raw.contains("companion") && !raw.contains("warden_best"));
        let mut save: Progress = serde_json::from_str(&raw).unwrap();
        assert!(w.restore_progress(id, save.clone()));
        for action in [CompanionCommand::Toggle, CompanionCommand::Assist] {
            w.input(id, command(action));
            w.step();
        }
        let h = hero(&w, id);
        assert!(!h.companion_active);
        assert_eq!(
            (
                h.companion_level(),
                h.companion_heal(),
                h.companion_cooldown
            ),
            (0, 0, 0)
        );
        assert_eq!(
            (h.warden_time, h.warden_result, h.warden_best),
            (None, None, None)
        );
        save.companion_active = true;
        assert!(!w.restore_progress(id, save.clone()));
        save.seal_unlocked = true;
        save.warden_best = Some(50);
        assert!(!w.restore_progress(id, save.clone()));
        save.warden_wins = 1;
        save.warden_best = Some(0);
        assert!(!w.restore_progress(id, save));
        assert!(serde_json::from_str::<Input>(r#"{"companion_active":true}"#).is_err());
    }

    #[test]
    fn fox_rank_thresholds_round_trip_and_reject_old_win_shortcuts() {
        let (w, id) = fresh();
        let mut h = hero(&w, id);
        assert_eq!(h.fox_progress(), None);
        assert_eq!(
            (h.fox_mark_damage(), h.fox_mark_qi(), h.fox_ward_percent()),
            (0, 0, 0)
        );
        h.seal_unlocked = true;
        h.warden_wins = u16::MAX;
        assert_eq!((h.companion_level(), h.fox_experience()), (3, 54));
        assert_eq!([1, 2, 3, 4, 120].map(fox_level_xp), [0, 22, 54, 90, 11052]);
        for level in 1..=FOX_MAX_LEVEL {
            let xp = fox_level_xp(level);
            if level > 1 {
                h.fox_xp = Some(xp - 1);
                assert_eq!(h.companion_level(), level - 1);
                assert_eq!(h.fox_progress(), Some((xp - 1, xp)));
            }
            h.fox_xp = Some(xp);
            assert_eq!(h.companion_level(), level);
            assert_eq!(
                h.fox_progress(),
                (level < FOX_MAX_LEVEL).then(|| (xp, fox_level_xp(level + 1)))
            );
        }
        assert_eq!(
            (
                h.fox_bite_damage(),
                h.fox_pounce_recovery(),
                h.companion_heal(),
                h.fox_guard_limit()
            ),
            (28, 36, 54, 22)
        );
        assert_eq!(
            (
                h.fox_mark_damage(),
                h.fox_mark_qi(),
                h.fox_ward_limit(),
                h.fox_ward_percent()
            ),
            (16, 10, 32, 75)
        );
        h.fox_xp = Some(0);
        h.reward_fox(FOX_RAIDER_XP);
        assert_eq!(h.fox_experience(), 0); // resting
        h.companion_active = true;
        for _ in 0..921 {
            h.reward_fox(FOX_RAIDER_XP);
        }
        assert_eq!(h.fox_experience(), FOX_MAX_XP);
        h.fox_xp_gain = None;
        h.reward_fox(36);
        assert!(h.fox_xp_gain.is_none());
        h.fox_xp = Some(FOX_MAX_XP - 2);
        h.reward_fox(36);
        assert_eq!(h.fox_xp_gain.unwrap().amount, 2);
    }

    #[test]
    fn stance_changes_need_an_active_wolf_and_do_not_refresh_existing_skills() {
        let (w, id) = fresh();
        let mut h = hero(&w, id);
        let cycle = Some(CompanionCommand::CycleStance);
        h.companion_step(cycle);
        assert_eq!(h.fox_stance, FoxStance::Balanced);
        h.seal_unlocked = true;
        h.companion_step(cycle);
        assert_eq!(h.fox_stance, FoxStance::Balanced);
        h.companion_active = true;
        h.fox_move = Some(FoxBeat {
            kind: FoxMove::Pounce,
            at: CAMP,
            foe: Some(0),
            ticks: 3,
        });
        h.companion_step(cycle);
        assert_eq!(h.fox_stance, FoxStance::Balanced);
        h.fox_move = None;
        h.fox_strike_cooldown = 44;
        h.fox_guard_cooldown = 12;
        h.companion_cooldown = 20;
        h.companion_step(cycle);
        assert_eq!(h.fox_stance, FoxStance::Assault);
        assert_eq!(h.fox_stance_cooldown, FOX_STANCE_RECOVERY);
        assert_eq!(
            (
                h.fox_strike_cooldown,
                h.fox_guard_cooldown,
                h.companion_cooldown
            ),
            (43, 11, 19)
        );
        h.companion_step(cycle);
        assert_eq!(h.fox_stance, FoxStance::Assault);
        assert_eq!(h.fox_stance_cooldown, FOX_STANCE_RECOVERY - 1);
        h.companion_step(Some(CompanionCommand::Toggle));
        h.companion_step(Some(CompanionCommand::Toggle));
        assert_eq!(h.fox_stance, FoxStance::Assault);
        assert_eq!(h.fox_stance_cooldown, FOX_STANCE_RECOVERY - 3);
        h.fox_stance_cooldown = 1;
        h.fox_mark = Some(FoxMark { foe: 7, ticks: 4 });
        h.companion_step(cycle);
        assert_eq!(h.fox_stance, FoxStance::Guard);
        assert!(h.fox_mark.is_none());
        assert_eq!(h.apply_fox_mark(7), 0);
        h.fox_stance_cooldown = 1;
        h.companion_step(cycle);
        assert_eq!(h.fox_stance, FoxStance::Balanced);
    }

    #[test]
    fn guard_and_assault_trade_passive_protection_without_affecting_explicit_aid() {
        let (w, id) = fresh();
        for (stance, cap, soaked, recovery) in [
            (FoxStance::Balanced, 17, 15, FOX_GUARD_RECOVERY),
            (FoxStance::Assault, 0, 0, 0),
            (FoxStance::Guard, 21, 20, FOX_SENTINEL_RECOVERY),
        ] {
            let mut h = hero(&w, id);
            h.seal_unlocked = true;
            h.companion_active = true;
            h.fox_xp = Some(FOX_LEVEL_3_XP);
            h.fox_stance = stance;
            assert_eq!(h.fox_guard_limit(), cap);
            assert_eq!(h.fox_protect(31, CAMP), soaked);
            assert_eq!(h.fox_guard_cooldown, recovery);
            assert_eq!(h.fox_protect(31, CAMP), 0);
            h.hp = 10;
            h.companion_step(Some(CompanionCommand::Assist));
            assert_eq!(h.hp, 40);
            h.companion_step(Some(CompanionCommand::Ward));
            assert_eq!(h.fox_protect(34, CAMP), 22);
            assert_eq!(h.fox_protect(34, CAMP), 0);
            assert_eq!(h.fox_guard_cooldown, FOX_GUARD_RECOVERY);
            assert_eq!(h.fox_experience(), FOX_LEVEL_3_XP);
        }
    }

    #[test]
    fn the_simulation_pounces_in_assault_but_not_in_guard() {
        for (stance, recovers_in) in [
            (FoxStance::Balanced, 60),
            (FoxStance::Assault, 48),
            (FoxStance::Guard, 0),
        ] {
            let (mut w, id) = fresh();
            w.start_warden_trial(id);
            let mut p = w.progress(id).unwrap();
            p.seal_unlocked = true;
            p.companion_active = true;
            p.fox_stance = stance;
            assert!(w.restore_progress(id, p));
            let boss = w.view(id).foes.into_iter().find(|f| f.boss).unwrap().id;
            w.input(
                id,
                Input {
                    actions: BLADE,
                    target: Some(boss),
                    ..Input::default()
                },
            );
            w.step();
            let h = hero(&w, id);
            let before = w
                .view(id)
                .foes
                .into_iter()
                .find(|f| f.id == boss)
                .unwrap()
                .hp;
            assert_eq!(h.fox_strike_cooldown, recovers_in);
            assert_eq!(
                h.fox_move.map(|m| m.kind) == Some(FoxMove::Pounce),
                recovers_in > 0
            );
            for _ in 0..FOX_POUNCE_TICKS - FOX_POUNCE_IMPACT {
                w.step();
            }
            let after = w
                .view(id)
                .foes
                .into_iter()
                .find(|f| f.id == boss)
                .unwrap()
                .hp;
            assert_eq!(
                before - after,
                if recovers_in > 0 {
                    h.fox_bite_damage()
                } else {
                    0
                }
            );
            assert_eq!(hero(&w, id).fox_experience(), 0);
        }
    }

    #[test]
    fn only_the_chosen_stance_is_saved_and_older_profiles_default_to_balanced() {
        let (mut w, id) = fresh();
        let default = serde_json::to_value(w.progress(id).unwrap()).unwrap();
        assert!(default.get("fox_stance").is_none());
        let raw: Progress = serde_json::from_value(default).unwrap();
        assert_eq!(raw.fox_stance, FoxStance::Balanced);
        let mut invalid = raw.clone();
        invalid.fox_stance = FoxStance::Guard;
        assert!(!w.restore_progress(id, invalid));
        let mut saved = raw;
        saved.seal_unlocked = true;
        saved.companion_active = true;
        saved.fox_stance = FoxStance::Assault;
        assert!(w.restore_progress(id, saved));
        w.input(id, command(CompanionCommand::CycleStance));
        w.input(id, Input::default());
        w.step();
        assert_eq!(hero(&w, id).fox_stance, FoxStance::Guard);
        let bytes = serde_json::to_vec(&w.progress(id).unwrap()).unwrap();
        let saved: Progress = serde_json::from_slice(&bytes).unwrap();
        let (mut other, id) = fresh();
        assert!(other.restore_progress(id, saved));
        let restored = hero(&other, id);
        assert_eq!(restored.fox_stance, FoxStance::Guard);
        assert_eq!(restored.fox_stance_cooldown, 0);
        assert!(restored.fox_move.is_none() && restored.fox_mark.is_none());
    }

    #[test]
    fn ward_training_changes_actual_iron_quake_mitigation_once_per_cast() {
        let (w, id) = fresh();
        for (level, blocked) in [(3, 22), (30, 22), (60, 23), (90, 24), (120, 25)] {
            let mut h = hero(&w, id);
            h.seal_unlocked = true;
            h.companion_active = true;
            h.fox_xp = Some(fox_level_xp(level));
            h.companion_step(Some(CompanionCommand::Ward));
            assert_eq!(h.fox_protect(34, CAMP), blocked);
            assert_eq!(h.fox_ward_ticks, 0);
            assert_eq!(h.fox_protect(34, CAMP), 0);
        }
    }

    #[test]
    fn fox_heals_scale_with_victories_not_equipped_seal_and_never_overheal() {
        let (w, id) = fresh();
        let mut h = hero(&w, id);
        h.seal_unlocked = true;
        for (wins, level, amount) in [
            (0, 1, 18),
            (1, 1, 18),
            (2, 1, 18),
            (3, 2, 24),
            (5, 2, 24),
            (6, 3, 30),
            (u16::MAX, 3, 30),
        ] {
            let mut h = h.clone();
            h.warden_wins = wins;
            assert_eq!((h.companion_level(), h.companion_heal()), (level, amount));
            h.hp = 10;
            h.companion_step(Some(CompanionCommand::Assist));
            assert_eq!(h.hp, 10);
            h.companion_step(Some(CompanionCommand::Toggle));
            for hp in [0, h.max_hp] {
                h.hp = hp;
                h.companion_step(Some(CompanionCommand::Assist));
                assert_eq!((h.hp, h.companion_cooldown), (hp, 0));
            }
            h.hp = 10;
            h.companion_step(Some(CompanionCommand::Assist));
            assert_eq!(
                (h.hp, h.companion_assist_ticks),
                (10 + amount, FOX_ASSIST_TICKS)
            );
            assert_eq!(h.companion_cooldown, FOX_COOLDOWN_TICKS);
            h.companion_step(Some(CompanionCommand::Toggle));
            h.companion_step(Some(CompanionCommand::Toggle));
            for _ in 2..FOX_COOLDOWN_TICKS - 1 {
                h.companion_step(Some(CompanionCommand::Assist));
            }
            assert_eq!((h.hp, h.companion_cooldown), (10 + amount, 1));
            h.hp = h.max_hp - 2;
            h.companion_step(Some(CompanionCommand::Assist));
            assert_eq!((h.hp, h.companion_cooldown), (h.max_hp, FOX_COOLDOWN_TICKS));
        }
    }

    #[test]
    fn queued_fox_command_survives_motion_packets_and_simultaneous_real_hit() {
        let (mut w, id) = fresh();
        w.start_warden_trial(id);
        let mut workshop = w.progress(id).unwrap();
        workshop.seal_unlocked = true;
        workshop.companion_active = true;
        assert!(w.restore_progress(id, workshop));
        // Stand still through the first telegraph to take actual damage.
        for _ in 0..19 {
            w.step();
        }
        let wounded = hero(&w, id);
        assert_eq!(wounded.max_hp - wounded.hp, 24 - wounded.fox_guard_limit());
        assert_eq!(wounded.fox_move.map(|b| b.kind), Some(FoxMove::Guard));
        w.input(id, command(CompanionCommand::Assist));
        w.input(
            id,
            Input {
                actions: BLADE,
                ..Default::default()
            },
        );
        w.step();
        let view: View = serde_json::from_slice(&serde_json::to_vec(&w.view(id)).unwrap()).unwrap();
        let h = &view.heroes[0];
        assert_eq!(
            (h.hp, h.companion_cooldown),
            ((wounded.hp + 18).min(wounded.max_hp), FOX_COOLDOWN_TICKS)
        );
        assert_eq!(h.combo, 1);
        w.step();
        assert_eq!(hero(&w, id).companion_cooldown, FOX_COOLDOWN_TICKS - 1);
    }

    #[test]
    fn first_engagement_to_real_clear_saves_best_but_not_a_running_timer() {
        let (mut w, id) = fresh();
        for _ in 0..30 {
            w.step();
        }
        assert_eq!(hero(&w, id).warden_time, None);
        w.start_warden_trial(id);
        w.step();
        assert_eq!(hero(&w, id).warden_time, Some(1));
        w.step();
        assert_eq!(hero(&w, id).warden_time, Some(2));
        let h = fight(&mut w, id);
        let elapsed = h.warden_result.unwrap();
        assert!(elapsed > 2);
        assert_eq!((h.warden_time, h.warden_best), (None, Some(elapsed)));
        assert_eq!(
            (h.warden_wins, h.companion_level(), h.coins, h.xp),
            (1, 1, WARDEN_SILVER, WARDEN_XP)
        );
        w.input(id, command(CompanionCommand::Toggle));
        w.input(id, Input::default());
        w.step();
        w.step();
        let save: Progress =
            serde_json::from_str(&serde_json::to_string(&w.progress(id).unwrap()).unwrap())
                .unwrap();
        let (mut restored, id) = fresh();
        assert!(restored.restore_progress(id, save));
        let h = hero(&restored, id);
        assert!(h.companion_active);
        assert_eq!(
            (h.warden_time, h.warden_result, h.warden_best),
            (None, None, Some(elapsed))
        );
    }

    #[test]
    fn a_mid_fight_join_invalidates_record_even_if_peer_leaves_before_credit() {
        let (mut w, id) = fresh();
        w.start_warden_trial(id);
        w.step();
        let peer = w.join("Feng", School::MistFan).unwrap();
        w.step();
        assert_eq!(hero(&w, id).warden_time, None);
        w.leave(peer);
        let h = fight(&mut w, id);
        assert_eq!((h.warden_result, h.warden_best), (None, None));
        assert!(h.seal_unlocked && h.warden_wins == 1);
    }

    #[test]
    fn knockout_cancels_time_and_reset_allows_a_fresh_attempt() {
        let (mut w, id) = fresh();
        w.start_warden_trial(id);
        for _ in 0..500 {
            w.step();
            if hero(&w, id).at.distance(CAMP) > 400. {
                break;
            }
        }
        let h = hero(&w, id);
        assert!(h.at.distance(CAMP) > 400.);
        assert_eq!(
            (h.warden_time, h.warden_result, h.warden_best),
            (None, None, None)
        );
        w.step();
        w.start_warden_trial(id);
        // The previous attack's cooldown can still be running. Starting the
        // rehearsal is not engagement; strike for the first tick of the run.
        w.input(
            id,
            Input {
                actions: BLADE,
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(hero(&w, id).warden_time, Some(1));
    }

    #[test]
    fn a_single_player_on_a_shared_server_gets_credit_but_no_solo_grade() {
        let mut w = World::shared();
        let id = w.join("Lin", School::JadeBlade).unwrap();
        w.start_warden_trial(id);
        w.step();
        assert_eq!(hero(&w, id).warden_time, None);
        let h = fight(&mut w, id);
        assert!(h.seal_unlocked);
        assert_eq!((h.warden_result, h.warden_best), (None, None));
    }

    #[test]
    fn personal_best_only_improves_and_grade_boundaries_are_exact() {
        let (w, id) = fresh();
        let mut h = hero(&w, id);
        for (ticks, best) in [(50, 50), (72, 50), (35, 35)] {
            let mut trial = SoloTrial::Running {
                owner: h.id,
                ticks: ticks - 1,
            };
            trial.tick(Some(&mut h), true, true);
            assert_eq!((h.warden_result, h.warden_best), (Some(ticks), Some(best)));
        }
        assert_eq!(warden_grade(GOLD_TICKS), "Gold");
        assert_eq!(warden_grade(GOLD_TICKS + 1), "Silver");
        assert_eq!(warden_grade(SILVER_TICKS), "Silver");
        assert_eq!(warden_grade(SILVER_TICKS + 1), "Bronze");
    }

    #[test]
    fn power_tracks_equipment_and_pet_not_missing_hp_combo_or_cooldowns() {
        let (w, id) = fresh();
        let mut h = hero(&w, id);
        let initial = h.power_rating();
        h.hp = 1;
        h.combo = 2;
        h.cooldowns = [14; 3];
        assert_eq!(h.power_rating(), initial);
        h.seal_unlocked = true;
        h.seal_equipped = true;
        assert_eq!(h.power_rating(), initial + 4 * 8);
        h.companion_active = true;
        assert_eq!(h.power_rating(), initial + 4 * 8 + 18);
        h.warden_wins = 6;
        assert_eq!(h.power_rating(), initial + 4 * 8 + 30);
        h.level += 1;
        assert!(h.power_rating() > initial + 4 * 8 + 30);
    }
}
