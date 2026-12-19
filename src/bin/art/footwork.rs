//! The root advances on travelled metres; the runner can still take a
//! catch step after the root stops. No per-character animation clock here:
//! WalkMotion belongs to the *actor*, not to the shared drawing rig.
use super::super::WalkMotion;
use super::forms;
use macroquad::prelude::*;
use std::f32::consts::TAU;

use super::super::super::motion::{
    Footprint, RUN_DISTANCE, RUN_RESET, RUN_SUPPORT, RUN_TOUCHDOWN as TOUCHDOWN, Restart,
};

fn ramp(x: f32) -> f32 {
    let u = x.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

#[derive(Clone, Copy)]
pub(super) struct Movement {
    cycle: f32,
    footprint: Option<Footprint>,
    stop: f32,
    pub(super) departure: f32,
    pub(super) torso: f32,
    corner: f32,
    pub(super) free: f32,
    restart: Option<Restart>,
}

impl Movement {
    pub(super) fn new(gait: WalkMotion) -> Self {
        // Recover the pose at key release, including short taps before the
        // runner reached full speed. Don't restart a full stride on a tap.
        let stop = gait.braking.clamp(0., 1.);
        let departure = (gait.blend / (1. - stop).max(0.00001)).clamp(0., 1.);
        Self {
            cycle: gait.run_cycle,
            footprint: gait.footprint,
            corner: gait.corner.clamp(-1., 1.),
            free: 1.,
            stop,
            departure,
            torso: departure * (1. - ramp(stop)),
            restart: gait.restart,
        }
    }

    /// Retain the action's original support and shoulder sockets when
    /// the authored hand targets have full control. Fade back into the
    /// forward lean through exactly the same recovery as the wrists.
    pub(super) fn under_form(mut self, reach: f32) -> Self {
        self.free = 1. - ramp(reach / 0.84);
        self.corner *= self.free;
        self
    }
    fn previous(self, frame: Restart) -> Self {
        let mut previous = Self::new(WalkMotion {
            run_cycle: frame.run_cycle,
            blend: frame.weight,
            braking: frame.braking,
            corner: frame.corner,
            footprint: frame.footprint,
            ..Default::default()
        });
        previous.free = self.free;
        previous
    }

    fn entry_weight(self, frame: Restart) -> f32 {
        (1. - ramp(frame.progress())) * self.free
    }

    pub(super) fn upper_cycle(self) -> f32 {
        // Finish the arm swing without advancing the planted foot, even
        // after an immediate stop halfway through a flight phase.
        let active = (self.cycle + 0.125 * ramp(self.stop / 0.72)).rem_euclid(1.);
        if let Some(frame) = self.restart {
            let old = self.previous(frame).upper_cycle();
            let delta = (old - active + 0.5).rem_euclid(1.) - 0.5;
            (active + delta * self.entry_weight(frame)).rem_euclid(1.)
        } else {
            active
        }
    }

    /// Hip roll takes the load first. The shoulder and the head turn
    /// progressively farther into the bend, rather than turning the
    /// skeleton like a signboard. Rotations are in local mesh axes.
    pub(super) fn pelvis(self) -> Quat {
        let phase = TAU * (self.cycle - TOUCHDOWN);
        let step = self.torso * self.free;
        Quat::from_rotation_y(-0.068 * step * phase.cos())
            * Quat::from_rotation_z(
                0.048 * step * (phase - 0.59).cos() - 0.036 * self.corner * step,
            )
    }
    pub(super) fn horizon(self) -> Quat {
        // Counterbalance the vertical drive and arm swing. Without this
        // the eye line would point at the ground during acceleration.
        let (pass, stance) = (TAU * (self.cycle - TOUCHDOWN - 0.095)).sin_cos();
        let load = self.torso * self.free;
        Quat::from_rotation_y(0.22 * self.corner - 0.064 * load * (stance - pass))
            * Quat::from_rotation_z(0.109 * load * self.corner)
            * Quat::from_rotation_x(-0.123 * load + 0.061 * load * stance)
    }
    /// Drive and recover on opposite sides. Build these targets once per
    /// arm from the distance-based gait, not the render clock. When the
    /// hip is advancing, the opposite elbow pulls through to balance it.
    pub(super) fn arm_axes(self, side: f32, school: super::School) -> [Vec3; 2] {
        let phase = (self.upper_cycle() - TOUCHDOWN) * TAU;
        // The elbow drives back first. The forearm stays folded past the
        // ribs, opening lower on the backswing instead of penduluming as
        // one rigid line. The small second harmonic shortens the push.
        let drive = side * (phase + 0.25).cos();
        let follow = side * (phase - 0.28).cos();
        let fold = (phase * 2. - 0.38).sin();
        let counter = side * self.corner;
        // On a stop the wrists follow through past the ribs while the
        // heel catches the weight. Free arms spread to counter the load;
        // a fully controlled cast suppresses this entire layer.
        let brace = ramp(self.stop / 0.25) * ramp((0.88 - self.stop) / 0.55);
        let behind = vec3(
            side * (0.195 + 0.127 * drive - 0.06 * counter + 0.30 * brace),
            -0.92 + 0.049 * fold,
            -0.39 - 0.96 * drive + 0.40 * brace,
        );
        let reach = vec3(
            side * (-0.22 + 0.28 * follow - 0.07 * counter),
            -0.145 - 0.91 * follow + 0.075 * fold + 0.32 * brace,
            1.02 - 0.43 * follow - 0.14 * fold,
        );
        // Different equipment mass and readiness, without changing the
        // lead foot, root travel, socket offsets, or fully weighted casts.
        let (upper, forearm) = match school {
            super::School::JadeBlade => (
                behind + vec3(side * 0.067, -0.16, -0.13 * drive),
                reach + vec3(side * 0.065, -0.10, 0.05 * follow),
            ),
            super::School::MistFan => (
                behind + vec3(-side * 0.108, 0.04, 0.24 * drive),
                reach + vec3(-side * 0.078, 0.22, -0.14 * follow),
            ),
            super::School::StoneStaff => (
                behind + vec3(side * 0.117, -0.08, 0.31 * drive),
                reach + vec3(side * 0.076, -0.16, -0.24 * follow),
            ),
        };
        [upper.normalize(), forearm.normalize()]
    }

    /// Each sole takes load shortly after touching down, followed by heel
    /// rise. This is a C¹ pulse at both ends, sampled by distance so a slow
    /// turn or a jittery snapshot does not start new bounces.
    fn weight_on_foot(self) -> (f32, f32) {
        if self.torso <= 0. {
            return (0., 0.);
        }
        let loop_phase = (self.cycle - TOUCHDOWN).rem_euclid(1.);
        let side = if loop_phase < 0.5 { 1. } else { -1. };
        let u = (loop_phase * 2.).fract() * 0.5;
        let pressure = self.torso * self.free * ramp(u / 0.056) * (1. - ramp((u - 0.077) / 0.119));
        (side * pressure, pressure)
    }

    /// Local pelvis offset in world units, plus ribcage rotation. The
    /// captured upper body has vertical bounce but no lateral travel.
    pub(super) fn transfer(self) -> (Vec3, Quat) {
        let (offset, ribs) = self.native_transfer();
        if let Some(frame) = self.restart {
            let (prior_offset, prior_ribs) = self.previous(frame).native_transfer();
            let fade = self.entry_weight(frame);
            let turn = Quat::from_rotation_y(frame.yaw.clamp(-0.9, 0.9));
            (
                offset.lerp(turn * prior_offset, fade),
                ribs.slerp(prior_ribs, fade),
            )
        } else {
            (offset, ribs)
        }
    }

    fn native_transfer(self) -> (Vec3, Quat) {
        if self.departure <= 0. {
            return (Vec3::ZERO, Quat::IDENTITY);
        }
        let (passing, stance) = (TAU * (self.cycle - TOUCHDOWN - 0.095)).sin_cos();
        let pressure = self.departure * ramp(self.stop / 0.34) * ramp((1. - self.stop) / 0.66);
        let bank = self.corner * self.torso;
        // The leading heel compresses first. The pelvis settles back
        // under the chest once both feet are down. Keep the action
        // skeleton and the planted toe out of this delayed rebound.
        let catch = pressure * self.free;
        let release = self.departure
            * self.free
            * ramp((self.stop - 0.39) / 0.29)
            * ramp((1. - self.stop) / 0.32);
        let launch = 4. * self.free * self.torso * (1. - self.torso) * ramp(1. - self.stop * 3.);
        let (loaded_side, plant) = self.weight_on_foot();
        let offset = vec3(
            stance * (0.84 * self.torso + 0.35 * pressure)
                + 1.37 * bank
                + 0.32 * loaded_side
                + 0.54 * catch * stance,
            -0.22 * self.torso * stance * stance
                - 1.16 * pressure
                - 0.45 * launch
                - 0.56 * bank.abs()
                - 0.70 * plant
                - 0.59 * catch
                + 0.26 * release,
            0.29 * self.torso * passing
                + 0.66 * pressure
                + 0.68 * launch
                + 0.12 * plant
                + 0.57 * catch
                - 0.67 * release,
        );
        // Opposite shoulder follows the lead leg. This is applied once at
        // the lower spine so arms and held equipment inherit the same turn.
        let ribs = Quat::from_rotation_y(
            (0.073 + 0.046 * self.free) * (stance - passing) * self.torso + 0.107 * bank,
        ) * Quat::from_rotation_x(
            0.147 * self.free * self.torso + 0.105 * launch
                - (0.122 + 0.037 * self.free) * pressure
                + 0.067 * release,
        ) * Quat::from_rotation_z(
            -(0.027 + 0.041 * self.free) * stance * self.torso - 0.169 * bank - 0.045 * loaded_side,
        );
        (offset, ribs)
    }
}

/// Solve a release relative to the loaded leg. The free foot lands first;
/// the support foot holds its ground, then lifts to join the resting stance.
/// The two curves overlap during flight so a stop doesn't toggle lead legs
/// abruptly at the halfway mark.
pub(super) fn support(leg: usize, stride: f32, movement: Movement) -> (Vec3, Quat) {
    let (ankle, boot) = native_support(leg, stride, movement);
    let Some(frame) = movement.restart else {
        return (ankle, boot);
    };
    let fade = movement.entry_weight(frame);
    if fade <= 0. {
        return (ankle, boot);
    }
    let previous = movement.previous(frame);
    let (prior, prior_boot) = native_support(leg, previous.departure, previous);
    let turn = Quat::from_rotation_y(frame.yaw.clamp(-0.9, 0.9));
    let prior_world = turn * prior + vec3(frame.origin.x, 0., frame.origin.z);
    let roll = |q: Quat| (-(q * Vec3::Z).y).clamp(-1., 1.).asin();
    let old_floor = forms::sole(roll(prior_boot));
    let new_floor = forms::sole(roll(boot));
    // Interpolate in the same two-axis boot frame used by the sole solver.
    // Quaternion blending across different pitch and yaw creates side-roll
    // that the authored heel/ball contour does not account for.
    let yaw = |q: Quat| {
        let right = q * Vec3::X;
        (-right.z).atan2(right.x)
    };
    let boot_yaw = yaw(boot);
    let yaw_delta = (yaw(turn * prior_boot) - boot_yaw + TAU * 0.5).rem_euclid(TAU) - TAU * 0.5;
    let pitch = roll(boot) + (roll(prior_boot) - roll(boot)) * fade;
    let orientation =
        Quat::from_rotation_y(boot_yaw + yaw_delta * fade) * Quat::from_rotation_x(pitch);
    let side = if leg == 0 { 1. } else { -1. };
    // Preserve the departing contact through the first half of the swap,
    // unless a very tight reversing turn would make a boot cross the knees.
    let mut anchored = ankle.lerp(prior_world, fade);
    anchored.x = side * (side * anchored.x).clamp(0.7, 8.4);
    anchored.z = anchored.z.clamp(-15., 12.);
    let old_lift = (prior.y - old_floor).max(0.);
    let new_lift = (ankle.y - new_floor).max(0.);
    // A loaded old boot holds until the first half of the release; a new
    // loaded boot is brought down before that support hands off. A period
    // where both samples are in real flight stays airborne.
    let lift = if old_lift < 0.06 {
        new_lift * ramp((1. - fade - 0.52) / 0.48)
    } else if new_lift < 0.06 {
        old_lift * ramp((fade - 0.52) / 0.48)
    } else {
        old_lift * fade + new_lift * (1. - fade)
    };
    anchored.y = forms::sole(pitch) + lift;
    (anchored, orientation)
}

fn native_support(leg: usize, stride: f32, movement: Movement) -> (Vec3, Quat) {
    let phase = (movement.cycle + leg as f32 * 0.5 - TOUCHDOWN).rem_euclid(1.);
    let side = if leg == 0 { 1. } else { -1. };
    // Both low and high speeds spend exactly the same distance per phase.
    // Do not scale the stance length by the upper-body blend: that makes
    // the grounded toe skate when the network alternates long/short frames.
    let step = ramp(stride / 0.53);
    let (mut ankle, mut orientation) = forms::foot_path(phase, side, step);
    if let Some(contact) = movement.footprint.filter(|c| c.leg == leg) {
        // Undo the straight-line advance already baked into the gait. Rotate
        // the rolling boot about its touchdown, not about the moving pelvis.
        // Release before the knee swings through; on a reversal yield rather
        // than crossing shins or overextending a leg to chase a stale contact.
        let weight = step * (1. - ramp((phase - RUN_SUPPORT) / (RUN_RESET - RUN_SUPPORT)));
        let yaw = contact.yaw.clamp(-0.81, 0.81);
        let turn = Quat::from_rotation_y(yaw);
        let offset = vec3(contact.origin.x, 0., contact.origin.z)
            + turn * (ankle + Vec3::Z * (phase * RUN_DISTANCE))
            - ankle;
        ankle.x += side * (side * offset.x).clamp(-2.4, 4.8) * weight;
        ankle.z += offset.z.clamp(-2.25, 4.2) * weight;
        orientation = Quat::from_rotation_y(weight * yaw) * orientation;
    }
    if stride < 1. && step > 0. {
        // Keep the contact geometry and reduce only off-ground clearance.
        let floor = forms::sole(-(orientation * Vec3::Z).y.asin());
        ankle.y = floor + (ankle.y - floor) * (0.41 + 0.59 * stride);
    }
    if movement.stop <= 0. || step <= 0. {
        return (ankle, orientation);
    }

    let loaded = 1. - ramp((phase - 0.24) / 0.16) + ramp((phase - 0.82) / 0.18);
    let t = ramp((movement.stop - 0.53 * loaded) / 0.47);
    let (rest, flat) = forms::foot_path(phase, side, 0.);
    if t >= 1. {
        return (rest, flat);
    }
    let roll = -(orientation * Vec3::Z).y.asin();
    let yaw = (orientation * Vec3::X).z.asin();
    // In flight let the next loaded boot descend promptly, rather than
    // suspending both feet at the release height for half a step.
    let lift = (ankle.y - forms::sole(roll)).max(0.) * (1. - loaded * ramp(movement.stop / 0.28));
    let catch = (ankle.z - rest.z).abs().min(5.) * 0.29;
    let mut goal = ankle.lerp(rest, t);
    let roll = roll * (1. - t);
    goal.y = forms::sole(roll) + lift * (1. - t) + 4. * t * (1. - t) * catch;
    let q = Quat::from_rotation_y(-yaw * (1. - t) + side * 0.075 * t) * Quat::from_rotation_x(roll);
    (goal, q)
}

/// A cast is a step, not a second displacement of the avatar. Keep the
/// support leg completely still and move only the unloaded boot. The new
/// footprint is *held* while the hips travel through it, then recovered on
/// a lower, later arc. All timing comes from the observed presentation tick.
pub(super) fn commit(
    leg: usize,
    action: Option<(super::Effect, u8)>,
    sub: f32,
    motion: Movement,
    support: (Vec3, Quat),
    school: Option<super::School>,
    strike: u8,
) -> (Vec3, Quat) {
    use super::{Effect::*, School::*};
    let (Some((effect, ticks)), Some(school)) = (action, school) else {
        return support;
    };
    if ticks == 0 || motion.torso >= 0.51 {
        return support;
    }
    // Lead boot, lateral spread, forward reach, peak clearance, toe-out,
    // landing and start of recovery. 24 mesh units = one metre.
    let (lead, spread, advance, clearance, open, land, recover) = match (school, effect) {
        // One authoritative hit = one pose. The returning cut checks
        // sideways; only the high finish has the long, driving stride.
        (JadeBlade, Strike) => match strike {
            1 => (1, 1.06, 5.7, 1.43, 0.07, 0.222, 0.57),
            2 => (1, 3.40, 0.85, 1.32, 0.34, 0.193, 0.515),
            3 => (1, 1.17, 7.88, 2.05, 0.05, 0.242, 0.674),
            _ => (1, 0.46, 1.86, 0.71, 0.11, 0.235, 0.49),
        },
        (JadeBlade, Art) => (1, 2.65, 4.7, 1.72, 0.22, 0.206, 0.54),
        (JadeBlade, SecondArt) => (1, 0.79, 7.95, 1.87, 0.05, 0.165, 0.45),
        // First arrow advances, second opens the rear foot for the
        // cross draw, third drops into a wide low side-on base.
        (MistFan, Strike) => match strike {
            1 => (1, 2.07, 3.54, 1.16, 0.21, 0.207, 0.615),
            2 => (0, 1.66, -4.83, 1.65, 0.39, 0.231, 0.541),
            3 => (1, 4.55, 1.51, 1.81, 0.31, 0.218, 0.685),
            _ => (1, 0.35, 1.17, 0.68, 0.07, 0.17, 0.48),
        },
        (MistFan, Art) => (1, 3.17, 2.27, 1.58, 0.29, 0.218, 0.60),
        (MistFan, SecondArt) => (0, 2.91, -5.36, 1.85, 0.35, 0.263, 0.622),
        // Plant under the working end, then counter-step from the
        // opposite side. A broader final catch takes the vertical load.
        (StoneStaff, Strike) => match strike {
            1 => (0, 1.65, 4.4, 1.48, 0.15, 0.228, 0.60),
            2 => (1, 2.86, 3.71, 1.36, 0.21, 0.216, 0.549),
            3 => (0, 3.37, 6.29, 2.34, 0.18, 0.242, 0.693),
            _ => (0, 0.65, 2.08, 0.63, 0.06, 0.224, 0.52),
        },
        (StoneStaff, Art) => (0, 3.66, 1.17, 1.26, 0.31, 0.209, 0.659),
        (StoneStaff, SecondArt) => (1, 3.35, -2.30, 1.54, 0.29, 0.246, 0.505),
        _ => return support,
    };
    if lead != leg {
        return support;
    }
    let ticks_total: u8 = if effect == SecondArt { 12 } else { 8 };
    let fraction = if sub.is_finite() {
        sub.clamp(0., 1.)
    } else {
        0.
    };
    let phase = (ticks_total.saturating_sub(ticks) as f32 + fraction) / ticks_total as f32;
    let set = ramp(phase / land);
    // The Magic ward braces on the staff. Gather the boot before
    // the rod begins rising so its planted tip never follows the heel.
    let finish = if (school, effect) == (StoneStaff, SecondArt) {
        0.68
    } else {
        0.954
    };
    let gather = ramp((phase - recover) / (finish - recover));
    // Retain distance-driven foot contacts during pursuit. A stopping
    // runner finishes the catch step before committing to the new base.
    let load = (1. - ramp((motion.torso - 0.05) / 0.46))
        * if motion.stop > 0. {
            ramp((motion.stop - 0.30) / 0.68)
        } else {
            1.
        };
    let stance = (set - gather) * load;
    if stance <= 0. {
        return support;
    }
    let side = if leg == 0 { 1. } else { -1. };
    let rise = 4. * set * (1. - set);
    let fall = 4. * gather * (1. - gather);
    let lift = (rise + fall * 0.73) * load;
    // The forefoot trails on release, unfolds to a flat sole at contact
    // and bends again on recovery. Solve its *lowest point*, not ankle Y.
    let old_roll = (-(support.1 * Vec3::Z).y).clamp(-1., 1.).asin();
    let yaw = -(support.1 * Vec3::X).z.clamp(-1., 1.).asin() + side * open * stance;
    let roll = old_roll + load * (rise * (0.31 - 0.50 * set) + fall * (0.34 - 0.29 * gather));
    let mut goal = support.0;
    goal.x += side * (spread * stance + 0.52 * lift);
    goal.z += advance * stance;
    goal.y += forms::sole(roll) - forms::sole(old_roll) + clearance * lift;
    (
        goal,
        Quat::from_rotation_y(yaw) * Quat::from_rotation_x(roll),
    )
}

/// Anchor the contact shadow under the load-bearing portion of a boot.
/// Use the actual post-action skin axes, not an approximation from cadence.
pub(super) fn contact(ankle: Vec3, skin: Mat4) -> (Vec3, f32) {
    let roll = (-skin.z_axis.y).atan2(skin.y_axis.y);
    let forward = 1.44 + 2.91 * ramp(roll / 0.71) - 1.68 * ramp(-roll / 0.14);
    let sole = ankle + skin.transform_vector3(vec3(0., -1.61, forward));
    (sole, (ankle.y - forms::sole(roll)).max(0.))
}

#[cfg(test)]
mod tests {
    use super::super::super::super::motion::RUN_DISTANCE;
    use super::super::{Data, MODEL, Rig, SCALE, pieces};
    use super::*;
    use lantern_vale::world::Point;

    #[test]
    fn attack_footprints_hold_through_contact_and_return_before_release() {
        use super::super::{Effect, School, forms::Form};
        for low in [true, false] {
            let mut reader = Data(MODEL);
            let rig = Rig::read(&mut reader);
            let body = pieces(&mut reader, low, &rig);
            let shoes: Vec<_> = body
                .iter()
                .flat_map(|p| &p.skin)
                .filter(|v| v.fabric == 4)
                .collect();
            for school in School::ALL {
                for (effect, ticks) in [
                    (Effect::Strike, 8),
                    (Effect::Art, 8),
                    (Effect::SecondArt, 12),
                ] {
                    let mut footprint = None;
                    let mut peaks = [0_f32; 2];
                    let (_, idle) = rig.animate(school, 0., WalkMotion::default(), None, 0., None);
                    for i in 0..=ticks * 8 {
                        let sample = (i / 8).min(ticks - 1);
                        let part = (i - sample * 8) as f32 / 8.;
                        let phase = (sample as f32 + part) / ticks as f32;
                        let action = Some((effect, ticks - sample));
                        let form = Form::for_pose(
                            school,
                            1,
                            &super::super::Pose {
                                at: Point::default(),
                                facing: Point::new(0., 1.),
                                scale: 1.,
                                phase: 0.,
                                effect: action,
                                action_subtick: part,
                                locomotion: None,
                            },
                            0.,
                        );
                        let (skin, m) =
                            rig.animate(school, 0., WalkMotion::default(), action, part, form);
                        let soles = m.boots.map(|b| b.0);
                        if (0.27..=0.44).contains(&phase) {
                            let anchor = *footprint.get_or_insert(soles);
                            for leg in 0..2 {
                                assert!(soles[leg].distance(anchor[leg]) < 0.03);
                                assert!(m.boots[leg].1 < 0.03);
                            }
                        }
                        let mut floor = [f32::INFINITY; 2];
                        for v in &shoes {
                            let leg = usize::from(v.position.x < 0.);
                            floor[leg] = floor[leg].min(v.deform(&skin).0.y);
                        }
                        for leg in 0..2 {
                            assert!(
                                floor[leg] >= -0.025,
                                "{school:?} {effect:?} {phase}: {floor:?}"
                            );
                            if phase == 0. || phase == 1. {
                                assert!(soles[leg].distance(idle.boots[leg].0) < 0.03);
                            }
                            peaks[leg] = peaks[leg].max(floor[leg]);
                        }
                        assert!(floor[0].min(floor[1]) < 0.16);
                    }
                    assert!(peaks[0].max(peaks[1]) > 1.);
                    assert!(peaks[0].min(peaks[1]) < 0.16);
                }
            }
        }
    }

    #[test]
    fn changing_pace_tracks_real_distance_under_each_supporting_toe() {
        let rig = Rig::read(&mut Data(MODEL));
        for (leg, side) in [1., -1.].into_iter().enumerate() {
            let mut gait = WalkMotion {
                run_cycle: TOUCHDOWN + 0.5 * leg as f32 + 0.06,
                blend: 0.56,
                ..Default::default()
            };
            let mut position = Point::default();
            let mut locked = None;
            for i in 0..12 {
                let (skin, marks) =
                    rig.animate(super::super::School::JadeBlade, 0., gait, None, 0., None);
                let m = skin[rig.points[8 + leg] as usize];
                let toe = m.transform_point3(vec3(side * 3.65, 0.267, 4.602) / SCALE) * SCALE;
                let z = toe.z + position.z;
                let reference = *locked.get_or_insert(z);
                assert!((z - reference).abs() < 0.045, "toe drift {leg}, step {i}");
                assert!(marks.boots[leg].1 < 0.02);
                let next = Point::new(0., position.z + if i % 2 == 0 { 1.34 } else { 0.72 });
                gait.update(position, next, 0.01);
                position = next;
            }
            assert!(gait.blend > 0.85);
            assert!(0.06 + position.z / RUN_DISTANCE <= 0.24);
        }
    }

    #[test]
    fn stop_from_either_support_holds_load_then_gathers_both_feet() {
        for low in [true, false] {
            let mut reader = Data(MODEL);
            let rig = Rig::read(&mut reader);
            let body = pieces(&mut reader, low, &rig);
            let p = Point::default();
            for (leg, side) in [1., -1.].into_iter().enumerate() {
                let sole: Vec<_> = body
                    .iter()
                    .flat_map(|part| &part.skin)
                    .filter(|v| v.fabric == 4 && v.position.x * side > 0.)
                    .collect();
                for phase in [0.01, 0.11, 0.23] {
                    let mut gait = WalkMotion {
                        run_cycle: TOUCHDOWN + 0.5 * leg as f32 + phase,
                        blend: 1.,
                        ..Default::default()
                    };
                    let (_, start) =
                        rig.animate(super::super::School::JadeBlade, 0., gait, None, 0., None);
                    let mut compression = 0_f32;
                    for frame in 1..=30 {
                        gait.update(p, p, 0.01);
                        let (m, marks) = rig.animate(
                            super::super::School::JadeBlade,
                            frame as f32 * 0.01,
                            gait,
                            None,
                            0.,
                            None,
                        );
                        let min = sole
                            .iter()
                            .map(|v| v.deform(&m).0.y)
                            .fold(f32::INFINITY, f32::min);
                        assert!(min >= -0.025, "sinking boot {leg} at {frame}");
                        if frame <= 14 {
                            assert!(marks.boots[leg].0.distance(start.boots[leg].0) < 0.02);
                            assert!(min <= 0.16 && marks.boots[leg].1 < 0.02);
                            compression = compression.max(start.hip.y - marks.hip.y);
                        }
                        if frame == 14 {
                            assert!(marks.boots[1 - leg].1 < 0.02);
                            assert!(start.hand.distance(marks.hand) > 0.6);
                        }
                        if frame >= 15 {
                            assert!(marks.boots[1 - leg].1 < 0.02);
                        }
                    }
                    assert!(compression > 0.35, "no braking load at {phase}, {side}");
                    assert_eq!(gait.run_cycle, TOUCHDOWN + 0.5 * leg as f32 + phase);
                    assert_eq!((gait.braking, gait.blend), (0., 0.));
                    let (stopped, _) =
                        rig.animate(super::super::School::JadeBlade, 0.3, gait, None, 0., None);
                    let (idle, _) = rig.animate(
                        super::super::School::JadeBlade,
                        0.3,
                        WalkMotion::default(),
                        None,
                        0.,
                        None,
                    );
                    assert_eq!(stopped, idle);
                }
            }
        }
    }

    #[test]
    fn interrupting_a_catch_step_or_teleport_does_not_restart_it() {
        let p = Point::default();
        let mut a = WalkMotion {
            run_cycle: 0.38,
            blend: 0.74,
            ..Default::default()
        };
        let mut b = a;
        for _ in 0..8 {
            a.update(p, p, 0.01);
        }
        b.update(p, p, 0.08);
        assert!((a.braking - b.braking).abs() < 0.0001);
        assert!((Movement::new(a).departure - 0.74).abs() < 0.0001);
        assert!((Movement::new(b).departure - 0.74).abs() < 0.0001);
        a.update(p, Point::new(2., 0.), 0.016);
        assert!(a.blend > b.blend && a.braking == 0.);
        b.update(p, Point::new(180., 0.), 0.016);
        assert_eq!((b.blend, b.braking), (0., 0.));
    }
}

#[cfg(test)]
mod stride_tests {
    use super::super::{Data, MODEL, Rig};
    use super::*;
    #[test]
    fn alternating_plants_load_continuously_and_yield_to_authored_actions() {
        let phase = |t| {
            Movement::new(WalkMotion {
                run_cycle: TOUCHDOWN + t,
                blend: 1.,
                ..Default::default()
            })
        };
        assert!(phase(0.061).weight_on_foot().0 > 0.95);
        assert!(phase(0.561).weight_on_foot().0 < -0.95);
        for t in [0., 0.5, 1.] {
            assert!(phase(t - 0.001).weight_on_foot().1 < 0.002);
            assert!(phase(t + 0.001).weight_on_foot().1 < 0.002);
        }
        assert_eq!(phase(0.061).under_form(1.).weight_on_foot(), (0., 0.));
        let (low, _) = phase(0.061).transfer();
        let (swing, _) = phase(0.3).transfer();
        assert!(low.y + 0.25 < swing.y);
    }

    #[test]
    fn steering_changes_the_carriage_not_the_supporting_boot() {
        let rig = Rig::read(&mut Data(MODEL));
        for i in 0..2 {
            let sample = |corner: f32| {
                rig.animate(
                    super::super::School::JadeBlade,
                    0.,
                    WalkMotion {
                        run_cycle: TOUCHDOWN + 0.5 * i as f32 + 0.08,
                        blend: 1.,
                        corner,
                        ..Default::default()
                    },
                    None,
                    0.,
                    None,
                )
                .1
            };
            let left = sample(-1.);
            let right = sample(1.);
            assert!(left.boots[i].0.distance(right.boots[i].0) < 0.02);
            assert!(left.boots[i].1 < 0.02 && right.boots[i].1 < 0.02);
            assert!(right.hip.x - left.hip.x > 2.);
            assert!(right.crown.x - left.crown.x > 6.);
        }
    }
    #[test]
    fn free_arm_swings_in_opposition_and_keeps_its_length_through_the_seam() {
        let rig = Rig::read(&mut Data(MODEL));
        let mut previous = None::<Vec3>;
        let mut travel = [0.; 2];
        for i in 0..=144 {
            let phase = TOUCHDOWN + i as f32 / 144.;
            let (skin, m) = rig.animate(
                super::super::School::JadeBlade,
                0.,
                WalkMotion {
                    run_cycle: phase.fract(),
                    blend: 1.,
                    ..Default::default()
                },
                None,
                0.,
                None,
            );
            let arm = rig.points[4] as usize;
            let joint = |k: usize| {
                skin[k].transform_point3(rig.bones[k].inverse.inverse().w_axis.truncate())
                    * super::super::SCALE
            };
            let elbow = joint(arm + 1);
            let wrist = joint(arm + 2);
            for (k, d) in [
                (arm + 1, elbow.distance(m.shoulders[0])),
                (arm + 2, wrist.distance(elbow)),
            ] {
                let rest = rig.bones[k].offset.length() * super::super::SCALE;
                assert!((rest - d).abs() < 0.003);
            }
            if i == 0 || i == 72 {
                travel[i / 72] = wrist.z - m.shoulders[0].z;
            }
            if let Some(last) = previous {
                assert!(last.distance(wrist) < 1.27, "discontinuous arm {i}");
            }
            previous = Some(wrist);
        }
        assert!(travel[0] < 0. && travel[1] > 3., "forearm range {travel:?}");
    }

    #[test]
    fn running_carry_clears_the_face_through_banked_turns() {
        let rig = Rig::read(&mut Data(MODEL));

        let mut shortest = 99f32;
        let mut location = Vec3::ZERO;
        for blend in [0., 0.25, 0.75, 1.] {
            for corner in [-1., -0.55, 0., 0.55, 1.] {
                for i in 0..72 {
                    let phase = i as f32 / 72.;
                    let m = rig
                        .animate(
                            super::super::School::StoneStaff,
                            0.,
                            WalkMotion {
                                run_cycle: phase,
                                blend,
                                corner,
                                ..Default::default()
                            },
                            None,
                            0.,
                            None,
                        )
                        .1;
                    let look = m.crown - Vec3::Y * 1.6;
                    let d = (look - m.hand).cross(m.axis).length();
                    if d < shortest {
                        shortest = d;
                        location = vec3(phase, blend, corner);
                    }
                }
            }
        }
        println!("Carry gap {shortest} location {location}");
        assert!(shortest > 3.4);
    }
}

#[cfg(test)]
mod corner_tests {
    use super::super::super::super::motion::HeroMotion;
    use super::super::{Data, MODEL, Rig, SCALE};
    use super::*;
    use lantern_vale::world::Point;

    #[test]
    fn each_toe_stays_in_street_space_while_its_owner_corners() {
        let rig = Rig::read(&mut Data(MODEL));
        for (leg, side) in [1., -1.].into_iter().enumerate() {
            for direction in [-1., 1.] {
                let mut runner = HeroMotion::new(Point::new(0., 1.));
                runner.stride.run_cycle = TOUCHDOWN + leg as f32 * 0.5 - 0.004;
                runner.stride.blend = 1.;
                let mut at = Point::new(148., 390.);
                let mut locked = None::<Vec3>;
                let mut initial = None::<Vec3>;
                let mut old_slip = 0f32;
                let mut slip = 0f32;
                for frame in 0..=20 {
                    let angle = direction * 0.022 * frame as f32;
                    let dir = Point::new(angle.sin(), angle.cos());
                    let step = if frame % 2 == 0 { 1.05 } else { 0.61 };
                    let next = Point::new(at.x + step * dir.x, at.z + step * dir.z);
                    runner.update(at, next, dir, None, step / 135.);
                    at = next;
                    if frame < 4 {
                        continue;
                    }
                    let contact = |gait| {
                        let (skin, m) =
                            rig.animate(super::super::School::JadeBlade, 0., gait, None, 0., None);
                        assert!(m.boots[leg].1 < 0.02);
                        let toe = skin[rig.points[8 + leg] as usize]
                            .transform_point3(vec3(side * 3.65, 0.267, 4.602) / SCALE)
                            * SCALE;
                        let facing = runner.facing();
                        vec3(at.x, 0., at.z) + Quat::from_rotation_y(facing.x.atan2(facing.z)) * toe
                    };
                    let toe = contact(runner.stride);
                    let baseline = contact(WalkMotion {
                        footprint: None,
                        ..runner.stride
                    });
                    let travel = toe - *locked.get_or_insert(toe);
                    let before = baseline - *initial.get_or_insert(baseline);
                    slip = slip.max(travel.x.hypot(travel.z));
                    old_slip = old_slip.max(before.x.hypot(before.z));
                }
                println!("leg {leg} turn {direction}: worst drift {old_slip} -> {slip}");
                assert!(old_slip > 0.65 && slip < 0.105);
                runner.update(at, Point::new(500., 300.), Point::new(-1., 0.), None, 0.01);
                assert!(runner.stride.footprint.is_none());
            }
        }
    }
}

#[cfg(test)]
mod restart_tests {
    use super::super::super::super::motion::HeroMotion;
    use super::super::{Data, MODEL, Rig, School, pieces};
    use super::*;
    use lantern_vale::world::{Effect, Point};

    #[test]
    fn quick_reentry_preserves_the_release_pose_in_street_space() {
        for low in [true, false] {
            let mut data = Data(MODEL);
            let rig = Rig::read(&mut data);
            let body = pieces(&mut data, low, &rig);
            let shoes: Vec<_> = body
                .iter()
                .flat_map(|p| &p.skin)
                .filter(|v| v.fabric == 4)
                .collect();
            let heading = |a: f32| Point::new(a.sin(), a.cos());
            for school in School::ALL {
                for turn in [-0.76, 0.0, 0.76] {
                    let mut runner = HeroMotion::new(heading(0.));
                    let mut at = Point::new(380., 695.);
                    runner.stride.blend = 1.;
                    runner.stride.run_cycle = TOUCHDOWN + 0.34;
                    for _ in 0..6 {
                        runner.update(at, at, heading(0.), None, 0.012);
                    }
                    assert!(runner.stride.braking > 0.24);
                    let boot_positions = |motion: &HeroMotion, at: Point, without_restart: bool| {
                        let gait = if without_restart {
                            WalkMotion {
                                restart: None,
                                ..motion.stride
                            }
                        } else {
                            motion.stride
                        };
                        let (skin, drawn) = rig.animate(school, 0., gait, None, 0., None);
                        if !without_restart {
                            for v in &shoes {
                                assert!(
                                    v.deform(&skin).0.y >= -0.025,
                                    "boot penetrates on re-entry"
                                );
                            }
                        }
                        let dir = motion.facing();
                        let facing = Quat::from_rotation_y(dir.x.atan2(dir.z));
                        drawn.boots.map(|b| vec3(at.x, 0., at.z) + facing * b.0)
                    };
                    let before = boot_positions(&runner, at, false);
                    let dir = heading(turn);
                    for n in 0..24 {
                        let next = Point::new(at.x + dir.x * 1.1, at.z + dir.z * 1.1);
                        runner.update(at, next, dir, None, 0.012);
                        at = next;
                        let a = boot_positions(&runner, at, false);
                        if n == 0 {
                            let raw = boot_positions(&runner, at, true);
                            let slip = (a[0].distance(before[0])).max(a[1].distance(before[1]));
                            let snap = (raw[0].distance(before[0])).max(raw[1].distance(before[1]));
                            assert!(
                                snap > 1. && slip < snap * 0.55,
                                "{school:?} turn {turn} re-entry {snap} -> {slip}"
                            );
                        }
                    }
                    assert!(runner.stride.restart.is_none());
                }
            }
        }
    }

    #[test]
    fn reentry_expires_on_second_stop_or_server_owned_action() {
        let p = Point::default();
        let q = Point::new(0., 1.5);
        let aim = Point::new(0., 1.);
        let mut m = HeroMotion::new(aim);
        m.update(p, q, aim, None, 0.02);
        assert!(m.stride.restart.is_some());
        for _ in 0..12 {
            m.update(q, q, aim, None, 0.02);
        }
        assert!(m.stride.restart.is_none());
        m.update(q, p, aim, None, 0.02);
        assert!(m.stride.restart.is_some());
        m.update(p, q, aim, Some(Effect::Art), 0.02);
        assert!(m.stride.restart.is_none());
        assert_eq!(m.facing(), aim);
        m.update(q, Point::new(175., 155.), aim, None, 0.02);
        assert!(m.stride.restart.is_none());
        assert_eq!(m.stride.blend, 0.);
    }
}

#[cfg(test)]
mod carry_tests {
    use super::super::super::weapons::{STAFF_ENDS, resting_staff_axis};
    use super::super::{Data, Effect, MODEL, Rig, SCALE, School};
    use super::*;

    #[test]
    fn loaded_arm_drives_a_single_closed_grip_and_the_last_cast_rejoins_it() {
        let rig = Rig::read(&mut Data(MODEL));
        let school = School::StoneStaff;
        let mut free_arc = (99f32, -99f32);
        let mut loaded_arc = free_arc;
        let mut lowest = 99f32;
        let mut worst = 0f32;
        for i in 0..=96 {
            let phase = i as f32 / 96.;
            let gait = WalkMotion {
                blend: 1.,
                run_cycle: phase,
                ..Default::default()
            };
            let release = Some((Effect::SecondArt, 1));
            let pose = super::super::Pose {
                at: Default::default(),
                facing: Default::default(),
                scale: 1.,
                phase: 0.,
                effect: release,
                action_subtick: 1.,
                locomotion: Some(gait),
            };
            let reset = forms::Form::for_pose(school, 0, &pose, 0.);
            let (skin, held) = rig.animate(school, 0., gait, None, 0., None);
            let (_, ready) = rig.animate(school, 0., gait, release, 1., reset);
            let (_, free) = rig.animate(School::JadeBlade, 0., gait, None, 0., None);
            let axis = resting_staff_axis(held.hand.y, held.axis);
            let id = rig.points[3] as usize;
            let palm = skin[id] * rig.bones[id].inverse.inverse();
            assert!(palm.y_axis.truncate().dot(axis) > 0.999);
            let foot = held.hand + axis * STAFF_ENDS.0;
            lowest = lowest.min(foot.y);
            assert!(held.hand.distance(palm.w_axis.truncate() * SCALE) < 0.005);
            assert!(held.hand.distance(ready.hand) < 0.005);
            worst = worst.max(ready.axis.distance(axis));
            for (hand, range) in [(&free, &mut free_arc), (&held, &mut loaded_arc)] {
                let z = hand.hand.z - hand.shoulders[1].z;
                range.0 = range.0.min(z);
                range.1 = range.1.max(z);
            }
        }
        println!(
            "Free vs loaded grip excursion {free_arc:?}, {loaded_arc:?}, clearance {lowest}, release {worst}"
        );
        assert!(worst < 0.002 && lowest > 2.);
        assert!(
            loaded_arc.1 - loaded_arc.0 > 3.
                && loaded_arc.1 - loaded_arc.0 < 0.65 * (free_arc.1 - free_arc.0)
        );
    }
}
