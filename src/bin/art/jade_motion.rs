//! The Jade Blade score. Keys are in local body units (24 per metre);
//! X points towards the empty hand, Z towards the opponent. No root motion,
//! clock or damage events live here. The strike is already live at tick 0.
use super::score::{Grip, Key, interpolate, k};
use super::{Effect, Form, smooth_range};
use macroquad::prelude::*;
// Half-open catches join exactly. The next stroke can start on the very
// next snapshot, without teleporting the hand to the hip between hits.
const LOW: Key = k(
    0.,
    [1.7, -2.5, 1.],
    [9., 39., -5., 14.],
    [4., 24., 10.],
    [10., 30., -4.],
    [57., -16., 52.],
);
const HIGH: Key = k(
    0.,
    [-0.9, -1.6, 0.],
    [-6., -9., 8., -8.],
    [-5., 40., 6.],
    [7., 34., 8.],
    [-16., 53., 4.],
);
const GATHER: Key = k(
    1.,
    [0., -0.8, 0.],
    [6., 20., -4., 7.],
    [2., 24., 6.],
    [7., 25., 4.],
    [132., -35., 41.],
);

#[rustfmt::skip]
const OPEN: &[Key] = &[
    k(0., [-2.,-2.1,0.8],[8.,-12.,10.,-11.],[-12.,34.,7.],[10.,30.,7.],[-55.,18.,-20.]),
    k(0.11,[-0.7,-3.4,2.3],[13.,14.,5.,9.],[-6.,31.,14.],[13.,31.,0.],[-22.,10.,-14.]),
    k(0.205,[0.6,-4.4,3.7],[20.,32.,1.,21.],[0.,28.,18.],[14.,31.,-4.],[-2.,1.,19.]),
    k(0.285,[1.,-4.7,3.7],[22.,38.,-3.,25.],[1.,27.,18.],[14.,30.,-5.],[3.,-3.,28.]),
    // The elbow yields before the blade exits the body line. The
    // empty hand opens back as the shoulders turn through the stop.
    k(0.35,[1.6,-4.4,3.1],[18.,49.,-7.,30.],[5.,26.,15.],[12.,27.,-8.],[26.,-9.,47.]),
    k(0.515,[3.2,-3.6,1.1],[12.,73.,-16.,34.],[12.,20.,6.],[5.,24.,-12.],[94.,-26.,81.]),
    k(0.68,[2.,-2.1,0.6],[6.,54.,-9.,17.],[7.,22.,8.],[9.,29.,-6.],[71.,-19.,62.]),
    Key {at:1.,..LOW},
];

#[rustfmt::skip]
const RETURN: &[Key] = &[
    LOW,
    k(0.11,[0.8,-4.1,1.7],[15.,31.,-4.,4.],[6.,21.,13.],[11.,28.,-6.],[62.,-21.,45.]),
    // The return is an ascending diagonal. The hips reverse before
    // the shoulders. Keep the grip through the two contact samples.
    k(0.24,[-1.25,-3.8,3.3],[15.,17.,3.,-9.],[-0.8,26.,18.],[13.,25.,0.],[9.,-11.,21.]),
    k(0.302,[-1.91,-3.,3.1],[10.,5.,9.,-16.],[-2.,30.,18.],[14.,26.,3.],[2.,1.,-3.]),
    k(0.387,[-2.5,-2.,2.4],[4.,-13.,14.,-21.],[-8.,34.,14.],[11.,28.,7.],[-32.,15.,-27.]),
    k(0.52,[-2.8,-1.8,1.],[1.,-25.,15.,-20.],[-15.,36.,4.],[7.,30.,10.],[-73.,27.,-54.]),
    k(0.75,[-1.7,-1.3,0.],[-5.,-25.,10.,-12.],[-10.,39.,3.],[5.,33.,9.],[-52.,50.,-26.]),
    Key {at:1.,..HIGH},
];

#[rustfmt::skip]
const CLOSE: &[Key] = &[
    HIGH,
    k(0.10,[-0.4,-1.6,1.],[1.,12.,7.,10.],[-2.,41.,8.],[8.,36.,7.],[-7.,65.,2.]),
    // A late vertical finish. Let the torso bow into the grounded boot
    // after contact rather than dragging a straight wrist underground.
    k(0.181,[0.,-2.6,2.7],[12.,21.,9.,18.],[-2.,36.,16.],[11.,33.,1.],[-2.,34.,8.]),
    k(0.265,[0.1,-5.4,4.7],[24.,31.,4.,21.],[-1.,29.,21.],[13.,29.,-4.],[1.,2.,9.]),
    k(0.335,[0.6,-6.1,4.9],[29.,35.,-3.,24.],[0.,25.,20.],[10.,26.,-9.],[3.,-9.,13.]),
    k(0.49,[1.,-6.7,3.9],[31.,38.,-7.,22.],[1.,18.,16.],[7.,24.,-11.],[5.,-33.,21.]),
    k(0.64,[1.3,-4.7,2.1],[20.,30.,-7.,12.],[2.,18.,12.],[8.,25.,-6.],[19.,-32.,23.]),
    k(0.81,[0.8,-2.8,1.1],[12.,25.,-5.,8.],[2.,22.,9.],[8.,24.,0.],[62.,-27.,39.]),
    GATHER,
];

#[rustfmt::skip]
const MISS: &[Key] = &[
    k(0.,[-1.4,-1.4,0.],[4.,-15.,8.,-8.],[-11.,31.,6.],[8.,32.,6.],[-49.,15.,-22.]),
    k(0.25,[0.,-2.5,1.5],[15.,24.,4.,13.],[-1.,29.,13.],[11.,29.,-1.],[-4.,2.,0.]),
    k(0.52,[1.6,-2.2,1.2],[12.,45.,-6.,16.],[6.,25.,8.],[9.,28.,-5.],[64.,-17.,38.]),
    k(0.74,[0.7,-1.8,0.8],[8.,35.,-4.,11.],[3.,25.,7.],[8.,27.,-1.],[77.,-26.,42.]),
    GATHER,
];

#[rustfmt::skip]
const CRESCENT: &[Key] = &[
    k(0.,[-2.3,-4.4,0.4],[16.,-28.,13.,-20.],[-14.,20.,4.],[6.,35.,8.],[-82.,-16.,-54.]),
    k(0.09,[-1.7,-5.4,1.4],[20.,-10.,17.,0.],[-12.,20.,12.],[12.,36.,4.],[-58.,-18.,-41.]),
    k(0.215,[0.4,-4.4,3.5],[17.,26.,4.,23.],[-1.,26.,18.],[14.,29.,-6.],[-4.,0.,4.]),
    k(0.30,[1.2,-3.9,3.6],[15.,38.,-2.,28.],[2.,28.,18.],[13.,27.,-8.],[4.,5.,18.]),
    // The rising art has its own climbing exit, not the low J finish.
    k(0.391,[2.2,-2.8,2.8],[9.,60.,-11.,35.],[9.,33.,14.],[8.,24.,-10.],[36.,19.,48.]),
    k(0.526,[3.1,-1.1,0.6],[-2.,76.,-17.,37.],[11.,40.,8.],[5.,23.,-12.],[88.,39.,89.]),
    k(0.64,[2.4,-0.7,-0.7],[-5.,69.,-16.,21.],[10.,40.,5.],[5.,25.,-7.],[104.,43.,102.]),
    k(0.82,[1.4,-1.4,0.],[4.,50.,-8.,15.],[8.,33.,6.],[7.,26.,-4.],[114.,11.,73.]),
    GATHER,
];

#[rustfmt::skip]
const FLASH: &[Key] = &[
    // The landing already happened. Chamber straight into the contact
    // window, bottom out under it, then draw the wrist back on a higher
    // plane. The counter hand takes the load before the blade turns home.
    k(0.,  [-2.5,-2.7,1.6],[10.,-6.,12.,1.],[-9.,23.,9.],[10.,35.,9.],[-14.,17.,-53.]),
    k(0.08,[-2.,-4.,3.9],[19.,21.,10.,16.],[-5.,26.,17.],[14.,34.,2.],[-6.,7.,-31.]),
    k(0.16,[-1.3,-5.8,5.7],[27.,43.,6.,27.],[-1.,28.,24.],[10.,30.,-10.],[1.,2.,-14.]),
    k(0.25,[-0.6,-6.1,5.5],[29.,48.,2.,28.],[0.,27.,24.],[7.,28.,-12.],[0.,0.,-7.]),
    k(0.37,[0.5,-5.4,4.4],[22.,42.,-6.,19.],[-1.,26.,20.],[10.,24.,-9.],[-3.,-2.,13.]),
    k(0.51,[1.2,-2.6,0.7],[5.,18.,-10.,0.],[-9.,27.,9.],[14.,27.,4.],[-29.,11.,31.]),
    k(0.63,[-0.5,-1.5,-1.4],[-6.,-5.,4.,-9.],[-12.,32.,5.],[8.,34.,11.],[-42.,44.,12.]),
    k(0.76,[-1.,-1.9,0.],[1.,9.,8.,6.],[-6.,31.,11.],[11.,33.,7.],[18.,34.,6.]),
    k(0.88,[0.4,-1.5,0.6],[9.,29.,-1.,11.],[3.,26.,10.],[8.,30.,1.],[84.,-9.,38.]),
    GATHER,
];

#[rustfmt::skip]
const BRACE: &[Key] = &[
    k(0.,[-0.3,-1.5,0.],[8.,12.,-4.,7.],[-7.,23.,7.],[5.,28.,8.],[41.,37.,23.]),
    // Gather from the hips, bring the edge up across the exposed
    // shoulder, then tuck the empty hand as contact weight settles.
    k(0.11,[-1.2,-2.9,0.8],[8.,19.,7.,16.],[-8.,26.,11.],[8.,31.,11.],[37.,46.,26.]),
    k(0.225,[-2.1,-4.1,0.4],[15.,38.,12.,21.],[-6.,29.,14.],[5.,34.,8.],[57.,42.,49.]),
    k(0.42,[-1.6,-5.4,-2.1],[18.,33.,9.,14.],[-5.,26.,10.],[3.,30.,7.],[61.,35.,53.]),
    k(0.695,[-1.5,-3.8,-0.4],[11.,30.,7.,12.],[-6.,28.,12.],[5.,32.,8.],[50.,44.,38.]),
    k(0.84,[-0.6,-2.,0.],[10.,27.,2.,11.],[-3.,24.,10.],[7.,29.,7.],[58.,31.,41.]),
    GATHER,
];

#[rustfmt::skip]
const REDIRECT: &[Key] = &[
    k(0.,[-1.4,-3.7,-0.9],[13.,29.,7.,14.],[-6.,25.,11.],[5.,32.,8.],[52.,41.,40.]),
    // A short yield on the rear hip, then a rising lateral redirection.
    k(0.128,[-2.7,-5.7,-2.7],[18.,9.,14.,-8.],[-9.,27.,10.],[6.,30.,10.],[22.,56.,11.]),
    k(0.258,[-0.9,-4.5,0.6],[13.,24.,7.,18.],[-4.,31.,15.],[10.,29.,4.],[8.,39.,10.]),
    k(0.35,[0.6,-3.3,2.6],[12.,45.,1.,25.],[2.,35.,16.],[12.,26.,-4.],[32.,20.,33.]),
    k(0.51,[2.4,-2.2,1.8],[5.,65.,-10.,25.],[10.,36.,8.],[8.,23.,-10.],[84.,14.,76.]),
    k(0.73,[1.1,-1.9,0.3],[6.,39.,-8.,15.],[5.,29.,8.],[9.,24.,-4.],[83.,3.,64.]),
    GATHER,
];

pub(super) fn sample(effect: Effect, combo: u8, phase: f32) -> Option<Form> {
    let (keys, release) = match effect {
        Effect::Strike => (
            match combo {
                1 => OPEN,
                2 => RETURN,
                3 => CLOSE,
                _ => MISS,
            },
            0.69,
        ),
        Effect::Art => (CRESCENT, 0.74),
        Effect::SecondArt => (FLASH, 0.78),
        Effect::Guard => (BRACE, 0.81),
        Effect::Parry => (REDIRECT, 0.72),
        _ => return None,
    };
    let [
        x,
        y,
        z,
        pitch,
        yaw,
        bank,
        hips,
        rx,
        ry,
        rz,
        lx,
        ly,
        lz,
        u,
        v,
        w,
    ] = interpolate(keys, phase);
    let turn = Quat::from_rotation_y(u.to_radians())
        * Quat::from_rotation_x((90. - v).to_radians())
        * Quat::from_rotation_y(w.to_radians());
    Some(Form {
        strike: if effect == Effect::Strike { combo } else { 0 },
        centre: vec3(x, y, z),
        turn: vec3(pitch.to_radians(), yaw.to_radians(), bank.to_radians()),
        pelvis: vec3(-0.011 * y, hips.to_radians(), -0.037 * x),
        casting: vec3(rx, ry, rz),
        free: vec3(lx, ly, lz),
        axis: (turn * Vec3::Y).normalize_or(Vec3::Z),
        reach: 1. - smooth_range(release, 1., phase),
        gesture: None,
        grip: Some(Grip::blade(turn, smooth_range(0.81, 1., phase))),
    })
}

#[cfg(test)]
mod tests {
    use super::super::super::{Data, MODEL};
    use super::super::{Pose, Rig, SCALE, School};
    use super::*;
    use lantern_vale::world::Point;

    fn live(combo: u8, effect: Option<(Effect, u8)>, part: f32) -> Option<Form> {
        let pose = Pose {
            at: Point::default(),
            facing: Point::new(0., 1.),
            scale: 1.,
            phase: 0.,
            locomotion: None,
            action_subtick: part,
            effect,
        };
        Form::for_pose(School::JadeBlade, combo, &pose, 0.)
    }

    #[test]
    fn no_overshoot_between_authored_keys() {
        for track in [OPEN, RETURN, CLOSE, MISS, CRESCENT, FLASH, BRACE, REDIRECT] {
            assert_eq!(track[0].at, 0.);
            assert_eq!(track.last().unwrap().at, 1.);
            for pair in track.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                assert!(a.at < b.at);
                for i in 0..=64 {
                    let t = a.at + (b.at - a.at) * i as f32 / 64.;
                    for (channel, value) in interpolate(track, t).into_iter().enumerate() {
                        let (u, v) = (a.channels[channel], b.channels[channel]);
                        assert!(value >= u.min(v) - 0.001 && value <= u.max(v) + 0.001);
                    }
                }
            }
        }
    }

    #[test]
    fn linked_live_strikes_join_at_the_same_grip_and_body_pose() {
        let rig = Rig::read(&mut Data(MODEL));
        for combo in [1, 2] {
            let prev = live(combo, Some((Effect::Strike, 1)), 1.);
            let rest = live(combo, None, 0.);
            let next = live(combo + 1, Some((Effect::Strike, 8)), 0.);
            let render =
                |pose| rig.animate(School::JadeBlade, 0., Default::default(), None, 0., pose);
            let (skin, a) = render(prev);
            for key in [rest, next] {
                let (target, b) = render(key);
                assert_eq!(b.stow, 0.);
                assert!(a.hand.distance(b.hand) < 0.005);
                assert!(a.axis.distance(b.axis) < 0.001);
                for (m, n) in skin.iter().zip(target) {
                    assert!(m.abs_diff_eq(n, 0.001));
                }
            }
        }
        assert!(live(0, None, 0.).is_none());
        assert!(live(3, None, 0.).is_none());
        for combo in [0, 3] {
            let done = live(combo, Some((Effect::Strike, 1)), 1.).unwrap();
            assert_eq!(done.reach, 0.);
            assert_eq!(done.grips(), (0., 1.));
        }
    }

    #[test]
    fn active_grip_and_digit_pose_follow_the_solved_hand_without_boot_slip() {
        let rig = Rig::read(&mut Data(MODEL));
        let (idle, _) = rig.animate(School::JadeBlade, 0., Default::default(), None, 0., None);
        let socket = rig.points[3] as usize;
        let wrist = rig.bones[socket].parent.unwrap();
        assert!((wrist + 1..wrist + 21).all(|id| rig.bones[id].parent.unwrap() >= wrist));
        for (effect, combo, ticks) in [
            (Effect::Strike, 0, 8),
            (Effect::Strike, 1, 8),
            (Effect::Strike, 2, 8),
            (Effect::Strike, 3, 8),
            (Effect::Guard, 0, 8),
            (Effect::Parry, 0, 8),
            (Effect::Art, 0, 8),
            (Effect::SecondArt, 0, 12),
        ] {
            let mut lowest = f32::INFINITY;
            let mut highest = f32::NEG_INFINITY;
            let mut right = f32::NEG_INFINITY;
            let mut left = f32::INFINITY;
            for i in 0..ticks * 8 {
                let fx = Some((effect, ticks - i / 8));
                let part = f32::from(i % 8) / 8.;
                let form = live(combo, fx, part).unwrap();
                let (skin, m) = rig.animate(
                    School::JadeBlade,
                    0.,
                    Default::default(),
                    fx,
                    part,
                    Some(form),
                );
                for foot in [8, 9] {
                    let bone = rig.points[foot] as usize;
                    let origin = rig.bones[bone].inverse.inverse().w_axis.truncate();
                    let displacement = skin[bone]
                        .transform_point3(origin)
                        .distance(idle[bone].transform_point3(origin))
                        * SCALE;
                    if foot == 8 || matches!(effect, Effect::Guard | Effect::Parry) {
                        assert!(displacement < 0.04);
                        assert!(m.boots[foot - 8].1 < 0.03);
                    } else {
                        assert!(displacement < 8.65);
                    }
                }
                if form.reach < 0.99 {
                    continue;
                }
                let world = |i: usize| skin[i] * rig.bones[i].inverse.inverse();
                let hand_axis = world(socket).y_axis.truncate();
                assert!(hand_axis.dot(m.axis) > 0.999);
                let finger = wrist + 6;
                let parent = rig.bones[finger].parent.unwrap();
                let curling =
                    Quat::from_mat4(&world(parent)).inverse() * Quat::from_mat4(&world(finger));
                assert!(curling.dot(rig.clips[2].keys[0].rotation[finger]).abs() > 0.999);
                let tip = m.hand + m.axis * 25.;
                lowest = lowest.min(tip.y);
                highest = highest.max(tip.y);
                right = right.max(tip.x);
                left = left.min(tip.x);
            }
            assert!(lowest > 0., "underground tip: {effect:?} {combo} {lowest}");
            match (effect, combo) {
                (Effect::Strike, 1 | 2) | (Effect::Art, _) => assert!(right - left > 42.),
                (Effect::Strike, 3) => assert!(highest - lowest > 42.),
                _ => {}
            }
        }
    }
}
