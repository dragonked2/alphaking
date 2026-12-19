//! The hind and fore quarters flex at different points on the barrel.
//! All coat growth and antler striations are deterministic in bind space.
use super::*;
impl Sculpt {
    pub(super) fn crown(&mut self, i: usize) {
        let s = if i == 0 { -1. } else { 1. };
        let q = |x, y, z| vec3(s * x, y, z);
        let n = if self.low { 6 } else { 10 };
        let tip = if self.low { 4 } else { 6 };
        // An open, swept-back red-deer beam. The bez tine and brow
        // project forward, not parallel to the terminal crown.
        self.loft(
            &[
                Ring(q(2.67, 44.08, 18.08), 1.62, 1.71, HEAD, MUSK),
                Ring(q(3.64, 46.33, 17.83), 1.83, 1.74, HEAD, SABLE),
                Ring(q(5.34, 48.46, 16.93), 1.51, 1.62, HEAD, MUSK),
                Ring(q(8.29, 50.44, 15.14), 1.33, 1.51, HEAD, SABLE),
                Ring(q(11.62, 51.66, 12.44), 1.34, 1.50, HEAD, SABLE),
                Ring(q(15.97, 53.83, 8.63), 1.29, 1.26, HEAD, OCHRE),
                Ring(q(18.69, 56.47, 5.83), 1.12, 1.24, HEAD, OCHRE),
                Ring(q(19.71, 59.43, 4.82), 1.04, 1.17, HEAD, BONE),
                Ring(q(19.21, 63.44, 5.24), 0.68, 0.78, HEAD, BONE),
                Ring(q(17.09, 67.17 + s * 1.22, 6.96), 0.041, 0.043, HEAD, STORM),
            ],
            n,
            |k, a, c| {
                mix(
                    c,
                    MUSK,
                    (0.14 + 0.17 * (a * 4. + k as f32 * 0.11).sin()) * ease((10. - k as f32) / 4.),
                )
            },
        );
        for row in [
            [
                (5.12, 48.12, 17.14, 1.16),
                (5.41, 49.31, 20.13, 0.91),
                (5.18, 51.44, 23.55, 0.48),
                (4.41, 54.08 + s * 0.44, 25.48, 0.026),
            ],
            [
                (8.14, 50.18, 15.22, 1.03),
                (8.48, 51.71, 17.81, 0.82),
                (8.67, 54.37, 19.77, 0.55),
                (8.41, 57.81, 21.16, 0.026),
            ],
            [
                (11.57, 51.4, 12.61, 1.28),
                (12.87, 54.49, 14.22, 1.04),
                (12.46, 58.57, 15.36, 0.62),
                (10.96, 62.54 - s * 0.61, 15.98, 0.028),
            ],
            [
                (15.73, 53.69, 8.67, 1.14),
                (17.82, 56.27, 11.65, 0.92),
                (18.27, 59.54, 13.81, 0.57),
                (17.64, 62.41 + s, 14.81, 0.018),
            ],
            [
                (18.59, 56.27, 6.11, 1.03),
                (21.82, 57.67, 4.11, 0.76),
                (23.4, 60.28, 2.64, 0.68),
                (23.97, 63.46 + s, 2.36, 0.034),
            ],
            [
                (19.74, 59.84, 4.67, 0.95),
                (18.79, 61.77, 1.26, 0.72),
                (17.94, 64.72, 0.87, 0.48),
                (16.29, 67.11 - s, -0.15, 0.014),
            ],
        ] {
            let mut j = 0;
            self.twig(
                HEAD,
                row.map(|(x, y, z, w)| {
                    let c = [SABLE, OCHRE, BONE, STORM][j];
                    j += 1;
                    (q(x, y, z), w, c)
                }),
                tip,
            );
        }
        // Uneven burrs and grooves, lighter along the polished ridges.
        self.twig(
            HEAD,
            [
                (q(3.25, 45.31, 17.95), 1.91, MUSK),
                (q(3.64, 46.25, 17.89), 2.03, OCHRE),
                (q(4.19, 46.85, 17.64), 1.81, MUSK),
            ],
            n,
        );
        for j in 0..if self.low { 2 } else { 4 } {
            let a = j as f32 * 1.29 + 0.43;
            let d = q(a.cos(), 0.21 * a.sin(), a.sin());
            self.twig(
                HEAD,
                [
                    (q(3.11, 45.49, 17.99) + d * 1.72, 0.23, SABLE),
                    (q(3.76, 46.21, 17.85) + d * 1.96, 0.26, BONE),
                    (q(5.75, 48.72, 16.69) + d * 1.46, 0.034, MUSK),
                ],
                4,
            );
        }
        if i == 0 {
            // One tine has an old split at the crown.
            self.twig(
                HEAD,
                [
                    (q(12.59, 57.12, 14.92), 0.68, OCHRE),
                    (q(14.19, 59.11, 15.27), 0.49, BONE),
                    (q(15.26, 60.29, 15.92), 0.19, IVORY),
                ],
                tip,
            );
        }
    }
    pub(super) fn face(&mut self, i: usize) {
        let s = if i == 0 { -1. } else { 1. };
        let q = |x, y, z| vec3(s * x, y, z);
        let n = if self.low { 7 } else { 12 };
        let j = EAR + i;
        // Cup-shaped ears with a pale furred rim and a darker root.
        let ear = |t: f32, w: f32, h: f32, c| {
            Ring(
                q(3.51 + 7.43 * t, 43. + 2.93 * t, 17.08 - 2.47 * t),
                w,
                h,
                j,
                c,
            )
        };
        self.loft(
            &[
                ear(0., 0.71, 0.68, MUSK),
                ear(0.29, 1.58, 1.13, SABLE),
                ear(0.59, 1.79, 1.14, OCHRE),
                ear(0.83, 0.94, 0.66, SABLE),
                ear(1., 0.03, 0.04, SOOT),
            ],
            if self.low { 6 } else { 10 },
            |_, a, c| mix(c, IVORY, 0.68 * ease((-s * a.cos() - 0.44) / 0.48)),
        );
        self.twig(
            j,
            [
                (q(4.86, 43.41, 17.79), 0.08, MUSK),
                (q(7.44, 44.48, 17.), 0.61, 0x9d7460),
                (q(10.02, 45.67, 15.76), 0.041, SABLE),
            ],
            5,
        );
        // Deep orbital sockets with an outward-facing cornea and black
        // transverse pupil; only the tiny reflected sky point brightens.
        let center = q(4.12, 42.09, 22.26);
        let out = q(0.831, 0.185, 0.526).normalize();
        let radial = |offset: f32, w: f32, h: f32, c| Ring(center + out * offset, w, h, HEAD, c);
        self.loft(
            &[
                radial(-0.79, 2.31, 1.58, SABLE),
                radial(-0.22, 1.79, 1.21, BONE),
                radial(0.04, 1.37, 0.89, MUSK),
                radial(0.18, 1.16, 0.69, 0x281c18),
                radial(0.34, 0.88, 0.51, 0x66422a),
                radial(0.39, 0.69, 0.27, 0x100f0f),
                radial(0.41, 0.01, 0.01, 0x101113),
            ],
            n,
            |k, a, c| {
                if k == 1 && a.cos() < 0. {
                    mix(c, BONE, 0.8)
                } else {
                    c
                }
            },
        );
        let glint = center + out * 0.39 + vec3(0., 0.214, 0.);
        self.twig(
            HEAD,
            [(glint, 0.115, LIGHT), (glint + out * 0.07, 0.04, LIGHT)],
            5,
        );
        self.twig(
            HEAD,
            [
                (q(3.51, 41.93, 23.41), 0.27, MUSK),
                (q(3.26, 40.98, 24.11), 0.14, MUSK),
                (q(2.84, 39.52, 25.93), 0.02, SABLE),
            ],
            5,
        );
        self.twig(
            HEAD,
            [
                (q(3.04, 42.37, 23.87), 0.12, OCHRE),
                (q(3.92, 42.94, 22.44), 0.34, BONE),
                (q(4.29, 43.29, 21.54), 0.24, BONE),
                (q(4.51, 42.97, 20.14), 0.03, SABLE),
            ],
            if self.low { 4 } else { 7 },
        );
        if !self.low {
            self.twig(
                HEAD,
                [
                    (q(3.14, 41.37, 23.62), 0.13, OCHRE),
                    (q(4.01, 41.15, 22.78), 0.24, BONE),
                    (q(4.57, 41.39, 21.61), 0.21, BONE),
                    (q(4.86, 41.9, 20.52), 0.05, SABLE),
                ],
                6,
            );
            for k in 0..4 {
                let t = k as f32 * 0.11;
                self.twig(
                    HEAD,
                    [
                        (q(2.36 - t, 36.99 + t, 29.19), 0.046, IVORY),
                        (q(2.86 + t, 36.72 + t * 1.26, 29.6 + t), 0.013, BONE),
                    ],
                    3,
                );
            }
        }
        // Modulate the fleshy muzzle and the corner of the mouth.
        let socket = q(2.05, 38.03, 30.04);
        let normal = q(0.67, 0.08, 0.74);
        self.loft(
            &[
                Ring(socket - normal * 0.3, 0.91, 0.61, HEAD, MUSK),
                Ring(socket, 0.68, 0.47, HEAD, 0x302b29),
                Ring(socket + normal * 0.06, 0.54, 0.29, HEAD, 0x120f0f),
                Ring(socket + normal * 0.08, 0.02, 0.02, HEAD, 0x100f11),
            ],
            if self.low { 5 } else { 8 },
            flat,
        );
        self.twig(
            HEAD,
            [
                (q(0., 36.35, 29.73), 0.09, MUSK),
                (q(2.17, 36.33, 29.02), 0.109, SOOT),
                (q(2.7, 36.67, 27.36), 0.12, MUSK),
                (q(2.69, 37.39, 26.22), 0.04, SABLE),
            ],
            4,
        );
    }

    pub(super) fn ruff(&mut self, i: usize) {
        let s = if i == 0 { -1. } else { 1. };
        let q = |x, y, z| vec3(s * x, y, z);
        // A swept crest, a fan of overlapping throat locks and the
        // finer tips following the natural fall down each breast.
        for k in 0..if self.low { 13 } else { 28 } {
            let seed = (41 * k + i * 103) as u32;
            let f = super::super::hash(seed + 41);
            let t = super::super::hash(seed + 17);
            let shade = mix(MUSK, SABLE, 0.17 + 0.48 * f);
            let center = q(
                1.2 + 3.64 * f,
                23.91 + 12.81 * t,
                17.13 + 3.54 * t - 2.3 * f * f,
            );
            let tip = center + q(0.25 + f * 0.32, -5.75 + 1.91 * t - 1.7 * f, 0.46 + 0.73 * f);
            let ridge = center + q(0.41, -1.71, 0.37);
            let a = center + q(-1.24, 1.62, 0.17);
            let b = center + q(1.17, 1.91, -2.11);
            self.facet(MANE, [a, tip, ridge], shade);
            self.facet(MANE, [ridge, tip, b], mix(shade, SOOT, 0.38));
            self.facet(MANE, [ridge, b, a], MUSK);
            let base = q(0.21 + f * 2.41, 33.89 + 9.41 * t, 4.41 + 9.84 * t);
            let end = base + q(0.89, 0.94, -2.44 + 1.53 * f);
            self.facet(
                MANE,
                [
                    base + q(0., 1.12, 1.21),
                    base + q(0.7, 0.62, -0.71),
                    end,
                    base + q(1.11, -0.41, 1.61),
                ],
                shade,
            );
        }
        // A leather neckband with a narrow embossed edge; aged bronze
        // rings and a small seal give the herd guardian its identity.
        let band = |e: f32| {
            [
                q(0.03, 29.84 + e, 20.25),
                q(3.31, 31.44 + e, 19.62),
                q(5.53, 32.63 + e, 17.84),
                q(6.29, 34.06 + e, 13.18),
                q(5.12, 35.83 + e, 8.36),
                q(2.94, 36.42 + e, 6.63),
                q(0., 36.54 + e, 6.04),
            ]
        };
        self.twig(
            MANE,
            band(0.).map(|x| (x, 0.66, 0x48332b)),
            if self.low { 5 } else { 7 },
        );
        self.twig(
            MANE,
            band(0.51).map(|x| (x + q(0.28, 0., 0.24), 0.183, BRONZE)),
            4,
        );
        for at in [q(3.61, 31.48, 20.12), q(6.77, 33.73, 14.13)] {
            let out = vec3(at.x, 0., at.z - 13.).normalize();
            self.twig(
                MANE,
                [
                    (at, 0.59, BRONZE),
                    (at + out * 0.21, 0.48, RIM),
                    (at + out * 0.27, 0.07, BRONZE),
                ],
                6,
            );
        }
        if i == 0 {
            self.loft(
                &[
                    r(28.94, 20.1, 1.74, 2.18, MANE, BRONZE),
                    r(28.94, 20.82, 1.91, 2.47, MANE, BRONZE),
                    r(28.94, 21.11, 1.66, 2.24, MANE, RIM),
                    r(28.94, 21.29, 1.27, 1.86, MANE, PATINA),
                    r(28.94, 21.47, 0.002, 0.002, MANE, RIM),
                ],
                if self.low { 7 } else { 11 },
                flat,
            );
        }
    }
    pub(super) fn sinew(&mut self, i: usize) {
        let s = if i == 0 { -1. } else { 1. };
        let q = |x, y, z| vec3(s * x, y, z);
        let shoulder = LEG + i * 4;
        let hind = LEG + 8 + i * 4;
        let n = if self.low { 8 } else { 12 };
        // Scapular ridge and triceps taper into the elbow. The lifted
        // rump ends at the stifle, with a smaller hamstring behind.
        for (joint, points, shade) in [
            (
                shoulder,
                [
                    (3.8, 34.13, 6.41, 1.41, 2.56),
                    (5.43, 31.59, 7.72, 2.52, 4.02),
                    (6.13, 27.82, 9.31, 3.29, 4.93),
                    (6.45, 24.24, 8.63, 3.17, 4.43),
                    (6.12, 20.33, 6.1, 1.82, 2.79),
                    (5.22, 17.12, 4.56, 0.74, 0.86),
                ],
                MUSK,
            ),
            (
                hind,
                [
                    (2.9, 31.34, -10.72, 1.07, 1.56),
                    (4.61, 30.16, -11.44, 2.29, 3.56),
                    (5.14, 26.73, -11.42, 3.29, 5.19),
                    (5.39, 23.28, -10.03, 3.72, 5.05),
                    (5.39, 20.58, -8.31, 2.92, 3.48),
                    (4.61, 16.21, -5.78, 1.08, 1.16),
                ],
                OCHRE,
            ),
        ] {
            self.loft(
                &points.map(|(x, y, z, w, h)| Ring(q(x, y, z), w, h, joint, shade)),
                n,
                |k, a, c| {
                    mix(
                        c,
                        SABLE,
                        0.23 + 0.31 * a.sin() + 0.22 * (k as f32 * 1.4).cos(),
                    )
                },
            );
        }
        for k in 0..if self.low { 5 } else { 10 } {
            let f = k as f32;
            let z = -6.52 + f * 0.83;
            let y = 27.11 + 1.19 * (f * 2.).sin();
            let outer = (6.27 + 0.16 * (z + 6.)) * (1. - ((y - 24.3) / 8.28).powi(2)).sqrt();
            let p = q(outer + 0.14, y, z);
            let h = q(-0.081, 0.21, 0.09);
            let w = q(0., 0.11, 0.54);
            self.facet(SPINE, [p - h, p + w, p + h, p - w], mix(OCHRE, IVORY, 0.36));
        }
    }
}
