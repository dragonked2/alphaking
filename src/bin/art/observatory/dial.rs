//! Flush limestone, gilt sight lines and weathered bronze programme.
//! Leave cyan and violet exclusively for the Sentinel's attack warnings.
use super::*;

impl Court<'_> {
    pub(super) fn procession(&mut self) {
        // Keep one continuous UV frame across the elbow in the old road.
        // Each joint is shared. The stepped wash on both edges meets the grass.
        let route = [
            (1388., 718., 22.),
            (1392., 753., 32.),
            (1404., 787., 36.),
            (1418., 830., 42.),
            (KEEPER.x, KEEPER.z, 45.),
            (1489., 901., 56.),
            (1510., 923., 63.),
            (1510., 961., 72.),
        ];
        let position = |(x, z, w): (f32, f32, f32), t: f32| vec3(x + t * w, 0.44, z);
        let shifts = [
            -1., -0.89, -0.81, -0.72, -0.36, 0., 0.36, 0.72, 0.81, 0.89, 1.,
        ];
        for (i, leg) in route.windows(2).enumerate() {
            let (a, b) = (leg[0], leg[1]);
            for t in shifts.windows(2) {
                let (l, r) = (t[0], t[1]);
                let quad = [
                    position(a, l),
                    position(a, r),
                    position(b, r),
                    position(b, l),
                ];
                self.paver.poly(&quad, LIMESTONE);
                let n = self.paver.vertices.len();
                for (v, x) in self.paver.vertices[n - 4..].iter_mut().zip([l, r, r, l]) {
                    let p = v.position;
                    let soak = super::super::ridges::field(p.x / 29., p.z / 39.);
                    let c = shade(LIMESTONE, (0.84 + 0.24 * soak) * (1. - 0.32 * x * x));
                    v.color = Color::new(c.r, c.g, c.b, if x.abs() == 1. { 0. } else { 1. }).into();
                }
            }
            for s in [-1., 1.] {
                let count = if self.low { 3 } else { 5 };
                for j in 0..count {
                    let seed = 177 * i as u32 + 23 * j + 57;
                    let q = |k: f32, t: f32| {
                        position(a, s * t).lerp(position(b, s * t), k / count as f32)
                            + Vec3::Y * 0.14
                    };
                    let k = j as f32;
                    let inner = 0.78 + 0.022 * hash(seed);
                    self.ashlar.poly(
                        &[
                            q(k + 0.03, inner),
                            q(k + 0.03, 0.875),
                            q(k + 0.97, 0.875),
                            q(k + 0.97, inner),
                        ],
                        shade(SLATE, 0.67 + 0.31 * hash(seed + 12)),
                    );
                }
            }
        }
        // A broad horseshoe forecourt and a run of paving to the instrument.
        self.paver
            .rect(1410., 934., 0.28, 200., 149., shade(LIMESTONE, 0.58));
        self.paver
            .rect(1436., 1083., 0.28, 148., 100., shade(LIMESTONE, 0.71));
        // Interrupted lateral bands mark the route from the beacon to the stairs.
        for i in 0..6 {
            let z = 1088. + i as f32 * 15.2;
            for s in [-1., 1.] {
                let x = SENTINEL.x + s * 45.;
                self.ashlar
                    .rect(x - 14.5, z, 0.44, 29., 1.34, shade(LIMESTONE, 0.58));
            }
        }
        for side in [-1., 1.] {
            for j in 0..10 {
                self.ashlar.rect(
                    SENTINEL.x + side * 64. - 4.,
                    1083. + j as f32 * 9.5,
                    0.49,
                    8.,
                    9.26,
                    shade(SLATE, 0.85 + hash(j + 9) * 0.28),
                );
            }
        }
    }

    pub(super) fn dial(&mut self) {
        let middle = vec3(SENTINEL.x, 0., SENTINEL.z + 7.);
        let n = if self.low { 24 } else { 48 };
        let at = |a: f32, r: f32, h: f32| middle + vec3(a.cos() * r, h, a.sin() * r);
        for j in 0..n {
            let a = TAU * j as f32 / n as f32;
            let b = TAU * (j + 1) as f32 / n as f32;
            // Raised by fractions of a unit only. A dark, continuous backing
            // keeps the joints grounded when seen at eye level.
            self.paver.poly(
                &[middle + Vec3::Y * 0.52, at(a, 96., 0.52), at(b, 96., 0.52)],
                shade(LIMESTONE, 0.52),
            );
            self.paver.poly(
                &[middle + Vec3::Y * 0.61, at(a, 28., 0.61), at(b, 28., 0.61)],
                shade(LIMESTONE, 0.82),
            );
            for (band, (r, h, phase)) in [
                (28.5, 52., 0.),
                (52.42, 70., 0.5),
                (70.49, 84., 0.),
                (84.6, 94.8, 0.5),
            ]
            .into_iter()
            .enumerate()
            {
                let offset = phase * (b - a);
                let l = a + offset + 0.0026;
                let t = b + offset - 0.0026;
                let c = shade(LIMESTONE, 0.74 + 0.21 * hash(j * 71 + band as u32 * 31));
                let quad = [
                    at(l, r, 0.644),
                    at(t, r, 0.644),
                    at(t, h, 0.644),
                    at(l, h, 0.644),
                ];
                if band == 3 {
                    self.ashlar
                        .poly(&quad, shade(SLATE, 1.2 + 0.6 * hash(j + 355)));
                } else {
                    self.paver.poly(&quad, c);
                }
            }
            let tick = if j % 6 == 0 {
                7.8
            } else if j % 3 == 0 {
                5.6
            } else {
                2.1
            };
            self.metal.poly_marked(
                &[
                    at(a - 0.009, 92., 0.76),
                    at(a + 0.009, 92., 0.76),
                    at(a + 0.004, 92. - tick, 0.76),
                    at(a - 0.004, 92. - tick, 0.76),
                ],
                shade(BRONZE, 0.78),
                COPPER,
            );
        }
        // Asymmetric gnomon needles are inlaid, not floating on the court.
        for i in 0..8 {
            let a = i as f32 * TAU / 8.;
            let tip = at(a, if i % 2 == 0 { 65. } else { 43. }, 0.79);
            let heel = at(a, 8., 0.79);
            for s in [-1., 1.] {
                self.metal.poly_marked(
                    &[heel, at(a + s * 0.17, 22., 0.79), tip],
                    if s < 0. { shade(BRONZE, 0.72) } else { PATINA },
                    COPPER,
                );
            }
        }
        // Sight the beacon at the authoritative anchor, not the dial centre.
        let p = vec3(BEACON.x, 0., BEACON.z);
        let pos = |i: u32, r: f32, h: f32| {
            let a = i as f32 * TAU / n as f32;
            p + vec3(a.cos() * r, h, a.sin() * r)
        };
        for i in 0..n {
            self.lime.poly(
                &[p + Vec3::Y * 0.90, pos(i, 16., 0.90), pos(i + 1, 16., 0.90)],
                SLATE,
            );
            for (r, d, c) in [(12., 1.18, BRONZE), (15.2, 0.36, PATINA)] {
                self.metal.poly_marked(
                    &[
                        pos(i, r, 0.93),
                        pos(i + 1, r, 0.93),
                        pos(i + 1, r - d, 0.93),
                        pos(i, r - d, 0.93),
                    ],
                    c,
                    COPPER,
                );
            }
        }
    }
}
