//! A continuous bed of dark rock passable from the tender right through to the
//! inner ward. Narrow beveled channels guide movement; combat tells sit above
//! the entire stonework including the boss's inlaid bronze sun.
use super::*;

fn band(b: &mut Builder, o: Vec3, r: f32, w: f32, c: Color, n: u32) {
    let point = |i: u32, radius: f32| {
        let t = i as f32 * TAU / n as f32;
        o + vec3(radius * t.cos(), 0., radius * t.sin())
    };
    for i in 0..n {
        b.poly_marked(
            &[
                point(i, r),
                point(i + 1, r),
                point(i + 1, r - w),
                point(i, r - w),
            ],
            c,
            GILT,
        );
    }
}

fn sun(path: &mut Builder, b: &mut Builder, low: bool) {
    let at = vec3(BOSS.x, 0.64, BOSS.z);
    let n = if low { 24 } else { 48 };
    let edge = |a: f32, r: f32, y: f32| at + vec3(r * a.cos(), y, r * a.sin());
    for i in 0..n {
        let t = i as f32 * TAU / n as f32;
        let u = (i + 1) as f32 * TAU / n as f32;
        let p = |r, h| edge(t, r, h);
        let q = |r, h| edge(u, r, h);
        let ash = shade(LIMESTONE, 0.65 + 0.14 * hash(i + 713));
        path.poly(&[p(59., 0.), p(55., 0.09), q(55., 0.09), q(59., 0.)], ash);
        path.poly(
            &[p(55., 0.09), p(46., 0.06), q(46., 0.06), q(55., 0.09)],
            shade(ASH, 0.97),
        );
        path.poly(&[p(46., 0.06), at, q(46., 0.06)], shade(LIMESTONE, 0.72));
        if !low {
            let a = t + 0.017;
            let c = u - 0.017;
            path.poly(
                &[
                    edge(a, 54., 0.11),
                    edge(a, 48., 0.11),
                    edge(c, 48., 0.11),
                    edge(c, 54., 0.11),
                ],
                ash,
            );
        }
    }
    let centre = at + Vec3::Y * 0.15;
    for (r, w, c) in [
        (56., 1., IRON),
        (54.7, 0.62, BRONZE),
        (47., 1., PATINA),
        (45.8, 0.69, BRONZE),
        (18., 1., PATINA),
    ] {
        band(b, centre, r, w, c, n);
    }
    for i in 0..12 {
        let a = TAU * i as f32 / 12.;
        let p = |t, r| edge(a + t, r, 0.17);
        let tip = p(0., if i % 3 == 0 { 42. } else { 37. });
        for sign in [-1., 1.] {
            let elbow = p(sign * 0.128, 25.);
            b.poly_marked(
                &[tip, p(0., 19.), elbow],
                if sign > 0. {
                    shade(BRONZE, 0.67)
                } else {
                    PATINA
                },
                GILT,
            );
            if !low {
                b.poly_marked(&[tip, elbow, p(sign * 0.146, 24.8)], BRONZE, GILT);
            }
        }
    }
}

pub(super) fn build(path: &mut Builder, b: &mut Builder, low: bool) {
    let x = KEEPER.x;
    path.rect(120., 101., 0.47, 304., 281., shade(LIMESTONE, 0.61));
    path.rect(x - 59., 381., 0.48, 118., 78., ASH);
    // Six alternating courses; avoid grass stripes where the old entry path
    // ended abruptly. Keep all mortar below the boss inlay.
    let rows = if low { 12 } else { 23 };
    for i in 0..rows {
        let d = 350. / rows as f32;
        let z = 107. + i as f32 * d;
        for j in 0..6 {
            let a = (j as f32 - 3.) * 19.;
            let l = x + a;
            let v = 0.76 + 0.16 * hash(9 * i + j + 534);
            let c = if j == 0 || j == 5 {
                shade(ASH, v)
            } else {
                shade(LIMESTONE, v)
            };
            let h = 0.55 + hash(i * 37 + j + 204) * 0.04;
            path.rect(l, z, h, 18.82, d - 0.18, c);
            if !low {
                let c = shade(c, 1.11);
                path.poly(
                    &[
                        vec3(l, h, z),
                        vec3(l + 18.82, h, z),
                        vec3(l + 18.82, 0.48, z - 0.17),
                        vec3(l, 0.48, z - 0.17),
                    ],
                    c,
                );
            }
        }
    }
    for s in [-1., 1.] {
        let at = x + s * 37.9;
        b.rect(at - 0.85, 240., 0.62, 1.7, 217., IRON);
        b.rect(at - 0.23, 240., 0.65, 0.46, 217., BRONZE);
        for z in [258., 288., 317., 346., 375., 404., 433.] {
            let v = vec3(at, 0.69, z);
            for d in [-1., 1.] {
                b.poly_marked(
                    &[v + Vec3::Z * 4., v + Vec3::X * (d * 2.), v - Vec3::Z * 4.],
                    if d > 0. { POLISHED } else { PATINA },
                    GILT,
                );
            }
        }
        // Shadowed edges where the two walls meet the apron.
        for (z, sign, gap) in [
            (386., 1., 24.),
            (375., -1., 24.),
            (279., 1., 40.),
            (270., -1., 40.),
        ] {
            let a = x + s * gap;
            let r = if z > 300. { 13. } else { 4. };
            let p = |u: f32, d: f32| vec3(a + s * u, 0.63, z + d * sign);
            b.poly(
                &[p(0., 0.), p(0., 3.), p(r, 5.), p(r, 0.)],
                Color::new(0.034, 0.026, 0.018, 0.32),
            );
        }
    }
    sun(path, b, low);
    let pivot = vec3(LEVER.x, 0.68, LEVER.z);
    let n = if low { 16 } else { 32 };
    for (r, w, c) in [
        (16.8, 3.9, IRON),
        (16.3, 0.74, BRONZE),
        (13.1, 0.76, POLISHED),
        (10., 1., PATINA),
    ] {
        band(
            b,
            pivot + Vec3::Y * if r > 16.6 { 0. } else { 0.06 },
            r,
            w,
            c,
            n,
        );
    }
    for i in 0..8 {
        let a = TAU * i as f32 / 8.;
        let v = vec3(a.cos(), 0., a.sin());
        let d = v.cross(Vec3::Y);
        let p = pivot + v * 14.6 + Vec3::Y * 0.12;
        b.poly_marked(
            &[p + v * 0.97, p + d * 1.55, p - v * 0.97, p - d * 1.55],
            HONEY,
            GILT,
        );
    }
    b.block(pivot, vec3(8., 0.26, 10.), shade(BRONZE, 0.76));
    b.block(pivot + Vec3::Y * 0.2, vec3(1.8, 0.14, 8.), POLISHED);
    b.block(pivot + vec3(0., 0.2, -3.1), vec3(6., 0.17, 1.4), HONEY);
}
