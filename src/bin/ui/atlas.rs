mod patrol;
mod waygates;
use super::{
    BRASS, DULL, Intent, JADE, KEY, Layout, PAPER, RED_HP, SOOT, banner, card, objective,
    tracked_destination, tracks_quay, tracks_vault,
};
use lantern_vale::city;
use lantern_vale::expedition::{self, Expedition};
use lantern_vale::post::{Delivery, Post};
use lantern_vale::vault;
use lantern_vale::works::{BENCH, NODES, Resource};
use lantern_vale::world::{self, Hero, Point, Quest, View};
use macroquad::prelude::*;
use std::cell::Cell;

const CHART: Color = Color::new(0.19, 0.26, 0.20, 1.);
const RIVER: Color = Color::new(0.22, 0.43, 0.46, 1.);
const TOPO: Color = Color::new(0.69, 0.72, 0.51, 0.26);
const STONE: Color = Color::new(0.55, 0.58, 0.52, 1.);

#[derive(Clone, Copy)]
struct Landmark {
    label: &'static str,
    note: &'static str,
    point: Point,
}
const WINDGLASS_INDEX: usize = 5;
const QUAY_INDEX: usize = 6;
const VAULT_INDEX: usize = 7;
const LANDMARKS: [Landmark; 9] = [
    Landmark {
        label: "Western Shrine",
        note: "Speak to Elder Lin to start The Lantern Oath or return with news.",
        point: world::ELDER,
    },
    Landmark {
        label: "Jade Pass",
        note: "Follow the market street east. Merchant Wen sells trail tonics near the gate.",
        point: world::GATE_WALKUP,
    },
    Landmark {
        label: "Reed Bridge",
        note: "Cross here to reach the eastern side of the valley.",
        point: Point::new(
            (world::RIVER_LEFT + world::RIVER_RIGHT) * 0.5,
            world::BRIDGE_Z,
        ),
    },
    Landmark {
        label: "Reed Raider road",
        note: "Reed Raiders patrol the eastern road and approaches to camp.",
        point: objective(Quest::Hunt(0)),
    },
    Landmark {
        label: "Iron Warden Camp",
        note: "The Warden telegraphs each major attack. Watch the ground and dodge clear.",
        point: world::CAMP,
    },
    Landmark {
        label: "Windglass Observatory",
        note: "Cross Reed Bridge, then head southeast. Suyin welcomes Lantern Keepers.",
        point: expedition::KEEPER,
    },
    Landmark {
        label: "Moonwater Quay",
        note: "South of Reed Bridge. Talk to Lian about the harbor ledger.",
        point: city::STEWARD,
    },
    Landmark {
        label: "Lantern Vault",
        note: "A ruin north of the Western Shrine. Finish Windglass to enter the trial.",
        point: vault::KEEPER,
    },
    Landmark {
        label: "Silverpass Lookout",
        note: "South of Reed Road. Follow the spur to the valley court.",
        point: world::SILVERPASS_LOOKOUT,
    },
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum RoadRoute {
    Collect,
    Deliver,
    WestSkiff,
    EastSkiff,
    Bridge,
}

impl RoadRoute {
    pub(super) fn point(self) -> Option<Point> {
        use lantern_vale::road_event::*;
        match self {
            Self::Collect => Some(WEST_DEPOT),
            Self::Deliver => Some(EAST_DEPOT),
            Self::WestSkiff => Some(WEST_SKIFF),
            Self::EastSkiff => Some(EAST_SKIFF),
            Self::Bridge => None,
        }
    }

    fn details(self) -> (&'static str, &'static str) {
        match self {
            Self::Collect => (
                "West depot",
                "Press E to take one bundle. Three deliveries reopen the skiff.",
            ),
            Self::Deliver => (
                "East depot",
                "Cross Reed Bridge. Press E at the depot to hand over your bundle.",
            ),
            Self::WestSkiff => (
                "West skiff",
                "Press E at the landing to travel east while the service is open.",
            ),
            Self::EastSkiff => (
                "East skiff",
                "Press E at the landing to travel west while the service is open.",
            ),
            Self::Bridge => ("Reed Bridge", "The footbridge is always open."),
        }
    }
}

pub(super) fn select_road(route: RoadRoute) {
    reset_selection();
    ROAD.set(Some(route));
    OPENING.set(true);
}

thread_local! {
    static HUNT: Cell<bool> = const { Cell::new(false) };
    static ROAD: Cell<Option<RoadRoute>> = const { Cell::new(None) };
    static OPENING: Cell<bool> = const { Cell::new(false) };
    static SELECTED: Cell<Option<usize>> = const { Cell::new(None) };
    static RECIPIENT: Cell<Option<Delivery>> = const { Cell::new(None) };
}
pub(super) fn select_hunt() {
    reset_selection();
    HUNT.set(true);
    OPENING.set(true);
}

pub(super) fn reset_selection() {
    waygates::reset();
    HUNT.set(false);
    SELECTED.set(None);
    RECIPIENT.set(None);
    ROAD.set(None);
}

pub(super) fn select_recipient(to: Delivery) {
    reset_selection();
    RECIPIENT.set(Some(to));
}

pub(super) fn select_quay() {
    reset_selection();
    SELECTED.set(Some(QUAY_INDEX));
}

pub(super) fn select_vault() {
    reset_selection();
    SELECTED.set(Some(VAULT_INDEX));
}

fn panel(u: Layout) -> (Rect, Rect, Rect) {
    let frame = u.fit(1010., 629.);
    let main_width = frame.w - 298.;
    let height = (main_width / (world::WIDTH / world::DEPTH)).min(frame.h - 170.);
    (
        frame,
        Rect::new(frame.x + 23., frame.y + 114., main_width, height),
        Rect::new(
            frame.x + 38. + main_width,
            frame.y + 114.,
            frame.w - main_width - 60.,
            height,
        ),
    )
}

const LANDMARK_TOP: f32 = 35.;
const LANDMARK_STEP: f32 = 29.;
const LANDMARK_HEIGHT: f32 = 26.;

fn landmark_row(side: Rect, x: f32, w: f32, i: usize) -> Rect {
    Rect::new(
        x,
        side.y + LANDMARK_TOP + i as f32 * LANDMARK_STEP,
        w,
        LANDMARK_HEIGHT,
    )
}

fn detail_offset(count: usize) -> f32 {
    LANDMARK_TOP + count as f32 * LANDMARK_STEP + 8.
}

fn project(r: Rect, at: Point) -> Vec2 {
    vec2(
        r.x + (at.x / world::WIDTH).clamp(0., 1.) * r.w,
        r.y + (at.z / world::DEPTH).clamp(0., 1.) * r.h,
    )
}

fn diamond(u: Layout, p: Vec2, radius: f32, color: Color) {
    draw_poly(p.x * u.k, p.y * u.k, 4, radius * u.k, 0., color);
}

fn city_chart(u: Layout, r: Rect) {
    let a = project(r, Point::new(city::WIDTH_X.0, city::DEPTH_Z.0));
    let b = project(r, Point::new(city::WIDTH_X.1, city::DEPTH_Z.1));
    let floor = Rect::new(a.x, a.y, b.x - a.x, b.y - a.y);
    u.fill(floor, Color::new(0.23, 0.31, 0.29, 1.));
    let dock = project(r, city::DOCK);
    let river_edge = project(r, Point::new(world::RIVER_RIGHT, city::DOCK.z));
    u.fill(
        Rect::new(river_edge.x, dock.y - 8., dock.x - river_edge.x + 7., 16.),
        Color::new(0.50, 0.41, 0.29, 1.),
    );
    let entry = project(r, city::ENTRY);
    let plaza = project(r, city::STEWARD);
    let from = project(r, Point::new(city::ENTRY.x, world::BRIDGE_Z));
    let turn = project(r, Point::new(city::STEWARD.x, city::DOCK.z));
    let quay = Color::new(0.71, 0.60, 0.42, 1.);
    for (a, b) in [(from, entry), (entry, plaza), (plaza, turn), (turn, dock)] {
        u.line(a, b, 1.4, quay);
    }
    for (i, &(x, z, w, d)) in city::BUILDINGS.iter().enumerate() {
        let p = project(r, Point::new(x - w * 0.5, z - d * 0.5));
        let q = project(r, Point::new(x + w * 0.5, z + d * 0.5));
        let roof = if i % 2 == 0 {
            Color::new(0.69, 0.49, 0.36, 1.)
        } else {
            Color::new(0.42, 0.57, 0.54, 1.)
        };
        u.fill(Rect::new(p.x, p.y, q.x - p.x, q.y - p.y), roof);
        let m = (p + q) * 0.5;
        u.line(vec2(p.x + 2., m.y), vec2(q.x - 2., m.y), 1., CHART);
    }
    let title = "MOONWATER QUAY";
    let width = u.text_w(title, 12.);
    u.fill(
        Rect::new(
            (floor.x + floor.w * 0.5) - width * 0.5 - 4.,
            floor.bottom() - 13.,
            width + 8.,
            15.,
        ),
        CHART,
    );
    u.text(
        title,
        floor.x + (floor.w - width) * 0.5,
        floor.bottom() - 1.,
        12.,
        PAPER,
    );
}
fn vault_chart(u: Layout, r: Rect) {
    let color = Color::new(0.69, 0.59, 0.43, 1.);
    let p = project(r, Point::new(115., 98.));
    let q = project(r, Point::new(429., 426.));
    u.fill(
        Rect::new(p.x, p.y, q.x - p.x, q.y - p.y),
        Color::new(0.30, 0.31, 0.24, 1.),
    );
    for &(x0, z0, x1, z1) in &vault::WALLS {
        let a = project(r, Point::new(x0, z0));
        let b = project(r, Point::new(x1, z1));
        u.fill(
            Rect::new(a.x, a.y, (b.x - a.x).max(1.), (b.y - a.y).max(1.)),
            color,
        );
    }
    u.text("LANTERN VAULT", p.x + 8., p.y + 21., 12., PAPER);
}
fn chart(u: Layout, r: Rect) {
    u.frame(r, CHART);
    for i in 1..8 {
        let fx = r.x + r.w * i as f32 / 8.;
        let fy = r.y + r.h * i as f32 / 8.;
        u.line(vec2(fx, r.y), vec2(fx, r.y + r.h), 1., TOPO);
        u.line(vec2(r.x, fy), vec2(r.x + r.w, fy), 1., TOPO);
    }
    let n = project(r, Point::new(world::RIVER_LEFT, 0.));
    let s = project(r, Point::new(world::RIVER_RIGHT, world::DEPTH));
    u.fill(Rect::new(n.x, n.y, s.x - n.x, s.y - n.y), RIVER);
    for x in [n.x, s.x] {
        u.line(vec2(x, n.y), vec2(x, s.y), 1., BLUE_EDGE);
    }
    // Draw the whole reachable bridge deck, not just its centreline. A
    // collision-valid walking route can use either side of the crossing.
    let nw = project(r, Point::new(world::RIVER_LEFT, world::BRIDGE_Z - 45.));
    let se = project(r, Point::new(world::RIVER_RIGHT, world::BRIDGE_Z + 45.));
    let deck = Rect::new(nw.x, nw.y, se.x - nw.x, se.y - nw.y);
    let deck_color = Color::new(0.31, 0.29, 0.23, 1.);
    u.fill(deck, deck_color);
    for y in [deck.y, deck.bottom()] {
        u.line(vec2(deck.x, y), vec2(deck.right(), y), 1.3, BRASS);
    }
    let west = project(r, Point::new(145., world::BRIDGE_Z));
    let east = project(r, Point::new(1700., world::BRIDGE_Z));
    u.line(west, east, 4., Color::new(0.19, 0.17, 0.12, 1.));
    u.line(west, east, 2., BRASS);
    let from = project(r, Point::new(1300., world::BRIDGE_Z));
    let to = project(r, Point::new(1300., 320.));
    u.line(from, to, 2., BRASS);
    let spur = project(r, Point::new(expedition::ENTRY.x, world::BRIDGE_Z));
    let entry = project(r, expedition::ENTRY);
    let keeper = project(r, expedition::KEEPER);
    u.line(spur, entry, 1., BRASS);
    u.line(entry, keeper, 1., BRASS);
    let west = project(
        r,
        Point::new(expedition::REGION_X.0, expedition::REGION_Z.0),
    );
    let east = project(
        r,
        Point::new(expedition::REGION_X.1, expedition::REGION_Z.1),
    );
    u.frame(
        Rect::new(west.x, west.y, east.x - west.x, east.y - west.y),
        Color::new(0.24, 0.38, 0.36, 0.6),
    );
    u.text("WINDGLASS", west.x + 10., east.y - 35., 14., PAPER);
    let lookout_path = [
        Point::new(1590., world::BRIDGE_Z),
        Point::new(1606., 749.),
        Point::new(1649., 779.),
        Point::new(1684., 807.),
        world::SILVERPASS_LOOKOUT,
    ];
    for pair in lookout_path.windows(2) {
        u.line(project(r, pair[0]), project(r, pair[1]), 1.3, BRASS);
    }
    for &(x, z, w, h) in &world::BUILDINGS {
        let p = project(r, Point::new(x - w * 0.5, z - h * 0.5));
        let q = project(r, Point::new(x + w * 0.5, z + h * 0.5));
        u.fill(Rect::new(p.x, p.y, q.x - p.x, q.y - p.y), STONE);
    }
    for counter in world::MARKET_COUNTERS {
        let p = project(
            r,
            Point::new(counter.x - counter.w * 0.5, counter.z - counter.d * 0.5),
        );
        let q = project(
            r,
            Point::new(counter.x + counter.w * 0.5, counter.z + counter.d * 0.5),
        );
        u.fill(
            Rect::new(p.x, p.y, q.x - p.x, q.y - p.y),
            Color::new(0.54, 0.44, 0.33, 1.),
        );
    }
    for sign in [-1., 1.] {
        let edge = |d| project(r, Point::new(world::GATE_X, world::GATE_Z + sign * d));
        u.line(
            edge(world::GATE_HALF_DOOR),
            edge(world::GATE_HALF_SPAN),
            6.,
            STONE,
        );
    }
    city_chart(u, r);
    vault_chart(u, r);
    let compass = vec2(r.x + r.w - 30., r.y + 36.);
    u.circle(compass.x, compass.y, 18., SOOT);
    diamond(u, compass, 9., BRASS);
    u.text("N", compass.x - 4.5, compass.y - 20., 12., PAPER);

    u.text(
        "WESTERN SHRINE",
        r.x + r.w * 0.085,
        r.y + r.h * 0.43,
        15.,
        DULL,
    );
    u.text(
        "THE REED ROAD",
        r.x + r.w * 0.52,
        r.y + r.h * 0.55,
        15.,
        DULL,
    );
    u.text("WARDEN CAMP", r.x + r.w * 0.73, r.y + r.h * 0.23, 15., DULL);
}

const BLUE_EDGE: Color = Color::new(0.43, 0.60, 0.57, 1.);
const QUEST_RING: Color = Color::new(0.91, 0.68, 0.30, 0.33);

fn player_pin(u: Layout, chart_r: Rect, h: &Hero) {
    let p = project(chart_r, h.at);
    let face = Vec2::new(h.facing.x, h.facing.z).normalize_or(Vec2::X);
    let ortho = vec2(-face.y, face.x);
    let a = p + face * 10.;
    let b = p - face * 5. + ortho * 4.2;
    let c = p - face * 5. - ortho * 4.2;
    u.circle(p.x, p.y, 8., SOOT);
    draw_triangle(a * u.k, b * u.k, c * u.k, PAPER);
}

fn objective_index(quest: Quest) -> Option<usize> {
    match quest {
        Quest::Hunt(_) => Some(3),
        Quest::Trial => Some(4),
        Quest::Complete => None,
        _ => Some(0),
    }
}

pub fn atlas_ui(hero: Option<&Hero>, view: Option<&View>) -> Intent {
    // The HUD and map share this frame. Never let a preview click trigger
    // Walk or Close behind the field panel.
    if OPENING.replace(false) {
        return Intent::None;
    }
    let hunt = view.and_then(super::hud::hunt::target);
    if is_key_pressed(KeyCode::M) {
        reset_selection();
    }
    let gates_available = view.is_some_and(|v| v.waygates);
    if !gates_available {
        waygates::reset();
    }
    if gates_available && is_key_pressed(KeyCode::K) {
        // The same shortcut opens the waygate chart from the Hunt view.
        let showing = waygates::is_open();
        reset_selection();
        if !showing {
            waygates::open();
        }
    }
    if let (Some(h), Some(v), Some(f)) = (hero, view, hunt) {
        if is_key_pressed(KeyCode::F5) {
            waygates::reset();
            HUNT.set(true);
        }
        if HUNT.get() {
            return patrol::draw(h, f, v);
        }
    }
    let u = Layout::screen();
    draw_rectangle(
        0.,
        0.,
        screen_width(),
        screen_height(),
        Color::new(0.012, 0.022, 0.020, 0.70),
    );
    let (panel, chart_r, side) = panel(u);
    card(u, panel);
    let px = panel.x + 24.;
    u.text(
        "LANTERN VALE  /  FIELD CARTOGRAPHY",
        px,
        panel.y + 32.,
        12.,
        BRASS,
    );
    u.serif(
        if waygates::is_open() {
            "The Waygate Register"
        } else {
            "The Reed Road Atlas"
        },
        px,
        panel.y + 70.,
        37.,
        PAPER,
    );
    banner(u, px, panel.y + 110., panel.w - 48.);
    if hunt.is_some() && hero.is_some() {
        let button = Rect::new(panel.right() - 544., panel.y + 30., 164., 29.);
        if u.cmd(button, "Hunt", "F5", false, true) {
            reset_selection();
            HUNT.set(true);
            return Intent::None;
        }
    }
    let close_r = Rect::new(panel.x + panel.w - 179., panel.y + 30., 156., 29.);
    if u.cmd(close_r, "Close", "ESC / M", false, true) {
        ROAD.set(None);
        return Intent::Close;
    }
    let mode = Rect::new(panel.right() - 218., panel.y + 69., 195., 29.);
    let showing = waygates::is_open();
    if gates_available
        && u.cmd(
            mode,
            if showing { "Landmarks" } else { "Waygates" },
            "K",
            showing,
            true,
        )
    {
        reset_selection();
        if !showing {
            waygates::open();
        }
        return Intent::None;
    }
    chart(u, chart_r);
    if showing {
        return waygates::draw(u, panel, chart_r, side, hero, view);
    }
    if let Some(v) = view
        && hero.is_some()
    {
        if v.trade.is_some() {
            // The gate and the exchange are only twenty world units apart.
            // Give the counter a distinct label so the gate stays clickable.
            let at = project(chart_r, lantern_vale::trade::EXCHANGE);
            let badge = Rect::new(at.x - 65., at.y - 67., 140., 34.);
            u.line(vec2(at.x, at.y - 33.), vec2(at.x, at.y - 8.), 1.6, JADE);
            u.fill(badge, if u.hit(badge) { KEY } else { SOOT });
            u.text("Exchange", badge.x + 9., badge.y + 22., 16., PAPER);
            u.text("Walk", badge.x + 101., badge.y + 21., 12., BRASS);
            if u.clicked(badge) {
                reset_selection();
                return Intent::Navigate(super::barter::walkup(v.own));
            }
        }
        // A single yard entry opens the local six-stop picker. Small dots
        // reflect the live stock rather than pretending every node is free.
        let c = project(chart_r, BENCH);
        let area = Rect::new(c.x - 120., c.y - 29., 162., 58.);
        let key = Rect::new(panel.right() - 225., chart_r.bottom() + 8., 201., 28.);
        let tint = if u.hit(area) { PAPER } else { BRASS };
        u.fill(Rect::new(c.x - 120., c.y - 12., 78., 24.), SOOT);
        u.text("Reedbank", c.x - 114., c.y + 4., 13., tint);
        u.line(vec2(c.x - 42., c.y), vec2(c.x - 10., c.y), 1., tint);
        diamond(u, c, 9., SOOT);
        diamond(u, c, 5.5, tint);
        for n in NODES {
            let p = project(chart_r, n.at);
            let color = if !v.works.ready(n.id) {
                STONE
            } else if n.resource == Resource::RiverReed {
                JADE
            } else {
                BRASS
            };
            u.circle(p.x, p.y, 5., SOOT);
            u.circle(p.x, p.y, 3., color);
        }
        if u.clicked(area) || u.cmd(key, "Workshop", "F6", false, true) {
            reset_selection();
            return Intent::Open(super::Overlay::Works);
        }
    }
    let task = hero.and_then(|h| {
        if let Some(measure) = h.warden_measure.destination() {
            if measure == world::CAMP {
                Some(4)
            } else {
                Some(0)
            }
        } else if tracks_vault(h) {
            Some(VAULT_INDEX)
        } else if tracks_quay(h) {
            Some(QUAY_INDEX)
        } else if h.quest == Quest::Complete && h.expedition != Expedition::Complete {
            Some(WINDGLASS_INDEX)
        } else {
            objective_index(h.quest)
        }
    });
    let destination = hero.and_then(tracked_destination);
    let current = SELECTED.get().or(task).unwrap_or(0);
    let back_tab = is_key_pressed(KeyCode::Tab)
        && (is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift));
    if is_key_pressed(KeyCode::Home) || is_key_pressed(KeyCode::M) {
        reset_selection();
    } else if is_key_pressed(KeyCode::Up) || back_tab {
        RECIPIENT.set(None);
        ROAD.set(None);
        SELECTED.set(Some((current + LANDMARKS.len() - 1) % LANDMARKS.len()));
    } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Tab) {
        RECIPIENT.set(None);
        ROAD.set(None);
        SELECTED.set(Some((current + 1) % LANDMARKS.len()));
    }
    for (i, location) in LANDMARKS.iter().enumerate() {
        let marker = project(chart_r, location.point);
        if u.clicked(Rect::new(marker.x - 11., marker.y - 11., 22., 22.)) {
            RECIPIENT.set(None);
            ROAD.set(None);
            SELECTED.set(Some(i));
        }
    }
    if let Some(v) = view {
        for foe in &v.foes {
            if !foe.wild && foe.hp > 0 && hero.is_some_and(|h| h.at.distance(foe.at) < 420.) {
                let p = project(chart_r, foe.at);
                diamond(
                    u,
                    p,
                    if foe.boss || foe.expedition || foe.vault {
                        4.
                    } else {
                        2.5
                    },
                    RED_HP,
                );
            }
        }
        for h in v.heroes.iter().filter(|h| h.id != v.own) {
            let p = project(chart_r, h.at);
            u.circle(p.x, p.y, 3.5, JADE);
        }
    }

    if let Some(destination) = destination {
        let p = project(chart_r, destination);
        diamond(u, p, 13., QUEST_RING);
        diamond(u, p, 6., BRASS);
    }
    u.frame(side, SOOT);
    let margin = side.x + 11.;
    let rail_width = side.w - 22.;
    u.text("LANDMARKS", margin, side.y + 23., 12., BRASS);
    if task.is_some() {
        let reset = Rect::new(side.right() - 121., side.y + 4., 110., 25.);
        u.text(
            "Quest   [Home]",
            reset.x + 7.,
            side.y + 23.,
            11.5,
            if u.hit(reset) { PAPER } else { DULL },
        );
        if u.clicked(reset) {
            reset_selection();
        }
    }
    let selected = SELECTED.get().or(task).unwrap_or(0);
    let detail_y = side.y + detail_offset(LANDMARKS.len());
    for (i, location) in LANDMARKS.iter().enumerate() {
        let row = landmark_row(side, margin, rail_width, i);
        if u.cmd(
            row,
            location.label,
            "",
            i == selected && ROAD.get().is_none(),
            true,
        ) {
            RECIPIENT.set(None);
            ROAD.set(None);
            SELECTED.set(Some(i));
        }
        if Some(i) == task {
            diamond(u, vec2(row.x + row.w - 10., row.y + 13.), 3.5, BRASS);
        }
    }
    let selected = SELECTED.get().or(task).unwrap_or(0);
    for (i, location) in LANDMARKS.iter().enumerate() {
        let p = project(chart_r, location.point);
        let color = if Some(location.point) == destination {
            BRASS
        } else {
            STONE
        };
        diamond(u, p, if i == selected { 9. } else { 6. }, KEY);
        diamond(u, p, if i == selected { 6. } else { 4. }, color);
    }
    if let Some(h) = hero {
        player_pin(u, chart_r, h);
    } else {
        u.text(
            "Enter the valley to see live player positions.",
            chart_r.x + 10.,
            chart_r.y + 23.,
            13.,
            PAPER,
        );
    }
    let current = LANDMARKS[selected];
    let recipient = RECIPIENT
        .get()
        .filter(|_| hero.is_some_and(|h| h.post == Post::Carry));
    let road = ROAD.get();
    // A different player can complete the run or reserve the last bundle
    // while we're reading the map. Never silently walk to a different stop.
    let stale = road.is_some_and(|r| {
        let live = hero
            .zip(view)
            .and_then(|(h, v)| super::crossing_goal(h, &v.road_event));
        r.point().is_none() || live != r.point()
    });
    let walk_to = if let Some(point) = road.and_then(RoadRoute::point) {
        let marker = project(chart_r, point);
        if !stale {
            diamond(u, marker, 15., QUEST_RING);
            diamond(u, marker, 7., BRASS);
        }
        point
    } else if let Some(to) = recipient {
        let marker = project(chart_r, to.recipient());
        diamond(u, marker, 15., QUEST_RING);
        diamond(u, marker, 7., BRASS);
        to.approach()
    } else if Some(selected) == task {
        destination.unwrap_or(current.point)
    } else {
        current.point
    };
    u.rule(margin, detail_y, rail_width);
    let (label, note) = match recipient {
        Some(Delivery::Inn) => (
            "Inn courtyard",
            "Ren awaits the dry linen. 8 silver and up to two tonics.",
        ),
        Some(Delivery::Dyer) => ("Wen’s dye stall", "Bring Wen the dry linen. 18 silver."),
        None if stale => (
            "Route ended",
            "The crossing changed. Close the atlas to see the latest orders.",
        ),
        None => road.map_or((current.label, current.note), RoadRoute::details),
    };
    u.serif(label, margin, detail_y + 22., 16., PAPER);
    u.two_lines(note, margin, detail_y + 42., rail_width, 11.5, DULL);
    if let Some(h) = hero {
        u.text(
            &format!("{:.0} units in a straight line", h.at.distance(walk_to)),
            margin,
            detail_y + 78.,
            11.5,
            BRASS,
        );
        u.rule(margin, detail_y + 93., rail_width);
        u.text(
            if task.is_some() {
                "CURRENT QUEST"
            } else {
                "CHAPTER COMPLETE"
            },
            margin,
            detail_y + 113.,
            11.,
            BRASS,
        );
        u.two_lines(
            &if h.warden_measure.destination().is_some() {
                h.warden_measure.label().to_owned()
            } else if tracks_vault(h) {
                h.vault.label().to_owned()
            } else if tracks_quay(h) {
                h.quay.label().to_owned()
            } else if h.quest == Quest::Complete {
                h.expedition.objective().to_owned()
            } else {
                h.quest.objective()
            },
            margin,
            detail_y + 134.,
            rail_width,
            11.5,
            DULL,
        );
    }

    let y = chart_r.y + chart_r.h + 22.;
    for (i, (color, text)) in [
        (PAPER, "You"),
        (JADE, "Other players"),
        (BRASS, "Quest objective"),
        (RED_HP, "Nearby foe"),
    ]
    .into_iter()
    .enumerate()
    {
        let x = px + 7. + i as f32 * 122.;
        diamond(u, vec2(x, y), 4.5, color);
        u.text(text, x + 10., y + 4., 12., DULL);
    }
    let guide = Rect::new(panel.x + panel.w - 366., panel.y + 30., 174., 29.);
    let can_walk = hero.is_some() && !stale;
    if u.cmd(guide, "Walk", "ENTER", false, can_walk)
        || (can_walk && is_key_pressed(KeyCode::Enter))
    {
        // A completed route must not leave a stale landmark pinned when the quest advances.
        reset_selection();
        return Intent::Navigate(walk_to);
    }
    Intent::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landmarks_are_walkable_and_inside_the_atlas() {
        let chart = Rect::new(35., 24., 630., 420.);
        for loc in LANDMARKS {
            assert!(chart.contains(project(chart, loc.point)));
            assert!(
                world::walkable(loc.point),
                "unreachable landmark {}",
                loc.label
            );
        }
        assert_eq!(project(chart, Point::new(0., 0.)), vec2(chart.x, chart.y));
        assert_eq!(
            project(chart, Point::new(world::WIDTH, world::DEPTH)),
            vec2(chart.x + chart.w, chart.y + chart.h)
        );
    }

    #[test]
    fn quest_indices_track_existing_quest_states() {
        for quest in [
            Quest::Unstarted,
            Quest::Hunt(1),
            Quest::Return,
            Quest::Trial,
            Quest::Claim,
        ] {
            assert_eq!(
                LANDMARKS[objective_index(quest).unwrap()].point,
                objective(quest)
            );
        }
        assert_eq!(objective_index(Quest::Complete), None);
    }

    #[test]
    fn atlas_rail_and_legend_fit_supported_window_sizes() {
        for (w, h) in [
            (320., 220.),
            (420., 800.),
            (1280., 800.),
            (3840., 2160.),
            (3440., 1440.),
        ] {
            let u = Layout::new(w, h);
            let (frame, chart, side) = panel(u);
            assert!(chart.w > 400. && side.w > 180.);
            assert!(side.h > detail_offset(LANDMARKS.len()) + 150.);
            assert!(
                landmark_row(side, side.x, side.w, LANDMARKS.len() - 1).bottom()
                    < side.y + detail_offset(LANDMARKS.len())
            );
            assert!(chart.y + chart.h + 30. < frame.y + frame.h);
            assert!(side.x + side.w <= frame.x + frame.w);
        }
    }
}
