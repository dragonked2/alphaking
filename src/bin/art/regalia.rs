//! Fitted over-patterns. All edging follows its own base cut so there
//! are no floating details on raised shoulders or at the belt seam.
use super::*;
impl Garment {
    pub(super) fn regalia(&mut self, rig: &Rig, school: School) {
        match school {
            School::JadeBlade => {
                self.brigandine();
                self.quilted_shoulders(rig);
                self.storm_skirt(rig);
            }
            School::MistFan => {
                self.heron_guard(rig);
            }
            School::StoneStaff => {
                self.document_case();
                self.temple_stole(rig);
            }
        }
    }
    // Twin woven stole ends hang in front of the long robe. The weight
    // passes from chest to pelvis and then follows each side's stride.
    fn temple_stole(&mut self, rig: &Rig) {
        for (i, side) in [1., -1.].into_iter().enumerate() {
            let thigh = rig.bones[rig.points[6 + i] as usize].parent.unwrap();
            let panel = |u: f32, v: f32, extra: f32, dye: Vec3| {
                let waist = ramp((v - 0.29) / 0.38);
                let q = 2. * u - 1.;
                let y = 33.1 - 20.6 * v - 0.53 * q * v.powi(5);
                let x = side * (1.51 + 2.12 * waist) + q * (0.74 + 0.44 * v);
                let z = 3.22 + 1.48 * (v * PI).sin() + waist * 1.8 + 0.25 * (u * PI).sin() + extra;
                let link = if v < 0.64 {
                    Link::body(y)
                } else {
                    Link(0, thigh, 0.46 * ramp((v - 0.64) / 0.36))
                };
                let mut q = cut(vec3(x, y, z), Vec3::Z, link, dye);
                q.tail = 0.22 * waist * waist;
                q
            };
            self.panel((4, 10), (3, 6), PINES, |u, v| {
                panel(
                    u,
                    v,
                    0.,
                    vec3(194., 149., 81.).lerp(vec3(143., 95., 57.), v),
                )
            });
            self.panel((4, 1), (3, 1), COTTON, |u, v| {
                panel(u, 0.89 + 0.098 * v, 0.06, vec3(64., 85., 81.))
            });
        }
    }

    /// A light laced coat of six staggered courses over dyed cotton.
    /// There is no uncovered web harness. The small iron scales taper
    /// down to the waist and the upper textile yoke carries the load.
    fn brigandine(&mut self) {
        let count = if self.low { 10 } else { 15 };
        let pitch = TAU / count as f32;
        for row in 0..6 {
            for col in 0..count {
                let center = (col as f32 + 0.5 * (row % 2) as f32) * pitch;
                self.panel((3, 1), (2, 1), -29., |u, v| {
                    let q = 2. * u - 1.;
                    let corner = q.abs().powi(4) * v;
                    let a = center + q * pitch * (0.477 - v * 0.020);
                    let n = circle(a);
                    let y = 31.06 - row as f32 * 1.21 - 1.42 * v - 0.76 * ramp((0.62 - n.z) / 1.62)
                        + 0.26 * corner;
                    let chest = ramp((y - 24.) / 6.);
                    let x = 4.53 + 1.46 * chest;
                    let z = 3.80 - 0.07 * chest;
                    let r = 0.083 + 0.106 * v + 0.108 * (1. - q * q) * (0.5 + v * 0.5);
                    let shade = 0.94 + 0.096 * (3.71 * col as f32 + 1.21 * row as f32).cos();
                    let edge = 0.91 + 0.24 * ramp((v - 0.52) / 0.48);
                    cut(
                        vec3(n.x * (x + r), y, 0.38 + n.z * (z + r)),
                        n + Vec3::Y * (0.07 - 0.13 * v),
                        Link::body(y),
                        vec3(103., 109., 99.) * shade * edge,
                    )
                });
            }
        }
        // Narrow russet ties follow the fitted neckline. Their path is
        // curved with the cloth; no rigid projections beside the collar.
        for side in [-1., 1.] {
            self.panel((8, 3), (5, 2), HIDE, |u, v| {
                let y = 31.08 + u * 2.807 + (v - 0.5) * 0.53;
                let a = side * (0.40 + 0.83 * u + 0.11 * v);
                let n = circle(a);
                let taper = ramp((y - 32.11) / 2.89);
                let x = 5.79 * (1. - taper) + 1.76 * taper;
                let z = 3.17 * (1. - taper) + 1.85 * taper;
                cut(
                    vec3(n.x * (x + 0.11), y, 0.53 + n.z * (z + 0.15)),
                    n,
                    Link::body(y),
                    vec3(108., 62., 44.) * (0.91 + 0.21 * (v * PI).sin()),
                )
            });
        }
    }
    // Thick waxed panels end behind the calves rather than closing
    // across the knees. Separate cut panels let each thigh carry its hem.
    fn storm_skirt(&mut self, rig: &Rig) {
        for (i, side) in [1., -1.].into_iter().enumerate() {
            let calf = rig.points[6 + i] as usize;
            let thigh = rig.bones[calf].parent.unwrap();
            let pattern = |u: f32, v: f32, lip: f32| {
                let a = side * (1.63 + u * 1.44);
                let n = circle(a);
                let pleat = (u * TAU * 2.5 + v * 1.4).cos();
                let flare = v * (1.90 + 0.28 * pleat);
                let y = 23.2 - v * (11.8 + 2.1 * u + 0.7 * (u * PI).sin());
                let p = vec3(
                    n.x * (4.72 + flare + lip),
                    y,
                    n.z * (4.41 + flare + lip * 1.3) - 0.27,
                );
                let knee = ramp((v - 0.48) / 0.50) * 0.32;
                let joint = if v < 0.49 {
                    Link(0, thigh, 0.87 * ramp(v * 2.09))
                } else {
                    Link(thigh, calf, knee)
                };
                let mut q = cut(p, n, joint, vec3(48., 78., 75.) * (0.93 + 0.18 * pleat));
                q.tail = 0.50 * v * v;
                q
            };
            self.panel((6, 5), (5, 4), PINES, |u, v| pattern(u, v, 0.));
            self.panel((6, 2), (5, 1), HIDE, |u, v| {
                let mut q = pattern(u, 0.903 + 0.093 * v, 0.092);
                q.dye = if v > 0.51 {
                    vec3(137., 112., 73.)
                } else {
                    LEATHER * 0.68
                };
                q
            });
            self.panel((1, 7), (1, 5), COTTON, |u, v| {
                let mut q = pattern(0.908 + 0.081 * u, v, 0.074);
                q.dye = vec3(102., 121., 96.);
                q
            });
        }
    }
    /// Asymmetric quilted bow-side pad cut away from the neck and draw
    /// arm. Dark twill and a narrow warm binding; no spherical mantle or
    /// trailing ribbons competing with the wearer’s face and hairstyle.
    fn heron_guard(&mut self, rig: &Rig) {
        let shoulder = rig.points[5] as usize;
        let sample = |u: f32, v: f32, lift: f32, dye: Vec3| {
            let a = -0.40 - 2.27 * u;
            let n = circle(a);
            let edge = (u * PI).sin().max(0.).powf(0.7);
            let r = (0.74 + 1.42 * edge) * v + lift;
            let x = n.x * (4.37 + r);
            let y = 32.94 - (2.02 + 1.10 * edge) * v + 0.28 * n.z;
            let z = n.z * (2.81 + r * 0.42) + 0.63;
            let weight = ramp((x.abs() - 2.55) / 3.1) * 0.71;
            cut(
                vec3(x, y, z),
                (n * 0.7 + Vec3::Y).normalize(),
                Link(3, shoulder, weight),
                dye,
            )
        };
        self.panel((14, 4), (8, 3), COTTON, |u, v| {
            let ribs = 0.96 + 0.10 * (u * 6. * TAU + v * 1.7).cos();
            sample(u, v, 0., vec3(45., 66., 75.) * ribs)
        });
        self.panel((14, 1), (8, 1), COTTON, |u, v| {
            sample(u, 0.89 + 0.103 * v, 0.065, vec3(120., 102., 70.))
        });
    }

    // Two fitted textile shoulder caps curve around the real upper arm.
    // They roll toward the armpit rather than standing up into a fin.
    fn quilted_shoulders(&mut self, rig: &Rig) {
        for (i, side) in [1., -1.].into_iter().enumerate() {
            let arm = rig.points[4 + i] as usize;
            let bind = |i: usize| rig.bones[i].inverse.inverse().w_axis.truncate() * SCALE;
            let (shoulder, elbow) = (bind(arm), bind(arm + 1));
            let axis = (elbow - shoulder).normalize_or(Vec3::NEG_Y);
            let across = axis.cross(Vec3::Z).normalize_or(Vec3::X);
            let other = across.cross(axis);
            let sample = |u: f32, v: f32, lift: f32, dye: Vec3| {
                let a = u * TAU;
                let n = across * a.cos() + other * a.sin();
                let cap = (-n.y).max(0.);
                let t = -0.285 + v * (0.78 - 0.20 * cap);
                let cuff = 0.45 + 0.55 * ramp((t + 0.35) / 0.44);
                let quilt = (v * TAU * 2.3 + 0.44 * a.cos()).sin().abs();
                let r = cuff * (2.02 + 0.16 * (v * PI).sin() + 0.061 * quilt) + lift;
                let p = shoulder.lerp(elbow, t) + n * r - Vec3::Y * 0.19;
                cut(p, n, Link(3, arm, ramp((t + 0.35) / 0.55)), dye)
            };
            self.panel((12, 6), (9, 5), COTTON, |u, v| {
                sample(
                    u,
                    v,
                    0.,
                    vec3(90., 127., 122.) * (0.88 + 0.115 * (v * TAU * 3.0).cos()),
                )
            });
            self.panel((13, 2), (9, 1), HIDE, |u, v| {
                sample(
                    u,
                    0.91 + v * 0.087,
                    0.081,
                    vec3(112., 76., 53.) * (0.91 + 0.12 * side),
                )
            });
            for i in 1..=3 {
                self.panel((13, 1), (9, 1), COTTON, |u, v| {
                    sample(
                        u,
                        i as f32 * 0.225 + 0.024 * v,
                        0.042,
                        vec3(137., 144., 114.),
                    )
                });
            }
        }
    }

    // Leather scroll-case riding at the belt, bound in three brass
    // collars. A shallow domed cap on either end catches rim light.
    fn document_case(&mut self) {
        let axis = vec3(0.6, 0.8, 0.);
        let radial = vec3(0.8, -0.6, 0.);
        let point = |u: f32, v: f32, r: f32, dye: Vec3| {
            let n = radial * (TAU * u).sin() + Vec3::Z * (TAU * u).cos();
            let p = vec3(2.76, 22.53, -3.92) + axis * ((v - 0.5) * 10.38) + r * n;
            cut(
                p,
                n,
                Link::single(0),
                dye * (0.92 + 0.079 * (TAU * u * 4.).cos()),
            )
        };
        self.panel((10, 5), (6, 3), HIDE, |u, v| {
            point(u, v, 1.07 * ramp(v.min(1. - v) * 7.), LEATHER * 1.17)
        });
        // Belt loops bridge the rear of the case to the waist wrap.
        for t in [0.34, 0.61] {
            self.panel((6, 2), (3, 2), HIDE, |u, v| {
                let mut q = point(0.26 + 0.63 * u, t + (v - 0.5) * 0.079, 1.16, LEATHER * 0.78);
                q.p.z += 1.48 * ramp((0.16 - u) * 6.25);
                q
            });
        }
        for t in [0.139, 0.47, 0.861] {
            self.panel((10, 2), (6, 1), BRASS, |u, v| {
                point(
                    u,
                    t + (v - 0.5) * 0.072,
                    1.102 + 0.074 * (v * PI).sin(),
                    BRONZE * (0.59 + 0.39 * (PI * v).sin()),
                )
            });
        }
    }
}
