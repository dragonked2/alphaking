//! Evasion and stagger happen on the eight *existing* display keys. The
//! server has already moved the actor or resolved damage. These curves are
//! local posture only: no additional translation, armour or input lock.
use super::score::{Grip, Key, interpolate};
use super::{Effect, Form, School, foot_path, smooth_range, sole};
use macroquad::prelude::*;

type Beat = Key<17>;
// Pelvis offset, ribs and hip yaw, right/left hand targets, grip channels.
const fn k(
    at: f32,
    [x, y, z]: [f32; 3],
    [p, h, b, q]: [f32; 4],
    [rx, ry, rz]: [f32; 3],
    [lx, ly, lz]: [f32; 3],
    [a, c, d, f]: [f32; 4],
) -> Beat {
    Key {
        at,
        channels: [x, y, z, p, h, b, q, rx, ry, rz, lx, ly, lz, a, c, d, f],
    }
}

// The hand leads. The tucked edge travels behind the shoulder, then comes
// forwards as the rear foot swings. No implied second strike.
#[rustfmt::skip]
const SLIP: &[Beat] = &[
    k(0.,   [ 0.4,-2.9, 2.9],[22.,-14.,  7.,-10.],[-12.,25., 1.],[ 7.,32.,15.],[-119.,-16., -56.,0.]),
    k(0.17, [ 1.7,-4.8, 4.1],[31.,-28., 14.,-19.],[-15.,20.,-1.],[ 3.,29.,18.],[-139., -8., -80.,0.]),
    k(0.35, [ 2.3,-6.5, 3.2],[37.,-21., 12.,-14.],[-16.,16., 3.],[ 6.,22.,17.],[-108.,-20., -61.,0.]),
    k(0.55, [ 1.2,-4.1, 1.3],[25.,  6.,  3.,  5.],[-11.,21.,11.],[12.,25., 8.],[ -55.,-16., -27.,0.]),
    k(0.74, [-0.8,-1.9, 0.3],[ 9., 19., -5., 10.],[ -6.,26.,11.],[11.,26., 2.],[ -19.,  7.,   6.,0.]),
    k(1.,   [ 0., -0.4, 0. ],[ 2.,  6.,  0.,  3.],[ -5.,23., 4.],[ 8.,24., 1.],[ -12.,-12.,  18.,0.]),
];

// Mist slips side-on, folded fan at the hip. The paper opens for balance
// on the late turn; the free hand checks the momentum in opposition.
#[rustfmt::skip]
const TURN: &[Beat] = &[
    k(0.,   [ 0.8,-1.1, 1.6],[ 9., 19., -8., 14.],[ -7.,25.,11.],[13.,24.,-2.],[ -5., 24., -2.,0.15]),
    k(0.19, [-1.3,-2.2, 2.9],[18., 48.,-17., 28.],[  1.,24.,15.],[14.,31.,-6.],[ 19., 10., 12.,0.32]),
    k(0.35, [ 0.7,-4.1, 2.4],[24., 61.,-13., 31.],[  5.,21.,11.],[10.,37.,-7.],[ 49., 30., 46.,0.82]),
    k(0.56, [ 2.4,-3.2, 1.1],[15., 32.,  2., 13.],[ -2.,30.,14.],[15.,32., 1.],[ -8., 57.,-15.,1.  ]),
    k(0.8,  [ 0.9,-1.3, 0. ],[ 6., -9.,  6., -5.],[-14.,30., 7.],[ 9.,27.,10.],[-64., 18.,-38.,0.43]),
    k(1.,   [ 0., -0.2, 0. ],[ 2.,  0.,  0.,  0.],[ -7.,21., 3.],[ 7.,22., 3.],[-72.,-52.,-26.,0.  ]),
];

// Palm centres define the shaft. Catch horizontally, then put the lower
// cap down just outside the supporting boot before the final release.
#[rustfmt::skip]
const HAUL: &[Beat] = &[
    k(0.,   [ 0.3,-2.1, 1.2],[16.,-14., 7.,-10.],[-10.,27., 4.],[ 2.,29.,12.],[22.,-17.,0.,0.]),
    k(0.17, [ 1.2,-4.3, 2.9],[24., -6., 6., -2.],[ -9.,24.,10.],[ 5.,24.,14.],[17.,-12.,0.,0.]),
    k(0.34, [ 1.9,-6.1, 2.3],[27., 19.,-4.,  9.],[ -6.,21.,13.],[ 7.,26.,10.],[13.,-18.,0.,0.]),
    k(0.54, [ 0.5,-5.1, 1.2],[18., 11.,-2.,  5.],[ -5.,19.98,9.],[ -5.,32., 9.],[10.,-15.,0.,0.]),
    k(0.66, [-1.1,-3.5, 0.3],[12.,  4., 3.,  2.],[ -5.,19.98,9.],[ -5.,33., 9.],[12.,-14.,0.,0.]),
    k(1.,   [ 0., -0.4, 0. ],[ 2.,  4., 0.,  2.],[ -6.,22., 6.],[ -3.,32., 5.],[10.,-12.,0.,0.]),
];

// No hit normal exists on a Hero. Read the confirmed *loss of balance*,
// not an invented impact direction. The shoulders recover after the hips.
#[rustfmt::skip]
const CHECK: &[Beat] = &[
    k(0.,   [ 0., -1.2,-0.7],[ -6.,  5., -3.,  1.],[ -8.,25.,10.],[10.,30., 9.],[-25., 14., -9.,0.56]),
    k(0.17, [-1.6,-2.2,-2.8],[-19.,-20., 14., -8.],[-15.,29., 3.],[12.,36., 8.],[-77., 36.,-42.,0.78]),
    k(0.39, [-1.9,-4.9,-1.6],[  8.,-32., 12.,-16.],[-13.,21., 3.],[ 5.,30.,12.],[-96., -6.,-65.,0.33]),
    k(0.56, [-0.7,-4.2,-0.2],[ 23.,-11.,  5., -7.],[ -9.,19., 9.],[ 2.,24., 9.],[-54.,-15.,-36.,0.15]),
    k(0.8,  [ 0.4,-1.4, 0.4],[ 10.,  9., -4.,  6.],[ -6.,24., 8.],[ 7.,25., 7.],[-16.,  5., -9.,0.11]),
    k(1.,   [ 0., -0.3, 0. ],[  2.,  2.,  0.,  0.],[ -6.,22., 6.],[ 7.,23., 4.],[-25.,-10.,-18.,0.  ]),
];

// The lighter Archer gives ground with the shoulder turning away. The
// front hand stays high instead of borrowing the blade's dropped wrist.
#[rustfmt::skip]
const ARCHER_RECOIL: &[Beat] = &[
    k(0.,   [ 0., -0.6,-0.4],[ -4.,  8., -4.,  2.],[-8.,27.,10.],[10.,29., 9.],[-18., 20.,  -7.,0.35]),
    k(0.17, [ 0.8,-2.1,-2.6],[-15., 24.,-18.,  9.],[-6.,32., 6.],[15.,35., 4.],[ 24., 30.,  17.,0.39]),
    k(0.39, [ 1.5,-3.7,-1.2],[ 11., 36.,-13., 17.],[-2.,27.,10.],[13.,30., 2.],[ 38., 18.,  21.,0.31]),
    k(0.56, [ 1.2,-2.8, 0.1],[ 20., 17.,  3.,  9.],[-4.,26.,12.],[ 9.,27., 9.],[ 13., 27.,  12.,0.18]),
    k(0.80, [ 0.3,-1.2, 0.2],[  9., -5.,  4., -4.],[-7.,25.,10.],[ 8.,25., 7.],[-16., 19.,   2.,0.08]),
    k(1.,   [ 0., -0.3, 0. ],[  2.,  2.,  0.,  0.],[-6.,22., 6.],[ 7.,23., 4.],[-25.,-10., -18.,0.  ]),
];

// Magic braces the staff close to the ribs and releases the upper hand
// only after the catch. A grounded recovery, not a damage or block event.
#[rustfmt::skip]
const STAFF_RECOIL: &[Beat] = &[
    k(0.,   [ 0., -0.8,-0.4],[ -3., -4.,  2., -2.],[-7.,24.,9.],[ 0.,35.,11.],[14.,-13.,0.,0.]),
    k(0.17, [-0.7,-2.7,-1.8],[-11., -9.,  7., -5.],[-7.,24.,6.],[ 1.,34., 9.],[16.,-15.,0.,0.]),
    k(0.39, [-1.2,-4.8,-1.3],[ 19., -7., 10., -4.],[-5.,22.,7.],[ 3.,32., 8.],[18.,-17.,0.,0.]),
    k(0.56, [-0.4,-4.0,-0.1],[ 27.,  3.,  3.,  4.],[-5.,21.,8.],[ 0.,32., 9.],[15.,-16.,0.,0.]),
    k(0.80, [ 0.4,-1.5, 0.3],[ 11.,  7., -4.,  4.],[-6.,22.,7.],[-2.,34., 8.],[13.,-15.,0.,0.]),
    k(1.,   [ 0., -0.3, 0. ],[  2.,  2.,  0.,  0.],[-6.,22.,6.],[-3.,33., 7.],[12.,-14.,0.,0.]),
];

pub(super) fn sample(school: School, combo: u8, effect: Effect, t: f32) -> Form {
    let hurt = effect == Effect::Hurt;
    let keys = match (hurt, school) {
        (true, School::JadeBlade) => CHECK,
        (true, School::MistFan) => ARCHER_RECOIL,
        (true, School::StoneStaff) => STAFF_RECOIL,
        (_, School::JadeBlade) => SLIP,
        (_, School::MistFan) => TURN,
        (_, School::StoneStaff) => HAUL,
    };
    let [x, y, z, p, h, b, hips, rx, ry, rz, lx, ly, lz, a, c, d, f] = interpolate(keys, t);
    let casting = vec3(rx, ry, rz);
    let free = vec3(lx, ly, lz);
    let pose = Quat::from_rotation_y(a.to_radians())
        * Quat::from_rotation_x((90. - c).to_radians())
        * Quat::from_rotation_y(d.to_radians());
    let linked = !hurt && matches!(combo, 1 | 2);
    let gather = smooth_range(0.68, 1., t);
    let grip = match school {
        School::JadeBlade => Grip::blade(
            pose,
            if linked {
                0.
            } else {
                smooth_range(0.77, 1., t)
            },
        ),
        School::MistFan => {
            let folded = Quat::from_rotation_arc(Vec3::Y, vec3(0.16, -0.91, -0.38).normalize());
            Grip::fan(
                if linked {
                    pose
                } else {
                    pose.slerp(folded, gather)
                },
                f,
            )
        }
        School::StoneStaff => {
            let roll = vec2(a, c);
            Grip::staff((free - casting).normalize_or(Vec3::Y), roll)
        }
    };
    let weight = if hurt && school == School::StoneStaff {
        0.74
    } else {
        1.
    };
    let mut form = Form {
        strike: 0,
        centre: vec3(x, y, z) * weight,
        turn: vec3(p.to_radians(), h.to_radians(), b.to_radians()) * weight,
        pelvis: vec3(-0.011 * y, hips.to_radians(), -0.039 * x) * weight,
        casting,
        free,
        axis: grip.direction(),
        reach: if linked { 1. } else { 1. - gather },
        gesture: None,
        grip: Some(grip),
    };
    if linked && gather > 0. {
        // Dash is allowed mid-chain. Rejoin the actual first/second
        // ending hold rather than sheathing for one frame between links.
        let hold = Form::sample_at(school, combo, Some((Effect::Strike, 1)), 1.)
            .unwrap()
            .link();
        if gather >= 1. {
            return hold;
        }
        form.centre = form.centre.lerp(hold.centre, gather);
        form.turn = form.turn.lerp(hold.turn, gather);
        form.pelvis = form.pelvis.lerp(hold.pelvis, gather);
        form.casting = form.casting.lerp(hold.casting, gather);
        form.free = form.free.lerp(hold.free, gather);
        let grip = grip.link_to(hold.grip.unwrap(), gather);
        form.grip = Some(grip);
        form.axis = grip.direction();
    }
    form
}

/// One support foot and one airborne boot, then a smooth hand-off to the
/// distance-driven gait. We don't infer the start point of a clipped dash.
pub(super) fn catch_step(
    leg: usize,
    action: Option<(Effect, u8)>,
    sub: f32,
    travelling: f32,
    support: (Vec3, Quat),
    school: Option<School>,
) -> (Vec3, Quat) {
    let Some((effect @ (Effect::Dash | Effect::Hurt), ticks)) = action else {
        return support;
    };
    if ticks == 0 {
        return support;
    }
    let t = (8_u8.saturating_sub(ticks) as f32
        + if sub.is_finite() {
            sub.clamp(0., 1.)
        } else {
            0.
        })
        / 8.;
    // A held movement key means pursuit, not a stop. Retain the
    // running sole path while the upper body commits to its key.
    let release = smooth_range(0.64, 0.97, t).max(smooth_range(0.28, 0.92, travelling));
    if release >= 1. {
        return support;
    }
    let side = if leg == 0 { 1. } else { -1. };
    let (mut p, _) = foot_path(0., side, 0.);
    let mut outward_yaw = side * 0.075;
    let (lift, roll) = if leg == 0 {
        (0., 0.)
    } else if effect == Effect::Dash {
        // A long blade slip, an oblique fan step, and a short staff
        // catch share the same right anchor and authoritative travel.
        // The left boot's contact is held briefly after it settles.
        let (time, rear, width, rise, arc, toe) = match school {
            Some(School::MistFan) => (0.54, 5.9, 4.15, 2.65, 2.40, 0.52),
            Some(School::StoneStaff) => (0.32, 7.3, 0.61, 1.95, 0.72, 0.81),
            _ => (0.42, 10.4, 1.30, 3.80, 2.80, 0.89),
        };
        let drive = smooth_range(0., time, t);
        let landing = smooth_range(time, time + 0.085, t);
        let air = 4. * drive * (1. - drive);
        p.z -= rear * (1. - drive);
        p.x -= width * (1. - drive)
            + if school == Some(School::MistFan) {
                1.36 * air
            } else {
                0.
            };
        let fanned = if school == Some(School::MistFan) {
            0.36
        } else {
            0.12
        };
        outward_yaw -= (1. - drive) * fanned + air * fanned * 0.19;
        (
            rise * (1. - drive) + arc * air,
            toe * (1. - drive) - 0.13 * drive * (1. - landing),
        )
    } else {
        let back = smooth_range(0., 0.27, t);
        let recover = smooth_range(0.39, 0.71, t);
        p.z -= 5.4 * (back - recover);
        (
            2.1 * 4. * back * (1. - back) + 2.4 * 4. * recover * (1. - recover),
            0.35 * (back - recover),
        )
    };
    // Blend the sole height, not the ankle: mixing two roll angles
    // linearly in world space would drive the toe through the floor.
    let old_roll = (-(support.1 * Vec3::Z).y).clamp(-1., 1.).asin();
    let old_yaw = -(support.1 * Vec3::X).z.asin();
    let roll = roll + (old_roll - roll) * release;
    let yaw = outward_yaw + (old_yaw - outward_yaw) * release;
    p = p.lerp(support.0, release);
    p.y = sole(roll) + lift * (1. - release) + (support.0.y - sole(old_roll)).max(0.) * release;
    (p, Quat::from_rotation_y(yaw) * Quat::from_rotation_x(roll))
}

#[cfg(test)]
mod tests {
    use super::super::super::super::WalkMotion;
    use super::super::super::{Data, Landmarks, MODEL, Rig};
    use super::*;

    fn frame(
        rig: &Rig,
        school: School,
        combo: u8,
        kind: Effect,
        i: u8,
        gait: WalkMotion,
    ) -> Landmarks {
        let ticks = 8 - (i / 8).min(7);
        let sub = if i == 64 { 1. } else { (i % 8) as f32 / 8. };
        let action = Some((kind, ticks));
        let form = Form::sample_at(school, combo, action, sub);
        let (palette, marks) = rig.animate(school, 0., gait, action, sub, form);
        assert!(palette.iter().all(|m| m.is_finite()));
        marks
    }
    #[test]
    fn interrupted_schools_keep_distinct_recoil_silhouettes() {
        let [blade, archer, staff] =
            School::ALL.map(|school| sample(school, 0, Effect::Hurt, 0.25));
        assert!(archer.turn.y > 0.4 && blade.turn.y < -0.3);
        assert!(staff.centre.y < -2. && staff.axis.y > 0.72);
        assert!(archer.casting.y > staff.casting.y + 4.);
        assert!((staff.free - staff.casting).length() < 14.);
    }

    #[test]
    fn schools_transfer_the_rear_boot_on_distinct_arcs() {
        let rig = Rig::read(&mut Data(MODEL));
        let gait = WalkMotion::default();
        let [jade, mist, stone] = School::ALL.map(|s| frame(&rig, s, 0, Effect::Dash, 15, gait));
        assert!(mist.boots[1].0.x + 0.9 < jade.boots[1].0.x);
        assert!(mist.boots[1].0.x + 1.9 < stone.boots[1].0.x);
        assert!(jade.boots[1].1 > stone.boots[1].1 + 1.5);
        let stone_plant = frame(&rig, School::StoneStaff, 0, Effect::Dash, 23, gait);
        let mist_plant = frame(&rig, School::MistFan, 0, Effect::Dash, 23, gait);
        assert!(stone_plant.boots[1].1 < 0.05 && mist_plant.boots[1].1 > 0.90);
    }

    #[test]
    fn eight_tick_landing_or_stagger_catches_boot_and_releases_without_jumps() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in School::ALL {
            for effect in [Effect::Dash, Effect::Hurt] {
                let gait = WalkMotion::default();
                let (_, idle) = rig.animate(school, 0., gait, None, 0., None);
                let mut prior = frame(&rig, school, 0, effect, 0, gait);
                let mut lowest = f32::MAX;
                let mut lift = 0.0_f32;
                for i in 0..=64 {
                    let m = frame(&rig, school, 0, effect, i, gait);
                    assert!(
                        (m.boots[0].0 - idle.boots[0].0).length() < 0.06,
                        "{school:?} {effect:?} planted contact moved at {i}: {:?}",
                        m.boots
                    );
                    assert!(m.boots[0].1 < 0.04);
                    assert!(
                        (m.hand - prior.hand).length() < 3.0,
                        "wrist jump {school:?} {effect:?} key {i}"
                    );
                    assert!(m.axis.is_normalized());
                    lowest = lowest.min(m.crown.y);
                    lift = lift.max(m.boots[1].1);
                    if (effect == Effect::Hurt && i == 23) || (effect == Effect::Dash && i == 40) {
                        assert!(m.boots[1].1 < 0.08, "missed back-foot landing");
                    }
                    prior = m;
                }
                assert!(lift > 1.5);
                assert!(
                    idle.crown.y - lowest > 2.3,
                    "no weight transfer: {school:?} {effect:?}"
                );
                assert!(idle.hand.distance(prior.hand) < 0.02);
                assert!(idle.hip.distance(prior.hip) < 0.02);
            }
        }
    }

    #[test]
    fn dash_held_combo_and_running_gait_join_exactly_on_final_subtick() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in School::ALL {
            for combo in [1, 2] {
                for phase in [0., 0.23, 0.49, 0.72, 0.94] {
                    let gait = WalkMotion {
                        blend: 1.,
                        run_cycle: phase,
                        ..Default::default()
                    };
                    let end = frame(&rig, school, combo, Effect::Dash, 64, gait);
                    let held = Form::sample_at(school, combo, Some((Effect::Strike, 1)), 1.)
                        .unwrap()
                        .link();
                    let (_, target) = rig.animate(school, 0., gait, None, 0., Some(held));
                    assert!(end.crown.distance(target.crown) < 0.01);
                    assert!(end.hand.distance(target.hand) < 0.01);
                    assert!(end.axis.distance(target.axis) < 0.001);
                    assert_eq!(end.boots, target.boots);
                    assert_eq!(end.stow, 0.);
                }
            }
        }
    }

    #[test]
    fn school_landings_have_distinct_silhouettes_and_never_sink_equipment() {
        let rig = Rig::read(&mut Data(MODEL));
        let mut poses = Vec::<Vec3>::new();
        for school in School::ALL {
            for combo in [0, 1, 2] {
                for kind in [Effect::Dash, Effect::Hurt] {
                    for i in 0..=64 {
                        let m = frame(&rig, school, combo, kind, i, WalkMotion::default());
                        if kind == Effect::Dash && combo == 0 && i == 22 {
                            assert!(poses.iter().all(|p| m.hand.distance(*p) > 2.));
                            poses.push(m.hand);
                        }
                        let lowest = match school {
                            School::StoneStaff => {
                                (m.hand - m.axis * 19.9).y.min((m.hand + m.axis * 24.2).y)
                            }
                            School::JadeBlade if m.stow < 0.001 => (m.hand + m.axis * 25.).y,
                            School::MistFan => m.hand.y - 10.6,
                            _ => m.hand.y,
                        };
                        assert!(
                            lowest > 0.,
                            "{school:?} {kind:?} combo {combo}, step {i} tip y={lowest}"
                        );
                    }
                }
            }
        }
        assert_eq!(poses.len(), 3);
    }

    #[test]
    fn held_pursuit_keeps_both_running_contacts_under_the_action() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in School::ALL {
            for kind in [Effect::Dash, Effect::Hurt] {
                for i in 0..=64 {
                    let gait = WalkMotion {
                        blend: 1.,
                        run_cycle: i as f32 / 64.,
                        ..Default::default()
                    };
                    let (_, run) = rig.animate(school, 0., gait, None, 0., None);
                    let contact = frame(&rig, school, 0, kind, i, gait);
                    for j in 0..2 {
                        assert!(
                            run.boots[j].0.distance(contact.boots[j].0) < 0.04,
                            "{school:?} {kind:?} foot {j} slid at key {i}"
                        );
                    }
                }
            }
        }
    }
}
