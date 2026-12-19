//! Isolated, no-save inspector using the exact same live mesh, rig, face
//! atlas, materials and wardrobe geometry as the playable characters.
use crate::{art, ui};
use art::humans::{Kind, Pose, Roster};
use lantern_vale::world::{Point, School, World};
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub struct Studio {
    pub school: School,
    pub low: bool,
    pub full_length: bool,
    pub yaw: f32,
}

fn lens(reveal: f32, aspect: f32) -> (f32, f32, f32) {
    // The face stays close enough to read, but the longer lens and the
    // actual backward dolly do not magnify the nose like a wide-angle crop.
    let reveal = reveal.clamp(0., 1.);
    let radius = 48. + 80. * reveal;
    let vertical_fov = (18.7 + 8.3 * reveal) * std::f32::consts::PI / 180.;
    let narrow = (0.76 / aspect.max(0.33)).clamp(1., 1.82);
    (radius * narrow, vertical_fov, 37.35 - 17.15 * reveal)
}

fn backdrop() {
    let (w, h) = (screen_width(), screen_height());
    // Analytic radial cyclorama, no rendered reference photo or viewport
    // overlay on the model. Vertices carry the gradient; one batch.
    let mut vertices = vec![Vertex {
        position: vec3(w * 0.51, h * 0.43, 0.),
        uv: Vec2::ZERO,
        color: [47, 52, 54, 255],
        normal: Vec4::ZERO,
    }];
    let mut indices = Vec::new();
    let sides = 32;
    for (ring, rad, tint) in [
        (0, 0.27, [41, 46, 47, 255]),
        (1, 0.61, [21, 26, 29, 255]),
        (2, 1.28, [9, 13, 16, 255]),
    ] {
        for k in 0..sides {
            let a = k as f32 * std::f32::consts::TAU / sides as f32;
            vertices.push(Vertex {
                position: vec3(w * (0.51 + rad * a.cos()), h * (0.43 + rad * a.sin()), 0.),
                uv: Vec2::ZERO,
                color: tint,
                normal: Vec4::ZERO,
            });
            let k = k as u16;
            let first = 1 + ring * sides as u16;
            let next = first + (k + 1) % sides as u16;
            if ring == 0 {
                indices.extend([0, first + k, next]);
            } else {
                let a = first + k - sides as u16;
                let b = next - sides as u16;
                indices.extend([a, first + k, next, a, next, b]);
            }
        }
    }
    draw_mesh(&Mesh {
        vertices,
        indices,
        texture: None,
    });
}

pub async fn run(spec: Studio, capture: Option<&str>) {
    // A single visible avatar keeps the dense facial LOD on both lighting modes.
    let mut avatars = Roster::load(false);
    let light = art::lighting::Lighting::configured(&[], spec.low, false);
    let mut school = spec.school;
    let mut reveal = if spec.full_length { 1. } else { 0. };
    let mut aim_reveal = reveal;
    let yaw_default = spec
        .yaw
        .clamp(-std::f32::consts::TAU, std::f32::consts::TAU);
    let mut yaw = yaw_default;
    let mut pitch = 0.052_f32;
    let mut cursor: Vec2 = mouse_position().into();
    let mut display = ui::Display::load();
    let hero = |s| {
        let mut world = World::new();
        let id = world.join("Wanderer", s).unwrap();
        world
            .view(id)
            .heroes
            .into_iter()
            .find(|h| h.id == id)
            .unwrap()
    };
    let mut h = hero(school);
    let mut frames = 0;
    loop {
        if is_quit_requested() || is_key_pressed(KeyCode::Escape) {
            break;
        }
        let dt = get_frame_time().clamp(0., 0.1);
        for (key, s) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
            .into_iter()
            .zip(School::ALL)
        {
            if is_key_pressed(key) && school != s {
                school = s;
                h = hero(school);
            }
        }
        if is_key_pressed(KeyCode::Home) {
            yaw = yaw_default;
            pitch = 0.052;
            aim_reveal = if spec.full_length { 1. } else { 0. };
        }
        if is_key_pressed(KeyCode::Tab) {
            aim_reveal = if aim_reveal < 0.5 { 1. } else { 0. };
        }
        aim_reveal = (aim_reveal - mouse_wheel().1 * 0.12).clamp(0., 1.);
        yaw += (f32::from(u8::from(is_key_down(KeyCode::Right)))
            - f32::from(u8::from(is_key_down(KeyCode::Left))))
            * dt
            * 1.8;
        let next: Vec2 = mouse_position().into();
        if is_mouse_button_down(MouseButton::Right) {
            let drag = (next - cursor).clamp(vec2(-85., -85.), vec2(85., 85.));
            yaw -= drag.x * 0.009;
            pitch = (pitch + drag.y * 0.006).clamp(-0.12, 0.42);
        }
        cursor = next;
        reveal += (aim_reveal - reveal) * (1. - (-11.5 * dt).exp());
        let aspect = screen_width() / screen_height().max(1.);
        let (radius, fovy, height) = lens(reveal, aspect);
        let target = vec3(0., height, 0.);
        let direction = vec3(
            yaw.sin() * pitch.cos(),
            pitch.sin(),
            yaw.cos() * pitch.cos(),
        );
        let camera = Camera3D {
            position: target + direction * radius,
            target,
            up: Vec3::Y,
            fovy,
            aspect: Some(aspect),
            z_near: 1.,
            z_far: 450.,
            ..Default::default()
        };
        set_default_camera();
        clear_background(Color::from_rgba(9, 13, 16, 255));
        backdrop();
        set_camera(&camera);
        if let Some(l) = &light {
            l.studio_scene(camera.position, spec.low);
        }
        avatars.draw_person(
            display.style(school).appearance(h.gear),
            false,
            false,
            Kind::Wayfarer(school, 0),
            Pose {
                at: Point::new(0., 0.),
                facing: Point::new(0., 1.),
                scale: 1.,
                phase: 0.,
                action_subtick: 0.,
                locomotion: None,
                effect: None,
            },
        );
        gl_use_default_material();
        set_default_camera();
        match ui::portrait_panel(&h, aim_reveal < 0.48, display.style(school)) {
            ui::PortraitAction::None => {}
            ui::PortraitAction::Face => aim_reveal = 0.,
            ui::PortraitAction::Outfit => aim_reveal = 1.,
            ui::PortraitAction::Style(style) => display.set_style(school, style),
            ui::PortraitAction::Close => break,
        }
        let note = "1 Warrior   2 Archer   3 Magic    ·    Home Reset view";
        let size = (screen_height() * 0.024).clamp(12., 17.);
        let m = measure_text(note, None, size as u16, 1.);
        draw_text(
            note,
            ((screen_width() - m.width) * 0.5).max(5.),
            if screen_height() < 850. { 57. } else { 37. },
            size,
            Color::from_rgba(182, 188, 181, 255),
        );
        frames += 1;
        if frames == 14
            && let Some(path) = capture
        {
            let mut shot = get_screen_data();
            for pixel in shot.bytes.chunks_exact_mut(4) {
                pixel[3] = 255;
            }
            shot.export_png(path);
            break;
        }
        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn studio_dolly_preserves_face_and_outfit_clearance_at_narrow_sizes() {
        let face = lens(0., 16. / 9.);
        let outfit = lens(1., 16. / 9.);
        assert!(face.0 >= 45. && face.1 < 30_f32.to_radians());
        assert!(outfit.0 * outfit.1.tan() > 58.);
        assert!(face.2 > 35. && outfit.2 < 22.);
        assert!(lens(0., 0.55).0 > face.0);
    }
}
