//! Live hunt sheet. The green trace is the same pathfinder used by the client.
//! The amber dots form the animal's patrol, not an invented prediction.
use super::*;
use crate::ui::{MID, hud::hunt, shell};
use lantern_vale::{navigation, wild};
use std::cell::RefCell;

const MINT: Color = Color::new(0.56, 0.92, 0.78, 1.);
const GOLD: Color = Color::new(1., 0.79, 0.44, 1.);

/// All six patrol points are within interaction range of this walkable
/// clearing. An intercept is more useful than chasing the last sighting.
fn clearing() -> Point {
    let n = wild::ROUTE.len() as f32;
    let (x, z) = wild::ROUTE
        .iter()
        .fold((0., 0.), |(x, z), p| (x + p.x, z + p.z));
    Point::new(x / n, z / n)
}

fn destination(h: &Hero, f: &world::Foe) -> Option<Point> {
    if f.hp == 0 || h.wild_joined || wild::can_join(h, f) {
        return None;
    }
    let center = clearing();
    Some(if f.at.distance(center) > wild::JOIN_RADIUS {
        f.at
    } else {
        center
    })
}

type Route = (Point, Point, Option<Vec<Point>>);
thread_local! { static PATH: RefCell<Option<Route>> = const { RefCell::new(None) }; }

fn trace(u: Layout, r: Rect, start: Point, end: Point) -> bool {
    PATH.with(|cache| {
        let mut route = cache.borrow_mut();
        if route
            .as_ref()
            .is_none_or(|(a, b, _)| *a != start || *b != end)
        {
            *route = Some((start, end, navigation::plan(start, end)));
        }
        let Some((_, _, Some(steps))) = route.as_ref() else {
            return false;
        };
        let mut p = project(r, start);
        for step in steps {
            let q = project(r, *step);
            u.line(p, q, 4.2, SOOT);
            u.line(p, q, 2., MINT);
            p = q;
        }
        diamond(u, p, 5., MINT);
        true
    })
}

fn circuit(u: Layout, r: Rect, f: &world::Foe) {
    let mut prev = project(r, wild::ROUTE[wild::ROUTE.len() - 1]);
    for at in wild::ROUTE {
        let point = project(r, at);
        u.line(prev, point, 3.2, SOOT);
        u.line(prev, point, 1.4, GOLD);
        diamond(u, point, 3., GOLD);
        prev = point;
    }
    if f.hp > 0 {
        let p = project(r, f.at);
        u.circle(p.x, p.y, 8., SOOT);
        hunt::crest(u, p, 0.54, GOLD);
    }
}

fn sheet(w: f32, h: f32) -> (Layout, Rect, Rect, Rect) {
    let k = (w / 838.).min(h / 470.).clamp(0.27, 1.84);
    let u = Layout {
        k,
        w: w / k,
        h: h / k,
    };
    let frame = u.fit(812., 448.);
    let chart = Rect::new(frame.x + 19., frame.y + 69., 480., 320.);
    let notes = Rect::new(
        chart.right() + 15.,
        chart.y,
        frame.right() - chart.right() - 34.,
        chart.h,
    );
    (u, frame, chart, notes)
}

pub(super) fn draw(h: &Hero, f: &world::Foe, v: &View) -> Intent {
    let (u, frame, r, s) = sheet(screen_width().max(320.), screen_height().max(220.));
    draw_rectangle(
        0.,
        0.,
        screen_width(),
        screen_height(),
        Color::new(0.02, 0.03, 0.025, 0.69),
    );
    shell::panel(u, frame);
    let mut close = false;
    hunt::crest(u, vec2(frame.x + 36., frame.y + 35.), 1.2, GOLD);
    u.serif(wild::NAME, frame.x + 65., frame.y + 45., 28., PAPER);
    let exit = Rect::new(frame.right() - 151., frame.y + 17., 132., 35.);
    let home = Rect::new(exit.x - 196., exit.y, 188., exit.h);
    if shell::button(u, home, "Landmarks", "HOME", false, true) || is_key_pressed(KeyCode::Home) {
        reset_selection();
        return Intent::None;
    }
    if shell::button(u, exit, "Close", "ESC", false, true) {
        reset_selection();
        close = true;
    }
    chart(u, r);
    let highlands = project(r, Point::new(712., 95.));
    let name = "HIGHLAND SPRINGS";
    let nw = u.text_w(name, 12.);
    u.fill(
        Rect::new(highlands.x - nw * 0.5 - 4., highlands.y - 12., nw + 8., 17.),
        SOOT,
    );
    u.text(name, highlands.x - nw * 0.5, highlands.y, 12., GOLD);
    u.line(
        vec2(highlands.x + nw * 0.5 + 4., highlands.y - 4.),
        project(r, wild::ROUTE[5]),
        1.,
        GOLD,
    );
    let route = destination(h, f).filter(|p| trace(u, r, h.at, *p));
    circuit(u, r, f);
    for member in v.heroes.iter().filter(|p| p.id != h.id && p.wild_joined) {
        let p = project(r, member.at);
        diamond(u, p, 4., PAPER);
    }
    let at = project(r, h.at);
    u.circle(at.x, at.y, 5.4, SOOT);
    u.circle(at.x, at.y, 3.8, PAPER);
    for (i, (label, tint)) in [("You", PAPER), ("Walk", MINT), ("Patrol", GOLD)]
        .into_iter()
        .enumerate()
    {
        let x = r.x + 7. + i as f32 * 117.;
        diamond(u, vec2(x, r.bottom() + 26.), 4., tint);
        u.text(label, x + 12., r.bottom() + 31., 14., DULL);
    }
    u.fill(s, MID);
    let x = s.x + 14.;
    let w = s.w - 28.;
    let y = s.y;
    let alive = f.hp > 0;
    let label = if !alive {
        "Hunt ended"
    } else if h.wild_joined {
        "You joined"
    } else if f.wild_engaged {
        "In combat"
    } else {
        "On patrol"
    };
    u.serif(label, x, y + 29., 21., GOLD);
    let health = if alive {
        format!("{}/{} HP", f.hp, f.max_hp)
    } else {
        hunt::returns(f)
    };
    u.text(&health, x + w - u.text_w(&health, 14.), y + 28., 14., PAPER);
    u.fill(Rect::new(x, y + 41., w, 5.), SOOT);
    u.fill(
        Rect::new(
            x,
            y + 41.,
            w * f32::from(f.hp) / f32::from(f.max_hp.max(1)),
            5.,
        ),
        RED_HP,
    );
    let group = v.heroes.iter().filter(|p| p.wild_joined).count();
    let count = if group == 1 { "hunter" } else { "hunters" };
    let range = if alive {
        format!(
            "{:.0} units away   ·   {group} {count}",
            h.at.distance(f.at)
        )
    } else {
        "Patrol suspended".into()
    };
    u.typefit(&range, x, y + 72., w, 15., PAPER);
    u.typefit(&hunt::credit(h, f), x, y + 98., w, 14., MINT);
    u.rule(x, y + 114., w);
    u.typefit(&hunt::reward(h), x, y + 141., w, 16., GOLD);
    u.typefit(
        if h.storm_pearl() {
            "Later wins add no HP."
        } else {
            "First win. Stay within 240."
        },
        x,
        y + 164.,
        w,
        14.,
        DULL,
    );
    u.rule(x, y + 181., w);
    for (i, tip) in [
        "Charge: step out of the lane.",
        "Ring: move in or beyond.",
        "Third hit stops the cast.",
    ]
    .into_iter()
    .enumerate()
    {
        u.typefit(tip, x, y + 206. + i as f32 * 22., w, 14., PAPER);
    }
    let action = if !alive {
        "Waiting for patrol"
    } else if h.wild_joined {
        "Already hunting"
    } else if wild::can_join(h, f) {
        "In range   ·   E in world"
    } else if route.is_some() {
        "Walk to hunt"
    } else {
        "Route unavailable"
    };
    let walk = shell::button(
        u,
        Rect::new(x, s.bottom() - 54., w, 40.),
        action,
        if route.is_some() { "ENTER" } else { "" },
        true,
        route.is_some(),
    );
    u.typefit(
        if h.wild_joined {
            "Stay in sight of the stag."
        } else if alive {
            "Walk only. Press E to join."
        } else {
            "Returns on the same patrol."
        },
        s.x + 3.,
        s.bottom() + 31.,
        s.w,
        14.,
        MINT,
    );
    if close {
        return Intent::Close;
    }
    if let Some(goal) = route
        && (walk || is_key_pressed(KeyCode::Enter))
    {
        reset_selection();
        return Intent::Navigate(goal);
    }
    Intent::None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn intercept_reaches_every_patrol_leg_without_a_forced_join() {
        let stand = clearing();
        assert!(world::walkable(stand));
        for p in wild::ROUTE {
            assert!(stand.distance(p) <= wild::JOIN_RADIUS);
            assert!(navigation::clear_path(stand, p));
        }
        for start in [world::CHAPTER_START, world::CAMP, world::GATE_WALKUP] {
            let path = navigation::plan(start, stand).unwrap();
            assert_eq!(path.last(), Some(&stand));
        }
    }
    #[test]
    fn hunt_sheet_fits_small_and_wide_windows() {
        for (w, h) in [(320., 220.), (640., 360.), (1280., 720.), (3440., 1440.)] {
            let (u, frame, map, info) = sheet(w, h);
            let f = u.bounds(frame);
            assert!(f.x >= 0. && f.y >= 0. && f.right() <= w && f.bottom() <= h);
            assert!(!map.overlaps(&info));
            assert!(info.right() < frame.right() && info.bottom() + 34. < frame.bottom());
            if w >= 640. {
                assert!(14. * u.k >= 10.);
            }
        }
    }
}
