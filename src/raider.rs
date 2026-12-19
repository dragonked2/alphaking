//! Reed Bridge pack tactics. A role is a property of a patrol slot, never of
//! an input packet or a save. Only its ordinary telegraph and positions leave
//! the server. The relocated sparring rival is not part of this pack.
use super::{
    AttackKind, Foe, Hero, Point, Quest, RIVER_RIGHT, Telegraph, World, city, clear_combat_path,
    move_foe_toward, notice,
};

pub const REED_ENTRY: Point = Point::new(1064., 705.);

impl World {
    /// A fresh single-player rehearsal, not a network command or chapter
    /// shortcut. No foe grants different rewards or has preview-only stats.
    pub fn start_reed_patrol_preview(&mut self, id: u64) -> bool {
        if self.warden_trial.is_none()
            || self.players.len() != 1
            || self.ticks != 0
            || self.quay_sparring
        {
            return false;
        }
        let Some(player) = self.players.get_mut(&id) else {
            return false;
        };
        let h = &mut player.hero;
        if h.quest != Quest::Unstarted || h.level != 1 || h.gear != crate::gear::Gear::Traveler {
            return false;
        }
        h.at = REED_ENTRY;
        h.face_point(self.foes[0].at);
        h.quest = Quest::Hunt(0);
        notice(
            h,
            "Reed patrol. J strike, K/H arts, G guard, F7 retry. No save.",
        );
        true
    }
    /// Isolated verification route. Starts one real patrol victory away
    /// from the two caps; nobody is gifted these levels in an ordinary save.
    pub fn start_ascension_rehearsal(&mut self, id: u64) -> bool {
        use crate::{
            companion::{FOX_MAX_LEVEL, FOX_RAIDER_XP, fox_level_xp},
            progression::{MAX_LEVEL, xp_needed},
        };
        if !self.start_reed_patrol_preview(id) {
            return false;
        }
        let Some(mut stage) = self.progress(id) else {
            return false;
        };
        stage.level = MAX_LEVEL - 1;
        stage.xp = xp_needed(stage.level).expect("valid rehearsal level") - 1;
        stage.seal_unlocked = true;
        stage.companion_active = true;
        stage.fox_xp = Some(fox_level_xp(FOX_MAX_LEVEL).saturating_sub(u16::from(FOX_RAIDER_XP)));
        if !self.restore_progress(id, stage) {
            return false;
        }
        self.fox_rehearsal = true;
        self.local_notice(
            id,
            "Ascension test starts near both caps. Earn one kill here. No save.",
        );
        true
    }
}

pub(super) const HALF_WIDTH: f32 = 14.;
const STEP_TICKS: u8 = 6;
const INTERRUPT_RANGE: f32 = 56.;
const RELEASE_TICKS: u8 = 6;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RaiderRole {
    Cutter,
    Lancer,
    Sapper,
}

impl RaiderRole {
    pub fn name(self) -> &'static str {
        match self {
            Self::Cutter => "Cutter",
            Self::Lancer => "Lancer",
            Self::Sapper => "Sapper",
        }
    }

    /// Checklist bit of the named lead at the bridge, not all foes of this role.
    pub const fn patrol_bit(self) -> u8 {
        match self {
            Self::Cutter => 1,
            Self::Lancer => 2,
            Self::Sapper => 4,
        }
    }

    pub const fn patrol_home(self) -> Point {
        match self {
            Self::Cutter => Point::new(1100., 670.),
            Self::Lancer => Point::new(1160., 755.),
            Self::Sapper => Point::new(1220., 600.),
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Cutter => "Step out or guard",
            Self::Lancer => "Sidestep the lane",
            Self::Sapper => "Leave the circle",
        }
    }

    fn reach(self) -> f32 {
        match self {
            Self::Cutter => 33.,
            Self::Lancer => 72.,
            Self::Sapper => 96.,
        }
    }

    pub(super) fn cooldown(self) -> u8 {
        match self {
            Self::Cutter => 23,
            Self::Lancer => 28,
            Self::Sapper => 32,
        }
    }

    fn warning(self, origin: Point, target: Point, distance: f32) -> Telegraph {
        let (at, radius, ticks, direction) = match self {
            Self::Cutter => (origin.toward(target, 15.), 38., 11, None),
            Self::Lancer => {
                let axis = if distance > f32::EPSILON {
                    Point::new(
                        (target.x - origin.x) / distance,
                        (target.z - origin.z) / distance,
                    )
                } else {
                    Point::new(0., 1.)
                };
                (origin, (distance + 26.).max(48.), 16, Some(axis))
            }
            Self::Sapper => (target, 35., 19, None),
        };
        Telegraph {
            kind: AttackKind::RaiderSwing,
            at,
            radius,
            ticks,
            initial: ticks,
            direction,
        }
    }
}

impl Foe {
    pub fn raider_role(&self) -> Option<RaiderRole> {
        if self.boss
            || self.wild
            || self.expedition
            || self.vault
            || self.kiln_guardian()
            || city::contains(self.home)
        {
            return None;
        }
        Some(match self.id % 3 {
            0 => RaiderRole::Cutter,
            1 => RaiderRole::Lancer,
            _ => RaiderRole::Sapper,
        })
    }

    /// Presentation can follow a confirmed release without a new packet
    /// field. Spawn grace, hit stun and broken casts all start at <=18.
    pub fn raider_recovery(&self) -> Option<f32> {
        if self.hp == 0 || self.strike <= 18 || self.telegraph.is_some() {
            return None;
        }
        let elapsed = self.raider_role()?.cooldown().checked_sub(self.strike)?;
        (elapsed < STEP_TICKS).then_some(elapsed as f32 / STEP_TICKS as f32)
    }

    pub fn sapper_interruptible(&self, at: Point) -> bool {
        self.raider_role() == Some(RaiderRole::Sapper)
            && self
                .telegraph
                .is_some_and(|m| m.kind == AttackKind::RaiderSwing && m.ticks > RELEASE_TICKS)
            && self.at.distance(at) <= INTERRUPT_RANGE
            && clear_combat_path(self.at, at)
    }
}

pub(super) fn interrupt(hero: &mut Hero, foe: &mut Foe) {
    if foe.sapper_interruptible(hero.at) {
        foe.telegraph = None;
        foe.raider_drive = None;
        foe.strike = 18;
        notice(hero, "Sapper interrupted. The circle is clear.");
    }
}

// At impact the lane is already spent; the short follow-through cannot
// deal damage twice. Never seek a *new* target mid-step. The Sapper gives
// ground only after a close throw, leaving melee heroes room to punish it.
pub(super) fn release(foe: &mut Foe, mark: Telegraph) -> u8 {
    let Some(role) = foe.raider_role() else {
        return RaiderRole::Cutter.cooldown();
    };
    foe.raider_drive = match role {
        RaiderRole::Cutter => None,
        RaiderRole::Lancer => mark.direction.map(|axis| {
            let stride = (mark.radius - 43.).clamp(0., 33.) / STEP_TICKS as f32;
            Point::new(axis.x * stride, axis.z * stride)
        }),
        RaiderRole::Sapper => {
            let d = foe.at.distance(mark.at);
            if d > 0.01 && d < 55. {
                let retreat = (55. - d).min(18.) / (d * STEP_TICKS as f32);
                Some(Point::new(
                    (foe.at.x - mark.at.x) * retreat,
                    (foe.at.z - mark.at.z) * retreat,
                ))
            } else {
                None
            }
        }
    };
    role.cooldown()
}

pub(super) fn approach(foe: &mut Foe, target: Point, distance: f32) {
    let role = foe.raider_role().unwrap_or(RaiderRole::Cutter);
    if let Some(step) = foe.raider_drive {
        let next = Point::new(foe.at.x + step.x, foe.at.z + step.z);
        if next.x > RIVER_RIGHT && !city::contains(next) && clear_combat_path(foe.at, next) {
            foe.at = next;
        } else {
            foe.raider_drive = None;
        }
        if foe.strike <= role.cooldown() - STEP_TICKS {
            foe.raider_drive = None;
        }
        return;
    }
    if distance > role.reach() || !clear_combat_path(foe.at, target) {
        move_foe_toward(&mut foe.at, target, 4.);
    } else if foe.strike == 0 {
        foe.telegraph = Some(role.warning(foe.at, target, distance));
        foe.sequence = foe.sequence.wrapping_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BLADE, GUARD, Input, School};

    const HOME: Point = Point::new(1140., 650.);

    fn face(slot: usize, distance: f32) -> (World, u64) {
        let mut w = World::shared();
        let id = w.join("Lan", School::JadeBlade).unwrap();
        w.players.get_mut(&id).unwrap().hero.at = Point::new(HOME.x + distance, HOME.z);
        w.foes.retain(|f| f.id == slot);
        let f = &mut w.foes[0];
        f.home = HOME;
        f.at = HOME;
        w.step();
        (w, id)
    }

    fn wait(w: &mut World, ticks: u8) {
        for _ in 0..ticks {
            w.step();
        }
    }

    #[test]
    fn timed_parry_earns_one_private_counter_against_the_actual_raider() {
        let (mut w, a) = face(1, 31.);
        let b = w.join("Bao", School::StoneStaff).unwrap();
        let at = w.players[&a].hero.at;
        w.players.get_mut(&b).unwrap().hero.at = at;
        // The lane reaches both travelers. Only the one who parries now
        // can counter. The Lancer's committed step loses its drive.
        let release = w.foes[0].telegraph.unwrap().ticks;
        wait(&mut w, release - 1);
        let before = w.players[&a].hero.hp;
        w.input(
            a,
            Input {
                actions: GUARD,
                ..Default::default()
            },
        );
        w.step();
        let counter = w.players[&a].hero.riposte.unwrap();
        assert_eq!(
            (counter.foe, counter.ticks),
            (1, crate::world::RIPOSTE_TICKS)
        );
        assert_eq!(w.players[&a].hero.hp, before);
        assert!(w.players[&b].hero.hp < w.players[&b].hero.max_hp);
        assert!(w.players[&b].hero.riposte.is_none());
        assert!(
            w.view(b)
                .heroes
                .iter()
                .find(|h| h.id == a)
                .unwrap()
                .riposte
                .is_none()
        );
        assert!(w.foes[0].raider_drive.is_none());
        let mut other = World::new().foes.remove(0);
        other.at = HOME;
        other.home = HOME;
        w.foes.push(other);
        w.input(
            a,
            Input {
                actions: BLADE,
                target: Some(0),
                ..Default::default()
            },
        );
        w.step();
        assert!(w.players[&a].hero.riposte_against(1).is_some());
        wait(&mut w, 7);
        let expected = w.players[&a].hero.strike_damage(2);
        let hp = w.foes[0].hp;
        w.input(
            a,
            Input {
                actions: BLADE,
                target: Some(1),
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(hp - w.foes[0].hp, expected + crate::world::RIPOSTE_BONUS);
        assert!(w.players[&a].hero.riposte.is_none());
        assert!(w.players[&a].hero.notice.contains("Riposte"));
    }

    #[test]
    fn ordinary_guard_and_expired_windows_cannot_bonus_hit() {
        let (mut w, a) = face(0, 22.);
        let release = w.foes[0].telegraph.unwrap().ticks;
        wait(&mut w, release - 5);
        w.input(
            a,
            Input {
                actions: GUARD,
                ..Default::default()
            },
        );
        wait(&mut w, 5);
        assert!(w.players[&a].hero.notice.starts_with("Guarded"));
        assert!(w.players[&a].hero.riposte.is_none());
        let (mut w, a) = face(2, 35.);
        let release = w.foes[0].telegraph.unwrap().ticks;
        wait(&mut w, release - 1);
        w.input(
            a,
            Input {
                actions: GUARD,
                ..Default::default()
            },
        );
        w.step();
        // Sapper's circle is at the target, not at the caster.
        assert!(w.players[&a].hero.riposte_against(2).is_some());
        let retreat = Point::new(835., 695.);
        w.players.get_mut(&a).unwrap().hero.at = retreat;
        wait(&mut w, crate::world::RIPOSTE_TICKS);
        assert!(w.players[&a].hero.riposte.is_none());
    }

    #[test]
    fn ascension_preview_requires_fresh_solo_and_real_combat_to_reach_both_caps() {
        use crate::{companion::FOX_MAX_LEVEL, progression::MAX_LEVEL, world::ART};
        let mut shared = World::shared();
        let player = shared.join("Aster", School::JadeBlade).unwrap();
        assert!(!shared.start_ascension_rehearsal(player));

        let mut world = World::new();
        let id = world.join("Aster", School::JadeBlade).unwrap();
        assert!(world.start_ascension_rehearsal(id));
        let view = world.view(id);
        let h = &view.heroes[0];
        assert_eq!((h.level, h.companion_level()), (99, 119));
        assert!(
            view.foes
                .iter()
                .any(|e| e.hp == e.max_hp && e.hp > 0 && e.id == 0)
        );
        assert!(world.progress(id).is_none());
        world.input(
            id,
            Input {
                actions: ART,
                ..Input::default()
            },
        );
        world.step();
        let view = world.view(id);
        let h = &view.heroes[0];
        assert_eq!((h.level, h.companion_level()), (MAX_LEVEL, FOX_MAX_LEVEL));
        assert!(view.foes.iter().any(|e| e.hp == 0 && e.id == 0));
        assert!(h.loot.count(crate::loot::LootKind::ReedSalve) > 1);
    }

    #[test]
    fn preview_uses_campaign_spawns_and_refuses_shared_worlds_or_reentry() {
        assert!(crate::world::walkable(REED_ENTRY));
        let mut w = World::shared();
        let id = w.join("Mei", School::JadeBlade).unwrap();
        let before = w.players[&id].hero.at;
        assert!(!w.start_reed_patrol_preview(id));
        assert_eq!(w.players[&id].hero.at, before);
        for school in School::ALL {
            let mut w = World::new();
            let id = w.join("Mei", school).unwrap();
            let before = serde_json::to_vec(&w.foes).unwrap();
            assert!(!w.start_reed_patrol_preview(id + 1));
            assert!(w.start_reed_patrol_preview(id));
            assert!(!w.start_reed_patrol_preview(id));
            assert_eq!(serde_json::to_vec(&w.foes).unwrap(), before);
            let h = &w.players[&id].hero;
            assert_eq!(
                (h.at, h.level, h.quest, h.school),
                (REED_ENTRY, 1, Quest::Hunt(0), school)
            );
            let mut appeared = [false; 3];
            for _ in 0..32 {
                w.step();
                for (i, seen) in appeared.iter_mut().enumerate() {
                    *seen |= w.foes[i].telegraph.is_some();
                }
            }
            assert_eq!(appeared, [true; 3]);
        }
    }

    #[test]
    fn every_starter_can_clear_the_unmodified_patrol_with_movement_and_strikes() {
        for school in School::ALL {
            let mut w = World::new();
            let id = w.join("Lin", school).unwrap();
            assert!(w.start_reed_patrol_preview(id));
            for _ in 0..160 {
                let v = w.view(id);
                let h = &v.heroes[0];
                if h.quest == Quest::Return {
                    break;
                }
                let e = v
                    .foes
                    .iter()
                    .filter(|e| e.id < 3 && e.hp > 0)
                    .min_by(|a, b| a.at.distance(h.at).total_cmp(&b.at.distance(h.at)))
                    .unwrap();
                let distance = h.at.distance(e.at);
                let (x, z) = if distance > 42. {
                    crate::navigation::axes(e.at.x - h.at.x, e.at.z - h.at.z)
                } else {
                    (0, 0)
                };
                let actions = if distance <= 52. && h.cooldowns[0] == 0 {
                    BLADE
                } else {
                    0
                };
                w.input(
                    id,
                    Input {
                        x,
                        z,
                        target: Some(e.id),
                        actions,
                        ..Input::default()
                    },
                );
                w.step();
            }
            let h = &w.players[&id].hero;
            assert_eq!(
                (h.quest, h.coins, h.xp, h.tonics),
                (Quest::Return, 18, 66, 4),
                "{school:?}"
            );
            assert!(h.at.x > RIVER_RIGHT, "unexpected respawn");
        }
    }

    #[test]
    fn roles_survive_snapshots_but_sparring_and_major_foes_have_none() {
        let mut w = World::new();
        let id = w.join("Rui", School::MistFan).unwrap();
        let roles = [RaiderRole::Cutter, RaiderRole::Lancer, RaiderRole::Sapper];
        for foe in &w.foes {
            let value = serde_json::to_value(foe).unwrap();
            assert!(value.get("raider_drive").is_none() && value.get("role").is_none());
            let copy: Foe = serde_json::from_value(value).unwrap();
            assert_eq!(
                copy.raider_role(),
                (foe.id < 8).then_some(roles[foe.id % 3])
            );
        }
        assert!(w.start_quay_sparring(id));
        wait(&mut w, 11);
        let f = &w.foes[city::SPAR_FOE_ID];
        assert_eq!(f.raider_role(), None);
        let mark = f.telegraph.unwrap();
        assert_eq!((mark.initial, mark.radius, mark.direction), (11, 38., None));
        wait(&mut w, 11);
        assert_eq!(w.foes[city::SPAR_FOE_ID].strike, 23);
        assert!(w.foes[city::SPAR_FOE_ID].raider_recovery().is_none());
    }

    #[test]
    fn shared_pack_holds_each_footprint_until_release_and_never_hits_twice() {
        for (slot, distance, ticks) in [(0, 33., 11), (1, 72., 16), (2, 96., 19)] {
            let (mut w, id) = face(slot, distance);
            let mark = w.foes[0].telegraph.unwrap();
            assert_eq!((mark.initial, mark.ticks), (ticks, ticks));
            assert!(mark.contains(w.players[&id].hero.at));
            let hp = w.players[&id].hero.hp;
            wait(&mut w, ticks - 1);
            let end = w.foes[0].telegraph.unwrap();
            assert_eq!(
                (end.at, end.direction, end.ticks),
                (mark.at, mark.direction, 1)
            );
            assert_eq!(w.players[&id].hero.hp, hp);
            w.step();
            assert_eq!(w.players[&id].hero.hp, hp - 8);
            assert_eq!(w.foes[0].raider_recovery(), Some(0.));
            wait(&mut w, STEP_TICKS);
            assert_eq!(w.players[&id].hero.hp, hp - 8);
            assert_eq!(w.foes[0].raider_recovery(), None);
            assert!(w.foes[0].raider_drive.is_none());
        }
    }

    #[test]
    fn sidestep_avoids_the_lane_and_follow_through_does_not_seek_player() {
        let (mut w, id) = face(1, 64.);
        let m = w.foes[0].telegraph.unwrap();
        let decoded: Telegraph = serde_json::from_slice(&serde_json::to_vec(&m).unwrap()).unwrap();
        let (axis, width) = decoded.wind_lane().unwrap();
        assert_eq!((axis, width), (Point::new(1., 0.), 14.));
        let at = |dx: f32, dz: f32| Point::new(HOME.x + dx, HOME.z + dz);
        assert!(decoded.contains(at(m.radius, width)));
        assert!(!m.contains(at(-1., 0.)) && !m.contains(at(30., width + 0.1)));
        assert!(!m.contains(at(m.radius + 0.1, 0.)));
        let hp = w.players[&id].hero.hp;
        w.input(
            id,
            Input {
                z: 1,
                ..Input::default()
            },
        );
        wait(&mut w, 3);
        w.input(id, Input::default());
        assert!(!m.contains(w.players[&id].hero.at));
        wait(&mut w, m.initial - 3 + STEP_TICKS);
        let e = &w.foes[0];
        assert_eq!(e.at.z, HOME.z);
        assert_eq!(e.at.x, HOME.x + 33.);
        assert_eq!(w.players[&id].hero.hp, hp);
    }

    #[test]
    fn sapper_circle_stays_on_the_original_spot_and_close_strike_breaks_it_early_only() {
        let (mut w, id) = face(2, 96.);
        let m = w.foes[0].telegraph.unwrap();
        let hp = w.players[&id].hero.hp;
        assert_eq!((m.at, m.radius), (w.players[&id].hero.at, 35.));
        assert!(!w.foes[0].sapper_interruptible(m.at));
        w.input(
            id,
            Input {
                x: -1,
                ..Input::default()
            },
        );
        wait(&mut w, 6);
        w.input(id, Input::default());
        assert_eq!(w.foes[0].telegraph.unwrap().at, m.at);
        assert!(!m.contains(w.players[&id].hero.at));
        wait(&mut w, m.initial - 6);
        assert_eq!(w.players[&id].hero.hp, hp);

        for left in [RELEASE_TICKS + 1, RELEASE_TICKS] {
            let (mut w, id) = face(2, 50.);
            wait(&mut w, m.initial - left);
            let breaks = left > RELEASE_TICKS;
            assert_eq!(
                w.foes[0].sapper_interruptible(w.players[&id].hero.at),
                breaks
            );
            w.input(
                id,
                Input {
                    actions: BLADE,
                    ..Input::default()
                },
            );
            wait(&mut w, left);
            assert_eq!(w.players[&id].hero.hp, if breaks { hp } else { hp - 8 });
            assert_eq!(w.foes[0].raider_recovery().is_none(), breaks);
        }
    }

    #[test]
    fn perfect_guard_still_works_and_killing_each_role_keeps_original_hunt_credit() {
        for slot in 0..3 {
            let (mut w, id) = face(slot, 31.);
            w.players.get_mut(&id).unwrap().hero.quest = Quest::Hunt(2);
            let hp = w.players[&id].hero.hp;
            let left = w.foes[0].telegraph.unwrap().ticks;
            wait(&mut w, left - 1);
            w.input(
                id,
                Input {
                    actions: GUARD,
                    ..Input::default()
                },
            );
            w.step();
            assert_eq!(w.players[&id].hero.hp, hp);
            assert_eq!(
                w.players[&id].hero.effect,
                Some(crate::world::Effect::Parry)
            );
            for _ in 0..3 {
                w.input(
                    id,
                    Input {
                        actions: BLADE,
                        ..Input::default()
                    },
                );
                wait(&mut w, 8);
            }
            let h = &w.players[&id].hero;
            assert_eq!((h.quest, h.coins, h.xp), (Quest::Return, 6, 22));
            assert_eq!(w.foes[0].hp, 0);
            assert_eq!(w.foes[0].raider_recovery(), None);
        }
    }
}
