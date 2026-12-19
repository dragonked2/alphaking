//! Foot navigation and the waygate register are intentionally separate from
//! activation. This screen never sends an interaction or changes world state.
use super::{BRASS, DULL, Intent, JADE, KEY, Layout, PAPER, SOOT, diamond, player_pin, project};
use lantern_vale::{
    navigation::{clear_path, plan},
    waygate::GATES,
    world::{Hero, Point, View},
};
use macroquad::prelude::*;
use std::cell::{Cell, RefCell};

const ROAD: Color = Color::new(0.91, 0.79, 0.52, 1.);
const LOCKED: Color = Color::new(0.86, 0.67, 0.47, 1.);
const GATE_NUMBERS: [&str; GATES.len()] = ["01", "02", "03", "04"];

struct Routes {
    from: Point,
    paths: [Option<Vec<Point>>; GATES.len()],
}

impl Routes {
    fn new(from: Point) -> Self {
        Self {
            from,
            paths: GATES.map(|gate| plan(from, gate.at)),
        }
    }

    fn distance(&self, i: usize, from: Point) -> Option<f32> {
        let path = self.paths[i].as_ref()?;
        let mut last = from;
        Some(
            path.iter()
                .map(|&point| {
                    let edge = last.distance(point);
                    last = point;
                    edge
                })
                .sum(),
        )
    }

    fn nearest(&self, from: Point) -> Option<usize> {
        (0..GATES.len())
            .filter_map(|i| Some((i, self.distance(i, from)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    fn valid_from(&self, from: Point) -> bool {
        self.from == from
            || (self.from.distance(from) <= 10.
                && self.paths.iter().all(|p| {
                    p.as_ref()
                        .and_then(|p| p.first())
                        .is_some_and(|&to| clear_path(from, to))
                }))
    }
}

thread_local! {
    static OPEN: Cell<bool> = const { Cell::new(false) };
    static SELECTED: Cell<Option<usize>> = const { Cell::new(None) };
    static ROUTES: RefCell<Option<Routes>> = const { RefCell::new(None) };
}

pub(super) fn is_open() -> bool {
    OPEN.get()
}
pub(super) fn open() {
    OPEN.set(true);
}
pub(super) fn reset() {
    OPEN.set(false);
    SELECTED.set(None);
    ROUTES.with_borrow_mut(|routes| *routes = None);
}

fn step_selection(current: usize, step: isize) -> usize {
    (current as isize + step).rem_euclid(GATES.len() as isize) as usize
}

fn route(u: Layout, chart: Rect, from: Point, way: &[Point]) {
    let mut from = project(chart, from);
    for &point in way {
        let to = project(chart, point);
        u.line(from, to, 4., SOOT);
        u.line(from, to, 2., ROAD);
        u.circle(to.x, to.y, 2.1, ROAD);
        from = to;
    }
}

fn gate_pin(u: Layout, at: Vec2, id: usize, selected: bool, destination: bool, open: bool) {
    let color = if open { JADE } else { LOCKED };
    if selected || destination {
        u.circle(at.x, at.y, 15., KEY);
        diamond(u, at, 13., if selected { ROAD } else { color });
    }
    u.circle(at.x, at.y, 10., SOOT);
    let number = GATE_NUMBERS[id];
    u.text(
        number,
        at.x - u.text_w(number, 10.) * 0.5,
        at.y + 3.3,
        10.,
        if selected { PAPER } else { color },
    );
}

pub(super) fn draw(
    u: Layout,
    panel: Rect,
    map: Rect,
    side: Rect,
    hero: Option<&Hero>,
    view: Option<&View>,
) -> Intent {
    ROUTES.with_borrow_mut(|cached| {
        if let Some(h) = hero {
            if cached.as_ref().is_none_or(|r| !r.valid_from(h.at)) {
                *cached = Some(Routes::new(h.at));
            }
        } else {
            *cached = None;
        }
    });
    let intent = ROUTES
        .with_borrow(|routes| draw_register(u, panel, map, side, hero, view, routes.as_ref()));
    // Drop the route cache borrow before clearing selection/cache on close.
    if matches!(intent, Intent::Navigate(_)) {
        super::reset_selection();
    }
    intent
}

fn draw_register(
    u: Layout,
    panel: Rect,
    map: Rect,
    side: Rect,
    hero: Option<&Hero>,
    view: Option<&View>,
    routes: Option<&Routes>,
) -> Intent {
    let nearest = hero.zip(routes).and_then(|(h, r)| r.nearest(h.at));
    let mut selected = SELECTED.get().or(nearest).unwrap_or(0);
    let back_tab = is_key_pressed(KeyCode::Tab)
        && (is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift));
    let next = if is_key_pressed(KeyCode::Home) {
        nearest
    } else if is_key_pressed(KeyCode::Up) || back_tab {
        Some(step_selection(selected, -1))
    } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Tab) {
        Some(step_selection(selected, 1))
    } else {
        None
    };
    if let Some(next) = next {
        selected = next;
        SELECTED.set(Some(next));
    }

    for (i, gate) in GATES.iter().enumerate() {
        let p = project(map, gate.at);
        if u.clicked(Rect::new(p.x - 12., p.y - 12., 24., 24.)) {
            selected = i;
            SELECTED.set(Some(i));
        }
    }

    u.frame(side, SOOT);
    let left = side.x + 11.;
    let width = side.w - 22.;
    u.text("WAYGATE REGISTER", left, side.y + 24., 11., BRASS);
    let closest = Rect::new(side.right() - 119., side.y + 6., 106., 25.);
    u.text(
        "Nearest  [Home]",
        closest.x + 5.,
        side.y + 24.,
        11.,
        if nearest.is_some() && u.hit(closest) {
            PAPER
        } else {
            DULL
        },
    );
    if u.clicked(closest)
        && let Some(i) = nearest
    {
        selected = i;
        SELECTED.set(Some(i));
    }

    for (i, gate) in GATES.iter().enumerate() {
        let r = Rect::new(left, side.y + 38. + i as f32 * 46., width, 41.);
        let hot = u.hit(r);
        let active = selected == i;
        u.frame(
            r,
            if active || hot {
                KEY
            } else {
                Color::new(0.12, 0.17, 0.15, 1.)
            },
        );
        if active {
            u.fill(Rect::new(r.x, r.y, 3., r.h), ROAD);
        }
        u.text(GATE_NUMBERS[i], r.x + 10., r.y + 16., 11., BRASS);
        u.typefit(gate.label, r.x + 31., r.y + 17., width - 45., 14., PAPER);
        let (state, color) = match hero {
            Some(h) if gate.unlocked(h) => ("OPEN", JADE),
            Some(_) => ("LOCKED", LOCKED),
            None => ("UNVERIFIED", DULL),
        };
        u.text(state, r.x + 31., r.y + 32., 10., color);
        if Some(i) == nearest {
            let t = "NEAREST ON FOOT";
            u.text(t, r.right() - u.text_w(t, 9.) - 9., r.y + 32., 9., DULL);
        }
        if u.clicked(r) {
            selected = i;
            SELECTED.set(Some(i));
        }
    }

    let gate = &GATES[selected];
    let destination = &GATES[gate.destination];
    let details = side.y + 232.;
    u.rule(left, details, width);
    u.text("ARRIVES AT", left, details + 22., 11., BRASS);
    u.typefit(destination.label, left, details + 47., width, 21., PAPER);
    let note = match hero {
        Some(h) => gate
            .lock_reason(h)
            .unwrap_or("This route is unlocked in both directions."),
        None => gate.requirement,
    };
    u.two_lines(note, left, details + 72., width, 12., DULL);
    let distance = hero
        .zip(routes)
        .and_then(|(h, r)| r.distance(selected, h.at));
    let status = match distance {
        Some(d) => format!("{d:.0} units on foot"),
        None if hero.is_some() => "No clear route on foot".to_owned(),
        None => "Enter the valley to chart a route".to_owned(),
    };
    u.typefit(&status, left, details + 119., width, 12., ROAD);
    u.typefit(
        "Press E at an open gate to cross.",
        left,
        details + 142.,
        width,
        12.,
        DULL,
    );
    let walk = Rect::new(left, side.bottom() - 48., width, 34.);
    if u.cmd(walk, "Walk to gate", "ENTER", false, distance.is_some())
        || (distance.is_some() && is_key_pressed(KeyCode::Enter))
    {
        return Intent::Navigate(gate.at);
    }

    if let Some((h, r)) = hero.zip(routes)
        && let Some(path) = r.paths[selected].as_deref()
    {
        route(u, map, h.at, path);
    }
    if let Some(v) = view {
        for h in v.heroes.iter().filter(|h| h.id != v.own) {
            let p = project(map, h.at);
            u.circle(p.x, p.y, 3.5, JADE);
        }
    }
    for (i, g) in GATES.iter().enumerate() {
        gate_pin(
            u,
            project(map, g.at),
            i,
            i == selected,
            i == gate.destination,
            hero.is_some_and(|h| g.unlocked(h)),
        );
    }
    if let Some(h) = hero {
        player_pin(u, map, h);
    }

    let footer = map.bottom() + 23.;
    let x = panel.x + 28.;
    for (offset, color, label) in [
        (0., ROAD, "Foot route"),
        (122., JADE, "Open gate"),
        (244., LOCKED, "Locked gate"),
    ] {
        diamond(u, vec2(x + offset, footer - 3.), 4.5, color);
        u.text(label, x + offset + 12., footer + 1., 12., DULL);
    }
    u.text(
        "Tab / Arrows: select a gate",
        x + 370.,
        footer + 1.,
        12.,
        DULL,
    );
    Intent::None
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{self, BRIDGE_Z, RIVER_LEFT, RIVER_RIGHT, SPAWN};

    #[test]
    fn nearest_gate_resolves_to_shortest_walk_and_destinations_are_reachable() {
        let routes = Routes::new(SPAWN);
        assert_eq!(routes.nearest(SPAWN), Some(0));
        for (i, gate) in GATES.iter().enumerate() {
            let path = routes.paths[i].as_ref().expect(gate.label);
            assert_eq!(path.last(), Some(&gate.at));
            assert!(world::walkable(gate.at));
            let mut last = SPAWN;
            for next in path {
                assert!(clear_path(last, *next));
                last = *next;
            }
            assert!(routes.distance(i, SPAWN).unwrap() >= SPAWN.distance(gate.at) - 0.01);
        }
    }

    #[test]
    fn walking_to_east_gate_crosses_the_bridge_not_the_river() {
        let start = Point::new(RIVER_LEFT - 20., 400.);
        let routes = Routes::new(start);
        let path = routes.paths[1].as_ref().unwrap();
        let cross_z = std::iter::once(&start)
            .chain(path)
            .zip(path)
            .find_map(|(from, to)| {
                let mid = (RIVER_LEFT + RIVER_RIGHT) * 0.5;
                (from.x <= mid && mid < to.x)
                    .then(|| from.z + (to.z - from.z) * (mid - from.x) / (to.x - from.x))
            })
            .unwrap();
        assert!((cross_z - BRIDGE_Z).abs() <= 45.);
    }

    #[test]
    fn keyboard_focus_wraps_in_both_directions() {
        assert_eq!(step_selection(0, -1), GATES.len() - 1);
        assert_eq!(step_selection(GATES.len() - 1, 1), 0);
    }
}
