//! Reed Gate’s adjacent architecture and lights.
use super::*;

const SOOT: Color = Color::new(0.125, 0.112, 0.091, 1.);

/// Retaining wings flank the working arch. Their cut courses, deep sill,
/// and vertical buttress cuffs cover just the existing thick wall volume.
pub(in super::super) fn gate_wings(stone: &mut Builder, x: f32, z: f32, low: bool) {
    let scale = stone.tiling;
    stone.tiling = 35.;
    for wing in [-1., 1.] {
        for front in [-1., 1.] {
            let p = |d: f32, y: f32, u: f32| vec3(x + front * d, y, z + wing * u);
            let face = |b: &mut Builder, mut q: [Vec3; 4], tint: Color| {
                if (q[1] - q[0]).cross(q[2] - q[0]).x * front < 0. {
                    q.reverse();
                }
                b.poly(&q, tint);
            };
            for (row, (floor, cap)) in [
                (10., 21.),
                (21., 33.5),
                (33.5, 46.),
                (46., 57.),
                (57., 68.),
                (68., 74.8),
            ]
            .into_iter()
            .enumerate()
            {
                // The half-bond and slight recession give the actual stone
                // courses readable joints at an oblique camera angle.
                let divs = if row % 2 == 0 {
                    [49., 70., 93., 114., 126.]
                } else {
                    [49., 62., 84., 107., 126.]
                };
                for (index, duo) in divs.windows(2).enumerate() {
                    let k = (row * 37 + index * 73) as u32 + if wing > 0. { 114 } else { 44 };
                    let n = hash(k);
                    let (a, b) = (duo[0] + 0.23, duo[1] - 0.22);
                    let d = 22.18 + 0.59 * n;
                    let (lower, upper) = (floor + 0.26, cap - 0.24);
                    let finish = shade(SAND, 0.66 + 0.18 * n + row as f32 * 0.017);
                    face(
                        stone,
                        [
                            p(d, lower, a + 0.35),
                            p(d, lower + 0.07, b),
                            p(d, upper, b - 0.40),
                            p(d, upper, a),
                        ],
                        finish,
                    );
                    if !low && row % 3 == 0 {
                        face(
                            stone,
                            [
                                p(22., lower - 0.23, a),
                                p(22., lower - 0.23, b),
                                p(d, lower, b),
                                p(d, lower, a + 0.35),
                            ],
                            shade(finish, 0.77),
                        );
                    }
                }
            }
            // Buttress cuffs wrap the masonry where the face thickens.
            // Nothing grows toward the arch mouth or above the roof.
            for (y, d, h, w) in [
                (17., 30.3, 5.3, 25.),
                (52.1, 30.1, 3.6, 22.4),
                (72., 30.2, 4.4, 24.8),
            ] {
                if !low || y > 60. {
                    stone.block(p(d - 0.51, y, 130.), vec3(1.7, h, w), shade(SLATE, 0.69));
                }
            }
        }
    }
    stone.tiling = scale;
}

/// The 37-unit springing and 73-unit crown match the traversable gate.
/// The stepped reveal pushes outward, not into the opening. A continuous
/// mortar bed backs all channels so the sky can't show in the joints.
pub(in super::super) fn gate_reveal(trim: &mut Builder, stone: &mut Builder, x: f32, z: f32) {
    let scale = stone.tiling;
    stone.tiling = 39.;
    let n = 17;
    let arch = |depth: f32, arc: f32, r: f32| {
        let t = arc * PI / n as f32;
        vec3(
            x + depth,
            39. + (34. + r) * t.sin(),
            z + (37. + r) * t.cos(),
        )
    };
    for j in 0..n {
        let start = j as f32;
        let end = start + 1.;
        let key = j == n / 2;
        let v = hash(j * 43 + 49);
        let c = shade(SAND, if key { 1.18 } else { 0.88 + 0.23 * v });
        for side in [-1., 1.] {
            let edge = |u: f32, r: f32| arch(side * 22.52, u, r);
            let (a, b) = (edge(start, 10.), edge(end, 10.));
            stone.poly(
                &[a, b, vec3(b.x, 84., b.z), vec3(a.x, 84., a.z)],
                shade(SAND, 0.73),
            );
            stone.poly(&[edge(start, 0.), edge(end, 0.), b, a], shade(SAND, 0.51));
            // Narrow, dark radials in the mortared course above the arch.
            // Leave the west keystone flush for the five-petal guild seal.
            let (s, t) = (start + 0.021, end - 0.021);
            let d = if key { 23. } else { 24.1 + v * 0.84 };
            let high = if key { 10.1 } else { 8.5 + 0.39 * v };
            let (l, r) = (arch(side * d, s, 0.39), arch(side * d, t, 0.39));
            let (u, w) = (arch(side * d, s, high), arch(side * d, t, high));
            stone.poly(&[l, r, w, u], c);
            stone.poly(&[l, r, edge(t, 0.), edge(s, 0.)], shade(c, 0.63));
            stone.poly(
                &[u, w, edge(t, high + 0.53), edge(s, high + 0.53)],
                shade(c, 1.06),
            );
            if !key {
                let (p, q) = (arch(side * 25.5, start, 9.6), arch(side * 25.5, end, 9.6));
                stone.poly(&[p, q, edge(end, 11.), edge(start, 11.)], shade(SAND, 1.07));
                trim.poly(&[p, q, edge(end, 8.8), edge(start, 8.8)], shade(SOOT, 1.21));
            }
        }
        // Visible through the actual barrel: a dark central channel flanked
        // by two dressed courses, each with its own UV axis across the arch.
        for (a, b) in [(-22.52, -11.6), (-11.6, 11.6), (11.6, 22.52)] {
            let tone = if a < 0. && b > 0. { 0.44 } else { 0.66 };
            stone.poly(
                &[
                    arch(a, start, 0.),
                    arch(b, start, 0.),
                    arch(b, end, 0.),
                    arch(a, end, 0.),
                ],
                shade(c, tone),
            );
            let length = stone.vertices.len();
            for (v, (d, t)) in stone.vertices[length - 4..].iter_mut().zip([
                (a, start),
                (b, start),
                (b, end),
                (a, end),
            ]) {
                v.uv = vec2(d, t * 6.45) / stone.tiling;
            }
        }
    }
    stone.tiling = scale;
}

/// Four enclosed gate lanterns. Their bronze brackets grow out of the
/// pillars, high above player and companion hitboxes. The faceted paper
/// is a distinct material, not a fog billboard or imported prop.
pub(in super::super) fn gate_lanterns(trim: &mut Builder, x: f32, z: f32, low: bool) {
    let bronze = Color::new(0.23, 0.165, 0.105, 1.);
    let rim = Color::new(0.52, 0.36, 0.17, 1.);
    for front in [-1., 1.] {
        for wing in [-1., 1.] {
            let p = |dx: f32, y: f32| vec3(x + front * dx, y, z + wing * 66.);
            let at = p(33.5, 53.);
            trim.block(p(23., 63.8), vec3(2.8, 12., 8.2), bronze);
            trim.block(p(28., 65.4), vec3(11.2, 1.8, 3.4), bronze);
            trim.block(p(33.5, 62.75), vec3(1.45, 5.4, 1.45), rim);
            let n = 6;
            let ring = |i: usize, y: f32, r: f32| {
                let a = (i as f32 + 0.5) * TAU / n as f32;
                at + vec3(r * a.sin(), y, r * a.cos())
            };
            for i in 0..n {
                let panel = |y0, r0, y1, r1| {
                    [
                        ring(i, y0, r0),
                        ring(i + 1, y0, r0),
                        ring(i + 1, y1, r1),
                        ring(i, y1, r1),
                    ]
                };
                trim.poly_marked(
                    &panel(-5.5, 4.6, 4.1, 5.6),
                    Color::new(1., 0.65, 0.28, 1.),
                    -66.,
                );
                trim.poly(&panel(4.1, 6.0, 5.6, 6.6), rim);
                trim.poly(&panel(5.6, 6.6, 7.8, 2.2), bronze);
                trim.poly(&panel(-7., 3.2, -5.5, 5.0), bronze);
                if !low {
                    let a = ring(i, -5.5, 4.66);
                    let b = ring(i, 4.1, 5.7);
                    let edge = (ring(i + 1, 4.1, 5.7) - b).normalize() * 0.22;
                    trim.poly(&[a - edge, a + edge, b + edge, b - edge], bronze);
                }
            }
        }
    }
}

#[cfg(test)]
mod gate_wing_tests {
    use super::*;
    use lantern_vale::world::{GATE_HALF_DOOR, GATE_X, GATE_Z, Point, walkable};

    #[test]
    fn lanterns_stay_overhead_outside_the_gate_and_under_budget() {
        for low in [false, true] {
            let mut b = Builder::new();
            gate_lanterns(&mut b, GATE_X, GATE_Z, low);
            let meshes = b.finish();
            let count: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
            assert!(count <= if low { 350 } else { 540 });
            for p in meshes.iter().flat_map(|m| &m.vertices).map(|v| v.position) {
                assert!(p.is_finite() && (44. ..=72.).contains(&p.y));
                assert!((p.z - GATE_Z).abs() > GATE_HALF_DOOR + 12.);
            }
        }
    }

    #[test]
    fn added_stonework_never_reaches_the_walkthrough_and_has_two_budgets() {
        for low in [true, false] {
            let mut b = Builder::new();
            gate_wings(&mut b, GATE_X, GATE_Z, low);
            let meshes = b.finish();
            let triangles: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
            assert_eq!(triangles, if low { 232 } else { 376 });
            for v in meshes.iter().flat_map(|m| &m.vertices) {
                let p = v.position;
                assert!(p.is_finite() && v.normal.is_finite());
                assert!((p.z - GATE_Z).abs() > GATE_HALF_DOOR + 10.);
                assert!(p.y > 9. && p.y < 76.);
            }
        }
        assert!(walkable(Point::new(GATE_X, GATE_Z)));
    }
}
