//! Engraved field emblems shared by the class cards, skill bar and navigation.
//! Shapes use a 28-unit coordinate space and remain recognizable without hue.
use super::{Layout, Overlay};
use lantern_vale::world::School;
use macroquad::prelude::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Mark {
    Blade,
    Crescent,
    Lunge,
    Bow,
    Moonshot,
    Retreat,
    Staff,
    Bell,
    Ward,
    Dash,
    Guard,
    Tonic,
    Journal,
    Pack,
    Spoils,
    Forge,
    Arena,
    Mastery,
    Atlas,
    Menu,
    Pursuit,
    Mend,
    Balance,
    Pounce,
}

#[derive(Clone, Copy)]
pub(super) struct Inlay {
    pub face: Color,
    pub light: Color,
    pub shade: Color,
}

struct Engraving {
    u: Layout,
    center: Vec2,
    scale: f32,
}

type Pt = (f32, f32);

impl Engraving {
    fn point(&self, p: Pt) -> Vec2 {
        self.center + vec2(p.0, p.1) * self.scale
    }

    // All plates are convex. Curved cuts are connected strokes, not opaque
    // background masks, so their silhouette survives dimming and scale.
    fn plate(&self, points: &[Pt], color: Color) {
        if let Some((&a, rest)) = points.split_first() {
            let a = self.point(a) * self.u.k;
            for pair in rest.windows(2) {
                draw_triangle(
                    a,
                    self.point(pair[0]) * self.u.k,
                    self.point(pair[1]) * self.u.k,
                    color,
                );
            }
        }
    }

    fn edge(&self, a: Pt, b: Pt, width: f32, color: Color) {
        self.u
            .line(self.point(a), self.point(b), width * self.scale, color);
    }

    fn trace(&self, points: &[Pt], width: f32, color: Color) {
        for pair in points.windows(2) {
            self.edge(pair[0], pair[1], width, color);
        }
    }

    fn ring(&self, center: Pt, radius: f32, width: f32, color: Color) {
        let at = |i: usize| {
            let a = i as f32 * std::f32::consts::TAU / 16.;
            (center.0 + a.cos() * radius, center.1 + a.sin() * radius)
        };
        for i in 0..16 {
            self.edge(at(i), at(i + 1), width, color);
        }
    }

    fn seal(&self, (x, y): Pt, r: f32, c: Color) {
        self.plate(&[(x, y - r), (x + r, y), (x, y + r), (x - r, y)], c);
    }

    fn blade(&self, p: Inlay) {
        // Long jian blade: a visible dark bevel, narrow fuller and pinched guard.
        self.plate(
            &[(-7., 3.), (5., -10.), (12., -13.), (10., -6.), (-4., 7.)],
            p.face,
        );
        self.plate(&[(-7., 3.), (12., -13.), (6., -6.), (-5., 5.)], p.light);
        self.edge((-5., 5.), (7., -7.), 0.8, p.shade);
        self.edge((-5., 5.), (-11., 11.), 3.4, p.shade);
        self.edge((-9., 2.), (-2., 9.), 2.7, p.face);
        self.edge((-10., 11.), (-11.6, 12.6), 3.1, p.light);
    }

    fn crescent(&self, p: Inlay) {
        // Outer and inner banks are stitched independently. No background
        // overlay is needed to cut the hollow from this sweep.
        let edge = [
            (-13., -5.),
            (-10., 1.),
            (-4., 6.),
            (4., 7.),
            (10., 3.),
            (13., -6.),
        ];
        let bank = [
            (-13., -5.),
            (-8., -0.7),
            (-3., 1.2),
            (4., 1.5),
            (9., -1.),
            (13., -6.),
        ];
        for (a, b) in edge.windows(2).zip(bank.windows(2)) {
            self.plate(&[a[0], a[1], b[1], b[0]], p.face);
        }
        self.trace(&edge, 1.25, p.light);
        self.trace(&[(-9., 7.), (-4., 10.), (4., 11.), (8., 9.)], 1.25, p.shade);
    }

    fn moonshot(&self, p: Inlay) {
        // Broad upright moon crescent and a clearly separate flying arrow.
        let outer = [
            (-4., -12.),
            (-10., -8.),
            (-12., -2.),
            (-11., 5.),
            (-8., 10.),
            (-2., 12.),
        ];
        let inner = [
            (-4., -12.),
            (-6., -7.),
            (-7., -2.),
            (-6., 4.),
            (-5., 8.),
            (-2., 12.),
        ];
        for (a, b) in outer.windows(2).zip(inner.windows(2)) {
            self.plate(&[a[0], a[1], b[1], b[0]], p.face);
        }
        self.trace(&outer, 1.25, p.light);
        self.edge((-5., 7.), (8., -5.), 2.25, p.light);
        self.plate(&[(3., -6.), (12., -9.), (10., 0.)], p.face);
        self.trace(&[(-5., 7.), (-1., 7.), (3., 4.)], 1.35, p.shade);
    }

    fn shield(&self, p: Inlay) {
        self.plate(
            &[
                (0., -12.),
                (10., -8.),
                (9., 3.),
                (6., 8.),
                (0., 13.),
                (-6., 8.),
                (-9., 3.),
                (-10., -8.),
            ],
            p.face,
        );
        self.plate(
            &[(0., -12.), (10., -8.), (9., 3.), (6., 8.), (0., 13.)],
            p.shade,
        );
        self.trace(
            &[
                (0., -9.),
                (-7.5, -6.),
                (-6.4, 3.),
                (0., 9.4),
                (6.4, 3.),
                (7.5, -6.),
                (0., -9.),
            ],
            1.35,
            p.light,
        );
        self.seal((0., -0.5), 3.8, p.light);
        self.seal((0.4, 0.), 1.85, p.shade);
    }

    fn ward(&self, p: Inlay) {
        // Bronze-script amulet suspended from a knotted cord, not a second shield.
        self.ring((0., -10.), 2.35, 1.5, p.light);
        self.trace(&[(-5., -8.), (0., -5.), (5., -8.)], 1.35, p.face);
        self.plate(
            &[
                (-7., -6.),
                (7., -6.),
                (8., -5.),
                (8., 7.),
                (0., 11.),
                (-8., 7.),
                (-8., -5.),
            ],
            p.face,
        );
        self.plate(
            &[(-6., -4.), (6., -4.), (6., 6.), (0., 9.), (-6., 6.)],
            p.shade,
        );
        self.trace(
            &[(-4., -1.), (4., -1.), (2., 2.), (-2., 2.), (0., 5.)],
            1.2,
            p.light,
        );
        self.edge((0., 11.), (0., 13.), 1.8, p.light);
    }

    fn draw(&self, mark: Mark, p: Inlay) {
        use Mark::*;
        match mark {
            Blade => self.blade(p),
            Crescent => self.crescent(p),
            Lunge => {
                // A thrust reads as a long horizontal spear-point, unlike J's diagonal steel.
                self.plate(
                    &[
                        (-7., -1.),
                        (4., -2.5),
                        (12.5, -5.),
                        (9., 1.),
                        (3.5, 3.),
                        (-7., 2.),
                    ],
                    p.face,
                );
                self.trace(&[(-11., 1.), (3.5, 0.7), (12.5, -5.)], 1.5, p.light);
                self.edge((-7., -3.3), (-6., 3.8), 1.9, p.light);
                self.edge((-13., -5.), (-1., -5.), 1.6, p.shade);
                self.edge((-11., 6.), (2., 5.), 1.4, p.face);
                self.edge((-6., 9.), (-0.5, 8.), 1.15, p.shade);
            }
            Bow => {
                self.trace(
                    &[
                        (-4., -12.),
                        (0., -10.),
                        (4., -9.),
                        (7., -5.),
                        (8., 0.),
                        (7., 5.),
                        (4., 9.),
                        (0., 10.),
                        (-4., 12.),
                    ],
                    2.65,
                    p.face,
                );
                self.trace(&[(-4., -12.), (-6., 0.), (-4., 12.)], 1.5, p.light);
                self.edge((-10., 0.), (9., 0.), 1.8, p.light);
                self.plate(&[(8., -3.), (13., 0.), (8., 3.)], p.face);
                self.edge((8., -1.5), (8., 1.5), 3.5, p.shade);
            }
            Moonshot => self.moonshot(p),
            Retreat => {
                // A bold backwards step under a stripped-off arrowhead.
                self.plate(&[(-13., 4.), (-6., -2.), (-6., 10.)], p.face);
                self.plate(&[(-6., 1.), (7., 1.), (7., 6.5), (-6., 6.5)], p.face);
                self.edge((-13., 4.), (-6., -2.), 1.1, p.light);
                self.edge((-5., -7.), (8., -8.), 1.8, p.light);
                self.plate(&[(7., -11.), (12., -8.), (7., -5.)], p.face);
                self.edge((8., 4.), (12., 4.), 1.5, p.shade);
                self.edge((-1., 10.), (6., 10.), 1.25, p.shade);
            }
            Staff => {
                // Ruyi head, collared hardwood shaft and separate steel heel.
                self.edge((-7., 12.), (3., -6.), 3.1, p.face);
                self.edge((-7.7, 11.), (2.6, -5.8), 1.1, p.light);
                self.plate(
                    &[
                        (0., -5.),
                        (-0.8, -9.),
                        (2.5, -12.),
                        (8., -12.),
                        (11., -9.),
                        (10., -5.),
                        (6., -3.),
                        (2.8, -3.5),
                    ],
                    p.face,
                );
                self.trace(
                    &[
                        (1., -8.),
                        (3.5, -10.4),
                        (7.5, -10.4),
                        (9.1, -8.5),
                        (6., -6.),
                    ],
                    1.25,
                    p.light,
                );
                self.edge((0.5, -5.1), (4.7, -2.8), 1.5, p.shade);
                self.edge((-7.1, 9.), (-4.9, 10.3), 1.15, p.shade);
            }
            Bell => {
                self.ring((0., -9.7), 2.5, 1.65, p.light);
                self.plate(
                    &[
                        (-4., -7.),
                        (4., -7.),
                        (6.2, 1.),
                        (10., 5.),
                        (-10., 5.),
                        (-6.2, 1.),
                    ],
                    p.face,
                );
                self.plate(
                    &[(0., -7.), (4., -7.), (6.2, 1.), (10., 5.), (1., 5.)],
                    p.shade,
                );
                self.trace(
                    &[(-4., -6.5), (-5.5, 1.), (-9.5, 5.), (9.5, 5.)],
                    1.5,
                    p.light,
                );
                self.seal((0., 8.), 2.3, p.light);
            }
            Ward => self.ward(p),
            Guard => self.shield(p),
            Dash => {
                // Soft travelling boot, held in profile; the heel and pointed toe carry the read.
                self.plate(
                    &[
                        (-2., -12.),
                        (4., -12.),
                        (5., -4.),
                        (9., 0.),
                        (13., 2.),
                        (12., 6.),
                        (1., 6.),
                        (-4., 3.),
                        (-4., -5.),
                    ],
                    p.face,
                );
                self.trace(&[(-4., 2.), (1., 4.), (11.5, 4.)], 1.7, p.shade);
                self.trace(
                    &[(-2., -10.8), (3.5, -10.8), (4.5, -4.5), (8., -0.5)],
                    1.3,
                    p.light,
                );
                self.edge((-13., -3.), (-7., -3.), 1.85, p.light);
                self.edge((-12., 2.), (-8., 2.), 1.55, p.face);
                self.edge((-4., 9.), (8., 9.), 1.6, p.shade);
            }
            Tonic => {
                // Tied gourd with shoulders and a small vermilion maker's seal.
                self.plate(
                    &[
                        (-3.2, -9.),
                        (3.2, -9.),
                        (4.5, -6.),
                        (3.3, -2.),
                        (-3.3, -2.),
                        (-4.5, -6.),
                    ],
                    p.face,
                );
                self.plate(
                    &[
                        (-3.3, -2.),
                        (3.3, -2.),
                        (7.8, 2.),
                        (8.6, 8.),
                        (5., 11.),
                        (0., 12.),
                        (-5., 11.),
                        (-8.6, 8.),
                        (-7.8, 2.),
                    ],
                    p.face,
                );
                self.plate(
                    &[
                        (0., -2.),
                        (3.3, -2.),
                        (7.8, 2.),
                        (8.6, 8.),
                        (5., 11.),
                        (0., 12.),
                    ],
                    p.shade,
                );
                self.edge((-3.3, -10.4), (3.3, -10.4), 2.4, p.light);
                self.edge((-4., -2.5), (4., -2.5), 1.6, p.light);
                self.trace(&[(-5., 2.), (-6., 6.), (-3.8, 9.)], 1.4, p.light);
                self.seal((1.2, 4.7), 2.9, p.light);
            }
            Journal => {
                for side in [-1., 1.] {
                    self.trace(
                        &[
                            (0., -5.),
                            (8. * side, -9.),
                            (11. * side, -8.),
                            (11. * side, 6.),
                            (0., 10.),
                        ],
                        2.,
                        p.light,
                    );
                    self.edge((4. * side, -1.), (8. * side, -3.), 1.75, p.face);
                    self.edge((4. * side, 3.), (8. * side, 1.), 1.75, p.face);
                }
                self.edge((0., -5.), (0., 10.), 2., p.light);
            }
            Pack => {
                self.trace(
                    &[(-4., -10.), (-3., -12.), (3., -12.), (4., -10.)],
                    1.9,
                    p.light,
                );
                self.plate(
                    &[
                        (-7., -9.),
                        (7., -9.),
                        (10., -5.),
                        (10., 8.),
                        (7., 11.),
                        (-7., 11.),
                        (-10., 8.),
                        (-10., -5.),
                    ],
                    p.face,
                );
                self.plate(
                    &[(-8., -6.), (8., -6.), (8., -1.), (0., 3.5), (-8., -1.)],
                    p.shade,
                );
                for x in [-5.5, 5.5] {
                    self.edge((x, -7.), (x, 7.), 1.75, p.light);
                    self.seal((x, 4.), 1.85, p.shade);
                }
            }
            Spoils => {
                // Cinched cloth drop-bag, distinguishable from the structured pack.
                self.plate(&[(-6., -11.), (6., -11.), (3., -5.), (-3., -5.)], p.face);
                self.plate(
                    &[
                        (-3., -5.),
                        (3., -5.),
                        (8., -0.2),
                        (10., 5.),
                        (8., 9.),
                        (0., 12.),
                        (-8., 9.),
                        (-10., 5.),
                        (-8., -0.2),
                    ],
                    p.face,
                );
                self.plate(
                    &[
                        (0., -5.),
                        (3., -5.),
                        (8., -0.2),
                        (10., 5.),
                        (8., 9.),
                        (0., 12.),
                    ],
                    p.shade,
                );
                self.edge((-5., -5.), (5., -5.), 2., p.light);
                self.trace(&[(3., -5.), (8., -4.), (9., -7.)], 1.25, p.light);
                self.trace(&[(-3.5, -2.), (-6., 3.), (-6., 7.)], 1.2, p.light);
                self.seal((0., 6.), 2., p.light);
            }
            Forge => {
                self.plate(
                    &[(-12., -8.), (12., -8.), (8., -2.), (4., 0.), (-5., 0.)],
                    p.light,
                );
                self.plate(
                    &[
                        (-4., -1.),
                        (5., -1.),
                        (4., 6.),
                        (9., 7.),
                        (9., 10.),
                        (-9., 10.),
                        (-9., 7.),
                    ],
                    p.face,
                );
            }
            Arena => {
                self.trace(&[(-9., -9.), (8., 8.), (11., 11.)], 2.6, p.light);
                self.trace(&[(9., -9.), (-8., 8.), (-11., 11.)], 2.6, p.light);
                self.edge((-11., 4.), (-4., 11.), 2., p.face);
                self.edge((11., 4.), (4., 11.), 2., p.face);
            }
            Mastery => {
                self.trace(&[(0., 11.), (0., -10.)], 2., p.light);
                self.trace(&[(0., 5.), (-9., -1.), (-9., -7.)], 2., p.face);
                self.trace(&[(0., 5.), (9., -1.), (9., -7.)], 2., p.face);
                for x in [-9., 0., 9.] {
                    self.seal((x, if x == 0. { -10. } else { -7. }), 2.6, p.light);
                }
            }
            Atlas => {
                self.trace(
                    &[
                        (-12., -6.),
                        (-4., -10.),
                        (4., -6.),
                        (12., -10.),
                        (12., 6.),
                        (4., 10.),
                        (-4., 6.),
                        (-12., 10.),
                        (-12., -6.),
                    ],
                    1.9,
                    p.light,
                );
                self.edge((-4., -10.), (-4., 6.), 1.7, p.face);
                self.edge((4., -6.), (4., 10.), 1.7, p.face);
            }
            Menu => {
                for y in [-7., 0., 7.] {
                    self.edge((-10., y), (10., y), 2.0, p.light);
                    self.seal((if y == 0. { 5. } else { -4. }, y), 3., p.face);
                }
            }
            Mend => {
                // Silk field dressing folded around the wound, rather than a
                // generic health cross or another liquid tonic.
                self.plate(
                    &[
                        (-11., 5.),
                        (-5., -8.),
                        (7., -8.5),
                        (11., -3.5),
                        (5., 9.),
                        (-7., 10.),
                    ],
                    p.face,
                );
                self.edge((-9., 6.), (-3., -7.), 1.45, p.light);
                self.edge((-4., 8.), (2., -7.), 1.7, p.shade);
                self.edge((1., 8.), (7., -7.), 1.7, p.shade);
                self.trace(&[(6., 8.), (11., -3.5), (7., -8.5)], 1.15, p.light);
            }
            Balance => {
                self.edge((-11., -5.), (11., -5.), 2., p.light);
                self.edge((0., -9.), (0., 9.), 2.1, p.face);
                self.edge((-4., 9.), (4., 9.), 1.9, p.light);
                for side in [-1., 1.] {
                    self.trace(
                        &[
                            (7. * side, -4.),
                            (11. * side, 4.),
                            (3. * side, 4.),
                            (7. * side, -4.),
                        ],
                        1.5,
                        p.face,
                    );
                    self.plate(
                        &[(11. * side, 4.), (7. * side, 7.), (3. * side, 4.)],
                        p.light,
                    );
                }
            }
            Pounce => {
                for (x, y, length) in [(-8., -4., 10.), (-3., -8., 14.), (3., -9., 15.)] {
                    self.plate(
                        &[
                            (x, y),
                            (x + 5., y - 1.),
                            (x + 0.6, y + length * 0.65),
                            (x - 5., y + length),
                        ],
                        p.face,
                    );
                    self.edge((x, y), (x - 4.5, y + length), 1.1, p.light);
                }
            }
            Pursuit => {
                self.trace(
                    &[
                        (-8., 7.),
                        (-11., 1.),
                        (-10., -5.),
                        (-4., -10.),
                        (3., -11.),
                        (9., -7.),
                    ],
                    2.,
                    p.light,
                );
                self.trace(
                    &[
                        (8., -4.),
                        (11., 1.),
                        (10., 7.),
                        (4., 11.),
                        (-2., 11.),
                        (-8., 7.),
                    ],
                    2.,
                    p.face,
                );
                self.plate(&[(11., -10.), (11., -4.), (5., -5.)], p.light);
                self.plate(&[(-11., 9.), (-11., 3.), (-5., 4.)], p.face);
                self.seal((0., 0.), 3.8, p.light);
            }
        }
    }
}

pub(super) fn glyph(u: Layout, center: Vec2, scale: f32, mark: Mark, inks: Inlay) {
    Engraving { u, center, scale }.draw(mark, inks);
}

pub(super) const fn school_mark(school: School) -> Mark {
    match school {
        School::JadeBlade => Mark::Blade,
        School::MistFan => Mark::Bow,
        School::StoneStaff => Mark::Staff,
    }
}

pub(super) fn navigation(overlay: Overlay) -> Mark {
    match overlay {
        Overlay::Journal => Mark::Journal,
        Overlay::Pack => Mark::Pack,
        Overlay::Spoils => Mark::Spoils,
        Overlay::Works => Mark::Forge,
        Overlay::Activities => Mark::Arena,
        Overlay::Mastery => Mark::Mastery,
        Overlay::Map => Mark::Atlas,
        _ => Mark::Menu,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schools_and_navigation_do_not_reuse_ambiguous_symbols() {
        assert_eq!(
            School::ALL.map(school_mark),
            [Mark::Blade, Mark::Bow, Mark::Staff]
        );
        assert_ne!(navigation(Overlay::Activities), navigation(Overlay::Works));
        assert_ne!(navigation(Overlay::Map), navigation(Overlay::Journal));
        assert_ne!(navigation(Overlay::Pack), navigation(Overlay::Pause));
        assert_ne!(navigation(Overlay::Pack), navigation(Overlay::Spoils));
    }
}
