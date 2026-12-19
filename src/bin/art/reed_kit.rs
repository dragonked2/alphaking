//! Hand sewn profile details for the three river companies. The same silhouette
//! survives economy mode; metal lacing, cord work and fine reeds are distance detail.
use super::*;

const JADE: u32 = 0x244d46;
const PITCH: u32 = 0x242535;
const RUSSET: u32 = 0x8f3022;
const SELVEDGE: u32 = 0xd4ad73;

impl Pattern {
    pub(super) fn insignia(&mut self, role: RaiderRole) {
        match role {
            Cutter => {
                self.ferryman();
                self.bridge_harness(role);
            }
            Lancer => {
                self.lamellar();
                self.bridge_harness(role);
            }
            Sapper => {
                self.rain_mantle();
                self.bridge_harness(role);
            }
        }

        // A windward knot and a folded free end, independent of the rigid head
        // and mounted under the collar. The outer seam catches the reverse light.
        self.joint = STREAMER;
        let (length, width, cloth, inset) = match role {
            Cutter => (15.6, 1.84, 0xa64232, 0x692231),
            Lancer => (10.8, 1.33, 0xa02b22, 0x681e1c),
            Sapper => (12.4, 1.46, JADE, 0x182f2e),
        };
        let strips = if self.low { 5 } else { 10 };
        for ply in 0..2 {
            let p = |u: f32, v: f32| {
                let outer = ply as f32;
                let fold = (u * 1.45 + v * 7.3).sin();
                vec3(
                    outer * 0.57 + width * u * (1. - v * 0.18) + 4.2 * v + fold * 0.51,
                    -(length - 3.2 * outer) * v + u * v * 0.87,
                    -v * (4.7 + 5.2 * outer) + fold * 0.80 - outer * 0.68,
                )
            };
            for k in 0..strips {
                let a = k as f32 / strips as f32;
                let b = (k + 1) as f32 / strips as f32;
                for (left, right, c) in [
                    (-1., 0.18, cloth),
                    (0.18, 0.84, inset),
                    (0.84, 1., SELVEDGE),
                ] {
                    self.quad([p(left, b), p(right, b), p(right, a), p(left, a)], c);
                }
            }
        }
    }

    // Sew the role's carried mass to the chest/hip joints, preserving
    // bend and enemy hit reactions. No floating equipment on the hands.
    fn bridge_harness(&mut self, role: RaiderRole) {
        self.joint = CHEST;
        match role {
            Cutter => {
                // Broad interlocked straps meet a raised loop at the
                // sternum. The other arm can still swing clear of the knot.
                for (a, b, w) in [
                    (vec3(-3.92, 10.2, 3.12), vec3(0.56, 5.81, 4.65), 0.31),
                    (vec3(0.56, 5.81, 4.65), vec3(3.59, 2.29, 3.18), 0.39),
                    (vec3(3.7, 10.2, -2.71), vec3(0.84, 6.24, -4.42), 0.32),
                    (vec3(0.84, 6.24, -4.42), vec3(-3.43, 2.84, -3.64), 0.32),
                ] {
                    self.stitch(a, b, w, HIDE);
                }
                self.stitch(vec3(-0.35, 5.50, 4.72), vec3(1.11, 6.84, 4.79), 0.24, BRASS);
            }
            Lancer => {
                // Short rear lames hang over the belt. Read the heavy role
                // from behind too, without duplicating the front armor.
                for r in 0..3 {
                    let y = 8.2 - r as f32 * 1.74;
                    for n in -2_i32..=2 {
                        let x = n as f32 * 1.46;
                        let p = |u: f32, v: f32| {
                            vec3(
                                x + u * 0.72,
                                y - v * 1.77,
                                -4.19 + 0.042 * (x + u * 0.72).powi(2) - 0.20 * v,
                            )
                        };
                        self.quad(
                            [p(-1., 1.), p(1., 1.), p(1., 0.), p(-1., 0.)],
                            if (n + r) % 2 == 0 { METAL } else { INK },
                        );
                        if n.abs() <= 1 {
                            self.stitch(
                                p(-0.32, 0.27) - Vec3::Z * 0.05,
                                p(0.31, 0.74) - Vec3::Z * 0.05,
                                0.10,
                                BRASS,
                            );
                        }
                    }
                }
            }
            Sapper => {
                // A rolled wet-weather cloth and three bound reed ribs.
                // The back stays open around the separate flame canister.
                for i in 0..3 {
                    let x = -2.4 + 2.2 * i as f32;
                    self.stitch(vec3(x, 4.0, -5.94), vec3(x + 0.68, 8.15, -6.41), 0.37, WOOD);
                    self.stitch(vec3(x, 4.8, -6.04), vec3(x + 0.21, 5.54, -6.18), 0.42, HIDE);
                }
                self.stitch(
                    vec3(-3.15, 5.77, -5.58),
                    vec3(3.06, 6.85, -5.91),
                    0.30,
                    SELVEDGE,
                );
            }
        }
    }

    fn ferryman(&mut self) {
        self.joint = HEAD;
        // Ties descend from the inner lip of the straw hat, meeting under the jaw.
        for s in [-1., 1.] {
            let chin = vec3(s * 0.18, -2.5, 1.82);
            let cheek = vec3(s * 1.96, -1.35, 1.38);
            self.stitch(vec3(s * 3.27, 0.92, 1.14), cheek, 0.145, HIDE);
            self.stitch(cheek, chin, 0.125, HIDE);
        }
        self.joint = ARM + 3;
        // One forged shoulder plate with a hammered rim and knotted lacing.
        let at = |u: f32, v: f32| {
            let a = 1.55 + u * 1.63;
            vec3(
                a.sin() * (3.47 - v * 1.38),
                -4.08 + 5.93 * v + 0.96 * u * u,
                a.cos() * (3.47 - v * 1.12),
            )
        };
        let n = if self.low { 6 } else { 14 };
        for i in 0..n {
            let a = i as f32 * 2. / n as f32 - 1.;
            let b = (i + 1) as f32 * 2. / n as f32 - 1.;
            for (bottom, top, c) in [
                (0., 0.068, BRASS),
                (0.068, 0.15, HIDE),
                (0.15, 0.74, INK),
                (0.74, 1., METAL),
            ] {
                self.quad([at(a, bottom), at(b, bottom), at(b, top), at(a, top)], c);
            }
        }
        if !self.low {
            for k in [-0.79, -0.52, -0.25] {
                let lift = Vec3::Z * 0.12;
                self.stitch(at(k, 0.26) + lift, at(k - 0.08, 0.48) + lift, 0.12, BRASS);
            }
        }
    }

    fn lamellar(&mut self) {
        self.joint = HEAD;
        // Shallow black iron bowl with raised brass ribs, a narrow brow and cheek lames.
        let n = if self.low { 12 } else { 20 };
        self.surface(
            &[
                (0.38, 2.79, 3.04),
                (1.05, 2.92, 3.03),
                (2.20, 2.49, 2.63),
                (3.22, 1.54, 1.65),
                (3.77, 0.4, 0.51),
            ],
            n,
            INK,
            |p, _| p - Vec3::Z * 0.30,
        );
        self.surface(
            &[(0.48, 2.85, 3.12), (0.92, 2.96, 3.16)],
            n,
            BRASS,
            |p, a| p + Vec3::Z * (0.41 * a.cos().max(0.) - 0.26),
        );
        self.sew(
            Vec3::Z * (-0.3),
            &[(3.68, 1.01, 1.), (4.25, 0.71, 0.71), (4.73, 0.10, 0.10)],
            BRASS,
        );
        for s in [-1., 1.] {
            for i in 0..3 {
                let y = -0.46 - 1.07 * i as f32;
                // Open at the front and back: closing a partial ring across the
                // face creates a large false plate through the temple.
                let n = if self.low { 5 } else { 8 };
                let point = |j: usize, v: f32| {
                    let t = 0.98 + j as f32 / n as f32 * 2.16;
                    vec3(
                        s * t.sin() * (2.87 - v * 0.16),
                        y + v * 1.25 - 0.45 * (t - 0.98).sin(),
                        t.cos() * (2.66 - v * 0.13) - 0.25,
                    )
                };
                for j in 0..n {
                    let mut strip = [
                        point(j, 0.),
                        point(j + 1, 0.),
                        point(j + 1, 1.),
                        point(j, 1.),
                    ];
                    if s < 0. {
                        strip.reverse();
                    }
                    self.quad(strip, if i == 2 { HIDE } else { PITCH });
                }
            }
            let a = vec3(0., 2.94, 1.56);
            let b = vec3(s * 1.68, 2.19, 1.84);
            let c = vec3(s * 2.02, 1.04, 2.04);
            self.stitch(a, b, 0.09, BRASS);
            self.stitch(b, c, 0.10, BRASS);
        }
        self.joint = CHEST;
        // Raised, overlapping scalloped lames; bindings are shared with the base cuirass.
        for row in 0..4 {
            let y = 3.29 + row as f32 * 1.68;
            let w = 4.69 + row as f32 * 0.28;
            let depth = 3.83 + row as f32 * 0.16;
            for k in -4..=4 {
                let p = |u: f32, v: f32| {
                    let t = (k as f32 + u * 0.48) * 0.307;
                    let ridge = (1. - u.abs()) * 0.11 - v * 0.17;
                    vec3(
                        (w + ridge) * t.sin(),
                        y + 1.67 * v + 0.143 * u.abs(),
                        0.28 + (depth + ridge) * t.cos(),
                    )
                };
                for (a, b, c) in [(-1., 0., INK), (0., 1., METAL)] {
                    self.quad([p(a, 0.), p(b, 0.), p(b, 1.), p(a, 1.)], c);
                    if !self.low {
                        self.quad([p(a, -0.05), p(b, -0.05), p(b, 0.09), p(a, 0.09)], BRASS);
                    }
                }
                if k % 2 == 0 {
                    self.stitch(
                        p(-0.27, 0.3) + Vec3::Z * 0.08,
                        p(0.27, 0.83) + Vec3::Z * 0.08,
                        0.14,
                        RUSSET,
                    );
                }
            }
        }
    }

    fn rain_mantle(&mut self) {
        self.joint = CHEST;
        // Reed rain cape: leave the chest and signal arm open, wicker bundle at the back.
        let n = if self.low { 16 } else { 34 };
        for tier in 0..2 {
            for k in 0..n {
                let odd = (k * 7 + tier) as f32;
                let rag = 0.71 * odd.sin() + 0.28 * (odd * 2.).cos();
                let p = |u: f32, v: f32| {
                    let a = 0.51 + 5.26 * (u + k as f32) / n as f32;
                    let t = (tier as f32 * 0.37 + v * 0.63).min(1.);
                    let shoulder = a.sin().abs();
                    let wide = 3.2 + t * 5.52 + 0.28 * rag + (1. - u) * 0.17 - 0.44 * tier as f32;
                    let back = 3.31 + 3.86 * t;
                    vec3(
                        wide * a.sin(),
                        13.37 - 9.02 * t + 2.62 * t * shoulder + v * rag + 0.42 * u,
                        back * a.cos() - 0.83,
                    )
                };
                let dye = [0xa67a40, 0x9c6732, 0xbe8e4e, 0x956335][(k + 3 * tier) % 4];
                self.quad([p(0., 1.), p(1., 1.), p(1., 0.), p(0., 0.)], dye);
                if !self.low {
                    self.quad(
                        [p(0., 1.08), p(0.21, 1.12), p(0.21, 0.46), p(0., 0.46)],
                        THREAD,
                    );
                }
            }
        }
        // Bottle caps visible above the rattan pack.
        for s in [-1., 1.] {
            self.sew(
                vec3(0.58 + s * 3.21, 13.5, -4.39),
                &[(-2.2, 1.33, 1.35), (0.7, 1.29, 1.32), (1.35, 0.84, 0.94)],
                JADE,
            );
            self.sew(
                vec3(0.58 + s * 3.21, 13.5, -4.39),
                &[(1.2, 0.93, 0.99), (1.73, 0.98, 1.04)],
                BRASS,
            );
        }
    }
}
