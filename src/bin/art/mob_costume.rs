//! Reed Bridge patrol. Each role has a separate head sculpt, costume pattern,
//! held object and movement phrase; no pose or cooldown is written to World.
use super::{Pose, ReedSockets};
use RaiderRole::{Cutter, Lancer, Sapper};
use lantern_vale::world::{Effect, RaiderRole, Telegraph};
use macroquad::prelude::*;
use std::f32::consts::TAU;
#[path = "reed_kit.rs"]
mod kit;
#[path = "reed_rig.rs"]
mod rig;

const HIP: usize = 0;
const CHEST: usize = 1;
const HEAD: usize = 2;
const TAIL: usize = 3;
const LEG: usize = 4;
const ARM: usize = 10;
const PROP: usize = 16;
const STREAMER: usize = 17;
const BONE_COUNT: usize = STREAMER + 1;
type Bones = [Mat4; BONE_COUNT];
const ROLES: [RaiderRole; 3] = [Cutter, Lancer, Sapper];
const HIDE: u32 = 0x664133;
const THREAD: u32 = 0xc4ab79;
const BRASS: u32 = 0xb48a53;
const COAL: u32 = 0x383133;
const METAL: u32 = 0x66717d;
const INK: u32 = 0x303945;
const LIGHT: u32 = 0xdce2de;
const RED: u32 = 0xa33b27;
const WOOD: u32 = 0x935735;
const COAL_GLOW: u32 = 0xff923a;

struct Bind {
    pivot: usize,
    p: Vec3,
    n: Vec3,
}
struct Batch {
    bind: Vec<Bind>,
    mesh: Mesh,
    face: bool,
}
impl Batch {
    fn new(face: bool) -> Self {
        Self {
            bind: Vec::new(),
            mesh: Mesh {
                vertices: Vec::new(),
                indices: Vec::new(),
                texture: None,
            },
            face,
        }
    }
    fn vertex(&mut self, pivot: usize, p: Vec3, n: Vec3, uv: Vec2, color: [u8; 4], material: f32) {
        self.bind.push(Bind { pivot, p, n });
        self.mesh.vertices.push(Vertex {
            position: p,
            normal: n.extend(material),
            color,
            uv,
        });
    }
    fn deform(&mut self, m: &Bones, light: f32) {
        for (b, v) in self.bind.iter().zip(&mut self.mesh.vertices) {
            let t = &m[b.pivot];
            v.position = t.transform_point3(b.p);
            v.color[3] = 255;
            v.normal = t.transform_vector3(b.n).extend(v.normal.w);
            if v.normal.w == -6. {
                v.color = [
                    (156. + 99. * light) as u8,
                    (54. + 135. * light) as u8,
                    (26. + 65. * light) as u8,
                    255,
                ];
            }
        }
    }
}
struct Data<'a>(&'a [u8]);
impl Data<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (a, b) = self.0.split_at(N);
        self.0 = b;
        a.try_into().unwrap()
    }
    fn word(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }
    fn head(&mut self, role: RaiderRole, low: bool) -> Vec<Batch> {
        let mut batches = Vec::new();
        for _ in 0..self.word() {
            let kind = self.word();
            let (color, tag) = match kind {
                0 => ([245, 217, 194, 255], -14.),
                1 => ([108, 98, 94, 255], -33.),
                2 => ([238, 232, 224, 255], 0.),
                3 => ([71, 56, 45, 255], -33.),
                _ => ([126, 111, 101, 255], -33.),
            };
            for lod in [false, true] {
                let n = self.word() as usize;
                let len = self.word() as usize;
                if low != lod || len == 0 {
                    self.0 = &self.0[n * 13 + len * 2..];
                    continue;
                }
                let verts = (0..n)
                    .map(|_| {
                        let p = Vec3::from_array(std::array::from_fn(|_| {
                            i16::from_le_bytes(self.take()) as f32 / 1024.
                        })) * 1.09;
                        let norm = Vec3::from_array(self.take::<3>().map(|b| b as f32 / 127. - 1.))
                            .normalize_or_zero();
                        let uv = vec2(self.word() as f32, self.word() as f32) / 65535.;
                        (p, norm, uv)
                    })
                    .collect::<Vec<_>>();
                let mut remap = vec![u16::MAX; n];
                for _ in 0..len {
                    if batches
                        .last()
                        .is_none_or(|b: &Batch| b.mesh.indices.len() >= 3600)
                    {
                        batches.push(Batch::new(true));
                        remap.fill(u16::MAX);
                    }
                    let b = batches.last_mut().unwrap();
                    let i = self.word() as usize;
                    if remap[i] == u16::MAX {
                        let (p, norm, uv) = verts[i];
                        remap[i] = b.bind.len() as u16;
                        // Baked local occlusion under the straw brim, orbital crease
                        // and facial hair. Alpha whiskers alone vanish at travel zoom.
                        let mut tint: [u8; 4] = color;
                        if kind == 0 {
                            let band = |distance: f32| 1. - distance.abs().min(1.);
                            let front = ((p.z - 0.43) * 1.04).clamp(0., 1.);
                            let eyes = band((p.x.abs() - 0.74) * 1.52) * band((p.y - 0.06) * 2.85);
                            let beard = band((p.y + 1.04) * 5.2) * band(p.x * 0.98)
                                + ((-p.y - 1.21 + 0.41 * p.x.abs()) * 2.15).clamp(0., 1.);
                            let chin = match role {
                                Cutter => 0.25,
                                Lancer => 0.68,
                                Sapper => 0.,
                            };
                            let brim = if role == Cutter {
                                0.32 * ((p.y + 1.25) * 0.92).clamp(0., 1.)
                            } else {
                                0.
                            };
                            let shade = 1. - brim - front * (0.21 * eyes + chin * beard.min(1.));
                            for c in &mut tint[..3] {
                                *c = (*c as f32 * shade.max(0.2)) as u8;
                            }
                        }
                        b.vertex(HEAD, p, norm, uv, tint, tag);
                    }
                    b.mesh.indices.push(remap[i]);
                }
            }
        }
        batches
    }
}

// Sample neutral fibre, twill, hammered metal and grain from the bundled kit.
// Dye is applied per panel, not a single overall tint on the character.
fn cloth(low: bool) -> Texture2D {
    let mut image = Image::from_file_with_format(
        include_bytes!("../../../assets/courier-kit.jpg"),
        Some(ImageFormat::Jpeg),
    )
    .unwrap();
    let w = image.width as usize;
    for (i, p) in image.bytes.chunks_exact_mut(4).enumerate() {
        let t = usize::from(i % w >= w / 2) + 2 * usize::from(i / w >= image.height as usize / 2);
        let grain = ((p[0] as f32 + 2. * p[1] as f32 + p[2] as f32) * 0.25
            - [42., 162., 41., 72.][t])
            * 1.97;
        p[..3].fill((221. + grain).clamp(88., 255.) as u8);
    }
    super::courier::texture(image, low)
}
type Ring = (f32, f32, f32);
struct Pattern {
    low: bool,
    joint: usize,
    parts: Vec<Batch>,
}
impl Pattern {
    fn panel(&mut self, p: [Vec3; 4], normals: Option<[Vec3; 4]>, color: u32) {
        if self
            .parts
            .last()
            .is_none_or(|b| b.face || b.mesh.indices.len() >= 3600)
        {
            self.parts.push(Batch::new(false));
        }
        let b = self.parts.last_mut().unwrap();
        let index = b.bind.len() as u16;
        let normals =
            normals.unwrap_or_else(|| [(p[1] - p[0]).cross(p[3] - p[0]).normalize_or(Vec3::Z); 4]);
        let (tile, tag) = match color {
            BRASS => (3, -27.),
            METAL | LIGHT => (3, -29.),
            HIDE | COAL => (0, -32.),
            WOOD => (0, -28.),
            THREAD => (1, -31.),
            COAL_GLOW => (1, -6.),
            _ => (2, -31.),
        };
        let start = vec2((tile % 2) as f32, (tile / 2) as f32) * 0.5;
        let span = vec2(p[1].distance(p[0]), p[3].distance(p[0]))
            .clamp(Vec2::splat(0.77), Vec2::splat(7.1))
            * 0.061;
        let centre = p[0] + p[2];
        let grain = (centre.x * 3.4 + centre.y * 1.74 + centre.z).sin();
        let base = start
            + Vec2::splat(0.012)
            + (Vec2::splat(0.47) - span) * vec2(grain * 0.49 + 0.5, 0.5 + 0.48 * centre.y.sin());
        for (i, uv) in [Vec2::Y, Vec2::ONE, Vec2::X, Vec2::ZERO]
            .into_iter()
            .enumerate()
        {
            // Fine ambient folds under the collar and waist, boots darkened
            // against wet ground. Retain wide highlights on exposed rims.
            let y = p[i].y;
            let recess = match self.joint {
                CHEST => {
                    (1. - ((y - 9.36) / 2.0).abs()).max(0.) * 0.23
                        + (1. - ((y - 2.25) / 2.0).abs()).max(0.) * 0.29
                }
                TAIL => ((y + 5.) * 0.064).clamp(0., 0.32),
                k if k == LEG + 2 || k == LEG + 5 => ((-y - 0.3) * 0.41).clamp(0., 0.51),
                _ => 0.,
            };
            let shade = (1.045 + 0.059 * grain - uv.y * 0.13) * (1. - recess);
            let ch = |x: u8| (x as f32 * shade) as u8;
            let [_, r, g, bl] = color.to_be_bytes();
            b.vertex(
                self.joint,
                p[i],
                normals[i],
                base + uv * span,
                [ch(r), ch(g), ch(bl), 255],
                tag,
            );
        }
        b.mesh.indices.extend([0, 1, 2, 0, 2, 3].map(|i| index + i));
    }
    fn quad(&mut self, p: [Vec3; 4], color: u32) {
        self.panel(p, None, color)
    }
    fn surface(
        &mut self,
        levels: &[Ring],
        sides: usize,
        color: u32,
        warp: impl Fn(Vec3, f32) -> Vec3,
    ) {
        let pos = |i: usize, (y, rx, rz): Ring| {
            let a = (i % sides) as f32 * TAU / sides as f32;
            warp(vec3(a.sin() * rx, y, a.cos() * rz), a)
        };
        for pair in levels.windows(2) {
            let row = |i| {
                let point = pos(i, pair[0]);
                let top = pos(i, pair[1]);
                let normal = (pos(i + 1, pair[0]) - pos(i + sides - 1, pair[0]))
                    .cross(top - point)
                    .normalize_or(Vec3::Y);
                (point, top, normal)
            };
            for i in 0..sides {
                let (a, b, n) = row(i);
                let (c, d, m) = row(i + 1);
                self.panel([a, c, d, b], Some([n, m, m, n]), color);
            }
        }
    }
    fn sew(&mut self, at: Vec3, levels: &[Ring], color: u32) {
        self.surface(levels, if self.low { 7 } else { 12 }, color, |p, _| p + at);
    }
    fn band(&mut self, y: f32, h: f32, x: f32, z: f32, color: u32) {
        self.sew(Vec3::ZERO, &[(y, x, z), (y + h, x, z)], color);
    }
    fn stitch(&mut self, from: Vec3, to: Vec3, width: f32, color: u32) {
        let side = (to - from).cross(Vec3::Z).normalize_or(Vec3::X) * width;
        self.quad([from + side, to + side, to - side, from - side], color);
    }
    fn torso(&mut self, role: RaiderRole) {
        let (coat, lining) = match role {
            Cutter => (0x334756, 0xa68a62),
            Lancer => (0x584037, 0xa0603e),
            Sapper => (0x24544f, 0x987542),
        };
        let o = Vec3::ZERO;
        self.joint = CHEST;
        self.surface(
            &[
                (-1.45, 4.4, 3.17),
                (2.65, 3.98, 2.93),
                (6.2, 4.47, 3.46),
                (9.3, 5.28, 3.71),
                (11.54, 5.35, 2.79),
                (12.62, 2.05, 2.1),
            ],
            if self.low { 12 } else { 22 },
            coat,
            |mut p, a| {
                p.z += 0.31 + (a * 5. + p.y * 0.22).cos() * 0.14;
                p
            },
        );
        self.sew(o, &[(11.9, 1.88, 1.88), (15., 1.49, 1.61)], COAL);
        // Two folded lapels; the right one terminates beneath the other.
        for s in [-1., 1.] {
            let a = vec3(-s * 2.06, 12.83, 2.);
            let b = vec3(-s * 0.52, 9.76, 4.1);
            let c = vec3(s * 3.77, 3.1, 2.89);
            self.stitch(a, b, 0.81, lining);
            self.stitch(b, c, 0.82, lining);
            self.stitch(b + Vec3::Z * 0.055, c + Vec3::Z * 0.055, 0.56, COAL);
        }
        if role != Lancer {
            // Knotted sash follows the belly's convex profile; a second
            // raised seam on the fold stays visible even on the small tier.
            for (x, y, z, dx, dy, dz) in [
                (-3.23, 8.85, 3.48, -0.88, 6.62, 4.16),
                (-0.88, 6.62, 4.16, 1.48, 4.44, 3.65),
                (1.48, 4.44, 3.65, 3.64, 2.18, 2.52),
            ] {
                let a = vec3(x, y, z);
                let b = vec3(dx, dy, dz);
                self.stitch(a, b, 0.61, HIDE);
                let bias = vec3(0.31, 0.32, 0.07);
                self.stitch(a + bias, b + bias, 0.095, THREAD);
            }
            self.stitch(
                vec3(-1.28, 7.21, 4.26),
                vec3(-0.41, 6.26, 4.26),
                0.75,
                BRASS,
            );
            self.stitch(vec3(-1.11, 7.06, 4.31), vec3(-0.55, 6.43, 4.31), 0.46, HIDE);
        }
        if role == Lancer {
            for row in 0..4 {
                let y = 3.23 + row as f32 * 1.68;
                let z = 3.64 + row as f32 * 0.16;
                let w = 4.61 + row as f32 * 0.28;
                self.sew(
                    Vec3::Z * 0.21,
                    &[(y, w, z), (y + 1.91, w - 0.18, z - 0.16)],
                    if row % 2 == 0 { INK } else { METAL },
                );
                self.sew(
                    Vec3::Z * 0.21,
                    &[(y, w + 0.05, z + 0.07), (y + 0.2, w + 0.05, z + 0.07)],
                    BRASS,
                );
                for x in [-3., -1., 1., 3.] {
                    let f = vec3(x, y + 0.58, 0.31 + z * (1. - (x / w).powi(2)).sqrt());
                    self.stitch(f, f + Vec3::Y * 0.93, 0.11, HIDE);
                }
            }
        }
        // Looped scarf, rolled edges with a bias cut. Lancer wears a shorter collar.
        self.surface(
            &[
                (10.01, 4.2, 3.92),
                (11.9, 4.52, 3.83),
                (12.8, 3.85, 3.4),
                (14.08, 2.21, 2.47),
            ],
            if self.low { 12 } else { 22 },
            if role == Sapper { THREAD } else { RED },
            |mut p, a| {
                p.y += a.sin() * 0.62 - 0.73 * a.cos();
                p.z += 0.21 * (3. * a - p.y * 1.76).cos() + 0.53;
                p
            },
        );
        // Two narrow wraps in relief at the scarf's bias.
        for (h, w, d) in [(11.12, 4.68, 4.04), (12.48, 4.29, 3.74)] {
            self.surface(
                &[(h, w, d), (h + 0.27, w - 0.03, d - 0.06)],
                if self.low { 12 } else { 20 },
                if role == Sapper { 0x907445 } else { 0x6f2e25 },
                |mut p, a| {
                    p.y += a.sin() * 0.62 - 0.73 * a.cos();
                    p.z += 0.53;
                    p
                },
            );
        }
        self.joint = HIP;
        self.sew(
            o,
            &[(-2.9, 5., 3.7), (0.6, 4.64, 3.55), (2.34, 4.24, 3.21)],
            coat,
        );
        self.band(0., 2.03, 4.96, 3.76, RED);
        self.band(0.42, 1.12, 5.02, 3.84, HIDE);
        self.stitch(vec3(-0.87, 1.1, 3.91), vec3(0.87, 1.1, 3.91), 0.71, BRASS);
        self.sew(
            vec3(4.08, -1., 2.16),
            &[
                (-1.82, 0.23, 0.2),
                (-1.2, 1.85, 1.41),
                (1.1, 1.52, 1.21),
                (1.78, 0.79, 0.62),
            ],
            HIDE,
        );
        self.joint = TAIL;
        // Hanging split coat with unequal corners. Its pivot follows the belt;
        // hems trail the hips, rather than sliding over the shins when running.
        for s in [-1., 1.] {
            let n = if self.low { 7 } else { 14 };
            let point = |i: usize, t: f32| {
                let u = i as f32 / n as f32;
                let a = 0.46 + u * 2.87;
                let pleat = 0.35 * (a * 7. + 0.6 * t).sin();
                let len = if role == Sapper { 14.9 } else { 10.4 };
                vec3(
                    s * a.sin() * (4.5 + t * (2.1 + pleat)),
                    -t * (len + 1.51 * (a * 3. + s).sin()),
                    a.cos() * (3.66 + (2.71 + pleat) * t) - t * 2.8,
                )
            };
            for i in 0..n {
                for (a, b, c) in [
                    (0., 0.48, coat),
                    (0.48, 0.91, coat),
                    (0.91, 0.95, lining),
                    (0.95, 1., INK),
                ] {
                    let mut q = [point(i, b), point(i + 1, b), point(i + 1, a), point(i, a)];
                    if s < 0. {
                        q.reverse();
                    }
                    self.quad(q, c);
                }
            }
        }
    }
    fn limbs(&mut self, role: RaiderRole) {
        let o = Vec3::ZERO;
        for i in 0..2 {
            let s = if i == 0 { -1. } else { 1. };
            self.joint = LEG + i * 3;
            self.sew(
                o,
                &[
                    (-11.09, 1.41, 1.55),
                    (-7.1, 1.91, 2.),
                    (-2.2, 2.23, 2.65),
                    (0.67, 2.12, 2.21),
                ],
                INK,
            );
            self.joint += 1;
            self.sew(
                o,
                &[
                    (-10.63, 1.2, 1.41),
                    (-7.2, 1.38, 1.59),
                    (-3., 1.61, 1.89),
                    (-1., 1.68, 1.65),
                    (0.89, 1.58, 1.45),
                ],
                COAL,
            );
            self.band(-1.73, 0.89, 1.72, 1.78, HIDE);
            self.band(-8.9, 0.58, 1.42, 1.63, HIDE);
            if !self.low {
                for k in 0..3 {
                    let y = -7.96 + k as f32 * 1.65;
                    self.surface(
                        &[(y, 1.64, 1.94), (y + 0.43, 1.65, 1.94)],
                        10,
                        0x807265,
                        |p, a| p + Vec3::Y * (s * a.sin() * 0.79),
                    );
                }
            }
            self.joint += 1;
            self.sew(
                vec3(0., 0., 1.19),
                &[
                    (-1.45, 1.39, 2.85),
                    (-0.65, 1.52, 2.96),
                    (0.19, 1.49, 2.7),
                    (1.07, 1.31, 1.45),
                ],
                COAL,
            );
            self.sew(
                vec3(0., 0., 1.19),
                &[(-1.49, 1.43, 2.91), (-1.16, 1.49, 2.97)],
                0x817364,
            );
            self.joint = ARM + i * 3;
            let dye = match role {
                Cutter => 0x3b5362,
                Lancer => 0x694e40,
                Sapper => 0x316358,
            };
            self.sew(
                o,
                &[
                    (-7.52, 1.29, 1.39),
                    (-5.77, 1.89, 2.1),
                    (-4.05, 1.77, 1.94),
                    (-2.02, 2.17, 2.33),
                    (0.61, 2.07, 2.3),
                    (1.57, 0.93, 1.3),
                    (1.7, 0.05, 0.1),
                ],
                dye,
            );
            self.band(
                -6.12,
                0.85,
                1.99,
                2.21,
                if role == Sapper { THREAD } else { RED },
            );
            if role == Lancer || i == 1 && role == Cutter {
                for k in 0..if role == Lancer { 3 } else { 1 } {
                    let y = -3.68 + k as f32 * 1.26;
                    let r = 2.67 + k as f32 * 0.24;
                    self.sew(
                        o,
                        &[
                            (y, r, r + 0.33),
                            (y + 1.12, r - 0.34, r),
                            (y + 2.03, 1.28, 1.56),
                        ],
                        if k == 1 { METAL } else { INK },
                    );
                    self.band(y, 0.21, r + 0.01, r + 0.34, BRASS);
                }
            }
            self.joint += 1;
            self.sew(
                o,
                &[
                    (-6.94, 0.91, 0.94),
                    (-4.53, 1.27, 1.28),
                    (-1.4, 1.55, 1.64),
                    (0.42, 1.35, 1.35),
                ],
                HIDE,
            );
            self.band(-5.8, 0.48, 1.21, 1.31, BRASS);
            self.band(-2.18, 0.33, 1.55, 1.68, BRASS);
            self.joint += 1;
            self.sew(
                o,
                &[
                    (-1.31, 0.19, 0.14),
                    (-0.77, 1.03, 1.17),
                    (0.62, 1.12, 1.26),
                    (1.23, 0.59, 0.64),
                    (1.37, 0.08, 0.11),
                ],
                COAL,
            );
            if !self.low {
                for y in [-0.67, -0.14, 0.42] {
                    self.band(y, 0.3, 1.12, 1.32, HIDE);
                }
            }
        }
    }
    fn signature(&mut self, role: RaiderRole) {
        self.joint = HEAD;
        let o = Vec3::ZERO;
        match role {
            Cutter => {
                let tilt = |p: Vec3, a: f32| {
                    p + Vec3::Y * (0.062 * p.x + 0.048 * p.z + 0.092 * (a * 4.).cos())
                };
                let n = if self.low { 16 } else { 32 };
                self.surface(
                    &[
                        (0.49, 6.58, 6.07),
                        (1.31, 4.89, 4.62),
                        (2.82, 2.63, 2.37),
                        (3.47, 1.34, 1.26),
                        (3.67, 0.06, 0.06),
                    ],
                    n,
                    0xac8556,
                    tilt,
                );
                self.surface(&[(0.29, 6.59, 6.08), (0.58, 6.62, 6.12)], n, HIDE, tilt);
                self.surface(&[(2.45, 3.27, 2.95), (2.85, 2.66, 2.44)], n, RED, tilt);
                self.surface(&[(1.55, 1.9, 2.12), (0.32, 6.56, 6.03)], n, 0x6e4c31, tilt);
                if !self.low {
                    for k in 0..16 {
                        let a = k as f32 * TAU / 16.;
                        let rib = |a: f32, t: f32| {
                            tilt(
                                vec3(
                                    a.sin() * (3.19 + 3.34 * t),
                                    2.54 - 1.95 * t,
                                    a.cos() * (2.98 + 3.09 * t),
                                ),
                                a,
                            )
                        };
                        self.quad(
                            [
                                rib(a, 1.),
                                rib(a + 0.019, 1.),
                                rib(a + 0.019, 0.),
                                rib(a, 0.),
                            ],
                            THREAD,
                        );
                    }
                }
            }
            Lancer => {
                self.surface(
                    &[(0.56, 2.05, 2.32), (1.53, 2.06, 2.25)],
                    16,
                    RED,
                    |p, a| p - Vec3::Y * a.sin() * 0.21,
                );
                self.stitch(vec3(-0.41, 0.68, 2.41), vec3(0.41, 1.52, 2.41), 0.45, BRASS);
            }
            Sapper => {
                self.surface(
                    &[
                        (-2.45, 2.17, 2.41),
                        (-1.53, 2.17, 2.67),
                        (-0.64, 2.04, 2.38),
                    ],
                    16,
                    0x53393b,
                    |p, a| p + Vec3::Y * (a * 2.).cos() * 0.25,
                );
                self.joint = CHEST;
                // A cane carrier silhouetted above the left shoulder.
                self.sew(
                    vec3(0.94, 7.79, -4.28),
                    &[
                        (-6.87, 2.8, 1.1),
                        (-4.97, 3.63, 2.21),
                        (3.88, 4.06, 2.16),
                        (4.24, 0.3, 0.26),
                    ],
                    0x996942,
                );
                for s in [-1., 1.] {
                    self.sew(
                        vec3(1. + s * 2., 12.12, -4.3),
                        &[
                            (-1., 1.39, 1.4),
                            (0., 1.79, 1.7),
                            (1.2, 1.41, 1.3),
                            (1.63, 0.53, 0.52),
                        ],
                        RED,
                    );
                }
            }
        }
        self.joint = PROP;
        match role {
            Cutter => {
                self.band(-4., 7., 0.41, 0.42, HIDE);
                self.sew(
                    o,
                    &[(2.47, 2.24, 0.61), (2.86, 2.74, 0.81), (3.39, 0.89, 0.58)],
                    BRASS,
                );
                for (s, col) in [(-1., METAL), (1., LIGHT)] {
                    for pair in [
                        (3., 0., 1.07),
                        (13., 0.48, 1.42),
                        (18., 1.58, 1.79),
                        (21., 3.1, 0.08),
                    ]
                    .windows(2)
                    {
                        let (y, a, w) = pair[0];
                        let (z, b, u) = pair[1];
                        for t in [-1., 1.] {
                            self.quad(
                                [
                                    vec3(a, y, t * 0.21),
                                    vec3(a + w * s, y, 0.),
                                    vec3(b + u * s, z, 0.),
                                    vec3(b, z, t * 0.19),
                                ],
                                col,
                            );
                        }
                    }
                }
            }
            Lancer => {
                // Lacquered haft and bronze wraps read separately from
                // the steel point. The forked flag follows the held prop.
                self.band(-15., 47., 0.37, 0.37, 0x4e302c);
                for y in [-9., 11.2, 21.6] {
                    self.band(y, 0.63, 0.43, 0.43, BRASS);
                }
                for d in [-1., 1.] {
                    let v = d * 0.78;
                    self.quad(
                        [
                            vec3(v, 29.0, 0.49),
                            vec3(v * 5.4, 24.42, 1.92),
                            vec3(v * 3.1, 24.97, 1.23),
                            vec3(v * 0.42, 27.45, 0.49),
                        ],
                        0xaf4831,
                    );
                    self.quad(
                        [
                            vec3(v, 29.0, 0.49),
                            vec3(v * 3.1, 24.97, 1.23),
                            vec3(v * 3.25, 25.70, 1.31),
                            vec3(v * 1.04, 29.22, 0.51),
                        ],
                        THREAD,
                    );
                }
                self.band(-15.26, 1.17, 0.42, 0.43, BRASS);
                self.band(29.64, 2.69, 0.48, 0.48, BRASS);
                self.surface(
                    &[(27.14, 1.6, 1.71), (30.04, 0.59, 0.56)],
                    10,
                    RED,
                    |p, a| p + Vec3::Y * (4. * a).sin() * 0.41,
                );
                self.sew(
                    o,
                    &[
                        (32., 0.51, 0.4),
                        (34.3, 2.08, 0.58),
                        (36.1, 1.29, 0.48),
                        (40., 0.06, 0.08),
                    ],
                    LIGHT,
                );
            }
            Sapper => {
                // A signal lantern opens into the area cast; its core tracks
                // the warning and goes dark on interruption.
                self.band(-1., 4.3, 0.43, 0.43, BRASS);
                self.sew(
                    Vec3::Y * 5.,
                    &[(-2.27, 1.21, 1.27), (-0.22, 2.63, 2.51), (1.89, 1.51, 1.46)],
                    COAL_GLOW,
                );
                self.band(2.58, 0.67, 1.67, 1.6, COAL);
                self.sew(
                    o,
                    &[(6.59, 2.53, 2.42), (7.43, 1.46, 1.35), (8., 0.08, 0.09)],
                    BRASS,
                );
                for k in 0..6 {
                    let a = k as f32 * TAU / 6.;
                    let p = |r: f32, y| vec3(r * a.sin(), y, r * a.cos());
                    let edge = vec3(a.cos(), 0., -a.sin()) * 0.21;
                    self.quad(
                        [
                            p(1.68, 2.87) - edge,
                            p(1.68, 2.87) + edge,
                            p(2.82, 4.88) + edge,
                            p(2.82, 4.88) - edge,
                        ],
                        COAL,
                    );
                    self.quad(
                        [
                            p(2.82, 4.88) - edge,
                            p(2.82, 4.88) + edge,
                            p(2.41, 6.58) + edge,
                            p(2.41, 6.58) - edge,
                        ],
                        METAL,
                    );
                    if !self.low {
                        self.stitch(p(2.84, 4.96), p(2.44, 6.53), 0.16, BRASS);
                    }
                }
            }
        }
    }
}
pub(super) struct Costume([Vec<Batch>; 3]);
impl Costume {
    fn assemble(low: bool) -> Self {
        let mut data = Data(include_bytes!("../../../assets/reed-heads.vhd"));
        assert_eq!(&data.take::<4>(), b"VHD1");
        let profiles = ROLES.map(|role| {
            let mut pattern = Pattern {
                parts: data.head(role, low),
                joint: CHEST,
                low,
            };
            pattern.torso(role);
            pattern.limbs(role);
            pattern.signature(role);
            pattern.insignia(role);
            pattern.parts
        });
        assert!(data.0.is_empty());
        Self(profiles)
    }
    pub(super) fn load(low: bool) -> Self {
        let mut c = Self::assemble(low);
        let mut image = Image::from_file_with_format(
            include_bytes!("../../../assets/reed-heads.jpg"),
            Some(ImageFormat::Jpeg),
        )
        .unwrap();
        let mask = Image::from_file_with_format(
            include_bytes!("../../../assets/reed-heads.png"),
            Some(ImageFormat::Png),
        )
        .unwrap();
        assert_eq!(image.bytes.len(), mask.bytes.len());
        for (p, a) in image
            .bytes
            .chunks_exact_mut(4)
            .zip(mask.bytes.chunks_exact(4))
        {
            p[3] = a[0];
        }
        let face = super::courier::texture(image, low);
        let kit = cloth(low);
        for b in c.0.iter_mut().flatten() {
            b.mesh.texture = Some(if b.face { face.clone() } else { kit.clone() });
        }
        c
    }
    pub(super) fn fallen(&mut self, role: RaiderRole, phase: f32, opacity: f32) {
        let slot = match role {
            Cutter => 0,
            Lancer => 1,
            Sapper => 2,
        };
        let bones = rig::fallen(role, phase);
        let alpha = (255. * opacity) as u8;
        for part in &mut self.0[slot] {
            part.deform(&bones, 0.);
            for v in &mut part.mesh.vertices {
                v.color[3] = alpha;
                v.position.y = v.position.y.max(0.03);
            }
            draw_mesh(&part.mesh);
        }
    }
    pub(super) fn draw(
        &mut self,
        role: Option<RaiderRole>,
        mark: Option<Telegraph>,
        recovery: Option<f32>,
        pose: &Pose,
        now: f32,
    ) -> ReedSockets {
        let role = role.unwrap_or(Cutter);
        let slot = match role {
            Cutter => 0,
            Lancer => 1,
            Sapper => 2,
        };
        let (bones, light) = rig::animate(role, mark, recovery, pose, now);
        for part in &mut self.0[slot] {
            part.deform(&bones, light);
            draw_mesh(&part.mesh);
        }
        rig::sockets(role, &bones)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{AttackKind, Point};

    fn at_rest() -> Pose {
        Pose {
            at: Point::new(0., 0.),
            facing: Point::new(0., 1.),
            scale: 1.,
            phase: 0.,
            locomotion: None,
            action_subtick: 0.,
            effect: None,
        }
    }
    fn warning(initial: u8, ticks: u8) -> Telegraph {
        Telegraph {
            kind: AttackKind::RaiderSwing,
            at: Point::new(0., 0.),
            radius: 35.,
            initial,
            ticks,
            direction: None,
        }
    }
    #[test]
    fn role_heads_are_distinct_and_complete_on_both_tiers() {
        let counts = [true, false].map(|low| {
            let patrol = Costume::assemble(low);
            let mut prev = None;
            patrol.0.map(|parts| {
                assert!((2..=9).contains(&parts.len()));
                assert!(parts.iter().any(|b| b.face) && parts.iter().any(|b| !b.face));
                let head = parts[0].bind[0].p;
                assert_ne!(prev, Some(head));
                prev = Some(head);
                let mut triangles = 0;
                let mut seen = [false; BONE_COUNT];
                for b in parts {
                    assert_eq!(b.mesh.indices.len() % 3, 0);
                    assert!(b.mesh.indices.len() <= 3600 && b.mesh.vertices.len() <= 3600);
                    assert!(b.mesh.indices.iter().all(|&i| (i as usize) < b.bind.len()));
                    for (v, bind) in b.mesh.vertices.iter().zip(b.bind) {
                        assert!(v.position.is_finite() && v.normal.is_finite());
                        assert!(v.uv.min_element() >= 0. && v.uv.max_element() <= 1.);
                        seen[bind.pivot] = true;
                    }
                    triangles += b.mesh.indices.len() / 3;
                }
                assert!(seen.into_iter().all(|s| s));
                triangles
            })
        });
        println!("Reed patrol triangles Low/Enhanced: {counts:?}");
        for (low, high) in counts[0].into_iter().zip(counts[1]) {
            assert!(low < high && low < 4800 && high < 10000);
        }
    }

    #[test]
    fn kit_silhouettes_survive_low_detail_without_extending_weapon_reach() {
        for low in [true, false] {
            let patrol = Costume::assemble(low);
            let props: [Vec<Vec3>; 3] = patrol.0.map(|parts| {
                parts
                    .iter()
                    .flat_map(|b| &b.bind)
                    .filter(|v| v.pivot == PROP)
                    .map(|v| v.p)
                    .collect()
            });
            assert!(props[0].iter().any(|p| p.y > 16. && p.x > 3.2));
            assert!(props[0].iter().all(|p| p.y <= 21.01));
            assert!(
                props[1]
                    .iter()
                    .any(|p| p.y < 26. && p.y > 23. && p.x.abs() > 4.)
            );
            assert!(props[1].iter().all(|p| p.y <= 40.01));
            assert!(
                props[2]
                    .iter()
                    .any(|p| p.y > 4.5 && (p.x * p.x + p.z * p.z) > 7.4)
            );
            assert!(props[2].iter().all(|p| p.y <= 8.01));
        }
    }

    #[test]
    fn interrupted_tell_drops_the_flare_and_never_plays_contact() {
        let mut pose = at_rest();
        let wind = rig::animate(Sapper, Some(warning(19, 8)), None, &pose, 1.);
        let contact = rig::animate(Sapper, None, Some(0.), &pose, 1.);
        pose.effect = Some((Effect::Hurt, 5));
        let interrupted = rig::animate(Sapper, None, None, &pose, 1.);
        assert!(wind.1 > 0. && contact.1 > 0.);
        assert_eq!(interrupted.1, 0.);
        assert!(wind.0[PROP].w_axis.y > interrupted.0[PROP].w_axis.y + 8.);
        assert!(contact.0[PROP].w_axis.z > interrupted.0[PROP].w_axis.z + 7.);
    }

    #[test]
    fn planted_telegraphs_wrist_contacts_and_walk_cycle_are_stable() {
        for (role, n) in ROLES.into_iter().zip([11, 16, 19]) {
            let mut pose = at_rest();
            let mut max_error: f32 = 0.;
            let mut check = |bones: Bones, planted: bool| {
                let p = |k: usize| bones[k].w_axis.truncate();
                assert!(bones.iter().all(|m| m.is_finite()));
                assert_eq!(p(PROP), p(ARM + 2));
                for k in [LEG + 2, LEG + 5] {
                    if planted {
                        assert!((p(k).y - 1.49).abs() < 0.001);
                    }
                    assert!(p(k).y >= 1.48);
                }
                if role == Lancer {
                    let error = (p(ARM + 5) - p(PROP))
                        .cross(bones[PROP].y_axis.truncate())
                        .length();
                    max_error = max_error.max(error);
                }
            };
            for t in 1..=n {
                check(
                    rig::animate(role, Some(warning(n, t)), None, &pose, 0.).0,
                    true,
                );
            }
            for t in 0..6 {
                check(
                    rig::animate(role, None, Some(t as f32 / 6.), &pose, 0.).0,
                    true,
                );
            }
            for t in 0..48 {
                let phase = t as f32 / 48.;
                pose.locomotion = Some(super::super::WalkMotion {
                    cycle: phase,
                    blend: 1.,
                    ..Default::default()
                });
                check(rig::animate(role, None, None, &pose, phase).0, false);
            }
            assert!(max_error < 0.72, "guide hand separation: {max_error}");
        }
    }

    #[test]
    fn support_boot_locks_to_terrain_and_scarf_stays_on_the_collar() {
        for role in ROLES {
            let mut pose = at_rest();
            for step in 0..=64 {
                let distance = step as f32 * 15.5 / 64.;
                pose.locomotion = Some(super::super::WalkMotion {
                    cycle: distance / 124.,
                    blend: 1.,
                    ..Default::default()
                });
                let (m, _) = rig::animate(role, None, None, &pose, distance * 0.019);
                let heel = m[LEG + 2].w_axis.truncate();
                assert!((distance + heel.z - 7.75).abs() < 0.001);
                assert!((heel.y - 1.49).abs() < 0.001);
                let shoulder = m[CHEST].transform_point3(vec3(3.55, 11.37, -2.33));
                assert!(m[STREAMER].w_axis.truncate().distance(shoulder) < 0.001);
                for k in [LEG, LEG + 3] {
                    let joint = m[k + 1].transform_point3(Vec3::NEG_Y * 10.65);
                    assert!(joint.distance(m[k + 2].w_axis.truncate()) < 0.001);
                }
            }
        }
    }
}
