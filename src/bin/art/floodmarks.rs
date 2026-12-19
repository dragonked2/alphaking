//! Working valley instruments. Their footprint and player approach are
//! shared with the simulation. All pieces join existing material batches.
use super::{Builder, hash, shade};
use lantern_vale::survey::{SITES, Site};
use macroquad::prelude::*;

const LIMESTONE: Color = Color::new(0.63, 0.64, 0.57, 1.);
const SCHIST: Color = Color::new(0.49, 0.54, 0.50, 1.);
const BRONZE: Color = Color::new(0.50, 0.43, 0.28, 1.);
const PATINA: Color = Color::new(0.30, 0.43, 0.36, 1.);
const INK: Color = Color::new(0.16, 0.19, 0.16, 1.);
const PAPER: Color = Color::new(0.78, 0.71, 0.51, 1.);

pub(super) fn clearing(x: f32, z: f32) -> bool {
    SITES.iter().any(|s| {
        let p = s.at();
        (p.x - x).abs() < 28. && (p.z - 13. - z).abs() < 37.
    })
}

fn disc(b: &mut Builder, x: f32, z: f32, y: f32, radius: f32, c: Color, sides: usize) {
    let p = |i: usize| {
        let a = i as f32 * std::f32::consts::TAU / sides as f32;
        vec3(x + radius * a.sin(), y, z + radius * a.cos())
    };
    for i in 0..sides {
        b.poly(&[vec3(x, y, z), p(i), p(i + 1)], c);
    }
}

pub(super) fn build(stone: &mut Builder, timber: &mut Builder, b: &mut Builder, economy: bool) {
    for (i, site) in SITES.into_iter().enumerate() {
        let p = site.at();
        let z = p.z - 23.;
        let x = p.x;
        let low = matches!(site, Site::Reed);
        let seal = low || matches!(site, Site::Crown);
        let base = if seal { SCHIST } else { LIMESTONE };
        let (left, front, right, back, _) = site.solid();
        // A flush cobbled court, with cut joints rather than bright shapes.
        for j in 0..4 {
            for k in 0..5 {
                let c = shade(base, 0.82 + hash((i * 100 + j * 7 + k) as u32) * 0.2);
                stone.rect(
                    x - 22.5 + k as f32 * 9.,
                    z - 13. + j as f32 * 13.,
                    0.37,
                    8.65,
                    12.7,
                    c,
                );
            }
        }
        let mut block = |y, w, h, d, c| stone.block(vec3(x, y, z), vec3(w, h, d), c);
        block(1.3, right - left, 2.6, back - front, base);
        match site {
            Site::Desk => {
                for side in [-1., 1.] {
                    timber.block(
                        vec3(x + side * 11., 13., z),
                        vec3(4., 23., 4.),
                        shade(BRONZE, 0.85),
                    );
                }
                timber.block(vec3(x, 24., z), vec3(30., 4., 15.), shade(BRONZE, 0.93));
                b.poly(
                    &[
                        vec3(x - 11., 26., z + 6.),
                        vec3(x + 11., 26., z + 6.),
                        vec3(x + 11., 29., z - 5.),
                        vec3(x - 11., 29., z - 5.),
                    ],
                    PAPER,
                );
                for j in 0..4 {
                    let a = z - 3. + j as f32 * 2.;
                    let y = 29.12 - (a + 5. - z) * 3. / 11.;
                    b.poly(
                        &[
                            vec3(x - 7., y, a),
                            vec3(x + 7. - j as f32, y, a),
                            vec3(x + 7. - j as f32, y - 0.10, a + 0.4),
                            vec3(x - 7., y - 0.10, a + 0.4),
                        ],
                        INK,
                    );
                }
                b.block(vec3(x, 11., z + 4.), vec3(26., 10., 1.5), PATINA);
                b.block(vec3(x, 10.5, z + 5.), vec3(17., 1.4, 0.40), BRONZE);
            }
            Site::Gauge => {
                block(14., 9., 25., 11., base);
                block(28., 14., 4., 14., shade(base, 1.06));
                b.block(vec3(x, 15., z + 5.8), vec3(3.5, 19., 0.6), PATINA);
                for j in 0..7 {
                    b.block(
                        vec3(x + 2.6, 8. + j as f32 * 2.5, z + 6.2),
                        vec3(if j == 4 { 6. } else { 2.3 }, 0.45, 0.35),
                        if j == 4 { PAPER } else { BRONZE },
                    );
                }
            }
            Site::Dial => {
                block(9., 14., 16., 12., base);
                block(18., 23., 4., 17., shade(base, 1.06));
                let n = if economy { 12 } else { 24 };
                disc(b, x, z, 20.12, 8.3, BRONZE, n);
                disc(b, x, z, 20.19, 6.6, PATINA, n);
                for j in 0..12 {
                    let a = j as f32 * std::f32::consts::TAU / 12.;
                    b.block(
                        vec3(x + a.sin() * 7.2, 20.22, z + a.cos() * 7.2),
                        vec3(0.55, 0.15, 0.55),
                        PAPER,
                    );
                }
                let v = [
                    vec3(x - 0.65, 20.27, z + 4.),
                    vec3(x - 0.65, 24., z - 2.),
                    vec3(x - 0.65, 20.27, z - 2.),
                ];
                b.poly(&v, BRONZE);
                b.poly(
                    &[
                        v[2] + Vec3::X * 1.3,
                        v[1] + Vec3::X * 1.3,
                        v[0] + Vec3::X * 1.3,
                    ],
                    shade(BRONZE, 0.68),
                );
            }
            Site::Reed | Site::Crown => {
                let h = if low { 14. } else { 22. };
                block(h / 2. + 2., 13., h, 10., base);
                block(h + 2., 17., 3.2, 13., shade(base, 1.07));
                b.block(vec3(x, h * 0.60 + 1.7, z + 5.2), vec3(9., 8., 0.65), PATINA);
                for row in 0..3 {
                    if low {
                        b.block(
                            vec3(x + row as f32 * 2.3 - 2.3, h * 0.60 + 2., z + 5.63),
                            vec3(0.95, 5.4, 0.28),
                            PAPER,
                        );
                    } else {
                        b.block(
                            vec3(x + row as f32 * 2.4 - 2.4, h * 0.60 + 2.8, z + 5.63),
                            vec3(0.95, if row == 1 { 5.8 } else { 4.2 }, 0.28),
                            PAPER,
                        );
                    }
                }
                if !low {
                    b.block(
                        vec3(x, h * 0.60 + 0.15, z + 5.63),
                        vec3(6., 1., 0.25),
                        PAPER,
                    );
                }
            }
        }
    }
}
