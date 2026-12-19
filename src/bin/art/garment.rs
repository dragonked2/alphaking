//! Three independent silhouettes in the same 66-joint courier bind space.
//! Jade wears a fitted crossover; the scholar and the gate traveller have
//! separate patterns in drape.rs. All tailoring, normals, and weave
//! coordinates are computed once, never when a character changes direction.
#[path = "drape.rs"]
mod drape;
#[path = "regalia.rs"]
mod regalia;
use super::relief::{KNOTS, PINES, REEDS};
use super::{JOINTS, Rig, SCALE, School};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const COTTON: f32 = -31.;
const HIDE: f32 = -32.;
const BRASS: f32 = -27.;
const INDIGO: Vec3 = vec3(73., 104., 115.);
const LINEN: Vec3 = vec3(205., 191., 158.);
const SLATE: Vec3 = vec3(58., 66., 74.);
const MADDER: Vec3 = vec3(173., 72., 43.);
const LEATHER: Vec3 = vec3(99., 61., 42.);
const BRONZE: Vec3 = vec3(193., 141., 78.);
fn ramp(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn circle(a: f32) -> Vec3 {
    vec3(a.sin(), 0., a.cos())
}

#[derive(Clone, Copy)]
struct Link(usize, usize, f32);
impl Link {
    fn single(i: usize) -> Self {
        Self(i, i, 0.)
    }
    fn body(y: f32) -> Self {
        if y < 24.5 {
            Self(0, 1, ramp((y - 21.) / 3.5))
        } else {
            Self(1, 3, ramp((y - 24.5) / 3.7))
        }
    }
}

/// Keep the same face atlas, blink, wrist sockets and sole contact patches.
/// Shape only the scout's bind-space jaw, hair, brows, and under-collar.
pub(super) fn fit(vertex: &mut super::Skin) {
    drape::faces(vertex);
    // Feather the scholar's lip pigment on the lateral cheek rather
    // than extending its height-only band all the way toward the ear.
    let m = vertex.rests[1].position * SCALE;
    if vertex.fabric == 0 && m.y > 35.8 && m.y < 36.6 {
        let band = ramp(1. - (m.y - 36.21).abs() / 0.175);
        let front = ramp((m.z - 1.4) * 0.91);
        let outer = ramp((m.x.abs() - 0.38) / 0.34);
        for (c, strength) in vertex.dyes[1][..3].iter_mut().zip([0.07, 0.22, 0.17]) {
            *c = (*c as f32 / (1. - strength * band * front * outer)) as u8;
        }
    }
    let mut p = vertex.rests[0].position * SCALE;
    let x = p.x.abs();
    let y = p.y;
    let band = |center: f32, width: f32| ramp(1. - (y - center).abs() / width);
    let mut strength = 1.;
    match vertex.fabric {
        0 if y > 34.5 => {
            let front = ramp((p.z - 0.77) * 1.31);
            let jaw = band(36.08, 1.49) * ramp(x * 1.62);
            p.x *= 1. + 0.083 * jaw;
            p.y -= 0.097 * band(35.28, 0.67) * front;
            p.z += front * (0.105 * band(35.58, 0.63) + 0.070 * band(38.28, 0.31) * ramp(x * 2.));
            let beard = (ramp((36.21 + 0.73 * x - y) / 0.62) * ramp((y - 34.87) * 2.3)
                + 0.88 * band(36.43, 0.217) * ramp((0.75 - x) * 4.))
            .min(1.);
            let temple = band(37.83, 1.07) * ramp((x - 1.16) * 3.);
            strength -= 0.166 * front * beard + 0.17 * temple + 0.15 * band(38.02, 0.38) * front;
        }
        0 if y >= 28. => {
            let covered = ramp((34.51 - y) / 0.79);
            p.x *= 1. - 0.39 * covered;
            p.z *= 1. - 0.5 * covered;
            p.y -= 0.59 * covered;
        }
        0 if x > 8. => {
            strength = 0.91 + 0.065 * (p.z * 5.73 + y * 2.11).sin();
        }
        2 => {
            p.y = 38.20 + 1.42 * (y - 38.21)
                - 0.069 * ramp((x - 0.54) * 2.62)
                - 0.038 * ramp((0.61 - x) * 4.);
            p.z += 0.095;
            strength = 0.91;
        }
        5 => {
            let knot = ramp((-1.29 - p.z) * 1.34);
            p.x *= 1. - 0.17 * knot;
            p.y += (39.51 - y) * knot * 0.22;
            p.z += 0.53 * knot;
            p.x *= 1.029;
            p.z -= 0.079 * ramp((1. - p.z) * 0.65);
            strength = 0.86;
        }
        4 => {
            strength = 1.19 - 0.35 * band(0.25, 0.31);
        }
        _ => {}
    }
    if vertex.fabric != 4 && (vertex.fabric != 0 || y >= 28.) {
        vertex.rests[0].position = p / SCALE;
    }
    for c in &mut vertex.dyes[0][..3] {
        *c = (*c as f32 * strength) as u8;
    }
}

fn scout_cap_shape(u: f32, v: f32) -> (Vec3, Vec3) {
    let a = TAU * (u - 0.5);
    let n = circle(a);
    let taper = 1. - 0.993 * v.powf(3.45);
    let base = 38.26 + 0.57 * n.z + 0.12 * n.x;
    let crown = 40.86;
    let seams = 0.025 * (a * 8. + v * 1.6).sin() * (1. - v);
    let p = vec3(
        0.14 * v + n.x * (2.36 + seams) * taper,
        base + (crown - base) * v,
        0.68 - 0.47 * v * v + n.z * (2.88 + seams) * taper,
    );
    (p, (n + Vec3::Y * v.powi(3) * 2.48).normalize())
}

struct Stitch {
    p: Vec3,
    n: Vec3,
    link: Link,
    tail: f32,
}
struct Sheet {
    mesh: Mesh,
    bind: Vec<Stitch>,
}
struct Cut {
    p: Vec3,
    out: Vec3,
    link: Link,
    dye: Vec3,
    tail: f32,
}
fn cut(p: Vec3, out: Vec3, link: Link, dye: Vec3) -> Cut {
    Cut {
        p,
        out,
        link,
        dye,
        tail: 0.,
    }
}

/// Undyed highlights and earthy deposits are material-specific. Do not
/// neutralize all uniforms: a waxed madder sash still reads red, while
/// a silk hem or worked bronze can only catch light as its fabric allows.
fn pigment(dye: Vec3, tag: f32) -> Vec3 {
    let luma = dye.dot(vec3(0.213, 0.715, 0.072));
    if matches!(tag, COTTON | PINES | REEDS | KNOTS) {
        let pale = ramp((luma - 108.) / 92.);
        let fibre = Vec3::splat(luma) * vec3(1.021, 0.994, 0.945);
        dye.lerp(fibre, 0.12 + 0.14 * pale) * (1. - 0.085 * pale)
    } else if tag == BRASS {
        let flare = ramp((luma - 95.) / 105.);
        dye.lerp(Vec3::splat(luma), 0.16 * flare) * (1. - 0.118 * flare)
    } else {
        dye
    }
}

pub(super) struct Garment {
    low: bool,
    sheets: Vec<Sheet>,
}
impl Garment {
    pub(super) fn for_school(rig: &Rig, low: bool, school: School) -> Self {
        let mut g = match school {
            School::JadeBlade => Self::new(rig, low),
            School::MistFan => Self::scholar(rig, low),
            School::StoneStaff => Self::traveller(rig, low),
        };
        g.regalia(rig, school);
        g
    }
    fn new(rig: &Rig, low: bool) -> Self {
        let mut coat = Self {
            low,
            sheets: Vec::new(),
        };
        coat.jacket();
        for (i, side) in [1., -1.].into_iter().enumerate() {
            coat.trousers(rig, i, side);
            coat.sleeve(rig, i, side);
            coat.skirt(rig, i, side);
        }
        coat.field_cap(rig);
        coat.belt();
        coat.carry();
        coat
    }
    pub(super) fn texture(&mut self, tx: &Texture2D) {
        for piece in &mut self.sheets {
            piece.mesh.texture = Some(tx.clone());
        }
    }
    pub(super) fn draw(
        &mut self,
        bones: &[Mat4; JOINTS],
        gait: super::super::WalkMotion,
        time: f32,
    ) {
        let pace = gait.blend;
        let cycle = gait.run_cycle;
        let bank = gait.corner * pace;
        let pressure = ramp(gait.braking / 0.32) * ramp((1. - gait.braking) / 0.68);
        let turn = 0.61 * (TAU * cycle).sin() * pace - 2.53 * bank;
        let slip = vec3(
            turn,
            0.29 * pace + 0.51 * bank.abs(),
            -1.76 * pace + 1.49 * pressure * pace,
        );
        let wind = (1. - pace)
            * vec3(
                0.32 * (time * 1.67).sin() + 0.12 * (time * 3.91).cos(),
                0.04 * (time * 2.2).cos(),
                -0.17 - 0.14 * (time * 1.46).cos(),
            );
        for sheet in &mut self.sheets {
            for (v, s) in sheet.mesh.vertices.iter_mut().zip(&sheet.bind) {
                let Link(i, j, k) = s.link;
                let (a, b) = (bones[i], bones[j]);
                let mut p = a.transform_point3(s.p);
                let mut n = a.transform_vector3(s.n);
                if k > 0. {
                    p = p.lerp(b.transform_point3(s.p), k);
                    n = n.lerp(b.transform_vector3(s.n), k);
                }
                v.position = p * SCALE + (wind + slip) * s.tail;
                v.normal = n.extend(v.normal.w);
            }
            draw_mesh(&sheet.mesh);
        }
    }
    /// Rectangular pattern with an independently resolved geometric
    /// normal even at a UV seam. No face crosses a material-tag boundary.
    fn panel(
        &mut self,
        high: (usize, usize),
        low: (usize, usize),
        tag: f32,
        f: impl Fn(f32, f32) -> Cut,
    ) {
        let (w, h) = if self.low { low } else { high };
        let count = w * h * 6;
        // Opaque sheets share the same texture. Place small closure
        // panels into remaining space before opening another draw.
        let available = self
            .sheets
            .iter()
            .rposition(|s| s.mesh.indices.len() + count <= 3600);
        if available.is_none() {
            self.sheets.push(Sheet {
                mesh: Mesh {
                    vertices: Vec::new(),
                    indices: Vec::new(),
                    texture: None,
                },
                bind: Vec::new(),
            });
        }
        let index = available.unwrap_or(self.sheets.len() - 1);
        let sheet = &mut self.sheets[index];
        let start = sheet.bind.len();
        for row in 0..=h {
            for col in 0..=w {
                let u = col as f32 / w as f32;
                let v = row as f32 / h as f32;
                let a = f(u, v);
                let tangent = f(u + 0.001, v).p - f(u - 0.001, v).p;
                let rise = f(u, v + 0.001).p - f(u, v - 0.001).p;
                let mut n = tangent.cross(rise).normalize_or(a.out);
                if n.dot(a.out) < 0. {
                    n = -n;
                }
                let n = n.lerp(a.out, 0.16).normalize_or(a.out);
                let (uv, surface) = super::relief::surface(tag, u, v, high);
                let dye = pigment(a.dye, tag);
                sheet.bind.push(Stitch {
                    p: a.p / SCALE,
                    n,
                    link: a.link,
                    tail: a.tail,
                });
                sheet.mesh.vertices.push(Vertex {
                    position: a.p,
                    uv,
                    color: [dye.x as u8, dye.y as u8, dye.z as u8, 255],
                    normal: n.extend(surface),
                });
                if row < h && col < w {
                    let i = (start + row * (w + 1) + col) as u16;
                    let j = i + w as u16 + 1;
                    sheet.mesh.indices.extend([i, i + 1, j, j, j + 1, i + 1]);
                }
            }
        }
    }

    fn warrior_collar_edge(a: f32) -> f32 {
        // Let the throat breathe without exposing the lower neck shell.
        // One asymmetric but continuous cut, sampled by every joined row.
        35.12 - 0.48 * ramp((a.cos() - 0.28) / 0.72) + 0.08 * a.sin()
    }

    fn jacket(&mut self) {
        let point = |a: f32, y: f32, layer: f32, dye: Vec3| {
            let n = circle(a);
            let chest = ramp((y - 24.) / 6.);
            let neck = ramp((y - 32.11) / 2.89);
            let fold = (y * 2.61 + n.x * 3.21 + 0.49 * (a * 4.).sin()).sin();
            let gather = (7. * a + 0.54 * y).sin() * 0.12 + (11. * a - 0.31 * y).sin() * 0.065;
            let r = layer + (1. - neck) * (gather + 0.107 * fold) + 0.58 * ramp((25.24 - y) * 0.68);
            let x = (4.01 + 1.55 * chest) * (1. - neck) + 1.73 * neck;
            let z = (3.29 - 0.29 * chest) * (1. - neck) + 1.77 * neck;
            let center = 0.13 + 0.3 * chest + neck * 0.43;
            let p = vec3((x + r) * n.x, y, center + (z + r) * n.z);
            cut(
                p,
                n,
                Link::body(y),
                dye * (0.93 + 0.07 * fold + 0.42 * gather),
            )
        };
        self.panel((24, 13), (14, 8), COTTON, |u, v| {
            let a = TAU * (u - 0.5);
            let y = 20.08 + (Self::warrior_collar_edge(a) - 0.22 - 20.08) * v;
            let inset = ramp((y - 28. - a.abs() * 6.) / 0.7);
            point(a, y, 0., INDIGO.lerp(vec3(126., 132., 117.), inset))
        });
        // A rolled continuous welt begins in the jacket's last row,
        // rounds out, then turns inside the throat instead of stacking
        // two expanding shells across the neck.
        self.panel((24, 4), (14, 3), COTTON, |u, v| {
            let a = (u - 0.5) * TAU;
            let edge = Self::warrior_collar_edge(a);
            let bank = (PI * v).sin();
            let y = edge - 0.23 + bank * 0.34 + v * 0.05;
            let roll = bank * 0.115 - 0.22 * v * v;
            let facing = ramp((v - 0.32) / 0.46);
            point(a, y, roll, INDIGO.lerp(vec3(149., 139., 112.), facing))
        });
        // The undercollar disappears into the wrap, not into the chin.
        for side in [-1_f32, 1.] {
            let right = side > 0.;
            let length = if right { 10.51 } else { 4.23 };
            self.panel((5, 12), (4, 9), COTTON, |u, v| {
                let a = side
                    * (1.62 * (-6.41 * v * length / 10.72).exp() + 0.52 - 1.8 * v * length / 10.72
                        + (u - 0.5) * 0.39);
                let y = 33.77 - length * v - 0.17 * u;
                let dye = if u < 0.18 {
                    LINEN
                } else if u < 0.74 {
                    SLATE
                } else {
                    INDIGO * 1.49
                };
                point(
                    a,
                    y,
                    (0.15 + if right { 0.21 } else { 0. } + 0.10 * (u * PI).sin()) * ramp(v / 0.19),
                    dye,
                )
            });
        }
    }

    fn trousers(&mut self, rig: &Rig, i: usize, s: f32) {
        let knee = rig.points[6 + i] as usize;
        let thigh = rig.bones[knee].parent.unwrap();
        let pants = |u: f32, v: f32| {
            let a = u * TAU;
            let y = 8.1 + v * 13.78;
            let wrinkle = 0.25 * (y * 3.1 + 0.83 * a.sin()).sin() * (1. - v)
                + 0.12 * (a * 5. + y * 0.73).cos();
            let r = 1.44 + 0.79 * ramp(v * 3.7) + wrinkle;
            let n = circle(a);
            let p = vec3(s * (4.61 - 0.095 * y), y, 0.43 - 0.75 * v) + r * n;
            cut(
                p,
                n,
                Link(knee, thigh, ramp((y - 10.4) / 3.3)),
                vec3(84., 82., 75.) * (0.95 + 0.67 * wrinkle),
            )
        };
        self.panel((12, 14), (7, 8), COTTON, pants);
        let boot = |a: f32, y: f32, extra: f32, dye: Vec3| {
            let n = circle(a);
            let r = 1.18 + 0.51 * ramp((y - 3.) / 4.) + extra + 0.06 * (y * 5. + n.z * 0.7).sin();
            cut(
                vec3(s * (4.58 - 0.095 * y), y, 0.1 + 0.031 * y) + n * r,
                n,
                Link::single(knee),
                dye,
            )
        };
        self.panel((12, 9), (7, 5), HIDE, |u, v| {
            boot(
                u * TAU,
                1.33 + v * 7.6,
                -0.16 * (1. - ramp(v * 4.)),
                LEATHER * 0.76,
            )
        });
        for dir in [-1., 1.] {
            self.panel((24, 1), (14, 1), COTTON, |u, v| {
                boot(
                    u * TAU * dir * 1.64,
                    3.05 + u * 4.59 + v * 0.47,
                    0.157,
                    vec3(152., 130., 91.) * (0.72 + v * 0.18),
                )
            });
        }
        self.panel((12, 2), (8, 1), HIDE, |u, v| {
            boot(u * TAU, 8.07 + v * 0.84, 0.1, LEATHER * (0.78 + v * 0.43))
        });
    }

    fn sleeve(&mut self, rig: &Rig, i: usize, s: f32) {
        let upper = rig.points[4 + i] as usize;
        let fore = upper + 1;
        let bind = |i: usize| rig.bones[i].inverse.inverse().w_axis.truncate() * SCALE;
        let (a, b, c) = (bind(upper), bind(fore), bind(fore + 1));
        let limb = |u: f32, t: f32, bias: f32, dye: Vec3| {
            let blend = ramp((t - 0.71) / 0.58);
            let axis = (b - a).lerp(c - b, blend).normalize();
            let x = axis.cross(Vec3::Z).normalize();
            let z = x.cross(axis);
            let n = x * (u * TAU).cos() + z * (u * TAU).sin();
            let center = if t <= 1. {
                a.lerp(b, t)
            } else {
                b.lerp(c, t - 1.)
            };
            let roll = (4. * u * TAU + 1.42 * t).sin();
            let wrinkles = (t * 23. + 1.78 * n.z + 0.48 * roll).cos();
            let radius = 1.84 + 0.17 * (3. * t).sin() + 0.11 * roll + 0.14 * wrinkles
                - 0.82 * ramp((t - 1.04) / 0.64)
                - 0.056 * ramp((t - 1.25) * 5.) * wrinkles;
            let r = (radius + bias) * (0.41 + 0.59 * ramp((t + 0.35) / 0.42));
            let link = if t < 0.2 {
                Link(3, upper, ramp((t + 0.35) / 0.55))
            } else {
                Link(upper, fore, blend)
            };
            let p = center + n * r - Vec3::Y * 0.29 * (1. - blend);
            let fade = 0.91 + wrinkles * 0.12 + 0.062 * roll - 0.07 * s * n.x;
            cut(p, n, link, dye * fade)
        };
        self.panel((12, 14), (8, 10), COTTON, |u, v| {
            limb(
                u,
                -0.34 + 2.32 * v,
                -0.146 * ramp((v - 0.63) * 11.),
                INDIGO * 1.17,
            )
        });
        self.panel((12, 6), (8, 4), HIDE, |u, v| {
            limb(u, 1.36 + 0.63 * v, 0.21, LEATHER * 0.77)
        });
        for k in 0..3 {
            self.panel((12, 1), (8, 1), HIDE, |u, v| {
                limb(
                    u,
                    1.39 + 0.242 * k as f32 + v * 0.084 + 0.026 * (u * TAU).sin(),
                    0.398,
                    LEATHER * 1.71,
                )
            });
        }
    }

    fn skirt(&mut self, rig: &Rig, i: usize, side: f32) {
        let thigh = rig.bones[rig.points[6 + i] as usize].parent.unwrap();
        let pattern = |u: f32, v: f32, layer: f32| {
            let seam = -0.104 + 0.245 * v * v;
            let a = side * (seam + (PI - 2. * seam) * u);
            let n = circle(a);
            let length = 12.42 - 0.82 * n.z - 1.16 * side;
            let y = 22.51 - length * v + v * v * (0.37 * (5. * a).sin() + 0.25 * (a * 2.1).cos());
            let wave = (a * 8. + 0.38 * y).sin() + 0.66 * (a * 13. - 0.12 * y).cos();
            let flare = layer + (0.113 + 0.091 * v) * wave;
            let mut p = vec3(
                n.x * (4.35 + 1.75 * v + flare),
                y,
                n.z * (3.39 + 0.94 * v + flare),
            );
            p.z -= 0.44 * v;
            let amount = ramp((22.3 - y) / 5.);
            let mut a = cut(
                p,
                n,
                Link(0, thigh, amount * (0.67 + 0.27 * n.z.max(0.))),
                INDIGO * (0.96 + 0.114 * wave - 0.22 * v * v),
            );
            a.tail = v * v * (0.66 - 0.48 * n.z);
            a
        };
        self.panel((18, 10), (10, 5), COTTON, |u, v| pattern(u, v, 0.));
        self.panel((18, 2), (12, 2), COTTON, |u, v| {
            let mut edge = pattern(u, 0.916 + 0.084 * v, 0.082);
            edge.dye = if v < 0.9 {
                INDIGO * 0.58
            } else {
                BRONZE * 0.73
            };
            edge
        });
        self.panel((2, 10), (1, 6), COTTON, |u, v| {
            let mut edge = pattern(0.03 * u, v, 0.095);
            edge.dye = if u < 0.8 { SLATE * 0.57 } else { INDIGO * 1.59 };
            edge
        });
    }

    fn belt(&mut self) {
        for i in 0..3 {
            self.panel((24, 2), (16, 2), COTTON, |u, v| {
                let a = (u - 0.5) * TAU;
                let n = circle(a);
                let y = 20.88 + 0.81 * i as f32 + 1.19 * v + 0.23 * (a + i as f32 * 1.1).sin();
                let r = 0.09 * (v * PI).sin() + 0.12 * i as f32;
                cut(
                    vec3(n.x * (4.75 + r), y, n.z * (3.89 + r) + 0.04),
                    n,
                    Link::body(y),
                    MADDER * (0.72 + 0.23 * v),
                )
            });
        }
        self.panel((24, 3), (16, 2), HIDE, |u, v| {
            let a = u * TAU;
            let n = circle(a);
            let y = 21.91 + 1.31 * v + 0.52 * n.x;
            cut(
                vec3(n.x * 5.1, y, n.z * 4.35 + 0.05),
                n,
                Link::body(y),
                LEATHER * (0.86 + v * 0.38),
            )
        });
        self.panel((16, 4), (12, 3), BRASS, |u, v| {
            let a = u * TAU;
            let n = circle(a);
            let x = n.x * (1.17 + 0.14 * (v * TAU).sin());
            let y = 22.6 + n.z * (0.85 + 0.14 * (v * TAU).sin()) + 0.12 * x;
            cut(
                vec3(x, y, 4.52 + 0.17 * (v * TAU).cos()),
                Vec3::Z,
                Link::body(y),
                BRONZE,
            )
        });
    }

    // The Scout's travel cap, closely fitted over the crown. The taller
    // tie is at the rear rather than dominating the face-on silhouette.
    fn field_cap(&mut self, rig: &Rig) {
        let head = Link::single(rig.bones[rig.points[0] as usize].parent.unwrap());
        self.panel((24, 7), (16, 5), COTTON, |u, v| {
            let (p, n) = scout_cap_shape(u, v);
            let seam = ((u - 0.49) * TAU * 2.).cos().powi(6);
            let dye = vec3(59., 82., 80.) * (0.94 + 0.15 * seam + 0.17 * (v * PI).sin());
            cut(p, n, head, dye)
        });
        self.panel((26, 4), (16, 3), COTTON, |u, v| {
            let (p, n) = scout_cap_shape(u, 0.040 + 0.19 * v);
            let fold = (v * PI).sin();
            let binding = vec3(75., 64., 48.).lerp(vec3(126., 109., 75.), fold);
            cut(p + n * (0.067 + 0.074 * fold), n, head, binding)
        });
        for side in [-1., 1.] {
            self.panel((4, 8), (2, 5), COTTON, |u, v| {
                let x = 0.54 + side * (0.26 + v * 0.43) + 0.26 * (2. * u - 1.);
                let y = 38.20 - v * (2.40 + 0.39 * side) + 0.23 * (u * PI).sin() * (1. - v);
                let z = -2.34 - 0.91 * (v * PI * 0.82).sin() - 0.11 * side + 0.12 * (u * PI).cos();
                let mut tie = cut(vec3(x, y, z), Vec3::NEG_Z, head, vec3(90., 57., 43.));
                tie.tail = v * v * 0.44;
                tie
            });
        }
    }
    fn carry(&mut self) {
        // A cross-back pocket harness. Follow the spine at the top,
        // the moving belt at the base; the small flap folds over the pouch.
        self.panel((4, 15), (3, 10), HIDE, |u, v| {
            let y = 33.69 - 10.79 * v;
            let x = 3.67 - 6.31 * v + (u - 0.5) * 1.13;
            let z = -3.17 + 2.3 * (1. - ramp(v * 4.5))
                - 1.11 * ramp((v - 0.70) * 3.3)
                - 0.13 * (PI * u).sin();
            cut(
                vec3(x, y, z),
                Vec3::NEG_Z,
                Link::body(y),
                LEATHER * (0.96 + 0.31 * (PI * u).cos().abs()),
            )
        });
        self.panel((14, 6), (9, 4), HIDE, |u, v| {
            let n = circle(TAU * u);
            let y = 19.84 + v * 4.32 + n.x * 0.35;
            let r = 0.56 + 0.47 * ramp(v * 7.) * ramp((1. - v) * 6.);
            let p = vec3(
                -2.72 + n.x * 1.85 * r,
                y,
                -3.23 + n.z * 1.19 * r - n.x * 0.91,
            );
            cut(
                p,
                n,
                Link::body(y),
                LEATHER * (0.91 + 0.13 * (u * TAU * 5.).sin()),
            )
        });
        self.panel((10, 4), (7, 3), HIDE, |u, v| {
            let x = 2. * u - 1.;
            let y = 24.23 - 2.42 * v + 0.46 * x * x + 0.33 * x;
            let z = -4.67 - x * 0.91 + 0.58 * x * x + 0.81 * (1. - ramp(v * 3.));
            cut(
                vec3(-2.72 + x * 1.68, y, z),
                Vec3::NEG_Z,
                Link::body(y),
                LEATHER * (0.99 + 0.42 * v),
            )
        });
        for i in 0..2 {
            let k = i as f32;
            self.panel((3, 10), (2, 6), COTTON, |u, v| {
                let x = -3.46 + 1.31 * (u - 0.5) + k * 0.89 - (0.64 - 1.31 * k) * v;
                let y = 23.44 - (7.76 - 1.91 * k) * v - 0.47 * u;
                let z = 3.52 + 0.57 * k - (0.62 - k) * v + 0.13 * (v * 8. + u * 3.4).sin();
                let mut tie = cut(
                    vec3(x, y, z),
                    Vec3::Z,
                    Link(0, 60, ramp(v * 2.) * 0.91),
                    MADDER * (1. + 0.17 * (u * PI * 2.).sin()),
                );
                tie.tail = 0.73 * v * v;
                tie
            });
        }
        // Slim, reversed brass belt hook.
        self.panel((8, 2), (6, 2), BRASS, |u, v| {
            let y = 22.57 + 0.23 * (v - 0.5);
            cut(
                vec3(-1.06 + 1.44 * u, y, 4.66 + 0.14 * (PI * u).sin()),
                Vec3::Z,
                Link::body(y),
                BRONZE,
            )
        });
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Data, Effect, MODEL, School, pieces};
    use super::*;

    #[test]
    fn warrior_roll_closes_continuously_on_the_jacket_and_dips_at_the_throat() {
        let edge = Garment::warrior_collar_edge;
        assert!((edge(-PI) - edge(PI)).abs() < 0.001);
        assert!(edge(0.) > 34.50 && edge(PI) - edge(0.) > 0.44);
        for i in 0..64 {
            let a = i as f32 * TAU / 64.;
            assert!((edge(a + 0.01) - edge(a)).abs() < 0.012);
        }
    }

    #[test]
    fn scout_cap_covers_the_crown_without_recreating_the_tall_knot() {
        for v in [0., 0.25, 0.5, 0.75, 1.] {
            let (a, n) = scout_cap_shape(0., v);
            let (b, m) = scout_cap_shape(1., v);
            assert!(a.distance(b) < 0.00001 && n.distance(m) < 0.00001);
            assert!(n.is_normalized());
        }
        let (front, _) = scout_cap_shape(0.5, 0.);
        let (rear, _) = scout_cap_shape(0., 0.);
        assert!(front.y > 38.6 && front.z > 3.45);
        assert!(rear.y < front.y - 1.0 && rear.z < -2.1);
        assert!(scout_cap_shape(0.5, 1.).0.y < 41.0);
    }

    #[test]
    fn all_school_patterns_fit_live_draw_limits_on_both_presets() {
        for low in [false, true] {
            let mut data = Data(MODEL);
            let rig = Rig::read(&mut data);
            let base = pieces(&mut data, low, &rig);
            let kept = base
                .iter()
                .filter(|piece| piece.skin[0].fabric < 6)
                .map(|piece| piece.mesh.indices.len() / 3)
                .sum::<usize>();
            for school in School::ALL {
                let scout = Garment::for_school(&rig, low, school);
                let sewn = scout
                    .sheets
                    .iter()
                    .map(|s| s.mesh.indices.len() / 3)
                    .sum::<usize>();
                eprintln!(
                    "{school:?}: low={low} base={kept} cut={sewn} total={} sheets={}",
                    kept + sewn,
                    scout.sheets.len()
                );
                assert!(kept + sewn <= if low { 8100 } else { 20000 });
                if school == School::MistFan {
                    // The Archer deliberately shed the cape, streamers and
                    // duplicate sash. Check actual front/rear torso coverage
                    // rather than requiring those redundant triangles.
                    let torso = scout
                        .sheets
                        .iter()
                        .flat_map(|s| s.bind.iter())
                        .map(|b| b.p * SCALE)
                        .filter(|p| (25.5..32.2).contains(&p.y) && p.x.abs() < 4.7)
                        .collect::<Vec<_>>();
                    for sign in [-1., 1.] {
                        assert!(torso.iter().filter(|p| p.z * sign > 1.45).count() >= 7);
                        assert!(torso.iter().filter(|p| p.x * sign > 3.15).count() >= 7);
                    }
                } else {
                    assert!(sewn > if low { 2000 } else { 5000 });
                }
                assert!(scout.sheets.len() <= if low { 3 } else { 7 });
                for sheet in &scout.sheets {
                    assert!(sheet.mesh.indices.len() <= 3600);
                    assert_eq!(sheet.mesh.vertices.len(), sheet.bind.len());
                    for face in sheet.mesh.indices.chunks_exact(3) {
                        let tag = sheet.mesh.vertices[face[0] as usize].normal.w;
                        assert!(
                            face.iter()
                                .all(|i| sheet.mesh.vertices[*i as usize].normal.w == tag)
                        );
                    }
                    for b in &sheet.bind {
                        let Link(i, j, w) = b.link;
                        assert!(i < JOINTS && j < JOINTS && (0. ..=1.).contains(&w));
                        assert!(b.p.is_finite() && b.n.is_normalized());
                    }
                }
                for action in [
                    None,
                    Some((Effect::Strike, 7)),
                    Some((Effect::Guard, 5)),
                    Some((Effect::SecondArt, 6)),
                ] {
                    let (bones, _) = rig.palette(0.4, 0.38, 1., action, school, 1);
                    for b in scout.sheets.iter().flat_map(|s| &s.bind) {
                        let Link(i, j, t) = b.link;
                        let p = bones[i]
                            .transform_point3(b.p)
                            .lerp(bones[j].transform_point3(b.p), t)
                            * SCALE;
                        assert!(p.is_finite() && p.length() < 60.);
                    }
                }
            }
        }
    }
    #[test]
    fn archer_pleats_and_caster_robe_extend_below_the_warrior_crossover() {
        let rig = Rig::read(&mut Data(MODEL));
        for low in [false, true] {
            let hem = |school| {
                Garment::for_school(&rig, low, school)
                    .sheets
                    .iter()
                    .flat_map(|s| &s.bind)
                    .filter(|b| b.tail > 0.15)
                    .map(|b| b.p.y * SCALE)
                    .fold(f32::INFINITY, f32::min)
            };
            assert!(hem(School::MistFan) < 8.);
            assert!(hem(School::JadeBlade) > 8.);
            assert!((4.0..8.).contains(&hem(School::StoneStaff)));
        }
    }
}
