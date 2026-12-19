//! Silk Gate Custodian. Original rig, cross sections, cloth and surface
//! patterns authored in this module. The paired crane fans are actual
//! folding meshes. Each rib is a hinge, not a scaled static prop.
use lantern_vale::{
    expedition::{SILK_HIT_TICKS, SILK_STAGGER, SilkView},
    world::{Point, TICK},
};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const FLOOR: usize = 0;
const WAIST: usize = 1;
const CHEST: usize = 2;
const HEAD: usize = 3;
const LEG: usize = 4; // thigh, calf, boot
const ARM: usize = 10; // shoulder, forearm, hand
const HEM: usize = 16;
const SCARF: usize = 19;
const LINKS: usize = 5;
const FAN: usize = SCARF + 2 * LINKS;
const PLEATS: usize = 12;
const COUNT: usize = FAN + 2 * (PLEATS + 1);

const SOOT: u32 = 0x191c23;
const LEATHER: u32 = 0x48352c;
const SABLE: u32 = 0x674430;
const RUST: u32 = 0x874126;
const BRONZE: u32 = 0xb9763d;
const EDGE: u32 = 0xe4b872;
const SUN: u32 = 0xffedba;
const INK: u32 = 0x28343f;
const IRON: u32 = 0x465566;
const STEEL: u32 = 0x768995;
const SILVER: u32 = 0xbbb9ac;
const COAL: u32 = 0x231625;
const RUBY: u32 = 0x761e1c;
const VERMILION: u32 = 0xbe4027;
const SILK: u32 = 0xe76436;
const FLAX: u32 = 0xf9deac;
const BONE: u32 = 0xddc69e;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn rgb(c: u32) -> [u8; 4] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}
fn tint(a: u32, b: u32, x: f32) -> u32 {
    let p = rgb(a);
    let q = rgb(b);
    let f = |i: usize| (p[i] as f32 + (q[i] as f32 - p[i] as f32) * x.clamp(0., 1.)) as u32;
    (f(0) << 16) | (f(1) << 8) | f(2)
}
// Four mipmapped, guttered quadrants: burnished metal, silk twill,
// hand-drawn crane and mountain motif, and dark woven bamboo.
fn pattern(u: f32, v: f32) -> u32 {
    // Staggered ink washes on a vermilion ground, opening toward the sun.
    let mut c = tint(0x8f2e1c, 0xff9237, v);
    let ridge = 0.21 + 0.125 * (u * 13.4).sin() + 0.063 * (u * 39.).cos() + 0.038 * (u * 68.).sin();
    if v < ridge + 0.14 {
        c = 0x963425
    }
    if v < ridge {
        c = 0x552728
    }
    if (u - 0.59).powi(2) * 2.68 + (v - 0.618).powi(2) < 0.031 {
        c = 0xf7b954
    }
    let mut plume = false;
    // An angular crane composed from tapered ink strokes. Not sampled
    // from an external illustration or tied to a particular game asset.
    for (a, b, r) in [
        ((0.30, 0.25), (0.475, 0.46), 0.011),
        ((0.34, 0.23), (0.484, 0.45), 0.008),
        ((0.433, 0.416), (0.588, 0.535), 0.037),
        ((0.544, 0.502), (0.64, 0.685), 0.014),
        ((0.628, 0.68), (0.704, 0.684), 0.018),
        ((0.70, 0.681), (0.793, 0.641), 0.006),
        ((0.535, 0.472), (0.385, 0.75), 0.051),
        ((0.451, 0.671), (0.26, 0.863), 0.021),
        ((0.45, 0.63), (0.252, 0.726), 0.013),
        ((0.459, 0.604), (0.311, 0.622), 0.016),
        ((0.519, 0.46), (0.651, 0.332), 0.041),
        ((0.614, 0.357), (0.782, 0.326), 0.017),
        ((0.597, 0.38), (0.725, 0.225), 0.014),
    ] {
        let p = vec2(u, v) - vec2(a.0, a.1);
        let d = vec2(b.0 - a.0, b.1 - a.1);
        let h = (p.dot(d) / d.length_squared()).clamp(0., 1.);
        plume |= (p - d * h).length_squared() < (r * (1.26 - h)).powi(2);
    }
    if plume {
        c = FLAX
    }
    if (v - 0.93).abs() < 0.012 || v < 0.065 {
        c = EDGE
    }
    if v > 0.965 {
        c = SOOT
    }
    c
}
fn pixels(size: usize) -> Vec<u8> {
    let tile = size / 2;
    let mut data = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let u = (((x % tile) as f32 / tile as f32 - 0.035) / 0.93).clamp(0., 1.);
            let v = (((y % tile) as f32 / tile as f32 - 0.035) / 0.93).clamp(0., 1.);
            let grain = super::hash((x + size * y) as u32);
            let val = match (y / tile, x / tile) {
                (0, 0) => {
                    let brush = (u * 123. + (v * 22. + u * 39.).sin() * 2.67 + v * 14.8).sin();
                    let scratches = if grain > 0.966 { -29. } else { 0. };
                    212. + 30. * grain + 12. * brush + scratches
                }
                (0, 1) => {
                    213. + 18. * ((u + v) * 180.).sin() * ((u - v) * 132.).cos() + 28. * grain
                }
                (1, 0) => {
                    // Two colourways share a single fan tile. Focused Slash
                    // also has a distinct one-handed silhouette without colour.
                    let height = tile / 2;
                    let y0 = (((y % height) as f32 / height as f32 - 0.035) / 0.93).clamp(0., 1.);
                    let mut ink = pattern(u, y0);
                    if y % tile >= height {
                        let [red, green, _, _] = rgb(ink);
                        ink = match ink {
                            FLAX | EDGE => 0xffefd9,
                            SOOT => SOOT,
                            0xf7b954 => 0xffa9e4,
                            _ => tint(0x460d40, 0xff489b, red as f32 / 231. + green as f32 / 300.),
                        };
                    }
                    let thread = 0.018 * (v * 291.).sin() + 0.062 * grain;
                    data.extend(rgb(tint(ink, 0x12121c, thread)));
                    continue;
                }
                _ => {
                    let weft = (v * 204. + (u * 90.).cos() * 1.12).sin();
                    let rib = (u * 64. * PI).cos().max(0.).powi(8);
                    204. + 26. * weft + 34. * grain - 45. * rib
                }
            } as u8;
            data.extend([val, val, val, 255]);
        }
    }
    data
}
fn uv(tile: usize, u: f32, v: f32) -> Vec2 {
    if tile == 2 {
        return vec2(0.0175 + u * 0.465, 0.50875 + v * 0.2325);
    }
    vec2(
        (tile % 2) as f32 + 0.035 + 0.93 * u,
        (tile / 2) as f32 + 0.035 + 0.93 * v,
    ) * 0.5
}
#[derive(Clone, Copy)]
struct Knot {
    joint: usize,
    p: Vec3,
}
fn knot(joint: usize, p: Vec3) -> Knot {
    Knot { joint, p }
}
struct Bind {
    point: Knot,
    normal: Vec3,
    edge: bool,
    fan_y: f32,
}
struct Batch {
    mesh: Mesh,
    bind: Vec<Bind>,
}
struct Atelier {
    low: bool,
    batches: Vec<Batch>,
}
impl Atelier {
    fn reserve(&mut self, triangles: usize) -> &mut Batch {
        if self
            .batches
            .last()
            .is_none_or(|b| b.mesh.indices.len() + triangles * 3 > 3600)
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
    fn facet<const N: usize>(
        &mut self,
        p: [Knot; N],
        c: u32,
        t: [Vec2; N],
        normal: Vec3,
        edge: bool,
    ) {
        let batch = self.reserve(N - 2);
        let base = batch.bind.len() as u16;
        for (point, uv) in p.into_iter().zip(t) {
            let color = if point.joint == FLOOR {
                [14, 17, 24, 76]
            } else {
                rgb(c)
            };
            batch.mesh.vertices.push(Vertex {
                position: point.p,
                normal: normal.extend(0.),
                uv,
                color,
            });
            batch.bind.push(Bind {
                point,
                normal,
                edge,
                fan_y: if point.joint >= FAN && uv.y > 0.5 {
                    uv.y
                } else {
                    0.
                },
            });
        }
        for i in 1..N as u16 - 1 {
            batch.mesh.indices.extend([base, base + i, base + i + 1])
        }
    }
    fn quad(&mut self, j: usize, p: [Vec3; 4], c: u32) {
        let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::Z);
        let cell = if matches!(c, COAL | RUBY | VERMILION | SILK | FLAX) {
            1
        } else {
            0
        };
        self.facet(
            p.map(|q| knot(j, q)),
            c,
            [
                uv(cell, 0., 0.),
                uv(cell, 1., 0.),
                uv(cell, 1., 1.),
                uv(cell, 0., 1.),
            ],
            n,
            false,
        );
    }
    fn shell(
        &mut self,
        j: usize,
        rings: &[(f32, f32, f32, u32)],
        sides: usize,
        bend: impl Fn(Vec3, f32) -> Vec3,
    ) {
        let edge = |i: usize, (y, w, d, _): (f32, f32, f32, u32)| {
            let a = i as f32 * TAU / sides as f32;
            bend(vec3(a.sin() * w, y, a.cos() * d), a)
        };
        let b = self.reserve((rings.len() - 1) * sides * 2);
        let start = b.bind.len();
        for (row, &r) in rings.iter().enumerate() {
            for k in 0..=sides {
                let arc = edge(k + 1, r) - edge((k + sides - 1) % sides, r);
                let lift = edge(k, rings[(row + 1).min(rings.len() - 1)])
                    - edge(k, rings[row.saturating_sub(1)]);
                let normal = arc.cross(lift).normalize_or(Vec3::Z);
                let point = knot(j, edge(k, r));
                let cell = if matches!(r.3, COAL | RUBY | VERMILION | SILK | FLAX) {
                    1
                } else {
                    0
                };
                let st = uv(
                    cell,
                    k as f32 / sides as f32,
                    row as f32 / (rings.len() - 1) as f32,
                );
                b.bind.push(Bind {
                    point,
                    normal,
                    edge: false,
                    fan_y: 0.,
                });
                b.mesh.vertices.push(Vertex {
                    position: point.p,
                    normal: normal.extend(0.),
                    uv: st,
                    color: rgb(r.3),
                });
                if row > 0 && k < sides {
                    let d = start + (row - 1) * (sides + 1) + k;
                    b.mesh.indices.extend(
                        [d, d + 1, d + 2 + sides, d, d + 2 + sides, d + 1 + sides]
                            .map(|v| v as u16),
                    );
                }
            }
        }
    }
    fn round(&mut self, j: usize, rings: &[(f32, f32, f32, u32)]) {
        self.shell(j, rings, if self.low { 8 } else { 14 }, |p, _| p)
    }
    fn clasp(&mut self, j: usize, c: Vec3, r: f32) {
        self.shell(
            j,
            &[
                (-0.12, r, r, BRONZE),
                (0.17, r, r, EDGE),
                (0.28, r * 0.77, r * 0.77, LEATHER),
                (0.41, r * 0.52, r * 0.52, BRONZE),
                (0.48, 0.01, 0.01, EDGE),
            ],
            if self.low { 7 } else { 12 },
            |p, _| c + vec3(p.x, -p.z, p.y),
        );
    }
    fn create(low: bool) -> Self {
        let mut m = Self {
            low,
            batches: vec![],
        };
        // The shadow is carried inside the first existing batch on both tiers.
        let n = if low { 12 } else { 20 };
        for i in 0..n {
            let rim = |k: usize| {
                let a = k as f32 * TAU / n as f32;
                knot(FLOOR, vec3(11.6 * a.sin(), 0.21, 7.5 * a.cos()))
            };
            m.facet(
                [knot(FLOOR, vec3(0., 0.21, 0.)), rim(i), rim(i + 1)],
                SOOT,
                [Vec2::ZERO; 3],
                Vec3::Y,
                false,
            );
        }
        // Local contact under each boot remains anchored through the
        // weight shifts. A single large patch alone reads as levitation.
        for s in [-1., 1.] {
            let centre = vec3(5.73 * s, 0.26, 4.81 * s + 1.68);
            let rot = Quat::from_rotation_y(s * 0.27);
            for k in 0..10 {
                let edge = |v: usize| {
                    let a = TAU * v as f32 / 10.;
                    knot(
                        FLOOR,
                        centre + rot * vec3(a.sin() * 2.96, 0., a.cos() * 4.72),
                    )
                };
                m.facet(
                    [knot(FLOOR, centre), edge(k), edge(k + 1)],
                    SOOT,
                    [Vec2::ZERO; 3],
                    Vec3::Y,
                    false,
                );
            }
        }
        m.body();
        m.head();
        for i in 0..2 {
            m.limb(i);
            m.scarf(i);
            m.fan(i);
        }
        m
    }
    fn body(&mut self) {
        self.round(
            WAIST,
            &[
                (-2.96, 5.95, 3.54, COAL),
                (-0.95, 5.61, 3.56, RUBY),
                (-0.72, 5.82, 3.9, EDGE),
                (0.25, 5.73, 3.95, SABLE),
                (1.24, 5.63, 3.87, LEATHER),
                (1.52, 5.72, 3.95, BRONZE),
                (1.79, 5.19, 3.83, SOOT),
            ],
        );
        self.clasp(WAIST, vec3(0., 0.41, 3.97), 1.47);
        self.shell(
            CHEST,
            &[
                (0.41, 4.97, 3.41, SOOT),
                (3.1, 5.26, 3.48, INK),
                (9.5, 6.7, 4.37, IRON),
                (11.94, 6.72, 4.11, SOOT),
                (13.67, 4.87, 3.42, SOOT),
                (14.14, 2.46, 2.42, LEATHER),
            ],
            if self.low { 10 } else { 18 },
            |p, _| p,
        );
        // The overlapping front lames are cut individually, not painted bands.
        // Their upper edges vanish under the cuirass as the torso leans.
        let n = if self.low { 10 } else { 16 };
        let rows = if self.low { 4 } else { 5 };
        for row in 0..rows {
            let f = row as f32;
            let y = 1.5 + f * 7.81 / rows as f32;
            let w = 5.69 + f * 0.36;
            let d = 3.86 + f * 0.21;
            for k in 0..n {
                let arc = |s: f32, h: f32, out: f32| {
                    let a = (k as f32 + s) * TAU / n as f32;
                    vec3(
                        (w + out) * a.sin(),
                        y + h - 0.48 * a.cos().max(0.).powi(3),
                        (d + out) * a.cos(),
                    )
                };
                let dye = if k % 2 == row % 2 { IRON } else { 0x394758 };
                let hi = 8.27 / rows as f32;
                self.quad(
                    CHEST,
                    [
                        arc(0.015, 0., 0.09),
                        arc(0.982, 0., 0.09),
                        arc(0.982, hi, 0.36),
                        arc(0.015, hi, 0.36),
                    ],
                    dye,
                );
                self.quad(
                    CHEST,
                    [
                        arc(0., 0., 0.14),
                        arc(1., 0., 0.14),
                        arc(1., 0.18, 0.18),
                        arc(0., 0.18, 0.18),
                    ],
                    if row == 0 || row == rows - 1 {
                        BRONZE
                    } else {
                        STEEL
                    },
                );
                if !self.low {
                    self.quad(
                        CHEST,
                        [
                            arc(0.09, 0.51, 0.24),
                            arc(0.28, 0.51, 0.24),
                            arc(0.28, 0.85, 0.29),
                            arc(0.09, 0.85, 0.29),
                        ],
                        EDGE,
                    );
                }
            }
        }
        // Quilted upper yoke and two raised folded collar wings.
        self.round(
            CHEST,
            &[
                (8.7, 7.03, 4.97, BRONZE),
                (9.17, 7.11, 5.08, IRON),
                (11.42, 7.14, 4.76, INK),
                (12.49, 6.84, 4.38, IRON),
                (13.41, 5.87, 3.9, STEEL),
                (13.76, 4.01, 3.17, SOOT),
            ],
        );
        for s in [-1., 1.] {
            let q = |x: f32, y, z| vec3(s * x, y, z);
            self.quad(
                CHEST,
                [
                    q(0., 8.6, 5.13),
                    q(6.3, 11.02, 3.21),
                    q(7.24, 13.9, 2.01),
                    q(3.86, 12.23, 4.68),
                ],
                BRONZE,
            );
            self.quad(
                CHEST,
                [
                    q(0., 9.13, 5.29),
                    q(5.88, 11.32, 3.79),
                    q(7., 13.69, 2.46),
                    q(2.54, 12.1, 5.06),
                ],
                INK,
            );
            self.quad(
                CHEST,
                [
                    q(0., 10.04, 5.41),
                    q(6.63, 13.41, 3.37),
                    q(5.82, 14.13, 3.24),
                    q(1.78, 12.06, 5.04),
                ],
                STEEL,
            );
            self.quad(
                CHEST,
                [
                    q(0., 10.71, 5.38),
                    q(5.86, 13.97, 3.31),
                    q(4.89, 14.71, 2.52),
                    q(0., 12.38, 4.93),
                ],
                RUBY,
            );
        }
        self.clasp(CHEST, vec3(0., 9.91, 5.22), 1.68);
        // A knotted rank sash and gilt, pointed hanging tab, distinct from
        // the two skirt plates on the thighs.
        for side in [-1_f32, 1.] {
            let q = |x, y, z| vec3(side * x, y, z);
            self.quad(
                WAIST,
                [
                    q(0., -11.54, 5.57),
                    q(1.93, -9.73, 5.67),
                    q(1.52, -0.64, 4.24),
                    q(0., -0.63, 4.3),
                ],
                BRONZE,
            );
            self.quad(
                WAIST,
                [
                    q(0., -10.99, 5.82),
                    q(1.65, -9.52, 5.83),
                    q(1.27, -0.68, 4.43),
                    q(0., -0.65, 4.46),
                ],
                RUBY,
            );
            self.quad(
                WAIST,
                [
                    q(0., -8.8, 5.62),
                    q(1.16, -7.04, 5.48),
                    q(0.31, -3.96, 5.09),
                    q(0., -6.54, 5.46),
                ],
                EDGE,
            );
            self.quad(
                CHEST,
                [
                    q(0., 6.01, 4.91),
                    q(1.05, 8.48, 5.28),
                    q(0.64, 8.78, 5.51),
                    q(0., 7.45, 5.13),
                ],
                BRONZE,
            );
        }
        self.round(
            CHEST,
            &[
                (12.49, 4.01, 3.92, RUBY),
                (13.48, 4.21, 3.94, VERMILION),
                (14.71, 3.82, 3.41, RUBY),
                (15.42, 2.61, 2.46, COAL),
            ],
        );
        // Pleated storm coat. The side skirts pivot clear of the braced knees.
        for panel in 0..3 {
            let n = if self.low { 6 } else { 10 };
            let (mid, span) = match panel {
                0 => (-1.09, 1.59),
                1 => (1.09, 1.59),
                _ => (PI, 2.86),
            };
            for i in 0..n {
                let p = |k: usize, h: f32| {
                    let a = mid + span * (k as f32 / n as f32 - 0.5);
                    let ripple = if k % 2 == 0 { 0.43 } else { -0.18 };
                    let width = 6.02 + h * (4.56 + ripple);
                    let len = if panel == 2 {
                        18.2
                    } else {
                        14.55 + 1.67 * a.sin().abs()
                    };
                    vec3(
                        width * a.sin(),
                        -h * len,
                        (3.55 + (3.47 + ripple) * h) * a.cos() - 2.32 * h * h,
                    )
                };
                for (a, b, dye) in [
                    (0., 0.46, INK),
                    (0.46, 0.85, COAL),
                    (0.85, 0.89, BRONZE),
                    (0.89, 1., RUBY),
                ] {
                    self.quad(
                        HEM + panel,
                        [p(i + 1, a), p(i, a), p(i, b), p(i + 1, b)],
                        dye,
                    )
                }
            }
        }
    }
    fn head(&mut self) {
        self.round(
            HEAD,
            &[
                (-0.76, 1.51, 1.64, SOOT),
                (0.95, 2.35, 2.16, SABLE),
                (2.29, 2.86, 2.94, SOOT),
                (4.9, 3.13, 3.11, SOOT),
                (6.17, 2.71, 2.68, LEATHER),
                (7.11, 1.35, 1.66, SOOT),
            ],
        );
        for s in [-1., 1.] {
            let q = |x: f32, y, z| vec3(s * x, y, z);
            // A dark eye slot, sculpted porcelain beak and two bronze cheek hinges.
            self.quad(
                HEAD,
                [
                    q(0., 0.87, 2.67),
                    q(1.52, 1.39, 2.63),
                    q(1.9, 2.9, 3.),
                    q(0., 3.84, 3.91),
                ],
                SILVER,
            );
            self.quad(
                HEAD,
                [
                    q(0., 2.26, 3.62),
                    q(1.37, 2.57, 3.29),
                    q(0.35, 4.26, 3.49),
                    q(0., 4.37, 3.68),
                ],
                BONE,
            );
            self.quad(
                HEAD,
                [
                    q(0.33, 3.46, 3.35),
                    q(2.49, 3.81, 2.67),
                    q(2.13, 4.52, 2.43),
                    q(0., 4.63, 3.36),
                ],
                SOOT,
            );
            self.quad(
                HEAD,
                [
                    q(0.51, 3.76, 3.37),
                    q(1.79, 3.96, 3.08),
                    q(1.98, 4.21, 2.91),
                    q(0.86, 4.06, 3.29),
                ],
                EDGE,
            );
            self.quad(
                HEAD,
                [
                    q(0., 4.06, 3.71),
                    q(2.42, 4.51, 2.61),
                    q(3.52, 5.8, 1.93),
                    q(0., 5.11, 3.41),
                ],
                BRONZE,
            );
            self.quad(
                HEAD,
                [
                    q(1.13, 1.17, 2.84),
                    q(2.53, 0.18, 1.14),
                    q(3.57, 4.74, 0.69),
                    q(2.09, 3.62, 2.89),
                ],
                IRON,
            );
            self.quad(
                HEAD,
                [
                    q(1.29, 1.74, 2.94),
                    q(2.7, 1.61, 1.78),
                    q(3.38, 4.24, 1.21),
                    q(1.83, 3.44, 3.06),
                ],
                STEEL,
            );
            self.quad(
                HEAD,
                [
                    q(1.74, 2.41, 3.01),
                    q(2.9, 2.85, 2.14),
                    q(3.21, 3.97, 1.68),
                    q(1.92, 3.53, 3.09),
                ],
                BRONZE,
            );
            for i in 0..3 {
                let f = i as f32;
                self.quad(
                    HEAD,
                    [
                        q(0.16, 1.65 + f * 0.34, 3.28 + f * 0.18),
                        q(1.02, 1.86 + f * 0.34, 3.19 + f * 0.15),
                        q(1.02, 2.02 + f * 0.34, 3.23 + f * 0.15),
                        q(0.16, 1.81 + f * 0.34, 3.32 + f * 0.18),
                    ],
                    SOOT,
                );
            }
            // Dark fluted nape panels keep a visible face from the back.
            for k in 0..3 {
                let d = 0.84 * k as f32;
                self.quad(
                    HEAD,
                    [
                        q(2.1, 0., d - 2.78),
                        q(3.7, -1.35, d - 2.46),
                        q(3.42, 5.6, d - 2.09),
                        q(2., 5.71, d - 2.39),
                    ],
                    if k == 2 { LEATHER } else { INK },
                );
            }
        }
        // A shallow woven rain brim, broad enough to read in the combat camera.
        let sides = if self.low { 20 } else { 32 };
        let point = |k: usize, h: f32| {
            let a = TAU * k as f32 / sides as f32;
            let radius = 1.47 + 7.44 * h;
            vec3(
                radius * a.sin(),
                9.81 - 4.77 * h + 1.16 * h * h + 0.97 * a.cos() * h,
                0.93 * radius * a.cos() - 0.7,
            )
        };
        for i in 0..sides {
            let st = |k: usize, h: f32| uv(3, k as f32 / sides as f32, h);
            for (a, b) in [(0., 0.46), (0.46, 0.91), (0.91, 1.)] {
                let p = [point(i, b), point(i + 1, b), point(i + 1, a), point(i, a)];
                let n = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::Y);
                self.facet(
                    p.map(|p| knot(HEAD, p)),
                    if a > 0.9 {
                        BRONZE
                    } else {
                        if i % 2 == 0 { SABLE } else { RUST }
                    },
                    [st(i, b), st(i + 1, b), st(i + 1, a), st(i, a)],
                    n,
                    false,
                );
            }
            let low = point(i, 1.) - Vec3::Y * 0.41;
            let high = point(i + 1, 1.) - Vec3::Y * 0.41;
            self.quad(HEAD, [low, high, point(i + 1, 1.), point(i, 1.)], EDGE);
            self.quad(
                HEAD,
                [
                    point(i, 0.19) - Vec3::Y * 0.59,
                    point(i + 1, 0.19) - Vec3::Y * 0.59,
                    high,
                    low,
                ],
                SOOT,
            );
            if !self.low && i % 2 == 0 {
                let a = point(i, 0.) + Vec3::Y * 0.11;
                let b = point(i, 0.47) + Vec3::Y * 0.13;
                let c = point(i, 1.) + Vec3::Y * 0.15;
                let axis = (point(i + 1, 1.) - point(i, 1.)).normalize() * 0.1;
                self.quad(HEAD, [a - axis, b - axis, b + axis, a + axis], BRONZE);
                self.quad(HEAD, [b - axis, c - axis, c + axis, b + axis], BRONZE);
            }
        }
        self.shell(
            HEAD,
            &[
                (9., 2.37, 2., SOOT),
                (9.53, 2.15, 1.94, BRONZE),
                (10.1, 1.61, 1.43, EDGE),
                (10.31, 1.18, 1.1, RUBY),
                (11.25, 0.31, 0.21, BRONZE),
            ],
            if self.low { 8 } else { 14 },
            |p, _| p - Vec3::Z * 0.67,
        );
    }
    fn limb(&mut self, i: usize) {
        let s = if i == 0 { -1. } else { 1. };
        let arm = ARM + i * 3;
        let leg = LEG + i * 3;
        let n = if self.low { 7 } else { 12 };
        self.round(
            leg,
            &[
                (-14.16, 0.25, 0.25, SOOT),
                (-13.3, 1.7, 1.72, INK),
                (-12.25, 2.11, 2.09, SOOT),
                (-9.4, 2.59, 2.61, INK),
                (-5.9, 3.08, 3.18, INK),
                (-2.15, 3.24, 3.22, SOOT),
                (0.92, 2.27, 2.81, COAL),
            ],
        );
        // Five overlapping raised plates are bound to the thigh; the long
        // independent skirt panels behind them move with delayed weight.
        for layer in 0..if self.low { 3 } else { 5 } {
            let dl = if self.low { 2.87 } else { 1.82 };
            let y = -1. - layer as f32 * dl;
            for k in 0..4 {
                let panel = |v: f32, f: f32| {
                    let a = (k as f32 + v - 2.) * 0.53;
                    vec3(
                        (3.33 + f * 0.31) * a.sin(),
                        y - f * dl - 0.47 * a.cos(),
                        (3.6 + f * 0.32) * a.cos(),
                    )
                };
                for (from, to, dye) in [
                    (0., 0.79, if k % 2 == 0 { 0x333e4c } else { IRON }),
                    (0.79, 1., if layer == 0 { EDGE } else { STEEL }),
                ] {
                    self.quad(
                        leg,
                        [
                            panel(0., to),
                            panel(0.98, to),
                            panel(0.98, from),
                            panel(0., from),
                        ],
                        dye,
                    )
                }
            }
        }
        self.round(
            leg + 1,
            &[
                (-11.93, 1.44, 1.47, SOOT),
                (-9.27, 1.56, 1.68, LEATHER),
                (-8.69, 1.79, 1.84, BRONZE),
                (-8.23, 1.76, 1.89, INK),
                (-4.61, 2.28, 2.3, IRON),
                (-2.54, 2.11, 2.22, STEEL),
                (-1.92, 2.05, 2.21, INK),
                (0.48, 2.22, 2.35, INK),
                (1.43, 1.79, 1.87, SOOT),
                (2.07, 0.18, 0.18, SOOT),
            ],
        );
        self.clasp(leg + 1, vec3(0., -0.54, 2.21), 1.71);
        self.quad(
            leg + 1,
            [
                vec3(0., -8.1, 1.95),
                vec3(0.51, -4.5, 2.52),
                vec3(0., -1.43, 2.61),
                vec3(-0.52, -4.52, 2.52),
            ],
            STEEL,
        );
        // Bronze lacings over each greave.
        self.quad(
            leg + 1,
            [
                vec3(-1.51, -6.79, 1.67),
                vec3(1.59, -5.33, 1.91),
                vec3(1.6, -5., 1.96),
                vec3(-1.51, -6.32, 1.73),
            ],
            BRONZE,
        );
        if !self.low {
            self.clasp(arm, vec3(s * 1.15, -1.12, 3.15), 1.34);
            for v in [-1_f32, 1.] {
                let q = |x, y, z| vec3(v * x + s * 1.15, y, z);
                self.quad(
                    arm,
                    [
                        q(0., -0.09, 3.79),
                        q(2.55, 0.46, 3.09),
                        q(1.66, 1.04, 3.33),
                        q(0., 0.45, 3.86),
                    ],
                    EDGE,
                );
                self.quad(
                    arm,
                    [
                        q(0., -3.88, 3.32),
                        q(1.7, -2.46, 3.22),
                        q(1.42, -2.09, 3.38),
                        q(0., -2.94, 3.41),
                    ],
                    BRONZE,
                );
            }
        }
        self.shell(
            leg + 2,
            &[
                (-1.88, 1.96, 3.29, SOOT),
                (-1.44, 2.07, 3.45, SABLE),
                (-1.04, 2.04, 3.43, LEATHER),
                (0.29, 1.87, 2.91, SOOT),
                (1.41, 1.62, 1.89, LEATHER),
                (2.03, 1.47, 1.56, SOOT),
            ],
            n,
            |mut p, _| {
                p.z += (1.28 - p.y * 0.67).max(0.);
                p
            },
        );
        self.round(
            arm,
            &[
                (-8.32, 1.76, 1.74, COAL),
                (-6.41, 2.62, 2.61, RUBY),
                (-4., 2.36, 2.64, VERMILION),
                (-1.91, 2.29, 2.42, COAL),
                (1.12, 2.68, 2.76, INK),
            ],
        );
        // Flared swept pauldrons, raised outside edge and two steps of trim.
        self.shell(
            arm,
            &[
                (-4.85, 3.32, 3., STEEL),
                (-4.51, 3.31, 2.98, INK),
                (-2.77, 3.04, 2.84, IRON),
                (-2.49, 3.54, 3.36, BRONZE),
                (-2.11, 3.51, 3.28, STEEL),
                (-0.51, 3.14, 3.16, INK),
                (0., 3.92, 3.87, EDGE),
                (0.48, 3.89, 3.83, IRON),
                (1.49, 3.21, 3.3, STEEL),
                (2.81, 1.96, 2.15, INK),
                (3.04, 0.06, 0.06, SOOT),
            ],
            n,
            |mut p, _| {
                let outer = (s * p.x).max(0.) * 0.33;
                p.y += outer * outer * 1.26;
                p.x += s * outer * 0.79;
                p
            },
        );
        self.round(
            arm + 1,
            &[
                (-7.28, 1.39, 1.51, SOOT),
                (-6.79, 1.72, 1.78, BRONZE),
                (-6.11, 1.81, 1.94, STEEL),
                (-5.82, 1.86, 2.01, INK),
                (-2.83, 2.27, 2.28, IRON),
                (-2.16, 2.21, 2.16, EDGE),
                (-1.57, 2.19, 2.12, SABLE),
                (0.15, 1.86, 1.89, COAL),
                (1.38, 0.08, 0.08, SOOT),
            ],
        );
        self.round(
            arm + 2,
            &[
                (-1.58, 0.49, 0.53, LEATHER),
                (-1.21, 1.59, 1.48, SOOT),
                (0.64, 1.74, 1.57, SABLE),
                (1.54, 1.25, 1.27, LEATHER),
                (1.97, 0.56, 0.68, SOOT),
            ],
        );
        for k in 0..3 {
            let a = -0.82 + 0.69 * k as f32;
            self.quad(
                arm + 2,
                [
                    vec3(-1.13, a, 1.37),
                    vec3(1.28, a, 1.38),
                    vec3(1.21, a + 0.32, 1.51),
                    vec3(-1.03, a + 0.32, 1.49),
                ],
                STEEL,
            );
        }
    }
    fn scarf(&mut self, i: usize) {
        let start = SCARF + i * LINKS;
        let len = if i == 0 { 5.41 } else { 4.13 };
        for j in 0..LINKS - 1 {
            let span = |k: usize, u: f32| {
                let w = if k == LINKS - 1 { 1.43 } else { 2.04 };
                knot(
                    start + k,
                    vec3(
                        u * w,
                        if k == LINKS - 1 { 1.72 * u } else { 0. },
                        0.21 * (u * PI).cos(),
                    ),
                )
            };
            for (a, b, dye) in [
                (-1., -0.82, BRONZE),
                (-0.82, 0.18, RUBY),
                (0.18, 0.85, VERMILION),
                (0.85, 1., SILK),
            ] {
                let top = j as f32 * len / 24.;
                self.facet(
                    [span(j, a), span(j + 1, a), span(j + 1, b), span(j, b)],
                    dye,
                    [
                        uv(1, 0., top),
                        uv(1, 0., top + 0.17),
                        uv(1, 1., top + 0.17),
                        uv(1, 1., top),
                    ],
                    Vec3::Z,
                    false,
                );
            }
        }
    }
    fn fan(&mut self, i: usize) {
        let start = FAN + i * (PLEATS + 1);
        for j in 0..=PLEATS {
            let side = j == 0 || j == PLEATS;
            let w = if side { 0.36 } else { 0.095 };
            let z = if j % 2 == 0 { 0.43 } else { -0.43 };
            let diameter = if i == 0 { 16.7 } else { 15.72 };
            let point = |x, y, d: f32| vec3(x, y, d * z);
            let joint = start + j;
            self.quad(
                joint,
                [
                    point(-w, -1., 0.),
                    point(w, -1., 0.),
                    point(w, diameter + 0.36, 1.),
                    point(-w, diameter + 0.36, 1.),
                ],
                if side { BRONZE } else { SABLE },
            );
            if j == PLEATS {
                continue;
            }
            let vert = |k: usize, y: f32| {
                knot(
                    start + k,
                    vec3(0., y, if k % 2 == 0 { 0.34 } else { -0.34 }),
                )
            };
            let u = j as f32 / PLEATS as f32;
            let v = (j + 1) as f32 / PLEATS as f32;
            for (lo, hi, c, rim) in [
                (
                    5.1,
                    diameter - 0.74,
                    if j % 2 == 0 { 0xffeee2 } else { 0xd5ccc2 },
                    false,
                ),
                (diameter - 0.74, diameter + 0.03, EDGE, true),
            ] {
                let coords = if rim {
                    [uv(0, 0.3, 0.3); 4]
                } else {
                    [uv(2, u, 0.), uv(2, v, 0.), uv(2, v, 1.), uv(2, u, 1.)]
                };
                self.facet(
                    [vert(j, lo), vert(j + 1, lo), vert(j + 1, hi), vert(j, hi)],
                    c,
                    coords,
                    vec3(if j % 2 == 0 { 0.27 } else { -0.27 }, 0., 1.).normalize(),
                    rim,
                );
            }
        }
    }
}
type Skeleton = [Mat4; COUNT];
fn mount(at: Vec3, q: Quat) -> Mat4 {
    Mat4::from_rotation_translation(q, at)
}
// Two equal-length links with a pole maintained in the torso's local
// half-plane. End transforms serve as the anchors of the fans and shoes.
fn chain(root: Vec3, target: Vec3, pole: Vec3, len: f32) -> [Mat4; 3] {
    let ray = target - root;
    let reach = ray.length().clamp(0.08, 2. * len - 0.01);
    let axis = ray.normalize_or(Vec3::NEG_Y);
    let off = (pole - axis * axis.dot(pole)).normalize_or(Vec3::Z);
    let joint = root + axis * (reach * 0.5) + off * (len * len - 0.25 * reach * reach).sqrt();
    let end = root + axis * reach;
    let angle = |v: Vec3| Quat::from_rotation_arc(Vec3::NEG_Y, v.normalize_or(Vec3::Z));
    [
        mount(root, angle(joint - root)),
        mount(joint, angle(end - joint)),
        Mat4::from_translation(end),
    ]
}
#[derive(Default, Clone, Copy)]
struct Cue {
    wind: f32,
    snap: f32,
    follow: f32,
    broken: f32,
    glint: f32,
    focused: bool,
}
impl Cue {
    fn charge(left: f32, total: f32, focused: bool) -> Self {
        let progress = 1. - left / total.max(1.);
        Self {
            wind: ease(progress / 0.66),
            snap: ease((3.1 - left) / 3.2),
            glint: ease(progress / 0.29) * (0.52 + 0.48 * ease((6.2 - left) / 1.8)),
            focused,
            ..Self::default()
        }
    }
    fn recover(age: f32, focused: bool) -> Self {
        Self {
            wind: 1. - ease((age - 0.22) / 0.59),
            snap: 1.,
            follow: ease(age / 0.26),
            glint: 1. - ease(age / 0.2),
            focused,
            ..Self::default()
        }
    }
    fn stagger(left: f32) -> Self {
        let age = SILK_STAGGER as f32 - left;
        let mut c = Self::recover(age * TICK, false);
        c.broken = (0.27 + 0.73 * ease(age / 4.6)) * ease(left / 7.5);
        c.glint = 0.;
        c
    }
}
#[derive(Default)]
struct Clock {
    last: Option<(u8, f64, bool)>,
    recovery: Option<(f64, bool)>,
    dazed: Option<(u8, f64, bool)>,
}
impl Clock {
    fn sample(&mut self, run: &SilkView, now: f64) -> Cue {
        let delta = |stamp| ((now - stamp) as f32 / TICK).clamp(0., 0.99);
        if run.stagger_ticks > 0 {
            // Retain the attack hand on a parry even after the server
            // has cleared its warning. Do not replay the other technique.
            let focus = self
                .last
                .map(|(_, _, f)| f)
                .or_else(|| self.recovery.map(|(_, f)| f))
                .or_else(|| self.dazed.map(|(_, _, f)| f))
                .unwrap_or(false);
            self.last = None;
            self.recovery = None;
            let first = self
                .dazed
                .filter(|(ticks, _, _)| *ticks == run.stagger_ticks)
                .map_or(now, |(_, t, _)| t);
            self.dazed = Some((run.stagger_ticks, first, focus));
            let mut out = Cue::stagger(run.stagger_ticks as f32 - delta(first));
            out.focused = focus;
            return out;
        }
        self.dazed = None;
        if let Some(w) = run.warning {
            let focused = w.target.is_some();
            let first = self
                .last
                .filter(|(ticks, _, f)| *ticks == w.ticks && *f == focused)
                .map_or(now, |(_, t, _)| t);
            self.last = Some((w.ticks, first, focused));
            self.recovery = None;
            return Cue::charge(w.ticks as f32 - delta(first), w.initial as f32, focused);
        }
        if let Some((left, seen, focused)) = self.last.take()
            && left <= 6
            && now - seen < 0.4
        {
            self.recovery = Some((now, focused));
        }
        if let Some((when, focused)) = self.recovery {
            if now - when < 0.84 {
                return Cue::recover((now - when) as f32, focused);
            }
            self.recovery = None;
        }
        Cue::default()
    }
}
fn rig(t: f32, c: Cue, hurt: f32) -> Skeleton {
    let yaw = Quat::from_rotation_y;
    let tilt = Quat::from_rotation_x;
    let roll = Quat::from_rotation_z;
    let breath = (t * 1.74).sin();
    let mut m = [Mat4::IDENTITY; COUNT];
    let lift = c.wind * (1. - c.snap) * (1. - c.broken);
    let clap = c.wind * c.snap * (1. - c.broken);
    let stagger = c.broken;
    let flinch = hurt * (1. - c.wind * 0.76) * (1. - stagger);
    let focus = if c.focused { 1. } else { 0. };
    let dip = lift * 1.82 + clap * 4.91 + stagger * 11.31 + 0.79 * flinch;
    let twist = -0.24 + 0.048 * breath - (0.27 + 0.35 * focus) * lift
        + (0.49 + 0.43 * focus) * clap
        + 0.31 * stagger;
    let hips = vec3(
        -lift * 1.28 + 1.82 * clap + 1.61 * stagger,
        24.28 + breath * 0.21 - dip,
        -2.37 * lift + 3.62 * clap - 1.81 * stagger,
    );
    let lean =
        0.051 - 0.16 * lift + (0.28 + 0.13 * c.follow) * clap + 0.65 * stagger - 0.23 * flinch;
    let turn = yaw(twist) * tilt(lean) * roll(0.13 * lift - 0.12 * clap + 0.17 * stagger);
    m[WAIST] = mount(hips, yaw(twist * 0.44));
    m[CHEST] = mount(hips, turn);
    let neck = hips + turn * vec3(0., 14.17, 0.14);
    m[HEAD] = mount(
        neck,
        yaw(twist * 0.18 + 0.045 * (t * 0.78).sin())
            * tilt(0.084 + lean * 0.61 + 0.33 * stagger - 0.14 * lift)
            * roll(0.09 * lift - 0.14 * stagger),
    );
    m[HEM + 2] = mount(
        hips,
        yaw(twist * 0.44) * tilt(0.16 + 0.054 * breath + 0.42 * clap + 0.91 * stagger),
    );
    for i in 0..2 {
        let s = if i == 0 { -1. } else { 1. };
        // The back knee folds first when parried; both soles remain in contact.
        let hip = hips + yaw(twist * 0.44) * vec3(s * 3.25, 0., 0.);
        let foot = vec3(s * 5.43, 1.89, s * 4.81);
        let k = LEG + i * 3;
        let pole = vec3(s * (0.42 + 0.19 * stagger), -0.26 * stagger, 1.);
        m[k..k + 3].copy_from_slice(&chain(hip, foot, pole, 12.88));
        m[k + 2] = mount(foot, yaw(s * 0.27));
        m[HEM + i] = mount(
            hips,
            yaw(twist * 0.38)
                * roll(s * (0.093 + 0.15 * clap + 0.85 * stagger))
                * tilt(0.07 + 0.15 * lift),
        );
        let shoulder = hips + turn * vec3(6.49 * s, 11.4, 0.);
        let ready = if i == 0 {
            vec3(-8.78, 4.37, 9.04)
        } else {
            vec3(5.74, 7.82, 10.02)
        };
        let high = if c.focused {
            if i == 0 {
                vec3(-12.12, 21.1, 4.4)
            } else {
                vec3(0.67, 5.2, 10.53)
            }
        } else {
            vec3(s * 16.1, 13.9 - s * 1.68, 4.14)
        };
        let low = if c.focused {
            if i == 0 {
                vec3(2.78 + 3.6 * c.follow, 4.6, 14.5)
            } else {
                vec3(14., 7.51, -3.)
            }
        } else {
            vec3(
                s * (1.17 + 3.5 * c.follow),
                8.8 - 3.6 * s - 2.54 * c.follow,
                15.8,
            )
        };
        let broken = vec3(s * 11.1, 1.93 + 2.1 * s, 12.7 - 3.31 * s);
        let target = hips
            + (ready + vec3(0., breath * 0.57, -0.31 * flinch))
                .lerp(high.lerp(low, c.snap), c.wind)
                .lerp(broken, stagger);
        let a = ARM + i * 3;
        m[a..a + 3].copy_from_slice(&chain(shoulder, target, vec3(s * 0.71, -1., -0.77), 8.15));
        let hand = m[a + 2].w_axis.truncate();
        let anchor = hand + vec3(0., 0., 1.14);
        let idle_angle = if i == 0 { 0.95 } else { 0.54 };
        let sweep = if c.focused {
            if i == 0 {
                0.47 - 1.98 * c.snap - 0.36 * c.follow
            } else {
                -0.48 + 2.36 * c.snap
            }
        } else {
            0.76 - 2.1 * c.snap - 0.55 * c.follow
        };
        let direction = idle_angle + (sweep - idle_angle) * c.wind;
        let direction = direction * (1. - stagger) + 1.89 * stagger;
        let open = if c.focused && i == 1 { 0.11 } else { 1. };
        let spread = (if i == 0 { 0.23 } else { 0.49 }) * (1. - c.wind)
            + open * (1.19 * lift + 0.41 * clap)
            + 0.12 * stagger;
        let q = yaw(s * (0.19 + 0.13 * lift - 0.36 * clap))
            * tilt(0.18 + 0.13 * clap)
            * roll(-s * direction);
        for j in 0..=PLEATS {
            let angle = (j as f32 * 2. / PLEATS as f32 - 1.) * spread;
            m[FAN + i * (PLEATS + 1) + j] = mount(anchor, q * roll(-angle));
        }
        // A pair of asymmetrical silk tails, driven by delayed shoulder
        // movement. Adjacent cloth sections share their attachment points.
        let mut start = hips + turn * vec3(s * 2.85, 13.46, -2.82);
        let len = if i == 0 { 5.41 } else { 4.13 };
        for j in 0..LINKS {
            let f = j as f32;
            let phase = t * 3.14 - f * 0.76 + 1.34 * s;
            let arch =
                (0.46 + 0.48 * clap + 0.38 * lift + 0.125 * phase.cos() - f * 0.118).max(0.02);
            let sweep = s
                * (0.74 + 0.45 * clap + 0.29 * lift + 0.27 * phase.sin() - f * 0.042
                    + 0.27 * stagger);
            let frame = yaw(twist * (1. - 0.17 * f)) * tilt(arch) * roll(sweep);
            m[SCARF + i * LINKS + j] = mount(start, frame);
            start += frame * vec3(0., -len, 0.);
        }
    }
    m
}
pub struct Defender {
    batches: Vec<Batch>,
    clock: Clock,
    look: Option<(f32, f64)>,
}
impl Defender {
    pub fn new(low: bool) -> Self {
        let n = if low { 256 } else { 512 };
        let tx = Texture2D::from_rgba8(n, n, &pixels(n as usize));
        super::mipmap(&tx, false);
        let mut batches = Atelier::create(low).batches;
        for b in &mut batches {
            b.mesh.texture = Some(tx.clone());
        }
        Self {
            batches,
            clock: Clock::default(),
            look: None,
        }
    }
    pub fn draw(&mut self, at: Point, facing: Point, run: &SilkView) {
        let now = get_time();
        let c = self.clock.sample(run, now);
        let desired = facing.x.atan2(facing.z);
        let mut heading = desired;
        if let Some((old, last)) = self.look
            && now - last < 0.45
        {
            let diff = desired - old;
            let turn = if run.warning.is_some() { 12. } else { 6. };
            heading =
                old + diff.sin().atan2(diff.cos()) * (((now - last) as f32 * turn).clamp(0., 1.));
        }
        self.look = Some((heading, now));
        let root = Mat4::from_scale_rotation_translation(
            Vec3::splat(1.045),
            Quat::from_rotation_y(heading),
            super::pos(at, 0.9),
        );
        let bones = rig(
            (now % 3600.) as f32,
            c,
            (run.hit_ticks as f32 / SILK_HIT_TICKS as f32).min(1.),
        )
        .map(|b| root * b);
        let glint = if c.focused { 0xff9ee7 } else { SUN };
        for b in &mut self.batches {
            for (v, bind) in b.mesh.vertices.iter_mut().zip(&b.bind) {
                let mat = bones[bind.point.joint];
                v.position = mat.transform_point3(bind.point.p);
                let n = mat.transform_vector3(bind.normal);
                v.normal = n.extend(0.);
                let active = !c.focused || bind.point.joint < FAN + PLEATS + 1;
                if bind.fan_y > 0. {
                    v.uv.y = bind.fan_y
                        + if active && c.focused && c.wind > 0.05 {
                            0.25
                        } else {
                            0.
                        };
                    if active {
                        v.normal = n
                            .lerp(vec3(-0.617, 0.473, -0.629), 0.83 * c.glint)
                            .extend(0.);
                    }
                }
                if bind.edge {
                    let strength = if active { c.glint } else { 0. };
                    v.color = rgb(tint(EDGE, glint, strength));
                    v.normal = n.lerp(vec3(-0.617, 0.473, -0.629), strength).extend(0.);
                }
            }
            draw_mesh(&b.mesh)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn silk_model_tiers_are_bounded_and_grounded() {
        for low in [true, false] {
            let sculpture = Atelier::create(low);
            let tris = sculpture
                .batches
                .iter()
                .map(|b| b.mesh.indices.len() / 3)
                .sum::<usize>();
            println!(
                "Custodian low={low} {} batches, {tris} triangles, {COUNT} transforms",
                sculpture.batches.len()
            );
            assert!(tris <= if low { 3600 } else { 6000 });
            assert!(sculpture.batches.len() <= if low { 3 } else { 5 });
            let mut low_vertex = (f32::MAX, 0, 0);
            for b in &sculpture.batches {
                assert_eq!(b.bind.len(), b.mesh.vertices.len());
                assert!(b.mesh.indices.len() <= 3600);
                assert!(b.mesh.indices.iter().all(|&i| (i as usize) < b.bind.len()));
                assert!(
                    b.bind
                        .iter()
                        .all(|v| v.normal.is_finite() && v.point.joint < COUNT)
                );
                for i in 0..=32 {
                    let t = i as f32 / 32.;
                    for c in [
                        Cue::charge(26. * t, 26., false),
                        Cue::charge(19. * t, 19., true),
                        Cue::stagger(22. * t),
                        Cue::recover(t, false),
                        Cue::recover(t, true),
                    ] {
                        let pose = rig(12. * t, c, 0.41);
                        for v in &b.bind {
                            let p = pose[v.point.joint].transform_point3(v.point.p);
                            assert!(p.is_finite() && p.length() < 78.);
                            if p.y < low_vertex.0 {
                                low_vertex = (p.y, v.point.joint, i)
                            }
                        }
                    }
                }
            }
            println!("lowest {:?}", low_vertex);
            assert!(low_vertex.0 >= -0.02, "below floor {low_vertex:?}");
        }
    }
    #[test]
    fn silk_focus_and_wave_tiles_remain_distinguishable() {
        let tex = pixels(256);
        assert_eq!(tex.len(), 256 * 256 * 4);
        let mut different = 0;
        for y in 129..190 {
            for x in 4..124 {
                let b = (256 * y + x) * 4;
                if tex[b + 64 * 256 * 4 + 2] > tex[b + 2].saturating_add(25) {
                    different += 1;
                }
            }
        }
        assert!(different > 2500);
    }

    #[test]
    fn silk_wave_and_focus_have_distinct_shapes() {
        let wave = rig(1., Cue::charge(5., 26., false), 0.);
        let slash = rig(1., Cue::charge(5., 19., true), 0.);
        let aperture = |p: &Skeleton, k: usize| {
            let first = FAN + k * (PLEATS + 1);
            let end = Vec3::Y * 16.;
            p[first]
                .transform_point3(end)
                .distance(p[first + PLEATS].transform_point3(end))
        };
        assert!(aperture(&wave, 0) > 27. && aperture(&wave, 1) > 27.);
        assert!(aperture(&slash, 0) > 27. && aperture(&slash, 1) < 6.);
        let dazed = rig(1., Cue::stagger(15.), 0.);
        assert!(dazed[HEAD].w_axis.y + 10. < wave[HEAD].w_axis.y);
        for j in [LEG + 2, LEG + 5] {
            let p = wave[j].w_axis.truncate();
            assert!(p.distance(dazed[j].w_axis.truncate()) < 0.001);
            assert!(p.distance(slash[j].w_axis.truncate()) < 0.001);
        }
    }
}
