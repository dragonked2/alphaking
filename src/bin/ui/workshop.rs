//! Reedbank Works is a live order book and route picker, not an inventory
//! simulation. Map travel does not harvest, deliver, buy or spend anything.
use super::{DULL, Intent, Layout, PAPER, SOOT, shell};
use crate::{art, label};
use lantern_vale::{
    works::{
        self, BENCH, COMMISSION, COMMISSION_SILVER, COMPRESS_HP, NODES, PotterPhase, Recipe,
        Resource, STACK_CAP, WorkAction, WorksView,
    },
    world::{Hero, Point, TICK, View},
};
use macroquad::prelude::*;
use std::cell::Cell;

// Stand on the public side of the stall rather than clipping into Wen or
// the gate roof. Leave a margin for the final navigation step inside 30 units.
const WEN_WALKUP: Point = Point::new(COMMISSION.x - 17., COMMISSION.z + 17.);
const GOLD: Color = Color::new(0.97, 0.80, 0.53, 1.);
const LEAF: Color = Color::new(0.56, 0.87, 0.68, 1.);
const CLAY: Color = Color::new(0.97, 0.64, 0.45, 1.);
const FINE: Color = Color::new(0.47, 0.53, 0.42, 0.38);
const MUTED: Color = Color::new(0.79, 0.80, 0.74, 1.);
const DARK: Color = Color::new(0.043, 0.076, 0.069, 1.);
const TEAL: Color = Color::new(0.10, 0.195, 0.175, 1.);
const TOUCHED: Color = Color::new(0.17, 0.275, 0.248, 1.);
thread_local! {static SELECTED:Cell<Recipe>=const{Cell::new(Recipe::LinenCompress)};}
pub(super) fn reset() {
    SELECTED.set(Recipe::LinenCompress);
}
pub(super) fn local(at: Point) -> bool {
    (337. ..=634.).contains(&at.x) && (836. ..=1030.).contains(&at.z)
}
pub(super) fn seconds(ticks: u16) -> u16 {
    (f32::from(ticks) * TICK).ceil() as u16
}
pub(super) fn product(h: &Hero, r: Recipe) -> u8 {
    match r {
        Recipe::LinenCompress => h.works.compresses,
        Recipe::KilnLantern => h.works.kits,
    }
}
pub(super) fn stock(h: &Hero, r: Resource) -> u8 {
    match r {
        Resource::RiverReed => h.works.reed,
        Resource::KilnClay => h.works.clay,
    }
}
pub(super) fn commission(h: &Hero, w: &WorksView) -> Result<(), String> {
    if !works::near(h.at, COMMISSION) {
        return Err("Walk to Wen".into());
    }
    if w.commission_ticks > 0 {
        return Err(format!("Next order in {}s", seconds(w.commission_ticks)));
    }
    if h.works.kits == 0 {
        return Err("No kit in pack".into());
    }
    if h.coins > 1_000_000 - COMMISSION_SILVER {
        return Err("Purse full".into());
    }
    if h.threatened || h.hp == 0 {
        return Err("Leave combat".into());
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    AtBench,
    Missing,
    Travel,
    Full,
    Threat,
}
fn state(h: &Hero, r: Recipe) -> State {
    let (reed, clay) = r.cost();
    if h.threatened || h.hp == 0 {
        State::Threat
    } else if product(h, r) >= STACK_CAP {
        State::Full
    } else if h.works.reed < reed || h.works.clay < clay {
        State::Missing
    } else if !works::near(h.at, BENCH) {
        State::Travel
    } else {
        State::AtBench
    }
}
pub fn works_labels(h: &Hero, w: &WorksView, camera: &Camera3D) {
    if h.at.distance(BENCH) > 228. {
        return;
    }
    let project = |at, z| {
        art::project(camera, art::pos(at, z)).filter(|p| {
            p.y > screen_height() * 0.15
                && p.y < screen_height() * 0.76
                && p.x > 65.
                && p.x < screen_width() - 65.
        })
    };
    let bench = project(Point::new(497., 916.), 32.);
    if let Some(p) = bench {
        label(p, "Workbench", art::GOLD);
    }
    let clear = |p: Vec2| bench.is_none_or(|b| (p.y - b.y).abs() > 19. || (p.x - b.x).abs() > 105.);
    if h.at.distance(w.potter_at()) < 138.
        && let Some(p) = project(w.potter_at(), 49.)
        && clear(p)
    {
        label(p, works::POTTER_NAME, art::MINT);
    }
    for n in NODES {
        let reed = n.resource == Resource::RiverReed;
        if h.at.distance(n.at) < 99.
            && let Some(p) = project(n.at, if reed { 34. } else { 18. })
            && clear(p)
        {
            if w.ready(n.id) {
                label(p, n.resource.name(), if reed { LEAF } else { CLAY });
            } else {
                label(
                    p,
                    &format!("{}s", seconds(w.depleted[usize::from(n.id)])),
                    MUTED,
                );
            }
        }
    }
}
fn frame(w: f32, h: f32) -> (Layout, Rect) {
    let k = (w / 1006.).min(h / 570.).clamp(0.27, 1.65);
    let u = Layout {
        k,
        w: w / k,
        h: h / k,
    };
    (u, u.fit(966., 530.))
}
fn right(u: Layout, text: &str, x: f32, y: f32, size: f32, c: Color) {
    u.text(text, x - u.text_w(text, size), y, size, c);
}
fn stamp(u: Layout, r: Rect, key: &str, c: Color) {
    u.fill(r, c);
    u.text(
        key,
        r.center().x - u.text_w(key, 15.) * 0.5,
        r.center().y + 5.,
        15.,
        SOOT,
    );
}

// Repeated die-cut symbols match the resources in the routes and ingredients.
pub(super) fn glyph(u: Layout, o: Vec2, resource: Resource, scale: f32, c: Color) {
    let p = |x, y| o + vec2(x, y) * scale;
    match resource {
        Resource::RiverReed => {
            for (x, y) in [(-8., -5.), (0., -10.), (7., -7.)] {
                u.line(p(x * 0.12, 10.), p(x * 0.85, y + 3.), 1.5 * scale, c);
                u.line(p(x * 0.85, y + 3.), p(x, y - 2.), 3. * scale, c);
            }
            u.line(p(-4., 4.), p(4., 4.), 2. * scale, GOLD);
        }
        Resource::KilnClay => {
            for (x, y) in [(-5., 4.), (5., 4.), (0., -4.)] {
                draw_poly(
                    p(x, y).x * u.k,
                    p(x, y).y * u.k,
                    6,
                    5.2 * u.k * scale,
                    12.,
                    c,
                );
                u.line(p(x - 2., y - 2.), p(x + 1., y - 3.), scale, GOLD);
            }
        }
    }
}
pub(super) fn product_mark(u: Layout, o: Vec2, r: Recipe) {
    let pt = |x, y| o + vec2(x, y);
    match r {
        Recipe::LinenCompress => {
            for (i, c) in [DULL, LEAF, PAPER].into_iter().enumerate() {
                let y = o.y + 7. - i as f32 * 5.;
                u.fill(Rect::new(o.x - 15., y - 5., 30., 5.), c);
                u.line(vec2(o.x - 15., y), vec2(o.x + 15., y), 1., DARK);
            }
            u.fill(Rect::new(o.x - 4., o.y - 9., 8., 18.), TEAL);
            u.fill(Rect::new(o.x - 1., o.y - 9., 2., 18.), GOLD);
        }
        Recipe::KilnLantern => {
            u.line(pt(-8., -10.), pt(0., -18.), 1.5, GOLD);
            u.line(pt(0., -18.), pt(8., -10.), 1.5, GOLD);
            u.fill(Rect::new(o.x - 11., o.y - 10., 22., 20.), CLAY);
            for x in [-8., -3., 3., 8.] {
                u.line(pt(x, -9.), pt(x, 9.), 1.5, GOLD);
            }
            for y in [-11., 10.] {
                u.line(pt(-13., y), pt(13., y), 3., GOLD);
            }
            u.line(pt(0., 12.), pt(0., 18.), 2., CLAY);
        }
    }
}
fn site(chart: Rect, i: usize) -> Rect {
    if i == 4 {
        return Rect::new(chart.center().x - 104., chart.center().y - 30., 208., 60.);
    }
    let n = NODES[i];
    let c = chart.center() + vec2((n.at.x - BENCH.x) * 1.43, (n.at.z - 936.) * 1.77);
    Rect::new(c.x - 94., c.y - 31., 188., 62.)
}
fn yard(u: Layout, r: Rect, h: &Hero, w: &WorksView) -> Intent {
    u.fill(r, DARK);
    // A north-up schematic rather than misleading straight walking paths
    // through the kiln. Real routes always go through navigation::plan.
    for i in 1..=8 {
        let x = r.x + r.w * i as f32 / 9.;
        u.line(
            vec2(x, r.y),
            vec2(x, r.bottom()),
            1.,
            Color { a: 0.12, ..FINE },
        );
    }
    for i in 1..=5 {
        let y = r.y + r.h * i as f32 / 6.;
        u.line(
            vec2(r.x, y),
            vec2(r.right(), y),
            1.,
            Color { a: 0.12, ..FINE },
        );
    }
    for i in 0..5 {
        let tile = site(r, i);
        let (at, title, tint, cd) = if let Some(n) = NODES.get(i) {
            (
                n.at,
                n.resource.name(),
                if n.resource == Resource::RiverReed {
                    LEAF
                } else {
                    CLAY
                },
                w.depleted[i],
            )
        } else {
            (BENCH, "Workbench", GOLD, 0)
        };
        let here = works::near(h.at, at);
        let hot = u.hit(tile);
        u.fill(
            tile,
            if hot {
                TOUCHED
            } else if here {
                TEAL
            } else {
                SOOT
            },
        );
        let accent = if cd > 0 { DULL } else { tint };
        u.fill(
            Rect::new(tile.x, tile.y, tile.w, if here { 3. } else { 1. }),
            accent,
        );
        stamp(
            u,
            Rect::new(tile.x + 10., tile.y + 16., 24., 28.),
            &(i + 1).to_string(),
            accent,
        );
        if let Some(n) = NODES.get(i) {
            glyph(
                u,
                vec2(tile.right() - 19., tile.y + 21.),
                n.resource,
                0.84,
                accent,
            );
        }
        u.text(title, tile.x + 44., tile.y + 23., 17., PAPER);
        let instruction = if cd > 0 {
            format!("Regrows in {}s", seconds(cd))
        } else if here && i == 4 {
            "At bench".to_owned()
        } else if here {
            "Here   ·   E gather".to_owned()
        } else {
            format!("Walk  ·  {:.0} units", h.at.distance(at))
        };
        u.text(&instruction, tile.x + 44., tile.y + 46., 15., accent);
        let pressed = is_key_pressed(
            [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
            ][i],
        );
        if pressed || u.clicked(tile) {
            return if here {
                Intent::Close
            } else {
                Intent::Navigate(at)
            };
        }
    }
    Intent::None
}
fn recipes(u: Layout, r: Rect, h: &Hero) -> Intent {
    let mut current = SELECTED.get();
    if is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Down)
    {
        current = match current {
            Recipe::LinenCompress => Recipe::KilnLantern,
            Recipe::KilnLantern => Recipe::LinenCompress,
        };
    }
    for (i, recipe) in Recipe::ALL.into_iter().enumerate() {
        let row = Rect::new(r.x, r.y + i as f32 * 105., r.w, 95.);
        if u.clicked(row) {
            current = recipe;
        }
    }
    SELECTED.set(current);
    for (i, recipe) in Recipe::ALL.into_iter().enumerate() {
        let row = Rect::new(r.x, r.y + i as f32 * 105., r.w, 95.);
        let active = current == recipe;
        let x = row.x + 60.;
        u.fill(
            row,
            if u.hit(row) {
                TOUCHED
            } else if active {
                TEAL
            } else {
                DARK
            },
        );
        if active {
            u.fill(Rect::new(row.x, row.y, 3., row.h), GOLD);
        }
        product_mark(u, vec2(row.x + 30., row.y + 45.), recipe);
        u.text(
            recipe.name(),
            x,
            row.y + 25.,
            20.,
            if active { GOLD } else { PAPER },
        );
        right(
            u,
            &format!("Owned  {}", product(h, recipe)),
            row.right() - 13.,
            row.y + 24.,
            16.,
            MUTED,
        );
        let (reed, clay) = recipe.cost();
        for (res, required, dx, title) in [
            (Resource::RiverReed, reed, 0., "Reed"),
            (Resource::KilnClay, clay, 147., "Clay"),
        ] {
            if required == 0 {
                continue;
            }
            let have = stock(h, res);
            let color = if have >= required { LEAF } else { CLAY };
            glyph(u, vec2(x + dx + 8., row.y + 47.), res, 0.71, color);
            u.text(
                &format!("{title}  {have}/{required}"),
                x + dx + 24.,
                row.y + 53.,
                17.,
                color,
            );
        }
        let use_text = match recipe {
            Recipe::LinenCompress => format!("Z   ·   Restore up to {COMPRESS_HP} HP"),
            Recipe::KilnLantern => format!("X   ·   Deliver to Wen for {COMMISSION_SILVER} silver"),
        };
        u.text(&use_text, x, row.y + 80., 15., MUTED);
    }
    let s = state(h, current);
    let (title, key) = match s {
        State::Threat => ("Leave combat to craft", ""),
        State::Full => ("Stack full", ""),
        State::Missing => ("Missing ingredients", ""),
        State::Travel => ("Walk to workbench", "5"),
        State::AtBench => ("Craft one", "Enter"),
    };
    let b = Rect::new(r.x, r.y + 214., r.w, 50.);
    let enabled = matches!(s, State::Travel | State::AtBench);
    u.fill(b, if enabled && u.hit(b) { TOUCHED } else { TEAL });
    u.fill(
        Rect::new(b.x, b.y, b.w, 2.),
        if enabled { GOLD } else { FINE },
    );
    let color = if enabled { GOLD } else { MUTED };
    u.text(title, b.x + 17., b.y + 32., 19., color);
    right(u, key, b.right() - 16., b.y + 31., 17., color);
    if s == State::AtBench && (u.clicked(b) || is_key_pressed(KeyCode::Enter)) {
        return Intent::Work(WorkAction::Craft(current));
    }
    if s == State::Travel && u.clicked(b) {
        return Intent::Navigate(BENCH);
    }
    Intent::None
}
fn order(u: Layout, r: Rect, h: &Hero, w: &WorksView) -> Intent {
    let here = works::near(h.at, COMMISSION);
    let ready = commission(h, w);
    let enabled = !here || ready.is_ok();
    let key = if here { "X" } else { "6" };
    u.fill(r, if enabled && u.hit(r) { TOUCHED } else { DARK });
    let tint = if w.commission_ticks == 0 { GOLD } else { DULL };
    stamp(u, Rect::new(r.x + 11., r.y + 15., 24., 28.), key, tint);
    let note = if !here {
        if w.commission_ticks > 0 {
            format!("Next order in {}s", seconds(w.commission_ticks))
        } else {
            format!("Order open  ·  +{COMMISSION_SILVER} silver")
        }
    } else if let Err(reason) = &ready {
        reason.to_owned()
    } else {
        format!("Give one kit   ·   +{COMMISSION_SILVER} silver")
    };
    u.text(
        if here { "Merchant Wen" } else { "Walk to Wen" },
        r.x + 46.,
        r.y + 34.,
        17.,
        PAPER,
    );
    right(u, &note, r.right() - 11., r.y + 34., 15., tint);
    if !here && (u.clicked(r) || is_key_pressed(KeyCode::Key6)) {
        return Intent::Navigate(WEN_WALKUP);
    }
    if ready.is_ok() && (u.clicked(r) || is_key_pressed(KeyCode::X)) {
        return Intent::Work(WorkAction::DeliverLantern);
    }
    Intent::None
}

pub fn panel(hero: Option<&Hero>, view: Option<&View>) -> Intent {
    let (Some(h), Some(v)) = (hero, view) else {
        return Intent::Close;
    };
    let (u, r) = frame(screen_width(), screen_height());
    u.fill(
        Rect::new(0., 0., u.w, u.h),
        Color::new(0.01, 0.02, 0.02, 0.56),
    );
    shell::panel(u, r);
    let x = r.x + 23.;
    let y = r.y;
    let right_x = r.right() - 23.;
    let rx = r.x + 501.;
    u.serif("Reedbank Works", x, y + 48., 31., PAPER);
    let status = if works::near(h.at, BENCH) {
        "At workbench".to_string()
    } else {
        format!("Bench   ·   {:.0} units", h.at.distance(BENCH))
    };
    u.text(&status, x + 323., y + 45., 17., LEAF);
    if shell::button(
        u,
        Rect::new(right_x - 150., y + 17., 150., 42.),
        "Close",
        "F6 / Esc",
        false,
        true,
    ) {
        return Intent::Close;
    }
    u.rule(x, y + 69., right_x - x);
    u.text("WALK TO A STOP", x, y + 97., 16., GOLD);
    right(u, "E to interact on arrival", x + 448., y + 97., 15., MUTED);
    u.text("RECIPES", rx, y + 97., 16., GOLD);
    right(
        u,
        "Tab to select   ·   Owned / needed",
        right_x,
        y + 97.,
        15.,
        MUTED,
    );
    let w = &v.works;
    let route = yard(u, Rect::new(x, y + 112., 448., 264.), h, w);
    let craft = recipes(u, Rect::new(rx, y + 112., 442., 264.), h);
    let delivery = order(u, Rect::new(x, y + 390., 448., 58.), h, w);
    let phase = match w.potter_phase() {
        PotterPhase::Bench => "at the bench",
        PotterPhase::ToKiln => "walking to kiln",
        PotterPhase::Kiln => "at the kiln",
        PotterPhase::Returning => "returning",
    };
    u.text(
        &format!("{}   ·   {phase}", works::POTTER_NAME),
        rx,
        y + 409.,
        17.,
        PAPER,
    );
    u.text(
        "The bench stays open while Yue works.",
        rx,
        y + 435.,
        16.,
        MUTED,
    );
    u.rule(x, y + 460., right_x - x);
    if let Some(error) = h.notice.strip_prefix("Workshop: ") {
        u.typefit(error, x, y + 497., 630., 17., CLAY);
    } else if let Some(receipt) = h.works.receipts.last() {
        u.typefit(
            &format!("Receipt #{}     {}", receipt.seq, receipt.label()),
            x,
            y + 497.,
            630.,
            17.,
            LEAF,
        );
    } else {
        u.text(
            "Start with the two reed beds to make a compress.",
            x,
            y + 497.,
            17.,
            MUTED,
        );
    }
    right(
        u,
        &format!("{} silver   ·   Live world", h.coins),
        right_x,
        y + 497.,
        16.,
        GOLD,
    );
    // E interacts with an adjacent bed exactly as in the world. Opening the
    // bench with E never manufactures anything: crafting requires Enter/click.
    let local_action = if is_key_pressed(KeyCode::E)
        && let Some(node) = works::node_at(h.at)
        && w.ready(node.id)
    {
        Intent::Work(WorkAction::Gather(node.id))
    } else if is_key_pressed(KeyCode::Z) && h.works.compresses > 0 {
        Intent::Work(WorkAction::UseCompress)
    } else {
        Intent::None
    };
    [route, craft, delivery, local_action]
        .into_iter()
        .find(|i| !matches!(i, Intent::None))
        .unwrap_or(Intent::None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{School, World};

    fn hero() -> Hero {
        let mut world = World::new();
        let id = world.join("Jin", School::JadeBlade).unwrap();
        world.view(id).heroes.remove(0)
    }

    #[test]
    fn crafting_does_not_offer_unavailable_recipes_or_full_stacks() {
        let mut h = hero();
        for r in Recipe::ALL {
            h.at = NODES[0].at;
            assert_eq!(state(&h, r), State::Missing);
            (h.works.reed, h.works.clay) = r.cost();
            assert_eq!(state(&h, r), State::Travel);
            h.at = BENCH;
            assert_eq!(state(&h, r), State::AtBench);
            h.threatened = true;
            assert_eq!(state(&h, r), State::Threat);
            h.threatened = false;
            match r {
                Recipe::LinenCompress => h.works.compresses = STACK_CAP,
                Recipe::KilnLantern => h.works.kits = STACK_CAP,
            }
            assert_eq!(state(&h, r), State::Full);
            h.works = Default::default();
        }
    }

    #[test]
    fn order_requires_an_open_commission_a_kit_and_room_for_silver() {
        let mut h = hero();
        let mut w = WorksView::default();
        h.at = BENCH;
        assert!(commission(&h, &w).is_err());
        assert!(lantern_vale::world::walkable(WEN_WALKUP));
        assert!(works::near(WEN_WALKUP, COMMISSION));
        h.at = WEN_WALKUP;
        assert!(commission(&h, &w).is_err());
        h.works.kits = 1;
        assert!(commission(&h, &w).is_ok());
        w.commission_ticks = 1;
        h.works.kits = 0;
        assert_eq!(commission(&h, &w).unwrap_err(), "Next order in 1s");
        w.commission_ticks = 0;
        assert!(commission(&h, &w).is_err());
        h.works.kits = 1;
        h.coins = 1_000_000 - COMMISSION_SILVER;
        assert!(commission(&h, &w).is_ok());
        h.coins += 1;
        assert!(commission(&h, &w).is_err());
    }

    #[test]
    fn courtyard_sites_are_separate_at_handheld_and_desktop_sizes() {
        for (x, y) in [(640., 360.), (1024., 600.), (1280., 720.), (2560., 1440.)] {
            let (u, r) = frame(x, y);
            assert!(r.x >= 0. && r.y >= 0. && r.right() <= u.w && r.bottom() <= u.h);
            let map = Rect::new(r.x + 23., r.y + 112., 448., 264.);
            for i in 0..=4 {
                let t = site(map, i);
                assert!(
                    t.x >= map.x
                        && t.y >= map.y
                        && t.right() <= map.right()
                        && t.bottom() <= map.bottom()
                );
                assert!(t.h * u.k > 36.);
                for j in 0..i {
                    assert!(!t.overlaps(&site(map, j)));
                }
            }
        }
    }
}
