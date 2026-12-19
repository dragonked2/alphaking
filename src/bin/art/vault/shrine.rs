//! The north boundary carries a suspended bronze mirror. The sun disk above
//! the boss repeats the entrance lozenges at the scale of a cliff carving.
//! Its reverse, sides and skyline are modelled, not a billboard.
use super::*;

pub(super) fn build(stone: &mut Builder, b: &mut Builder, low: bool) {
    let z = 101.5;
    let axis = BOSS.x;
    for sign in [-1., 1.] {
        let x = axis + 46. * sign;
        let root = vec3(x, 0., z);
        let at = |dx, y, d| root + vec3(dx, y, d);
        // Tall secondary lantern cages on either side of the immense drum.
        stone.block(at(0., 12., 0.), vec3(23., 24., 6.6), shade(LIMESTONE, 0.78));
        stone.block(at(0., 49., 0.), vec3(22., 9., 6.38), shade(LIMESTONE, 0.87));
        for f in [-1., 1.] {
            let px = 7.4 * f;
            stone.block(at(px, 34., 0.), vec3(3.4, 22., 6.15), ASH);
            b.block(at(px, 34., 3.18), vec3(0.84, 21., 0.24), POLISHED);
        }
        for y in [23.6, 45.3, 53.] {
            b.block(at(0., y, 0.), vec3(23., 1.65, 6.87), BRONZE);
        }
        lantern(b, at(0., 34., 0.42), low);
        crown(stone, b, at(0., 54., 0.), 13.3, 3.43, 9.6, low);
        // Receding side chapels form a broken sweep toward the river-facing
        // battlements. Their interior face has half-buried shrine niches.
        for j in 0..3 {
            let u = j as f32;
            let dx = sign * (28. + 29. * u);
            let h = 53. - u * 8.;
            stone.block(
                at(dx, h * 0.5, 0.),
                vec3(26.5, h, 5.8),
                shade(LIMESTONE, 0.82),
            );
            stone.block(at(dx, h - 1., 0.), vec3(28.8, 3.1, 6.3), ASH);
            let s = at(dx, h * 0.54, 3.05);
            b.block(s, vec3(12.8, 23., 0.25), shade(PATINA, 0.74));
            if j == 1 {
                tablet(b, s + Vec3::Z * 0.16, 0.92, low);
            } else {
                for k in 0..3 {
                    let y = k as f32 * 5. - 4.5;
                    let p = |x, d| s + vec3(x, y + d, 0.31);
                    b.poly_marked(
                        &[p(-4.3, 0.), p(0., 1.7), p(4.3, 0.), p(0., 0.97)],
                        shade(BRONZE, 0.73),
                        GILT,
                    );
                }
            }
            if !low {
                for f in [-1., 1.] {
                    let pos = dx + f * 9.;
                    stone.block(at(pos, h * 0.5, 0.), vec3(3., h, 6.75), LIMESTONE);
                }
            }
        }
        // Slim capped piers support the hammer-copper drum.
        let post = axis + sign * 29.;
        let foot = vec3(post, 0., z);
        stone.block(
            foot + Vec3::Y * 40.,
            vec3(9.5, 80., 5.8),
            shade(LIMESTONE, 0.88),
        );
        for y in [6., 49., 73., 80.] {
            b.block(foot + Vec3::Y * y, vec3(10.6, 2.2, 6.2), BRONZE);
        }
        crown(stone, b, foot + Vec3::Y * 81., 8.4, 3.36, 8., low);
    }
    // Weight-bearing screen, connected to the lower wall and side piers.
    stone.block(vec3(axis, 27., 99.), vec3(52., 54., 1.72), shade(ASH, 0.68));
    let centre = vec3(axis, 51., z);
    let n = if low { 32 } else { 56 };
    let circle = |a: f32, r: f32, d: f32| centre + vec3(a.cos() * r, a.sin() * r, d);
    for i in 0..n {
        let t = TAU * i as f32 / n as f32;
        let u = TAU * (i + 1) as f32 / n as f32;
        let p = |r, d| circle(t, r, d);
        let q = |r, d| circle(u, r, d);
        stone.poly(
            &[p(36., -1.4), q(36., -1.4), centre - Vec3::Z * 1.4],
            BASALT,
        );
        stone.poly(
            &[p(36., -1.4), p(36., 0.92), q(36., 0.92), q(36., -1.4)],
            shade(LIMESTONE, 0.72),
        );
        let bevels = [
            (36., 0.92, LIMESTONE),
            (34., 1.53, BASALT),
            (31., 1.53, BRONZE),
            (29.4, 1.96, PATINA),
            (25., 1.96, POLISHED),
            (24., 1.4, IRON),
        ];
        for (j, row) in bevels.windows(2).enumerate() {
            let (r, d, c) = row[0];
            let (s, l, _) = row[1];
            let face = [p(r, d), q(r, d), q(s, l), p(s, l)];
            if j < 2 {
                stone.poly(&face, shade(c, 0.91 + 0.14 * hash(617 + i)));
            } else {
                b.poly_marked(&face, c, GILT);
            }
        }
        stone.poly(
            &[p(24., 1.4), q(24., 1.4), centre + Vec3::Z * 1.72],
            shade(PATINA, 0.76),
        );
        if !low || i % 2 == 0 {
            let m = |r, d| circle(0.5 * (t + u), r, d);
            b.poly_marked(
                &[p(26.2, 2.02), m(29., 2.57), q(26.2, 2.02)],
                shade(HONEY, 0.89),
                GILT,
            );
        }
    }
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let petal = |t, r, d| circle(a + t, r, d);
        let tip = petal(0., if i % 3 == 0 { 23.7 } else { 20.4 }, 2.);
        let hub = petal(0., 6., 2.);
        let ridge = petal(0., 12., 3.1);
        let patina = 0.74 + hash(447 + i) * 0.24;
        for f in [-1., 1.] {
            let elbow = petal(0.205 * f, 11.7, 2.32);
            b.poly_marked(
                &[tip, ridge, elbow],
                shade(if f == 1. { HONEY } else { BRONZE }, patina),
                GILT,
            );
            b.poly_marked(
                &[elbow, ridge, hub],
                shade(if f == 1. { PATINA } else { POLISHED }, patina),
                GILT,
            );
        }
    }
    // Hammered convex centre, amber glass in a bronze collar.
    for i in 0..16 {
        let a = TAU * i as f32 / 16.;
        let u = TAU * (i + 1) as f32 / 16.;
        let at = |t| circle(t, 5.75, 2.53);
        b.poly_marked(
            &[at(a), at(u), centre + Vec3::Z * 3.15],
            shade(HONEY, 0.82 + 0.16 * a.sin()),
            -6.,
        );
    }
}
