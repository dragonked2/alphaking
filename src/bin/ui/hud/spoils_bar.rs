//! The experience rail, monster bag and auto-strike switch all remain in
//! the same slots regardless of loot, target, school or current cooldown.
use super::*;
use lantern_vale::loot::{LootGain, LootRarity};

const AMBER: Color = Color::new(0.86, 0.71, 0.46, 1.);
const EMERALD: Color = Color::new(0.64, 0.84, 0.73, 1.);

fn experience(h: &Hero) -> (f32, String) {
    match h.xp_needed().filter(|n| *n > 0) {
        Some(n) => (
            (h.xp as f32 / n as f32).min(1.),
            format!("XP   {} / {n}", h.xp),
        ),
        None => (1., "MAX LEVEL".into()),
    }
}

fn gain_color(gain: LootGain) -> Color {
    match gain.kind.rarity() {
        LootRarity::Common => SILK,
        LootRarity::Uncommon => EMERALD,
        LootRarity::Rare => Color::new(0.58, 0.84, 1., 1.),
    }
}

fn progress(g: HudLayout, h: &Hero, hot: bool, gain: Option<LootGain>) {
    let u = g.u;
    let r = g.xp;
    let y = r.center().y;
    let (progress, label) = experience(h);
    let size = if r.h < 13. { 10. } else { 12. };
    let color = if h.xp_needed().is_none() {
        EMERALD
    } else if hot {
        IVORY
    } else {
        AMBER
    };
    let level = format!("Lv {}", h.level);
    let right = r.right() - u.text_w(&label, size) - 4.;
    let x = r.x + (u.text_w(&level, size) + 11.).max(48.);
    let width = (right - 10. - x).max(1.);
    wash(u, r, 17., 4., INK);
    u.text(&level, r.x + 3., y + size * 0.35, size, IVORY);
    u.text(&label, right, y + size * 0.35, size, color);
    let fill = width * progress;
    let k = if r.h < 13. { 4. } else { 6. };
    let top = y - k * 0.5;
    u.fill(
        Rect::new(x, top - 1., width, k + 2.),
        blend(INK, BRONZE, 0.54),
    );
    u.fill(Rect::new(x, top, width, k), INK_LIGHT);
    if fill > 0. {
        u.fill(Rect::new(x, top, fill, k), blend(BRONZE, color, 0.45));
        u.fill(Rect::new(x, top, fill, k * 0.55), color);
        rule(u, x, top, fill, blend(IVORY, color, 0.34));
    }
    for i in 1..10 {
        let dx = x + i as f32 * 0.1 * width;
        u.line(
            vec2(dx, top),
            vec2(dx, top + k),
            if i == 5 { 2. } else { 1. },
            opacity(INK, 0.82),
        );
    }
    for dx in [x, x + width] {
        polygon(u, vec2(dx, y), 4, k * 0.8, 0., BRONZE);
        polygon(u, vec2(dx, y), 4, k * 0.48, 0., INK);
    }
    if fill > 0. {
        polygon(u, vec2(x + fill, y), 4, k * 0.85, 0., color);
        polygon(u, vec2(x + fill, y), 4, k * 0.55, 0., IVORY);
    }
    // Give the pickup its own line beside the bag, never replacing the
    // progression numbers, an NPC's text, or the center of the fight.
    if let Some(gain) = gain {
        let tint = gain_color(gain);
        let title = format!("+{}  {}", gain.count, gain.kind.name());
        let text = u.text_w(&title, size);
        let tag = Rect::new(x + width - text - 7., top - 4., text + 12., k + 8.);
        let fade = (gain.ticks as f32 / 8.).min(1.);
        wash(u, tag, 7., 2., opacity(INK, fade));
        u.text(
            &title,
            tag.x + 6.,
            y + size * 0.35,
            size,
            opacity(tint, fade),
        );
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Button {
    Auto,
    Bag,
}
impl Button {
    fn press(self, out: &mut HudEvent) {
        match self {
            Self::Auto => out.toggle_auto = true,
            Self::Bag => out.open = Some(Overlay::Spoils),
        }
    }
    fn help(self, active: bool) -> String {
        match self {
            Self::Auto if active => {
                "Shift+J   ·   Stop auto-attack. Manual movement and skills pause the chase."
            }
            Self::Auto => {
                "Shift+J   ·   Chase and strike nearby enemies. Use movement or skills to take over."
            }
            Self::Bag => "Shift+I   ·   Monster drops and salves. Equipment stays in Pack (I).",
        }
        .to_owned()
    }
}

pub(super) fn draw(
    g: HudLayout,
    h: &Hero,
    interactive: bool,
    active: bool,
    out: &mut HudEvent,
) -> Option<String> {
    let u = g.u;
    let gain = h.loot_gain.filter(|d| d.count > 0 && d.ticks > 0);
    let hover = interactive && u.hit(g.xp);
    progress(g, h, hover, gain);
    let mut tip = if hover {
        Some(if let Some(need) = h.xp_needed() {
            format!(
                "Level {}   ·   {} XP to level {}",
                h.level,
                need.saturating_sub(h.xp),
                h.level + 1
            )
        } else {
            "Maximum level reached.".into()
        })
    } else {
        None
    };
    for (button, r) in [(Button::Auto, g.auto), (Button::Bag, g.bag)] {
        let hot = interactive && u.hit(r);
        let bag = button == Button::Bag;
        let lit = if bag { gain.is_some() } else { active };
        let tint = if hot {
            IVORY
        } else if bag {
            gain.map_or(SILK, gain_color)
        } else if active {
            EMERALD
        } else {
            SOFT
        };
        let background = if hot || lit {
            blend(INK, tint, 0.13)
        } else {
            INK
        };
        wash(u, r, 7., 4., background);
        let x = r.center().x;
        let small = r.h < 62.;
        let mid = vec2(x, r.y + if small { 17. } else { 19. });
        let key = if bag { "Shift+I" } else { "Shift+J" };
        let name = if bag {
            format!("Bag  {}", h.loot.total())
        } else if active {
            "Auto ON".into()
        } else {
            "Auto OFF".into()
        };
        let edge = opacity(tint, if lit || hot { 0.92 } else { 0.35 });
        rule(u, r.x + 3., r.y + 1., r.w - 6., edge);
        rule(u, r.x + 3., r.bottom(), r.w - 6., opacity(SILK, 0.47));
        use crate::ui::iconography::{Inlay, Mark, glyph};
        let face = if bag { blend(tint, BRONZE, 0.3) } else { tint };
        glyph(
            u,
            mid,
            if small { 0.98 } else { 1.10 },
            if bag { Mark::Spoils } else { Mark::Pursuit },
            Inlay {
                face,
                light: blend(face, IVORY, if lit || hot { 0.78 } else { 0.5 }),
                shade: blend(face, INK, 0.53),
            },
        );
        let size = if u.text_w(&name, 12.5) < r.w - 3. {
            12.5
        } else {
            11.
        };
        centered(
            u,
            &name,
            x,
            r.bottom() - 20.5,
            size,
            if bag || lit || hot { tint } else { IVORY },
        );
        let w = u.text_w(key, 9.5) + 8.;
        super::keycap(
            u,
            Rect::new(x - w * 0.5, r.bottom() - 15., w, 12.),
            key,
            9.5,
            if lit || hot { tint } else { SOFT },
            lit || hot,
        );
        if hot {
            tip = Some(button.help(active));
            if u.clicked(r) {
                button.press(out);
            }
        }
    }
    tip
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::World;
    #[test]
    fn xp_shows_the_current_level_not_an_accumulated_or_guessed_threshold() {
        let mut w = World::new();
        let id = w.join("Rin", School::JadeBlade).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        h.level = 4;
        let need = h.xp_needed().unwrap();
        h.xp = need / 3;
        assert_eq!(
            experience(&h),
            (h.xp as f32 / need as f32, format!("XP   {} / {need}", h.xp))
        );
        h.level = lantern_vale::progression::MAX_LEVEL - 1;
        h.xp = h.xp_needed().unwrap() - 1;
        assert!(experience(&h).0 < 1.);
        h.level = lantern_vale::progression::MAX_LEVEL;
        h.xp = 512;
        assert_eq!(experience(&h), (1., "MAX LEVEL".into()));
    }

    #[test]
    fn controls_are_independent_of_skills_and_pack() {
        let mut bag = HudEvent::default();
        Button::Bag.press(&mut bag);
        assert!(matches!(bag.open, Some(Overlay::Spoils)) && !bag.toggle_auto);
        let mut auto = HudEvent::default();
        Button::Auto.press(&mut auto);
        assert!(auto.toggle_auto && auto.open.is_none());
        assert!(auto.action == 0 && !auto.second_art);
    }
}
