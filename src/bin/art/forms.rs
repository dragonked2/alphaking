//! Body-space animation keys. The displacement and hit already happened on
//! the server, so the first visible key is the extension, not a delayed cast.
use super::{Effect, JOINTS, Pose, Rig, SCALE, School};
use lantern_vale::trade::{COUNTER, EXCHANGE, EXCHANGE_RADIUS};
use macroquad::prelude::*;

#[path = "jade_motion.rs"]
mod jade;
#[path = "mist_motion.rs"]
mod mist;
#[path = "recovery.rs"]
mod recovery;
#[path = "motion_score.rs"]
mod score;
#[path = "stone_motion.rs"]
mod stone;

type Bones = [Mat4; JOINTS];

#[derive(Clone, Copy)]
pub(super) struct Form {
    // Authored contact step, not a new combo clock. Only valid on Strike.
    strike: u8,
    centre: Vec3,
    turn: Vec3,
    // Local pelvic pitch/yaw/roll. The chest has its own later key.
    pelvis: Vec3,
    casting: Vec3,
    free: Vec3,
    pub axis: Vec3,
    pub reach: f32,
    // Only noncombat forms need an independent gaze and finger direction.
    gesture: Option<Gesture>,
    grip: Option<score::Grip>,
}
#[derive(Clone, Copy)]
struct Gesture {
    gaze: Vec2,
    hands: [Vec3; 2],
    seal: f32,
    stow: f32,
}
fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
impl Form {
    #[cfg(test)]
    pub(super) fn sample(school: School, combo: u8, action: Option<(Effect, u8)>) -> Option<Self> {
        Self::sample_at(school, combo, action, 0.)
    }
    fn sample_at(
        school: School,
        combo: u8,
        action: Option<(Effect, u8)>,
        subtick: f32,
    ) -> Option<Self> {
        let (effect, ticks) = action?;
        if ticks == 0 {
            return None;
        }
        let duration = if effect == Effect::SecondArt { 12. } else { 8. };
        // One partial sample, never a second local countdown. Holding a
        // snapshot at 1.0 is exactly the next key, including the last one.
        let sub = if subtick.is_finite() {
            subtick.clamp(0., 1.)
        } else {
            0.
        };
        let phase = ((duration - ticks as f32).max(0.) + sub) / duration;
        if matches!(effect, Effect::Dash | Effect::Hurt) {
            return Some(recovery::sample(school, combo, effect, phase));
        }
        match school {
            School::JadeBlade => jade::sample(effect, combo, phase),
            School::MistFan => mist::sample(effect, combo, phase),
            School::StoneStaff => stone::sample(effect, combo, phase),
        }
    }

    // Only blend into a grip actually retained by the simulation.
    fn rejoin(mut self, school: School, combo: u8, mix: f32) -> Option<Self> {
        if mix <= 0. {
            return Some(self);
        }
        let hold = Self::sample_at(school, combo, Some((Effect::Strike, 1)), 1.)?.link();
        if mix >= 1. {
            return Some(hold);
        }
        self.centre = self.centre.lerp(hold.centre, mix);
        self.pelvis = self.pelvis.lerp(hold.pelvis, mix);
        self.turn = self.turn.lerp(hold.turn, mix);
        self.casting = self.casting.lerp(hold.casting, mix);
        self.free = self.free.lerp(hold.free, mix);
        let grip = self.grip?.link_to(hold.grip?, mix);
        self.axis = grip.direction();
        self.grip = Some(grip);
        Some(self.link())
    }

    fn link(mut self) -> Self {
        self.reach = 1.;
        if let Some(grip) = &mut self.grip {
            grip.stow = 0.;
        }
        self
    }

    /// Commerce is a body-language layer over locomotion. Merely
    /// standing at the counter, opening an offer, or seeing a receipt
    /// in history never plays the acknowledgement.
    pub(super) fn for_pose(school: School, combo: u8, pose: &Pose, time: f32) -> Option<Self> {
        // A continuing chain is poised for the next link even during the
        // short interval between a strike finishing and the next input.
        // This is only a rest pose, never an inferred or pre-played hit.
        if matches!(combo, 1 | 2) {
            match pose.effect {
                None => {
                    return Self::sample_at(school, combo, Some((Effect::Strike, 1)), 1.)
                        .map(Self::link);
                }
                Some((effect @ (Effect::Guard | Effect::Parry), ticks)) if ticks > 0 => {
                    // G and a confirmed deflection both preserve an active J
                    // chain. A parry begins at impact, never by rewinding to
                    // the attacker's ready key. Return to the current grip
                    // before the next hit instead of sheathing for one frame.
                    let sub = if pose.action_subtick.is_finite() {
                        pose.action_subtick.clamp(0., 1.)
                    } else {
                        0.
                    };
                    let phase = (8u8.saturating_sub(ticks) as f32 + sub) / 8.;
                    let enter = if effect == Effect::Guard {
                        1. - smooth_range(0., 0.20, phase)
                    } else {
                        0.
                    };
                    let mix = enter + smooth_range(0.57, 1., phase);
                    let mut form = Self::sample_at(school, combo, pose.effect, sub)?
                        .rejoin(school, combo, mix)?;
                    // Keep moving palms out in front of the collar while
                    // the equipment turns back through the guard.
                    let bow = (4. * mix * (1. - mix)).max(0.);
                    let clearance = match school {
                        School::JadeBlade => 2.6,
                        School::MistFan => 1.5,
                        School::StoneStaff => 3.2,
                    };
                    form.casting.z += clearance * bow;
                    form.free.z += clearance * bow;
                    return Some(form);
                }
                Some((Effect::Art, ticks)) if ticks > 0 => {
                    // K preserves a live J chain. Enter from the actual held
                    // grip, play the attack unmodified through contact, then
                    // return to that grip instead of stowing for one frame.
                    // Sample only the drawn portion when blending to avoid
                    // rotating the fan through the idle wrist on the way back.
                    let sub = if pose.action_subtick.is_finite() {
                        pose.action_subtick.clamp(0., 1.)
                    } else {
                        0.
                    };
                    let phase = (8u8.saturating_sub(ticks) as f32 + sub) / 8.;
                    let mix = 1. - smooth_range(0., 0.205, phase) + smooth_range(0.665, 1., phase);
                    let score = phase.clamp(0.095, 0.755) * 8.;
                    let mut form = Self::sample_at(
                        school,
                        combo,
                        Some((Effect::Art, 8 - score as u8)),
                        score.fract(),
                    )?
                    .rejoin(school, combo, mix)?;
                    if school == School::StoneStaff && combo == 1 {
                        // The cross-body hold would take the pole through
                        // the cheek on a direct path. Carry both palms out
                        // together while pivoting past the upright stance.
                        let arc = 3.6 * (4. * mix * (1. - mix));
                        form.casting.z += arc;
                        form.free.z += arc;
                    }
                    return Some(form);
                }
                Some((Effect::SecondArt, ticks)) if school != School::JadeBlade => {
                    let sub = if pose.action_subtick.is_finite() {
                        pose.action_subtick.clamp(0., 1.)
                    } else {
                        0.
                    };
                    let phase = (12u8.saturating_sub(ticks) as f32 + sub) / 12.;
                    return Self::sample_at(school, combo, pose.effect, sub)?.rejoin(
                        school,
                        combo,
                        smooth_range(0.67, 1., phase),
                    );
                }
                Some((Effect::Strike, _)) => {
                    return Self::sample_at(school, combo, pose.effect, pose.action_subtick)
                        .map(Self::link);
                }
                _ => {}
            }
        }
        let at_counter = pose.at.distance(EXCHANGE);
        if (at_counter >= EXCHANGE_RADIUS && pose.effect.is_none())
            || matches!(pose.effect,Some((fx,_)) if !matches!(fx,Effect::Heal|Effect::Exchange))
        {
            return Self::sample_at(school, combo, pose.effect, pose.action_subtick);
        }
        let stride = pose.locomotion.unwrap_or_default().blend;
        let stationary = 1. - smooth(stride / 0.88);
        let proximity = smooth((EXCHANGE_RADIUS - at_counter) / 13.);
        let quiet = stationary * proximity;
        let (x0, z0, x1, z1, _) = COUNTER;
        let booth = vec2((x0 + x1) * 0.5 - pose.at.x, (z0 + z1) * 0.5 - pose.at.z);
        let sight = vec2(pose.facing.x, pose.facing.z);
        let look = if sight.dot(booth) > 0. {
            (sight.y * booth.x - sight.x * booth.y)
                .atan2(sight.dot(booth))
                .clamp(-0.35, 0.35)
        } else {
            0.
        };
        let glance = (time * 0.83).sin();
        let breath = (time * 1.54).sin();
        let mut browse = Self {
            strike: 0,
            centre: vec3(0.46 + 0.18 * glance, -0.31 + 0.1 * breath, -0.15),
            turn: vec3(0.031 + 0.014 * breath, 0.068 + 0.044 * glance, 0.018),
            free: vec3(6.87, 21.4 + 0.16 * breath, 2.29),
            casting: vec3(-3.54 + 0.18 * glance, 25.3 + 0.19 * breath, 6.18),
            axis: Vec3::Z,
            reach: quiet,
            pelvis: Vec3::ZERO,
            grip: None,
            gesture: Some(Gesture {
                gaze: vec2(0.081 + 0.062 * glance, look + 0.118 * glance),
                hands: [vec3(-0.15, -0.92, 0.32), vec3(0.76, -0.62, 0.07)],
                seal: 0.,
                stow: proximity,
            }),
        };
        match pose.effect {
            None => (proximity > 0.).then_some(browse),
            Some((Effect::Exchange, ticks)) if ticks > 0 => {
                // 26 authoritative 50 ms ticks. Draw a folded receipt,
                // present it with both hands, dip the head, then tuck it away.
                let phase = (26u8.saturating_sub(ticks)) as f32 / 25.;
                let gather = smooth(phase / 0.212) * smooth((1. - phase) / 0.205);
                let present = smooth((phase - 0.20) / 0.213) * smooth((0.814 - phase) / 0.21);
                let bow = smooth((phase - 0.276) / 0.18) * smooth((0.702 - phase) / 0.164);
                let seal = smooth((phase - 0.145) / 0.11) * smooth((0.868 - phase) / 0.125);
                let can_bow = 0.24 + 0.76 * stationary;
                let lift = vec3(
                    -0.56 + 0.56 * present,
                    25.82 + 2.96 * present - 0.81 * bow,
                    7.19 + 4.57 * present,
                );
                // Independent wrists solve against the same receipt edge. No
                // packet contains a stack type, amount, partner or account id.
                browse.centre = browse
                    .centre
                    .lerp(vec3(0., -0.37 - 0.91 * bow, 0.41 * bow) * can_bow, gather);
                browse.turn = browse
                    .turn
                    .lerp(vec3(0.077 + 0.23 * bow, 0., 0.) * can_bow, gather);
                browse.free = browse
                    .free
                    .lerp(lift + vec3(4.62, 0.19 - 0.09 * present, 0.26), gather);
                browse.casting = browse
                    .casting
                    .lerp(lift - vec3(4.62, 0.19 - 0.09 * present, 0.26), gather);
                browse.reach = quiet + (1. - quiet) * gather;
                let g = browse.gesture.as_mut().unwrap();
                g.gaze = g
                    .gaze
                    .lerp(vec2(0.09 + 0.17 * bow + 0.17 * (1. - present), 0.), gather);
                g.seal = seal;
                g.stow = g.stow.max(gather);
                for (i, side) in [1., -1.].into_iter().enumerate() {
                    g.hands[i] = g.hands[i].lerp(vec3(-side * 0.62, 0.16, 0.78), gather);
                }
                Some(browse)
            }
            Some((Effect::Heal, ticks)) if ticks > 0 => {
                // Compress and tonic share one event. A short, braced hand
                // over the ribs reads for either without inventing an item.
                let phase = 8u8.saturating_sub(ticks) as f32 / 7.;
                let brace = smooth((phase + 0.08) / 0.42) * smooth((1.08 - phase) / 0.45);
                let left = vec3(-1.3, 28.48, 7.41);
                let right = vec3(-4.62, 24.17, 6.03);
                browse.free = browse.free.lerp(left, brace);
                browse.casting = browse.casting.lerp(right, brace);
                browse.centre = browse
                    .centre
                    .lerp(vec3(-0.54, -0.78, 0.28) * stationary, brace);
                browse.turn = browse.turn.lerp(vec3(0.17, -0.18, 0.075), brace);
                browse.reach = quiet + (1. - quiet) * brace;
                let g = browse.gesture.as_mut().unwrap();
                g.gaze = g.gaze.lerp(vec2(0.27, 0.), brace);
                g.hands[0] = g.hands[0].lerp(vec3(-0.86, 0.45, -0.12), brace);
                Some(browse)
            }
            action => Self::sample_at(school, combo, action, pose.action_subtick),
        }
    }
    pub(super) fn school(self) -> Option<School> {
        self.grip.map(score::Grip::school)
    }

    pub(super) fn authored_guard(&self) -> bool {
        self.grip.is_some()
    }
    /// Read sockets before inverse-bind multiplication. An actor in a
    /// full run can reach a slightly different hand target than at rest.
    pub(super) fn equipment(&self, rig: &Rig, bones: &Bones, carry: Vec3) -> (Vec3, Vec3, f32) {
        match self.grip {
            Some(g) => g.equipment(self, rig, bones, carry),
            None => (carry, Vec3::X, 0.),
        }
    }
    pub(super) fn grips(&self) -> (f32, f32) {
        if let Some(grip) = self.grip {
            return (0., grip.stow);
        }
        self.gesture.map_or((0., 0.), |g| (g.seal, g.stow))
    }
    pub(super) fn solve(&self, rig: &Rig, bones: &mut Bones) {
        let weight = self.reach;
        if weight <= 0. {
            return;
        }
        let bone = |i: usize| rig.points[i] as usize;
        let waist = bone(2);
        let hips = joint(bones, waist);
        let feet = [bones[bone(8)], bones[bone(9)]];
        let action = self.gesture.is_none();
        let in_step = if action {
            feet.iter()
                .map(|foot| {
                    let p = foot.w_axis.truncate() * SCALE;
                    smooth_range(2., 7., p.z.abs().max(p.y - 1.7))
                })
                .fold(0., f32::max)
        } else {
            0.
        };
        let turn_for = |v: Vec3| {
            Quat::from_rotation_y(v.y * weight)
                * Quat::from_rotation_x(v.x * weight)
                * Quat::from_rotation_z(v.z * weight)
        };
        let pelvis = turn_for(self.pelvis * (1. - 0.46 * in_step));
        let mut target = hips + self.centre * weight * (1. - 0.58 * in_step);
        if action {
            // Preserve both the current support point and a swinging toe.
            // Only settle vertically if the added load would lift an anchor.
            for i in 0..2 {
                let knee = bone(6 + i);
                let thigh = rig.bones[knee].parent.unwrap();
                let span = (rig.bones[knee].offset.length()
                    + rig.bones[bone(8 + i)].offset.length())
                    * SCALE
                    - 0.022;
                let delta = target + pelvis * (joint(bones, thigh) - hips)
                    - feet[i].w_axis.truncate() * SCALE;
                let rise = (span * span - delta.x * delta.x - delta.z * delta.z)
                    .max(0.)
                    .sqrt();
                target.y -= (delta.y - rise).max(0.);
            }
        }
        let pivot = target / SCALE;
        let load = Mat4::from_rotation_translation(pelvis, pivot - pelvis * (hips / SCALE));
        for matrix in bones.iter_mut() {
            *matrix = load * *matrix;
        }
        let turn = turn_for(self.turn) * pelvis.inverse();
        rotate(rig, bones, rig.bones[bone(1)].parent.unwrap(), turn, pivot);
        let head = rig.bones[bone(0)].parent.unwrap();
        let gaze = self.gesture.map_or(Vec2::ZERO, |g| g.gaze);
        rotate(
            rig,
            bones,
            head,
            Quat::from_rotation_y((gaze.y - 0.66 * self.turn.y) * weight)
                * Quat::from_rotation_x((gaze.x - 0.57 * self.turn.x) * weight),
            joint(bones, head) / SCALE,
        );
        for (i, foot) in feet.into_iter().enumerate() {
            let knee = bone(6 + i);
            let thigh = rig.bones[knee].parent.unwrap();
            let ankle = bone(8 + i);
            let side = if i == 0 { 1. } else { -1. };
            let target = foot.w_axis.truncate() * SCALE;
            // Weight transfers across the hips. Foot orientation and both
            // contact points stay anchored even during an upper-body twist.
            solve(
                rig,
                bones,
                [thigh, knee, ankle],
                target,
                vec3(side * (0.094 + 0.16 * weight) + pelvis.y * 0.57, 0., 1.),
            );
            let delta = Quat::from_mat4(&foot) * Quat::from_mat4(&bones[ankle]).inverse();
            rotate(rig, bones, ankle, delta, joint(bones, ankle) / SCALE);
        }
        for (i, target) in [self.free, self.casting].into_iter().enumerate() {
            let shoulder = bone(4 + i);
            let elbow = rig
                .bones
                .iter()
                .position(|j| j.parent == Some(shoulder))
                .unwrap();
            let wrist = rig
                .bones
                .iter()
                .position(|j| j.parent == Some(elbow))
                .unwrap();
            let hand = joint(bones, wrist);
            let target = self
                .grip
                .map_or(target, |grip| grip.wrist_target(rig, i, target));
            let side = if i == 0 { 1. } else { -1. };
            let pole = if action {
                // Return to the underlying gait's elbow plane, not a static
                // outstretched elbow at the last sample of every gesture.
                let old = (joint(bones, elbow) - joint(bones, shoulder)).normalize_or(Vec3::NEG_Y);
                old.lerp(
                    vec3(side * 0.71, -0.94, -0.78),
                    smooth_range(0., 0.57, weight),
                )
            } else {
                vec3(side * 0.71, -0.94, -0.78)
            };
            solve(
                rig,
                bones,
                [shoulder, elbow, wrist],
                hand.lerp(target, weight),
                pole,
            );
            if let Some(gesture) = self.gesture {
                let axis = bones[wrist].y_axis.truncate().normalize_or(Vec3::Z);
                let turn = Quat::from_rotation_arc(axis, gesture.hands[i].normalize_or(Vec3::Z));
                rotate(
                    rig,
                    bones,
                    wrist,
                    Quat::IDENTITY.slerp(turn, weight),
                    joint(bones, wrist) / SCALE,
                );
            }
        }
        if let Some(grip) = self.grip {
            grip.pose_hands(rig, bones, weight);
        }
    }
}
/// A traveller running with a staff keeps the right elbow low and the
/// forearm close. The pole tips forward with speed, lagging the shoulders;
/// the left arm is still free to balance the legs. Solve the real palm,
/// rather than detaching the prop from a freely swinging arm.
pub(super) fn carry_staff(
    rig: &Rig,
    bones: &mut Bones,
    movement: super::footwork::Movement,
) -> Vec3 {
    let upper = rig.points[5] as usize;
    let shoulder = joint(bones, upper);
    let pace = movement.torso;
    let phase = (movement.upper_cycle() - super::super::super::motion::RUN_TOUCHDOWN)
        * std::f32::consts::TAU;
    let drive = (phase - 0.18).cos() * pace;
    let follow = (phase - 0.82).cos() * pace;
    let axis = vec3(
        -0.115 - 0.055 * follow,
        0.987 - 0.32 * pace,
        0.106 + 0.64 * pace - 0.082 * follow,
    )
    .normalize();
    let grip = score::Grip::staff(axis, vec2(17. + follow * 6., 0.));
    let palm = shoulder
        + vec3(
            -2.92 - 0.46 * drive,
            -9.12 + 1.28 * pace + 0.66 * follow,
            4.24 + 0.46 * pace + 2.37 * drive,
        );
    let goal = grip.wrist_target(rig, 1, palm);
    solve(
        rig,
        bones,
        [upper, upper + 1, upper + 2],
        goal,
        vec3(-0.47, -0.82, -1.),
    );
    grip.carry_hand(rig, bones);
    axis
}

fn joint(bones: &Bones, i: usize) -> Vec3 {
    bones[i].w_axis.truncate() * SCALE
}
fn rotate(rig: &Rig, bones: &mut Bones, index: usize, q: Quat, pivot: Vec3) {
    let delta = Mat4::from_rotation_translation(q, pivot - q * pivot);
    let mut affected = [false; JOINTS];
    for i in index..JOINTS {
        affected[i] = i == index || rig.bones[i].parent.is_some_and(|p| affected[p]);
        if affected[i] {
            bones[i] = delta * bones[i];
        }
    }
}
fn solve(rig: &Rig, bones: &mut Bones, chain: [usize; 3], goal: Vec3, pole: Vec3) {
    let [first, joint_id, last] = chain;
    let [a, b, c] = chain.map(|i| joint(bones, i));
    let lengths = [a.distance(b), b.distance(c)];
    let axis = (goal - a).normalize_or(Vec3::NEG_Y);
    let d = goal.distance(a).clamp(
        (lengths[0] - lengths[1]).abs() + 0.01,
        lengths[0] + lengths[1] - 0.01,
    );
    let x = (lengths[0] * lengths[0] - lengths[1] * lengths[1] + d * d) / (2. * d);
    let bend = (pole - axis * pole.dot(axis)).normalize_or(Vec3::Z);
    let h = (lengths[0] * lengths[0] - x * x).max(0.).sqrt();
    let mid = a + axis * x + bend * h;
    let q = Quat::from_rotation_arc((b - a).normalize(), (mid - a).normalize());
    rotate(rig, bones, first, q, a / SCALE);
    let q = Quat::from_rotation_arc(
        (joint(bones, last) - mid).normalize(),
        (a + axis * d - mid).normalize(),
    );
    rotate(rig, bones, joint_id, q, mid / SCALE);
}

// Gait profile in the same displacement units as WalkMotion. The original
// imported run is retained for the upper body; these curves put the actual
// shoe sole (not its ankle joint) on the street during the support phase.
use super::super::super::motion::RUN_SUPPORT as SUPPORT;
fn smooth_range(lo: f32, hi: f32, x: f32) -> f32 {
    smooth((x - lo) / (hi - lo))
}
fn hermite(t: f32, a: (f32, f32, f32), b: (f32, f32, f32)) -> f32 {
    let duration = b.0 - a.0;
    let u = ((t - a.0) / duration).clamp(0., 1.);
    a.1 + (b.1 - a.1) * smooth(u) + duration * u * (1. - u) * ((1. - u) * a.2 - u * b.2)
}

pub(super) fn sole(roll: f32) -> f32 {
    // Lower convex contour of the fitted leather sole relative to the
    // ankle: heel, ball, toe cap. Both tiers use the same contact patch.
    let (s, c) = roll.sin_cos();
    [
        (1.535, -1.383),
        (1.728, 2.575),
        (1.722, 2.978),
        (1.682, 3.371),
        (1.496, 4.328),
        (1.461, 4.457),
        (1.407, 4.504),
    ]
    .into_iter()
    .map(|(height, z)| height * c + z * s)
    .fold(0., f32::max)
        + 0.026
}

pub(super) fn foot_path(phase: f32, side: f32, stride: f32) -> (Vec3, Quat) {
    use super::super::super::motion::RUN_DISTANCE;
    let turn = -0.09
        + 0.09 * smooth_range(0., 0.045, phase)
        + 0.96 * smooth_range(0.09, SUPPORT, phase)
        + 0.47 * smooth_range(SUPPORT, 0.443, phase)
        - 1.605 * smooth_range(0.471, 0.779, phase)
        + 0.085 * smooth_range(0.792, 1., phase);
    let toe_anchor = |angle: f32| 4.457 * (1. - angle.cos()) + 1.461 * angle.sin();
    let land = 5.76;
    let takeoff = land - SUPPORT * RUN_DISTANCE + toe_anchor(0.96);
    let z = if phase <= SUPPORT {
        // At flat contact each step travels back exactly the distance
        // the root has advanced. As the heel rises, pivot about the toe.
        land - phase * RUN_DISTANCE + toe_anchor(turn.max(0.))
    } else if phase <= 0.37 {
        hermite(phase, (SUPPORT, takeoff, -RUN_DISTANCE), (0.37, -11., 0.))
    } else if phase <= 0.55 {
        hermite(phase, (0.37, -11., 0.), (0.55, -6.7, 64.))
    } else if phase <= 0.77 {
        hermite(phase, (0.55, -6.7, 64.), (0.77, 6.7, 41.))
    } else if phase <= 0.91 {
        hermite(phase, (0.77, 6.7, 41.), (0.91, 8.35, 0.))
    } else {
        hermite(phase, (0.91, 8.35, 0.), (1., land, -RUN_DISTANCE))
    };
    let airborne = smooth_range(SUPPORT, 0.46, phase) * smooth_range(0.83, 0.50, phase);
    let lift = 7.48 * smooth_range(SUPPORT, 0.433, phase)
        - 3.52 * smooth_range(0.473, 0.698, phase)
        - 3.96 * smooth_range(0.82, 1., phase);
    let angle = turn * stride;
    let stance = vec3(side * 3.42, 0., -0.38 + side * 0.17);
    let flight = vec3(side * (3.12 - 0.94 * airborne), lift, z);
    let at = stance.lerp(flight, stride) + Vec3::Y * sole(angle);
    let facing =
        Quat::from_rotation_y(side * (0.075 - 0.057 * stride)) * Quat::from_rotation_x(angle);
    (at, facing)
}

pub(super) fn plant(
    rig: &Rig,
    bones: &mut Bones,
    movement: super::footwork::Movement,
    action: Option<(Effect, u8)>,
    subtick: f32,
    pose: Option<&Form>,
) {
    let school = pose.and_then(|p| p.school());
    let strike = pose.map_or(0, |p| p.strike);
    let stride = movement.departure;
    let mut settle: f32 = 0.;
    let step = [0, 1].map(|i| {
        let knee = rig.points[6 + i] as usize;
        let thigh = rig.bones[knee].parent.unwrap();
        let ankle = rig.points[8 + i] as usize;
        let side = if i == 0 { 1. } else { -1. };
        let support = super::footwork::support(i, stride, movement);
        let caught = recovery::catch_step(i, action, subtick, movement.torso, support, school);
        let (goal, q) =
            super::footwork::commit(i, action, subtick, movement, caught, school, strike);
        let hip = joint(bones, thigh);
        let span =
            (rig.bones[knee].offset.length() + rig.bones[ankle].offset.length()) * SCALE - 0.14;
        let delta = hip - goal;
        let rise = (span * span - delta.x * delta.x - delta.z * delta.z)
            .max(0.)
            .sqrt();
        settle = settle.max(delta.y - rise);
        (thigh, knee, ankle, side, goal, q)
    });
    // Keep the stance leg inside its reach instead of lifting the heel
    // to hide an overextended target or stretching the lower leg.
    if settle > 0. {
        for joint in bones.iter_mut() {
            joint.w_axis.y -= settle / SCALE;
        }
    }
    for (thigh, knee, ankle, side, goal, q) in step {
        solve(
            rig,
            bones,
            [thigh, knee, ankle],
            goal,
            vec3(side * 0.094, 0., 1.),
        );
        let current = Quat::from_mat4(&bones[ankle]);
        let rest = Quat::from_mat4(&rig.bones[ankle].inverse).inverse();
        rotate(
            rig,
            bones,
            ankle,
            q * rest * current.inverse(),
            joint(bones, ankle) / SCALE,
        );
    }
}

#[cfg(test)]
mod cast_tests {
    use super::super::{Data, MODEL};
    use super::*;

    #[test]
    fn fractional_cast_keeps_the_authoritative_endpoints_and_never_preplays() {
        for school in School::ALL {
            for (action, duration) in [
                (Effect::Art, 8),
                (Effect::Strike, 8),
                (Effect::SecondArt, 12),
            ] {
                let frame =
                    |ticks: u8, part: f32| Form::sample_at(school, 1, Some((action, ticks)), part);
                assert!(frame(0, 0.9).is_none());
                assert!(Form::sample_at(school, 1, None, 0.9).is_none());
                let key = |ticks, part| frame(ticks, part).unwrap();
                let now = key(duration - 1, 0.);
                let between = key(duration - 1, 0.5);
                let next = key(duration - 2, 0.);
                // The hips load before the shoulder finishes the swing.
                assert!(now.pelvis.distance(between.pelvis) > 1e-4);
                assert!(between.pelvis.distance(next.pelvis) > 1e-4);
                assert_eq!(now.centre, key(duration - 1, -1.).centre);
                for tick in 2..=duration {
                    let end = key(tick, 1.7);
                    let next = key(tick - 1, 0.);
                    assert!(end.casting.distance(next.casting) < 1e-5);
                    assert!(end.pelvis.distance(next.pelvis) < 1e-5);
                    assert!(end.axis.distance(next.axis) < 1e-5);
                    assert!((end.reach - next.reach).abs() < 1e-5);
                }
                assert_eq!(key(1, 1.).reach, 0.);
            }
        }
    }

    #[test]
    fn a_moving_strike_preserves_the_travelling_ankles() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in School::ALL {
            for i in 0..32 {
                let cycle = i as f32 / 32.;
                let (run, _) = rig.palette(0., cycle, 1., None, school, 0);
                for action in [
                    Effect::Art,
                    Effect::Strike,
                    Effect::SecondArt,
                    Effect::Guard,
                ] {
                    let (m, marks) = rig.palette(0., cycle, 1., Some((action, 6)), school, 1);
                    assert!(marks.axis.is_normalized());
                    assert!(m.iter().all(|v| v.is_finite()));
                    for slot in [8, 9] {
                        let ankle = rig.points[slot] as usize;
                        let origin = rig.bones[ankle].inverse.inverse().w_axis.truncate();
                        let slip = run[ankle]
                            .transform_point3(origin)
                            .distance(m[ankle].transform_point3(origin))
                            * SCALE;
                        assert!(
                            slip < 0.04,
                            "{school:?}/{action:?} ankle {slot} at {cycle}: {slip}"
                        );
                        assert!(run[ankle].z_axis.distance(m[ankle].z_axis) < 0.0002);
                    }
                }
            }
        }
    }

    #[test]
    fn the_three_opening_strikes_have_separate_body_and_hand_lines() {
        for combo in 1..=3 {
            let forms = School::ALL
                .map(|school| Form::sample(school, combo, Some((Effect::Strike, 6))).unwrap());
            for i in 0..3 {
                let a = forms[i];
                let b = forms[(i + 1) % 3];
                assert!(a.casting.distance(b.casting) > 1.);
                assert!(a.centre.distance(b.centre) > 0.3);
            }
        }
    }
}
