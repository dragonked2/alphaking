//! The shared Reed Bridge run occupies the quest rail locally. Only TALK
//! changes the world; P or a click merely previews the next walk in the atlas.
use super::*;
use crate::ui::atlas::{self, RoadRoute};
use lantern_vale::road_event::{BUNDLE_GOAL, HAUL_TICKS, RoadPhase};

fn local(h: &Hero, road: &RoadEvent) -> bool {
    road.carrying(h.id) || ((690. ..=1110.).contains(&h.at.x) && (535. ..=900.).contains(&h.at.z))
}

pub fn crossing_goal(h: &Hero, road: &RoadEvent) -> Option<Point> {
    local(h, road).then(|| route(h, road).point()).flatten()
}

fn route(h: &Hero, road: &RoadEvent) -> RoadRoute {
    if road.carrying(h.id) {
        RoadRoute::Deliver
    } else if road.skiff_open() {
        if h.at.x < 900. {
            RoadRoute::WestSkiff
        } else {
            RoadRoute::EastSkiff
        }
    } else if road.phase == RoadPhase::Shortage || road.stock() == 0 {
        RoadRoute::Bridge
    } else {
        RoadRoute::Collect
    }
}

fn clock(ticks: u16) -> String {
    // Round up: the server still accepts a last delivery on a partial second.
    let seconds = (f32::from(ticks) * world::TICK).ceil() as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

struct Manifest {
    title: String,
    clock: String,
    action: String,
    terms: String,
    route: RoadRoute,
}

#[cfg(test)]
fn manifest(h: &Hero, road: &RoadEvent) -> Option<Manifest> {
    quoted_manifest(h, road, road.tonic_price())
}
fn quoted_manifest(h: &Hero, road: &RoadEvent, price: u32) -> Option<Manifest> {
    if !local(h, road) {
        return None;
    }
    let route = route(h, road);
    let name = match road.phase {
        RoadPhase::Ready => "Reed supplies",
        RoadPhase::Hauling => "Supply run",
        RoadPhase::Restored => "Restocked",
        RoadPhase::Shortage => "Shortage",
    };
    let action = match route {
        RoadRoute::Deliver => "Carrying 1  ·  Deliver east".to_owned(),
        RoadRoute::Collect => format!("West depot  ·  {} left", road.stock()),
        RoadRoute::WestSkiff => "West skiff  ·  Ride east".to_owned(),
        RoadRoute::EastSkiff => "East skiff  ·  Ride west".to_owned(),
        RoadRoute::Bridge if road.phase == RoadPhase::Shortage => "Cross by Reed Bridge".to_owned(),
        RoadRoute::Bridge => format!("{} in transit  ·  Reed Bridge", road.carriers.len()),
    };
    Some(Manifest {
        title: format!("{name}   {}/{}", road.delivered, BUNDLE_GOAL),
        clock: if road.phase == RoadPhase::Ready {
            format!("{} run", clock(HAUL_TICKS))
        } else {
            clock(road.ticks_left)
        },
        action,
        terms: format!(
            "Skiff {}    ·    Tonic {} silver",
            if road.skiff_open() { "open" } else { "closed" },
            price
        ),
        route,
    })
}

pub(super) fn draw(
    g: HudLayout,
    h: &Hero,
    v: &View,
    interactive: bool,
    out: &mut HudEvent,
) -> bool {
    let road = &v.road_event;
    let Some(m) = quoted_manifest(h, road, v.tonic_price()) else {
        return false;
    };
    let u = g.u;
    let r = g.quest;
    let available = m.route.point().is_some();
    let hot = available && interactive && u.hit(r);
    let accent = match road.phase {
        RoadPhase::Restored => GUARDING,
        RoadPhase::Shortage => Color::new(1., 0.68, 0.55, 1.),
        _ => SILK,
    };
    wash(
        u,
        Rect::new(r.x + 5., 0., u.w - r.x - 5., r.bottom() - 6.),
        65.,
        44.,
        INK,
    );
    let timer = r.right() - u.text_w(&m.clock, 13.);
    if title_width(u, &m.title, 16.) < timer - r.x - 5. {
        u.serif(&m.title, r.x, r.y + 16., 16., accent);
    } else {
        u.typefit(&m.title, r.x, r.y + 16., timer - r.x - 5., 14., accent);
    }
    u.text(&m.clock, timer, r.y + 15., 13., IVORY);
    let span = r.w / f32::from(BUNDLE_GOAL);
    for i in 0..BUNDLE_GOAL {
        let tint = if i < road.delivered {
            GUARDING
        } else if usize::from(i - road.delivered) < road.carriers.len() {
            SILK
        } else {
            HAIRLINE
        };
        rule(u, r.x + span * f32::from(i), r.y + 24., span - 3., tint);
    }
    if available {
        u.fill(
            Rect::new(r.x, r.y + 30., 25., 18.),
            if hot { IVORY } else { SILK },
        );
        centered(
            u,
            if hot { "P" } else { "F4" },
            r.x + 12.5,
            r.y + 43.,
            12.5,
            INK,
        );
    }
    let inset = if available { 32. } else { 0. };
    u.typefit(
        if hot {
            "Preview route in atlas"
        } else {
            &m.action
        },
        r.x + inset,
        r.y + 43.,
        r.w - inset,
        13.5,
        IVORY,
    );
    u.typefit(&m.terms, r.x, r.y + 63., r.w, 12.5, SOFT);
    if available && interactive && (u.clicked(r) || is_key_pressed(KeyCode::P)) {
        atlas::select_road(m.route);
        out.open = Some(Overlay::Map);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::{
        road_event::{
            EAST_DEPOT, EAST_SKIFF, RESTORED_TICKS, SHORTAGE_TICKS, WEST_DEPOT, WEST_SKIFF,
        },
        world::{Input, World},
    };

    #[test]
    fn road_route_uses_the_same_manifest_and_real_talk_transition() {
        let mut w = World::new();
        let id = w.join("Ming", School::JadeBlade).unwrap();
        let start = w.view(id);
        assert!(manifest(&start.heroes[0], &start.road_event).is_none());
        w.start_crossing_preview(id);
        let before = w.view(id);
        let h = &before.heroes[0];
        let e = &before.road_event;
        assert_eq!(crossing_goal(h, e), Some(WEST_DEPOT));
        assert_eq!(interaction(h, e).as_deref(), e.prompt(h));
        w.input(
            id,
            Input {
                actions: TALK,
                ..Default::default()
            },
        );
        w.step();
        let after = w.view(id);
        let mut h = after.heroes[0].clone();
        let mut e = after.road_event;
        assert!(manifest(&h, &e).unwrap().action.contains("Carrying"));
        h.at = world::ELDER;
        assert_eq!(crossing_goal(&h, &e), Some(EAST_DEPOT));
        h.at = EAST_DEPOT;
        assert_eq!(interaction(&h, &e).as_deref(), e.prompt(&h));
        e.carriers = vec![id + 1, id + 2, id + 3];
        assert_eq!(crossing_goal(&h, &e), None);
        assert!(manifest(&h, &e).unwrap().action.contains("3 in transit"));
        assert_eq!(clock(1), "0:01");
        assert_eq!(clock(HAUL_TICKS), "0:45");
        assert_eq!(clock(RESTORED_TICKS), "2:00");
        assert_eq!(clock(SHORTAGE_TICKS), "1:00");
    }

    #[test]
    fn live_term_changes_both_field_sign_and_wen_affordability() {
        let mut w = World::new();
        let id = w.join("Jun", School::JadeBlade).unwrap();
        let mut v = w.view(id);
        let mut h = v.heroes[0].clone();
        h.at = world::TRADER;
        for (phase, price) in [
            (RoadPhase::Ready, 7),
            (RoadPhase::Restored, 4),
            (RoadPhase::Shortage, 10),
        ] {
            v.road_event.phase = phase;
            h.coins = price;
            for ticks_left in [1, 0] {
                v.steward = Some(lantern_vale::guild::StewardView {
                    company: "Reedbank".into(),
                    ticks_left,
                });
                let actual = v.tonic_price();
                let quote = format!("{actual} silver");
                let sign = quoted_manifest(&h, &v.road_event, actual).unwrap();
                let prompt = priced_interaction(&h, &v.road_event, actual).unwrap();
                assert!(sign.terms.contains(&quote) && prompt.contains(&quote));
                assert_eq!(prompt.starts_with("Buy"), ticks_left > 0);
            }
        }
    }

    #[test]
    fn skiff_and_wen_quote_follow_the_same_live_phase() {
        let mut w = World::new();
        let id = w.join("Ming", School::MistFan).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        for (phase, price) in [
            (RoadPhase::Ready, 8),
            (RoadPhase::Hauling, 8),
            (RoadPhase::Restored, 5),
            (RoadPhase::Shortage, 11),
        ] {
            let e = RoadEvent {
                phase,
                ..Default::default()
            };
            for (stop, other) in [(WEST_SKIFF, EAST_SKIFF), (EAST_SKIFF, WEST_SKIFF)] {
                h.at = stop;
                let status = manifest(&h, &e).unwrap();
                let quote = format!("{price} silver");
                assert!(status.terms.contains(&quote));
                if phase == RoadPhase::Restored {
                    assert_eq!(crossing_goal(&h, &e), Some(stop));
                    assert_ne!(crossing_goal(&h, &e), Some(other));
                    assert!(status.terms.contains("open"));
                } else if phase == RoadPhase::Shortage {
                    assert!(crossing_goal(&h, &e).is_none());
                    assert!(status.terms.contains("closed"));
                }
                h.at = world::TRADER;
                h.coins = price;
                let offer = interaction(&h, &e).unwrap();
                assert!(offer.contains("Buy") && offer.contains(&quote));
                h.coins -= 1;
                let denied = interaction(&h, &e).unwrap();
                assert!(!denied.contains("Buy") && denied.contains(&quote));
            }
        }
    }
}
