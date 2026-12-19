//! The shrine's structural language is built at the actual facade, not
//! stamped onto a roof texture. There are no new walkable floor surfaces.
use super::*;

const SOOT: Color = Color::new(0.195, 0.153, 0.124, 1.);
const OXIDE: Color = Color::new(0.58, 0.28, 0.19, 1.);
const WAX: Color = Color::new(0.82, 0.63, 0.40, 1.);
const BONE: Color = Color::new(0.79, 0.73, 0.60, 1.);

impl District<'_> {
    pub(super) fn hall_joinery(&mut self, front: Face, upper: Face) {
        // Street eave: deep interlocked corbels carry the projection, each
        // bracket spanning the outer lintel and seated behind the fascia.
        for (i, u) in [-89., -59., -28., 28., 59., 89.].into_iter().enumerate() {
            self.bracket_set(
                front.shifted(u, 56., -2.3),
                if i % 3 == 1 { 1.06 } else { 0.95 },
            );
        }
        // Existing backwall sash now gets raised lower panels with mortised
        // frames. The medallion marks this hall, with no tiled rock overlays.
        for (i, u) in [-74., -43., 43., 74.].into_iter().enumerate() {
            self.shutter_panel(front.shifted(u, 13.4, -18.8), i % 2 == 0);
        }
        // Upper gallery porch: recessed staggered cross-ties block up each
        // bay instead of repeating the same peak template at every opening.
        for (i, u) in [-50., -25., 0., 25., 50.].into_iter().enumerate() {
            self.tie(upper.shifted(u, 109., 1.6), i == 2);
        }
    }

    fn bracket_set(&mut self, f: Face, ratio: f32) {
        let width = ratio * 3.4;
        f.beam(self.wood, [0., 2.3, 1.3], [width, 4.6, 5.6], SOOT);
        f.beam(self.wood, [0., 4.9, 3.4], [width + 1.1, 1.75, 11.4], OXIDE);
        f.beam(self.wood, [0., 6.3, 4.3], [width + 4.8, 1.5, 3.8], STAIN);
        // Chamfer to a narrower saddle rather than making the entire corbel
        // a rectangular box. Two side faces and a visible raked underside.
        let at = |s: f32, y: f32, d: f32| f.at(s * width * 0.47, y, d);
        for side in [-1., 1.] {
            let a = [
                at(side, 1.9, 2.4),
                at(side, 2.4, 4.8),
                at(side, 4.45, 8.35),
                at(side, 5.25, 3.7),
            ];
            self.wood
                .poly(&a, shade(OXIDE, if side < 0. { 0.78 } else { 0.91 }));
        }
        self.wood.poly(
            &[
                at(-1., 2.35, 4.8),
                at(1., 2.35, 4.8),
                at(1., 4.45, 8.35),
                at(-1., 4.45, 8.35),
            ],
            SOOT,
        );
        f.panel(self.trim, 0., 5., 9.17, width + 0.43, 0.49, WAX);
        if !self.low {
            for d in [3.62, 5.04, 6.55] {
                let y = 2.40 + (d - 3.62) * 0.47;
                self.wood.poly(
                    &[
                        f.at(-width * 0.48, y, d),
                        f.at(width * 0.48, y, d),
                        f.at(width * 0.48, y + 0.21, d + 0.26),
                        f.at(-width * 0.48, y + 0.21, d + 0.26),
                    ],
                    WAX,
                );
            }
        }
    }

    fn shutter_panel(&mut self, f: Face, left: bool) {
        f.beam(self.wood, [0., 0., 0.85], [20.7, 8.0, 1.5], SOOT);
        f.panel(self.wood, 0., 0., 1.64, 16.7, 5.3, OXIDE);
        for side in [-1., 1.] {
            f.beam(self.wood, [side * 8.54, 0., 1.72], [1.24, 6.4, 0.95], STAIN);
            f.beam(self.wood, [0., 2.92 * side, 1.70], [18.2, 0.91, 0.91], WAX);
            let u = side * if left { 5.42 } else { 4.74 };
            let motif = [
                f.at(u - 1.65, 0., 1.77),
                f.at(u, 1.12, 1.77),
                f.at(u + 1.65, 0., 1.77),
                f.at(u, -1.12, 1.77),
            ];
            self.trim
                .poly(&motif, shade(WAX, if left { 0.71 } else { 0.81 }));
        }
        f.panel(self.trim, 0., 0., 1.81, 1.12, 2.43, BONE);
    }

    fn tie(&mut self, f: Face, crest: bool) {
        let inset = if crest { 3.4 } else { 2.5 };
        f.beam(self.wood, [0., 0., 0.44], [17.2, 1.92, 2.24], STAIN);
        f.beam(self.wood, [0., -1.61, 0.71], [10.58, 1.63, 2.4], OXIDE);
        f.panel(self.wood, 0., -3.19, 2.27, 4.71, 2.61, SOOT);
        f.panel(self.trim, 0., -1.74, 2.05, inset, 0.59, shade(WAX, 0.82));
    }
}
