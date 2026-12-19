//! The Iron Warden's seals are visual only. The solid perimeter is the
//! entire live warning; the filigree inside it is not a separate hit box.
//! A release is only a short-lived afterimage of a recently retired seal.
use super::{combat_ring, pos};
use lantern_vale::world::{AttackKind, Point, TICK, Telegraph, View};
use macroquad::prelude::*;
use std::f32::consts::TAU;

const ASH: Color = Color::new(0.16, 0.121, 0.095, 1.);
const AMBER: Color = Color::new(0.76, 0.55, 0.34, 1.);
const COAL: Color = Color::new(0.75, 0.34, 0.28, 1.);
const IVORY: Color = Color::new(0.93, 0.83, 0.67, 1.);
const DUST: Color = Color::new(0.57, 0.49, 0.40, 1.);
const GRIT: Color = Color::new(0.77, 0.67, 0.53, 1.);
const DURATION: f64 = 0.40;

fn alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a.clamp(0., 1.))
}
fn radial(angle: f32) -> Vec3 {
    vec3(angle.sin(), 0., angle.cos())
}
fn tone(mark: Telegraph) -> Color {
    if mark.kind == AttackKind::IronQuake {
        COAL
    } else {
        AMBER
    }
}

pub struct Warden {
    mesh: Mesh,
    pending: Option<(usize, Telegraph, f64)>,
    spent: Option<(usize, Telegraph, f64)>,
}
impl Warden {
    pub fn new() -> Self {
        Self {
            mesh: Mesh {
                vertices: Vec::with_capacity(1560),
                indices: Vec::with_capacity(3600),
                texture: None,
            },
            pending: None,
            spent: None,
        }
    }
    pub fn reset(&mut self) {
        self.pending = None;
        self.spent = None;
        self.mesh.vertices.clear();
        self.mesh.indices.clear();
    }
    pub fn draw(&mut self, view: Option<&View>, tracker: Point, low: bool, quiet: bool) {
        if let Some(other) = self.update(view, tracker, low, quiet, get_time()) {
            combat_ring(other, low);
        } else if !self.mesh.indices.is_empty() {
            draw_mesh(&self.mesh);
        }
    }
    /// No local timer can resolve the warning. Repeated server frames hold
    /// the same mark; interpolation never crosses its next simulation tick.
    fn update(
        &mut self,
        view: Option<&View>,
        tracker: Point,
        low: bool,
        quiet: bool,
        now: f64,
    ) -> Option<Telegraph> {
        let Some((v, foe)) =
            view.and_then(|v| v.foes.iter().find(|e| e.boss && e.hp > 0).map(|f| (v, f)))
        else {
            self.reset();
            return None;
        };
        self.mesh.vertices.clear();
        self.mesh.indices.clear();
        if let Some(mark) = foe.telegraph {
            if mark.at.distance(tracker) >= 550. || mark.ticks == 0 {
                self.reset();
                return None;
            }
            if !matches!(mark.kind, AttackKind::IronQuake | AttackKind::CrescentSweep) {
                self.reset();
                return Some(mark);
            }
            self.spent = None;
            let onset = self
                .pending
                .filter(|(id, m, _)| {
                    *id == foe.id && m.kind == mark.kind && m.ticks == mark.ticks && m.at == mark.at
                })
                .map_or(now, |(_, _, t)| t);
            self.pending = Some((foe.id, mark, onset));
            let extra = if quiet {
                0.
            } else {
                ((now - onset) as f32 / TICK).clamp(0., 0.88)
            };
            let progress =
                (1. - (mark.ticks as f32 - extra) / mark.initial.max(1) as f32).clamp(0., 1.);
            self.seal(mark, progress, low, quiet);
        } else {
            // World snapshots don't assert personal impact. Never display
            // damage here. Only dissipate a late mark while the encounter
            // remains engaged. A death, leash, menu or stale snapshot cuts it.
            let engaged = v
                .heroes
                .iter()
                .any(|h| h.threatened && h.at.distance(foe.at) < 275.);
            if quiet || !engaged {
                self.reset();
                return None;
            }
            if let Some((id, last, seen)) = self.pending.take()
                && id == foe.id
                && last.ticks <= 4
                && (0.0..0.33).contains(&(now - seen))
            {
                self.spent = Some((id, last, now));
            }
            if let Some((id, last, start)) = self.spent {
                let age = now - start;
                if id == foe.id
                    && (0.0..DURATION).contains(&age)
                    && last.at.distance(tracker) < 550.
                {
                    self.release(last, (age / DURATION) as f32, low);
                } else {
                    self.spent = None;
                }
            }
        }
        None
    }
    fn vertex(&mut self, p: Vec3, c: Color) {
        self.mesh.vertices.push(Vertex {
            position: p,
            uv: Vec2::ZERO,
            color: c.into(),
            normal: vec4(0., 1., 0., -21.),
        });
    }
    fn link(&mut self, a: u16, b: u16, c: u16, d: u16) {
        self.mesh.indices.extend([a, b, c, a, c, d]);
    }
    fn patch(&mut self, p: [Vec3; 4], colors: [Color; 4]) {
        let start = self.mesh.vertices.len() as u16;
        for (point, c) in p.into_iter().zip(colors) {
            self.vertex(point, c);
        }
        self.link(start, start + 1, start + 2, start + 3);
    }
    fn seal(&mut self, mark: Telegraph, t: f32, low: bool, quiet: bool) {
        let centre = pos(mark.at, 1.60);
        let r = mark.radius;
        let ink = tone(mark);
        let quake = mark.kind == AttackKind::IronQuake;
        let urgent = t * t * t;
        let n = if low { 40u16 } else { 64 };
        // A lightly tinted film and a high-contrast etched outline. The
        // pale filament follows the exact damage edge; the soot seam under
        // it preserves contrast under sun or on pale paving. No solid orange
        // platform and no filling circle that could imply a shrinking attack.
        self.vertex(centre, alpha(ink, 0.035 + 0.033 * t));
        for i in 0..n {
            let a = i as f32 / n as f32 * TAU;
            let out = radial(a);
            let root = self.mesh.vertices.len() as u16;
            let arc = if quiet {
                0.
            } else {
                (2. * a - t * 4.8).cos().max(0.).powi(8)
            };
            let lip = if quake {
                Color::new(0.91, 0.65, 0.52, 1.)
            } else {
                IVORY
            };
            let ribbon = [
                (r - 12., 0., alpha(ink, 0.075 + 0.06 * t)),
                (r - 6.3, 0.06, alpha(ink, 0.12 + 0.08 * t)),
                (r - 4.2, 0.08, alpha(ASH, 0.34)),
                (r - 3.15, 0.14, alpha(ASH, 0.87)),
                (r - 2.0, 0.18, alpha(ink, 0.86)),
                (
                    r - 1.30,
                    0.24,
                    alpha(lip, 0.84 + 0.05 * arc + 0.09 * urgent),
                ),
                (r - 0.34, 0.26, alpha(lip, 0.94)),
                (r, 0.28, alpha(ink, 0.92)),
            ];
            self.mesh.indices.extend([0, root, 1 + ((i + 1) % n) * 8]);
            for (d, y, color) in ribbon {
                self.vertex(centre + out * d + Vec3::Y * y, color);
            }
            let next = 1 + ((i + 1) % n) * 8;
            for j in 0..7 {
                self.link(root + j, root + j + 1, next + j + 1, next + j);
            }
        }
        // Paired notch groups are the progressive cue. They simply fill
        // and stay put, even in Quiet. The whole disk is unsafe all along.
        let hub = centre + Vec3::Y * 0.49;
        for i in 0..12 {
            let a = i as f32 / 12. * TAU;
            let axis = radial(a);
            let side = vec3(axis.z, 0., -axis.x);
            let phase = (6. * t - (i % 6) as f32).clamp(0., 1.);
            let power = 0.31 + phase * 0.58;
            let top = hub + axis * (r - 4.7);
            let span = if quake { 5.2 } else { 3.4 };
            let tail = top - axis * span;
            let accent = if quake { COAL } else { GRIT };
            self.patch(
                [
                    top - side * 1.27,
                    tail - side * 0.66,
                    tail + side * 0.66,
                    top + side * 1.27,
                ],
                [
                    alpha(accent, power),
                    alpha(ASH, power * 0.66),
                    alpha(ASH, power * 0.66),
                    alpha(accent, power),
                ],
            );
            if i % 3 == 0 {
                // Quarter landmarks remain in Low as shape references.
                let inset = top - axis * (span + 1.4);
                self.patch(
                    [
                        inset - side * 2.5,
                        inset - axis * 0.74,
                        inset + side * 2.5,
                        inset + axis * 0.74,
                    ],
                    [
                        alpha(ASH, power * 0.72),
                        alpha(IVORY, power),
                        alpha(ASH, power * 0.72),
                        alpha(IVORY, power),
                    ],
                );
            }
        }
        if quake {
            self.fracture(mark, 0.22 + 0.38 * t, low);
        }
    }
    fn fracture(&mut self, mark: Telegraph, power: f32, low: bool) {
        let hub = pos(mark.at, 2.41);
        let r = mark.radius;
        let arms = if low { 4 } else { 8 };
        for i in 0..arms {
            let a = (i as f32 + 0.5) * TAU / arms as f32;
            let dir = radial(a);
            let side = vec3(dir.z, 0., -dir.x);
            let points = [
                hub + dir * (r * 0.20),
                hub + dir * (r * 0.37) + side * 4.4,
                hub + dir * (r * 0.43) - side * 1.7,
                hub + dir * (r * 0.59) + side * 3.6,
                hub + dir * (r * 0.72),
            ];
            for j in 0..4 {
                let a = points[j];
                let b = points[j + 1];
                let hot = alpha(ASH, power * 0.87);
                let flare = alpha(COAL, power * 0.55);
                let w0 = side * [0., 1.31, 0.74, 0.88][j];
                let w1 = side * [1.31, 0.74, 0.88, 0.][j];
                self.patch([a - w0, b - w1, b + w1, a + w0], [hot, hot, flare, flare]);
            }
        }
    }
    /// An interrupted seal degenerates into neither an active ring nor a
    /// secondary damage warning. Residue is angular or swept and dissipates
    /// well before the Warden can begin another attack.
    fn release(&mut self, mark: Telegraph, t: f32, low: bool) {
        let hub = pos(mark.at, 2.45);
        let reach = mark.radius;
        let fade = (1. - t).powi(2);
        let quake = mark.kind == AttackKind::IronQuake;
        let travel = 1. - (1. - t).powi(3);
        if quake {
            self.fracture(mark, fade * 0.47, low);
        }
        // A few low dust tongues after the weapon passes. Their discontinuous
        // edges aren't a second telegraph; trajectory and opacity are based
        // on an expired mark only, not on an invented hit on this player.
        let tongues = if quake || low { 3 } else { 5 };
        for j in 0..tongues {
            let heading = (j as f32 + 0.43) * TAU / tongues as f32;
            let steps = if low { 4 } else { 7 };
            for i in 0..steps {
                let section = |u: f32| {
                    let lift = 4. * u * (1. - u);
                    let a = heading + (u - 0.50) * (0.50 + 0.40 * travel);
                    let n = radial(a);
                    let base = hub + n * reach * (0.43 + 0.32 * travel + lift * 0.075);
                    let lip = base
                        + n * (lift * (1.8 + 2.1 * travel))
                        + Vec3::Y * (lift * (1.9 + 3.1 * travel));
                    (
                        lip,
                        base - n * (lift * 3.2),
                        alpha(DUST, fade * lift * 0.48),
                    )
                };
                let (a, foot_a, a_tint) = section(i as f32 / steps as f32);
                let (b, foot_b, b_tint) = section((i + 1) as f32 / steps as f32);
                self.patch(
                    [a, b, foot_b, foot_a],
                    [a_tint, b_tint, alpha(ASH, 0.), alpha(ASH, 0.)],
                );
            }
        }
        // Compact ejected stone chips cast close silhouettes, not embers
        // that tower above the Warden or imply persistent magical damage.
        let chips = if low { 6 } else { 12 };
        for i in 0..chips {
            let d = radial(i as f32 * 2.39996);
            let side = vec3(d.z, 0., -d.x);
            let r = reach * (0.24 + 0.081 * (i % 5) as f32 + travel * 0.23);
            let up = 1.0 + (2.6 + 0.36 * (i % 7) as f32) * (4. * t * (1. - t));
            let p = hub + d * r + Vec3::Y * up;
            self.patch(
                [
                    p - d * 1.9,
                    p - side * 0.74,
                    p + Vec3::Y * 1.03,
                    p + side * 0.85,
                ],
                [
                    alpha(ASH, 0.10 * fade),
                    alpha(DUST, 0.43 * fade),
                    alpha(GRIT, 0.65 * fade),
                    alpha(ASH, 0.62 * fade),
                ],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{CAMP, School, World};
    fn rehearsal() -> (World, u64) {
        let mut world = World::new();
        let id = world.join("Ember", School::StoneStaff).unwrap();
        world.start_warden_trial(id);
        world.step();
        (world, id)
    }
    fn warning(v: &mut View) -> &mut Option<Telegraph> {
        &mut v.foes.iter_mut().find(|e| e.boss).unwrap().telegraph
    }
    fn check_mesh(m: &Mesh) {
        assert!(!m.indices.is_empty());
        assert!(m.indices.len() <= 3600 && m.vertices.len() <= 1560);
        assert!(m.indices.iter().all(|&i| usize::from(i) < m.vertices.len()));
        assert!(m.vertices.iter().all(|v| v.position.is_finite()));
    }
    #[test]
    fn full_warning_disk_stays_in_the_authoritative_footprint() {
        let (w, id) = rehearsal();
        let mut v = w.view(id);
        let mut fx = Warden::new();
        for &(kind, radius, initial) in &[
            (AttackKind::CrescentSweep, 66., 18),
            (AttackKind::IronQuake, 74., 26),
        ] {
            for low in [true, false] {
                for quiet in [true, false] {
                    for ticks in [initial, initial / 2, 1] {
                        let at = Point::new(1413., 428.);
                        *warning(&mut v) = Some(Telegraph {
                            at,
                            radius,
                            initial,
                            ticks,
                            kind,
                            direction: None,
                        });
                        fx.update(Some(&v), CAMP, low, quiet, 1.);
                        check_mesh(&fx.mesh);
                        let mut edge = 0;
                        for vertex in &fx.mesh.vertices {
                            let p = vertex.position;
                            let d = at.distance(Point::new(p.x, p.z));
                            assert!(d <= radius + 0.001);
                            assert_eq!(vertex.normal.w, -21.);
                            if (d - radius).abs() < 0.001 {
                                edge += 1;
                            }
                        }
                        assert!(edge >= 40);
                        let hub = fx.mesh.vertices[0];
                        assert!(hub.color[3] > 0 && hub.color[3] < 60);
                    }
                }
            }
        }
    }
    #[test]
    fn only_a_recent_finished_warning_can_leave_a_short_afterimage() {
        let (mut w, id) = rehearsal();
        let mut fx = Warden::new();
        let mut quiet = Warden::new();
        for i in 0..18 {
            let v = w.view(id);
            for (state, reduced) in [(&mut fx, false), (&mut quiet, true)] {
                state.update(Some(&v), CAMP, false, reduced, i as f64 * 0.05);
                assert!(state.spent.is_none());
                check_mesh(&state.mesh);
            }
            w.step();
        }
        let mut v = w.view(id);
        assert!(warning(&mut v).is_none());
        fx.update(Some(&v), CAMP, false, false, 0.90);
        assert!(fx.pending.is_none());
        assert!(fx.spent.is_some());
        check_mesh(&fx.mesh);
        quiet.update(Some(&v), CAMP, false, true, 0.90);
        assert!(quiet.spent.is_none() && quiet.mesh.indices.is_empty());
        fx.update(Some(&v), CAMP, false, false, 1.35);
        assert!(fx.mesh.indices.is_empty());
        fx.update(Some(&v), CAMP, false, false, 1.45);
        assert!(fx.mesh.indices.is_empty());
    }
    #[test]
    fn expired_marks_leave_only_ground_dust_and_never_a_second_boundary() {
        let mut fx = Warden::new();
        for (kind, radius) in [
            (AttackKind::CrescentSweep, 66.),
            (AttackKind::IronQuake, 74.),
        ] {
            let mark = Telegraph {
                at: Point::new(1413., 428.),
                kind,
                radius,
                ticks: 1,
                initial: 18,
                direction: None,
            };
            for low in [true, false] {
                for age in [0.0, 0.2, 0.5, 0.9] {
                    fx.mesh.vertices.clear();
                    fx.mesh.indices.clear();
                    fx.release(mark, age, low);
                    check_mesh(&fx.mesh);
                    for v in &fx.mesh.vertices {
                        let p = v.position;
                        assert!(p.y <= 10. && v.color[3] <= 170);
                        assert!(mark.at.distance(Point::new(p.x, p.z)) < radius * 0.91);
                    }
                }
            }
        }
    }

    #[test]
    fn death_reset_leash_early_cancel_and_stale_frames_never_replay() {
        let (w, id) = rehearsal();
        for case in 0..6 {
            let mut fx = Warden::new();
            let mut v = w.view(id);
            warning(&mut v).as_mut().unwrap().ticks = if case == 0 { 8 } else { 1 };
            fx.update(Some(&v), CAMP, false, false, 0.);
            *warning(&mut v) = None;
            match case {
                1 => v.foes.iter_mut().find(|e| e.boss).unwrap().hp = 0,
                2 => v.heroes[0].threatened = false,
                3 => fx.reset(),
                4 => {
                    fx.update(None, CAMP, false, false, 0.02);
                }
                _ => (),
            }
            fx.update(
                Some(&v),
                CAMP,
                false,
                false,
                if case == 5 { 0.61 } else { 0.05 },
            );
            assert!(fx.mesh.indices.is_empty() && fx.spent.is_none());
        }
    }
    #[test]
    fn no_contact_predicts_a_hit_while_last_tick_is_still_present() {
        let (w, id) = rehearsal();
        let mut v = w.view(id);
        warning(&mut v).as_mut().unwrap().ticks = 1;
        let mut fx = Warden::new();
        for now in [0., 0.55, 10.] {
            fx.update(Some(&v), CAMP, true, false, now);
            assert!(fx.spent.is_none());
            check_mesh(&fx.mesh);
        }
        *warning(&mut v) = None;
        fx.update(Some(&v), CAMP, true, false, 10.02);
        assert!(fx.spent.is_none());
    }
}
