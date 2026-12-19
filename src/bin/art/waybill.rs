//! Domestic objects direct the performance: each wrist is solved to the
//! object rather than translating a prop out of a loosely waving hand.
use super::*;
const FAR_ROLL: usize = 10; // Only Lin; these channels are legs for carriers.
const LEFT_HAND: usize = 7;

fn reach(m: &mut Palette, p: &Pivots, arm: usize, goal: Vec3) -> Vec3 {
    let left = arm == LEFT_ARM;
    let [a, b, c] = [p[arm], p[arm + 1], p[if left { LEFT_HAND } else { PALM }]];
    let upper = b.distance(a);
    let lower = c.distance(b);
    let d = goal - a;
    let len = d
        .length()
        .clamp((upper - lower).abs() + 0.05, upper + lower - 0.035);
    let axis = d.normalize_or(Vec3::Z);
    let along = (upper * upper - lower * lower + len * len) / (2. * len);
    let height = (upper * upper - along * along).max(0.).sqrt();
    let pole = vec3(if left { 0.59 } else { -0.59 }, -1., -0.53);
    let bend = (pole - axis * axis.dot(pole)).normalize_or(Vec3::NEG_Y);
    let joint = a + axis * along + bend * height;
    let target = a + axis * len;
    let swing = Quat::from_rotation_arc((b - a).normalize(), (joint - a).normalize());
    let fore = Quat::from_rotation_arc((c - b).normalize(), (target - joint).normalize());
    m[arm] = m[SPINE] * hinge(a, swing);
    m[arm + 1] = m[SPINE] * Mat4::from_rotation_translation(fore, joint - fore * b);
    m[SPINE].transform_point3(target)
}

// A single, nearly vertical sheet at rest. In an address the left wrist
// leads around and the right one extends, turning the map towards the
// speaker. During a quiet pause the tilt instead follows Lin's own gaze.
pub(super) fn present(m: &mut Palette, p: &Pivots, breath: f32, read: f32, offer: f32, bow: f32) {
    let width = 1.49 + 3.56 * read + 4.56 * offer;
    let height = 22.98 + 0.13 * breath + 2.43 * read + 5.24 * offer + 0.72 * bow;
    let forward = 7.46 + 0.48 * read + 2.39 * offer;
    let offset = -0.84 + 0.31 * read + 0.79 * offer;
    let slant = 0.32 + 0.114 * breath + 0.31 * read - 0.47 * offer;
    let palm = |side: f32| {
        vec3(
            offset + side * width,
            height + side * slant,
            forward + (0.24 + 0.35 * read - 1.21 * offer) * side,
        )
    };
    let right = reach(m, p, RIGHT_ARM, palm(-1.));
    let left = reach(m, p, LEFT_ARM, palm(1.));
    let x = (left - right).normalize();
    let up = m[SPINE]
        .transform_vector3(Quat::from_rotation_x(-0.31 - 0.81 * read + 0.25 * offer) * Vec3::Y);
    let z = x.cross(up).normalize();
    let y = z.cross(x);
    let roller = |at: Vec3| {
        Mat4::from_cols(
            x.extend(0.),
            y.extend(0.),
            z.extend(0.),
            (at + z * 0.453).extend(1.),
        )
    };
    m[LOAD] = roller(right);
    m[FAR_ROLL] = roller(left);
}

pub(in super::super) fn spread(m: &Palette) -> f32 {
    let left = m[FAR_ROLL].w_axis.truncate();
    let right = m[LOAD].w_axis.truncate();
    ((left.distance(right) - 1.02) / 11.13).clamp(0.09, 1.)
}
pub(in super::super) fn chart_uv(b: &Bind, span: f32) -> Vec2 {
    // Wind the printed strip in from the two sides, don't squash the
    // ink horizontally when the bamboo spindles come together.
    vec2(
        (1382. + (b.weight - 0.5) * 174. * span) / 1536.,
        (964. - b.point.y * 14.1) / 1024.,
    )
}

pub(super) fn rolls(loom: &mut Loom) {
    for joint in [LOAD, FAR_ROLL] {
        loom.panel((8, 6), (6, 6), WOOL, |u, v| {
            let n = ring(u * TAU);
            let profile = [
                (-4.12, 0.04, OCHRE),
                (-4.10, 0.37, RUSSET),
                (-3.41, 0.64, LINEN * 1.22),
                (0., 0.68, LINEN * 1.31),
                (3.41, 0.64, LINEN * 1.22),
                (4.10, 0.37, RUSSET),
                (4.12, 0.04, OCHRE),
            ];
            let step = (v * 6.).clamp(0., 6.);
            let idx = (step as usize).min(5);
            let t = step - idx as f32;
            let (y, r, c) = profile[idx];
            let (h, s, d) = profile[idx + 1];
            at(
                vec3(0., y + (h - y) * t, 0.) + n * (r + (s - r) * t),
                n,
                joint,
                c.lerp(d, t),
            )
        });
    }
    loom.panel((10, 3), (6, 2), WOOL, |u, v| {
        let x = (0.5 - u) * 0.48;
        let fold = 0.083 * (u * 22.).sin();
        let fade = (u * PI).sin();
        let y = 6.45 * (v - 0.5) - 0.17 * fade;
        let z = 0.52 + fade * (0.18 + fold) + 0.04 * (v * PI).sin();
        let n = vec3(-0.13 * (u * 22.).cos(), 0., 1.).normalize();
        at(vec3(x, y, z), n, LOAD, Vec3::splat(234. + fold * 140.)).blend(FAR_ROLL, u)
    });
}

// A district sketch in the free gutter of the existing resident atlas.
// Wash silhouettes, a river, flagged hall and a vermilion route seal.
// Draw once on roster load; no extra material, texture slot or render pass.
pub(super) fn ink(image: &mut Image) {
    for y in 910..1019 {
        for x in 1287..1477 {
            let p = vec2(x as f32 - 1295., y as f32 - 919.);
            let u = p.x;
            let v = p.y;
            let stroke = |d: f32, w: f32| ramp((w + 0.66 - d.abs()) / 1.24);
            let grain = (((x * 3911) ^ (y * 8713)) % 37) as f32 / 37. - 0.5;
            let mut paper = vec3(239., 219., 172.) * (0.99 + 0.054 * grain);
            let edge = (87. - (u - 87.).abs()).min(45. - (v - 45.).abs());
            let scarlet = vec3(152., 55., 35.);
            if edge < 4. {
                paper = scarlet;
            }
            paper = paper.lerp(vec3(148., 112., 66.), stroke(edge - 6., 0.83));
            if edge > 8. {
                let ridge = |cx: f32, peak: f32, slope: f32| peak + (cx - u).abs() * slope;
                let hill = ridge(46., 16., 0.80)
                    .min(ridge(72., 9., 1.32))
                    .min(ridge(120., 22., 0.55))
                    .min(ridge(148., 14., 0.91))
                    + 1.64 * (u * 0.65).sin()
                    + grain;
                let wash = ramp((v - hill + 1.) / 2.6) * (1. - ramp((v - 29.) / 16.));
                paper = paper.lerp(vec3(93., 107., 101.), wash * 0.86);
                paper = paper.lerp(
                    vec3(58., 64., 55.),
                    stroke(v - hill, 1.09) * (1. - ramp((v - 30.) / 13.)),
                );
                let water = (v - (60. + 7. * (u * 0.063).sin() + 1.42 * (u * 0.18).sin())).abs();
                paper = paper.lerp(vec3(53., 112., 113.), stroke(water, 3.41) * 0.86);
                let road = v - (69. - u * 0.19 + 5. * (u * 0.074).cos());
                if (u * 0.59).sin() > -0.36 {
                    paper = paper.lerp(scarlet, stroke(road, 1.19));
                }
                for (cx, cy, r) in [(37., 62., 0.65), (114., 46., 1.), (142., 37., 0.58)] {
                    let a = (u - cx).abs() / r;
                    let b = (v - cy) / r;
                    let roof = a < 12. && (b + 9. - 0.41 * a + 0.015 * a * a).abs() < 1.61;
                    let wall = (a < 7. && b >= -7. && b < 0. && (a > 4.7 || b > -1.9))
                        || (a < 8. && (b + 9.1).abs() < 2.);
                    if roof || wall {
                        paper = vec3(57., 52., 41.);
                    }
                }
                let seal = (u - 152.).abs().max((v - 72.).abs());
                if seal < 7.
                    && (seal > 4.81 || stroke(u - 152., 1.) > 0.4 || stroke(v - 72., 1.) > 0.4)
                {
                    paper = scarlet;
                }
            }
            let i = 4 * (y * 1536 + x);
            image.bytes[i..i + 4].copy_from_slice(&rgba(paper));
        }
    }
}

// Wen weighs a vial under the light, then offers it forward. Mei reads
// across the binding of a parcel and raises it with both hands to pass it on.
pub(in super::super) fn trade(p: &Pivots, t: f32, wen: bool) -> Palette {
    let u = (t / if wen { 7.9 } else { 8.8 }).rem_euclid(1.);
    let accent =
        |a: f32, b: f32, c: f32, d: f32| ramp((u - a) / (b - a)) * (1. - ramp((u - c) / (d - c)));
    let inspect = accent(0.04, 0.22, 0.31, 0.44);
    let offer = accent(0.43, 0.57, 0.71, 0.88);
    let turn = accent(0.18, 0.26, 0.30, 0.37);
    let lift = accent(0.39, 0.47, 0.48, 0.56);
    let breath = (1.87 * t).sin();
    let x = Quat::from_rotation_x;
    let y = Quat::from_rotation_y;
    let z = Quat::from_rotation_z;
    let mut m = [Mat4::IDENTITY; 14];
    let lean = 0.027 + 0.065 * inspect + 0.103 * offer + 0.013 * breath;
    let yaw = if wen {
        0.14 * inspect - 0.22 * offer
    } else {
        -0.19 * inspect + 0.13 * offer
    };
    m[SPINE] = hinge(
        p[HIPS],
        y(yaw) * x(lean) * z(0.031 * breath - 0.028 * offer),
    );
    m[HEAD] = m[SPINE]
        * hinge(
            p[HEAD] - Vec3::Y * 1.58,
            y(-yaw - 0.14 * inspect + 0.22 * turn + 0.15 * (1. - offer) * (0.91 * t).sin())
                * x(0.04 - lean + if wen { 0.19 * inspect } else { 0.39 * inspect } + 0.145 * lift)
                * z(-0.09 * inspect + 0.058 * turn),
        );
    if wen {
        let hold = vec3(
            -3.35 + 2.06 * inspect + 1.86 * offer,
            22.9 + 6.75 * inspect + 3.56 * offer + 0.11 * breath,
            6.74 + 1.29 * inspect + 3.72 * offer,
        );
        let right = reach(&mut m, p, RIGHT_ARM, hold);
        let support = vec3(3.63, 21.67, 6.32)
            .lerp(hold + vec3(1.88, 1.66, 0.), inspect)
            .lerp(hold + vec3(1.59, -1.33, 0.), offer);
        reach(&mut m, p, LEFT_ARM, support);
        let rotation = y(-0.32 * turn) * z(-0.083 + 0.42 * turn + 0.043 * breath);
        m[LOAD] = Mat4::from_rotation_translation(rotation, right + vec3(0.69, -0.01, 0.53));
    } else {
        let center = vec3(
            -0.54 + 0.37 * inspect,
            22.88 + 2.61 * inspect + 3.09 * offer + 0.12 * breath,
            7.08 + 1.37 * inspect + 3.38 * offer,
        );
        let rotation = y(0.17 - 0.31 * turn) * x(0.27 * inspect) * z(0.1 - 0.16 * inspect);
        let grip = |side: f32| center + rotation * vec3(2.87 * side, -0.54, -0.47);
        let a = reach(&mut m, p, RIGHT_ARM, grip(-1.));
        let b = reach(&mut m, p, LEFT_ARM, grip(1.));
        let rotation = Quat::from_mat4(&m[SPINE]) * rotation;
        m[LOAD] = Mat4::from_rotation_translation(
            rotation,
            (a + b) * 0.5 + rotation * vec3(0., 0.54, 0.47),
        );
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    fn check_arms(m: &Palette, p: &Pivots) {
        assert_eq!(m[HIPS], Mat4::IDENTITY);
        for i in [LEFT_ARM, RIGHT_ARM] {
            let hinge = p[i + 1];
            let upper = m[i].transform_point3(hinge);
            let lower = m[i + 1].transform_point3(hinge);
            assert!(upper.distance(lower) < 0.001);
            assert!(
                m[i].transform_point3(p[i])
                    .distance(m[SPINE].transform_point3(p[i]))
                    < 0.001
            );
        }
    }

    #[test]
    fn both_rollers_follow_the_palms_and_reveal_a_single_unscaled_print() {
        let town = Village::decode(false);
        let actor = &town.0[LIN];
        let p = &actor.pivots;
        let paper: Vec<_> = actor
            .batches
            .iter()
            .flat_map(|b| &b.bind)
            .filter(|b| b.a as usize == LOAD && b.b as usize == FAR_ROLL)
            .collect();
        assert!(!paper.is_empty());
        let mut widest: f32 = 0.;
        let mut narrowest: f32 = 1.;
        for n in 0..=104 {
            let tick = 26 - (n.min(103) / 4);
            let dt = (n - 4 * (26 - tick)) as f32 * 0.25;
            let m = greet(p, 3.15, Some((Effect::Exchange, tick)), dt);
            check_arms(&m, p);
            let span = spread(&m);
            for (joint, arm, hand) in [(LOAD, RIGHT_ELBOW, PALM), (FAR_ROLL, LEFT_ELBOW, LEFT_HAND)]
            {
                let palm = m[arm].transform_point3(p[hand]);
                assert!(palm.distance(m[joint].transform_point3(Vec3::ZERO)) < 0.48);
            }
            widest = widest.max(span);
            narrowest = narrowest.min(span);
            for b in &paper {
                let uv = chart_uv(b, span) * vec2(1536., 1024.);
                assert!((1294.0..=1470.).contains(&uv.x));
                assert!((910.0..=1018.).contains(&uv.y));
                assert!((uv.x - 1382. - 174. * (b.weight - 0.5) * span).abs() < 0.001);
            }
        }
        assert!(widest > 0.98 && narrowest < 0.22);
    }

    #[test]
    fn trade_cycles_settle_without_dropping_the_parcel_or_losing_the_vial() {
        let town = Village::decode(true);
        let p = &town.0[WEN].pivots;
        for wen in [true, false] {
            let time = if wen { 7.9 } else { 8.8 };
            let mut last = trade(p, -0.01, wen);
            let mut high: f32 = 0.;
            for j in 0..=1000 {
                let m = trade(p, j as f32 * time / 1000., wen);
                check_arms(&m, p);
                let object = m[LOAD].w_axis.truncate();
                let right = m[RIGHT_ELBOW].transform_point3(p[PALM]);
                let left = m[LEFT_ELBOW].transform_point3(p[LEFT_HAND]);
                assert!(object.distance(last[LOAD].w_axis.truncate()) < 0.18);
                if wen {
                    assert!(object.distance(right) < 0.91);
                } else {
                    for (hand, side) in [(right, -1.), (left, 1.)] {
                        assert!(
                            hand.distance(m[LOAD].transform_point3(vec3(
                                side * 2.87,
                                -0.54,
                                -0.47
                            ))) < 0.01
                        );
                    }
                }
                high = high.max(object.y);
                last = m;
            }
            assert!(high > if wen { 28. } else { 24. });
        }
    }
}
