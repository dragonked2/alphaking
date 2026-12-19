//! Southern outlet: masonry sluice at the map edge, an octagonal tide house,
//! battened sailing barges and a narrow, level landing on the actual bank.
use super::*;
#[path = "stevedore.rs"]
mod stevedore;
const LIME: Color = Color::new(0.94, 0.90, 0.81, 1.);
const ROOF: Color = Color::new(0.41, 0.52, 0.55, 1.);
const SALT: Color = Color::new(0.68, 0.65, 0.56, 1.);
const BRICK: Color = Color::new(0.52, 0.37, 0.28, 1.);

impl Port<'_> {
    fn tide_house(&mut self) {
        // Three successive eight-sided galleries, with flared hips over
        // breezeways and a pierced lantern at the top. Offset from the shops.
        let base = vec3(1052., 0., 1252.);
        let at = |k: usize, r: f32, h: f32| {
            let angle = (k as f32 + 0.5) * TAU / 8.;
            base + vec3(r * angle.cos(), h, r * angle.sin())
        };
        let tiers = [
            (29., 73., 33., 48., 15.),
            (77., 109., 25., 39., 15.),
            (113., 138., 18., 31., 22.),
        ];
        for (j, (floor, eave, radius, reach, rise)) in tiers.into_iter().enumerate() {
            let rings = if self.low { 2 } else { 4 };
            let point = |k: usize, t: f32| {
                at(
                    k,
                    reach * (1. - t * 0.91),
                    eave + rise * t.powf(1.65) + 4. * (1. - t).powi(4),
                )
            };
            for k in 0..8 {
                let a = at(k, radius, floor);
                let b = at(k + 1, radius, floor);
                let h = Vec3::Y * (eave - floor);
                self.lime.poly(
                    &[a, b, b + h + Vec3::Y * 4., a + h + Vec3::Y * 4.],
                    shade(LIME, 0.84),
                );
                let offset = ((a + b) * 0.5 - base - Vec3::Y * floor).normalize();
                let pane = |i: f32, v: f32| a.lerp(b, i) + h * v + offset * 0.65;
                self.detail.poly(
                    &[
                        pane(0.08, 0.17),
                        pane(0.92, 0.17),
                        pane(0.92, 0.86),
                        pane(0.08, 0.86),
                    ],
                    DEEP,
                );
                // Recessed rice-paper lights on the upper landings. The exposed
                // gallery is deliberately darker than its paper transom.
                for (lo, hi, tint) in [
                    (0.17, 0.36, shade(TEAK, 0.57)),
                    (
                        0.64,
                        0.84,
                        shade(SAND, 0.54 + hash((j * 8 + k) as u32) * 0.38),
                    ),
                    (0.61, 0.65, TEAK),
                ] {
                    let light = |u: f32, v: f32| pane(u, v) + offset * 0.22;
                    self.detail.poly(
                        &[
                            light(0.09, lo),
                            light(0.91, lo),
                            light(0.91, hi),
                            light(0.09, hi),
                        ],
                        tint,
                    );
                }
                for m in 1..if self.low { 2 } else { 4 } {
                    let u = m as f32 / if self.low { 2. } else { 4. };
                    let lo = pane(u, 0.16) + offset * 0.36;
                    let hi = pane(u, 0.89) + offset * 0.36;
                    let hand = (b - a).normalize() * 0.46;
                    self.wood
                        .poly(&[lo - hand, lo + hand, hi + hand, hi - hand], PINE);
                }
                spar(self.wood, a, a + h + Vec3::Y * 4., 3.5, TEAK);
                let lip = point(k, 0.);
                let next = point(k + 1, 0.);
                let mid = (lip + next) * 0.5 - Vec3::Y * 2.8;
                let crown = |i: usize, t: f32| {
                    let l = point(i, t);
                    let r = point(i + 1, t);
                    (l + r) * 0.5 - Vec3::Y * 2.8 * (1. - t).powi(3)
                };
                for (l, r) in [(lip, mid), (mid, next)] {
                    self.wood
                        .poly(&[l, r, r - Vec3::Y * 2.58, l - Vec3::Y * 2.58], TEAK);
                }
                for i in 0..rings {
                    let lo = i as f32 / rings as f32;
                    let hi = (i + 1) as f32 / rings as f32;
                    let t = point(k, lo);
                    let u = point(k, hi);
                    let col = shade(ROOF, if j == 1 { 1.14 } else { 1. });
                    self.tile.poly(&[t, u, crown(k, hi), crown(k, lo)], col);
                    self.tile.poly(
                        &[
                            point(k + 1, lo),
                            point(k + 1, hi),
                            crown(k, hi),
                            crown(k, lo),
                        ],
                        col,
                    );
                    self.tile.poly(
                        &[t, t + Vec3::Y * 1.3, u + Vec3::Y * 1.3, u],
                        shade(ROOF, 1.25),
                    );
                }
                let foot = at(k, radius + 2., floor + 2.);
                let foot_b = at(k + 1, radius + 2., floor + 2.);
                self.wood.poly(
                    &[foot, foot_b, foot_b - Vec3::Y * 3., foot - Vec3::Y * 3.],
                    TEAK,
                );
                if !self.low {
                    spar(self.wood, a + h * 0.85, lip - Vec3::Y * 2., 2., PINE);
                    spar(
                        self.wood,
                        foot + Vec3::Y * 5.,
                        foot_b + Vec3::Y * 5.,
                        1.45,
                        TEAK,
                    );
                    self.wood.poly(&[foot, foot_b, b, a], PINE);
                }
            }
        }
        self.detail
            .block(base + Vec3::Y * 160., vec3(7., 4., 7.), GOLD);
        spar(
            self.detail,
            base + Vec3::Y * 161.,
            base + Vec3::Y * 170.,
            1.8,
            COPPER,
        );
    }

    pub(super) fn lock(&mut self) {
        let z = 1205.;
        // A true tunnel over the river. Arch stones project from the inset
        // spandrel face; curved intrados runs through to the far side.
        let cx = 896.;
        let r = 58.;
        let n = if self.low { 12 } else { 26 };
        let point = |i: u32, o: f32, back: f32| {
            let ang = PI * i as f32 / n as f32;
            vec3(cx + (r + o) * ang.cos(), (34. + o) * ang.sin(), z + back)
        };
        for j in 0..n {
            let a = point(j, 0., -1.7);
            let b = point(j + 1, 0., -1.7);
            let c = point(j, 5., -1.7);
            let d = point(j + 1, 5., -1.7);
            let up = Vec3::Z * 1.7;
            self.stone
                .poly(&[a, b, d, c], shade(CHALK, 0.81 + hash(j + 9) * 0.29));
            self.stone.poly(
                &[a, b, b + Vec3::Z * 28., a + Vec3::Z * 28.],
                shade(SALT, 0.57),
            );
            self.stone.poly(&[c, d, d + up, c + up], SALT);
            self.stone.poly(
                &[c + up, d + up, vec3(d.x, 44., z), vec3(c.x, 44., z)],
                SALT,
            );
        }
        // An inset dark timber sluice masks the downstream terrain seam.
        self.wood.block(
            vec3(cx, 18., z + 18.),
            vec3(117., 39., 3.),
            shade(DEEP, 0.48),
        );
        for i in -6..=6 {
            let x = cx + i as f32 * 8.5;
            self.wood
                .block(vec3(x, 18., z + 16.), vec3(1.9, 38., 2.), shade(PINE, 0.56));
        }
        for h in [6., 19.] {
            self.wood
                .block(vec3(cx, h, z + 14.), vec3(116., 2.4, 2.2), TEAK);
        }
        for (x, end) in [(772., 833.), (959., 1011.)] {
            self.stone.block(
                vec3((x + end) * 0.5, 21.9, z + 13.),
                vec3(end - x, 44., 26.),
                SALT,
            );
        }
        self.stone
            .block(vec3(891., 44., z + 12.), vec3(242., 3.4, 31.), CHALK);
        for j in 0..=14 {
            let x = 772. + 17. * j as f32;
            self.stone
                .block(vec3(x, 51., z), vec3(3.6, 12., 3.6), PEARL);
            if !self.low {
                self.stone
                    .block(vec3(x, 57.4, z), vec3(4.6, 1.9, 4.6), CHALK);
            }
        }
        self.stone
            .block(vec3(891., 53.3, z), vec3(238., 2.7, 2.95), PEARL);
        self.stone
            .block(vec3(1051., 17., 1245.), vec3(98., 36., 72.), SALT);
        self.stone
            .block(vec3(1051., 34., 1245.), vec3(102., 4.2, 77.), LIME);
        self.tide_house();
        // Long river-facing customs arcade. It is beyond the walkable world,
        // not made of inaccessible street doors or a collision-less new zone.
        for (x, z, w, h, tint) in [
            (1167., 1237., 133., 53., BLUE),
            (1288., 1221., 112., 60., ROOF),
            (997., 1223., 54., 56., CELADON),
        ] {
            self.stone.block(vec3(x, 9., z), vec3(w, 20., 55.), SALT);
            self.lime
                .block(vec3(x, h * 0.5 + 8.5, z), vec3(w - 4., h - 16., 50.), LIME);
            self.wood.block(vec3(x, h - 3., z), vec3(w, 4.4, 54.), TEAK);
            let n = if w > 80. { 5 } else { 2 };
            for j in 0..n {
                let bay = w / n as f32;
                let left = x - w * 0.5 + j as f32 * bay;
                let pane = |u: f32, y: f32, d: f32| vec3(left + bay * u, y, z - 25.3 - d);
                self.detail.poly(
                    &[
                        pane(0.15, 24., 0.),
                        pane(0.85, 24., 0.),
                        pane(0.85, h - 7., 0.),
                        pane(0.15, h - 7., 0.),
                    ],
                    SHUTTER,
                );
                self.wood
                    .block(pane(0.052, h * 0.5 + 9., 1.), vec3(2.7, h - 14., 3.4), PINE);
                // A cross rail and sill break the long row of vertical voids.
                for v in [0.29, 0.79] {
                    let y = 24. + (h - 31.) * v;
                    self.wood.poly(
                        &[
                            pane(0.12, y, 0.38),
                            pane(0.88, y, 0.38),
                            pane(0.88, y + 1.35, 0.38),
                            pane(0.12, y + 1.35, 0.38),
                        ],
                        PINE,
                    );
                }
                self.wood.poly(
                    &[
                        pane(0.43, 23., 0.2),
                        pane(0.57, 23., 0.2),
                        pane(0.57, h - 6., 0.2),
                        pane(0.43, h - 6., 0.2),
                    ],
                    PINE,
                );
            }
            self.roof(vec3(x, h, z), w + 7., 62., 19., tint);
        }
    }

    fn barge(&mut self, base: Vec3, scale: f32, dye: Color) {
        let pos = |x: f32, y: f32, z: f32| base + vec3(x, y, z) * scale;
        let main = scale > 0.9;
        let light = self.low || !main;
        let n = if light { 12 } else { 20 };
        let hull = |i: u32, level: f32| {
            let a = TAU * i as f32 / n as f32;
            let z = a.cos();
            let rake = 3.1 * z.powi(4) + 1.6 * z;
            pos(
                a.sin() * (11.2 + 2.9 * level) * (1. + 0.14 * z),
                -3. + level * (11. + rake),
                z * (39. + 9. * level),
            )
        };
        for i in 0..n {
            let a = hull(i, 1.);
            let b = hull(i + 1, 1.);
            // Clinker-built hull: the upper plank overlaps the lower
            // lip. The wood darkens near the real river plane, while the
            // clinched copper pads and fresh lacquer sit above the spray.
            let bands: &[f32] = if light {
                &[0., 0.51, 0.77, 1.]
            } else {
                &[0., 0.37, 0.55, 0.71, 0.85, 1.]
            };
            let board = |k: u32, level: f32, lip: f32| {
                let p = hull(k, level);
                let out = ((p - base) * vec3(1., 0., 1.)).normalize_or_zero();
                p + out * lip * scale
            };
            for (j, step) in bands.windows(2).enumerate() {
                let l = step[0];
                let r = step[1];
                let lower = if j == 0 { 0. } else { 0.31 };
                let hue = [0.60, 0.76, 0.83, 0.88, 0.91][j]
                    * (0.95 + hash(i * 139 + j as u32 * 51) * 0.10);
                self.wood.poly(
                    &[
                        board(i, l, lower),
                        board(i, r, 0.),
                        board(i + 1, r, 0.),
                        board(i + 1, l, lower),
                    ],
                    shade(TEAK, hue),
                );
                if j > 0 {
                    self.wood.poly(
                        &[
                            board(i, l, 0.),
                            board(i, l, lower),
                            board(i + 1, l, lower),
                            board(i + 1, l, 0.),
                        ],
                        shade(TEAK, hue * 0.67),
                    );
                }
                if !light && j >= 2 && i.is_multiple_of(2) {
                    let mid = board(i, l + (r - l) * 0.23, 0.0)
                        .lerp(board(i + 1, l + (r - l) * 0.23, 0.0), 0.21);
                    let out = ((mid - base) * vec3(1., 0., 1.)).normalize_or_zero();
                    let span = out.cross(Vec3::Y) * scale * 0.32;
                    let pin = mid + out * scale * 0.34;
                    let y = Vec3::Y * scale * 0.29;
                    self.detail.poly(
                        &[pin - span, pin + y, pin + span, pin - y],
                        shade(COPPER, 0.68),
                    );
                }
            }
            self.wood.poly(&[a, b, pos(0., 6., 0.)], PINE);
            let side = Vec3::Y * 1.4 * scale;
            let rail = |v: Vec3| {
                v + side + ((base - v) * vec3(1., 0., 1.)).normalize_or_zero() * 1.17 * scale
            };
            self.wood
                .poly(&[a + side, b + side, rail(b), rail(a)], shade(PINE, 0.9));
            self.detail
                .poly(&[a, b, b + side, a + side], shade(MADDER, 0.8));
        }
        // Covered hold: bent split bamboo with tarred bands stretched across.
        let ribs = if light { 5 } else { 9 };
        for i in 0..ribs {
            let arc = |k: u32, z: f32| {
                let a = PI * k as f32 / ribs as f32;
                pos(a.cos() * 10., 8. + 11. * a.sin(), z)
            };
            self.wood.poly(
                &[arc(i, -28.), arc(i, -7.), arc(i + 1, -7.), arc(i + 1, -28.)],
                shade(SAND, 0.90 + hash(i + 8) * 0.21),
            );
            for z in [-27., -9.] {
                let up = Vec3::Y * scale * 0.43;
                self.detail.poly(
                    &[
                        arc(i, z) + up,
                        arc(i + 1, z) + up,
                        arc(i + 1, z + 1.63) + up,
                        arc(i, z + 1.63) + up,
                    ],
                    DEEP,
                );
            }
        }
        let mast = pos(0., 88., 9.);
        spar(self.wood, pos(0., 7., 9.), mast, 2.44 * scale, PINE);
        self.sheer(base, scale);
        if main {
            self.drawn_sail(base, scale, dye);
        } else {
            self.reefed_sail(base, scale);
        }
        // Two tapered tails show the prevailing wind above the head of the sail.
        self.detail.poly_marked(
            &[
                pos(0., 87., 9.),
                pos(-4., 89., -4.),
                pos(-4., 84., -4.),
                pos(0., 81., 9.),
            ],
            NOREN,
            -31.,
        );
        for (top, bottom, tip) in [(89., 86.6, 90.), (86.6, 84., 85.)] {
            self.detail.poly_marked(
                &[
                    pos(-4., top, -4.),
                    pos(-7., tip, -18.),
                    pos(-4., bottom, -4.),
                ],
                NOREN,
                -31.,
            );
        }
        let cargo = pos(0., 9.6, 27.);
        self.wood.block(cargo, vec3(12., 5., 9.) * scale, PINE);
        for d in [-1., 1.] {
            self.detail.block(
                cargo + Vec3::Z * scale * d * 3.,
                vec3(12.18, 5.3, 0.83) * scale,
                DEEP,
            );
        }
    }

    fn ledger(&mut self) {
        let berth = lantern_vale::city::DOCK;
        let at = |x: f32, y: f32, z: f32| vec3(berth.x - 14. + x, y, berth.z + z);
        // The signed ledger is exactly on the quest route, on a low reading
        // slab rather than a new obstacle. Its two pages tilt about the spine.
        self.stone
            .block(at(0., 1.12, 0.), vec3(18., 1.62, 14.), CHALK);
        self.wood
            .block(at(0., 2.22, 0.), vec3(15.4, 0.86, 10.85), TEAK);
        for s in [-1., 1.] {
            let p = |u: f32, v: f32, y: f32| at(s * u, 2.7 + u * 0.115 + y, v);
            self.detail.poly(
                &[
                    p(0., -4.67, 0.),
                    p(7., -4.67, 0.),
                    p(7., 4.67, 0.),
                    p(0., 4.67, 0.),
                ],
                PEARL,
            );
            for j in 0..4 {
                let z = j as f32 * 1.5 - 3.;
                self.detail.poly(
                    &[
                        p(1., z, 0.1),
                        p(5.9, z, 0.1),
                        p(5.9, z + 0.47, 0.1),
                        p(1., z + 0.47, 0.1),
                    ],
                    DEEP,
                );
            }
        }
        self.detail
            .block(at(4.7, 3.52, 3.38), vec3(1.64, 0.15, 1.63), MADDER);
    }

    pub(super) fn wharf(&mut self) {
        // The entire inner walk stays near the simulation's level walking
        // surface. Cargo and moorings sit in the unwalkable river, not on it.
        self.stone.block(
            vec3(970., 0.72, 1031.),
            vec3(35., 1.22, 258.),
            shade(SALT, 0.79),
        );
        for i in 0..48 {
            let z = 902. + (i as f32 + 0.5) * 5.36;
            self.wood.rect(
                955.,
                z - 2.56,
                1.42,
                32.,
                5.1,
                shade(PINE, 0.74 + hash(i + 40) * 0.24),
            );
        }
        // A sun-bleached outer rub strip and tarred sill continue below
        // rail height. Neither changes the existing walking surface.
        for i in 0..12 {
            let z = 912.73 + i as f32 * 21.44;
            self.wood.rect(
                953.2,
                z - 10.63,
                1.72,
                3.62,
                21.21,
                shade(SAND, 0.80 + hash(i + 52) * 0.28),
            );
            if !self.low {
                self.detail.rect(954.6, z - 9.26, 1.79, 0.97, 1.24, INK);
                self.detail.rect(954.6, z + 8.03, 1.79, 0.97, 1.24, INK);
            }
        }
        for z in [916., 980., 1075., 1140.] {
            self.wood
                .block(vec3(938., 1.81, z), vec3(35., 2.0, 24.), TEAK);
            for j in 0..8 {
                self.wood.rect(
                    920.4 + j as f32 * 4.4,
                    z - 12.,
                    2.96,
                    4.23,
                    24.,
                    shade(PINE, 0.7 + hash(j + 71) * 0.36),
                );
            }
            for dz in [-10., 10.] {
                for x in [922., 951.] {
                    self.wood.block(
                        vec3(x, 5.54, z + dz),
                        vec3(3.8, 11., 3.84),
                        shade(TEAK, 0.81),
                    );
                    self.detail
                        .block(vec3(x, 8.92, z + dz), vec3(4., 1.9, 4.12), SALT);
                }
            }
            if z == 1075. {
                continue;
            }
            for j in 0..2 {
                let b = vec3(934. + 11. * j as f32, 7.1, z + 0.55);
                self.wood.block(b, vec3(10., 8.4, 12.), shade(PINE, 1.08));
                for q in [-3., 3.] {
                    self.detail
                        .block(b + Vec3::X * q, vec3(0.96, 8.78, 12.22), BRICK);
                }
                if !self.low {
                    spar(
                        self.wood,
                        b + vec3(-4.9, -3.7, -6.3),
                        b + vec3(4.9, 3.7, -6.3),
                        1.25,
                        TEAK,
                    );
                }
            }
        }
        self.lift();
        self.barge(vec3(903., 0., 1118.), 1., Color::new(0.58, 0.30, 0.20, 1.));
        self.barge(vec3(902., 0., 899.), 0.80, SAND);
        spar(
            self.detail,
            vec3(922., 8., 1085.),
            vec3(904., 11., 1073.),
            0.62,
            SAND,
        );
        spar(
            self.detail,
            vec3(922., 8., 926.),
            vec3(903., 9.2, 935.),
            0.61,
            SAND,
        );
        // A coil of hemp fits beside the loading frame.
        {
            let c = vec3(945., 3.32, 1073.);
            for i in 0..if self.low { 14 } else { 33 } {
                let at = |j: u32, r: f32| {
                    let t = j as f32 / if self.low { 14. } else { 33. };
                    let a = t * TAU * 2.5;
                    c + vec3(a.cos(), 0., 0.83 * a.sin()) * (1.34 + r + 3.8 * t)
                };
                self.detail.poly(
                    &[at(i, 0.), at(i + 1, 0.), at(i + 1, 1.17), at(i, 1.17)],
                    GOLD,
                );
            }
        }
        self.ledger();
    }
}
