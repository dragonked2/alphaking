//! Fitting room. Selection is local, equipment and all bonuses come from the
//! last authoritative view. Never send an equip request just for inspecting.
use super::{Intent, Layout, Overlay, PAPER, crest, shell};
use lantern_vale::{
    companion::CompanionCommand,
    gear::Gear,
    vault::Vault,
    world::{self, Hero, Oath, Quest},
};
use macroquad::prelude::*;
use std::cell::Cell;

const GOLD: Color = Color::new(0.97, 0.81, 0.52, 1.);
const MUTED: Color = Color::new(0.71, 0.77, 0.72, 1.);
const GAIN: Color = Color::new(0.54, 0.93, 0.76, 1.);
const LOSS: Color = Color::new(1., 0.60, 0.47, 1.);
const SHADOW: Color = Color::new(0.026, 0.047, 0.047, 1.);
const ACTIVE: Color = Color::new(0.099, 0.189, 0.17, 1.);

fn layout(w: f32, h: f32) -> (Layout, Rect) {
    let k = (w / 930.).min(h / 529.).clamp(0.33, 1.75);
    let u = Layout {
        k,
        w: w / k,
        h: h / k,
    };
    (u, u.fit(890., 494.))
}

fn item(r: Rect, i: usize) -> Rect {
    Rect::new(r.x + 20., r.y + 114. + i as f32 * 49., 214., 46.)
}

fn submit(r: Rect) -> Rect {
    Rect::new(r.x + 257., r.y + 385., 330., 37.)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Gate {
    Worn,
    Locked,
    Combat,
    Ready,
}
fn gate(h: &Hero, candidate: Gear) -> Gate {
    if h.gear == candidate {
        Gate::Worn
    } else if !candidate.unlocked(h.seal_unlocked, h.silk_sigil) {
        Gate::Locked
    } else if h.threatened {
        Gate::Combat
    } else {
        Gate::Ready
    }
}

// Use the simulation's damage calculations, including level, school, oath,
// seal and mastery. Only this local preview ever sees the proposed loadout.
fn stats(h: &Hero, g: Gear) -> [i32; 7] {
    let mut draft = h.clone();
    draft.gear = g;
    // Rating and companion support both use the actual post-swap cap.
    let (hp, cap) = preview(h, g);
    draft.max_hp = cap as u16;
    draft.hp = hp as u16;
    [
        draft.power_rating() as i32,
        (1..=3)
            .map(|step| i32::from(draft.strike_damage(step)))
            .sum(),
        i32::from(draft.strike_damage(1)),
        i32::from(draft.art_damage()),
        i32::from(if h.school == world::School::StoneStaff {
            // Mountain Vow absorbs an impact rather than dealing damage.
            draft.strike_damage(3)
        } else {
            draft.second_art_damage()
        }),
        i32::from(g.strike_qi()),
        cap,
    ]
}
fn preview(h: &Hero, candidate: Gear) -> (i32, i32) {
    let cap = i32::from(h.max_hp) + i32::from(candidate.health_bonus())
        - i32::from(h.gear.health_bonus());
    (i32::from(h.hp).min(cap), cap)
}

fn right(u: Layout, t: &str, x: f32, y: f32, size: f32, c: Color) {
    u.text(t, x - u.text_w(t, size), y, size, c)
}

fn jewel(u: Layout, c: Vec2, g: Gear) {
    // Carved charm, brass suspension and silk knot, drawn at the target DPI.
    let p = |x, y| c + vec2(x, y);
    let stroke = |x, y, end_x, end_y, w, col| u.line(p(x, y), p(end_x, end_y), w, col);
    let poly =
        |x, y, n, r, ang, col| draw_poly((c.x + x) * u.k, (c.y + y) * u.k, n, r * u.k, ang, col);
    let bronze = Color::new(0.62, 0.43, 0.21, 1.);
    let cord = Color::new(0.74, 0.27, 0.17, 1.);
    stroke(-4., -13., 0., -22., 1.8, bronze);
    stroke(4., -13., 0., -22., 1.8, GOLD);
    for i in [-1., 0., 1.] {
        stroke(0., 12., i * 3., 22. - i.abs() * 2., 1.8, cord);
    }
    for y in [-13., 13.] {
        poly(0., y, 4, 4., 0., bronze);
        poly(0., y, 4, 2., 0., GOLD);
    }
    match g {
        Gear::Traveler => {
            for (r, col) in [(13., bronze), (11.5, GOLD), (10., bronze), (7., GOLD)] {
                poly(0., 0., 12, r, 15., col);
            }
            poly(0., 0., 4, 6., 45., SHADOW);
            poly(0., 0., 4, 4.6, 45., bronze);
        }
        Gear::RedJade => {
            poly(0., 0., 4, 15., 0., GOLD);
            poly(0., 0., 4, 13., 0., cord);
            poly(0., 0., 4, 10., 0., Color::new(0.42, 0.08, 0.06, 1.));
            poly(-1., -2., 4, 8., 0., Color::new(0.90, 0.35, 0.24, 1.));
            stroke(-6., -2., -1., -8., 2., PAPER);
            poly(0., 0., 4, 3., 0., GOLD);
        }
        Gear::RiverPearl => {
            for (y, r, col) in [
                (0., 13., bronze),
                (0., 11.5, Color::new(0.14, 0.38, 0.36, 1.)),
                (-1., 9., Color::new(0.32, 0.69, 0.68, 1.)),
                (-3., 6., GAIN),
                (-5., 3., PAPER),
            ] {
                poly(y * 0.45, y, 26, r, 0., col);
            }
            stroke(-11., 7., 0., 11., 1.7, GOLD);
            stroke(0., 11., 11., 7., 1.7, GOLD);
        }
        Gear::SilkSigil => {
            poly(0., 0., 4, 15., 45., bronze);
            poly(0., 0., 4, 13., 45., SHADOW);
            for x in [-5., 5.] {
                stroke(x, 7., x, -4., 2., GOLD);
                poly(x, -5., 4, 3.5, 0., cord);
                poly(x, -5., 4, 1.8, 0., GOLD);
            }
            stroke(-8., 7., 8., 7., 1.5, bronze);
            stroke(-9., 0., 9., 0., 1.1, GOLD);
        }
        Gear::Ironbark => {
            poly(0., 0., 6, 14., 30., bronze);
            poly(0., 0., 6, 12., 30., SHADOW);
            for s in [-1., 1.] {
                stroke(0., 10., s * 8., 4., 2., bronze);
                stroke(0., 4., s * 8., -2., 2., GOLD);
                stroke(0., -2., s * 6., -7., 2., bronze);
            }
            stroke(0., 9., 0., -10., 1.6, GOLD);
        }
    }
}

thread_local! {static SELECTED: Cell<Option<(u64, Gear, usize)>> = const {Cell::new(None)};}

fn selection(u: Layout, r: Rect, h: &Hero) -> Gear {
    let all = Gear::ALL;
    let n = all.len();
    let mut pick = SELECTED
        .get()
        .filter(|(id, e, _)| *id == h.id && *e == h.gear)
        .map_or_else(
            || all.iter().position(|g| *g == h.gear).unwrap_or(0),
            |(_, _, i)| i,
        );
    if is_key_pressed(KeyCode::Down)
        || is_key_pressed(KeyCode::Right)
        || is_key_pressed(KeyCode::Tab)
    {
        pick = (pick + 1) % n;
    } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Left) {
        pick = (pick + n - 1) % n;
    }
    for (i, key) in [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
    ]
    .into_iter()
    .enumerate()
    {
        if is_key_pressed(key) || u.clicked(item(r, i)) {
            pick = i;
        }
    }
    SELECTED.set(Some((h.id, h.gear, pick)));
    for (i, g) in all.into_iter().enumerate() {
        let row = item(r, i);
        u.fill(
            row,
            if pick == i {
                ACTIVE
            } else if u.hit(row) {
                super::MID
            } else {
                SHADOW
            },
        );
        if pick == i {
            u.fill(Rect::new(row.x, row.y, 3., row.h), GOLD);
        }
        u.text(&(i + 1).to_string(), row.x + 11., row.y + 29., 13., GOLD);
        jewel(u, vec2(row.x + 45., row.y + 24.), g);
        u.typefit(g.name(), row.x + 73., row.y + 21., 137., 15., PAPER);
        let (tag, color) = if g == h.gear {
            ("Equipped", GAIN)
        } else if !g.unlocked(h.seal_unlocked, h.silk_sigil) {
            ("Locked", MUTED)
        } else if pick == i {
            ("Preview", GOLD)
        } else {
            ("Available", MUTED)
        };
        u.text(tag, row.x + 73., row.y + 37., 11., color);
    }
    all[pick]
}

fn compare(u: Layout, r: Rect, h: &Hero, g: Gear) -> Intent {
    let x = r.x + 257.;
    let y = r.y;
    let w = 330.;
    let a = stats(h, h.gear);
    let b = stats(h, g);
    let cols = [x + 188., x + 258., x + 324.];
    u.serif(g.name(), x, y + 132., 21., PAPER);
    let role = match g {
        Gear::Traveler => "BALANCED",
        Gear::RedJade => "STRIKES",
        Gear::RiverPearl => "QI RECOVERY",
        Gear::Ironbark => "VITALITY",
        Gear::SilkSigil => "SCHOOL ARTS",
    };
    right(u, role, x + w, y + 130., 12., GOLD);
    u.two_lines(g.summary(), x, y + 152., w, 13.5, MUTED);
    u.text("Character", x, y + 188., 13., MUTED);
    for (col, title) in cols.into_iter().zip(["Worn", "Preview", "Change"]) {
        right(u, title, col, y + 188., 12., MUTED);
    }
    let second = match h.school {
        world::School::StoneStaff => "Third strike",
        world::School::JadeBlade if h.combo >= 2 => "Reed Flash +",
        _ => h.school.second_art(),
    };
    for (i, stat) in [
        "Power rating",
        "3-hit damage",
        "First strike",
        h.school.art(),
        second,
        "Qi per strike",
        "Max health",
    ]
    .iter()
    .enumerate()
    {
        let row = y + 208. + i as f32 * 20.;
        let delta = b[i] - a[i];
        let ink = if delta > 0 {
            GAIN
        } else if delta < 0 {
            LOSS
        } else {
            MUTED
        };
        let size = if i == 0 { 15. } else { 14. };
        if i == 0 {
            u.fill(Rect::new(x - 4., row - 15., w + 8., 20.), ACTIVE);
        } else {
            u.rule(x, row - 15., w);
        }
        if delta != 0 {
            // Pair colour with both a direction and a signed number.
            let c = vec2(cols[1] + 19., row - 5.);
            let up = delta.signum() as f32;
            for dx in [-3.5, 3.5] {
                u.line(c + vec2(dx, 2. * up), c - vec2(0., 2. * up), 1.6, ink);
            }
        }
        u.typefit(stat, x, row, 133., size, if i == 0 { GOLD } else { PAPER });
        right(u, &a[i].to_string(), cols[0], row, size, MUTED);
        right(
            u,
            &b[i].to_string(),
            cols[1],
            row,
            size,
            if delta != 0 { ink } else { PAPER },
        );
        let sign = if delta == 0 {
            "0".into()
        } else {
            format!("{delta:+}")
        };
        right(u, &sign, cols[2], row, size, ink);
    }
    let (hp, max) = preview(h, g);
    let lost = i32::from(h.hp) - hp;
    let cap = max.max(i32::from(h.max_hp)).max(1) as f32;
    let span = |v: i32| Rect::new(x, y + 355., w * v as f32 / cap, 6.);
    let note = if lost > 0 {
        format!("-{lost} HP now")
    } else if max > i32::from(h.max_hp) {
        format!("+{} capacity", max - i32::from(h.max_hp))
    } else {
        String::new()
    };
    u.text(
        &format!("Health after swap   {hp} / {max}"),
        x,
        y + 349.,
        14.,
        PAPER,
    );
    right(
        u,
        &note,
        x + w,
        y + 349.,
        13.,
        if lost > 0 { LOSS } else { GAIN },
    );
    // Shared scale: bright jade = retained HP, dull jade = unfilled,
    // vermilion = current health the server will trim on equip.
    u.fill(span(cap as i32), SHADOW);
    u.fill(span(max), ACTIVE);
    if lost > 0 {
        u.fill(span(hp + lost), LOSS);
    }
    if hp > 0 {
        u.fill(span(hp), GAIN);
    }
    let state = gate(h, g);
    let info = match state {
        Gate::Worn => "Choose another item to compare bonuses.",
        Gate::Combat => "Leave combat before changing gear.",
        Gate::Locked => g.unlock_hint(),
        Gate::Ready if hp < i32::from(h.hp) => "Equipping will discard the excess health.",
        Gate::Ready => "Equipping gear does not restore health.",
    };
    u.typefit(
        info,
        x,
        y + 378.,
        w,
        13.,
        if state == Gate::Combat || (state == Gate::Ready && lost > 0) {
            LOSS
        } else {
            MUTED
        },
    );
    let label = match state {
        Gate::Worn => "Currently equipped",
        Gate::Locked => "Locked",
        Gate::Combat => "In combat",
        Gate::Ready => "Equip selection",
    };
    let ready = state == Gate::Ready;
    if shell::button(
        u,
        submit(r),
        label,
        if ready { "Enter" } else { "" },
        ready,
        ready,
    ) || (ready && is_key_pressed(KeyCode::Enter))
    {
        return Intent::Gear(g);
    }
    Intent::None
}

fn kit(u: Layout, r: Rect, h: &Hero) -> Intent {
    let x = r.x + 610.;
    let y = r.y;
    let w = 260.;
    let button = |dy, title: &str, code: &str, key, enabled| {
        shell::button(u, Rect::new(x, y + dy, w, 32.), title, code, false, enabled)
            || (enabled && is_key_pressed(key))
    };
    let missing = h.max_hp.saturating_sub(h.hp);
    for (dy, item, count, key, keycode, max, request) in [
        (111., "Tonic", h.tonics, "R", KeyCode::R, 55, Intent::Tonic),
        (
            144.,
            "Compress",
            h.works.compresses,
            "Z",
            KeyCode::Z,
            lantern_vale::works::COMPRESS_HP,
            Intent::Work(lantern_vale::works::WorkAction::UseCompress),
        ),
    ] {
        let enabled = h.hp > 0 && missing > 0 && count > 0;
        let hint = if count == 0 {
            if key == "R" {
                "Wen".to_string()
            } else {
                "F6 craft".to_string()
            }
        } else if missing == 0 {
            "Full HP".to_string()
        } else {
            format!("+{} HP", missing.min(max))
        };
        if button(
            dy,
            &format!("{item} ×{count}   ·   {hint}"),
            key,
            keycode,
            enabled,
        ) {
            return request;
        }
    }
    if button(
        180.,
        if h.seal_equipped {
            "Remove Warden Seal"
        } else {
            "Equip Warden Seal"
        },
        "T",
        KeyCode::T,
        h.seal_unlocked && !h.threatened,
    ) {
        return Intent::Seal;
    }
    u.text(
        if h.seal_unlocked {
            "+8 strike and art damage"
        } else {
            "Defeat the Iron Warden"
        },
        x + 4.,
        y + 226.,
        13.,
        if h.seal_equipped { GAIN } else { MUTED },
    );
    let pendant = h.vault == Vault::Complete;
    if button(
        240.,
        if h.ward_pendant {
            "Remove Ward Pendant"
        } else {
            "Equip Ward Pendant"
        },
        "P",
        KeyCode::P,
        pendant && !h.threatened,
    ) {
        return Intent::WardPendant;
    }
    u.text(
        if pendant {
            "20% less telegraph damage · +2 art Qi"
        } else {
            "Clear the Lantern Vault"
        },
        x + 4.,
        y + 289.,
        13.,
        if h.ward_pendant { GAIN } else { MUTED },
    );
    let finished = h.quest == Quest::Complete;
    let near = h.at.distance(world::ELDER) <= 75.;
    let hint = if !finished {
        "Finish the first chapter"
    } else if h.threatened {
        "Leave combat"
    } else if !near {
        "Return to Elder Lin"
    } else {
        "Choose an oath"
    };
    u.text(&format!("OATH   /   {hint}"), x, y + 321., 12., GOLD);
    for (dy, o, key, code, label, intent) in [
        (
            337.,
            Oath::Vanguard,
            "Y",
            KeyCode::Y,
            "Vanguard   +4 damage",
            Intent::VanguardOath,
        ),
        (
            381.,
            Oath::Wayfarer,
            "U",
            KeyCode::U,
            "Wayfarer   +24 max HP",
            Intent::WayfarerOath,
        ),
    ] {
        let worn = h.oath == Some(o);
        if button(
            dy,
            label,
            if worn { "Worn" } else { key },
            code,
            finished && near && !h.threatened && !worn,
        ) {
            return intent;
        }
        if worn {
            u.fill(Rect::new(x, y + dy, 3., 32.), GAIN);
        }
    }
    Intent::None
}

// Fox details borrow the comparison column; supplies and the five gear
// buttons stay usable. Merely inspecting a pet never sends an equip intent.
thread_local! {static PET:Cell<Option<u64>>=const {Cell::new(None)};}
fn pet_button(r: Rect) -> Rect {
    Rect::new(r.x + 20., r.y + 405., 214., 27.)
}
fn pet_tab(u: Layout, r: Rect, h: &Hero) -> bool {
    let switching = [
        KeyCode::Key1,
        KeyCode::Key2,
        KeyCode::Key3,
        KeyCode::Key4,
        KeyCode::Key5,
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Tab,
    ]
    .into_iter()
    .any(is_key_pressed)
        || (0..Gear::ALL.len()).any(|i| u.clicked(item(r, i)));
    let mut show = PET.get() == Some(h.id) && !switching;
    if is_key_pressed(KeyCode::Key6) || u.clicked(pet_button(r)) {
        show = !show;
    }
    PET.set(show.then_some(h.id));
    let label = if show {
        "Gear comparison".to_string()
    } else {
        let (_, status) = super::hud::fox::progress(h);
        format!("Wolf skills   {status}")
    };
    shell::button(u, pet_button(r), &label, "6", show, true);
    show
}

fn training(h: &Hero) -> String {
    let level = h.companion_level();
    if level == 0 {
        return "Defeat the Iron Warden to earn its seal.".into();
    }
    let Some((have, next)) = h.fox_progress() else {
        return format!("Maximum level  ·  {} lifetime XP", h.fox_experience());
    };
    if !h.companion_active {
        return "Call your wolf to earn XP together.".into();
    }
    let next_skill = match level {
        1 => "  ·  Unlock Mark",
        2 => "  ·  Unlock Ward",
        _ => "",
    };
    format!(
        "{} XP to Lv {}{next_skill}",
        next.saturating_sub(have),
        level + 1
    )
}
fn mark_description(h: &Hero) -> String {
    use lantern_vale::companion::FOX_MARK_TICKS;
    if h.companion_level() < 2 {
        return "Next strike on a marked foe deals extra damage.".into();
    }
    let qi = h.fox_mark_qi();
    let recovery = if qi == 0 {
        String::new()
    } else {
        format!("  ·  +{qi} Qi")
    };
    format!(
        "Next strike +{} damage{recovery}  ·  {}",
        h.fox_mark_damage(),
        super::hud::fox::seconds(FOX_MARK_TICKS.into())
    )
}
fn ward_description(h: &Hero) -> String {
    use super::hud::fox::seconds;
    use lantern_vale::companion::{FOX_WARD_RECOVERY, FOX_WARD_TICKS};
    if h.companion_level() < 3 {
        return "Reduces the next incoming hit.".into();
    }
    format!(
        "{}%, up to {}  ·  {} window  ·  {} CD",
        h.fox_ward_percent(),
        h.fox_ward_limit(),
        seconds(FOX_WARD_TICKS.into()),
        seconds(FOX_WARD_RECOVERY)
    )
}

fn pet_details(u: Layout, r: Rect, h: &Hero) {
    use super::hud::fox::{EMBER, crest, progress, seconds};
    use lantern_vale::companion::*;
    let x = r.x + 257.;
    let y = r.y;
    let level = h.companion_level();
    let live = h.companion_active;
    let (progress, caption) = progress(h);
    let slate = Color::new(0.055, 0.101, 0.145, 0.97);
    let frost = Color::new(0.60, 0.79, 0.85, 1.);
    u.fill(Rect::new(x - 9., y + 102., 349., 86.), slate);
    u.line(vec2(x - 9., y + 102.), vec2(x + 340., y + 102.), 1., frost);
    u.text("FIELD COMPANION", x, y + 114., 10., frost);
    right(
        u,
        if live {
            "AT YOUR SIDE"
        } else if level > 0 {
            "RESTING"
        } else {
            "LOCKED"
        },
        x + 330.,
        y + 114.,
        10.,
        if live { frost } else { MUTED },
    );
    crest(u, vec2(x + 18., y + 138.), 17., h);
    let heading = if level == 0 {
        "Lantern Wolf".to_string()
    } else {
        format!("Lantern Wolf   ·   Lv {level}")
    };
    let title_space = 274. - u.text_w(&caption, 13.);
    u.typefit(&heading, x + 48., y + 135., title_space, 17.5, PAPER);
    right(u, &caption, x + 330., y + 134., 13., GOLD);
    u.fill(Rect::new(x + 48., y + 145., 282., 6.), SHADOW);
    u.fill(
        Rect::new(x + 48., y + 145., 282. * progress, 5.),
        if live { frost } else { EMBER },
    );
    if level > 0 {
        u.text(
            &format!("{} posture", h.fox_stance.label()),
            x,
            y + 166.,
            13.,
            PAPER,
        );
        right(
            u,
            "Shift+B in field",
            x + 330.,
            y + 166.,
            12.,
            if live { frost } else { MUTED },
        );
    }
    u.typefit(
        &training(h),
        x,
        y + 182.,
        330.,
        12.,
        if live { GAIN } else { MUTED },
    );
    let mark = |i: usize| y + 197. + i as f32 * 46.;
    let ready = |cooldown: u16| {
        if !live {
            "Resting".into()
        } else if cooldown > 0 {
            seconds(cooldown)
        } else {
            "Ready".into()
        }
    };
    let rows = [
        (
            "Pounce",
            1,
            if live && h.fox_stance == FoxStance::Guard {
                "Disabled".into()
            } else {
                ready(h.fox_strike_cooldown)
            },
            if level == 0 {
                "Follows up when you hit a nearby foe.".into()
            } else if h.fox_stance == FoxStance::Guard {
                "Guard posture does not pounce or apply marks.".into()
            } else {
                format!(
                    "{} damage after your hit   ·   {} recovery",
                    h.fox_bite_damage(),
                    seconds(h.fox_pounce_recovery())
                )
            },
        ),
        (
            "Guard",
            1,
            if live && h.fox_stance == FoxStance::Assault {
                "Disabled".into()
            } else {
                ready(h.fox_guard_cooldown)
            },
            match h.fox_stance {
                _ if level == 0 => "Automatically softens an unguarded hit.".into(),
                FoxStance::Assault => "Assault disables passive protection.".into(),
                stance => {
                    let (share, duration) = if stance == FoxStance::Guard {
                        ("Two-thirds", FOX_SENTINEL_RECOVERY)
                    } else {
                        ("Half", FOX_GUARD_RECOVERY)
                    };
                    format!(
                        "{share} of hit, up to {}  ·  {} recovery",
                        h.fox_guard_limit(),
                        seconds(duration)
                    )
                }
            },
        ),
        (
            "Mend   /   N",
            1,
            if live && h.companion_cooldown == 0 && h.hp >= h.max_hp {
                "Full HP".into()
            } else {
                ready(h.companion_cooldown)
            },
            if level == 0 {
                "Restores some missing health.".into()
            } else {
                format!(
                    "Heal up to {} HP   ·   {} recovery",
                    h.companion_heal(),
                    seconds(FOX_COOLDOWN_TICKS)
                )
            },
        ),
        (
            "Ember Mark",
            2,
            if let Some(m) = h.fox_mark {
                format!("Marked  {}", seconds(m.ticks.into()))
            } else if !live {
                "Resting".into()
            } else if h.fox_stance == FoxStance::Guard {
                "Disabled".into()
            } else {
                "On pounce".into()
            },
            if h.fox_stance == FoxStance::Guard && level >= 2 {
                "Balanced and Assault can apply Ember Mark.".into()
            } else {
                mark_description(h)
            },
        ),
        (
            "Ember Ward   /   Shift+N",
            3,
            if h.fox_ward_ticks > 0 {
                format!("Up  {}", seconds(h.fox_ward_ticks.into()))
            } else {
                ready(h.fox_ward_cooldown)
            },
            ward_description(h),
        ),
    ];
    for (i, (name, required, status, desc)) in rows.into_iter().enumerate() {
        let top = mark(i);
        let open = level >= required;
        let tint = if !open || status == "Disabled" {
            MUTED
        } else if live {
            GAIN
        } else {
            GOLD
        };
        u.rule(x, top, 330.);
        let tag = if open {
            status
        } else {
            format!("Lv {required}")
        };
        let limit = 330. - u.text_w(&tag, 13.) - 5.;
        u.typefit(
            name,
            x,
            top + 18.,
            limit,
            15.,
            if open { PAPER } else { MUTED },
        );
        right(u, &tag, x + 330., top + 18., 13., tint);
        u.typefit(&desc, x, top + 36., 330., 13.5, MUTED);
    }
}

pub(super) fn panel(hero: Option<&Hero>) -> Intent {
    let (u, r) = layout(screen_width().max(320.), screen_height().max(220.));
    u.fill(
        Rect::new(0., 0., u.w, u.h),
        Color::new(0., 0.007, 0.012, 0.66),
    );
    shell::panel(u, r);
    let x = r.x;
    let y = r.y;
    if hero.is_none() {
        crest(u, x + 41., y + 39., 19., GOLD);
        u.serif("Character & gear", x + 75., y + 37., 25., PAPER);
    }
    if shell::button(
        u,
        Rect::new(x + 769., y + 23., 101., 33.),
        "Close",
        "I",
        false,
        true,
    ) {
        return Intent::Close;
    }
    let Some(h) = hero else {
        u.text(
            "Enter the world to view your equipment.",
            x + 30.,
            y + 126.,
            17.,
            PAPER,
        );
        return Intent::None;
    };
    // Portrait, power and progression now have independent fixed
    // columns. No overlap at four-digit health or cap-level silver.
    use super::hud::portrait;
    portrait::badge(u, vec2(x + 44., y + 36.), 24., h);
    u.typefit(&h.name, x + 82., y + 36., 211., 22., PAPER);
    u.typefit(
        &format!("{}   ·   {} silver", h.school.name(), h.coins),
        x + 82.,
        y + 56.,
        219.,
        13.,
        MUTED,
    );
    let start = x + 314.;
    let end = x + 603.;
    let power = format!("Power {}", h.power_rating());
    u.text(&power, start, y + 32., 15.5, GOLD);
    right(
        u,
        &format!("{}/{} HP   ·   {} Qi", h.hp, h.max_hp, h.qi),
        end,
        y + 32.,
        13.,
        PAPER,
    );
    let (label, tint) = match h.xp_needed() {
        Some(need) => (format!("Lv {}   ·   {} / {need} XP", h.level, h.xp), GOLD),
        None => (format!("Lv {}   ·   MAX", h.level), GAIN),
    };
    u.text(&label, start, y + 55., 12., tint);
    let rail = start + u.text_w(&label, 12.) + 10.;
    let width = (end - rail).max(0.);
    u.fill(Rect::new(rail, y + 48., width, 5.), ACTIVE);
    u.fill(Rect::new(rail, y + 48., width * portrait::xp(h), 5.), tint);
    if shell::button(
        u,
        Rect::new(x + 627., y + 23., 132., 33.),
        "Mastery",
        "B",
        false,
        true,
    ) {
        return Intent::Open(Overlay::Mastery);
    }
    u.rule(x + 20., y + 75., 850.);
    let pet = pet_tab(u, r, h);
    for (dx, label) in [
        (20., "GEAR   /   1–5 or arrows"),
        (
            257.,
            if pet {
                "COMPANION   /   SKILLS"
            } else {
                "COMPARE   /   Enter to equip"
            },
        ),
        (610., "SUPPLIES   /   RELICS"),
    ] {
        u.text(label, x + dx, y + 100., 12.5, GOLD);
    }
    let g = selection(u, r, h);
    let level = h.companion_level();
    let fox = if level == 0 {
        "Lantern Wolf".to_owned()
    } else if h.companion_active {
        format!("Rest Wolf   ·   Lv {level}")
    } else {
        format!("Call Wolf   ·   Lv {level}")
    };
    let enabled = level > 0;
    if shell::button(
        u,
        Rect::new(x + 20., y + 365., 214., 34.),
        &fox,
        if enabled { "X" } else { "" },
        false,
        enabled,
    ) || (enabled && is_key_pressed(KeyCode::X))
    {
        return Intent::Companion(CompanionCommand::Toggle);
    }
    let comparison = if pet {
        pet_details(u, r, h);
        Intent::None
    } else {
        compare(u, r, h, g)
    };
    let other = kit(u, r, h);
    u.rule(x + 20., y + 438., 850.);
    u.text(
        &format!(
            "K    {}   ·   {} Qi   /   {:.1}s",
            h.school.art(),
            h.art_cost(),
            h.art_cooldown() as f32 * world::TICK
        ),
        x + 22.,
        y + 469.,
        14.,
        PAPER,
    );
    u.text(
        &format!(
            "H    {}   ·   {} Qi   /   {:.1}s",
            h.school.second_art(),
            h.second_art_cost(),
            h.second_art_cooldown() as f32 * world::TICK
        ),
        x + 340.,
        y + 469.,
        14.,
        GAIN,
    );
    let workshop = h.notice.starts_with("No-save combat workshop.");
    if !workshop && !h.threatened {
        if shell::button(
            u,
            Rect::new(x + 639., y + 449., 231., 32.),
            "Reedbank Works",
            "F6",
            false,
            true,
        ) {
            return Intent::Open(Overlay::Works);
        }
    } else {
        right(
            u,
            if workshop {
                "Practice · F7 reset · Not saved"
            } else if h.threatened {
                "In combat"
            } else {
                h.school.spec()
            },
            x + 868.,
            y + 469.,
            13.,
            if workshop {
                GOLD
            } else if h.threatened {
                LOSS
            } else {
                MUTED
            },
        );
    }
    if matches!(comparison, Intent::None) {
        other
    } else {
        comparison
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{School, World};
    #[test]
    fn gear_comparison_tracks_real_losses_and_never_promises_healing() {
        let mut w = World::new();
        let id = w.join("Walker", School::JadeBlade).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        assert_eq!(gate(&h, Gear::RedJade), Gate::Locked);
        h.seal_unlocked = true;
        h.threatened = true;
        assert_eq!(gate(&h, Gear::RedJade), Gate::Combat);
        h.threatened = false;
        assert_eq!(gate(&h, Gear::RedJade), Gate::Ready);
        assert_eq!(preview(&h, Gear::RedJade), (100, 100));
        assert_eq!(preview(&h, Gear::Ironbark), (115, 135));
        h.gear = Gear::RedJade;
        h.max_hp = 100;
        h.hp = 72;
        assert_eq!(gate(&h, Gear::RedJade), Gate::Worn);
        assert_eq!(preview(&h, Gear::Ironbark), (72, 135));
        assert_eq!(stats(&h, Gear::RiverPearl)[2..], [18, 65, 43, 5, 115]);
        h.combo = 2;
        assert_eq!(stats(&h, Gear::Ironbark)[2..], [23, 59, 67, 0, 135]);
        assert_eq!(h.gear, Gear::RedJade);
    }
    #[test]
    fn preview_matches_real_server_equips_across_all_schools_and_slots() {
        // Include a live fox and both pendant states: these affect rating,
        // but are independent of the move the player is previewing.
        for school in School::ALL {
            for pendant in [false, true] {
                let mut w = World::new();
                let id = w.join("Walker", school).unwrap();
                let mut save = w.progress(id).unwrap();
                save.quest = Quest::Complete;
                save.expedition = lantern_vale::expedition::Expedition::Complete;
                save.vault = Vault::Complete;
                save.ward_pendant = pendant;
                save.seal_unlocked = true;
                save.seal_equipped = true;
                save.silk_sigil = true;
                save.companion_active = true;
                assert!(w.restore_progress(id, save));
                for g in Gear::ALL.into_iter().chain([Gear::Traveler]) {
                    let h = w.view(id).heroes.remove(0);
                    let forecast = stats(&h, g);
                    let (hp, cap) = preview(&h, g);
                    assert_eq!(w.progress(id).unwrap().gear, h.gear);
                    w.input(
                        id,
                        world::Input {
                            gear: Some(g),
                            ..Default::default()
                        },
                    );
                    w.step();
                    let after = w.view(id).heroes.remove(0);
                    assert_eq!(after.gear, g);
                    assert_eq!(u32::try_from(forecast[0]).unwrap(), after.power_rating());
                    assert_eq!(
                        forecast[1],
                        (1..=3)
                            .map(|i| i32::from(after.strike_damage(i)))
                            .sum::<i32>()
                    );
                    assert_eq!((hp, cap), (i32::from(after.hp), i32::from(after.max_hp)));
                }
            }
        }
    }
    #[test]
    fn skills_compare_current_bond_without_premature_max_or_formula_copies() {
        use lantern_vale::companion::{FOX_MAX_LEVEL, fox_level_xp};
        let mut w = World::new();
        let id = w.join("Rin", School::MistFan).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        h.seal_unlocked = true;
        h.companion_active = true;
        for level in [3, 30, 60, 90, FOX_MAX_LEVEL - 1, FOX_MAX_LEVEL] {
            h.fox_xp = Some(fox_level_xp(level));
            assert_eq!(training(&h).contains("Maximum"), level == FOX_MAX_LEVEL);
            let ward = ward_description(&h);
            assert!(ward.contains(&format!("{}%", h.fox_ward_percent())));
            assert!(ward.contains(&format!("up to {}", h.fox_ward_limit())));
            let mark = mark_description(&h);
            assert!(mark.contains(&format!("+{} damage", h.fox_mark_damage())));
            assert_eq!(mark.contains(" Qi"), h.fox_mark_qi() > 0);
        }
    }
    #[test]
    fn every_item_and_submit_are_distinct_in_all_supported_sizes() {
        for (w, h) in [
            (320., 220.),
            (640., 360.),
            (800., 600.),
            (1280., 720.),
            (1920., 1080.),
            (3840., 2160.),
        ] {
            let (u, r) = layout(w, h);
            let outer = u.bounds(r);
            assert!(
                outer.x >= 0.
                    && outer.y >= 0.
                    && outer.right() <= w + 0.1
                    && outer.bottom() <= h + 0.1
            );
            for i in 0..Gear::ALL.len() {
                assert!(!item(r, i).overlaps(&submit(r)));
                assert!(r.contains(item(r, i).center()));
                if i > 0 {
                    assert!(!item(r, i - 1).overlaps(&item(r, i)));
                }
            }
        }
    }
}
