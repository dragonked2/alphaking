//! The Storm Antler follows a real patrol rather than teleporting between
//! spawns. Proximity alone is never combat consent. Only joined hunters can
//! trade hits, and only the authoritative contributor set can earn loot.
use super::{
    AttackKind, BTreeMap, BTreeSet, Foe, Hero, Player, Point, TICK, Telegraph, World,
    clear_combat_path, notice,
};

pub const NAME: &str = "Storm Antler";
pub const ENTRY: Point = Point::new(1080., 210.);
pub const ROUTE: [Point; 6] = [
    Point::new(1080., 171.),
    Point::new(1150., 180.),
    Point::new(1190., 120.),
    Point::new(1180., 82.),
    Point::new(1080., 80.),
    Point::new(1012., 117.),
];
pub const JOIN_RADIUS: f32 = 110.;
pub const LEASH: f32 = 240.;
pub const PEARL_HP: u16 = 8;
pub const RESPAWN_TICKS: u16 = (60. / TICK) as u16;
pub const MAX_HP: u16 = 540;
pub const RING_INNER: f32 = 37.;
pub const RING_OUTER: f32 = 113.;
pub const CHARGE_LENGTH: f32 = 146.;
pub const CHARGE_HALF_WIDTH: f32 = 22.;
pub const RING_TICKS: u8 = 30;
pub const CHARGE_TICKS: u8 = 24;
pub const STORM_OPENING_TICKS: u8 = 30;
pub const STORM_OPENING_BONUS: u16 = 35;
const WOUNDED_CHARGE_TICKS: u8 = 20;
const WOUNDED_RING_TICKS: u8 = 25;
const RECOVERY: u8 = 23;
const STAGGER: u8 = 34;

pub(super) fn no_opening(ticks: &u8) -> bool {
    *ticks == 0
}
pub(super) fn no_wins(n: &u16) -> bool {
    *n == 0
}

impl Hero {
    pub fn storm_pearl(&self) -> bool {
        self.wild_wins > 0
    }
}
impl Foe {
    pub fn storm_opening_ticks(&self) -> u8 {
        if self.wild && self.hp > 0 && self.wild_engaged {
            self.storm_opening
        } else {
            0
        }
    }

    pub fn storm_wounded(&self) -> bool {
        self.wild && self.hp > 0 && self.hp <= self.max_hp / 2
    }

    pub fn respawn_ticks(&self) -> u16 {
        self.respawn
    }
}
impl World {
    /// Explicit standalone drill, never available as a network action.
    pub fn start_storm_rehearsal(&mut self, id: u64) -> bool {
        if self.warden_trial.is_none()
            || self.ticks != 0
            || self.players.len() != 1
            || self.storm_rehearsal
            || self.reed_contract.is_some()
            || self.quay_sparring
            || !self.players.contains_key(&id)
        {
            return false;
        }
        self.storm_rehearsal = true;
        self.start_wild_preview(id);
        true
    }

    /// Local no-save rehearsal only. Just like a normal patrol, the guardian
    /// remains peaceful until a traveler chooses to challenge it.
    pub fn start_wild_preview(&mut self, id: u64) {
        let Some(p) = self.players.get_mut(&id) else {
            return;
        };
        self.vault_allowed = false;
        self.expedition_allowed = false;
        for f in &mut self.foes {
            if !f.wild {
                f.hp = 0;
                f.respawn = u16::MAX;
                f.telegraph = None;
            }
        }
        let h = &mut p.hero;
        h.at = ENTRY;
        h.facing = Point::new(0., -1.);
        h.level = 2;
        h.max_hp = h.health_cap();
        h.hp = h.max_hp;
        h.tonics = 4;
        notice(
            h,
            "Storm Antler: No-save hunt. E challenges; F7 retries the rehearsal.",
        );
    }
}

pub fn can_join(h: &Hero, f: &Foe) -> bool {
    f.wild
        && f.hp > 0
        && h.hp > 0
        && !h.wild_joined
        && h.at.distance(f.at) <= JOIN_RADIUS
        && clear_combat_path(h.at, f.at)
}

pub(super) fn join(h: &mut Hero, f: &mut Foe) {
    h.wild_joined = true;
    h.wild_hit = false;
    h.threatened = true;
    if !f.wild_engaged {
        f.wild_engaged = true;
        f.sequence = 0;
        f.strike = 0;
    }
    notice(
        h,
        "Storm Antler: Sidestep a rush or move inside a ring. Perfect parries and third strikes can open its guard.",
    );
}

pub(super) fn interrupt(h: &mut Hero, f: &mut Foe) {
    if f.hp > 0 && h.combo == 3 && f.telegraph.is_some() {
        expose(f, STAGGER);
        notice(
            h,
            "Storm Antler: Third strike interrupted the attack. Guard open.",
        );
    }
}

fn expose(f: &mut Foe, cooldown: u8) {
    f.telegraph = None;
    f.wild_rush = None;
    f.strike = f.strike.max(cooldown);
    f.storm_opening = f.storm_opening.max(STORM_OPENING_TICKS);
}

pub(super) fn parry(foes: &mut [Foe]) {
    if let Some(f) = foes
        .iter_mut()
        .find(|f| f.wild && f.hp > 0 && f.wild_engaged)
    {
        // Multiple hunters who parry the same wave share a single opening,
        // never an accumulating or per-attacker damage multiplier.
        expose(f, STORM_OPENING_TICKS + 3);
    }
}

pub(super) fn attack_damage(f: &Foe, damage: u16) -> u16 {
    if f.storm_opening_ticks() == 0 {
        damage
    } else {
        (u32::from(damage) * u32::from(100 + STORM_OPENING_BONUS) / 100).min(u32::from(u16::MAX))
            as u16
    }
}

fn reset(f: &mut Foe) {
    f.wild_engaged = false;
    f.hp = f.max_hp;
    f.last_hit = 0;
    f.hit = 0;
    f.sequence = 0;
    f.strike = 0;
    f.telegraph = None;
    f.contributors.clear();
    f.wild_rush = None;
    f.storm_opening = 0;
}

/// A reconnect to a deserted encounter cannot inherit the former owner's
/// low-HP target. Do not heal if other members of their party remain.
pub(super) fn reconcile(players: &BTreeMap<u64, Player>, foes: &mut [Foe]) {
    if let Some(f) = foes.iter_mut().find(|f| f.wild && f.wild_engaged) {
        f.contributors
            .retain(|id| players.get(id).is_some_and(|p| p.hero.wild_joined));
        if !players.values().any(|p| p.hero.wild_joined) {
            reset(f);
        }
    }
}

// A moving target cannot be dragged indefinitely away from its meadow.
// The outer boundary still permits every legal join at the edge.
pub(super) fn in_range(at: Point, target: Point) -> bool {
    at.distance(target) <= LEASH
        && at.distance(ROUTE[0]) <= LEASH + JOIN_RADIUS
        && clear_combat_path(at, target)
}

pub(super) fn finish(players: &mut BTreeMap<u64, Player>, at: Point, team: &BTreeSet<u64>) {
    for p in players.values_mut().filter(|p| p.hero.wild_joined) {
        let h = &mut p.hero;
        h.wild_joined = false;
        h.wild_hit = false;
        if !in_range(h.at, at) {
            notice(h, "Storm Antler: You left the hunt.");
        } else if !team.contains(&h.id) {
            notice(h, "Storm Antler: Hunt ended without a landed hit.");
        } else {
            h.wild_wins = h.wild_wins.saturating_add(1);
            h.reward_fox(36);
            h.add_loot(crate::loot::LootKind::AntlerTine);
            if h.wild_wins == 1 {
                h.max_hp = h.health_cap();
                notice(h, "Storm Antler: Storm Pearl earned. +8 maximum HP.");
            } else {
                notice(
                    h,
                    "Storm Antler: Victory recorded. Your Storm Pearl is already bound.",
                );
            }
        }
    }
}

fn advance_toward(f: &mut Foe, target: Point, distance: f32) {
    let next = f.at.toward(target, distance);
    // Never chase a player down the main road or follow a dash through cover.
    if next.distance(ROUTE[0]) <= LEASH && clear_combat_path(f.at, next) {
        f.at = next;
    }
}

fn direction(origin: Point, target: Point) -> Point {
    let d = origin.distance(target);
    if d < 0.001 {
        Point::new(0., 1.)
    } else {
        Point::new((target.x - origin.x) / d, (target.z - origin.z) / d)
    }
}

pub(super) fn step(f: &mut Foe, players: &mut BTreeMap<u64, Player>, impacts: &mut Vec<Telegraph>) {
    if !f.wild_engaged {
        let target = ROUTE[f.wild_waypoint];
        advance_toward(f, target, 0.85);
        if f.at == target {
            f.wild_waypoint = (f.wild_waypoint + 1) % ROUTE.len();
        }
        return;
    }
    let mut nearest = None;
    let mut best = f32::MAX;
    for p in players.values_mut().filter(|p| p.hero.wild_joined) {
        let h = &mut p.hero;
        let d = f.at.distance(h.at);
        if !in_range(h.at, f.at) {
            h.wild_joined = false;
            h.wild_hit = false;
            f.contributors.remove(&h.id);
            notice(h, "Storm Antler: You left the hunt.");
            continue;
        }
        h.wild_hit = f.contributors.contains(&h.id);
        h.threatened = true;
        if d < best {
            nearest = Some(h.at);
            best = d;
        }
    }
    let Some(target) = nearest else {
        reset(f);
        return;
    };
    if let Some(mut warning) = f.telegraph.take() {
        warning.ticks = warning.ticks.saturating_sub(1);
        if warning.ticks > 0 {
            f.telegraph = Some(warning);
        } else {
            // Damage is evaluated once against the original warning. The
            // follow-through visibly moves the stag but never hits twice.
            if warning.kind == AttackKind::WildCharge {
                f.wild_rush = warning.direction.map(|d| (d, 5));
            }
            impacts.push(warning);
            f.strike = RECOVERY;
        }
        return;
    }
    if let Some((dir, left)) = f.wild_rush.take() {
        let toward = Point::new(f.at.x + dir.x * 14., f.at.z + dir.z * 14.);
        advance_toward(f, toward, 14.);
        if left > 1 {
            f.wild_rush = Some((dir, left - 1));
        }
        return;
    }
    // A committed opening pins the stag in place, so a successful
    // counter really earns a punish opportunity instead of a retreat.
    if f.storm_opening_ticks() > 0 {
        return;
    }
    let wounded = f.storm_wounded();
    let ring = if wounded {
        f.sequence % 3 == 2
    } else {
        f.sequence % 2 == 1
    };
    let reach = if ring { RING_OUTER } else { CHARGE_LENGTH };
    let dir = direction(f.at, target);
    if best > reach || f.strike > 0 {
        if best > 84. {
            advance_toward(f, target, 4.8);
        } else if ring && best < 57. {
            let retreat = Point::new(f.at.x - dir.x * 4., f.at.z - dir.z * 4.);
            advance_toward(f, retreat, 4.);
        }
        return;
    }
    // The stag does not track the target once the warning is shown.
    let (kind, ticks) = if ring {
        (
            AttackKind::WildRing,
            if wounded {
                WOUNDED_RING_TICKS
            } else {
                RING_TICKS
            },
        )
    } else {
        (
            AttackKind::WildCharge,
            if wounded {
                WOUNDED_CHARGE_TICKS
            } else {
                CHARGE_TICKS
            },
        )
    };
    f.telegraph = Some(Telegraph {
        at: f.at,
        kind,
        radius: reach,
        ticks,
        initial: ticks,
        direction: (!ring).then_some(dir),
    });
    f.sequence = f.sequence.wrapping_add(1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        city, expedition, navigation, vault,
        world::{ART, BLADE, CAMP, Input, Progress, Quest, SPAWN, School, TALK, View, walkable},
    };

    fn stag(w: &World) -> &Foe {
        w.foes.iter().find(|f| f.wild).unwrap()
    }

    fn player(w: &mut World, school: School) -> u64 {
        let id = w.join("Cloud", school).unwrap();
        w.start_wild_preview(id);
        id
    }

    fn send(w: &mut World, id: u64, actions: u8) {
        w.input(
            id,
            Input {
                actions,
                target: Some(stag(w).id),
                ..Default::default()
            },
        );
    }

    fn advance(w: &mut World, count: u16) {
        for _ in 0..count {
            w.step();
        }
    }

    #[test]
    fn regular_world_patrol_completes_a_safe_loop_without_automatic_combat() {
        let mut w = World::new();
        let id = w.join("Visitor", School::JadeBlade).unwrap();
        w.players.get_mut(&id).unwrap().hero.at = ENTRY;
        assert!(navigation::plan(SPAWN, ENTRY).is_some());
        let mut visited = 0;
        for _ in 0..800 {
            let from = stag(&w).at;
            w.step();
            let f = stag(&w);
            assert!(walkable(f.at) && clear_combat_path(from, f.at));
            assert!(from.distance(f.at) <= 0.851 && from != f.at);
            assert!(
                !city::contains(f.at)
                    && !expedition::is_observatory(f.at)
                    && !vault::contains(f.at)
            );
            assert!(f.at.distance(CAMP) > 355., "Warden overlap at {:?}", f.at);
            assert!(
                w.foes
                    .iter()
                    .filter(|r| !r.wild && !r.boss && !r.expedition && !r.vault)
                    .all(|r| f.at.distance(r.home) >= 200.)
            );
            assert!(!w.players[&id].hero.threatened && !f.wild_engaged && f.telegraph.is_none());
            if f.at == ROUTE[(visited + 1) % ROUTE.len()] {
                visited += 1;
                if visited == ROUTE.len() {
                    break;
                }
            }
        }
        assert_eq!(visited, ROUTE.len());
        assert!(can_join(&w.players[&id].hero, stag(&w)));
    }

    #[test]
    fn bystander_cannot_pull_via_basic_area_or_followup_and_takes_no_lane_damage() {
        let mut w = World::shared();
        let hunter = player(&mut w, School::StoneStaff);
        let other = player(&mut w, School::MistFan);
        let id = stag(&w).id;
        let outside = Point::new(ROUTE[0].x, ROUTE[0].z + JOIN_RADIUS + 2.);
        w.players.get_mut(&other).unwrap().hero.at = outside;
        send(&mut w, other, TALK);
        w.step();
        assert!(!w.players[&other].hero.wild_joined);
        w.players.get_mut(&other).unwrap().hero.at = ENTRY;
        send(&mut w, other, BLADE | ART);
        w.step();
        w.input(
            other,
            Input {
                second_art: true,
                target: Some(id),
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(stag(&w).hp, MAX_HP);
        assert!(!stag(&w).wild_engaged);
        let hp = w.players[&hunter].hero.hp;
        let other_hp = w.players[&other].hero.hp;
        send(&mut w, hunter, TALK);
        w.step();
        assert!(stag(&w).telegraph.unwrap().contains(ENTRY));
        advance(&mut w, u16::from(CHARGE_TICKS) - 1);
        assert_eq!(w.players[&hunter].hero.hp, hp);
        w.step();
        assert_eq!(w.players[&hunter].hero.hp, hp - 29);
        assert_eq!(w.players[&other].hero.hp, other_hp);
        assert!(!w.players[&other].hero.threatened);
        let at = stag(&w).at;
        advance(&mut w, 5);
        assert!(at.distance(stag(&w).at) > 65.);
        assert_eq!(w.players[&hunter].hero.hp, hp - 29);
    }

    #[test]
    fn fixed_rush_can_be_sidestepped_and_ring_has_real_safe_center() {
        let mut w = World::new();
        let id = player(&mut w, School::JadeBlade);
        let hp = w.players[&id].hero.hp;
        send(&mut w, id, TALK);
        w.step();
        let charge = stag(&w).telegraph.unwrap();
        assert_eq!(charge.kind, AttackKind::WildCharge);
        assert_eq!(
            charge.wind_lane(),
            Some((Point::new(0., 1.), CHARGE_HALF_WIDTH))
        );
        assert!(charge.contains(Point::new(
            charge.at.x + CHARGE_HALF_WIDTH,
            charge.at.z + CHARGE_LENGTH
        )));
        assert!(!charge.contains(Point::new(charge.at.x, charge.at.z - 1.)));
        w.input(
            id,
            Input {
                x: 127,
                ..Default::default()
            },
        );
        advance(&mut w, 5);
        w.input(id, Input::default());
        assert!(!charge.contains(w.players[&id].hero.at));
        assert_eq!(stag(&w).telegraph.unwrap().direction, charge.direction);
        advance(&mut w, u16::from(CHARGE_TICKS) - 5 + u16::from(RECOVERY));
        assert_eq!(w.players[&id].hero.hp, hp);
        let ring = stag(&w).telegraph.unwrap();
        assert_eq!(ring.kind, AttackKind::WildRing);
        assert_eq!(ring.ring_inner(), Some(RING_INNER));
        assert!(!ring.contains(Point::new(ring.at.x + RING_INNER, ring.at.z)));
        assert!(ring.contains(Point::new(ring.at.x + RING_OUTER, ring.at.z)));
        assert!(!ring.contains(Point::new(ring.at.x + RING_OUTER + 1., ring.at.z)));
        assert!(ring.contains(w.players[&id].hero.at));
        let at = w.players[&id].hero.at;
        let (x, z) = navigation::axes(ring.at.x - at.x, ring.at.z - at.z);
        w.input(
            id,
            Input {
                x,
                z,
                ..Default::default()
            },
        );
        advance(&mut w, 6);
        w.input(id, Input::default());
        assert!(!ring.contains(w.players[&id].hero.at));
        advance(&mut w, u16::from(RING_TICKS) - 6);
        assert_eq!(w.players[&id].hero.hp, hp);
    }

    #[test]
    fn a_real_third_strike_interrupts_both_warnings_before_the_damage_tick() {
        let mut w = World::new();
        let id = player(&mut w, School::MistFan);
        send(&mut w, id, TALK);
        w.step();
        for kind in [AttackKind::WildCharge, AttackKind::WildRing] {
            assert_eq!(stag(&w).telegraph.unwrap().kind, kind);
            for _ in 0..17 {
                send(&mut w, id, BLADE);
                w.step();
            }
            assert_eq!(w.players[&id].hero.combo, 3);
            assert!(w.players[&id].hero.wild_hit);
            assert!(stag(&w).telegraph.is_none());
            assert_eq!(stag(&w).strike, STAGGER);
            advance(&mut w, u16::from(STAGGER));
            let h = &w.players[&id].hero;
            assert_eq!(h.hp, h.max_hp);
            assert!(h.notice.contains("interrupted"));
        }
    }

    #[test]
    fn perfect_parries_pin_the_stag_and_buff_the_real_next_hit() {
        use crate::world::GUARD;
        let mut w = World::new();
        let id = player(&mut w, School::JadeBlade);
        send(&mut w, id, TALK);
        w.step();
        advance(&mut w, u16::from(CHARGE_TICKS) - 1);
        let hp = w.players[&id].hero.hp;
        send(&mut w, id, GUARD);
        w.step();
        assert_eq!(w.players[&id].hero.hp, hp);
        assert_eq!(
            w.players[&id].hero.effect,
            Some(super::super::Effect::Parry)
        );
        let opening = stag(&w);
        assert_eq!(opening.storm_opening_ticks(), STORM_OPENING_TICKS);
        assert!(opening.wild_rush.is_none());
        assert_eq!(
            w.players[&id].hero.wild_hit, false,
            "parry alone does not award loot"
        );
        let at = opening.at;
        let base = w.players[&id].hero.strike_damage(1);
        send(&mut w, id, BLADE);
        w.step();
        assert_eq!(stag(&w).last_hit, base * (100 + STORM_OPENING_BONUS) / 100);
        assert_eq!(stag(&w).at, at);
        assert_eq!(stag(&w).storm_opening_ticks(), STORM_OPENING_TICKS - 1);
        advance(&mut w, u16::from(STORM_OPENING_TICKS) - 1);
        assert_eq!(stag(&w).storm_opening_ticks(), 0);
        assert_eq!(attack_damage(stag(&w), base), base);
    }

    #[test]
    fn worn_stag_switches_to_two_rushes_and_then_an_announced_ring() {
        let mut w = World::new();
        let id = player(&mut w, School::MistFan);
        w.players.get_mut(&id).unwrap().hero.at = Point::new(1080., 242.);
        send(&mut w, id, TALK);
        w.step();
        assert_eq!(stag(&w).telegraph.unwrap().initial, CHARGE_TICKS);
        let index = stag(&w).id;
        for (sequence, kind, ticks) in [
            (0, AttackKind::WildCharge, WOUNDED_CHARGE_TICKS),
            (1, AttackKind::WildCharge, WOUNDED_CHARGE_TICKS),
            (2, AttackKind::WildRing, WOUNDED_RING_TICKS),
        ] {
            let f = &mut w.foes[index];
            f.hp = MAX_HP / 2;
            f.sequence = sequence;
            f.telegraph = None;
            f.strike = 0;
            w.step();
            assert!(stag(&w).storm_wounded());
            let seen = stag(&w).telegraph.unwrap();
            assert_eq!((seen.kind, seen.initial), (kind, ticks));
        }
    }

    #[test]
    fn standalone_rehearsal_cannot_load_or_write_campaign_progress_or_add_a_peer() {
        let mut w = World::new();
        let id = w.join("Lan", School::MistFan).unwrap();
        let existing = w.progress(id).unwrap();
        assert!(w.start_storm_rehearsal(id));
        assert_eq!(w.progress(id), None);
        assert!(!w.restore_progress(id, existing));
        assert!(w.join("Bystander", School::JadeBlade).is_none());
        assert!(!w.start_storm_rehearsal(id));
        let mut shared = World::shared();
        let guest = shared.join("Guest", School::StoneStaff).unwrap();
        assert!(!shared.start_storm_rehearsal(guest));
    }

    #[test]
    fn both_desertion_and_final_disconnect_fully_restore_but_one_leave_does_not() {
        let mut w = World::shared();
        let a = player(&mut w, School::JadeBlade);
        let b = player(&mut w, School::MistFan);
        for id in [a, b] {
            send(&mut w, id, TALK | BLADE);
        }
        w.step();
        assert!(stag(&w).hp < MAX_HP);
        w.leave(a);
        assert!(stag(&w).wild_engaged);
        assert_eq!(stag(&w).contributors, BTreeSet::from([b]));
        let out = Point::new(ROUTE[0].x, ROUTE[0].z + LEASH + 1.);
        w.players.get_mut(&b).unwrap().hero.at = out;
        w.step();
        let h = &w.players[&b].hero;
        assert!(!h.wild_joined && !h.wild_hit);
        assert!(stag(&w).telegraph.is_none() && !stag(&w).wild_engaged);
        assert_eq!(stag(&w).hp, MAX_HP);
        w.players.get_mut(&b).unwrap().hero.at = ENTRY;
        send(&mut w, b, TALK | ART);
        w.step();
        assert!(stag(&w).hp < MAX_HP);
        w.leave(b);
        assert_eq!(stag(&w).hp, MAX_HP);
        assert!(stag(&w).contributors.is_empty());
        assert!(!stag(&w).wild_engaged);
    }

    fn duel(w: &mut World, attackers: &[u64]) {
        for i in 0..300 {
            for &id in attackers {
                send(w, id, BLADE | ART | if i == 0 { TALK } else { 0 });
            }
            w.step();
            if stag(w).hp == 0 {
                return;
            }
        }
        panic!("patrol still alive, {} HP", stag(w).hp);
    }

    #[test]
    fn earned_pearl_survives_rejoin_and_second_kill_is_logged_without_duplicate_bonuses() {
        let mut w = World::shared();
        let a = player(&mut w, School::MistFan);
        let b = player(&mut w, School::MistFan);
        let no_hit = player(&mut w, School::JadeBlade);
        let initial = w.players[&a].hero.max_hp;
        let legacy = serde_json::to_string(&w.progress(a).unwrap()).unwrap();
        assert!(!legacy.contains("wild"));
        let old: Progress = serde_json::from_str(&legacy).unwrap();
        assert_eq!(old.wild_wins, 0);
        send(&mut w, no_hit, TALK);
        duel(&mut w, &[a, b]);
        assert_eq!(stag(&w).respawn_ticks(), RESPAWN_TICKS);
        for id in [a, b] {
            let h = &w.players[&id].hero;
            assert_eq!(h.max_hp, initial + PEARL_HP);
            assert!(h.storm_pearl() && !h.wild_joined && !h.wild_hit);
            assert_eq!(
                (h.wild_wins, h.warden_wins, h.quest, h.xp, h.coins),
                (1, 0, Quest::Unstarted, 0, 0)
            );
        }
        assert_eq!(w.players[&no_hit].hero.wild_wins, 0);
        assert!(
            w.players[&no_hit]
                .hero
                .notice
                .contains("without a landed hit")
        );
        let view: View = serde_json::from_slice(&serde_json::to_vec(&w.view(b)).unwrap()).unwrap();
        assert_eq!(
            view.foes.iter().find(|f| f.wild).unwrap().respawn_ticks(),
            RESPAWN_TICKS
        );
        let save: Progress =
            serde_json::from_str(&serde_json::to_string(&w.progress(a).unwrap()).unwrap()).unwrap();
        w.leave(a);
        let rejoined = player(&mut w, School::MistFan);
        assert!(w.restore_progress(rejoined, save.clone()));
        assert!(w.restore_progress(rejoined, save));
        assert_eq!(w.players[&rejoined].hero.max_hp, initial + PEARL_HP);
        advance(&mut w, RESPAWN_TICKS - 1);
        assert_eq!(stag(&w).hp, 0);
        w.step();
        assert_eq!(stag(&w).hp, MAX_HP);
        assert!(!stag(&w).wild_engaged);
        duel(&mut w, &[rejoined]);
        let h = &w.players[&rejoined].hero;
        assert_eq!((h.wild_wins, h.max_hp), (2, initial + PEARL_HP));
        assert_eq!(w.players[&b].hero.wild_wins, 1);
        assert!(!w.players[&no_hit].hero.storm_pearl());
    }

    #[test]
    fn final_knockout_resets_in_the_same_tick_and_new_arrivals_face_full_health() {
        let mut w = World::shared();
        let lone = player(&mut w, School::JadeBlade);
        let late = player(&mut w, School::JadeBlade);
        w.players.get_mut(&lone).unwrap().hero.hp = 1;
        send(&mut w, lone, TALK | BLADE);
        w.step();
        assert!(stag(&w).hp < MAX_HP);
        advance(&mut w, u16::from(CHARGE_TICKS));
        let h = &w.players[&lone].hero;
        assert_eq!(h.at, SPAWN);
        assert!(!h.wild_hit && !h.wild_joined && !h.threatened);
        assert_eq!(stag(&w).hp, MAX_HP);
        assert!(!stag(&w).wild_engaged && stag(&w).contributors.is_empty());
        send(&mut w, late, TALK);
        w.step();
        assert_eq!(stag(&w).hp, MAX_HP);
        assert!(stag(&w).wild_engaged);
    }

    #[test]
    fn all_three_schools_can_clear_by_pursuing_the_moving_target() {
        for school in School::ALL {
            let mut w = World::new();
            let id = player(&mut w, school);
            for tick in 0..360 {
                let f = stag(&w);
                if f.hp == 0 {
                    break;
                }
                let h = &w.players[&id].hero;
                let (x, z) = if h.at.distance(f.at) > 32. {
                    navigation::axes(f.at.x - h.at.x, f.at.z - h.at.z)
                } else {
                    (0, 0)
                };
                w.input(
                    id,
                    Input {
                        x,
                        z,
                        target: Some(f.id),
                        actions: BLADE | ART | if tick == 0 { TALK } else { 0 },
                        ..Default::default()
                    },
                );
                w.step();
            }
            assert_eq!(
                w.players[&id].hero.wild_wins,
                1,
                "{} could not finish the hunt",
                school.name()
            );
        }
    }
}
