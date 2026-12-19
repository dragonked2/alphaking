//! Elder Lin's formal mantle and the post house's linen courier habit.
//! All shapes are authored against the baked head, torso and arm joints;
//! the existing map/parcel meshes keep their authored LOAD pivots.
use super::*;

pub(super) fn shape_postmaster(loom: &mut Loom<'_>) {
    for batch in &mut *loom.batches {
        for (b, v) in batch.bind.iter_mut().zip(&mut batch.mesh.vertices) {
            if b.a as usize != HEAD || b.material > 2 {
                continue;
            }
            let p = b.point;
            let front = ramp((p.z - 1.1) / 1.6);
            let band = |y: f32, w: f32| ramp(1. - (p.y - y).abs() / w);
            let x = p.x.abs();
            let cheek = band(34.46, 1.12);
            let jaw = band(33.21, 1.22);
            let bridge = band(35.06, 1.11) * ramp((0.6 - x) / 0.57);
            let lower_lid = band(35.33, 0.32) * ramp((x - 0.25) / 0.67);
            // Use one deformation field on face, eyebrows and lids so
            // narrowing the lower face doesn't leave the eyes detached.
            b.point.x *= 1. + cheek * 0.084 - jaw * 0.068;
            b.point.y += 0.04 * front * jaw;
            b.point.z += front * (0.16 * bridge + 0.12 * jaw - 0.068 * lower_lid);
            if b.material == 0 {
                let dye = vec3(252., 231., 212.) - vec3(0., 10., 12.) * cheek * front;
                v.color = rgba(dye);
                b.material = FIXED;
            }
        }
    }
}

impl Loom<'_> {
    pub(super) fn temple_mantle(&mut self) {
        // Weighted yoke with a short open front and longer downward
        // fall at either shoulder. It's shell-thickness wool, not metal.
        let mantle = |u: f32, v: f32, border: f32| {
            let a = (u - 0.5) * 5.32 + PI;
            let n = ring(a);
            let spread = (v * 1.37).sin();
            let gather = 0.22 * (a * 8. + v * 2.8).cos()
                + 0.11 * (a * 17. - v * 3.1).sin();
            let fall = 5.31 + 3.60 * n.x.abs() + 2.03 * -n.z;
            let p = vec3(
                n.x * (1.96 + 5.9 * spread + gather * v + border),
                34.68 - fall * v.powf(1.7) + 0.27 * n.x * v + border,
                0.57 + n.z * (1.82 + 3.25 * spread + gather * v + border),
            );
            let shoulder = if n.x > 0. { LEFT_ARM } else { RIGHT_ARM };
            at(p, n, SPINE, vec3(53., 77., 89.) * (1.03 + 0.66 * gather))
                .blend(shoulder, ramp((p.x.abs() - 3.5) / 4.5) * 0.54)
        };
        self.panel((14, 5), (12, 5), WOOL, |u, v| mantle(u, v, 0.));
        self.panel((14, 1), (12, 2), WOOL, |u, v| {
            let mut s = mantle(u, 0.91 + 0.085 * v, 0.075);
            s.c = if v > 0.55 { LINEN } else { OCHRE };
            s
        });
        // Fitted soft cap with raised central fluting. The curve seats
        // into the scalp behind the temples, leaving forehead/hair clear.
        let cap = |u: f32, v: f32, offset: f32| {
            let a = u * TAU;
            let n = ring(a);
            let crown = ramp(v);
            let r = (1. - 0.96 * v.powf(2.6)).max(0.025);
            let seam = 0.075 * (a * 7.0).cos();
            let p = vec3(
                n.x * (2.21 + offset + seam) * r,
                38.34 + 4.08 * v + 0.29 * n.z * (1. - v),
                0.38 - 0.91 * crown + n.z * (2.37 + offset + seam) * r,
            );
            at(p, n, HEAD, vec3(46., 59., 64.) * (1. + seam * 2.))
        };
        self.panel((16, 6), (12, 5), WOOL, |u, v| cap(u, v, 0.));
        self.panel((16, 1), (12, 2), WOOL, |u, v| {
            let mut s = cap(u, 0.033 + 0.105 * v, 0.082);
            s.c = if v > 0.5 { OCHRE } else { vec3(101., 65., 56.) };
            s
        });
        // One restrained bronze fastening at the centre of the brow.
        self.panel((8, 3), (6, 3), COPPER, |u, v| {
            let n = ring(u * TAU) * (v * PI).sin() + Vec3::Y * (v * PI).cos();
            at(vec3(0., 39.01, 2.72) + n * vec3(0.53, 0.61, 0.23), n, HEAD, OCHRE * 1.13)
        });
    }

    pub(super) fn postmaster(&mut self, pivots: &Pivots) {
        self.layer = 2;
        // Fitted wrap jacket, larger over the hip and closed around the
        // neck and torso. Shoulder and head keep their existing motion.
        let coat = |a: f32, v: f32, edge: f32| {
            let n = ring(a);
            let y = 13.7 + 18.82 * v + 1.38 * n.z * (1. - v);
            let waist = ramp(1. - (y - 22.3).abs() / 5.92);
            let hips = ramp((22.6 - y) / 7.2);
            let neck = ramp((y - 29.9) / 2.92);
            let fold = (a * 13. + v * 4.88).sin() * 0.17 + (a * 7. - v * 8.7).sin() * 0.11;
            let body_x = 5.11 + hips * 0.96 - waist * 0.92;
            let body_z = 4.15 + hips * 0.77 - waist * 0.21;
            let p = vec3(
                n.x * (body_x + (1.87 - body_x) * neck + fold + edge),
                y,
                0.62 - 0.29 * neck + n.z * (body_z + (1.90 - body_z) * neck + fold + edge),
            );
            let dye = vec3(143., 69., 59.) * (0.95 + fold * 0.79 + 0.10 * n.z);
            at(p, n, HIPS, dye).blend(SPINE, ramp((y - 18.) / 5.8))
        };
        self.panel((22, 12), (14, 8), WOOL, |u, v| coat(u * TAU, v, 0.));
        self.panel((20, 3), (12, 2), WOOL, |u, v| {
            let mut s = coat(u * TAU, v * 0.12, 0.094);
            s.c = if v < 0.44 { vec3(39., 73., 84.) } else { LINEN };
            s
        });
        // The high diagonal wrap and cloth sash read from the actual
        // conversation camera, rather than an ornament lost at its feet.
        for side in [-1., 1.] {
            self.panel((5, 12), (3, 7), WOOL, |u, v| {
                let len = if side < 0. { 0.63 } else { 0.32 };
                let a = side * (1.27 * (-v * 4.).exp() - 0.71 * v) + (u - 0.5) * 0.42;
                let mut s = coat(a, 0.985 - len * v, 0.17);
                s.c = if u < 0.23 { vec3(167., 124., 82.) } else { vec3(226., 205., 162.) };
                s
            });
        }
        self.panel((20, 4), (12, 3), WOOL, |u, v| {
            let angle = u * TAU;
            let mut s = coat(angle, 0.39 + v * 0.13 + 0.029 * angle.cos(), 0.31);
            s.c = if v < 0.19 || v > 0.88 { OCHRE } else { vec3(43., 74., 92.) };
            s
        });
        for (arm, palm) in [(LEFT_ARM, 7), (RIGHT_ARM, PALM)] {
            let (a, b, c) = (pivots[arm], pivots[arm + 1], pivots[palm]);
            let sleeve = |u: f32, v: f32, extra: f32| {
                let flex = ramp((v - 0.40) / 0.19);
                let axis = (b - a).lerp(c - b, flex).normalize();
                let right = axis.cross(Vec3::Z).normalize_or(Vec3::X);
                let n = right * (u * TAU).cos() + right.cross(axis) * (u * TAU).sin();
                let t = 1.58 * v - 0.12;
                let p = if t < 1. { a.lerp(b, t) } else { b.lerp(c, t - 1.) };
                let wrinkle = (u * 31.4 + v * 12.8).sin() * 0.15;
                let r = (1.84 - 0.46 * v + wrinkle + extra) * (0.68 + 0.32 * ramp(v * 7.));
                at(p + n * r, n, arm, vec3(132., 64., 57.) * (1.01 + wrinkle * 0.76))
                    .blend(arm + 1, flex)
            };
            self.panel((12, 10), (8, 6), WOOL, |u, v| sleeve(u, v, 0.));
            self.panel((12, 2), (8, 2), WOOL, |u, v| {
                let mut s = sleeve(u, 0.85 + v * 0.15, 0.085);
                s.c = if v < 0.44 { OCHRE } else { vec3(46., 75., 88.) };
                s
            });
        }
        self.meis_hair();
    }

    fn meis_hair(&mut self) {
        // Swept tight hair with a continuous hairline, one tied rear
        // knot and a prominent pin. No alpha-card fallback is required.
        let hair = vec3(43., 34., 32.);
        self.panel((24, 12), (16, 7), THREAD, |u, v| {
            let a = (u - 0.5) * TAU;
            let n = ring(a);
            let r = (v * 1.56).cos();
            let side = ramp(n.z);
            let line = 33.6 + 3.14 * side + 0.22 * n.x * side;
            let peak = 38.56 + 0.27 * n.x;
            let fiber = 0.054 * (a * 11. + 5.4 * v).cos();
            let p = vec3(
                n.x * (1.92 + fiber) * r,
                line + (peak - line) * (v * 1.56).sin(),
                1.44 - 0.43 * v + n.z * (2.19 + fiber) * r,
            );
            at(p, n, HEAD, hair * (0.91 + 1.42 * fiber))
        });
        for (i, anchor) in [vec3(0.48, 38.16, -0.78), vec3(0.49, 37.79, -1.81)]
            .into_iter().enumerate()
        {
            self.panel((16, 9), (10, 5), THREAD, |u, v| {
                let a = u * TAU;
                let n = ring(a) * (v * PI).sin() + Vec3::Y * (v * PI).cos();
                let turn = 0.1 * (a * 11. + 5.1 * v).cos();
                at(anchor + n * vec3(1.23, 1.15, 1.17) * (1. - 0.19 * i as f32),
                    n, HEAD, hair * (1.02 + turn))
            });
        }
        self.panel((8, 5), (5, 3), COPPER, |u, v| {
            let n = vec3(0., (u * TAU).cos(), (u * TAU).sin());
            let x = -1.4 + 4.1 * v;
            let r = 0.092 + 0.12 * ramp((v - 0.8) * 5.);
            at(vec3(x, 38.22 + 0.38 * v, -1.58) + n * r, n, HEAD,
                vec3(194., 152., 86.))
        });
    }
}
