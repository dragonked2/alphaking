//! Dressed iron, oxblood leather, salt-stained flax and indigo.
//! Surface maps, worn edges and raised seams are generated during loading.
use super::*;
use std::f32::consts::{PI, TAU};
pub(super) const RED: u32 = 0x874331;
const PATINA: u32 = 0x625a4b;
const EMBER: u32 = 0xff7225;
const FLAME: u32 = 0xffbb51;
const STEEP: u32 = 0x32383d;

pub(super) fn material(dye: u32) -> (usize, f32) {
    match dye {
        GOLD | EDGE | PATINA => (0, -27.),
        INK | SLATE | STEEL | STEEP => (1, -29.),
        LACQUER => (2, -32.),
        ROBE | RED => (3, -31.),
        IVORY => (4, -29.),
        BLACK => (5, -32.),
        FLAME | EMBER => (6, -6.),
        _ => (7, -29.),
    }
}

fn mottling(x: f32, y: f32) -> f32 {
    let value = |dx: u32, dy: u32| {
        let a = (x as u32 + dx).wrapping_mul(41561) ^ (y as u32 + dy).wrapping_mul(266071);
        let h = a.wrapping_mul(0xb5297a4d);
        let k = (h ^ (h >> 13)).wrapping_mul(0x68e31da4);
        ((k ^ (k >> 9)) & 0xffff) as f32 / 65535.
    };
    let u = ease(x.fract());
    let v = ease(y.fract());
    let a = value(0, 0) * (1. - u) + value(1, 0) * u;
    let b = value(0, 1) * (1. - u) + value(1, 1) * u;
    a * (1. - v) + b * v
}
pub(super) fn atlas() -> Image {
    let mut image = Image::gen_image_color(512, 256, WHITE);
    for y in 0..128usize {
        for x in 0..128usize {
            let u = x as f32;
            let v = y as f32;
            let grain = mottling(u, v);
            let patina = mottling(u / 19., v / 15.);
            let strike = mottling((u + 13.) / 5., (v + 4.) / 4.);
            let spot = mottling((u + 0.4) / 2.9, v / 3.3);
            let scars = mottling((u + v * 0.22) / 1.26, v / 17.);
            let pit = ease((0.25 - spot) * 6.5);
            let scratch = ease((scars - 0.79) * 8.) * ease((strike - 0.32) * 3.);
            let rust = ease((0.36 - patina) * 4.) * (0.54 + 0.36 * grain);
            let forge = (0.58 + 0.20 * patina + 0.20 * strike + 0.13 * grain + 0.35 * scratch
                - 0.40 * pit)
                .clamp(0.21, 1.);
            let flax = 0.53
                + 0.27 * patina
                + 0.18 * grain
                + 0.05 * (u * 2.2).cos()
                + 0.08 * (v * 2.0 + u * 0.2).sin();
            let leather = 0.65 + 0.25 * strike + 0.12 * grain - 0.28 * pit;
            let metal = Vec3::splat(forge) + vec3(0.21, -0.058, -0.18) * rust;
            let colors = [
                Vec3::splat(forge) + vec3(-0.16, 0.02, 0.03) * rust,
                metal,
                Vec3::splat(leather) + vec3(0.10, 0.08, 0.03) * rust,
                Vec3::splat(flax) + vec3(0.23, 0.11, 0.04) * rust,
                Vec3::splat((forge + 0.09).min(1.)),
                Vec3::splat(leather),
                Vec3::splat(0.86 + grain * 0.14),
                metal,
            ];
            for (i, col) in colors.into_iter().enumerate() {
                let off = ((y + i / 4 * 128) * 512 + x + i % 4 * 128) * 4;
                image.bytes[off..off + 4].copy_from_slice(&[
                    (255. * col.x) as u8,
                    (255. * col.y) as u8,
                    (255. * col.z) as u8,
                    255,
                ]);
            }
        }
    }
    image
}
pub(super) struct Charge {
    fire: f32,
    sweep: f32,
    quake: f32,
    sway: Vec3,
}
impl Charge {
    pub(super) fn from_tell(tell: Tell, time: f32) -> Self {
        // Read the same visual envelope as the skeleton. No new countdown,
        // prediction window, simulated impact or gameplay event.
        let power = tell.gather * (1. - 0.54 * tell.settle);
        Self {
            fire: 0.97 + 0.03 * (time * 4.9).sin(),
            sweep: if tell.quake { 0. } else { power },
            quake: if tell.quake { power } else { 0. },
            sway: vec3(
                (time * 2.4).sin() * 0.82,
                0.4 * (time * 1.4).cos(),
                (time * 2.6).sin() * 0.67,
            ),
        }
    }
    pub(super) fn drift(&self, p: Vec3) -> Vec3 {
        let loose = (p.y / 28.).clamp(-1., 0.).powi(2);
        loose * (self.sway + vec3(p.x * 0.13 * self.sweep, 1.4 * self.quake, -1.2 * self.quake))
    }

    pub(super) fn heat(&self, _p: Vec3, joint: usize) -> [u8; 4] {
        let weight = match joint {
            MASK => 0.65 + 0.29 * self.sweep + 0.35 * self.quake,
            CHEST => 0.08 + 0.10 * self.sweep + 0.62 * self.quake,
            _ => 0.07 + 0.65 * self.sweep + 0.10 * self.quake,
        } * self.fire;
        [
            (100. + 156. * weight) as u8,
            (31. + 112. * weight) as u8,
            (16. + 34. * weight) as u8,
            255,
        ]
    }
}
impl Forge {
    // Mirrored sheets keep the same material-facing winding.
    fn paired(&mut self, p: [Vec3; 4], dye: u32) {
        self.panel(p, dye);
        let [a, b, c, d] = p.map(|v| vec3(-v.x, v.y, v.z));
        self.panel([b, a, d, c], dye);
    }
    fn bar(&mut self, a: Vec3, b: Vec3, w: f32, shade: u32) {
        let side = Vec3::Z.cross(b - a).normalize_or(Vec3::X) * w;
        self.panel([a - side, b - side, b + side, a + side], shade);
    }
    fn filigree(&mut self, center: Vec3, rx: f32, ry: f32, dz: f32, dye: u32) {
        let mut edge = Vec3::X * rx;
        for next in [Vec3::Y * ry, -Vec3::X * rx, -Vec3::Y * ry, Vec3::X * rx] {
            self.panel(
                [
                    center + edge,
                    center + (edge + next) * 0.52,
                    center + next,
                    center + Vec3::Z * dz,
                ],
                dye,
            );
            edge = next;
        }
    }

    pub(super) fn apron(&mut self) {
        for i in 0..6 {
            let at = |u: f32, t: f32| {
                let x = (i as f32 + u) / 3. - 1.;
                vec3(
                    x * (2.25 + 0.81 * t),
                    -0.7 - t * (10.2 + x + 0.34 * (x * 11.).sin()),
                    4.32 + 1.54 * t - 0.81 * x * x + 0.24 * (x * 8.).cos(),
                )
            };
            for (a, b, dye) in [(0., 0.71, ROBE), (0.71, 0.93, RED), (0.93, 1., BLACK)] {
                self.panel([at(0., b), at(1., b), at(1., a), at(0., a)], dye);
            }
        }
    }
    pub(super) fn heart(&mut self) {
        // The pectoral clasp is pocket-sized. A dull glow sits beneath
        // the rim, not on the armour surface.
        let c = vec3(0.12, 8.95, 5.14);
        self.disc(c, 1.91, STEEP);
        self.ring(c + Vec3::Z * 0.35, 1.86, 0.36, GOLD);
        self.disc(c + Vec3::Z * 0.43, 0.97, SLATE);
        self.filigree(c + Vec3::Z * 0.85, 0.25, 0.62, 0.12, EMBER);
        for side in [-1., 1.] {
            for k in 0..4 {
                let t = k as f32 * 0.25;
                let at = |q: f32, w: f32| {
                    let a = 0.11 + q * 0.94;
                    vec3(
                        side * (6.99 * a.sin() + w * 0.42),
                        9.2 + 3.11 * q + w * 0.65,
                        5.22 * a.cos() + 0.24 - w * q * 0.16,
                    )
                };
                self.panel(
                    [at(t, -1.), at(t + 0.25, -1.), at(t + 0.25, 1.), at(t, 1.)],
                    BLACK,
                );
                if k == 2 {
                    self.filigree(at(t + 0.1, 0.) + Vec3::Z * 0.13, 0.28, 0.25, 0.18, EDGE);
                }
            }
        }
        // Staggered, overlapping lames, with lower-edge highlights and
        // irregular oxide staining. The undercoat remains between the gaps.
        let count = if self.low { 9 } else { 15 };
        for row in 0..5 {
            let k = row as f32;
            let y = 1.17 + k * 1.69;
            let w = 5.65 + k * 0.31;
            let z = 4.27 + k * 0.18;
            for i in 0..count {
                let p = |u: f32, t: f32| {
                    let a = ((i as f32 + u + 0.29 * (row % 2) as f32) / count as f32 - 0.5) * 3.26;
                    let wear = (k * 3.41 + i as f32 * 8.229).sin();
                    let depth = 0.37 + 0.09 * wear - 0.21 * t + 0.076 * (u * PI).sin();
                    vec3(
                        (w + depth) * a.sin(),
                        y + 1.57 * t - 0.9 * a.cos().max(0.).powi(3) - 0.19 * (u * PI).sin()
                            + wear * 0.073,
                        (z + depth) * a.cos(),
                    )
                };
                let dye = match (i + row * 5) % 7 {
                    0 => STEEP,
                    1 | 4 => SLATE,
                    _ => INK,
                };
                self.panel([p(0., 0.), p(0.94, 0.), p(0.94, 1.), p(0., 1.)], dye);
                self.panel(
                    [p(0., 0.), p(0.94, 0.), p(0.88, -0.085), p(0.06, -0.085)],
                    if row == 0 { PATINA } else { STEEL },
                );
                if !self.low {
                    self.panel(
                        [p(0.45, 0.29), p(0.52, 0.43), p(0.69, 0.29), p(0.52, 0.15)]
                            .map(|v| v + Vec3::Z * 0.04),
                        GOLD,
                    );
                }
            }
        }
    }
    pub(super) fn furnace_mask(&mut self) {
        let o = Vec3::ZERO;
        // Soot-dark hood behind the slit; the sliding neck lames shield
        // the ears and hang below the edge of the crown.
        self.shell(
            o,
            &[
                (-0.72, 2.12, 2.07),
                (0.42, 2.28, 2.4),
                (2.5, 2.43, 2.31),
                (4.07, 2.15, 2.22),
                (5.25, 0.14, 0.17),
            ],
            BLACK,
        );
        let n = if self.low { 11 } else { 22 };
        for k in 0..4 {
            let row = k as f32;
            for i in 0..n {
                let p = |u: f32, t: f32| {
                    let a = 0.83 + (i as f32 + u) / n as f32 * (TAU - 1.66);
                    let r = 2.79 + row * 0.15 - 0.24 * t;
                    vec3(
                        a.sin() * r,
                        2.38 - row * 1.15 + t * 1.12 - 0.46 * a.sin().abs(),
                        r * a.cos() - 0.23,
                    )
                };
                self.panel(
                    [p(0., 0.), p(0.975, 0.), p(0.975, 1.), p(0., 1.)],
                    if k % 2 == 0 { INK } else { SLATE },
                );
                if !self.low {
                    self.panel(
                        [p(0., 0.), p(0.975, 0.), p(0.975, -0.12), p(0., -0.12)],
                        PATINA,
                    );
                }
            }
        }
        // Crown, folded brim, beaten ribs and a bound, rear-falling plume.
        let rings = [
            (2.43, 3.02, 2.89),
            (3.23, 2.94, 2.97),
            (4.25, 2.52, 2.52),
            (5.05, 1.72, 1.64),
            (5.78, 0.51, 0.53),
            (5.83, 0.06, 0.06),
        ];
        self.curved(o, &rings, SLATE, if self.low { 12 } else { 20 }, |v, _| v);
        self.shell(o, &[(2.56, 3.10, 3.14), (2.91, 3.04, 3.09)], PATINA);
        self.shell(o, &[(2.43, 3.23, 3.34), (2.59, 3.14, 3.21)], STEEL);
        for i in 0..8 {
            let a = i as f32 * TAU / 8.;
            for pair in rings[..5].windows(2) {
                let p = |(y, x, z): (f32, f32, f32), u: f32| {
                    vec3((x + 0.067) * (a + u).sin(), y, (z + 0.08) * (a + u).cos())
                };
                self.panel(
                    [
                        p(pair[0], -0.04),
                        p(pair[0], 0.04),
                        p(pair[1], 0.04),
                        p(pair[1], -0.04),
                    ],
                    if i % 2 == 0 { GOLD } else { STEEL },
                );
            }
        }
        self.shell(
            o,
            &[(5.44, 1.11, 1.16), (5.75, 0.85, 0.89), (6.11, 0.45, 0.42)],
            GOLD,
        );
        for j in 0..if self.low { 4 } else { 9 } {
            let s = (j as f32 * 2.31).sin();
            let p = |u: f32, t: f32| {
                vec3(
                    0.09 + s * (0.37 + 0.47 * t) + u * (0.23 - t * 0.14),
                    5.87 + (t * PI).sin() * 1.50 - t * t * (2.2 + 2. * s),
                    -t * (4.48 + 0.6 * s),
                )
            };
            for k in 0..6 {
                let t = k as f32 / 6.;
                let v = t + 1. / 6.;
                self.panel(
                    [p(-1., t), p(1., t), p(1., v), p(-1., v)],
                    if j % 2 == 0 { RED } else { LACQUER },
                );
            }
        }
        // Tapered guard wraps the jaw, leaving a recessed eye-line and
        // central nose bar. Small glints remain readable at distance.
        self.paired(
            [
                vec3(0., -0.49, 2.93),
                vec3(1.26, -0.14, 2.46),
                vec3(2.05, 1.4, 2.26),
                vec3(0., 1.55, 3.09),
            ],
            INK,
        );
        self.paired(
            [
                vec3(0.06, 1.46, 2.97),
                vec3(1.96, 1.17, 2.21),
                vec3(2.33, 2.38, 1.75),
                vec3(0.02, 2.29, 2.74),
            ],
            STEEP,
        );
        self.paired(
            [
                vec3(0.39, 1.67, 2.98),
                vec3(1.82, 1.81, 2.47),
                vec3(1.77, 2.11, 2.49),
                vec3(0.43, 1.98, 2.96),
            ],
            FLAME,
        );
        self.paired(
            [
                vec3(0., 2.01, 3.22),
                vec3(2.39, 2.22, 2.55),
                vec3(2.56, 2.67, 2.62),
                vec3(0., 2.76, 3.58),
            ],
            SLATE,
        );
        self.paired(
            [
                vec3(0., 0.68, 3.52),
                vec3(0.41, 0.87, 3.07),
                vec3(0.28, 2.70, 3.58),
                vec3(0., 2.85, 3.75),
            ],
            STEEL,
        );
        self.paired(
            [
                vec3(1.23, -0.12, 2.55),
                vec3(2.69, -0.95, 0.74),
                vec3(2.80, 2.50, 1.14),
                vec3(1.92, 1.56, 2.36),
            ],
            SLATE,
        );
        // Short slots sunk into either cheek, above the loose wrap.
        for i in 0..3 {
            let x = 0.54 + i as f32 * 0.30;
            let point = |u: f32, y: f32| vec3(u, y, 3.135 - u * 0.37 + y * 0.056);
            self.paired(
                [
                    point(x, 0.51),
                    point(x + 0.106, 0.57),
                    point(x + 0.17, 1.08),
                    point(x + 0.052, 1.15),
                ],
                BLACK,
            );
        }
        for s in [-1., 1.] {
            self.filigree(vec3(2.02 * s, 0.89, 2.18), 0.23, 0.25, 0.19, PATINA);
            self.filigree(vec3(1.85 * s, 2.43, 2.85), 0.14, 0.15, 0.09, EDGE);
        }
    }
    pub(super) fn mantle(&mut self) {
        // Rest the mantle behind the shoulder line. The last two rows have
        // a salt-stained edge and a ragged, asymmetrical repair patch.
        let cols = if self.low { 12 } else { 22 };
        for i in 0..cols {
            let p = |k: i32, t: f32| {
                let x = 2. * k as f32 / cols as f32 - 1.;
                let torn = (x * 28.4).sin().max(0.) * 1.33 + if k == 3 { 2.46 } else { 0. };
                vec3(
                    x * (5.86 + 4.75 * t) - t * t,
                    -25. * t + (3.04 * x * x + torn) * t * t,
                    -6.5 * t + (x * 14. + t * 1.3).cos() * (0.54 + t * 0.84),
                )
            };
            for (a, b, dye) in [
                (0., 0.29, ROBE),
                (0.29, 0.62, ROBE),
                (0.62, 0.84, ROBE),
                (0.84, 0.86, PATINA),
                (0.86, 0.97, RED),
                (0.97, 1., BLACK),
            ] {
                self.panel(
                    [p(i, b), p(i + 1, b), p(i + 1, a), p(i, a)],
                    if i == 3 && a > 0.6 { LACQUER } else { dye },
                );
            }
        }
    }
    pub(super) fn skirt(&mut self, s: f32) {
        let n = if self.low { 5 } else { 8 };
        for i in 0..n {
            let p = |u: f32, t: f32| {
                let a = (i as f32 + u) / n as f32 * 2.36 - 0.29;
                let r = 3.71 + 1.11 * t;
                vec3(
                    s * r * a.sin(),
                    -2.0 - 9.03 * t + 0.38 * (u - 0.5).abs() + 0.11 * (i as f32 * 3.).sin(),
                    r * a.cos(),
                )
            };
            for (a, b, dye) in [
                (0., 0.21, LACQUER),
                (0.21, 0.38, INK),
                (0.38, 0.40, STEEL),
                (0.40, 0.57, SLATE),
                (0.57, 0.59, STEEL),
                (0.59, 0.77, INK),
                (0.77, 0.79, STEEL),
                (0.79, 0.98, SLATE),
                (0.98, 1., PATINA),
            ] {
                let mut panel = [p(0., b), p(0.937, b), p(0.937, a), p(0., a)];
                if s < 0. {
                    panel.reverse();
                }
                self.panel(panel, dye);
            }
        }
    }
    pub(super) fn shoulder(&mut self, side: f32) {
        // Three overlapping, landed lames. Slim exposed lower lips and
        // stitched cord, with no spikes suspended over the shoulder.
        let n = if self.low { 6 } else { 10 };
        for row in 0..3 {
            let k = row as f32;
            let p = |i: f32, u: f32| {
                let a = (i / n as f32 - 0.5) * 3.47;
                let r = 3.82 + 0.29 * k - 0.64 * u;
                vec3(
                    side * (r * a.cos() + 0.09),
                    1.18 - 1.86 * k + 2.01 * u - 0.38 * a.cos(),
                    r * a.sin(),
                )
            };
            for i in 0..n {
                let a = i as f32;
                let b = a + 0.97;
                for (u, v, dye) in [
                    (0., 0.1, if row == 0 { GOLD } else { STEEL }),
                    (0.1, 0.93, if row == 1 { SLATE } else { INK }),
                    (0.93, 1., STEEP),
                ] {
                    let mut strip = [p(a, u), p(b, u), p(b, v), p(a, v)];
                    if side > 0. {
                        strip.reverse();
                    }
                    self.panel(strip, dye);
                }
                if !self.low && i % 2 == 0 {
                    let q = |a: f32, b: f32| p(a, b) + vec3(side * 0.081, 0., 0.07);
                    self.panel(
                        [
                            q(a + 0.25, 0.44),
                            q(a + 0.52, 0.30),
                            q(a + 0.75, 0.44),
                            q(a + 0.52, 0.57),
                        ],
                        PATINA,
                    );
                }
            }
        }
    }
    pub(super) fn bracer(&mut self, s: f32) {
        for j in 0..3 {
            let k = j as f32;
            self.bar(
                vec3(s * 1.11, -5.66 + k * 1.29, 1.58),
                vec3(-s * 1.39, -4.94 + k * 1.29, 1.72),
                0.19,
                PATINA,
            );
        }
        self.filigree(vec3(0., -3.28, 2.16), 0.66, 1.69, 0.29, STEEL);
        self.filigree(vec3(0., -3.28, 2.49), 0.34, 1.03, 0.14, STEEP);
    }
    pub(super) fn brand(&mut self) {
        // The old furnace stamp is a blackened octagonal block. A lone
        // ember remains visible in the copper maker's impression.
        self.shell(
            Vec3::ZERO,
            &[(-7.41, 0.66, 0.61), (16.9, 0.73, 0.69)],
            BLACK,
        );
        for y in [-7.68, -3.2, 2.8, 12.7] {
            self.shell(
                Vec3::ZERO,
                &[(y, 0.82, 0.84), (y + 0.64, 0.84, 0.85)],
                PATINA,
            );
        }
        self.shell(
            Vec3::ZERO,
            &[(13.3, 0.77, 0.78), (16.37, 1.73, 1.74)],
            SLATE,
        );
        self.curved(
            Vec3::ZERO,
            &[
                (15.84, 2.32, 2.16),
                (16.82, 3.66, 2.73),
                (20.98, 3.66, 2.73),
                (21.77, 2.93, 2.04),
                (21.96, 0.1, 0.1),
            ],
            INK,
            8,
            |v, _| v,
        );
        for y in [16.84, 20.39] {
            self.curved(
                Vec3::ZERO,
                &[(y, 3.76, 2.86), (y + 0.33, 3.76, 2.86)],
                STEEL,
                8,
                |v, _| v,
            );
        }
        let c = vec3(0., 18.68, 2.64);
        self.disc(c, 1.51, PATINA);
        self.ring(c + Vec3::Z * 0.37, 1.24, 0.36, STEEL);
        self.filigree(c + Vec3::Z * 0.74, 0.27, 0.88, 0.12, EMBER);
        if !self.low {
            for j in 0..8 {
                let a = (j as f32 + 0.5) * TAU / 8.;
                let dir = vec3(a.sin(), 0., a.cos() * 0.78);
                let side = vec3(a.cos(), 0., -a.sin() * 0.78);
                let p = |h: f32, w: f32| Vec3::Y * h + dir * 3.76 + side * w;
                self.panel(
                    [
                        p(17.16, -0.14),
                        p(17.16, 0.14),
                        p(20.31, 0.14),
                        p(20.31, -0.14),
                    ],
                    SLATE,
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warning_light_tracks_the_native_tell_and_cape_stays_pinned() {
        let charged = |quake| {
            Charge::from_tell(
                Tell {
                    quake,
                    gather: 1.,
                    ..Tell::default()
                },
                0.,
            )
        };
        let sweep = charged(false);
        let quake = charged(true);
        let p = Vec3::ZERO;
        assert!(sweep.heat(p, SEAL)[1] > quake.heat(p, SEAL)[1]);
        assert!(quake.heat(p, CHEST)[1] > sweep.heat(p, CHEST)[1]);
        for state in [quake, sweep] {
            assert_eq!(state.drift(vec3(5.86, 0., 0.)), Vec3::ZERO);
            let motion = state.drift(vec3(12., -27., 0.)).length();
            assert!(motion > 0. && motion < 4.);
        }
    }

    #[test]
    fn weathered_iron_is_stable_and_not_a_flat_tint() {
        let image = atlas();
        assert!(image.bytes == atlas().bytes);
        let mut oxide = 0;
        let mut pits = 0;
        let mut glints = 0;
        for row in image.bytes.chunks_exact(512 * 4).take(128) {
            for sample in row[128 * 4..256 * 4].chunks_exact(4) {
                oxide += usize::from(sample[0].saturating_sub(sample[2]) > 12);
                pits += usize::from(sample[1] < 125);
                glints += usize::from(sample[1] > 242);
            }
        }
        assert!(oxide > 256 && pits > 16 && glints > 16);
    }

    #[test]
    fn both_tiers_keep_lit_inlays_and_guttered_uvs() {
        let map = atlas();
        assert_eq!((map.width, map.height), (512, 256));
        for low in [true, false] {
            let mut glowing = [false; COUNT];
            let mut inlays = 0;
            let mut total = 0;
            for part in Forge::build(low) {
                for vertex in part.mesh.vertices {
                    total += 1;
                    if part.joint == MASK || part.joint == SEAL {
                        assert!(vertex.position.x.abs() <= 3.8);
                    }
                    let uv = vertex.uv * vec2(4., 2.);
                    assert!((0.0..4.0).contains(&uv.x) && (0.0..2.0).contains(&uv.y));
                    assert!(
                        (0.03..0.97).contains(&uv.x.fract())
                            && (0.03..0.97).contains(&uv.y.fract())
                    );
                    if vertex.normal.w == -6. {
                        assert_eq!(uv.floor(), vec2(2., 1.));
                        glowing[part.joint] = true;
                        inlays += 1;
                    }
                }
            }
            assert!(glowing[CHEST] && glowing[SEAL] && glowing[MASK]);
            assert!(inlays * 100 < total, "Only inset points should glow");
        }
    }
}
