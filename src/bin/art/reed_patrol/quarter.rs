//! The silk tax exchange at the barrier. Upper lofts dry bolts of cloth;
//! below, the recessed scale counters sit beneath a continuous rain porch.
//! Back walls and the stepped pier are cut into the existing east revetment.
use super::{BEAM, Builder, GOLD, INK, LIME, SLATE, Z, hash, shade};
use macroquad::prelude::*;
use std::f32::consts::PI;

const ADOBE: Color = Color::new(0.78, 0.65, 0.47, 1.);
const CEDAR: Color = Color::new(0.74, 0.49, 0.31, 1.);
const TEA: Color = Color::new(0.31, 0.20, 0.14, 1.);
const INDIGO: Color = Color::new(0.19, 0.28, 0.29, 1.);
const OCHRE: Color = Color::new(0.53, 0.34, 0.18, 1.);
const LINEN: Color = Color::new(0.76, 0.64, 0.46, 1.);

struct Shop {
    mid: f32, // z centre of facade
    width: f32,
    eaves: f32, // absolute over grade
    bays: u32,
    dye: Color,
}

impl Shop {
    fn eave(&self, roof: &mut Builder, wood: &mut Builder, low: bool) {
        // Front pitch and rear slope meet at the clay ridge; projecting
        // verge boards overhang the stepped, gable-shaped end walls.
        let span = self.width * 0.5 + 6.;
        let h = self.eaves;
        let depth = 32.;
        let rise = if h > 80. { 21. } else { 16. };
        let ridge = 1869.;
        let at = |u: f32, v: f32| {
            let tuck = (1. - v.abs()).powf(1.56);
            let flare = u.powi(4);
            vec3(
                ridge + v * depth,
                h + tuck * rise + flare * (1. + 4. * v.abs()),
                self.mid + u * span,
            )
        };
        let count = if low { 5 } else { 9 };
        for i in 0..count {
            let a = i as f32 * 2. / count as f32 - 1.;
            let b = (i + 1) as f32 * 2. / count as f32 - 1.;
            for s in [-1., 1.] {
                for (l, r) in [(0., 0.45), (0.45, 0.79), (0.79, 1.)] {
                    let piece = [at(a, l * s), at(a, r * s), at(b, r * s), at(b, l * s)];
                    roof.poly(&piece, shade(SLATE, if s > 0. { 0.78 } else { 1.04 }));
                }
                let edge = [at(a, s), at(b, s)];
                let lip = Vec3::Y * 3.5;
                wood.poly(&[edge[0], edge[1], edge[1] - lip, edge[0] - lip], TEA);
                let turn = Vec3::Y * 0.86;
                roof.poly(&[edge[0], edge[1], edge[1] + turn, edge[0] + turn], LIME);
            }
        }
        for s in [-1., 1.] {
            let l = at(s, 0.);
            roof.block(l + Vec3::Y * 2., vec3(3., 6., 5.), LIME);
            for (a, b) in [(-1., -0.45), (-0.45, 0.), (0., 0.45), (0.45, 1.)] {
                let p = at(s, a);
                let q = at(s, b);
                let bottom = |v: Vec3| vec3(v.x, h - 4., v.z);
                wood.poly(&[p, q, bottom(q), bottom(p)], BEAM);
                let up = Vec3::Y * 1.8;
                roof.poly(&[p, q, q + up, p + up], LIME);
            }
        }
        roof.block(
            vec3(ridge, h + rise + 0.7, self.mid),
            vec3(4.4, 3.4, span * 2.),
            LIME,
        );
    }

    fn exchange(
        &self,
        stone: &mut Builder,
        wood: &mut Builder,
        roof: &mut Builder,
        plain: &mut Builder,
        low: bool,
    ) {
        let mid = self.mid;
        let width = self.width;
        let pitch = width / self.bays as f32;
        let h = self.eaves;
        let base = 23.;
        let porch = 48.;
        let ledge = |x, y| vec3(x, y, mid);
        // The plinth sits on the earth rampart; stock stored above the
        // high-water mark is not a climbable ramp or a fake vendor.
        stone.block(
            ledge(1856., 9.),
            vec3(44., 28., width + 6.),
            shade(LIME, 0.75),
        );
        stone.block(ledge(1856., base), vec3(45., 2.2, width + 7.), LIME);
        wood.block(ledge(1871., 35.), vec3(27., 25., width), INK);
        wood.block(
            ledge(1871., (h + porch) * 0.5),
            vec3(37., h - porch, width),
            ADOBE,
        );
        for (y, c, length) in [
            (base + 7., CEDAR, 3.),
            (porch - 2., TEA, 4.),
            (h - 4., CEDAR, 3.),
        ] {
            wood.block(ledge(1846., y), vec3(3., length, width + 2.), c);
        }
        let front = |i: u32| mid - width * 0.5 + i as f32 * pitch;
        for i in 0..=self.bays {
            let z = front(i);
            let p = |x, y| vec3(x, y, z);
            wood.block(p(1845., (h + base) * 0.5), vec3(3.3, h - base, 3.), CEDAR);
            wood.block(p(1847., h - 6.), vec3(17., 3.5, 6.), TEA);
            if !low {
                stone.block(p(1845., base + 2.), vec3(5., 5., 5.), LIME);
                wood.block(p(1847., porch - 2.), vec3(16., 3., 5.), BEAM);
            }
            if i == self.bays {
                break;
            }
            let middle = z + pitch * 0.5;
            let upper = vec3(1852., (h + porch) * 0.5, middle);
            // Vary shutters by bay. Use a single inset plane in Low
            // instead of dozens of bars too small to read from the road.
            wood.block(
                upper,
                vec3(2., h - porch - 10., pitch - 5.),
                if i % 3 == 0 { TEA } else { INK },
            );
            if !low {
                for j in 1..4 {
                    let at = upper + vec3(-1.5, 0., (pitch - 4.) * (j as f32 / 4. - 0.5));
                    wood.block(at, vec3(1.2, h - porch - 8., 1.1), BEAM);
                }
                wood.block(upper + vec3(-2., -4., 0.), vec3(1., 1., pitch - 4.), BEAM);
            }
            let y = porch + 6.;
            let width = pitch * 0.44;
            // The sun-bleached awning slopes out from shutter sill to
            // a rolled edge, with patched panels and a split selvedge.
            let cover = |u: f32, v: f32| {
                let sag = (u * PI).sin() * (1. + 0.63 * v);
                vec3(
                    1852. - 18. * v,
                    y - 9. * v - sag,
                    middle + (2. * u - 1.) * width,
                )
            };
            let color = if i == 1 {
                shade(self.dye, 1.15)
            } else {
                self.dye
            };
            for (a, b) in [(0., 0.5), (0.5, 1.)] {
                for (l, r, c) in [(0., 0.83, color), (0.83, 0.93, LINEN), (0.93, 1., color)] {
                    plain.poly_marked(
                        &[cover(a, l), cover(b, l), cover(b, r), cover(a, r)],
                        c,
                        -5.,
                    );
                }
                let lip = Vec3::Y * (3. + hash(i + 735));
                let (p, q) = (cover(a, 1.), cover(b, 1.));
                plain.poly_marked(&[p, q, q - lip, p - lip], shade(color, 0.74), -5.);
            }
            wood.block(
                vec3(1844., base + 3.5, middle),
                vec3(7., 7., pitch - 4.),
                BEAM,
            );
            // Stacked bolts and seals on the counter, in the same dye
            // family as the banners; the middle bay is left clear.
            if i % 3 != 1 {
                let layers = if low { 1 } else { 3 };
                for j in 0..layers {
                    let d = vec3(
                        1843. - j as f32 * 0.35,
                        base + 8. + j as f32 * 1.9,
                        middle + 2.,
                    );
                    plain.block(
                        d,
                        vec3(6., 1.94, pitch * (0.63 - j as f32 * 0.09)),
                        [LINEN, self.dye, GOLD][j],
                    );
                }
            }
        }
        self.eave(roof, wood, low);
    }
}

pub(super) fn build(
    stone: &mut Builder,
    tile: &mut Builder,
    wood: &mut Builder,
    plain: &mut Builder,
    low: bool,
) {
    let scales = (stone.tiling, tile.tiling, wood.tiling);
    stone.tiling = 35.;
    tile.tiling = 46.;
    wood.tiling = 61.;
    // Irregular ridge heights: broad dye house beside a narrow counting
    // house on one side, long sunlit tea gallery on the opposite side.
    for shop in [
        Shop {
            mid: Z - 206.,
            width: 94.,
            eaves: 76.,
            bays: 4,
            dye: INDIGO,
        },
        Shop {
            mid: Z - 126.,
            width: 58.,
            eaves: 92.,
            bays: 2,
            dye: OCHRE,
        },
        Shop {
            mid: Z + 182.,
            width: 128.,
            eaves: 71.,
            bays: 5,
            dye: shade(INDIGO, 1.15),
        },
    ] {
        shop.exchange(stone, wood, tile, plain, low);
    }
    (stone.tiling, tile.tiling, wood.tiling) = scales;
}
