//! Folded ceremonial cloth and a flanking skyline. Vertical structure is
//! confined to the original ten-unit-deep wall stones, never a false route.
use super::*;

pub(super) fn silk(b: &mut Builder, center: Vec3, low: bool) {
    let n = if low { 6 } else { 12 };
    let p = |i: u32, t: f32| {
        let u = i as f32 / n as f32;
        let x = (2. * u - 1.) * 5.32;
        let phase = 0.5 + (u * 18. + center.x * 0.1 + t * 0.52).sin() * 0.5;
        let y = 12.5 - t * (26.6 - x.abs() * 0.89 + hash(i + 773) * 2.28);
        center + vec3(x, y, 0.02 + phase * 0.14)
    };
    b.block(
        center + vec3(0., 12.6, 0.11),
        vec3(12.71, 0.84, 0.28),
        BRONZE,
    );
    for i in 0..n {
        let shade = shade(CARMINE, 0.61 + 0.31 * hash(227 + i));
        let top = p(i, 0.);
        let c = p(i + 1, 0.);
        let end = p(i, 1.);
        let t = p(i + 1, 1.);
        b.poly_marked(&[top, end, t, c], shade, -5.);
        let e = Vec3::Z * 0.03;
        b.poly_marked(
            &[end + e, t + e, p(i + 1, 0.98) + e, p(i, 0.98) + e],
            BRONZE,
            GILT,
        );
    }
    tablet(b, center + vec3(0., 1.95, 0.20), 0.51, low);
}

// Broken side galleries frame the inner court from the ward and keep the
// raw map seam out of the near horizon. Nothing spans the combat floor.
pub(super) fn cloister(stone: &mut Builder, b: &mut Builder, low: bool) {
    for sign in [-1., 1.] {
        let p = |d, y, t| vec3(272. + sign * (152. + d), y, 111. + t * 51.);
        for j in 0..4 {
            let t = j as f32;
            let h = 54. - j as f32 * 3.9;
            stone.block(
                p(0., h * 0.5, t),
                vec3(8.9, h, 10.2),
                shade(LIMESTONE, 0.82),
            );
            stone.block(p(0., h, t), vec3(9.75, 3.3, 13.), LIMESTONE);
            b.block(
                p(-4.65, h * 0.59, t),
                vec3(0.27, h * 0.67, 2.7),
                shade(PATINA, 0.72),
            );
            if j == 3 {
                continue;
            }
            let e = |a: f32, v: f32, d: f32| {
                let dx = 0.5 - 0.4 * a.cos();
                p(d, h - 16. - 3.9 * dx + v + a.sin() * 9.3, t + dx)
            };
            let n = if low { 6 } else { 10 };
            for i in 0..n {
                let a = std::f32::consts::PI * i as f32 / n as f32;
                let u = std::f32::consts::PI * (i + 1) as f32 / n as f32;
                let ash = shade(LIMESTONE, 0.75 + hash(j * 17 + i + 293) * 0.23);
                for side in [-3.2, 3.2] {
                    stone.poly(
                        &[
                            e(a, 0., side),
                            e(a, 3.9, side),
                            e(u, 3.9, side),
                            e(u, 0., side),
                        ],
                        ash,
                    );
                }
                stone.poly(
                    &[
                        e(a, 3.9, 3.2),
                        e(a, 3.9, -3.2),
                        e(u, 3.9, -3.2),
                        e(u, 3.9, 3.2),
                    ],
                    LIMESTONE,
                );
                if !low {
                    stone.poly(
                        &[e(a, 0., 3.2), e(a, 0., -3.2), e(u, 0., -3.2), e(u, 0., 3.2)],
                        ASH,
                    );
                }
            }
        }
    }
}
