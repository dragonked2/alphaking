//! The keeper of the four locks. The same articulated figure carries a
//! double-ended gate key through approach, tells, recoil and defeat.
//! This is presentation only; collision and all timing come from the host.
use super::motion::{RUN_DISTANCE, WalkMotion};
use lantern_vale::{
    vault::OPENING_TICKS,
    world::{AttackKind, Point, TICK, Telegraph},
};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
#[path = "vaultkeeper/cast.rs"]
mod cast;

const PELVIS: usize = 0;
const TORSO: usize = 1;
const HEAD: usize = 2;
const PLUME: usize = 3;
const SKIRT: usize = 4;
const LEG: usize = 5; // paired thigh, shin, boot
const ARM: usize = 11; // paired sleeve, bracer
const KEY: usize = 15;
const FLOOR: usize = 16;
const CAPE: usize = 17;
const COUNT: usize = 18;
type Rig = [Mat4; COUNT];

fn ease(t: f32) -> f32 {
    let x = t.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
#[derive(Clone, Copy, Default)]
struct Action {
    cross: f32,
    sweep: f32,
    impact: f32,
    opening: f32,
    hurt: f32,
    kneel: f32,
    bow: f32,
}
impl Action {
    fn warning(kind: AttackKind, t: f32) -> Self {
        let wind = ease(t / 0.55);
        let strike = ease((t - 0.76) / 0.24);
        Self::swing(kind, wind * (1. - strike), strike)
    }
    fn swing(kind: AttackKind, wind: f32, impact: f32) -> Self {
        let sweep = kind == AttackKind::VaultSweep;
        Self {
            cross: if sweep { 0. } else { wind },
            sweep: if sweep { wind } else { 0. },
            impact,
            ..Self::default()
        }
    }
    fn fallen(age: f32) -> Self {
        Self {
            kneel: ease(age / 0.48),
            bow: ease((age - 0.26) / 0.60),
            ..Self::default()
        }
    }
}

// Hold the committed bearing through the follow-through, even if the
// player rolls behind him. A repeated snapshot never triggers two strikes.
#[derive(Default)]
struct Track {
    yaw: Option<f32>,
    tick: Option<(AttackKind, u8)>,
    elapsed: f32,
    remaining: f32,
}
impl Track {
    fn update(
        &mut self,
        facing: Point,
        warning: Option<Telegraph>,
        recovery: u8,
        opening: u8,
        last: Option<AttackKind>,
        dt: f32,
    ) -> Action {
        let key = warning.map(|w| (w.kind, w.ticks));
        self.elapsed = if self.tick != key {
            0.
        } else {
            (self.elapsed + dt).min(TICK)
        };
        let mut action = Action::default();
        if let Some(w) = warning {
            let t = 1. - (w.ticks as f32 - self.elapsed / TICK * 0.95) / w.initial.max(1) as f32;
            action = Action::warning(w.kind, t);
            self.remaining = 0.;
        } else if recovery > 0 || opening > 0 {
            if let Some((kind, _)) = self.tick {
                self.remaining = 0.57;
                action = Action::swing(kind, 0., 1.);
            } else {
                self.remaining = (self.remaining - dt).max(0.);
                if let Some(kind) = last {
                    action = Action::swing(kind, 0., ease(self.remaining / 0.48));
                }
            }
            if opening > 0 {
                action.opening =
                    ease((OPENING_TICKS as f32 - opening as f32) / 4.) * ease(opening as f32 / 6.);
                action.impact *= 1. - action.opening;
            }
        } else {
            self.remaining = 0.;
        }
        self.tick = key;
        let d = warning.and_then(|w| w.direction).unwrap_or(facing);
        let aim = d.x.atan2(d.z);
        let yaw = self.yaw.get_or_insert(aim);
        let diff = (aim - *yaw + PI).rem_euclid(TAU) - PI;
        *yaw += diff * (1. - (-dt * 13.).exp()) * (1. - action.impact) * (1. - action.opening);
        action
    }
}

// In stance, local Z decreases by exactly the distance the character
// advanced. The two Hermite end tangents match that speed at toe-off and
// landing, rather than braking to a stop in the air.
fn step(phase: f32) -> Vec2 {
    let stance = 0.48;
    let reach = RUN_DISTANCE * stance * 0.5;
    if phase <= stance {
        return vec2(reach - RUN_DISTANCE * phase, 0.);
    }
    let t = (phase - stance) / (1. - stance);
    let z =
        reach * (2. * ease(t) - 1.) - RUN_DISTANCE * (1. - stance) * t * (1. - t) * (1. - 2. * t);
    vec2(z, 6.7 * (PI * t).sin().powi(2))
}
fn frame(p: Vec3, y: Vec3, front: Vec3) -> Mat4 {
    let axis = y.normalize_or(Vec3::Y);
    let side = axis.cross(front).normalize_or(Vec3::X);
    let face = side.cross(axis);
    Mat4::from_cols(side.extend(0.), y.extend(0.), face.extend(0.), p.extend(1.))
}
// Bones are authored along -Y at rest length. The shoulder, elbow,
// wrist and the corresponding grip point are solved in one coordinate space.
fn reach(out: &mut Rig, joint: usize, a: Vec3, b: Vec3, pole: Vec3, len: f32) {
    let d = b - a;
    let axis = d.normalize_or(-Vec3::Y);
    let off = (pole - axis * pole.dot(axis)).normalize_or(Vec3::Z);
    let hinge = (a + b) * 0.5 + off * (len * len - 0.25 * d.length_squared()).max(0.2).sqrt();
    out[joint] = frame(a, (a - hinge) / len, Vec3::Z);
    out[joint + 1] = frame(hinge, (hinge - b) / len, Vec3::Z);
}
fn pose(t: f32, walk: WalkMotion, a: Action, sweep: bool) -> Rig {
    let mut out = [Mat4::IDENTITY; COUNT];
    let (c, s, h, o, k, b) = (a.cross, a.sweep, a.impact, a.opening, a.kneel, a.bow);
    let hit_s = if sweep { h } else { 0. };
    let hit_c = h - hit_s;
    let stride = (walk.blend * 1.42).min(1.) * (1. - (c + s + h + o + k).min(1.));
    let (sw, down) = (TAU * walk.run_cycle).sin_cos();
    let breath = (2.7 * t).sin() * (1. - k);
    let hips = vec3(
        -1.23 * stride * sw + 2.1 * hit_s - 1.7 * s,
        29.2 + 0.27 * breath
            - stride * (2.3 + 1.4 * down * down)
            - 2.9 * s
            - 4.8 * h
            - 4.0 * o
            - 13.2 * k,
        -1.8 * s + 2.3 * h - 1.6 * k,
    );
    let turn = -0.54 * s - 0.95 * hit_s - 0.11 * stride * down + 0.1 * a.hurt;
    let pitch = 0.07 + 0.12 * stride - 0.21 * c + 0.31 * hit_c + 0.083 * hit_s + 0.39 * o
        - 0.16 * a.hurt
        + 0.57 * b;
    let chest = Quat::from_rotation_y(turn) * Quat::from_rotation_x(pitch);
    let tr = Mat4::from_rotation_translation;
    out[PELVIS] = tr(Quat::from_rotation_y(turn * 0.46), hips);
    out[TORSO] = tr(chest, hips);
    let shoulder_back = vec3(0., 14., -7.);
    let drape = Quat::from_rotation_y(turn * 0.92)
        * Quat::from_rotation_x(0.21 * stride + 0.06 * sw * stride + 0.18 * o + 0.22 * b);
    out[CAPE] = tr(drape, hips + chest * shoulder_back - drape * shoulder_back);
    let head = hips + chest * vec3(0., 19.2, 0.);
    let mask = Quat::from_rotation_y(turn * 0.34 + 0.044 * (t * 1.4).sin() * (1. - k))
        * Quat::from_rotation_x(
            0.01 + 0.19 * hit_c - 0.07 * c + 0.69 * o + 0.92 * b - 0.23 * a.hurt,
        );
    out[HEAD] = tr(mask, head);
    out[PLUME] = tr(
        mask * Quat::from_rotation_x(
            -0.22 * stride + 0.11 * sw * stride - 0.18 * h + 0.054 * breath,
        ),
        head + mask * vec3(0., 10., -0.6),
    );
    out[SKIRT] = tr(
        Quat::from_rotation_y(turn * 0.42)
            * Quat::from_rotation_x(-0.16 - 0.42 * stride - 0.48 * h - 0.53 * k),
        hips,
    );
    // Horizontal lift over the crown, versus the much lower side wind-up.
    // The key is kept beyond the cuirass, even when the haft turns end-on.
    let center = hips
        + vec3(
            0.8 + 0.72 * sw * stride - 5.5 * s - 13.1 * hit_s + 1.2 * b,
            7.4 + 0.28 * breath + 0.45 * stride * down + 25. * c
                - 4.1 * s
                - 5.4 * hit_c
                - 0.5 * hit_s
                - 7.3 * o
                - 6.5 * k
                - 10.1 * b,
            12.6 + 0.9 * stride - 0.8 * c + 3.8 * s + 3.1 * hit_c - 6.1 * hit_s
                + 2. * (PI * hit_s).sin()
                + 1.8 * o
                + 1.5 * b,
        );
    let lean = 0.56 + 0.034 * breath + 0.045 * stride * sw
        - 0.52 * c
        - 0.94 * s
        - 0.56 * h
        - 0.34 * o
        - 0.54 * k;
    let key = Quat::from_rotation_y(0.14 + 0.21 * s - 1.71 * hit_s - 0.14 * k - 0.14 * hit_c)
        * Quat::from_rotation_z(lean)
        * Quat::from_rotation_x(0.10 + 0.7 * c + 0.16 * s - 0.65 * b);
    out[KEY] = tr(key, center);
    for i in 0..2 {
        let side = i as f32 * 2. - 1.;
        let leg = LEG + 3 * i;
        let foot = step((walk.run_cycle + i as f32 * 0.5).fract());
        let plant = vec3(
            side * (6. + 1.6 * (c + s + h + o) - 1.7 * k),
            3.25 + foot.y * stride,
            foot.x * stride - side * (2.7 + 3.3 * (c + s + h) + 8.3 * k) * (1. - stride),
        );
        reach(
            &mut out,
            leg,
            hips + vec3(side * 4.1, 0., 0.),
            plant,
            vec3(side * 0.21, 0., 1.),
            14.5,
        );
        out[leg + 2] = tr(Quat::from_rotation_y(side * 0.14), plant);
        let shoulder = hips + chest * vec3(side * 9.8, 15.5, 0.);
        let grip = center + key * vec3(side * 8.35, 0., 0.);
        reach(
            &mut out,
            ARM + 2 * i,
            shoulder,
            grip,
            vec3(side * 1.1, -1. + 0.7 * c, -0.49),
            12.,
        );
    }
    out
}

pub struct Vaultkeeper {
    track: Track,
    batches: Vec<cast::Batch>,
    // Preserve the last live hold across the lethal snapshot. A strike
    // interrupted overhead should not first teleport back to idle.
    hold: (Action, WalkMotion, bool),
}
impl Vaultkeeper {
    pub fn new(low: bool) -> Self {
        let mut batches = cast::sculpt(low);
        let grain = cast::grain(low);
        for b in &mut batches {
            b.mesh.texture = Some(grain.clone());
        }
        Self {
            track: Track::default(),
            hold: Default::default(),
            batches,
        }
    }
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        at: Point,
        facing: Point,
        warning: Option<Telegraph>,
        hit: u8,
        walk: Option<WalkMotion>,
        recovery: u8,
        opening: u8,
        last: Option<AttackKind>,
    ) {
        let mut a = self.track.update(
            facing,
            warning,
            recovery,
            opening,
            last,
            get_frame_time().clamp(0., 0.12),
        );
        a.hurt = ease(hit as f32 / 5.) * (1. - a.impact);
        let sweep = warning.map(|w| w.kind).or(last) == Some(AttackKind::VaultSweep);
        self.hold = (a, walk.unwrap_or_default(), sweep);
        self.paint(
            at,
            self.track.yaw.unwrap_or_default(),
            walk.unwrap_or_default(),
            a,
            sweep,
        );
    }
    pub fn draw_fallen(&mut self, at: Point, facing: Point, age: f32) {
        let yaw = self.track.yaw.unwrap_or_else(|| facing.x.atan2(facing.z));
        let (hold, mut motion, sweep) = self.hold;
        let carry = 1. - ease(age / 0.19);
        motion.blend *= carry;
        let action = Action {
            cross: hold.cross * carry,
            sweep: hold.sweep * carry,
            impact: hold.impact * carry,
            hurt: hold.hurt * carry,
            opening: hold.opening * carry,
            ..Action::fallen(age)
        };
        self.paint(at, yaw, motion, action, sweep);
    }
    fn paint(&mut self, at: Point, yaw: f32, walk: WalkMotion, a: Action, sweep: bool) {
        let mut m = pose(get_time() as f32, walk, a, sweep);
        let root =
            Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), super::pos(at, 0.95));
        for x in &mut m {
            *x = root * *x;
        }
        for b in &mut self.batches {
            for (v, &(p, n, bone)) in b.mesh.vertices.iter_mut().zip(&b.bind) {
                let tr = m[bone];
                v.position = tr.transform_point3(p);
                v.normal = tr
                    .transform_vector3(n)
                    .normalize_or(Vec3::Y)
                    .extend(v.normal.w);
            }
            draw_mesh(&b.mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lod_budget_and_indices() {
        for low in [true, false] {
            let b = cast::sculpt(low);
            let count: usize = b.iter().map(|b| b.mesh.indices.len() / 3).sum();
            println!(
                "Vaultkeeper low={low}: {count} triangles, {} batches",
                b.len()
            );
            assert!(count <= if low { 3600 } else { 6000 });
            assert!(b.len() <= if low { 3 } else { 5 });
            for part in b {
                assert_eq!(part.mesh.vertices.len(), part.bind.len());
                assert!(part.mesh.indices.len() <= 3672);
                assert!(
                    part.mesh
                        .indices
                        .iter()
                        .all(|&i| (i as usize) < part.bind.len())
                );
                for (p, n, bone) in part.bind {
                    assert!(p.is_finite() && n.is_finite() && bone < COUNT);
                }
            }
        }
    }
    #[test]
    fn stance_foot_holds_world_position() {
        for i in 0..2 {
            let mut planted = None;
            for j in 0..48 {
                let t = j as f32 * 0.01;
                let stride = WalkMotion {
                    run_cycle: t + 0.5 * i as f32,
                    blend: 1.,
                    ..WalkMotion::default()
                };
                let m = pose(t, stride, Action::default(), false);
                let p = m[LEG + i * 3 + 2].transform_point3(vec3(0., -3.23, 0.))
                    + Vec3::Z * t * RUN_DISTANCE;
                assert!(p.y.abs() < 0.03);
                assert!(p.distance(*planted.get_or_insert(p)) < 0.001);
            }
        }
    }
    #[test]
    fn distinct_tells_and_planted_two_hand_finish() {
        let sample = |kind, t| {
            pose(
                0.,
                WalkMotion::default(),
                Action::warning(kind, t),
                kind == AttackKind::VaultSweep,
            )
        };
        let lift = sample(AttackKind::VaultCross, 0.68);
        let coil = sample(AttackKind::VaultSweep, 0.68);
        assert!(lift[KEY].w_axis.y > coil[KEY].w_axis.y + 24.);
        for kind in [AttackKind::VaultCross, AttackKind::VaultSweep] {
            for tick in 0..=100 {
                let m = sample(kind, tick as f32 / 100.);
                for i in 0..2 {
                    let palm = m[ARM + i * 2 + 1].transform_point3(-Vec3::Y * 12.);
                    let socket = m[KEY].transform_point3(Vec3::X * (i as f32 * 2. - 1.) * 8.35);
                    assert!(palm.distance(socket) < 0.001);
                    let sole = m[LEG + i * 3 + 2].transform_point3(-Vec3::Y * 3.23);
                    assert!(sole.y.abs() < 0.03);
                }
            }
        }
        let lane = sample(AttackKind::VaultSweep, 1.);
        assert!(lane[KEY].x_axis.z > 0.99);
    }
    #[test]
    fn release_holds_bearing_and_does_not_retrigger() {
        let forward = Point::new(0., 1.);
        let back = Point::new(0., -1.);
        let mut tr = Track::default();
        let kind = AttackKind::VaultSweep;
        let warning = Telegraph {
            at: forward,
            direction: Some(forward),
            radius: 108.,
            kind,
            ticks: 1,
            initial: 22,
        };
        tr.update(back, Some(warning), 0, 0, None, 0.05);
        let hit = tr.update(back, None, 22, 0, Some(kind), 0.05);
        assert!(hit.impact > 0.98 && tr.yaw.unwrap().abs() < 0.01);
        for _ in 0..16 {
            tr.update(back, None, 20, 0, Some(kind), 0.05);
        }
        assert_eq!(tr.update(back, None, 19, 0, Some(kind), 0.05).impact, 0.);
        assert!(tr.update(back, None, 0, 19, None, 0.05).opening > 0.99);
    }
    #[test]
    fn kneels_without_losing_the_key() {
        let low = cast::sculpt(true);
        for tick in 0..=35 {
            let t = tick as f32 / 30.;
            let m = pose(t, WalkMotion::default(), Action::fallen(t), false);
            assert!(m.iter().all(|v| v.is_finite()));
            let floor = low
                .iter()
                .flat_map(|b| b.bind.iter())
                .filter(|&&(_, _, j)| j == KEY)
                .map(|&(p, _, j)| m[j].transform_point3(p).y)
                .fold(f32::INFINITY, f32::min);
            assert!(floor >= -0.08, "{floor}");
            if tick == 35 {
                assert!(floor < 3. && m[HEAD].w_axis.y < 33.);
            }
        }
    }
}
