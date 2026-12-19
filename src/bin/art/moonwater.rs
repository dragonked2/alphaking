//! The Moonwater Quay port district. Its palette and roofline are distinct
//! from Jade Pass, while reusing the runtime's batched existing materials.
use super::{Builder, hash, market, shade};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const CHALK: Color = Color::new(0.86, 0.82, 0.74, 1.);
const PEARL: Color = Color::new(0.92, 0.88, 0.79, 1.);
const BLUE: Color = Color::new(0.55, 0.60, 0.61, 1.);
const CELADON: Color = Color::new(0.51, 0.56, 0.51, 1.);
const DEEP: Color = Color::new(0.19, 0.24, 0.24, 1.);
const SHUTTER: Color = Color::new(0.31, 0.36, 0.34, 1.);
const TEAK: Color = Color::new(0.66, 0.47, 0.33, 1.);
const CAUSEWAY: Color = Color::new(0.73, 0.73, 0.68, 1.);
const SAND: Color = Color::new(0.81, 0.75, 0.60, 1.);
const GOLD: Color = Color::new(0.65, 0.53, 0.35, 1.);

/// Scenic silhouettes in non-walkable water and beyond the southern world edge.
/// Only constrain the camera; the river and world boundary already stop walkers.
pub const QUAY_CLEARANCE: [(f32, f32, f32, f32, f32); 4] = [
    (766., 1184., 1370., 1284., 89.),
    (1001., 1203., 1103., 1302., 172.),
    (876., 1068., 938., 1169., 100.),
    (870., 852., 945., 946., 72.),
];

/// Prevent generic shoreline foliage and rocks from growing through the wharf.
pub(super) fn berth(x: f32, z: f32) -> bool {
    (937. ..=1038.).contains(&x) && (886. ..=1240.).contains(&z)
}

pub(super) fn clearing(x: f32, z: f32) -> bool {
    ((970. ..=1339.).contains(&x) && (792. ..=1139.).contains(&z))
        || ((1138. ..=1213.).contains(&x) && (700. ..=810.).contains(&z))
}

mod court;
mod harbor;
mod houses;

const INK: Color = Color::new(0.088, 0.085, 0.065, 1.);
const PINE: Color = Color::new(0.87, 0.72, 0.54, 1.);
const JADE: Color = Color::new(0.32, 0.49, 0.48, 1.);
const NOREN: Color = Color::new(0.14, 0.32, 0.37, 1.);
const MADDER: Color = Color::new(0.56, 0.24, 0.17, 1.);
const COPPER: Color = Color::new(0.86, 0.61, 0.29, 1.);

struct Port<'a> {
    lime: &'a mut Builder,
    tile: &'a mut Builder,
    stone: &'a mut Builder,
    wood: &'a mut Builder,
    detail: &'a mut Builder,
    low: bool,
}

// A column of exposed timber or a line of rigging. Close-ended when fitted into a
// socket. Picking a stable second axis avoids degenerate faces on vertical posts.
fn spar(b: &mut Builder, a: Vec3, end: Vec3, w: f32, c: Color) {
    let axis = (end - a).normalize();
    let along = if axis.y.abs() > 0.92 {
        Vec3::Z
    } else {
        Vec3::Y
    };
    let side = axis.cross(along).normalize() * w * 0.5;
    let up = axis.cross(side);
    for (u, v) in [(side, up), (up, -side), (-side, -up), (-up, side)] {
        b.poly(&[a + u - v, end + u - v, end + u + v, a + u + v], c);
    }
}

fn paving(path: &mut Builder, stone: &mut Builder, plain: &mut Builder, low: bool) {
    // Flush apron connecting street to warehouse to dock. Edges of all four
    // branches share coordinates, not stacked squares fighting over depth.
    let runs = [
        (740., 825., 1157., 1207.),
        (825., 869., 1116., 1240.),
        (869., 918., 1143., 1237.),
        (918., 959., 1032., 1220.),
        (959., 1028., 1091., 1221.),
        (1028., 1097., 988., 1295.),
        (1097., 1140., 1123., 1270.),
    ];
    for (i, (za, zb, x0, x1)) in runs.into_iter().enumerate() {
        let (cx0, cz0, cx1, cz1) = court::COURT;
        let tile = |path: &mut Builder, xa, za, xb, zb| {
            if xb > xa && zb > za {
                path.rect(
                    xa,
                    za,
                    0.52,
                    xb - xa,
                    zb - za,
                    shade(CAUSEWAY, 0.97 + hash(i as u32) * 0.07),
                );
            }
        };
        if zb > cz0 && za < cz1 {
            let a = za.max(cz0);
            let b = zb.min(cz1);
            tile(path, x0, za, x1, a);
            tile(path, x0, b, x1, zb);
            tile(path, x0, a, cx0.min(x1), b);
            tile(path, cx1.max(x0), a, x1, b);
        } else {
            tile(path, x0, za, x1, zb);
        }
        // Chipped curb stones and earthen shoulders. Keep individual stones
        // under boot height at crossroads and never place a full-width sill.
        for (edge, dir) in [(x0, -1.), (x1, 1.)] {
            let cut = ((zb - za) / if low { 13.0_f32 } else { 8.0_f32 }).ceil() as u32;
            let point = |k: u32| za + k as f32 * (zb - za) / cut as f32;
            for k in 0..cut {
                let seed = i as u32 * 111 + k * 15 + if dir < 0. { 0 } else { 66 };
                let a = point(k);
                let b = point(k + 1);
                let out = 2.1 + hash(seed) * 1.3;
                let y = 0.79 + hash(seed + 1) * 0.42;
                let l = vec3(edge - 1.45 * dir, y, a + 0.10);
                let r = vec3(edge - 1.48 * dir, y, b - 0.16);
                let far = vec3(edge + out * dir, y - 0.18, b - 0.26);
                let near = vec3(edge + (out - 0.3) * dir, y - 0.06, a + 0.36);
                let tone = shade(CAUSEWAY, 0.78 + hash(seed + 42) * 0.23);
                stone.poly(&[l, r, far, near], tone);
                stone.poly(&[near, far, far - Vec3::Y * y, near - Vec3::Y * y], tone);
                if !low {
                    stone.poly(&[l, r, r - Vec3::Y * y, l - Vec3::Y * y], tone);
                }
                if i < 2 {
                    let verge = |p: Vec3, k: u32| {
                        vec3(edge + dir * (3.5 + hash(seed + k) * 6.2), 0.11, p.z)
                    };
                    path.poly(
                        &[
                            near - Vec3::Y * (y - 0.38),
                            far - Vec3::Y * (y - 0.35),
                            verge(far, 31),
                            verge(near, 20),
                        ],
                        shade(SAND, 0.69),
                    );
                }
            }
        }
    }
    // Street scale comes from recessed drains and the wider shop apron.
    for edge in [1160.5, 1203.5] {
        path.rect(edge - 1.62, 744., 0.66, 3.27, 161., shade(DEEP, 1.43));
        for za in [759., 810., 862.] {
            stone.rect(edge - 2.28, za, 0.80, 4.56, 13., shade(CAUSEWAY, 0.67));
            for k in 0..6 {
                plain.rect(edge - 1.6, za + 1. + k as f32 * 2., 0.92, 3.2, 0.77, INK);
            }
        }
    }
    path.rect(1030., 856., 0.52, 86., 13., shade(CAUSEWAY, 0.99));
    path.rect(1030., 869., 0.52, 113., 49., shade(CAUSEWAY, 0.95));
    path.rect(1237., 878., 0.52, 56., 40., shade(CAUSEWAY, 0.92));
    path.rect(1240., 857., 0.52, 53., 12., shade(CAUSEWAY, 0.90));
    path.rect(1237., 869., 0.52, 56., 9., shade(CAUSEWAY, 0.91));
    path.rect(986., 959., 0.52, 68., 69., shade(CAUSEWAY, 0.96));
    path.rect(986., 918., 0.52, 46., 41., shade(CAUSEWAY, 0.95));
    path.rect(988., 1097., 0.52, 135., 60., shade(CAUSEWAY, 0.90));
    // Widen the east turn instead of ending the plaza abruptly in
    // a triangle of turf. Reused cobbles feather to loam at the hems.
    let lane = |road: &mut Builder, a: f32, b: f32, l: f32, r: f32| {
        for i in 0..4 {
            let t0 = i as f32 * 0.25;
            let t1 = t0 + 0.25;
            let at = |t: f32, edge: f32| vec3(a + (b - a) * t, 0.52, edge);
            for (u, v) in [(l, l + 7.), (l + 7., r - 7.), (r - 7., r)] {
                road.poly(
                    &[at(t0, u), at(t0, v), at(t1, v), at(t1, u)],
                    shade(CAUSEWAY, 0.96 + 0.05 * hash(i)),
                );
                let end = road.vertices.len();
                for p in &mut road.vertices[end - 4..] {
                    if p.position.z == l || (p.position.z == r && a > 1294.) {
                        p.color[3] = 0;
                    }
                }
            }
        }
    };
    lane(path, 1221., 1295., 965., 1028.);
    lane(path, 1295., 1386., 978., 1059.);
    // Inlaid twin tide lines direct the eye from Lian's plaza down to the water.
    for z in [1035., 1086.] {
        for i in 0..if low { 10 } else { 20 } {
            let w = if low { 12.9 } else { 6.45 };
            stone.rect(
                1000. + i as f32 * w,
                z,
                0.63,
                w - 0.32,
                2.9,
                shade(CELADON, 0.82 + hash(43 + i) * 0.22),
            );
        }
    }
    court::apron(stone, plain, low);
}

pub(super) fn dress(
    path: &mut Builder,
    walls: &mut Builder,
    tile: &mut Builder,
    stone: &mut Builder,
    timber: &mut Builder,
    plain: &mut Builder,
    low: bool,
) {
    // The original patch had a handful of enormous paving stones
    // across the full avenue. Use boot-scale stones, staggered ridge
    // tiles and fine-grain timber; restore shared builders at the exit.
    let before = (
        path.tiling,
        path.surface,
        tile.tiling,
        timber.tiling,
        stone.tiling,
    );
    path.tiling = 54.;
    path.surface = -35.;
    tile.tiling = 40.;
    timber.tiling = 50.;
    stone.tiling = 52.;
    paving(path, stone, plain, low);
    let mut town = Port {
        lime: walls,
        tile,
        stone,
        wood: timber,
        detail: plain,
        low,
    };
    for (i, site) in lantern_vale::city::BUILDINGS.into_iter().enumerate() {
        if i == 3 {
            town.sparring_gallery(site);
        } else {
            town.house(i, site)
        }
    }
    town.lock();
    town.wharf();
    (
        path.tiling,
        path.surface,
        tile.tiling,
        timber.tiling,
        stone.tiling,
    ) = before;
}

/// The five existing wayside lanterns keep their posts on the original line.
pub(super) fn waylight(
    b: &mut Builder,
    wood: &mut Builder,
    stone: &mut Builder,
    x: f32,
    z: f32,
    low: bool,
) {
    let at = |y: f32, d: f32| vec3(x, y, z + d);
    stone.block(at(2.1, 0.), vec3(5.7, 4.2, 5.7), CHALK);
    stone.block(at(4.45, 0.), vec3(4.7, 1.3, 4.7), SAND);
    wood.block(at(17., 0.), vec3(2.42, 26., 2.48), PINE);
    wood.block(at(29., 4.), vec3(2.29, 2.25, 14.), TEAK);
    spar(wood, at(22., 0.), at(28., 5.9), 1.62, PINE);
    for y in [6., 25., 28.9] {
        b.block(at(y, 0.), vec3(2.8, 0.9, 2.87), DEEP);
    }
    stone.block(at(30.84, 0.), vec3(4.3, 1.62, 4.32), CHALK);
    b.block(at(26., 8.76), vec3(0.66, 4., 0.66), GOLD);
    market::lantern_body(b, at(16.1, 8.76), 3.45, low);
}
#[cfg(test)]
mod tests {
    use super::*;

    fn build(low: bool) -> Vec<Mesh> {
        let (mut a, mut b, mut c, mut d, mut e, mut f) = (
            Builder::new(),
            Builder::new(),
            Builder::new(),
            Builder::new(),
            Builder::new(),
            Builder::new(),
        );
        dress(&mut a, &mut b, &mut c, &mut d, &mut e, &mut f, low);
        [a, b, c, d, e, f]
            .into_iter()
            .flat_map(Builder::finish)
            .collect()
    }

    #[test]
    fn both_city_meshes_leave_the_main_street_clear() {
        let low = build(true);
        let enhanced = build(false);
        let triangles = |meshes: &[Mesh]| meshes.iter().map(|m| m.indices.len() / 3).sum::<usize>();
        eprintln!(
            "Moonwater: {}/{} triangles",
            triangles(&low),
            triangles(&enhanced)
        );
        assert!(triangles(&low) < triangles(&enhanced));
        // The v0.26 Moonwater geometry alone cost 11,668 and 21,072
        // triangles respectively. Leave room for the five approach lamps.
        assert!(triangles(&low) < 10_300);
        assert!(triangles(&enhanced) < 19_200);
        for variant in [&low, &enhanced] {
            for piece in variant {
                assert!(
                    piece
                        .indices
                        .iter()
                        .all(|i| usize::from(*i) < piece.vertices.len())
                );
                assert!(piece.vertices.iter().all(|v| {
                    let p = v.position;
                    p.is_finite()
                        && (!(1165. ..=1200.).contains(&p.x)
                            || !(825. ..=1120.).contains(&p.z)
                            || p.y < 4.)
                }));
            }
        }
    }

    #[test]
    fn city_silhouettes_respect_physics_and_camera_envelopes() {
        use lantern_vale::{city, world};
        for low in [true, false] {
            for v in build(low).into_iter().flat_map(|m| m.vertices) {
                let p = v.position;
                if p.y <= 4.0 {
                    continue;
                }
                let on_building =
                    city::BUILDINGS
                        .into_iter()
                        .enumerate()
                        .any(|(i, (x, z, w, d))| {
                            (p.x - x).abs() <= w * 0.5 + 7.0
                                && (p.z - z).abs() <= d * 0.5 + 7.0
                                && p.y <= [121., 82., 72., 82., 66.][i]
                        });
                let on_water = p.x <= world::RIVER_RIGHT && p.x >= world::RIVER_LEFT;
                let covered = QUAY_CLEARANCE.iter().any(|&(x0, z0, x1, z1, h)| {
                    p.x >= x0 && p.x <= x1 && p.z >= z0 && p.z <= z1 && p.y <= h
                });
                assert!(
                    on_building || covered || (on_water && p.y <= 16.),
                    "outside camera: {p:?}"
                );
                assert!(
                    !world::walkable(world::Point::new(p.x, p.z)),
                    "obstructed route: {p:?}"
                );
            }
        }
    }
}
