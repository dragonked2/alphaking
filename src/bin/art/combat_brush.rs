//! Live equipment strokes. Each point is an endpoint of the actual world
//! model, never a screen position, predicted swing or new damage volume.
use super::*;

const SAMPLES: usize = 10;
#[derive(Clone, Copy, Default)]
struct Endpoints {
    at: f32,
    pair: [Vec3; 2],
}

#[derive(Default)]
pub(super) struct Wake {
    key: Option<(School, u8)>,
    line: [Endpoints; SAMPLES],
    used: usize,
}

impl Wake {
    fn feed(&mut self, school: School, combo: u8, t: f32, pair: [Vec3; 2], small: bool) {
        if self.key != Some((school, combo)) {
            self.used = 0;
            self.key = Some((school, combo));
        }
        let p = Endpoints { at: t, pair };
        if !t.is_finite() || !pair.iter().all(|v| v.is_finite()) || pair[0].distance(pair[1]) > 48.
        {
            self.used = 0;
            return;
        }
        if self.used > 0 {
            let previous = self.line[self.used - 1];
            // No bridge from a teleported actor, replay, or unrelated cast.
            if t < previous.at
                || t - previous.at > 0.23
                || (0..2).any(|i| pair[i].distance(previous.pair[i]) > 47.)
            {
                self.used = 0;
            } else if t == previous.at
                || (self.used > 1
                    && t - self.line[self.used - 2].at < if small { 0.056 } else { 0.031 })
            {
                self.line[self.used - 1] = p;
                return;
            }
        }
        let capacity = if small { 6 } else { SAMPLES };
        let mut first = (self.used + 1).saturating_sub(capacity);
        while first < self.used && t - self.line[first].at > 0.28 {
            first += 1;
        }
        self.line.copy_within(first..self.used, 0);
        self.used -= first;
        self.line[self.used] = p;
        self.used += 1;
    }
}

impl FightFx {
    pub(super) fn socket_pass(
        &mut self,
        h: &Hero,
        fx: Effect,
        phase: f32,
        pair: Option<[Vec3; 2]>,
        small: bool,
        sparse: bool,
        power: f32,
    ) -> bool {
        let Some(clock) = self.clocks.iter_mut().find(|c| c.id == h.id) else {
            return false;
        };
        let wake = &mut clock.wake;
        let Some(pair) = pair.filter(|_| {
            !sparse
                && !self.quiet
                && matches!(fx, Effect::Strike | Effect::Art | Effect::Parry)
                && phase < 0.74
        }) else {
            wake.used = 0;
            return false;
        };
        wake.feed(h.school, h.combo, phase, pair, small);
        if wake.used < 2 {
            return false;
        }
        // Build from the outside in. Jade has one cut face, the two fan
        // ribs bank as a pair, the staff caps counter-rotate independently.
        let n = wake.used;
        let line = wake.line;
        let moving = (0..2).any(|i| pair[i].distance_squared(line[0].pair[i]) > 0.72);
        if !moving {
            return false;
        }
        let scale = if fx == Effect::Strike && h.combo == 0 {
            0.24
        } else if fx == Effect::Art {
            0.58
        } else {
            0.89
        };
        let weight = scale * power * (1. - ease((phase - 0.53) / 0.21));
        for tip in [1, 0] {
            let (color, width) = match (h.school, tip) {
                (School::JadeBlade, 0) => break,
                (School::JadeBlade, _) => (JADE, if h.combo == 3 { 13. } else { 9. }),
                (School::MistFan, 1) => (MIST, 4.9),
                (School::MistFan, _) => (PEARL, 3.8),
                (School::StoneStaff, 1) => (BRONZE, 6.5),
                (School::StoneStaff, _) => (IVORY, 4.1),
            };
            let section = |i: usize| {
                let point = line[i];
                let p = point.pair[tip];
                let inward = point.pair[1 - tip] - p;
                let run = (point.at - line[0].at) / (phase - line[0].at).max(0.001);
                let edge = inward.normalize_or_zero()
                    * (width * (0.23 + 0.77 * run)).min(inward.length() * 0.48);
                let ink = weight * ease(run) * (1. - (phase - point.at) / 0.28);
                (p, p + edge * 0.22, p + edge, ink)
            };
            let mut prev = section(0);
            for i in 1..n {
                let next = section(i);
                let (a, b, c, lo) = prev;
                let (d, e, f, hi) = next;
                self.quad([a, b, e, d], color, [0., lo, hi, 0.], [-1., 0., 0., -1.]);
                self.quad([b, c, f, e], color, [lo, 0., 0., hi], [0., 1., 1., 0.]);
                prev = next;
            }
        }
        true
    }

    /// A travelling specular accent, not another full-size synthetic swing.
    /// It follows the actual equipment and therefore also works on a
    /// single-frame sample when the previous stroke was culled.
    pub(super) fn glint(
        &mut self,
        school: School,
        [a, b]: [Vec3; 2],
        facing: Vec3,
        t: f32,
        pigment: Color,
        intensity: f32,
    ) {
        let along = (b - a).normalize_or(Vec3::Y);
        let side = vec3(facing.z, 0., -facing.x);
        let plane = along.cross(side).normalize_or(Vec3::Y);
        let across = plane.cross(along).normalize_or(side);
        let ink = intensity * (0.3 + 0.7 * arch(t));
        let edge = |at: f32| a.lerp(b, at);
        match school {
            School::JadeBlade => {
                // Short, raked reflection runs from guard to tip. Both
                // sides remain visible even when the edge goes end-on.
                let p = edge(0.14 + 0.72 * t);
                let edge_ink = Color::new(0.94, 0.98, 0.89, 1.);
                let bevel = (a.distance(b) * 0.175).clamp(0.6, 4.2);
                for sign in [-1., 1.] {
                    self.brush(4, pigment, ink * 0.78, |u| {
                        let span = 2. * u - 1.;
                        (
                            p + along * (span * bevel) + (across * sign + plane * span) * 0.77,
                            (plane + across * sign) * 1.64,
                        )
                    });
                }
                // A separate, pale temper line gives the reflection a
                // clear blade edge at exploration zoom. Cross-surface offset
                // only: its silhouette remains bonded to the real sockets.
                self.brush(3, edge_ink, ink * 0.87, |u| {
                    (
                        p + along * ((2. * u - 1.) * bevel * 1.22) + across * 0.62,
                        plane * (0.67 + 0.50 * arch(u)) + across * 0.26,
                    )
                });
                let fall = arch(t);
                if fall > 0.01 {
                    let tip = b + along * 0.65;
                    self.quad(
                        [
                            tip,
                            tip - along * (2.9 + 1.8 * fall) + across * 1.9,
                            tip - along * (5. + 2. * fall),
                            tip - along * (2.9 + 1.8 * fall) - across * 1.9,
                        ],
                        edge_ink,
                        [ink * fall * 0.82, ink * fall * 0.51, 0., ink * fall * 0.51],
                        [0., -0.7, 1., 0.7],
                    );
                }
            }
            School::MistFan => {
                // Rim can be barely two units long while still folded.
                // Follow both real outside ribs rather than the wrist.
                let width = (a.distance(b) / 18.).min(1.);
                self.brush(7, pigment, ink * width, |u| {
                    (
                        edge(0.03 + 0.94 * u) + facing * (arch(u) * width * (1. + 6. * t)),
                        (across + plane * 0.62) * 1.7,
                    )
                });
            }
            School::StoneStaff => {
                // The wooden shaft stays matte. Inlaid cap faces catch a
                // load-bearing flash instead of a spinning tube of light.
                let p = edge(0.08 + 0.84 * t);
                for k in 0..4 {
                    let theta = TAU * (k as f32 / 4.0 + 0.04);
                    let axis = across * theta.cos() + plane * theta.sin();
                    let lip = p + axis * 1.45;
                    let stone = p - along * 2.6 + axis * 0.34;
                    self.quad(
                        [p + along * 2.1, lip, stone, p - axis * 0.24],
                        if k % 2 == 0 { pigment } else { IVORY },
                        [0., ink * 0.83, ink * 0.50, 0.],
                        [0.9, 0.0, 0.19, 1.],
                    );
                }
                self.brush(2, pigment, ink * 0.63, |u| {
                    (
                        p + along * ((u * 2. - 1.) * 4.6),
                        plane * 1.1 + across * 0.54,
                    )
                });
            }
        }
    }

    /// K has one world-space release. Prior to that frame, reflections
    /// follow the real moving equipment. Afterward the advancing wave
    /// cannot be steered by turning or dragged back by a running model.
    pub(super) fn primary(
        &mut self,
        h: &Hero,
        at: Point,
        facing: Vec3,
        t: f32,
        power: f32,
        pair: Option<[Vec3; 2]>,
        small: bool,
        sparse: bool,
        n: usize,
    ) {
        let side = vec3(facing.z, 0., -facing.x);
        let deck = if (834.0..956.0).contains(&at.x) {
            9.5
        } else {
            4.
        };
        let chest = pos(at, deck + 21.);
        let (catch, tint, fallback) = match h.school {
            School::JadeBlade => (0.215, JADE, chest + facing * 41.),
            School::MistFan => (0.238, MIST, chest + facing * 20.),
            School::StoneStaff => (0.215, BRONZE, pos(at, deck) + facing * 9. - side * 2.),
        };
        if !self.quiet && t < catch {
            let gather = ease(t / catch);
            if let Some(ends) = pair.filter(|_| !sparse) {
                let glint = if h.school == School::StoneStaff {
                    1. - gather
                } else {
                    gather
                };
                self.glint(h.school, ends, facing, glint, tint, power);
            } else {
                // No pose sample (remote/culled): keep the lead-in small.
                let base = if h.school == School::StoneStaff {
                    fallback
                } else {
                    chest + facing * 12.
                };
                self.sweep(
                    base,
                    facing.x.atan2(facing.z),
                    2.0,
                    6. + 5. * gather,
                    3.,
                    2.,
                    tint,
                    power * 0.6,
                    n,
                );
            }
            return;
        }

        let mut source = self.release_point(h, t, pair, fallback);
        let mut dir = facing;
        if let Some(clock) = self.clocks.iter_mut().find(|c| c.id == h.id) {
            // Pin even the fallback when skipping the contact key at low
            // FPS; do not switch emitters halfway through the same release.
            source = clock.contact[0].get_or_insert((source, t)).0;
            dir = clock.contact[1].get_or_insert((dir, t)).0;
        }
        let yaw = dir.x.atan2(dir.z);
        let phase = if self.quiet {
            0.42
        } else {
            ((t - catch) / (1. - catch)).clamp(0., 1.)
        };
        let out = 1. - (1. - phase).powi(3);
        let decay = 1. - ease((phase - 0.60) / 0.4);
        let power = power * decay;
        match h.school {
            School::JadeBlade => {
                // The very first arc fits the live tip. The cyan body
                // then lags behind the brighter steel edge of the turning cut.
                let root = source - dir * 39.;
                let twist = 0.62 + 2.32 * out;
                let section = |u: f32, inner: f32| {
                    let bow = arch(u);
                    let angle = yaw + 0.39 * out + (u - 0.5) * twist + 0.19 * bow * out;
                    let axis = radial(angle);
                    let roll = (u - 0.34) * (1.1 + out);
                    let rib = axis * roll.cos() + Vec3::Y * roll.sin();
                    let edge = root
                        + axis * (39. + 35. * out + bow * (4. + 9. * out))
                        + Vec3::Y * ((u - 0.5) * (5. + 28. * out) + bow * 9. * out);
                    (edge - rib * (inner * bow), rib)
                };
                // A dense silver lip leads; the air behind it has the
                // dusty opacity of a fast cut, not a second jade blade.
                self.brush(n, Color::new(0.70, 0.76, 0.74, 1.), power * 0.93, |u| {
                    let (p, rib) = section(u, 0.);
                    (p, rib * (1.2 + 1.45 * arch(u)))
                });
                if !sparse {
                    self.brush(n, DUST, power * (0.36 + 0.21 * arch(phase)), |u| {
                        let (p, rib) = section(u, 3.9 + 9.1 * out);
                        (p, rib * (1.65 + 3.75 * arch(u) * out))
                    });
                    if !self.quiet && phase < 0.66 {
                        // Pressure reaches the floor after the leading edge.
                        // Broken concave scratches stay low and leave gaps,
                        // so they cannot resemble another warning perimeter.
                        let y = if (834.0..956.0).contains(&source.x) {
                            8.8
                        } else {
                            2.7
                        };
                        let floor = vec3(root.x, y, root.z);
                        for j in 0..if small { 2 } else { 3 } {
                            let q = j as f32 * 0.29;
                            self.brush(3, DUST, power * (0.24 + arch(phase) * 0.34), |u| {
                                let a = yaw + (q + u * 0.23 - 0.52) * (1.90 + out);
                                let d = radial(a);
                                (
                                    floor + d * (36. + out * 31. + arch(u) * 4.8),
                                    d * (1.4 + 1.3 * arch(u)) + Vec3::Y * 0.62,
                                )
                            });
                        }
                        let (lead, _) = section(0.73, 0.);
                        self.sparks(
                            lead,
                            yaw + 0.48,
                            phase,
                            if small { 2 } else { 4 },
                            IVORY,
                            power * arch((phase / 0.66).clamp(0., 1.)) * 0.44,
                        );
                    }
                }
            }
            School::MistFan => {
                // A spectator without a resolved arrow trace may see the
                // bow recoil but never guesses a target or draws a long ray.
                let cast_side = vec3(dir.z, 0., -dir.x);
                let nock = source - dir * 4.0;
                for turn in [-1., 1.] {
                    self.brush(if sparse { 2 } else { n.min(6) }, MIST, power * 0.56, |u| {
                        let c = u * 2. - 1.;
                        (
                            nock + cast_side * (5.4 * c) + Vec3::Y * (turn * 4.9 * arch(u))
                                - dir * ((1.7 + 2.45 * out) * arch(u)),
                            (cast_side + Vec3::Y * turn) * (0.84 + arch(u) * 0.84),
                        )
                    });
                }
            }
            School::StoneStaff => {
                // The inner propagating fault starts where the cap plants.
                // The outer front breaks into curved banks rather than a
                // standing gold wall around the actor or their target.
                let r = 7. + 57. * out;
                // Planted mallet: dark oblique pressure sectors push
                // chalk outward under the trace. Keep the center clear.
                let sectors = if sparse { 4 } else { 6 };
                for j in 0..sectors {
                    let turn = yaw + TAU * j as f32 / sectors as f32;
                    let width = TAU / sectors as f32 * 0.72;
                    self.brush(if sparse { 2 } else { 3 }, DUST, power * 0.57, |u| {
                        let ray = radial(turn + (u - 0.5) * width);
                        let front = r + 1.2 * arch(u) - 1.5 * (u * TAU).sin();
                        (
                            source + ray * front + Vec3::Y * (0.42 + arch(u) * (1.3 + 1.2 * out)),
                            ray * (2.4 + 2.4 * arch(u)) + Vec3::Y * (0.74 + arch(u)),
                        )
                    });
                }
                if !sparse {
                    // Six radial seal cuts, like etched channels in
                    // the court floor. They form a legible secondary motif
                    // under the travelling ring instead of a second wall.
                    let glyph = Color::new(0.72, 0.67, 0.80, 1.);
                    let remain = (1. - out).clamp(0., 1.);
                    let signs = if small { 4 } else { 6 };
                    for i in 0..signs {
                        let a = yaw + TAU * i as f32 / signs as f32;
                        let forward = radial(a);
                        let side = vec3(forward.z, 0., -forward.x);
                        let foot = source + forward * (12. + 26. * out) + Vec3::Y * 1.1;
                        let ink = power * (0.22 + 0.65 * remain);
                        for sign in [-1., 1.] {
                            let rib = side * sign;
                            self.brush(1, glyph, ink, |u| {
                                let point = foot
                                    + forward * (8. * u)
                                    + rib * (4.7 * (1. - u) + 1.75 * arch(u));
                                (point, Vec3::Y * 0.52 + rib * 1.83)
                            });
                        }
                        self.brush(1, IVORY, ink * 0.81, |u| {
                            (
                                foot + forward * 3.55 + side * (2. * u - 1.) * 3.55,
                                forward * 0.96 + Vec3::Y * 0.45,
                            )
                        });
                    }
                    for j in 0..4 {
                        let theta = yaw + 0.18 + j as f32 * PI * 0.5;
                        let width = if j % 2 == 0 { 1.10 } else { 0.88 };
                        self.brush(
                            if small { 3 } else { 5 },
                            if j % 2 == 0 {
                                Color::new(0.68, 0.64, 0.76, 1.)
                            } else {
                                Color::new(0.77, 0.68, 0.50, 1.)
                            },
                            power * (0.72 - 0.22 * j as f32 / 3.),
                            |u| {
                                let axis = radial(theta + (u - 0.5) * width - 0.25 * out);
                                let curl = arch(u);
                                let wobble = (u * 7. + j as f32 * 2.3).sin() * 1.08 * out;
                                let p = source
                                    + axis * (r - 2.6 + wobble - 6.2 * curl * out)
                                    + Vec3::Y * (0.45 + curl * (1.9 + 5.1 * arch(out)));
                                (p, axis * (2.3 + curl * 1.8) + Vec3::Y * (1.2 + curl * 2.0))
                            },
                        );
                    }
                    if phase < 0.63 {
                        self.ground_chips(source, yaw, phase / 0.63, small, power * 0.72, BRONZE);
                    }
                }
            }
        }
    }

    /// Guard starts with seven live ticks but the animation is eight.
    /// Its final unspent tick is not evidence of a block. Only Parry
    /// (which also covers an absorbed Vow) gets the opening gold split.
    pub(super) fn response(
        &mut self,
        h: &Hero,
        fx: Effect,
        chest: Vec3,
        dir: Vec3,
        t: f32,
        power: f32,
        small: bool,
        sparse: bool,
        sockets: Option<[Vec3; 2]>,
    ) {
        let clear = fx == Effect::Parry;
        let caught = !clear && h.guard_ticks == 0;
        if caught && h.effect_ticks <= 1 {
            return;
        }
        let side = vec3(dir.z, 0., -dir.x);
        let f = ease((t - 0.05) / 0.52);
        let spread = if clear {
            1. + 0.54 * f
        } else if caught {
            0.92 - 0.35 * f
        } else {
            0.82 + 0.18 * ease(t / 0.26)
        };
        let depth = if clear {
            17. + 15. * f
        } else if caught {
            15. - 5. * f
        } else {
            17.
        };
        let anchor = chest + dir * depth;
        let n = if sparse {
            4
        } else if small {
            7
        } else {
            11
        };
        let tint = if caught {
            DUST
        } else if clear {
            IVORY
        } else {
            match h.school {
                School::JadeBlade => JADE,
                School::MistFan => MIST,
                School::StoneStaff => BRONZE,
            }
        };
        let ink = power * if clear { 0.94 } else { 0.76 };
        if let Some([a, b]) = sockets.filter(|_| !self.quiet && !sparse) {
            // The stance follows the actual guard. Once the simulation
            // confirms a deflection, leave its glint where contact happened
            // rather than dragging the flash round with the player.
            let along = (b - a).normalize_or(Vec3::Y);
            let hinge = match h.school {
                School::JadeBlade => 0.47,
                School::MistFan => 0.58,
                School::StoneStaff => 0.54,
            };
            let mut centre = a.lerp(b, hinge);
            let mut axis = along;
            if (clear || caught)
                && let Some(c) = self.clocks.iter_mut().find(|c| c.id == h.id)
            {
                centre = c.contact[0].get_or_insert((centre, t)).0;
                axis = c.contact[1].get_or_insert((axis, t)).0;
            }
            let lateral = Vec3::Y.cross(axis).normalize_or(Vec3::X);
            let plane = axis.cross(lateral).normalize_or(Vec3::Z);
            let width = (a.distance(b) * 0.34).min(13.);
            let release = if clear {
                1.
            } else if caught {
                -0.42
            } else {
                0.
            };
            let load = ease(t / 0.18);
            let fade = 1. - ease((t - 0.56) / 0.30);
            for sign in [-1., 1.] {
                // Two tight engraved rails track the guarding implement.
                // Gold opens outward on parry; a spent guard folds inward.
                let out = (lateral * sign + plane * 0.68).normalize();
                self.brush(n, tint, ink * fade, |u| {
                    let run = 2. * u - 1.;
                    let rim = arch(u) * (1.5 + 2.5 * load);
                    let p = centre
                        + axis * (width * run)
                        + out * (rim + release * f * (6. + 4. * u))
                        + plane * (release * run * 5. * f);
                    (p, (out + plane * 0.32) * (1.7 + 0.8 * arch(u)))
                });
                if clear || caught {
                    let reach = if clear { 15. } else { 6. };
                    self.brush(if small { 3 } else { 5 }, tint, ink * fade, |u| {
                        let p = centre
                            + axis * sign * (u * reach + 4. * f)
                            + out * (u * release * (8. + f * 5.))
                            - Vec3::Y * (f * f * if clear { 2. } else { 7. });
                        (p, (plane - out * 0.61) * 1.8)
                    });
                }
            }
            if clear {
                self.sparks(
                    centre,
                    axis.x.atan2(axis.z),
                    t,
                    if small { 3 } else { 7 },
                    IVORY,
                    ink * fade,
                );
            }
            return;
        }
        for sign in [-1., 1.] {
            self.brush(n, tint, ink, |u| {
                let v = 2. * u - 1.;
                let (x, y, basis) = match h.school {
                    // An inward V catches the redirection on its diagonal.
                    School::JadeBlade => (
                        6. + 11. * u,
                        v * 18. + sign * 4.,
                        side * (sign * 0.85) - Vec3::Y * 0.35,
                    ),
                    // Two curving leaves hinge away from the face.
                    School::MistFan => {
                        let a = 0.09 + u * 2.34;
                        (
                            18. * a.sin(),
                            17. * a.cos(),
                            side * sign * a.sin() + Vec3::Y * a.cos(),
                        )
                    }
                    // Brackets with flat catches at either cap.
                    School::StoneStaff => (
                        17. - (v.abs() - 0.6).max(0.) * 24.,
                        v * 14.,
                        side * sign + Vec3::Y * (v * 0.4),
                    ),
                };
                let kick = if clear { 8. * f } else { 0. };
                let p = anchor + side * (sign * (x * spread + kick)) + Vec3::Y * y
                    - dir * (arch(u) * 3.);
                (p, (basis + dir * 0.34) * if clear { 4.3 } else { 3.2 })
            });
        }
        if sparse {
            return;
        }
        if clear {
            // Two narrow diverging cuts confirm the result even without
            // colour or sparks. No implied strike back at a remote foe.
            for sign in [-1., 1.] {
                self.brush(n, IVORY, ink * (1. - 0.75 * f), |u| {
                    let p =
                        anchor + side * (sign * (u * 21. + 4. * f)) + Vec3::Y * ((u - 0.5) * 20.)
                            - dir * u * 8.;
                    (p, (side * sign - Vec3::Y) * 2.3)
                });
            }
            self.sparks(
                anchor,
                dir.x.atan2(dir.z),
                t,
                if small { 3 } else { 7 },
                IVORY,
                ink * 0.73,
            );
        } else if caught {
            self.brush(n, DUST, ink, |u| {
                (
                    anchor + side * ((u - 0.5) * 27.) - Vec3::Y * (6. * f),
                    Vec3::Y * 3.,
                )
            });
        }
    }
}
