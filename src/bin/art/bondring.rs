//! The old kennel court: an eight-sided limestone sill, with cooler inset
//! training slabs and timberless thresholds. Keep the center quiet so enemy
//! tells and a grounded wolf silhouette remain the only moving signals.
use super::{Builder, hash, shade};
use lantern_vale::world::CAMP;
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_8, TAU};

const SILT: Color = Color::new(0.35, 0.34, 0.30, 1.);
const FLAG: Color = Color::new(0.57, 0.62, 0.60, 1.);
const LIME: Color = Color::new(0.93, 0.85, 0.72, 1.);
const BASALT: Color = Color::new(0.38, 0.44, 0.43, 1.);
const CALCITE: Color = Color::new(0.72, 0.69, 0.56, 1.);
const JADE: Color = Color::new(0.27, 0.37, 0.31, 1.);
const ORE: Color = Color::new(0.45, 0.33, 0.21, 1.);

fn corner(i: usize) -> Vec3 {
    let a = FRAC_PI_8 + i as f32 * (TAU / 8.);
    vec3(a.cos(), 0., a.sin())
}

pub(super) fn floor(
    stone: &mut Builder,
    brick: &mut Builder,
    details: &mut Builder,
    rock: &mut Builder,
    low: bool,
) {
    let center = vec3(CAMP.x, 0., CAMP.z);
    let n = if low { 4 } else { 7 };
    for sector in 0..8 {
        let bearing = |t: f32| corner(sector).lerp(corner((sector + 1) % 8), t);
        let p = |t: f32, r: f32, y: f32| center + bearing(t) * r + Vec3::Y * y;
        let f = |a, b, r, s, y, h| [p(a, r, y), p(b, r, y), p(b, s, h), p(a, s, h)];
        // Under-bed faces still show through the flagstone joints. Let the
        // broad shoulder run out unevenly into natural ground, as on the kiln.
        let reach = |i: usize| 187. + hash((i % 8) as u32 * 31 + 129) * 45.;
        rock.poly(
            &[
                center + Vec3::Y * 0.20,
                p(0., 147., 0.24),
                p(1., 147., 0.24),
            ],
            SILT,
        );
        rock.poly(
            &[
                p(0., 147., 0.24),
                p(1., 147., 0.24),
                p(1., reach(sector + 1), 0.105),
                p(0., reach(sector), 0.105),
            ],
            shade(SILT, 0.89),
        );
        let end = rock.vertices.len();
        for v in &mut rock.vertices[end - 2..end] {
            v.color[3] = 0;
        }
        // A low face in the shadow of the curved stone wear, not a step. Dark
        // wash troughs separate the two top courses from the fieldstone apron.
        brick.poly(&f(0., 1., 98.8, 118., 0.385, 0.385), shade(BASALT, 0.73));
        for (r, s, y, h, c) in [
            (100., 102.15, 0.52, 0.75, shade(BASALT, 0.87)),
            (115.2, 117.6, 0.77, 0.49, shade(CALCITE, 0.71)),
            (118.1, 123.55, 0.445, 0.425, shade(BASALT, 0.70)),
        ] {
            brick.poly(&f(0., 1., r, s, y, h), c);
        }
        for i in 0..n {
            let k = (sector * 143 + i * 49) as u32;
            let a = i as f32 / n as f32;
            let b = (i + 1) as f32 / n as f32;
            let gap = 0.0044 + 0.0033 * hash(k + 29);
            let repair = sector == 1 && i + 1 >= n / 2 && i <= n / 2 + 1;
            let silver = shade(
                if repair { CALCITE } else { LIME },
                0.82 + 0.20 * hash(k + 7),
            );
            let y = 0.76 + hash(k + 6) * 0.10;
            let q = f(a + gap, b - gap, 102.2, 114.9 + 0.35 * hash(k + 70), y, y);
            if low {
                brick.poly(&q, silver);
            } else {
                let [l, m, u, v] = q;
                // Spall the outer corner, catching brighter lime along the
                // dressed nose. The second bevel is partly lost at the joint.
                let chip = (m - l).normalize() * (1.2 + 1.28 * hash(k + 54));
                let tail = (u - m).normalize() * 1.23;
                brick.poly(&[l, m - chip, m + tail, u, v], silver);
                brick.poly(
                    &[
                        v,
                        u,
                        u.lerp(p(b, 117., 0.55), 0.34),
                        v.lerp(p(a, 117., 0.55), 0.34),
                    ],
                    shade(silver, 0.79),
                );
            }
            // Larger outer plates are prone to losing corners. Vary their
            // distance from the sill instead of drawing one artificial outline.
            let end = 133.9 + hash(k + 71) * 9.5;
            let shoulder = shade(CALCITE, 0.63 + 0.28 * hash(k + 43));
            brick.poly(
                &[
                    p(a + gap, 123.9, 0.51),
                    p(b - gap, 123.7, 0.51),
                    p(b - 0.021, end - 1.8, 0.40),
                    p(a + 0.024, end, 0.403),
                ],
                shoulder,
            );
        }
        // Huge central stone pads with interrupted running-bond joints. These
        // marks are low contrast and broken, never an imitation enemy tell.
        for (row, (r, s)) in [(10., 32.), (32.42, 55.), (55.44, 77.), (77.55, 100.)]
            .into_iter()
            .enumerate()
        {
            let width = if low { 3 } else { 5 };
            let stagger = if (row + sector) % 2 == 0 { 0.65 } else { 0.42 };
            let cut = |i| {
                if i == 0 {
                    0.
                } else if i == width {
                    1.
                } else {
                    (i as f32 - stagger) / (width as f32 - 1.)
                }
            };
            for i in 0..width {
                let k = (sector * 728 + row * 271 + i * 73) as u32;
                let a = cut(i) + 0.003;
                let b = cut(i + 1) - 0.003;
                let high = 0.508 + hash(k) * 0.061;
                let tint = shade(FLAG, 0.88 + 0.23 * hash(k + 13));
                stone.poly(&f(a, b, r, s, high, high), tint);
            }
        }
        stone.poly(
            &[
                center + Vec3::Y * 0.513,
                p(0., 10., 0.513),
                p(1., 10., 0.513),
            ],
            shade(FLAG, 0.91),
        );
        if sector % 2 == 0 {
            tablet(
                details,
                p(0.50, 108.2, 0.875),
                bearing(0.5).normalize(),
                low,
            );
        }
    }
}

fn tablet(details: &mut Builder, origin: Vec3, radial: Vec3, low: bool) {
    let along = radial.cross(Vec3::Y);
    let at = |x, y, depth| origin + along * x + radial * y + Vec3::Y * depth;
    // Four old makers' plates worked into the sill: bronze cradle, mineral
    // inset, canine spoor punch. A pale chip in the one face sells the age.
    let hex = |w: f32, z: f32, y: f32| {
        [
            at(-w, 0., y),
            at(-w * 0.64, -z, y),
            at(w * 0.64, -z, y),
            at(w, 0., y),
            at(w * 0.64, z, y),
            at(-w * 0.64, z, y),
        ]
    };
    details.poly(&hex(9.6, 5.05, 0.), ORE);
    details.poly(&hex(8.73, 4.25, 0.04), JADE);
    details.poly(
        &[
            at(-2.7, -0.8, 0.061),
            at(-0.8, 0.98, 0.061),
            at(0.76, 0.98, 0.061),
            at(2.63, -0.8, 0.061),
            at(1.02, -2.18, 0.061),
            at(-1.36, -2.2, 0.061),
        ],
        shade(CALCITE, 0.85),
    );
    for i in 0..4 {
        let x = (i as f32 - 1.5) * 2.39;
        let y = 2.9 - x.abs() * 0.44;
        details.poly(
            &[
                at(x - 0.74, y, 0.061),
                at(x, y + 1.01, 0.061),
                at(x + 0.79, y, 0.061),
                at(x, y - 0.66, 0.061),
            ],
            shade(CALCITE, 0.84),
        );
    }
    if !low {
        details.poly(
            &[
                at(7.26, -2.92, 0.061),
                at(5.38, -2.02, 0.061),
                at(5.92, -3.84, 0.061),
            ],
            shade(ORE, 1.15),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn court_floor_stays_below_telegraphs_and_mesh_budgets() {
        for (low, cap) in [(true, 620), (false, 1160)] {
            let [mut a, mut b, mut c, mut d] = std::array::from_fn(|_| Builder::new());
            floor(&mut a, &mut b, &mut c, &mut d, low);
            let meshes: Vec<_> = [a, b, c, d].into_iter().flat_map(Builder::finish).collect();
            let triangles: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
            println!(
                "Bond Trial floor: {triangles}/{cap} triangles, {} meshes (low={low})",
                meshes.len()
            );
            assert!(meshes.len() <= 4 && triangles <= cap);
            let mut corners = [false; 4];
            for m in meshes {
                assert!(m.indices.iter().all(|&i| (i as usize) < m.vertices.len()));
                for v in m.vertices {
                    let p = v.position;
                    let x = p.x - CAMP.x;
                    let z = p.z - CAMP.z;
                    assert!(p.is_finite() && v.uv.is_finite() && v.normal.is_finite());
                    assert!((0.10..0.95).contains(&p.y) && x.hypot(z) <= 233.);
                    if x.hypot(z) < 90. {
                        assert!(p.y < 0.60, "center must stay open for tells");
                    }
                    if x.hypot(z) > 100. && p.y > 0.9 {
                        corners[(x > 0.) as usize + 2 * (z > 0.) as usize] = true;
                    }
                }
            }
            assert!(corners.into_iter().all(|l| l));
        }
    }
}
