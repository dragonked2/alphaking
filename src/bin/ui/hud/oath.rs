//! A single route ribbon, from Lin’s doorstep through the return trip.
//! Guides only move the hero. Quest credit, patrol marks and receipts are
//! always derived from the last server snapshot.
use super::super::GuideAction;
use super::*;
use lantern_vale::world::{CAMP, ELDER, RIVER_RIGHT, RaiderRole};

#[derive(Clone, Copy)]
struct Leg {
    index: usize,
    objective: &'static str,
    place: &'static str,
    goal: Point,
    talk: bool,
}

const SHRINE_APPROACH: Point = Point::new(ELDER.x - 15., ELDER.z + 17.);
const RAIDER_OUTSKIRT: Point = Point::new(RIVER_RIGHT + 106., 694.);
const CAMP_APPROACH: Point = Point::new(CAMP.x - 45., CAMP.z + 62.);

fn leg(quest: Quest) -> Option<Leg> {
    let (index, objective, place, goal, talk) = match quest {
        Quest::Unstarted => (0, "Meet Elder Lin", "Western Shrine", SHRINE_APPROACH, true),
        Quest::Hunt(_) => (1, "Clear Reed Bridge", "East bank", RAIDER_OUTSKIRT, false),
        Quest::Return => (
            1,
            "Report to Elder Lin",
            "Western Shrine",
            SHRINE_APPROACH,
            true,
        ),
        Quest::Trial => (
            2,
            "Defeat the Iron Warden",
            "Northeast camp",
            CAMP_APPROACH,
            false,
        ),
        Quest::Claim => (
            3,
            "Light the valley lantern",
            "Western Shrine",
            SHRINE_APPROACH,
            true,
        ),
        Quest::Complete => return None,
    };
    Some(Leg {
        index,
        objective,
        place,
        goal,
        talk,
    })
}

/// Keep the safe approach for the first fight. Once on the bank, P must
/// never send someone back to the first (possibly respawned) captain.
fn waypoint(h: &Hero, step: Leg) -> Point {
    if matches!(h.quest, Quest::Hunt(_))
        && (h.at.x >= RIVER_RIGHT || h.patrol_marks.is_some_and(|m| m > 0))
    {
        h.patrol_remaining()
            .map(RaiderRole::patrol_home)
            .min_by(|a, b| h.at.distance(*a).total_cmp(&h.at.distance(*b)))
            .unwrap_or(step.goal)
    } else {
        step.goal
    }
}

pub(super) fn lin_available(h: &Hero) -> bool {
    h.at.distance(ELDER) <= 75.
        && !lantern_vale::guild::at_board(h.at)
        && h.at.distance(post::MEI) > post::TALK_RANGE
}

fn route_text(h: &Hero, step: Leg, guiding: bool) -> (&'static str, Option<GuideAction>) {
    use GuideAction::{Route, Stop, Talk};
    if guiding {
        return ("Stop", Some(Stop));
    }
    if step.talk && lin_available(h) {
        let label = match h.quest {
            Quest::Claim => "Light lantern",
            Quest::Return => "Report",
            _ => "Begin oath",
        };
        return (label, Some(Talk));
    }
    let goal = waypoint(h, step);
    if !step.talk && h.at.distance(goal) < 26. {
        return ("On site", None);
    }
    ("Guide", Some(Route(goal)))
}

pub(super) fn departure(h: &Hero) -> Option<Point> {
    if tracks_quay(h) || tracks_vault(h) || !lin_available(h) {
        return None;
    }
    let step = leg(h.quest)?;
    (!step.talk).then(|| waypoint(h, step))
}

// Hand-cut paper lantern. The same seal on the approach and on Lin’s reply
// connects world conversation to the chapter, without another row of text.
pub(super) fn seal(u: Layout, center: Vec2, tint: Color) {
    let p = |x, y| center + vec2(x, y);
    let line = |x, y, a, b, s, c| u.line(p(x, y), p(a, b), s, c);
    let shadow = blend(INK, BRONZE, 0.54);
    line(0., -13., 0., 13., 1.2, tint);
    polygon(u, center, 8, 9., 22.5, shadow);
    polygon(u, center, 8, 7.3, 22.5, tint);
    for side in [-1., 1.] {
        line(side * 2., -6., side * 3., 0., 1., shadow);
        line(side * 3., 0., side * 2., 6., 1., shadow);
        line(-5., side * 8., 5., side * 8., 2., tint);
        line(-4., side * 10., 4., side * 10., 0.9, tint);
    }
    polygon(u, p(0., 14.), 4, 2., 0., tint);
    line(0., 15., 0., 17., 1.5, tint);
}

fn heading(u: Layout, r: Rect, step: Leg, text: &str, hot: bool, turn_in: bool) {
    let tint = if turn_in { GUARDING } else { SILK };
    let x = r.x + 31.;
    let right = r.right() - 1.;
    seal(u, vec2(r.x + 11., r.y + 17.), tint);
    let ribbon = if hot {
        "L   OPEN JOURNAL"
    } else {
        "THE LANTERN OATH"
    };
    u.typefit(
        ribbon,
        x,
        r.y + 10.,
        right - x - 65.,
        11.,
        if hot { IVORY } else { tint },
    );
    let y = r.y + 6.;
    for i in 0..4 {
        let pos = vec2(right - 49. + 15. * i as f32, y);
        if i < 3 {
            u.line(pos + vec2(5., 0.), pos + vec2(10., 0.), 1., HAIRLINE);
        }
        polygon(
            u,
            pos,
            4,
            4.,
            0.,
            if i < step.index {
                GUARDING
            } else if i == step.index {
                tint
            } else {
                HAIRLINE
            },
        );
        if i >= step.index {
            polygon(u, pos, 4, 2.5, 0., INK);
            if i == step.index {
                polygon(u, pos, 4, 1.45, 0., tint);
            }
        }
    }
    let size = if title_width(u, text, 18.) <= right - x {
        18.
    } else {
        16.
    };
    if title_width(u, text, size) <= right - x {
        u.serif(text, x, r.y + 33., size, IVORY);
    } else {
        u.typefit(text, x, r.y + 33., right - x, 14.5, IVORY);
    }
    rule(u, x, r.y + 41., right - x, HAIRLINE);
}

fn checklist(u: Layout, r: Rect, marks: u8) {
    let span = r.w / 3.;
    for (i, role) in [RaiderRole::Cutter, RaiderRole::Lancer, RaiderRole::Sapper]
        .into_iter()
        .enumerate()
    {
        let x = r.x + span * i as f32 + 3.;
        let y = r.center().y;
        let done = marks & role.patrol_bit() != 0;
        let tint = if done { GUARDING } else { IVORY };
        if done {
            u.line(vec2(x - 3., y), vec2(x - 1., y + 2.5), 1.5, tint);
            u.line(vec2(x - 1., y + 2.5), vec2(x + 4., y - 3.), 1.5, tint);
        } else {
            polygon(u, vec2(x, y), 4, 3.4, 0., SILK);
            polygon(u, vec2(x, y), 4, 1.7, 0., INK);
        }
        u.typefit(role.name(), x + 6., y + 4., span - 10., 11.6, tint);
    }
}

pub(super) fn draw(
    g: HudLayout,
    h: &Hero,
    interactive: bool,
    guiding: bool,
    out: &mut HudEvent,
) -> bool {
    let Some(step) = leg(h.quest) else {
        return false;
    };
    if tracks_quay(h) || tracks_vault(h) {
        return false;
    }
    let u = g.u;
    let r = g.quest;
    let interactive = interactive && !dialogue_active();
    let (label, action) = route_text(h, step, guiding);
    let turn_in = matches!(h.quest, Quest::Return | Quest::Claim);
    let header = Rect::new(r.x, r.y, r.w, 42.);
    let hover = interactive && u.hit(header);
    wash(
        u,
        Rect::new(r.x - 1., 0., u.w - r.x + 1., r.bottom() - 3.),
        53.,
        28.,
        Color::new(0.026, 0.061, 0.062, 0.96),
    );
    let counter;
    let title = if let Quest::Hunt(n) = h.quest {
        counter = format!("{}   {} / 3", step.objective, n.min(3));
        &counter
    } else {
        step.objective
    };
    heading(u, r, step, title, hover, turn_in);
    if hover && u.clicked(header) {
        open_log(out);
    }

    let marks = matches!(h.quest, Quest::Hunt(_))
        .then_some(h.patrol_marks)
        .flatten();
    let detail = if marks.is_some() {
        72.
    } else if matches!(action, Some(GuideAction::Talk)) && turn_in {
        105.
    } else {
        117.
    };
    let btn = Rect::new(r.x, r.y + 43., detail, 30.);
    let hot = interactive && action.is_some() && u.hit(btn);
    let tone = if hot {
        IVORY
    } else if turn_in || guiding {
        GUARDING
    } else {
        SILK
    };
    let y = btn.center().y;
    let dist = (h.at.distance(waypoint(h, step)) / 24.).round() as i32;
    if let Some(cmd) = action {
        let key = if matches!(cmd, GuideAction::Talk) {
            "E"
        } else {
            "P"
        };
        if hot {
            u.fill(btn, opacity(INK_LIGHT, 0.84));
        }
        let stamp = Rect::new(r.x + 1., y - 10., 20., 20.);
        u.fill(stamp, tone);
        centered(u, key, stamp.center().x, y + 4.5, 13., INK);
        let distance;
        let text = if matches!(cmd, GuideAction::Route(_)) && marks.is_none() {
            distance = format!("Guide   {dist} m");
            &distance
        } else if matches!(cmd, GuideAction::Stop) && marks.is_some() {
            distance = format!("Stop {dist}m");
            if u.text_w(&distance, 12.5) <= btn.w - 28. {
                &distance
            } else {
                label
            }
        } else {
            label
        };
        u.typefit(text, stamp.right() + 6., y + 4.5, btn.w - 28., 12.5, tone);
        if hot && u.clicked(btn) || interactive && key == "P" && is_key_pressed(KeyCode::P) {
            match cmd {
                GuideAction::Talk => out.action |= TALK,
                _ => out.guide = Some(cmd),
            }
        }
    } else {
        u.typefit(label, btn.x + 1., y + 4., btn.w - 3., 12., GUARDING);
    }

    if let Some(bits) = marks {
        checklist(
            u,
            Rect::new(btn.right(), btn.y, r.right() - btn.right(), btn.h),
            bits,
        );
    } else {
        let info = if h.quest == Quest::Claim
            && h.at.distance(CAMP) < 290.
            && let Some(t) = h.warden_result
        {
            format!(
                "{}  {}",
                lantern_vale::companion::warden_grade(t),
                challenge::time(t)
            )
        } else if guiding {
            format!("{dist} m left")
        } else if matches!(action, Some(GuideAction::Talk)) && turn_in {
            if h.quest == Quest::Return {
                "40 silver · 115 XP".into()
            } else {
                "80 silver · 180 XP".into()
            }
        } else if matches!(action, Some(GuideAction::Talk)) {
            "WASD   Move".into()
        } else {
            step.place.into()
        };
        let available = r.right() - btn.right() - 3.;
        let size = if u.text_w(&info, 12.) <= available {
            12.
        } else {
            11.
        };
        let width = u.text_w(&info, size);
        if width <= available {
            u.text(&info, r.right() - width, y + 4., size, SOFT);
        } else {
            u.typefit(&info, btn.right() + 3., y + 4., available, size, SOFT);
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::{
        navigation,
        world::{School, World},
    };
    #[test]
    fn named_stages_route_past_respawns_and_legacy_runs_keep_their_staging_area() {
        let mut w = World::new();
        let id = w.join("Lan", School::JadeBlade).unwrap();
        w.start_adventure(id);
        let mut h = w.view(id).heroes.remove(0);
        h.quest = Quest::Hunt(0);
        h.patrol_marks = Some(0);
        assert_eq!(departure(&h), Some(RAIDER_OUTSKIRT));
        for mask in 0_u8..7 {
            h.patrol_marks = Some(mask);
            h.quest = Quest::Hunt(mask.count_ones() as u8);
            let step = leg(h.quest).unwrap();
            h.at = RAIDER_OUTSKIRT;
            let goal = waypoint(&h, step);
            assert!(h.patrol_remaining().any(|role| role.patrol_home() == goal));
            assert!(navigation::plan(h.at, goal).is_some());
            assert_eq!(tracked_destination(&h), Some(goal));
            assert!(matches!(route_text(&h,step,false).1,Some(GuideAction::Route(at)) if at==goal));
            h.at = goal;
            assert!(route_text(&h, step, false).1.is_none());
            assert!(matches!(
                route_text(&h, step, true).1,
                Some(GuideAction::Stop)
            ));
        }
        h.patrol_marks = None;
        assert_eq!(waypoint(&h, leg(h.quest).unwrap()), RAIDER_OUTSKIRT);
    }

    #[test]
    fn market_interactions_never_show_lins_talk_button_in_the_shared_radius() {
        let mut w = World::new();
        let id = w.join("Lan", School::JadeBlade).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        for point in [lantern_vale::guild::BOARD_WALKUP, Point::new(542., 706.)] {
            h.at = point;
            assert!(h.at.distance(ELDER) <= 75.);
            for stage in [Quest::Unstarted, Quest::Return, Quest::Claim] {
                h.quest = stage;
                assert!(matches!(
                    route_text(&h, leg(stage).unwrap(), false).1,
                    Some(GuideAction::Route(_))
                ));
            }
            h.quest = Quest::Hunt(0);
            assert!(departure(&h).is_none());
        }
    }

    #[test]
    fn every_opening_leg_uses_a_walkable_and_reachable_staging_point() {
        let stages = [
            Quest::Unstarted,
            Quest::Hunt(0),
            Quest::Return,
            Quest::Trial,
            Quest::Claim,
        ];
        for (i, stage) in stages.into_iter().enumerate() {
            let p = leg(stage).unwrap();
            assert!(world::walkable(p.goal));
            let start = if i == 0 {
                world::CHAPTER_START
            } else {
                leg(stages[i - 1]).unwrap().goal
            };
            assert!(navigation::plan(start, p.goal).is_some(), "{stage:?}");
            if p.talk {
                assert!(p.goal.distance(ELDER) <= 75.);
            }
        }
        assert!(leg(Quest::Complete).is_none());
    }
    #[test]
    fn the_guide_never_accepts_a_quest_without_an_explicit_talk_request() {
        let mut w = World::new();
        let id = w.join("Lan", School::JadeBlade).unwrap();
        w.start_adventure(id);
        let mut h = w.view(id).heroes.remove(0);
        let route = leg(h.quest).unwrap();
        assert!(matches!(
            route_text(&h, route, false).1,
            Some(super::super::super::GuideAction::Talk)
        ));
        h.at = Point::new(250., 540.);
        assert!(matches!(
            route_text(&h, route, false).1,
            Some(super::super::super::GuideAction::Route(_))
        ));
        assert!(matches!(
            route_text(&h, route, true).1,
            Some(super::super::super::GuideAction::Stop)
        ));
    }
}
