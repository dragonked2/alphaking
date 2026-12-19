//! A field outfitter that frames the live 3D model. It never substitutes a
//! painted preview, edits a Hero, or claims wardrobe is character equipment.
use super::{gradient, tracked};
use crate::ui::{
    BRASS, DULL, Layout, PAPER, PortraitAction, Wardrobe,
    iconography::{Inlay, glyph, school_mark},
};
use lantern_vale::world::Hero;
use macroquad::prelude::*;

const INK: Color = color_u8!(15, 25, 25, 244);
const EDGE: Color = color_u8!(150, 136, 104, 185);
const SET: Color = color_u8!(43, 58, 49, 255);
const HOVER: Color = color_u8!(54, 62, 52, 255);
const TEXT: Color = color_u8!(224, 217, 195, 255);

#[derive(Clone, Copy)]
struct Studio {
    compact: bool,
    title: Rect,
    clothes: Rect,
    camera: Rect,
    exit: Rect,
}

impl Studio {
    fn new(u: Layout, pixels: Vec2) -> Self {
        let compact = pixels.x < 850. || pixels.x < pixels.y * 1.23 || u.h < 485.;
        if compact {
            let pad = 13.;
            let w = (u.w - 2. * pad).min(430.);
            let exit = Rect::new(u.w - pad - 82., 13., 82., 30.);
            let clothes = Rect::new((u.w - w) * 0.5, u.h - 101., w, 87.);
            Self {
                compact,
                title: Rect::new(pad, 10., exit.x - pad - 12., 45.),
                clothes,
                camera: Rect::new(clothes.x, clothes.y - 35., clothes.w, 30.),
                exit,
            }
        } else {
            let pad = (u.w * 0.026).clamp(23., 55.);
            let title = Rect::new(pad, (u.h * 0.13).clamp(52., 99.), 221., 76.);
            let camera = Rect::new(u.w - pad - 158., u.h - 137., 158., 106.);
            Self {
                compact,
                title,
                clothes: Rect::new(pad, title.bottom() + 18., title.w, 309.),
                camera,
                exit: Rect::new(camera.x, title.y, camera.w, 34.),
            }
        }
    }

    fn style(self, i: usize) -> Rect {
        let r = self.clothes;
        if self.compact {
            let w = (r.w - 19.) / 3.;
            Rect::new(
                r.x + 5. + (i % 3) as f32 * (w + 4.),
                r.y + 21. + (i / 3) as f32 * 26.,
                w,
                23.,
            )
        } else {
            Rect::new(r.x + 8., r.y + 28. + i as f32 * 36., r.w - 16., 32.)
        }
    }

    fn lens(self, i: usize) -> Rect {
        if self.compact {
            let c = self.camera;
            let w = (c.w - 9.) * 0.5;
            Rect::new(c.x + 2. + i as f32 * (w + 5.), c.y + 2., w, c.h - 4.)
        } else {
            let c = self.camera;
            Rect::new(c.x + 8., c.y + 25. + i as f32 * 26., c.w - 16., 24.)
        }
    }
}

fn preview_layout(w: f32, h: f32) -> Layout {
    let k = (w / 1120.).min(h / 690.).clamp(0.65, 1.42);
    Layout {
        k,
        w: w / k,
        h: h / k,
    }
}

fn ruler(u: Layout, r: Rect) {
    u.fill(r, INK);
    u.line(vec2(r.x, r.y), vec2(r.right(), r.y), 1., EDGE);
    u.line(
        vec2(r.x, r.bottom()),
        vec2(r.right(), r.bottom()),
        1.,
        Color::new(0.54, 0.56, 0.47, 0.38),
    );
}

fn tint(style: Wardrobe) -> (Color, Color) {
    match style {
        Wardrobe::Equipped => (color_u8!(190, 160, 103, 255), color_u8!(70, 64, 45, 255)),
        Wardrobe::Traveler => (color_u8!(181, 170, 136, 255), color_u8!(82, 76, 59, 255)),
        Wardrobe::Cinnabar => (color_u8!(163, 87, 62, 255), color_u8!(75, 42, 38, 255)),
        Wardrobe::River => (color_u8!(109, 149, 145, 255), color_u8!(30, 63, 65, 255)),
        Wardrobe::Iron => (color_u8!(128, 144, 139, 255), color_u8!(52, 66, 65, 255)),
        Wardrobe::Silk => (color_u8!(150, 140, 172, 255), color_u8!(71, 57, 81, 255)),
    }
}

fn detail(style: Wardrobe) -> &'static str {
    match style {
        Wardrobe::Equipped => "Show the appearance of your equipped gear.",
        Wardrobe::Traveler => "Unadorned traveling cloth and leather.",
        Wardrobe::Cinnabar => "Rust-red trim and dark lacquer.",
        Wardrobe::River => "Muted river teal with pale accents.",
        Wardrobe::Iron => "Charcoal layers and worn metal.",
        Wardrobe::Silk => "Smoky violet and fine silk ornament.",
    }
}

fn short(style: Wardrobe) -> &'static str {
    match style {
        Wardrobe::Equipped => "Equipped",
        Wardrobe::Traveler => "Traveler",
        Wardrobe::Cinnabar => "Cinnabar",
        Wardrobe::River => "River",
        Wardrobe::Iron => "Ironbark",
        Wardrobe::Silk => "Silk",
    }
}

fn cloth(u: Layout, r: Rect, style: Wardrobe) {
    let (light, shade) = tint(style);
    u.fill(r, shade);
    let x = r.x;
    let y = r.y;
    let w = r.w;
    let h = r.h;
    draw_triangle(
        vec2(x, y) * u.k,
        vec2(x + w, y) * u.k,
        vec2(x, y + h) * u.k,
        light,
    );
    u.line(vec2(x + 1., y + h - 2.), vec2(x + w - 2., y + 1.), 1., EDGE);
}

fn option(u: Layout, r: Rect, name: &str, active: bool) -> bool {
    let hot = u.hit(r);
    if active || hot {
        u.fill(r, if hot { HOVER } else { SET });
        u.fill(
            Rect::new(r.x, r.y + 1., 2., r.h - 2.),
            if hot { PAPER } else { BRASS },
        );
    } else {
        u.fill(r, Color::new(0.16, 0.19, 0.17, 0.58));
    }
    u.typefit(
        name,
        r.x + 9.,
        r.y + r.h * 0.5 + 4.2,
        r.w - 18.,
        12.,
        if active || hot { PAPER } else { TEXT },
    );
    u.clicked(r)
}

fn exit(u: Layout, r: Rect) -> bool {
    let hot = u.hit(r);
    if hot {
        u.fill(r, HOVER);
    } else {
        ruler(u, r);
    }
    u.text("Return", r.x + 9., r.y + r.h * 0.5 + 4.3, 12., PAPER);
    let key = "Esc";
    u.text(
        key,
        r.right() - u.text_w(key, 10.) - 8.,
        r.y + r.h * 0.5 + 3.5,
        10.,
        BRASS,
    );
    u.clicked(r)
}

fn identity(u: Layout, studio: Studio, hero: &Hero) {
    let r = studio.title;
    if studio.compact {
        gradient(u, r, INK, 0.98, 0.02, true);
        u.typefit("Field wardrobe", r.x + 6., r.y + 20., r.w - 10., 17., PAPER);
        u.typefit(
            &format!("{}  /  {}", hero.name, hero.school.name()),
            r.x + 6.,
            r.y + 37.,
            r.w - 10.,
            11.5,
            TEXT,
        );
    } else {
        let field = Rect::new(r.x - 9., r.y - 8., r.w + 45., r.h + 19.);
        gradient(u, field, INK, 0.99, 0.05, true);
        tracked(
            u,
            "LANTERN VALE  /  OUTFITTER",
            r.x,
            r.y + 6.,
            10.,
            1.05,
            BRASS,
        );
        u.serif("Field wardrobe", r.x - 1., r.y + 39., 34., PAPER);
        let crest = vec2(r.x + 9., r.bottom() - 12.);
        glyph(
            u,
            crest,
            0.62,
            school_mark(hero.school),
            Inlay {
                face: BRASS,
                light: PAPER,
                shade: SET,
            },
        );
        u.typefit(
            &format!("{}  /  {}", hero.name, hero.school.name()),
            r.x + 26.,
            r.bottom() - 8.,
            r.w - 24.,
            13.,
            TEXT,
        );
    }
}

/// The render loop supplies the real facing camera and owns the selected
/// player's equipment. A palette click only requests an existing style.
pub fn portrait_panel(hero: &Hero, face: bool, style: Wardrobe) -> PortraitAction {
    let pixels = vec2(screen_width().max(320.), screen_height().max(220.));
    let u = preview_layout(pixels.x, pixels.y);
    let studio = Studio::new(u, pixels);
    identity(u, studio, hero);
    if exit(u, studio.exit) {
        return PortraitAction::Close;
    }

    let c = studio.clothes;
    ruler(u, c);
    tracked(
        u,
        "APPEARANCE",
        c.x + 9.,
        c.y + if studio.compact { 14. } else { 19. },
        10.,
        0.9,
        BRASS,
    );
    let mut result = PortraitAction::None;
    let mut highlighted = style;
    for (i, choice) in Wardrobe::ALL.into_iter().enumerate() {
        let r = studio.style(i);
        let hot = u.hit(r);
        let selected = choice == style;
        let swatch = if studio.compact { 10. } else { 17. };
        let name = if studio.compact {
            short(choice)
        } else {
            choice.name()
        };
        if selected || hot {
            u.fill(r, if hot { HOVER } else { SET });
            u.fill(
                Rect::new(r.x, r.y + 1., 2., r.h - 2.),
                if hot { PAPER } else { BRASS },
            );
        }
        cloth(
            u,
            Rect::new(r.x + 6., r.center().y - swatch * 0.5, swatch, swatch),
            choice,
        );
        let label_x = r.x + 12. + swatch;
        u.typefit(
            name,
            label_x,
            r.center().y + 4.,
            r.right() - 4. - label_x,
            if studio.compact { 10.5 } else { 13. },
            if selected || hot { PAPER } else { TEXT },
        );
        if hot {
            highlighted = choice;
        }
        if u.clicked(r) && !selected {
            result = PortraitAction::Style(choice);
        }
    }
    if studio.compact {
        u.typefit(
            "Cosmetic only  ·  Right drag: orbit  ·  Scroll: zoom",
            c.x + 8.,
            c.bottom() - 5.,
            c.w - 16.,
            10.,
            DULL,
        );
    } else {
        let y = c.y + 249.;
        u.line(vec2(c.x + 9., y), vec2(c.right() - 9., y), 1., EDGE);
        u.two_lines(
            detail(highlighted),
            c.x + 9.,
            y + 15.,
            c.w - 18.,
            11.5,
            TEXT,
        );
        u.typefit(
            "Local appearance · no gear effects",
            c.x + 9.,
            c.bottom() - 8.,
            c.w - 18.,
            10.5,
            DULL,
        );
    }

    let cam = studio.camera;
    ruler(u, cam);
    if !studio.compact {
        tracked(u, "CAMERA", cam.x + 9., cam.y + 16., 10., 1., BRASS);
        u.typefit(
            "Right drag · orbit   Scroll · zoom",
            cam.x + 8.,
            cam.bottom() - 9.,
            cam.w - 16.,
            9.,
            DULL,
        );
    }
    if option(u, studio.lens(0), "Full outfit", !face) {
        return PortraitAction::Outfit;
    }
    if option(u, studio.lens(1), "Face detail", face) {
        return PortraitAction::Face;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::Display;
    use lantern_vale::gear::Gear;
    use lantern_vale::world::{School, World};

    #[test]
    fn native_stage_keeps_center_and_all_buttons_separate() {
        for p in [
            vec2(320., 220.),
            vec2(640., 360.),
            vec2(800., 450.),
            vec2(1280., 330.),
            vec2(850., 700.),
            vec2(1280., 720.),
            vec2(2560., 1080.),
            vec2(768., 1200.),
        ] {
            let u = preview_layout(p.x, p.y);
            let s = Studio::new(u, p);
            let stage = Rect::new(u.w * 0.31, u.h * 0.27, u.w * 0.38, u.h * 0.32);
            let screen = Rect::new(0., 0., u.w, u.h);
            let buttons: Vec<_> = (0..6)
                .map(|i| s.style(i))
                .chain([s.lens(0), s.lens(1), s.exit])
                .collect();
            for (i, &r) in buttons.iter().enumerate() {
                assert!(
                    screen.contains(vec2(r.x, r.y)) && screen.contains(vec2(r.right(), r.bottom())),
                    "{p:?} {r:?}"
                );
                assert!(!r.overlaps(&stage), "{p:?} {r:?}");
                assert!(buttons[..i].iter().all(|other| !other.overlaps(&r)));
            }
        }
    }

    #[test]
    fn direct_palette_changes_only_one_local_school_appearance() {
        let mut display = Display::default();
        let mut world = World::new();
        let id = world.join("Rin", School::MistFan).unwrap();
        let original = world.view(id).heroes.remove(0);
        for selectable in Wardrobe::ALL {
            display.set_style(School::MistFan, selectable);
            assert_eq!(display.style(School::MistFan), selectable);
            assert_eq!(display.style(School::JadeBlade), Wardrobe::Equipped);
            assert_eq!(display.style(School::StoneStaff), Wardrobe::Equipped);
        }
        let live = world.view(id).heroes.remove(0);
        assert_eq!(
            (live.gear, live.hp, live.qi),
            (Gear::Traveler, original.hp, original.qi)
        );
    }
}
