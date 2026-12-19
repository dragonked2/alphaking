//! The busts are tiny transparent crops of the same three native courier
//! models as the scene. Decode only the current school, once per process.
//! A circular mesh clips the shoulders; resizing only moves its vertices.
use super::*;

const SIDES: usize = 64;
const SEAL_RED: Color = Color::new(0.21, 0.091, 0.068, 1.);

fn school_color(school: School) -> Color {
    match school {
        School::JadeBlade => Color::new(0.25, 0.48, 0.42, 1.),
        School::MistFan => Color::new(0.34, 0.43, 0.57, 1.),
        School::StoneStaff => Color::new(0.55, 0.34, 0.18, 1.),
    }
}

fn art(school: School) -> &'static [u8] {
    match school {
        School::JadeBlade => include_bytes!("../../../../assets/jade-portrait.png"),
        School::MistFan => include_bytes!("../../../../assets/mist-portrait.png"),
        School::StoneStaff => include_bytes!("../../../../assets/stone-portrait.png"),
    }
}

fn mesh(school: School) -> Mesh {
    let mut indices = Vec::with_capacity(SIDES * 3);
    let mut vertices = Vec::with_capacity(SIDES + 1);
    vertices.push(Vertex::new(0., 0., 0., 0.5, 0.5, WHITE));
    for i in 0..SIDES {
        indices.extend([0, (i + 1) as u16, ((i + 1) % SIDES + 1) as u16]);
        let a = std::f32::consts::TAU * i as f32 / SIDES as f32;
        vertices.push(Vertex::new(
            0.,
            0.,
            0.,
            0.5 + a.cos() * 0.5,
            0.5 + a.sin() * 0.5,
            WHITE,
        ));
    }
    let texture = Texture2D::from_file_with_format(art(school), Some(ImageFormat::Png));
    texture.set_filter(FilterMode::Linear);
    Mesh {
        vertices,
        indices,
        texture: Some(texture),
    }
}

thread_local! {
    static PATINAS: RefCell<[Option<Mesh>;3]> = const {RefCell::new([None,None,None])};
    static PORTRAITS: RefCell<[Option<Mesh>;3]> = const {RefCell::new([None,None,None])};
}

pub(in crate::ui) fn release() {
    PORTRAITS.with(|cache| *cache.borrow_mut() = [None, None, None]);
}

fn disk(u: Layout, center: Vec2, radius: f32, school: School) {
    let index = match school {
        School::JadeBlade => 0,
        School::MistFan => 1,
        School::StoneStaff => 2,
    };
    let dye = school_color(school);
    // An oxidised metal edge and a soft, off-centre field replace the
    // saturated nested circles. The lighting in the bust still comes
    // from the model rather than a screen-space tint.
    polygon(u, center, SIDES as u8, radius + 3., 0., INK);
    polygon(
        u,
        center,
        SIDES as u8,
        radius + 1.85,
        0.,
        Color::new(0.56, 0.47, 0.35, 1.),
    );
    PATINAS.with(|cache| {
        let mut cache = cache.borrow_mut();
        let field = cache[index].get_or_insert_with(|| {
            let mut vertices = Vec::with_capacity(SIDES + 1);
            let mut indices = Vec::with_capacity(SIDES * 3);
            let base = blend(dye, INK, 0.70);
            let hot = blend(dye, SOFT, 0.24);
            vertices.push(Vertex::new(0., 0., 0., 0.37, 0.36, blend(base, hot, 0.51)));
            for i in 0..SIDES {
                let theta = i as f32 * std::f32::consts::TAU / SIDES as f32;
                let n = vec2(theta.cos(), theta.sin());
                let sheen = ((-n.x * 0.29 - n.y * 0.62).max(0.)).powi(2);
                vertices.push(Vertex::new(
                    0.,
                    0.,
                    0.,
                    0.5 + n.x * 0.5,
                    0.5 + n.y * 0.5,
                    blend(base, hot, sheen * 0.51),
                ));
                indices.extend([0, (i + 1) as u16, ((i + 1) % SIDES + 1) as u16]);
            }
            Mesh {
                vertices,
                indices,
                texture: None,
            }
        });
        for v in &mut field.vertices {
            v.position = ((center + (v.uv - Vec2::splat(0.5)) * 2. * radius) * u.k).extend(0.);
        }
        draw_mesh(field);
    });
    PORTRAITS.with(|cache| {
        let mut meshes = cache.borrow_mut();
        let disk = meshes[index].get_or_insert_with(|| mesh(school));
        for v in &mut disk.vertices {
            let pos = (center + (v.uv - Vec2::splat(0.5)) * 2. * radius) * u.k;
            v.position = pos.extend(0.);
        }
        draw_mesh(disk);
    });
}

/// The class entrance uses the same native-model bust as the character HUD.
pub(in crate::ui) fn class_seal(u: Layout, c: Vec2, radius: f32, school: School) {
    disk(u, c, radius, school);
}

pub(in crate::ui) fn xp(h: &Hero) -> f32 {
    h.xp_needed()
        .filter(|&n| n > 0)
        .map_or(1., |need| (h.xp as f32 / need as f32).min(1.))
}

/// A single shared bust and level plate for the corner HUD and the fitting
/// room. The plate grows leftwards, not into the health readout, so a
/// three-digit level still fits in the compact layout.
pub(in crate::ui) fn badge(u: Layout, c: Vec2, radius: f32, h: &Hero) {
    disk(u, c, radius, h.school);
    let capped = h.xp_needed().is_none();
    let tint = if capped { GUARDING } else { SILK };
    ring(u, c, radius + 1.5, xp(h), tint);
    let compact = radius < 25.;
    let size = if compact { 11.5 } else { 13.5 };
    let level = h.level.to_string();
    let half_w = (u.text_w(&level, size) * 0.5 + 4.).max(9.);
    let half_h = if compact { 8. } else { 9.5 };
    let at = c + vec2(radius + 4. - half_w, radius * 0.80);
    for (edge, colour) in [
        (2., INK),
        (1., tint),
        (0., if capped { INK_LIGHT } else { SEAL_RED }),
    ] {
        let (w, b) = (half_w + edge, half_h + edge);
        u.fill(
            Rect::new(at.x - w + 3., at.y - b, 2. * w - 6., 2. * b),
            colour,
        );
        for side in [-1., 1.] {
            let corner = at + vec2(side * (w - 3.), 0.);
            draw_triangle(
                (corner + vec2(0., b)) * u.k,
                (corner + vec2(0., -b)) * u.k,
                (at + vec2(side * w, 0.)) * u.k,
                colour,
            );
        }
    }
    centered(
        u,
        &level,
        at.x,
        at.y + size * 0.34,
        size,
        if capped { tint } else { IVORY },
    );
}

fn portrait(g: HudLayout, h: &Hero, interactive: bool) -> (bool, bool) {
    let u = g.u;
    let r = g.player;
    let radius = if g.compact { 21. } else { 29.5 };
    let c = vec2(r.x + radius + 4., r.y + 31.);
    badge(u, c, radius, h);
    let mouse: Vec2 = mouse_position().into();
    let near = mouse.distance(c * u.k) <= radius * u.k;
    (
        near,
        near && interactive && is_mouse_button_pressed(MouseButton::Left),
    )
}

fn rail(u: Layout, x: f32, y: f32, width: f32, amount: f32, tint: Color) {
    u.fill(
        Rect::new(x - 1., y - 4.5, width + 2., 9.),
        Color::new(0.022, 0.031, 0.036, 1.),
    );
    u.fill(
        Rect::new(x, y - 3.5, width, 7.),
        Color::new(0.22, 0.225, 0.20, 1.),
    );
    let fill = width * amount.clamp(0., 1.);
    if fill > 0. {
        u.fill(Rect::new(x, y - 3.5, fill, 7.), blend(tint, INK, 0.36));
        u.fill(Rect::new(x, y - 3., fill, 4.5), tint);
        rule(u, x, y - 2.5, fill, blend(tint, IVORY, 0.48));
        if fill >= 3. {
            u.line(
                vec2(x + fill - 2., y - 3.),
                vec2(x + fill - 2., y + 2.),
                1.,
                blend(tint, IVORY, 0.52),
            );
        }
    }
    for i in 1..4 {
        let dx = x + width * i as f32 / 4.;
        u.line(vec2(dx, y + 1.), vec2(dx, y + 3.), 1., opacity(INK, 0.6));
    }
}

pub(super) fn vitals(g: HudLayout, h: &Hero, interactive: bool) -> bool {
    let u = g.u;
    let r = g.player;
    let x = r.x + if g.compact { 57. } else { 77. };
    let detail = r.right() - x;
    let (hovering, clicked) = portrait(g, h, interactive);
    let title = if g.compact { 16. } else { 19. };
    let sub = if g.compact { 11. } else { 12. };
    let power = if g.compact {
        format!("PWR {}", h.power_rating())
    } else {
        format!("Power {}", h.power_rating())
    };
    let power_x = r.right() - u.text_w(&power, sub);
    let name_w = (power_x - x - 6.).max(1.);
    if title_width(u, &h.name, title) <= name_w {
        u.serif(&h.name, x, r.y + 15., title, IVORY);
    } else {
        u.typefit(&h.name, x, r.y + 15., name_w, 14., IVORY);
    }
    u.text(&power, power_x, r.y + 15., sub, GUARDING);
    if hovering {
        let text = match h.xp_needed() {
            Some(need) => format!("Lv {}  ·  {} / {need} XP", h.level, h.xp),
            None => format!("Lv {}  ·  Maximum", h.level),
        };
        u.typefit(&text, x, r.y + 30., detail, sub, SILK);
    } else {
        let pct = match h.xp_needed() {
            Some(_) => format!("{}% XP", (xp(h) * 100.).floor() as u32),
            None => "MAX".into(),
        };
        let right = r.right() - u.text_w(&pct, sub);
        u.typefit(h.school.name(), x, r.y + 30., right - x - 4., sub, SILK);
        u.text(
            &pct,
            right,
            r.y + 30.,
            sub,
            if h.xp_needed().is_some() {
                SOFT
            } else {
                GUARDING
            },
        );
    }
    let text = if g.compact { 10.5 } else { 11.2 };
    // Reserve digits against *full* health to keep both resource rails
    // steady during damage and after four-digit health upgrades.
    let reserved = format!("{0}/{0} HP", h.max_hp);
    let rail_w = detail - u.text_w(&reserved, text).max(u.text_w("100 Qi", text)) - 8.;
    for (y, amount, value, tint) in [
        (
            r.y + 42.,
            h.hp as f32 / h.max_hp.max(1) as f32,
            format!("{}/{} HP", h.hp, h.max_hp),
            LIFE,
        ),
        (r.y + 57., h.qi as f32 / 100., format!("{} Qi", h.qi), FOCUS),
    ] {
        rail(u, x, y, rail_w, amount, tint);
        u.text(&value, x + rail_w + 7., y + text * 0.35, text, IVORY);
    }
    if hovering && interactive {
        let hint = "Inspect character  [C]";
        let w = u.text_w(hint, 12.) + 18.;
        let rect = Rect::new(r.x + 2., r.y + 64., w, 22.);
        u.fill(rect, INK);
        u.text(hint, rect.x + 9., rect.y + 15., 12., SILK);
    }
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_school_has_its_own_small_transparent_native_portrait() {
        for (index, school) in School::ALL.into_iter().enumerate() {
            let bytes = art(school);
            let portrait = Image::from_file_with_format(bytes, Some(ImageFormat::Png)).unwrap();
            assert_eq!(portrait.width, portrait.height);
            assert!((96..=384).contains(&portrait.width));
            let pixels = portrait.bytes.chunks_exact(4);
            assert!(pixels.clone().any(|px| px[3] == 0));
            assert!(pixels.clone().any(|px| px[3] == 255));
            for earlier in &School::ALL[..index] {
                assert_ne!(art(*earlier), bytes);
            }
        }
    }

    #[test]
    fn experience_rim_follows_current_level_not_total_xp() {
        let mut w = world::World::new();
        let id = w.join("Mu", School::StoneStaff).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        h.level = 4;
        h.xp = h.xp_needed().unwrap() / 4;
        assert!((xp(&h) - 0.25).abs() < 0.01);
        for level in [10, lantern_vale::progression::MAX_LEVEL - 1] {
            h.level = level;
            h.xp = h.xp_needed().unwrap() - 1;
            assert!((0.95..1.).contains(&xp(&h)));
        }
        h.level = lantern_vale::progression::MAX_LEVEL;
        h.xp = 0;
        assert_eq!(xp(&h), 1.);
    }
}
