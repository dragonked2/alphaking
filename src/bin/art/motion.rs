//! Presentation only: cadence follows rendered travel instead of wall time.
//! Distances are measured after snapshot smoothing, so idle entities do not
//! walk in place while awaiting the next packet.
use lantern_vale::world::{Effect, Point};
use std::f32::consts::{PI, TAU};

/// Normalized release of the drawn string for aimed J and K.
pub const ARCHER_RELEASE: f32 = 0.29;
pub const STRIDE_DISTANCE: f32 = 124.;
pub const RUN_DISTANCE: f32 = 74.;
pub const RUN_TOUCHDOWN: f32 = 0.047;
pub const RUN_SUPPORT: f32 = 0.24;
pub const RUN_RESET: f32 = 0.42;

/// Touchdown origin and bearing in the actor's *current* frame. Only the
/// loaded foot needs a history, and the toe is free before the next plant.
#[derive(Clone, Copy)]
pub struct Footprint {
    pub leg: usize,
    pub origin: Point,
    pub yaw: f32,
}

/// One bounded transition from the previous posed support into the run.
/// Stored relative to the displayed actor: never exchanges authoritative
/// coordinates, and leaves the true distance-based footstep clock intact.
#[derive(Clone, Copy)]
pub struct Restart {
    pub run_cycle: f32,
    pub weight: f32,
    pub braking: f32,
    pub corner: f32,
    pub footprint: Option<Footprint>,
    pub origin: Point,
    pub yaw: f32,
    distance: f32,
    seconds: f32,
}

impl Restart {
    const DISTANCE: f32 = 18.;
    const SECONDS: f32 = 0.18;

    fn capture(stride: WalkMotion) -> Self {
        Self {
            run_cycle: stride.run_cycle,
            weight: stride.blend,
            braking: stride.braking,
            corner: stride.corner,
            footprint: stride.footprint,
            origin: Point::default(),
            yaw: 0.,
            distance: 0.,
            seconds: 0.,
        }
    }

    pub fn progress(self) -> f32 {
        (self.distance / Self::DISTANCE)
            .max(self.seconds / Self::SECONDS)
            .clamp(0., 1.)
    }

    fn step(mut self, dx: f32, dz: f32, turn: f32, travel: f32, dt: f32) -> Option<Self> {
        self.distance += travel;
        self.seconds += dt;
        if self.progress() >= 1. {
            return None;
        }
        let (s, c) = turn.sin_cos();
        self.origin = Point::new(
            dx + c * self.origin.x + s * self.origin.z,
            dz - s * self.origin.x + c * self.origin.z,
        );
        self.yaw += turn;
        Some(self)
    }
}

#[derive(Clone, Copy, Default)]
pub struct WalkMotion {
    pub cycle: f32,
    pub run_cycle: f32,
    pub blend: f32,
    /// Progress of one settling step. Zero while travelling and once idle.
    pub braking: f32,
    /// Signed, decaying contribution of recent heading changes. Only
    /// HeroMotion supplies this, and it never enters simulation input.
    pub corner: f32,
    pub footprint: Option<Footprint>,
    pub restart: Option<Restart>,
}
impl WalkMotion {
    pub fn update(&mut self, previous: Point, current: Point, dt: f32) {
        let distance = previous.distance(current);
        if !distance.is_finite() || distance > 72. {
            // Retire the moving pose after a dash snap, zone start, or respawn.
            self.blend = 0.;
            self.braking = 0.;
            self.corner = 0.;
            self.footprint = None;
            self.restart = None;
            return;
        }
        let dt = dt.clamp(0.001, 0.08);
        self.cycle = (self.cycle + distance / STRIDE_DISTANCE).fract();
        // The courier uses a running gait rather than the background walk.
        self.run_cycle = (self.run_cycle + distance / RUN_DISTANCE).fract();
        let speed = distance / dt;
        let target = ((speed - 5.) / 75.).clamp(0., 1.);
        if target == 0. {
            // Keep both accumulated phases purely distance-driven. Recover
            // the departure stride from linear weight and stop progress, so
            // different frame intervals produce the same settling step.
            let progress = self.braking + dt / 0.28;
            if progress >= 1. || self.blend <= 0. {
                self.braking = 0.;
                self.blend = 0.;
            } else {
                self.blend *= (1. - progress) / (1. - self.braking);
                self.braking = progress;
            }
        } else {
            self.braking = 0.;
            let rate = if target > self.blend { 14. } else { 10. };
            self.blend += (target - self.blend) * (1. - (-dt * rate).exp());
        }
    }
}

/// Display heading is independent of the simulation's aim and movement.
pub struct HeroMotion {
    pub stride: WalkMotion,
    yaw: f32,
}

impl HeroMotion {
    pub fn new(heading: Point) -> Self {
        Self {
            stride: WalkMotion::default(),
            yaw: heading.x.atan2(heading.z),
        }
    }

    pub fn update(
        &mut self,
        previous: Point,
        current: Point,
        heading: Point,
        effect: Option<Effect>,
        dt: f32,
    ) {
        let previous_yaw = self.yaw;
        let prior = self.stride;
        self.stride.update(previous, current, dt);
        self.turn(previous, current, heading, effect, dt);
        self.stride.footprint = self.contact(previous, current, previous_yaw, effect);
        self.stride.restart = self.restart(prior, previous, current, previous_yaw, effect, dt);
    }

    fn restart(
        &self,
        prior: WalkMotion,
        previous: Point,
        current: Point,
        previous_yaw: f32,
        effect: Option<Effect>,
        dt: f32,
    ) -> Option<Restart> {
        let travel = previous.distance(current);
        if !travel.is_finite() || travel > RUN_DISTANCE * RUN_SUPPORT || authoritative_pose(effect)
        {
            return None;
        }
        let dt = dt.clamp(0.001, 0.08);
        let starts_moving = travel / dt > 9. && (prior.blend <= 0.001 || prior.braking > 0.);
        let source = prior
            .restart
            .or_else(|| starts_moving.then(|| Restart::capture(prior)))?;
        let (sin, cos) = self.yaw.sin_cos();
        let x = previous.x - current.x;
        let z = previous.z - current.z;
        let turn = (previous_yaw - self.yaw + PI).rem_euclid(TAU) - PI;
        source.step(x * cos - z * sin, x * sin + z * cos, turn, travel, dt)
    }

    // Integrate the same smoothed path that the renderer uses, rather than
    // extrapolating speed or trusting that the cast direction is the path.
    // An actor can turn while the last snapshot is still being approached.
    fn contact(
        &self,
        previous: Point,
        current: Point,
        previous_yaw: f32,
        effect: Option<Effect>,
    ) -> Option<Footprint> {
        let stride = self.stride;
        let phase = (stride.run_cycle - RUN_TOUCHDOWN).rem_euclid(1.);
        let leg = usize::from(phase >= 0.5);
        let age = phase - 0.5 * leg as f32;
        let travel = previous.distance(current);
        if stride.blend <= 0.
            || age >= RUN_RESET
            || !travel.is_finite()
            || travel > RUN_DISTANCE * RUN_SUPPORT
            || effect == Some(Effect::Dash)
        {
            return None;
        }
        let (sin, cos) = self.yaw.sin_cos();
        let x = previous.x - current.x;
        let z = previous.z - current.z;
        let dx = x * cos - z * sin;
        let dz = x * sin + z * cos;
        let turn = (previous_yaw - self.yaw + PI).rem_euclid(TAU) - PI;
        let since = age * RUN_DISTANCE;
        if travel > 0. && since <= travel + 0.0001 {
            // Contact can fall between displayed frames, especially on Low.
            let f = (since / travel).min(1.);
            Some(Footprint {
                leg,
                origin: Point::new(dx * f, dz * f),
                yaw: turn * f,
            })
        } else {
            let old = stride.footprint.filter(|old| old.leg == leg)?;
            let (s, c) = turn.sin_cos();
            Some(Footprint {
                leg,
                origin: Point::new(
                    dx + c * old.origin.x + s * old.origin.z,
                    dz - s * old.origin.x + c * old.origin.z,
                ),
                yaw: old.yaw + turn,
            })
        }
    }

    fn turn(
        &mut self,
        previous: Point,
        current: Point,
        heading: Point,
        effect: Option<Effect>,
        dt: f32,
    ) {
        let dt = dt.clamp(0., 0.08);
        let release = 8.8;
        let ease = (-release * dt).exp();
        self.stride.corner *= ease;
        if self.stride.corner.abs() < 0.001 {
            self.stride.corner = 0.;
        }
        if !heading.x.is_finite() || !heading.z.is_finite() || heading.x.hypot(heading.z) < 0.005 {
            return;
        }
        let aim = heading.x.atan2(heading.z);
        if previous.distance(current) > 72. || authoritative_pose(effect) {
            self.stride.corner = 0.;
            // No visual lag for a cast or guard. Its geometry remains server-owned.
            self.yaw = aim;
            return;
        }
        let delta = (aim - self.yaw + PI).rem_euclid(TAU) - PI;
        if delta.abs() < 0.008 {
            self.yaw = aim;
            return;
        }
        // Frame-rate independent with a brisk turn while running.
        let rate = 19. + 8. * self.stride.blend;
        let remainder = (-rate * dt).exp();
        // Integrate angular velocity over this frame with an exponential
        // release. The same corner at 30 or 120 Hz gives the same lean.
        let weight = 1.12 * rate * delta * (ease - remainder) / (rate - release);
        self.stride.corner = (self.stride.corner + weight).clamp(-1., 1.);
        self.yaw = (self.yaw + delta * (1. - remainder) + PI).rem_euclid(TAU) - PI;
    }

    pub fn facing(&self) -> Point {
        let (x, z) = self.yaw.sin_cos();
        Point::new(x, z)
    }
}

fn authoritative_pose(effect: Option<Effect>) -> bool {
    matches!(
        effect,
        Some(
            Effect::Strike
                | Effect::Art
                | Effect::SecondArt
                | Effect::Dash
                | Effect::Guard
                | Effect::Parry
        )
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phase_depends_on_distance_and_blends_back_to_idle() {
        let mut a = WalkMotion::default();
        let mut b = WalkMotion::default();
        for i in 0..8 {
            a.update(
                Point::new(i as f32 * 7., 0.),
                Point::new((i + 1) as f32 * 7., 0.),
                0.04,
            );
        }
        for i in 0..4 {
            b.update(
                Point::new(i as f32 * 14., 0.),
                Point::new((i + 1) as f32 * 14., 0.),
                0.08,
            );
        }
        assert!((a.cycle - b.cycle).abs() < 0.001);
        assert!((a.run_cycle - b.run_cycle).abs() < 0.001);
        assert!(a.blend > 0.75);
        let p = Point::new(56., 0.);
        for _ in 0..12 {
            a.update(p, p, 0.05);
        }
        assert_eq!(a.blend, 0.);
        assert!((a.cycle - b.cycle).abs() < 0.001);
    }

    #[test]
    fn large_snapshot_jump_does_not_spin_animation() {
        let mut a = WalkMotion {
            cycle: 0.35,
            run_cycle: 0.19,
            blend: 0.87,
            braking: 0.13,
            corner: 0.94,
            footprint: None,
            restart: None,
        };
        a.update(Point::default(), Point::new(850., 550.), 0.03);
        assert_eq!(a.cycle, 0.35);
        assert_eq!(a.run_cycle, 0.19);
        assert_eq!(a.blend, 0.);
    }
    #[test]
    fn hero_turns_shortest_way_across_the_heading_seam() {
        let heading = |angle: f32| Point::new(angle.sin(), angle.cos());
        let p = Point::default();
        let mut motion = HeroMotion::new(heading(179_f32.to_radians()));
        motion.update(p, p, heading(-179_f32.to_radians()), None, 0.016);
        assert!(motion.facing().z < -0.999);
        assert!(motion.facing().x.abs() < 0.02);
    }

    #[test]
    fn hero_turn_is_frame_independent_at_rest_and_not_delayed_on_cast() {
        let p = Point::default();
        let start = Point::new(0., 1.);
        let aim = Point::new(1., 0.);
        let mut a = HeroMotion::new(start);
        let mut b = HeroMotion::new(start);
        a.update(p, p, aim, None, 0.032);
        for _ in 0..2 {
            b.update(p, p, aim, None, 0.016);
        }
        assert!(a.facing().distance(b.facing()) < 0.00001);
        assert!(a.facing().distance(aim) > 0.2);
        a.update(p, p, aim, Some(Effect::Strike), 0.016);
        assert!(a.facing().distance(aim) < 0.00001);
    }

    #[test]
    fn hero_snap_and_zero_heading_do_not_churn_the_pose() {
        let p = Point::default();
        let mut motion = HeroMotion::new(Point::new(1., 0.));
        motion.update(p, p, Point::default(), None, 0.016);
        assert!(motion.facing().x > 0.999);
        motion.update(p, Point::new(500., 300.), Point::new(0., -1.), None, 0.016);
        assert!(motion.facing().z < -0.999);
        assert_eq!(motion.stride.blend, 0.);
    }
}

#[cfg(test)]
mod steering_tests {
    use super::*;
    #[test]
    fn bend_uses_shortest_signed_arc_then_releases_after_heading_settles() {
        let h = |r: f32| Point::new(r.sin(), r.cos());
        let p = Point::default();
        let mut a = HeroMotion::new(h(0.));
        let mut b = HeroMotion::new(h(0.));
        a.update(p, p, h(1.45), None, 0.064);
        for _ in 0..4 {
            b.update(p, p, h(-1.45), None, 0.016);
        }
        assert!(a.stride.corner > 0.7);
        assert!((a.stride.corner + b.stride.corner).abs() < 0.0001);
        for _ in 0..64 {
            a.update(p, p, h(1.45), None, 0.016);
        }
        assert_eq!(a.stride.corner, 0.);
        b.update(p, p, h(-0.6), Some(Effect::Strike), 0.016);
        assert_eq!(b.stride.corner, 0.);
        b.update(p, Point::new(151., 0.), h(3.), None, 0.016);
        assert_eq!(b.stride.corner, 0.);
        let mut seam = HeroMotion::new(h(3.13));
        seam.update(p, p, h(-3.13), None, 0.016);
        assert!((0.0..0.018).contains(&seam.stride.corner));
    }
}
