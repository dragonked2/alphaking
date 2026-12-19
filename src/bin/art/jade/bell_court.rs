//! Hand-authored opening landmark. Exterior walls, the recessed shrine
//! doors and the belfry floor and roof are real meshes, not an image plate.
use super::*;

const WEATHERED_FLAGSTONE: f32 = -74.;

const CEDAR: Color = Color::new(0.57, 0.30, 0.20, 1.);
const CHAR: Color = Color::new(0.34, 0.25, 0.19, 1.);
const TILE: Color = Color::new(0.57, 0.63, 0.65, 1.);
const GRANITE: Color = Color::new(0.78, 0.76, 0.67, 1.);
const BRONZE: Color = Color::new(0.69, 0.56, 0.37, 1.);
const PATINA: Color = Color::new(0.40, 0.52, 0.46, 1.);

impl District<'_> {
    pub(super) fn bell_hall(&mut self) {
        let (x, z, width, depth) = BUILDINGS[0];
        let f = Face {
            origin: vec3(x, 0., z + depth * 0.5),
            across: Vec3::X,
            out: Vec3::Z,
        };
        f.beam(self.brick, [0., 3.9, -52.], [194., 7.8, 106.], GRANITE);
        f.beam(
            self.brick,
            [0., 8.5, -51.5],
            [195., 1.5, 108.],
            shade(GRANITE, 1.05),
        );
        self.dressed_steps(f, 88.);

        // Three bays: a recessed wooden center and two pale stone wings
        // with vertical screens. A deep coffered porch joins the bays.
        f.beam(self.lime, [0., 34.5, -65.], [189., 51., 78.], CHALK);
        let rear = f.shifted(0., 0., -25.9);
        for side in [-1., 1.] {
            for u in [39., 75., 90.] {
                self.bell_pier(f, u * side, 9.2, 54.);
            }
            let wing = rear.shifted(side * 65., 0., 0.32);
            self.shutter(wing, 37., 31., 28.);
            wing.beam(self.wood, [0., 15.5, 0.7], [36., 8., 1.3], CHAR);
            f.beam(
                self.brick,
                [side * 92.4, 12.1, -13.],
                [5.8, 6., 25.5],
                GRANITE,
            );
            f.beam(self.wood, [side * 92.4, 33.5, -13.], [4., 39.6, 2.7], CEDAR);
            let lamp = f.at(side * 51.8, 41.5, 1.8);
            self.shrine_light(lamp);
            f.beam(self.wood, [side * 51.8, 52.2, 1.8], [0.63, 8.8, 0.63], CHAR);
        }
        self.bell_doors(rear);
        // Bind the depth of the portico into the same header and eave.
        f.beam(self.wood, [0., 55., -11.9], [190., 3.5, 29.6], CHAR);
        for i in -8..=8 {
            let u = i as f32 * 10.7;
            f.beam(self.wood, [u, 56.4, -0.3], [2.35, 2.7, 19.8], CEDAR);
        }
        f.beam(self.wood, [0., 58.5, 2.6], [193.8, 4.5, 5.7], CHAR);
        f.panel(self.trim, 0., 57.4, 5.54, 183., 0.38, shade(BRONZE, 0.86));
        self.bell_nameplate(f);
        self.bell_roof(
            vec3(x, 64., z - 2.),
            width + 30.,
            depth + 31.,
            24.5,
            35.,
            7.5,
            false,
        );

        // A genuine open belfry: visible through either face, with a bell
        // suspended from a beam instead of a medallion painted on a wall.
        let tower = Face {
            origin: vec3(x, 0., z + 19.),
            ..f
        };
        tower.beam(self.wood, [0., 88., -21.], [119., 4.6, 58.], CEDAR);
        tower.beam(self.wood, [0., 90.9, -21.], [109., 1.1, 49.], CHAR);
        for side in [-1., 1.] {
            for d in [-49., 0.] {
                for x in [29., 52.] {
                    tower.beam(self.wood, [side * x, 105., d], [4.4, 29., 4.5], CEDAR);
                }
                tower.beam(self.wood, [side * 40.5, 94., d], [22., 1.8, 2.4], CHAR);
                for j in 0..if self.low { 3 } else { 6 } {
                    let u = side * (31.2 + j as f32 * if self.low { 7.2 } else { 3.6 });
                    tower.beam(self.wood, [u, 102.5, d], [1.02, 16.0, 1.27], CHAR);
                }
            }
        }
        tower.beam(self.wood, [0., 116.2, -25.], [121., 4., 55.8], CHAR);
        tower.beam(self.wood, [0., 112.6, -23.], [67., 3.1, 13.5], CEDAR);
        tower.beam(self.wood, [0., 109.8, -17.], [2.0, 5.4, 2.0], CHAR);
        self.bell_model(tower.at(0., 94., -17.));
        self.bell_roof(vec3(x, 119., z - 4.), 143., 70., 29.1, 29., 8.5, true);
    }

    fn bell_pier(&mut self, f: Face, x: f32, base: f32, top: f32) {
        f.beam(self.brick, [x, base + 1.1, 0.], [9., 2.2, 8.2], GRANITE);
        f.beam(
            self.brick,
            [x, base + 3., 0.],
            [7.6, 1.6, 6.9],
            shade(GRANITE, 0.84),
        );
        let n = if self.low { 6 } else { 10 };
        let p = |i: usize, y: f32, r: f32| {
            let t = i as f32 * TAU / n as f32;
            f.at(x + r * t.cos(), y, 0.86 * t.sin() * r)
        };
        for i in 0..n {
            self.wood.poly(
                &[
                    p(i, base + 3.8, 3.1),
                    p(i + 1, base + 3.8, 3.1),
                    p(i + 1, top, 2.48),
                    p(i, top, 2.48),
                ],
                CEDAR,
            );
        }
        f.beam(self.wood, [x, top - 0.7, 0.], [7., 3.1, 7.4], CHAR);
    }

    fn shutter(&mut self, f: Face, y: f32, width: f32, height: f32) {
        f.panel(self.wood, 0., y, 0.5, width + 2.5, height + 2.4, CHAR);
        f.panel(
            self.lime,
            0.,
            y,
            0.72,
            width,
            height,
            Color::new(0.65, 0.55, 0.41, 1.),
        );
        let n = if self.low { 6 } else { 11 };
        for i in 0..n {
            let x = (-0.46 + 0.92 * i as f32 / (n - 1) as f32) * width;
            f.panel(self.wood, x, y, 0.91, 0.78, height, CHAR);
        }
        for dy in [-0.32, 0.22] {
            f.panel(self.wood, 0., y + dy * height, 0.96, width, 1.18, CEDAR);
        }
    }

    fn bell_doors(&mut self, f: Face) {
        f.panel(self.wood, 0., 29., 0.54, 78., 41., CHAR);
        for side in [-1., 1.] {
            let x = 19.1 * side;
            f.panel(self.wood, x, 30., 0.83, 36.8, 39.6, shade(CEDAR, 0.77));
            for i in 0..if self.low { 4 } else { 8 } {
                f.panel(
                    self.wood,
                    x + (i as f32 - (if self.low { 1.5 } else { 3.5 }))
                        * if self.low { 7.9 } else { 4.2 },
                    30.,
                    0.94,
                    0.31,
                    37.,
                    CHAR,
                );
            }
            for y in [17., 27., 41.] {
                f.panel(self.trim, x, y, 1.20, 34.8, 1.05, shade(BRONZE, 0.71));
                for u in [-13., 0., 13.] {
                    f.panel(self.trim, x + u, y, 1.24, 0.80, 1.55, BRONZE);
                }
            }
            let grab = f.at(side * 3.25, 25., 1.49);
            for i in 0..if self.low { 6 } else { 13 } {
                let n = if self.low { 6. } else { 13. };
                let p = |j: u32, r| {
                    let a = j as f32 * TAU / n;
                    grab + vec3(a.sin() * r, a.cos() * r, 0.)
                };
                self.trim.poly_marked(
                    &[p(i, 1.30), p(i + 1, 1.30), p(i + 1, 0.91), p(i, 0.91)],
                    BRONZE,
                    -27.,
                );
            }
        }
    }

    fn bell_nameplate(&mut self, f: Face) {
        let y = 49.;
        f.beam(self.wood, [0., y, 2.1], [41., 7.4, 1.5], CHAR);
        f.panel(
            self.trim,
            0.,
            y,
            2.93,
            38.7,
            5.6,
            Color::new(0.17, 0.22, 0.18, 1.),
        );
        for e in [-1., 1.] {
            f.panel(self.trim, 0., y + e * 2.55, 3.04, 37., 0.20, BRONZE);
        }
        // Abstract cast-bell mark and cut horizontal stems; not invented script.
        for k in [-1., 1.] {
            let a = f.at(k * 3.6, y - 1.4, 3.07);
            self.trim.poly_marked(
                &[
                    a,
                    f.at(k * 2., y + 1.25, 3.07),
                    f.at(k * 1.33, y + 1.25, 3.07),
                    f.at(k * 2.5, y - 1.4, 3.07),
                ],
                BRONZE,
                -27.,
            );
            for (x, w) in [(8.4, 3.6), (12.9, 2.2), (16., 1.2)] {
                f.panel(self.trim, k * x, y, 3.05, w, 0.42, BRONZE);
            }
        }
        f.panel(self.trim, 0., y - 1.40, 3.08, 7.2, 0.48, BRONZE);
    }

    fn bell_model(&mut self, p: Vec3) {
        let n = if self.low { 9 } else { 20 };
        let rings = [
            (13.85, 0.),
            (13.90, 1.0),
            (12.00, 2.4),
            (10.25, 4.9),
            (9.18, 7.3),
            (8.75, 10.3),
            (7.70, 12.2),
            (6.15, 13.6),
        ];
        let position = |i: usize, (r, y): (f32, f32)| {
            let a = i as f32 * TAU / n as f32;
            p + vec3(r * a.cos(), y, r * a.sin())
        };
        for (row, pair) in rings.windows(2).enumerate() {
            for i in 0..n {
                let c = if row == 0 || row == 5 {
                    BRONZE
                } else {
                    Color::new(0.49, 0.53, 0.42, 1.)
                };
                self.trim.poly_marked(
                    &[
                        position(i, pair[0]),
                        position(i, pair[1]),
                        position(i + 1, pair[1]),
                        position(i + 1, pair[0]),
                    ],
                    shade(c, 0.87 + 0.24 * hash((i + row * 31) as u32)),
                    -27.,
                );
            }
        }
        // Dark inner lip and clapper hardware have actual depth silhouettes.
        for i in 0..n {
            self.trim.poly(
                &[
                    position(i, (11.8, 0.13)),
                    position(i + 1, (11.8, 0.13)),
                    position(i + 1, (13.85, 0.)),
                    position(i, (13.85, 0.)),
                ],
                CHAR,
            );
        }
        self.wood
            .block(p + Vec3::Y * 1.28, vec3(2.05, 5.2, 2.05), CHAR);
        self.trim
            .block(p + Vec3::Y * 12.55, vec3(2.75, 3.6, 2.65), BRONZE);
    }

    fn bell_roof(
        &mut self,
        origin: Vec3,
        width: f32,
        depth: f32,
        rise: f32,
        hip: f32,
        kick: f32,
        top: bool,
    ) {
        let hx = width * 0.5;
        let hz = depth * 0.5;
        let sections = if self.low { 9 } else { 18 };
        let courses: &[f32] = if self.low {
            &[0., 0.26, 0.57, 1.]
        } else {
            &[0., 0.13, 0.29, 0.49, 0.72, 1.]
        };
        // Corners match the hip cheeks exactly. The eave lift is concave,
        // controlled smoothly into the ridge, and built with true thickness.
        let point = |u: f32, t: f32, side: f32| {
            origin
                + vec3(
                    u * (hx - hip * t),
                    rise * (t * t * 0.57 + t * 0.43) + kick * u.abs().powi(5) * (1. - t).powi(2),
                    side * hz * (1. - t),
                )
        };
        for side in [-1., 1.] {
            for j in 0..sections {
                let l = 2. * j as f32 / sections as f32 - 1.;
                let r = 2. * (j + 1) as f32 / sections as f32 - 1.;
                let tone = 0.84 + 0.19 * hash((j + if top { 51 } else { 12 }) as u32);
                for (i, ts) in courses.windows(2).enumerate() {
                    let t = ts[0];
                    let s = ts[1];
                    self.roof.poly(
                        &[
                            point(l, t, side),
                            point(r, t, side),
                            point(r, s, side),
                            point(l, s, side),
                        ],
                        shade(TILE, tone + 0.07 * s),
                    );
                    if !self.low && i < 3 {
                        let up = Vec3::Y * 0.12;
                        self.roof.poly(
                            &[
                                point(l, t, side) + up,
                                point(r, t, side) + up,
                                point(r, t + 0.012, side) + up,
                                point(l, t + 0.012, side) + up,
                            ],
                            shade(TILE, 0.69),
                        );
                    }
                }
                let a = point(l, 0., side);
                let b = point(r, 0., side);
                let skirt = Vec3::Y * 3.1;
                let inset = vec3(0., -3.7, -side * 13.);
                self.roof
                    .poly(&[a, b, b - skirt, a - skirt], shade(TILE, 0.83));
                self.wood
                    .poly(&[a - skirt, b - skirt, b + inset, a + inset], CHAR);
                self.trim.poly(
                    &[
                        a - skirt,
                        b - skirt,
                        b - skirt - Vec3::Y * 0.49,
                        a - skirt - Vec3::Y * 0.49,
                    ],
                    shade(BRONZE, 0.92),
                );
            }
        }
        for side in [-1., 1.] {
            for p in courses.windows(2) {
                let (t, s) = (p[0], p[1]);
                self.roof.poly(
                    &[
                        point(side, t, -1.),
                        point(side, t, 1.),
                        point(side, s, 1.),
                        point(side, s, -1.),
                    ],
                    shade(TILE, 0.87 + 0.08 * t),
                );
            }
        }
        self.roof.block(
            origin + Vec3::Y * (rise + 1.35),
            vec3(2. * (hx - hip) + 7., 2.7, 3.9),
            shade(TILE, 0.76),
        );
        for k in [-1., 1.] {
            let finial = origin + vec3(k * (hx - hip + 2.8), rise + 1.1, 0.);
            self.trim.poly_marked(
                &[
                    finial - Vec3::Z * 1.5,
                    finial + Vec3::Z * 1.5,
                    finial + vec3(k * 5.8, 3.5, 0.86),
                    finial + vec3(k * 5.8, 3.5, -0.86),
                ],
                PATINA,
                -27.,
            );
        }
    }

    pub(super) fn processional_stone(&mut self) {
        // One walkable processional surface: wide staggered granite flags
        // between two drainage channels. The faces and bevels use the
        // existing masonry batch; nothing here creates collision.
        let stone = Color::new(0.76, 0.77, 0.72, 1.);
        let border = Color::new(0.50, 0.57, 0.55, 1.);
        let rows = [
            (619., 637.),
            (637., 656.),
            (656., 674.),
            (674., 694.),
            (694., 712.),
            (712., 730.),
            (730., 747.),
        ];
        for (row, (a, b)) in rows.into_iter().enumerate() {
            let half = [42., 50., 54., 56., 57., 50., 42.][row];
            let n = if self.low { 4 } else { 5 };
            let pitch = half * 2. / n as f32;
            let x = |j| {
                if j == 0 {
                    480. - half
                } else if j == n {
                    480. + half
                } else {
                    480. - half
                        + pitch * (j as f32 + (row % 2) as f32 * 0.32)
                        + (hash((row * 73 + j * 13) as u32) - 0.5) * 2.7
                }
            };
            for j in 0..n {
                let l = x(j) + 0.43;
                let r = x(j + 1) - 0.43;
                let front = a + 0.49;
                let back = b - 0.50;
                let y = 0.84 + hash((row * 73 + j * 13 + 934) as u32) * 0.046;
                let tint = shade(stone, 0.87 + 0.20 * hash((row * 21 + j * 6 + 93) as u32));
                let p = |x, y, z| vec3(x, y, z);
                self.brick.poly_marked(
                    &[
                        p(l + 0.9, y, front + 0.67),
                        p(l + 0.65, y, back - 0.48),
                        p(r - 0.83, y, back - 0.64),
                        p(r - 0.56, y, front + 0.49),
                    ],
                    tint,
                    WEATHERED_FLAGSTONE,
                );
                self.brick.poly_marked(
                    &[
                        p(l + 0.5, 0.50, front),
                        p(l + 0.9, y, front + 0.67),
                        p(r - 0.56, y, front + 0.49),
                        p(r - 0.38, 0.50, front),
                    ],
                    shade(tint, 0.75),
                    WEATHERED_FLAGSTONE,
                );
            }
            for side in [-1., 1.] {
                let x = 480. + side * (half + 2.9);
                self.brick.rect(x - 2.5, a, 0.84, 5., b - a, border);
                self.brick
                    .rect(x - 0.41, a, 0.87, 0.82, b - a, shade(border, 0.47));
                // Copper grates in the paired channels are set flush.
                if row == 2 || row == 5 {
                    for j in 0..4 {
                        self.brick.rect(
                            x - 1.62,
                            a + 6. + j as f32 * 1.51,
                            0.89,
                            3.24,
                            0.61,
                            shade(BRONZE, 0.60),
                        );
                    }
                }
            }
        }
        // Alternating pale granite and aged bronze in the bell seal.
        // Segments are broad enough to read from the default camera.
        let center = vec3(480., 0.959, 680.);
        let count = if self.low { 10 } else { 14 };
        let p = |j, r| {
            let t = j as f32 * TAU / count as f32;
            center + vec3(t.sin() * r, 0., t.cos() * r)
        };
        for j in 0..count {
            for (outer, inner, tint, mat) in [
                (21.8, 19.1, shade(border, 0.75), WEATHERED_FLAGSTONE),
                (19.1, 17.1, shade(stone, 1.08), WEATHERED_FLAGSTONE),
                (17.1, 16.25, shade(BRONZE, 0.95), -27.),
            ] {
                self.brick.poly_marked(
                    &[p(j, outer), p(j + 1, outer), p(j + 1, inner), p(j, inner)],
                    tint,
                    mat,
                );
            }
        }
        let gem = |x, z| center + vec3(x, 0., z);
        let contour = [
            (0., -14.),
            (-3., -3.),
            (-13.4, 0.),
            (-3., 2.75),
            (0., 12.),
            (3., 2.75),
            (13.4, 0.),
            (3., -3.),
        ];
        for j in 0..contour.len() {
            let (ax, az) = contour[j];
            let (bx, bz) = contour[(j + 1) % contour.len()];
            self.brick.poly_marked(
                &[center, gem(ax, az), gem(bx, bz)],
                shade(BRONZE, if j < 4 { 0.90 } else { 0.76 }),
                -27.,
            );
        }
    }
}
