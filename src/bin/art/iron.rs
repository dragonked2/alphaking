//! Iron Warden: articulated lamellar harness and planted, two-link rig.
//! All geometry is built once; pose, loose hem and kiln light update per draw.
#[path = "furnace.rs"]
mod furnace;
use super::Pose;

use lantern_vale::world::{AttackKind, Effect, Telegraph};
use macroquad::prelude::*;

const WAIST: usize = 0;
const CHEST: usize = 1;
const MASK: usize = 2;
const CAPE: usize = 3;
const SEAL: usize = 4;
const THIGH: usize = 5;
const ARM: usize = 11;
const COUNT: usize = 17;
const STEEL: u32 = 0xb1b6bb;
const SLATE: u32 = 0x70787d;
const INK: u32 = 0x454a4e;
const GOLD: u32 = 0xa58868;
const EDGE: u32 = 0xb9aa8e;
const LACQUER: u32 = 0x733f2f;
const ROBE: u32 = 0x415263;
const IVORY: u32 = 0xc6c4b6;
const BLACK: u32 = 0x302922;

struct Part {
    joint: usize,
    mesh: Mesh,
    bind: Vec<(Vec3, Vec3)>,
}
struct Forge {
    parts: Vec<Part>,
    low: bool,
    bone: usize,
}
type Ring = (f32, f32, f32);
impl Forge {
    fn joint(&mut self, bone: usize) {
        self.bone = bone;
    }
    fn panel(&mut self, p: [Vec3; 4], dye: u32) {
        if self
            .parts
            .last()
            .is_none_or(|b| b.joint != self.bone || b.mesh.indices.len() >= 3570)
        {
            self.parts.push(Part {
                joint: self.bone,
                mesh: Mesh {
                    vertices: Vec::new(),
                    indices: Vec::new(),
                    texture: None,
                },
                bind: Vec::new(),
            });
        }
        let b = self.parts.last_mut().unwrap();
        let normal = (p[1] - p[0]).cross(p[3] - p[0]).normalize_or_zero();
        let start = b.mesh.vertices.len() as u16;
        let (tile, tag) = furnace::material(dye);

        // Map by panel size. Small plates sample different patches of the
        // same iron; wrapping the complete tile onto every face produced
        // identical vertical bands from a distance. Stay inside the gutter.
        let u_span = ((p[1] - p[0]).length() / 6.0).clamp(0.18, 0.91);
        let v_span = ((p[3] - p[0]).length() / 6.0).clamp(0.15, 0.91);
        let centre = p.iter().copied().sum::<Vec3>() * 0.25;
        let grain = (centre.dot(vec3(1.634, 1.118, 3.73)) + self.bone as f32 * 1.32).sin();
        let shift = vec2(
            0.5 + 0.49 * grain,
            0.5 + 0.5 * (centre.x * 1.38 + centre.y).cos(),
        );
        let flat = (tag + 29.).abs() < 0.2 || (tag + 27.).abs() < 0.2;
        let rubbed = if flat {
            1.0 + 0.105 * grain + 0.09 * normal.y
        } else {
            1.
        };
        for (q, (u, v)) in p.into_iter().zip([(0., 1.), (1., 1.), (1., 0.), (0., 0.)]) {
            let shade = rubbed
                * if flat {
                    0.88 + 0.20 * v
                } else {
                    0.97 + 0.04 * v
                };
            let chan = |v: u8| (v as f32 * shade) as u8;
            let tint = [
                chan((dye >> 16) as u8),
                chan((dye >> 8) as u8),
                chan(dye as u8),
                255,
            ];
            let uv = vec2(
                ((tile % 4) as f32 + 0.04 + shift.x * (0.92 - u_span) + u * u_span) * 0.25,
                ((tile / 4) as f32 + 0.04 + shift.y * (0.92 - v_span) + v * v_span) * 0.5,
            );
            b.mesh.vertices.push(Vertex {
                position: q,
                uv,
                color: tint,
                normal: normal.extend(tag),
            });
            b.bind.push((q, normal));
        }
        b.mesh
            .indices
            .extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    }
    fn shell(&mut self, at: Vec3, rings: &[Ring], dye: u32) {
        let n = if self.low { 7 } else { 12 };
        self.curved(at, rings, dye, n, |v, _| v);
    }
    fn curved(
        &mut self,
        at: Vec3,
        rings: &[Ring],
        dye: u32,
        n: usize,
        bend: impl Fn(Vec3, f32) -> Vec3,
    ) {
        let pt = |k: usize, (y, x, z): Ring| {
            let a = std::f32::consts::TAU * k as f32 / n as f32;
            at + bend(vec3(x * a.sin(), y, z * a.cos()), a)
        };

        for r in rings.windows(2) {
            let normal = |i: usize| {
                let a = pt((i + n - 1) % n, r[0]);
                let b = pt((i + 1) % n, r[0]);
                let up = pt(i, r[1]) - pt(i, r[0]);
                (b - a).cross(up).normalize_or_zero()
            };
            for i in 0..n {
                self.panel(
                    [pt(i, r[0]), pt(i + 1, r[0]), pt(i + 1, r[1]), pt(i, r[1])],
                    dye,
                );
                // Preserve the ridges across each overlapping row; soften
                // only around the curvature of a single shell. This is
                // baked into the rigid joint's bind normals once on load.
                let b = self.parts.last_mut().unwrap();
                let start = b.bind.len() - 4;
                let smooth = if matches!(dye, BLACK | furnace::RED | ROBE) {
                    0.94
                } else {
                    0.74
                };
                let a = normal(i);
                let c = normal((i + 1) % n);
                for (i, norm) in [a, c, c, a].into_iter().enumerate() {
                    let n = &mut b.bind[start + i].1;
                    *n = n.lerp(norm, smooth).normalize_or(*n);
                }
            }
        }
    }
    fn disc(&mut self, at: Vec3, r: f32, dye: u32) {
        self.curved(
            at,
            &[(-0.15, r, r), (0.11, r, r), (0.35, 0.08, 0.08)],
            dye,
            if self.low { 8 } else { 16 },
            |v, _| vec3(v.x, -v.z, v.y),
        );
    }
    fn ring(&mut self, at: Vec3, r: f32, thick: f32, dye: u32) {
        let steps = if self.low { 12 } else { 24 };
        for i in 0..steps {
            let q = |k: i32, f: f32| {
                let a = std::f32::consts::TAU * k as f32 / steps as f32;
                at + vec3(a.cos() * f, a.sin() * f, 0.)
            };
            self.panel(
                [q(i, r), q(i + 1, r), q(i + 1, r - thick), q(i, r - thick)],
                dye,
            );
        }
    }
    fn build(low: bool) -> Vec<Part> {
        let mut f = Forge {
            parts: vec![],
            low,
            bone: WAIST,
        };
        let o = Vec3::ZERO;
        // Waist belt, closure and fluted fauld. Each leg has its own hanging plates.
        f.shell(
            o,
            &[(-4.1, 6.25, 4.41), (-0.8, 5.4, 3.67), (2.7, 5.12, 3.86)],
            ROBE,
        );
        f.shell(o, &[(-0.58, 5.65, 4.01), (1.37, 5.51, 4.05)], BLACK);
        for y in [-0.6, 1.34] {
            f.shell(o, &[(y, 5.7, 4.16), (y + 0.21, 5.7, 4.16)], GOLD);
        }
        f.disc(vec3(0., 0.31, 4.13), 1.15, GOLD);
        f.disc(vec3(0., 0.31, 4.46), 0.82, ROBE);
        f.apron();
        f.joint(CHEST);
        f.shell(
            o,
            &[
                (0., 4.92, 3.47),
                (6.5, 6.06, 4.62),
                (10.54, 6.48, 4.1),
                (13.1, 3.28, 2.72),
            ],
            INK,
        );
        for i in 0..5 {
            let y = 1.17 + i as f32 * 1.69;
            let w = 5.65 + i as f32 * 0.31;
            let z = 4.27 + i as f32 * 0.18;
            let fold = |mut v: Vec3, a: f32| {
                v.y -= 0.9 * a.cos().max(0.).powi(3);
                v
            };
            let n = if low { 10 } else { 16 };
            f.curved(
                o,
                &[
                    (y, w, z),
                    (y + 1.4, w - 0.25, z - 0.27),
                    (y + 1.83, w - 0.56, z - 0.57),
                ],
                if i == 2 { SLATE } else { INK },
                n,
                fold,
            );
            f.curved(
                o,
                &[(y, w + 0.05, z + 0.07), (y + 0.22, w + 0.04, z + 0.05)],
                if i == 0 { GOLD } else { SLATE },
                n,
                fold,
            );
        }
        f.shell(
            o,
            &[(9.1, 6.67, 4.81), (11.46, 6.9, 4.65), (12.8, 4.77, 3.71)],
            SLATE,
        );
        f.shell(o, &[(11.47, 7.03, 4.81), (11.82, 6.55, 4.61)], GOLD);
        // The bundled neck wrap falls lower on the left. Its raised
        // folds catch the key light without covering the jawline.
        f.curved(
            o,
            &[
                (11.85, 5.41, 4.07),
                (12.3, 5.52, 4.24),
                (12.49, 5.31, 3.97),
                (12.74, 5.27, 4.17),
                (13.37, 4.63, 3.65),
                (13.81, 3.48, 3.0),
                (13.97, 2.1, 1.91),
            ],
            LACQUER,
            if low { 10 } else { 18 },
            |mut p, a| {
                p.y += 0.51 * a.sin() - 0.28 * (2. * a).cos();
                p
            },
        );
        f.heart();
        f.joint(MASK);
        f.furnace_mask();
        f.joint(CAPE);
        f.mantle();
        for k in 0..2 {
            f.joint(THIGH + k * 3);
            f.shell(
                o,
                &[
                    (-11.4, 1.92, 1.98),
                    (-7.5, 2.04, 2.22),
                    (-2., 2.79, 3.01),
                    (0., 2.54, 2.62),
                ],
                BLACK,
            );
            for i in 0..3 {
                let y = -8.8 + i as f32 * 2.14;
                f.shell(
                    o,
                    &[(y, 3.37, 3.62), (y + 2.13, 3.1, 3.39)],
                    if i == 0 { SLATE } else { INK },
                );
                f.shell(
                    o,
                    &[(y, 3.43, 3.7), (y + 0.27, 3.44, 3.66)],
                    if i == 0 { GOLD } else { STEEL },
                );
            }
            let side = if k == 0 { -1. } else { 1. };
            f.skirt(side);
            f.joint(THIGH + k * 3 + 1);
            f.shell(
                o,
                &[
                    (-10.3, 1.42, 1.37),
                    (-5.4, 1.98, 2.21),
                    (-1., 1.87, 2.),
                    (0., 1.62, 1.64),
                ],
                INK,
            );
            f.disc(vec3(0., -0.4, 2.04), 1.71, SLATE);
            f.disc(vec3(0., -0.4, 2.35), 0.63, STEEL);
            for y in [-8., -3.] {
                f.shell(o, &[(y, 1.97, 2.2), (y + 0.48, 1.98, 2.26)], GOLD);
            }
            f.joint(THIGH + k * 3 + 2);
            f.shell(
                vec3(0., 0., 1.53),
                &[
                    (-1.9, 1.97, 3.61),
                    (-0.79, 2.06, 3.7),
                    (0.69, 1.9, 3.1),
                    (1.65, 1.38, 1.6),
                ],
                BLACK,
            );
            f.shell(
                vec3(0., 0., 1.53),
                &[(-1.43, 2.04, 3.74), (-1.16, 2.09, 3.77)],
                GOLD,
            );
            f.joint(ARM + k * 3);
            f.shell(
                o,
                &[(-7.57, 1.83, 1.79), (-3.32, 2.18, 2.24), (1.5, 2.03, 2.01)],
                ROBE,
            );
            for i in 0..3 {
                let y = -4.65 + 2.11 * i as f32;
                let w = 3.01 + 0.33 * i as f32;
                f.shell(
                    o,
                    &[
                        (y, w, w + 0.29),
                        (y + 1.91, w - 0.44, w - 0.22),
                        (y + 2.45, w - 1.37, w - 1.01),
                    ],
                    if i == 2 { SLATE } else { INK },
                );
                f.shell(
                    o,
                    &[(y, w + 0.11, w + 0.33), (y + 0.34, w + 0.14, w + 0.36)],
                    GOLD,
                );
            }
            f.shell(
                o,
                &[
                    (1.4, 3.31, 3.54),
                    (2.36, 2.71, 2.99),
                    (3.27, 0.81, 1.32),
                    (3.32, 0.06, 0.07),
                ],
                INK,
            );
            f.shoulder(side);
            f.joint(ARM + k * 3 + 1);
            f.shell(
                o,
                &[
                    (-6.69, 1.43, 1.34),
                    (-4.78, 1.88, 1.87),
                    (-1.85, 2.16, 2.14),
                    (-0.2, 1.58, 1.61),
                    (0.87, 1.3, 1.33),
                ],
                SLATE,
            );
            for y in [-6.22, -1.7] {
                f.shell(o, &[(y, 2.07, 2.14), (y + 0.67, 2.06, 2.22)], GOLD);
            }
            f.bracer(side);
            f.joint(ARM + k * 3 + 2);
            f.shell(
                o,
                &[
                    (-2.07, 0.3, 0.33),
                    (-1.66, 1.48, 1.42),
                    (0.87, 1.84, 1.65),
                    (2.13, 0.58, 0.59),
                ],
                BLACK,
            );
            for y in [-1., 0.06, 1.09] {
                f.shell(o, &[(y, 1.76, 1.72), (y + 0.65, 1.77, 1.71)], INK);
            }
        }

        // The foundry stamp retains the original contact and hand anchor.
        f.joint(SEAL);
        f.brand();
        f.parts
    }
}

#[derive(Clone, Copy, Default)]
struct Tell {
    gather: f32,
    release: f32,
    settle: f32,
    quake: bool,
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
#[derive(Default)]
struct Encounter {
    previous: Option<(usize, Telegraph, f32)>,
    recovery: Option<(usize, bool, f32)>,
}
impl Encounter {
    fn sample(&mut self, id: usize, mark: Option<Telegraph>, now: f32) -> Tell {
        if let Some(t) = mark {
            self.recovery = None;
            let onset = self
                .previous
                .filter(|&(old, last, _)| old == id && last.kind == t.kind && last.ticks == t.ticks)
                .map_or(now, |(_, _, time)| time);
            self.previous = Some((id, t, onset));
            // Sub-tick easing can predict at most one frame of the warning.
            // The contact pose itself is entered only after the mark disappears.
            let remaining = t.ticks as f32 - ((now - onset) * 20.).clamp(0., 0.89);
            let fraction = 1. - remaining / t.initial.max(1) as f32;
            return Tell {
                gather: ease(fraction / 0.62),
                release: ease((3.9 - remaining) / 4.9),
                settle: 0.,
                quake: t.kind == AttackKind::IronQuake,
            };
        }
        if let Some((old, last, seen)) = self.previous.take() {
            if old == id && last.ticks <= 5 && (0.0..0.42).contains(&(now - seen)) {
                self.recovery = Some((id, last.kind == AttackKind::IronQuake, now));
            }
        }
        if let Some((old, quake, hit)) = self.recovery {
            let age = now - hit;
            if old == id && (0.0..0.58).contains(&age) {
                return Tell {
                    gather: 1. - ease((age - 0.13) / 0.45),
                    release: 1.,
                    settle: ease(age / 0.16),
                    quake,
                };
            }
            self.recovery = None;
        }
        Tell::default()
    }
}
fn pose_at(at: Vec3, rot: Quat) -> Mat4 {
    Mat4::from_rotation_translation(rot, at)
}
// The elbow or knee remains in a known half-plane even when the two limb
// segments straighten. Returning the clamped endpoint keeps carried items attached.
fn links(a: Vec3, end: Vec3, pole: Vec3, length: f32) -> [Mat4; 3] {
    let target = end - a;
    let axis = target.normalize_or(Vec3::NEG_Y);
    let reach = target.length().clamp(0.2, 2. * length - 0.015);
    let off = (pole - axis * axis.dot(pole)).normalize_or(Vec3::Z);
    let half = reach * 0.5;
    let b = a + axis * half + off * (length * length - half * half).sqrt();
    let c = a + axis * reach;
    let turn = |v: Vec3| Quat::from_rotation_arc(Vec3::NEG_Y, v.normalize_or(Vec3::NEG_Y));
    [
        pose_at(a, turn(b - a)),
        pose_at(b, turn(c - b)),
        pose_at(c, Quat::IDENTITY),
    ]
}
fn rig(tell: Tell, time: f32, cycle: f32, walking: f32, recoil: f32) -> [Mat4; COUNT] {
    let Tell {
        gather: g,
        release: r,
        settle: s,
        quake,
    } = tell;
    let wind = g * (1. - r);
    let hit = g * r;
    let breath = (time * 1.85).sin();
    let walk = walking * (1. - g);
    let step = (cycle * std::f32::consts::TAU * 2.).sin();
    let high = if quake { 1. } else { 0. };
    let compress = wind * (2.57 - 1.49 * high) + hit * (2.19 + 2.22 * high) + 0.4 * recoil;
    let waist = vec3(
        -wind * 1.9 + hit * 1.5 + walk * step * 0.68,
        21.01 + breath * 0.17 - compress - walk * step.powi(2) * 2.89,
        -1.74 * wind + hit * (2.15 - 0.35 * s),
    );
    let twist = wind * (-1.02 + 0.84 * high) + hit * (0.91 + 0.42 * s) * (1. - 0.85 * high);
    let yaw = Quat::from_rotation_y;
    let pitch = Quat::from_rotation_x;
    let roll = Quat::from_rotation_z;
    let lean = 0.068 + wind * (0.07 - 0.28 * high) + hit * (0.22 + 0.44 * high) - recoil * 0.26;
    let turn = yaw(twist + 0.094 * step * walk) * pitch(lean) * roll(0.08 * wind - 0.12 * hit);
    let mut m = [Mat4::IDENTITY; COUNT];
    m[WAIST] = pose_at(waist, yaw(twist * 0.35));
    m[CHEST] = pose_at(waist, turn);
    m[MASK] = pose_at(
        waist + turn * vec3(0., 13.82, 0.25),
        yaw(twist * 0.21) * pitch(lean * 0.37 + 0.03 * breath),
    );
    m[CAPE] = pose_at(
        waist + turn * vec3(0., 11.03, -4.09),
        yaw(twist * 0.53)
            * pitch(0.13 + walk * 0.23 + 0.06 * breath + hit * 0.32)
            * roll(twist * 0.13),
    );
    let (wind_hand, impact_hand) = if quake {
        (vec3(-4.8, 21., 3.), vec3(-3.85, 1.4, 13.))
    } else {
        (
            vec3(-15.2, 11.6, -3.),
            vec3(5.12 + 6.5 * s, 5.71 - 1.53 * s, 12.4 - 5.1 * s),
        )
    };
    let base = vec3(-9.4, 1.87 + breath * 0.26, 7.6 + step * walk * 3.6);
    let hand = waist + base.lerp(wind_hand.lerp(impact_hand, r), g);
    let open = waist
        + vec3(8.37, 4.21, 9.64 - walk * step * 3.5)
            .lerp(
                if quake {
                    vec3(1.67, 20.1, 3.84)
                } else {
                    vec3(4.81, 8.04, 13.)
                },
                wind,
            )
            .lerp(
                if quake {
                    vec3(6.4, 3.73, 13.52)
                } else {
                    vec3(14.5, 6.66, -2.)
                },
                hit,
            );
    for k in 0..2 {
        let side = if k == 0 { -1. } else { 1. };
        let hip = waist + vec3(side * 3.11, 0., 0.);
        let phase = (cycle * 2. + k as f32 * 0.5).fract();
        let travel = if phase < 0.5 {
            (0.25 - phase) * 4.
        } else {
            2. * ease(phase * 2. - 1.) - 1.
        };
        let foot = vec3(
            side * 5.68,
            1.91 + walk * 2.51 * (-(phase * std::f32::consts::TAU).sin()).max(0.),
            side * 3.21 * (1. - walk) + walk * travel * 11.48,
        );
        let i = THIGH + k * 3;
        m[i..i + 3].copy_from_slice(&links(hip, foot, vec3(side * 0.28, 0., 1.), 11.08));
        m[i + 2] = pose_at(foot, yaw(side * 0.21));
        let shoulder = waist + turn * vec3(side * 6.18, 10.92, 0.);
        let i = ARM + k * 3;
        let goal = if k == 0 { hand } else { open };
        m[i..i + 3].copy_from_slice(&links(shoulder, goal, vec3(side, -1., -0.74), 7.54));
    }
    let arc = if quake {
        let elevation = 1.08 - 1.95 * r - 0.11 * s;
        vec3(-0.16, elevation.sin(), elevation.cos())
    } else {
        let a = -1.84 + 2.28 * r + 0.85 * s;
        vec3(a.sin(), 0.35 - 0.53 * r, a.cos())
    };
    let axis = vec3(-0.16, 0.85, 0.48).lerp(arc, g).normalize_or(Vec3::Y);
    m[SEAL] = pose_at(
        m[ARM + 2].w_axis.truncate(),
        Quat::from_rotation_arc(Vec3::Y, axis),
    );
    m
}

// A slower two-stage defeat for the heavy harness: check the swing, settle
// a knee, then lower the mask. Never generate a live tell from this pose.
fn fallen(phase: f32) -> [Mat4; COUNT] {
    let buckle = ease((phase - 0.10) / 0.37);
    let slump = ease((phase - 0.29) / 0.39);
    let recoil = (std::f32::consts::PI * ease(phase / 0.36)).sin();
    let settle = ease((phase - 0.51) / 0.26);
    let yaw = Quat::from_rotation_y;
    let tilt = Quat::from_rotation_x;
    let waist = vec3(
        -1.18 * buckle,
        21.01 - 8.77 * buckle - 0.81 * settle,
        -1.71 * recoil + 1.40 * buckle,
    );
    let q = yaw(0.32 * recoil - 0.20 * slump)
        * tilt(0.11 - 0.32 * recoil + 1.04 * slump)
        * Quat::from_rotation_z(0.11 * slump);
    let mut m = [Mat4::IDENTITY; COUNT];
    m[WAIST] = pose_at(waist, yaw(-0.08 * slump));
    m[CHEST] = pose_at(waist, q);
    m[MASK] = pose_at(
        waist + q * vec3(0., 13.82, 0.25),
        tilt(0.07 - 0.27 * recoil + 1.26 * slump + 0.10 * settle),
    );
    m[CAPE] = pose_at(
        waist + q * vec3(0., 11.03, -4.09),
        tilt(0.17 + 0.66 * buckle - 0.19 * settle),
    );
    for k in 0..2 {
        let s = if k == 0 { -1. } else { 1. };
        let j = THIGH + k * 3;
        let hip = waist + vec3(s * 3.11, 0., 0.);
        let foot = vec3(
            s * 5.68,
            1.91,
            s * 3.21 - if k == 0 { 2.25 * buckle } else { 0. },
        );
        m[j..j + 3].copy_from_slice(&links(hip, foot, vec3(s * 0.28, 0., 1.), 11.08));
        m[j + 2] = pose_at(foot, yaw(s * 0.21));
        let shoulder = waist + q * vec3(s * 6.18, 10.92, 0.);
        let palm = if k == 0 {
            (waist + vec3(-9.4, 1.87, 7.6)).lerp(vec3(-12., 5.1, 10.), slump)
        } else {
            (waist + vec3(8.37, 4.21 + 2. * recoil, 9.64)).lerp(vec3(6.84, 2.1, 17.2), slump)
        };
        let j = ARM + k * 3;
        m[j..j + 3].copy_from_slice(&links(shoulder, palm, vec3(s, -1., -0.74), 7.54));
    }
    let axis = vec3(-0.16, 0.85, 0.48)
        .lerp(vec3(-0.67, 0.01, 0.74), ease((phase - 0.17) / 0.40))
        .normalize_or(Vec3::Y);
    m[SEAL] = pose_at(
        m[ARM + 2].w_axis.truncate(),
        Quat::from_rotation_arc(Vec3::Y, axis),
    );
    m
}

pub(super) struct Iron {
    parts: Vec<Part>,
    state: Encounter,
}
impl Iron {
    pub(super) fn load(low: bool) -> Self {
        let texture = super::courier::texture(furnace::atlas(), low);
        let mut parts = Forge::build(low);
        for p in &mut parts {
            p.mesh.texture = Some(texture.clone());
        }
        Self {
            parts,
            state: Encounter::default(),
        }
    }
    pub(super) fn draw(&mut self, id: usize, mark: Option<Telegraph>, pose: &Pose, now: f32) {
        let tell = self.state.sample(id, mark, now);
        let gait = pose.locomotion.unwrap_or_default();
        let recoil = match pose.effect {
            Some((Effect::Hurt, t)) => t as f32 / 8. * (1. - tell.gather),
            _ => 0.,
        };
        let m = rig(tell, now, gait.cycle, gait.blend, recoil);
        let charge = furnace::Charge::from_tell(tell, now);
        self.paint(m, Some(charge), 1.);
    }
    pub(super) fn fallen(&mut self, phase: f32, opacity: f32) {
        self.state = Encounter::default();
        self.paint(fallen(phase), None, opacity);
    }
    fn paint(&mut self, m: [Mat4; COUNT], charge: Option<furnace::Charge>, opacity: f32) {
        let alpha = (255. * opacity) as u8;
        for b in &mut self.parts {
            let transform = m[b.joint];
            for (v, (p, n)) in b.mesh.vertices.iter_mut().zip(&b.bind) {
                let mut bind = *p;
                if b.joint == CAPE
                    && let Some(charge) = &charge
                {
                    bind += charge.drift(*p);
                }
                if v.normal.w == -6. {
                    v.color = charge
                        .as_ref()
                        .map_or([48, 28, 20, 255], |c| c.heat(*p, b.joint));
                }
                v.color[3] = alpha;
                v.position = transform.transform_point3(bind);
                if charge.is_none() {
                    v.position.y = v.position.y.max(0.03);
                }
                v.normal = transform.transform_vector3(*n).extend(v.normal.w);
            }
            draw_mesh(&b.mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::Point;
    #[test]
    fn iron_harness_is_bounded_and_every_piece_stays_attached() {
        for low in [false, true] {
            let parts = Forge::build(low);
            let tris = parts
                .iter()
                .map(|b| b.mesh.indices.len() / 3)
                .sum::<usize>();
            println!("Warden low={low} {tris} triangles, {} batches", parts.len());
            assert!((1700..=if low { 4600 } else { 8000 }).contains(&tris));
            for b in &parts {
                assert_eq!(b.bind.len(), b.mesh.vertices.len());
                assert!(b.mesh.indices.len() <= 3600);
                assert!(b.mesh.indices.iter().all(|&i| (i as usize) < b.bind.len()));
            }
            for quake in [true, false] {
                for i in 0..=32 {
                    let phase = i as f32 / 32.;
                    let m = rig(
                        Tell {
                            gather: 1.,
                            release: phase,
                            settle: 0.,
                            quake,
                        },
                        0.,
                        0.,
                        0.,
                        0.,
                    );
                    assert!(m.iter().all(|j| j.is_finite()));
                    assert_eq!(m[SEAL].w_axis, m[ARM + 2].w_axis);
                    for side in 0..2 {
                        let i = THIGH + side * 3;
                        let boot = m[i + 2].w_axis.truncate();
                        assert!((boot.y - 1.91).abs() < 0.001);
                        assert!(
                            boot.distance(m[i + 1].transform_point3(Vec3::NEG_Y * 11.08)) < 0.02
                        );
                    }
                }
            }
        }
    }
    #[test]
    fn iron_contact_follows_warning_removal_then_recovers_once() {
        for quake in [false, true] {
            let mut cue = Encounter::default();
            let mut t = Telegraph {
                at: Point::new(0., 0.),
                radius: 66.,
                initial: if quake { 26 } else { 18 },
                ticks: 1,
                kind: if quake {
                    AttackKind::IronQuake
                } else {
                    AttackKind::CrescentSweep
                },
                direction: None,
            };
            t.ticks = t.initial;
            let start = cue.sample(1, Some(t), 0.);
            assert_eq!(start.gather, 0.);
            t.ticks = 5;
            let load = cue.sample(1, Some(t), 0.7);
            assert_eq!(load.gather, 1.);
            assert_eq!(load.release, 0.);
            t.ticks = 1;
            assert!(cue.sample(1, Some(t), 0.9).release < 1.);
            let hit = cue.sample(1, None, 0.95);
            assert_eq!(hit.release, 1.);
            assert_eq!(hit.quake, quake);
            assert!(cue.sample(1, None, 1.25).gather < 1.);
            assert_eq!(cue.sample(1, None, 1.59).gather, 0.);
            assert_eq!(cue.sample(1, None, 1.62).release, 0.);
        }
    }
}

#[cfg(test)]
mod fall_tests {
    use super::*;

    #[test]
    fn armour_checks_then_settles_with_the_mask_lowered_and_the_front_foot_planted() {
        let initial = fallen(0.);
        assert!(initial[MASK].w_axis.y > fallen(0.76)[MASK].w_axis.y + 12.);
        assert!(initial[WAIST].w_axis.z > fallen(0.15)[WAIST].w_axis.z);
        for i in 0..=60 {
            let pose = fallen(i as f32 / 60.);
            assert!(pose.iter().all(|b| b.is_finite()));
            assert_eq!(pose[SEAL].w_axis, pose[ARM + 2].w_axis);
            assert_eq!(pose[THIGH + 5].w_axis, initial[THIGH + 5].w_axis);
        }
    }
}
