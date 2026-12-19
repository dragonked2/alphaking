//! Worn roads: contiguous ribbons with feathered edges and offset flagstone.
use super::{Builder, hash, ridges::field, shade};
use lantern_vale::world::BRIDGE_Z;
use macroquad::prelude::*;
mod groundwork;

const PATH: Color = Color::new(0.91, 0.83, 0.69, 1.);
const GRANITE: Color = Color::new(0.52, 0.51, 0.46, 1.);

pub(super) fn ribbon(
    b: &mut Builder,
    anchors: &[(f32, f32, f32)],
    height: f32,
    tone: Color,
    across: bool,
) {
    let at = |long: f32, side: f32| {
        if across {
            vec3(long, height, side)
        } else {
            vec3(side, height, long)
        }
    };
    // Wider cart tracks cut through the middle; dust and grass mix at a
    // broken verge. Every shared row uses the same world-space material.
    let tiling = b.tiling;
    const BANDS: [f32; 13] = [
        -1., -0.89, -0.73, -0.54, -0.35, -0.24, 0., 0.24, 0.35, 0.54, 0.73, 0.89, 1.,
    ];
    let row = |(long, center, w): (f32, f32, f32), band: f32| {
        let edge = band.abs();
        let shoulder = field(long / 22., center / 28. + band);
        let irregular = (shoulder - 0.5) * w.min(54.) * 0.15;
        let offset = band * w + irregular * edge;
        let p = at(long, center + offset);
        let grain = field(p.x / 18., p.z / 18.);
        let soak = field(p.x / 39. + 2.3, p.z / 76.);
        let dust = (0.54 * grain + 0.33 * edge + 0.18 * shoulder).clamp(0., 1.);
        let track = (1. - (edge - 0.35).abs() * 8.).max(0.);
        let weather = (0.98 + 0.12 * grain - 0.14 * soak)
            * (1. - 0.12 * edge * edge)
            * (1. - track * (0.055 + 0.07 * soak));
        let c = shade(tone, weather);
        let alpha = 1. - ((edge - 0.73) / 0.27).clamp(0., 1.).powi(2);
        Vertex {
            position: p,
            uv: (vec2(p.x + p.z * 0.18, p.z - p.x * 0.13) + vec2(soak, shoulder) * 2.1) / tiling,
            normal: Vec3::Y.extend(-8.),
            color: Color::new(
                c.r,
                c.g * (1. - 0.06 * dust),
                c.b * (1. - 0.14 * dust),
                alpha,
            )
            .into(),
        }
    };
    for pair in anchors.windows(2) {
        let (a, bp) = (pair[0], pair[1]);
        let n = ((bp.0 - a.0) / 31.).ceil() as usize;
        let sample = |i| {
            let t = i as f32 / n as f32;
            (
                a.0 + (bp.0 - a.0) * t,
                a.1 + (bp.1 - a.1) * t,
                a.2 + (bp.2 - a.2) * t,
            )
        };
        for i in 0..n {
            if b.indices.len() + 6 * (BANDS.len() - 1) > 3700 {
                b.flush();
            }
            let start = b.vertices.len() as u16;
            for point in [sample(i), sample(i + 1)] {
                b.vertices.extend(BANDS.map(|band| row(point, band)));
            }
            for column in 0..BANDS.len() as u16 - 1 {
                let l = start + column;
                let r = l + BANDS.len() as u16;
                b.indices.extend([l, r, r + 1, l, r + 1, l + 1]);
            }
        }
    }
}

// The western forecourt has its own stone slab and drainage in Jade Pass.
// Do not draw a second full-width road under it: depth precision at an
// oblique camera angle is not enough to resolve two near-coplanar roads.
const EAST: [(f32, f32, f32); 8] = [
    (965., BRIDGE_Z, 50.),
    (1030., 696., 52.),
    (1130., 693., 58.),
    (1240., 691., 56.),
    (1350., 684., 58.),
    (1440., 694., 47.),
    (1575., 686., 48.),
    (1715., 696., 33.),
];

pub(super) fn lay(stone: &mut Builder, granite: &mut Builder, low: bool) {
    let tiling = stone.tiling;
    stone.tiling = 72.;
    ribbon(
        stone,
        &[(100., 692., 16.), (152., 695., 44.), (181., 693., 59.)],
        0.33,
        PATH,
        true,
    );
    ribbon(
        stone,
        &[
            (741., 695., 62.),
            (770., 695., 59.),
            (818., 695., 48.),
            (832., 695., 44.),
        ],
        0.34,
        PATH,
        true,
    );
    ribbon(
        stone,
        &[(491., 483., 42.), (515., 479., 59.), (547., 482., 66.)],
        0.32,
        shade(PATH, 0.91),
        false,
    );
    ribbon(
        stone,
        &[(530., 300., 19.), (552., 290., 29.), (576., 289., 34.)],
        0.32,
        shade(PATH, 0.88),
        false,
    );
    stone.tiling = tiling;
    ribbon(stone, &EAST, 0.40, shade(PATH, 0.94), true);
    ribbon(
        stone,
        &[
            (320., 1300., 20.),
            (431., 1300., 25.),
            (553., 1294., 28.),
            (662., 1302., 30.),
        ],
        0.38,
        shade(PATH, 0.85),
        false,
    );
    // Scattered, partially buried edge courses follow the changing eastern
    // road width. No upright posts, walls or wayfinding obstacles.
    for (i, pair) in EAST.windows(2).enumerate() {
        let (a, b) = (pair[0], pair[1]);
        let n = if low { 4 } else { 8 };
        for j in 0..n {
            let seed = i as u32 * 128 + j * 11;
            let side = if hash(seed + 3) < 0.5 { -1. } else { 1. };
            let t = (j as f32 + hash(seed + 5)) / n as f32;
            let x = a.0 + (b.0 - a.0) * t;
            let z = a.1
                + (b.1 - a.1) * t
                + side * ((a.2 + (b.2 - a.2) * t) * 0.85 + hash(seed + 4) * 5.);
            let p = vec3(x, 0.58 + hash(seed + 8) * 0.26, z);
            let along = vec3(2.5 + hash(seed + 1) * 4.1, 0., hash(seed + 2) * 1.4 - 0.7);
            let across = vec3(-along.z, 0., along.x).normalize() * (0.84 + hash(seed + 9) * 1.91);
            let tint = shade(GRANITE, 1.08 + 0.37 * hash(seed + 7));
            granite.poly(
                &[
                    p - along - across,
                    p - along + across,
                    p + along + across,
                    p + along - across,
                ],
                tint,
            );
        }
    }
    groundwork::lane_repairs(granite, low);
    groundwork::street_drains(granite, low);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dressed_lane_reuses_the_existing_detail_budget_and_does_not_block_routes() {
        for (low, cap) in [(true, 676), (false, 1164)] {
            let (mut road, mut masonry) = (Builder::new(), Builder::new());
            lay(&mut road, &mut masonry, low);
            let meshes = masonry.finish();
            let triangles: usize = meshes.iter().map(|mesh| mesh.indices.len() / 3).sum();
            println!("Street masonry: {triangles}/{cap} triangles (low={low})");
            assert!(triangles <= cap, "{triangles} > {cap}");
            for v in meshes.iter().flat_map(|m| &m.vertices) {
                let p = v.position;
                assert!(p.is_finite() && v.normal.is_finite() && v.uv.is_finite());
                // Road dressing cannot become a climbable or collidable ledge.
                assert!((0.55..=0.96).contains(&p.y), "{p:?}");
            }
        }
    }

    #[test]
    fn cart_tracks_leave_the_forecourt_clear_and_stay_under_the_mesh_budget() {
        for low in [true, false] {
            let (mut stone, mut granite) = (Builder::new(), Builder::new());
            lay(&mut stone, &mut granite, low);
            let mut triangles = 0;
            for mesh in stone.finish() {
                triangles += mesh.indices.len() / 3;
                assert!(mesh.indices.len() <= 3700);
                for v in mesh.vertices {
                    let p = v.position;
                    assert!(p.is_finite() && v.uv.is_finite());
                    assert!(p.y <= 0.41 && p.y > 0.22);
                    assert!(!(186.0..735.).contains(&p.x) || !(610.0..783.).contains(&p.z));
                }
            }
            assert!(triangles < 1500);
        }
    }
}
