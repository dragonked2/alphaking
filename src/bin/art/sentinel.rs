//! Windglass: a carved gate oracle with bronze weather vanes. The balanced
//! shoulders, astronomical dial and limestone mask belong to the Observatory.
//! No raider geometry, imported motion clips or server-side state here.
use super::Pose;
use lantern_vale::world::{AttackKind, Effect, Telegraph};
use macroquad::prelude::*;
use std::f32::consts::TAU;

const HIP: usize = 0;
const BODY: usize = 1;
const FACE: usize = 2;
const DIAL: usize = 3;
const SIDE: usize = 4;
const PER_SIDE: usize = 8;
const JOINTS: usize = SIDE + 2 * PER_SIDE;
const SPAN: f32 = 8.;
const STONE: u32 = 0xc9c4b4;
const LIGHT: u32 = 0xe2ddc8;
const SHALE: u32 = 0x5b6463;
const RECESS: u32 = 0x242928;
const VERDIGRIS: u32 = 0x54847d;
const BRONZE: u32 = 0xb18c59;
const OLD: u32 = 0x745c45;
const GILT: u32 = 0xd0af7d;
const GLASS: u32 = 0x77b6bb;

fn smooth(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn material(id: u32) -> (usize, f32) {
    match id {
        STONE | LIGHT => (0, -29.),
        RECESS | SHALE => (1, -29.),
        VERDIGRIS | OLD | BRONZE | GILT => (2, -27.),
        GLASS => (3, -6.),
        _ => unreachable!(),
    }
}

// Four faced swatches. Worn bronze retains cool oxidation in the recesses;
// warm flecks remain on the exposed edges. Equal gutters on both tiers.
fn surface() -> Image {
    let mut out = Image::gen_image_color(512, 128, WHITE);
    let mut seed = 7123u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 16) as f32 / 65535.
    };
    for y in 0..128 {
        for x in 0..128 {
            let u = (x as f32 - 4.) / 120.;
            let v = (y as f32 - 4.) / 120.;
            let d = (0.5 - (u - 0.5).abs().max((v - 0.5).abs())).max(0.);
            let edge = 1. - smooth(d * 22.);
            let band = 1. - smooth((d - 0.075).abs() * 55.);
            let grain = rand() - 0.5;
            let pitting = if rand() < 0.065 { 0.22 * rand() } else { 0. };
            let wave = (u * 14. + (v * 5.).sin() * 2.5).sin() * (v * 9. + u * 6.).cos();
            let hammer = (u * 48. + (v * 17.).sin() * 5.).sin() * (v * 61.).cos();
            let veins = (u * 7. + v * 8. + (u * 35. + v * 18.).sin() * 0.3)
                .sin()
                .abs();
            let dust = 0.094 * wave + 0.16 * grain - pitting;
            let limestone = 0.84 + dust + 0.08 * edge - 0.16 * (1. - smooth(veins * 11.));
            let metal = 0.84 + 0.10 * hammer + 0.16 * edge - 0.14 * band + dust * 0.65;
            let corrosion = smooth((wave * 0.63 + 0.45 * grain) * 2.) * (1. - edge);
            let values = [
                vec3(limestone, limestone, limestone * 0.975),
                Vec3::splat(0.72 + dust + 0.174 * edge - 0.06 * band),
                vec3(
                    metal * (1. - 0.56 * corrosion),
                    metal * (1. + 0.07 * corrosion),
                    metal * (1. + 0.42 * corrosion),
                ),
                Vec3::splat(0.83 + 0.14 * veins + 0.074 * grain),
            ];
            for (cell, c) in values.iter().enumerate() {
                let at = 4 * (y * 512 + x + cell * 128);
                out.bytes[at..at + 3].copy_from_slice(&c.to_array().map(|q| (q * 255.) as u8));
            }
        }
    }
    out
}

struct Bind {
    at: Vec3,
    n: Vec3,
    joint: usize,
}
struct Section {
    mesh: Mesh,
    bind: Vec<Bind>,
}
struct Mason {
    parts: Vec<Section>,
    joint: usize,
    low: bool,
}
impl Mason {
    fn panel(&mut self, q: [Vec3; 4], toward: Vec3, colour: u32) {
        if self
            .parts
            .last()
            .is_none_or(|p| p.mesh.indices.len() >= 3570)
        {
            self.parts.push(Section {
                mesh: Mesh {
                    vertices: vec![],
                    indices: vec![],
                    texture: None,
                },
                bind: vec![],
            });
        }
        let p = self.parts.last_mut().unwrap();
        let first = p.bind.len() as u16;
        let mut n = (q[2] - q[0])
            .cross(q[3] - q[1])
            .normalize_or(toward.normalize_or(Vec3::Z));
        if n.dot(toward) < 0. {
            n = -n;
        }
        let (tile, tag) = material(colour);
        let tint = [(colour >> 16) as u8, (colour >> 8) as u8, colour as u8, 255];
        for (at, (u, v)) in q.into_iter().zip([(0., 1.), (1., 1.), (1., 0.), (0., 0.)]) {
            let uv = vec2(
                (tile as f32 + 0.03125 + u * 0.9375) * 0.25,
                0.03125 + v * 0.9375,
            );
            p.mesh.vertices.push(Vertex {
                position: at,
                normal: n.extend(tag),
                uv,
                color: tint,
            });
            p.bind.push(Bind {
                at,
                n,
                joint: self.joint,
            });
        }
        p.mesh
            .indices
            .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
    }
    fn sheet(&mut self, q: [Vec3; 4], colour: u32) {
        self.panel(q, Vec3::Z, colour);
    }
    fn mirrored(&mut self, q: [Vec3; 4], colour: u32) {
        self.sheet(q, colour);
        self.sheet(q.map(|v| vec3(-v.x, v.y, v.z)), colour);
    }
    fn cut(&mut self, center: Vec3, w: f32, h: f32, depth: f32, dye: u32) {
        let mut a = Vec3::X * w;
        for b in [Vec3::Y * h, Vec3::NEG_X * w, Vec3::NEG_Y * h, Vec3::X * w] {
            self.sheet(
                [
                    center + a,
                    center + (a + b) * 0.61,
                    center + b,
                    center + Vec3::Z * depth,
                ],
                dye,
            );
            a = b;
        }
    }
    fn band(&mut self, a: Vec3, b: Vec3, w: f32, colour: u32) {
        let cross = Vec3::Z.cross(b - a).normalize_or(Vec3::X) * w;
        self.sheet([a - cross, b - cross, b + cross, a + cross], colour);
    }
    // Sweep an elliptic profile through the consecutive masonry courses.
    // Each row stores height, half extents and material of its upper face.
    fn courses(&mut self, c: Vec3, rows: &[(f32, f32, f32, u32)], fine: bool) {
        let count = match (self.low, fine) {
            (true, false) => 6,
            (true, true) => 8,
            (false, false) => 9,
            (false, true) => 14,
        };
        let unit = |j: usize| {
            let a = (j as f32 + 0.5) * TAU / count as f32;
            vec3(a.sin(), 0., a.cos())
        };
        for entry in rows.windows(2) {
            let at = |j: usize, k: usize| {
                let (y, w, d, _) = entry[k];
                c + Vec3::Y * y + unit(j) * vec3(w, 0., d)
            };
            for j in 0..count {
                let up = if entry[0].0 <= entry[1].0 { 1. } else { -1. };
                let out =
                    unit(j) * 0.5 + unit(j + 1) * 0.5 + Vec3::Y * (entry[0].1 - entry[1].1) * up;
                self.panel(
                    [at(j, 0), at(j + 1, 0), at(j + 1, 1), at(j, 1)],
                    out,
                    entry[0].3,
                );
            }
        }
    }
    fn waist(&mut self) {
        self.joint = HIP;
        self.courses(
            Vec3::ZERO,
            &[
                (-3.6, 4.6, 3.6, SHALE),
                (-1.5, 6.1, 4.6, VERDIGRIS),
                (-1., 6.2, 4.7, OLD),
                (0.16, 6.1, 4.7, BRONZE),
                (0.54, 5.94, 4.6, SHALE),
                (2.3, 5.2, 4.3, RECESS),
            ],
            true,
        );
        for j in -2..=2 {
            let k = j as f32;
            let q = |u: f32, t: f32| {
                vec3(
                    (k * 2.21 + u) * (1. + 0.27 * t),
                    -1. - t * (10.7 - 1.52 * k.abs()) + u.abs() * 0.31,
                    4.8 - 0.39 * k * k + t * 1.87,
                )
            };
            for (a, b, dye) in [
                (0., 0.09, OLD),
                (0.09, 0.78, if j == 0 { VERDIGRIS } else { SHALE }),
                (0.78, 0.85, BRONZE),
                (0.85, 1., OLD),
            ] {
                self.sheet([q(-1., a), q(1., a), q(1., b), q(-1., b)], dye);
            }
            self.cut(
                q(0., 0.52) + Vec3::Z * 0.17,
                0.65,
                1.97,
                0.28,
                if j == 0 { GLASS } else { GILT },
            );
        }
        self.cut(vec3(0., -0.46, 5.14), 1.97, 1.67, 0.52, BRONZE);
        self.cut(vec3(0., -0.46, 5.68), 0.88, 0.8, 0.31, VERDIGRIS);
    }
    fn breast(&mut self) {
        self.joint = BODY;
        self.courses(
            Vec3::ZERO,
            &[
                (-0.8, 4.7, 3.2, SHALE),
                (0.26, 5.3, 4.32, OLD),
                (1.33, 5.92, 4.58, VERDIGRIS),
                (1.65, 5.91, 4.64, SHALE),
                (3.4, 6.1, 4.61, BRONZE),
                (3.94, 6.21, 4.72, RECESS),
                (5.66, 6.55, 4.98, STONE),
                (11., 8.17, 4.86, STONE),
                (13.67, 7.93, 4.11, LIGHT),
                (15.12, 5.35, 3.43, OLD),
                (15.44, 4.16, 3.31, SHALE),
                (17.31, 2.81, 2.66, SHALE),
                (18.11, 2.95, 2.77, VERDIGRIS),
            ],
            true,
        );
        // Crossed shoulder scarves, five shallow ridges at the lower ribs.
        for j in 0..5 {
            let t = j as f32;
            let a = vec3(0., t * 1.09, 4.69 + t * 0.13);
            let b = vec3(5. + 0.31 * t, 1.21 + t * 1.41, 2.57);
            self.mirrored(
                [a, b, b + vec3(0.29, 1.35, -0.05), a + vec3(0., 1.46, 0.38)],
                if j % 2 == 0 { SHALE } else { VERDIGRIS },
            );
            self.mirrored(
                [a, b, b + Vec3::Y * 0.17, a + Vec3::Y * 0.17].map(|v| v + Vec3::Z * 0.11),
                BRONZE,
            );
        }
        self.mirrored(
            [
                vec3(0., 6., 5.66),
                vec3(7.8, 11.46, 2.55),
                vec3(7.57, 15.38, 1.89),
                vec3(0., 10.48, 5.68),
            ]
            .map(|v| v + Vec3::Z * (0.41 + 0.17 * v.x)),
            OLD,
        );
        self.mirrored(
            [
                vec3(0., 8.45, 5.98),
                vec3(7.52, 13.71, 2.36),
                vec3(6.97, 15.26, 2.49),
                vec3(0., 9.4, 6.14),
            ]
            .map(|v| v + Vec3::Z * (0.41 + 0.17 * v.x)),
            VERDIGRIS,
        );
        self.mirrored(
            [
                vec3(0., 10.23, 5.77),
                vec3(7.14, 15.12, 2.48),
                vec3(6.76, 15.43, 2.67),
                vec3(0., 10.79, 5.94),
            ]
            .map(|v| v + Vec3::Z * (0.41 + 0.17 * v.x)),
            GILT,
        );
        // A brass latitude circle and a separately moving azimuth pointer.
        let center = vec3(0., 8.58, 6.24);
        let n = if self.low { 14 } else { 24 };
        let pt = |i: usize, r, z| {
            let a = i as f32 * TAU / n as f32;
            center + vec3(a.sin() * r, a.cos() * r, z)
        };
        for i in 0..n {
            for (a, b, z, col) in [
                (3.98, 3.62, -0.47, OLD),
                (3.62, 3.08, 0., BRONZE),
                (3.08, 0., -0.21, RECESS),
            ] {
                self.sheet(
                    [
                        pt(i, a, z),
                        pt(i + 1, a, z),
                        pt(i + 1, b, 0.11),
                        pt(i, b, 0.11),
                    ],
                    col,
                );
            }
            let r = if i % 4 == 0 { 1.96 } else { 2.62 };
            self.band(
                pt(i, r, 0.14),
                pt(i, 3.39, 0.19),
                0.095,
                if i % 4 == 0 { GLASS } else { GILT },
            );
        }
        // Paired, opposing arcs mark the solar return. They remain fixed
        // while the pointer turns with the active wind or pulse.
        for sign in [-1., 1.] {
            for i in 0..8 {
                let arc = |v: f32, thick: f32| {
                    let a = (v * 0.125 - 0.5) * 2.88;
                    center
                        + vec3(
                            sign * (a.cos() * (1.57 + thick) + 0.41),
                            a.sin() * 1.69,
                            0.23,
                        )
                };
                let i = i as f32;
                self.sheet(
                    [arc(i, 0.), arc(i + 1., 0.), arc(i + 1., 0.28), arc(i, 0.28)],
                    VERDIGRIS,
                );
            }
            self.cut(center + vec3(1.37 * sign, 0., 0.35), 0.46, 0.58, 0.11, GILT);
        }
        self.joint = DIAL;
        self.cut(Vec3::ZERO, 1.16, 3.14, 0.38, BRONZE);
        self.cut(Vec3::Z * 0.41, 0.58, 1.98, 0.17, GLASS);
        self.cut(Vec3::Z * 0.65, 0.46, 0.46, 0.22, GILT);
    }
    fn mask(&mut self) {
        self.joint = FACE;
        self.courses(
            Vec3::ZERO,
            &[
                (-3.56, 1.14, 1.18, STONE),
                (-2.28, 2.43, 2.49, STONE),
                (-0.58, 3.04, 2.95, SHALE),
                (0.14, 3.26, 2.98, STONE),
                (1.98, 3.17, 2.84, BRONZE),
                (2.26, 3.47, 3.21, VERDIGRIS),
                (3.29, 3.19, 2.96, GILT),
                (3.53, 3.15, 2.91, OLD),
                (4.09, 2.41, 2.14, VERDIGRIS),
                (4.57, 0.09, 0.08, OLD),
            ],
            true,
        );
        // Severe carved brow, stepped cheek planes and pointed chin.
        self.mirrored(
            [
                vec3(0., -0.87, 3.32),
                vec3(2.42, -0.27, 2.62),
                vec3(2.85, 0.81, 2.12),
                vec3(0., 0.84, 3.39),
            ],
            RECESS,
        );
        self.mirrored(
            [
                vec3(0.42, -0.44, 3.38),
                vec3(2.27, -0.07, 2.74),
                vec3(2.38, 0.27, 2.65),
                vec3(0.49, -0.03, 3.48),
            ],
            GLASS,
        );
        self.mirrored(
            [
                vec3(0., 0.03, 3.72),
                vec3(2.59, 0.4, 2.78),
                vec3(2.93, 1.34, 1.98),
                vec3(0., 0.96, 3.48),
            ],
            LIGHT,
        );
        self.mirrored(
            [
                vec3(0., 0.93, 3.49),
                vec3(2.9, 1.31, 1.98),
                vec3(2.32, 1.98, 2.11),
                vec3(0., 1.91, 3.27),
            ],
            STONE,
        );
        self.mirrored(
            [
                vec3(0.51, -1.12, 3.13),
                vec3(2.19, -1.43, 2.51),
                vec3(2.86, 0.08, 2.31),
                vec3(0.62, -0.58, 3.29),
            ],
            STONE,
        );
        self.mirrored(
            [
                vec3(0., -1.17, 4.08),
                vec3(0.68, -1.29, 3.34),
                vec3(0.44, 0.14, 3.48),
                vec3(0., 0.96, 3.72),
            ],
            LIGHT,
        );
        self.mirrored(
            [
                vec3(0., -1.39, 3.21),
                vec3(0.66, -1.36, 3.32),
                vec3(0.69, -1.22, 3.4),
                vec3(0., -1.13, 4.05),
            ],
            OLD,
        );
        self.mirrored(
            [
                vec3(0., -1.91, 3.11),
                vec3(1.72, -2., 2.15),
                vec3(2.3, -1.31, 2.41),
                vec3(0., -1.27, 3.27),
            ],
            STONE,
        );
        self.mirrored(
            [
                vec3(0., -4.28, 2.98),
                vec3(1.51, -3., 2.11),
                vec3(1.96, -1.93, 2.11),
                vec3(0., -1.85, 3.26),
            ],
            VERDIGRIS,
        );
        for s in [-1., 1.] {
            for j in 0..3 {
                let x = s * j as f32 * 0.51;
                self.band(
                    vec3(x, -2.04, 3.42 - x.abs() * 0.54),
                    vec3(x * 0.67, -4.21 + x.abs() * 0.71, 3.13 - x.abs() * 0.41),
                    0.091,
                    BRONZE,
                );
            }
            let p = |x: f32, y, z| vec3(s * x, y, z);
            self.sheet(
                [
                    p(2.07, -2.91, 1.67),
                    p(4.41, -3.84, -0.22),
                    p(3.59, 2.92, 0.39),
                    p(2.91, 0.97, 2.04),
                ],
                OLD,
            );
            self.sheet(
                [
                    p(2.43, -2.35, 1.71),
                    p(3.93, -3.22, 0.17),
                    p(3.51, 2.92, 0.69),
                    p(2.98, 0.87, 2.05),
                ],
                VERDIGRIS,
            );
            self.cut(p(3.27, 0.39, 1.52), 0.71, 1.23, 0.48, GILT);
            self.cut(p(3.24, 0.42, 2.03), 0.35, 0.74, 0.18, RECESS);
            // A stepped court headdress, not an animal horn silhouette.
            self.sheet(
                [
                    p(0., 2.37, 3.34),
                    p(3.56, 2.06, 1.54),
                    p(4.24, 5.88, -1.19),
                    p(0., 4.77, 2.31),
                ],
                VERDIGRIS,
            );
            for j in 1..=3 {
                let a = j as f32 * 0.96;
                self.band(
                    p(a, 2.47, 3.67 - 0.54 * a),
                    p(a * 1.34, 4.63 + 0.33 * a, 2.79 - 1.08 * a),
                    0.16,
                    BRONZE,
                );
            }
        }
        self.cut(vec3(0., 3.88, 3.04), 1.22, 3.31, 0.62, BRONZE);
        self.cut(vec3(0., 4.12, 3.69), 0.68, 2.19, 0.34, VERDIGRIS);
        self.cut(vec3(0., 4.07, 4.1), 0.33, 1.1, 0.17, GLASS);
    }
    fn leg(&mut self, i: usize, s: f32) {
        self.joint = i;
        self.courses(
            Vec3::ZERO,
            &[
                (-8.5, 2.49, 2.42, RECESS),
                (-6.8, 2.83, 2.6, BRONZE),
                (-6.3, 3.15, 2.79, SHALE),
                (-3.45, 3.16, 3.04, STONE),
                (-0.61, 3.61, 3.23, RECESS),
                (0.54, 2.44, 2.31, RECESS),
            ],
            false,
        );
        // Joint-bound side tassets, splayed beyond the central apron.
        for j in 0..3 {
            let k = j as f32;
            let p = |u: f32, t: f32| {
                let a = (u + k) * 0.72 + 0.15;
                let r = 3.18 + t * 1.86;
                vec3(s * r * a.sin(), -0.1 - t * (7.87 - 0.49 * k), r * a.cos())
            };
            for (a, b, dye) in [
                (0., 0.38, VERDIGRIS),
                (0.38, 0.42, BRONZE),
                (0.42, 0.86, SHALE),
                (0.86, 1., OLD),
            ] {
                self.sheet([p(0., a), p(0.97, a), p(0.97, b), p(0., b)], dye);
            }
        }
        self.joint = i + 1;
        self.courses(
            Vec3::ZERO,
            &[
                (-8.1, 1.99, 1.91, OLD),
                (-6.93, 2.04, 2.04, STONE),
                (-3.28, 2.73, 2.39, SHALE),
                (-2.85, 2.89, 2.5, BRONZE),
                (-1.93, 2.99, 2.59, VERDIGRIS),
                (-0.39, 3.01, 2.72, BRONZE),
                (0.11, 2.73, 2.6, STONE),
                (1.08, 1.64, 1.07, SHALE),
            ],
            false,
        );
        self.cut(vec3(0., -0.61, 2.64), 1.93, 2.16, 0.66, OLD);
        self.cut(vec3(0., -0.59, 3.31), 1.24, 1.38, 0.28, STONE);
        self.band(vec3(0., -6.87, 2.09), vec3(0., -1.55, 2.68), 0.21, BRONZE);
        self.joint = i + 2;
        self.courses(
            vec3(0., 0., 1.17),
            &[
                (0., 2.74, 4.11, RECESS),
                (0.61, 2.93, 4.32, OLD),
                (1.12, 2.78, 4.08, SHALE),
                (2.4, 2.43, 3.81, STONE),
                (3.06, 2.26, 2.69, BRONZE),
                (3.47, 1.48, 1.39, OLD),
            ],
            false,
        );
    }
    fn arm(&mut self, i: usize, side: f32) {
        self.joint = i;
        self.courses(
            Vec3::ZERO,
            &[
                (-8.5, 1.86, 1.86, OLD),
                (-6.4, 2.22, 2.13, STONE),
                (-3.22, 2.76, 2.84, RECESS),
                (-0.8, 2.88, 2.96, BRONZE),
                (0.84, 2.55, 2.73, SHALE),
            ],
            false,
        );
        // Cap stones with flared cornices.
        self.courses(
            vec3(side * 0.63, 0., 0.),
            &[
                (-3.46, 3.41, 3.71, BRONZE),
                (-3.09, 3.85, 3.88, OLD),
                (-2.38, 3.51, 3.52, VERDIGRIS),
                (-1.25, 3.96, 3.81, GILT),
                (-0.92, 4.11, 4.03, STONE),
                (0.56, 3.94, 3.89, STONE),
                (1.88, 3.06, 3.1, BRONZE),
                (2.54, 0.12, 0.13, OLD),
            ],
            false,
        );
        self.cut(vec3(side * 0.64, -0.57, 3.94), 1.49, 1.74, 0.46, OLD);
        self.cut(vec3(side * 0.64, -0.57, 4.41), 0.77, 1.01, 0.26, VERDIGRIS);
        self.joint = i + 1;
        self.courses(
            Vec3::ZERO,
            &[
                (-8.28, 1.77, 1.74, BRONZE),
                (-7.44, 2.17, 2.19, SHALE),
                (-6.85, 2.24, 2.24, VERDIGRIS),
                (-3.3, 2.76, 2.76, OLD),
                (-2.47, 2.82, 2.84, GILT),
                (-2.05, 2.66, 2.71, STONE),
                (0.45, 2.01, 2.06, RECESS),
                (1.09, 0.31, 0.33, RECESS),
            ],
            false,
        );
        for s in [-1., 1.] {
            self.band(
                vec3(s * 0.66, -7.02, 2.09),
                vec3(s * 1.02, -2.45, 2.65),
                0.16,
                BRONZE,
            );
        }
        self.cut(vec3(0., -4.8, 2.66), 0.61, 1.65, 0.3, GLASS);
        self.joint = i + 2;
        self.courses(
            Vec3::ZERO,
            &[
                (-0.87, 1.44, 1.33, RECESS),
                (0.02, 1.86, 1.52, OLD),
                (1.42, 2.26, 1.23, STONE),
                (2.76, 2.13, 1.05, STONE),
                (3.26, 1.4, 0.87, SHALE),
            ],
            false,
        );
        for j in 0..4 {
            let k = j as f32 - 1.5;
            let a = vec3(k * 0.96 * side, 2.58, 0.07);
            let b = vec3(k * 1.17 * side, 4.24 - 0.12 * k.abs(), -0.09);
            let c = vec3(k * 1.19 * side, 6.17 - 0.54 * k.abs(), 0.52);
            self.digit(a, b, c, 0.47);
        }
        self.digit(
            vec3(-side * 1.2, 0.94, 0.),
            vec3(-side * 2.58, 1.85, 0.5),
            vec3(-side * 3.01, 3.48, 0.96),
            0.64,
        );
        self.cut(vec3(0., 1.48, 1.35), 1.18, 1.31, 0.26, OLD);
        self.cut(vec3(0., 1.5, 1.64), 0.71, 0.9, 0.16, GLASS);
    }
    fn digit(&mut self, a: Vec3, b: Vec3, c: Vec3, w: f32) {
        let sides = if self.low { 4 } else { 6 };
        for j in 0..sides {
            let point = |i: usize| {
                let t = TAU * i as f32 / sides as f32;
                vec3(t.cos(), 0., t.sin()) * w
            };
            let p = point(j);
            let q = point(j + 1);
            self.panel([a + p, a + q, b + q * 0.91, b + p * 0.91], p + q, STONE);
            self.panel(
                [b + p * 0.91, b + q * 0.91, c + q * 0.65, c + p * 0.65],
                p + q,
                LIGHT,
            );
            if !self.low {
                self.panel(
                    [
                        c + p * 0.65,
                        c + q * 0.65,
                        c + Vec3::Y * 0.29,
                        c + Vec3::Y * 0.29,
                    ],
                    Vec3::Y,
                    STONE,
                );
            }
        }
    }
    fn vanes(&mut self, i: usize, s: f32) {
        self.joint = i;
        let p = |x: f32, y, z| vec3(s * x, y, z);
        self.band(p(-0.91, -3., 0.), p(9.6, 6., 0.), 1.07, RECESS);
        self.band(p(0., -2.46, 0.27), p(9.6, 6., 0.27), 0.46, BRONZE);
        self.cut(p(0., 0., 0.54), 2.35, 2.88, 0.51, OLD);
        self.cut(p(0., 0., 1.09), 1.41, 1.63, 0.27, VERDIGRIS);
        for j in 0..5 {
            let k = j as f32;
            let rise = 14.32 - k * 3.72;
            let reach = 10.18 + k * 1.72;
            let stem = p(1.36 + 0.49 * k, 0.76 - 0.82 * k, 0.28 - k * 0.23);
            let tip = p(reach, rise, 0.41 - k * 0.69);
            let cross = vec3(-s * (rise + 1.), reach, 0.).normalize();
            let point = |u: f32, t: f32| {
                let arch = (t * std::f32::consts::PI).sin();
                stem.lerp(tip, t)
                    + cross * (u * (0.18 + 1.82 * arch) - 1.46 * arch)
                    + Vec3::Z * (0.45 - 0.45 * u.abs()) * arch
            };
            for (a, b) in [(0., 0.28), (0.28, 0.66), (0.66, 0.92), (0.92, 1.)] {
                for (lo, hi, tone) in [
                    (-1., -0.79, BRONZE),
                    (-0.79, 0., if j % 2 == 0 { VERDIGRIS } else { SHALE }),
                    (0., 0.77, OLD),
                    (0.77, 1., GILT),
                ] {
                    self.sheet(
                        [point(lo, a), point(hi, a), point(hi, b), point(lo, b)],
                        tone,
                    );
                }
                if !self.low {
                    self.band(
                        point(0., a) + Vec3::Z * 0.061,
                        point(0., b) + Vec3::Z * 0.062,
                        0.083,
                        GLASS,
                    );
                }
            }
            if !self.low {
                for h in 0..4 {
                    let t = 0.39 + 0.108 * h as f32;
                    self.band(
                        point(0.05, t) + Vec3::Z * 0.09,
                        point(0.88, t + 0.063) + Vec3::Z * 0.09,
                        0.088,
                        BRONZE,
                    );
                }
            }
        }
        self.joint = i + 1;
        // Hanging wind chimes swing independently of the carrier.
        for k in 0..3 {
            let x = k as f32;
            let l = -7.68 + 1.51 * x;
            let c = p(-1.82 * x, 0.33 * x, -0.68 * x);
            self.band(c, c + Vec3::Y * l, 0.156, BRONZE);
            self.courses(
                c,
                &[
                    (l - 2.32, 0.81, 0.82, BRONZE),
                    (l - 2.12, 0.88, 0.87, VERDIGRIS),
                    (l - 0.88, 0.57, 0.56, GILT),
                    (l - 0.38, 0.45, 0.47, OLD),
                    (l, 0.09, 0.09, OLD),
                ],
                false,
            );
        }
    }
    fn build(low: bool) -> Vec<Section> {
        let mut m = Self {
            parts: Vec::new(),
            joint: 0,
            low,
        };
        m.waist();
        m.breast();
        m.mask();
        for (j, s) in [-1., 1.].into_iter().enumerate() {
            let base = SIDE + j * PER_SIDE;
            m.leg(base, s);
            m.arm(base + 3, s);
            m.vanes(base + 6, s);
        }
        m.parts
    }
}

// Bind each carved section to its own rigid transform. The model receives
// only the authoritative cast and rendered stride. No simulation or hit logic.
#[derive(Clone, Copy, Default)]
struct Signal {
    lane: f32,
    pulse: f32,
}
impl Signal {
    fn read(t: Telegraph) -> Self {
        let phase = 1. - t.ticks as f32 / t.initial.max(1) as f32;
        let rise = 0.18 + 0.82 * smooth(phase * 1.53);
        match t.kind {
            AttackKind::WindglassGust | AttackKind::KilnLane => Self {
                lane: rise,
                pulse: 0.,
            },
            AttackKind::GlassPulse | AttackKind::KilnPulse => Self {
                lane: 0.,
                pulse: rise,
            },
            _ => Self::default(),
        }
    }
    fn fall(self, amount: f32) -> Self {
        Self {
            lane: self.lane * amount,
            pulse: self.pulse * amount,
        }
    }
}
// After the warning vanishes, release the pose over a brief visual tail.
// A hidden or long-unobserved Sentinel never resumes an old warning.
#[derive(Default)]
struct Cast {
    last: Signal,
    seen: Option<f32>,
}
impl Cast {
    fn read(&mut self, warning: Option<Telegraph>, time: f32) -> Signal {
        if let Some(t) = warning {
            self.last = Signal::read(t);
            self.seen = Some(time);
            self.last
        } else if let Some(seen) = self.seen {
            let dt = time - seen;
            if !(0.0..0.34).contains(&dt) {
                self.seen = None;
                return Signal::default();
            }
            self.last.fall(1. - smooth(dt / 0.34))
        } else {
            Signal::default()
        }
    }
}
fn joint(at: Vec3, rotation: Quat) -> Mat4 {
    Mat4::from_rotation_translation(rotation, at)
}
fn link(a: Vec3, b: Vec3) -> Mat4 {
    let dir = b - a;
    let rotation = Quat::from_rotation_arc(-Vec3::Y, dir.normalize_or(Vec3::NEG_Y));
    Mat4::from_scale_rotation_translation(vec3(1., dir.length() / SPAN, 1.), rotation, a)
}
fn pose(c: Signal, t: f32, phase: f32, moving: f32, hurt: f32) -> [Mat4; JOINTS] {
    let mut m = [Mat4::IDENTITY; JOINTS];
    let lane = c.lane;
    let pulse = c.pulse;
    let stride = moving * (1. - lane.max(pulse));
    let sway = (phase * TAU).sin() * stride;
    let idle = (t * 1.75).sin();
    let pelvis = vec3(
        0.8 * sway,
        20.31 - 2.41 * pulse - 0.76 * lane + 0.15 * idle - 0.48 * sway.abs(),
        0.,
    );
    m[HIP] = joint(pelvis, Quat::from_rotation_y(0.09 * sway));
    m[BODY] = joint(
        pelvis + Vec3::Y * 0.37,
        Quat::from_rotation_y(-0.12 * sway)
            * Quat::from_rotation_x(0.13 * lane - 0.12 * pulse - 0.12 * hurt + 0.012 * idle),
    );
    m[FACE] = m[BODY]
        * joint(
            vec3(0., 19.61, 1.58),
            Quat::from_rotation_x(0.089 - 0.061 * lane + 0.34 * pulse)
                * Quat::from_rotation_y(0.054 * (t * 0.94).sin() * (1. - lane)),
        );
    m[DIAL] = m[BODY]
        * joint(
            vec3(0., 8.58, 6.83),
            Quat::from_rotation_z(-0.23 + idle * 0.16 + lane * 0.23 + pulse * 1.81),
        );
    for (j, s) in [-1., 1.].into_iter().enumerate() {
        let first = SIDE + j * PER_SIDE;
        let foot = vec3(
            s * (5.33 + pulse * 0.87),
            0.03 + (s * (phase * TAU).cos()).max(0.) * stride * 2.36,
            s * (1.42 + sway * 5.13),
        );
        let ankle = foot + Vec3::Y * 2.96;
        let hip = pelvis + vec3(s * 3.95, -0.31, 0.);
        let knee = hip.lerp(ankle, 0.49)
            + vec3(
                s * (1.43 + pulse * 0.68),
                0.,
                2.43 + pulse * 2.2 + lane * 1.18,
            );
        m[first] = link(hip, knee);
        m[first + 1] = link(knee, ankle);
        m[first + 2] = joint(foot, Quat::from_rotation_y(0.14 * s));
        let shoulder = m[BODY].transform_point3(vec3(8.34 * s, 11.87, 0.17));
        let local = |x: f32, y, z| m[BODY].transform_point3(vec3(s * x, y, z));
        let elbow = local(11.61, 5.04, 1.68 - s * sway * 2.1)
            .lerp(local(10.1, 8.94, 7.41), lane)
            .lerp(local(15.92, 10.17, 2.62), pulse);
        let wrist = local(10.64, -0.46, 7.34 - s * sway * 3.76)
            .lerp(local(3.10, 9.61, 13.86), lane)
            .lerp(local(23.68, 11.68, 4.13), pulse);
        m[first + 3] = link(shoulder, elbow);
        m[first + 4] = link(elbow, wrist);
        let open = lane.max(pulse);
        m[first + 5] = joint(
            wrist,
            Quat::from_rotation_y(-s * (0.75 * (1. - open) - 0.47 * pulse))
                * Quat::from_rotation_z(-s * (0.14 + 0.91 * pulse))
                * Quat::from_rotation_x(2.62 * (1. - open) - 0.14 * lane),
        );
        let turn = s * (0.061 + 0.49 * lane - 0.67 * pulse + 0.019 * idle);
        m[first + 6] = m[BODY]
            * joint(
                vec3(s * 5.24, 12.21, -3.74),
                Quat::from_rotation_y(s * (0.36 + 0.39 * lane - 0.24 * pulse))
                    * Quat::from_rotation_z(turn),
            );
        let hook = m[first + 6].transform_point3(vec3(16.7 * s, -0.67, -2.44));
        m[first + 7] = joint(
            hook,
            Quat::from_rotation_z(s * 0.14 * (t * 3.73 + s).sin() + turn * 0.26),
        );
    }
    m
}
pub(super) struct Sentinel {
    parts: Vec<Section>,
    cast: Cast,
}
impl Sentinel {
    pub(super) fn load(low: bool) -> Self {
        let stone = super::courier::texture(surface(), low);
        let mut parts = Mason::build(low);
        for b in &mut parts {
            b.mesh.texture = Some(stone.clone());
        }
        Self {
            parts,
            cast: Cast::default(),
        }
    }
    pub(super) fn draw(&mut self, warning: Option<Telegraph>, actor: &Pose, t: f32, cinder: bool) {
        let signal = self.cast.read(warning, t);
        let walk = actor.locomotion.unwrap_or_default();
        let hurt = match actor.effect {
            Some((Effect::Hurt, n)) => n as f32 / 8.,
            _ => 0.,
        };
        let rig = pose(signal, t, walk.cycle, walk.blend, hurt);
        for part in &mut self.parts {
            for (v, b) in part.mesh.vertices.iter_mut().zip(&part.bind) {
                let transform = rig[b.joint];
                v.position = transform.transform_point3(b.at);
                v.normal = transform
                    .transform_vector3(b.n)
                    .normalize_or(b.n)
                    .extend(v.normal.w);
                if v.normal.w == -6. {
                    let wing = b.joint >= SIDE && (b.joint - SIDE) % PER_SIDE == 6;
                    let focused = if wing { signal.pulse } else { signal.lane };
                    let amount = signal.lane.max(signal.pulse) * 0.56 + 0.44 * focused;
                    v.color = if cinder {
                        [
                            (158. + 81. * amount) as u8,
                            (80. + 93. * amount) as u8,
                            (35. + 51. * amount) as u8,
                            255,
                        ]
                    } else {
                        [
                            (103. + 126. * amount) as u8,
                            (160. + 94. * amount) as u8,
                            (177. + 77. * amount) as u8,
                            255,
                        ]
                    };
                }
            }
            draw_mesh(&part.mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::Point;
    fn warning(kind: AttackKind) -> Telegraph {
        Telegraph {
            at: Point::new(1510., 980.),
            kind,
            radius: 64.,
            ticks: 2,
            initial: 17,
            direction: None,
        }
    }
    #[test]
    fn lane_converges_and_pulse_opens_without_sliding_the_feet() {
        let mut cast = Cast::default();
        let lane = cast.read(Some(warning(AttackKind::WindglassGust)), 1.);
        assert_eq!((lane.lane, lane.pulse), (1., 0.));
        let tail = cast.read(None, 1.2);
        assert!(tail.lane > 0. && tail.lane < 1.);
        assert_eq!(cast.read(None, 1.41).lane, 0.);
        let pulse = cast.read(Some(warning(AttackKind::GlassPulse)), 2.);
        let a = pose(lane, 1., 0., 0., 0.);
        let b = pose(pulse, 2., 0., 0., 0.);
        for side in [SIDE, SIDE + PER_SIDE] {
            let hand = side + 5;
            assert!(a[hand].w_axis.z > b[hand].w_axis.z + 6.);
            assert!(b[hand].w_axis.x.abs() > a[hand].w_axis.x.abs() + 12.);
            for m in [a, b] {
                assert!((m[side + 2].w_axis.y - 0.03).abs() < 0.01);
                for start in [side, side + 3, side + 4] {
                    let endpoint = m[start].transform_point3(Vec3::NEG_Y * SPAN);
                    assert!(endpoint.distance(m[start + 1].w_axis.truncate()) < 0.001);
                }
            }
        }
        let quiet = cast.read(Some(warning(AttackKind::CrescentSweep)), 2.1);
        assert_eq!((quiet.lane, quiet.pulse), (0., 0.));
    }
    #[test]
    fn both_guardians_fit_the_native_batch_and_motion_budgets() {
        let atlas = surface();
        assert_eq!((atlas.width, atlas.height), (512, 128));
        for low in [false, true] {
            let parts = Mason::build(low);
            let count: usize = parts.iter().map(|p| p.mesh.indices.len() / 3).sum();
            eprintln!(
                "Sentinel low={low}: {count} triangles, {} batches",
                parts.len()
            );
            assert!(count <= if low { 4200 } else { 7100 });
            let mut seen = [false; JOINTS];
            for p in &parts {
                assert!(p.mesh.indices.len() <= 3600);
                assert!(p.mesh.indices.iter().all(|&i| (i as usize) < p.bind.len()));
                assert_eq!(p.bind.len(), p.mesh.vertices.len());
                for b in &p.bind {
                    seen[b.joint] = true;
                    assert!(b.at.is_finite() && b.n.is_normalized());
                }
            }
            assert!(seen.into_iter().all(|v| v));
            for j in 0..12 {
                let phase = j as f32 / 12.;
                let rig = pose(Signal::default(), phase * 2., phase, 1., 0.5);
                for p in &parts {
                    for b in &p.bind {
                        let q = rig[b.joint].transform_point3(b.at);
                        assert!(q.is_finite() && q.y >= -0.1 && q.length() < 65.);
                    }
                }
            }
        }
    }
}
