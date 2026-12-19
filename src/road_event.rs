//! Reed Crossing: a single supply ledger shared by all travelers in a world.
//!
//! No positions, stock, timers or outcomes are submitted by players. The only
//! interaction is a normal TALK at an accessible landmark. A bundle belongs
//! to the current connection and is returned on departure or knockout; it is
//! never written to a solo character's permanent quest inventory.

use crate::{
    navigation::clear_path,
    world::{Hero, Point, TICK},
};
use serde::{Deserialize, Serialize};

pub const WEST_DEPOT: Point = Point::new(790., 714.);
pub const EAST_DEPOT: Point = Point::new(990., 714.);
pub const WEST_SKIFF: Point = Point::new(813., 795.);
pub const EAST_SKIFF: Point = Point::new(980., 795.);
pub const USE_RADIUS: f32 = 31.;
pub const BUNDLE_GOAL: u8 = 3;
pub const HAUL_TICKS: u16 = (45. / TICK) as u16;
pub const RESTORED_TICKS: u16 = (120. / TICK) as u16;
pub const SHORTAGE_TICKS: u16 = (60. / TICK) as u16;
pub const SKIFF_COOLDOWN: u8 = (1. / TICK) as u8;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoadStop {
    WestDepot,
    EastDepot,
    WestSkiff,
    EastSkiff,
}

/// Keep the HUD prompt and server interaction on exactly the same geometry.
pub fn stop_at(at: Point) -> Option<RoadStop> {
    [
        (WEST_DEPOT, RoadStop::WestDepot),
        (EAST_DEPOT, RoadStop::EastDepot),
        (WEST_SKIFF, RoadStop::WestSkiff),
        (EAST_SKIFF, RoadStop::EastSkiff),
    ]
    .into_iter()
    .find_map(|(p, stop)| (at.distance(p) <= USE_RADIUS && clear_path(at, p)).then_some(stop))
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum RoadPhase {
    #[default]
    Ready,
    Hauling,
    Restored,
    Shortage,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct RoadEvent {
    pub phase: RoadPhase,
    pub delivered: u8,
    pub ticks_left: u16,
    pub carriers: Vec<u64>,
}

impl RoadEvent {
    pub fn carrying(&self, id: u64) -> bool {
        self.carriers.contains(&id)
    }

    /// Undelivered supplies still on the west bank. Locked during a shortage.
    pub fn stock(&self) -> u8 {
        BUNDLE_GOAL
            .saturating_sub(self.delivered)
            .saturating_sub(self.carriers.len().min(BUNDLE_GOAL as usize) as u8)
    }

    pub const fn skiff_open(&self) -> bool {
        matches!(self.phase, RoadPhase::Restored)
    }

    pub const fn tonic_price(&self) -> u32 {
        match self.phase {
            RoadPhase::Ready | RoadPhase::Hauling => 8,
            RoadPhase::Restored => 5,
            RoadPhase::Shortage => 11,
        }
    }

    pub fn prompt(&self, hero: &Hero) -> Option<&'static str> {
        use RoadPhase::*;
        use RoadStop::*;
        Some(match stop_at(hero.at)? {
            WestSkiff | EastSkiff if !self.skiff_open() => "Ask about the closed skiff",
            WestSkiff | EastSkiff if hero.skiff_cooldown > 0 => "Skiff docking",
            WestSkiff => "Take the skiff east",
            EastSkiff => "Take the skiff west",
            _ if self.phase == Restored => "Check the reopened crossing",
            _ if self.phase == Shortage => "Ask about the next supply run",
            WestDepot if self.phase == Ready => "Volunteer   ·   3 bundles in 45s",
            WestDepot if self.carrying(hero.id) => "Carrying a bundle   ·   Head east",
            WestDepot if self.stock() == 0 => "All bundles in transit",
            WestDepot => "Pick up a supply bundle",
            EastDepot if self.carrying(hero.id) => "Hand over your supply bundle",
            EastDepot => "Ask where to collect supplies",
        })
    }

    pub(crate) fn release(&mut self, id: u64) {
        self.carriers.retain(|&carrier| carrier != id);
    }

    /// Apply the clock after every player has had a chance to deliver. With
    /// one tick still showing, a last-second handoff counts. Never charge the
    /// first tick of a new shift to the person whose action opened it.
    pub(crate) fn finish_step(&mut self, start: RoadPhase) {
        if start != self.phase || start == RoadPhase::Ready {
            return;
        }
        self.ticks_left = self.ticks_left.saturating_sub(1);
        if self.ticks_left == 0 {
            if self.phase == RoadPhase::Hauling {
                self.carriers.clear();
                self.phase = RoadPhase::Shortage;
                self.ticks_left = SHORTAGE_TICKS;
            } else {
                *self = Self::default();
            }
        }
    }

    /// Called only after the authoritative stop check and TALK consumption.
    pub(crate) fn interact(&mut self, h: &mut Hero, stop: RoadStop) {
        use RoadPhase::*;
        use RoadStop::*;
        h.notice = match stop {
            WestSkiff | EastSkiff if !self.skiff_open() => {
                "The ferry crew needs three bundles at the east depot. Reed Bridge is open.".into()
            }
            WestSkiff | EastSkiff if h.skiff_cooldown > 0 => "Wait for the skiff to dock.".into(),
            WestSkiff | EastSkiff => {
                let eastbound = stop == WestSkiff;
                h.at = if eastbound { EAST_SKIFF } else { WEST_SKIFF };
                h.facing = Point::new(if eastbound { 1. } else { -1. }, 0.);
                h.skiff_cooldown = SKIFF_COOLDOWN;
                if eastbound {
                    "East landing. The quay is just south of here.".into()
                } else {
                    "West landing. Follow the bank north to Jade Pass.".into()
                }
            }
            _ if self.phase == Restored => {
                "The skiff is running south of the bridge. Wen sells tonics for 5 silver.".into()
            }
            _ if self.phase == Shortage => {
                "The crew missed the tide. Wen charges 11 silver until the next shift.".into()
            }
            WestDepot if self.carrying(h.id) => {
                "You have a bundle. Cross Reed Bridge and hand it to the east crew.".into()
            }
            WestDepot if self.stock() == 0 => {
                "Every remaining bundle is on its way to the east crew.".into()
            }
            WestDepot => {
                if self.phase == Ready {
                    self.phase = Hauling;
                    self.ticks_left = HAUL_TICKS;
                }
                self.carriers.push(h.id);
                "Supplies collected. Carry this bundle across Reed Bridge and press E at the east depot.".into()
            }
            EastDepot if !self.carrying(h.id) => {
                "Collect a bundle at the west end of Reed Bridge, then bring it back here.".into()
            }
            EastDepot => {
                self.release(h.id);
                self.delivered += 1;
                if self.delivered == BUNDLE_GOAL {
                    self.phase = Restored;
                    self.ticks_left = RESTORED_TICKS;
                    "All three bundles delivered. Skiff open and tonics 5 silver for two minutes."
                        .into()
                } else {
                    format!(
                        "{} / {BUNDLE_GOAL} delivered. Bring the remaining supplies from the west depot.",
                        self.delivered
                    )
                }
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        navigation::{axes, plan},
        post::{Delivery, Post},
        world::{BRIDGE_Z, Input, SPAWN, School, TALK, TRADER, View, World, walkable},
    };

    fn hero(w: &World, id: u64) -> Hero {
        w.view(id).heroes.into_iter().find(|h| h.id == id).unwrap()
    }
    fn advance(w: &mut World, ticks: u16) {
        for _ in 0..ticks {
            w.step();
        }
    }
    fn press(w: &mut World, id: u64) {
        w.input(
            id,
            Input {
                actions: TALK,
                ..Default::default()
            },
        );
    }
    fn talk(w: &mut World, id: u64) {
        press(w, id);
        w.step();
    }
    /// Use only normal movement. In particular, don't teleport a courier across
    /// the water in tests of the two depots or of either skiff landing.
    fn walk(w: &mut World, id: u64, end: Point) {
        for target in plan(hero(w, id).at, end).expect("walkable route") {
            for _ in 0..180 {
                let at = hero(w, id).at;
                if at.distance(target) < 8.2 {
                    break;
                }
                let (x, z) = axes(target.x - at.x, target.z - at.z);
                w.input(
                    id,
                    Input {
                        x,
                        z,
                        ..Default::default()
                    },
                );
                w.step();
            }
            let at = hero(w, id).at;
            assert!(
                at.distance(target) < 8.2,
                "stalled at {at:?}, toward {target:?}"
            );
        }
        w.input(id, Input::default());
    }
    fn join(w: &mut World) -> u64 {
        w.join("Porter", School::StoneStaff).unwrap()
    }

    #[test]
    fn landmarks_and_bridge_are_walkable_but_water_and_gate_walls_are_not_stops() {
        for (at, stop) in [
            (WEST_DEPOT, RoadStop::WestDepot),
            (EAST_DEPOT, RoadStop::EastDepot),
            (WEST_SKIFF, RoadStop::WestSkiff),
            (EAST_SKIFF, RoadStop::EastSkiff),
        ] {
            assert!(walkable(at));
            assert_eq!(stop_at(at), Some(stop));
            assert!(plan(SPAWN, at).is_some());
        }
        assert!(clear_path(WEST_DEPOT, EAST_DEPOT));
        assert!(clear_path(
            Point::new(720., BRIDGE_Z),
            Point::new(1010., BRIDGE_Z)
        ));
        assert!(!clear_path(WEST_SKIFF, EAST_SKIFF));
        for blocked in [Point::new(779., 726.), Point::new(836., 795.)] {
            assert!(!walkable(blocked));
            assert_eq!(stop_at(blocked), None);
        }
        assert!(stop_at(Point::new(WEST_DEPOT.x + USE_RADIUS, WEST_DEPOT.z)).is_some());
        assert!(stop_at(Point::new(WEST_DEPOT.x + USE_RADIUS + 0.1, WEST_DEPOT.z)).is_none());
    }

    #[test]
    fn solo_crossing_is_playable_from_spawn_and_opens_two_way_skiff_until_reset() {
        let mut w = World::new();
        let id = join(&mut w);
        let start = w.progress(id).unwrap();
        talk(&mut w, id);
        assert_eq!(w.view(id).road_event, RoadEvent::default());
        walk(&mut w, id, WEST_SKIFF);
        let west = hero(&w, id).at;
        talk(&mut w, id);
        assert_eq!(hero(&w, id).at, west);
        for n in 1..=BUNDLE_GOAL {
            walk(&mut w, id, WEST_DEPOT);
            // Multiple packets during one simulation tick don't multiply actions.
            press(&mut w, id);
            press(&mut w, id);
            w.input(id, Input::default());
            w.step();
            let haul = w.view(id).road_event;
            assert_eq!(haul.phase, RoadPhase::Hauling);
            assert_eq!(haul.carriers, [id]);
            assert_eq!(haul.stock(), BUNDLE_GOAL - n);
            if n == 1 {
                assert_eq!(haul.ticks_left, HAUL_TICKS);
            }
            talk(&mut w, id);
            assert_eq!(w.view(id).road_event.carriers, [id]);
            assert_eq!(w.view(id).road_event.ticks_left, haul.ticks_left - 1);
            walk(&mut w, id, EAST_DEPOT);
            talk(&mut w, id);
            let delivered = w.view(id).road_event;
            assert_eq!(delivered.delivered, n);
            assert!(!delivered.carrying(id));
            if n < BUNDLE_GOAL {
                talk(&mut w, id);
                assert_eq!(w.view(id).road_event.delivered, n);
            }
        }
        let end = w.view(id).road_event;
        assert_eq!(end.phase, RoadPhase::Restored);
        assert_eq!(
            (end.ticks_left, end.tonic_price(), end.stock()),
            (RESTORED_TICKS, 5, 0)
        );
        assert!(end.skiff_open());
        assert_eq!(w.progress(id).unwrap(), start, "no fake XP or quest credit");
        walk(&mut w, id, EAST_SKIFF);
        talk(&mut w, id);
        assert_eq!(hero(&w, id).at, WEST_SKIFF);
        talk(&mut w, id);
        assert_eq!(
            hero(&w, id).at,
            WEST_SKIFF,
            "don't bounce on repeated input"
        );
        advance(&mut w, u16::from(SKIFF_COOLDOWN) - 2);
        talk(&mut w, id);
        assert_eq!(hero(&w, id).at, EAST_SKIFF);
        advance(&mut w, u16::from(SKIFF_COOLDOWN));
        talk(&mut w, id);
        assert_eq!(hero(&w, id).at, WEST_SKIFF);
        let remaining = w.view(id).road_event.ticks_left;
        advance(&mut w, remaining);
        assert_eq!(w.view(id).road_event, RoadEvent::default());
        talk(&mut w, id);
        assert_eq!(hero(&w, id).at, WEST_SKIFF);
    }

    #[test]
    fn concurrent_pickups_are_bounded_disconnect_returns_stock_and_late_join_sees_shift() {
        let mut w = World::shared();
        let ids: Vec<_> = (0..4).map(|_| join(&mut w)).collect();
        for &id in &ids {
            w.start_trade_gate(id);
            walk(&mut w, id, WEST_DEPOT);
        }
        for &id in ids.iter().rev() {
            press(&mut w, id);
        }
        w.step();
        let view = w.view(ids[3]);
        let wire: View = serde_json::from_slice(&serde_json::to_vec(&view).unwrap()).unwrap();
        assert_eq!(wire.road_event, w.view(ids[0]).road_event);
        assert_eq!(wire.road_event.carriers, ids[..3]);
        assert_eq!(wire.road_event.stock(), 0);
        w.leave(ids[0]);
        assert_eq!(w.view(ids[3]).road_event.stock(), 1);
        talk(&mut w, ids[3]);
        assert_eq!(w.view(ids[3]).road_event.carriers, ids[1..]);
        for &id in &ids[1..] {
            walk(&mut w, id, EAST_DEPOT);
        }
        for &id in &ids[1..] {
            press(&mut w, id);
        }
        w.step();
        let late = join(&mut w);
        let end = w.view(late).road_event;
        assert_eq!(end.phase, RoadPhase::Restored);
        assert_eq!(end.delivered, BUNDLE_GOAL);
        assert!(end.carriers.is_empty());
        assert_eq!(w.view(ids[1]).road_event, end);
        assert!(serde_json::from_str::<Input>(r#"{"road_event":{"phase":"Restored"}}"#).is_err());
    }

    #[test]
    fn timeout_recalls_bundles_changes_real_price_and_preserves_post_priority() {
        let mut w = World::shared();
        let id = join(&mut w);
        let mut save = w.progress(id).unwrap();
        save.post = Post::Carry;
        assert!(w.restore_progress(id, save));
        walk(&mut w, id, WEST_DEPOT);
        talk(&mut w, id);
        advance(&mut w, HAUL_TICKS - 1);
        let last = w.view(id).road_event;
        assert_eq!(last.ticks_left, 1);
        assert!(last.carrying(id));
        w.step();
        let shortage = w.view(id).road_event;
        assert_eq!(shortage.phase, RoadPhase::Shortage);
        assert_eq!(shortage.ticks_left, SHORTAGE_TICKS);
        assert!(!shortage.skiff_open() && shortage.carriers.is_empty());
        assert_eq!(shortage.tonic_price(), 11);
        talk(&mut w, id);
        assert!(!w.view(id).road_event.carrying(id));
        walk(&mut w, id, TRADER);
        talk(&mut w, id);
        let h = hero(&w, id);
        assert_eq!(h.post, Post::Complete(Delivery::Dyer));
        assert_eq!((h.coins, h.tonics), (18, 3));
        talk(&mut w, id);
        talk(&mut w, id);
        let h = hero(&w, id);
        assert_eq!((h.coins, h.tonics), (7, 4));
        assert!(h.notice.contains("11 silver"));
        let remaining = w.view(id).road_event.ticks_left;
        advance(&mut w, remaining);
        assert_eq!(w.view(id).road_event.tonic_price(), 8);
        walk(&mut w, id, WEST_DEPOT);
        talk(&mut w, id);
        assert_eq!(w.view(id).road_event.ticks_left, HAUL_TICKS);
        assert!(w.view(id).road_event.carrying(id));
    }

    #[test]
    fn handoff_and_purchase_on_same_tick_honor_pre_tick_price_then_real_discount() {
        let mut w = World::shared();
        let courier = join(&mut w);
        let buyer = join(&mut w);
        let mut save = w.progress(buyer).unwrap();
        save.coins = 13;
        save.tonics = 7;
        assert!(w.restore_progress(buyer, save));
        walk(&mut w, buyer, TRADER);
        for n in 1..=BUNDLE_GOAL {
            walk(&mut w, courier, WEST_DEPOT);
            talk(&mut w, courier);
            walk(&mut w, courier, EAST_DEPOT);
            if n == BUNDLE_GOAL {
                press(&mut w, buyer);
            }
            talk(&mut w, courier);
        }
        let h = hero(&w, buyer);
        assert_eq!((h.coins, h.tonics), (5, 8));
        assert!(h.notice.contains("8 silver"));
        assert_eq!(w.view(buyer).road_event.tonic_price(), 5);
        talk(&mut w, buyer);
        let h = hero(&w, buyer);
        assert_eq!((h.coins, h.tonics), (0, 9));
        assert!(h.notice.contains("5 silver"));
    }

    #[test]
    fn knockout_returns_unspent_bundle_before_shift_expires() {
        let mut w = World::new();
        let id = w.join("Courier", School::MistFan).unwrap();
        walk(&mut w, id, WEST_DEPOT);
        talk(&mut w, id);
        walk(&mut w, id, Point::new(1095., 670.));
        for _ in 0..600 {
            w.step();
            if hero(&w, id).at == SPAWN {
                break;
            }
        }
        assert_eq!(hero(&w, id).at, SPAWN);
        let current = w.view(id).road_event;
        assert_eq!(current.phase, RoadPhase::Hauling);
        assert_eq!(current.stock(), BUNDLE_GOAL);
        assert!(!current.carrying(id));
    }

    #[test]
    fn last_tick_delivery_counts_and_late_delivery_cannot_resurrect_failed_event() {
        let mut w = World::new();
        let id = join(&mut w);
        let mut h = hero(&w, id);
        h.at = EAST_DEPOT;
        let mut active = RoadEvent {
            phase: RoadPhase::Hauling,
            ticks_left: 1,
            delivered: BUNDLE_GOAL - 1,
            carriers: vec![id],
        };
        let mut late = active.clone();
        active.interact(&mut h, stop_at(EAST_DEPOT).unwrap());
        active.finish_step(RoadPhase::Hauling);
        assert_eq!(active.ticks_left, RESTORED_TICKS);
        assert!(active.skiff_open());
        late.finish_step(RoadPhase::Hauling);
        late.interact(&mut h, stop_at(EAST_DEPOT).unwrap());
        assert_eq!(late.delivered, BUNDLE_GOAL - 1);
        assert_eq!(late.phase, RoadPhase::Shortage);
        assert!(!late.skiff_open());
    }
}
