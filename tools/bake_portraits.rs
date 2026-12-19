//! Development only. To regenerate the bundled school headshots, copy this
//! file into examples/bake_portraits.rs in a staging checkout, create a
//! portraits directory, and run:
//! cargo run --release --locked --example bake_portraits -- portraits
//! Inspect all three PNGs before copying them into assets/. No change to
//! Cargo.toml, the server, or the desktop entry point is required.
//!
//! Uses the native courier, poses and studio shader. All character source
//! licenses follow tools/courier.md. The camera is fixed; tiny differences
//! in GPU sampling, shader versions and frame timing can change the pixels.
#![allow(dead_code)]
#[path = "../src/bin/art/mod.rs"]
mod art;
#[path = "../src/bin/visibility/mod.rs"]
mod visibility;
use art::humans::{Kind, Pose, Roster};
use lantern_vale::world::{Point, School};
use macroquad::prelude::*;

// Shared art's detached stage helpers are never called in this isolated bake.
fn label(p: Vec2, label: &str, color: Color) {
    draw_text(label, p.x, p.y, 14., color);
}
fn low_scene_size(_: u32, _: u32) -> Option<(u32, u32)> {
    None
}

// A weapon can pass through a corner of the tight crop without touching
// the bust. Keep the connected figure, not detached specks from the pose.
fn retain_bust(image: &mut Image) {
    let w = image.width as usize;
    let h = image.height as usize;
    let mut seen = vec![false; w * h];
    let mut largest = Vec::new();
    for seed in 0..seen.len() {
        if seen[seed] || image.bytes[4 * seed + 3] == 0 {
            continue;
        }
        let mut component = vec![seed];
        seen[seed] = true;
        let mut i = 0;
        while i < component.len() {
            let p = component[i];
            for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                let x = (p % w) as isize + dx;
                let y = (p / w) as isize + dy;
                if x < 0 || y < 0 || x >= w as isize || y >= h as isize {
                    continue;
                }
                let at = x as usize + w * y as usize;
                if !seen[at] && image.bytes[4 * at + 3] != 0 {
                    seen[at] = true;
                    component.push(at);
                }
            }
            i += 1;
        }
        if component.len() > largest.len() {
            largest = component;
        }
    }
    seen.fill(false);
    for p in largest {
        seen[p] = true;
    }
    for (keep, pixel) in seen.into_iter().zip(image.bytes.chunks_exact_mut(4)) {
        if !keep {
            pixel.fill(0);
        }
    }
}

fn conf() -> Conf {
    Conf {
        window_title: "School portraits".into(),
        window_width: 768,
        window_height: 768,
        high_dpi: false,
        window_resizable: false,
        sample_count: 1,
        ..Default::default()
    }
}
#[macroquad::main(conf)]
async fn main() {
    let directory = std::env::args().nth(1).expect("Output directory");
    std::fs::create_dir_all(&directory).expect("create portrait output");
    prevent_quit();
    let p = vec3(480., 0., 745.);
    let light = art::lighting::Lighting::new(&[], false).unwrap();
    let mut crew = Roster::load(false);
    for (label, school, yaw, height, zoom) in [
        ("jade", School::JadeBlade, 0.20f32, 37.48, 0.362),
        ("mist", School::MistFan, -0.31, 37.55, 0.428),
        ("stone", School::StoneStaff, 0.13, 37.74, 0.423),
    ] {
        let cam = Camera3D {
            position: p + vec3(0., 37.26, 35.),
            target: p + vec3(0., height, 0.),
            up: Vec3::Y,
            fovy: zoom,
            ..Default::default()
        };
        for f in 0..2 {
            clear_background(Color::from_rgba(2, 3, 1, 255));
            set_camera(&cam);
            light.studio_scene(cam.position, false);
            let pose = Pose {
                at: Point::new(p.x, p.z),
                facing: Point::new(yaw.sin(), yaw.cos()),
                scale: 1.,
                action_subtick: 0.,
                locomotion: None,
                effect: None,
                phase: 0.62 - get_time() as f32,
            };
            crew.draw(Kind::Wayfarer(school, 0), pose);
            gl_use_default_material();
            set_default_camera();
            if f == 1 {
                let im = get_screen_data();
                assert_eq!((im.width, im.height), (768, 768));
                let mut framed = Image::gen_image_color(192, 192, Color::new(0., 0., 0., 0.));
                // The color-keyed background is removed before the 4x linear resolve.
                for y in 0..192 {
                    for x in 0..192 {
                        let mut col = Vec3::ZERO;
                        let mut n = 0.;
                        for j in 0..4 {
                            for i in 0..4 {
                                let c = im.get_pixel(x * 4 + i, y * 4 + j);
                                let slot = (((y * 4 + j) * 768 + x * 4 + i) * 4) as usize;
                                if im.bytes[slot..slot + 3] == [2, 3, 1] {
                                    continue;
                                }
                                col += vec3(c.r * c.r, c.g * c.g, c.b * c.b);
                                n += 1.;
                            }
                        }
                        if n > 0. {
                            col /= n;
                            framed.set_pixel(
                                x,
                                y,
                                Color::new(col.x.sqrt(), col.y.sqrt(), col.z.sqrt(), n / 16.),
                            );
                        }
                    }
                }
                retain_bust(&mut framed);
                framed.export_png(&format!("{directory}/{label}-portrait.png"));
            }
            next_frame().await;
        }
    }
}
