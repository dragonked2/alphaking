//! High, pole-free shades make a continuous textile street. Dyer linen
//! remains visible underneath and the westward wall stays usable as before.
use super::*;
use crate::art::{post::weave, works::beam};
use std::f32::consts::{PI, TAU};

const FLAX: Color = Color::new(0.86, 0.78, 0.62, 1.);
const BRONZE: Color = Color::new(0.86, 0.63, 0.31, 1.);
const INDIGO: Color = Color::new(0.26, 0.43, 0.48, 1.);

/// Braced, retractable dyed linen. Both outer arms hinge into the fascia of the
/// post, not into the player's lane. The middle is pulled slightly lower.
pub(super) fn guild(wood: &mut Builder, trim: &mut Builder, low: bool) {
    let (x, z, w, _) = lantern_vale::world::BUILDINGS[3];
    fanlights(wood, trim, low);
    let p = vec3(x - w * 0.5, 0., z + 8.);
    for end in [-1., 1.] {
        let edge = p + Vec3::Z * end * 28.;
        beam(
            wood,
            edge + vec3(-1., 72., 0.),
            edge + vec3(-40., 51.2, 0.),
            1.54,
            CEDAR,
        );
        beam(
            wood,
            edge + vec3(-1., 41., 0.),
            edge + vec3(-37., 52.8, 0.),
            1.28,
            shade(CEDAR, 0.77),
        );
        wood.block(edge + vec3(-1.75, 55.3, 0.), vec3(2.44, 36.4, 2.64), CEDAR);
        for y in [41., 72.] {
            trim.block(
                edge + vec3(-2., y, 0.),
                vec3(2.73, 2.42, 2.91),
                shade(INK, 0.68),
            );
        }
    }
    wood.block(
        p + vec3(-40., 51., 0.),
        vec3(1.72, 1.82, 61.),
        shade(CEDAR, 0.87),
    );
    let shape = |s: f32, v: f32| {
        let slack = (PI * v).sin();
        let seam = (s * 5. * TAU).cos();
        let sag = 4.82 * slack * (1. - s.abs().powi(2));
        p + vec3(
            -2. - 40. * v,
            73.6 - 21. * v - sag - 0.8 * slack * (seam + 0.37 * v),
            s * 31.25,
        )
    };
    let n = if low { 10 } else { 20 };
    for i in 0..n {
        let u = i as f32 / n as f32;
        let v = (i + 1) as f32 / n as f32;
        let (a, b) = (u * 2. - 1., v * 2. - 1.);
        let dye = if i == 0 || i + 1 == n {
            FLAX
        } else {
            shade(INDIGO, 0.82 + hash(i + 34) * 0.18)
        };
        let strips: &[f32] = if low {
            &[0., 0.45, 0.86, 0.90, 1.]
        } else {
            &[0., 0.23, 0.44, 0.68, 0.86, 0.90, 0.965, 1.]
        };
        for strip in strips.windows(2) {
            let (l, r) = (strip[0], strip[1]);
            let pigment = if l == 0.86 {
                FLAX
            } else if l == 0.965 {
                BRONZE
            } else {
                dye
            };
            weave(
                wood,
                [shape(a, l), shape(b, l), shape(b, r), shape(a, r)],
                [u, v],
                [l, r],
                pigment,
            );
        }
    }
    // Panels are individual cords under a common rolled hem. No solid
    // partition or rigid curtain hangs below head height.
    for j in 0..5 {
        let dx = (j as f32 - 2.) * 12.43;
        let drop = 6.7 + hash(j + 13) * 1.45;
        let edge = |s: f32, t: f32| {
            p + vec3(
                -42. - 0.41 * (PI * s).sin() * t,
                52.6 - t * (drop - 1.32 * s * s),
                dx + 6.11 * s,
            )
        };
        let count = if low { 2 } else { 4 };
        for i in 0..count {
            let l = i as f32 / count as f32;
            let r = (i + 1) as f32 / count as f32;
            let (a, b) = (l * 2. - 1., r * 2. - 1.);
            for (t, k, dye) in [(0., 0.78, INDIGO), (0.78, 0.88, BRONZE), (0.88, 1., INDIGO)] {
                weave(
                    wood,
                    [edge(a, t), edge(b, t), edge(b, k), edge(a, k)],
                    [l, r],
                    [t, k],
                    dye,
                );
            }
        }
        let o = edge(0., 0.4) - Vec3::X * 0.41;
        // A shuttle between two stitches, repeated on the awning and loom.
        for s in [-1., 1.] {
            trim.poly_marked(
                &[
                    o + Vec3::Y * 1.41,
                    o + Vec3::Z * 3.7 * s,
                    o - Vec3::Y * 1.41,
                    o + Vec3::Z * 1.23 * s,
                ],
                FLAX,
                -27.,
            );
        }
    }
}

/// Oiled-paper fanlights sit in the stone rebates above the parcel
/// shelf. Kept behind the front edge: the arch casts onto each fan.
fn fanlights(wood: &mut Builder, trim: &mut Builder, low: bool) {
    let (x, z, w, d) = lantern_vale::world::BUILDINGS[3];
    let bay = (w - 7.) / 3.;
    let n = if low { 8 } else { 12 };
    for j in -1..=1 {
        let p = vec3(x + bay * j as f32, 42.1, z - d * 0.5 + 2.4);
        let rim = |i: i32, r: f32, offset: f32| {
            let t = PI * i as f32 / n as f32;
            p + vec3(t.cos() * 15.9 * r, t.sin() * 12.35 * r, -offset)
        };
        for i in 0..n {
            let (q, r) = (rim(i, 1., 0.), rim(i + 1, 1., 0.));
            let amber = if j == 0 {
                Color::new(0.73, 0.46, 0.20, 1.)
            } else {
                Color::new(0.52, 0.34, 0.18, 1.)
            };
            trim.poly_marked(
                &[p, q, r],
                shade(amber, 0.93 + 0.12 * hash(i as u32 + 39)),
                -6.,
            );
            wood.poly(
                &[
                    rim(i, 1.04, 0.53),
                    rim(i + 1, 1.04, 0.53),
                    rim(i + 1, 0.91, 0.53),
                    rim(i, 0.91, 0.53),
                ],
                shade(CEDAR, 0.52),
            );
            let v = (r - q).normalize() * 0.38;
            let o = p - Vec3::Z * 0.69;
            let end = rim(i, 1., 0.69);
            wood.poly(&[o - v, end - v, end + v, o + v], shade(CEDAR, 0.53));
            if !low {
                wood.poly(
                    &[
                        rim(i, 0.40, 0.45),
                        rim(i + 1, 0.40, 0.45),
                        rim(i + 1, 0.33, 0.45),
                        rim(i, 0.33, 0.45),
                    ],
                    shade(CEDAR, 0.60),
                );
            }
        }
        wood.block(p - Vec3::Z * 0.55, vec3(32.3, 1.37, 1.61), CEDAR);
    }
}

/// A stitched counter shade with bound rear seam. The old straight beam
/// cut through the cloth at eye height in the opening shot.
pub(super) fn counter(
    wood: &mut Builder,
    trim: &mut Builder,
    counter: lantern_vale::world::MarketCounter,
    high: f32,
    rise: f32,
    face: f32,
    tint: Color,
    low: bool,
) {
    let (x, z, w, d) = (counter.x, counter.z, counter.w, counter.d);
    let n = if low { 8 } else { 16 };
    let shape = |u: f32, t: f32| {
        let drop = (t * PI).sin();
        let fold = (u * TAU * 3. + t * 0.56).cos();
        let belly = 3.8 - (u - 0.5).abs().powi(2) * 9.8;
        vec3(
            x + (u - 0.5) * (w + 16.),
            high + 1.87 + (2. * t - 1.) * rise - (belly + 0.85 * fold) * drop,
            z + (t * 2. - 1.) * face * (d * 0.54 + 7.),
        )
    };
    let strips: &[f32] = if low {
        &[0., 0.12, 0.5, 0.92, 1.]
    } else {
        &[0., 0.052, 0.106, 0.17, 0.46, 0.77, 0.89, 0.93, 1.]
    };
    for j in 0..n {
        let (a, b) = (j as f32 / n as f32, (j + 1) as f32 / n as f32);
        let edge = j.min(n - 1 - j);
        let hue = match edge {
            0 => FLAX,
            1 => shade(tint, 0.66),
            _ => shade(tint, 0.89 + hash(j + 34) * 0.21),
        };
        for band in strips.windows(2) {
            let (l, r) = (band[0], band[1]);
            let pigment = if l == 0.052 || l == 0.89 {
                FLAX
            } else if l == 0.106 {
                shade(tint, 0.64)
            } else {
                hue
            };
            weave(
                wood,
                [shape(a, l), shape(b, l), shape(b, r), shape(a, r)],
                [a, b],
                [l, r],
                pigment,
            );
        }
        for t in [0., 1.] {
            let e = |u: f32| shape(u, t);
            let at = |u: f32| {
                e(u) - Vec3::Y * (3.3 + 1.29 * (u * TAU * 4.).cos())
                    + Vec3::Z * face * (2. * t - 1.) * 0.35
            };
            let (l, r) = (at(a), at(b));
            trim.poly_marked(&[e(a), e(b), r, l], shade(hue, 1.11), -5.);
            let h = Vec3::Y * 0.55;
            trim.poly_marked(
                &[l, r, r - h, l - h],
                if j % 2 == 0 { BRONZE } else { FLAX },
                -5.,
            );
        }
    }
    if !low {
        for s in [-1., 1.] {
            let at = |t: f32| shape(0.5 + s * 0.375, t) + Vec3::Y * 0.28;
            // Each seam follows the same fold profile as its panel.
            let v = Vec3::X * 0.41;
            for band in strips.windows(2) {
                let (l, r) = (at(band[0]), at(band[1]));
                trim.poly_marked(&[l - v, l + v, r + v, r - v], BRONZE, -5.);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clothier_arms_and_awning_leave_the_approach_open() {
        for low in [true, false] {
            let [mut b, mut t] = std::array::from_fn(|_| Builder::new());
            guild(&mut b, &mut t, low);
            let mut count = 0;
            for m in [b, t].into_iter().flat_map(Builder::finish) {
                count += m.indices.len() / 3;
                assert!(m.indices.iter().all(|&i| usize::from(i) < m.vertices.len()));
                for v in m.vertices {
                    assert!(v.uv.is_finite() && v.position.is_finite() && v.normal.is_finite());
                    assert!(v.position.z > 735. && v.position.x > 509.);
                    if v.position.x < 544. || v.position.z < 750. {
                        assert!(v.position.y > 40.);
                    }
                }
            }
            println!("Clothiers' shade low={low}: {count} triangles");
            assert!(count < if low { 430 } else { 820 });
        }
    }
}
