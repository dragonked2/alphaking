//! A closed caravan weighhouse and its traversable loading court. Only the
//! foundation blocks movement; the apron and exposed drains are ground relief.
use super::{BEAM, Builder, INK, LIME, RED, SLATE, field, hash, shade};
use lantern_vale::world::REED_WEIGHHOUSE;
use macroquad::prelude::*;

const LOAM: Color = Color::new(0.63, 0.57, 0.45, 1.);
const GNEISS: Color = Color::new(0.67, 0.69, 0.61, 1.);
const LARCH: Color = Color::new(0.62, 0.45, 0.29, 1.);
const MOSS: Color = Color::new(0.48, 0.55, 0.39, 1.);
const X: f32 = (REED_WEIGHHOUSE.0 + REED_WEIGHHOUSE.2) * 0.5;
const Z: f32 = (REED_WEIGHHOUSE.1 + REED_WEIGHHOUSE.3) * 0.5;
pub(super) const CLEARANCE: (f32, f32, f32, f32, f32) = (1267., 546., 1349.2, 609., 71.);

/// Ragged fan of wagon-worn stone where the narrow causeway leaves the
/// approach. The boundary dissolves into gravel rather than a crisp square.
fn forecourt(pave: &mut Builder, stone: &mut Builder, low: bool) {
    let old = stone.tiling;
    stone.tiling = 57.;
    let rails = [
        (1112., 650., 7.),
        (1128., 641., 11.),
        (1154., 633., 16.),
        (1184., 629., 18.),
        (1213., 621., 20.),
        (1242., 607., 22.),
        (1259., 591., 22.),
        (1279., 578., 21.),
    ];
    let shape = |i: usize, s: f32, y: f32| {
        let (x, z, half) = rails[i];
        vec3(x + s * half * 0.17, y, z + half * s)
    };
    for i in 0..rails.len() - 1 {
        let center = |t: f32, s: f32, y: f32| shape(i, s, y).lerp(shape(i + 1, s, y), t);
        pave.poly(
            &[
                center(0., -1., 1.19),
                center(0., 1., 1.19),
                center(1., 1., 1.19),
                center(1., -1., 1.19),
            ],
            shade(LOAM, 0.86 + 0.17 * hash(i as u32 + 307)),
        );
        let count = if low { 2 } else { 3 };
        for j in 0..count {
            for lane in 0..5 {
                let seed = i as u32 * 97 + j * 113 + lane * 229;
                let s = -1. + lane as f32 * 0.4;
                let e = s + 0.4;
                if hash(seed + 91) < if lane == 0 || lane == 4 { 0.43 } else { 0.13 } {
                    continue;
                }
                let a = (j as f32 + hash(seed) * 0.28) / count as f32;
                let b = (j as f32 + 0.96 - hash(seed + 8) * 0.19) / count as f32;
                let h = 1.28 + 0.17 * hash(seed + 37);
                let c = shade(
                    if hash(seed + 27) > 0.35 { GNEISS } else { MOSS },
                    0.79 + 0.27 * field(rails[i].0 / 41., (lane as f32 + j as f32 * 0.42) / 1.3),
                );
                stone.poly(
                    &[
                        center(a + 0.027, s + 0.067, h),
                        center(a, s + 0.15, h),
                        center(a + 0.018, e - 0.046, h),
                        center(b - 0.022, e - 0.030, h),
                        center(b, e - 0.11, h),
                        center(b - 0.013, s + 0.039, h),
                    ],
                    c,
                );
            }
        }
    }
    stone.tiling = old;
}

fn walls(stone: &mut Builder, wood: &mut Builder, low: bool) {
    let (x0, z0, x1, z1) = REED_WEIGHHOUSE;
    let prev = stone.tiling;
    stone.tiling = 54.;
    stone.block(
        vec3(X, 1.35, Z),
        vec3(x1 - x0, 4., z1 - z0),
        shade(GNEISS, 0.94),
    );
    let width = 29.;
    // Dressed ashlar stem over rubble toe. Keep stone seams in different
    // positions on each course, and turn the large quoins round the corners.
    stone.block(
        vec3(X + 0.42, 6.5, Z),
        vec3(58.75, 14., 42.8),
        shade(GNEISS, 0.66),
    );
    for row in 0..3 {
        let y = 3.2 + 3.24 * row as f32;
        for side in [-1., 1.] {
            let x = if side < 0. { x0 + 0.36 } else { x1 - 0.36 };
            let z = if side < 0. { z0 + 0.36 } else { z1 - 0.36 };
            for long in [false, true] {
                let bound = if long { 58.8 } else { 42.8 };
                let mut at: f32 = 0.;
                let mut k = row * 73 + if side > 0. { 17 } else { 0 };
                while at < bound - 1.1 {
                    let next = (at + 4.9 + 7. * hash(k + 80)).min(bound);
                    let p = if long {
                        vec3(x0 + 0.61 + (next + at) * 0.5, y, z)
                    } else {
                        vec3(x, y, z0 + 0.61 + (next + at) * 0.5)
                    };
                    // Two surfaces, rather than a cube for every stone.
                    // Mortar already has a backing; rear and internal
                    // faces cannot be seen from the court.
                    let span = if long { Vec3::X } else { Vec3::Z }
                        * (next - at - 0.31)
                        * 0.5
                        * side
                        * if long { 1. } else { -1. };
                    let out = if long { Vec3::Z } else { Vec3::X } * side;
                    let face = p + out * (0.28 + hash(k) * 0.24);
                    let up = Vec3::Y * 1.47;
                    let a = face - span + up;
                    let b = face + span + up;
                    let color = shade(GNEISS, 0.76 + 0.25 * hash(k + 730));
                    stone.poly(&[face - span - up, face + span - up, b, a], color);
                    stone.poly(&[a, b, b - out * 0.29, a - out * 0.29], shade(color, 1.13));
                    at = next;
                    k += 29;
                }
            }
        }
    }
    // Near facade is recessed under its sill and lintel. Along the road, the
    // wattle panels and shutter openings sit behind darkened load-bearing wood.
    wood.block(
        vec3(X + 0.6, 26., Z),
        vec3(57.4, 32., 41.4),
        shade(BEAM, 0.69),
    );
    let mut panel = |at: Vec3, along_x: bool, opening: bool| {
        let size = if along_x {
            vec3(14.3, 21., 1.4)
        } else {
            vec3(1.4, 21., 14.3)
        };
        wood.block(at, size, if opening { INK } else { shade(LARCH, 0.82) });
        for i in 0..if low { 4 } else { 7 } {
            let span = if low { 4. } else { 2.2 };
            let p = at
                + if along_x {
                    vec3(-6. + i as f32 * span, 0., 0.79)
                } else {
                    vec3(-0.79, 0., -6. + i as f32 * span)
                };
            let size = if along_x {
                vec3(0.58, 20.6, 0.79)
            } else {
                vec3(0.79, 20.6, 0.58)
            };
            wood.block(
                p,
                size,
                shade(if opening { RED } else { BEAM }, 0.53 + hash(i + 2) * 0.25),
            );
        }
    };
    panel(vec3(x0 + 0.92, 25., Z - 10.1), false, false);
    panel(vec3(x0 + 0.92, 25., Z + 10.1), false, true);
    for (i, d) in [-19., 0., 19.].into_iter().enumerate() {
        panel(vec3(X + d, 26., z1 - 0.92), true, i == 1);
    }
    for x in [x0 + 1.72, x1 - 1.72] {
        for z in [z0 + 1.71, z1 - 1.71] {
            wood.block(vec3(x, 25.3, z), vec3(3.4, 31.6, 3.4), shade(RED, 0.60));
            wood.block(vec3(x, 11.3, z), vec3(3.55, 3.25, 3.55), LARCH);
        }
    }
    for y in [13., 37.5, 41.] {
        wood.block(
            vec3(X, y, Z),
            vec3(width * 2., 2.9, 43.5),
            shade(LARCH, 0.74),
        );
    }
    for z in [Z - 10.4, Z + 10.4] {
        wood.block(
            vec3(x0 + 0.74, 24.4, z),
            vec3(1.15, 1.7, 14.8),
            shade(BEAM, 0.73),
        );
    }
    stone.tiling = prev;
}

fn roof(tile: &mut Builder, wood: &mut Builder, low: bool) {
    let old = tile.tiling;
    tile.tiling = 33.;
    // Broad cross ridge and a lower loading awning. They have separate
    // eaves and flashing, not stacked copies of the existing customs roofs.
    let n = if low { 12 } else { 20 };
    for sign in [-1., 1.] {
        for i in 0..n {
            let u = |s: u32| s as f32 / n as f32;
            let p = |u: f32, t: f32| {
                let wing = (u * 2. - 1.).powi(6) * (1. - t).powi(2);
                vec3(
                    X + (-37. + 74. * u) * (1. - 0.225 * t),
                    41.4 + 23.1 * t.powf(1.44) + 3.3 * wing,
                    Z + sign * 29.7 * (1. - t),
                )
            };
            let c = shade(
                SLATE,
                0.72 + 0.18 * hash(i + if sign < 0. { 16 } else { 111 }),
            );
            for (a, b) in [(0., 0.29), (0.29, 0.61), (0.61, 1.)] {
                tile.poly(&[p(u(i), a), p(u(i + 1), a), p(u(i + 1), b), p(u(i), b)], c);
            }
            let (a, b) = (p(u(i), 0.), p(u(i + 1), 0.));
            wood.poly(
                &[a, b, b - Vec3::Y * 2.1, a - Vec3::Y * 2.1],
                shade(LARCH, 0.70),
            );
            // Dark overlap cast under the drip edge, bright bevel on top.
            tile.poly(
                &[a + Vec3::Y * 0.65, b + Vec3::Y * 0.65, b, a],
                shade(LIME, 0.77),
            );
        }
        let eave = |s: f32, t: f32| {
            vec3(
                X + s * (37. - 8.33 * t),
                41.4 + 23.1 * t.powf(1.44) + 3.3 * (1. - t).powi(2),
                Z + sign * 29.7 * (1. - t),
            )
        };
        for q in 0..4 {
            let a = q as f32 * 0.25;
            let b = a + 0.25;
            for s in [-1., 1.] {
                let p = eave(s, a);
                let q = eave(s, b);
                let bevel = vec3(s * 1.08, 1.16, 0.);
                tile.poly(&[p, q, q + bevel, p + bevel], shade(LIME, 0.88));
            }
        }
    }
    tile.block(vec3(X, 65.5, Z), vec3(58., 2.7, 3.7), shade(SLATE, 0.90));
    for sign in [-1., 1.] {
        tile.block(vec3(X + sign * 28.4, 66.7, Z), vec3(2.7, 3., 3.7), LIME);
    }
    // Folded gable triangles explicitly close the roof ends.
    for sign in [-1., 1.] {
        let e = |s: f32, t: f32| {
            vec3(
                X + sign * (33.6 - 5.0 * t),
                40.8 + 23.0 * t.powf(1.44),
                Z + s * 28.5 * (1. - t),
            )
        };
        wood.poly(
            &[e(-1., 0.), e(1., 0.), e(1., 0.58), e(0., 1.), e(-1., 0.58)],
            shade(LARCH, 0.71),
        );
    }
    // Awning is over the passable court but its braces return into the solid
    // wall. No floating ground prop or hidden invisible collision.
    let p = |j: i32, t: f32| {
        vec3(
            1268.6 + 14.9 * t,
            27. + 5.1 * t.powf(1.63),
            Z + j as f32 * 3.1,
        )
    };
    for j in -7..7 {
        let (a, b, c, d) = (p(j, 0.), p(j + 1, 0.), p(j + 1, 1.), p(j, 1.));
        tile.poly(
            &[a, b, c, d],
            shade(SLATE, 0.70 + hash((j + 7) as u32 + 781) * 0.22),
        );
        wood.poly(
            &[a, b, b - Vec3::Y * 1.5, a - Vec3::Y * 1.5],
            shade(LARCH, 0.79),
        );
    }
    for d in [-16., 16.] {
        let z = Z + d;
        let brace = |z| {
            [
                vec3(1282., 18., z),
                vec3(1269.3, 26.4, z),
                vec3(1272.5, 26.4, z),
                vec3(1282., 20.7, z),
            ]
        };
        for s in [-0.78, 0.78] {
            wood.poly(&brace(z + s), BEAM);
        }
        let (a, b) = (brace(z - 0.78), brace(z + 0.78));
        wood.poly(&[a[0], b[0], b[1], a[1]], shade(BEAM, 0.58));
    }
    tile.tiling = old;
}

pub(super) fn build(
    pave: &mut Builder,
    stone: &mut Builder,
    tile: &mut Builder,
    wood: &mut Builder,
    low: bool,
) {
    forecourt(pave, stone, low);
    walls(stone, wood, low);
    roof(tile, wood, low);
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::{
        navigation,
        world::{Point, REED_ENTRY, RaiderRole, SILVERPASS_LOOKOUT, walkable},
    };

    #[test]
    fn forecourt_preserves_patrol_and_silverpass_navigation() {
        let weighhouse = Point::new(X, Z);
        assert!(!walkable(weighhouse));
        let court_mouth = Point::new(1254., 601.);
        let service_apron = Point::new(1277., 581.);
        let sapper = RaiderRole::Sapper.patrol_home();
        for end in [
            RaiderRole::Cutter.patrol_home(),
            RaiderRole::Lancer.patrol_home(),
            sapper,
        ] {
            assert!(navigation::clear_path(REED_ENTRY, end));
        }
        assert!(navigation::clear_path(sapper, court_mouth));
        assert!(navigation::clear_path(court_mouth, service_apron));
        assert!(!navigation::clear_path(service_apron, Point::new(1345., Z)));
        let route =
            navigation::plan(REED_ENTRY, SILVERPASS_LOOKOUT).expect("atlas path to lookout");
        for (a, b) in std::iter::once(REED_ENTRY)
            .chain(route.iter().copied())
            .zip(route.iter().copied())
        {
            assert!(navigation::clear_path(a, b));
        }
        assert_eq!(route.last(), Some(&SILVERPASS_LOOKOUT));
    }

    #[test]
    fn weighhouse_uses_only_the_planned_mesh_and_camera_volume() {
        let (x0, z0, x1, z1, h) = CLEARANCE;
        for low in [true, false] {
            let [mut pave, mut stone, mut tile, mut wood] = std::array::from_fn(|_| Builder::new());
            build(&mut pave, &mut stone, &mut tile, &mut wood, low);
            let mut triangles = 0;
            for mesh in [pave, stone, tile, wood]
                .into_iter()
                .flat_map(Builder::finish)
            {
                triangles += mesh.indices.len() / 3;
                for f in mesh.indices.chunks_exact(3) {
                    let [a, b, c] = [f[0], f[1], f[2]].map(|i| {
                        let v = &mesh.vertices[i as usize];
                        assert!(v.position.is_finite() && v.uv.is_finite() && v.normal.is_finite());
                        if v.position.y > 1.6 {
                            assert!(
                                (x0..=x1).contains(&v.position.x)
                                    && (z0..=z1).contains(&v.position.z)
                                    && v.position.y <= h,
                                "outside camera clearance: {:?}",
                                v.position
                            );
                        }
                        v.position
                    });
                    assert!(
                        (b - a).cross(c - a).length_squared() > 0.000001,
                        "degenerate: {a:?} {b:?} {c:?}"
                    );
                }
            }
            eprintln!("Reed weighhouse and forecourt low={low}: {triangles} triangles");
            assert!(triangles < if low { 1750 } else { 2200 });
        }
    }
}
