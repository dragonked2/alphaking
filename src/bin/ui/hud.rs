//! Live gameplay HUD. Keep the middle of the picture unobstructed. World positions
//! and available actions come from the current server snapshot, even when the NPC
//! in question happens to be behind the camera.
pub(super) mod challenge;
mod commons;
mod compass;
mod crossing;
mod dialogue;
pub(super) mod fox;
pub(super) mod hunt;
mod oath;
pub(super) mod portrait;
mod silk;
mod skills;
mod spoils_bar;
pub use silk::silk_hud;
mod social;
mod underkeep;
mod yard;
use super::{
    CHAPTER_ONE_LOG, CITY_LOG, Display, HudEvent, Layout, Overlay, POST_LOG, SERIF, VAULT_LOG,
    place, tracked_destination, tracks_quay, tracks_vault,
};
pub use crossing::crossing_goal;
pub use dialogue::{active as dialogue_active, dismiss as dismiss_dialogue};
use lantern_vale::{
    city::{self, Quay},
    expedition::{self, Expedition},
    post::{self, Post},
    road_event::RoadEvent,
    vault::{self, Vault},
    world::{
        self, ART, BLADE, DASH, Effect, Foe, GUARD, Hero, Point, Quest, School, TALK, TONIC, View,
    },
};
use macroquad::prelude::*;
pub use social::social_panel;
use std::cell::RefCell;

const INK: Color = Color::new(0.041, 0.055, 0.052, 0.93);
const INK_LIGHT: Color = Color::new(0.098, 0.16, 0.139, 0.96);
const IVORY: Color = Color::new(1., 0.976, 0.904, 1.);
const SOFT: Color = Color::new(0.845, 0.86, 0.803, 1.);
const SILK: Color = Color::new(0.963, 0.814, 0.54, 1.);
const BRONZE: Color = Color::new(0.705, 0.518, 0.29, 1.);
const HAIRLINE: Color = Color::new(0.824, 0.766, 0.61, 0.56);
const LIFE: Color = Color::new(0.855, 0.279, 0.205, 1.);
const FOCUS: Color = Color::new(0.263, 0.768, 0.689, 1.);
const GUARDING: Color = Color::new(0.59, 0.928, 0.816, 1.);

#[derive(Clone, Copy)]
struct HudLayout {
    u: Layout,
    player: Rect,
    quest: Rect,
    map: Option<Rect>,
    deck: Rect,
    auto: Rect,
    bag: Rect,
    xp: Rect,
    notice: Rect,
    nav: Rect,
    location: Rect,
    encounter: Rect,
    compact: bool,
}

impl HudLayout {
    fn for_size(w: f32, h: f32) -> Self {
        // On a small laptop/handheld, take a second row for navigation
        // rather than shrinking the timing and resource text below 9 px.
        let min_scale = if w >= 590. && h >= 350. { 0.84 } else { 0.67 };
        let k = (w / 1120.).min(h / 630.).clamp(min_scale, 1.75);
        let (w, h) = (w / k, h / k);
        let u = Layout { k, w, h };
        let compact = w < 930. || h < 490.;
        let margin = if compact { 11. } else { 22. };
        let player_w = if compact { 188. } else { 254. };
        let player = Rect::new(
            margin,
            margin,
            player_w,
            if w > 745. && h > 390. { 118. } else { 68. },
        );
        let map_w = 84.;
        let map = (!compact).then_some(Rect::new(w - margin - map_w, margin - 2., map_w, map_w));
        let right = map.map_or(w - margin, |m| m.x - 18.);
        let quest_w = (right - player.right() - margin).min(241.);
        let quest = Rect::new(right - quest_w, margin, quest_w, 73.);
        // A narrow window that cannot fit a boss readout between these two wings
        // gets a separate row rather than letting the objective cover its timer.
        let gap = quest.x - player.right() - 20.;
        let boss_w = if gap >= 265. { gap.min(350.) } else { 280. };
        let boss_x = if gap >= 265. {
            ((w - boss_w) * 0.5).min(quest.x - boss_w - 10.)
        } else {
            (w - boss_w) * 0.5
        };
        let encounter = Rect::new(
            boss_x,
            if gap >= 265. {
                margin
            } else {
                quest.bottom() + 5.
            },
            boss_w,
            60.,
        );
        // Clicks on the flanking actions never compete with skills, chat,
        // or the equipment menu. Keep all three rails on one grid.
        let tiny = h < 378.;
        let span = if compact {
            (w - 28.).min(574.)
        } else {
            (w - 550.).clamp(418., 628.)
        };
        let wing = (span * 0.117).clamp(50., 68.);
        let inset = wing + 5.;
        let x = (w - span) * 0.5;
        let y = h - if tiny {
            96.
        } else if compact {
            111.
        } else {
            91.
        };
        let height = if tiny { 59. } else { 65. };
        let deck = Rect::new(x + inset, y, span - 2. * inset, height);
        let auto = Rect::new(x, y, wing, height);
        let bag = Rect::new(x + span - wing, y, wing, height);
        let xp = Rect::new(x, deck.bottom() + 2., span, if tiny { 10. } else { 17. });
        let notice_w = (w - 48.).min(570.);
        let notice = Rect::new((w - notice_w) * 0.5, deck.y - 42., notice_w, 36.);
        let side = x - margin - 7.;
        let nav_w = if compact { 252. } else { side.min(277.) };
        let nav = Rect::new(
            w - margin - nav_w,
            h - if compact { 24. } else { 59. },
            nav_w,
            if compact { 21. } else { 43. },
        );
        let location = Rect::new(
            margin,
            nav.y,
            if compact {
                nav.x - margin - 8.
            } else {
                side.min(253.)
            },
            nav.h,
        );
        Self {
            u,
            player,
            quest,
            map,
            deck,
            auto,
            bag,
            xp,
            notice,
            nav,
            location,
            encounter,
            compact,
        }
    }
    fn screen() -> Self {
        Self::for_size(screen_width().max(320.), screen_height().max(220.))
    }
    fn slot(self, i: usize) -> Rect {
        let span = self.deck.w / skills::COUNT as f32;
        Rect::new(
            self.deck.x + i as f32 * span + 1.,
            self.deck.y,
            span - 2.,
            self.deck.h,
        )
    }
}

fn blend(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}
fn opacity(c: Color, f: f32) -> Color {
    Color { a: c.a * f, ..c }
}
fn polygon(u: Layout, at: Vec2, sides: u8, radius: f32, rotation: f32, color: Color) {
    draw_poly(at.x * u.k, at.y * u.k, sides, radius * u.k, rotation, color);
}
fn centered(u: Layout, label: &str, x: f32, y: f32, size: f32, color: Color) {
    u.text(label, x - u.text_w(label, size) * 0.5, y, size, color);
}
fn title_width(u: Layout, label: &str, size: f32) -> f32 {
    SERIF.with(|font| {
        measure_text(
            label,
            font.borrow().as_ref(),
            (size * u.k).round() as u16,
            1.,
        )
        .width
            / u.k
    })
}

// Smooth ink vignette, feathered on both axes. No fullscreen render target,
// blur or shader switch; each wash is a single untextured batch.
fn wash(u: Layout, core: Rect, x_bleed: f32, y_bleed: f32, color: Color) {
    let stops = |lo: f32, hi: f32, bleed: f32| {
        [
            (lo - bleed, 0.),
            (lo - bleed * 0.7, 0.115),
            (lo - bleed * 0.35, 0.55),
            (lo, 0.93),
            ((lo + hi) * 0.5, 1.),
            (hi, 0.93),
            (hi + bleed * 0.35, 0.55),
            (hi + bleed * 0.7, 0.115),
            (hi + bleed, 0.),
        ]
    };
    let xs = stops(core.x, core.right(), x_bleed);
    let ys = stops(core.y, core.bottom(), y_bleed);
    let n = xs.len();
    let mut vertices = Vec::with_capacity(n * n);
    let mut indices = Vec::with_capacity(6 * (n - 1) * (n - 1));
    for (row, (y, ay)) in ys.into_iter().enumerate() {
        for (col, (x, ax)) in xs.into_iter().enumerate() {
            vertices.push(Vertex::new(
                x * u.k,
                y * u.k,
                0.,
                0.,
                0.,
                opacity(color, ax * ay),
            ));
            if col + 1 < n && row + 1 < n {
                let i = (row * n + col) as u16;
                let j = i + n as u16;
                indices.extend_from_slice(&[i, i + 1, j, i + 1, j + 1, j]);
            }
        }
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

fn rule(u: Layout, x: f32, y: f32, width: f32, c: Color) {
    u.line(vec2(x, y), vec2(x + width, y), 1., c);
}

fn keycap(u: Layout, r: Rect, key: &str, size: f32, tint: Color, lit: bool) {
    let c = r.center();
    if lit {
        u.fill(r, tint);
        rule(u, r.x, r.bottom(), r.w, BRONZE);
    } else {
        u.fill(r, blend(INK, tint, 0.09));
        rule(u, r.x + 1., r.y, r.w - 2., opacity(tint, 0.56));
        rule(u, r.x + 1., r.bottom(), r.w - 2., opacity(tint, 0.24));
    }
    centered(
        u,
        key,
        c.x,
        c.y + size * 0.35,
        size,
        if lit { INK } else { tint },
    );
}

fn ring(u: Layout, center: Vec2, radius: f32, fraction: f32, col: Color) {
    let count = (fraction.clamp(0., 1.) * 32.).ceil() as usize;
    let at = |t: f32| {
        let a = t * std::f32::consts::TAU;
        center + vec2(a.sin(), -a.cos()) * radius
    };
    for i in 0..count {
        u.line(
            at(i as f32 / 32.),
            at(((i + 1) as f32 / 32.).min(fraction)),
            1.65,
            col,
        );
    }
}
fn vitals(
    g: HudLayout,
    h: &Hero,
    interactive: bool,
    ward_allowed: bool,
    out: &mut HudEvent,
) -> bool {
    let u = g.u;
    let r = g.player;
    let fox = r.h > 80. && h.companion_level() > 0;
    wash(
        u,
        Rect::new(0., 0., r.right() - 8., r.y + 59.),
        92.,
        42.,
        opacity(INK, 0.95),
    );
    // Paint the portrait last: its temporary inspection tip may cover
    // the bond line, but must remain readable while hovering a face.
    if fox {
        fox::vitals(g, h, interactive, ward_allowed, out);
    }
    portrait::vitals(g, h, interactive)
}

struct Objective {
    title: &'static str,
    action: String,
    hint: &'static str,
}

// A short, stage-specific instruction belongs on the HUD. The full journal
// remains available on L or a click, including completed stage descriptions.
fn objective(h: &Hero) -> Objective {
    let (title, action, hint) = if h.warden_measure == world::WardenMeasure::Accepted {
        (
            "Warden's Measure",
            "Parry the Warden in both phases",
            "Above / below half HP  ·  No healing items",
        )
    } else if h.warden_measure == world::WardenMeasure::Claim {
        (
            "Warden's Measure",
            "Claim the rematch prize",
            "Return to Elder Lin",
        )
    } else if tracks_vault(h) {
        let (a, b) = match h.vault {
            Vault::Unstarted => ("Meet the Vault Tender", "Northwest of the Western Shrine"),
            Vault::Ward => (
                "Raise the bronze ward",
                "Find the lever past the south arch",
            ),
            Vault::Trial => ("Defeat the Vaultkeeper", "Move off the lines or parry late"),
            Vault::Claim => ("Claim the Ward Pendant", "Return to the Vault Tender"),
            Vault::Complete => ("Vault cleared", "Equip the pendant in your pack"),
        };
        ("Lantern Vault", a, b)
    } else if tracks_quay(h) {
        let (a, b) = match h.quay {
            Quay::Unstarted => ("Find Harbormaster Lian", "Follow the street to the plaza"),
            Quay::Inspect => ("Read the mooring ledger", "Visit the west landing"),
            Quay::Report => ("Report back to Lian", "Return to the harbor plaza"),
            Quay::Complete => ("Harbor delivery complete", "Payment received"),
        };
        ("Moonwater Quay", a, b)
    } else if h.quest == Quest::Complete {
        let (a, b) = match h.expedition {
            Expedition::Dormant => ("Meet Archivist Suyin", "Southeast of Reed Bridge"),
            Expedition::Hunt => (
                "Defeat the Windglass Sentinel",
                "Sidestep gusts. Leave pulse rings.",
            ),
            Expedition::Attune => ("Relight the beacon", "South end of the court"),
            Expedition::Claim => ("Claim Windglass Resonance", "Return to Archivist Suyin"),
            Expedition::Complete => ("The valley is secure", "Review your journey in the log"),
        };
        ("Windglass", a, b)
    } else {
        let (a, b) = match h.quest {
            Quest::Unstarted => ("Meet Elder Lin", "Western Shrine    ·    WASD to move"),
            Quest::Hunt(n) => {
                return Objective {
                    title: "The Lantern Oath",
                    action: format!("Defeat Reed Raiders    {n} / 3"),
                    hint: "Cross Reed Bridge    ·    J, K or H",
                };
            }
            Quest::Return => ("Report to Elder Lin", "Return to the Western Shrine"),
            Quest::Trial => (
                "Defeat the Iron Warden",
                "Northeast camp    ·    G to guard",
            ),
            Quest::Claim => ("Light the valley lantern", "Speak to Elder Lin"),
            Quest::Complete => unreachable!(),
        };
        ("The Lantern Oath", a, b)
    };
    Objective {
        title,
        action: action.into(),
        hint,
    }
}

fn quest(g: HudLayout, h: &Hero, interactive: bool, out: &mut HudEvent) {
    let u = g.u;
    let r = g.quest;
    let hot = interactive && u.hit(r);
    let o = objective(h);
    wash(
        u,
        Rect::new(r.x + 21., 0., u.w - r.x - 21., r.bottom() - 15.),
        141.,
        84.,
        opacity(INK, if hot { 1. } else { 0.91 }),
    );
    polygon(u, vec2(r.x + 5., r.y + 10.), 4, 5., 0., SILK);
    polygon(u, vec2(r.x + 5., r.y + 10.), 4, 2.3, 0., INK);
    u.serif(o.title, r.x + 18., r.y + 16., 16.5, SILK);
    rule(u, r.x + 1., r.y + 24., r.w - 2., HAIRLINE);
    u.typefit(&o.action, r.x + 1., r.y + 43., r.w - 2., 14., IVORY);
    u.typefit(
        if hot { "L   Open journal" } else { o.hint },
        r.x + 1.,
        r.y + 62.,
        r.w - 2.,
        11.5,
        SOFT,
    );
    if hot && u.clicked(r) {
        open_log(out);
    }
}

fn open_log(out: &mut HudEvent) {
    CHAPTER_ONE_LOG.set(false);
    POST_LOG.set(None);
    CITY_LOG.set(None);
    VAULT_LOG.set(None);
    out.open = Some(Overlay::Journal);
}

#[derive(Default)]
struct Notice {
    hero: u64,
    text: String,
    since: f64,
    last_seen: f64,
}
thread_local! {
    static NOTICE: RefCell<Notice> = RefCell::new(Notice::default());
}

fn with_notice(h: &Hero, render: impl FnOnce(&str, f32)) {
    NOTICE.with(|cache| {
        let mut n = cache.borrow_mut();
        let now = get_time();
        if n.hero != h.id || n.text != h.notice || now - n.last_seen > 0.75 {
            n.hero = h.id;
            n.text.clone_from(&h.notice);
            n.since = now;
        }
        n.last_seen = now;
        let age = (now - n.since) as f32;
        if !n.text.is_empty() && age < 4.9 {
            let alpha = (4.9 - age).clamp(0., 1.);
            if n.text.contains("Lantern Fox") {
                render(&n.text.replace("Lantern Fox", "Lantern Wolf"), alpha);
            } else {
                render(&n.text, alpha);
            }
        }
    });
}

// The prompts mirror TALK precedence and ranges. In particular, trade is an
// immediate purchase, not a shop window: show the price before a player presses E.
#[cfg(test)]
fn interaction(h: &Hero, road: &RoadEvent) -> Option<std::borrow::Cow<'static, str>> {
    priced_interaction(h, road, road.tonic_price())
}
fn priced_interaction(
    h: &Hero,
    road: &RoadEvent,
    price: u32,
) -> Option<std::borrow::Cow<'static, str>> {
    use std::borrow::Cow::{Borrowed, Owned};
    if h.at.distance(world::TRADER) <= 64. {
        if h.post == Post::Carry {
            return Some(Borrowed("Deliver to Wen   ·   18 silver"));
        }

        let offer = if h.tonics >= 9 {
            "Tonics full"
        } else if h.coins < price {
            "Not enough silver"
        } else {
            "Buy a trail tonic"
        };
        return Some(Owned(format!("{offer}   ·   {price} silver each")));
    }
    if let Some(label) = road.prompt(h) {
        return Some(Borrowed(label));
    }
    npc_or_quest(h).map(Borrowed)
}

fn npc_or_quest(h: &Hero) -> Option<&'static str> {
    let near = |p: Point, r: f32| h.at.distance(p) <= r;
    if lantern_vale::guild::at_board(h.at) {
        Some("Read market notice")
    } else if near(post::MEI, post::TALK_RANGE) {
        Some(if h.post == Post::Unstarted {
            "Take Mei’s linen parcel"
        } else {
            "Speak to Mei"
        })
    } else if near(post::REN, post::TALK_RANGE) {
        Some(if h.post == Post::Carry {
            "Deliver to Ren   ·   8 silver + up to 2 tonics"
        } else {
            "Speak to Keeper Ren"
        })
    } else if near(vault::KEEPER, 55.) {
        Some(if h.vault == Vault::Claim {
            "Claim the Ward Pendant"
        } else {
            "Speak to the Vault Tender"
        })
    } else if near(vault::LEVER, 37.) && h.vault == Vault::Ward {
        Some("Raise the bronze ward")
    } else if near(city::STEWARD, 56.) {
        Some(if h.quay == Quay::Report {
            "Return the mooring ledger"
        } else {
            "Speak to Harbormaster Lian"
        })
    } else if near(city::DOCK, 46.) && h.quay == Quay::Inspect {
        Some("Read the mooring ledger")
    } else if near(expedition::KEEPER, 65.) {
        Some(if h.expedition == Expedition::Claim {
            "Claim Windglass Resonance"
        } else {
            "Speak to Archivist Suyin"
        })
    } else if near(expedition::BEACON, 52.) && h.expedition == Expedition::Attune {
        Some("Relight the beacon")
    } else if near(world::ELDER, 75.) {
        Some(match h.quest {
            Quest::Unstarted => "Speak to Elder Lin",
            Quest::Return => "Report the hunt to Elder Lin",
            Quest::Claim => "Light the valley lantern",
            _ => "Speak to Elder Lin",
        })
    } else {
        None
    }
}
// A newly accepted task displaces the old "speak" prompt while the giver is
// still in range. E remains available for optional dialogue, but the prominent
// button now leads to the next step rather than repeating the previous one.
fn route_prompt(h: &Hero) -> Option<&'static str> {
    // The post and Lin's outer talk radius overlap along the market road.
    if lantern_vale::guild::at_board(h.at) || h.at.distance(post::MEI) <= post::TALK_RANGE {
        return None;
    }
    if h.warden_measure == world::WardenMeasure::Accepted && h.at.distance(world::ELDER) <= 75. {
        return Some("Locate the Iron Warden");
    }
    if tracks_vault(h) {
        if h.vault == Vault::Ward && h.at.distance(vault::KEEPER) <= 55. {
            return Some("Locate the bronze ward");
        }
    } else if tracks_quay(h) {
        if h.quay == Quay::Inspect && h.at.distance(city::STEWARD) <= 56. {
            return Some("Locate the mooring ledger");
        }
        if h.quay == Quay::Report && h.at.distance(city::DOCK) <= 46. {
            return Some("Find the harbor plaza");
        }
    } else if h.quest == Quest::Complete {
        if h.expedition == Expedition::Hunt && h.at.distance(expedition::KEEPER) <= 65. {
            return Some("Locate the Windglass Sentinel");
        }
        if h.expedition == Expedition::Claim && h.at.distance(expedition::BEACON) <= 52. {
            return Some("Find Archivist Suyin");
        }
    } else if h.at.distance(world::ELDER) <= 75. {
        return match h.quest {
            Quest::Hunt(_) => Some("Locate the Reed Raiders"),
            Quest::Trial => Some("Locate the Iron Warden"),
            _ => None,
        };
    }
    None
}

#[derive(Clone, Copy)]
enum Prompt {
    Gather(u8),
    Bench,
    Recipes,
    Talk,
    Map,
    Pack,
    Cargo,
}
fn prompt(g: HudLayout, action: &str, kind: Prompt, interactive: bool, out: &mut HudEvent) {
    let u = g.u;
    let w = (u.text_w(action, 13.) + 48.).min(g.notice.w);
    let r = Rect::new((u.w - w) * 0.5, g.notice.y + 2., w, 30.);
    let hot = interactive && u.hit(r);
    wash(u, r, 27., 6., if hot { INK_LIGHT } else { INK });
    let key = Rect::new(r.x + 5., r.y + 5., 20., 20.);
    u.fill(key, if hot { IVORY } else { SILK });
    centered(
        u,
        match kind {
            Prompt::Talk | Prompt::Gather(_) | Prompt::Bench => "E",
            Prompt::Recipes => "F6",
            Prompt::Map => "M",
            Prompt::Pack => "I",
            Prompt::Cargo => "L",
        },
        key.x + 10.,
        key.y + 14.5,
        13.,
        INK,
    );
    u.typefit(action, r.x + 35., r.y + 20., r.w - 40., 13., IVORY);
    if hot && u.clicked(r) {
        match kind {
            Prompt::Talk => out.action = TALK,
            Prompt::Bench | Prompt::Recipes => out.open = Some(Overlay::Works),
            Prompt::Gather(id) => out.work = Some(lantern_vale::works::WorkAction::Gather(id)),
            Prompt::Map => {
                super::atlas::reset_selection();
                out.open = Some(Overlay::Map);
            }
            Prompt::Pack => out.open = Some(Overlay::Pack),
            Prompt::Cargo => {
                open_log(out);
                POST_LOG.set(Some(true));
            }
        }
    }
}

fn caption(g: HudLayout, text: &str, alpha: f32, above: bool) {
    let u = g.u;
    let mut r = g.notice;
    let size = 12.5;
    let w = (u.text_w(text, size) + 20.).clamp(66., r.w);
    let wraps = u.text_w(text, size) > w - 19.9;
    r.x = (u.w - w) * 0.5;
    r.w = w;
    r.h = if wraps { 38. } else { 25. };
    r.y = g.deck.y - r.h - 8. - if above { 37. } else { 0. };
    wash(u, r, 27., 8., opacity(INK, alpha));
    let color = opacity(IVORY, alpha);
    if wraps {
        u.two_lines(text, r.x + 10., r.y + 14., r.w - 20., size, color);
    } else {
        centered(u, text, u.w * 0.5, r.y + 16.5, size, color);
    }
}

// A few hand-cut, two-tone silhouettes, rather than generic pictograms.
// The second mark is specific to the currently equipped school's technique.
fn emblem(u: Layout, c: Vec2, i: usize, s: School, tint: Color, accent: Color) {
    let p = |x: f32, y: f32| c + vec2(x, y);
    let tri = |a: Vec2, b: Vec2, d: Vec2, col| draw_triangle(a * u.k, b * u.k, d * u.k, col);
    let stroke = |ax, ay, bx, by, width, col| u.line(p(ax, ay), p(bx, by), width, col);
    let dot = |x, y, r, col| u.circle(c.x + x, c.y + y, r, col);
    match i {
        0 => {
            tri(p(-5., 2.), p(10., -11.), p(6., -3.), tint);
            tri(p(-5., 2.), p(6., -3.), p(-2., 5.), tint);
            stroke(-9., 9., -3., 3., 2.4, accent);
            stroke(-10., 4., -4., 10., 1., accent);
            stroke(-8., -1., 1., 8., 2., accent);
            stroke(-2., 2., 6., -6., 0.75, INK);
        }
        1 => match s {
            School::JadeBlade => {
                for j in 0..11 {
                    let curve = |n: f32, radius: f32| {
                        let a = -2.1 + n * 0.34;
                        p(-1. + radius * a.cos(), radius * a.sin())
                    };
                    let t = j as f32;
                    tri(curve(t, 11.), curve(t + 1., 11.), curve(t, 6.), tint);
                    tri(curve(t + 1., 11.), curve(t + 1., 6.), curve(t, 6.), tint);
                }
                tri(p(-11., 4.), p(1., -4.), p(-5., 4.), accent);
            }
            School::MistFan => {
                for j in -3..=3 {
                    let rib = |a: f32| p(a.sin() * 15., 8. - a.cos() * 16.);
                    let a = j as f32 * 0.24;
                    tri(p(0., 8.), rib(a - 0.101), rib(a + 0.101), tint);
                }
                dot(0., 8., 2., accent);
            }
            School::StoneStaff => {
                dot(0., -8., 2.5, accent);
                dot(0., -1., 6., tint);
                tri(p(-6., 0.), p(5., 0.), p(-8., 5.), tint);
                tri(p(5., -1.), p(8., 5.), p(-8., 5.), tint);
                stroke(-9., 7., 9., 7., 1.7, accent);
                dot(0., 9., 1.8, tint);
            }
        },
        2 => {
            for (j, y) in [(0, -7.), (1, -1.), (2, 5.)] {
                let x = 11. - j as f32 * 3.;
                tri(
                    p(-12., y + 2.),
                    p(x, y - 2.),
                    p(x - 5., y + 2.),
                    if j == 1 { accent } else { tint },
                );
            }
        }
        3 => {
            for d in [-1., 1.] {
                tri(p(0., -10.), p(d * 9., -6.), p(0., 10.), tint);
                tri(p(0., 10.), p(d * 9., -6.), p(d * 7., 3.), tint);
                stroke(0., -6., d * 5., -4., 1.5, INK);
                stroke(d * 5., -4., d * 4., 1., 1.5, INK);
                stroke(d * 4., 1., 0., 5., 1.5, INK);
            }
            polygon(u, c, 4, 2.5, 0., accent);
        }
        _ => {
            dot(-1., -4., 4.5, tint);
            dot(-1., 4., 6.5, tint);
            stroke(-4., -10., 2., -10., 2.2, accent);
            stroke(-6., -0.5, 4., -0.5, 2., accent);
            stroke(4., 0., 8., 5., 1.5, accent);
            stroke(4., 0., 9., 1., 1.5, accent);
        }
    }
}

// The same v23 client can still join a host that predates the art for the wolf.
fn companion_notice(text: &str) -> bool {
    text.starts_with("Ember Mark")
        || text.starts_with("Ember Ward")
        || text
            .strip_prefix("Lantern Wolf ")
            .or_else(|| text.strip_prefix("Lantern Fox "))
            .is_some_and(|rest| {
                ["blocked", "pounced", "restored"]
                    .iter()
                    .any(|v| rest.starts_with(v))
            })
}

fn dock(
    g: HudLayout,
    h: &Hero,
    v: &View,
    online: bool,
    interactive: bool,
    sparring: bool,
    auto_attack: bool,
    target: Option<&world::Foe>,
    out: &mut HudEvent,
) {
    let tip = skills::draw(g, h, interactive, sparring, target, out);
    let tip = spoils_bar::draw(g, h, interactive, auto_attack, out).or(tip);
    // Only Lin’s conversation replaces the dock prompt. Other NPCs still
    // need the purchase price or review links, even while speaking.
    if dialogue::lin_speaking(h) {
        return;
    }
    if let Some(tip) = tip {
        caption(g, &tip, 1., false);
    } else if sparring {
        if companion_notice(&h.notice) {
            with_notice(h, |text, alpha| caption(g, text, alpha, false));
        } else if !g.compact {
            caption(
                g,
                "J strike  /  K and H arts  /  G guard  /  F7 retry",
                1.,
                false,
            );
        }
    } else {
        let action = if v.waygates
            && let Some(gate) = lantern_vale::waygate::nearby(h.at)
        {
            let caption = if h.threatened || h.wild_joined {
                "Waygate unavailable in combat".into()
            } else if v.road_event.carrying(h.id) {
                "Deliver the crossing bundle by road".into()
            } else if let Some(reason) = gate.lock_reason(h) {
                reason.into()
            } else {
                format!(
                    "Cross to {}",
                    lantern_vale::waygate::GATES[gate.destination].label
                )
                .into()
            };
            Some((caption, Prompt::Talk))
        } else if let Some(join) = hunt::prompt(h, v) {
            Some((join.into(), Prompt::Talk))
        } else if let Some((text, kind)) = yard::interaction(h, &v.works) {
            Some((text.into(), kind))
        } else if h.post == Post::Carry && h.at.distance(post::MEI) <= post::TALK_RANGE {
            Some(("Review the linen delivery".into(), Prompt::Cargo))
        } else if h.quest == Quest::Complete && h.oath.is_none() && oath::lin_available(h) {
            Some(("Choose your oath in the pack".into(), Prompt::Pack))
        } else if !online
            && h.warden_measure == world::WardenMeasure::Claim
            && oath::lin_available(h)
        {
            Some(("Claim Warden's Measure".into(), Prompt::Talk))
        } else if !online
            && h.warden_measure.unstarted()
            && h.oath.is_some()
            && h.seal_unlocked
            && h.warden_wins > 0
            && oath::lin_available(h)
        {
            Some(("Take the Warden's Measure".into(), Prompt::Talk))
        } else if let Some(route) = route_prompt(h) {
            Some((route.into(), Prompt::Map))
        } else {
            priced_interaction(h, &v.road_event, v.tonic_price()).map(|text| (text, Prompt::Talk))
        };
        // At phone-height windows use the prompt row itself for the board's
        // reply. Chat occupies the row immediately above the prompt.
        let mut board_reply = false;
        with_notice(h, |text, alpha| {
            if g.compact
                && g.u.h < 405.
                && text.starts_with("Jade Pass Board:")
                && lantern_vale::guild::at_board(h.at)
            {
                caption(g, text, alpha, false);
                board_reply = true;
                return;
            }
            // Do not repeat the tutorial over the same live E prompt.
            if !dialogue::is_reply(text)
                && text != "Elder Lin is ahead. Press E to begin The Lantern Oath."
                && text != "Speak to Elder Lin to begin."
                && !(g.compact && action.is_some() && g.u.h < 405.)
            {
                caption(g, text, alpha, action.is_some());
            }
        });
        if !board_reply && let Some((text, kind)) = &action {
            prompt(g, text, *kind, interactive, out);
        }
    }
}

fn compact_nav_name(
    full: &'static str,
    compact: &'static str,
    width: f32,
    measure: impl Fn(&str) -> f32,
) -> &'static str {
    if measure(full) <= width {
        full
    } else {
        compact
    }
}

fn footer(
    g: HudLayout,
    h: &Hero,
    v: &View,
    online: bool,
    display: Display,
    scene_percent: Option<u32>,
    interactive: bool,
    activities: bool,
    out: &mut HudEvent,
) {
    let u = g.u;
    let l = g.location;
    let mut status = if online {
        let mode = if super::INVITED.get() {
            "Host save"
        } else {
            "Guest"
        };
        format!("{mode}   ·   {} in valley", v.heroes.len())
    } else {
        format!("{} silver", h.coins)
    };
    if display.fps {
        status.push_str(&format!("   ·   {} FPS", get_fps()));
        if let Some(pct) = scene_percent.filter(|p| *p < 100) {
            status.push_str(&format!(" · 3D {pct}%"));
        }
    }
    wash(
        u,
        Rect::new(0., l.y + 8., l.right() - 74., u.h - l.y - 8.),
        141.,
        68.,
        opacity(INK, 0.85),
    );
    if g.compact {
        u.typefit(
            &format!("{}  ·  {status}", place(h)),
            l.x,
            l.y + 15.,
            l.w - 8.,
            12.,
            IVORY,
        );
    } else {
        u.serif(place(h), l.x, l.y + 17., 17., IVORY);
        let c = vec2(l.x + 6., l.y + 33.);
        if online {
            polygon(u, c, 4, 5., 0., SILK);
            polygon(u, c, 4, 2.7, 0., INK);
        } else {
            // Square-hole coin, distinct from the destination marker.
            polygon(u, c, 20, 6., 0., BRONZE);
            polygon(u, c, 20, 5., 0., SILK);
            polygon(u, c, 4, 2.6, 45., INK);
        }
        u.typefit(&status, l.x + 19., l.y + 37., l.w - 19., 12., SILK);
    }
    let n = g.nav;
    wash(
        u,
        Rect::new(n.x + 13., n.y + 8., u.w - n.x - 13., u.h - n.y - 8.),
        110.,
        68.,
        opacity(INK, 0.85),
    );
    let width = n.w / 6.;
    let mut start = n.x;
    for (name, short, key, overlay) in [
        ("Journal", "Log", "L", Overlay::Journal),
        ("Pack", "Pack", "I", Overlay::Pack),
        if activities {
            ("Arena", "Arena", "0", Overlay::Activities)
        } else {
            ("Craft", "Craft", "F6", Overlay::Works)
        },
        ("Mastery", "Arts", "B", Overlay::Mastery),
        ("Atlas", "Map", "M", Overlay::Map),
        ("Menu", "Menu", "Esc", Overlay::Pause),
    ] {
        let width = width
            * if !activities {
                1.
            } else if overlay == Overlay::Activities {
                1.25
            } else {
                0.95
            };
        let r = Rect::new(start, n.y, width, n.h);
        start += width;
        let hot = interactive && u.hit(r);
        if hot && u.clicked(r) {
            if overlay == Overlay::Journal {
                open_log(out);
            } else {
                out.open = Some(overlay);
            }
        }
        let x = r.center().x;
        let face = Rect::new(r.x + 1., r.y + 1., r.w - 2., r.h - 3.);
        u.fill(face, if hot { INK_LIGHT } else { opacity(INK, 0.92) });
        let accent = if overlay == Overlay::Activities {
            FOCUS
        } else {
            HAIRLINE
        };
        rule(
            u,
            face.x + 2.,
            face.y,
            face.w - 4.,
            if hot { SILK } else { accent },
        );
        if g.compact {
            let size = 10.5;
            let kw = (u.text_w(key, 8.75) + 4.).max(10.5);
            let label = compact_nav_name(name, short, r.w - kw - 7., |s| u.text_w(s, size));
            let show_key = u.text_w(label, size) <= r.w - kw - 7.;
            let shift = if show_key { (kw + 3.) / 2. } else { 0. };
            centered(
                u,
                label,
                x - shift,
                r.y + 14.8,
                size,
                if hot { SILK } else { IVORY },
            );
            if show_key {
                keycap(
                    u,
                    Rect::new(r.right() - kw - 3.5, r.y + 4.2, kw, 11.7),
                    key,
                    8.75,
                    SILK,
                    hot,
                );
            }
        } else {
            let kw = (u.text_w(key, 12.) + 10.).max(20.);
            let has_symbol = r.w >= kw + 18.;
            if has_symbol {
                use super::iconography::{Inlay, glyph, navigation};
                glyph(
                    u,
                    vec2(r.x + 8.5, r.y + 10.),
                    0.51,
                    navigation(overlay),
                    Inlay {
                        face: SILK,
                        light: IVORY,
                        shade: INK,
                    },
                );
            }
            keycap(
                u,
                Rect::new(
                    if has_symbol {
                        r.right() - kw - 2.
                    } else {
                        x - kw * 0.5
                    },
                    r.y,
                    kw,
                    19.,
                ),
                key,
                12.,
                SILK,
                hot,
            );
            let size = if width < 42. { 10. } else { 11. };
            let name = compact_nav_name(name, short, r.w - 4., |s| u.text_w(s, size));
            centered(u, name, x, r.y + 35., size, if hot { SILK } else { IVORY });
        }
        if hot && overlay == Overlay::Activities {
            let text = "Arena and AI travelers";
            let tw = u.text_w(text, 11.) + 14.;
            let left = (x - tw * 0.5).min(u.w - tw - 4.).max(4.);
            let pill = Rect::new(left, r.y - 25., tw, 20.);
            u.fill(pill, INK);
            centered(u, text, pill.center().x, pill.y + 14., 11., SILK);
        }
    }
}

// Shared top-row layout protects the boss timer when a client is resized.
pub fn encounter(foe: &Foe, hero: &Hero) {
    let g = HudLayout::screen();
    let u = g.u;
    if foe.wild {
        return hunt::bar(g, foe, hero);
    }
    if foe.vault {
        return underkeep::bar(g, foe, hero);
    }
    let r = g.encounter;
    if foe.expedition || (foe.boss && !foe.vault) {
        return challenge::guardian_header(g, foe, hero);
    }
    let left = r.x + 11.;
    let right = r.right() - 11.;
    let width = right - left;
    let bar = Rect::new(left, r.y + 24., width, 7.);
    let hp = format!("{}/{} HP", foe.hp, foe.max_hp);
    let hp_w = u.text_w(&hp, 12.);
    let marked = foe.telegraph.is_some();
    let rim = if marked { SILK } else { HAIRLINE };
    u.fill(r, INK);
    rule(u, r.x + 1., r.y, r.w - 2., rim);
    u.typefit(
        foe.name(),
        left,
        r.y + 17.,
        (width - hp_w - 10.).max(1.),
        17.,
        IVORY,
    );
    u.text(&hp, right - hp_w, r.y + 17., 12., SOFT);
    let fraction = f32::from(foe.hp.min(foe.max_hp)) / f32::from(foe.max_hp.max(1));
    u.fill(bar, INK_LIGHT);
    if fraction > 0. {
        u.fill(Rect::new(bar.x, bar.y, bar.w * fraction, bar.h), LIFE);
        rule(u, bar.x, bar.y, bar.w * fraction, opacity(IVORY, 0.30));
    }

    if let Some(t) = foe.telegraph {
        let secs = (f32::from(t.ticks) * world::TICK * 10.).ceil() / 10.;
        let clock = format!("{secs:.1}s");
        let timer_w = u.text_w(&clock, 14.);
        let warn = if secs <= 0.2 {
            Color::new(1., 0.67, 0.47, 1.)
        } else {
            SILK
        };
        u.typefit(
            &format!("{} · Dodge", t.kind.name()),
            left,
            r.y + 47.,
            (width - timer_w - 8.).max(1.),
            13.,
            warn,
        );
        u.text(&clock, right - timer_w, r.y + 47., 14., warn);
        let remain = f32::from(t.ticks.min(t.initial)) / f32::from(t.initial.max(1));
        rule(u, left, r.y + 54., width, HAIRLINE);
        rule(u, left, r.y + 54., width * remain, warn);
    } else {
        u.text("Target selected", left, r.y + 47., 12., SOFT);
    }
}

/// A scored Reed run uses the existing objective wing, not the enemy frame.
pub(crate) fn reed_contract_bounds(w: f32, h: f32) -> (Rect, bool) {
    let g = HudLayout::for_size(w.max(320.), h.max(220.));
    let mut r = g.u.bounds(g.quest);
    let encounter = g.u.bounds(g.encounter);
    let clear_at_side = r.x >= encounter.right() + 3.;
    let large = clear_at_side && w >= 820. && h >= 500. && r.w >= 206.;
    r.h = if large { 102. } else { r.h.min(65.) };
    (r, large)
}

/// Reed patrol target frame. The portrait carries a role glyph, not another
/// floating nameplate. Cast progress comes from the same tick as the ground tell.
pub fn reed_encounter(foe: &Foe, hero: &Hero, selected: bool) {
    use world::RaiderRole::{Cutter, Lancer, Sapper};
    let Some(role) = foe.raider_role() else {
        return;
    };
    let g = HudLayout::screen();
    let u = g.u;
    let r = g.encounter;
    let cast = foe.telegraph;
    let riposte = hero.riposte_against(foe.id);
    let alert = foe.sapper_interruptible(hero.at);
    let parry_now = cast
        .is_some_and(|t| t.ticks <= hero.parry_window_ticks() && t.contains(hero.at))
        && hero.guard_cooldown <= 1
        && hero.qi >= world::GUARD_COST;
    let accent = if riposte.is_some() || parry_now {
        GUARDING
    } else if alert {
        FOCUS
    } else if cast.is_some() {
        SILK
    } else if selected {
        GUARDING
    } else {
        HAIRLINE
    };
    wash(u, r, 21., 10., INK);
    let icon = vec2(r.x + 25., r.y + 26.);
    polygon(u, icon, 6, 18., 0., accent);
    polygon(u, icon, 6, 16., 0., INK_LIGHT);
    let stroke = |a: Vec2, b: Vec2, w, c| u.line(icon + a, icon + b, w, c);
    match role {
        Cutter => {
            stroke(vec2(-8., 7.), vec2(9., -10.), 3.4, IVORY);
            stroke(vec2(-8., 0.), vec2(-1., 7.), 2.2, SILK);
        }
        Lancer => {
            stroke(vec2(-8., 9.), vec2(7., -7.), 2.2, IVORY);
            stroke(vec2(1., -8.), vec2(10., -11.), 2.1, SILK);
            stroke(vec2(10., -11.), vec2(7., -2.), 2.1, SILK);
        }
        Sapper => {
            u.circle(icon.x - 1., icon.y + 2., 6., IVORY);
            stroke(vec2(1., -4.), vec2(7., -9.), 2.1, SILK);
            u.circle(icon.x + 8., icon.y - 10., 1.7, SILK);
        }
    }
    let x = r.x + 49.;
    let right = r.right() - 13.;
    let hp = format!("{} / {}", foe.hp, foe.max_hp);
    let hp_width = u.text_w(&hp, 12.);
    let marked = hero
        .fox_mark
        .is_some_and(|mark| mark.foe == foe.id && mark.ticks > 0);
    let title = if marked {
        format!("Reed {} · Ember Mark", role.name())
    } else {
        format!("Reed {}", role.name())
    };
    u.typefit(
        &title,
        x,
        r.y + 18.,
        (right - x - hp_width - 10.).max(80.),
        17.,
        IVORY,
    );
    u.text(&hp, right - hp_width, r.y + 18., 12., SOFT);
    let fraction = foe.hp.min(foe.max_hp) as f32 / foe.max_hp.max(1) as f32;
    let rail = right - x;
    u.fill(Rect::new(x, r.y + 25., rail, 6.), INK_LIGHT);
    u.fill(Rect::new(x, r.y + 25., rail * fraction, 6.), LIFE);
    if let Some(counter) = riposte {
        let secs = ((counter.ticks as f32 * world::TICK) * 10.).ceil() / 10.;
        let msg = format!("J  Riposte +{}  ·  {secs:.1}s", world::RIPOSTE_BONUS);
        u.typefit(&msg, x, r.y + 47., rail, 12., accent);
        rule(
            u,
            x,
            r.y + 53.,
            rail * f32::from(counter.ticks) / f32::from(world::RIPOSTE_TICKS),
            accent,
        );
    } else if let Some(t) = cast {
        let secs = ((t.ticks as f32 * world::TICK) * 10.).ceil() / 10.;
        let title = match role {
            Cutter => "Cleave",
            Lancer => "Thrust",
            Sapper => "Powder charge",
        };
        let hint = if parry_now {
            "G  Parry now"
        } else if alert {
            "J  Interrupt"
        } else {
            role.hint()
        };
        let msg = format!("{title} · {hint} · {secs:.1}s");
        u.typefit(&msg, x, r.y + 47., rail, 12., accent);
        rule(
            u,
            x,
            r.y + 53.,
            rail * (t.ticks.min(t.initial) as f32 / t.initial.max(1) as f32),
            accent,
        );
    } else {
        let msg = if selected {
            "Target selected"
        } else {
            "Reed patrol"
        };
        u.typefit(msg, x, r.y + 46., rail, 12., SOFT);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Practice {
    BondTrial(lantern_vale::bond::BondTrial),
    None,
    Warden,
    Sparring,
    RaiderPatrol,
    ReedContract,
    StormRehearsal,
    VaultRehearsal,
    GuideChapter,
}

fn actor_card_rect(g: HudLayout) -> Rect {
    let w = (g.u.w * 0.31).clamp(161., 237.);
    Rect::new(g.u.w - w - 13., g.quest.bottom() + 73., w, 105.)
}

pub(crate) fn pointer_over_hud(
    p: Vec2,
    inspect: bool,
    road: bool,
    court: bool,
    chat: bool,
) -> bool {
    let g = HudLayout::screen();
    let q = p / g.u.k;
    if [
        g.player, g.quest, g.deck, g.auto, g.bag, g.xp, g.nav, g.notice,
    ]
    .into_iter()
    .any(|r| r.contains(q))
        || g.map.is_some_and(|r| r.contains(q))
    {
        return true;
    }
    if inspect && actor_card_rect(g).contains(q) {
        return true;
    }
    if road && Rect::new(g.player.x, g.player.bottom() + 5., g.player.w, 64.).contains(q) {
        return true;
    }
    if court && Rect::new(g.deck.center().x - 86., g.deck.bottom() + 2., 172., 20.).contains(q) {
        return true;
    }
    // Other context-sensitive HUD buttons have priority. Keep their
    // anchors out of movement without claiming the open center/depth.
    (q.x > g.u.w - 125. && q.y < g.deck.y) || (chat && q.x < 213. && q.y > g.u.h * 0.73)
}

pub(crate) fn inspect_actor_card(h: &Hero, interactive: bool) -> bool {
    let g = HudLayout::screen();
    let u = g.u;
    let r = actor_card_rect(g);
    u.fill(r, INK);
    rule(u, r.x + 1., r.y, r.w - 2., FOCUS);
    let x = r.x + 8.;
    u.typefit(&h.name, x, r.y + 16., r.w - 37., 14., IVORY);
    let close = Rect::new(r.right() - 25., r.y + 3., 22., 19.);
    keycap(u, close, "×", 14., SILK, interactive && u.hit(close));
    u.typefit(
        &format!(
            "Lv {}  ·  {}  ·  PWR {}",
            h.level,
            h.school.name(),
            h.power_rating()
        ),
        x,
        r.y + 31.,
        r.w - 16.,
        11.,
        SILK,
    );
    let track = |y: f32, hint: String, frac: f32, color: Color| {
        u.typefit(&hint, x, y, r.w - 16., 11., IVORY);
        u.fill(Rect::new(x, y + 4., r.w - 17., 4.), INK_LIGHT);
        u.fill(
            Rect::new(x, y + 4., (r.w - 17.) * frac.clamp(0., 1.), 4.),
            color,
        );
    };
    track(
        r.y + 46.,
        format!("HP  {} / {}", h.hp, h.max_hp),
        f32::from(h.hp) / f32::from(h.max_hp.max(1)),
        LIFE,
    );
    track(
        r.y + 65.,
        format!("Qi / MP  {} / 100", h.qi),
        f32::from(h.qi) / 100.,
        FOCUS,
    );
    let gear = format!(
        "Gear: {}{}",
        h.gear.name(),
        if h.ward_pendant {
            " · Ward Pendant"
        } else {
            ""
        }
    );
    u.typefit(&gear, x, r.y + 88., r.w - 16., 11., SOFT);
    if h.seal_equipped {
        u.typefit("Warden Seal equipped", x, r.y + 100., r.w - 16., 9., SOFT);
    }
    interactive && u.clicked(close)
}

pub(crate) fn nearest_traveler(view: &View, h: &Hero) -> Option<(u64, Point)> {
    view.heroes
        .iter()
        .filter(|peer| peer.id != h.id && peer.hp > 0)
        .min_by(|a, b| {
            h.at.distance(a.at)
                .total_cmp(&h.at.distance(b.at))
                .then(a.id.cmp(&b.id))
        })
        .map(|peer| (peer.id, peer.at))
}

pub(crate) fn living_road_badge(
    s: world::road_company::RoadPopulation,
    v: &View,
    h: &Hero,
    interactive: bool,
) -> Option<Point> {
    let g = HudLayout::screen();
    let u = g.u;
    let r = Rect::new(g.player.x, g.player.bottom() + 5., g.player.w, 64.);
    wash(u, r, 11., 5., INK);
    u.typefit(
        &format!("LIVING ROAD  /  {} AI", s.travelers),
        r.x + 7.,
        r.y + 13.,
        r.w - 14.,
        11.,
        SILK,
    );
    u.typefit(
        &format!("{} deliveries · {} hunting", s.delivered, s.hunting),
        r.x + 7.,
        r.y + 26.,
        r.w - 14.,
        10.,
        SOFT,
    );
    let (id, at) = nearest_traveler(v, h)?;
    let nearest = v.heroes.iter().find(|peer| peer.id == id)?;
    let distance = at.distance(h.at);
    let msg = if distance <= 22. {
        format!("{} is nearby", nearest.name)
    } else {
        let heading = (at.x - h.at.x).atan2(h.at.z - at.z);
        let sector = (heading / std::f32::consts::FRAC_PI_4).round() as i32;
        let bearing = ["N", "NE", "E", "SE", "S", "SW", "W", "NW"][sector.rem_euclid(8) as usize];
        format!("{} · {bearing}", nearest.name)
    };
    let action = Rect::new(r.x + 7., r.y + 32., r.w - 14., 27.);
    let hot = interactive && distance > 22. && u.hit(action);
    u.fill(action, if hot { INK_LIGHT } else { INK });
    u.typefit(
        &msg,
        action.x + 6.,
        action.y + 12.,
        action.w - 12.,
        11.,
        IVORY,
    );
    u.typefit(
        if distance > 22. {
            "Click to walk toward traveler"
        } else {
            "Nearest traveler"
        },
        action.x + 6.,
        action.y + 23.,
        action.w - 12.,
        9.,
        SOFT,
    );
    (hot && u.clicked(action)).then_some(at)
}

pub(crate) fn class_trial_hud(
    hero: &Hero,
    target: Option<&world::Foe>,
    interactive: bool,
) -> HudEvent {
    let g = HudLayout::screen();
    let u = g.u;
    let mut out = HudEvent::default();
    out.inspect = vitals(g, hero, interactive, false, &mut out);
    let tip = skills::draw(g, hero, interactive && hero.hp > 0, true, target, &mut out);
    if let Some(tip) = tip {
        wash(u, g.notice, 24., 6., INK);
        u.typefit(
            &tip,
            g.notice.x + 10.,
            g.notice.y + 23.,
            g.notice.w - 20.,
            13.,
            IVORY,
        );
    }
    // Try Class doesn't use the persistent game's location/status footer. Use
    // that quiet strip for inputs players can discover without hovering.
    let hint = if g.compact {
        "WASD Move  ·  Tab Target  ·  F7 Retry"
    } else {
        "WASD Move  ·  Click / Tab Target  ·  Right-drag Camera  ·  F7 Retry"
    };
    let size = 11.5;
    let text_width = u.text_w(hint, size);
    let y = (g.deck.bottom() + 16.).min(u.h - 5.);
    let chip = Rect::new(
        (u.w - text_width) * 0.5 - 8.,
        y - 11.,
        text_width + 16.,
        16.,
    );
    u.fill(chip, opacity(INK, 0.89));
    centered(u, hint, chip.center().x, y, size, SOFT);
    out
}

pub(crate) fn bot_court_hud(
    h: &Hero,
    foe: Option<&Hero>,
    v: &View,
    s: &world::bot_court::Status,
    interactive: bool,
) -> HudEvent {
    let g = HudLayout::screen();
    let u = g.u;
    let mut event = HudEvent::default();
    vitals(g, h, false, false, &mut event);
    let r = g.quest;
    wash(u, r, 24., 12., INK);
    let score_width = r.w - if r.w >= 184. { 88. } else { 18. };
    u.typefit(
        "BOT COURT ARENA",
        r.x + 9.,
        r.y + 16.,
        score_width,
        12.,
        SILK,
    );
    u.typefit(
        &format!("#{} · {} pts · {} falls", s.place, s.points, s.deaths),
        r.x + 9.,
        r.y + 36.,
        score_width,
        15.,
        IVORY,
    );
    u.typefit(
        &format!("Leader: {} · {}", s.leader, s.leader_points),
        r.x + 9.,
        r.y + 55.,
        score_width,
        11.,
        SOFT,
    );
    u.typefit(
        "OFFLINE · UNRANKED",
        r.x + 9.,
        r.y + 69.,
        score_width,
        9.,
        SOFT,
    );
    if s.respawn > 0 {
        let t = (s.respawn as f32 * world::TICK * 10.).ceil() / 10.;
        let r = g.encounter;
        wash(u, r, 18., 10., INK);
        u.typefit(
            &format!("Returning in {t:.1}s"),
            r.x + 14.,
            r.y + 26.,
            r.w - 28.,
            18.,
            IVORY,
        );
    } else if let Some(warning) = &s.threat {
        let r = g.encounter;
        let seconds = (warning.ticks as f32 * world::TICK * 10.).ceil() / 10.;
        wash(u, r, 18., 10., INK);
        u.typefit(
            &format!("{}  ·  {}", warning.source, warning.art),
            r.x + 14.,
            r.y + 23.,
            r.w - 28.,
            16.,
            SILK,
        );
        u.typefit(
            &format!("{seconds:.1}s  ·  G Guard  /  Space Dodge"),
            r.x + 14.,
            r.y + 48.,
            r.w - 28.,
            13.,
            IVORY,
        );
    } else if s.shield > 0 {
        let r = g.encounter;
        wash(u, r, 18., 10., INK);
        u.typefit(
            "Spawn protection",
            r.x + 14.,
            r.y + 24.,
            r.w - 28.,
            16.,
            GUARDING,
        );
        u.typefit(
            "Reposition now. Attacks are disabled.",
            r.x + 14.,
            r.y + 47.,
            r.w - 28.,
            12.,
            SOFT,
        );
    } else if let Some(foe) = foe.filter(|p| p.hp > 0) {
        let r = g.encounter;
        wash(u, r, 18., 10., INK);
        u.typefit(
            &format!("{} · {}/{} HP", foe.name, foe.hp, foe.max_hp),
            r.x + 14.,
            r.y + 24.,
            r.w - 28.,
            16.,
            IVORY,
        );
        u.fill(
            Rect::new(
                r.x + 14.,
                r.y + 32.,
                (r.w - 28.) * foe.hp as f32 / foe.max_hp.max(1) as f32,
                5.,
            ),
            LIFE,
        );
        let tactic = if foe.vow_ticks > 0 {
            "Ward ready. Wait it out."
        } else {
            match foe.school {
                School::JadeBlade => "Closes for burst",
                School::MistFan => "Fights at range",
                School::StoneStaff => "Shields and recovers",
            }
        };
        let details = format!("{}  ·  {tactic}", world::bot_court::role(foe.school));
        u.typefit(&details, r.x + 14., r.y + 52., r.w - 28., 11., SOFT);
    }
    let _ = skills::draw(g, h, interactive && s.respawn == 0, true, None, &mut event);
    let link = Rect::new(g.deck.center().x - 86., g.deck.bottom() + 2., 172., 20.);
    let hot = interactive && u.hit(link);
    u.fill(link, if hot { INK_LIGHT } else { INK });
    centered(
        u,
        "Activities  [0]",
        link.center().x,
        link.y + 14.,
        12.,
        IVORY,
    );
    if hot && u.clicked(link) {
        event.open = Some(Overlay::Activities);
    }
    let live = v.heroes.iter().filter(|p| p.id != h.id && p.hp > 0).count();
    centered(
        u,
        &format!("{live}/{} AI active · Tab to target · No save", s.bots),
        u.w * 0.5,
        g.deck.y - 13.,
        12.,
        IVORY,
    );

    // Real positions, not illustrative dots. Keep the compact viewport clear.
    let size = 74.;
    if r.w >= size + 110. {
        let radar = vec2(r.right() - size * 0.5 - 3., r.center().y);
        let center = world::bot_court::CENTER;
        polygon(u, radar, 32, size * 0.48, 0., INK);
        polygon(u, radar, 32, size * 0.44, 0., HAIRLINE);
        polygon(u, radar, 32, size * 0.42, 0., INK_LIGHT);
        for p in v.heroes.iter().filter(|p| p.hp > 0 || p.id == h.id) {
            let shift = vec2(p.at.x - center.x, p.at.z - center.z).clamp_length_max(117.);
            let q = radar + shift * (size * 0.40 / 117.);
            let (radius, color) = if p.id == h.id {
                (3.4, IVORY)
            } else if Some(p.id) == foe.map(|f| f.id) {
                (3., SILK)
            } else {
                (1.8, FOCUS)
            };
            polygon(u, q, 8, radius, 0., color);
        }
    }
    event
}

fn bond_results(g: HudLayout, h: &Hero, run: lantern_vale::bond::BondTrial, warden_alive: bool) {
    use lantern_vale::bond::BondOutcome;
    let u = g.u;
    let r = g.quest;
    let r = Rect::new(r.x, r.y, r.w, if g.compact { 121. } else { 145. });
    wash(u, r, 62., 7., INK);
    let x = r.x + 8.;
    let y = r.y;
    let w = r.w - 16.;
    let headline = match run.outcome {
        BondOutcome::Fighting if !run.engaged => "BOND TRIAL · ATTACK TO START",
        BondOutcome::Fighting => "BOND TRIAL · NO SAVE",
        BondOutcome::Paired => "BOND TRIAL · PAIRED CLEAR",
        BondOutcome::Unpaired => "WARDEN DOWN · BOND INCOMPLETE",
        BondOutcome::KnockedOut => "BOND TRIAL · KNOCKED OUT",
    };
    u.typefit(headline, x, y + 15., w, 12., SILK);
    rule(u, x, y + 22., w, HAIRLINE);
    for (i, (label, amount)) in [
        ("Assault pounce", run.pounce_damage),
        ("Guard intercept", run.guard_damage),
        ("Defeat the Warden", u16::from(!warden_alive)),
    ]
    .into_iter()
    .enumerate()
    {
        let row = y + 39. + i as f32 * 16.;
        u.typefit(label, x + 14., row, w - 43., 12., IVORY);
        let at = vec2(x + 4., row - 4.);
        polygon(
            u,
            at,
            4,
            3.6,
            0.,
            if amount > 0 { GUARDING } else { HAIRLINE },
        );
        if amount > 0 && i < 2 {
            let value = amount.to_string();
            u.text(
                &value,
                r.right() - 9. - u.text_w(&value, 11.),
                row,
                11.,
                GUARDING,
            );
        }
    }
    let hint = match h.school {
        School::JadeBlade => "Two strikes, then time Reed Flash",
        School::MistFan => "Line up Warden and foil for H",
        School::StoneStaff => "H just before impact to refresh K",
    };
    if !g.compact {
        rule(u, x, y + 80., w, HAIRLINE);
        u.typefit(hint, x, y + 96., w, 12., IVORY);
        u.typefit("Shift+B  Wolf posture", x, y + 115., w, 11., SOFT);
    } else {
        u.typefit("Shift+B  Wolf posture", x, y + 92., w, 11., SOFT);
    }
    u.typefit(
        "1/2/3  Class    F7  Retry",
        x,
        r.bottom() - 9.,
        w,
        11.,
        SOFT,
    );
}

pub fn hud(
    h: &Hero,
    v: &View,
    online: bool,
    display: Display,
    scene_percent: Option<u32>,
    interactive: bool,
    trade_success: bool,
    practice: Practice,
    chapter_guiding: bool,
    auto_attack: bool,
    activities: bool,
    target: Option<&world::Foe>,
) -> HudEvent {
    let g = HudLayout::screen();
    let mut out = HudEvent::default();
    let sparring = matches!(practice, Practice::Sparring | Practice::ReedContract);
    out.inspect = vitals(g, h, interactive && !dialogue_active(), !sparring, &mut out);
    let patrol = matches!(practice, Practice::RaiderPatrol | Practice::ReedContract);
    let chapter = practice == Practice::GuideChapter;
    if !patrol {
        commons::draw(g, h, v, interactive, trade_success, &mut out);
    }
    if let Practice::BondTrial(run) = practice {
        bond_results(g, h, run, v.foes.iter().any(|f| f.boss && f.hp > 0));
    } else if !sparring
        && !hunt::draw(
            g,
            h,
            v,
            practice == Practice::StormRehearsal,
            interactive,
            &mut out,
        )
        && !challenge::draw(
            g,
            h,
            v,
            online,
            interactive,
            practice == Practice::Warden,
            chapter_guiding,
            &mut out,
        )
    {
        let focused = if v.waygates && h.kiln.active() {
            let u = g.u;
            let r = g.quest;
            wash(u, Rect::new(r.x, r.y, r.w, 83.), 43., 6., INK);
            u.typefit("THE COLD KILN", r.x + 9., r.y + 15., r.w - 18., 12., SILK);
            u.typefit(
                h.kiln.objective(),
                r.x + 9.,
                r.y + 36.,
                r.w - 18.,
                15.,
                IVORY,
            );
            let in_ring = h.kiln.fighting() && lantern_vale::kiln::in_ring(h.at);
            let cue = if in_ring {
                match v.kiln_signals {
                    1 => "Assault done · Guard intercept next",
                    2 => "Guard done · Assault pounce next",
                    3 => "Paired bonus ready · Win the fight",
                    _ => "Bonus: Assault pounce + Guard intercept",
                }
            } else if chapter_guiding {
                "P  Stop guide"
            } else {
                "P  Walk to next stop"
            };
            u.typefit(cue, r.x + 9., r.y + 55., r.w - 18., 11.5, SOFT);
            u.typefit(
                "L  Firing report",
                r.x + 9.,
                r.y + 73.,
                r.w - 18.,
                11.,
                SOFT,
            );
            if interactive && u.clicked(r) {
                open_log(&mut out);
            }
            if interactive && !dialogue_active() && !in_ring && is_key_pressed(KeyCode::P) {
                out.guide = if chapter_guiding {
                    Some(super::GuideAction::Stop)
                } else {
                    h.kiln.goal().map(super::GuideAction::Route)
                };
            }
            true
        } else if v.waygates && h.survey.active() {
            let u = g.u;
            let r = g.quest;
            wash(u, Rect::new(r.x, r.y, r.w, 64.), 43., 6., INK);
            u.typefit("THE FLOODMARKS", r.x + 9., r.y + 15., r.w - 18., 12., SILK);
            if let Some(site) = h.survey.site() {
                u.typefit(
                    if h.survey == lantern_vale::survey::Survey::Sun
                        && h.expedition != Expedition::Complete
                    {
                        "Earn Windglass Resonance"
                    } else {
                        site.name()
                    },
                    r.x + 9.,
                    r.y + 36.,
                    r.w - 18.,
                    16.,
                    IVORY,
                );
            }
            u.typefit(
                if chapter_guiding {
                    "P  Stop guide"
                } else {
                    "P  Walk to next stop   ·   L  Journal"
                },
                r.x + 9.,
                r.y + 55.,
                r.w - 18.,
                12.,
                SOFT,
            );
            if interactive && u.clicked(r) {
                open_log(&mut out);
                super::SURVEY_LOG.set(true);
            }
            if interactive && !dialogue_active() && is_key_pressed(KeyCode::P) {
                out.guide = if chapter_guiding {
                    Some(super::GuideAction::Stop)
                } else {
                    super::survey_destination(h).map(|goal| {
                        super::GuideAction::Route(lantern_vale::survey::route_target(
                            h,
                            goal,
                            !v.road_event.carrying(h.id),
                        ))
                    })
                };
            }
            true
        } else {
            (chapter || patrol) && oath::draw(g, h, interactive, chapter_guiding, &mut out)
        };
        if !focused
            && (patrol || !yard::draw(g, h, &v.works, interactive, &mut out))
            && (patrol || !crossing::draw(g, h, v, interactive, &mut out))
            && !underkeep::draw(
                g,
                h,
                v,
                practice == Practice::VaultRehearsal,
                chapter_guiding,
                interactive,
                &mut out,
            )
            && (practice == Practice::Warden
                || !oath::draw(g, h, interactive, chapter_guiding, &mut out))
        {
            quest(g, h, interactive, &mut out);
        }
    }
    if let Some(frame) = g.map {
        compass::draw(g, frame, h, v, interactive, &mut out);
    }
    // The footer's vignette belongs behind skill and XP lettering on small screens.
    footer(
        g,
        h,
        v,
        online,
        display,
        scene_percent,
        interactive,
        activities,
        &mut out,
    );
    dock(
        g,
        h,
        v,
        online,
        interactive,
        sparring || patrol,
        auto_attack,
        target,
        &mut out,
    );
    dialogue::draw(g, h, interactive, &mut out);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::World;

    fn hero() -> Hero {
        let mut w = World::new();
        let id = w.join("Wanderer", School::JadeBlade).unwrap();
        w.view(id).heroes.remove(0)
    }

    #[test]
    fn compact_navigation_chooses_a_label_that_leaves_room_for_the_shortcut() {
        let measure = |s: &str| s.len() as f32 * 6.;
        assert_eq!(compact_nav_name("Journal", "Log", 50., measure), "Journal");
        assert_eq!(compact_nav_name("Journal", "Log", 25., measure), "Log");
        assert_eq!(compact_nav_name("Atlas", "Map", 30., measure), "Atlas");
    }

    #[test]
    fn native_hud_keeps_center_and_action_targets_clear() {
        for (w, h) in [
            (320., 220.),
            (420., 300.),
            (640., 360.),
            (800., 600.),
            (1024., 540.),
            (1280., 720.),
            (1280., 800.),
            (2560., 1080.),
            (3840., 2160.),
        ] {
            let g = HudLayout::for_size(w, h);
            let center = vec2(g.u.w * 0.5, g.u.h * 0.5);
            let mut regions = vec![
                g.player,
                g.quest,
                g.deck,
                g.auto,
                g.bag,
                g.xp,
                g.notice,
                g.nav,
                g.location,
                g.encounter,
            ];
            if let Some(m) = g.map {
                regions.push(m);
            }
            for (i, r) in regions.iter().enumerate() {
                let b = g.u.bounds(*r);
                assert!(
                    b.x >= 0. && b.y >= 0. && b.right() <= w + 0.1 && b.bottom() <= h + 0.1,
                    "{w}×{h}: {b:?}"
                );
                assert!(!r.contains(center), "{w}×{h}: {r:?}");
                for q in &regions[i + 1..] {
                    assert!(!r.overlaps(q), "{w}×{h}: {r:?}, {q:?}");
                }
            }
            let (contract, _) = reed_contract_bounds(w, h);
            assert!(contract.right() <= w + 0.1 && contract.bottom() <= h * 0.5);
            for excluded in [g.encounter, g.player, g.deck] {
                assert!(
                    !contract.overlaps(&g.u.bounds(excluded)),
                    "{w}×{h}: {contract:?}"
                );
            }
            if let Some(m) = g.map {
                assert!(!contract.overlaps(&g.u.bounds(m)), "{w}×{h}: {contract:?}");
            }
            for i in 0..skills::COUNT {
                assert!(g.u.bounds(g.slot(i)).w >= 25.);
                if i > 0 {
                    assert!(g.slot(i - 1).right() < g.slot(i).x);
                }
            }
        }
    }

    #[test]
    fn board_takes_priority_over_elder_even_during_a_hunt() {
        let mut h = hero();
        h.at = lantern_vale::guild::BOARD_WALKUP;
        assert!(h.at.distance(world::ELDER) <= 75.);
        for stage in [Quest::Unstarted, Quest::Hunt(0), Quest::Trial] {
            h.quest = stage;
            assert!(route_prompt(&h).is_none());
            assert_eq!(npc_or_quest(&h), Some("Read market notice"));
        }
    }

    #[test]
    fn interaction_switches_at_world_ranges_and_respects_stage() {
        let mut h = hero();
        for (at, radius, key) in [
            (world::ELDER, 75., "Elder Lin"),
            (world::TRADER, 64., "8 silver"),
            (city::STEWARD, 56., "Harbormaster"),
            (expedition::KEEPER, 65., "Archivist"),
            (vault::KEEPER, 55., "Tender"),
        ] {
            // His eastern boundary now belongs to the market board.
            let side = if at == world::ELDER { -1. } else { 1. };
            h.at = Point::new(at.x + side * radius, at.z);
            assert!(
                interaction(&h, &RoadEvent::default())
                    .unwrap()
                    .contains(key)
            );
            h.at.x += side * 0.01;
            assert_eq!(interaction(&h, &RoadEvent::default()), None);
        }
        h.at = city::DOCK;
        assert_eq!(interaction(&h, &RoadEvent::default()), None);
        h.quay = Quay::Inspect;
        assert!(
            interaction(&h, &RoadEvent::default())
                .unwrap()
                .contains("ledger")
        );
        h.at = expedition::BEACON;
        assert_eq!(interaction(&h, &RoadEvent::default()), None);
        h.expedition = Expedition::Attune;
        assert!(
            interaction(&h, &RoadEvent::default())
                .unwrap()
                .contains("beacon")
        );
        h.at = vault::LEVER;
        assert_eq!(interaction(&h, &RoadEvent::default()), None);
        h.vault = Vault::Ward;
        assert!(
            interaction(&h, &RoadEvent::default())
                .unwrap()
                .contains("ward")
        );
    }

    #[test]
    fn parcel_prompt_precedes_tonic_sale_only_until_delivery() {
        let mut h = hero();
        h.quest = Quest::Hunt(0);
        h.at = Point::new(542., 706.);
        assert!(h.at.distance(world::ELDER) < 75.);
        assert!(route_prompt(&h).is_none());
        assert!(
            interaction(&h, &RoadEvent::default())
                .unwrap()
                .contains("Mei")
        );
        h.post = Post::Carry;
        h.coins = 30;
        h.at = world::TRADER;
        assert!(
            interaction(&h, &RoadEvent::default())
                .unwrap()
                .contains("Deliver to Wen")
        );
        h.at = post::REN;
        assert!(
            interaction(&h, &RoadEvent::default())
                .unwrap()
                .contains("Deliver to Ren")
        );
        h.at = world::TRADER;
        h.post = Post::Complete(post::Delivery::Dyer);
        assert!(
            interaction(&h, &RoadEvent::default())
                .unwrap()
                .contains("Buy a trail tonic")
        );
    }

    #[test]
    fn accepted_job_offers_the_next_step_not_the_previous_one() {
        let mut h = hero();
        h.at = world::CHAPTER_START;
        assert!(route_prompt(&h).is_none());
        h.quest = Quest::Hunt(0);
        assert!(route_prompt(&h).unwrap().contains("Raiders"));
        h.at = world::TRADER;
        assert!(route_prompt(&h).is_none());
        h.at = city::STEWARD;
        h.quay = Quay::Inspect;
        assert!(route_prompt(&h).unwrap().contains("ledger"));
        h.at = city::DOCK;
        assert!(route_prompt(&h).is_none());
        h.quay = Quay::Report;
        assert!(route_prompt(&h).unwrap().contains("plaza"));
    }

    #[test]
    fn objective_tracks_progress_and_side_contracts() {
        let mut h = hero();
        h.quest = Quest::Hunt(2);
        assert!(objective(&h).action.contains("2 / 3"));
        h.quay = Quay::Inspect;
        assert!(objective(&h).action.contains("ledger"));
        h.quay = Quay::Complete;
        h.quest = Quest::Complete;
        h.expedition = Expedition::Complete;
        h.vault = Vault::Trial;
        assert!(objective(&h).action.contains("Vaultkeeper"));
    }
}

pub fn waygate_arrival(name: &str, seconds: f32) {
    let u = Layout::screen();
    let alpha = ((2.45 - seconds) / 0.45).clamp(0., 1.);
    let curtain = (1. - seconds / 0.32).clamp(0., 1.) * 0.52;
    if curtain > 0. {
        u.fill(Rect::new(0., 0., u.w, u.h), opacity(INK, curtain));
    }
    let wide = u.w.min(295.);
    let r = Rect::new(
        (u.w - wide) * 0.5,
        if u.h < 400. { 38. } else { 55. },
        wide,
        59.,
    );
    wash(u, r, 50., 4., opacity(INK, 0.96 * alpha));
    u.fill(
        Rect::new(r.x + 14., r.y + 9., 2., r.h - 18.),
        opacity(SILK, alpha),
    );
    u.typefit(
        "WAYGATE ARRIVAL",
        r.x + 25.,
        r.y + 23.,
        r.w - 45.,
        11.,
        opacity(SILK, alpha),
    );
    u.typefit(
        name,
        r.x + 25.,
        r.y + 45.,
        r.w - 45.,
        20.,
        opacity(IVORY, alpha),
    );
}
