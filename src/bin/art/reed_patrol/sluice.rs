//! A harvested reed bed edge, not a second river. All troughs are shallow,
//! crossable and lower than the combat projection plane. The retained water
//! uses the same shader branches as the Works and the river, not a new pass.
use super::{Builder, LIME, SLATE, field, hash, highland, shade};
use macroquad::prelude::*;

const MARL: Color = Color::new(0.69, 0.57, 0.33, 1.);
const WATER: Color = Color::new(0.24, 0.32, 0.29, 1.);
const STUBBLE: Color = Color::new(0.82, 0.72, 0.35, 1.);

/// Curved centreline of one shallow contour. Neighbours use exactly the
/// same coordinates at their shared edge so the cart track remains dry.
struct Terraces {
    left: f32,
    right: f32,
    z: f32,
    rows: u32,
    step: f32,
}
impl Terraces {
    fn at(&self, t: f32, row: f32, y: f32) -> Vec3 {
        let x = self.left + (self.right - self.left) * t;
        let bend = field(x / 84., self.z / 38.) - 0.5;
        let margin = 4. * t * (1. - t);
        let d = row * self.step * (0.12 + margin.sqrt() * 0.88);
        let end = (margin * 3.).min(1.);
        vec3(
            x - d.abs() * 0.24 * (2. * t - 1.),
            y * end - 0.14 * (1. - end),
            self.z + d + 10. * bend + 2.6 * (x * 0.04).sin(),
        )
    }

    fn build(&self, pave: &mut Builder, water: &mut Builder, leaf: &mut Builder, low: bool) {
        let n = ((self.right - self.left) / if low { 27. } else { 16. }).ceil() as u32;
        for j in 0..self.rows {
            let flow = if j == 0 { -39. } else { -24. };
            let r = j as f32;
            for i in 0..n {
                let seed = j * 1001 + i * 157 + self.left as u32;
                let at = |v: f32, u: f32, y: f32| self.at((i as f32 + v) / n as f32, r + u, y);
                let section = |u: f32, y: f32, v: f32, h: f32| {
                    [at(0., u, y), at(0., v, h), at(1., v, h), at(1., u, y)]
                };
                // Shallow open strip alongside each low warm earthen bank.
                // Mud and cut straw occupy the larger back plots.
                let wet = if j == 0 { 0.78 } else { 0.36 };
                let loam = shade(MARL, 0.94 + hash(seed) * 0.28);
                if j == 0 || hash(seed + 28) > 0.47 {
                    water.poly_marked(&section(0., 0.29, wet, 0.29), WATER, flow);
                } else {
                    pave.poly_marked(&section(0., 0.29, wet, 0.29), shade(loam, 0.88), -25.);
                }
                pave.poly_marked(&section(wet, 0.29, 0.87, 0.85), loam, -25.);
                pave.poly_marked(&section(0.87, 0.85, 1., 0.29), shade(loam, 0.82), -25.);
                if j == 0 {
                    pave.poly_marked(&section(-0.2, 0.11, 0., 0.29), loam, -25.);
                }
                // A few irregular stepping slabs across each ditch. There
                // is no collision rail, implied ledge or hidden deep water.
                if i == n / 2 || i == 1 {
                    let c = shade(LIME, 0.63 + hash(seed + 38) * 0.22);
                    pave.poly(
                        &[
                            at(0.19, -0.05, 0.78),
                            at(0.27, 0.84, 1.02),
                            at(0.62, 0.87, 1.03),
                            at(0.63, 0.02, 0.78),
                        ],
                        c,
                    );
                }
                let count = if low { 2 } else { 4 };
                for k in 0..count {
                    let key = seed + 71 * k;
                    let v = (k as f32 + hash(key + 701)) / count as f32;
                    let u = 0.75 + 0.23 * hash(key + 5);
                    let foot = at(v, u, 0.40);
                    let side = vec3(3.7 + hash(key + 1) * 3., 0., hash(key + 2) * 2. - 1.);
                    let extent = vec3(0.23, 0.83 + hash(key + 14) * 0.24, 0.20);
                    let color = if j == 0 {
                        Color::new(0.59, 0.60, 0.28, 1.)
                    } else {
                        STUBBLE
                    };
                    highland::leaves(
                        leaf,
                        foot + extent,
                        side,
                        extent,
                        shade(color, 0.78 + hash(key + 17) * 0.37),
                        false,
                    );
                }
            }
        }
    }
}

pub(super) fn cut(
    pave: &mut Builder,
    stone: &mut Builder,
    plain: &mut Builder,
    leaf: &mut Builder,
    low: bool,
) {
    let plots = [
        Terraces {
            left: 1094.,
            right: 1307.,
            z: 633.,
            rows: 2,
            step: -21.,
        },
        Terraces {
            left: 1340.,
            right: 1614.,
            z: 624.,
            rows: 3,
            step: -18.,
        },
        Terraces {
            left: 1639.,
            right: 1775.,
            z: 631.,
            rows: 4,
            step: -21.,
        },
        Terraces {
            left: 1497.,
            // Leave a dry, uninterrupted shoulder at the lookout spur;
            // channels end at the field rather than slicing across the path.
            right: 1621.,
            z: 748.,
            rows: 3,
            step: 18.,
        },
    ];
    for plot in plots {
        plot.build(pave, plain, leaf, low);
    }
    // Cross-grain pavement past the washed-out slabs, with a split gutter
    // that tracks the narrowing carriageway and feeds the terrace cuts.
    let scale = stone.tiling;
    stone.tiling = 51.;
    let n = if low { 30 } else { 48 };
    let spacing = 510. / n as f32;
    for side in [-1., 1.] {
        let line = |x: f32| {
            let t = ((x - 1360.) / 440.).clamp(0., 1.);
            683. + t * 13. + (1. - t) * (x * 0.044).sin() * 4. + side * (34. - t * 9.)
        };
        for j in 0..n {
            let seed = 277 + j * 79 + if side > 0. { 113 } else { 0 };
            let x = 1277. + spacing * j as f32;
            if (1331. ..1355.).contains(&x) {
                continue;
            }
            let at = |u: f32, z: f32, y: f32| {
                let q = x + u * spacing;
                vec3(q, y, line(q) + z * side)
            };
            if j == n - 1 || hash(seed + 7) > 0.78 {
                continue;
            }
            let y = 0.85 + hash(seed + 43) * 0.19;
            let wet = hash(seed + 17) > 0.33;
            let bed = [
                at(0., -2., 0.61),
                at(1., -2., 0.61),
                at(1., 3., 0.61),
                at(0., 3., 0.61),
            ];
            if wet {
                plain.poly_marked(&bed, WATER, -24.);
            } else {
                pave.poly(&bed, shade(MARL, 0.8));
            }
            for (a, b) in [(-5.6, -1.8), (2.8, 5.3)] {
                let c = shade(SLATE, 0.92 + 0.17 * hash(seed + 8));
                let wedge = [
                    at(0.023, a, y),
                    at(0.97, a, y),
                    at(0.96, b, y),
                    at(0.04, b, y),
                ];
                stone.poly(&wedge, c);
                if !low {
                    let s = if a < 0. { 2 } else { 0 };
                    let (p, q) = (wedge[s], wedge[s + 1]);
                    stone.poly(
                        &[p, q, q - Vec3::Y * 0.53, p - Vec3::Y * 0.53],
                        shade(c, 0.57),
                    );
                }
            }
        }
    }
    stone.tiling = scale;
}
