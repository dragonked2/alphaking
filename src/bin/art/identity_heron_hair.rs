//! Archer bob. Sculpt the volume as curved growth panels with real side
//! and back coverage; narrow forehead locks are separate geometry.
use super::{HAIR, Locks, ramp};
use macroquad::prelude::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const BASE: Vec3 = vec3(0.111, 0.092, 0.088);
const GLAZE: Vec3 = vec3(0.146, 0.116, 0.099);

fn shell(angle: f32, growth: f32, layer: f32) -> Vec3 {
    let (lateral, front) = angle.sin_cos();
    let dome = (growth.powf(0.72) * FRAC_PI_2).sin();
    let fall = growth.powf(1.66);
    let face = front.max(0.).powf(2.4);
    let nudged = (0.31 - 0.24 * dome) + 0.10 * lateral * dome;
    let tips = (angle * 4.9).sin() * 0.17 + (angle * 11. + 0.7).sin() * 0.07;
    let brow = face * (4.24 + 0.42 * lateral);
    let y = 40.98 - (6.31 - brow + tips) * fall + layer * 0.14;
    let under = 1. - 0.13 * (growth * growth).powi(3) * (1. - face);
    let rim = (2.48 + 0.19 * lateral + 0.065 * (angle * 7. - 0.5).sin() + layer) * under;
    let depth = if front > 0. { 2.76 + 0.30 * face } else { 3.04 };
    let x = nudged + lateral * dome * rim;
    let z = 0.88 + front * dome * (depth * under + layer);
    // Keep the actual sockets visible even where the swept shell meets
    // the fringe. Feather the cut into temple locks, not a square notch.
    let orbital =
        ramp((x.abs() - 0.10) / 0.21) * ramp((1.38 - x.abs()) / 0.20) * ramp((z - 3.07) / 0.25);
    let y = y + (38.31 - y).max(0.) * orbital;
    vec3(x, y, z)
}

impl Locks {
    pub(super) fn heron_bob(&mut self) {
        let (around, rows, across) = if self.low { (14, 5, 1) } else { (24, 8, 2) };
        let overlap = if self.low { 1.46 } else { 1.13 };
        for panel in 0..around {
            let step = TAU / around as f32;
            let begin = panel as f32 * step - PI;
            let layer = 0.052 * (1.3 + (1.93 * panel as f32).sin()) + 0.026;
            let angle = begin + step * 0.5;
            let warm = (angle * 1.71 + 0.7).cos() * 0.33 + 0.44;
            self.hair_ribbon(across, rows, |u, t| {
                // The volume joins at the scalp; overlap enters only
                // below it. A narrow seam between tip bundles adds depth.
                let growth = t * (1.0 + (angle * 4.3).sin() * 0.031);
                let spread = overlap - 0.10 * t.powi(7);
                let a = angle
                    + step * (u - 0.5) * spread
                    + (0.24 * t - 0.14 * t * t) * (1. - angle.cos().max(0.));
                let wave = (u * PI).sin() * layer * t;
                let pos = shell(a, growth, wave);
                let out = vec3(a.sin(), (1. - t) * 0.92, a.cos());
                (
                    pos,
                    out,
                    BASE.lerp(GLAZE, warm) * (0.93 + 0.12 * (u * PI).sin()),
                    0.48 * t.powi(4),
                )
            });
        }

        // Asymmetric hairline: expose one brow, sweep the opposing side
        // diagonally, leave actual gaps between the fine foreground locks.
        let fringe: [(f32, f32, f32, f32, f32); 12] = [
            (-1.42, -1.87, 37.60, 0.36, 3.53),
            (-1.08, -1.55, 38.20, 0.31, 3.72),
            (-0.82, -1.27, 38.52, 0.25, 3.93),
            (-0.56, -0.98, 38.82, 0.22, 4.03),
            (-0.28, -0.64, 39.01, 0.19, 4.04),
            (-0.01, -0.38, 39.09, 0.20, 4.10),
            (0.28, 0.37, 38.88, 0.21, 4.09),
            (0.48, 0.82, 38.47, 0.24, 4.01),
            (0.70, 1.25, 38.12, 0.29, 3.91),
            (0.93, 1.60, 37.81, 0.33, 3.72),
            (1.18, 1.82, 37.41, 0.31, 3.49),
            (1.49, 2.04, 36.92, 0.28, 3.32),
        ];
        for (i, (root_x, end_x, end_y, width, end_z)) in fringe.into_iter().enumerate() {
            if self.low && [2, 5, 6, 10].contains(&i) {
                continue;
            }
            let start = vec3(
                root_x,
                40.18 - 0.37 * root_x.abs(),
                2.18 + 0.30 * root_x.abs(),
            );
            let end = vec3(end_x, end_y, end_z);
            let span = if self.low { 5 } else { 8 };
            self.hair_ribbon(if self.low { 1 } else { 2 }, span, |u, t| {
                let center = start.lerp(end, t);
                let x = center.x + (end_x - root_x) * (t * PI).sin() * 0.16;
                let y = center.y + 0.35 * (t * PI).sin();
                let z = center.z + (t * PI).sin() * 0.81;
                let f = u - 0.5;
                let radius = width * (1. - t.powf(2.85)) + 0.012;
                let point = vec3(x + f * radius, y + 0.12 * f, z + 0.115 * (u * PI).sin());
                let color = BASE.lerp(GLAZE, 0.22 + 0.42 * (u * PI).sin() + 0.12 * (i % 2) as f32);
                (point, Vec3::Z, color, 0.67 * t.powi(4))
            });
        }
    }

    /// Indexed hair ribbon in the same head-space as the other locks. No
    /// extra material or draw; only the distal vertices sway when running.
    fn hair_ribbon(
        &mut self,
        width: usize,
        height: usize,
        cut: impl Fn(f32, f32) -> (Vec3, Vec3, Vec3, f32),
    ) {
        let start = self.mesh.vertices.len() as u16;
        for row in 0..=height {
            for col in 0..=width {
                let u = col as f32 / width as f32;
                let t = row as f32 / height as f32;
                let (p, out, color, give) = cut(u, t);
                let left = cut(u - 0.001, t).0;
                let right = cut(u + 0.001, t).0;
                let tail = cut(u, (t + 0.001).min(1.)).0;
                let root = cut(u, (t - 0.001).max(0.)).0;
                let n = (right - left)
                    .cross(tail - root)
                    .normalize_or(out.normalize());
                let n = if n.dot(out) < 0. { -n } else { n };
                let mut vertex = Vertex::new2(
                    p,
                    vec2(0.035 + u * 0.91, 0.045 + t * 0.90),
                    Color::new(color.x, color.y, color.z, 1.),
                );
                vertex.normal = n.extend(HAIR);
                self.mesh.vertices.push(vertex);
                self.rest.push((p, n, give));
                if row < height && col < width {
                    let a = start + (row * (width + 1) + col) as u16;
                    let b = a + width as u16 + 1;
                    self.mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::School;
    #[test]
    fn archer_bob_has_a_back_and_eyes_remain_exposed_in_both_tiers() {
        for low in [false, true] {
            let bob = Locks::new(School::MistFan, low);
            assert!(bob.mesh.indices.len() <= if low { 800 } else { 3600 });
            assert!(bob.rest.iter().any(|(p, _, _)| p.y > 40.7));
            assert!(bob.rest.iter().any(|(p, _, _)| p.z < -1.40 && p.y < 36.));
            assert!(bob.rest.iter().any(|(p, _, _)| p.x > 2.25 && p.y < 36.));
            assert!(bob.rest.iter().all(|(p, _, _)| !(p.z > 3.35
                && (0.35..1.14).contains(&p.x.abs())
                && (37.6..38.17).contains(&p.y))));
        }
    }
}
