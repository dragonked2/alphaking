//! An original grey wolf; internal Fox identifiers preserve the save/render API.
//! Deforming coat, leather harness and contact geometry share one draw on Low.
//! No per-frame allocations.
#[path = "fox_ward.rs"]
mod ward;
use lantern_vale::world::{Point, RIVER_LEFT, RIVER_RIGHT};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const FLOOR: usize = 0;
const CORE: usize = 1;
const NECK: usize = 2;
const HEAD: usize = 3;
const EARS: usize = 4;
const BRUSH: usize = 6;
const JAW: usize = 11;
const LEGS: usize = 12;
const EYES: usize = LEGS + 4 * 4;
const JOINTS: usize = EYES + 2;
const SUN: u32 = 0xa5a8a1;
const RED: u32 = 0x777d76;
const UMBER: u32 = 0x444c50;
const CREAM: u32 = 0xd1d2c6;
const COAL: u32 = 0x313639;
const INK: u32 = 0x161a1c;
const LEATHER: u32 = 0x4b3b2e;
const EDGE: u32 = 0x695446;
const SILVER: u32 = 0x9a9e98;
const PAWS: u32 = 0x525650;

fn rgb(c: u32) -> [u8; 4] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}
fn tone(a: u32, b: u32, t: f32) -> u32 {
    let c = rgb(a);
    let d = rgb(b);
    let t = t.clamp(0., 1.);
    let channel = |i: usize| (c[i] as f32 * (1. - t) + d[i] as f32 * t) as u32;
    (channel(0) << 16) | (channel(1) << 8) | channel(2)
}
struct Bind {
    p: Vec3,
    n: Vec3,
    bone: usize,
    secondary: Option<(usize, f32)>,
}
impl Bind {
    fn position(&self, bones: &Bones) -> Vec3 {
        let a = bones[self.bone].transform_point3(self.p);
        self.secondary.map_or(a, |(bone, w)| {
            a.lerp(bones[bone].transform_point3(self.p), w)
        })
    }

    fn normal(&self, bones: &Bones) -> Vec3 {
        let a = bones[self.bone].transform_vector3(self.n);
        self.secondary
            .map_or(a, |(bone, w)| {
                a.lerp(bones[bone].transform_vector3(self.n), w)
            })
            .normalize_or_zero()
    }
}
struct Patch {
    mesh: Mesh,
    bind: Vec<Bind>,
}
#[derive(Default)]
struct Model {
    parts: Vec<Patch>,
}
impl Model {
    fn reserve(&mut self, triangles: usize) -> &mut Patch {
        if self
            .parts
            .last()
            .is_none_or(|p| p.mesh.indices.len() + triangles * 3 > 3600)
        {
            self.parts.push(Patch {
                mesh: Mesh {
                    vertices: vec![],
                    indices: vec![],
                    texture: None,
                },
                bind: vec![],
            });
        }
        self.parts.last_mut().unwrap()
    }
    fn panel<const N: usize>(&mut self, bone: usize, p: [Vec3; N], dye: u32) {
        let b = self.reserve(N - 2);
        let offset = b.bind.len() as u16;
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        for point in p {
            b.vertex(point, n, bone, dye);
        }
        for i in 1..N as u16 - 1 {
            b.mesh.indices.extend([offset, offset + i, offset + i + 1]);
        }
    }
    // Each cross section has its own centre, two radii, rigid attachment
    // and base colour. Shared edge loops maintain continuous bends.
    fn loft(&mut self, sections: &[Ring], sides: usize, dye: impl Fn(usize, f32, u32) -> u32) {
        let b = self.reserve((sections.len() - 1) * sides * 2);
        let start = b.bind.len();
        let point = |row: usize, a: f32| {
            let r = sections[row];
            let tangent =
                sections[(row + 1).min(sections.len() - 1)].p - sections[row.saturating_sub(1)].p;
            let up = tangent.cross(Vec3::X).normalize_or(Vec3::Y);
            let curve = |v: f32| v.signum() * v.abs().powf(if r.squared { 0.60 } else { 1.0 });
            r.p + Vec3::X * (r.w * curve(a.sin())) + up * (r.d * curve(a.cos()))
        };
        for (row, r) in sections.iter().enumerate() {
            for k in 0..=sides {
                let a = (k % sides) as f32 * TAU / sides as f32;
                let length =
                    point((row + 1).min(sections.len() - 1), a) - point(row.saturating_sub(1), a);
                let width = point(row, a + 0.05) - point(row, a - 0.05);
                let normal = length.cross(width).normalize_or_zero();
                b.vertex(point(row, a), normal, r.bone, dye(row, a, r.dye));
                b.bind.last_mut().unwrap().secondary = r.secondary;
                if sections[0].dye != LEATHER && sections[0].dye != INK {
                    let v = b.mesh.vertices.last_mut().unwrap();
                    v.normal.w = -76.; // brushed coat, not the untextured rank kit
                    v.uv = vec2(
                        k as f32 / sides as f32,
                        0.059 + 0.874 * row as f32 / (sections.len() - 1) as f32,
                    );
                }
                if row > 0 && k < sides {
                    let i = start + (row - 1) * (sides + 1);
                    let x = i + k;
                    let y = x + 1;
                    b.mesh.indices.extend(
                        [x, x + sides + 1, y, y, x + sides + 1, y + sides + 1].map(|v| v as u16),
                    );
                }
            }
        }
    }
}
impl Patch {
    fn vertex(&mut self, p: Vec3, n: Vec3, bone: usize, dye: u32) {
        let colour = if bone == FLOOR {
            [22, 21, 28, 68]
        } else {
            rgb(dye)
        };
        self.bind.push(Bind {
            p,
            n,
            bone,
            secondary: None,
        });
        self.mesh.vertices.push(Vertex {
            position: p,
            normal: n.extend(0.),
            uv: Vec2::ZERO,
            color: colour,
        });
    }
}
#[derive(Clone, Copy)]
struct Ring {
    p: Vec3,
    w: f32,
    d: f32,
    bone: usize,
    dye: u32,
    squared: bool,
    secondary: Option<(usize, f32)>,
}
fn blend(mut r: Ring, bone: usize, amount: f32) -> Ring {
    r.secondary = Some((bone, amount));
    r
}
fn square(mut r: Ring) -> Ring {
    r.squared = true;
    r
}
fn ring(p: Vec3, w: f32, d: f32, bone: usize, dye: u32) -> Ring {
    Ring {
        p,
        w,
        d,
        bone,
        dye,
        squared: false,
        secondary: None,
    }
}
fn flat(_: usize, _: f32, c: u32) -> u32 {
    c
}
fn fur(i: usize, a: f32, c: u32) -> u32 {
    let side = a.cos();
    // The guard hairs overlap across loft stations. Blend pale outer
    // flanks into a dense charcoal saddle, instead of ringwise banding.
    let run = i as f32;
    let grain = (a * 7. + run * 0.43).sin() * (a * 4. - run * 0.68).sin();
    let saddle = smooth((side + 0.07 * grain - 0.24) / 0.68);
    let exterior = tone(c, 0x8b8980, 0.47 + 0.086 * grain);
    let dorsal = tone(exterior, 0x383f40, saddle * (0.88 + grain * 0.09));
    let under = smooth((-side - 0.20 + 0.08 * grain) / 0.72);
    tone(dorsal, 0xbdb9a8, under * 0.81)
}
fn profile(y: f32, z: f32, w: f32, d: f32, bone: usize, dye: u32) -> Ring {
    ring(vec3(0., y, z), w, d, bone, dye)
}
// A strand cluster is a little folded ridge sealed into the coat, not a
// floating sheet. All root vertices are inside the loft; the tapered tip
// reaches just beyond it. No texture stage or alpha sorting is needed.
fn pelt_lock(
    m: &mut Model,
    bone: usize,
    attach: Option<(usize, f32)>,
    root: Vec3,
    across: Vec3,
    ridge: Vec3,
    tip: Vec3,
    dye: u32,
) {
    for (points, tint) in [
        ([root - across, ridge, tip], tone(dye, CREAM, 0.17)),
        ([ridge, root + across, tip], tone(dye, UMBER, 0.21)),
    ] {
        m.panel(bone, points, tint);
        if let Some(weight) = attach {
            let part = m.parts.last_mut().unwrap();
            for b in part.bind.iter_mut().rev().take(3) {
                b.secondary = Some(weight);
            }
        }
    }
}
fn shape(low: bool) -> Model {
    let mut m = Model::default();
    let sides = if low { 8 } else { 14 };
    let small = if low { 5 } else { 7 };
    for k in 0..sides {
        let p = |i: usize| {
            let a = i as f32 * TAU / sides as f32;
            vec3(3.7 * a.sin(), 0.23, 7.10 * a.cos())
        };
        m.panel(FLOOR, [vec3(0., 0.23, 0.), p(k + 1), p(k)], 0);
    }
    // Pronounced withers and a deep raked brisket descending to tall,
    // close-set forelegs. Taper the waist into the pelvis instead of
    // carrying a fox-shaped cylinder from shoulders to tail.
    m.loft(
        &[
            profile(8.78, -6.18, 0.47, 0.59, CORE, UMBER),
            profile(9.10, -5.19, 1.79, 2.10, CORE, RED),
            profile(9.59, -3.73, 2.36, 2.42, CORE, SUN),
            profile(9.41, -1.88, 1.78, 1.63, CORE, RED),
            profile(9.40, 0.03, 2.22, 2.78, CORE, RED),
            profile(9.52, 1.89, 2.82, 3.54, CORE, SUN),
            blend(profile(9.68, 3.28, 3.23, 3.80, CORE, RED), NECK, 0.17),
            blend(profile(9.66, 4.69, 2.47, 3.35, CORE, RED), NECK, 0.37),
            blend(profile(10.24, 6.11, 0.80, 1.05, CORE, CREAM), NECK, 0.62),
        ],
        sides,
        fur,
    );
    m.loft(
        &[
            profile(9.11, 1.78, 1.96, 2.65, CORE, UMBER),
            blend(profile(9.83, 2.77, 2.65, 3.16, CORE, RED), NECK, 0.39),
            blend(profile(10.25, 3.66, 2.79, 3.21, NECK, RED), CORE, 0.19),
            profile(11.03, 4.38, 2.73, 2.78, NECK, SUN),
            blend(profile(11.93, 5.30, 2.51, 2.31, NECK, RED), HEAD, 0.38),
            blend(profile(12.64, 6.24, 1.95, 1.75, HEAD, SUN), NECK, 0.31),
        ],
        sides,
        |i, a, c| tone(fur(i, a, c), CREAM, (-a.cos() - 0.14) * 1.25),
    );

    // The winter ruff lies backward with the grain. Short overlapping
    // ridges break the withers and hip contours at chase distance without
    // spreading color patches across the face or making a spiky mane.
    for sign in [-1., 1.] {
        let p = |x, y, z| vec3(x * sign, y, z);
        let lf = 2 + usize::from(!low);
        for i in 0..lf {
            let t = i as f32;
            pelt_lock(
                &mut m,
                NECK,
                Some((CORE, 0.52)),
                p(1.33 + t * 0.43, 12.57 - t * 0.58, 4.19 - t * 0.38),
                p(0.24, -0.18, 0.07),
                p(1.56 + t * 0.48, 12.76 - t * 0.58, 3.69 - t * 0.46),
                p(1.62 + t * 0.46, 12.57 - t * 0.68, 2.96 - t * 0.39),
                tone(RED, UMBER, t * 0.16),
            );
        }
        for i in 0..lf {
            let t = i as f32;
            pelt_lock(
                &mut m,
                CORE,
                None,
                p(1.52 + t * 0.25, 10.73 - t * 0.45, -3.27 - t * 0.24),
                p(0.14, -0.21, 0.08),
                p(1.70 + t * 0.24, 10.79 - t * 0.55, -3.83 - t * 0.24),
                p(1.72 + t * 0.23, 10.51 - t * 0.57, -4.48 - t * 0.20),
                tone(RED, CREAM, 0.16 + t * 0.05),
            );
        }
    }

    // Full cranium and pronounced zygomatic arches, followed by a long
    // squared muzzle. A separate fleshy mandible moves from a real
    // hinge; unlike the previous nose stack the bridge doesn't taper
    // toward a point in the top silhouette.
    m.loft(
        &[
            blend(profile(12.48, 4.69, 1.09, 1.23, HEAD, RED), NECK, 0.49),
            blend(profile(12.75, 5.85, 2.32, 1.70, HEAD, RED), NECK, 0.16),
            profile(12.79, 6.86, 2.49, 1.78, HEAD, SUN),
            profile(12.63, 7.76, 2.11, 1.45, HEAD, RED),
            square(profile(12.27, 8.59, 1.40, 1.11, HEAD, SUN)),
            square(profile(12.13, 9.49, 1.17, 0.81, HEAD, RED)),
            square(profile(12.08, 10.80, 1.07, 0.71, HEAD, UMBER)),
            square(profile(12.00, 11.95, 0.91, 0.54, HEAD, COAL)),
        ],
        sides,
        |i, a, c| {
            if i >= 4 {
                tone(c, CREAM, (-a.cos() - 0.2) * 1.1)
            } else {
                fur(i, a, c)
            }
        },
    );
    let jaw = [
        profile(11.55, 7.10, 0.47, 0.39, JAW, UMBER),
        square(profile(11.42, 8.21, 1.35, 0.62, JAW, UMBER)),
        square(profile(11.25, 9.40, 1.15, 0.48, JAW, RED)),
        square(profile(11.26, 10.70, 0.96, 0.42, JAW, RED)),
        square(profile(11.40, 11.80, 0.79, 0.25, JAW, COAL)),
    ];
    let jaw_low = [jaw[0], jaw[1], jaw[3], jaw[4]];
    m.loft(
        if low { &jaw_low } else { &jaw },
        if low { 5 } else { small },
        |_, a, c| tone(c, CREAM, (-a.cos() * 1.05).max(0.)),
    );
    m.loft(
        &[
            square(profile(12.04, 11.61, 0.95, 0.52, HEAD, INK)),
            square(profile(12.02, 12.11, 0.93, 0.51, HEAD, INK)),
            square(profile(11.99, 12.32, 0.75, 0.36, HEAD, COAL)),
            ring(NOSE_TIP, 0.01, 0.02, HEAD, INK),
        ],
        small,
        flat,
    );

    for side in [-1., 1.] {
        let q = |x, y, z| vec3(side * x, y, z);
        let ear = EARS + usize::from(side > 0.);
        // Wide, stout pinna with doubled-back cartilage at the rounded
        // tip and a deep opening. The tips do not dominate the silhouette.
        let outline = [
            q(0.84, 13.57, 7.13),
            q(1.05, 14.60, 6.92),
            q(1.39, 14.99, 6.36),
            q(1.75, 15.15, 6.18),
            q(2.11, 14.85, 6.20),
            q(2.32, 14.40, 6.29),
            q(2.35, 13.35, 6.46),
            q(1.56, 13.04, 6.87),
        ];
        let cup = q(1.67, 14.02, 6.48);
        let back = q(1.78, 14.48, 5.80);
        for k in 0..outline.len() {
            let a = outline[k];
            let b = outline[(k + 1) % outline.len()];
            m.panel(ear, [a, b, back], tone(UMBER, RED, 0.21 + k as f32 * 0.035));
            m.panel(
                ear,
                [b, a, cup],
                if [0, 1, 2, 7].contains(&k) {
                    0x77736b
                } else {
                    0x595352
                },
            );
            if !low && (1..=6).contains(&k) {
                m.panel(
                    ear,
                    [
                        a,
                        b,
                        b.lerp(cup, 0.17) + Vec3::Z * 0.06,
                        a.lerp(cup, 0.17) + Vec3::Z * 0.06,
                    ],
                    tone(RED, CREAM, 0.18),
                );
            }
        }
        // The zygomatic panel widens behind the eye. Three overlapping
        // tapered fur lobes make a true uneven ruff in both presets.
        m.loft(
            &[
                blend(
                    ring(q(2.78, 10.98, 4.72), 0.23, 0.38, HEAD, UMBER),
                    NECK,
                    0.61,
                ),
                blend(
                    ring(q(2.15, 11.88, 5.98), 0.87, 1.11, HEAD, RED),
                    NECK,
                    0.26,
                ),
                ring(q(1.81, 12.08, 7.06), 0.65, 0.94, HEAD, CREAM),
                ring(q(1.20, 11.84, 8.47), 0.27, 0.42, HEAD, SUN),
            ],
            if low { 5 } else { 8 },
            |_, a, c| tone(c, CREAM, (-a.cos() - 0.24) * 1.1),
        );
        for i in 0..if low { 3 } else { 5 } {
            let t = i as f32;
            let tips = [
                q(2.95 - 0.11 * t, 11.94 - 0.39 * t, 4.74 - 0.31 * t),
                q(2.22 - 0.17 * t, 11.51 - 0.44 * t, 4.91 - 0.34 * t),
            ];
            let tufts = [
                (
                    HEAD,
                    q(2.19, 12.38 - 0.47 * t, 6.45 - 0.25 * t),
                    q(2.54, 11.88 - 0.47 * t, 5.67 - 0.21 * t),
                    tips[0],
                    0x9ea194,
                ),
                (
                    NECK,
                    q(2.61, 11.47 - 0.44 * t, 3.91 - 0.24 * t),
                    q(2.30, 12.04 - 0.42 * t, 4.85 - 0.15 * t),
                    q(2.94 - 0.24 * t, 10.6 - 0.42 * t, 2.48 - 0.40 * t),
                    0x7c837b,
                ),
            ];
            for (bone, hi, lo, tip, tint) in tufts {
                let ridge = hi.lerp(lo, 0.64) + q(0.15, 0., -0.03);
                m.panel(bone, [hi, ridge, tip], tone(tint, CREAM, 0.31));
                m.panel(bone, [ridge, lo, tip], tone(tint, UMBER, 0.24));
            }
        }
        // Thin highlight following the lower lid and a high brow; don't
        // let an oversized pupil make a stylized dog expression.
        let eye = |u: f32, v: f32| {
            q(
                1.85 + 0.46 * u,
                13.04 + 0.43 * v + 0.11 * u,
                8.20 - 0.46 * u - 0.11 * v,
            )
        };
        let lid = [
            eye(-0.78, -0.08),
            eye(-0.30, 0.39),
            eye(0.48, 0.48),
            eye(0.80, 0.04),
            eye(0.34, -0.32),
            eye(-0.35, -0.32),
        ];
        let eyes = EYES + usize::from(side > 0.);
        let pupil = eye(0.02, 0.03) + q(0.05, 0., 0.06);
        for i in 0..6 {
            m.panel(eyes, [lid[i], lid[(i + 1) % 6], pupil], INK);
        }
        let gold = |u, v| eye(u, v) + q(0.064, 0., 0.073);
        m.panel(
            eyes,
            [gold(-0.27, 0.04), gold(0.05, -0.22), gold(0.33, 0.12)],
            GOLD_EYE,
        );
        m.panel(
            HEAD,
            [eye(-0.28, 0.66), eye(0.54, 0.69), eye(0.95, 0.27)],
            0x989d91,
        );
        // Black upper lip between two assemblies. Tiny canine teeth are
        // physically attached and appear only as the lower jaw opens.
        m.panel(
            HEAD,
            [
                q(0.89, 11.50, 11.83),
                q(1.14, 11.55, 10.54),
                q(1.37, 11.67, 9.06),
            ],
            INK,
        );
        m.panel(
            HEAD,
            [
                q(1.04, 11.55, 10.64),
                q(1.06, 11.57, 10.99),
                q(0.96, 11.19, 10.77),
            ],
            0xe5dfcc,
        );
        if !low {
            m.panel(
                JAW,
                [
                    q(0.92, 11.40, 10.10),
                    q(0.96, 11.39, 10.46),
                    q(0.91, 11.67, 10.35),
                ],
                0xd4ccbb,
            );
            m.panel(
                eyes,
                [gold(-0.19, 0.19), gold(-0.06, 0.23), gold(0.01, 0.11)],
                0xefe6cc,
            );
        }
    }
    // A weighty, low-set tail, not the lifted white fox brush.
    m.loft(
        &[
            profile(2.63, -12.98, 0.02, 0.03, BRUSH + 4, INK),
            profile(2.72, -12.23, 0.34, 0.39, BRUSH + 4, COAL),
            profile(3.14, -11.50, 0.55, 0.60, BRUSH + 4, UMBER),
            profile(3.71, -10.92, 0.68, 0.82, BRUSH + 3, UMBER),
            profile(4.68, -10.01, 0.80, 0.96, BRUSH + 3, RED),
            profile(5.48, -8.94, 0.91, 1.04, BRUSH + 2, SUN),
            profile(6.52, -7.90, 0.96, 1.11, BRUSH + 1, RED),
            profile(7.72, -6.47, 0.78, 0.97, BRUSH, RED),
            profile(8.67, -5.08, 0.64, 0.83, BRUSH, UMBER),
        ],
        if low { 7 } else { 12 },
        |i, a, c| {
            tone(
                c,
                COAL,
                0.17 + 0.28 * a.cos() + 0.084 * (a * 2.9).cos() + if i < 3 { 0.3 } else { 0. },
            )
        },
    );
    for k in 0..4 {
        let small = if low { 5 } else { 8 };
        let [root, knee, hock, paw] = rest(k);
        let j = LEGS + k * 4;
        let hind = k >= 2;
        let bulk = if hind { 1.41 } else { 1.13 };
        let leg = |p, w, d, b, c| ring(p, w, d, j + b, c);
        let mut contour = [
            leg(paw, 0.41, 0.44, 2, PAWS),
            leg(paw.lerp(hock, 0.51), 0.36, 0.35, 2, tone(COAL, RED, 0.36)),
            leg(hock, 0.43, 0.43, 2, tone(COAL, RED, 0.53)),
            leg(hock.lerp(knee, 0.48), 0.47, 0.48, 1, tone(COAL, RED, 0.69)),
            leg(hock.lerp(knee, 0.78), 0.57, 0.59, 1, UMBER),
            leg(knee, 0.66, 0.71 * bulk, 1, RED),
            leg(knee.lerp(root, 0.55), 0.78, 1.16 * bulk, 0, SUN),
            leg(root, 0.99, 1.13 * bulk, 0, RED),
            leg(root + Vec3::Y * 1.01, 0.41, 0.49, 0, RED),
        ];
        // Silhouette-neutral reduction: discard only two interpolants,
        // never a joint or the paw contact loop.
        if low {
            contour[3] = contour[2];
            contour[2] = contour[0];
        }
        m.loft(if low { &contour[2..] } else { &contour }, small, flat);
        m.loft(
            &[
                leg(paw + vec3(0., -0.11, -0.41), 0.2, 0.26, 3, COAL),
                leg(paw + vec3(0., -0.09, 0.02), 0.74, 0.51, 3, PAWS),
                leg(paw + vec3(0., -0.22, 0.67), 0.82, 0.41, 3, PAWS),
                leg(paw + vec3(0., -0.23, 1.17), 0.45, 0.15, 3, INK),
            ],
            small,
            flat,
        );
    }
    // Fitted two-strap working harness. No blanket, lantern, face
    // jewellery or saturated cloth covers the wolf's anatomy.
    let withers = |a: f32, offset: f32, grow: f32| {
        vec3(
            (2.82 + grow) * a.sin(),
            9.47 + (3.43 + grow) * a.cos(),
            2.92 + offset + 1.34 * (1. - a.cos()),
        )
    };
    let steps = if low { 8 } else { 12 };
    for i in 0..steps {
        let a = -2.30 + 4.60 * i as f32 / steps as f32;
        let b = -2.30 + 4.60 * (i + 1) as f32 / steps as f32;
        for (l, r, c) in [
            (-0.33, -0.26, EDGE),
            (-0.26, 0.28, LEATHER),
            (0.28, 0.36, EDGE),
        ] {
            m.panel(
                CORE,
                [
                    withers(a, l, 0.13),
                    withers(b, l, 0.13),
                    withers(b, r, 0.13),
                    withers(a, r, 0.13),
                ],
                c,
            );
        }
    }
    for sign in [-1., 1.] {
        // Hand-fit each brace to the shape of the brisket; there is no
        // flat triangle suspended outside the chest at the lower join.
        let anchors = [
            (2.87, 10.01, 3.50),
            (2.63, 9.58, 4.40),
            (1.79, 9.02, 5.27),
            (0.94, 8.91, 5.79),
            (0.0, 9.02, 6.06),
        ];
        let p = |i: usize, w: f32| {
            let (x, y, z) = anchors[i];
            vec3(sign * (x + w * 0.12 * x / 2.87), y + 0.25 * w, z + 0.14 * w)
        };
        for i in 0..4 {
            let a = i;
            let b = i + 1;
            m.panel(
                CORE,
                [p(a, -0.8), p(b, -0.8), p(b, 0.8), p(a, 0.8)],
                LEATHER,
            );
            if !low {
                m.panel(
                    CORE,
                    [
                        p(a, -0.8),
                        p(b, -0.8),
                        p(b, -0.60) + Vec3::Z * 0.06,
                        p(a, -0.60) + Vec3::Z * 0.06,
                    ],
                    EDGE,
                );
            }
        }
    }
    ward::buckle(&mut m, CORE, vec3(0., 9.02, 6.23), Vec3::X, 0.56, SILVER);
    m
}
const GOLD_EYE: u32 = 0xe8bd75;
const NOSE_TIP: Vec3 = vec3(0., 11.99, 12.38);
const HINGE: Vec3 = vec3(0., 11.75, 7.34);

type Bones = [Mat4; JOINTS];
fn rest(k: usize) -> [Vec3; 4] {
    let side = if k % 2 == 0 { -1. } else { 1. };
    let x = side * 1.68;
    if k < 2 {
        [
            vec3(x, 10.10, 3.84),
            vec3(x, 6.29, 2.76),
            vec3(x, 2.16, 4.16),
            vec3(x, 0.64, 4.27),
        ]
    } else {
        [
            vec3(x, 9.51, -4.11),
            vec3(x, 6.06, -1.87),
            vec3(x, 3.04, -5.10),
            vec3(x, 0.64, -4.53),
        ]
    }
}
fn rotate(pivot: Vec3, q: Quat) -> Mat4 {
    Mat4::from_rotation_translation(q, pivot - q * pivot)
}
fn map_segment(a: Vec3, b: Vec3, from: Vec3, to: Vec3) -> Mat4 {
    let q = Quat::from_rotation_arc((b - a).normalize(), (to - from).normalize());
    Mat4::from_rotation_translation(q, from - q * a)
}
fn smooth(x: f32) -> f32 {
    let t = x.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
const STANCE: f32 = 0.42;
const STRIDE: f32 = 20.;
const WOLF_SCALE: f32 = 1.46;
pub const WOLF_STRIDE: f32 = STRIDE * WOLF_SCALE;
fn paw_path(phase: f32) -> (f32, f32, f32) {
    let phase = phase.rem_euclid(1.);
    let span = STRIDE * STANCE;
    if phase <= STANCE {
        return ((STANCE * 0.5 - phase) * STRIDE, 0., 0.);
    }
    let u = (phase - STANCE) / (1. - STANCE);
    let h = (PI * u).sin().powi(2);
    // Match the stance's back-sweep velocity at both ends. Hermite
    // tangents roll the toes off smoothly instead of reversing at lift.
    let tangent = u * (1. - u) * (1. - 2. * u);
    let advance = (smooth(u) - 0.5) * span - STRIDE * (1. - STANCE) * tangent;
    (advance, 2.02 * h, h * (0.68 - 0.54 * u))
}
/// World travel belongs to the follower. This local track controls only
/// weight, pitch and the limbs. It uses one normalized age per action so
/// a slow frame cannot delay the contact relative to the authority.
#[derive(Clone, Copy, Default)]
struct Action {
    blend: f32,
    prep: f32,
    spring: f32,
    flight: f32,
    reach: f32,
    land: f32,
    tuck: f32,
    ward: f32,
    brace: f32,
    draw: f32,
    call: f32,
    ember: f32,
    bite_open: f32,
    bite_close: f32,
    recoil: f32,
    settle: f32,
}
impl Action {
    fn at(pounce: Option<f32>, guard: Option<f32>, ward: Option<f32>) -> Self {
        let pulse = |t: f32, a: f32, top: f32, hold: f32, b: f32| {
            smooth((t - a) / (top - a)) * smooth((b - t) / (b - hold))
        };
        let t = pounce.unwrap_or(0.).clamp(0., 1.);
        let g = guard.unwrap_or(0.).clamp(0., 1.);
        let leap = pulse(t, 0., 0.12, 0.82, 1.);
        let w = ward.unwrap_or(0.).clamp(0., 1.);
        let ember = pulse(w, 0., 0.135, 0.77, 1.) * (1. - leap);
        let ward = (1. - ember) * pulse(g, 0., 0.18, 0.77, 1.) * (1. - leap);
        let brace = (1. - ember) * pulse(g, 0., 0.10, 0.11, 0.33) * (1. - leap);
        Self {
            blend: (leap + ward + ember).min(1.),
            ember,
            draw: pulse(w, 0., 0.144, 0.165, 0.34) * (1. - leap),
            call: pulse(w, 0.158, 0.348, 0.448, 0.854) * (1. - leap),
            prep: pulse(t, 0., 0.13, 0.16, 0.286),
            spring: pulse(t, 0.148, 0.28, 0.31, 0.47),
            flight: pulse(t, 0.208, 0.384, 0.398, 0.617),
            reach: pulse(t, 0.27, 0.46, 0.50, 0.714),
            land: pulse(t, 0.525, 0.665, 0.687, 0.966),
            tuck: pulse(t, 0.421, 0.56, 0.606, 0.695),
            bite_open: pulse(t, 0.235, 0.465, 0.515, 0.600),
            bite_close: pulse(t, 0.514, 0.598, 0.632, 0.79),
            recoil: pulse(g, 0., 0.080, 0.103, 0.276) * (1. - leap) * (1. - ember),
            settle: pulse(t, 0.664, 0.750, 0.781, 0.923),
            ward,
            brace,
        }
    }
    fn pitch(self) -> f32 {
        -0.27 * self.spring
            + 0.20 * self.reach
            + 0.06 * self.bite_close
            + 0.136 * self.land
            + 0.114 * self.ward
            + 0.19 * self.draw
            - 0.122 * self.call
    }
    fn lift(self) -> f32 {
        4.73 * self.flight
            - 1.96 * self.prep
            - 1.66 * self.land
            - 1.74 * self.ward
            - 0.52 * self.brace
            + 0.42 * self.settle
            - 1.64 * self.draw
            - 0.61 * self.ember
            - 0.32 * self.call
    }
    fn paw(self, k: usize, age: f32, guarding: f32) -> (Vec3, f32) {
        let side = if k % 2 == 0 { -1. } else { 1. };
        let hind = k >= 2;
        let s = if hind { -1. } else { 1. };
        // Weight follows the feet rather than sliding both pairs out.
        // Each diagonal takes a short loaded step then holds its ground.
        let foot_start = if k == 0 || k == 3 { 0.032 } else { 0.091 };
        let set = ((guarding - foot_start) / 0.24).clamp(0., 1.);
        let planted = smooth(set);
        let guard_step = (set * PI).sin().powi(2) * self.ward;
        let y = 0.51 * guard_step
            + if hind {
                4.21 * self.flight + 1.83 * self.tuck
            } else {
                // Forefeet lead the takeoff and plant on the hit (12/20).
                let toe_down = if k == 0 { 0.575 } else { 0.600 };
                4.38 * smooth((age - 0.141) / 0.189) * smooth((toe_down - age) / 0.206)
                    + 0.72 * self.spring
                    + if k == 1 { 2.16 * self.draw } else { 0. }
            };
        let stride = if hind {
            -3.36 * self.flight + 0.61 * self.tuck + 0.65 * self.land
        } else {
            -1.44 * self.spring + 3.56 * self.reach + 0.73 * self.land
        };
        // Widen forefeet first, then settle with weight on the heels.
        // The driving leg trails the partner by a few centimetres.
        let x = side
            * (planted * self.ward * if hind { 0.68 } else { 1.25 }
                + self.ember * 0.43
                + self.land * 0.56
                + self.reach * 0.41);
        let z = stride
            + planted * self.ward * (0.99 * s + side * 0.51)
            + self.flight * side * 0.47
            + self.ember * if hind { -0.26 } else { 0.63 }
            - if k == 1 { 1.21 * self.draw } else { 0. };
        let roll = 0.17 * guard_step
            + if hind {
                0.62 * self.flight + 0.51 * self.tuck
            } else {
                0.94 * self.spring - 0.21 * self.reach + if k == 1 { 0.66 * self.draw } else { 0. }
            };
        (vec3(x, y, z), roll)
    }
}
#[cfg(test)]
fn rig(time: f32, stride: f32, moving: f32, assist: f32) -> Bones {
    combat(time, stride, moving, assist, None, None)
}

#[cfg(test)]
fn combat(
    time: f32,
    stride: f32,
    moving: f32,
    assist: f32,
    pounce: Option<f32>,
    guard: Option<f32>,
) -> Bones {
    animate(time, stride, moving, assist, pounce, guard, None)
}
// Idle attention has a quick orientation, a genuine hold, and a slower
// release. No movement/action changes the cycle phase. Unlike a sine,
// repeated idle frames do not keep drifting the animal's line of sight.
fn idle_attention(time: f32) -> f32 {
    let t = (time + 0.38).rem_euclid(10.4);
    let glancing = |at: f32, on: f32, hold: f32, off: f32| {
        smooth((t - at) / on) * (1. - smooth((t - hold) / off))
    };
    0.91 * glancing(0.75, 0.27, 1.88, 0.73) - 1.0 * glancing(3.91, 0.34, 5.07, 0.91)
        + 0.52 * glancing(7.85, 0.34, 8.77, 0.62)
}

fn animate(
    time: f32,
    stride: f32,
    moving: f32,
    assist: f32,
    pounce: Option<f32>,
    guard: Option<f32>,
    ward: Option<f32>,
) -> Bones {
    let action = Action::at(pounce, guard, ward);
    let age = pounce.unwrap_or(0.).clamp(0., 1.);
    let calm = 1. - action.blend;
    let mut m = [Mat4::IDENTITY; JOINTS];
    let move_weight = moving.clamp(0., 1.) * calm;
    let alert = assist.clamp(0., 1.) * calm;
    let pulse = (1. - alert) * PI;
    let spring = pulse.sin().powi(2);
    let t = stride.rem_euclid(1.);
    let step = t * TAU;
    let slow = (time * 1.39).sin();
    let resting = calm * (1. - move_weight) * (1. - alert * 0.87);
    let listen = resting * idle_attention(time);
    let sniff = resting * (time * 0.51 - 0.43).cos().max(0.).powi(13);
    let look = 0.73 * listen;
    let breath = (time * 1.77 + 0.48 * (time * 0.51).sin()).sin();
    let bow = alert.powi(3) * 0.19 - spring * 0.08;
    let turn = Quat::from_rotation_y;
    let tilt = Quat::from_rotation_x;
    let bank = Quat::from_rotation_z;
    let centre = vec3(0., 8.69, 0.);
    let sink = 0.53 * move_weight * (0.5 + 0.5 * (step * 2. - 0.95).cos());
    let shift = vec3(
        0.19 * step.cos() * move_weight + 0.30 * listen - 0.14 * sniff,
        0.16 * breath - sink - 0.36 * alert.powi(3) + action.lift(),
        -0.92 * action.prep - 0.63 * action.ward + 0.83 * action.land
            - 0.73 * action.ember
            - 0.28 * action.recoil,
    );
    m[CORE] = Mat4::from_translation(shift)
        * rotate(
            centre,
            tilt(0.068 * move_weight * (step - 0.26).sin() + bow + action.pitch())
                * turn(0.043 * move_weight * step.cos())
                * bank(
                    0.027 * step.sin() * move_weight - 0.046 * listen
                        + 0.11 * action.draw
                        + 0.054 * action.flight,
                ),
        );
    m[NECK] = m[CORE]
        * Mat4::from_translation(vec3(
            0.,
            -0.15 * action.bite_close - 0.18 * action.recoil,
            0.51 * action.bite_open + 0.49 * action.bite_close + 0.16 * sniff
                - 0.56 * action.recoil
                - 0.27 * action.settle,
        ))
        * rotate(
            vec3(0., 9.52, 3.53),
            turn(look * 0.46)
                * tilt(
                    // The head and neck counter the withers rather than
                    // nodding in lockstep, keeping the gaze ahead in trot.
                    0.035 * slow - 0.059 * move_weight * (step - 0.47).sin() + 0.31 * sniff
                        - 0.23 * spring
                        + 0.28 * action.prep
                        + 0.42 * action.ward
                        + 0.17 * action.land
                        + 0.21 * action.flight
                        + 0.21 * action.draw
                        - 0.26 * action.call,
                ),
        );
    m[HEAD] = m[NECK]
        * rotate(
            vec3(0., 12.28, 5.94),
            turn(look * 0.56)
                * tilt(
                    0.056 * slow + 0.056 * move_weight + 0.31 * sniff
                        - 0.091 * spring
                        - 0.67 * action.pitch()
                        - 0.30 * action.ward
                        + 0.11 * action.recoil
                        - 0.10 * action.settle
                        - 0.15 * action.flight
                        - 0.39 * action.call,
                )
                * bank(-0.135 * listen - 0.09 * action.ember),
        );
    let quiet_pant = move_weight * (0.05 + 0.045 * (time * 10.).sin());
    let idle_part = 0.024 + quiet_pant + 0.014 * breath.max(0.) * resting;
    let open_jaw = (idle_part + 0.59 * action.call + 0.55 * action.bite_open + 0.13 * action.brace
        - 0.25 * action.bite_close)
        .clamp(0.021, 0.60);
    m[JAW] = m[HEAD] * rotate(HINGE, tilt(open_jaw));
    for i in 0..2 {
        let side = if i == 0 { -1. } else { 1. };
        let twitch = (time * 2.01 + side * 0.97).cos().max(0.).powi(20);
        let scout = side * listen;
        let blink = |period: f32, at: f32, width: f32| {
            let phase = (time + at).rem_euclid(period);
            smooth(1. - (phase - width).abs() / width)
        };
        let closing = (blink(4.45, 0.53, 0.094).max(blink(9.83, 0.28, 0.065)) * calm
            + 0.85 * action.bite_close
            + 0.36 * action.brace)
            .min(0.98);
        let lid_at = vec3(side * 1.85, 13.04, 8.20);
        m[EYES + i] = m[HEAD]
            * Mat4::from_translation(lid_at)
            * Mat4::from_scale(vec3(1., 1. - closing, 1.))
            * Mat4::from_translation(-lid_at);
        m[EARS + i] = m[HEAD]
            * rotate(
                vec3(side * 1.74, 13.62, 6.49),
                turn(side * 0.20 * twitch + 0.20 * scout)
                    * tilt(
                        -0.13 * move_weight + 0.08 * spring + 0.13 * sniff
                            - 0.77 * action.flight
                            - 0.64 * action.ward
                            - 0.42 * action.brace
                            - 0.57 * action.draw
                            - 0.30 * action.call,
                    )
                    * bank(side * (0.1 * spring - 0.14 * twitch - 0.36 * action.ward)),
            );
    }
    m[FLOOR] = Mat4::from_scale(vec3(
        1. - 0.28 * action.flight,
        1.,
        1. - 0.19 * action.flight,
    ));
    let mut parent = m[CORE];
    for (i, (y, z)) in [
        (8.67, -5.08),
        (7.72, -6.47),
        (6.52, -7.90),
        (5.48, -8.94),
        (3.71, -10.92),
    ]
    .into_iter()
    .enumerate()
    {
        let phase = time * 2.02 - i as f32 * 0.43;
        let sweep = phase.sin() * (0.077 + 0.017 * alert)
            + 0.042 * step.cos() * move_weight
            + 0.238 * action.ward
            - 0.278 * action.ember
            + 0.052 * action.reach;
        let rise = 0.033 * phase.cos()
            + 0.044 * move_weight
            + 0.116 * spring
            + (0.136 * action.draw
                + 0.31 * action.call
                + 0.099 * action.ember
                + 0.19 * action.prep
                + 0.23 * action.spring
                + 0.067 * action.ward
                - 0.028 * action.land)
                / (1. + i as f32);
        parent *= rotate(vec3(0., y, z), turn(sweep) * tilt(rise));
        m[BRUSH + i] = parent;
    }
    // Diagonal trot. Each planted paw moves back by exactly the distance
    // travelled by the body. The front elbows and back knees bend opposite ways.
    for k in 0..4 {
        let [base, joint, heel, sole] = rest(k);
        let hind = k >= 2;
        let phase = t + if k == 1 || k == 2 { 0.5 } else { 0. } + if hind { 0.04 } else { 0. };
        let (advance, lift, roll) = paw_path(phase);
        let shoulder = m[CORE].transform_point3(base);
        let (action_paw, action_roll) = action.paw(k, age, guard.unwrap_or(0.));
        let roll = roll * move_weight + action_roll;
        let paw = sole + vec3(0., lift, advance) * move_weight + action_paw;
        let ankle = paw + tilt(roll) * (heel - sole);
        let direction = (ankle - shoulder).normalize();
        let upper = base.distance(joint);
        let lower = joint.distance(heel);
        let d = shoulder
            .distance(ankle)
            .clamp((upper - lower).abs() + 0.005, upper + lower - 0.005);
        let along = (upper * upper - lower * lower + d * d) / (2. * d);
        let bend = direction.cross(Vec3::X).normalize_or(Vec3::Z) * if hind { 1. } else { -1. };
        let middle =
            shoulder + direction * along + bend * (upper * upper - along * along).max(0.).sqrt();
        let i = LEGS + 4 * k;
        m[i] = map_segment(base, joint, shoulder, middle);
        m[i + 1] = map_segment(joint, heel, middle, ankle);
        m[i + 2] = map_segment(heel, sole, ankle, paw);
        m[i + 3] = Mat4::from_translation(paw - sole) * rotate(sole, tilt(roll));
    }
    m
}
/// A single linear fibre sample is shared by the head, limbs, brush and
/// torso. White gutters allow plain metal and silk on the same draw.
fn fibre_atlas() -> Image {
    let mut map = Image::gen_image_color(128, 128, WHITE);
    // Broad agouti banding under slanted fine guard hairs. Wrap the
    // cross-fibre axis and retain the white material corner at (0,0).
    let noise = |x: u32, y: u32| {
        let mut h = x.wrapping_mul(0x9e37_79b9) ^ y.wrapping_mul(0x85eb_ca77);
        h = (h ^ (h >> 15)).wrapping_mul(0x7feb_352d);
        f32::from(((h ^ (h >> 16)) >> 24) as u8) / 255.
    };
    for y in 4..124 {
        for x in 0..128 {
            let v = y as f32 * 0.077;
            let u = x as f32 * TAU / 128.;
            let grain = noise(x, y) - 0.5;
            let bend = 0.016 * (v - 2. * u).cos() + 0.046 * (0.91 * v + 4. * u).sin();
            let direction = u + bend;
            let bundle = (43. * direction + 0.18 * v).cos().powi(3);
            let awn = (27. * direction - 0.40 * v + 0.7 * (v * 1.1).sin()).cos();
            let band = (11. * u + 0.54 * v + (u * 4. - v).cos()).cos();
            let shade = (0.91 + 0.045 * bundle + 0.029 * awn + 0.054 * band + 0.072 * grain)
                .clamp(0.68, 1.);
            map.set_pixel(x, y, Color::new(shade, shade * 0.991, shade * 0.979, 1.));
        }
    }
    map
}
pub struct Fox {
    kit: ward::RankKit,
    aura: ward::Ward,
    parts: Vec<Patch>,
}
impl Fox {
    pub fn new(low: bool) -> Self {
        let mut body = shape(low);
        let kit = ward::RankKit::dress(&mut body, low);
        let mut parts = body.parts;
        let tx = Texture2D::from_image(&fibre_atlas());
        super::mipmap(&tx, false);
        for b in &mut parts {
            b.mesh.texture = Some(tx.clone());
        }
        Self {
            parts,
            kit,
            aura: ward::Ward::new(low),
        }
    }
    /// Facing is a world-space direction. Stride is travel in WOLF_STRIDE-unit
    /// cycles, moving is gait blend, and assist counts down from 1 to 0.
    #[allow(dead_code)]
    pub fn draw(&mut self, at: Point, facing: Point, stride: f32, moving: f32, assist: f32) {
        self.draw_combat(at, facing, stride, moving, assist, None, None, None, 1);
    }
    /// Pounce, guard and ward are normalized ages, unlike assist's countdown.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_combat(
        &mut self,
        at: Point,
        facing: Point,
        stride: f32,
        moving: f32,
        assist: f32,
        pounce: Option<f32>,
        guard: Option<f32>,
        ward: Option<f32>,
        level: u8,
    ) {
        let deck = if (RIVER_LEFT..RIVER_RIGHT).contains(&at.x) {
            6.4
        } else {
            0.9
        };
        let base = Mat4::from_rotation_translation(
            Quat::from_rotation_y(facing.x.atan2(facing.z)),
            super::pos(at, deck),
        );
        self.kit.select(self.parts.last_mut().unwrap(), level);
        let mut bones = animate(
            (get_time() % 3600.) as f32,
            stride,
            moving,
            assist,
            pounce,
            guard,
            ward,
        );
        let animal = base * Mat4::from_scale(Vec3::splat(WOLF_SCALE));
        for m in &mut bones {
            *m = animal * *m;
        }
        let act = Action::at(pounce, guard, ward);
        for b in &mut self.parts {
            for (v, p) in b.mesh.vertices.iter_mut().zip(&b.bind) {
                v.position = p.position(&bones);
                v.normal = p.normal(&bones).extend(v.normal.w);
                if p.bone == FLOOR {
                    v.color[3] = (68. - 46. * act.flight) as u8;
                }
            }
            draw_mesh(&b.mesh);
        }
        if let Some(t) = ward.filter(|&t| t > 0.06 && t < 1.) {
            self.aura.sample(base, t);
            draw_mesh(&self.aura.mesh);
        } else if let Some(t) = guard.filter(|&t| (0.03..0.88).contains(&t)) {
            self.aura.reaction(base, t, true);
            draw_mesh(&self.aura.mesh);
        } else if (0.05..0.97).contains(&assist) {
            self.aura.reaction(base, 1. - assist, false);
            draw_mesh(&self.aura.mesh);
        }
    }
}

#[cfg(test)]
#[test]
fn graded_wolf_coat_has_a_darker_saddle_without_flat_black_white() {
    let light = |c: u32| rgb(c)[..3].iter().map(|&v| v as u16).sum::<u16>();
    for i in 0..8 {
        let shade = light(fur(i, 0., RED));
        let side = light(fur(i, PI * 0.5, RED));
        let underside = light(fur(i, PI, RED));
        assert!(shade > 150 && side > shade + 80 && underside > side + 50);
        assert!(underside < 600);
    }
}

#[cfg(test)]
#[test]
fn idle_look_holds_a_direction_then_gives_way_to_live_contact() {
    assert!(idle_attention(1.0) > 0.85);
    assert_eq!(idle_attention(1.0), idle_attention(1.2));
    assert!(idle_attention(4.2) < -0.95);
    assert!(idle_attention(6.0).abs() < 0.001);
    let p = animate(1., 0., 0., 0., Some(0.60), None, None)[HEAD].transform_point3(NOSE_TIP);
    let q = animate(4.2, 0., 0., 0., Some(0.60), None, None)[HEAD].transform_point3(NOSE_TIP);
    assert!((p.z - q.z).abs() < 0.35);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn guard_recoil_and_landing_overshoot_end_before_free_motion() {
        let guard = |t| Action::at(None, Some(t), None).recoil;
        let land = |t| Action::at(Some(t), None, None).settle;
        assert!(guard(0.10) > 0.95 && guard(0.37) == 0.);
        assert!(land(0.75) > 0.95 && land(0.60) == 0. && land(1.) == 0.);
        let pose = |t| combat(0.83, 0.37, 1., 0.1, Some(t), None);
        for t in [0.60, 0.75] {
            for k in 0..2 {
                let paw = rest(k)[3];
                assert!((pose(t)[LEGS + k * 4 + 3].transform_point3(paw).y - paw.y).abs() < 0.001);
            }
        }
    }

    #[test]
    fn neck_skin_blends_and_lid_action_stay_local_to_the_head() {
        let low = shape(true);
        let blends = low
            .parts
            .iter()
            .flat_map(|p| &p.bind)
            .filter(|v| v.secondary.is_some())
            .count();
        assert!(blends >= 60);
        let pivot = vec3(-1.85, 13.04, 8.20);
        let height = |t: f32| {
            let m = rig(t, 0., 0., 0.);
            m[EYES]
                .transform_point3(pivot + Vec3::Y)
                .distance(m[EYES].transform_point3(pivot))
        };
        assert!(height(2.) > 0.98);
        assert!(height(4.014) < 0.12);
    }

    #[test]
    fn bite_closes_on_contact_and_guard_steps_asynchronously() {
        let jaw_tip = vec3(0., 11.4, 11.8);
        let gap = |t| {
            let pose = combat(1., 0., 0., 0., Some(t), None);
            pose[JAW]
                .transform_point3(jaw_tip)
                .distance(pose[HEAD].transform_point3(jaw_tip))
        };
        assert!(gap(0.485) > 2.3);
        assert!(gap(0.600) < 0.17);
        let pose = combat(1., 0., 0., 0., None, Some(0.115));
        let lifted =
            |k: usize| pose[LEGS + k * 4 + 3].transform_point3(rest(k)[3]).y - rest(k)[3].y;
        assert!(lifted(0) - lifted(1) > 0.17);
        let out = |phase| paw_path(phase).0;
        let eps = 0.0004;
        for step in [0., STANCE] {
            let before = (out(step) - out(step - eps)) / eps;
            let after = (out(step + eps) - out(step)) / eps;
            assert!((before + STRIDE).abs() < 0.25 && (after + STRIDE).abs() < 0.25);
        }
    }

    #[test]
    fn wolf_anatomy_is_larger_and_remains_in_contact_with_foothold() {
        let low = shape(true);
        let bind = low.parts.iter().flat_map(|b| &b.bind);
        let max = |part| {
            bind.clone()
                .filter(|p| p.bone == part)
                .map(|p| p.p.y)
                .fold(0., f32::max)
        };
        assert!((21.99..=22.25).contains(&(max(EARS) * WOLF_SCALE)));
        assert!((max(EARS) - max(HEAD)) * WOLF_SCALE < 2.2);
        assert!(max(BRUSH + 4) <= max(CORE) * 0.4);
        let basis = animate(0., 0., 0., 0., Some(0.60), None, None);
        let contact = basis[HEAD].transform_point3(NOSE_TIP) * WOLF_SCALE;
        eprintln!("Wolf nose at live contact: {contact:?}");
        assert!((16. ..=23.).contains(&contact.z));
    }
    #[test]
    fn fox_batches_and_animation_are_bounded() {
        for low in [true, false] {
            let f = shape(low);
            let tris = f
                .parts
                .iter()
                .map(|b| b.mesh.indices.len() / 3)
                .sum::<usize>();
            println!(
                "Fox: low {low}, {} batches, {tris} triangles",
                f.parts.len()
            );
            assert!(tris <= if low { 1200 } else { 2400 });
            if low {
                assert_eq!(f.parts.len(), 1);
            }
            for b in &f.parts {
                assert!(b.mesh.indices.len() <= 3600);
                assert!(b.mesh.indices.iter().all(|&i| (i as usize) < b.bind.len()));
                assert_eq!(b.mesh.vertices.len(), b.bind.len());
                for i in 0..=30 {
                    let phase = i as f32 / 30.;
                    let bones = rig(phase * 5., phase, 1., phase);
                    for p in &b.bind {
                        let pos = p.position(&bones);
                        assert!(pos.is_finite() && pos.length() < 24.);
                        assert!(pos.y >= -0.08, "paw below ground {pos} on bone {}", p.bone);
                    }
                }
            }
        }
    }
    #[test]
    fn fox_diagonal_pairs_plant_and_assist_does_not_translate_paws() {
        for k in 0..4 {
            let sole = rest(k)[3];
            let i = LEGS + k * 4 + 3;
            for alert in [0., 0.5, 1.] {
                let m = rig(0., 0., 0., alert);
                assert!(m[i].transform_point3(sole).distance(sole) < 0.001);
            }
            let shift = [0., 0.5, 0.54, 0.04][k];
            for j in 0..=10 {
                let t = 0.03 + j as f32 * 0.035;
                let pose = rig(1., t - shift, 1., 0.);
                let paw = pose[i].transform_point3(sole);
                assert!((paw.y - sole.y).abs() < 0.001);
                assert!((paw.z - sole.z + STRIDE * (t - 0.5 * STANCE)).abs() < 0.001);
            }
        }
    }
    #[test]
    fn pounce_and_ward_land_exactly_and_return_to_the_free_gait() {
        let sample = |p, g| combat(0.83, 0.37, 0.9, 0.41, p, g);
        for t in [0., 1.] {
            assert_eq!(sample(None, None), sample(Some(t), None));
            assert_eq!(sample(None, None), sample(None, Some(t)));
        }
        let leap = sample(Some(0.39), None);
        let strike = sample(Some(0.60), None);
        let settle = sample(Some(0.70), None);
        let guard = sample(None, Some(0.46));
        let center = vec3(0., 8.69, 0.);
        assert!(leap[CORE].transform_point3(center).y > center.y + 4.);
        assert!(guard[CORE].transform_point3(center).y < center.y - 1.5);
        for k in 0..4 {
            let foot = rest(k)[3];
            let contact = |pose: &Bones| pose[LEGS + k * 4 + 3].transform_point3(foot);
            assert!(contact(&leap).y > foot.y + 3.);
            if k < 2 {
                assert!((contact(&strike).y - foot.y).abs() < 0.001);
                assert!(contact(&strike).z > foot.z + 1.5);
            } else {
                assert!(contact(&strike).y > foot.y + 1.);
            }
            assert!((contact(&settle).y - foot.y).abs() < 0.001);
            assert!((contact(&guard).y - foot.y).abs() < 0.001);
            assert!(contact(&guard).x.abs() > foot.x.abs() + 0.6);
            assert!(contact(&guard).distance(contact(&sample(None, Some(0.73)))) < 0.001);
        }
    }
    #[test]
    fn planted_and_midair_contacts_stay_above_the_floor_across_both_meshes() {
        for low in [true, false] {
            let model = shape(low);
            for i in 0..=200 {
                let t = i as f32 / 200.;
                for (p, g) in [(Some(t), None), (None, Some(t)), (Some(t), Some(1. - t))] {
                    let m = combat(t * 3., t * 2., 1., 0.4, p, g);
                    for b in model.parts.iter().flat_map(|b| &b.bind) {
                        let point = b.position(&m);
                        assert!(point.is_finite() && point.length() < 27.);
                        assert!(
                            point.y >= -0.08,
                            "underground {point} joint {} at {p:?} {g:?}",
                            b.bone
                        );
                    }
                }
            }
        }
    }
}
