//! Two different patterns from the same loom. The river scholar's hem is
//! suspended from each thigh; the gate traveller carries overlapping panels
//! on a broad waist wrap. Nothing here selects a pose or changes a socket.
use super::*;

const CLOUD: Vec3 = vec3(185., 198., 192.);
const INK: Vec3 = vec3(44., 63., 87.);
const LAKE: Vec3 = vec3(83., 131., 145.);
const CELADON: Vec3 = vec3(106., 168., 154.);
const SAND: Vec3 = vec3(180., 143., 95.);
const WALNUT: Vec3 = vec3(67., 44., 37.);
const HAIR: f32 = -33.;

pub(super) fn faces(vertex: &mut super::super::Skin) {
    // Reseam the neck against each collar. Preserve the imported head UVs,
    // eyelid vectors, finger bindings and the contact-tested leather sole.
    for i in 1..=2 {
        let mut p = vertex.rests[i].position * SCALE;
        let x = p.x.abs();
        let y = p.y;
        let front = ramp((p.z - 1.4) * 0.91);
        let band = |at: f32, r: f32| ramp(1. - (y - at).abs() / r);
        let stone = i == 2;
        let mut tint = Vec3::ONE;
        match vertex.fabric {
            0 if y >= 34.5 => {
                let jaw = band(36.18, 1.51) * ramp(x * 1.12);
                if stone {
                    p.x *= 1. + 0.089 * jaw;
                    p.z += front * (0.096 * band(35.45, 0.77) + 0.057 * band(38.31, 0.42));
                    let beard = ramp((36.72 + x * 0.6 - y) / 0.8) * front;
                    tint *= 1. - beard * 0.115 - 0.064 * band(37.79, 0.59) * front;
                } else {
                    p.z += 0.051 * band(37.26, 0.64) * front * ramp(x);
                    tint -= vec3(0.028, 0.087, 0.072) * band(37.13, 0.67) * front;
                    tint -= vec3(0.044, 0.072, 0.064) * band(36.21, 0.175) * front;
                }
            }
            0 if y >= 28. => {
                let cover = ramp((34.51 - y) / 0.87);
                p.x *= 1. - 0.34 * cover;
                p.z *= 1. - 0.53 * cover;
                p.y -= 0.62 * cover;
            }
            0 if x > 8. => tint *= if stone { 0.86 } else { 0.95 },
            2 => {
                p.y = 38.18 + (y - 38.18) * if stone { 1.54 } else { 1.19 };
                p.z += if stone { 0.085 } else { 0.039 };
                tint *= if stone { 0.94 } else { 1.06 };
            }
            4 => {
                tint = if stone {
                    vec3(1.32, 1.08, 0.93)
                } else {
                    vec3(1.06, 1.14, 1.27)
                }
            }
            5 => {
                p.x *= 1.025;
                p.z -= 0.071 * ramp((1. - p.z) * 0.71);
                if stone {
                    p.y += ramp((-1.72 - p.z) / 0.73) * 0.74;
                    let silver = band(38.27, 1.23) * ramp((x - 1.41) * 2.1);
                    tint = vec3(1.39, 1.51, 1.72) * (1. + 0.57 * silver);
                } else {
                    tint = vec3(0.53, 0.63, 0.81);
                }
            }
            _ => {}
        }
        if matches!(vertex.fabric, 2 | 5) || (vertex.fabric == 0 && y >= 28.) {
            vertex.rests[i].position = p / SCALE;
        }
        for (ch, gain) in vertex.dyes[i][..3].iter_mut().zip(tint.to_array()) {
            *ch = (*ch as f32 * gain) as u8;
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum CutFor {
    Scholar,
    Gate,
}
use CutFor::{Gate, Scholar};
impl CutFor {
    fn chest(self, a: f32, y: f32, layer: f32, c: Vec3) -> Cut {
        let n = circle(a);
        let neck = ramp((y - 32.02) / 3.09);
        let ribs = ramp((y - 24.4) / 5.3);
        let waist = ramp((25. - y) / 2.4);
        let (x, z) = if self == Scholar {
            (
                3.53 + 1.34 * ribs + 0.4 * waist,
                2.77 + 0.46 * ribs + 0.43 * waist,
            )
        } else {
            (
                4.38 + 1.26 * ribs + 0.29 * waist,
                3.28 + 0.26 * ribs + 0.31 * waist,
            )
        };
        let pull = (a * 8.3 + y * 0.36 + 0.63 * n.x).sin();
        let crease = (y * 2.8 - 3.78 * n.x + 0.78 * pull).sin();
        let ridge = (pull * 0.107 + crease * 0.076) * (1. - neck);
        let r = layer + ridge;
        let p = vec3(
            n.x * (x + (1.76 - x) * neck + r),
            y,
            n.z * (z + (1.62 - z) * neck + r) + 0.18 + 0.31 * ribs + 0.38 * neck,
        );
        cut(
            p,
            n,
            Link::body(y),
            c * (0.95 + 0.52 * ridge - 0.094 * waist),
        )
    }
}

impl Garment {
    pub(super) fn scholar(rig: &Rig, low: bool) -> Self {
        let mut g = Self {
            low,
            sheets: Vec::new(),
        };
        g.foundation(Scholar);
        for (i, side) in [1., -1.].into_iter().enumerate() {
            g.leg(rig, i, side, Scholar);
            g.arm(rig, i, Scholar);
            g.pleats(rig, i, side);
        }
        g.sash(rig);
        g
    }

    pub(super) fn traveller(rig: &Rig, low: bool) -> Self {
        let mut g = Self {
            low,
            sheets: Vec::new(),
        };
        g.foundation(Gate);
        for (i, side) in [1., -1.].into_iter().enumerate() {
            g.leg(rig, i, side, Gate);
            g.arm(rig, i, Gate);
            g.tassets(rig, i, side);
        }
        g.stole();
        g
    }

    fn foundation(&mut self, role: CutFor) {
        let scholar = role == Scholar;
        self.panel((24, 14), (16, 9), COTTON, |u, v| {
            let y = 20.35 + 14.26 * v;
            let a = (u - 0.5) * TAU;
            let facing = ramp((y - 28.37 - a.abs() * 5.16) / 0.87);
            let dye = if scholar {
                vec3(87., 109., 116.).lerp(INK * 0.98, facing)
            } else {
                vec3(80., 75., 111.).lerp(vec3(124., 113., 156.), facing)
            };
            role.chest(a, y, 0., dye)
        });
        self.panel((22, 4), (14, 3), COTTON, |u, v| {
            let a = (u - 0.5) * TAU;
            let y = 33.37 + 1.54 * v - 2.88 * ramp((a.cos() - 0.39) / 0.6);
            role.chest(
                a,
                y,
                0.16 + 0.12 * (v * PI).sin(),
                if scholar { INK * 1.29 } else { WALNUT * 1.21 },
            )
        });
        if scholar {
            // A pale inner facing turns over the edge of the collar.
            self.panel((20, 3), (14, 2), COTTON, |u, v| {
                let a = (u - 0.5) * TAU;
                let y = 34.16 + v * 0.79 - 0.59 * a.cos();
                role.chest(
                    a,
                    y,
                    0.19 + 0.18 * (v * PI).sin(),
                    if v < 0.36 {
                        LAKE * 0.81
                    } else {
                        vec3(140., 126., 96.)
                    },
                )
            });
            // Overlap turns under the raised wrapped sash. Two slivers of
            // pale piping remain visible either side of the folded facing.
            for side in [-1., 1.] {
                self.panel((6, 13), (4, 9), COTTON, |u, v| {
                    let t = v * if side < 0. { 1.0 } else { 0.56 };
                    let y = 34.96 - t * 9.76;
                    let a = side * (1.54 * (-5.4 * t).exp() + 0.68 - 1.65 * t + 0.38 * (u - 0.5));
                    let c = if u < 0.19 {
                        CELADON
                    } else if u < 0.79 {
                        INK
                    } else {
                        LAKE
                    };
                    role.chest(
                        a,
                        y,
                        0.15 + 0.13 * (u * PI).sin() + if side < 0. { 0.23 } else { 0. },
                        c,
                    )
                });
            }
        } else {
            // Folded linen closing diagonally under the shoulder cloth.
            self.panel((5, 15), (4, 10), COTTON, |u, v| {
                let y = 34.85 - 10.41 * v;
                let a = 1.66 * (-5.92 * v).exp() + 0.59 - 1.35 * v + 0.44 * (u - 0.5);
                role.chest(
                    a,
                    y,
                    0.17 + 0.15 * (PI * u).sin(),
                    if u < 0.21 { SAND } else { SLATE },
                )
            });
        }
    }

    fn leg(&mut self, rig: &Rig, i: usize, s: f32, role: CutFor) {
        let knee = rig.points[6 + i] as usize;
        let thigh = rig.bones[knee].parent.unwrap();
        let broad = role == Gate;
        self.panel((12, 13), (8, 8), COTTON, |u, v| {
            let y = 8.16 + v * 13.75;
            let n = circle(u * TAU);
            let crease = (y * 3.11 + n.z + 0.58 * (u * 17.).sin()).sin();
            let fold = 0.27 * crease * (1. - v) + 0.09 * (u * 26. + y * 0.68).cos();
            let bunch = ramp((y - 8.26) / 2.86);
            let r = 1.37
                + fold
                + if broad {
                    1.16 * bunch - 0.24 * v
                } else {
                    0.49 * bunch
                };
            let c = if broad {
                vec3(132., 113., 88.)
            } else {
                INK * 1.16
            };
            cut(
                vec3(s * (4.6 - 0.095 * y), y, 0.54 - 0.79 * v) + n * r,
                n,
                Link(knee, thigh, ramp((y - 10.33) / 3.5)),
                c * (0.91 + 0.61 * fold),
            )
        });
        let boot = |a: f32, y: f32, offset: f32, dye: Vec3| {
            let n = circle(a);
            let wrinkle = 0.052 * (4.35 * y + n.z).cos();
            let r =
                1.026 + offset + wrinkle + ramp((y - 1.27) / 5.9) * if broad { 0.78 } else { 0.48 };
            let p = vec3(s * (4.58 - 0.095 * y), y, 0.1 + 0.031 * y) + r * n;
            cut(p, n, Link::single(knee), dye * (1. + 1.41 * wrinkle))
        };
        self.panel(
            (12, 8),
            (8, 5),
            if broad { COTTON } else { HIDE },
            |u, v| {
                boot(
                    TAU * u,
                    1.31 + v * 7.99,
                    0.,
                    if broad { LINEN * 0.82 } else { SLATE },
                )
            },
        );
        if broad {
            self.panel((30, 2), (21, 2), COTTON, |u, v| {
                boot(
                    u * TAU * 3. * s,
                    2.54 + u * 5.24 + v * 1.42,
                    0.128,
                    LINEN * (0.62 + 0.32 * v),
                )
            });
            self.panel((8, 4), (6, 3), HIDE, |u, v| {
                let t = 2. * u - 1.;
                boot(
                    t * 0.92,
                    4.1 + v * 4.93 - 0.75 * t * t,
                    0.26,
                    WALNUT * (1. + 0.46 * t.abs()),
                )
            });
        }
        for k in 0..2 {
            self.panel((12, 1), (8, 1), HIDE, |u, v| {
                boot(
                    TAU * u,
                    3.39 + k as f32 * 4.7 + 0.18 * (TAU * u).cos() + 0.61 * v,
                    if broad { 0.33 } else { 0.11 },
                    if broad { LEATHER * 1.17 } else { LAKE },
                )
            });
        }
    }

    fn arm(&mut self, rig: &Rig, i: usize, role: CutFor) {
        let upper = rig.points[4 + i] as usize;
        let fore = upper + 1;
        let bind = |i: usize| rig.bones[i].inverse.inverse().w_axis.truncate() * SCALE;
        let (a, b, c) = (bind(upper), bind(fore), bind(fore + 1));
        let arm = |u: f32, t: f32, r: f32, dye: Vec3| {
            let e = ramp((t - 0.71) / 0.58);
            let n = (b - a).lerp(c - b, e).normalize();
            let x = n.cross(Vec3::Z).normalize();
            let radial = x * (TAU * u).cos() + x.cross(n) * (TAU * u).sin();
            let p = if t <= 1. {
                a.lerp(b, t)
            } else {
                b.lerp(c, t - 1.)
            };
            let link = if t < 0.25 {
                Link(3, upper, ramp((t + 0.36) / 0.61))
            } else {
                Link(upper, fore, e)
            };
            let gather = (u * 21. + t * 4.51).sin();
            let pinch = (t * 19. + 1.87 * radial.z + 0.37 * gather).sin();
            let size =
                (r + 0.121 * pinch + 0.112 * gather) * (0.31 + 0.69 * ramp((t + 0.35) / 0.41));
            cut(
                p + size * radial,
                radial,
                link,
                dye * (0.94 + 0.115 * pinch + 0.083 * gather),
            )
        };
        let gate = role == Gate;
        self.panel((13, 15), (9, 10), COTTON, |u, v| {
            let t = 2.34 * v - 0.34;
            let r = if gate {
                2.07 - 0.95 * ramp((t - 1.04) / 0.54)
            } else {
                1.61 - 0.69 * ramp((t - 1.) / 0.66)
            };
            arm(u, t, r, if gate { vec3(82., 72., 111.) } else { CLOUD })
        });
        if gate {
            self.panel((12, 6), (8, 4), HIDE, |u, v| {
                arm(u, 1.3 + 0.67 * v, 1.63 - 0.33 * v, LEATHER * 0.89)
            });
            for k in 0..3 {
                self.panel((12, 1), (8, 1), COTTON, |u, v| {
                    let t = k as f32 * 0.27;
                    arm(
                        u,
                        1.31 + t + 0.113 * v + 0.039 * (u * TAU).cos(),
                        1.86 - 0.56 * t,
                        SAND * 0.83,
                    )
                });
            }
        } else {
            // Split bell cuffs keep the trailing panel away from the grip.
            let sleeve = |u: f32, v: f32, extra: f32, dye: Vec3| {
                let t = 0.13 + 1.51 * v;
                let mut cloth = arm(u, t, 1.68 + 0.24 * v + extra, dye);
                let fall = v * v * ramp(0.53 - cloth.out.y);
                cloth.p.y -= 1.35 * fall;
                cloth.p.z -= 0.90 * fall;
                cloth.tail = fall * 0.71;
                cloth
            };
            self.panel((14, 10), (10, 6), COTTON, |u, v| {
                sleeve(u, v, 0., CLOUD.lerp(LAKE, v * v * 0.87))
            });
            self.panel((14, 3), (10, 2), COTTON, |u, v| {
                sleeve(
                    u,
                    0.84 + v * 0.16,
                    0.092,
                    if v < 0.1 { CELADON } else { INK },
                )
            });
            // Turn the lip back to the inner sleeve. Open hems would show
            // daylight all the way up to the elbow during an overhead cast.
            self.panel((14, 1), (10, 1), COTTON, |u, v| {
                let mut q = sleeve(u, 1., 0.11, INK * 0.84);
                q.p = q.p.lerp(arm(u, 1.54, 0.72, INK).p, v);
                q.tail *= 1. - v;
                q
            });
        }
    }

    fn pleats(&mut self, rig: &Rig, i: usize, side: f32) {
        let knee = rig.points[6 + i] as usize;
        let thigh = rig.bones[knee].parent.unwrap();
        let dress = |u: f32, v: f32, extra: f32| {
            let split = -0.129 + 0.278 * v * v + side * 0.027;
            let a = side * (split + (PI - 2. * split) * u);
            let n = circle(a);
            let pleat = (a * 11.6 + 0.82 * v + 0.41 * (a * 3.4).sin()).cos();
            let fold = (a * 21.6 + 1.61 * v).sin();
            let wave = 0.35 * pleat + 0.17 * fold;
            let dip = 0.38 * (a * 3.3).cos() + 0.39 * (a * 6.41).sin();
            let y = 24.18 - v * (17.26 - 1.11 * n.z - v * dip);
            let r = wave * (0.3 + 0.8 * v) + extra;
            let x = n.x * (3.89 + 2.14 * v + 0.63 * v * v + r);
            let z = n.z * (3.42 + 1.17 * v + r) - 0.57 * v;
            let weight = ramp((23.3 - y) / 5.8) * (0.64 + 0.31 * n.z.max(0.));
            let link = if y < 11.8 {
                Link(thigh, knee, 0.36 * ramp((11.8 - y) / 5.2))
            } else {
                Link(0, thigh, weight + (1. - weight) * ramp((15.3 - y) / 3.5))
            };
            let fade = 0.92 + 0.13 * pleat + 0.13 * fold - 0.08 * (a * 5. + v * 17.).sin();
            let c = vec3(127., 162., 171.).lerp(INK, ramp((v - 0.25) / 0.82));
            let mut q = cut(vec3(x, y, z), n, link, c * fade);
            q.tail = v * v * (0.7 - 0.55 * n.z);
            q
        };
        self.panel((20, 13), (13, 8), COTTON, |u, v| dress(u, v, 0.));
        self.panel((20, 3), (13, 2), COTTON, |u, v| {
            let mut q = dress(u, 0.91 + v * 0.09, 0.104);
            q.dye = if v > 0.18 && v < 0.78 {
                INK * 0.78
            } else {
                LAKE
            };
            q
        });
        self.panel((3, 13), (2, 8), COTTON, |u, v| {
            let mut q = dress(u * 0.096, v, 0.16);
            q.dye = if u < 0.13 { CELADON } else { INK };
            q
        });
        // Loose indigo over-panel behind the hip, with a shorter outer
        // corner. The unweighted edge catches up half a stride later.
        self.panel((10, 9), (7, 6), COTTON, |u, v| {
            let mut q = dress(0.29 + u * 0.69, v * (0.76 + 0.18 * u), 0.39 + 0.27 * v);
            q.dye = if u < 0.09 {
                CELADON
            } else {
                INK * (1.28 + 0.31 * (u * 23.3 + v).sin())
            };
            q.tail *= 1.34;
            q
        });
    }

    fn sash(&mut self, rig: &Rig) {
        for j in 0..3 {
            self.panel((22, 3), (14, 2), COTTON, |u, v| {
                let a = u * TAU;
                let y = 22.33 + 0.98 * j as f32 + 1.51 * v + 0.32 * (a + 1.8 * j as f32).sin();
                Scholar.chest(
                    a,
                    y,
                    0.42 + 0.17 * j as f32 + 0.11 * (v * PI).sin(),
                    if v < 0.82 { INK * 1.19 } else { LAKE },
                )
            });
        }
        let knee = rig.points[6] as usize;
        let thigh = rig.bones[knee].parent.unwrap();
        for s in [-1., 1.] {
            self.panel((4, 11), (3, 7), COTTON, |u, v| {
                let x = 1.76 + v * s * 1.13 + 1.02 * (u - 0.5);
                let y = 24.74 - v * (8.38 + s * 1.32) - 0.51 * u;
                let z = 3.87 + 0.13 * (u * 6.67 + v * 7.).sin() + 0.71 * v - s * 0.21;
                let mut q = cut(
                    vec3(x, y, z),
                    Vec3::Z,
                    Link(0, thigh, ramp(v * 2.) * 0.81),
                    if s < 0. { LINEN } else { LAKE },
                );
                q.tail = 0.51 * v * v;
                q
            });
        }
        self.panel((16, 5), (12, 4), BRASS, |u, v| {
            let r = 0.69 + 0.19 * (v * TAU).sin();
            let p = vec3(
                1.74 + (u * TAU).cos() * r,
                24.45 + (u * TAU).sin() * r,
                4.11 + 0.17 * (v * TAU).cos(),
            );
            cut(p, Vec3::Z, Link::body(p.y), CELADON * 1.21)
        });
    }
    /// Split ceremony robe. Side flares hang from each thigh; shins
    /// receive only the lower hem, leaving a channel to stride and dodge.
    fn tassets(&mut self, rig: &Rig, i: usize, s: f32) {
        let knee = rig.points[6 + i] as usize;
        let thigh = rig.bones[knee].parent.unwrap();
        let panel = |u: f32, v: f32, extra: f32, c: Vec3| {
            let split = 0.095 + 0.34 * v * v;
            let a = s * (split + u * (PI - 2. * split));
            let n = circle(a);
            let fold = (a * 8.2 + v * 1.48).cos();
            let crease = (a * 15.8 - v * 0.95).sin();
            let y = 23.8 - v * (17.62 - 1.41 * n.z + 0.34 * fold);
            let r = extra + v * (0.27 * fold + 0.15 * crease);
            let p = vec3(
                n.x * (4.62 + 3.31 * v + r),
                y,
                n.z * (4.19 + 2.38 * v + r) - 0.44 * v,
            );
            let link = if v < 0.64 {
                Link(0, thigh, ramp(v / 0.64))
            } else {
                Link(thigh, knee, 0.41 * ramp((v - 0.64) / 0.36))
            };
            let mut q = cut(p, n, link, c * (0.94 + 0.11 * fold + 0.062 * crease));
            q.tail = v * v * (0.95 - 0.67 * n.z);
            q
        };
        self.panel((18, 12), (12, 8), COTTON, |u, v| {
            let band = ramp((v - 0.67) * 5.4);
            panel(
                u,
                v,
                0.,
                vec3(100., 87., 132.).lerp(vec3(37., 38., 59.), band),
            )
        });
        self.panel((18, 2), (12, 2), COTTON, |u, v| {
            panel(
                u,
                0.92 + 0.08 * v,
                0.07,
                if v < 0.48 { LINEN * 0.68 } else { SAND * 0.86 },
            )
        });
        self.panel((3, 11), (2, 8), KNOTS, |u, v| {
            panel(
                0.067 * u,
                v,
                0.113,
                vec3(163., 120., 82.) * (0.84 + 0.13 * (u * 9.).cos()),
            )
        });
        self.panel((5, 9), (3, 6), KNOTS, |u, v| {
            let angle = 0.38 + 0.19 * u + 0.045 * (v * PI).sin();
            panel(
                angle,
                v * (0.78 + 0.08 * (u * PI).sin()),
                0.19,
                vec3(73., 60., 104.),
            )
        });
    }

    fn stole(&mut self) {
        // Deep fold over one shoulder. The broad reverse panel is
        // physically present across the back, not a recoloured chest.
        for side in [-1., 1.] {
            let fold = |u: f32, v: f32, extra: f32| {
                let y = 34.89 - v * 11.54 + 0.65 * u;
                let x = 0.86 - 1.66 * v + 1.24 * (u - 0.5);
                let a = if side > 0. { x } else { PI - x };
                let crease = (u * 16. + v * 1.14).sin() + 0.4 * (u * 31. - v * 1.6).sin();
                let mut q = Gate.chest(
                    a,
                    y,
                    0.39 + extra + 0.157 * crease,
                    vec3(186., 167., 124.) * (0.98 + 0.106 * crease),
                );
                q.p.x += 1.42 * ramp((0.26 - v) / 0.25);
                q
            };
            self.panel((11, 12), (7, 8), KNOTS, |u, v| fold(u, v, 0.));
            self.panel((2, 12), (1, 8), COTTON, |u, v| {
                let mut q = fold(0.91 + 0.09 * u, v, 0.085);
                q.dye = SAND * 1.16;
                q
            });
        }
        self.panel((24, 5), (16, 3), KNOTS, |u, v| {
            let a = (u - 0.5) * TAU;
            let y = 33.03 + 2.26 * v - 0.6 * a.cos() + 0.33 * (a * 2. + v).sin();
            Gate.chest(
                a,
                y,
                0.49 + 0.29 * (v * PI).sin(),
                if v < 0.19 {
                    SAND * 0.78
                } else {
                    vec3(142., 125., 168.)
                },
            )
        });
        self.panel((24, 6), (16, 4), HIDE, |u, v| {
            let a = TAU * u;
            let y = 20.81 + v * 3.78 + 0.24 * a.sin();
            let r = 0.77 + 0.105 * (v * 3. * PI).cos();
            Gate.chest(
                a,
                y,
                r,
                if v < 0.08 || v > 0.94 {
                    LEATHER * 1.51
                } else {
                    WALNUT
                },
            )
        });
        for j in 0..2 {
            self.panel((22, 2), (16, 1), COTTON, |u, v| {
                let a = TAU * u;
                let y = 21.65 + 1.1 * j as f32 + v * 0.51 - 0.33 * a.sin();
                Gate.chest(a, y, 1.03 + 0.045 * (u * TAU * 23.).sin(), SAND * 0.91)
            });
        }
        // Oiled wood beads sewn along the diagonal seam, hung from the
        // ribcage down to a central copper binding.
        let bead = |j: usize| {
            let t = j as f32 / 12.;
            let a = -0.78 + 1.91 * t;
            let y = 32.91 + 1.12 * t - 5.2 * (PI * t).sin();
            Gate.chest(a, y, 1.01, Vec3::ONE).p
        };
        for j in 0..13 {
            let anchor = bead(j);
            let y = anchor.y;
            if j < 12 {
                let b = bead(j + 1);
                let tangent = (b - anchor).normalize();
                let across = tangent.cross(Vec3::Z).normalize_or(Vec3::X);
                let up = tangent.cross(across);
                self.panel((4, 1), (3, 1), COTTON, |u, v| {
                    let n = up * (u * TAU).cos() + across * (u * TAU).sin();
                    let mid = anchor.lerp(b, v);
                    cut(mid + n * 0.117, n, Link::body(mid.y), SAND * 0.79)
                });
            }
            self.panel((7, 4), (5, 3), if j == 6 { BRASS } else { HIDE }, |u, v| {
                let n = circle(TAU * u) * (PI * v).sin() + Vec3::Y * (PI * v).cos();
                let dye = if j == 6 {
                    BRONZE
                } else {
                    vec3(91., 52., 35.) * (1. + 0.16 * (TAU * u * 4. + v).sin())
                };
                cut(
                    anchor + n * if j == 6 { 0.61 } else { 0.495 },
                    n,
                    Link::body(y),
                    dye,
                )
            });
        }
    }
}
