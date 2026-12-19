//! The stonecutters' lane: physical construction layers for the first street.
//! Each face emits only surfaces exposed to the lane. No new texture bindings,
//! changes to the camera, or walkable obstacles.
use super::super::works::beam;
use super::*;
const LICHEN: Color = Color::new(0.52, 0.54, 0.37, 1.);
const IRON: Color = Color::new(0.28, 0.245, 0.20, 1.);
const TILE: Color = Color::new(0.77, 0.69, 0.57, 1.);
const CANVAS: Color = Color::new(0.55, 0.34, 0.21, 1.);
const MORTAR: Color = Color::new(0.38, 0.36, 0.32, 1.);

/// A staggered course with irregularly broken corners, narrow joints and
/// a projecting dressed edge. Mortar backs every joint even on Low.
fn course(
    b: &mut Builder,
    f: Face,
    width: f32,
    h: f32,
    span: f32,
    seed: u32,
    tint: Color,
    low: bool,
) {
    let n = (width / span).ceil() as u32;
    let w = width / n as f32;
    f.panel(b, 0., h * 0.5, 0., width, h, MORTAR);
    let mut left = -width * 0.5;
    for i in 0..n {
        let k = seed + 71 * i;
        let right = if i + 1 == n {
            width * 0.5
        } else {
            (i + 1) as f32 * w - width * 0.5 + (hash(k) - 0.5) * w * 0.58
        };
        let rise = h - 0.06 - hash(k + 1) * 0.19;
        let d = 0.21 + hash(k + 2) * 0.27;
        let c = shade(tint, 0.80 + hash(k + 3) * 0.28);
        let x = left + 0.061;
        let r = right - 0.11;
        let a = f.at(x, 0.03, d);
        let z = f.at(r, 0.092, d);
        let bevel = 0.12 + hash(k + 4) * 0.29;
        let l = f.at(x + bevel, rise - bevel, d);
        let q = f.at(r - bevel * 0.3, rise - bevel * 0.7, d);
        b.poly(&[a, z, q, l], c);
        if !low || h > 4. {
            b.poly(
                &[l, q, f.at(r - 0.2, rise, -0.035), f.at(x, rise, -0.035)],
                shade(c, 1.11),
            );
        }
        left = right;
    }
}

/// Receive damp and lime ageing at the actual masonry line; irregular wash
/// ends in a per-vertex fade, not an opaque corrective rectangle.
fn patina(b: &mut Builder, f: Face, w: f32, h: f32, seed: u32, colour: Color) {
    let n = (w / 7.).ceil() as u32;
    let end = |i: u32, t: f32| {
        let u = w * (i as f32 / n as f32 - 0.5);
        f.at(u, (0.37 + hash(seed + i * 37) * 0.68) * t * h, 0.097)
    };
    for j in 0..n {
        b.poly(
            &[end(j, 0.), end(j + 1, 0.), end(j + 1, 1.), end(j, 1.)],
            colour,
        );
        let n = b.vertices.len();
        b.vertices[n - 1].color[3] = 0;
        b.vertices[n - 2].color[3] = 0;
    }
}

impl District<'_> {
    pub(super) fn weathered_footings(&mut self, index: usize, f: Face, porch: f32, height: f32) {
        let (_, _, w, d) = BUILDINGS[index];
        let seed = index as u32 * 311 + 42;
        // The threshold has a finer stone joint than the rest of the apron.
        for row in 0..2 {
            course(
                self.brick,
                f.shifted(0., 0.64 + row as f32 * 3.07, 1.59),
                w + 3.5,
                3.04,
                if row == 0 { 14.6 } else { 12.4 },
                seed + row * 19,
                SAND,
                self.low,
            );
        }
        let rear = f.shifted(0., 8.23, -porch);
        patina(
            self.trim,
            rear,
            w,
            17.,
            seed,
            Color::new(0.18, 0.14, 0.07, 0.53),
        );
        patina(
            self.trim,
            rear.shifted(0., height - 3., 0.),
            w,
            -19.,
            seed + 101,
            Color::new(0.08, 0.06, 0.04, 0.60),
        );
        // Exposed east return wall of the caravan house is close to the
        // camera, and the inn's return looks directly into this lane.
        if index == 3 {
            return;
        }
        let side = Face {
            origin: f.at(w * 0.5 * f.across.x, 0., -(d + porch) * 0.5),
            across: -Vec3::Z,
            out: Vec3::X,
        };
        for row in 0..2 {
            course(
                self.brick,
                side.shifted(0., 8.18 + row as f32 * 3.89, 1.56),
                d - porch,
                3.85,
                if row == 0 { 10.6 } else { 13.1 },
                seed + row * 71,
                shade(SAND, 0.80),
                self.low,
            );
        }
        patina(
            self.trim,
            side.shifted(0., 16., 0.),
            d - porch,
            16.,
            seed,
            Color::new(0.23, 0.18, 0.085, 0.61),
        );
        patina(
            self.trim,
            side.shifted(0., height - 3., 0.),
            d - porch,
            -16.,
            seed + 55,
            Color::new(0.12, 0.095, 0.073, 0.43),
        );
        if index == 2 {
            // Projecting eyebrow over the pharmacy shutters. Layered timber
            // sockets, sloping fired tile and an open valley at the drip edge.
            let a = side.shifted(0., 49., 0.);
            for u in [-27., -8.5, 8.5, 27.] {
                beam(self.wood, a.at(u, -6., 0.), a.at(u, -2., 6.3), 1.6, OAK);
                a.beam(self.wood, [u, -1.5, 3.4], [1.74, 1.79, 7.2], STAIN);
            }
            a.beam(self.wood, [0., -2.1, 6.8], [65., 1.93, 2.36], OAK);
            for j in 0..17 {
                let x = 4. * j as f32 - 34.;
                let l = a.at(x, 2.5, 0.);
                let z = a.at(x, -1.6, 8.2);
                let e = a.across * 3.94;
                let c = shade(SLATE, 0.85 + hash(j * 41) * 0.30);
                self.roof.poly(&[l, z, z + e, l + e], c);
                self.roof.poly(
                    &[z, z + e, z + e - Vec3::Y * 0.93, z - Vec3::Y * 0.93],
                    shade(c, 0.68),
                );
            }
            for u in [-30., 0., 30.] {
                side.beam(self.wood, [u, 32.2, 1.13], [2.21, 32.4, 2.54], OAK);
                side.beam(self.wood, [u, 55., 1.4], [2.21, 13.5, 2.57], STAIN);
            }
            side.beam(self.wood, [0., 59.1, 1.49], [d - porch, 2.9, 3.03], STAIN);
            // Flaking render reveals the embedded courses below.
            for (x, y, run) in [
                (-6.2, 19.7, 7.6),
                (1.4, 19.4, 6.4),
                (-5., 23.34, 6.),
                (2., 16.4, 15.4),
                (-23., 16.4, 8.4),
            ] {
                let q = side.shifted(x, y, 0.18);
                q.panel(self.brick, 0., 1.34, 0., run, 2.9, shade(TILE, 0.82));
                self.lime.poly(
                    &[
                        q.at(-run * 0.51, 3.2, 0.084),
                        q.at(run * 0.5, 2.9, 0.11),
                        q.at(run * 0.1, -0.31, 0.08),
                    ],
                    shade(CHALK, 0.76),
                );
            }
        }
    }
    pub(super) fn terrace(&mut self, f: Face, w: f32, d: f32) {
        // Set up three overlapping bark-dyed sheets. Knit edges follow the
        // same sag profile between the rails; the foreground panel is rolled.
        let n = if self.low { 4 } else { 6 };
        let at = |i: u32, v: f32, j: u32| {
            let t = i as f32 / n as f32;
            f.at(
                (t - 0.5) * 57.,
                88.25 + 0.32 * (j as f32) - 1.12 * (t * PI).sin() - 0.31 * (v * PI).sin(),
                -5.3 - j as f32 * 15.7 - 16.2 * v,
            )
        };
        for j in 0..3 {
            let cloth = if j == 1 { shade(CANVAS, 0.83) } else { CANVAS };
            for i in 0..n {
                let mut v = 0.;
                for v1 in [0.12, 0.17, 0.67, 0.94, 1.] {
                    self.trim.poly_marked(
                        &[at(i, v, j), at(i + 1, v, j), at(i + 1, v1, j), at(i, v1, j)],
                        if v == 0.12 || v == 0.94 {
                            PARCHMENT
                        } else {
                            shade(cloth, 0.92 + hash(i + 243 * j) * 0.14)
                        },
                        -5.,
                    );
                    v = v1;
                }
            }
            let a = at(0, 0., j);
            let z = at(0, 1., j);
            let down = Vec3::Y * (4.6 + hash(j + 9) * 5.);
            self.trim
                .poly_marked(&[a, z, z - down * 0.83, a - down], shade(cloth, 0.86), -5.);
            self.trim.poly_marked(
                &[
                    a - down * 0.84,
                    z - down * 0.68,
                    z - down * 0.73,
                    a - down * 0.89,
                ],
                PARCHMENT,
                -5.,
            );
        }
        let top = 70.02;
        for s in [-1., 1.] {
            let p = f.shifted(0., top + 6.5, d * (s - 1.) * 0.5);
            p.beam(
                self.brick,
                [0., 0.85, 0.],
                [w + 3., 1.8, 4.9],
                shade(SAND, 0.79),
            );
            let q = f.shifted((w * 0.5 - 1.42) * s, top + 6.5, -d * 0.5);
            q.beam(
                self.brick,
                [0., 0.86, 0.],
                [4.9, 1.85, d - 2.],
                shade(SAND, 0.76),
            );
            for end in [0., -d] {
                f.beam(
                    self.brick,
                    [(w * 0.5 - 1.55) * s, 74.5, end],
                    [6.8, 10.5, 6.51],
                    shade(TILE, 0.81),
                );
                f.beam(
                    self.brick,
                    [(w * 0.5 - 1.55) * s, 80.3, end],
                    [7.8, 1.5, 7.31],
                    SAND,
                );
            }
        }
        // Storage cisterns in glazed stoneware along the open return. Low
        // omits one vessel only; each vessel still has a lip and hollow mouth.
        for (i, (x, z, r, h)) in [
            (-39., -17., 7., 13.6),
            (-38., -31., 6.2, 11.),
            (-40., -46., 5.1, 9.7),
            (2., -64., 6.7, 12.5),
        ]
        .into_iter()
        .enumerate()
        {
            if self.low && i == 2 {
                continue;
            }
            let p = f.at(x, top, z);
            let c = [MALACHITE, TILE, SLATE, TERRA][i];
            let n = if self.low { 6 } else { 9 };
            let radius = |i: u32, t: f32| {
                let a = i as f32 * TAU / n as f32;
                vec3(a.cos() * r * t, 0., a.sin() * r * t)
            };
            let profile: &[(f32, f32)] = if self.low {
                &[
                    (0., 0.63),
                    (0.50, 1.),
                    (0.84, 0.56),
                    (0.96, 0.62),
                    (1., 0.5),
                ]
            } else {
                &[
                    (0., 0.56),
                    (0.18, 0.82),
                    (0.53, 1.),
                    (0.86, 0.56),
                    (0.97, 0.67),
                    (1., 0.52),
                ]
            };
            for j in 0..n {
                for row in profile.windows(2) {
                    let (y0, r0) = row[0];
                    let (y1, r1) = row[1];
                    let a = p + Vec3::Y * (h * y0);
                    let z = p + Vec3::Y * (h * y1);
                    self.trim.poly_marked(
                        &[
                            a + radius(j, r0),
                            z + radius(j, r1),
                            z + radius(j + 1, r1),
                            a + radius(j + 1, r0),
                        ],
                        if y0 == 0.86 || y0 >= 0.92 {
                            shade(TILE, 0.75)
                        } else {
                            shade(c, 0.72 + y0 * 0.25 + hash(j * 43) * 0.12)
                        },
                        -30.,
                    );
                }
                let o = p + Vec3::Y * (h * 0.993);
                self.trim
                    .poly(&[o, o + radius(j, 0.57), o + radius(j + 1, 0.57)], DEEP);
                let d = p + Vec3::Y * 0.28;
                self.trim.poly(
                    &[d, d + radius(j, 0.83), d + radius(j + 1, 0.83)],
                    Color::new(0.06, 0.045, 0.04, 0.58),
                );
            }
        }
        // An eaved mat shades the drying shelves even on clients without shadow maps.
        self.trim.rect(
            f.origin.x - 27.,
            f.origin.z + 6.,
            70.26,
            54.,
            49.,
            Color::new(0.10, 0.072, 0.035, 0.47),
        );
    }
}

impl District<'_> {
    pub(super) fn dressed_steps(&mut self, f: Face, width: f32) {
        // Slate undercourse projects under limestone treads. Each tread has
        // a polished worn lip, a broken bevel, and a darker vertical riser.
        for j in 0..3 {
            let t = j as f32;
            let half = (width + 4. - t) * 0.5;
            let p = f.shifted(0., 0.62 + 2.34 * t, 7.98 - 3.4 * t);
            let count = (width / 13.) as i32;
            let border = |i: i32| {
                if i == 0 || i == count {
                    half * (if i == 0 { -1. } else { 1. })
                } else {
                    -half
                        + (2. * half / count as f32)
                            * (i as f32 + hash(j * 17 + i as u32) * 0.36 - 0.18)
                }
            };
            for i in 0..count {
                let a = border(i) + 0.06;
                let z = border(i + 1) - 0.07;
                let c = shade(SAND, 0.9 + hash(j * 34 + i as u32) * 0.18);
                let y = 2.47 + hash(j * 7 + i as u32) * 0.138;
                let b = p.at(a, 0., 0.);
                let e = p.at(z, 0., 0.);
                let l = p.at(a, y - 0.39, 0.);
                let r = p.at(z, y - 0.34, 0.);
                let l1 = p.at(a + 0.15, y, -0.44);
                let r1 = p.at(z - 0.04, y, -0.38);
                self.brick.poly(&[b, e, r, l], shade(c, 0.71));
                self.brick.poly(&[l, r, r1, l1], shade(c, 1.08));
                self.brick
                    .poly(&[l1, r1, p.at(z, y, -3.8), p.at(a, y, -3.8)], c);
                if i == 0 || i + 1 == count {
                    let v = if i == 0 { a } else { z };
                    self.brick.poly(
                        &[
                            p.at(v, 0., 0.),
                            p.at(v, y - 0.2, 0.),
                            p.at(v, y, -3.8),
                            p.at(v, 0., -3.8),
                        ],
                        shade(c, 0.77),
                    );
                }
            }
        }
    }

    /// Cantilevered timber gallery, corbel ends and scalloped copper gutter
    /// in front of the second-storey lattice lights, drawn as actual layers.
    pub(super) fn raised_gallery(&mut self, ground: Face, upper: Face) {
        let g = upper.shifted(0., 88.8, 0.);
        g.beam(self.wood, [0., 0., 5.], [136., 3.1, 12.], STAIN);
        for v in [1.5, 9.] {
            g.beam(self.wood, [0., v, 10.], [137., 1.52, 2.14], OAK);
            g.panel(self.trim, 0., v, 11.23, 135., 0.44, BRASS);
        }
        for i in -5..=5i32 {
            let x = 12. * i as f32;
            g.beam(self.wood, [x, 5.4, 9.8], [1.94, 10.6, 2.25], TERRA);
            if i % 2 != 0 {
                g.beam(self.wood, [x, -1.1, 6.], [4.1, 3.01, 16.8], OAK);
                g.panel(self.trim, x, -1., 14.58, 2.91, 1.75, shade(MALACHITE, 1.24));
                g.beam(self.wood, [x, 10.6, 9.84], [2.94, 1., 3.25], OAK);
            }
            if i < 5 {
                let x = x + 6.;
                for s in [-1., 1.] {
                    let a = g.at(x, 2., 9.57);
                    let b = g.at(x + s * 4.92, 5.5, 9.57);
                    let c = g.at(x, 9., 9.57);
                    self.wood
                        .poly(&[a, b, b - s * g.across * 1.74, a + Vec3::Y * 1.33], TERRA);
                    self.wood
                        .poly(&[c, b, b - s * g.across * 1.74, c - Vec3::Y * 1.33], TERRA);
                }
            }
        }
        // Oxidised gutter pieces run into the end shoes, near the eaves.
        let half = if self.low { 5 } else { 8 };
        let edge = |i: i32, dy: f32, d: f32| {
            let s = i as f32 / half as f32;
            ground.at(s * 106.6, 64.38 + 5.4 * s.abs().powi(5) + dy, 12.48 + d)
        };
        for i in -half..half {
            let tone = shade(MALACHITE, 0.88 + hash((i + 37) as u32) * 0.44);
            for ((hy, hz), (ly, lz)) in [
                ((0.48, -0.76), (-1.26, 0.62)),
                ((-1.26, 0.62), (-0.55, 1.93)),
                ((-0.55, 1.93), (0.91, 2.21)),
            ] {
                self.trim.poly_marked(
                    &[
                        edge(i, hy, hz),
                        edge(i + 1, hy, hz),
                        edge(i + 1, ly, lz),
                        edge(i, ly, lz),
                    ],
                    tone,
                    -29.,
                );
            }
            if i % 2 == 0 {
                let a = edge(i, -0.62, 2.12);
                let b = edge(i, 1.02, 2.34);
                self.trim.poly_marked(
                    &[a, a + g.across * 0.72, b + g.across * 0.72, b],
                    IRON,
                    -29.,
                );
            }
        }
        for s in [-1., 1.] {
            // The downspout runs back into a post inside the solid footprint.
            let post = ground.shifted(s * 92.4, 0., 2.99);
            beam(
                self.trim,
                post.at(0., 64.97, 10.87),
                post.at(0., 58., 0.),
                1.74,
                shade(MALACHITE, 0.82),
            );
            post.beam(
                self.trim,
                [0., 33., 0.],
                [1.7, 51., 1.66],
                shade(MALACHITE, 0.77),
            );
            for y in [12., 27., 44., 56.] {
                post.beam(self.trim, [0., y, -1.6], [2.38, 0.84, 5.54], IRON);
            }
        }
        // Darker damp stains occur only on the worn stone under the spout.
        for s in [-1., 1.] {
            let f = ground.shifted(s * 91., 0.85, 2.3);
            patina(
                self.trim,
                f,
                8.42,
                4.9,
                74,
                Color::new(LICHEN.r * 0.4, LICHEN.g * 0.4, LICHEN.b * 0.4, 0.51),
            );
        }
    }
}

impl District<'_> {
    // Hipped oiled-paper lanterns with dark bamboo ribs, beaded lower frame
    // and a silk knot. Ribs are bands in the profile, not overlapping planes.
    pub(super) fn shrine_light(&mut self, at: Vec3) {
        let steps = if self.low { 6 } else { 10 };
        let red = Color::new(0.73, 0.335, 0.172, 1.);
        let gold = Color::new(0.78, 0.55, 0.28, 1.);
        let rim = |j: u32, y: f32, r: f32| {
            let a = TAU * j as f32 / steps as f32;
            at + vec3(a.cos() * r * 0.84, y, a.sin() * r * 0.84)
        };
        let rows: &[(f32, f32, Color, f32)] = if self.low {
            &[
                (-0.42, 2.7, IRON, -29.),
                (0.46, 3.25, BRASS, -27.),
                (0.73, 3.56, shade(red, 0.74), -36.),
                (2.6, 4.66, red, -36.),
                (8.6, 4.78, red, -36.),
                (11.4, 4.16, shade(red, 0.81), -36.),
                (12.7, 3.04, BRASS, -27.),
                (13.5, 3.36, IRON, -29.),
                (14., 1.26, IRON, -29.),
            ]
        } else {
            &[
                (-0.42, 2.7, IRON, -29.),
                (0.46, 3.25, BRASS, -27.),
                (0.73, 3.56, shade(red, 0.74), -36.),
                (2.21, 4.63, gold, -27.),
                (2.52, 4.66, red, -36.),
                (5.4, 4.84, shade(red, 1.03), -36.),
                (8.7, 4.78, red, -36.),
                (10.53, 4.57, gold, -27.),
                (10.83, 4.52, shade(red, 0.82), -36.),
                (12.7, 3.04, BRASS, -27.),
                (13.5, 3.36, IRON, -29.),
                (14., 1.26, IRON, -29.),
            ]
        };
        for i in 0..steps {
            for row in rows.windows(2) {
                let (y, r, c, mat) = row[0];
                let (h, w, _, _) = row[1];
                self.trim.poly_marked(
                    &[
                        rim(i, y, r),
                        rim(i, h, w),
                        rim(i + 1, h, w),
                        rim(i + 1, y, r),
                    ],
                    shade(c, 0.90 + hash(i + 58) * 0.14),
                    mat,
                );
            }
            self.trim.poly_marked(
                &[
                    rim(i, -0.42, 2.7),
                    at - Vec3::Y * 1.22,
                    rim(i + 1, -0.42, 2.7),
                ],
                BRASS,
                -27.,
            );
            if !self.low && i % 2 == 0 {
                let l = rim(i, 0., 0.);
                let u = rim(i, 0., 0.14) - l;
                for (y, h) in [(2.5, 6.4), (6.4, 10.86)] {
                    let r = |t: f32| if t == 6.4 { 5.05 } else { 4.84 };
                    let a = rim(i, y, r(y)) + u;
                    let b = rim(i, h, r(h)) + u;
                    let v = vec3(u.z, 0., -u.x) * 1.43;
                    self.trim.poly(&[a, b, b + v, a + v], shade(TERRA, 0.53));
                }
            }
        }
        self.trim
            .block(at - Vec3::Y * 1.54, vec3(0.95, 1.61, 0.95), gold);
        for j in 0..if self.low { 3 } else { 7 } {
            let a = at - Vec3::Y * 2.04;
            let tip = a + vec3(
                (hash(j + 424) - 0.5) * 1.81,
                -3.66 - hash(j) * 2.35,
                (hash(j + 981) - 0.5) * 1.67,
            );
            self.trim.poly_marked(
                &[
                    a - Vec3::X * 0.15,
                    a + Vec3::X * 0.21,
                    tip + Vec3::X * 0.23,
                    tip - Vec3::X * 0.24,
                ],
                shade(TERRA, 0.61 + hash(j + 451) * 0.22),
                -5.,
            );
        }
    }
}
