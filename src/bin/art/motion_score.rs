//! Shared, allocation-free channels for the courier action tracks.
use super::super::super::weapons::STAFF_ENDS;
use super::{Bones, Form, Rig, SCALE, School, joint, rotate, smooth_range};
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub(super) struct Key<const N: usize = 16> {
    pub(super) at: f32,
    pub(super) channels: [f32; N],
}

// Fractions, pelvis displacement, chest pitch/yaw/bank and hip yaw in
// degrees, right and left wrist targets, blade yaw/elevation/hand roll.
// Keep the Euler channels unwrapped so no wrist flips at a quadrant.
pub(super) const fn k(
    at: f32,
    [x, y, z]: [f32; 3],
    [pitch, yaw, bank, hips]: [f32; 4],
    [rx, ry, rz]: [f32; 3],
    [lx, ly, lz]: [f32; 3],
    [u, v, w]: [f32; 3],
) -> Key {
    Key {
        at,
        channels: [
            x, y, z, pitch, yaw, bank, hips, rx, ry, rz, lx, ly, lz, u, v, w,
        ],
    }
}

// Shape-preserving Hermite: no component can exceed the two keys that
// bracket this sample. A sign reversal arrests the component without a
// frame hitch at every intermediate key. Run once per avatar, not vertex.
pub(super) fn interpolate<const N: usize>(keys: &[Key<N>], t: f32) -> [f32; N] {
    let i = keys.partition_point(|p| p.at <= t).clamp(1, keys.len() - 1);
    let a = &keys[i - 1];
    let b = &keys[i];
    let span = b.at - a.at;
    let u = ((t - a.at) / span).clamp(0., 1.);
    let slope = |l: f32, r: f32| {
        if l * r <= 0. {
            0.
        } else {
            2. * l * r / (l + r)
        }
    };
    std::array::from_fn(|j| {
        let v = a.channels[j];
        let w = b.channels[j];
        let mid = (w - v) / span;
        let start = if i > 1 {
            let prev = &keys[i - 2];
            slope((v - prev.channels[j]) / (a.at - prev.at), mid)
        } else {
            0.
        };
        let end = if i + 1 < keys.len() {
            let next = &keys[i + 1];
            slope(mid, (next.channels[j] - w) / (next.at - b.at))
        } else {
            0.
        };
        v + (w - v) * u * u * (3. - 2. * u) + span * u * (1. - u) * ((1. - u) * start - u * end)
    })
}

#[derive(Clone, Copy)]
pub(super) struct Grip {
    right: Quat,
    style: Style,
    pub(super) stow: f32,
}
#[derive(Clone, Copy)]
enum Style {
    Blade,
    Fan { spread: f32 },
    Staff { left: Quat },
}

// Mirror the +Y socket and its offset around the palm centre line. The
// skinned left hand has the same joint order as the right hand in VHR1.
fn socket(rig: &Rig, left: bool) -> (Quat, Vec3) {
    let id = rig.points[3] as usize;
    let q = rig.clips[2].keys[0].rotation[id];
    let p = rig.bones[id].offset * SCALE;
    if left {
        (Quat::from_xyzw(q.x, -q.y, -q.z, q.w), vec3(-p.x, p.y, p.z))
    } else {
        (q, p)
    }
}

impl Grip {
    pub(super) fn school(self) -> School {
        match self.style {
            Style::Blade => School::JadeBlade,
            Style::Fan { .. } => School::MistFan,
            Style::Staff { .. } => School::StoneStaff,
        }
    }

    pub(super) fn blade(right: Quat, stow: f32) -> Self {
        Self {
            right,
            stow,
            style: Style::Blade,
        }
    }

    pub(super) fn fan(right: Quat, spread: f32) -> Self {
        Self {
            right,
            stow: 0.,
            style: Style::Fan { spread },
        }
    }

    pub(super) fn staff(axis: Vec3, roll: Vec2) -> Self {
        // Parallel transport over the upper hemisphere. The forward hand
        // is reversed, so the two thumbs face each other across the pole.
        let base = Quat::from_rotation_arc(Vec3::Y, axis);
        let right = base * Quat::from_rotation_y(roll.x.to_radians());
        let left = base
            * Quat::from_rotation_y(roll.y.to_radians())
            * Quat::from_rotation_z(std::f32::consts::PI);
        Self {
            right,
            stow: 0.,
            style: Style::Staff { left },
        }
    }

    /// End a step in the actual held combo grip, including both palms and
    /// the fan's spread. Only poses of the same school may be linked.
    pub(super) fn link_to(self, end: Self, u: f32) -> Self {
        let style = match (self.style, end.style) {
            (Style::Blade, Style::Blade) => Style::Blade,
            (Style::Fan { spread: a }, Style::Fan { spread: b }) => Style::Fan {
                spread: a + (b - a) * u,
            },
            (Style::Staff { left: a }, Style::Staff { left: b }) => Style::Staff {
                left: a.slerp(b, u),
            },
            _ => unreachable!("mismatched school"),
        };
        Self {
            right: self.right.slerp(end.right, u),
            style,
            stow: 0.,
        }
    }
    pub(super) fn direction(self) -> Vec3 {
        (self.right * Vec3::Y).normalize_or(Vec3::Z)
    }

    pub(super) fn wrist_target(&self, rig: &Rig, index: usize, centre: Vec3) -> Vec3 {
        let Style::Staff { left } = self.style else {
            return centre;
        };
        // Staff keys specify palm centres, rather than wrist locations.
        // Back out the closed grip's offset *before* solving the elbow.
        let (q, p) = socket(rig, index == 0);
        let orientation = if index == 0 { left } else { self.right };
        centre - (orientation * q.inverse()) * p
    }

    pub(super) fn equipment(
        &self,
        form: &Form,
        rig: &Rig,
        bones: &Bones,
        carry: Vec3,
    ) -> (Vec3, Vec3, f32) {
        match self.style {
            // The same transverse socket banks the blade flats and the fan.
            Style::Blade => (form.axis, self.right * Vec3::X, 0.),
            Style::Fan { spread } => {
                // Keep the silk in the same plane as the fingers. Derive a
                // continuous side axis, including when the ribs pass upright.
                let pose = self.right;
                (
                    form.axis,
                    (pose * Vec3::X).normalize_or(Vec3::X),
                    spread.clamp(0., 1.),
                )
            }
            Style::Staff { .. } => {
                let right = joint(bones, rig.points[3] as usize);
                let wrist = rig.points[4] as usize + 2;
                let (_, p) = socket(rig, true);
                let left = bones[wrist].transform_point3(p / SCALE) * SCALE;
                let held = (left - right).normalize_or(form.axis);
                let rest = carry;
                // The upper hand lets go as the low grip rolls forward.
                // Constant-angle interpolation avoids a wrist whip at
                // the midpoint of a wide diagonal-to-upright recovery.
                let strength = smooth_range(0., 0.944, form.reach);
                let axis = if strength >= 1. {
                    held
                } else {
                    Quat::IDENTITY.slerp(Quat::from_rotation_arc(rest, held), strength) * rest
                };
                // A recovering wrist can swing below the lower end's
                // length for one frame while the other palm is already open.
                // Pivot about the real right grip, never shorten the staff.
                let room = (right.y - 0.023).max(0.);
                let up = axis.y.clamp(-room / STAFF_ENDS.1, -room / STAFF_ENDS.0);
                let axis = if axis.y == up {
                    axis
                } else {
                    vec3(axis.x, 0., axis.z).normalize_or(Vec3::NEG_Z)
                        * (1. - up * up).max(0.).sqrt()
                        + Vec3::Y * up
                };
                (axis, Vec3::X, 0.)
            }
        }
    }

    pub(super) fn carry_hand(self, rig: &Rig, bones: &mut Bones) {
        let wrist = rig.bones[rig.points[3] as usize].parent.unwrap();
        close_hand(rig, bones, wrist, self.right, 1., false);
    }

    pub(super) fn pose_hands(self, rig: &Rig, bones: &mut Bones, weight: f32) {
        let right = rig.bones[rig.points[3] as usize].parent.unwrap();
        close_hand(rig, bones, right, self.right, weight, false);
        match self.style {
            Style::Blade => {}
            Style::Staff { left } => {
                close_hand(rig, bones, rig.points[4] as usize + 2, left, weight, true);
            }
            Style::Fan { spread } => {
                // A loose guiding palm follows the empty sleeve outwards.
                // The curl travels oppositely to the opening fan.
                let wrist = rig.points[4] as usize + 2;
                let hand = joint(bones, wrist);
                let guide = (hand - joint(bones, wrist - 1)).normalize_or(Vec3::Z);
                let toward = (guide + vec3(0.09, 0.54 - 0.77 * spread, 0.24)).normalize_or(guide);
                let from = bones[wrist].y_axis.truncate().normalize_or(guide);
                let arc = Quat::from_rotation_arc(from, toward);
                let amount = (0.78 / arc.to_axis_angle().1.max(0.01)).min(1.);
                rotate(
                    rig,
                    bones,
                    wrist,
                    Quat::IDENTITY.slerp(arc, weight * amount),
                    hand / SCALE,
                );
            }
        }
    }
}

fn close_hand(rig: &Rig, bones: &mut Bones, wrist: usize, pose: Quat, weight: f32, left: bool) {
    // Only the digit rotations are taken from the captured grip on clip 2.
    // The authored pose drives the wrist; its action clock never changes.
    let (local_socket, _) = socket(rig, left);
    let hand = &rig.clips[2].keys[0];
    let blend = smooth_range(0., 0.82, weight);
    let to = pose * local_socket.inverse();
    let from = Quat::from_mat4(&bones[wrist]);
    let q = from.slerp(to, blend) * from.inverse();
    rotate(rig, bones, wrist, q, joint(bones, wrist) / SCALE);
    // The twenty VHR1 digit joints are contiguous on both arms. Save the
    // relative rotations before changing a parent, then solve knuckles out.
    let mut local = [Quat::IDENTITY; 20];
    for (i, rotation) in local.iter_mut().enumerate() {
        let id = wrist + 1 + i;
        let parent = rig.bones[id].parent.unwrap();
        debug_assert!((wrist..id).contains(&parent));
        *rotation = if blend == 1. {
            hand.rotation[id]
        } else {
            let original = Quat::from_mat4(&bones[parent]).inverse() * Quat::from_mat4(&bones[id]);
            original.slerp(hand.rotation[id], blend)
        };
    }
    for (i, rotation) in local.into_iter().enumerate() {
        let id = wrist + 1 + i;
        let j = &rig.bones[id];
        bones[id] = bones[j.parent.unwrap()] * Mat4::from_rotation_translation(rotation, j.offset);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::WalkMotion;
    use super::super::super::{Data, MODEL};
    use super::super::{Effect, Pose, School, mist, stone};
    use super::*;
    use lantern_vale::world::Point;

    const ACTIONS: [(Effect, u8, u8); 8] = [
        (Effect::Strike, 1, 8),
        (Effect::Strike, 2, 8),
        (Effect::Strike, 3, 8),
        (Effect::Strike, 0, 8),
        (Effect::Art, 0, 8),
        (Effect::SecondArt, 0, 12),
        (Effect::Guard, 0, 8),
        (Effect::Parry, 0, 8),
    ];

    fn check<const N: usize>(keys: &[Key<N>]) {
        assert_eq!(keys[0].at, 0.);
        assert_eq!(keys.last().unwrap().at, 1.);
        for p in keys.windows(2) {
            let (a, b) = (p[0], p[1]);
            assert!(a.at < b.at);
            for n in 0..=64 {
                let t = a.at + (b.at - a.at) * n as f32 / 64.;
                for (j, v) in interpolate(keys, t).into_iter().enumerate() {
                    let (low, high) = (
                        a.channels[j].min(b.channels[j]),
                        a.channels[j].max(b.channels[j]),
                    );
                    assert!(v >= low - 0.001 && v <= high + 0.001);
                }
            }
        }
    }

    #[test]
    fn fan_and_staff_keys_stay_inside_their_authored_limits() {
        for track in mist::TRACKS {
            check(track);
        }
        for track in stone::TRACKS {
            check(track);
        }
    }

    fn live(school: School, combo: u8, effect: Option<(Effect, u8)>, part: f32) -> Form {
        let pose = Pose {
            at: Point::default(),
            facing: Point::new(0., 1.),
            scale: 1.,
            phase: 0.,
            action_subtick: part,
            locomotion: None,
            effect,
        };
        Form::for_pose(school, combo, &pose, 0.).unwrap()
    }

    #[test]
    fn idle_between_links_preserves_the_full_skin_and_equipment() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in [School::MistFan, School::StoneStaff] {
            for combo in [1, 2] {
                let prev = live(school, combo, Some((Effect::Strike, 1)), 1.);
                let rest = live(school, combo, None, 0.);
                let next = live(school, combo + 1, Some((Effect::Strike, 8)), 0.);
                let draw = |pose| rig.animate(school, 0., Default::default(), None, 0., Some(pose));
                let (skin, a) = draw(prev);
                for key in [rest, next] {
                    let (target, b) = draw(key);
                    assert!(a.hand.distance(b.hand) < 0.005 && a.axis.distance(b.axis) < 0.001);
                    assert!(a.fan_wing.distance(b.fan_wing) < 0.001);
                    assert!((a.fan_open - b.fan_open).abs() < 0.001);
                    for (m, n) in skin.iter().zip(target) {
                        assert!(m.abs_diff_eq(n, 0.001));
                    }
                }
            }
        }
    }

    #[test]
    fn defending_a_live_chain_returns_to_the_same_palm_without_sheathing() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in School::ALL {
            for combo in [1, 2] {
                let hold = live(school, combo, None, 0.);
                for kind in [Effect::Guard, Effect::Parry] {
                    for i in 0..=64u8 {
                        let ticks = (8 - i / 8).max(1);
                        let part = if i == 64 { 1. } else { (i % 8) as f32 / 8. };
                        let event = Some((kind, ticks));
                        let form = live(school, combo, event, part);
                        assert_eq!(form.grips(), (0., 0.));
                        assert_eq!(form.reach, 1.);
                        let render =
                            |f| rig.animate(school, 0., Default::default(), event, part, Some(f));
                        let (skin, m) = render(form);
                        assert!(skin.iter().all(|p| p.is_finite()));
                        if i == 64 || (i == 0 && kind == Effect::Guard) {
                            let (ready, r) = render(hold);
                            assert!(skin.iter().zip(ready).all(|(a, b)| a.abs_diff_eq(b, 0.001)));
                            assert!(
                                m.hand.distance(r.hand) < 0.002 && m.axis.distance(r.axis) < 0.001
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn archer_draw_changes_plane_smoothly_and_releases_tension() {
        let rig = Rig::read(&mut Data(MODEL));
        for (fx, combo, total) in ACTIONS {
            let mut previous = None::<(Vec3, Vec3)>;
            let mut range = (1_f32, 0_f32);
            for i in 0..total * 16 {
                let action = Some((fx, total - i / 16));
                let t = f32::from(i % 16) / 16.;
                let form = live(School::MistFan, combo, action, t);
                let (skin, m) = rig.animate(
                    School::MistFan,
                    0.,
                    Default::default(),
                    action,
                    t,
                    Some(form),
                );
                assert!(m.axis.is_normalized() && m.fan_wing.is_normalized());
                assert!(m.axis.dot(m.fan_wing).abs() < 1e-4);
                assert!((0.0..=1.).contains(&m.fan_open));
                if let Some((a, b)) = previous {
                    assert!(
                        m.axis.dot(a) > 0.96 && m.fan_wing.dot(b) > 0.96,
                        "{fx:?} {combo} {i}: {} {}",
                        m.axis.dot(a),
                        m.fan_wing.dot(b)
                    );
                }
                if form.reach > 0.99 {
                    let id = rig.points[3] as usize;
                    let grip = skin[id] * rig.bones[id].inverse.inverse();
                    assert!(grip.y_axis.truncate().dot(m.axis) > 0.999);
                }
                previous = Some((m.axis, m.fan_wing));
                range = (range.0.min(m.fan_open), range.1.max(m.fan_open));
            }
            if matches!(fx, Effect::Strike | Effect::Art | Effect::SecondArt) {
                assert!(range.1 - range.0 > 0.85);
            } else {
                assert!(range.1 <= 0.16, "A guard should not nock an arrow");
            }
        }
    }

    #[test]
    fn staff_spans_both_palms_and_stays_planted_through_compression() {
        let rig = Rig::read(&mut Data(MODEL));
        let wrist = rig.points[4] as usize + 2;
        let (_, offset) = socket(&rig, true);
        for (fx, combo, total) in ACTIONS {
            let mut anchors = 0;
            let mut last_plant = None::<Vec3>;
            for i in 0..total * 12 {
                let action = Some((fx, total - i / 12));
                let t = f32::from(i % 12) / 12.;
                let phase = i as f32 / (total as f32 * 12.);
                let form = live(School::StoneStaff, combo, action, t);
                for blend in [0., 1.] {
                    let gait = WalkMotion {
                        run_cycle: phase,
                        blend,
                        ..Default::default()
                    };
                    let (skin, m) =
                        rig.animate(School::StoneStaff, 0., gait, action, t, Some(form));
                    let foot = m.hand + m.axis * STAFF_ENDS.0;
                    let head = m.hand + m.axis * STAFF_ENDS.1;
                    assert!(
                        foot.y.min(head.y) > -0.025,
                        "ground {fx:?} {combo} {phase} blend {blend} ends {foot:?} {head:?}"
                    );
                    if form.reach < 0.99 {
                        continue;
                    }
                    let hand = skin[wrist] * rig.bones[wrist].inverse.inverse();
                    let left = hand.transform_point3(offset / SCALE) * SCALE;
                    let span = left - m.hand;
                    assert!(span.cross(m.axis).length() < 0.004);
                    assert!(
                        (5.0..19.5).contains(&span.dot(m.axis)),
                        "span {fx:?} {combo} {phase} {blend} {span:?}"
                    );
                    let planting = match fx {
                        Effect::Art => (0.33..=0.65).contains(&phase),
                        Effect::SecondArt => (0.32..=0.71).contains(&phase),
                        _ => false,
                    };
                    if planting && blend == 0. {
                        assert!(foot.y.abs() < 0.07, "{fx:?} {phase} {foot:?}");
                        if let Some(anchor) = last_plant {
                            assert!(
                                foot.distance(anchor) < 0.04,
                                "{fx:?} {phase} {foot:?} {anchor:?}"
                            );
                        }
                        last_plant = Some(foot);
                        anchors += 1;
                    }
                }
            }
            if matches!(fx, Effect::Art | Effect::SecondArt) {
                assert!(anchors >= 28);
            }
        }
    }
    #[test]
    fn three_real_links_plant_distinct_steps_and_present_the_working_end() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in School::ALL {
            let mut previous = None::<([Vec3; 2], Vec3)>;
            for combo in 1..=3 {
                let event = Some((Effect::Strike, 6));
                let sample = |frac| {
                    let form = live(school, combo, event, frac);
                    rig.animate(school, 0., Default::default(), event, frac, Some(form))
                        .1
                };
                let early = sample(0.);
                let pose = sample(0.46);
                let boots = pose.boots.map(|p| p.0);
                for (i, foot) in boots.iter().enumerate() {
                    assert!(pose.boots[i].1 < 0.03);
                    assert!(foot.distance(early.boots[i].0) < 0.04);
                }
                if let Some((last, axis)) = previous {
                    assert!((0..2).any(|i| last[i].distance(boots[i]) > 3.));
                    if school == School::MistFan {
                        assert!(pose.axis.distance(axis) > 0.25);
                    }
                }
                previous = Some((boots, pose.axis));
                let reach = match school {
                    School::JadeBlade => 25.,
                    School::StoneStaff if combo == 2 => STAFF_ENDS.0,
                    School::StoneStaff => STAFF_ENDS.1,
                    School::MistFan => {
                        assert!(early.fan_open > 0.96 && pose.fan_open < 0.94);
                        continue;
                    }
                };
                let tip = pose.hand + reach * pose.axis;
                assert!(
                    tip.z > 26. && tip.x.abs() < 13.,
                    "{school:?} J{combo} {tip:?}"
                );
            }
        }
    }

    #[test]
    fn opening_contact_is_visible_on_the_second_elapsed_tick_not_late_recovery() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in School::ALL {
            for (fx, combo) in [(Effect::Strike, 1), (Effect::Art, 0)] {
                let pose = |ticks| {
                    let event = Some((fx, ticks));
                    let form = live(school, combo, event, 0.);
                    rig.animate(school, 0., Default::default(), event, 0., Some(form))
                        .1
                };
                let a = pose(8);
                let b = pose(6);
                let c = pose(5);
                assert!(
                    b.hip.distance(a.hip) > 1.65,
                    "{school:?} {fx:?} hip {:?} {:?}",
                    a.hip,
                    b.hip
                );
                match (school, fx) {
                    (School::JadeBlade, _) => {
                        let tip = b.hand + b.axis * 25.;
                        assert!(tip.z > 37. && tip.x.abs() < 7., "{tip:?}");
                        assert!(b.fan_wing.dot(b.axis).abs() < 0.001);
                    }
                    (School::MistFan, _) => {
                        assert!(b.fan_open > 0.96 && a.fan_open < 0.16);
                        assert!(b.hand.z > a.hand.z + 6.);
                    }
                    (School::StoneStaff, Effect::Art) => {
                        let shoe =
                            |m: &super::super::super::Landmarks| m.hand + m.axis * STAFF_ENDS.0;
                        assert!(shoe(&a).y > 8.);
                        assert!(shoe(&b).y.abs() < 0.065 && shoe(&c).distance(shoe(&b)) < 0.04);
                    }
                    (School::StoneStaff, _) => {
                        let head = b.hand + b.axis * STAFF_ENDS.1;
                        assert!(head.z > 27. && head.x.abs() < 8., "{head:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn linked_primary_cast_flows_through_live_contact_and_back_to_the_ready_grip() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in School::ALL {
            for combo in [1, 2] {
                let ready = live(school, combo, None, 0.);
                let reference = rig.animate(school, 0., Default::default(), None, 0., Some(ready));
                let mut previous = None::<(Vec3, Vec3, Vec3)>;
                let mut closest = f32::MAX;
                for i in 0..=128u8 {
                    let t = (i as f32) / 128.;
                    let event = Some((Effect::Art, (8 - i / 16).max(1)));
                    let part = if i == 128 { 1. } else { (i % 16) as f32 / 16. };
                    let key = live(school, combo, event, part);
                    let pose =
                        |f| rig.animate(school, 0., Default::default(), event, part, Some(f));
                    let (skin, m) = pose(key);
                    if i == 0 || i == 128 {
                        assert!(
                            skin.iter()
                                .zip(&reference.0)
                                .all(|(a, b)| a.abs_diff_eq(*b, 0.001))
                        );
                        assert!(
                            m.axis.distance(reference.1.axis) < 0.001
                                && m.hand.distance(reference.1.hand) < 0.002
                        );
                    }
                    if (0.21..=0.66).contains(&t) {
                        let (bare, _) = pose(live(school, 0, event, part));
                        assert!(
                            skin.iter()
                                .zip(&bare)
                                .all(|(a, b)| a.abs_diff_eq(*b, 0.001))
                        );
                    }
                    if let Some((p, a, w)) = previous {
                        assert!(
                            p.distance(m.hand) < 2.5
                                && a.distance(m.axis) < 0.25
                                && w.distance(m.fan_wing) < 0.25,
                            "{school:?} chain {combo} at {i} step {} swivel {} roll {}",
                            p.distance(m.hand),
                            a.distance(m.axis),
                            w.distance(m.fan_wing)
                        );
                    }
                    previous = Some((m.hand, m.axis, m.fan_wing));
                    let mut test = |a: Vec3, b: Vec3| {
                        let d = b - a;
                        let head = m.crown - Vec3::Y * 1.6;
                        let foot = a + d * ((head - a).dot(d) / d.length_squared()).clamp(0., 1.);
                        closest = closest.min(foot.distance(head));
                        assert!(a.y.min(b.y) > -0.025);
                    };
                    match school {
                        School::StoneStaff => test(
                            m.hand + m.axis * STAFF_ENDS.0,
                            m.hand + m.axis * STAFF_ENDS.1,
                        ),
                        School::JadeBlade => test(m.hand, m.hand + m.axis * 25.),
                        School::MistFan => {
                            for sgn in [-1., 1.] {
                                let tip = m.hand + m.axis * (sgn * 17.9)
                                    - m.fan_wing * (2.35 + 2.81 * m.fan_open);
                                test(m.hand, tip);
                            }
                        }
                    }
                }
                assert!(
                    closest > 3.55,
                    "{school:?} chain {combo} clearance {closest}"
                );
            }
        }
    }

    #[test]
    fn secondary_cast_rejoins_only_a_real_remaining_chain() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in [School::StoneStaff, School::MistFan] {
            for combo in [1, 2] {
                let start = live(school, combo, Some((Effect::SecondArt, 1)), 1.);
                let next = live(school, combo, None, 0.);
                let draw = |a| rig.animate(school, 0., Default::default(), None, 0., Some(a));
                let (a, p) = draw(start);
                let (b, q) = draw(next);
                assert!(p.hand.distance(q.hand) < 0.002);
                assert!(p.axis.distance(q.axis) < 0.001);
                assert!((p.fan_open - q.fan_open).abs() < 0.001);
                assert!(a.iter().zip(b).all(|(l, r)| l.abs_diff_eq(r, 0.001)));
            }
        }
        for school in School::ALL {
            let end = live(school, 0, Some((Effect::SecondArt, 1)), 1.);
            assert_eq!(end.reach, 0.);
        }
    }

    #[test]
    fn secondary_cast_clearances_include_the_live_grip_and_running_gait() {
        let rig = Rig::read(&mut Data(MODEL));
        let span = |p: Vec3, a: Vec3, b: Vec3| {
            let t = (p - a).dot(b - a) / a.distance_squared(b).max(0.001);
            p.distance(a.lerp(b, t.clamp(0., 1.)))
        };
        for school in School::ALL {
            for combo in [0, 1, 2] {
                if school == School::JadeBlade && combo != 0 {
                    continue;
                }
                for blend in [0., 1.] {
                    let mut previous = None::<(Vec3, Vec3)>;
                    let mut lowest = f32::MAX;
                    let mut peak = 0f32;
                    for i in 0..12 * 16 {
                        let phase = i as f32 / (12. * 16.);
                        let action = Some((Effect::SecondArt, 12 - i / 16));
                        let sub = f32::from(i % 16) / 16.;
                        let form = live(school, combo, action, sub);
                        let gait = WalkMotion {
                            run_cycle: phase,
                            blend,
                            ..Default::default()
                        };
                        let (_, m) = rig.animate(school, 0., gait, action, sub, Some(form));
                        if let Some((arm, axis)) = previous {
                            assert!(
                                m.hand.distance(arm) < 2.2,
                                "{school:?}/{combo}/{blend} {phase} hand {arm:?} {:?}",
                                m.hand
                            );
                            peak = peak.max(axis.distance(m.axis));
                        }
                        previous = Some((m.hand, m.axis));
                        if form.reach < 0.98 {
                            continue;
                        }
                        let head = m.crown - Vec3::Y * 1.6;
                        let mut check = |a, b| {
                            lowest = lowest.min(span(head, a, b));
                        };
                        match school {
                            School::JadeBlade => check(m.hand, m.hand + m.axis * 25.),
                            School::StoneStaff => check(
                                m.hand + m.axis * STAFF_ENDS.0,
                                m.hand + m.axis * STAFF_ENDS.1,
                            ),
                            School::MistFan => {
                                for sgn in [-1., 1.] {
                                    let tip = m.hand + m.axis * (sgn * 17.9)
                                        - m.fan_wing * (2.35 + 2.81 * m.fan_open);
                                    check(m.hand, tip);
                                }
                            }
                        }
                    }
                    assert!(
                        lowest > 3.55 && peak < 0.2,
                        "{school:?} combo {combo} blend {blend} clearance {lowest} turn {peak}"
                    );
                }
            }
        }
    }
}
