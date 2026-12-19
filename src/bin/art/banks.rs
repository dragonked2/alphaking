//! Continuous bank shelves and seasonal vegetation. All large stones sit
//! INSIDE the blocked water, leaving the two shore tracks unobstructed.
use super::{Builder, WATER, hash, highland, moonwater, ridges, shade};
use lantern_vale::world::{BRIDGE_Z, DEPTH, RIVER_LEFT, RIVER_RIGHT};
use macroquad::prelude::*;
use std::f32::consts::TAU;

fn shore(side: f32, z: f32) -> f32 {
    let bank = if side < 0. { RIVER_LEFT } else { RIVER_RIGHT };
    let estuary = ridges::field(z / 69., side * 2.8);
    let run = ridges::field(z / 21. + 69., side);
    // A stone-cut edge by the wharf; the natural river meanders upstream.
    let quay = if side > 0. {
        ((z - 851.) / 42.).clamp(0., 1.)
    } else {
        0.
    };
    bank + side * ((0.71 * estuary + 0.29 * run) * 14. - 2.) * (1. - quay) + side * 4. * quay
}

fn bank(water: &mut Builder, rock: &mut Builder, low: bool) {
    let count = if low { 29 } else { 55 };
    let z = |i: u32| -60. + (DEPTH + 120.) * (i as f32 / count as f32);
    for i in 0..count {
        let (a, b) = (z(i), z(i + 1));
        let edge = |side: f32, t: f32| vec3(shore(side, t), 0.95, t);
        let l = edge(-1., a);
        let r = edge(1., a);
        let m = edge(-1., b);
        let n = edge(1., b);
        water.poly_marked(&[l, m, n, r], WATER, -39.);
        for (sign, first, end) in [(-1., l, m), (1., r, n)] {
            if (a - BRIDGE_Z).abs() < 32. || moonwater::berth(first.x, a) {
                continue;
            }
            let slope = |v: Vec3| {
                let f = ridges::field(v.z / 31., sign * 8.);
                vec3(v.x + sign * (6. + 12. * f), 0.21, v.z)
            };
            let near = Vec3::new(sign * 2., 0.18, 0.);
            rock.poly(
                &[first - near, end - near, slope(end), slope(first)],
                shade(
                    Color::new(0.78, 0.76, 0.62, 1.),
                    0.68 + hash(i + 586) * 0.21,
                ),
            );
            let last = rock.vertices.len();
            for v in &mut rock.vertices[last - 2..] {
                v.color[3] = 0;
            }
        }
    }
}

fn outcrop(rock: &mut Builder, p: Vec3, size: f32, k: u32) {
    let n = 6;
    let point = |i: u32, t: f32| {
        let index = i % n;
        let theta = (index as f32 + 0.24 * hash(k + index)) * TAU / n as f32;
        let scale = size * (0.76 + 0.21 * hash(k + index * 93)) * (1. - t * 0.42);
        p + vec3(
            theta.cos() * scale,
            t * size * (0.64 + 0.48 * hash(k + index * 357)) - 1.6,
            theta.sin() * scale * 1.47,
        )
    };
    let crag = Color::new(0.66, 0.70, 0.62, 1.);
    for i in 0..n {
        let a = point(i, 1.);
        let b = point(i + 1, 1.);
        rock.poly_marked(
            &[point(i, 0.), point(i + 1, 0.), b, a],
            shade(crag, 0.64 + hash(i + k) * 0.22),
            -34.,
        );
        rock.poly_marked(
            &[a, b, p + Vec3::Y * size * 0.84],
            shade(crag, 0.84 + 0.22 * hash(i + k + 327)),
            -34.,
        );
    }
}

fn clump(
    leaf: &mut Builder,
    foot: Vec3,
    height: f32,
    width: f32,
    seed: u32,
    low: bool,
    woody: bool,
) {
    let dry = hash(seed + 153);
    let col = if woody {
        Color::new(0.46, 0.58, 0.41, 1.)
    } else if dry > 0.76 {
        Color::new(0.85, 0.72, 0.47, 1.)
    } else {
        Color::new(0.54, 0.63, 0.34, 1.)
    };
    let count = if low { 2 } else { 3 };
    let a = hash(seed) * TAU;
    for j in 0..count {
        let t = a + j as f32 * 1.94;
        let axis = vec3(t.cos(), 0., t.sin());
        let y = height * (0.44 + 0.11 * hash(seed + 48 + j));
        let tilt = Vec3::Y * y + vec3(-axis.z, 0., axis.x) * (y * 0.4);
        let base = foot + axis * width * (hash(seed + 240 + j) * 0.64 - 0.32);
        highland::leaves(
            leaf,
            base + tilt,
            axis * width,
            tilt,
            shade(col, 0.81 + 0.38 * hash(seed + 27 * j)),
            woody,
        );
    }
}

fn reedbeds(leaf: &mut Builder, rock: &mut Builder, low: bool) {
    // Leave unloading footprints and the ferry mouths clear; broken side
    // channels and down-current sediment beds alternate along each bank.
    let n = if low { 82 } else { 174 };
    for i in 0..n {
        let s = if i % 2 == 0 { -1. } else { 1. };
        let z = 8. + (i as f32 + hash(42 + i * 86)) * (DEPTH - 14.) / n as f32;
        let bank = shore(s, z);
        if (z - BRIDGE_Z).abs() < 65. || (753.0..831.0).contains(&z) || moonwater::berth(bank, z) {
            continue;
        }
        let foot = vec3(bank + s * (hash(i + 671) * 6.7 - 3.4), 0.52, z);
        clump(
            leaf,
            foot,
            10. + 11. * hash(i + 543),
            10. + 4. * hash(i + 5),
            i * 17 + 742,
            low,
            false,
        );
        if i % 4 == 1 || i % 7 == 0 {
            let edge = if s < 0. { RIVER_LEFT } else { RIVER_RIGHT };
            let size = 4. + hash(i + 96) * 6.65;
            let center = vec3(edge - s * (size + hash(183 + i) * 5. + 1.), 0., z);
            outcrop(rock, center, size, i + 67);
            if !low {
                clump(
                    leaf,
                    foot + Vec3::X * s * 6.,
                    9. + hash(i + 88) * 4.,
                    13.,
                    i + 404,
                    true,
                    true,
                );
            }
        }
    }
}

fn swale(leaf: &mut Builder, low: bool) {
    // Stepped swaths in the open stretch between the town, Reed Bridge
    // and Springhead, with worn gaps around the walk-ups and central road.
    for (group, (x, z, dx, dz, h, n)) in [
        (1018., 410., 36., 165., 14., 35),
        (1178., 397., 69., 128., 15., 49),
        (1269., 558., 112., 47., 11., 48),
        (1098., 588., 75., 27., 9., 35),
        (999., 779., 27., 31., 10., 28),
        (1081., 779., 62., 25., 12., 36),
        (1135., 784., 14., 39., 7., 18),
        (1219., 784., 11., 39., 7., 19),
        (1275., 785., 43., 28., 10., 37),
        (1333., 806., 27., 26., 10., 17),
        (1062., 801., 14., 8., 7., 13),
        (1004., 781., 11., 7., 8., 12),
        (1301., 874., 20., 10., 7., 14),
        (1303., 152., 35., 68., 11., 35),
    ]
    .into_iter()
    .enumerate()
    {
        let count = if low { n / 3 } else { n };
        for i in 0..count {
            let seed = 312 + group as u32 * 47 + i * 103;
            let p = vec3(
                x + (hash(seed) - 0.5) * 2. * dx,
                -0.13,
                z + (hash(seed + 197) - 0.5) * 2. * dz,
            );
            if p.x < 997.
                || (p.z < 650. && (p.x - 1053.).abs() < 33.)
                || ((1147. ..=1214.).contains(&p.x) && p.z > 680.)
                || ((1082. ..=1125.).contains(&p.x) && p.z > 800.)
            {
                continue;
            }
            let cluster = ridges::field(p.x / 28., p.z / 37.);
            let height = h * (0.52 + 0.38 * hash(seed + 57) + 0.55 * cluster);
            let woody = hash(seed + 183) > 0.735 && cluster > 0.35;
            clump(
                leaf,
                p,
                height,
                height * if woody { 1.52 } else { 1.05 },
                seed,
                low,
                woody,
            );
        }
    }
}

pub(super) fn dress(water: &mut Builder, rock: &mut Builder, leaf: &mut Builder, low: bool) {
    let prior = rock.tiling;
    rock.tiling = 49.;
    bank(water, rock, low);
    reedbeds(leaf, rock, low);
    swale(leaf, low);
    rock.tiling = prior;
}

/// Kept apart from the full-river batches: the renderer can retire this
/// short reach, roots and canopy together, when Jade Pass is out of shot.
pub(super) fn riparian(wood: &mut Builder, leaf: &mut Builder, rock: &mut Builder, low: bool) {
    use super::oath_garden::{branch, shoot};
    let old = (wood.tiling, rock.tiling);
    for material in [&mut *wood, &mut *leaf, &mut *rock] {
        material.flush();
    }
    wood.tiling = 33.;
    rock.tiling = 41.;
    for (side, z, h, seed) in [
        (-1., 550., 68., 141u32),
        (1., 432., 55., 758),
        (1., 571., 35., 1942),
    ] {
        let west = side < 0.;
        let bank = if west { RIVER_LEFT } else { RIVER_RIGHT };
        let toe = vec3(bank - side * 10.7, 0., z);
        // The spar perches on a low bar, with the exposed roots descending
        // into the wet stone. Recess every hard edge into blocked water.
        for i in 0..if low { 3 } else { 6 } {
            let k = seed + i * 934;
            let shift = if i == 0 {
                0.
            } else {
                (hash(k + 71) - 0.5) * 39.
            };
            let p = toe + vec3(side * hash(k + 23) * 3.2, 0., shift);
            let r = if i == 0 {
                7.94
            } else {
                3.17 + 3.48 * hash(k + 146)
            };
            outcrop(rock, p, r, k);
        }
        let node = |x, y, z| toe + vec3(-side * x, y, z) * h;
        let stem = [
            node(0., 0.03, 0.),
            node(-0.04, 0.225, -0.042),
            node(0.064, 0.43, 0.04),
            node(0.08, 0.65, -0.02),
            node(0.17, 0.84, 0.02),
        ];
        let widths = [0.075, 0.052, 0.047, 0.038, 0.012];
        for (i, span) in stem.windows(2).enumerate() {
            branch(
                wood,
                span[0],
                span[1],
                widths[i] * h,
                widths[i + 1] * h,
                low,
            );
        }
        for i in 0..if low { 3 } else { 7 } {
            let a = TAU * (hash(seed + 17) + i as f32 * 0.383);
            let radius = 0.094 * h;
            let root = toe + vec3(a.sin() * radius, 0.62, a.cos() * radius * 2.);
            branch(wood, stem[1], root, 0.035 * h, 0.46, true);
        }
        let boughs = if low { 7 } else { 12 };
        for i in 0..boughs {
            let k = seed + i * 269;
            let a = 2.4 * i as f32 + hash(k) * 0.58;
            let across = vec3(a.cos(), 0., a.sin());
            let sideward = vec3(-across.z, 0., across.x);
            let tier = (i % 3) as usize;
            let fork = stem[tier + 2];
            let spread = h * (0.31 + 0.13 * hash(k + 97) - 0.052 * tier as f32);
            let mut knee =
                fork + across * spread * 0.46 + Vec3::Y * h * (0.15 + 0.11 * hash(k + 37));
            // Curve branches that would dip onto the path up over boots
            // and the rider-height clearance before extending over shore.
            if knee.x < RIVER_LEFT + 2. || knee.x > RIVER_RIGHT - 2. {
                knee.y = knee.y.max(35.);
            }
            let mut end = knee
                + across * spread * 0.67
                + sideward * h * (hash(k + 127) - 0.5) * 0.14
                + Vec3::Y * h * (hash(k + 47) - 0.56) * 0.25;
            if end.x < RIVER_LEFT + 2. || end.x > RIVER_RIGHT - 2. {
                end.y = end.y.max(35.);
            }
            branch(wood, fork, knee, h * 0.021, h * 0.012, low);
            branch(wood, knee, end, h * 0.013, 0.26, true);
            // Separate outward and pendant shoots. Integrating the stem
            // into each pendant keeps the bright tips connected in motion.
            // A low spray at the crook softens the abrupt change from
            // growing bough to the descending terminal growth.
            for sign in [-1., 1.] {
                let root = fork.lerp(knee, 0.63);
                let tip = root + (sideward * sign * 0.16 + Vec3::Y * 0.23) * h;
                shoot(
                    leaf,
                    root,
                    tip,
                    across * (0.16 * h),
                    2,
                    Color::new(0.94, 0.96, 0.84, 1.),
                );
            }
            let count = if low { 6 } else { 10 };
            for j in 0..count {
                let q = k + j * 167;
                let t = (j as f32 + 0.86) / count as f32;
                let root = knee.lerp(end, t);
                let az = a + if j % 2 == 0 { 1.32 } else { -1.44 } + hash(q + 7) * 0.42;
                let dir = vec3(az.cos(), 0., az.sin());
                let lateral = dir * (0.08 + 0.13 * hash(q + 44));
                let tall = (0.26 + 0.24 * hash(q + 111)) * (0.46 + 0.54 * t);
                let tip = root + (lateral - Vec3::Y * tall) * h;
                let roll = az + hash(q + 53) * 1.31;
                let wing = vec3(roll.cos(), 0., roll.sin()) * h * (0.087 + 0.053 * hash(q + 71));
                let tint = shade(
                    Color::new(0.93, 1., 0.84, 1.),
                    0.72 + 0.45 * hash(q + 537) + tier as f32 * 0.048,
                );
                shoot(leaf, root, tip, wing, 2, tint);
                if j % 2 == 0 {
                    let head = root + (lateral + Vec3::Y * (0.11 + 0.15 * hash(q + 173))) * h;
                    shoot(leaf, root, head, sideward * 0.18 * h, 2, shade(tint, 1.12));
                }
            }
        }
    }
    // Smaller drooping blades bridge the gap from wet slate to tall reeds.
    for i in 0..if low { 32 } else { 84 } {
        let k = 1419 + i * 47;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let z = 380. + hash(k + 36) * 219.;
        let bank = if side < 0. { RIVER_LEFT } else { RIVER_RIGHT };
        let root = vec3(bank - side * (3. + hash(k + 91) * 4.), 0.23, z);
        let lift = vec3(-side * 3.3, 3. + 6. * hash(k + 30), hash(k + 117) * 2.);
        shoot(
            leaf,
            root,
            root + lift,
            Vec3::Z * 6.1,
            2,
            Color::new(0.84, 0.89, 0.72, 1.),
        );
    }
    (wood.tiling, rock.tiling) = old;
    for material in [wood, leaf, rock] {
        material.flush();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Point, walkable};
    #[test]
    fn willow_roots_and_shore_spars_leave_landings_clear() {
        for low in [true, false] {
            let [mut wood, mut leaf, mut rock] = std::array::from_fn(|_| Builder::new());
            riparian(&mut wood, &mut leaf, &mut rock, low);
            let mut count = 0;
            for (index, part) in [wood, leaf, rock].into_iter().enumerate() {
                for batch in part.finish() {
                    count += batch.indices.len() / 3;
                    assert!(batch.indices.len() < 3800);
                    for v in batch.vertices {
                        let p = v.position;
                        assert!(p.is_finite() && v.normal.is_finite() && v.uv.is_finite());
                        assert!(p.z < 616., "landing blocked: {p:?}");
                        if index != 1 && p.y < 31. {
                            assert!(!walkable(Point::new(p.x, p.z)), "hard edge on shore: {p:?}");
                        }
                    }
                }
            }
            eprintln!("River willows low={low}: {count}");
            assert!(count < if low { 1350 } else { 2950 });
        }
    }
    #[test]
    fn shallows_leave_the_bridge_and_shores_clear() {
        for low in [true, false] {
            let [mut sea, mut rocks, mut grass] = std::array::from_fn(|_| Builder::new());
            dress(&mut sea, &mut rocks, &mut grass, low);
            let mut n = 0;
            for (id, material) in [sea, rocks, grass].into_iter().enumerate() {
                for mesh in material.finish() {
                    n += mesh.indices.len() / 3;
                    for v in mesh.vertices {
                        let p = v.position;
                        assert!(p.is_finite() && v.normal.is_finite() && v.uv.is_finite());
                        if id != 2 && p.y > 1. {
                            assert!(!walkable(Point::new(p.x, p.z)), "stone intrudes: {p:?}");
                        }
                    }
                }
            }
            eprintln!("Banks low={low}: {n} triangles");
            assert!(n < if low { 1550 } else { 4100 });
        }
    }
}
