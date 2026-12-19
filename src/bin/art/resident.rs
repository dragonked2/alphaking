//! Lin's court clothes are cut against the VNP bind pose. The original
//! human and feet stay on their authored joints. Both hands can now hold
//! the inscribed waybill, each pinning one roller via two-link arm IK.
//! Cloth, thread and hair reuse the same atlas and submission limits.
#[path = "temple_tailor.rs"]
mod tailor;
#[path = "waybill.rs"]
mod waybill;
use super::super::Effect;
use super::*;
use std::f32::consts::{PI, TAU};
const WOOL: f32 = -31.;
const THREAD: f32 = -33.;
const COPPER: f32 = -27.;
const PINE: Vec3 = vec3(61., 85., 85.);
const LINEN: Vec3 = vec3(207., 190., 147.);
const INK: Vec3 = vec3(48., 55., 63.);
const RUSSET: Vec3 = vec3(116., 61., 44.);
const OCHRE: Vec3 = vec3(173., 126., 71.);
const SILVER: Vec3 = vec3(186., 181., 173.);
const FIXED: u8 = 14; // Vertex dye, not a lookup in the fourteen trade swatches.
const JAW: usize = 8; // Two extra pivots only in the stationary elder palette.
const BROW: usize = 9;
fn ramp(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn ring(a: f32) -> Vec3 {
    vec3(a.sin(), 0., a.cos())
}

pub(super) fn keep(v: &Bind) -> bool {
    (v.material < 5 && !(v.material == 2 && v.uv.y < 0.875))
        // The new court cap has its own skinned binding and pin.
        || (v.a as usize == HEAD && v.material == 4)
}
pub(super) fn tone(atlas: &mut Image) {
    waybill::ink(atlas);
    // Desaturate the old vermilion skin swatch and pull the purple dye
    // out of the post-office hair only. Never disturb the alpha cards.
    for (y, row) in atlas.bytes.chunks_exact_mut(1536 * 4).enumerate().take(768) {
        let range = if y < 512 { 0..512 } else { 256..512 };
        for pixel in row[range.start * 4..range.end * 4].chunks_exact_mut(4) {
            let luma =
                (pixel[0] as f32 * 0.32 + pixel[1] as f32 * 0.58 + pixel[2] as f32 * 0.10).max(1.);
            let bias = if y < 512 {
                [1.12, 1.06, 1.02]
            } else {
                [1.0, 0.97, 0.96]
            };
            let mix = if y < 512 { 0.50 } else { 0.90 };
            for (ch, factor) in pixel[..3].iter_mut().zip(bias) {
                *ch = (*ch as f32 * (1. - mix) + luma * factor * mix) as u8;
            }
        }
    }
    // A spare rectangle between the brocade (x<1280) and the solid
    // prop swatch (x>=1460) holds combed fibres. Keep four-pixel gutters
    // for half-width filtering in Low. No extra sampler or per-frame work.
    for y in 520..904 {
        let v = (y as f32 - 520.) / 384.;
        for x in 1288..1452 {
            let u = x as f32 - 1288.;
            let k = u + 1.19 * (v * 6.14 + u * 0.094).sin() + 0.24 * (v * 19.6 + u * 0.55).sin();
            let soft = (k * 0.47 + 0.36 * v).sin();
            let fiber = (k * 2.47 + 0.89 * soft).cos() + 0.7 * (k * 1.41 + 0.83 * v).cos();
            let gray = (201. + 26. * soft + 34. * fiber) as u8;
            let i = (y * 1536 + x) * 4;
            atlas.bytes[i..i + 4].copy_from_slice(&[gray, gray, gray, 255]);
        }
    }
}
fn rgba(d: Vec3) -> [u8; 4] {
    [d.x as u8, d.y as u8, d.z as u8, 255]
}
pub(super) fn dress(actor: &mut Actor, role: usize, low: bool) {
    let p = actor.pivots;
    let mut loom = Loom {
        low,
        batches: &mut actor.batches,
        layer: 0,
    };
    if role == MEI {
        tailor::shape_postmaster(&mut loom);
        loom.postmaster(&p);
        return;
    }
    if role == WEN {
        // The light carrier hair is made of alpha cards. Give the head
        // underneath a continuous hairline so sparse Low silhouettes
        // never reveal bare scalp through the part or at the nape.
        for batch in &mut *loom.batches {
            for (b, v) in batch.bind.iter_mut().zip(&mut batch.mesh.vertices) {
                if b.material != 0 || b.a as usize != HEAD {
                    continue;
                }
                let p = b.point;
                let brow = ramp((p.z - 0.38) / 2.46);
                let hairline = 33.73 + 2.92 * brow + 0.14 * p.x;
                let cover = ramp((p.y - hairline) / 0.4);
                if cover > 0. {
                    v.color = rgba(vec3(242., 229., 213.).lerp(vec3(31., 28., 29.), cover));
                    b.material = FIXED;
                }
            }
        }
        // Low also drops many of the forehead cards. Fit a dark backing
        // under the swept locks, clipped to the temples and above the eyes.
        if low {
            loom.panel((10, 4), (10, 4), THREAD, |u, v| {
                let n = ring(u * TAU);
                let hairline = 33.74 + 2.74 * ramp((n.z + 0.42) / 1.32) + 0.16 * n.x;
                let angle = v * PI * 0.5;
                let r = angle.cos().max(0.016);
                let crown = hairline + (38.24 - hairline) * angle.sin();
                let p = vec3(n.x * r * 1.79, crown, 1.51 + n.z * r * 2.18);
                at(
                    p,
                    n,
                    HEAD,
                    vec3(36., 31., 32.) * (0.89 + 0.11 * (u * 53.).sin()),
                )
            });
        }
        loom.shops(&p);
        return;
    }
    if role != LIN {
        return;
    }
    for batch in &mut *loom.batches {
        for (b, v) in batch.bind.iter_mut().zip(&mut batch.mesh.vertices) {
            if b.material == 0 && matches!(b.a as usize, LEFT_ELBOW | RIGHT_ELBOW) {
                // Curve the fingertips around the back of the bamboo,
                // leaving the forearm and the two contact pivots fixed.
                let palm = p[if b.a as usize == LEFT_ELBOW { 7 } else { PALM }];
                let curl = ramp((palm.y + 0.42 - b.point.y) / 1.82);
                b.point.y += curl * 0.67;
                b.point.z -= curl * 0.47;
                b.point.x += (palm.x - b.point.x) * curl * 0.34;
            } else if b.material == 0 && b.a as usize == HEAD {
                let pos = b.point;
                let x = pos.x.abs();
                let front = ramp((pos.z - 1.84) / 1.14);
                let ridge = |h: f32, r: f32| ramp(1. - (pos.y - h).abs() / r);
                let eye = ridge(36.74, 0.37) * ramp(x * 2.);
                let cheek = ridge(35.84, 0.51) * ramp(1. - (x - 1.16).abs() / 0.47);
                let chin = ramp((35.75 - pos.y) / 0.61);
                let frown = ridge(37.31 + 0.17 * x, 0.23);
                b.point.z += front * (0.135 * frown - 0.147 * eye - 0.167 * cheek
                    + 0.095 * ridge(36.17, 0.64) * ramp((0.68 - x) / 0.58));
                b.point.x *= 1. - 0.111 * chin + 0.043 * ridge(37.34, 0.89);
                let furrow =
                    ridge(37.88 + 0.05 * x, 0.096) + 0.78 * ridge(38.095 + 0.06 * x, 0.085);
                let dye = vec3(232., 234., 228.)
                    * (1. - front * (eye * 0.19 + cheek * 0.12 + chin * 0.27 + furrow * 0.105));
                v.color = rgba(dye);
                b.material = FIXED;
                if pos.y < 35.91 && pos.y > 34.38 && pos.z > 2. {
                    b.b = JAW as u8;
                    b.weight = ramp((35.91 - pos.y) / 0.41) * front;
                }
            } else if b.a as usize == HEAD && b.material == 4 {
                let n = (b.point.x * 10.7 + b.point.z * 3.71).sin();
                v.color = rgba(vec3(208., 214., 213.) * (0.89 + 0.11 * n));
                b.material = FIXED;
            } else if b.a as usize != HEAD && b.material == 0 && b.point.y > 25. {
                // Conceal the original low cut neckline beneath its lining.
                b.point.x *= 0.69;
                b.point.z *= 0.78;
            }
        }
    }
    loom.robe();
    loom.temple_mantle();
    loom.sleeves(&p);
    loom.beard();
    waybill::rolls(&mut loom);
}

struct Loom<'a> {
    low: bool,
    batches: &'a mut Vec<Batch>,
    layer: u8,
}
#[derive(Clone, Copy)]
struct Stitch {
    p: Vec3,
    out: Vec3,
    joint: usize,
    second: usize,
    w: f32,
    c: Vec3,
}
fn at(p: Vec3, out: Vec3, joint: usize, c: Vec3) -> Stitch {
    Stitch {
        p,
        out,
        joint,
        second: joint,
        w: 0.,
        c,
    }
}
impl Stitch {
    fn blend(mut self, j: usize, w: f32) -> Self {
        self.second = j;
        self.w = w;
        self
    }
}
impl Loom<'_> {
    // One-time tessellation. Normals respect folds and UV seams. The
    // free-standing layers share the previous draw when capacity permits.
    fn panel(
        &mut self,
        high: (usize, usize),
        low: (usize, usize),
        tag: f32,
        f: impl Fn(f32, f32) -> Stitch,
    ) {
        let (w, h) = if self.low { low } else { high };
        if w == 0 || h == 0 {
            return;
        }
        if self
            .batches
            .last()
            .is_none_or(|b| b.layer != self.layer || b.mesh.indices.len() + 6 * w * h > 3600)
        {
            self.batches.push(Batch {
                bind: vec![],
                mesh: Mesh {
                    vertices: vec![],
                    indices: vec![],
                    texture: None,
                },
                layer: self.layer,
            });
        }
        let b = self.batches.last_mut().unwrap();
        let start = b.bind.len();
        for row in 0..=h {
            for col in 0..=w {
                let u = col as f32 / w as f32;
                let v = row as f32 / h as f32;
                let s = f(u, v);
                let dx = f(u + 0.001, v).p - f(u - 0.001, v).p;
                let dy = f(u, v + 0.001).p - f(u, v - 0.001).p;
                let mut n = dx.cross(dy).normalize_or(s.out);
                if n.dot(s.out) < 0. {
                    n = -n;
                }
                let n = n.lerp(s.out, 0.15).normalize_or(s.out);
                let uv = if tag == WOOL {
                    vec2(
                        0.504 + 0.322 * u * (high.0 as f32 / 16.).min(1.),
                        0.509 + 0.48 * v * (high.1 as f32 / 12.).min(1.),
                    )
                } else if tag == THREAD {
                    vec2(
                        (1294. + u * 151. * (high.0 as f32 / 21.).min(1.)) / 1536.,
                        (526. + 372. * v) / 1024.,
                    )
                } else {
                    vec2(0.976, 0.93)
                };
                b.bind.push(Bind {
                    point: s.p,
                    normal: n,
                    uv,
                    a: s.joint as u8,
                    b: s.second as u8,
                    weight: s.w,
                    material: FIXED,
                    layer: self.layer,
                });
                b.mesh.vertices.push(Vertex {
                    position: s.p,
                    uv,
                    normal: n.extend(tag),
                    color: rgba(s.c),
                });
                if row < h && col < w {
                    let i = (start + row * (w + 1) + col) as u16;
                    let j = i + w as u16 + 1;
                    b.mesh.indices.extend([i, i + 1, j, j, j + 1, i + 1]);
                }
            }
        }
    }
    fn robe(&mut self) {
        let gown = |a: f32, y: f32, extra: f32, dye: Vec3| {
            let n = ring(a);
            let hem = ramp((23.8 - y) / 20.);
            let neck = ramp((y - 31.9) / 3.3);
            let chest = ramp((y - 24.3) / 5.8);
            let grain = (a * 12. + y * 0.11 + 0.61 * (a * 3.).sin()).cos();
            let wave = (y * 1.7 + n.x * 3.2 + 0.72 * grain).sin();
            let fold = (0.13 + 0.26 * hem) * grain + 0.1 * wave;
            let r = extra + fold * (1. - neck);
            let x = 4.24 + hem * 3.11 + chest * 1.03;
            let z = 3.72 + hem * 1.63 + chest * 0.41;
            let p = vec3(
                n.x * (x + (1.61 - x) * neck + r),
                y,
                0.11 + 0.71 * neck + n.z * (z + (1.64 - z) * neck + r),
            );
            at(p, n, HIPS, dye * (0.96 + 0.34 * fold - 0.13 * hem))
                .blend(SPINE, ramp((y - 20.) / 4.5))
        };
        self.panel((25, 18), (16, 12), WOOL, |u, v| {
            let a = (u - 0.5) * TAU;
            let y = 3.2 + 31.71 * v + 0.4 * (a * 4.).sin() * (1. - v);
            gown(a, y, 0., if y < 4.8 { OCHRE } else { vec3(148., 77., 54.) })
        });
        for side in [-1., 1.] {
            // Side-slit long overcoat over a full pleated inner layer.
            let outer = |u: f32, v: f32, extra: f32, c: Vec3| {
                let a = side * (0.45 + 0.27 * v * v + 0.19 * v + (2.76 - 0.91 * v) * u);
                let y = 33.4 - 27.45 * v - 2.71 * v * u;
                gown(a, y, 0.35 + extra + v * 0.27, c)
            };
            self.panel((12, 14), (8, 8), WOOL, |u, v| outer(u, v, 0., vec3(72., 113., 123.)));
            self.panel((2, 14), (1, 8), WOOL, |u, v| {
                outer(u * 0.069, v, 0.13, if u < 0.38 { OCHRE } else { PINE })
            });
            self.panel((5, 11), (3, 7), WOOL, |u, v| {
                let t = v * if side < 0. { 1. } else { 0.471 };
                let a = side * (1.47 * (-6.1 * t).exp() + 0.59 - 1.37 * t + 0.51 * (u - 0.5));
                gown(
                    a,
                    34.84 - 10.14 * t,
                    0.47 + 0.14 * (PI * u).sin() + if side < 0. { 0.21 } else { 0. },
                    if u < 0.24 { OCHRE } else { LINEN },
                )
            });
        }
        // Weighted side closure and narrow under-fold at the throat.
        self.panel((22, 5), (14, 3), WOOL, |u, v| {
            let a = u * TAU;
            gown(
                a,
                33.27 + 1.88 * v - 0.56 * a.cos(),
                0.52 + 0.18 * (PI * v).sin(),
                if v > 0.75 { LINEN } else { INK },
            )
        });
        self.panel((22, 5), (14, 3), WOOL, |u, v| {
            let a = u * TAU;
            let y = 22.59 + 2.97 * v + 0.39 * (a + 1.61 * v).cos();
            gown(
                a,
                y,
                0.93 + 0.14 * (PI * v * 2.39).sin(),
                RUSSET * (0.97 + 0.17 * (v * 17. + a).cos()),
            )
        });
        for j in [0., 1.] {
            self.panel((20, 1), (12, 1), WOOL, |u, v| {
                let a = u * TAU;
                gown(
                    a,
                    23.11 + 1.27 * j + 0.24 * v + 0.32 * (a + 1.4 * j).sin(),
                    1.09,
                    OCHRE,
                )
            });
        }
        self.panel((5, 12), (3, 8), WOOL, |u, v| {
            let a = -0.21 + 0.33 * (u - 0.5) + 0.11 * (v * 4.1).sin();
            let y = 23.64 - 13.77 * v - 0.6 * (u - 0.5);
            gown(
                a,
                y,
                1.07 - 0.36 * v,
                if u < 0.18 || u > 0.82 {
                    OCHRE
                } else {
                    RUSSET * 1.19
                },
            )
        });
        self.panel((10, 4), (8, 3), COPPER, |u, v| {
            let a = u * TAU;
            let r = 0.84 + 0.23 * (v * TAU).sin();
            let p = vec3(
                -0.98 + r * a.cos(),
                23.96 + r * a.sin(),
                4.99 + 0.21 * (v * TAU).cos(),
            );
            at(p, Vec3::Z, SPINE, vec3(123., 175., 146.))
        });
    }
    fn sleeves(&mut self, p: &Pivots) {
        for (i, slot) in [(LEFT_ARM, 7), (RIGHT_ARM, PALM)] {
            let elbow = i + 1;
            let (a, b, c) = (p[i], p[elbow], p[slot]);
            let sleeve = |u: f32, t: f32, r: f32, dye: Vec3| {
                let flex = ramp((t - 0.67) / 0.57);
                let axis = (b - a).lerp(c - b, flex).normalize();
                let x = axis.cross(Vec3::Z).normalize();
                let n = x * (TAU * u).cos() + x.cross(axis) * (TAU * u).sin();
                let line = if t < 1. {
                    a.lerp(b, t)
                } else {
                    b.lerp(c, t - 1.)
                };
                let grain =
                    0.13 * (u * TAU * 5. + t * 6.5).cos() + 0.15 * (t * 13.1 + 1.81 * n.z).sin();
                let flare = ramp((t - 0.96) / 0.65);
                let size = (r + grain) * (0.2 + 0.8 * ramp((t + 0.47) / 0.54));
                let drop = ramp(0.34 - n.z) * flare;
                let center = line + n * size - vec3(0., 0.63, 1.52) * drop;
                let mut q = at(center, n, i, dye * (0.97 + 0.44 * grain)).blend(elbow, flex);
                if t < 0.31 {
                    q = q.blend(SPINE, 1. - ramp((t + 0.4) / 0.71));
                }
                q
            };
            self.panel((11, 10), (9, 9), WOOL, |u, v| {
                let t = 2.1 * v - 0.42;
                sleeve(
                    u,
                    t,
                    1.99 + 0.35 * v,
                    if v < 0.4 { INK * 1.24 } else { PINE * 1.19 },
                )
            });
            self.panel((13, 3), (9, 2), WOOL, |u, v| {
                sleeve(u, 1.46 + 0.23 * v, 2.48, if v < 0.14 { OCHRE } else { INK })
            });
            self.panel((13, 2), (9, 1), WOOL, |u, v| {
                let mut q = sleeve(u, 1.69, 2.51, LINEN * 0.78);
                q.p = q.p.lerp(c.lerp(b, 0.27) + q.out * 0.69, v);
                q
            });
            // Shawl end on only one shoulder; no symmetric rigid cape.
            if i == LEFT_ARM {
                self.panel((12, 6), (8, 4), WOOL, |u, v| {
                    sleeve(
                        u,
                        -0.37 + 0.96 * v,
                        2.69,
                        if v > 0.87 {
                            OCHRE
                        } else {
                            vec3(158., 137., 94.)
                        },
                    )
                });
            }
        }
    }
    fn beard(&mut self) {
        // A ridged jaw curtain plus swept cheeks, not transparent card
        // fragments. The tip is bound to a softer version of the jaw.
        let fall = |u: f32, v: f32| {
            let t = 2. * u - 1.;
            let a = t * 1.39;
            let n = ring(a);
            let ridge = (52. * u + v * 1.49 + (23. * u).cos()).cos();
            let tip = 0.29 * (u * 23.).sin() + 0.24 * ridge;
            let upper = 35.16 + 1.46 * t * t;
            let y = upper - v * (5.71 - 4.12 * t * t + tip)
                + 0.31 * ramp(v * 2.1 - 1.1) * ramp((0.27 - t.abs()) * 4.0);
            let sweep = 0.084 * (4.71 * v + t * 2.11).sin() + 0.062 * (v * 7. + u * 16.).sin();
            let p = vec3(
                n.x * (1.64 - 0.94 * v * v) + sweep,
                y,
                1.09 + n.z * (2.39 - 0.71 * v) + v * (1.77 + 0.37 * v) + 0.044 * ridge,
            );
            at(
                p,
                n,
                HEAD,
                SILVER * (0.82 + 0.18 * ridge + 0.05 * t - 0.11 * v),
            )
            .blend(JAW, 0.84 - 0.53 * v)
        };
        self.panel((32, 8), (18, 6), THREAD, fall);
        // Split fine wisps along the jaw. Keep the denser strip behind the
        // tapered silhouette, including the cheaper six-lock model.
        let count = if self.low { 6 } else { 11 };
        for i in 0..count {
            self.panel((2, 5), (2, 4), THREAD, |u, v| {
                let phi = i as f32 * 2.37;
                let t = 0.055 + 0.87 * (i as f32 + 0.5) / count as f32;
                let spread = (1. - v * v) * 0.108;
                let mut q = fall(
                    t + (u - 0.5) * spread + 0.017 * (1.31 * phi + v * 4.73).sin(),
                    0.05 + v * 0.94,
                );
                q.p += q.out * (0.049 + 0.043 * (PI * u).sin());
                q.p.y -= v * v * (0.31 + 0.12 * phi.sin());
                q.c *= 0.94 + 0.2 * phi.sin() + 0.19 * u;
                q
            });
        }
        for side in [-1., 1.] {
            self.panel((13, 5), (8, 4), THREAD, |u, v| {
                let ridge = (u * 42. + v * 2.2).cos();
                let x = side * (0.039 + u * 1.11 + 0.14 * v);
                let y = 35.77 - 0.36 * u * u - 0.24 * v - 0.92 * u * v + 0.025 * ridge;
                let z = 3.64 - 0.48 * u * u + 0.48 * v * u + 0.14 * (v * PI).sin();
                at(
                    vec3(x, y, z),
                    Vec3::Z,
                    HEAD,
                    SILVER * (0.93 - 0.17 * v + 0.14 * ridge),
                )
            });
            self.panel((8, 3), (6, 2), THREAD, |u, v| {
                let x = side * (0.197 + 1.11 * u);
                let y =
                    37.087 + 0.119 * (PI * u).sin() + 0.157 * v * (1. - 0.81 * u * u) + 0.054 * u;
                let z = 3.623 - 0.159 * u - 0.56 * u * u + 0.057 * (v * PI).sin();
                at(
                    vec3(x, y, z),
                    Vec3::Z,
                    BROW,
                    SILVER * (0.58 + 0.35 * v - 0.13 * u + 0.1 * (u * 23.).sin()),
                )
            });
        }
    }
    // A shopkeeper's folded linen and a rider's weighted short mantle.
    // Both are fitted around the same VNP torso. The mantle is left open
    // at the front and goes with the shoulders as she checks the packet.
    fn dress_trade(&mut self, p: &Pivots, wen: bool) {
        let lap = if wen {
            vec3(136., 91., 58.)
        } else {
            vec3(54., 75., 83.)
        };
        let collar = if wen {
            vec3(197., 168., 119.)
        } else {
            RUSSET * 1.23
        };
        self.panel((20, 8), (12, 5), WOOL, |u, v| {
            let a = (u - 0.5) * (if wen { TAU } else { 5.18 }) + PI;
            let n = ring(a);
            let fold = 0.092 * (7. * a + 0.85 * v).sin() + 0.062 * (v * 16. + 1.6 * n.x).cos();
            let y = 33.67
                - v * (if wen {
                    2.75 + 0.9 * n.z
                } else {
                    6.72 - 2.32 * n.z + 0.27 * n.x
                });
            let sweep = ramp((33.64 - y) / 3.46);
            let r = 0.24 * fold + 0.071 * (v * 21. + 4. * n.z).cos();
            let extent = if wen { 2.68 } else { 4.21 };
            let width = 1.90 + (extent + r) * sweep;
            let depth = 2.05 + (1.83 + r) * sweep + (if wen { 0.12 } else { 0.29 });
            let q = vec3(n.x * width, y, 1.15 - 0.53 * sweep + n.z * depth);
            let dye = if v < 0.18 || v > 0.91 { collar } else { lap };
            let shoulder = if n.x > 0. { LEFT_ARM } else { RIGHT_ARM };
            at(q, n, SPINE, dye * (0.96 + 0.91 * fold))
                .blend(shoulder, ramp((q.x.abs() - 3.1) / 2.7) * 0.76)
        });
        for (i, slot) in [(LEFT_ARM, 7), (RIGHT_ARM, PALM)] {
            let (a, b, c) = (p[i], p[i + 1], p[slot]);
            let upper = (b - a).normalize();
            let lower = (c - b).normalize();
            let sleeve = |u: f32, v: f32| {
                let t = if wen {
                    0.43 + v * 0.58
                } else {
                    -0.22 + v * 1.61
                };
                let flex = ramp((t - 0.77) / 0.42);
                let axis = upper.lerp(lower, flex).normalize();
                let right = axis.cross(Vec3::Z).normalize();
                let n = right * (u * TAU).cos() + right.cross(axis) * (u * TAU).sin();
                let line = if t < 1. {
                    a.lerp(b, t)
                } else {
                    b.lerp(c, t - 1.)
                };
                let folds = 0.19 * (v * 15.7 + 1.05 * n.z).cos() + 0.063 * (u * 33. + 2. * v).cos();
                let r = if wen {
                    1.46 + 0.26 * (v * PI).sin() + folds
                } else {
                    1.79 + 0.13 * v + folds
                };
                let dye = if v < 0.14 || v > 0.91 {
                    collar
                } else if wen {
                    LINEN * 0.93
                } else {
                    lap * 1.21
                };
                let q = at(line + n * r, n, i, dye * (0.96 + 0.86 * folds)).blend(i + 1, flex);
                if t < 0.25 {
                    q.blend(SPINE, 1. - ramp((t + 0.25) / 0.5))
                } else {
                    q
                }
            };
            if wen {
                self.panel((10, 7), (6, 4), WOOL, sleeve);
            } else {
                self.panel((11, 8), (6, 5), WOOL, sleeve);
            }
        }
        // Gather the apron into tied linen tabs. The post carrier instead
        // has a back drape with piped edges below the leather sling.
        if wen {
            for side in [-1., 1.] {
                self.panel((4, 8), (3, 4), WOOL, |u, v| {
                    let a = side * (1.29 + 0.51 * v + 0.07 * (4. * v).sin()) + 0.37 * (u - 0.5);
                    let y = 24.23 - v * (8.7 + side * 2.21 + 0.67 * u);
                    let n = ring(a);
                    let r = 0.12 * (u * 11. + v * 5.).sin() + 0.44 * v;
                    at(
                        vec3(n.x * (4.71 + r), y, 0.44 + n.z * (4.05 + r)),
                        n,
                        HIPS,
                        if u < 0.15 || u > 0.85 {
                            OCHRE
                        } else {
                            PINE * 1.25
                        },
                    )
                    .blend(SPINE, ramp((y - 19.7) / 4.2))
                });
            }
        } else {
            self.panel((9, 8), (5, 5), WOOL, |u, v| {
                let a = (u - 0.5) * 2.85 + PI;
                let n = ring(a);
                let r = 0.19 * (u * 32. + v * 1.37).cos() + 0.64 * v;
                let y = 29.6 - v * (10.15 - 2.4 * n.z);
                at(
                    vec3(n.x * (5.49 + r), y, 0.31 + n.z * (4.22 + r)),
                    n,
                    HIPS,
                    if u < 0.09 || u > 0.91 || v > 0.92 {
                        RUSSET
                    } else {
                        lap * (0.78 + r * 0.37)
                    },
                )
                .blend(SPINE, ramp((y - 18.) / 5.1))
            });
        }
    }

    fn shops(&mut self, p: &Pivots) {
        // Wen wears a wrap-around apron, absent on the post
        // carrier. Mei's document strap crosses to her left shoulder.
        self.layer = 1;
        self.dress_trade(p, true);
        self.panel((10, 6), (6, 4), WOOL, |u, v| {
            let a = (u - 0.5) * 2.42;
            let n = ring(a);
            let fold = (u * 27. + v).cos();
            let y = 23.8 - v * (12.75 + 0.84 * n.z);
            let r = 0.1 * fold + 0.35 * v;
            at(
                vec3(n.x * (4.69 + r), y, 0.65 + n.z * (4.01 + r)),
                n,
                HIPS,
                if u < 0.12 || u > 0.88 || v > 0.96 {
                    OCHRE
                } else {
                    PINE * (1. + 0.15 * fold)
                },
            )
            .blend(SPINE, ramp((y - 20.) / 4.3))
        });
        // Silk braid and a brass drop hang on Wen's visible side.
        self.panel((8, 8), (5, 5), THREAD, |u, v| {
            let n = ring(u * TAU);
            let p = vec3(
                -1.86 + 0.33 * v,
                35.51 - 5.87 * v,
                1.11 + 1.52 * v + 0.26 * (v * PI).sin(),
            );
            let r = (0.31 + 0.061 * (v * 23.).sin()) * (1. - 0.52 * v * v);
            at(
                p + r * n,
                n,
                HEAD,
                vec3(51., 36., 32.) * (0.85 + 0.35 * n.x),
            )
        });
        self.panel((8, 4), (5, 3), COPPER, |u, v| {
            let n = ring(TAU * u) * (PI * v).sin() + Vec3::Y * (PI * v).cos();
            at(vec3(-1.56, 29.76, 2.62) + n * 0.314, n, HEAD, OCHRE * 1.25)
        });

    }
}

pub(super) fn greet(p: &Pivots, t: f32, effect: Option<(Effect, u8)>, subtick: f32) -> Palette {
    let breath = (t * 1.63).sin();
    let idle = ((t * 0.89).cos() * 0.5 + 0.5).powi(3);
    let look = (t * 0.62).sin() * (t * 0.27).cos();
    let u = match effect {
        Some((Effect::Exchange, left)) if (1..=26).contains(&left) => {
            (26. - left as f32 + subtick.clamp(0., 1.)) / 26.
        }
        _ => 0.,
    };
    let pulse = |start: f32, peak: f32, hold: f32, end: f32| {
        ramp((u - start) / (peak - start)) * (1. - ramp((u - hold) / (end - hold)))
    };
    let bow = pulse(0., 0.22, 0.29, 0.53);
    let offer = pulse(0.19, 0.49, 0.69, 1.);
    let words = pulse(0.21, 0.36, 0.79, 0.97);
    let read = idle * (1. - pulse(0., 0.18, 0.74, 1.));
    let turn = 0.116 * look * (1. - offer) + 0.169 * offer + 0.14 * read;
    let lean = 0.083 + 0.011 * breath + 0.21 * bow + 0.043 * idle;
    let x = Quat::from_rotation_x;
    let y = Quat::from_rotation_y;
    let z = Quat::from_rotation_z;
    let mut m = [Mat4::IDENTITY; 14];
    m[SPINE] = hinge(p[HIPS], y(turn) * z(0.017 * breath) * x(lean));
    m[HEAD] = m[SPINE]
        * hinge(
            p[HEAD] - Vec3::Y * 1.56,
            y(look * 0.25 * (1. - words) - 0.23 * offer)
                * x(-0.082 + 0.12 * bow + 0.027 * breath + 0.37 * read - 0.054 * offer),
        );
    waybill::present(&mut m, p, breath, read, offer, bow);
    let vowel = words * (0.51 + 0.31 * (u * 39.).sin() + 0.18 * (u * 19.).sin());
    m[JAW] = m[HEAD] * hinge(p[HEAD], x(0.079 * vowel));
    m[BROW] = m[HEAD] * Mat4::from_translation(Vec3::Y * (0.112 * offer - 0.042 * bow));
    m
}

pub(super) use waybill::{chart_uv, spread, trade};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acknowledgement_starts_and_ends_on_the_ambient_pose_with_the_scroll_in_hand() {
        let village = Village::decode(true);
        let p = &village.0[LIN].pivots;
        let idle = greet(p, 2.1, None, 0.);
        let pose = |n: u8, t: f32| greet(p, 2.1, Some((Effect::Exchange, n)), t);
        assert_eq!(idle, pose(26, 0.));
        assert_eq!(idle, pose(1, 1.));
        assert_eq!(idle, pose(0, 0.));
        assert_eq!(idle, greet(p, 2.1, Some((Effect::Guard, 17)), 0.));
        let head = |m: Palette| m[HEAD].transform_point3(p[HEAD]);
        let hand = |m: Palette| m[LEFT_ELBOW].transform_point3(p[7]);
        assert!(head(pose(20, 0.)).z > head(idle).z + 2.4);
        assert!(hand(pose(11, 0.)).y > hand(idle).y + 3.2);
        let mut last = idle;
        for ticks in (1..=26).rev() {
            for i in 0..=4 {
                let m = pose(ticks, 0.25 * i as f32);
                let palm = m[RIGHT_ELBOW].transform_point3(p[PALM]);
                assert!(m[LOAD].transform_point3(Vec3::ZERO).distance(palm) < 0.48);
                assert_eq!(m[HIPS], Mat4::IDENTITY);
                assert!(head(m).distance(head(last)) < 0.42);
                assert!(hand(m).distance(hand(last)) < 0.75);
                last = m;
            }
        }
    }

    #[test]
    fn lin_has_a_bound_beard_and_continuous_cuffs_in_both_presets() {
        for low in [true, false] {
            let village = Village::decode(low);
            let actor = &village.0[LIN];
            let mut beard = 0;
            let mut sleeves = [0; 2];
            for b in &actor.batches {
                for s in &b.bind {
                    assert!(s.material <= FIXED && s.material != 5);
                    assert!((0.0..=1.).contains(&s.weight));
                    if s.material != FIXED {
                        continue;
                    }
                    if s.b as usize == JAW && s.point.y < 34. {
                        beard += 1;
                    }
                    for (i, j) in [LEFT_ELBOW, RIGHT_ELBOW].into_iter().enumerate() {
                        if s.b as usize == j && s.weight > 0.9 {
                            sleeves[i] += 1;
                        }
                    }
                }
            }
            assert!(beard > 40 && sleeves.iter().all(|s| *s > 32));
            for tick in [25, 19, 14, 9, 3, 1] {
                let m = greet(&actor.pivots, 0.23, Some((Effect::Exchange, tick)), 0.5);
                for b in actor.batches.iter().flat_map(|batch| &batch.bind) {
                    let (v, n) = b.deform(&m);
                    assert!(v.is_finite() && v.length() < 55. && n.is_finite());
                }
            }
        }
    }
}
