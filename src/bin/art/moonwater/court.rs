//! The old bell court: load-bearing joinery on the former shrine plot and
//! flush dressed flagstones on the live practice ground, not a new collision layer.
use super::*;

pub(super) const COURT: (f32, f32, f32, f32) = (1129., 986., 1219., 1097.);
const SLATE: Color = Color::new(0.62, 0.62, 0.55, 1.);
const BASALT: Color = Color::new(0.37, 0.39, 0.39, 1.);
const LIME: Color = Color::new(0.82, 0.80, 0.72, 1.);
const CEDAR: Color = Color::new(0.39, 0.24, 0.16, 1.);
const BRONZE: Color = Color::new(0.64, 0.52, 0.28, 1.);

pub(super) fn apron(stone: &mut Builder, trim: &mut Builder, low: bool) {
    let (x0, z0, x1, z1) = COURT;
    let cut = 5.;
    let rim = shade(BASALT, 0.90);
    for (x, z, w, d) in [
        (x0, z0, cut, z1 - z0),
        (x1 - cut, z0, cut, z1 - z0),
        (x0 + cut, z0, x1 - x0 - cut * 2., cut),
        (x0 + cut, z1 - cut, x1 - x0 - cut * 2., cut),
    ] {
        stone.rect(x, z, 0.52, w, d, rim);
        let width = if w < d { 0.63 } else { w - 1.3 };
        let length = if w < d { d - 1.3 } else { 0.63 };
        trim.rect(
            x + (w - width) * 0.5,
            z + (d - length) * 0.5,
            0.58,
            width,
            length,
            shade(BRONZE, 0.71),
        );
    }
    stone.rect(
        x0 + cut,
        z0 + cut,
        0.49,
        x1 - x0 - cut * 2.,
        z1 - z0 - cut * 2.,
        rim,
    );
    let rows = if low { 7 } else { 8 };
    let cols = if low { 5 } else { 7 };
    let row_at = |n: usize| z0 + cut + (z1 - z0 - cut * 2.) * n as f32 / rows as f32;
    let h = 0.56;
    for i in 0..rows {
        let za = row_at(i) + 0.24;
        let zb = row_at(i + 1) - 0.24;
        let at = |j: usize| {
            let t = j as f32 / cols as f32;
            x0 + cut
                + (x1 - x0 - cut * 2.) * t
                + (t * PI).sin() * (if i % 2 == 0 { -1. } else { 1. }) * 6.
        };
        for j in 0..cols {
            let xa = at(j) + 0.27;
            let xb = at(j + 1) - 0.27;
            let seed = 113 + (i * 29 + j * 47) as u32;
            let ch = 0.38 + hash(seed + 9) * 0.42;
            let points = [
                vec3(xa, h, za + ch),
                vec3(xa, h, zb - ch),
                vec3(xa + ch, h, zb),
                vec3(xb - ch, h, zb),
                vec3(xb, h, zb - ch),
                vec3(xb, h, za + ch),
                vec3(xb - ch, h, za),
                vec3(xa + ch, h, za),
            ];
            // The channels are cut into a lime bed: fine worn arrises and
            // deliberately warmer slabs trace the drain. Do not alternate
            // bright blocks like a chessboard beneath combat indicators.
            let weather = 0.76 + 0.23 * hash(seed) + 0.05 * (j == 1 || j == 3) as u8 as f32;
            let tone = shade(SLATE, weather);
            if low {
                stone.poly(
                    &[
                        points[0], points[1], points[3], points[4], points[5], points[7],
                    ],
                    tone,
                );
            } else {
                stone.poly(&points, tone);
                let [a, b, ..] = points;
                let recess = Vec3::Y * 0.041;
                stone.poly(&[a, b, b - recess, a - recess], shade(tone, 0.68));
            }
        }
    }
}

impl Port<'_> {
    pub(super) fn sparring_gallery(&mut self, (x, z, w, d): (f32, f32, f32, f32)) {
        let location = vec3(x, 0., z);
        let west = |u, h, setback| vec3(x - w * 0.5 + setback, h, z + u);
        let basalt = shade(BASALT, 1.09);
        self.stone
            .block(location + Vec3::Y * 2.7, vec3(w + 2., 5.4, d + 1.), basalt);
        self.stone
            .block(location + Vec3::Y * 5.9, vec3(w + 1., 1.3, d + 0.5), LIME);
        // The gallery occupies the original door/plaster footprint. A
        // recessed back and return walls frame an actual hanging bronze bell.
        self.lime.block(
            location + vec3(19.2, 29.7, 0.),
            vec3(w - 40., 45.9, d - 3.),
            shade(LIME, 0.58),
        );
        for side in [-1., 1.] {
            // The dark side returns expose the depth of the bell bay. The
            // pale exterior continues only above the stacked tidal footing.
            self.lime.block(
                west(24.5 * side, 32.5, 15.),
                vec3(29.1, 40., 4.2),
                shade(LIME, 0.72),
            );
            self.stone
                .block(west(24.15 * side, 13., 4.2), vec3(8.1, 12.4, 5.1), basalt);
            self.stone
                .block(west(24.15 * side, 19.8, 4.2), vec3(8.75, 1.5, 6.), LIME);
            self.wood
                .block(west(24.15 * side, 32.8, 4.2), vec3(4.7, 25.5, 4.8), CEDAR);
            spar(
                self.wood,
                west(24.15 * side, 36.2, 4.4),
                west(14.6 * side, 46.3, 4.4),
                2.1,
                TEAK,
            );
            self.wood.block(
                west(23.9 * side, 45.5, 5.8),
                vec3(9.2, 3.1, 8.8),
                shade(CEDAR, 1.27),
            );
            // Recessed diagonal screens open around the hanging bell.
            for k in 0..if self.low { 3 } else { 5 } {
                let u = (10.7 + k as f32 * if self.low { 5.5 } else { 2.8 }) * side;
                let a = west(u + 1.9 * side, 16.8, 38.0);
                let b = west(u, 38.6, 38.0);
                let c = shade(CEDAR, 0.71 + hash(k + 38) * 0.27);
                let v = Vec3::Z * if self.low { 1.6 } else { 1.22 };
                self.wood.poly(&[a - v, b - v, b + v, a + v], c);
            }
            self.wood.block(
                west(17.8 * side, 23.7, 38.3),
                vec3(1.6, 1.58, 14.),
                shade(CEDAR, 1.34),
            );
        }
        self.wood
            .block(west(0., 45.5, 4.7), vec3(4.4, 3.1, 51.), CEDAR);
        self.wood
            .block(west(0., 45.8, 13.5), vec3(23., 2.9, 2.8), CEDAR);
        self.wood.block(
            west(0., 50., 18.8),
            vec3(38., 2.35, 51.),
            shade(CEDAR, 0.60),
        );
        // Higher pitched ridge, reduced western projection and inset shadow
        // line; it reads as a roof in orbit without crowding the melee shot.
        self.roof(
            location + vec3(1.9, 51.3, 0.),
            w + 4.2,
            d + 8.4,
            20.4,
            shade(JADE, 0.76),
        );
        // Heavy pavilion bell: flaring, hollow rim rather than a flat disk.
        let bell = west(0., 0., 13.5);
        let bronze = Color::new(0.31, 0.265, 0.175, 1.);
        let verdigris = Color::new(0.235, 0.31, 0.245, 1.);
        let profile = [
            (19.3, 9.3),
            (20.6, 8.99),
            (23.4, 7.94),
            (30.1, 6.75),
            (35.2, 6.38),
            (37.8, 5.5),
            (39., 3.2),
        ];
        let count = if self.low { 10 } else { 14 };
        let at = |i: usize, y: f32, r: f32| {
            let a = i as f32 * TAU / count as f32;
            bell + vec3(a.cos() * r, y, a.sin() * r)
        };
        for i in 0..count {
            for (j, pair) in profile.windows(2).enumerate() {
                let [(y, r), (h, rr)] = [pair[0], pair[1]];
                let tone = shade(
                    if (i * 7 + j * 3) % 11 < 3 {
                        verdigris
                    } else {
                        bronze
                    },
                    0.84 + hash(81 + (i * 29 + j * 11) as u32) * 0.23,
                );
                self.detail.poly_marked(
                    &[at(i, y, r), at(i, h, rr), at(i + 1, h, rr), at(i + 1, y, r)],
                    tone,
                    -27.,
                );
            }
            self.detail.poly_marked(
                &[
                    at(i, 19.3, 9.3),
                    at(i + 1, 19.3, 9.3),
                    at(i + 1, 20.1, 7.8),
                    at(i, 20.1, 7.8),
                ],
                shade(BRONZE, 0.35),
                -27.,
            );
            for (a, b, r, s) in [(19.65, 20.23, 9.36, 9.17), (27.2, 27.95, 7.38, 7.29)] {
                self.detail.poly_marked(
                    &[at(i, a, r), at(i, b, s), at(i + 1, b, s), at(i + 1, a, r)],
                    shade(bronze, 1.20),
                    -27.,
                );
            }
        }
        spar(
            self.detail,
            bell + Vec3::Y * 38.7,
            bell + Vec3::Y * 45.3,
            1.65,
            shade(BRONZE, 0.61),
        );
        self.wood.block(
            west(0., 11.8, 2.2),
            vec3(3.3, 2.3, 47.5),
            shade(CEDAR, 0.76),
        );
    }
}
