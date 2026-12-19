//! Character progression view. The server owns unlocks and branch changes.
use super::{BRASS, DULL, Intent, JADE, Layout, PAPER, shell};
use lantern_vale::world::{self, Hero, Mastery};
use macroquad::prelude::*;

const PRECISION: Color = Color::new(0.95, 0.64, 0.44, 1.);
const FLOW: Color = Color::new(0.52, 0.87, 0.81, 1.);
const SURFACE: Color = Color::new(0.068, 0.091, 0.132, 0.95);
const EDGE: Color = Color::new(0.65, 0.70, 0.81, 0.48);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Eligibility {
    Locked,
    Busy,
    VisitElder,
    Ready,
}

impl Eligibility {
    fn from_state(level: u8, seal: bool, threatened: bool, distance: f32) -> Self {
        if level < 2 || !seal {
            Self::Locked
        } else if threatened {
            Self::Busy
        } else if distance > 75. {
            Self::VisitElder
        } else {
            Self::Ready
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Locked => "LOCKED  /  LEVEL 2 AND WARDEN SEAL",
            Self::Busy => "OUT OF COMBAT REQUIRED",
            Self::VisitElder => "RETURN TO ELDER LIN",
            Self::Ready => "ELDER LIN  /  TRAINING AVAILABLE",
        }
    }

    fn note(self) -> &'static str {
        match self {
            Self::Locked => {
                "Reach level 2 and earn the Iron Warden’s seal. It need not be equipped."
            }
            Self::Busy => "Leave the fight before changing your mastery.",
            Self::VisitElder => {
                "Return to Elder Lin at the Western Shrine to choose or swap a branch."
            }
            Self::Ready => "Choose one branch. You can switch freely here when out of combat.",
        }
    }
}

fn panel_layout(w: f32, h: f32) -> Layout {
    let k = (w / 730.).min(h / 493.).clamp(0.38, 1.56);
    Layout {
        k,
        w: w / k,
        h: h / k,
    }
}

fn frame(u: Layout) -> Rect {
    u.fit(690., 459.)
}

fn stripe(u: Layout, rect: Rect, text: &str, value: &str) {
    u.fill(rect, SURFACE);
    u.typefit(text, rect.x + 11., rect.y + 16., rect.w - 20., 10., DULL);
    u.typefit(value, rect.x + 11., rect.y + 36., rect.w - 20., 16., PAPER);
}

fn glyph(u: Layout, center: Vec2, exact: bool, color: Color) {
    let p = |x, y| center + vec2(x, y);
    let stroke = |a: (f32, f32), b: (f32, f32)| u.line(p(a.0, a.1), p(b.0, b.1), 1.7, color);
    if exact {
        stroke((-9_f32, 9_f32), (9., -9.));
        stroke((3., -9.), (9., -9.));
        stroke((9., -9.), (9., -3.));
        stroke((-7., 1.), (-1., 7.));
    } else {
        for i in 0..3 {
            let delta = i as f32 * 5.4 - 5.4;
            stroke((-8., delta + 3.), (-2., delta - 2.));
            stroke((-2., delta - 2.), (3.5, delta + 1.));
            stroke((3.5, delta + 1.), (9., delta - 3.5));
        }
    }
}

pub(super) fn panel(hero: Option<&Hero>) -> Intent {
    let u = panel_layout(screen_width().max(320.), screen_height().max(220.));
    draw_rectangle(
        0.,
        0.,
        screen_width(),
        screen_height(),
        Color::new(0.016, 0.025, 0.034, 0.58),
    );
    let r = frame(u);
    shell::panel(u, r);
    let x = r.x + 26.;
    let y = r.y;
    let w = r.w - 52.;
    shell::header(
        u,
        x,
        y,
        w,
        "TRAVELLER  /  PROGRESSION",
        "Character mastery",
        "Train one branch of your school. The choice changes how you fight.",
    );
    if shell::button(
        u,
        Rect::new(r.right() - 105., y + 27., 78., 26.),
        "Close",
        "",
        false,
        true,
    ) {
        return Intent::Close;
    }

    let Some(h) = hero else {
        u.text(
            "Enter the world to view your character.",
            x,
            y + 158.,
            16.,
            DULL,
        );
        return Intent::None;
    };
    let status = Eligibility::from_state(
        h.level,
        h.seal_unlocked,
        h.threatened,
        h.at.distance(world::ELDER),
    );
    let wp = (w - 24.) / 4.;
    for (i, (key, value)) in [
        ("SCHOOL", h.school.name().to_owned()),
        ("TRAIL LEVEL", format!("{}", h.level)),
        ("HEALTH", format!("{} / {}", h.hp, h.max_hp)),
        (
            "WARDEN SEAL",
            if h.seal_unlocked {
                "Earned".into()
            } else {
                "Unclaimed".into()
            },
        ),
    ]
    .into_iter()
    .enumerate()
    {
        stripe(
            u,
            Rect::new(x + i as f32 * (wp + 8.), y + 129., wp, 47.),
            key,
            &value,
        );
    }

    let per = (w - 13.) * 0.5;
    for (i, (choice, color, key, hotkey, intent)) in [
        (
            Mastery::Precision,
            PRECISION,
            "1",
            KeyCode::Key1,
            Intent::MasteryPrecision,
        ),
        (Mastery::Flow, FLOW, "2", KeyCode::Key2, Intent::MasteryFlow),
    ]
    .into_iter()
    .enumerate()
    {
        let bx = x + i as f32 * (per + 13.);
        let top = y + 192.;
        let selected = h.mastery == Some(choice);
        let enabled = status == Eligibility::Ready && !selected;
        let tile = Rect::new(bx, top, per, 174.);
        u.fill(tile, SURFACE);
        u.line(vec2(tile.x, tile.y), vec2(tile.right(), tile.y), 2., color);
        u.line(
            vec2(tile.x, tile.bottom()),
            vec2(tile.right(), tile.bottom()),
            1.,
            EDGE,
        );
        glyph(u, vec2(tile.x + 21., tile.y + 25.), i == 0, color);
        u.serif(choice.name(), tile.x + 41., tile.y + 33., 24., PAPER);
        let category = if i == 0 {
            "TIMING  /  IMPACT"
        } else {
            "EFFICIENCY  /  TEMPO"
        };
        u.text(category, tile.x + 12., tile.y + 58., 9.5, color);
        u.two_lines(
            choice.description(h.school),
            tile.x + 12.,
            tile.y + 83.,
            tile.w - 23.,
            13.5,
            PAPER,
        );
        let title = if selected {
            "Equipped"
        } else if enabled {
            "Train branch"
        } else {
            "Unavailable here"
        };
        if shell::button(
            u,
            Rect::new(tile.x + 11., tile.bottom() - 40., tile.w - 22., 29.),
            title,
            if selected { "" } else { key },
            selected,
            enabled,
        ) || (enabled && is_key_pressed(hotkey))
        {
            return intent;
        }
    }
    let color = if status == Eligibility::Ready {
        JADE
    } else {
        BRASS
    };
    u.typefit(status.label(), x, y + 394., w, 12., color);
    u.typefit(status.note(), x, y + 417., w, 13., DULL);
    Intent::None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mastery_gate_matches_level_seal_threat_and_elder_range() {
        assert_eq!(
            Eligibility::from_state(1, true, false, 0.),
            Eligibility::Locked
        );
        assert_eq!(
            Eligibility::from_state(5, false, false, 0.),
            Eligibility::Locked
        );
        assert_eq!(
            Eligibility::from_state(2, true, true, 20.),
            Eligibility::Busy
        );
        assert_eq!(
            Eligibility::from_state(2, true, false, 76.),
            Eligibility::VisitElder
        );
        assert_eq!(
            Eligibility::from_state(2, true, false, 75.),
            Eligibility::Ready
        );
    }

    #[test]
    fn mastery_comparison_tiles_fit_compact_screens() {
        for (w, h) in [
            (320., 220.),
            (420., 300.),
            (640., 480.),
            (1280., 800.),
            (3440., 1440.),
        ] {
            let u = panel_layout(w, h);
            let b = u.bounds(frame(u));
            assert!(b.x >= 0. && b.y >= 0. && b.right() <= w + 0.1 && b.bottom() <= h + 0.1);
            assert!((frame(u).w - 65.) * 0.5 >= 255.);
            assert!(frame(u).h > 417.);
            assert!(b.w > w.min(600.) * 0.9);
        }
    }
}
