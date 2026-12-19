//! Front door and overlay chrome. The live 3D world remains visible behind both.
mod invitation;
pub(super) mod wardrobe;
use super::{Click, DULL, Field, Layout, Menu, Overlay, PAPER, Session, art, crest};
use lantern_vale::world::School;
use macroquad::prelude::*;
use std::cell::Cell;

const INK: Color = Color::new(0.044, 0.074, 0.077, 1.);
const LINE: Color = Color::new(0.27, 0.39, 0.36, 0.76);
const SURFACE: Color = Color::new(0.074, 0.111, 0.115, 1.);
const RAISED: Color = Color::new(0.100, 0.161, 0.157, 1.);
const ACCENT: Color = Color::new(0.47, 0.76, 0.63, 1.);
const GOLD: Color = Color::new(0.87, 0.72, 0.48, 1.);
const MUTED: Color = Color::new(0.62, 0.70, 0.67, 1.);
const BLACK: Color = Color::new(0.032, 0.061, 0.062, 1.);
const WARN: Color = Color::new(1., 0.68, 0.43, 1.);
thread_local! {
    static MODE: Cell<usize> = const { Cell::new(0) };
}

fn border(u: Layout, r: Rect, color: Color) {
    let p = u.bounds(r);
    // Snap to pixel edges. GL line rectangles can lose two sides at a
    // fractional DPI scale, particularly in 720p and 360p windows.
    let (x, y) = (p.x.round(), p.y.round());
    let (w, h) = (p.right().round() - x, p.bottom().round() - y);
    for line in [y, y + h - 1.] {
        draw_rectangle(x, line, w, 1., color);
    }
    for line in [x, x + w - 1.] {
        draw_rectangle(line, y + 1., 1., h - 2., color);
    }
}

fn gradient(u: Layout, r: Rect, c: Color, from: f32, to: f32, horizontal: bool) {
    let r = u.bounds(r);
    let corners = [
        (r.x, r.y, from),
        (r.x + r.w, r.y, if horizontal { to } else { from }),
        (r.x + r.w, r.y + r.h, to),
        (r.x, r.y + r.h, if horizontal { from } else { to }),
    ];
    let vertices = corners.map(|(x, y, a)| Vertex {
        position: vec3(x, y, 0.),
        uv: Vec2::ZERO,
        color: Color::new(c.r, c.g, c.b, a).into(),
        normal: Vec4::ZERO,
    });
    draw_mesh(&Mesh {
        vertices: vertices.into(),
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    });
}

fn tracked(u: Layout, label: &str, x: f32, y: f32, s: f32, spacing: f32, c: Color) {
    let mut at = x;
    for ch in label.chars() {
        let mut buf = [0; 4];
        let t = ch.encode_utf8(&mut buf);
        u.text(t, at, y, s, c);
        at += u.text_w(t, s) + spacing;
    }
}

pub(super) fn panel(u: Layout, r: Rect) {
    u.fill(
        Rect::new(r.x + 5., r.y + 10., r.w, r.h),
        Color::new(0., 0.011, 0.017, 0.52),
    );
    u.fill(r, INK);
    border(u, r, LINE);
    u.fill(
        Rect::new(r.x + 1., r.y + 1., r.w - 2., 2.5),
        Color::new(0.40, 0.63, 0.52, 0.92),
    );
}

pub(super) fn button(
    u: Layout,
    r: Rect,
    text: &str,
    detail: &str,
    primary: bool,
    enabled: bool,
) -> bool {
    let hover = enabled && u.hit(r);
    let bg = match (primary, hover, enabled) {
        (_, _, false) => INK,
        (true, true, true) => Color::new(0.96, 0.83, 0.60, 1.),
        (true, false, true) => GOLD,
        (false, true, true) => RAISED,
        (false, false, true) => SURFACE,
    };
    let fg = if !enabled {
        MUTED
    } else if primary {
        BLACK
    } else {
        PAPER
    };
    u.fill(r, bg);
    border(u, r, if hover { ACCENT } else { LINE });
    let right = if detail.is_empty() {
        0.
    } else {
        u.text_w(detail, 11.) + 19.
    };
    u.typefit(
        text,
        r.x + 15.,
        r.y + r.h * 0.5 + 5.,
        r.w - 30. - right,
        15.,
        fg,
    );
    if !detail.is_empty() {
        u.text(
            detail,
            r.x + r.w - right + 4.,
            r.y + r.h * 0.5 + 4.,
            11.,
            if primary && enabled { BLACK } else { ACCENT },
        );
    }
    enabled && u.clicked(r)
}

fn school_glyph(u: Layout, x: f32, y: f32, school: School, color: Color) {
    use super::iconography::{Inlay, glyph, school_mark};
    u.circle(x, y, 10., INK);
    u.circle(x, y, 9., color);
    u.circle(x, y, 8., Color::new(color.r * 0.22, color.g * 0.22, color.b * 0.22, 1.));
    glyph(
        u, vec2(x, y), 0.50, school_mark(school),
        Inlay { face: color, light: PAPER, shade: INK },
    );
}

fn field(u: Layout, r: Rect, active: bool, name: &str, value: &str) {
    u.fill(r, if active { RAISED } else { SURFACE });
    border(u, r, if active { ACCENT } else { LINE });
    tracked(u, name, r.x + 12., r.y + 13., 9.8, 0.9, MUTED);
    let cursor = if active && ((get_time() * 2.) as u32).is_multiple_of(2) {
        "|"
    } else {
        ""
    };
    u.typefit(
        &format!("{value}{cursor}"),
        r.x + 12.,
        r.y + 31.,
        r.w - 24.,
        15.,
        PAPER,
    );
}

fn valid_char(field: Field, ch: char) -> bool {
    match field {
        Field::InvitePath => false, // Edited separately and never read while typing.
        Field::Name => ch.is_ascii_alphanumeric() || matches!(ch, ' ' | '-' | '_'),
        Field::Address => ch.is_ascii_alphanumeric() || matches!(ch, '.' | ':' | '[' | ']' | '-'),
    }
}

pub(super) fn title_rect(u: Layout) -> Rect {
    let max_width = u.w.min(1254.);
    let canvas_x = (u.w - max_width) / 2.;
    Rect::new(canvas_x + max_width - 506., (u.h - 636.) * 0.5, 470., 636.)
}

pub(super) fn title(menu: &mut Menu, interactive: bool) -> Click {
    let u = Layout::screen();
    gradient(u, Rect::new(0., 0., u.w * 0.70, u.h), BLACK, 0.88, 0., true);
    gradient(
        u,
        Rect::new(0., u.h * 0.64, u.w, u.h * 0.36),
        BLACK,
        0.02,
        0.91,
        false,
    );
    let max_width = u.w.min(1254.);
    let canvas_x = (u.w - max_width) / 2.;
    let pane = title_rect(u);
    let y = pane.y;
    let inner = pane.x + 24.;
    let width = pane.w - 48.;

    let mast = canvas_x + 60.;
    let mast_y = u.h * 0.29;
    crest(u, mast + 14., mast_y - 61., 15., GOLD);
    tracked(
        u,
        "THE  REED  ROAD",
        mast + 40.,
        mast_y - 57.,
        12.,
        2.0,
        GOLD,
    );
    let heading = ((pane.x - mast) / 5.5).clamp(62., 89.);
    u.serif("Lantern", mast + 2., mast_y + 37., heading, BLACK);
    u.serif("Lantern", mast, mast_y + 34., heading, PAPER);
    u.serif("Vale", mast + 2., mast_y + 119., heading, BLACK);
    u.serif("Vale", mast, mast_y + 116., heading, PAPER);
    u.fill(Rect::new(mast, mast_y + 143., 64., 2.), GOLD);
    u.text(
        "Follow the old trade road.",
        mast,
        mast_y + 174.,
        17.,
        PAPER,
    );
    u.text(
        "Defend the villages beyond Jade Pass.",
        mast,
        mast_y + 199.,
        16.,
        DULL,
    );
    let bottom = u.h - 43.;
    u.fill(
        Rect::new(mast, bottom - 22., 176., 34.),
        Color::new(0.04, 0.08, 0.08, 0.82),
    );
    tracked(
        u,
        "NATIVE  PLAYTEST",
        mast + 12.,
        bottom - 2.,
        10.,
        1.25,
        ACCENT,
    );
    u.text(
        env!("CARGO_PKG_VERSION"),
        mast + 129.,
        bottom - 1.,
        11.,
        MUTED,
    );

    panel(u, pane);
    tracked(u, "CHARACTER SELECT", inner, y + 33., 10.5, 1.15, ACCENT);
    u.serif("Choose your class", inner, y + 76., 34., PAPER);

    let tabs_y = y + 98.;
    let tw = (width - 5.) * 0.5;
    let third = (width - 10.) / 3.;
    let tabs: [Rect; 3] =
        std::array::from_fn(|i| Rect::new(inner + (third + 5.) * i as f32, tabs_y, third, 37.));
    let mut mode = MODE.get();
    if interactive {
        let quick = is_key_pressed(KeyCode::F6);
        let picked = if quick {
            Some(2)
        } else if menu.field.is_none() && is_key_pressed(KeyCode::Left) {
            Some(mode.saturating_sub(1))
        } else if menu.field.is_none() && is_key_pressed(KeyCode::Right) {
            Some((mode + 1).min(2))
        } else {
            tabs.iter().position(|r| u.clicked(*r))
        };
        if let Some(tab) = picked {
            mode = tab;
            MODE.set(mode);
            menu.field = quick.then_some(Field::InvitePath);
            menu.error.clear();
        }
    }
    let shared = mode == 1;
    let enter = interactive && menu.field.is_none() && is_key_pressed(KeyCode::Enter);
    for (i, name) in ["Solo", "Guest server", "Saved co-op"]
        .into_iter()
        .enumerate()
    {
        let r = tabs[i];
        let selected = i == mode;
        u.fill(
            r,
            if selected {
                RAISED
            } else if interactive && u.hit(r) {
                SURFACE
            } else {
                INK
            },
        );
        border(u, r, if selected { ACCENT } else { LINE });
        if selected {
            u.fill(Rect::new(r.x + 1., r.y + r.h - 2., r.w - 2., 1.6), ACCENT);
        }
        u.text(
            name,
            r.x + 13.,
            r.y + 24.,
            14.,
            if selected { PAPER } else { MUTED },
        );
    }
    if mode == 2 {
        return invitation::draw(menu, u, pane, interactive);
    }
    u.typefit(
        if shared {
            "No server save here. Have an invitation? F6 opens saved co-op."
        } else {
            "Explore freely or follow the story. Progress saves locally."
        },
        inner,
        y + 160.,
        width,
        13.,
        MUTED,
    );

    let class_card = |i: usize| {
        let column = (width - 16.) / 3.;
        Rect::new(inner + i as f32 * (column + 8.), y + 187., column, 184.)
    };
    if interactive {
        let mouse = (0..School::ALL.len()).find(|&i| u.clicked(class_card(i)));
        let key = if menu.field.is_none() {
            [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3].into_iter().position(is_key_pressed)
                .or_else(|| {
                    if is_key_pressed(KeyCode::Down) { Some((menu.school + 1) % School::ALL.len()) }
                    else if is_key_pressed(KeyCode::Up) {
                        Some((menu.school + School::ALL.len() - 1) % School::ALL.len())
                    } else { None }
                })
        } else { None };
        if let Some(i) = mouse.or(key) {
            menu.school = i;
            menu.field = None;
            menu.error.clear();
        }
    }
    let class_mid = |t: &str, r: Rect, at: f32, size: f32, tint: Color| {
        let size = size * ((r.w - 12.) / u.text_w(t, size).max(1.)).clamp(0.68, 1.);
        u.text(t, r.center().x - u.text_w(t, size) * 0.5, r.y + at, size, tint);
    };
    for (i, (school, identity)) in [
        (School::JadeBlade, "Close-range sword"),
        (School::MistFan, "Long-range bow"),
        (School::StoneStaff, "Staff and wards"),
    ].into_iter().enumerate() {
        let r = class_card(i);
        let selected = menu.school == i;
        let hot = interactive && u.hit(r);
        let tone = art::tint(school);
        let base = if selected { RAISED } else if hot { SURFACE } else { INK };
        u.fill(r, base);
        gradient(u, Rect::new(r.x + 1., r.y + 1., r.w - 2., 108.), tone,
            if selected { 0.20 } else { 0.09 }, 0., false);
        border(u, r, if selected { tone } else { LINE });
        if selected { u.fill(Rect::new(r.x, r.y, r.w, 2.), tone); }
        let crest = vec2(r.center().x, r.y + 49.);
        super::hud::portrait::class_seal(u, crest, 28., school);
        school_glyph(u, crest.x + 23., crest.y + 21., school, tone);
        let key = ["1", "2", "3"][i];
        u.text(key, r.x + 9., r.y + 15., 10.5, if selected { tone } else { MUTED });
        class_mid(school.name(), r, 104., 22., PAPER);
        class_mid(identity, r, 123., 11.5, tone);
        u.line(vec2(r.x + 12., r.y + 133.), vec2(r.right() - 12., r.y + 133.), 1., LINE);
        class_mid(&format!("K   {}", school.art()), r, 151., 11.5, PAPER);
        class_mid(&format!("{} starting HP", school.health()), r, 170., 10.5, DULL);
    }

    let fy = y + 393.;
    let cw = if shared { (width - 8.) * 0.41 } else { width };
    let nickname = Rect::new(inner, fy, cw, 42.);
    let address = Rect::new(inner + cw + 8., fy, width - cw - 8., 42.);
    if interactive {
        if u.clicked(nickname) {
            menu.field = Some(Field::Name);
        } else if shared && u.clicked(address) {
            menu.field = Some(Field::Address);
        }
        if is_key_pressed(KeyCode::Tab) {
            menu.field = match menu.field {
                None => Some(Field::Name),
                Some(Field::Name) if shared => Some(Field::Address),
                _ => None,
            };
        }
        if let Some(active) = menu.field {
            let value = if active == Field::Name {
                &mut menu.name
            } else {
                &mut menu.address
            };
            let control = is_key_down(KeyCode::LeftControl)
                || is_key_down(KeyCode::RightControl)
                || is_key_down(KeyCode::LeftSuper);
            if control && is_key_pressed(KeyCode::A) {
                value.clear();
            }
            if is_key_pressed(KeyCode::Backspace) {
                value.pop();
            }
            while let Some(ch) = get_char_pressed() {
                if !control
                    && valid_char(active, ch)
                    && value.len() < if active == Field::Name { 18 } else { 68 }
                {
                    value.push(ch);
                }
            }
            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) {
                menu.field = None;
            }
        } else {
            while get_char_pressed().is_some() {}
        }
    }
    field(
        u,
        nickname,
        menu.field == Some(Field::Name),
        "CHARACTER NAME",
        &menu.name,
    );
    if shared {
        field(
            u,
            address,
            menu.field == Some(Field::Address),
            "SERVER ADDRESS : PORT",
            &menu.address,
        );
    }

    let available = if shared {
        false
    } else {
        match &menu.solo_slot {
            Some((name, school, found)) if *school == menu.school && *name == menu.name => *found,
            _ => {
                let found = crate::profile::available(&menu.name, School::ALL[menu.school]);
                menu.solo_slot = Some((menu.name.clone(), menu.school, found));
                found
            }
        }
    };
    let label = if shared {
        "Join as guest"
    } else if available {
        "Resume game"
    } else {
        "Start game"
    };
    let detail = if shared {
        "GUEST SESSION  ·  PROGRESS NOT SAVED"
    } else if available {
        "LOCAL SAVE FOUND"
    } else {
        "CHAPTER ONE  ·  THE LANTERN OATH"
    };
    tracked(
        u,
        detail,
        inner,
        y + 453.,
        9.5,
        0.8,
        if available { ACCENT } else { MUTED },
    );
    let launch = button(
        u,
        Rect::new(inner, y + 466., if shared { width } else { tw }, 48.),
        label,
        "ENTER",
        true,
        interactive,
    );
    let practice = !shared && (button(
        u, Rect::new(inner + tw + 5., y + 466., tw, 48.),
        "Try class", "T", false, interactive,
    ) || (interactive && menu.field.is_none() && is_key_pressed(KeyCode::T)));
    if !shared {
        u.typefit("Try class opens a fight without saving.", inner + tw + 5., y + 527., tw, 10., DULL);
    }
    let display = button(
        u,
        Rect::new(inner, y + 534., tw, 33.),
        "Display",
        "F10",
        false,
        interactive,
    );
    let controls = button(
        u,
        Rect::new(inner + tw + 5., y + 534., tw, 33.),
        "Field guide",
        "F1",
        false,
        interactive,
    );
    let court = button(
        u, Rect::new(inner, y + 577., tw, 32.),
        "Bot Court Arena", "", true, interactive,
    );
    let road = button(
        u, Rect::new(inner + tw + 5., y + 577., tw, 32.),
        "Living Road", "", false, interactive,
    );
    if !menu.error.is_empty() {
        u.typefit(&menu.error, inner, y + 625., width, 12., WARN);
    } else {
        u.text(
            if shared {
                "Saved character? Press F6 instead."
            } else {
                "No account or server required."
            },
            inner,
            y + 625.,
            12.,
            MUTED,
        );
    }

    let mut next = Click::default();
    let school = School::ALL[menu.school];
    if practice {
        next.session = Session::class_trial(&menu.name, school);
        next.class_trial = next.session.is_some();
        menu.field = None;
    } else if launch || enter {
        if shared {
            if menu.address.trim().is_empty() {
                menu.error = "Enter the server address and port.".into();
                menu.field = Some(Field::Address);
            } else {
                next.session = Some(Session::remote(
                    menu.address.clone(),
                    menu.name.clone(),
                    school,
                ));
            }
        } else {
            next.session = Some(Session::solo(&menu.name, school));
            menu.solo_slot = None;
        }
    }
    if display {
        next.overlay = Some(Overlay::Settings);
    }
    if controls {
        next.overlay = Some(Overlay::Controls);
    }
    if court || road {
        menu.field = None;
        next.activity = Some(if court { super::activities::Activity::Court } else { super::activities::Activity::Road });
    }
    next
}

pub(super) fn header(u: Layout, x: f32, y: f32, width: f32, tag: &str, title: &str, body: &str) {
    tracked(u, tag, x, y + 34., 10.5, 1.1, ACCENT);
    u.serif(title, x, y + 74., 36., PAPER);
    u.typefit(body, x, y + 100., width, 14., DULL);
    u.line(vec2(x, y + 115.), vec2(x + width, y + 115.), 1., LINE);
}
