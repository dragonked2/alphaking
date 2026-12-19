//! The posthouse's west wall is on the player's path, not a distant backdrop.
//! All relief sits inside the existing stone footing, up to the overhanging eaves.
use super::*;

impl District<'_> {
    pub(super) fn post_return(&mut self, f: Face, w: f32, d: f32) {
        // The last arch originally ended in midair. Close its return into
        // the party wall and bridge the gallery to the recessed shopfront.
        let side = Face {
            origin: f.at(w * 0.5, 0., 0.),
            across: -f.out,
            out: f.across,
        };
        let e = side.shifted(0., 0., 0.21);
        self.vine(e);
        e.beam(
            self.lime,
            [9., 35.5, -2.43],
            [18.3, 55., 4.7],
            shade(CHALK, 0.78),
        );
        e.beam(
            self.brick,
            [9., 13., 0.37],
            [19., 10., 1.23],
            shade(SAND, 0.77),
        );
        for z in [1.4, 17.1, 54., d - 1.5] {
            e.beam(self.wood, [z, 40., 1.1], [2., 46., 2.1], STAIN);
        }
        // Some shutters stand half open. Each slat returns at a slight angle
        // to the glass; the deepest shadows come from the recessed lattice.
        for (bay, side, depth) in [(-2., 1., 3.4), (1., -1., 2.), (2., 1., 4.1)] {
            let frame = f.shifted(23. * bay + 8.66 * side, 70., 6.74);
            let shutter = |t: f32, y: f32| frame.at(-side * t * 7.1, y, t * depth);
            let n = if self.low { 4 } else { 8 };
            for i in 0..n {
                let a = i as f32 / n as f32;
                let b = (i + 1) as f32 / n as f32;
                let c = shade(OAK, 0.71 + hash(i + 73) * 0.3);
                self.wood.poly(
                    &[
                        shutter(a, 0.),
                        shutter(b, 0.),
                        shutter(b, 22.),
                        shutter(a, 22.),
                    ],
                    c,
                );
            }
            for y in [2., 18.7] {
                let d = f.out * 0.24;
                self.wood.poly(
                    &[
                        shutter(0., y) + d,
                        shutter(1., y) + d,
                        shutter(1., y + 1.43) + d,
                        shutter(0., y + 1.43) + d,
                    ],
                    STAIN,
                );
            }
        }
        // Soffit and shade below the projecting second floor.
        self.wood.poly(
            &[
                f.at(-w / 2., 62., -18.),
                f.at(w / 2., 62., -18.),
                f.at(w / 2., 62., 0.),
                f.at(-w / 2., 62., 0.),
            ],
            shade(OAK, 0.46),
        );
        for i in 0..=3 {
            let u = (i as f32 - 1.5) * (w - 7.) / 3.;
            let q = f.shifted(u, 0., 0.);
            let edge = i == 0 || i == 3;
            // Wedge-cut limestone veneers follow the running mortar lines,
            // retaining the same narrow pier on the inside of the arch.
            for row in 0..5 {
                let g = q.shifted(0., 12. + row as f32 * 4.85, 0.);
                let seed = 47 * i + row * 71;
                let r = 3.27 + hash(seed) * 0.16;
                let c = shade(SAND, 0.51 + 0.115 * hash(seed + 9) + row as f32 * 0.021);
                let face = 0.63 + hash(seed + 4) * 0.24;
                let chip = 0.15 + 0.52 * hash(seed + 33);
                self.lime.poly(
                    &[
                        g.at(-r, 0.07, face),
                        g.at(r - chip, 0.09, face),
                        g.at(r, chip + 0.07, face),
                        g.at(r, 4.68, face),
                        g.at(-r + chip, 4.73, face),
                        g.at(-r, 4.73 - chip, face),
                    ],
                    c,
                );
                if !self.low {
                    self.lime.poly(
                        &[
                            g.at(-r, 4.7, face),
                            g.at(r, 4.7, face),
                            g.at(r, 4.83, 0.41),
                            g.at(-r, 4.83, 0.41),
                        ],
                        shade(c, 1.19),
                    );
                }
                for s in [-1., 1.] {
                    if edge && s * u > 0. {
                        continue;
                    }
                    self.lime.poly(
                        &[
                            g.at(s * r, 0.1, face),
                            g.at(s * r, 4.7, face),
                            g.at(s * r, 4.7, -6.42),
                            g.at(s * r, 0.1, -6.42),
                        ],
                        shade(c, 0.68),
                    );
                }
            }
            // Dark corbels visibly transfer the gallery overhang to each pier.
            let a = q.at(0., 56., 0.79);
            let b = q.at(0., 63.7, 6.35);
            let h = Vec3::Y * 2.43;
            for s in [-1., 1.] {
                let v = q.across * s * 1.22;
                self.wood.poly(&[a + v, b + v, b + h + v, a + h + v], OAK);
            }
            let v = q.across * 1.22;
            self.wood.poly(&[a - v, a + v, b + v, b - v], STAIN);
            q.beam(self.wood, [0., 63.7, 4.1], [3.54, 2.5, 7.5], OAK);
        }
        // A cool splash line around the exposed wall and steep streaks under
        // the timber joint. The anchored panels follow the actual plaster.
        let finish = e.shifted(0., 0., -0.04);
        for (start, end) in [(0., 18.), (18., 54.), (54., d)] {
            let columns = if self.low { 4 } else { 9 };
            for i in 0..columns {
                let edge = |j: u32, top: bool| {
                    let u = start + (end - start) * (j as f32 / columns as f32);
                    let p = hash(318 + 39 * j + start as u32);
                    let v = if top { 64. } else { 45.5 - 14.5 * p };
                    finish.at(u, v, 0.24)
                };
                self.trim.poly(
                    &[
                        edge(i, false),
                        edge(i + 1, false),
                        edge(i + 1, true),
                        edge(i, true),
                    ],
                    Color::new(0.12, 0.10, 0.075, 0.77),
                );
                let n = self.trim.vertices.len();
                for v in &mut self.trim.vertices[n - 4..n - 2] {
                    v.color[3] = 0;
                }
            }
        }
        for i in 0..9 {
            let left = i as f32 * 2.;
            let dy = 18. + hash(i + 32) * 14.;
            let p = |u: f32, y: f32| e.at(u, y, 0.25);
            self.trim.poly(
                &[
                    p(left, 18.),
                    p(left + 2., 18.),
                    p(left + 2., 18. + hash(i + 33) * 14.),
                    p(left, dy),
                ],
                Color::new(0.21, 0.22, 0.13, 0.70),
            );
            let n = self.trim.vertices.len();
            for v in &mut self.trim.vertices[n - 2..] {
                v.color[3] = 0;
            }
        }
    }
}

impl District<'_> {
    // A vine trained up the one sunlit return. Stems stay under the projecting
    // sill; paired leaflets follow each stem instead of facing the camera.
    fn vine(&mut self, f: Face) {
        // Root the vine in a salt-glazed planter on the stone footing.
        market::jar(
            self.trim,
            f.at(9.8, 0.69, 5.33),
            3.13,
            6.51,
            Color::new(0.31, 0.205, 0.13, 1.),
            self.low,
        );
        let stalk = |t: f32| {
            f.at(
                7.7 + 1.8 * (t * 17.).sin() + 2.1 * (t * 7.).cos(),
                6.05 + 56.1 * t,
                3.16 + 2.17 * (1. - t * 5.).max(0.) + 0.55 * (t * 11.).sin(),
            )
        };
        let arm = |j: u32, t: f32| {
            let v = j as f32 / 6.;
            let anchor = stalk(v * 0.71 + 0.21);
            let side = if j % 2 == 0 { -1. } else { 1. };
            anchor
                + f.across * (t * side * (4.6 + hash(j + 55) * 4.4 + 9. * v))
                + Vec3::Y * (3.1 * (3.9 * t).sin() + t * hash(j + 19) * 5.)
                + f.out * (1.25 * t + (8.9 * t).sin() * 0.39)
        };
        for i in 0..17 {
            let (a, b) = (stalk(i as f32 / 17.), stalk((i + 1) as f32 / 17.));
            let w = f.across * (0.59 - i as f32 * 0.026);
            self.wood.poly(&[a - w, a + w, b + w, b - w], STAIN);
        }
        for j in 0..7 {
            let steps = if self.low { 4 } else { 6 };
            let mut p = arm(j, 0.);
            for i in 1..=steps {
                let q = arm(j, i as f32 / steps as f32);
                let w = Vec3::Y * (0.2 - i as f32 * 0.02);
                self.wood.poly(&[p - w, p + w, q + w, q - w], OAK);
                for k in 0..if self.low { 5 } else { 7 } {
                    let seed = j * 347 + i * 71 + k * 23;
                    let ang = hash(seed) * TAU;
                    let root = p.lerp(q, hash(seed + 7));
                    let side = f.across * ang.cos() + Vec3::Y * ang.sin();
                    let outer = f.out * (hash(seed + 3) * 1.18);
                    let dir = side * (1.57 + hash(seed + 11) * 2.23) - Vec3::Y * 0.73 + outer;
                    let m = root + dir * 0.38 + Vec3::Y * 0.62;
                    let r = (Vec3::Y * ang.cos() - f.across * ang.sin())
                        * (0.37 + hash(seed + 4) * 0.64);
                    let c = shade(
                        Color::new(0.24, 0.322, 0.14, 1.),
                        0.57 + hash(seed + 9) * 0.77,
                    );
                    self.trim.poly(&[root, m + r, root + dir, m - r], c);
                    let last = self.trim.vertices.len();
                    self.trim.vertices[last - 2].color = shade(c, 1.27).into();
                    self.trim.vertices[last - 4].color = shade(c, 0.58).into();
                }
                p = q;
            }
        }
    }
}

impl District<'_> {
    /// Paved loading aisle under the sandstone barrel arcade. Each bay drains
    /// to its front joints, with coarse granite on the cart line and less worn
    /// brick along the recessed entrance. The rise stays within the floor skin.
    pub(super) fn post_arcade_floor(&mut self, f: Face, w: f32) {
        let n = if self.low { 8 } else { 12 };
        for row in 0..4u32 {
            let z0 = -17.8 + row as f32 * 4.41;
            let z1 = z0 + 4.36;
            let border = |i: u32| {
                let end = w * 0.5 - 1.1;
                if i == 0 {
                    -end
                } else if i == n {
                    end
                } else {
                    -end + (w - 2.2) / n as f32
                        * (i as f32
                            + (row % 2) as f32 * 0.37
                            + (hash(i * 31 + row * 27) - 0.5) * 0.39)
                }
            };
            for j in 0..n {
                let l = border(j) + 0.10;
                let r = border(j + 1) - 0.09;
                let k = j * 291 + row * 33;
                let (tone, tint) = if row == 0 || row == 3 {
                    (0.57, shade(SAND, 0.89))
                } else {
                    (0.69, SLATE)
                };
                let c = shade(tint, tone + hash(k) * 0.21);
                // Build atop the shell's stone plinth (crest at 8.25).
                let y = 8.42;
                self.brick.poly(
                    &[
                        f.at(l, y, z0 + 0.11),
                        f.at(r - 0.61, y, z0 + 0.04),
                        f.at(r, y, z0 + 0.63),
                        f.at(r - 0.10, y, z1 - 0.03),
                        f.at(l + 0.12, y, z1),
                    ],
                    c,
                );
            }
        }
    }
}

impl District<'_> {
    pub(super) fn post_oriel(&mut self, f: Face, w: f32) {
        let red = Color::new(0.49, 0.30, 0.23, 1.);
        let ironwood = Color::new(0.43, 0.33, 0.26, 1.);
        // Set back the infill, stand heavy posts proud, and join the two
        // visible end walls. Upper overhang never extends over the road.
        f.beam(self.lime, [0., 81., -8.], [w, 30., 21.], shade(CHALK, 0.81));
        f.beam(self.wood, [0., 65., -6.7], [w + 5., 3.2, 29.4], ironwood);
        for y in [70.1, 92.4] {
            f.beam(self.wood, [0., y, 4.36], [w + 3., 2.63, 6.34], OAK);
        }
        for i in -2..=2 {
            let u = i as f32 * 23.;
            let bay = f.shifted(u, 0., 3.);
            self.window(bay.shifted(0., 82., 0.), 18.3, 17.7, i == 0 || i == 2);
            // Grain is on the existing wood texture, not baked onto glass.
            bay.panel(self.wood, 0., 73.24, 2.86, 19.6, 2.02, ironwood);
            let at = |x, y| bay.at(x, y, 2.99);
            for k in -1..=1 {
                let t = k as f32 * 5.2;
                self.wood.poly(
                    &[
                        at(t - 0.93, 72.24),
                        at(t + 0.32, 72.24),
                        at(t + 1.03, 74.25),
                        at(t - 0.32, 74.25),
                    ],
                    red,
                );
            }
            // Small cast shoe under the projecting lintel rather than bright
            // gilded decoration; the center bay carries the guild's insignia.
            self.trim.poly_marked(
                &[
                    at(-1.6, 93.8),
                    at(1.6, 93.8),
                    at(1.4, 95.89),
                    at(-1.4, 95.89),
                ],
                if i == 0 {
                    shade(BRASS, 0.97)
                } else {
                    shade(MALACHITE, 0.88)
                },
                -29.,
            );
        }
        for i in 0..6 {
            let u = (i as f32 - 2.5) * 23.;
            let post = f.shifted(u, 0., 6.3);
            post.beam(self.wood, [0., 82., 0.], [3.9, 29.0, 3.05], red);
            post.beam(self.wood, [0., 67.78, -0.2], [5.7, 2.45, 4.], OAK);
            post.beam(self.wood, [0., 94.13, -0.93], [6.8, 2.57, 6.8], ironwood);
        }
        for sign in [-1., 1.] {
            let q = f.shifted(sign * (w * 0.5 - 1.42), 0., 0.);
            q.beam(self.wood, [0., 81., -6.], [2.8, 29., 25.], ironwood);
            // Pair of small lantern alcoves on the returns stay inboard of
            // the camera blocker and above character clearances.
            q.beam(
                self.brick,
                [0., 77., 5.4],
                [4.6, 3.4, 3.5],
                shade(SAND, 0.69),
            );
        }
    }
}
