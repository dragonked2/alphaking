//! Plum court at the beginning of the Lantern Oath. One old plum shades the
//! west bed. The east bed stays low to open the lane. Indigo streamers repeat on the
//! west face of Reed Gate, tying the two ends of the walking route together.
#[path = "flowering.rs"]
mod flowering;
use super::{Builder, hash, shade};
pub(super) use flowering::{blossom, shoot};
use lantern_vale::world::{ELDER, GATE_X, GATE_Z};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const PLUM: Color = Color::new(1., 0.85, 0.91, 1.);
const GOLD: Color = Color::new(0.97, 0.76, 0.42, 1.);
const STEM: Color = Color::new(0.49, 0.36, 0.28, 1.);
const JADE: Color = Color::new(0.14, 0.34, 0.31, 1.);

pub(super) fn branch(wood: &mut Builder, a: Vec3, b: Vec3, ra: f32, rb: f32, low: bool) {
    let n = (b - a).normalize();
    let u = n
        .cross(if n.z.abs() > 0.94 { Vec3::X } else { Vec3::Z })
        .normalize();
    let v = n.cross(u);
    let steps = if low || ra < 1.2 { 4 } else { 7 };
    let axis = |i| {
        let t = i as f32 * TAU / steps as f32;
        u * t.cos() + v * t.sin()
    };
    for i in 0..steps {
        let (l, r) = (axis(i), axis(i + 1));
        wood.poly(
            &[a + l * ra, a + r * ra, b + r * rb, b + l * rb],
            shade(STEM, 0.94 + hash(i + 127) * 0.32),
        );
        let tail = wood.vertices.len() - 4;
        for (vert, radial) in wood.vertices[tail..].iter_mut().zip([l, r, r, l]) {
            let broad = vert
                .normal
                .truncate()
                .lerp(radial, 0.63)
                .normalize_or(radial);
            vert.normal = broad.extend(vert.normal.w);
        }
    }
}

fn plum(wood: &mut Builder, leaf: &mut Builder, base: Vec3, sign: f32, size: f32, low: bool) {
    let p = |x, y, z| base + vec3(x * sign, y, z) * size;
    let trunk = [
        p(0., 0., 0.),
        p(1.9, 13., 1.1),
        p(-2.4, 24., 1.9),
        p(1.36, 34., 3.2),
        p(-8., 46., 7.),
        p(-21., 58., 9.),
        p(-23., 68., 12.),
    ];
    let widths = [4.3, 3.12, 2.71, 2.31, 1.84, 1.36, 0.68];
    for j in 0..if low { 3 } else { 6 } {
        let a = TAU * (j as f32 / 6. + 0.071);
        let root = p(a.cos() * 4.14, 0.31, a.sin() * 5.7);
        branch(wood, trunk[0].lerp(trunk[1], 0.49), root, 1.64, 0.3, true);
        let wing = vec3(-a.sin(), 0., a.cos());
        shoot(
            leaf,
            root,
            root + vec3(a.cos(), 2.6, a.sin()) * 1.42,
            wing * 2.54,
            2,
            Color::new(0.82, 0.79, 0.68, 1.),
        );
    }
    for i in 0..trunk.len() - 1 {
        branch(
            wood,
            trunk[i],
            trunk[i + 1],
            widths[i] * size,
            widths[i + 1] * size,
            low,
        );
    }
    let start = if sign > 0. { 7 } else { 1543 };
    // The trunk divides above head height, arching out over the footpath.
    for (i, (index, tip)) in [
        (3, p(13., 39., 13.)),
        (4, p(-32., 40., 16.)),
        (4, p(-3., 63., 13.)),
        (5, p(-47., 55., 9.)),
        (6, p(-26., 82., 7.)),
        (6, p(-40., 69., 16.)),
        (3, p(17., 51., 12.)),
        (5, p(-8., 72., 15.)),
        (4, p(-26., 48., 11.)),
        (6, p(-17., 75., 8.)),
        (3, p(9., 42., 18.)),
    ]
    .into_iter()
    .enumerate()
    {
        if low && i >= 8 {
            break;
        }
        let seed = start + i as u32 * 49;
        let root = trunk[index];
        let bend =
            root.lerp(tip, 0.48) - Vec3::Y * 3.52 * size + Vec3::Z * (hash(seed + 6) - 0.37) * 5.;
        branch(wood, root, bend, 1.27 * size, 0.73 * size, low);
        branch(wood, bend, tip, 0.73 * size, 0.19 * size, low);
        // Terminal shoots start *on* the parent bough. Successive sprays
        // leave it at different pitches and alternate sides. The crown has
        // open windows instead of a stack of coplanar blossom clusters.
        let count = if low { 10 } else { 15 };
        let frame = (tip - bend).normalize_or(Vec3::X);
        for j in 0..count {
            let k = seed + j * 371;
            let along = (0.31 + 0.69 * (j as f32 + hash(k + 4)) / count as f32).min(1.);
            let pivot = bend.lerp(tip, along);
            let angle = j as f32 * 2.4 + TAU * hash(seed + 72);
            let radial = vec3(angle.cos(), 0., angle.sin());
            let rise = hash(k + 79) * 1.44 - 0.46;
            let tangent = (frame * 0.52 + radial * 0.79 + Vec3::Y * rise).normalize_or(Vec3::Y);
            let reach = (9.43 + hash(k + 487) * 10.64) * size;
            let mut end = pivot + tangent * reach;
            end.y = end.y.max(38.);
            end.z = end.z.min(641.);
            let plane = if j % 3 == 0 { Vec3::X } else { Vec3::Z };
            let across = tangent.cross(plane).normalize_or(Vec3::Y);
            let roll = (hash(k + 17) - 0.5) * 1.24;
            let wing = (across * roll.cos() + tangent.cross(across) * roll.sin()) * reach * 0.53;
            let sun = ((end.y - 35.) / 60.).clamp(0., 1.);
            let brightness = 0.62 + sun * 0.27 + hash(k + 71) * 0.21;
            let tile = usize::from(hash(k + 31) < 0.51);
            let tint = shade(Color::new(0.97, 0.98, 1., 1.), brightness);
            if j % 5 == 0 && (!low || j == 0) {
                branch(
                    wood,
                    pivot,
                    pivot.lerp(end, 0.68),
                    0.46 * size,
                    0.13 * size,
                    true,
                );
            }
            shoot(leaf, pivot, end, wing, tile, tint);
            if j % 2 == 0 {
                let root = pivot.lerp(end, 0.33);
                let small = root + wing * 0.82 + tangent * reach * 0.38;
                let mut tip = small - Vec3::Y * 2.4;
                tip.y = tip.y.max(37.);
                tip.z = tip.z.min(642.);
                shoot(
                    leaf,
                    root,
                    tip,
                    tangent.cross(wing) * 0.76,
                    1 - tile,
                    shade(tint, 0.87),
                );
            }
        }
    }
}

fn standard(b: &mut Builder, wood: &mut Builder, at: Vec3, right: Vec3, length: f32, low: bool) {
    // Pulled taut over a horizontal dowel at the top. Drop length differs
    // by fold, and the gilded hem follows the silk rather than floating.
    let out = right.cross(Vec3::Y);
    let half = length * 0.146;
    wood.block(
        at,
        right.abs() * (half * 2. + 3.6) + Vec3::Y * 1.53 + out.abs() * 1.8,
        STEM,
    );
    let edge = |u: f32, v: f32| {
        let furrow = (u * PI * 3.24 + v * 1.24).sin();
        at + right * ((u + 0.074 * v * v) * half) + out * ((1.08 + 0.54 * v) * furrow)
            - Vec3::Y * (v * length - 2.4 * v * v * u.abs())
    };
    let n = if low { 6 } else { 11 };
    let bands: &[f32] = if low {
        &[0., 0.34, 0.73, 1.]
    } else {
        &[0., 0.12, 0.26, 0.53, 0.8, 0.94, 1.]
    };
    for i in 0..n {
        let at_u = |j| j as f32 * 2. / n as f32 - 1.;
        let (a, c) = (at_u(i), at_u(i + 1));
        for pair in bands.windows(2) {
            let (v, w) = (pair[0], pair[1]);
            b.poly_marked(
                &[edge(a, v), edge(a, w), edge(c, w), edge(c, v)],
                WHITE,
                -41.,
            );
            let l = b.vertices.len();
            for (q, uv) in
                b.vertices[l - 4..]
                    .iter_mut()
                    .zip([vec2(a, v), vec2(a, w), vec2(c, w), vec2(c, v)])
            {
                q.uv = uv;
            }
        }
    }
}

fn offering_rail(wood: &mut Builder, b: &mut Builder, sign: f32, low: bool) {
    let center = vec3(ELDER.x + sign * 43.8, 8.4, 606.);
    let red = Color::new(0.76, 0.23, 0.13, 1.);
    for i in [-1., 1.] {
        wood.block(center + vec3(i * 11., 11., 0.), vec3(1.21, 22., 1.64), STEM);
    }
    for row in 0..2 {
        let p = center + Vec3::Y * (13. + row as f32 * 7.2);
        wood.block(p, vec3(25.6, 1.18, 1.48), STEM);
        for i in 0..if low { 5 } else { 8 } {
            let seed = i + row * 11 + if sign > 0. { 61 } else { 43 };
            let q = p + vec3(
                (i as f32 + 0.58) * (if low { 4. } else { 2.5 }) - 10.,
                0.,
                0.90,
            );
            let tab = vec3(0.7 * (hash(seed) - 0.45), -4.2 - 2. * hash(seed + 14), 0.4);
            let u = Vec3::X * 0.89;
            let top = q + tab * 0.26;
            let tone = if hash(seed + 442) < 0.24 {
                red
            } else {
                shade(GOLD, 0.7 + hash(seed + 119) * 0.37)
            };
            b.poly(&[q - u * 0.15, q + u * 0.15, top + u, top - u], red);
            b.poly(&[top - u, top + u, q + tab + u, q + tab - u], tone);
            if !low {
                let t = top + Vec3::Z * 0.21 + tab * 0.13;
                b.poly(&[t - u * 0.2, t + u * 0.26, t + tab * 0.46], STEM);
            }
        }
    }
}

pub(super) fn dress(
    stone: &mut Builder,
    wood: &mut Builder,
    leaf: &mut Builder,
    b: &mut Builder,
    low: bool,
) {
    let scales = (stone.tiling, wood.tiling);
    stone.tiling = 38.;
    wood.tiling = 31.;
    for side in [-1., 1.] {
        let p = vec3(ELDER.x + side * 96.5, 0., 605.);
        stone.block(p + Vec3::Y * 4., vec3(13.4, 8., 18.), shade(JADE, 1.32));
        stone.block(p + Vec3::Y * 8.2, vec3(14., 1.31, 19.), shade(GOLD, 0.77));
        if side < 0. {
            plum(wood, leaf, p + Vec3::Y * 8.71, -side, 1., low);
        } else {
            // Herbaceous peonies under the high shopfront, not another crown.
            // Keep every stem inside the existing stone planter footprint.
            let root = p + Vec3::Y * 8.77;
            for i in 0..if low { 5 } else { 9 } {
                let seed = 3047 + 51 * i;
                let a = i as f32 * 2.4;
                let dir = vec3(a.cos(), 0., a.sin());
                let across = dir.cross(Vec3::Y);
                let base = root + dir * (1. + 1.75 * hash(seed + 13));
                let top = base + dir * 1.32 + Vec3::Y * (4. + 5.6 * hash(seed));
                branch(wood, base, top, 0.31, 0.16, true);
                shoot(
                    leaf,
                    base.lerp(top, 0.26),
                    top - dir * 0.38,
                    across * 1.69,
                    2,
                    shade(JADE, 1.82),
                );
                shoot(
                    leaf,
                    top - Vec3::Y * 1.44,
                    top + Vec3::Y * 2.65,
                    across * 1.36,
                    (i % 2) as usize,
                    shade(PLUM, 0.74 + hash(seed + 53) * 0.20),
                );
            }
        }
        // Ivy spills over the lip of each granite bed, touching the
        // ground rather than terminating on a ruler-straight stone edge.
        for i in 0..if low { 4 } else { 9 } {
            let k = 912 + i * 358;
            let root = p + vec3((hash(k) - 0.5) * 9.6, 8.98, 9.38);
            let tip = root
                + vec3(
                    (hash(k + 31) - 0.52) * 1.74,
                    -2.26 - 5.92 * hash(k + 73),
                    0.74,
                );
            shoot(
                leaf,
                root,
                tip,
                Vec3::X * 1.70,
                2,
                Color::new(0.83, 0.94, 0.86, 1.),
            );
        }
        offering_rail(wood, b, side, low);
        standard(
            b,
            wood,
            vec3(GATE_X - 24.8, 76., GATE_Z + side * 76.),
            Vec3::Z,
            51.,
            low,
        );
    }
    // Keep the woven five-petal insignia on the Reed Gate keystone.
    for (p, across, out, r) in [(vec3(GATE_X - 23.14, 77., GATE_Z), Vec3::Z, -Vec3::X, 3.42)] {
        for i in 0..5 {
            let l = i as f32 * TAU / 5.;
            let dir = across * l.sin() + Vec3::Y * l.cos();
            let t = dir.cross(out);
            let tip = p + dir * r;
            let mid = p + dir * (r * 0.62) + out * 0.2;
            b.poly(&[p, mid - t * r * 0.33, tip, mid + t * r * 0.33], GOLD);
        }
    }
    // West plum petals settle near the gutter, not across the open east lane.
    for i in 0..if low { 48 } else { 122 } {
        let x = 382.;
        let drift = hash(i + 358);
        let x = x + drift * drift * 66. + hash(i + 194) * 34. - 17.;
        let z = 618. + hash(i + 811).powi(2) * 63.;
        let p = vec3(x, 0.89, z);
        let a = hash(i * 49) * TAU;
        let dir = vec3(a.cos(), 0., a.sin()) * (0.52 + 0.47 * hash(i + 19));
        let u = dir.cross(Vec3::Y) * 0.47;
        b.poly(
            &[p - dir, p + u, p + dir, p - u],
            shade(PLUM, 0.69 + hash(i + 28) * 0.38),
        );
    }
    (stone.tiling, wood.tiling) = scales;
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Point, walkable};
    #[test]
    fn sheltered_footings_and_open_procession_route() {
        for low in [true, false] {
            let mut groups = std::array::from_fn::<_, 4, _>(|_| Builder::new());
            let [stone, wood, leaves, b] = &mut groups;
            dress(stone, wood, leaves, b, low);
            let mut count = 0;
            for m in groups.into_iter().flat_map(Builder::finish) {
                count += m.indices.len() / 3;
                assert!(m.indices.len() < 3800);
                for v in &m.vertices {
                    let p = v.position;
                    assert!(p.is_finite() && v.uv.is_finite() && v.normal.is_finite());
                    if p.y > 1. && p.y < 30. {
                        assert!(!walkable(Point::new(p.x, p.z)), "open road at {p:?}");
                    }
                    // Only the keystone relief is over the road, on the
                    // solid face of the existing 73-unit arch.
                    if p.y > 1. && p.y <= 73. {
                        assert!(p.z < 653. || p.z > 737., "intersects the approach: {p:?}");
                    }
                }
            }
            eprintln!("Plum court low={low}: {count}");
            assert!(count < if low { 1700 } else { 3550 });
        }
    }
}
