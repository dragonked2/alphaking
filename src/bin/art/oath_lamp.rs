//! The chapter reward changes something tangible in the existing world.
//! Unlit and lit share the same lantern housing; only the wick and paper
//! emission change. Two bounded meshes per tier, no image allocations.
use super::{Builder, shade};
use lantern_vale::world::{CHAPTER_LAMP as HOME, Point};
use macroquad::prelude::*;
use std::f32::consts::TAU;

pub const WICK: Vec3 = vec3(HOME.x, 30., HOME.z);
const BASE: Color = Color::new(0.32, 0.34, 0.31, 1.);
const WOOD: Color = Color::new(0.26, 0.15, 0.096, 1.);
const BRONZE: Color = Color::new(0.53, 0.37, 0.19, 1.);

pub struct OathLamp {
    cold: Vec<Mesh>,
    warm: Vec<Mesh>,
}

fn meshes(lit: bool) -> Vec<Mesh> {
    let mut b = Builder::new();
    let p = |x, y, z| vec3(HOME.x + x, y, HOME.z + z);
    // Dressed footing, braced yoke and a rain cap pitched over the sleeve.
    b.block(p(0., 1.3, -5.5), vec3(13., 2.6, 13.), BASE);
    b.block(p(0., 3.6, -5.5), vec3(8.3, 2., 8.3), shade(BASE, 0.77));
    b.block(p(0., 21.4, -5.5), vec3(3., 35.6, 3.2), WOOD);
    b.block(p(0., 38.8, -1.7), vec3(3., 2.4, 11.8), WOOD);
    for i in 0..3 {
        b.block(
            p(0., 6.6 + i as f32 * 1.25, -5.5),
            vec3(3.35, 0.39, 3.58),
            BRONZE,
        );
    }
    b.poly(
        &[p(-1.2, 32.5, -4.0), p(-1.2, 38.2, 1.8), p(-1.2, 38.2, -4.0)],
        shade(WOOD, 1.14),
    );
    b.poly(
        &[p(1.2, 32.5, -4.0), p(1.2, 38.2, -4.), p(1.2, 38.2, 1.8)],
        WOOD,
    );
    b.block(p(0., 37.2, 0.), vec3(0.66, 2.6, 0.66), shade(BRONZE, 0.78));
    let ring = |i, y, r| {
        let a = (i as f32 + 0.5) * TAU / 8.;
        p(a.cos() * r, y, a.sin() * r)
    };
    for i in 0..8 {
        let f = i + 1;
        b.poly(
            &[
                ring(i, 32.6, 5.6),
                ring(f, 32.6, 5.6),
                ring(f, 36.5, 1.45),
                ring(i, 36.5, 1.45),
            ],
            shade(BRONZE, 0.62 + 0.06 * i as f32),
        );
        b.poly(
            &[
                ring(i, 25.8, 4.2),
                ring(f, 25.8, 4.2),
                ring(f, 26.7, 4.9),
                ring(i, 26.7, 4.9),
            ],
            BRONZE,
        );
        b.poly(
            &[ring(i, 25.8, 4.2), p(0., 25.6, 0.), ring(f, 25.8, 4.2)],
            shade(BRONZE, 0.69),
        );
        let paper = if lit {
            Color::new(1., 0.58, 0.23, 1.)
        } else {
            Color::new(0.72, 0.60, 0.42, 1.)
        };
        for (lo, hi, r1, r2) in [(26.7, 29.4, 4.23, 4.84), (29.4, 32.6, 4.84, 4.22)] {
            let panel = [
                ring(f, lo, r1),
                ring(i, lo, r1),
                ring(i, hi, r2),
                ring(f, hi, r2),
            ];
            b.poly_marked(
                &panel,
                shade(paper, 0.85 + (0.09 * i as f32).sin() * 0.21),
                if lit { -62. } else { 0. },
            );
            // Thin dark ribs frame the translucent paper without slicing it.
            let bar = |y, r, side: f32| ring(i, y, r).lerp(ring(f, y, r), side);
            b.poly(
                &[
                    bar(lo, r1 + 0.06, 0.),
                    bar(lo, r1 + 0.06, 0.047),
                    bar(hi, r2 + 0.06, 0.047),
                    bar(hi, r2 + 0.06, 0.),
                ],
                shade(BRONZE, 0.71),
            );
        }
    }
    b.finish()
}

impl OathLamp {
    pub fn new() -> Self {
        Self {
            cold: meshes(false),
            warm: meshes(true),
        }
    }

    pub fn draw(&self, tracker: Point, lit: bool) {
        if tracker.distance(HOME) < 320. {
            for m in if lit { &self.warm } else { &self.cold } {
                draw_mesh(m);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn warm_and_cold_share_a_small_identical_geometry_budget() {
        let lamp = OathLamp::new();
        assert_eq!(lamp.warm.len(), 1);
        assert_eq!(lamp.cold.len(), 1);
        let (warm, cold) = (&lamp.warm[0], &lamp.cold[0]);
        assert_eq!(warm.indices, cold.indices);
        assert!(warm.indices.len() / 3 <= 208);
        assert!(
            warm.vertices
                .iter()
                .zip(&cold.vertices)
                .all(|(a, b)| a.position == b.position)
        );
        assert!(warm.vertices.iter().any(|v| v.normal.w == -62.));
        assert!(cold.vertices.iter().all(|v| v.normal.w == 0.));
    }
}
