//! Sparse world-space petals from the two living plum trees. A single bounded
//! opaque batch, no sprites in front of the camera and no weather overlay.
use super::hash;
use std::f32::consts::TAU;
use lantern_vale::world::{ELDER, Point};
use macroquad::prelude::*;

const LOW: usize = 8;
const FULL: usize = 18;
const FACES: [u16; 9] = [0, 1, 2, 0, 2, 4, 4, 2, 3];

struct Petal {
    at: Vec3,
    long: Vec3,
    across: Vec3,
    bright: f32,
}

fn sample(i: usize, time: f32) -> Petal {
    let n = 271_u32 + i as u32 * 1997;
    let side = if i % 3 == 0 { -1. } else { 1. };
    let stage = (time / (4.9 + 2.61 * hash(n + 2)) + hash(n + 7))
        .fract()
        .max(0.);
    let stem = vec3(
        ELDER.x - side * 96.5 + (hash(n + 11) - 0.5) * 27.,
        29.4 + hash(n + 32) * 20.5,
        620. + (hash(n + 53) - 0.5) * 24.,
    );
    let curl = (time * (1.4 + 0.46 * hash(n + 56)) + hash(n + 82) * TAU).sin();
    let at = stem
        + vec3(
            side * stage * (22. + hash(n + 92) * 48.) + curl * 3.8 * stage,
            (1.2 - stem.y) * stage,
            (21. + hash(n + 77) * 47.) * stage + 3.4 * curl * stage,
        );
    let yaw = hash(n + 10) * TAU + stage * 2.4;
    let tip = stage * (11. + 6.3 * hash(n + 61)) + hash(n + 68) * TAU;
    let roll = (stage * 8.2 + hash(n + 3) * TAU).sin() * 0.76;
    let length = 0.36 + 0.56 * hash(n + 24);
    let fore = vec3(yaw.sin() * tip.cos(), tip.sin(), yaw.cos() * tip.cos());
    let flat = vec3(yaw.cos(), 0., -yaw.sin());
    let right = flat * roll.cos() + fore.cross(flat) * roll.sin();
    Petal {
        at,
        long: fore * length,
        across: right * (length * 0.61),
        bright: hash(n + 99),
    }
}

pub struct ShrineWind(Mesh);

impl ShrineWind {
    pub fn new() -> Self {
        Self(Mesh {
            vertices: Vec::with_capacity(5 * FULL),
            indices: Vec::with_capacity(9 * FULL),
            texture: None,
        })
    }

    pub fn draw(&mut self, focus: Point, low: bool, quiet: bool) {
        if quiet || focus.distance(ELDER) > 205. {
            return;
        }
        let time = (get_time() % 5000.) as f32;
        self.0.vertices.clear();
        self.0.indices.clear();
        for i in 0..if low { LOW } else { FULL } {
            let p = sample(i, time);
            let normal = p.long.cross(p.across).normalize_or(Vec3::Y);
            let bright = p.bright;
            let base = vec3(145., 98., 104.).lerp(vec3(205., 169., 153.), bright);
            let positions = [
                p.at - p.long * 0.45,
                p.at + p.across * 0.74 - p.long * 0.04,
                p.at + p.long * 0.87 + normal * 0.16,
                p.at - p.across * 0.52 + p.long * 0.19,
                p.at - p.long * 0.06 + normal * 0.23,
            ];
            let start = u16::try_from(self.0.vertices.len()).expect("petal budget");
            for (j, position) in positions.into_iter().enumerate() {
                let c = base * [0.72, 0.96, 1.06, 0.89, 1.][j];
                self.0.vertices.push(Vertex {
                    position,
                    uv: Vec2::ZERO,
                    color: [c.x as u8, c.y as u8, c.z as u8, 255],
                    normal: (normal + Vec3::Y * 0.18).normalize_or(Vec3::Y).extend(-40.),
                });
            }
            self.0.indices.extend(FACES.map(|i| start + i));
        }
        draw_mesh(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn garden_petals_remain_at_the_trees_and_stay_out_of_the_bridge() {
        for frame in 0..120 {
            for i in 0..FULL {
                let p = sample(i, frame as f32 * 0.072);
                assert!((342. ..=644.).contains(&p.at.x), "{:?}", p.at);
                assert!((601. ..=706.).contains(&p.at.z), "{:?}", p.at);
                assert!(p.at.y > 0. && p.at.y < 51.);
                assert!(p.long.cross(p.across).length() > 0.015);
                assert!(p.long.length() < 1. && p.across.length() < 0.61);
            }
        }
    }
}
