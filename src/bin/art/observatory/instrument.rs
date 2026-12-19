//! Carved meridian gate and sun-chasing instrument set into the mountain.
//! Nested meridian rings sit on a shared cross-shaft and an axle across
//! twin trunnions. They have real thickness, with no transparent billboards.
use super::*;

impl Court<'_> {
    pub(super) fn orrery(&mut self) {
        let x = SENTINEL.x;
        let hub = vec3(x, 105., 1236.);
        // Eleven risers lead to the observation terrace on the far bank. The
        // first riser starts beyond the world edge, not on a navigable tile.
        for j in 0..11 {
            let k = j as f32;
            let h = 2.72 * (k + 1.);
            let z = 1175. + 4.44 * k;
            let r = 106. - k * 3.35;
            let c = shade(LIMESTONE, 0.78 + hash(j + 47) * 0.22);
            self.ashlar
                .block(vec3(x, h * 0.5, z + 3.), vec3(2. * r, h, 6.), c);
            if !self.low {
                self.paver.block(
                    vec3(x, h - 0.27, z + 0.48),
                    vec3(2. * r + 0.63, 0.58, 1.76),
                    shade(LIMESTONE, 0.82),
                );
            }
        }
        self.paver
            .block(vec3(x, 14., 1252.), vec3(232., 28., 73.), SLATE);
        self.ashlar
            .block(vec3(x, 29., 1252.), vec3(238., 3., 74.), LIMESTONE);
        self.lime
            .block(vec3(x, 36., 1235.), vec3(56., 12., 34.), LIMESTONE);
        // Near banner towers, with side buttresses and copper sockets.
        for s in [-1., 1.] {
            let t = vec3(x + s * 107., 0., 1208.);
            self.tower(t, 46., 145.);
            self.bracket(vec3(t.x, 113., 1180.), 32., 14.);
            let support = vec3(x + s * 81., 0., 1236.);
            for (y, w, h, d, c) in [
                (35., 25., 11., 43., SLATE),
                (67., 18., 57., 27., LIMESTONE),
                (97., 27., 6., 31., SLATE),
                (104., 23., 9., 25., LIMESTONE),
            ] {
                self.ashlar.block(support + Vec3::Y * y, vec3(w, h, d), c);
            }
            self.metal.block(
                support + Vec3::Y * 105.,
                vec3(25., 6.5, 29.),
                shade(BRONZE, 0.73),
            );
            let axle = hub + Vec3::X * s * 78.;
            self.metal.block(axle, vec3(32., 4.2, 5.), BRONZE);
            // Broken aqueducts reach into the hillside at different heights.
            self.viaduct(t + vec3(0., 0., 54.), s);
        }

        let n = if self.low { 28 } else { 52 };
        let ring =
            |builder: &mut Builder, u: Vec3, v: Vec3, r: f32, width: f32, d: f32, c: Color| {
                let normal = u.cross(v).normalize();
                let at = |i: u32, r: f32, z: f32| {
                    let a = TAU * i as f32 / n as f32;
                    hub + (u * a.cos() + v * a.sin()) * r + normal * z
                };
                for i in 0..n {
                    let q = i + 1;
                    let front = shade(c, 0.76 + hash(i + 66) * 0.31);
                    for (a, z, b, y, tint) in [
                        (r, -d, r - width, -d, front),
                        (r, d, r - width, d, front),
                        (r, -d, r, d, shade(c, 0.74)),
                        (r - width, -d, r - width, d, shade(c, 0.61)),
                    ] {
                        builder.poly_marked(
                            &[at(i, a, z), at(q, a, z), at(q, b, y), at(i, b, y)],
                            tint,
                            COPPER,
                        );
                    }
                }
            };
        ring(self.metal, Vec3::X, Vec3::Y, 70., 7.2, 3.7, BRONZE);
        ring(
            self.metal,
            Vec3::X,
            vec3(0., 0.511, 0.86).normalize(),
            59.,
            3.8,
            1.6,
            PATINA,
        );
        ring(
            self.metal,
            vec3(0.40, 0., 0.9165).normalize(),
            Vec3::Y,
            53.,
            3.2,
            1.83,
            BRONZE,
        );
        let point = |i: f32, r: f32, z: f32| {
            let a = i * TAU / n as f32;
            hub + vec3(a.cos() * r, a.sin() * r, z)
        };
        for i in 0..n {
            let j = i as f32;
            if !self.low {
                // Back-bevel on the copper sight ring and the patinated
                // retaining flange shade differently as the player passes.
                self.metal.poly_marked(
                    &[
                        point(j, 69., -4.11),
                        point(j + 1., 69., -4.11),
                        point(j + 1., 71.12, -2.6),
                        point(j, 71.12, -2.6),
                    ],
                    shade(PATINA, 0.84),
                    COPPER,
                );
                if i % 4 == 0 {
                    self.metal.poly_marked(
                        &[
                            point(j - 0.51, 63., -3.78),
                            point(j, 58.43, -3.96),
                            point(j + 0.51, 63., -3.78),
                        ],
                        HONEY,
                        COPPER,
                    );
                }
            }
            let a = point(j, 64., -3.85);
            let b = point(j + 1., 64., -3.85);
            self.metal.poly_marked(
                &[a, b, point(j + 1., 65.3, -3.85), point(j, 65.3, -3.85)],
                HONEY,
                COPPER,
            );
            let tick = if i % 2 == 0 { 1.8 } else { 0.83 };
            self.metal.poly_marked(
                &[
                    point(j - 0.14, 69., -3.94),
                    point(j + 0.14, 69., -3.94),
                    point(j + 0.09, 68.5 - tick, -3.94),
                    point(j - 0.09, 68.5 - tick, -3.94),
                ],
                shade(HONEY, 1.08),
                COPPER,
            );
        }
        // A chased, dished sun mirror on a diagonal sighting vane. Facets
        // range from brown at the outer rolled edge to bright gold at centre.
        let arm = vec3(0.79, 0.613, 0.).normalize();
        let tangent = vec3(-arm.y, arm.x, 0.);
        for s in [-1., 1.] {
            let m = hub + arm * s * 69.;
            self.metal.poly_marked(
                &[
                    hub - tangent * 2.,
                    hub + tangent * 2.,
                    m + tangent * 1.4,
                    m - tangent * 1.4,
                ],
                HONEY,
                COPPER,
            );
        }
        for i in 0..n {
            let (a, b) = (i as f32, i as f32 + 1.);
            self.metal.poly_marked(
                &[
                    point(a, 17., -2.),
                    point(b, 17., -2.),
                    point(b, 14., -6.),
                    point(a, 14., -6.),
                ],
                PATINA,
                COPPER,
            );
            self.metal.poly_marked(
                &[point(a, 14., -6.), point(b, 14., -6.), hub - Vec3::Z * 11.],
                shade(HONEY, 0.84 + 0.18 * (TAU * a / n as f32).sin()),
                COPPER,
            );
            if i % 2 == 0 {
                self.metal.poly_marked(
                    &[
                        point(a - 0.62, 16., -2.4),
                        point(a + 0.62, 16., -2.4),
                        point(a, if i % 4 == 0 { 25. } else { 20. }, -1.),
                    ],
                    BRONZE,
                    COPPER,
                );
            }
        }
    }

    fn viaduct(&mut self, p: Vec3, s: f32) {
        let point = |x, y, z| p + vec3(x * s, y, z);
        let bays = if s < 0. { 3 } else { 4 };
        let n = if self.low { 6 } else { 10 };
        // Close the underside of the viaduct at the toe of the range. Each
        // pier extends into this irregular ledge below the playable terrain.
        let ledge = |i: u32, row: u32| {
            let t = i as f32 / (bays * 4) as f32;
            let u = t * (bays as f32 * 68. + 53.) - 25.;
            let cap = 14. + hash(i * 81 + 5) * 15. + t * 9.;
            let j = hash(i * 41 + 7);
            match row {
                0 => point(u, -11., -78. - j * 8.),
                1 => point(u, cap * 0.5, -60. - j * 13.),
                2 => point(u, cap, -27. - j * 16.),
                _ => point(u, cap * 0.34, 31.),
            }
        };
        for j in 0..bays * 4 {
            for r in 0..3 {
                let [a, b, c, d] = [
                    ledge(j, r),
                    ledge(j + 1, r),
                    ledge(j + 1, r + 1),
                    ledge(j, r + 1),
                ];
                let col = shade(
                    Color::new(0.47, 0.46, 0.38, 1.),
                    0.88 + hash(j * 58 + r) * 0.47,
                );
                self.ashlar.poly_marked(&[a, b, c], col, -34.);
                self.ashlar.poly_marked(&[c, d, a], shade(col, 1.09), -34.);
            }
        }
        for j in 0..bays {
            let start = j as f32 * 68.;
            let h = if s < 0. {
                66. - j as f32 * 4.5
            } else {
                82. - j as f32 * 2.1
            };
            self.paver.block(
                point(start, h * 0.5 - 18., 0.),
                vec3(14., h + 36., 24.),
                shade(LIMESTONE, 0.81),
            );
            self.ashlar
                .block(point(start + 34., h - 3., 0.), vec3(69., 6., 25.), SLATE);
            let arch = |i: u32, d: f32, z: f32| {
                let t = PI * i as f32 / n as f32;
                point(
                    start + 34. + t.cos() * (27. + d),
                    h - 32. + (21. + d) * t.sin(),
                    z,
                )
            };
            for i in 0..n {
                let (a, b) = (arch(i, 0., -11.), arch(i + 1, 0., -11.));
                let (l, r) = (arch(i, 5., -11.), arch(i + 1, 5., -11.));
                let up = |v: Vec3| vec3(v.x, h - 5., v.z);
                self.ashlar
                    .poly(&[a, b, r, l], shade(LIMESTONE, 0.73 + hash(i + 19) * 0.26));
                self.lime.poly(&[l, r, up(r), up(l)], LIMESTONE);
                self.lime
                    .poly(&[a, b, arch(i + 1, 0., 11.), arch(i, 0., 11.)], SLATE);
            }
            if !self.low {
                for k in 0..6 {
                    let u = start + 3.4 + k as f32 * 11.2;
                    self.ashlar
                        .block(point(u, h + 3.2, 0.), vec3(4., 6.6, 8.), LIMESTONE);
                }
                self.lime.block(
                    point(start + 34., h + 6.6, 0.),
                    vec3(69., 2.5, 7.),
                    LIMESTONE,
                );
            }
        }
        self.tower(
            point(bays as f32 * 68., 0., 0.),
            42.,
            if s < 0. { 111. } else { 140. },
        );
    }
}
