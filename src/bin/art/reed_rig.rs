//! Two-link limbs with planted feet, split recovery and independent gaze.
use super::*;

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn place(at: Vec3, q: Quat) -> Mat4 {
    Mat4::from_rotation_translation(q, at)
}
fn links(from: Vec3, to: Vec3, pole: Vec3, length: f32) -> [Mat4; 3] {
    let travel = to - from;
    let axis = travel.normalize_or(Vec3::NEG_Y);
    let reach = travel.length().clamp(0.1, length * 2. - 0.01);
    let bend = (pole - axis * pole.dot(axis)).normalize_or(Vec3::Z);
    let half = reach * 0.5;
    let elbow = from + axis * half + bend * (length * length - half * half).sqrt();
    let end = from + axis * reach;
    let rot = |v: Vec3| Quat::from_rotation_arc(Vec3::NEG_Y, v.normalize_or(Vec3::NEG_Y));
    [
        place(from, rot(elbow - from)),
        place(elbow, rot(end - elbow)),
        place(end, Quat::IDENTITY),
    ]
}

pub(super) fn sockets(role: RaiderRole, m: &Bones) -> ReedSockets {
    // End of the recurved edge, head of the spear and centre of the
    // lantern's glowing cage match the different local meshes in signature().
    let end = match role {
        Cutter => vec3(3.1, 21., 0.),
        Lancer => Vec3::Y * 40.,
        Sapper => Vec3::Y * 5.,
    };
    ReedSockets {
        grip: m[PROP].w_axis.truncate(),
        tip: m[PROP].transform_point3(end),
        chest: m[CHEST].transform_point3(vec3(0., 8.3, 3.7)),
        across: m[CHEST].x_axis.truncate(),
    }
}

pub(super) fn animate(
    role: RaiderRole,
    mark: Option<Telegraph>,
    recovery: Option<f32>,
    pose: &Pose,
    now: f32,
) -> (Bones, f32) {
    // Only an authoritative release starts follow-through. Cancelling a cast
    // has neither mark nor recovery and cannot leave a phantom impact pose.
    let sub = pose.action_subtick.clamp(0., 0.92);
    let (draw, release, pass) = if let Some(t) = mark {
        let remaining = t.ticks as f32 - sub;
        let time = 1. - remaining / t.initial.max(1) as f32;
        // The charge only leaves the cage in the final six server ticks.
        // The earlier movement is a loaded arm, not a released projectile.
        let (set, swing) = match role {
            Cutter => (0.50, ease((4.4 - remaining) / 4.4)),
            Lancer => (0.61, ease((4.0 - remaining) / 4.0)),
            Sapper => (0.42, ease((10. - remaining) / 4.)),
        };
        (ease(time / set), swing, 0.)
    } else if let Some(t) = recovery {
        // Cutter's server recovery ends one tick sooner than the other two.
        let t = (t + sub / 6.) * if role == Cutter { 1.2 } else { 1. };
        let linger = match role {
            Cutter => 0.33,
            Lancer => 0.29,
            Sapper => 0.12,
        };
        (1. - ease((t - linger) / (1. - linger)), 1., ease(t / 0.51))
    } else {
        (0., 0., 0.)
    };
    let gather = draw * (1. - release);
    let strike = draw * release;
    // A hit on a committed attack jars the costume but cannot turn or
    // cancel it. Once interrupted the Sapper has no active tell and folds.
    let hurt = match pose.effect {
        Some((Effect::Hurt, t)) => {
            let age = (5. - t as f32 + sub) / 5.;
            (0.68 + 0.32 * ease(age / 0.17)) * (1. - ease((age - 0.17) / 0.83)) * (1. - 0.83 * draw)
        }
        _ => 0.,
    };
    let (jolt, tip, bank, hip_kick, palm) = match role {
        Cutter => (
            -0.65,
            -0.43,
            0.32,
            vec3(-1.27, -0.57, -2.10),
            vec3(-4.33, 2.68, -3.62),
        ),
        Lancer => (
            0.21,
            -0.49,
            -0.09,
            vec3(0.26, -1.81, -2.47),
            vec3(-0.44, 3.97, -2.76),
        ),
        Sapper => (
            0.46,
            0.43,
            -0.35,
            vec3(1.89, -2.56, -1.33),
            vec3(-1.89, -0.73, -2.04),
        ),
    };
    let gait = pose.locomotion.unwrap_or_default();
    // Once the server starts the Lancer's stride or a close Sapper's retreat,
    // let the moving feet carry the weight while the upper body finishes.
    let drive = if role != Cutter && recovery.is_some() {
        1.
    } else {
        1. - draw
    };
    let walk = (gait.blend * 1.46).clamp(0., 1.) * drive;
    let cycle = (gait.cycle * 4.).fract();
    // Keep a burdened stance while the leading boot is in contact.
    // Drive arm opposition from the same distance phase; a caster retreat
    // is the reverse step, not a forward run sliding over the ground.
    let retreat = match (role, recovery) {
        (Sapper, Some(t)) => 1. - 2. * ease((1. - t) * 3.),
        _ => 1.,
    };
    let stride = retreat * walk * (TAU * cycle).cos();
    let support = walk * (TAU * cycle).sin();
    let braking = (std::f32::consts::PI * gait.braking).sin() * (1. - draw);
    let (cadence, scan) = match role {
        Cutter => (2.38, 0.82),
        Lancer => (1.78, 0.67),
        Sapper => (2.14, 1.06),
    };
    let breath = (now * cadence).sin();
    let watch = (now * scan).sin();
    let settle = (1. - walk) * (1. - draw) * (1. - hurt);
    let glance = (watch * 1.56).sin() * 0.29 * settle;

    let (idle, coil, turn, lean, travel) = match role {
        Cutter => (-0.14, -1.22, 0.32 + 1.08 * pass, 0.19, 2.34),
        Lancer => (-0.32, -0.68, 0.16, 0.14, 4.06),
        Sapper => (0.14, -0.37, 0.57, 0.10, 1.01),
    };
    let twist = 0.10 * settle * watch
        + idle * (1. - draw)
        + coil * gather
        + turn * strike
        + 0.16 * stride
        + jolt * hurt;
    let pitch = Quat::from_rotation_x;
    let yaw = Quat::from_rotation_y;
    let roll = Quat::from_rotation_z;
    let bow = lean + 0.13 * walk + 0.08 * braking + 0.23 * strike + tip * hurt - 0.14 * gather
        + 0.013 * breath;
    let spine = yaw(twist) * pitch(bow) * roll(0.055 * support + bank * hurt - 0.09 * strike);
    let hip = vec3(
        0.56 * settle * watch - 0.96 * gather + 0.79 * strike - support * 0.62,
        20.79 + 0.11 * breath
            - 1.28 * stride * stride
            - 0.68 * braking
            - 1.54 * gather
            - 2.37 * strike,
        -2.47 * gather + strike * travel,
    ) + hip_kick * hurt;
    let mut m = [Mat4::IDENTITY; BONE_COUNT];
    m[HIP] = place(hip, yaw(twist * 0.4));
    m[CHEST] = place(hip, spine);
    m[HEAD] = place(
        hip + spine * vec3(0., 15.62 + 0.17 * stride * stride, 0.64),
        yaw(twist * 0.21 + glance)
            * pitch(bow * 0.26 + 0.023 * breath - 0.17 * hurt)
            * roll(0.1 * hurt),
    );
    m[TAIL] = place(
        hip + vec3(0., 0.45, 0.),
        yaw(twist * 0.28 - stride * 0.08)
            * pitch(0.07 + 0.29 * walk + 0.2 * strike + 0.03 * breath)
            * roll(0.058 * watch + 0.09 * stride),
    );
    // The collar trails the chest rather than rotating rigidly with the
    // head. Its inertia reverses through the sweep and settles on braking.
    m[STREAMER] = place(
        hip + spine * vec3(3.55, 11.37, -2.33),
        yaw(0.51 * twist - 0.47 * gather + 0.18 * stride)
            * pitch(0.14 + 0.57 * walk + 0.45 * strike + 0.065 * watch - 0.14 * braking)
            * roll(
                0.17 + 0.21 * support + 0.43 * strike - 1.2 * bank * hurt
                    + 0.13 * (now * 3.42).sin(),
            ),
    );
    // One cycle per 31 travelled units. At double support the knees lower;
    // interpolation of displayed positions also drives the returning leg.
    for i in 0..2 {
        let s = if i == 0 { -1. } else { 1. };
        let t = (cycle + i as f32 * 0.5).fract();
        let f = ((t - 0.5) * 2.).max(0.);
        let z = if t < 0.5 {
            (0.25 - t) * 31.
        } else {
            (ease(f) - 0.5) * 15.5
        };
        let lift = (std::f32::consts::PI * f).sin().powi(2);
        let sole = vec3(
            s * (3.37 + 1.11 * (1. - walk)),
            1.49 + (2.39 + 0.62 * retreat) * lift * walk,
            z * walk * retreat + s * 3.28 * (1. - walk),
        );
        let k = LEG + i * 3;
        let pin = hip + vec3(s * 2.1, 0., 0.);
        m[k..k + 3].copy_from_slice(&links(pin, sole, vec3(s * 0.34, 0., 1.), 10.65));
        m[k + 2] = place(
            sole,
            yaw(s * (0.26 - 0.19 * walk)) * pitch((0.29 - 0.24 * f) * lift * walk * retreat),
        );
    }
    let release_pose = |a: Vec3, b: Vec3, c: Vec3| a.lerp(b.lerp(c, release), draw);
    let a = -1.79 + 1.72 * release + 1.29 * pass;
    let (hand, axis, guide) = match role {
        Cutter => (
            release_pose(
                vec3(-7.54, 1.44, 6.25 + 3. * stride),
                vec3(-14., 10.6, -3.44),
                vec3(0.31 + 10.06 * pass, 7.56 - 3.84 * pass, 13.85 - 6.20 * pass),
            ),
            vec3(-0.67, -0.59, 0.7).lerp(vec3(a.sin(), 0.42 - 0.51 * release, a.cos()), draw),
            release_pose(
                vec3(6.84, 4.13, 9.21 - 3. * stride),
                vec3(4.8, 9.46, 12.4),
                vec3(13., 5.6, -5.71),
            ),
        ),
        Lancer => (
            release_pose(
                vec3(-7.4, 2.81, 1.62 + stride),
                vec3(-9.8, 5.8, -5.07),
                vec3(-4.23, 6., 9.64 - 3.28 * pass),
            ),
            release_pose(
                vec3(0.33, 0.65, 0.71),
                vec3(0.37, 0.11, 0.94),
                vec3(0.16, 0.04 - 0.09 * pass, 1.),
            ),
            Vec3::ZERO,
        ),
        Sapper => (
            release_pose(
                vec3(-8.38, 1.5, 6.8 + 2. * stride),
                vec3(-8.41, 18.32, 4.8),
                vec3(-2.44, 9.5 - 2.7 * pass, 14.13),
            ),
            release_pose(
                vec3(-0.1, 1., 0.21),
                vec3(0., 1., -0.18),
                vec3(0., 0.58, 0.99),
            ),
            release_pose(
                vec3(6.48, 4.65, 8.31 - 2. * stride),
                vec3(4.3, 9., 10.3),
                vec3(12.61, 4.89, 1.89),
            ),
        ),
    };
    let axis =
        (axis + vec3(-0.1, 0.019 * breath + 0.37 * hurt, 0.) * (1. - draw)).normalize_or(Vec3::Y);
    // Passing through the midpoint of a straight blend would push the
    // cutter's wrist through the chest. Travel around the ribs instead.
    let arc = (4. * release * (1. - release)) * draw;
    let curve = match role {
        Cutter => vec3(-3.1, 1.8, 7.65),
        Lancer => vec3(-0.62, 0.57, 0.32),
        Sapper => vec3(-1.43, 1.93, 2.09),
    };
    let goal = hand + arc * curve + palm * hurt + Vec3::Y * (breath * 0.21);
    for i in 0..2 {
        let s = if i == 0 { -1. } else { 1. };
        let shoulder = hip + spine * vec3(s * 5.02, 10.91, 0.31);
        // Off hand slides back toward the palm during extension. Sample the
        // solved first wrist, never the unclamped animation target.
        let end = if i == 0 {
            hip + goal
        } else if role == Lancer {
            // Clamp the slide to the intersection of the shaft line and
            // the reach sphere, not just the length of the upper arm.
            let origin = m[ARM + 2].w_axis.truncate();
            let to_shoulder = shoulder - origin;
            let nearest = to_shoulder.dot(axis);
            let radius_sq = 14.04_f32.powi(2) - to_shoulder.cross(axis).length_squared();
            let half = radius_sq.max(0.).sqrt();
            let slide = (12.1 - 5.72 * strike).clamp(nearest - half, nearest + half);
            origin + axis * slide
        } else {
            hip + guide + vec3(-bank * 8., 4.18, 1.32) * hurt
        };
        let j = ARM + i * 3;
        m[j..j + 3].copy_from_slice(&links(shoulder, end, vec3(s, -1., -0.81), 7.05));
    }
    let grip = m[ARM + 2].w_axis.truncate();
    m[PROP] = place(grip, Quat::from_rotation_arc(Vec3::Y, axis));
    (m, draw * (0.71 + 0.29 * (now * 18.).sin()))
}

/// A fall is a non-targetable, local presentation after a confirmed defeat.
/// Keep the leading foot in place; the back leg yields before the torso
/// comes forward and the free hand catches the weight.
pub(super) fn fallen(role: RaiderRole, phase: f32) -> Bones {
    let (side, pace, lean) = match role {
        Cutter => (-1., 1.10, 1.22),
        Lancer => (1., 0.97, 1.04),
        Sapper => (-1., 1., 1.33),
    };
    let t = (phase * pace).min(1.);
    let shock = (std::f32::consts::PI * ease(t / 0.35)).sin();
    let buckle = ease((t - 0.055) / 0.40);
    let fold = ease((t - 0.18) / 0.42);
    let brace = ease((t - 0.29) / 0.37);
    let rest = ease((t - 0.54) / 0.22);
    let yaw = Quat::from_rotation_y;
    let tilt = Quat::from_rotation_x;
    let roll = Quat::from_rotation_z;
    let hip = vec3(
        1.70 * side * buckle,
        20.6 - 8.95 * buckle - 0.36 * rest,
        -1.37 * shock + 1.47 * buckle,
    );
    let turn = yaw(side * (0.15 + 0.23 * shock - 0.36 * fold))
        * tilt(0.14 - 0.40 * shock + (lean - 0.14) * fold + 0.08 * rest)
        * roll(side * (0.13 * shock - 0.16 * fold));
    let mut m = [Mat4::IDENTITY; BONE_COUNT];
    m[HIP] = place(hip, yaw(-side * 0.21 * fold));
    m[CHEST] = place(hip, turn);
    m[HEAD] = place(
        hip + turn * vec3(0., 15.62, 0.64),
        yaw(side * -0.23 * fold)
            * tilt(0.13 - 0.45 * shock + 1.29 * fold)
            * roll(side * 0.18 * rest),
    );
    m[TAIL] = place(
        hip + Vec3::Y * 0.45,
        yaw(-side * 0.23 * fold) * tilt(0.11 + 0.51 * buckle),
    );
    m[STREAMER] = place(
        hip + turn * vec3(3.55, 11.37, -2.33),
        yaw(-side * 0.37 * fold) * tilt(0.2 + 0.63 * fold) * roll(0.32 + 0.16 * shock),
    );
    let shaft = match role {
        Cutter => vec3(-0.76, -0.32, 0.67).lerp(vec3(-0.54, -0.065, 0.84), brace),
        Lancer => vec3(0.33, 0.65, 0.71).lerp(vec3(0.9, -0.05, 0.44), brace),
        Sapper => vec3(-0.1, 1., 0.21).lerp(vec3(-0.79, 0.24, 0.46), brace),
    }
    .normalize_or(Vec3::Y);
    for i in 0..2 {
        let s = if i == 0 { -1. } else { 1. };
        let sole = vec3(
            s * 4.48,
            1.49,
            s * 3.28 - if i == 0 { 2.4 * buckle } else { 0. },
        );
        let k = LEG + i * 3;
        let pin = hip + vec3(s * 2.1, 0., 0.);
        m[k..k + 3].copy_from_slice(&links(pin, sole, vec3(s * 0.34, 0., 1.), 10.65));
        m[k + 2] = place(sole, yaw(s * 0.26));
        let shoulder = hip + turn * vec3(s * 5.02, 10.91, 0.31);
        let start = hip + vec3(7.8 * s, 1.9 + 3. * shock, 5. - 0.92 * shock);
        let catch = vec3(7.2 * s, if i == 0 { 4.9 } else { 2. }, 13.8 + 3.9 * s);
        let palm = start.lerp(catch, brace);
        let j = ARM + i * 3;
        m[j..j + 3].copy_from_slice(&links(shoulder, palm, vec3(s, -1., -0.71), 7.05));
    }
    m[PROP] = place(
        m[ARM + 2].w_axis.truncate(),
        Quat::from_rotation_arc(Vec3::Y, shaft),
    );
    m
}

#[cfg(test)]
mod fall_tests {
    use super::*;

    #[test]
    fn contact_pose_keeps_one_boot_planted_and_the_prop_attached_for_all_roles() {
        for role in ROLES {
            let y = |t| fallen(role, t)[HEAD].w_axis.y;
            assert!(y(0.78) < y(0.) - 12.);
            let planted = fallen(role, 0.)[LEG + 5].w_axis;
            for i in 0..=60 {
                let pose = fallen(role, i as f32 / 60.);
                assert!(pose.iter().all(|b| b.is_finite()));
                assert_eq!(pose[PROP].w_axis, pose[ARM + 2].w_axis);
                assert_eq!(pose[LEG + 5].w_axis, planted);
                for j in [LEG, LEG + 3, ARM, ARM + 3] {
                    let length = if j < ARM { 10.65 } else { 7.05 };
                    let joint = pose[j].transform_point3(Vec3::NEG_Y * length);
                    assert!(joint.distance(pose[j + 1].w_axis.truncate()) < 0.001);
                }
            }
        }
    }
}

#[cfg(test)]
mod live_contact_tests {
    use super::*;
    use lantern_vale::world::{AttackKind, Point};

    #[test]
    fn each_release_reaches_forward_and_recoils_from_its_own_anchors() {
        for (role, initial, reach, length) in [
            (Cutter, 11, 29., 21.2276),
            (Lancer, 16, 47., 40.),
            (Sapper, 19, 14., 5.),
        ] {
            let mut p = Pose {
                at: Point::new(0., 0.),
                facing: Point::new(0., 1.),
                scale: 1.,
                phase: 0.,
                locomotion: None,
                effect: None,
                action_subtick: 0.,
            };
            let mark = Telegraph {
                kind: AttackKind::RaiderSwing,
                at: p.at,
                radius: 35.,
                initial,
                ticks: if role == Sapper { 8 } else { 2 },
                direction: None,
            };
            let pose = |p: &Pose, mark, release| animate(role, mark, release, p, 0.).0;
            let wind = sockets(role, &pose(&p, Some(mark), None));
            p.action_subtick = 0.55;
            let next = sockets(role, &pose(&p, Some(mark), None));
            assert!(wind.tip.distance(next.tip) > 0.5, "{role:?}");
            p.action_subtick = 0.;
            let hit = sockets(role, &pose(&p, None, Some(0.)));
            assert!(hit.tip.z > reach, "{role:?} {:?}", hit.tip);
            assert!((hit.grip.distance(hit.tip) - length).abs() < 0.01);
            let idle = pose(&p, None, None);
            p.effect = Some((Effect::Hurt, 4));
            let hurt = pose(&p, None, None);
            let delta = hurt[HIP].w_axis - idle[HIP].w_axis;
            assert!(match role {
                Cutter => delta.x < -1.,
                Lancer => delta.z < -2.,
                Sapper => delta.y < -2.,
            });
            for index in [LEG + 2, LEG + 5] {
                assert_eq!(hurt[index].w_axis, idle[index].w_axis);
            }
        }
    }
}
