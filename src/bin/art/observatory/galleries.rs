//! Blind arcades: solid, recessed bays rather than doorways that pretend to
//! be walkable. They reuse the same two rectangles as movement and camera.
use super::*;

impl Court<'_> {
    pub(super) fn arcade(&mut self, bounds: (f32, f32, f32, f32, f32)) {
        let (x0, z0, x1, z1, roof) = bounds;
        let width = x1 - x0;
        let depth = z1 - z0;
        let x = (x0 + x1) * 0.5;
        let z = (z0 + z1) * 0.5;
        let sign = if x < SENTINEL.x { 1. } else { -1. };
        let at = |u: f32, y: f32, d: f32| vec3(x + sign * (width * 0.5 - d), y, z0 + u);
        let axis = Vec3::X * sign;
        let h = roof - 21.;
        let bay = (depth - 32.) / 3.;
        // Full-width footings, thin drip courses and a bronze-lined parapet.
        for (y, w, high, c) in [
            (2., width, 4., SLATE),
            (6., width - 1.5, 4., LIMESTONE),
            (9., width, 2., LIMESTONE),
            (h - 7., width - 4., 6., SLATE),
            (h - 2.4, width - 1., 3.2, LIMESTONE),
            (h, width, 1.72, SLATE),
        ] {
            self.paver
                .block(vec3(x, y, z), vec3(w - 0.32, high, depth - 0.32), c);
        }
        self.lime.block(
            vec3(x - sign * 1.75, 33., z),
            vec3(width - 11., 48., depth - 13.),
            shade(SLATE, 1.3),
        );
        for j in 0..=3 {
            let mid = 16. + j as f32 * bay;
            self.ashlar.block(
                at(mid, 26., 5.2),
                vec3(8.2, 33., 7.6),
                shade(LIMESTONE, 0.87),
            );
            self.paver
                .block(at(mid, 40., 5.2), vec3(9.4, 3.6, 10.), LIMESTONE);
            if j == 3 {
                continue;
            }
            // Shadowed arched reveals. Keystone, haunch and soffit have
            // different projection planes, not a single decal on a wall.
            let center = mid + bay * 0.5;
            let n = if self.low { 7 } else { 13 };
            let arch = |i: u32, offset: f32, d: f32| {
                let t = PI * (i as f32 / n as f32);
                at(
                    center + (bay * 0.5 - 3.78 + offset) * t.cos(),
                    41. + (12.2 + offset) * t.sin(),
                    d,
                )
            };
            for k in 0..n {
                let a = arch(k, 0., 1.26);
                let b = arch(k + 1, 0., 1.26);
                let p = arch(k, 3.78, 1.26);
                let q = arch(k + 1, 3.78, 1.26);
                self.ashlar.poly(
                    &[a, b, q, p],
                    shade(LIMESTONE, 0.72 + hash(34 * j + k) * 0.28),
                );
                self.paver.poly(
                    &[a, b, arch(k + 1, 0., 8.), arch(k, 0., 8.)],
                    shade(SLATE, 0.66),
                );
                let above = |v: Vec3| vec3(v.x, 58.2, v.z);
                self.lime.poly(&[p, q, above(q), above(p)], LIMESTONE);
            }
            // Recessed louvres mark the chambers holding the water clock.
            let base = at(center, 0., 6.99);
            for t in 0..if self.low { 4 } else { 8 } {
                let u = t as f32 * if self.low { 6. } else { 3. };
                let p = base + Vec3::Y * (14. + u);
                let v = Vec3::Z * 12.;
                let out = axis * 1.47 + Vec3::Y * 1.74;
                self.metal.poly_marked(
                    &[p - v, p + v, p + v + out, p - v + out],
                    shade(PATINA, 0.71 + hash(401 + t) * 0.48),
                    DARK,
                );
            }
            if !self.low {
                for s in [-1., 1.] {
                    let m = base + Vec3::Z * s * 11.7;
                    self.metal
                        .block(m + Vec3::Y * 26., vec3(2.5, 29., 1.2), shade(BRONZE, 0.59));
                }
            }
        }
        for p in [z0 + 13.5, z1 - 13.5] {
            let origin = vec3(x, 0., p);
            self.tower(origin, width - 0.42, roof);
        }
        // Recess the west-facing old moon screen into the 3.75-unit
        // reveal between arcade plinth and back wall, never onto the lane.
        if x < SENTINEL.x {
            self.moon_screen(x0, z0 + depth * 0.5);
        }
        // The two first pennants attach here; wind simulation is separate.
        self.bracket(vec3(x, 68., z0 - 2.), 23., 6.);
        // Inlaid plinth and soft foot contact in the ambient-only preset.
        for side in [-1., 1.] {
            let a = vec3(x + side * width * 0.49, 0.83, z0);
            let b = a + Vec3::Z * depth;
            let d = Vec3::X * side * 13.;
            self.metal
                .poly(&[a, b, b + d, a + d], Color::new(0.045, 0.038, 0.021, 0.69));
            let count = self.metal.vertices.len();
            for v in &mut self.metal.vertices[count - 2..] {
                v.color[3] = 0;
            }
        }
    }

    // Single burnt-bronze tracery screen in the western service wall.
    // The masonry ring projects in front of the bars and actually frames
    // the back panel from the sparring court, even at a shallow angle.
    fn moon_screen(&mut self, edge: f32, mid: f32) {
        let pos = |z: f32, y: f32, d: f32| vec3(edge + d, y, mid + z);
        for s in [-1., 1.] {
            for z in [25.7, 48.0] {
                self.ashlar
                    .block(pos(z * s, 32., 2.), vec3(2.85, 44., 3.68), LIMESTONE);
                self.paver
                    .block(pos(z * s, 12., 1.91), vec3(3.22, 4.2, 5.47), SLATE);
                self.ashlar
                    .block(pos(z * s, 51., 2.04), vec3(3.6, 4.5, 5.47), LIMESTONE);
            }
            let panel = |u, v| pos(s * u, v, 3.23);
            self.metal.poly_marked(
                &[
                    panel(27., 15.),
                    panel(47., 15.),
                    panel(47., 50.),
                    panel(27., 50.),
                ],
                shade(PATINA, 0.64),
                DARK,
            );
            for k in 0..if self.low { 3 } else { 6 } {
                let u = 28. + (k as f32 + 0.5) * if self.low { 6. } else { 3. };
                let rib = |v, h| pos((u + v) * s, h, 1.86);
                self.metal.poly_marked(
                    &[
                        rib(-0.44, 15.),
                        rib(0.44, 15.),
                        rib(0.44, 50.),
                        rib(-0.44, 50.),
                    ],
                    BRONZE,
                    COPPER,
                );
            }
            for y in [19., 45.] {
                self.paver
                    .block(pos(s * 37., y, 2.2), vec3(2.57, 1.6, 20.), LIMESTONE);
            }
        }
        let n = if self.low { 24 } else { 32 };
        let circle = |i: usize, r: f32, d: f32| {
            let t = i as f32 * TAU / n as f32;
            pos(r * t.cos(), 32. + r * t.sin(), d)
        };
        let turn = |i: usize| TAU * (i as f32) / n as f32;
        for i in 0..n {
            let a = circle(i, 17., 0.62);
            let b = circle(i + 1, 17., 0.62);
            self.ashlar.poly(
                &[a, b, circle(i + 1, 20.5, 0.62), circle(i, 20.5, 0.62)],
                shade(LIMESTONE, 0.72 + 0.34 * hash(i as u32 + 84)),
            );
            self.metal.poly_marked(
                &[a, b, circle(i + 1, 17., 3.05), circle(i, 17., 3.05)],
                BRONZE,
                COPPER,
            );
            self.lime.poly(
                &[
                    circle(i, 17., 3.04),
                    circle(i + 1, 17., 3.04),
                    pos(0., 32., 3.04),
                ],
                shade(HONEY, 1.08),
            );
            if !self.low {
                self.metal.poly_marked(
                    &[
                        circle(i, 16.83, 1.),
                        circle(i + 1, 16.83, 1.),
                        circle(i + 1, 15.69, 1.),
                        circle(i, 15.69, 1.),
                    ],
                    shade(BRONZE, 0.91),
                    COPPER,
                );
            }
            // A second off-centre arc cuts a crescent from the sun.
            if i < n / 2 {
                let inset = |k: usize| pos(-8. * turn(k).sin(), 32. + 16.8 * turn(k).cos(), 2.01);
                let rim = |k: usize| pos(-16.8 * turn(k).sin(), 32. + 16.8 * turn(k).cos(), 2.01);
                let arc = [inset(i), inset(i + 1), rim(i + 1), rim(i)];
                let section = if i == 0 {
                    &arc[..3]
                } else if i + 1 == n / 2 {
                    self.metal
                        .poly_marked(&[arc[0], arc[1], arc[3]], PATINA, DARK);
                    continue;
                } else {
                    &arc[..]
                };
                self.metal.poly_marked(section, PATINA, DARK);
            }
        }
        for k in -3..=3 {
            let z = k as f32 * 4.3;
            let h = (17. * 17. - z * z).sqrt();
            let slat = |a, b| pos(z + a, 32. + h * b, 2.52);
            self.metal.poly(
                &[
                    slat(-0.41, -1.),
                    slat(-0.41, 1.),
                    slat(0.41, 1.),
                    slat(0.41, -1.),
                ],
                shade(IRON, 0.86),
            );
        }
    }

    pub(super) fn bracket(&mut self, p: Vec3, w: f32, d: f32) {
        self.metal.block(p, vec3(w, 1.54, 1.7), BRONZE);
        for s in [-1., 1.] {
            self.metal.block(
                p + vec3(s * w * 0.35, 0., d * 0.5),
                vec3(1.12, 1.37, d),
                IRON,
            );
        }
    }

    /// Battered octagonal section with a real projecting cornice. The stepped
    /// throat and pyramidal cap keep a legible silhouette on Low.
    pub(super) fn tower(&mut self, p: Vec3, w: f32, h: f32) {
        let r = w * 0.5;
        let rim = |i: u32, t: f32, v: f32| {
            let (x, z) = [
                (-0.68, -1.),
                (0.68, -1.),
                (1., -0.68),
                (1., 0.68),
                (0.68, 1.),
                (-0.68, 1.),
                (-1., 0.68),
                (-1., -0.68),
            ][i as usize % 8];
            p + vec3(r * x * t, h * v, r * z * t)
        };
        for i in 0..8 {
            // Pierce the lantern deck with separate, vertical bronze staves.
            if !self.low {
                for r in [0.12, 0.48, 0.85] {
                    let slat = |u: f32, y: f32| rim(i, 0.688, y).lerp(rim(i + 1, 0.688, y), u);
                    self.metal.poly_marked(
                        &[
                            slat(r, 0.766),
                            slat(r + 0.074, 0.766),
                            slat(r + 0.074, 0.893),
                            slat(r, 0.893),
                        ],
                        shade(BRONZE, 0.86),
                        COPPER,
                    );
                }
            }
            let mut a = 0.;
            let mut t = 1.;
            for (b, u, light) in [
                (0.10, 1., 0.63),
                (0.14, 0.81, 1.),
                (0.68, 0.73, 0.80),
                (0.72, 0.91, 0.96),
                (0.76, 0.91, 0.63),
                (0.77, 0.68, 1.),
                (0.89, 0.67, 0.58),
                (0.91, 0.96, 0.65),
                (0.93, 0.96, 0.88),
                (1., 0.12, 0.41),
            ] {
                let q = [
                    rim(i, t, a),
                    rim(i + 1, t, a),
                    rim(i + 1, u, b),
                    rim(i, u, b),
                ];
                let c = shade(LIMESTONE, light * (0.76 + hash(131 + i) * 0.29));
                if b == 1. {
                    self.ashlar.poly(&q, PATINA);
                } else if b == 0.89 {
                    self.lime.poly(&q, SLATE);
                } else {
                    self.paver.poly(&q, c);
                }
                if !self.low && b == 0.68 {
                    // Narrow alternating joints around the tower shaft.
                    for k in 1..6 {
                        let s = k as f32 / 6.;
                        let rad = t + (u - t) * s + 0.006;
                        let y = a + (b - a) * s;
                        self.ashlar.poly(
                            &[
                                rim(i, rad, y),
                                rim(i + 1, rad, y),
                                rim(i + 1, rad, y + 0.0045),
                                rim(i, rad, y + 0.0045),
                            ],
                            SLATE,
                        );
                    }
                }
                a = b;
                t = u;
            }
            self.metal.poly_marked(
                &[rim(i, t, a), rim(i + 1, t, a), p + Vec3::Y * h],
                BRONZE,
                COPPER,
            );
        }
    }
}
