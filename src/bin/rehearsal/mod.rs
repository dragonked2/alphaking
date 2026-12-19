//! Moonwater practice ribbon. All counts and elapsed time come from the local
//! world. Only its school buttons and camera controls are client commands.
use super::{art, bar, measure, text_at};
use lantern_vale::world::{Effect, Foe, Hero, School, SparringOutcome, TICK};
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub(super) enum Change {
    Retry,
    School(School),
    Exit,
}

pub(super) fn rival_school(player: School) -> School {
    match player {
        School::JadeBlade => School::StoneStaff,
        School::MistFan => School::JadeBlade,
        School::StoneStaff => School::MistFan,
    }
}

fn school_ink(school: School) -> Color {
    match school {
        School::JadeBlade => Color::new(0.47, 0.79, 0.62, 1.),
        School::MistFan => Color::new(0.62, 0.71, 0.93, 1.),
        School::StoneStaff => Color::new(0.87, 0.63, 0.44, 1.),
    }
}

fn key_label(h: &Hero) -> (&'static str, Color) {
    let accent = school_ink(h.school);
    match h.effect.filter(|_| h.effect_ticks > 0) {
        Some(Effect::Strike) if h.school == School::MistFan => (
            match h.combo { 0 => "Arrow missed", 1 => "Arrow I", 2 => "Arrow II", _ => "Arrow III" },
            accent,
        ),
        Some(Effect::Strike) => (
            match h.combo {
                0 => "Strike missed",
                1 => "Strike I",
                2 => "Strike II",
                _ => "Strike III",
            },
            accent,
        ),
        Some(Effect::Art) => (h.school.art(), accent),
        Some(Effect::SecondArt) => (h.school.second_art(), accent),
        Some(Effect::Guard) => ("Guard", Color::new(0.59, 0.78, 0.90, 1.)),
        Some(Effect::Parry) => ("Parry", Color::new(0.83, 0.91, 1., 1.)),
        Some(Effect::Dash) => ("Dash", art::TEXT),
        Some(Effect::Hurt) => ("Staggered", Color::new(0.94, 0.56, 0.43, 1.)),
        Some(Effect::Heal) => ("Tonic", Color::new(0.67, 0.85, 0.54, 1.)),
        _ => ("J strike   K/H arts   G guard", art::TEXT),
    }
}

pub(super) fn pointer_over_controls(at: Vec2) -> bool {
    let layout = Ribbon::for_view(screen_width(), screen_height());
    layout.rect.contains(at) || layout.controls.contains(at)
}

fn coaching(h: &Hero, f: &Foe) -> Option<(String, Color)> {
    let warning = f.telegraph?;
    if !warning.contains(h.at) {
        return Some(("Clear of the rival's attack".into(), art::MINT));
    }
    let seconds = f32::from(warning.ticks) * TICK;
    let threat = Color::new(1., 0.64, 0.43, 1.);
    if warning.ticks <= h.parry_window_ticks() && h.guard_cooldown == 0 && h.qi >= lantern_vale::world::GUARD_COST
        && h.guard_ticks == 0
    {
        Some(("G  Guard now".into(), art::MINT))
    } else if h.guard_ticks > 0 {
        Some(("Guard raised".into(), art::MINT))
    } else if h.guard_cooldown != 0 || h.qi < lantern_vale::world::GUARD_COST {
        Some(("Move clear of the marked ground".into(), threat))
    } else {
        Some((format!("Incoming strike  ·  {seconds:.1}s"), threat))
    }
}

fn timer(ticks: u64) -> String {
    let tenths = ticks.saturating_mul((TICK * 1000.).round() as u64) / 100;
    format!("{}:{:02}.{}", tenths / 600, tenths / 10 % 60, tenths % 10)
}

#[derive(Clone, Copy)]
struct Ribbon {
    rect: Rect,
    controls: Rect,
    selection: bool,
    tight: bool,
}

impl Ribbon {
    fn for_view(w: f32, h: f32) -> Self {
        let selection = w >= 760. && h >= 420.;
        let tight = w < 570. || h < 390.;
        let width = if selection { 318. } else if tight { 156. } else { 222. };
        let height = if tight { 49. } else { 61. };
        let x = if w < 530. { w - width - 9. } else { (w - width) * 0.5 };
        let rect = Rect::new(x, 11., width, height);
        let control_w = if selection { 142. } else if w < 530. { 110. } else { 128. };
        let control_x = w - control_w - 10.;
        let y = if rect.right() + 8. > control_x { rect.bottom() + 6. } else { 11. };
        let controls = Rect::new(control_x, y, control_w, if selection { 112. } else { 47. });
        Self { rect, controls, selection, tight }
    }

    fn button(self, row: usize) -> Rect {
        Rect::new(self.controls.x + 3., self.controls.y + 3. + row as f32 * 21.,
            self.controls.w - 6., 20.)
    }
}

fn chip(rect: Rect, caption: &str, tone: Color, selected: bool, enabled: bool) -> bool {
    let (x, y) = mouse_position();
    let hot = enabled && rect.contains(vec2(x, y));
    let mut fill = tone;
    fill.a = if hot {
        0.24
    } else if selected {
        0.14
    } else {
        0.045
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    if hot || selected {
        fill.a = 0.58;
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1., fill);
    }
    let size = 11.;
    text_at(
        caption,
        rect.x + (rect.w - measure(caption, size as u16).width) * 0.5,
        rect.y + 14.,
        size,
        if hot || selected { tone } else { art::TEXT },
    );
    hot && is_mouse_button_pressed(MouseButton::Left)
}

pub(super) fn draw(
    h: &Hero,
    foe: Option<&Foe>,
    (state, elapsed): (SparringOutcome, u64),
    enabled: bool,
) -> Option<Change> {
    let layout = Ribbon::for_view(screen_width(), screen_height());
    let r = layout.rect;
    let charm = school_ink(h.school);
    let panel = Color::new(0.034, 0.052, 0.068, 0.92);
    let side = layout.controls;
    draw_rectangle(side.x, side.y, side.w, side.h, panel);
    draw_line(side.x, side.y, side.right(), side.y, 1., charm);
    let first = usize::from(layout.selection) * 3;
    if layout.selection {
        for (i, (school, label)) in [
            (School::JadeBlade, "1   Warrior"), (School::MistFan, "2   Archer"),
            (School::StoneStaff, "3   Magic"),
        ].into_iter().enumerate() {
            if chip(layout.button(i), label, school_ink(school), h.school == school, enabled)
                && school != h.school
            {
                return Some(Change::School(school));
            }
        }
    }
    if chip(layout.button(first), "F7   Retry", art::MINT, false, enabled) {
        return Some(Change::Retry);
    }
    if chip(layout.button(first + 1), if layout.tight { "Classes / Exit" } else { "Return to classes" },
        art::GOLD, false, enabled)
    {
        return Some(Change::Exit);
    }
    let edge = Color::new(0.25, 0.31, 0.30, 1.);
    let red = Color::new(0.74, 0.33, 0.26, 1.);
    draw_rectangle(r.x, r.y, r.w, r.h, panel);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1., edge);
    draw_rectangle(r.x, r.y, 3., r.h, charm);
    let pad = if layout.tight { 7. } else { 11. };
    let x = r.x + pad;
    let y = r.y;
    let raw = foe.map_or(0., |f| f.hp as f32 / f.max_hp.max(1) as f32);
    let rival = rival_school(h.school);
    let title = format!("{} rival", rival.name());
    let health = foe.map_or_else(|| "—".to_owned(), |f| format!("{}/{}", f.hp, f.max_hp));
    let font = if layout.tight { 10 } else { 12 };
    let health_w = measure(&health, font).width;
    text_at(&title, x, y + 15., if layout.tight { 11. } else { 15. }, art::TEXT);
    text_at(&health, r.right() - pad - health_w, y + 15., font as f32, art::TEXT);
    bar(x, y + 21., r.w - 2. * pad, if layout.tight { 4. } else { 6. }, raw, red);
    let (action, tint) = match state {
        SparringOutcome::Won => ("Round won. Try another class, or retry.".into(), art::MINT),
        SparringOutcome::Lost => ("Round lost. F7 to try again.".into(), red),
        _ => {
            let live = h.effect.filter(|_| h.effect_ticks > 0);
            if matches!(live, Some(Effect::Parry | Effect::Hurt)) {
                let (name, c) = key_label(h);
                (name.into(), c)
            } else if let Some(coach) = foe.and_then(|f| coaching(h, f)) {
                coach
            } else if live.is_some() {
                let (name, c) = key_label(h);
                (name.into(), c)
            } else {
                let tip = match h.school {
                    School::JadeBlade => "Close the gap. J combos; G parries.",
                    School::MistFan => "Aim at the rival. K fires Moonshot.",
                    School::StoneStaff => "K deals area damage and restores health.",
                };
                (tip.into(), art::TEXT)
            }
        },
    };
    let action_font = if layout.tight { 9 } else { 12 };
    let action = if measure(&action, action_font).width > r.w - 2. * pad {
        match state {
            SparringOutcome::Won => "Round won",
            SparringOutcome::Lost => "F7 to retry",
            _ => "J attack   G guard",
        }
    } else { &action };
    text_at(action, x, y + if layout.tight { 38. } else { 43. }, action_font as f32, tint);
    let clock = timer(elapsed);
    let sub = if layout.selection { "MOONWATER TRIAL · NO SAVE" } else { "1/2/3 Class · No save" };
    let sub_y = if layout.tight { 47. } else { 56. };
    text_at(sub, x, y + sub_y, if layout.tight { 7.5 } else { 9. }, art::MINT);
    text_at(&clock, r.right() - pad - measure(&clock, 9).width, y + sub_y, 9., charm);
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compact_ribbon_preserves_center_and_removes_small_buttons() {
        for (w, h) in [
            (320., 220.),
            (640., 360.),
            (800., 600.),
            (1280., 800.),
            (1920., 1080.),
        ] {
            let layout = Ribbon::for_view(w, h);
            assert!(
                layout.rect.x >= 0. && layout.rect.right() <= w && layout.rect.bottom() < h * 0.5
            );
            assert_eq!(layout.selection, w >= 760. && h >= 420.);
            assert!(!layout.controls.overlaps(&layout.rect));
            assert!(layout.controls.right() <= w && layout.controls.bottom() <= h);
            for i in 0..if layout.selection { 5 } else { 2 } {
                let button = layout.button(i);
                assert!(button.bottom() <= layout.controls.bottom());
                assert!(layout.controls.contains(button.center()));
            }
        }
        assert!(School::ALL.into_iter().all(|s| rival_school(s) != s));
        assert_eq!(timer(1234), "1:01.7");
    }
}
