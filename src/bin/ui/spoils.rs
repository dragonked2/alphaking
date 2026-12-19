//! Monster drops carried by the current hero. Focus is an identity in
//! LootKind::ALL, never a guessed stack count or a locally mutated bag.
use super::{Intent, Layout, Overlay, PAPER, shell};
use lantern_vale::{
    loot::{LootAction, LootKind, LootRarity, SALVE_HEAL, STACK_CAP, STACKS, WEN_RANGE},
    world::{self, Hero},
};
use macroquad::prelude::*;

const INK: Color = Color::new(0.036, 0.063, 0.065, 1.);
const SLATE: Color = Color::new(0.085, 0.133, 0.14, 1.);
const MUTED: Color = Color::new(0.72, 0.785, 0.77, 1.);
const JADE: Color = Color::new(0.47, 0.885, 0.725, 1.);
const GOLD: Color = Color::new(0.975, 0.811, 0.548, 1.);
const SKY: Color = Color::new(0.57, 0.78, 1., 1.);
const COPPER: Color = Color::new(0.62, 0.347, 0.138, 1.);
const HIDE: Color = Color::new(0.385, 0.179, 0.108, 1.);
const RUBY: Color = Color::new(0.809, 0.251, 0.126, 1.);

/// Facets are drawn directly in pixels, from a common 48-unit square.
struct Glyph(Vec2, f32);
impl Glyph {
    fn point(&self, x: f32, y: f32) -> Vec2 {
        self.0 + vec2(x, y) * self.1
    }
    fn face(&self, points: &[(f32, f32)], col: Color) {
        let (x, y) = points[0];
        let root = self.point(x, y);
        for pair in points[1..].windows(2) {
            let [(x1, y1), (x2, y2)] = [pair[0], pair[1]];
            draw_triangle(root, self.point(x1, y1), self.point(x2, y2), col);
        }
    }
    fn line(&self, a: f32, b: f32, c: f32, d: f32, w: f32, col: Color) {
        let v = self.point(a, b);
        let q = self.point(c, d);
        draw_line(v.x, v.y, q.x, q.y, (w * self.1).max(0.85), col);
    }
    fn dot(&self, x: f32, y: f32, r: f32, c: Color) {
        let p = self.point(x, y);
        draw_circle(p.x, p.y, (r * self.1).max(0.58), c)
    }
}

/// Physical screen coordinates so the HUD and panel share the same emblem.
fn bag_icon(center: Vec2, radius: f32) {
    use super::iconography::{Inlay, Mark, glyph};
    let layout = Layout {
        k: 1.,
        w: 0.,
        h: 0.,
    };
    glyph(
        layout,
        center,
        radius / 12.,
        Mark::Spoils,
        Inlay {
            face: Color::new(0.76, 0.62, 0.42, 1.),
            light: PAPER,
            shade: HIDE,
        },
    );
}

fn artifact(center: Vec2, radius: f32, kind: LootKind) {
    let g = Glyph(center, radius / 24.);
    let steel = Color::new(0.405, 0.548, 0.64, 1.);
    let deep = Color::new(0.135, 0.24, 0.325, 1.);
    let silk = Color::new(0.865, 0.622, 0.337, 1.);
    match kind {
        LootKind::RaiderIron => {
            // A stack of wonky stamped ingots in three distinct planes.
            for (x, y) in [(-5., 6.), (6., 11.), (0., -3.)] {
                let i = Glyph(g.point(x, y), g.1);
                i.face(
                    &[
                        (-14., 0.),
                        (-12., -6.),
                        (1., -12.),
                        (13., -7.),
                        (15., -1.),
                        (-1., 7.),
                    ],
                    deep,
                );
                i.face(&[(-12., -6.), (1., -12.), (13., -7.), (-1., 0.)], SKY);
                i.face(&[(-12., -6.), (-1., 0.), (-1., 7.), (-14., 0.)], steel);
                i.line(-12., -6., 1., -12., 1.32, PAPER);
                i.line(-1., 0., 13., -7., 1.16, steel);
                i.face(&[(-4., -6.), (0., -8.), (4., -6.), (0., -4.)], steel);
                i.line(-3., -6., 2., -6., 1.16, MUTED);
            }
        }
        LootKind::ReedSalve => {
            let bottle = Color::new(0.091, 0.469, 0.337, 1.);
            let glaze = Color::new(0.262, 0.729, 0.525, 1.);
            let shadow = Color::new(0.065, 0.251, 0.235, 1.);
            g.face(
                &[
                    (-9., -18.),
                    (-6., -21.),
                    (6., -21.),
                    (9., -18.),
                    (7., -10.),
                    (-7., -10.),
                ],
                COPPER,
            );
            g.line(-7., -19., 7., -19., 2.6, GOLD);
            g.face(&[(-7., -13.), (7., -13.), (8., 9.), (-8., 9.)], bottle);
            g.dot(0., 5., 15., shadow);
            g.dot(-1., 4., 13.7, bottle);
            g.dot(-3., 1., 10.2, glaze);
            g.dot(-6., -2., 4., JADE);
            g.dot(-7., -3., 2.1, PAPER);
            g.line(-9., -12., 9., -12., 4.2, GOLD);
            g.line(-8., -8., 8., -8., 2.6, RUBY);
            g.face(&[(5., -7.), (19., -17.), (17., -10.), (11., -7.)], JADE);
            g.face(&[(5., -7.), (14., -6.), (19., -1.), (10., -3.)], glaze);
            g.face(&[(-8., 5.), (0., -3.), (8., 5.), (0., 13.)], GOLD);
            g.line(-4., 5., 4., 5., 2., shadow);
            g.line(0., 1., 0., 9., 2., shadow);
            g.line(-7., 18., 7., 18., 2.4, silk);
        }
        LootKind::WindglassChip => {
            let frost = Color::new(0.773, 0.95, 1., 1.);
            let sapphire = Color::new(0.223, 0.449, 0.765, 1.);
            let night = Color::new(0.242, 0.27, 0.61, 1.);
            g.face(
                &[
                    (-18., 6.),
                    (-14., -10.),
                    (-1., -16.),
                    (1., 10.),
                    (-12., 17.),
                ],
                night,
            );
            g.face(&[(-18., 6.), (-14., -10.), (-11., 2.)], SKY);
            g.face(
                &[(-6., -10.), (11., -21.), (15., -6.), (1., 19.), (-12., 15.)],
                sapphire,
            );
            g.face(&[(-6., -10.), (11., -21.), (5., -7.)], frost);
            g.face(&[(5., -7.), (11., -21.), (15., -6.)], SKY);
            g.face(&[(-6., -10.), (5., -7.), (-12., 15.)], SKY);
            g.face(&[(5., -7.), (15., -6.), (1., 19.)], night);
            g.face(&[(-12., 15.), (5., -7.), (1., 19.)], sapphire);
            g.face(&[(6., 13.), (19., 2.), (16., 13.), (8., 18.)], SKY);
            g.line(-11., 14., 4., -6., 1.1, frost);
            g.line(6., -13., 4., -1., 1.35, PAPER);
            g.line(-1., -8., 11., -6., 1.35, PAPER);
        }
        LootKind::VaultBronze => {
            let verdigris = Color::new(0.169, 0.386, 0.333, 1.);
            g.dot(0., 1., 19., HIDE);
            g.dot(0., -1., 18.5, GOLD);
            g.dot(0., -1., 16.8, COPPER);
            g.dot(0., -1., 14.8, verdigris);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let (x, y) = a.sin_cos();
                g.face(
                    &[
                        (x * 15., -1. + y * 15.),
                        (x * 9. - y * 2.6, -1. + y * 9. + x * 2.6),
                        (x * 5., -1. + y * 5.),
                        (x * 9. + y * 2.6, -1. + y * 9. - x * 2.6),
                    ],
                    silk,
                );
            }
            g.dot(0., -1., 6.1, HIDE);
            g.dot(0., -1., 5.25, GOLD);
            g.face(&[(-3., -4.), (3., -4.), (3., 2.), (-3., 2.)], INK);
            g.dot(-10., -15., 1.9, PAPER);
        }
        LootKind::AntlerTine => {
            let bone = Color::new(0.90, 0.774, 0.620, 1.);
            g.face(
                &[(-17., 14.), (-6., 1.), (2., -3.), (5., 2.), (-11., 19.)],
                silk,
            );
            g.face(&[(-16., 13.), (-7., 1.), (3., -3.), (-8., 10.)], bone);
            g.face(
                &[(-8., 5.), (-14., -6.), (-12., -16.), (-7., -5.), (-2., -1.)],
                bone,
            );
            g.face(&[(-8., 5.), (-10., -5.), (-2., -1.)], COPPER);
            g.face(
                &[(-5., 2.), (-1., -12.), (6., -21.), (4., -10.), (2., 0.)],
                PAPER,
            );
            g.face(
                &[
                    (-2., 2.),
                    (4., -5.),
                    (15., -11.),
                    (20., -19.),
                    (18., -8.),
                    (8., 0.),
                ],
                bone,
            );
            g.face(
                &[(-9., 8.), (6., 4.), (17., -1.), (13., 6.), (-6., 11.)],
                silk,
            );
            g.line(-15., 10., -8., 16., 5., RUBY);
            g.line(-16., 12., -10., 17., 1.6, GOLD);
            g.line(-16., 10., -20., 4., 1.6, RUBY);
            g.dot(-19., 4., 2., GOLD);
        }
        LootKind::IronSeal => {
            // Iron keeper's square stamp with a lacquered loop and ribbon.
            g.line(7., -7., 18., 2., 5.7, RUBY);
            g.line(17., 1., 21., 11., 3.4, RUBY);
            g.dot(18., 2., 2.9, GOLD);
            g.face(
                &[
                    (-18., 0.),
                    (0., -9.),
                    (17., 0.),
                    (16., 12.),
                    (-1., 20.),
                    (-17., 12.),
                ],
                deep,
            );
            g.face(&[(-18., 0.), (-1., 8.), (-1., 20.), (-17., 12.)], steel);
            g.face(&[(-18., 0.), (0., -9.), (17., 0.), (-1., 8.)], SKY);
            g.line(-17., 8., -1., 16., 2., GOLD);
            g.line(-1., 16., 16., 8., 2., COPPER);
            g.dot(0., -9., 10., deep);
            g.dot(0., -10., 9., GOLD);
            g.dot(0., -10., 6.4, COPPER);
            g.dot(0., -10., 4., INK);
            g.line(-10., -2., 9., -2., 3., deep);
            g.line(-9., -3., 6., -3., 1.4, PAPER);
        }
    }
}

fn layout(w: f32, h: f32) -> (Layout, Rect) {
    let k = (w / 836.).min(h / 474.).clamp(0.31, 1.77);
    let u = Layout {
        k,
        w: w / k,
        h: h / k,
    };
    (u, u.fit(796., 438.))
}
fn slot(r: Rect, i: usize) -> Rect {
    Rect::new(
        r.x + 20. + (i % 3) as f32 * 130.,
        r.y + 111. + (i / 3) as f32 * 137.,
        122.,
        129.,
    )
}
fn use_btn(r: Rect) -> Rect {
    Rect::new(r.x + 434., r.y + 324., 159., 42.)
}
fn trade_btn(r: Rect, salve: bool) -> Rect {
    let x = r.x + if salve { 601. } else { 434. };
    Rect::new(x, r.y + 324., r.right() - x - 32., 42.)
}
fn aligned(u: Layout, t: &str, right: f32, y: f32, size: f32, c: Color) {
    u.text(t, right - u.text_w(t, size), y, size, c)
}
fn centered(u: Layout, t: &str, x: f32, y: f32, size: f32, c: Color) {
    u.text(t, x - u.text_w(t, size) * 0.5, y, size, c)
}
fn rarity(kind: LootKind) -> (&'static str, Color) {
    match kind.rarity() {
        LootRarity::Common => ("Common", MUTED),
        LootRarity::Uncommon => ("Uncommon", JADE),
        LootRarity::Rare => ("Rare", SKY),
    }
}

/// A number always means the same item. Reserve zero for "just opened";
/// never re-target a second sale when the selected stack runs out in live play.
fn initial(h: &Hero, focus: usize) -> LootKind {
    if let Some(k) = LootKind::ALL.get(focus.wrapping_sub(1)) {
        return *k;
    }
    if let Some(g) = h
        .loot_gain
        .filter(|g| g.count > 0 && g.ticks > 0 && h.loot.count(g.kind) > 0)
    {
        return g.kind;
    }
    LootKind::ALL
        .into_iter()
        .find(|k| h.loot.count(*k) > 0)
        .unwrap_or(LootKind::ALL[0])
}

fn turn(kind: LootKind, delta: i32) -> LootKind {
    LootKind::ALL[(kind as i32 + delta).rem_euclid(STACKS as i32) as usize]
}

fn selection(h: &Hero, u: Layout, r: Rect, focus: &mut usize) -> LootKind {
    let wheel = if u.hit(r) { mouse_wheel().1 } else { 0. };
    let reverse = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
    let delta = if is_key_pressed(KeyCode::Up) {
        -3
    } else if is_key_pressed(KeyCode::Down) {
        3
    } else if is_key_pressed(KeyCode::Left)
        || wheel > 0.
        || (is_key_pressed(KeyCode::Tab) && reverse)
    {
        -1
    } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::Tab) || wheel < 0. {
        1
    } else {
        0
    };
    let mut which = turn(initial(h, *focus), delta);
    for (j, key) in [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Key6,
    ]
    .into_iter()
    .enumerate()
    {
        if is_key_pressed(key) || u.clicked(slot(r, j)) {
            which = LootKind::ALL[j];
            break;
        }
    }
    *focus = which as usize + 1;
    which
}

fn source(k: LootKind) -> &'static str {
    match k {
        LootKind::RaiderIron => "Reed Bridge · raider patrols",
        LootKind::ReedSalve => "Reed Bridge · raider patrols",
        LootKind::WindglassChip => "Sentinel · Expedition hunt",
        LootKind::VaultBronze => "Vaultkeeper · Lantern Vault trial",
        LootKind::AntlerTine => "Storm Antler · Wild hunt",
        LootKind::IronSeal => "Iron Warden · Raider camp",
    }
}

/// Server tiers, not predictions based on a recent receipt. A full
/// pouch may keep only part of a bundle, even after an XP promotion.
fn yield_text(k: LootKind, level: u8, qty: u16) -> Option<(String, String)> {
    let tier = k.patrol_yield(level)?;
    let now = if k == LootKind::IronSeal {
        format!(
            "Lv {level}   ·   Warden ×{}   ·   Salvage only",
            tier.standard
        )
    } else {
        format!(
            "Lv {level}   ·   Bridge ×{}   /   Outer camps ×{}",
            tier.standard, tier.outer
        )
    };
    let room = STACK_CAP.saturating_sub(qty);
    let next = if room < u16::from(tier.outer) {
        if room == 0 {
            "Stack full. Sell to Wen before hunting.".to_string()
        } else {
            format!("Room for {room} more. Excess will not fit.")
        }
    } else {
        match tier.next {
            Some((at, count, true)) => format!("Lv {at}   ·   Outer camps rise to ×{count}"),
            Some((at, count, false)) if tier.standard == tier.outer => {
                format!("Lv {at}   ·   Each drop rises to ×{count}")
            }
            Some((at, _, false)) => format!("Lv {at}   ·   +1 at bridge and camps"),
            None => "Highest drop tier reached".to_string(),
        }
    };
    Some((now, next))
}

fn collection(h: &Hero) -> (usize, u32) {
    LootKind::ALL.into_iter().fold((0, 0), |(held, sum), k| {
        let n = h.loot.count(k);
        (
            held + usize::from(n > 0),
            sum + u32::from(n) * k.silver_value(),
        )
    })
}

fn tile(u: Layout, p: Rect, i: usize, k: LootKind, selected: LootKind, h: &Hero) {
    let count = h.loot.count(k);
    let owned = count > 0;
    let (_, c) = rarity(k);
    let active = k == selected;
    let hue = if active {
        0.20
    } else if u.hit(p) {
        0.14
    } else {
        0.044
    };
    u.fill(p, if active { GOLD } else { SLATE });
    let core = Rect::new(p.x + 2., p.y + 2., p.w - 4., p.h - 4.);
    u.fill(core, INK);
    u.fill(core, Color::new(c.r, c.g, c.b, hue));
    let center = p.center() - vec2(0., 5.);
    let band = if active { GOLD } else { c };
    let rim = Color::new(c.r, c.g, c.b, if owned { 0.3 } else { 0.11 });
    u.circle(center.x, center.y, 35., rim);
    u.circle(center.x, center.y, 33.6, INK);
    artifact(center * u.k, if owned { 35. * u.k } else { 28. * u.k }, k);
    if !owned {
        u.circle(
            center.x,
            center.y,
            33.,
            Color::new(
                INK.r,
                INK.g,
                INK.b,
                if active || u.hit(p) { 0.39 } else { 0.65 },
            ),
        );
    }
    if active {
        u.fill(Rect::new(p.x + 2., p.y + 2., 22., 21.), GOLD);
    }
    u.text(
        &(i + 1).to_string(),
        p.x + 9.,
        p.y + 17.,
        14.,
        if active { INK } else { band },
    );
    if owned {
        let recent = h
            .loot_gain
            .is_some_and(|g| g.kind == k && g.ticks > 0 && g.count > 0);
        aligned(
            u,
            &format!("×{count}"),
            p.right() - 9.,
            p.y + 19.,
            17.,
            if recent { JADE } else { PAPER },
        );
        u.fill(Rect::new(p.x + 6., p.bottom() - 9., p.w - 12., 3.), INK);
        let fill = (p.w - 12.) * f32::from(count) / f32::from(STACK_CAP);
        u.fill(Rect::new(p.x + 6., p.bottom() - 9., fill.max(3.), 3.), band);
    } else {
        aligned(u, "Empty", p.right() - 9., p.y + 18., 12., MUTED);
    }
    let name = match k {
        LootKind::IronSeal => "Seal fragment",
        LootKind::AntlerTine => "Antler tine",
        LootKind::WindglassChip => "Windglass",
        _ => k.name(),
    };
    centered(
        u,
        name,
        p.center().x,
        p.bottom() - 17.,
        14.,
        if owned || active { PAPER } else { MUTED },
    );
}

#[derive(PartialEq, Eq, Debug)]
enum Sale {
    Ready,
    Away,
    Unsafe,
    Full,
}
fn sale(h: &Hero, kind: LootKind) -> Sale {
    if h.threatened || h.hp == 0 || h.loot.count(kind) == 0 {
        Sale::Unsafe
    } else if h.coins > 1_000_000 - kind.silver_value() {
        Sale::Full
    } else if h.at.distance(world::TRADER) > WEN_RANGE {
        Sale::Away
    } else {
        Sale::Ready
    }
}
fn healing(h: &Hero) -> u16 {
    if h.hp == 0 || h.loot_cooldown > 0 || h.loot.count(LootKind::ReedSalve) == 0 {
        0
    } else {
        h.max_hp.saturating_sub(h.hp).min(SALVE_HEAL)
    }
}

fn details(u: Layout, r: Rect, h: &Hero, k: LootKind) -> Intent {
    let (x, y) = (r.x + 434., r.y);
    let (grade, c) = rarity(k);
    let qty = h.loot.count(k);
    let value = k.silver_value();
    let salve = k == LootKind::ReedSalve;
    let sale = sale(h, k);
    u.fill(Rect::new(x - 14., y + 81., 358., 296.), SLATE);
    let center = vec2(x + 34., y + 133.);
    u.circle(center.x, center.y, 35., INK);
    artifact(center * u.k, 34. * u.k, k);
    u.text(
        &format!(
            "{grade}   /   {}",
            if salve { "Consumable" } else { "Salvage" }
        ),
        x + 83.,
        y + if qty > 0 { 110. } else { 119. },
        15.,
        c,
    );
    u.typefit(
        k.name(),
        x + 83.,
        y + if qty > 0 { 136. } else { 146. },
        249.,
        if k == LootKind::IronSeal { 17. } else { 21. },
        PAPER,
    );
    if qty > 0 {
        u.typefit(source(k), x + 83., y + 160., 249., 13., MUTED);
    }
    u.rule(x, y + 177., 330.);
    if let Some((now, next)) = yield_text(k, h.level, qty) {
        u.typefit(&now, x, y + 201., 330., 15., PAPER);
        u.typefit(&next, x, y + 224., 330., 14., GOLD);
    } else {
        u.two_lines(k.description(), x, y + 201., 330., 15., PAPER);
    }
    if qty == 0 {
        u.rule(x, y + 242., 330.);
        u.text("WHERE TO FIND IT", x, y + 268., 13., GOLD);
        u.typefit(source(k), x, y + 293., 330., 16., PAPER);
        let note = if salve {
            "Restores up to 32 HP"
        } else {
            "Not in your bag"
        };
        u.text(note, x, y + 345., 15., MUTED);
        aligned(
            u,
            &format!("{value} silver each"),
            x + 329.,
            y + 345.,
            15.,
            GOLD,
        );
        return Intent::None;
    }
    u.text(
        &format!("{qty} / {STACK_CAP} carried"),
        x,
        y + 258.,
        15.,
        MUTED,
    );
    aligned(
        u,
        &format!("{value} silver each"),
        x + 329.,
        y + 258.,
        15.,
        GOLD,
    );
    u.fill(Rect::new(x, y + 270., 330., 4.), INK);
    u.fill(
        Rect::new(
            x,
            y + 270.,
            330. * f32::from(qty) / f32::from(STACK_CAP),
            4.,
        ),
        c,
    );
    let (msg, color) = match sale {
        Sale::Ready => ("Wen nearby", JADE),
        Sale::Unsafe => ("In combat", GOLD),
        Sale::Full => ("Purse full", GOLD),
        Sale::Away => ("Wen · Jade Pass", MUTED),
    };
    u.text(msg, x, y + 302., 15., color);
    aligned(
        u,
        &format!("Stack: {} silver", u32::from(qty) * value),
        x + 329.,
        y + 302.,
        15.,
        MUTED,
    );
    if salve {
        let heal = healing(h);
        let title = if h.loot_cooldown > 0 {
            format!(
                "Ready in {:.1}s",
                (f32::from(h.loot_cooldown) * world::TICK * 10.).ceil() / 10.
            )
        } else if h.hp == 0 {
            "Unavailable".into()
        } else if heal == 0 {
            "Full health".into()
        } else {
            format!("Heal {heal} HP")
        };
        if shell::button(
            u,
            use_btn(r),
            &title,
            if heal > 0 { "U" } else { "" },
            heal > 0,
            heal > 0,
        ) || (heal > 0 && is_key_pressed(KeyCode::U))
        {
            return Intent::Loot(LootAction::UseSalve);
        }
    }
    let trade = trade_btn(r, salve);
    if sale == Sale::Away {
        if shell::button(u, trade, "Guide to Wen", "P", !salve, true) || is_key_pressed(KeyCode::P)
        {
            return Intent::Navigate(world::TRADER);
        }
    } else {
        let can_sell = sale == Sale::Ready;
        let label = match sale {
            Sale::Unsafe => {
                if salve {
                    "Cannot sell".to_owned()
                } else {
                    "Leave combat to sell".to_owned()
                }
            }
            Sale::Full => {
                if salve {
                    "Cannot sell".to_owned()
                } else {
                    "Make room for silver".to_owned()
                }
            }
            _ if salve => "Sell one".to_owned(),
            _ => format!("Sell 1  ·  +{value} silver"),
        };
        if shell::button(
            u,
            trade,
            &label,
            if can_sell { "X" } else { "" },
            can_sell && !salve,
            can_sell,
        ) || (can_sell && is_key_pressed(KeyCode::X))
        {
            return Intent::Loot(LootAction::Sell(k));
        }
    }
    Intent::None
}
pub fn draw(h: &Hero, focus: &mut usize) -> Intent {
    let (u, r) = layout(screen_width(), screen_height());
    let (x, y) = (r.x, r.y);
    u.fill(
        Rect::new(0., 0., u.w, u.h),
        Color::new(0., 0.012, 0.012, 0.64),
    );
    shell::panel(u, r);
    let kind = selection(h, u, r, focus);
    bag_icon(vec2(x + 43., y + 38.) * u.k, 24. * u.k);
    u.serif("Loot bag", x + 78., y + 46., 27., PAPER);
    aligned(
        u,
        &format!("{} / {} HP", h.hp, h.max_hp),
        x + 359.,
        y + 43.,
        16.,
        JADE,
    );
    let hp = f32::from(h.hp) / f32::from(h.max_hp.max(1));
    let incoming = if kind == LootKind::ReedSalve {
        f32::from(healing(h)) / f32::from(h.max_hp.max(1))
    } else {
        0.
    };
    u.fill(Rect::new(x + 223., y + 51., 136., 5.), SLATE);
    u.fill(Rect::new(x + 223., y + 51., 136. * hp, 5.), RUBY);
    u.fill(
        Rect::new(x + 223. + 136. * hp, y + 51., 136. * incoming, 5.),
        JADE,
    );
    aligned(
        u,
        &format!("{} silver", h.coins),
        x + 524.,
        y + 43.,
        16.,
        GOLD,
    );
    if shell::button(
        u,
        Rect::new(x + 549., y + 19., 108., 37.),
        "Gear",
        "I",
        false,
        true,
    ) {
        return Intent::Open(Overlay::Pack);
    }
    if shell::button(
        u,
        Rect::new(x + 665., y + 19., 111., 37.),
        "Close",
        "Esc",
        false,
        true,
    ) {
        return Intent::Close;
    }
    u.rule(x + 20., y + 67., 756.);
    let (held, value) = collection(h);
    u.text(
        &format!("DROPS   {held}/{STACKS}"),
        x + 20.,
        y + 98.,
        15.,
        GOLD,
    );
    let n = h.loot.total();
    let noun = if n == 1 { "item" } else { "items" };
    let title = if held == 0 {
        "Select an item to find its source".into()
    } else {
        format!("{n} {noun}   ·   {value} silver total")
    };
    aligned(u, &title, x + 401., y + 98., 15., MUTED);
    for (i, k) in LootKind::ALL.into_iter().enumerate() {
        tile(u, slot(r, i), i, k, kind, h);
    }
    let result = details(u, r, h, kind);
    u.rule(x + 20., y + 392., 756.);
    let foot = if ["Sold ", "Reed Salve:", "Make room for", "Take your spoils"]
        .iter()
        .any(|prefix| h.notice.starts_with(prefix))
    {
        h.notice.as_str()
    } else if held == 0 {
        "Your bag is empty. Click a drop to see where to earn it."
    } else {
        "Click, scroll or press 1–6   ·   Arrows and Tab to browse"
    };
    u.typefit(foot, x + 21., y + 420., 569., 15., MUTED);
    aligned(
        u,
        "World stays live",
        x + 775.,
        y + 420.,
        15.,
        if h.threatened { GOLD } else { MUTED },
    );
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{School, World};

    fn hero() -> Hero {
        let mut world = World::new();
        let id = world.join("Aster", School::JadeBlade).unwrap();
        world.view(id).heroes.remove(0)
    }

    #[test]
    fn opening_selects_a_real_stack_and_depletion_never_retargets_a_sale() {
        let mut h = hero();
        assert_eq!(collection(&h), (0, 0));
        for mask in 1usize..(1 << STACKS) {
            let counts = std::array::from_fn::<u16, STACKS, _>(|i| {
                if mask & (1 << i) != 0 { STACK_CAP } else { 0 }
            });
            h.loot = serde_json::from_value(serde_json::json!(counts)).unwrap();
            assert_eq!(collection(&h).0, mask.count_ones() as usize);
            for focus in [0, usize::MAX] {
                assert_eq!(h.loot.count(initial(&h, focus)), STACK_CAP);
            }
            for k in LootKind::ALL {
                assert_eq!(initial(&h, k as usize + 1), k);
                for d in [-3, -1, 0, 1, 3] {
                    assert_eq!(turn(turn(k, d), -d), k);
                }
            }
        }
        h.loot = serde_json::from_value(serde_json::json!([1, 0, 0, 0, 0, 0])).unwrap();
        h.at = world::TRADER;
        assert_eq!(sale(&h, LootKind::RaiderIron), Sale::Ready);
        let spent = initial(&h, LootKind::ReedSalve as usize + 1);
        assert_eq!(spent, LootKind::ReedSalve);
        assert_ne!(sale(&h, spent), Sale::Ready);
    }

    #[test]
    fn recent_drop_does_not_steal_focus_and_totals_follow_current_counts() {
        let mut h = hero();
        h.loot = serde_json::from_value(serde_json::json!([1, 2, 0, 0, 0, 0])).unwrap();
        h.loot_gain = Some(lantern_vale::loot::LootGain {
            kind: LootKind::ReedSalve,
            count: 1,
            ticks: 5,
        });
        assert_eq!(initial(&h, 0), LootKind::ReedSalve);
        assert_eq!(initial(&h, 1), LootKind::RaiderIron);
        assert_eq!(collection(&h), (2, 16));
        h.loot = serde_json::from_value(serde_json::json!([1, 0, 0, 0, 0, 0])).unwrap();
        assert_eq!(initial(&h, 0), LootKind::RaiderIron);
        assert_eq!(initial(&h, 2), LootKind::ReedSalve);
        assert_eq!(collection(&h), (1, 4));
    }

    #[test]
    fn drop_guide_reports_level_changes_and_warns_before_overflow() {
        let iron = LootKind::RaiderIron;
        assert!(yield_text(iron, 1, 0).unwrap().1.contains("Lv 2"));
        let (at, next) = yield_text(iron, 6, 1).unwrap();
        assert!(at.contains("Bridge ×2") && at.contains("camps ×3"));
        assert!(next.contains("Lv 25"));
        assert!(yield_text(iron, 6, 98).unwrap().1.contains("Room for 1"));
        assert!(yield_text(iron, 6, 99).unwrap().1.contains("Stack full"));
        assert!(
            yield_text(LootKind::IronSeal, 100, 0)
                .unwrap()
                .0
                .contains("Warden ×6")
        );
        assert!(yield_text(LootKind::VaultBronze, 100, 0).is_none());
    }

    #[test]
    fn healing_and_single_sales_reflect_the_latest_view() {
        let mut h = hero();
        let k = LootKind::ReedSalve;
        h.at = world::TRADER;
        h.hp = h.max_hp - 4;
        assert_eq!(healing(&h), 0);
        assert_ne!(sale(&h, k), Sale::Ready);
        h.loot = serde_json::from_value(serde_json::json!([0, 3, 0, 0, 0, 0])).unwrap();
        assert_eq!(healing(&h), 4);
        h.hp = h.max_hp;
        assert_eq!(healing(&h), 0);
        h.hp = 1;
        assert_eq!(healing(&h), SALVE_HEAL);
        h.loot_cooldown = 1;
        assert_eq!(healing(&h), 0);
        h.at.x += WEN_RANGE;
        assert_eq!(sale(&h, k), Sale::Ready);
        h.threatened = true;
        assert_eq!(sale(&h, k), Sale::Unsafe);
        h.threatened = false;
        h.coins = 1_000_000 - k.silver_value() + 1;
        assert_eq!(sale(&h, k), Sale::Full);
        h.coins -= 1;
        assert_eq!(sale(&h, k), Sale::Ready);
        h.at.z += 2.;
        assert_eq!(sale(&h, k), Sale::Away);
        assert_eq!(h.loot.count(k), 3);
    }

    #[test]
    fn action_and_slot_hit_areas_stay_separate_at_small_and_large_sizes() {
        for (w, h) in [
            (320., 220.),
            (640., 360.),
            (800., 600.),
            (1280., 800.),
            (1920., 1080.),
            (3840., 2160.),
        ] {
            let (u, r) = layout(w, h);
            let frame = u.bounds(r);
            assert!(frame.x >= 0. && frame.y >= 0. && frame.right() <= w && frame.bottom() <= h);
            assert!(!use_btn(r).overlaps(&trade_btn(r, true)));
            for i in 0..STACKS {
                let s = slot(r, i);
                assert!(r.contains(s.center()));
                for j in 0..i {
                    assert!(!s.overlaps(&slot(r, j)))
                }
                for a in [use_btn(r), trade_btn(r, true), trade_btn(r, false)] {
                    assert!(!s.overlaps(&a));
                    assert!(r.contains(a.center()));
                    if w >= 640. {
                        assert!(u.bounds(a).h >= 31.);
                    }
                }
            }
        }
    }
}
