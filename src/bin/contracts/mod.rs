//! A local repeatable encounter cockpit. Counts, outcome and elapsed time
//! are read from the actual world; none of the controls can grant rewards.
use super::{art, bar, measure, text_at};
use lantern_vale::world::{ReedContract, ReedStatus, SparringOutcome, TICK};
use macroquad::prelude::*;

pub(super) fn parse(value: Option<&str>) -> ReedContract {
    match value {
        Some("crossfire") => ReedContract::Crossfire,
        Some("reinforcements") => ReedContract::Reinforcements,
        _ => ReedContract::Sweep,
    }
}

fn label(contract: ReedContract) -> &'static str {
    match contract {
        ReedContract::Sweep => "1: Sweep",
        ReedContract::Crossfire => "2: Crossfire",
        ReedContract::Reinforcements => "3: Waves",
    }
}

fn tint(contract: ReedContract) -> Color {
    match contract {
        ReedContract::Sweep => Color::new(0.59, 0.79, 0.64, 1.),
        ReedContract::Crossfire => Color::new(0.65, 0.77, 0.92, 1.),
        ReedContract::Reinforcements => Color::new(0.92, 0.68, 0.46, 1.),
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Change {
    Retry,
    Contract(ReedContract),
}

fn bounds(width: f32, height: f32) -> (Rect, bool) {
    super::ui::reed_contract_bounds(width, height)
}

fn display_time(ticks: u64) -> String {
    let tenth = ticks.saturating_mul((TICK * 1000.).round() as u64) / 100;
    format!("{}:{:02}.{}", tenth / 600, tenth / 10 % 60, tenth % 10)
}

fn fitted(label: &str, x: f32, y: f32, size: f32, width: f32, dye: Color) {
    let max_font = size.floor() as u16;
    if width <= 0. {
        return;
    }
    // Using an 8px floor must not allow long hints to draw through the
    // timer, the score, or the no-save tag in compact objective wings.
    if let Some(font) = (9..=max_font)
        .rev()
        .find(|&font| measure(label, font).width <= width)
    {
        text_at(label, x, y, font as f32, dye);
        return;
    }
    let mut end = label.len();
    loop {
        let fitted = format!("{}…", label[..end].trim_end());
        if measure(&fitted, 9).width <= width {
            text_at(&fitted, x, y, 9., dye);
            return;
        }
        let Some((i, _)) = label[..end].char_indices().next_back() else {
            return;
        };
        end = i;
    }
}

fn button(rect: Rect, title: &str, selected: bool, colour: Color, enabled: bool) -> bool {
    let hot = enabled && rect.contains(mouse_position().into());
    let mut bg = colour;
    bg.a = if hot {
        0.23
    } else if selected {
        0.14
    } else {
        0.06
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, bg);
    if hot || selected {
        bg.a = 0.52;
        draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1., bg);
    }
    let size = 11.;
    let width = measure(title, size as u16).width.max(1.);
    let fit = ((rect.w - 5.) / width).clamp(0.72, 1.);
    let x = rect.x + (rect.w - width * fit) * 0.5;
    text_at(
        title,
        x,
        rect.y + 13.5,
        size * fit,
        if hot || selected { colour } else { art::TEXT },
    );
    hot && is_mouse_button_pressed(MouseButton::Left)
}

pub(super) fn draw(s: ReedStatus, enabled: bool) -> Option<Change> {
    let (r, large) = bounds(screen_width(), screen_height());
    let colour = tint(s.contract);
    let pad = if large { 11. } else { 7. };
    let x = r.x + pad;
    let y = r.y;
    let small = if large { 1. } else { r.h / 65. };
    let inner = r.w - 2. * pad;
    draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.044, 0.064, 0.066, 0.94));
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1., Color::new(0.31, 0.37, 0.34, 1.));
    draw_rectangle(r.x, r.y, 3., r.h, colour);
    let timer = display_time(s.elapsed);
    let tw = measure(&timer, 11).width;
    fitted(
        "REED CONTRACTS",
        x,
        y + 15. * small,
        12.,
        inner - tw - 7.,
        art::GOLD,
    );
    text_at(&timer, r.right() - pad - tw, y + 15. * small, 11., colour);
    let total = s.contract.goal();
    let title = match s.outcome {
        SparringOutcome::Won => "Contract cleared",
        SparringOutcome::Lost => "Run ended",
        _ => s.contract.name(),
    };
    bar(
        x,
        y + 23. * small,
        inner,
        4.,
        s.kills as f32 / f32::from(total.max(1)),
        colour,
    );
    let count = format!("{} / {}", s.kills.min(total), total);
    let count_w = measure(&count, 13).width;
    fitted(
        title,
        x,
        y + 46. * small,
        if large { 16. } else { 13. },
        inner - count_w - 8.,
        colour,
    );
    text_at(
        &count,
        r.right() - pad - count_w,
        y + 46. * small,
        13.,
        art::TEXT,
    );
    let subtitle = match s.outcome {
        SparringOutcome::Won => format!(
            "{}   ·   {} hits taken, {} parries",
            s.medal(),
            s.hits_taken,
            s.parries
        ),
        SparringOutcome::Lost => "F7 retry   ·   1–3 change contract".into(),
        _ if s.next_wave_in > 0 => {
            format!("Reinforcements in {:.1}s", s.next_wave_in as f32 * TICK)
        }
        _ if s.wave > 1 => format!("Wave {}   ·   Clear the remaining patrol", s.wave),
        _ if r.w < 310. => match s.contract {
            ReedContract::Sweep => "J interrupts powder".into(),
            ReedContract::Crossfire => "Sidestep spear lanes".into(),
            ReedContract::Reinforcements => "Save Qi for wave two".into(),
        },
        _ => s.contract.hint().to_string(),
    };
    if !large {
        fitted(&subtitle, x, y + 60. * small, 10., inner, art::TEXT);
        return None;
    }
    let no_save = "NO SAVE";
    let nw = measure(no_save, 10).width;
    fitted(&subtitle, x, y + 64., 11., inner - nw - 10., art::TEXT);
    text_at(no_save, r.right() - pad - nw, y + 64., 10., art::MINT);
    let cell = inner / 4.;
    for (i, kind) in ReedContract::ALL.into_iter().enumerate() {
        let rect = Rect::new(x + i as f32 * cell, y + 75., cell - 3., 19.);
        if button(rect, label(kind), s.contract == kind, tint(kind), enabled) && s.contract != kind
        {
            return Some(Change::Contract(kind));
        }
    }
    if button(
        Rect::new(x + cell * 3., y + 75., cell, 19.),
        "F7 Retry",
        false,
        art::GOLD,
        enabled,
    ) {
        return Some(Change::Retry);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contract_controls_do_not_cover_the_combat_center() {
        for (w, h) in [(320., 220.), (640., 360.), (896., 560.), (1920., 1080.)] {
            let (r, large) = bounds(w, h);
            assert!(r.x >= 0. && r.right() <= w && r.bottom() < h * 0.5);
            if large {
                assert!(r.w >= 206.);
            }
        }
        assert_eq!(parse(Some("crossfire")).goal(), 4);
        assert_eq!(parse(Some("reinforcements")).goal(), 5);
        assert_eq!(parse(None).goal(), 3);
        assert_eq!(display_time(1234), "1:01.7");
    }
}
