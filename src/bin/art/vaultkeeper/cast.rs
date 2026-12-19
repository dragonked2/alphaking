//! Forge-space pigment, hammered edges, layered silk, cast mask and hollow
//! ward key. All meshes share one small grained surface, not an effect pass.
use super::*;
const INK: u32 = 0x242020;
const WRAP: u32 = 0x604535;
const BRICK: u32 = 0xa44934;
const RUST: u32 = 0x69332c;
const BRONZE: u32 = 0xb78650;
const EDGE: u32 = 0xf5d697;
const GILT: u32 = 0xd7a15e;
const PATINA: u32 = 0x39736e;
const BROCADE: u32 = 0x206060;
const BLUE: u32 = 0x243f48;
const STEEL: u32 = 0x779294;
const IRON: u32 = 0x44535d;
const SLATE: u32 = 0x313a42;
const SILVER: u32 = 0xc4cbbe;
const EMBER: u32 = 0xffbc66;

pub(super) fn grain(low: bool) -> Texture2D {
    let n = if low { 64 } else { 128 };
    let mut pix = Vec::with_capacity(n * n * 4);
    let cell =
        |x: usize, y: usize, div: usize| super::super::hash((x / div + 537 * y / div) as u32);
    for y in 0..n {
        for x in 0..n {
            let salt = cell(x, y, 1);
            let speck = cell(x, y, 2);
            let pit = (speck - 0.89).max(0.);
            let brush = cell(x, y * 8, 8);
            let c = (192. + 40. * salt + 24. * brush + 14. * speck - 460. * pit) as u8;
            pix.extend([c, c, c, 255]);
        }
    }
    let tex = Texture2D::from_rgba8(n as u16, n as u16, &pix);
    super::super::mipmap(&tex, true);
    tex
}

pub(super) struct Batch {
    pub(super) mesh: Mesh,
    pub(super) bind: Vec<(Vec3, Vec3, usize)>,
}
impl Batch {
    fn vertex(&mut self, bone: usize, p: Vec3, n: Vec3, dye: u32, shade: f32) {
        let tag = match dye {
            INK | WRAP => -32.,
            BRONZE | GILT | EDGE | PATINA => -27.,
            BLUE | BROCADE | BRICK | RUST => -31.,
            EMBER => -6.,
            _ => -29.,
        };
        let chan = |v: u8| (v as f32 * shade) as u8;
        let color = if bone == FLOOR {
            [13, 11, 13, shade as u8]
        } else {
            [
                chan((dye >> 16) as u8),
                chan((dye >> 8) as u8),
                chan(dye as u8),
                255,
            ]
        };
        self.bind.push((p, n, bone));
        self.mesh.vertices.push(Vertex {
            position: p,
            normal: n.extend(tag),
            color,
            uv: vec2(p.x + 0.51 * p.z, p.y - 0.36 * p.z) / 12.,
        });
    }
}
type Section = (f32, f32, f32, u32);
struct Foundry {
    batches: Vec<Batch>,
    low: bool,
    bone: usize,
}
impl Foundry {
    fn batch(&mut self, tris: usize) -> &mut Batch {
        if self
            .batches
            .last()
            .is_none_or(|b| b.mesh.indices.len() + 3 * tris > 3672)
        {
            self.batches.push(Batch {
                mesh: Mesh {
                    vertices: vec![],
                    indices: vec![],
                    texture: None,
                },
                bind: vec![],
            });
        }
        self.batches.last_mut().unwrap()
    }
    fn panel<const N: usize>(&mut self, p: [Vec3; N], dye: u32) {
        let bone = self.bone;
        let b = self.batch(N - 2);
        let start = b.bind.len() as u16;
        let n = (p[1] - p[0]).cross(p[N - 1] - p[0]).normalize_or(Vec3::Z);
        for (i, v) in p.into_iter().enumerate() {
            b.vertex(bone, v, n, dye, if i == 0 || i == 1 { 0.9 } else { 1. });
        }
        for i in 1..N as u16 - 1 {
            b.mesh.indices.extend([start, start + i, start + i + 1]);
        }
    }
    fn profile(&mut self, r: &[Section]) {
        self.bend(r, if self.low { 8 } else { 12 }, |p, _| p);
    }
    fn bend(&mut self, r: &[Section], sides: usize, form: impl Fn(Vec3, f32) -> Vec3) {
        let bone = self.bone;
        let b = self.batch(2 * sides * (r.len() - 1));
        let start = b.bind.len();
        let point = |k: usize, i: usize| {
            let a = TAU * (k % sides) as f32 / sides as f32;
            let (y, x, z, _) = r[i];
            form(vec3(x * a.sin(), y, z * a.cos()), a)
        };
        for (i, &(_, _, _, c)) in r.iter().enumerate() {
            for k in 0..sides {
                let v = point(k, i);
                let tangent = point(k + 1, i) - point(k + sides - 1, i);
                let up = point(k, (i + 1).min(r.len() - 1)) - point(k, i.saturating_sub(1));
                let normal = tangent.cross(up).normalize_or(Vec3::Z);
                let rubbed = 0.93 + 0.09 * super::super::hash((bone * 141 + k * 37 + i) as u32);
                b.vertex(bone, v, normal, c, rubbed);
                if i > 0 {
                    let a = start + (i - 1) * sides;
                    let (x, y) = (a + k, a + (k + 1) % sides);
                    b.mesh
                        .indices
                        .extend([x, y, x + sides, y, y + sides, x + sides].map(|i| i as u16));
                }
            }
        }
    }
    fn button(&mut self, p: Vec3, x: f32, y: f32, dye: u32) {
        let mut edge = p + Vec3::X * x;
        for next in [
            p + Vec3::Y * y,
            p - Vec3::X * x,
            p - Vec3::Y * y,
            p + Vec3::X * x,
        ] {
            self.panel([edge, next, p + Vec3::Z * (0.23 * x)], dye);
            edge = next;
        }
    }
    fn strip(&mut self, a: Vec3, b: Vec3, width: f32, dye: u32) {
        let offset = (b - a).cross(Vec3::Z).normalize_or(Vec3::X) * width;
        self.panel([a + offset, b + offset, b - offset, a - offset], dye);
    }
    fn body(&mut self) {
        self.bone = PELVIS;
        self.profile(&[
            (-5., 7.8, 5.4, BLUE),
            (-2.1, 8.3, 5.8, BROCADE),
            (-1.8, 8.45, 6., GILT),
            (-1.45, 8.5, 6.1, WRAP),
            (1.3, 8.48, 6.22, INK),
            (1.6, 8.63, 6.3, BRONZE),
            (2., 7.9, 5.6, BRONZE),
        ]);
        self.button(vec3(0., -0.1, 6.4), 3.1, 2.15, GILT);
        self.button(vec3(0., -0.1, 6.93), 1.36, 1.19, PATINA);
        self.bone = SKIRT;
        // Fluted central tabard. The thigh plates move independently.
        for i in 0..6 {
            let edge = |v: f32, u: f32| {
                let x = (i as f32 + u) / 3. - 1.;
                vec3(
                    x * (2.9 + 0.7 * v),
                    -1. - v * (13.5 - 2.2 * x.abs()),
                    6.1 - 0.22 * x * x + v * (0.6 + (x * 11.).cos() * 0.39),
                )
            };
            for (lo, hi, c) in [
                (0., 0.77, BRICK),
                (0.77, 0.81, GILT),
                (0.81, 0.95, RUST),
                (0.95, 1., BRONZE),
            ] {
                self.panel([edge(hi, 0.), edge(hi, 1.), edge(lo, 1.), edge(lo, 0.)], c);
            }
        }
        self.bone = TORSO;
        self.profile(&[
            (-2.5, 6.5, 5.2, INK),
            (4., 7.9, 5.65, SLATE),
            (11., 10.1, 6.5, IRON),
            (15., 10.3, 5.7, SLATE),
            (17.5, 6.7, 4.8, BLUE),
            (18.5, 4.7, 4.1, BROCADE),
            (20.5, 3.6, 3., RUST),
        ]);
        // Overlap four courses of curved tiles. The stagger, raised lip,
        // different-length laces and aged finish are geometry, not a decal.
        let cols = if self.low { 10 } else { 16 };
        for row in 0..4 {
            let y = row as f32 * 2.65;
            for j in 0..cols {
                let a = |s: f32, v: f32| {
                    let a = ((j as f32 + s + (row % 2) as f32 * 0.36) / cols as f32 - 0.5) * TAU;
                    let t = y + v * 2.72;
                    let w = 0.45 * (1. - v);
                    vec3(
                        (7.93 + t * 0.245 + w) * a.sin(),
                        1.7 + t - 0.6 * a.cos(),
                        (5.71 + t * 0.092 + w) * a.cos(),
                    )
                };
                let dye = match (j + row) % 4 {
                    0 => IRON,
                    1 => STEEL,
                    _ => PATINA,
                };
                self.panel([a(0., 0.), a(0.955, 0.), a(0.955, 1.), a(0., 1.)], dye);
                self.panel(
                    [a(0., 0.), a(0.955, 0.), a(0.87, -0.09), a(0.08, -0.09)],
                    if row == 0 { GILT } else { SILVER },
                );
                if !self.low {
                    self.panel(
                        [a(0.39, 0.19), a(0.59, 0.19), a(0.59, 0.71), a(0.39, 0.71)],
                        BRONZE,
                    );
                }
            }
        }
        // Folded silk mantle with a scalloped hem and a square lock brooch.
        self.bend(
            &[
                (10.3, 11.35, 7.55, BRONZE),
                (10.8, 11.55, 7.61, GILT),
                (11.15, 11.34, 7.54, BLUE),
                (13.7, 11., 7.32, BROCADE),
                (15.6, 10.6, 6.65, PATINA),
                (17.4, 7.26, 5.15, BLUE),
                (18.65, 5.78, 4.81, RUST),
                (19.35, 5.32, 4.62, BRICK),
                (20., 3.91, 3.84, RUST),
            ],
            if self.low { 12 } else { 24 },
            |v, a| {
                v + vec3(
                    0.,
                    (v.y * 0.23 - 4.9).min(0.) * a.cos().powi(4),
                    0.3 * (5. * a + v.y * 0.44).sin(),
                )
            },
        );
        self.button(vec3(0., 10.2, 8.0), 3.6, 3.7, BRONZE);
        self.button(vec3(0., 10.2, 8.61), 2.9, 2.85, EDGE);
        self.button(vec3(0., 10.2, 9.12), 2.2, 2.12, IRON);
        self.button(vec3(0., 10.2, 9.55), 1.02, 1.05, EMBER);
        for s in [-1., 1.] {
            self.strip(
                vec3(1.8 * s, 11., 7.9),
                vec3(8.6 * s, 15.69, 5.27),
                0.36,
                GILT,
            );
            self.button(vec3(5.1 * s, 13.29, 6.87), 0.61, 0.62, BRONZE);
        }
        // Back split and silk streamers silhouette the turn.
        self.bone = CAPE;
        for i in 0..10 {
            let cloth = |q: f32, t: f32| {
                let x = (i as f32 + q) / 5. - 1.;
                vec3(
                    (10. + t * 3.) * x,
                    14. - t * (29.2 - 4. * (x - 0.17).abs() + 0.65 * (9. * x).sin()),
                    -7.1 + 2.1 * x * x - t * 6.9 + 0.81 * (x * 13. + 2.1 * t).cos(),
                )
            };
            for (u, v, c) in [
                (0., 0.27, RUST),
                (0.27, 0.56, BRICK),
                (0.56, 0.89, RUST),
                (0.89, 0.91, BRONZE),
                (0.91, 0.98, RUST),
                (0.98, 1., GILT),
            ] {
                self.panel([cloth(1., v), cloth(0., v), cloth(0., u), cloth(1., u)], c);
            }
        }
    }
    fn mask(&mut self) {
        self.bone = HEAD;
        let round = if self.low { 10 } else { 16 };
        self.bend(
            &[
                (-1.1, 2.4, 2.75, INK),
                (0.45, 3.51, 3.51, SLATE),
                (3., 4.15, 4.34, INK),
                (5.42, 4.4, 4.79, IRON),
                (7.1, 4.14, 4.35, IRON),
                (8.36, 3.41, 3.62, STEEL),
                (9.25, 1.61, 1.87, BRONZE),
                (10.22, 1., 1.17, GILT),
                (10.52, 0.03, 0.03, EDGE),
            ],
            round,
            |v, _| v,
        );
        self.bend(
            &[
                (4.7, 5.34, 5.92, BRONZE),
                (4.93, 5.55, 6.11, EDGE),
                (5.41, 5.22, 5.71, GILT),
                (5.9, 4.56, 5.1, BRONZE),
                (6.23, 4.3, 4.63, BRONZE),
            ],
            round,
            |v, a| v + vec3(0., 0.72 * a.cos().powi(2), 0.27),
        );
        for s in [-1., 1.] {
            let p = |x, y, z| vec3(x * s, y, z);
            // Ventilated cheek guard and a long brow over a recessed stare.
            self.panel(
                [
                    p(0., -0.48, 4.18),
                    p(2.78, 0.75, 3.86),
                    p(3.61, 3.84, 3.22),
                    p(0., 2.75, 5.15),
                ],
                GILT,
            );
            self.panel(
                [p(3.61, 3.84, 3.22), p(0., 2.75, 5.15), p(0.91, 3.43, 4.92)],
                EDGE,
            );
            self.panel(
                [
                    p(0., 2.06, 5.45),
                    p(0.9, 2.4, 4.86),
                    p(0.43, 4.71, 4.92),
                    p(0., 5.43, 5.02),
                ],
                BRONZE,
            );
            self.panel(
                [
                    p(0.37, 3.94, 4.61),
                    p(3.59, 4.77, 3.13),
                    p(3.91, 5.37, 3.01),
                    p(0.29, 4.62, 5.12),
                ],
                GILT,
            );
            self.panel(
                [
                    p(0.93, 3.74, 4.4),
                    p(1.66, 3.79, 4.18),
                    p(2.52, 4.06, 3.88),
                    p(1.36, 3.97, 4.34),
                ],
                EMBER,
            );
            self.panel(
                [
                    p(3.68, -1.28, 2.91),
                    p(5.81, -0.48, -2.9),
                    p(4.18, 4.93, -3.1),
                    p(3.84, 4.54, 2.95),
                ],
                IRON,
            );
            self.panel(
                [
                    p(3.68, -1.28, 2.91),
                    p(5.81, -0.48, -2.9),
                    p(5.7, 0.03, -2.84),
                    p(3.71, -0.82, 2.93),
                ],
                BRONZE,
            );
            for i in 0..3 {
                let x = i as f32 * 0.51;
                self.strip(
                    p(0.48 + x, 0.58 + x * 0.32, 4.49 - 0.17 * x),
                    p(0.73 + x, 2.15 + x * 0.1, 4.91 - 0.28 * x),
                    0.099,
                    INK,
                );
            }
            // Swept temple vanes frame the helmet rather than a horn crown.
            self.panel(
                [
                    p(2.88, 5.21, 3.74),
                    p(5.06, 5.23, 1.51),
                    p(7.69, 10.04, -1.82),
                    p(4.63, 7.33, 2.2),
                ],
                BRONZE,
            );
            self.panel(
                [
                    p(2.88, 5.21, 3.74),
                    p(4.63, 7.33, 2.2),
                    p(7.69, 10.04, -1.82),
                    p(5.2, 8.77, 0.62),
                ],
                EDGE,
            );
            self.strip(p(1.67, 6.59, 4.66), p(1.42, 7.9, 3.99), 0.15, GILT);
            self.strip(p(1.42, 7.9, 3.99), p(0.85, 9.33, 1.87), 0.15, GILT);
            self.panel(
                [
                    p(3.61, 3.84, 3.22),
                    p(2.78, 0.75, 3.86),
                    p(4.05, 0.42, 2.43),
                    p(4.14, 4.31, 2.38),
                ],
                BRONZE,
            );
            self.panel(
                [p(3.2, 4.04, 3.26), p(4.62, 2.69, 2.14), p(4.91, 4.67, 1.95)],
                EDGE,
            );
        }
        self.button(vec3(0., 6.79, 5.45), 1.48, 1.89, GILT);
        self.button(vec3(0., 6.79, 5.74), 0.81, 1.17, BROCADE);
        self.bone = PLUME;
        self.bend(
            &[
                (-0.53, 1.31, 1.51, BRONZE),
                (0.61, 1.39, 1.48, GILT),
                (0.93, 1.22, 1.21, RUST),
                (1.88, 1.78, 1.84, RUST),
                (3.31, 1.54, 1.79, BRICK),
                (4.4, 1.18, 1.69, RUST),
                (4.84, 0.22, 0.37, BRICK),
            ],
            if self.low { 6 } else { 10 },
            |v, _| v - Vec3::Z * v.y.max(0.).powi(2) * 0.141,
        );

        for i in 0..if self.low { 5 } else { 10 } {
            let fraction = i as f32 / if self.low { 4. } else { 9. };
            let x = fraction * 2. - 1.;
            let plume = |t: f32| {
                vec3(
                    x * (0.57 + 1.88 * t),
                    7.4 * (t * PI).sin() - t * t * (12. + 3.7 * x),
                    -t * (12.2 - 1.6 * x * x),
                )
            };
            let mut start = plume(0.);
            for step in 1..=8 {
                let end = plume(step as f32 / 8.);
                let w = vec3(0.68, 0.92 + 0.21 * x.abs(), 0.) * (1.1 - 0.11 * step as f32);
                self.panel(
                    [start - w, start + w, end + w, end - w],
                    if i % 3 == 1 { BRICK } else { RUST },
                );
                start = end;
            }
        }
    }
    fn limb(&mut self, i: usize) {
        let s = i as f32 * 2. - 1.;
        let n = if self.low { 6 } else { 10 };
        self.bone = LEG + i * 3;
        self.bend(
            &[
                (-16.6, 0.21, 0.25, INK),
                (-16., 2.15, 2.7, INK),
                (-13.5, 2.73, 2.88, BLUE),
                (-11., 3.41, 3.55, BLUE),
                (-7., 3.71, 4.32, RUST),
                (-3., 4.22, 4.93, BLUE),
                (1., 3.89, 4.41, BLUE),
            ],
            n,
            |p, _| p,
        );
        for row in 0..3 {
            let y = row as f32 * 3.;
            self.bend(
                &[
                    (y - 10.91, 4.82, 5.62, BRONZE),
                    (y - 10.58, 4.96, 5.67, if row == 0 { GILT } else { STEEL }),
                    (y - 10.26, 4.86, 5.61, IRON),
                    (y - 7.31, 4.42, 5.42, SLATE),
                ],
                n,
                |p, a| p + vec3(s * 0.37, -0.68 * a.cos(), 0.),
            );
        }
        self.bone += 1;
        self.bend(
            &[
                (-15.6, 2.09, 2.31, INK),
                (-13., 2.01, 2.16, WRAP),
                (-12.62, 2.17, 2.48, BRONZE),
                (-11.82, 2.17, 2.56, IRON),
                (-6., 2.72, 3.19, STEEL),
                (-4.66, 2.72, 3.13, SLATE),
                (-4.2, 2.74, 3.23, BRONZE),
                (-3.7, 2.77, 3.2, BRONZE),
                (0., 2.49, 2.86, INK),
            ],
            n,
            |p, _| p,
        );
        self.strip(vec3(0., -11.5, 2.58), vec3(0., -3.2, 3.24), 0.19, BRONZE);
        self.bend(
            &[
                (-4., 2.75, 3.14, IRON),
                (-2., 2.89, 3.46, BRONZE),
                (-0.92, 2.85, 3.22, IRON),
                (0.21, 2.77, 3.13, SLATE),
            ],
            n,
            |v, _| v,
        );
        self.button(vec3(0., -1.7, 3.33), 2.65, 3.15, GILT);
        self.button(vec3(0., -1.7, 3.72), 2.16, 2.48, IRON);
        self.bone += 1;
        self.bend(
            &[
                (-3.23, 0.03, 0.05, INK),
                (-3.2, 2.59, 4.93, INK),
                (-2.63, 2.62, 5.01, WRAP),
                (-1.48, 2.33, 4.98, SLATE),
                (-0.65, 2.27, 3.97, IRON),
                (0.62, 2.14, 2.5, INK),
                (2., 2.27, 2.55, WRAP),
            ],
            if self.low { 8 } else { 12 },
            |v, _| {
                v + Vec3::Z * (v.z - 2.44).max(0.) * 0.72
                    + Vec3::X * (v.z - 1.1).max(0.) * 0.153 * v.x
            },
        );
        self.bone = ARM + i * 2;
        self.bend(
            &[
                (-14.1, 0.19, 0.19, INK),
                (-13.59, 2.55, 2.71, INK),
                (-11., 2.86, 3.01, RUST),
                (-10., 3., 3.28, BRICK),
                (-8.51, 3.23, 3.31, RUST),
                (-5.1, 3.47, 3.62, BRICK),
                (1.1, 3.2, 3.51, BLUE),
            ],
            n,
            |v, _| v,
        );
        for row in 0..3 {
            let y = row as f32 * 2.49;
            self.bend(
                &[
                    (y - 7.7, 4.9, 5.39, BRONZE),
                    (y - 7.25, 5.02, 5.44, if row == 2 { EDGE } else { GILT }),
                    (y - 6.85, 4.72, 5.27, if row == 2 { PATINA } else { IRON }),
                    (y - 4.8, 4.21, 4.68, SLATE),
                ],
                n,
                |v, a| v + vec3(s * 0.61, 0.93 * a.sin() * s, 0.),
            );
        }
        self.bend(
            &[
                (0.18, 4.71, 5.22, BRONZE),
                (1.13, 4.77, 5.34, GILT),
                (2.74, 3.86, 4.24, PATINA),
                (3.89, 2.11, 2.6, STEEL),
                (4.12, 0.12, 0.2, BRONZE),
            ],
            n,
            |v, _| v,
        );
        self.bone += 1;
        self.bend(
            &[
                (-12., 1.57, 1.64, INK),
                (-10., 1.71, 1.89, WRAP),
                (-9.3, 2.16, 2.41, GILT),
                (-8.7, 2.27, 2.54, BRONZE),
                (-8., 2.32, 2.59, IRON),
                (-3.06, 2.81, 3.13, STEEL),
                (-2.6, 2.99, 3.17, GILT),
                (-1.9, 2.95, 3.11, BRONZE),
                (-1.35, 2.89, 2.98, WRAP),
                (0.63, 2.41, 2.55, INK),
                (1.05, 0.09, 0.09, INK),
            ],
            n,
            |v, _| v,
        );
    }
    fn key(&mut self) {
        self.bone = KEY;
        let n = if self.low { 6 } else { 10 };
        let shaft = |v: Vec3, _a: f32| vec3(v.y, -v.x, v.z);
        self.bend(
            &[
                (-34.4, 0.08, 0.09, SILVER),
                (-32., 1.7, 1.7, IRON),
                (-29.4, 1.32, 1.32, BRONZE),
                (-29., 1.08, 1.08, GILT),
                (-17., 0.79, 0.79, INK),
                (-15., 0.94, 0.94, BRONZE),
                (-14.4, 0.86, 0.86, WRAP),
                (14.4, 0.86, 0.86, WRAP),
                (15., 0.94, 0.94, GILT),
                (25.5, 0.97, 0.97, INK),
                (26., 1.51, 1.51, BRONZE),
                (27.5, 1.51, 1.51, GILT),
                (28., 1.31, 1.31, IRON),
            ],
            n,
            shaft,
        );
        for s in [-1., 1.] {
            let x = s * 8.35;
            self.bend(
                &[
                    (x - 2.5, 0.78, 0.78, INK),
                    (x - 1.82, 2.07, 2.11, WRAP),
                    (x + 1.51, 2.18, 2.22, INK),
                    (x + 2.17, 1.01, 1.01, WRAP),
                ],
                n,
                shaft,
            );
            for j in 0..4 {
                let a = x - 1.27 + j as f32 * 0.81;
                self.bend(
                    &[
                        (a - 0.36, 1.98, 2.14, INK),
                        (a, 2.27, 2.36, if j == 1 { BRONZE } else { IRON }),
                        (a + 0.35, 2., 2.14, SLATE),
                    ],
                    n,
                    shaft,
                );
            }
            // Polished shoulders and lock-bit on opposite ends.
            for j in 0..3 {
                let x = -(22. + j as f32 * 2.71);
                let top = if j == 1 { 2.48 } else { 4.17 };
                let v = |x: f32, y: f32, z: f32| vec3(x, y * s, z);
                self.panel(
                    [
                        v(x - 1.23, 0., 0.73),
                        v(x + 1.23, 0., 0.73),
                        v(x + 0.81, top, 0.),
                        v(x - 0.81, top, 0.),
                    ],
                    GILT,
                );
                for dx in [-1., 1.] {
                    self.panel(
                        [
                            v(x + dx * 1.23, 0., 0.73),
                            v(x + dx * 1.23, 0., -0.73),
                            v(x + dx * 0.81, top, 0.),
                        ],
                        IRON,
                    );
                }
                self.panel(
                    [
                        v(x + 1.23, 0., -0.73),
                        v(x - 1.23, 0., -0.73),
                        v(x - 0.81, top, 0.),
                        v(x + 0.81, top, 0.),
                    ],
                    BRONZE,
                );
            }
            self.panel(
                [
                    vec3(22., 0., 0.25),
                    vec3(28.8, 4.3 * s, 0.),
                    vec3(28.1, 0., 0.75),
                ],
                STEEL,
            );
            self.panel(
                [
                    vec3(22., 0., -0.25),
                    vec3(28.1, 0., -0.75),
                    vec3(28.8, 4.3 * s, 0.),
                ],
                IRON,
            );
        }
        // Negative space in the head reads even as a small silhouette.
        let n = if self.low { 8 } else { 16 };
        for i in 0..n {
            let q = |j: usize, r: f32, z: f32| {
                let a = TAU * j as f32 / n as f32;
                vec3(32.4 + r * a.cos(), r * a.sin(), z)
            };
            for ((r, z), (u, w), dye) in [
                ((3.35, 0.), (4.24, 1.25), IRON),
                ((4.24, 1.25), (5.69, 0.37), GILT),
                ((5.69, 0.37), (6.02, 0.), EDGE),
                ((6.02, 0.), (4.24, -1.25), GILT),
                ((4.24, -1.25), (3.35, 0.), IRON),
            ] {
                self.panel(
                    [q(i, r, z), q(i, u, w), q(i + 1, u, w), q(i + 1, r, z)],
                    dye,
                );
            }
            if i % (n / 4) == 0 {
                let p = q(i, 4.41, 1.31);
                self.button(p, 0.92, 0.91, PATINA);
                self.button(p + Vec3::Z * 0.17, 0.42, 0.42, EDGE);
            }
        }
    }
    fn shade(&mut self) {
        let n = if self.low { 12 } else { 20 };
        let b = self.batch(n * 3);
        let start = b.bind.len() as u16;
        b.vertex(FLOOR, Vec3::Y * 0.17, Vec3::Y, INK, 100.);
        for i in 0..n {
            let a = i as f32 * TAU / n as f32;
            let p = vec3(19. * a.cos(), 0., 13. * a.sin());
            b.vertex(FLOOR, p * 0.51 + Vec3::Y * 0.17, Vec3::Y, INK, 67.);
            b.vertex(FLOOR, p + Vec3::Y * 0.17, Vec3::Y, INK, 0.);
            let x = start + 1 + i as u16 * 2;
            let y = start + 1 + ((i + 1) % n) as u16 * 2;
            b.mesh
                .indices
                .extend([start, y, x, x, y, y + 1, x, y + 1, x + 1]);
        }
    }
}
pub(super) fn sculpt(low: bool) -> Vec<Batch> {
    let mut f = Foundry {
        batches: vec![],
        low,
        bone: FLOOR,
    };
    f.shade();
    f.body();
    f.mask();
    f.limb(0);
    f.limb(1);
    f.key();
    f.batches
}
