//! The western plaza. Four distinct buildings share collision footprints with
//! the simulation. All joinery, porticoes and stonework bake into static batches.
mod bell_court;
mod quarter;
mod sanctuary;
pub(super) use sanctuary::{gate_lanterns, gate_reveal, gate_wings};
mod streetside;
use super::{Builder, hash, market, mipmap, shade};
use lantern_vale::world::BUILDINGS;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const OAK: Color = Color::new(0.73, 0.59, 0.44, 1.);
const STAIN: Color = Color::new(0.54, 0.35, 0.25, 1.);
const TERRA: Color = Color::new(0.79, 0.43, 0.30, 1.);
const CHALK: Color = Color::new(0.99, 0.95, 0.87, 1.);
const SAND: Color = Color::new(0.97, 0.94, 0.87, 1.);
const SLATE: Color = Color::new(0.56, 0.67, 0.74, 1.);
const DEEP: Color = Color::new(0.105, 0.105, 0.096, 1.);
const BRASS: Color = Color::new(0.65, 0.47, 0.25, 1.);
const MALACHITE: Color = Color::new(0.21, 0.34, 0.32, 1.);
const PARCHMENT: Color = Color::new(0.72, 0.57, 0.37, 1.);

/// Top of each shell including the decorative ridge, for follow-camera clearance.
pub fn building_height(index: usize) -> f32 {
    [154., 102., 89., 117., 122.][index]
}

// A lime finish on the same weathered plaster aggregate. Raising the material's
// diffuse value here keeps its cracks readable without adding a shader branch.
pub(super) fn limewash(low: bool) -> Texture2D {
    let mut map = Image::from_file_with_format(
        if low {
            include_bytes!("../../../assets/shrine-plaster.jpg")
        } else {
            include_bytes!("../../../assets/shrine-plaster-1k.jpg")
        },
        Some(ImageFormat::Jpeg),
    )
    .expect("bundled plaster");
    for px in map.bytes.chunks_exact_mut(4) {
        let grain = (px[1] as f32 - 64.) * 1.21;
        for (channel, base) in px.iter_mut().zip([198., 185., 164.]) {
            *channel = (base + grain).clamp(86., 231.) as u8;
        }
    }
    let tex = Texture2D::from_image(&map);
    mipmap(&tex, true);
    tex
}

/// Local coordinate system: u along the shopfront, v up, d out toward street.
#[derive(Clone, Copy)]
struct Face {
    origin: Vec3,
    across: Vec3,
    out: Vec3,
}
impl Face {
    fn at(self, u: f32, v: f32, d: f32) -> Vec3 {
        self.origin + self.across * u + Vec3::Y * v + self.out * d
    }
    fn shifted(self, u: f32, v: f32, d: f32) -> Self {
        Self {
            origin: self.at(u, v, d),
            ..self
        }
    }
    fn beam(self, b: &mut Builder, pos: [f32; 3], size: [f32; 3], tint: Color) {
        let [w, h, d] = size;
        b.block(
            self.at(pos[0], pos[1], pos[2]),
            self.across.abs() * w + Vec3::Y * h + self.out.abs() * d,
            tint,
        );
    }
    // Flush details use a single face, not five faces buried behind a wall.
    fn panel(self, b: &mut Builder, u: f32, y: f32, d: f32, w: f32, h: f32, tint: Color) {
        let a = self.at(u - w * 0.5, y - h * 0.5, d);
        let ux = self.across * w;
        let vy = Vec3::Y * h;
        b.poly(&[a, a + ux, a + ux + vy, a + vy], tint);
    }
}

struct District<'a> {
    lime: &'a mut Builder,
    paving: &'a mut Builder,
    roof: &'a mut Builder,
    brick: &'a mut Builder,
    wood: &'a mut Builder,
    trim: &'a mut Builder,
    low: bool,
}

impl District<'_> {
    /// Curved pitch with real projecting eaves, a folded hip, exposed timber
    /// underside and tiled arris. The upper hall rests on a separate clerestory.
    fn pitched(&mut self, p: Vec3, width: f32, depth: f32, rise: f32, hip: f32, color: Color) {
        self.pitched_along(p, [width, depth], rise, hip, color, false);
    }

    fn pitched_along(
        &mut self,
        p: Vec3,
        span: [f32; 2],
        rise: f32,
        hip: f32,
        color: Color,
        crosswise: bool,
    ) {
        let [width, depth] = span;
        let along = if crosswise { Vec3::Z } else { Vec3::X };
        let away = if crosswise { Vec3::X } else { Vec3::Z };
        let local = |x, y, z| along * x + Vec3::Y * y + away * z;
        let len = width * 0.5;
        // Preserve the long street eaves, spend fewer strips on straight gables.
        let n = if hip == 0. {
            3
        } else if self.low {
            4
        } else {
            7
        };
        let m = 3;
        let crown = len - hip;
        for side in [-1., 1.] {
            let shape = |s: f32, t: f32| {
                let curl = s.abs().powi(5) * (1. - t).powi(2) * (if hip > 0. { 5.4 } else { 0.7 });
                p + local(
                    s * (len - hip * t),
                    rise * (0.47 * t + 0.53 * t * t) + curl,
                    side * (1. - t) * depth * 0.5,
                )
            };
            for i in 0..n {
                let s = |i| 2. * i as f32 / n as f32 - 1.;
                let (a, b) = (s(i), s(i + 1));
                for j in 0..m {
                    let t = j as f32 / m as f32;
                    let t1 = (j + 1) as f32 / m as f32;
                    self.roof.poly(
                        &[shape(a, t), shape(b, t), shape(b, t1), shape(a, t1)],
                        shade(color, 0.90 + 0.10 * t),
                    );
                }
                let (l, r) = (shape(a, 0.), shape(b, 0.));
                let inset = local(0., -3.5, -side * 17.);
                self.wood
                    .poly(&[l, r, r + inset, l + inset], shade(OAK, 0.51));
                self.roof.poly(
                    &[l, r, r - Vec3::Y * 2.2, l - Vec3::Y * 2.2],
                    shade(color, 0.82),
                );
                self.trim.poly(
                    &[
                        l - Vec3::Y * 2.2,
                        r - Vec3::Y * 2.2,
                        r - Vec3::Y * 3.,
                        l - Vec3::Y * 3.,
                    ],
                    DEEP,
                );
            }
            // Scalloped tile ends along the eaves, flush at the seam.
            // Outer slopes already carry a calibrated roof normal map. Keep
            // physical tile caps at street level, not along hidden rear slopes.
            let front = if crosswise {
                -1.
            } else if p.z < 695. {
                1.
            } else {
                -1.
            };
            if !self.low && side == front && p.y < 110. {
                let count = (width / 5.0) as i32;
                for j in 0..count {
                    let s = ((j as f32 + 0.5) / count as f32) * 2. - 1.;
                    let end = shape(s, 0.) + away * side * 0.19;
                    let q = shape(s, 1.);
                    let start = end + Vec3::Y * 0.44;
                    let v = along * 0.73;
                    self.roof.poly(
                        &[
                            start - v,
                            start + v,
                            start + v * 0.78 - Vec3::Y * 1.48,
                            start - v * 0.78 - Vec3::Y * 1.48,
                        ],
                        shade(color, 1.23),
                    );
                    if j % 5 == 0 {
                        let mut a = start;
                        for k in 1..=m {
                            let b = if k == m {
                                q
                            } else {
                                shape(s, k as f32 / m as f32) + Vec3::Y * 0.44
                            };
                            self.roof.poly(
                                &[a - v * 0.6, a + v * 0.6, b + v * 0.55, b - v * 0.55],
                                shade(color, 1.15),
                            );
                            a = b;
                        }
                    }
                }
            }
            for end in [-1., 1.] {
                let top = p + local(end * crown, 0., 0.);
                for j in 0..m {
                    let a = shape(end, j as f32 / m as f32);
                    let b = shape(end, (j + 1) as f32 / m as f32);
                    let offset = along * end * 1.3;
                    if hip > 0. {
                        self.roof.poly(&[a, b, top], shade(color, 0.89));
                    } else {
                        self.lime.poly(&[a, b, top], shade(CHALK, 0.68));
                    }
                    self.roof.poly(
                        &[a - offset, b - offset, b + Vec3::Y * 1.8, a + Vec3::Y * 1.8],
                        shade(color, 1.17),
                    );
                    self.roof.poly(
                        &[a + offset, b + offset, b + Vec3::Y * 1.8, a + Vec3::Y * 1.8],
                        color,
                    );
                }
            }
        }
        self.roof.block(
            p + Vec3::Y * (rise + 0.8),
            local(2. * crown + 3., 3., 3.5),
            shade(color, 1.23),
        );
        if hip > 0. {
            for sign in [-1., 1.] {
                let at = p + local(sign * crown, rise, 0.);
                let profile = [(0., -0.3), (4., 1.3), (6.3, 6.8), (0., 4.), (-5., 2.3)];
                for i in 0..profile.len() - 1 {
                    let (x, y) = profile[i];
                    let (u, v) = profile[i + 1];
                    let a = at + local(sign * x, y, 0.);
                    let b = at + local(sign * u, v, 0.);
                    self.roof.poly(
                        &[
                            a - away * 1.14,
                            b - away * 1.14,
                            b + away * 1.14,
                            a + away * 1.14,
                        ],
                        shade(color, 1.17),
                    );
                    for k in [-1., 1.] {
                        let off = away * k * 1.14;
                        self.roof
                            .poly(&[at + off + Vec3::Y * 1.6, a + off, b + off], color);
                    }
                }
            }
        }
    }

    // The long ridge follows the wall instead of running east-west across the
    // arch. The street remains open through the exact server-side gate width.
    fn watchhouse(&mut self) {
        use lantern_vale::world::{GATE_X, GATE_Z};
        let center = vec3(GATE_X, 0., GATE_Z);
        let wall = Face {
            origin: center,
            across: Vec3::Z,
            out: Vec3::X,
        };
        wall.beam(
            self.lime,
            [0., 101., 0.],
            [104., 30., 44.],
            shade(CHALK, 0.92),
        );
        for facing in [-1., 1.] {
            let f = Face {
                origin: center + Vec3::X * facing * 22.,
                across: -Vec3::Z * facing,
                out: Vec3::X * facing,
            };
            for u in [-40., -20., 0., 20., 40.] {
                self.window(f.shifted(u, 102., 0.), 14.4, 16., u == 0.);
            }
            for i in 0..6 {
                let u = (i as f32 - 2.5) * 20.;
                f.beam(self.wood, [u, 101., 1.5], [3.1, 31., 3.8], TERRA);
                f.beam(self.wood, [u, 112., 2.8], [8.7, 4., 4.1], OAK);
                f.beam(self.wood, [u, 114., 5.2], [5., 3.5, 17.], STAIN);
            }
            for y in [87., 115.5] {
                f.beam(self.wood, [0., y, 2.], [113., 3.2, 6.], STAIN);
                f.panel(self.trim, 0., y, 5.2, 111., 0.57, BRASS);
            }
            // Bracketed, projecting gallery with a low pierced balustrade.
            f.beam(self.wood, [0., 89., 6.], [110., 2., 15.5], OAK);
            f.beam(self.wood, [0., 97., 12.], [109., 1.4, 1.6], STAIN);
            // Pierced gallery: slats between two continuous rails. The back
            // of each slat faces the solid wall so only three planes are needed.
            for i in -10..=10 {
                let q = f.shifted(i as f32 * 5.25, 93., 12.);
                q.panel(self.wood, 0., 0., 0.67, 1.23, 8.5, TERRA);
                if self.low {
                    continue;
                }
                for k in [-0.61, 0.61] {
                    self.wood.poly(
                        &[
                            q.at(k, -4., 0.66),
                            q.at(k, 4., 0.66),
                            q.at(k, 4., -0.6),
                            q.at(k, -4., -0.6),
                        ],
                        STAIN,
                    );
                }
            }
            for sign in [-1., 1.] {
                let edge = f.shifted(sign * 45., 0., 2.1);
                edge.beam(self.brick, [0., 37.5, 0.], [15.6, 5., 5.], SAND);
                edge.beam(
                    self.brick,
                    [0., 21.2, 0.],
                    [12.5, 29., 4.],
                    shade(SAND, 0.81),
                );
                for j in 0..5 {
                    edge.panel(
                        self.brick,
                        0.,
                        10.8 + j as f32 * 5.5,
                        2.08,
                        12.7,
                        5.,
                        shade(SAND, 0.84 + hash(j) * 0.15),
                    );
                }
                let lamp = f.at(53. * sign, 48., 6.);
                f.beam(self.wood, [53. * sign, 65., 4.], [1.9, 2.1, 12.], OAK);
                f.beam(self.wood, [53. * sign, 62.5, 6.], [0.61, 4.3, 0.61], OAK);
                market::lantern_body(self.trim, lamp, 5.5, self.low || facing > 0.);
            }
        }
        self.pitched_along(
            center + Vec3::Y * 118.,
            [141., 82.],
            29.,
            26.,
            shade(SLATE, 0.96),
            true,
        );
    }
    fn window(&mut self, f: Face, w: f32, h: f32, lit: bool) {
        // Low uses an offscreen depth buffer. Give the planes real relief
        // instead of stacking near-coplanar mullions over the parchment.
        let f = f.shifted(0., 0., if self.low { 0.56 } else { 0. });
        if !self.low {
            f.panel(self.trim, 0., 0., 0.32, w + 3., h + 3., DEEP);
        }
        f.panel(self.wood, 0., 0., 0.87, w + 1.45, h + 1.6, OAK);
        let pane = if lit {
            shade(PARCHMENT, 0.74)
        } else {
            Color::new(0.091, 0.107, 0.105, 1.)
        };
        f.panel(self.trim, 0., 0., 1.58, w - 1., h - 1., pane);
        for i in [-1., 1.] {
            f.panel(self.wood, i * w * 0.25, 0., 2.34, 0.65, h - 0.75, STAIN);
            f.panel(self.wood, 0., i * h * 0.27, 2.34, w - 0.5, 0.81, STAIN);
        }
        // A sloping plank sill with a dark cut under the drip. No inward
        // face against the plaster or bottom face hidden inside the wall.
        let seat = f.shifted(0., -h * 0.5 - 0.59, 0.);
        let r = w * 0.5 + 1.35;
        // Back alleys and the tiny clerestory retain a sill profile,
        // but three concealed return faces per window are unnecessary.
        if h <= 16. || (!lit && self.low) {
            seat.panel(self.wood, 0., -0.86, 2.73, r * 2., 1.38, OAK);
            f.panel(self.wood, 0., 0., 2.34, 0.83, h - 0.4, STAIN);
            return;
        }
        seat.panel(self.wood, 0., -0.86, 2.73, r * 2., 1.38, shade(OAK, 0.81));
        self.wood.poly(
            &[
                seat.at(-r, 0., 0.),
                seat.at(r, 0., 0.),
                seat.at(r, -0.18, 2.74),
                seat.at(-r, -0.18, 2.74),
            ],
            shade(OAK, 1.16),
        );
        for k in [-r, r] {
            self.wood.poly(
                &[
                    seat.at(k, 0., 0.),
                    seat.at(k, -0.18, 2.73),
                    seat.at(k, -1.53, 2.73),
                ],
                STAIN,
            );
        }
        f.panel(self.wood, 0., 0., 2.34, 0.83, h - 0.4, STAIN);
        if !self.low && lit && h >= 20. {
            for i in [-3., -1., 1., 3.] {
                f.panel(self.wood, i * w * 0.125, 0., 2.34, 0.61, h - 0.84, STAIN);
                for dir in [-1., 1.] {
                    f.panel(
                        self.wood,
                        i * w * 0.125,
                        dir * h * 0.39,
                        2.34,
                        w * 0.137,
                        0.78,
                        STAIN,
                    );
                }
            }
        }
    }

    fn entrance(&mut self, f: Face, w: f32, h: f32) {
        f.panel(self.trim, 0., h / 2., 0.69, w + 4., h + 2.4, DEEP);
        f.beam(self.wood, [0., h + 1.6, 1.4], [w + 8., 3.5, 4.], STAIN);
        for side in [-1., 1.] {
            let u = side * w * 0.25;
            f.panel(self.wood, u, h / 2., 1.56, w * 0.47, h - 0.4, OAK);
            f.beam(
                self.wood,
                [side * (w * 0.5 + 1.), h / 2., 1.1],
                [3., h, 3.2],
                STAIN,
            );
            for v in [h * 0.12, h * 0.44, h * 0.83] {
                f.panel(self.wood, u, v, 2.38, w * 0.46, 2.8, STAIN);
                for x in [-0.16, 0., 0.16] {
                    f.panel(self.trim, u + w * x, v, 2.97, 0.86, 0.86, BRASS);
                }
            }
            let knob = f.at(side * 3.0, h * 0.52, 2.93);
            for j in 0..8 {
                let at = |i: usize, r: f32| {
                    let t = i as f32 * TAU / 8.;
                    knob + f.across * t.cos() * r + Vec3::Y * t.sin() * r
                };
                self.trim.poly(
                    &[at(j, 1.4), at(j + 1, 1.4), at(j + 1, 0.81), at(j, 0.81)],
                    BRASS,
                );
            }
        }
    }

    fn column(&mut self, f: Face, h: f32) {
        let n = if self.low { 6 } else { 10 };
        f.beam(self.brick, [0., 2.6, 0.], [8.4, 5.2, 8.4], SAND);
        if !self.low {
            f.beam(self.brick, [0., 6., 0.], [6.8, 1.7, 6.8], shade(SAND, 0.84));
        }
        for j in 0..n {
            let rim = |i, r| {
                let t = i as f32 * TAU / n as f32;
                (f.across * t.cos() + f.out * t.sin()) * r
            };
            let base = f.at(0., if self.low { 5.1 } else { 6.5 }, 0.);
            let top = f.at(0., h - 4., 0.);
            self.wood.poly(
                &[
                    base + rim(j, 2.67),
                    base + rim(j + 1, 2.67),
                    top + rim(j + 1, 2.35),
                    top + rim(j, 2.35),
                ],
                TERRA,
            );
        }
        f.beam(self.wood, [0., h - 4.4, 0.], [7.7, 3.6, 7.6], STAIN);
        f.beam(self.wood, [0., h - 2.8, 0.], [15.3, 2.6, 6.6], OAK);
        f.beam(self.wood, [0., h - 1.3, -2.6], [5.3, 2.65, 21.5], STAIN);
        if !self.low {
            for side in [-1., 1.] {
                f.beam(
                    self.wood,
                    [side * 5.7, h - 1.4, 0.],
                    [5.4, 2.1, 8.4],
                    shade(TERRA, 0.85),
                );
            }
        }
    }

    fn shell(&mut self, index: usize, height: f32, porch: f32) -> Face {
        let (x, z, w, d) = BUILDINGS[index];
        let sign = if z < 690. { 1. } else { -1. };
        let f = Face {
            origin: vec3(x, 0., z + sign * d * 0.5),
            across: Vec3::X * sign,
            out: Vec3::Z * sign,
        };
        // Pull the plaster inside the existing footprint; the portico remains
        // physically at its street edge. No columns are placed on a walkable tile.
        let center = -(d + porch) * 0.5;
        f.beam(self.brick, [0., 3.5, -d / 2.], [w + 4., 7., d + 3.], SAND);
        f.beam(
            self.brick,
            [0., 7.6, -d / 2.],
            [w + 5.2, 1.3, d + 4.],
            shade(SAND, 0.82),
        );
        f.beam(
            self.lime,
            [0., (height + 8.) * 0.5, center],
            [w, height - 8., d - porch],
            CHALK,
        );
        f.beam(
            self.wood,
            [0., height - 1., -d / 2.],
            [w + 1.8, 4., d + 1.7],
            STAIN,
        );
        for side in [-1., 1.] {
            let q = Face {
                origin: f.at(w * side * 0.5, 0., center),
                across: -side * f.out,
                out: side * f.across,
            };
            q.beam(
                self.brick,
                [0., 12., 0.7],
                [d - porch + 1.4, 8., 1.6],
                shade(SAND, 0.88),
            );
            for u in [-1., 1.] {
                let span = d - porch;
                self.window(
                    q.shifted(u * span * 0.235, 32., 0.),
                    span * 0.245,
                    20.,
                    false,
                );
                q.beam(
                    self.wood,
                    [u * (span / 2. - 1.2), (height + 7.) * 0.5, 0.6],
                    [2.6, height - 7., 2.3],
                    OAK,
                );
            }
        }
        for u in [-1., 0., 1.] {
            let back = Face {
                origin: f.at(u * w * 0.30, 32., -d),
                across: -f.across,
                out: -f.out,
            };
            if self.low {
                // Solid shutters on the back wall need just the panel,
                // shutter field and central rail on the economy profile.
                back.panel(self.wood, 0., 0., 0.52, w * 0.123 + 1.5, 17.8, OAK);
                back.panel(self.trim, 0., 0., 1.3, w * 0.123 - 1., 15., DEEP);
                back.panel(self.wood, 0., 0., 2., 0.93, 16., TERRA);
            } else {
                self.window(back, w * 0.123, 16., false);
            }
        }
        self.weathered_footings(index, f, porch, height);
        f
    }

    /// A paved forecourt joins the four shops to the east road. The outside edge
    /// blends into dirt instead of replacing it with a perfectly clipped lawn.
    fn court(&mut self) {
        let tx = self.paving.tiling;
        self.paving.tiling = 49.;
        let base = Color::new(0.95, 0.91, 0.85, 1.);
        let knots = [
            (180., 613., 774.),
            (229., 564., 814.),
            (300., 563., 846.),
            (353., 568., 834.),
            (403., 548., 848.),
            (488., 533., 829.),
            (568., 557., 840.),
            (620., 579., 826.),
            (677., 572., 832.),
            (710., 580., 809.),
            (742., 623., 757.),
        ];
        for pair in knots.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            let at = |(x, a, b): (f32, f32, f32), t: f32| vec3(x, 0.51, a * (1. - t) + b * t);
            // Blotchy lime residue follows wheel tracks, draining towards the
            // shop thresholds. Surface, curb and through-route share one plane.
            for band in [0., 0.11, 0.26, 0.37, 0.51, 0.62, 0.76, 0.89, 1.].windows(2) {
                let (l, r) = (band[0], band[1]);
                self.paving
                    .poly(&[at(a, l), at(a, r), at(b, r), at(b, l)], base);
                let n = self.paving.vertices.len();
                for (v, t) in self.paving.vertices[n - 4..].iter_mut().zip([l, r, r, l]) {
                    let p = v.position;
                    let wet = super::ridges::field(p.x / 74., p.z / 37.);
                    let silt = super::ridges::field(p.x / 63. + 2., p.z / 51.);
                    let run = ((p.z - 695.).abs() - 18.).abs();
                    let wear = (1. - run / 14.).max(0.);
                    let c = shade(base, 0.76 + 0.31 * silt - 0.15 * wet + 0.09 * wear);
                    v.color = Color::new(
                        c.r * (1. - 0.07 * wet),
                        c.g,
                        c.b * (1. - 0.16 * silt),
                        if t == 0. || t == 1. { 0. } else { 1. },
                    )
                    .into();
                }
            }
        }
        // The two doorways have running-bond limestone thresholds. Flanking
        // courses close off the old drain and lead to the central brass setting.
        for (x, w, z0, z1) in [(480., 58., 613., 656.), (271., 39., 611., 639.)] {
            let rows = if self.low { 5 } else { 6 };
            let h = (z1 - z0) / rows as f32;
            for j in 0..rows {
                let z = z0 + j as f32 * h;
                let step = w * 0.23;
                let mut u = 0.0_f32;
                for i in 0..6 {
                    let next = if i == 0 && j % 2 == 0 {
                        step * 0.5
                    } else {
                        (u + step).min(w)
                    };
                    if next - u > 0.7 {
                        self.brick.rect(
                            x - w * 0.5 + u + 0.14,
                            z,
                            0.67,
                            next - u - 0.28,
                            h - 0.22,
                            shade(SAND, 0.86 + hash(j * 31 + i + 34) * 0.13),
                        );
                    }
                    u = next;
                }
            }
        }
        self.processional_stone();
        self.paving.tiling = tx;
        // Soft contact beneath the bases is also visible on Low with no sun map.
        for (x, z, w, d) in BUILDINGS.into_iter().take(4) {
            contact(self.trim, x, z, w + 3., d + 3., 18., 0.74, 0.51);
        }
        for c in lantern_vale::world::MARKET_COUNTERS {
            contact(self.trim, c.x, c.z, c.w * 0.81, c.d * 0.9, 13., 0.79, 0.48);
        }
        contact(self.trim, 604., 610., 24., 15.5, 11., 0.82, 0.39);
    }

    fn fittings(&mut self) {
        // Drifting incense and a hanging sign would both compete with the
        // interaction prompt; keep that approach free and group ornaments
        // over the short side lane instead.
        let (x0, z0, w0, d0) = BUILDINGS[0];
        let (x1, z1, w1, d1) = BUILDINGS[1];
        let a = vec3(x1 + w1 / 2. - 2.1, 68., z1 + d1 / 2. - 7.);
        let b = vec3(x0 - w0 / 2. + 2.1, 65., z0 + d0 / 2. - 7.);
        let span = |t: f32| a.lerp(b, t) - Vec3::Y * (t * PI).sin() * 4.5;
        for i in 0..10 {
            let left = span(i as f32 * 0.1);
            let right = span((i + 1) as f32 * 0.1);
            self.trim.poly(
                &[left, right, right - Vec3::Y * 0.61, left - Vec3::Y * 0.61],
                DEEP,
            );
        }
        for t in [0.20, 0.51, 0.82] {
            let top = span(t);
            self.wood
                .block(top - Vec3::Y * 1.38, vec3(0.39, 3.2, 0.39), STAIN);
            market::lantern_body(self.trim, top - Vec3::Y * 10.1, 3.3, true);
        }
        let f = Face {
            origin: vec3(x1, 0., z1 + d1 / 2.),
            across: Vec3::X,
            out: Vec3::Z,
        };
        // Display ceramics, weathered pickets, a copper sun motif and a curtain
        // kept within the existing inn footprint.
        let ceramics = [MALACHITE, Color::new(0.55, 0.29, 0.20, 1.), CHALK];
        for (j, pigment) in ceramics.into_iter().enumerate() {
            market::jar(
                self.trim,
                f.at(12. + j as f32 * 11., 23.58, -4.5),
                3.4,
                7.2 + j as f32 * 1.59,
                pigment,
                self.low,
            );
        }
        f.beam(self.wood, [-43., 60., 3.], [2.3, 2.3, 20.], STAIN);
        f.beam(self.wood, [-43., 45.4, 10.], [1.8, 23.6, 13.], OAK);
        for sign in [-1., 1.] {
            let sign_face = Face {
                origin: f.at(-43. + sign * 0.95, 45.4, 10.),
                across: -Vec3::Z * sign,
                out: Vec3::X * sign,
            };
            sign_face.panel(self.trim, 0., 0., 0.15, 11., 21., MALACHITE);
            for z in [-1., 1.] {
                sign_face.panel(self.trim, 0., z * 8.5, 0.36, 9., 0.7, BRASS);
                f.beam(
                    self.wood,
                    [-43., 58.1, 10. + z * 4.],
                    [0.69, 3.6, 0.69],
                    OAK,
                );
            }
            for k in 0..8 {
                let at = |i: i32, r: f32| {
                    let ang = i as f32 * PI / 4.;
                    sign_face.at(ang.cos() * r, ang.sin() * r, 0.54)
                };
                self.trim.poly(
                    &[at(k, 4.), at(k + 1, 4.), at(k + 1, 2.79), at(k, 2.79)],
                    PARCHMENT,
                );
            }
        }
    }

    fn inn(&mut self) {
        let (x, z, w, d) = BUILDINGS[1];
        let f = self.shell(1, 71., 10.5);
        self.dressed_steps(f.shifted(-19., 0., 0.), 32.);
        self.entrance(f.shifted(-19., 8.3, -10.5), 28., 45.);
        self.window(f.shifted(21., 36., -10.5), 32., 24., true);
        for u in [-49., 1., 49.] {
            f.beam(self.wood, [u, 38., -1.], [4., 61., 4.3], STAIN);
        }
        // Split reed shutter, rolled up only over the service counter.
        for j in 0..if self.low { 6 } else { 15 } {
            let y = 65. - j as f32 * (if self.low { 2.3 } else { 0.91 });
            f.panel(
                self.wood,
                23.,
                y,
                1.3,
                38.,
                if self.low { 2.1 } else { 0.82 },
                shade(CHALK, 0.83 + hash(j) * 0.15),
            );
        }
        for u in [9., 37.] {
            f.panel(self.trim, u, 59., 1.6, 0.55, 14., DEEP);
        }
        f.beam(self.wood, [23., 51.6, 1.3], [39., 2.8, 3.3], OAK);
        f.beam(self.wood, [23., 22., -5.2], [41., 3.1, 12.], OAK);
        f.beam(self.wood, [0., 68., 0.], [w + 6., 5.2, 4.9], OAK);
        f.beam(self.brick, [-29., 83., -56.], [12., 30., 13.], SAND);
        f.beam(
            self.brick,
            [-29., 99., -56.],
            [15.6, 4., 15.7],
            shade(SAND, 0.84),
        );
        self.pitched(
            vec3(x, 72., z),
            w + 12.,
            d + 19.,
            26.,
            0.,
            Color::new(0.79, 0.66, 0.57, 1.),
        );
    }

    /// A recessed stone arcade formed from tangent arch segments. The interior
    /// and soffit are both present; there is no painted-on or opaque portal.
    fn arcade(&mut self, f: Face, w: f32, count: i32, h: f32) {
        let bay = (w - 7.) / count as f32;
        let r = bay / 2. - 3.2;
        for i in 0..=count {
            let u = (i as f32 - count as f32 / 2.) * bay;
            f.beam(self.brick, [u, 23., -3.], [6.5, 30., 7.], shade(SAND, 0.69));
            f.beam(self.brick, [u, 37., -3.], [8.6, 3., 9.4], CHALK);
            f.beam(self.brick, [u, 10., -3.], [9., 4., 9.2], shade(SAND, 0.87));
        }
        let n = if self.low { 6 } else { 9 };
        for i in 0..count {
            let u = (i as f32 + 0.5 - count as f32 / 2.) * bay;
            let at = |j: i32, delta: f32, d: f32| {
                let t = PI * j as f32 / n as f32;
                f.at(u + (r + delta) * t.cos(), 38. + (16. + delta) * t.sin(), d)
            };
            for j in 0..n {
                let (l, r) = (at(j, 0., 0.5), at(j + 1, 0., 0.5));
                let (a, b) = (at(j, 3.2, 0.5), at(j + 1, 3.2, 0.5));
                // Radial joints and worn arrises read as blocks, not a
                // concentric stripe painted on a flat wall.
                let inset = |p: Vec3, q: Vec3| p.lerp(q, 0.026);
                let (l, r, a, b) = (inset(l, r), inset(r, l), inset(a, b), inset(b, a));
                let front = f.out * (0.43 + hash((i * 41 + j + 17) as u32) * 0.19);
                let c = shade(SAND, 0.66 + hash((j * 5 + i * 29 + 8) as u32) * 0.24);
                self.brick
                    .poly(&[l + front, r + front, b + front, a + front], c);
                self.brick
                    .poly(&[l + front, r + front, r, l], shade(c, 0.65));
                for (inside, outside) in [(l, a), (r, b)] {
                    self.brick.poly(
                        &[inside + front, outside + front, outside, inside],
                        shade(c, 0.6),
                    );
                }
                self.brick.poly(
                    &[l, r, at(j + 1, 0., -18.), at(j, 0., -18.)],
                    shade(c, 0.57 - 0.16 * (j as f32 / n as f32 - 0.5).abs()),
                );
                let flat = |p: Vec3| vec3(p.x, h, p.z);
                self.lime
                    .poly(&[a, b, flat(b), flat(a)], shade(CHALK, 0.84));
                let last = self.lime.vertices.len();
                for v in &mut self.lime.vertices[last - 2..] {
                    v.color = shade(CHALK, 0.45).into();
                }
            }
            let k = f.shifted(u, 55.25, 0.91);
            self.lime.poly(
                &[
                    k.at(-1.65, -1.45, 0.),
                    k.at(1.65, -1.45, 0.),
                    k.at(2.18, 2.1, 0.),
                    k.at(-2.18, 2.1, 0.),
                ],
                shade(SAND, 0.75),
            );
        }
    }

    fn traders(&mut self, index: usize) {
        let (x, z, w, d) = BUILDINGS[index];
        let tall = index == 3;
        let height = if tall { 98. } else { 66. };
        let f = self.shell(index, height, 18.);
        self.arcade(f, w, 3, 63.);
        if tall {
            self.post_return(f, w, d);
            self.post_arcade_floor(f, w);
        }
        self.entrance(f.shifted(0., 8.3, -18.), 25., 45.);
        self.dressed_steps(f, 32.);
        for side in [-1., 1.] {
            self.window(f.shifted(side * (w - 7.) / 3., 31., -18.), 23., 21., true);
        }
        f.beam(self.brick, [0., 63., -2.], [w + 2., 3.4, 10.], SAND);
        if tall {
            self.post_oriel(f, w);
            for side in [-1., 1.] {
                let wall = Face {
                    origin: vec3(x + side * w * 0.5, 0., z),
                    across: -side * Vec3::Z,
                    out: side * Vec3::X,
                };
                wall.beam(self.wood, [0., 65., 1.], [d + 6., 3., 4.], OAK);
                for i in -1..=1 {
                    self.window(wall.shifted(i as f32 * 24., 80., 0.), 16., 18., i == 0);
                }
                // The post and its drying rails occupy the west return wall.
                if side < 0. {
                    continue;
                }
                // Cantilevered textile display on the solid return wall.
                let s = wall.shifted(16., 62., 3.);
                s.beam(self.wood, [0., 0., 0.], [25., 1.6, 2.], STAIN);
                for (width, tint, off) in [
                    (22., Color::new(0.50, 0.20, 0.14, 1.), 0.),
                    (19., BRASS, 0.3),
                    (17., MALACHITE, 0.6),
                ] {
                    s.panel(self.trim, 0., -18., off, width, 36. - off * 6., tint);
                }
                for j in 0..3 {
                    let t = -8. - j as f32 * 10.;
                    self.trim.poly(
                        &[
                            s.at(-4.8, t, 0.7),
                            s.at(0., t - 4.6, 0.7),
                            s.at(4.8, t, 0.7),
                            s.at(0., t + 4.6, 0.7),
                        ],
                        BRASS,
                    );
                }
            }
            f.beam(self.wood, [0., 97., 2.], [w + 3., 4., 9.], OAK);
            self.pitched(vec3(x, 99., z), w + 11., d + 18., 15., 0., SLATE);
        } else {
            // A low flat-roofed caravan stop with a raised stairwell and open
            // timber pergola, contrasting the inn's deeply pitched slate.
            f.beam(
                self.brick,
                [0., 68., -d * 0.5],
                [w + 4.2, 4.9, d + 6.],
                SAND,
            );
            for side in [-1., 1.] {
                f.beam(
                    self.lime,
                    [0., 73., d * (side - 1.) * 0.5],
                    [w, 7., 3.],
                    CHALK,
                );
                f.beam(
                    self.lime,
                    [side * (w * 0.5 - 1.4), 73., -d * 0.5],
                    [3., 7., d - 1.],
                    CHALK,
                );
                for v in [-10., -45.] {
                    f.beam(self.wood, [side * 23., 78., v], [2.6, 18., 2.6], OAK);
                }
                f.beam(self.wood, [side * 23., 85., -27.], [3.1, 3., 46.], STAIN);
            }
            self.terrace(f, w, d);
            for j in 0..6 {
                f.beam(
                    self.wood,
                    [0., 85.1, -7. - j as f32 * 8.7],
                    [55., 2.8, 2.1],
                    OAK,
                );
            }
        }
    }
}

// Single feathered perimeter, no additional shadow map allocation or pass.
fn contact(
    b: &mut Builder,
    x: f32,
    z: f32,
    w: f32,
    d: f32,
    spread: f32,
    height: f32,
    darkness: f32,
) {
    let p = vec3(x, height, z);
    let tone = Color::new(0.04, 0.034, 0.024, darkness);
    b.rect(x - w * 0.5, z - d * 0.5, height, w, d, tone);
    let corner = |k: usize, s: f32| {
        let (i, j) = [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)][k % 4];
        p + vec3(i * (w * 0.5 + s), 0., j * (d * 0.5 + s))
    };
    for i in 0..4 {
        b.poly(
            &[
                corner(i, 0.),
                corner(i, spread),
                corner(i + 1, spread),
                corner(i + 1, 0.),
            ],
            tone,
        );
        let len = b.vertices.len();
        b.vertices[len - 3].color[3] = 0;
        b.vertices[len - 2].color[3] = 0;
    }
}

pub(super) fn build(
    lime: &mut Builder,
    paving: &mut Builder,
    roof: &mut Builder,
    brick: &mut Builder,
    wood: &mut Builder,
    trim: &mut Builder,
    low: bool,
) {
    let scales = (brick.tiling, roof.tiling, wood.tiling);
    let lime_scale = lime.tiling;
    lime.tiling = 61.;
    brick.tiling = 36.;
    roof.tiling = 42.;
    wood.tiling = 38.;
    let mut district = District {
        lime,
        paving,
        roof,
        brick,
        wood,
        trim,
        low,
    };
    district.court();
    district.bell_hall();
    district.fittings();
    district.inn();
    district.traders(2);
    district.traders(3);
    district.watchhouse();
    (brick.tiling, roof.tiling, wood.tiling) = scales;
    lime.tiling = lime_scale;
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{GATE_HALF_DOOR, GATE_X, GATE_Z, Point, walkable};

    fn meshes(low: bool) -> Vec<Mesh> {
        let [
            mut lime,
            mut paving,
            mut tile,
            mut stone,
            mut wood,
            mut trim,
        ] = std::array::from_fn(|_| Builder::new());
        build(
            &mut lime,
            &mut paving,
            &mut tile,
            &mut stone,
            &mut wood,
            &mut trim,
            low,
        );
        super::super::trade_gate(&mut trim, &mut stone, low);
        [lime, paving, tile, stone, wood, trim]
            .into_iter()
            .flat_map(Builder::finish)
            .collect()
    }

    #[test]
    fn roofs_match_follow_camera_and_open_routes_stay_clear() {
        for low in [true, false] {
            let scene = meshes(low);
            let mut tops = [0.0_f32; 4];
            for v in scene.iter().flat_map(|mesh| &mesh.vertices) {
                let p = v.position;
                assert!(p.is_finite() && v.uv.is_finite() && v.normal.is_finite());
                // The approach from the new-game position is playable beneath
                // rooflines and through the entire authoritative arch opening.
                if p.y > 1. && p.y < 40. {
                    assert!(!(370. ..=720.).contains(&p.x) || !(662. ..=718.).contains(&p.z));
                    assert!(
                        (p.x - GATE_X).abs() > 27. || (p.z - GATE_Z).abs() >= GATE_HALF_DOOR - 8.
                    );
                    if p.x < 710. && p.y < 30. {
                        assert!(
                            !walkable(Point::new(p.x, p.z)),
                            "solid scenery outside footprint at {p:?}"
                        );
                    }
                }
                for (i, &(x, z, w, d)) in BUILDINGS.iter().take(4).enumerate() {
                    if (p.x - x).abs() <= w * 0.5 + 11. && (p.z - z).abs() <= d * 0.5 + 11. {
                        tops[i] = tops[i].max(p.y);
                    }
                }
            }
            for (i, height) in tops.into_iter().enumerate() {
                let slack = building_height(i) - height;
                assert!((0. ..=3.).contains(&slack), "building {i} has top {height}");
            }
        }
    }

    #[test]
    fn bell_and_court_read_on_both_presets_without_blocking_the_opening() {
        use lantern_vale::{
            navigation,
            world::{CHAPTER_START, ELDER, GATE_WALKUP},
        };
        for low in [true, false] {
            let scene = meshes(low);
            let positions = scene
                .iter()
                .flat_map(|m| m.vertices.iter().map(|v| v.position));
            let suspended_bell = positions
                .clone()
                .filter(|p| {
                    (p.x - 480.).abs() <= 14.2
                        && (94. ..=107.7).contains(&p.y)
                        && (541. ..=572.).contains(&p.z)
                })
                .count();
            assert!(
                suspended_bell >= 140,
                "belfry must have a real cast silhouette"
            );
            assert!(
                positions
                    .clone()
                    .filter(|p| (p.x - 480.).abs() < 42.
                        && (0.83..0.89).contains(&p.y)
                        && (630. ..=738.).contains(&p.z))
                    .count()
                    > 100
            );
            for waypoint in [Point::new(480., 641.), Point::new(480., 715.), ELDER] {
                assert!(walkable(waypoint));
                assert!(navigation::plan(CHAPTER_START, waypoint).is_some());
                assert!(navigation::plan(waypoint, GATE_WALKUP).is_some());
            }
        }
    }

    #[test]
    fn low_reduces_plaza_geometry_without_losing_the_silhouette() {
        let count = |low| {
            let scene = meshes(low);
            for mesh in &scene {
                assert!(mesh.indices.len() < 3800);
                assert!(
                    mesh.indices
                        .iter()
                        .all(|&i| usize::from(i) < mesh.vertices.len())
                );
            }
            scene.iter().map(|m| m.indices.len() / 3).sum::<usize>()
        };
        let (low, enhanced) = (count(true), count(false));
        println!("Jade architecture: {low} triangles on Low, {enhanced} on Enhanced.");
        assert!(low * 4 < enhanced * 3);
        assert!(enhanced < 16_000);
    }
}
