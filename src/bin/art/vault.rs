//! Lantern Vault. A weather-open cutaway in the main world, not a private
//! instance. Damage/quest logic lives in the simulation.
mod processional;
mod screen;
mod shrine;
use super::{Builder, hash, shade};
use lantern_vale::vault::{GUARDIAN as BOSS, KEEPER, LEVER, WALLS};
use macroquad::prelude::*;
use std::f32::consts::TAU;

const BASALT: Color = Color::new(0.28, 0.29, 0.33, 1.);
const LIMESTONE: Color = Color::new(0.74, 0.70, 0.63, 1.);
const ASH: Color = Color::new(0.48, 0.45, 0.41, 1.);
const BRONZE: Color = Color::new(0.56, 0.42, 0.23, 1.);
const POLISHED: Color = Color::new(0.76, 0.57, 0.28, 1.);
const PATINA: Color = Color::new(0.23, 0.40, 0.38, 1.);
const GILT: f32 = -27.;
const IRON: Color = Color::new(0.123, 0.142, 0.150, 1.);
const CARMINE: Color = Color::new(0.55, 0.151, 0.10, 1.);
const HONEY: Color = Color::new(1., 0.78, 0.40, 1.);

type RectXZ = (f32, f32, f32, f32);

pub(super) fn clearing(x: f32, z: f32) -> bool {
    (109. ..=435.).contains(&x) && (84. ..=410.).contains(&z)
}

/// Dress a collision wall with actual horizontal joints, socket lintels and
/// overhanging cap stones. Joints do not rely on the texture to carry scale.
fn wall(masonry: &mut Builder, r: RectXZ, height: f32, seed: u32, low: bool) {
    let (xa, za, xb, zb) = r;
    let across = xb - xa > zb - za;
    let (len, thick) = if across {
        (xb - xa, zb - za)
    } else {
        (zb - za, xb - xa)
    };
    let len = len - 0.17;
    let center = vec2((xa + xb) * 0.5, (za + zb) * 0.5);
    let details = |u: f32, h: f32, out: f32| {
        if across {
            vec3(center.x + u, h, center.y + out)
        } else {
            vec3(center.x + out, h, center.y + u)
        }
    };
    let size = |u: f32, h: f32, out: f32| {
        if across {
            vec3(u, h, out)
        } else {
            vec3(out, h, u)
        }
    };
    masonry.block(
        details(0., height * 0.5, 0.),
        size(len, height, thick - 3.1),
        BASALT,
    );
    let rows = if low { 3 } else { 5 };
    let n = (len / if low { 27. } else { 18. }).ceil() as usize;
    let pitch = len / n.max(1) as f32;
    let course = (height - 5.5) / rows as f32;
    for sign in [-1., 1.] {
        for j in 0..rows {
            for k in 0..=n {
                let p = -len * 0.5 + (k as f32 - 0.45 * (j % 2) as f32) * pitch;
                let a = p.clamp(-len * 0.5, len * 0.5);
                let b = (p + pitch - 0.57).clamp(-len * 0.5, len * 0.5);
                if b - a < 0.7 {
                    continue;
                }
                let h = 2.3 + (j as f32 + 0.5) * course;
                let cold = if j < 1 { ASH } else { LIMESTONE };
                let c = shade(cold, 0.77 + 0.22 * hash(seed + (j * 281 + k) as u32));
                let f = sign * (thick * 0.5 - 1.27);
                let y = (course - 0.46) * 0.5;
                let mut stone = [
                    details(a, h - y, f),
                    details(b, h - y, f),
                    details(b, h + y, f),
                    details(a, h + y, f),
                ];
                if (across && sign < 0.) || (!across && sign > 0.) {
                    stone.reverse();
                }
                masonry.poly(&stone, c);
            }
        }
    }
    for (h, alt) in [(1.68, 0.69), (height - 2.5, 0.79), (height + 0.4, 0.88)] {
        masonry.block(
            details(0., h, 0.),
            size(len - 0.15, if h > height { 2.4 } else { 1.8 }, thick - 1.95),
            shade(LIMESTONE, alt),
        );
    }
}

// Jointed ridge over a row of corbels. Eave ends kick up, and the
// fluted metal rolls project a narrow lip over the rain gutter.
fn crown(
    stone: &mut Builder,
    b: &mut Builder,
    base: Vec3,
    width: f32,
    depth: f32,
    rise: f32,
    low: bool,
) {
    let n = if width < 10. {
        if low { 4 } else { 8 }
    } else if low {
        6
    } else {
        12
    };
    let at = |i: usize, edge: f32, h: f32| {
        let u = 2. * i as f32 / n as f32 - 1.;
        let x = width * u * (1. - 0.24 * h);
        base + vec3(
            x,
            rise * (h * h * 0.43 + h * 0.57 + u.powi(4) * (0.48 - 0.38 * h)),
            edge * depth * (1. - h),
        )
    };
    for i in 0..n {
        for side in [-1., 1.] {
            let a = at(i, side, 0.);
            let c = at(i + 1, side, 0.);
            let r = at(i, side, 1.);
            let t = at(i + 1, side, 1.);
            let drop = Vec3::Y * (rise * 0.19);
            let tile = shade(PATINA, 0.72 + 0.17 * hash(i as u32 + 76));
            if low {
                stone.poly(&[a, c, t, r], tile);
            } else {
                let m = at(i, side, 0.49);
                let n = at(i + 1, side, 0.49);
                stone.poly(&[a, c, n, m], tile);
                stone.poly(&[m, n, t, r], shade(tile, 0.94));
                let bead = vec3(0.24, 0., 0.);
                let lift = Vec3::Y * 0.22;
                b.poly_marked(
                    &[a + lift, a + lift + bead, m + lift + bead, m + lift],
                    BRONZE,
                    GILT,
                );
                b.poly_marked(
                    &[m + lift, m + lift + bead, r + lift + bead, r + lift],
                    BRONZE,
                    GILT,
                );
            }
            b.poly(&[a, c, c - drop, a - drop], IRON);
            let rim = drop * 0.28;
            b.poly_marked(&[a, c, c - rim, a - rim], POLISHED, GILT);
        }
        let soffit = Vec3::Y * rise * 0.19;
        b.poly(
            &[
                at(i, 1., 0.) - soffit,
                at(i, -1., 0.) - soffit,
                at(i + 1, -1., 0.) - soffit,
                at(i + 1, 1., 0.) - soffit,
            ],
            shade(BRONZE, 0.55),
        );
    }
    for end in [0, n] {
        let a = at(end, 1., 0.);
        let f = at(end, -1., 0.);
        let h = at(end, 1., 1.);
        stone.poly(&[a, f, h], PATINA);
        let e = h + Vec3::Y * rise * 0.38;
        let u = Vec3::X * 1.2;
        b.poly_marked(&[h - u, e, h + u], POLISHED, GILT);
    }
}

// A lantern in a real recess. The metal ribs sit proud of the pearlescent
// panes; the entire lamp, sill and crown stay inside the wall rectangle.
fn lantern(b: &mut Builder, o: Vec3, low: bool) {
    let n = if low { 6 } else { 10 };
    let p = |i: usize, r: f32, h: f32| {
        let a = TAU * i as f32 / n as f32;
        o + vec3(
            a.sin() * r,
            h,
            if o.z < 110. { 0.58 } else { 0.82 } * a.cos() * r,
        )
    };
    let pane = Color::new(1., 0.62, 0.225, 1.);
    for i in 0..n {
        let w = |r, y| [p(i, r, y), p(i + 1, r, y)];
        let borders = [
            (1.15, -8.),
            (4.75, -5.8),
            (4.1, -4.8),
            (4.1, 4.8),
            (5., 5.8),
            (1.2, 8.6),
        ];
        for (j, part) in borders.windows(2).enumerate() {
            let [a, c] = w(part[0].0, part[0].1);
            let [v, t] = w(part[1].0, part[1].1);
            let (col, mat) = match j {
                2 => (shade(pane, 0.90 + 0.10 * (i % 2) as f32), -6.),
                1 | 3 => (POLISHED, GILT),
                _ => (shade(BRONZE, 0.68), GILT),
            };
            if j == 2 && !low {
                let near = a.lerp(v, 0.47);
                let far = c.lerp(t, 0.47);
                b.poly_marked(&[a, c, far, near], shade(col, 0.87), mat);
                b.poly_marked(&[near, far, t, v], shade(col, 1.16), mat);
            } else {
                b.poly_marked(&[a, c, t, v], col, mat);
            }
        }
        let [a, c] = w(4.18, -4.83);
        let [v, t] = w(4.18, 4.83);
        b.poly_marked(&[a, a.lerp(c, 0.14), v.lerp(t, 0.14), v], BRONZE, GILT);
        if !low {
            for h in [-3.9, 3.7] {
                b.poly_marked(
                    &[
                        p(i, 4.15, h),
                        p(i + 1, 4.15, h),
                        p(i + 1, 4.15, h + 0.22),
                        p(i, 4.15, h + 0.22),
                    ],
                    HONEY,
                    -6.,
                );
            }
        }
    }
    b.block(o + Vec3::Y * 9.15, vec3(1.2, 2.2, 1.2), BRONZE);
    b.block(o - Vec3::Y * 9.34, vec3(1., 3., 1.), CARMINE);
}

// Recessed brass calligraphy on the outer wings. The circuit motif repeats in
// the floor, the paired gates and finally the rear drum; no text is baked in.
fn tablet(b: &mut Builder, o: Vec3, scale: f32, low: bool) {
    let p = |x, y, layer: f32| o + vec3(x, y, layer * 0.49) * scale;
    let leaf = [
        p(-6., 0., 0.),
        p(0., -10., 0.),
        p(6., 0., 0.),
        p(0., 10., 0.),
    ];
    b.poly(&leaf, IRON);
    for side in [-1., 1.] {
        for up in [-1., 1.] {
            b.poly_marked(
                &[
                    p(0., up * 10., 0.08),
                    p(side * 6., 0., 0.08),
                    p(side * 5.2, 0., 0.08),
                    p(0., up * 8.2, 0.08),
                ],
                POLISHED,
                GILT,
            );
            if !low {
                b.poly_marked(
                    &[
                        p(0., up * 5.7, 0.1),
                        p(side * 3.6, 0., 0.1),
                        p(0., up * 2.6, 0.27),
                    ],
                    PATINA,
                    GILT,
                );
            }
        }
    }
    b.poly_marked(
        &[
            p(-1.9, 0., 0.32),
            p(0., -2.9, 0.32),
            p(1.9, 0., 0.32),
            p(0., 2.9, 0.32),
        ],
        HONEY,
        GILT,
    );
}

fn gate(stone: &mut Builder, b: &mut Builder, inner: bool, low: bool) {
    let (dist, z, depth, top, width) = if inner {
        (54., 274.5, 4.38, 51., 13.8)
    } else {
        (36., 380.5, 5.39, 52., 11.8)
    };
    for side in [-1., 1.] {
        let x = 272. + side * dist;
        let root = vec3(x, 0., z);
        let frame = |dx, h, d| root + vec3(dx, h, d);
        let half = width - 2.;
        let sill = top - 26.;
        // A solid stepped pedestal, flanking dark stone uprights and
        // slightly recessed copper rain screen behind the lamp.
        stone.block(
            frame(0., sill * 0.5, 0.),
            vec3(half * 2., sill, depth * 1.87),
            LIMESTONE,
        );
        for (y, w, h) in [
            (2.1, width, 4.),
            (sill - 3., half + 0.6, 1.4),
            (sill, width, 2.6),
            (top - 2., width, 3.),
        ] {
            stone.block(
                frame(0., y, 0.),
                vec3(w * 2., h, depth * 1.99),
                shade(LIMESTONE, 0.90),
            );
        }
        b.block(
            frame(0., top - 13., -depth + 0.66),
            vec3(half * 1.8, 23., 0.89),
            shade(PATINA, 0.62),
        );
        for f in [-1., 1.] {
            let px = f * (half - 1.4);
            stone.block(frame(px, top - 13., 0.), vec3(3.9, 24., depth * 1.89), ASH);
            b.block(
                frame(px, top - 13., depth * 0.966),
                vec3(0.77, 22.9, 0.18),
                BRONZE,
            );
            if !low {
                for y in [sill + 2., top - 4.] {
                    b.block(frame(px, y, 0.), vec3(4.75, 1.65, depth * 1.95), POLISHED);
                }
            }
        }
        tablet(b, frame(0., sill * 0.49, depth * 0.957), 0.91, low);
        lantern(b, frame(0., top - 14., depth - 4.18), low);
        crown(stone, b, frame(0., top, 0.), width, depth, 9.9, low);
        // Set back a second row of smaller shrines. Their grooves catch
        // warm light from the jambs without filling the central sightline.
        for j in 0..if inner { 2 } else { 3 } {
            let q = frame(side * (27. + j as f32 * 31.), 0., 0.);
            let h = if j == 1 { 35.1 } else { 33. };
            stone.block(
                q + Vec3::Y * h * 0.5,
                vec3(14., h, depth * 1.82),
                shade(LIMESTONE, 0.76),
            );
            stone.block(q + Vec3::Y * h, vec3(16., 2., depth * 1.97), LIMESTONE);
            let fac = q + vec3(0., h * 0.53, depth * 0.93);
            if j == 1 {
                screen::silk(b, fac, low);
            } else {
                // Lost sockets in the stone mark positions of former staves.
                for y in [-8., 8.] {
                    b.block(fac + Vec3::Y * y, vec3(4.8, 1.3, 0.26), shade(BRONZE, 0.75));
                }
                if !low {
                    b.block(fac, vec3(1.65, 16., 0.17), shade(PATINA, 0.61));
                }
            }
        }
    }
}

pub(super) fn dress(path: &mut Builder, masonry: &mut Builder, b: &mut Builder, low: bool) {
    let (old, oldm) = (path.tiling, masonry.tiling);
    path.tiling = 62.;
    masonry.tiling = 48.;
    for (i, r) in WALLS.into_iter().enumerate() {
        let h = if i == 0 {
            23.
        } else {
            30.5 + 1.5 * hash(i as u32 + 427)
        };
        wall(masonry, r, h, i as u32 * 193 + 229, low);
    }
    for inner in [false, true] {
        gate(masonry, b, inner, low);
    }
    screen::cloister(masonry, b, low);
    shrine::build(masonry, b, low);
    processional::build(path, b, low);
    path.tiling = old;
    masonry.tiling = oldm;
}
#[cfg(test)]
mod tests {
    use super::*;

    fn build(low: bool) -> Vec<Mesh> {
        let (mut floor, mut masonry, mut detail) = (Builder::new(), Builder::new(), Builder::new());
        dress(&mut floor, &mut masonry, &mut detail, low);
        [floor, masonry, detail]
            .into_iter()
            .flat_map(Builder::finish)
            .collect()
    }

    #[test]
    fn cutaway_keeps_the_progression_spine_walkable() {
        let enhanced = build(false);
        let low = build(true);
        let triangles = |m: &[Mesh]| m.iter().map(|v| v.indices.len() / 3).sum::<usize>();
        eprintln!(
            "Lantern Vault triangles: Low {} / Enhanced {}",
            triangles(&low),
            triangles(&enhanced)
        );
        assert!(triangles(&low) <= 6500 && triangles(&enhanced) <= 11500);
        assert!(triangles(&low) * 10 < triangles(&enhanced) * 8);
        for mode in [&low, &enhanced] {
            for mesh in mode {
                assert!(
                    mesh.indices
                        .iter()
                        .all(|i| usize::from(*i) < mesh.vertices.len())
                );
                assert!(mesh.vertices.iter().all(|v| {
                    let p = v.position;
                    p.is_finite()
                        && (!(258. ..=286.).contains(&p.x)
                            || !(145. ..=415.).contains(&p.z)
                            || p.y <= 1.0)
                }));
            }
        }
    }

    #[test]
    fn keep_walls_within_collision_and_stonework_underfoot() {
        use lantern_vale::world::{Point, walkable};
        for low in [true, false] {
            let batches = build(low);
            for v in batches.iter().flat_map(|b| &b.vertices) {
                let p = v.position;
                assert!(v.uv.is_finite() && v.normal.is_finite());
                if p.y > 1.0 {
                    assert!(!walkable(Point::new(p.x, p.z)), "Obstruction at {p:?}");
                }
            }
            for mesh in &batches {
                for tri in mesh.indices.chunks_exact(3) {
                    let v =
                        [tri[0], tri[1], tri[2]].map(|i| mesh.vertices[usize::from(i)].position);
                    if v.iter().any(|p| p.y > 1.) {
                        assert!(
                            WALLS.iter().any(|&(x, z, a, b)| v
                                .iter()
                                .all(|p| p.x > x && p.x < a && p.z > z && p.z < b)),
                            "An edge overhangs a playable area: {v:?}"
                        );
                    }
                }
            }
        }
    }
}
