//! Keep a telegraphed action, its actor and a single on-model accent on one
//! clock. We never decide a hit from proximity, overlap or the observer's aim.
use super::super::humans::ReedSockets;
use super::*;
use lantern_vale::world::Telegraph;

pub struct ReedPhase {
    pub facing: Vec2,
    pub subtick: f32,
}

#[derive(Clone, Copy)]
pub(super) struct Cadence {
    mark: Option<Telegraph>,
    axis: Vec2,
    release: Option<f32>,
    hit: u8,
    launch: Option<Vec3>,
    pub(super) sub: f32,
    pub(super) seen: bool,
}

impl FightFx {
    /// Sample before deforming the actor. A Cutter or Sapper should not
    /// spin after the camera owner if another player drew the warning.
    pub fn raider_phase(&mut self, e: &Foe, at: Point, facing: Vec2) -> ReedPhase {
        let idle = ReedPhase {
            facing,
            subtick: 0.,
        };
        let Some(slot) = self.cadences.get_mut(e.id) else {
            return idle;
        };
        if e.hp == 0 || e.raider_role().is_none() {
            *slot = None;
            return idle;
        }
        let mark = e
            .telegraph
            .filter(|m| m.kind == AttackKind::RaiderSwing && m.ticks > 0);
        let release = e.raider_recovery();
        if mark.is_none() && release.is_none() && e.hit == 0 {
            *slot = None;
            return idle;
        }
        let mut c = slot.unwrap_or(Cadence {
            mark: None,
            axis: facing,
            release: None,
            hit: 0,
            launch: None,
            sub: 0.,
            seen: true,
        });
        if let Some(m) = mark {
            let locked = m.wind_lane().map_or_else(
                || vec2(m.at.x - e.at.x, m.at.z - e.at.z),
                |(d, _)| vec2(d.x, d.z),
            );
            if c.release.is_some()
                || c.mark
                    .is_none_or(|old| old.at != m.at || m.ticks > old.ticks)
            {
                c.launch = None;
                c.axis = locked.normalize_or(facing);
                c.sub = 0.;
            }
            if c.mark.is_none_or(|old| old.ticks != m.ticks) {
                c.sub = 0.;
            }
            c.mark = Some(m);
        } else if release.is_none() {
            // Interrupted, not a release. Discard any stored destination.
            c.launch = None;
            c.mark = None;
            c.axis = facing;
        } else if at.distance(e.at) > 52. {
            // A discontinuous displayed root is not a visible follow-through.
            c.mark = None;
            c.launch = None;
            c.axis = facing;
        }
        if e.hit != c.hit || c.release != release {
            c.sub = 0.;
        }
        c.release = release;
        c.hit = e.hit;
        c.seen = true;
        *slot = Some(c);
        let mut look = c.axis;
        if let Some(t) = release {
            // The cast is spent, not a new tracking attack. Only start the
            // return glance as the shoulders uncoil, by the shortest arc.
            let twist = look.perp_dot(facing).atan2(look.dot(facing));
            look = Vec2::from_angle(twist * ease((t + c.sub / 6. - 0.33) / 0.54)).rotate(look);
        }
        ReedPhase {
            facing: look,
            subtick: c.sub,
        }
    }

    /// Consume only sockets drawn for this Reed actor, in world space.
    /// Other families retain their original generic hit confirmations.
    pub fn foe(&mut self, e: &Foe, at: Point, low: bool, sockets: Option<ReedSockets>) {
        let (Some(role), Some(s)) = (e.raider_role(), sockets) else {
            self.hit(
                at,
                e.boss || e.expedition || e.vault,
                e.hit,
                e.last_hit,
                low,
            );
            return;
        };
        if e.hp == 0 || self.mesh.indices.len() >= IMPACTS * 6 {
            return;
        }
        let Some(Some(c)) = self.cadences.get_mut(e.id) else {
            return;
        };
        if role == RaiderRole::Sapper && c.release.is_none() && c.mark.is_some_and(|m| m.ticks <= 6)
        {
            c.launch.get_or_insert(s.tip);
        }
        let c = *c;
        self.limit = IMPACTS;
        if e.hit > 0 && e.last_hit > 0 {
            self.reed_contact(role, s, e, c.sub, low);
        }
        let Some(m) = c.mark.filter(|_| !self.quiet) else {
            return;
        };
        let dir = vec3(c.axis.x, 0., c.axis.y);
        let across = vec3(dir.z, 0., -dir.x);
        let n = if low { 3 } else { 4 };
        let shaft = (s.tip - s.grip).normalize_or(dir);
        let remaining = m.ticks as f32 - c.sub;
        let t = (1. - remaining / m.initial.max(1) as f32).clamp(0., 1.);
        let return_phase = c.release.map(|v| v + c.sub / 6.);
        let opacity = return_phase.map_or(0.28 + 0.58 * t, |p| 0.94 * (1. - ease(p / 0.56)));
        if opacity < 0.01 {
            return;
        }
        let land = pos(
            m.at,
            if (834.0..956.0).contains(&m.at.x) {
                7.8
            } else {
                2.4
            },
        );
        match role {
            RaiderRole::Cutter => {
                // The glint rolls out from the guard, then fans behind the
                // real recurve as the wrist crosses the centreline.
                let sweep = if return_phase.is_some() {
                    1.
                } else {
                    ease((4.4 - remaining) / 3.)
                };
                let radial = s.tip - s.grip;
                self.brush(n, IVORY, opacity, |u| {
                    let tail = 1. - u;
                    let rotation = Quat::from_rotation_y(-1.02 * sweep * tail);
                    let p = s.grip
                        + rotation * radial * (1. - tail * (0.76 - 0.63 * sweep))
                        + Vec3::Y * (5.4 * sweep * tail);
                    let width = Vec3::Y * 1.6 + across * 0.87 + shaft * 2.8 * sweep;
                    (p, width)
                });
            }
            RaiderRole::Lancer => {
                // Light the metal first, not an invisible blade extending
                // to the distant end of the lane. Committed point produces
                // a tapered pressure line along the fixed warning axis.
                let ready = if return_phase.is_some() {
                    1.
                } else {
                    ease((4. - remaining) / 4.)
                };
                let length = (m.radius - (s.tip - land).dot(dir)).clamp(0., 40.) * ready;
                self.brush(n, IVORY, opacity, |u| {
                    let p = s.tip - shaft * (12. * (1. - u)) + dir * length * u;
                    (p, (across + Vec3::Y * 0.7) * (1.52 + 1.48 * ready))
                });
            }
            RaiderRole::Sapper => {
                if let Some(age) = return_phase {
                    // The floor scuff requires both a witnessed cast and
                    // confirmed recovery. It is not confirmation of damage.
                    let p = (age / 0.56).min(1.);
                    self.brush(n, DUST, opacity, |u| {
                        let w = u * 2. - 1.;
                        (
                            land + across * (w * (8. + p * 13.)) - dir * (w * w * 5. - p * 6.),
                            dir * 3.2 + Vec3::Y * (2. + 5. * arch(p)),
                        )
                    });
                    return;
                }
                let flight = 1. - remaining.min(6.) / 6.;
                let release = c.launch.unwrap_or(s.tip);
                let arc = |u| release.lerp(land, u) + Vec3::Y * (12. * arch(u));
                let tip = arc(flight);
                if flight > 0. {
                    self.brush(n, BRONZE, opacity, |u| {
                        (
                            arc((flight - (1. - u) * 0.27).max(0.)),
                            (across + Vec3::Y) * 2.9,
                        )
                    });
                }
                for tangent in [across, dir] {
                    let w = tangent * 3.;
                    let h = Vec3::Y * 4.7;
                    self.quad(
                        [tip - h, tip - w, tip + h, tip + w],
                        IVORY,
                        [0., opacity, 0., opacity],
                        [1., 0., 1., 0.],
                    );
                }
            }
        }
    }

    /// An impact crease on the actual deforming coat, not a cross in
    /// space. There is no attacker normal in the snapshot; respond along
    /// cloth/plate orientation and never assert a particular attacker.
    fn reed_contact(&mut self, role: RaiderRole, s: ReedSockets, e: &Foe, sub: f32, low: bool) {
        let age = (1. - (e.hit as f32 - sub) / 5.).clamp(0., 1.);
        let heavy = e.last_hit >= 50;
        // A crisp first contact and an early decay leave the enemy
        // silhouette and next tell readable. Guarded contact still uses
        // the existing effect timings; this never changes damage.
        let power = (1. - age).powf(1.35) * if self.quiet { 0.40 } else { 1. };
        let snap = 1. - (age * 2.3).min(1.);
        let up = Vec3::Y;
        let normal = s.across.cross(up).normalize_or(Vec3::Z);
        let width = (if heavy { 16. } else { 12. }) * (0.86 + 0.14 * snap);
        let (slope, bow, tint) = match role {
            RaiderRole::Cutter => (-0.58, 3.8, IVORY),
            RaiderRole::Lancer => (0.16, -1.3, Color::new(0.79, 0.87, 0.92, 1.)),
            RaiderRole::Sapper => (0.73, -3.3, BRONZE),
        };
        self.brush(if low { 3 } else { 4 }, tint, power, |u| {
            let w = u * 2. - 1.;
            let p =
                s.chest + (s.across + up * slope) * width * w + (up * bow - normal * 2.1) * (w * w);
            let taper = (1. - w.abs() * 0.82) * (1.6 + 2.1 * snap);
            (p, (up + normal * 0.86 - s.across * slope) * taper)
        });
        // A second brief face glint signals heavy contact without covering
        // a recovering enemy. Quiet and Low retain the same small chip budget.
        if heavy && !self.quiet && snap > 0.28 {
            self.brush(2, IVORY, snap * 0.72, |u| {
                let w = u * 2. - 1.;
                (s.chest + normal * 1.2 + (s.across - up * 0.38) * (w * 7.),
                 up * (1.1 - 0.66 * w.abs()))
            });
        }
        self.sparks(
            s.chest,
            s.across.x.atan2(s.across.z),
            age,
            if low { 2 } else { 4 },
            tint,
            0.72 * power,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::World;

    fn anchors(e: &Foe) -> ReedSockets {
        let chest = pos(e.at, 26.);
        ReedSockets {
            chest,
            across: Vec3::X,
            grip: chest - Vec3::X * 7.,
            tip: chest + Vec3::Y * 10.,
        }
    }

    #[test]
    fn a_spectator_cannot_redirect_the_patrol_or_replay_a_culled_release() {
        let mut world = World::new();
        let id = world.join("Lian", School::JadeBlade).unwrap();
        assert!(world.start_reed_patrol_preview(id));
        let mut seen = [false; 3];
        let mut fx = FightFx::new();
        for _ in 0..68 {
            world.step();
            fx.begin(TICK, Some(id), 1);
            for e in world.view(id).foes.iter().take(3) {
                let obs = Vec2::new(-0.78, -0.63);
                let pose = fx.raider_phase(e, e.at, obs);
                if let Some(m) = e.telegraph {
                    let expected = m.wind_lane().map_or_else(
                        || vec2(m.at.x - e.at.x, m.at.z - e.at.z).normalize_or(obs),
                        |(d, _)| vec2(d.x, d.z),
                    );
                    assert!(pose.facing.distance(expected) < 0.001);
                    let flipped = fx.raider_phase(e, e.at, -obs);
                    assert_eq!(pose.facing, flipped.facing);
                }
                let start = fx.mesh.indices.len();
                fx.foe(e, e.at, true, Some(anchors(e)));
                if e.raider_recovery() == Some(0.) {
                    assert!(fx.mesh.indices.len() > start);
                    let mut culled = FightFx::new();
                    culled.cadences[e.id] = fx.cadences[e.id];
                    culled.begin(TICK, Some(id), 1);
                    culled.begin(TICK, Some(id), 1);
                    culled.raider_phase(e, e.at, obs);
                    culled.foe(e, e.at, true, Some(anchors(e)));
                    assert!(culled.mesh.indices.is_empty());
                    seen[e.id] = true;
                }
            }
            assert!(fx.mesh.indices.len() <= IMPACTS * 6);
        }
        assert_eq!(seen, [true; 3]);
    }

    #[test]
    fn sapper_cast_leaves_the_cage_once_and_cancellation_discards_destination() {
        let mut w = World::new();
        let id = w.join("Rin", School::JadeBlade).unwrap();
        assert!(w.start_reed_patrol_preview(id));
        let mut fx = FightFx::new();
        let mut e = w.view(id).foes[2].clone();
        e.telegraph = Some(Telegraph {
            kind: AttackKind::RaiderSwing,
            at: Point::new(e.at.x, e.at.z + 55.),
            ticks: 6,
            initial: 19,
            radius: 35.,
            direction: None,
        });
        let mut s = anchors(&e);
        let source = s.tip;
        for tick in [6, 5, 4] {
            e.telegraph.as_mut().unwrap().ticks = tick;
            fx.begin(TICK, Some(id), 1);
            fx.raider_phase(&e, e.at, Vec2::X);
            fx.foe(&e, e.at, true, Some(s));
            assert_eq!(fx.cadences[2].unwrap().launch, Some(source));
            assert!(
                fx.mesh
                    .vertices
                    .iter()
                    .all(|v| (v.position.x - source.x).abs() <= 3.1)
            );
            s.tip.x += 12.;
        }
        fx.begin(TICK, Some(id), 1);
        e.telegraph = None;
        fx.raider_phase(&e, e.at, Vec2::Y);
        fx.foe(&e, e.at, true, Some(s));
        assert!(fx.mesh.indices.is_empty() && fx.cadences[2].is_none());
    }

    #[test]
    fn generic_boss_confirmation_is_bit_identical_and_a_non_contact_is_empty() {
        let mut w = World::new();
        let id = w.join("Mara", School::MistFan).unwrap();
        w.start_warden_trial(id);
        let mut e = w.view(id).foes.into_iter().find(|e| e.boss).unwrap();
        let mut changed = FightFx::new();
        changed.foe(&e, e.at, true, None);
        assert!(changed.mesh.vertices.is_empty());
        e.hit = 4;
        e.last_hit = 51;
        changed.foe(&e, e.at, true, Some(anchors(&e)));
        let mut base = FightFx::new();
        base.hit(e.at, true, 4, 51, true);
        assert_eq!(changed.mesh.indices, base.mesh.indices);
        for (a, b) in changed.mesh.vertices.iter().zip(&base.mesh.vertices) {
            assert_eq!((a.position, a.color, a.uv), (b.position, b.color, b.uv));
        }
    }
}
