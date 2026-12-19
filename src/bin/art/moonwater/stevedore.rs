//! A short lifting frame and its sling share the open south berth.
//! The sail mark is cut on the batten grid so it follows the billow at both LODs.
use super::*;

const HEMP: Color = Color::new(0.76, 0.60, 0.37, 1.);
const IRON: Color = Color::new(0.21, 0.21, 0.20, 1.);

// Two crossed ribbons read as a round line from either quarter of the boat.
fn line(b: &mut Builder, a: Vec3, z: Vec3, width: f32, tint: Color) {
    let d = (z - a).normalize();
    let t = d
        .cross(if d.y.abs() > 0.90 { Vec3::X } else { Vec3::Y })
        .normalize()
        * width
        * 0.5;
    for v in [t, d.cross(t)] {
        b.poly(&[a + v, z + v, z - v, a - v], tint);
    }
}

impl Port<'_> {
    pub(super) fn lift(&mut self) {
        // Both feet are keyed into the existing piling. Keep everything above
        // rail height inside the same downstream camera stop as the tall sail.
        let p = |x: f32, y: f32, z: f32| vec3(929. + x, y, 1076. + z);
        let heel = p(0., 3., -2.);
        // Pin rails align with the deck and carry the weight down to the piles.
        spar(self.wood, p(-6.9, 3.5, -6.), p(6.9, 3.5, -6.), 2.6, TEAK);
        spar(self.wood, p(0., 3.5, -6.), p(0., 3.5, 7.6), 2.6, TEAK);
        let head = p(-1., 58., -2.);
        let tip = p(-10., 45.0, 15.);
        let sheave = p(-10., 42.5, 15.);
        let sling = p(-10., 24., 15.);
        for s in [-1., 1.] {
            let foot = p(s * 6.9, 2.8, -6.);
            spar(self.wood, foot, head, 2.76, shade(PINE, 0.89));
            spar(self.wood, foot, p(0., 5., 6.), 1.7, TEAK);
            let stay = p(6.2 * s, 3., 7.6);
            line(self.detail, head, stay, 0.58, HEMP);
            if !self.low {
                for y in [0.16, 0.65, 0.91] {
                    spar(
                        self.detail,
                        foot.lerp(head, y),
                        foot.lerp(head, y + 0.032),
                        3.,
                        IRON,
                    );
                }
            }
        }
        spar(self.wood, p(0., 5., 6.), head, 2.44, TEAK);
        spar(self.wood, p(-6., 8., -6.), p(6., 8., -6.), 2.42, PINE);
        spar(self.wood, heel, tip, 2.38, PINE);
        spar(self.wood, p(-1., 30., -2.), tip, 1.64, TEAK);
        spar(self.wood, p(-3.4, 56.5, -2.), p(1., 56.5, -2.), 3.34, TEAK);
        spar(self.detail, head, tip, 0.82, HEMP);
        spar(self.detail, sheave, tip, 2.76, IRON);
        // Axle and spindle, running line over the sheave to the webbing.
        let drum = p(0., 12., -5.);
        spar(
            self.wood,
            drum - Vec3::X * 7.,
            drum + Vec3::X * 7.,
            2.1,
            PINE,
        );
        spar(
            self.detail,
            drum - Vec3::X * 3.,
            drum + Vec3::X * 3.,
            4.44,
            HEMP,
        );
        line(self.detail, drum, head, 0.67, SAND);
        for s in [-1., 1.] {
            let x = Vec3::X * s;
            line(self.detail, sheave + x * 0.67, sling + x * 0.56, 0.55, PINE);
            spar(self.detail, drum + x * 2.86, drum + x * 3.5, 5.32, IRON);
        }
        // Stacked reed-mat bales held together by the same two looped slings.
        let bale = sling - Vec3::Y * 9.46;
        for i in 0..2 {
            let c = bale + Vec3::Y * (i as f32 * 3.75 - 1.84);
            self.wood.block(
                c,
                vec3(11., 3.66, 8.12),
                shade(SAND, 0.90 + 0.24 * i as f32),
            );
        }
        for x in [-3.51, 3.51] {
            let c = bale + Vec3::X * x;
            self.detail
                .block(c, vec3(0.94, 7.74, 8.52), shade(TEAK, 0.65));
            for s in [-1., 1.] {
                line(self.detail, sling, c + vec3(0., 3.35, s * 4.18), 0.57, SAND);
            }
        }
    }

    // The large boat is still drying its working sail. Each panel holds a
    // soft belly between taut bamboo battens. Follow the transverse ties, not
    // a flat board painted with stripes, for the sail's actual shape.
    pub(super) fn drawn_sail(&mut self, base: Vec3, scale: f32, dye: Color) {
        let layers = if self.low { 5 } else { 7 };
        let parts = if self.low { 3 } else { 6 };
        let sail = |k: u32, j: u32| {
            let t = k as f32 / (2 * layers) as f32;
            let u = j as f32 / parts as f32;
            let cross = (u * PI).sin();
            let belly = if k % 2 == 1 { 1. } else { 0. };
            let z = -28. + 19. * t + (60. - 29. * t.powi(3)) * u;
            let y = 22. + 53. * t + (0.48 - u) * (21. * t - 6.).max(0.)
                - 1.5 * cross
                - belly * cross * 1.08;
            let x =
                -1.3 - 0.24 * z - cross * (t * PI).sin() * 5.6 - belly * cross * (1.7 - t * 0.72);
            base + vec3(x, y, z) * scale
        };
        let canvas = Color::new(
            dye.r * 0.67 + 0.24,
            dye.g * 0.61 + 0.28,
            dye.b * 0.54 + 0.24,
            1.,
        );
        for k in 0..2 * layers {
            for j in 0..parts {
                let (a, b, c, d) = (
                    sail(k, j),
                    sail(k, j + 1),
                    sail(k + 1, j + 1),
                    sail(k + 1, j),
                );
                let age = hash((k / 2) * 131 + j * 51 + 96);
                let tone = if k < 2 {
                    shade(canvas, 0.77)
                } else {
                    shade(canvas, 0.87 + age * 0.16 + (k % 2) as f32 * 0.06)
                };
                self.lime.poly_marked(&[a, b, c, d], tone, -31.);
                // Smooth across the sail's width, but retain the pinched
                // fold where the cloth bears against each batten.
                let len = self.lime.vertices.len();
                for (vertex, (row, col, rise)) in self.lime.vertices[len - 4..].iter_mut().zip([
                    (k, j, d - a),
                    (k, j + 1, c - b),
                    (k + 1, j + 1, c - b),
                    (k + 1, j, d - a),
                ]) {
                    let width = sail(row, (col + 1).min(parts)) - sail(row, col.saturating_sub(1));
                    vertex.normal = width.cross(rise).normalize_or_zero().extend(-31.);
                }
                if (j == 0 || j + 1 == parts) && k % 2 == 0 {
                    let edge = if j == 0 { a } else { b };
                    let mid = if j == 0 { d } else { c };
                    let end = sail(k + 2, if j == 0 { j } else { j + 1 });
                    let inward = Vec3::Z * if j == 0 { 0.90 * scale } else { -0.90 * scale };
                    let raised = Vec3::X * 0.32 * scale;
                    for (l, r) in [(edge, mid), (mid, end)] {
                        self.detail.poly_marked(
                            &[
                                l - raised,
                                r - raised,
                                r + inward - raised,
                                l + inward - raised,
                            ],
                            shade(canvas, 0.59),
                            -31.,
                        );
                    }
                }
                // Lap seams on worn central cloth. The narrow folded strips
                // stay on a shared triangle edge; no texture-only painted ropes.
                if !self.low && (j == 2 || (j == 4 && k > 5)) {
                    let nudge = Vec3::X * 0.23 * scale;
                    self.detail.poly_marked(
                        &[
                            a - nudge,
                            a.lerp(b, 0.07) - nudge,
                            d.lerp(c, 0.07) - nudge,
                            d - nudge,
                        ],
                        shade(canvas, 0.73),
                        -31.,
                    );
                }
                if k % 2 == 0 {
                    let x = Vec3::X * 0.51 * scale;
                    let up = Vec3::Y * 0.26 * scale;
                    self.detail.poly(
                        &[a - x + up, b - x + up, b - x - up, a - x - up],
                        shade(PINE, 0.71),
                    );
                    if !self.low && j == parts - 1 {
                        self.detail
                            .poly(&[a + up, b + up, b - x + up, a - x + up], shade(SAND, 0.87));
                    }
                }
            }
        }
        // Head and foot spars carry the long sail; little ties hold the yard to
        // the sailcloth, dark once weathered by spray.
        for k in [layers * 2] {
            for j in 0..parts {
                let a = sail(k, j);
                let b = sail(k, j + 1);
                let x = Vec3::X * 0.39 * scale;
                let up = Vec3::Y * 0.45 * scale;
                self.detail.poly(
                    &[a - x + up, b - x + up, b - x - up, a - x - up],
                    shade(TEAK, 0.83),
                );
            }
        }
        self.guild_sign(layers * 2, parts, sail);
    }

    // The smaller moored boat has its rig down. Weight hangs around the yard:
    // no second copy of the tall canvas blocks the town behind it.
    pub(super) fn reefed_sail(&mut self, base: Vec3, scale: f32) {
        let position = |x: f32, y: f32, z: f32| base + vec3(x, y, z) * scale;
        let n = if self.low { 5 } else { 7 };
        let apron = |i: u32, band: u32| {
            let t = i as f32 / n as f32;
            let age = hash(i * 347 + 64);
            let pinched = (0.24 + 0.87 * (t * PI).sin()) * (0.77 + 0.31 * age);
            let (lateral, down) = [
                (0.54, 0.3),
                (-0.32, 1.41),
                (-2.28, -1.08),
                (-1.65, -3.37),
                (0.22, -2.05),
                (0.86, -0.30),
            ][band as usize % 6];
            position(
                -1.4 + lateral * pinched - t * 0.78,
                22.0 + 8.1 * t + down * pinched,
                -29.6 + 60.6 * t,
            )
        };
        for i in 0..n {
            for band in 0..6 {
                let [a, b, c, d] = [
                    apron(i, band),
                    apron(i + 1, band),
                    apron(i + 1, band + 1),
                    apron(i, band + 1),
                ];
                let tone = [0.89, 0.94, 0.70, 0.54, 0.64, 0.76][band as usize];
                self.lime
                    .poly_marked(&[a, b, c, d], shade(SAND, tone), -31.);
                if i == 1 || i == n - 2 {
                    let p = a.lerp(d, 0.08);
                    let q = b.lerp(c, 0.08);
                    let shift = (q - p).cross(d - a).normalize_or_zero() * 0.17 * scale;
                    self.detail.poly(
                        &[
                            p + shift,
                            q.lerp(p, 0.93) + shift,
                            q.lerp(p, 0.93) + (d - a) * 0.85 + shift,
                            d + shift,
                        ],
                        shade(HEMP, 0.56),
                    );
                }
            }
        }
        // Tied yard and its fall terminate at the real mast step and deck.
        spar(
            self.wood,
            position(-2.1, 21.5, -33.6),
            position(-2.8, 30.3, 34.8),
            1.61 * scale,
            PINE,
        );
        let head = position(0., 80., 9.);
        let block = position(-2.6, 26.4, 7.);
        line(self.detail, head, block, 0.58 * scale, shade(HEMP, 0.74));
        line(
            self.detail,
            block,
            position(3., 9., 4.),
            0.50 * scale,
            shade(HEMP, 0.73),
        );
    }

    pub(super) fn guild_sign(&mut self, layers: u32, parts: u32, at: impl Fn(u32, u32) -> Vec3) {
        // Interpolate on the actual triangles, not a floating planar decal.
        // A worn crescent above two wake lines repeats the awning motif in town.
        let cloth = |x: f32, y: f32| {
            let a = (0.51 + x) * parts as f32;
            let b = (0.53 + y) * layers as f32;
            let (i, k) = (a.floor() as u32, b.floor() as u32);
            let (u, v) = (a.fract(), b.fract());
            let start = at(k, i);
            let end = at(k + 1, i + 1);
            let seam = if u > v { at(k, i + 1) } else { at(k + 1, i) };
            start * (1. - u.max(v)) + end * u.min(v) + seam * (u - v).abs() - Vec3::X * 0.91
        };
        let n = if self.low { 10 } else { 18 };
        for i in 0..n {
            let arc = |j: u32, inside: bool| {
                let t = j as f32 / n as f32;
                let a = 0.96 + 4.36 * t;
                let thickness = if inside { (PI * t).sin() * 0.123 } else { 0. };
                cloth(0.19 * a.cos() + thickness, 0.172 * a.sin() + 0.06)
            };
            let c = shade(SAND, 0.80 + hash(i + 16) * 0.086);
            let quad = [
                arc(i, false),
                arc(i + 1, false),
                arc(i + 1, true),
                arc(i, true),
            ];
            if i == 0 {
                self.detail.poly_marked(&quad[..3], c, -31.);
            } else if i + 1 == n {
                self.detail
                    .poly_marked(&[quad[0], quad[1], quad[3]], c, -31.);
            } else {
                self.detail.poly_marked(&quad, c, -31.);
            }
        }
        for j in 0..2 {
            let r = 0.22 - j as f32 * 0.06;
            let y = -0.18 - j as f32 * 0.042;
            for i in 0..4 {
                let a = (i as f32 * 0.5 - 1.) * r;
                let b = a + 0.5 * r;
                self.detail.poly_marked(
                    &[
                        cloth(a, y),
                        cloth(b, y),
                        cloth(b, y + 0.022),
                        cloth(a, y + 0.022),
                    ],
                    SAND,
                    -31.,
                );
            }
        }
    }

    pub(super) fn sheer(&mut self, base: Vec3, scale: f32) {
        let p = |x: f32, y: f32, z: f32| base + vec3(x, y, z) * scale;
        // A raised aft rail returns into the cabin. The loaded end carries
        // a hard chine, and lines terminate on cleats instead of empty air.
        // The upper stay must clear the billowing canvas. A cross-tree
        // places its outer running line in front of the sail and its far
        // line behind it, rather than threading straight through the cloth.
        spar(
            self.wood,
            p(-9., 82., 9.),
            p(6., 82., 9.),
            1.16 * scale,
            TEAK,
        );
        for side in [-1., 1.] {
            let points = [(9., 8., -29.), (7., 9.1, -38.), (1.5, 10., -45.)];
            let at = |i: usize, y: f32| {
                let (x, h, z) = points[i];
                p(side * x, h + y, z)
            };
            for i in 0..3 {
                spar(self.wood, at(i, -1.), at(i, 5.), 1.12 * scale, TEAK);
                if i < 2 {
                    spar(self.wood, at(i, 4.2), at(i + 1, 4.2), 1.18 * scale, PINE);
                }
            }
            let guide = p(if side < 0. { -9. } else { 6. }, 82., 9.);
            line(self.detail, guide, at(1, 4.2), scale * 0.48, HEMP);
            line(
                self.detail,
                p(0., 72., 9.),
                p(side * 7., 10., 39.),
                scale * 0.55,
                HEMP,
            );
        }
        spar(
            self.wood,
            p(-2.1, 14.2, -45.),
            p(2.1, 14.2, -45.),
            1.1 * scale,
            TEAK,
        );
    }
}
