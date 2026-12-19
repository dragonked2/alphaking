//! Local free-for-all. Bots and the player submit the same supported actions.
use super::road_company::SessionLayout;
use super::*;
pub const CENTER: Point = CAMP;
const LIMIT: f32 = 117.;
const RESPAWN: u64 = 60;
const SHIELD: u64 = 20;
const BOT_RECOVERY: u64 = 27;
const RETARGET_ADVANTAGE: f32 = 32.;
const FOCUS_RANGE: f32 = 205.;

#[derive(Clone, Copy)]
struct Commit {
    target: u64,
    release: u64,
    second: bool,
}

pub struct Threat {
    pub source: String,
    pub art: &'static str,
    pub ticks: u64,
}

const ROSTER: [&str; 20] = [
    "Ren", "Yue", "Ming", "Lan", "Jin", "Bao", "Shen", "Rui", "Lian", "Tao", "Hui", "Suyin",
    "Kang", "Feng", "Mei", "Wen", "Lei", "Bo", "Qiao", "Heng",
];

pub fn role(school: School) -> &'static str {
    match school {
        School::JadeBlade => "Duelist",
        School::MistFan => "Skirmisher",
        School::StoneStaff => "Warden",
    }
}

#[derive(Default)]
struct Fighter {
    deaths: u32,
    points: u32,
    returns: u64,
    shield: u64,
    next_action: u64,
    dash: u8,
    flank: f32,
    approach: Point,
    focus: Option<u64>,
    commit: Option<Commit>,
}
pub(super) struct Court {
    player: u64,
    actors: BTreeMap<u64, Fighter>,
    pads: Vec<Point>,
}
pub struct Status {
    pub bots: usize,
    pub respawn: u64,
    pub points: u32,
    pub deaths: u32,
    pub place: usize,
    pub leader: String,
    pub leader_points: u32,
    pub threat: Option<Threat>,
    pub shield: u64,
}

impl World {
    pub fn start_bot_court(&mut self, player: u64, count: usize) -> bool {
        self.start_bot_court_seeded(player, count, SessionLayout::fresh())
    }

    fn start_bot_court_seeded(
        &mut self,
        player: u64,
        count: usize,
        mut layout: SessionLayout,
    ) -> bool {
        if self.warden_trial.is_none()
            || self.ticks != 0
            || self.players.len() != 1
            || !self.players.contains_key(&player)
            || !(10..=20).contains(&count)
            || self.bot_court.is_some()
            || self.reed_contract.is_some()
            || self.road_company.is_some()
            || self.quay_sparring
        {
            return false;
        }
        let phase = std::f32::consts::TAU * (layout.pick(360) as f32 / 360.);
        let mut pads = (0..count + 1)
            .map(|n| {
                let r = phase + std::f32::consts::TAU * n as f32 / (count + 1) as f32;
                spawn(r, 78. + layout.pick(4) as f32 * 8.)
            })
            .collect::<Vec<_>>();
        layout.shuffle(&mut pads);
        self.bot_court = Some(Court {
            player,
            actors: BTreeMap::new(),
            pads,
        });
        for (n, name) in ROSTER.iter().take(count).enumerate() {
            self.join(&format!("AI {name}"), School::ALL[n % 3])
                .expect("local court capacity");
        }
        let court = self.bot_court.as_mut().unwrap();
        for ((&id, p), at) in self.players.iter_mut().zip(court.pads.iter().copied()) {
            p.hero.at = at;
            p.hero.face_point(CENTER);
            p.hero.tonics = 0;
            p.hero.notice =
                "Unranked bot practice. Wins never affect campaign or online rankings.".into();
            court.actors.insert(
                id,
                Fighter {
                    shield: SHIELD,
                    next_action: SHIELD + (id % 7),
                    flank: if layout.pick(2) == 0 { 1. } else { -1. },
                    approach: spawn(layout.pick(360) as f32 * std::f32::consts::PI / 180., 45.),
                    ..Default::default()
                },
            );
        }
        self.foes.clear();
        true
    }
    pub fn bot_court_status(&self, id: u64) -> Option<Status> {
        let c = self.bot_court.as_ref()?;
        let me = c.actors.get(&id)?;
        let ahead = |other: &Fighter, other_id: u64| {
            (std::cmp::Reverse(other.points), other.deaths, other_id)
        };
        let rank = ahead(me, id);
        let place = 1 + c
            .actors
            .iter()
            .filter(|(oid, o)| ahead(o, **oid) < rank)
            .count();
        let (&lead, s) = c.actors.iter().min_by_key(|(oid, o)| ahead(o, **oid))?;
        Some(Status {
            bots: c.actors.len() - 1,
            respawn: me.returns.saturating_sub(self.ticks),
            points: me.points,
            deaths: me.deaths,
            place,
            leader: self.players.get(&lead)?.hero.name.clone(),
            leader_points: s.points,
            threat: c
                .actors
                .iter()
                .filter_map(|(bot, actor)| {
                    let plan = actor.commit?;
                    if plan.target != id || plan.release <= self.ticks {
                        return None;
                    }
                    let source = &self.players.get(bot)?.hero;
                    let own = &self.players.get(&id)?.hero;
                    if source.hp == 0 || own.hp == 0 || !clear_combat_path(source.at, own.at) {
                        return None;
                    }
                    Some(Threat {
                        source: source.name.clone(),
                        art: if plan.second {
                            source.school.second_art()
                        } else {
                            source.school.art()
                        },
                        ticks: plan.release - self.ticks,
                    })
                })
                .min_by_key(|warning| warning.ticks),
            shield: me.shield.saturating_sub(self.ticks),
        })
    }
}
fn spawn(r: f32, outer: f32) -> Point {
    for radius in [outer, outer * 0.82, outer * 0.63, 40., 20., 0.] {
        let p = Point::new(CENTER.x + r.sin() * radius, CENTER.z + r.cos() * radius);
        if walkable(p) {
            return p;
        }
    }
    CENTER
}
fn step_at(at: &mut Point, x: f32, z: f32, step: f32) {
    let d = x.hypot(z);
    if d <= 0. {
        return;
    }
    let p = Point::new(at.x + x * step / d, at.z + z * step / d);
    if p.distance(CENTER) <= LIMIT {
        move_to(at, p.x - at.x, p.z - at.z);
    }
}
fn free_step(from: Point, toward: Point, distance: f32) -> Point {
    let end = from.toward(toward, distance);
    let open = |p: Point| p.distance(CENTER) <= LIMIT && clear_combat_path(from, p);
    if open(end) {
        return end;
    }
    let (mut free, mut blocked) = (0., 1.);
    for _ in 0..12 {
        let t = (free + blocked) * 0.5;
        let p = Point::new(from.x + (end.x - from.x) * t, from.z + (end.z - from.z) * t);
        if open(p) {
            free = t;
        } else {
            blocked = t;
        }
    }
    Point::new(
        from.x + (end.x - from.x) * free,
        from.z + (end.z - from.z) * free,
    )
}

fn safest_pad(pads: &[Point], peers: &[(u64, Point, u16, u64)], returning: &[Point]) -> Point {
    let score = |pad: Point| {
        let mut nearest = f32::INFINITY;
        let mut exposed = 0;
        for &(_, at, hp, _) in peers {
            if hp == 0 {
                continue;
            }
            let distance = at.distance(pad);
            nearest = nearest.min(distance);
            if distance <= 78. && clear_combat_path(at, pad) {
                exposed += 1;
            }
        }
        let reserved = returning.iter().any(|at| at.distance(pad) < 12.);
        (
            !reserved && nearest >= 16.,
            std::cmp::Reverse(exposed),
            nearest,
        )
    };
    pads.iter()
        .copied()
        .max_by(|a, b| {
            let a_score = score(*a);
            let b_score = score(*b);
            a_score
                .0
                .cmp(&b_score.0)
                .then(a_score.1.cmp(&b_score.1))
                .then(a_score.2.total_cmp(&b_score.2))
        })
        .unwrap_or(CENTER)
}

fn target(
    peers: &[(u64, Point, u16, u64)],
    h: &Hero,
    want: Option<usize>,
    reach: f32,
    tick: u64,
) -> Option<(u64, Point)> {
    peers
        .iter()
        .copied()
        .filter(|(id, at, hp, shield)| {
            *id != h.id
                && *hp > 0
                && tick >= *shield
                && want.is_none_or(|v| v as u64 == *id)
                && h.at.distance(*at) <= reach
                && clear_combat_path(h.at, *at)
        })
        .min_by(|a, b| {
            h.at.distance(a.1)
                .total_cmp(&h.at.distance(b.1))
                .then(a.0.cmp(&b.0))
        })
        .map(|(id, at, _, _)| (id, at))
}

fn choose_focus(
    peers: &[(u64, Point, u16, u64)],
    h: &Hero,
    prior: Option<u64>,
    tick: u64,
) -> Option<(u64, Point)> {
    let nearest = target(peers, h, None, FOCUS_RANGE, tick)?;
    let held = prior.and_then(|id| target(peers, h, Some(id as usize), FOCUS_RANGE, tick));
    Some(match held {
        Some(held) if h.at.distance(held.1) <= h.at.distance(nearest.1) + RETARGET_ADVANTAGE => {
            held
        }
        _ => nearest,
    })
}

fn footwork(h: &Hero, at: Point, flank: f32, sidestep: bool) -> (i8, i8) {
    let dx = at.x - h.at.x;
    let dz = at.z - h.at.z;
    let dist = dx.hypot(dz);
    let (close, far) = match h.school {
        School::JadeBlade => (0., 44.),
        School::MistFan => (62., 104.),
        School::StoneStaff => (0., 57.),
    };
    let (x, z) = if dist > far {
        (dx, dz)
    } else if dist < close {
        // An archer backpedals only while it has room. At the wall, circle
        // instead of pinning itself to the boundary or turning its back.
        let retreat = h.at.toward(Point::new(h.at.x - dx, h.at.z - dz), 12.);
        if retreat.distance(CENTER) <= LIMIT && clear_combat_path(h.at, retreat) {
            (-dx, -dz)
        } else {
            (flank * dz, -flank * dx)
        }
    } else if sidestep {
        (flank * dz, -flank * dx)
    } else {
        (0., 0.)
    };
    crate::navigation::axes(x, z)
}

fn art_windup(school: School) -> u64 {
    match school {
        School::JadeBlade => 8,
        School::MistFan => 10,
        School::StoneStaff => 12,
    }
}

impl Court {
    fn snapshot(&self, p: &BTreeMap<u64, Player>) -> Vec<(u64, Point, u16, u64)> {
        p.iter()
            .filter_map(|(&id, v)| {
                self.actors
                    .get(&id)
                    .map(|f| (id, v.hero.at, v.hero.hp, f.shield))
            })
            .collect()
    }

    pub(super) fn step(&mut self, players: &mut BTreeMap<u64, Player>, tick: u64) {
        let peers = self.snapshot(players);
        let mut returning = Vec::<Point>::new();
        for (&id, p) in players.iter_mut() {
            let f = self.actors.get_mut(&id).unwrap();
            let h = &mut p.hero;
            let bot = id != self.player;
            let mut input = std::mem::take(&mut p.input);
            if h.hp == 0 {
                if tick >= f.returns {
                    h.at = safest_pad(&self.pads, &peers, &returning);
                    returning.push(h.at);
                    h.face_point(CENTER);
                    h.hp = h.max_hp;
                    h.qi = 100;
                    h.cooldowns = [0; 3];
                    h.second_art_cooldown = 0;
                    h.guard_cooldown = 0;
                    h.guard_ticks = 0;
                    h.vow_ticks = 0;
                    h.combo = 0;
                    h.effect = None;
                    h.effect_ticks = 0;
                    h.second_art_trace = None;
                    h.arrow_trace = None;
                    f.returns = 0;
                    f.shield = tick + SHIELD;
                    f.next_action = f.shield + (id % 7);
                    f.dash = 0;
                    f.focus = None;
                    f.commit = None;
                }
                continue;
            }
            if !bot && tick.saturating_sub(p.fresh) <= 8 {
                p.input.x = input.x;
                p.input.z = input.z;
            } else if !bot {
                input = Input::default();
            }
            for timer in h.cooldowns.iter_mut().chain([
                &mut h.effect_ticks,
                &mut h.guard_ticks,
                &mut h.guard_cooldown,
                &mut h.second_art_cooldown,
                &mut h.vow_ticks,
                &mut f.dash,
            ]) {
                *timer = timer.saturating_sub(1);
            }
            if h.effect_ticks == 0 {
                h.effect = None;
                h.second_art_trace = None;
                h.arrow_trace = None;
            }
            if tick.is_multiple_of(5) {
                h.qi = (h.qi + 2).min(100);
            }
            if bot {
                input = Input::default();
                if let Some(plan) = f.commit {
                    // A committed art does not track another actor around
                    // the court. Do not substitute a closer or unshielded target.
                    if tick >= plan.release {
                        f.commit = None;
                        input.target = Some(plan.target as usize);
                        input.second_art = plan.second;
                        input.actions = if plan.second { 0 } else { ART };
                    }
                } else if let Some((chosen, at)) = choose_focus(&peers, h, f.focus, tick) {
                    f.focus = Some(chosen);
                    let dist = h.at.distance(at);
                    input.target = Some(chosen as usize);
                    (input.x, input.z) = footwork(h, at, f.flank, (tick / 36 + id) % 3 == 0);
                    if tick >= f.next_action && tick >= f.shield {
                        let ready_to_handle = h.cooldowns[0] <= 1;
                        let second_ready =
                            h.second_art_cooldown == 0 && h.qi >= h.second_art_cost();
                        if h.school == School::StoneStaff
                            && second_ready
                            && ready_to_handle
                            && (h.hp * 3 < h.max_hp * 2)
                            && dist < 85.
                        {
                            // Wards protect rather than aiming at a new enemy.
                            input.second_art = true;
                        } else if h.hp * 3 < h.max_hp
                            && h.guard_cooldown == 0
                            && h.qi >= GUARD_COST
                            && dist < 120.
                        {
                            input.actions = GUARD;
                        } else if h.school == School::JadeBlade
                            && h.cooldowns[2] == 0
                            && h.qi >= 10
                            && dist > 94.
                            && dist < 145.
                            && (tick / 27 + id) % 4 == 0
                        {
                            input.actions = DASH;
                        } else {
                            let second = h.school != School::StoneStaff
                                && second_ready
                                && ready_to_handle
                                && (id + tick / 27) % 3 == 0
                                && dist <= second_reach(h.school);
                            let primary = ready_to_handle
                                && h.cooldowns[1] == 0
                                && h.qi >= h.art_cost()
                                && dist <= art_reach(h.school);
                            if second || primary {
                                let release = tick + art_windup(h.school);
                                f.commit = Some(Commit {
                                    target: chosen,
                                    release,
                                    second,
                                });
                                f.next_action = release + BOT_RECOVERY;
                                input.x = 0;
                                input.z = 0;
                                h.face_point(at);
                            } else if ready_to_handle && dist <= h.school.reach() {
                                input.actions = BLADE;
                            }
                        }
                        if input.actions != 0 || input.second_art {
                            f.next_action = tick + BOT_RECOVERY;
                        }
                    }
                } else {
                    f.focus = None;
                    if tick >= f.shield && h.at.distance(f.approach) > 5. {
                        (input.x, input.z) =
                            crate::navigation::axes(f.approach.x - h.at.x, f.approach.z - h.at.z);
                    }
                }
            }
            let (x, z) = (input.x as f32, input.z as f32);
            if x != 0. || z != 0. {
                let n = x.hypot(z);
                h.facing = Point::new(x / n, z / n);
                step_at(&mut h.at, x, z, 155. * TICK);
            }
            if tick >= f.shield && f.dash == 0 {
                if input.actions & DASH != 0 && h.cooldowns[2] == 0 && h.qi >= 10 {
                    for _ in 0..9 {
                        step_at(&mut h.at, h.facing.x, h.facing.z, 9.);
                    }
                    h.qi -= 10;
                    h.cooldowns[2] = 46;
                    f.dash = 7;
                    h.guard_ticks = 0;
                    h.vow_ticks = 0;
                    fx(h, Effect::Dash);
                    input.actions = 0;
                    input.second_art = false;
                } else if input.actions & GUARD != 0 && h.guard_cooldown == 0 && h.qi >= GUARD_COST
                {
                    h.qi -= GUARD_COST;
                    h.guard_ticks = GUARD_WINDOW;
                    h.vow_ticks = 0;
                    h.guard_cooldown = GUARD_COOLDOWN;
                    fx(h, Effect::Guard);
                    input.actions = 0;
                    input.second_art = false;
                }
            }
            p.input.actions = input.actions;
            p.input.second_art = input.second_art;
            p.input.target = input.target;
        }
        let peers = self.snapshot(players);
        let mut hits = Vec::new();
        for (&id, p) in players.iter_mut() {
            let f = &self.actors[&id];
            let h = &mut p.hero;
            if h.hp == 0 || f.dash > 0 || tick < f.shield || h.cooldowns[0] > 0 {
                continue;
            }
            let want = p.input.target;
            let (reach, effect) = if p.input.second_art
                && h.second_art_cooldown == 0
                && h.qi >= h.second_art_cost()
            {
                (second_reach(h.school), Effect::SecondArt)
            } else if p.input.actions & ART != 0 && h.cooldowns[1] == 0 && h.qi >= h.art_cost() {
                (art_reach(h.school), Effect::Art)
            } else if p.input.actions & BLADE != 0 {
                (h.school.reach(), Effect::Strike)
            } else {
                continue;
            };
            if effect == Effect::SecondArt && h.school == School::StoneStaff {
                h.qi -= h.second_art_cost();
                h.vow_ticks = 20;
                h.second_art_cooldown = h.second_art_cooldown();
                h.guard_ticks = 0;
                h.cooldowns[0] = 8;
                h.second_art_trace = Some(CastTrace {
                    origin: h.at,
                    end: h.at,
                });
                fx(h, Effect::SecondArt);
                continue;
            }
            let Some((victim, at)) = target(&peers, h, want, reach, tick) else {
                continue;
            };
            h.face_point(at);
            h.guard_ticks = 0;
            h.vow_ticks = 0;
            h.cooldowns[0] = 8;
            let damage = match effect {
                Effect::SecondArt => {
                    h.qi -= h.second_art_cost();
                    h.second_art_cooldown = h.second_art_cooldown();
                    let start = h.at;
                    let distance = start.distance(at);
                    let damage = h.second_art_damage();
                    if h.school == School::JadeBlade {
                        h.at = free_step(start, at, (distance - 30.).max(0.));
                        h.second_art_trace = Some(CastTrace {
                            origin: start,
                            end: h.at,
                        });
                        h.combo = 0;
                    } else {
                        h.at = free_step(
                            start,
                            Point::new(start.x - h.facing.x * 60., start.z - h.facing.z * 60.),
                            60.,
                        );
                        h.second_art_trace = Some(CastTrace {
                            origin: start,
                            end: at,
                        });
                    }
                    damage
                }
                Effect::Art => {
                    h.qi -= h.art_cost();
                    h.cooldowns[1] = h.art_cooldown();
                    if h.school == School::StoneStaff {
                        h.hp = (h.hp + 24).min(h.max_hp);
                    }
                    h.art_damage()
                }
                _ => {
                    h.combo = h.combo % 3 + 1;
                    h.strike_damage(h.combo)
                }
            };
            fx(h, effect);
            if h.school == School::MistFan && matches!(effect, Effect::Strike | Effect::Art) {
                h.arrow_trace = Some(CastTrace {
                    origin: h.at,
                    end: at,
                });
            }
            if damage > 0 {
                hits.push((id, victim, damage));
            }
        }
        for p in players.values_mut() {
            p.input.actions = 0;
            p.input.second_art = false;
            p.input.target = None;
        }
        for (id, victim, damage) in hits {
            let h = &mut players.get_mut(&victim).unwrap().hero;
            let f = self.actors.get_mut(&victim).unwrap();
            if h.hp == 0 || f.dash > 0 {
                continue;
            }
            if h.vow_ticks > 0 {
                h.resolve_vow();
                continue;
            }
            if h.guard_ticks >= PARRY_TICKS_REMAINING {
                h.guard_ticks = 0;
                fx(h, Effect::Parry);
                continue;
            }
            h.hp = h.hp.saturating_sub(if h.guard_ticks > 0 {
                (damage * 2).div_ceil(5)
            } else {
                damage
            });
            fx(h, Effect::Hurt);
            if h.hp == 0 {
                f.returns = tick + RESPAWN;
                f.deaths += 1;
                f.focus = None;
                f.commit = None;
                self.actors.get_mut(&id).unwrap().points += 10;
            }
        }
    }
}
fn second_reach(s: School) -> f32 {
    s.targeted_art_reach(true).unwrap_or(100.)
}

fn art_reach(s: School) -> f32 {
    s.targeted_art_reach(false).unwrap_or(match s {
        School::JadeBlade => 98.,
        School::MistFan => s.reach(),
        School::StoneStaff => 85.,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn duel() -> (World, u64, u64) {
        let mut world = World::new();
        let human = world.join("Rook", School::JadeBlade).unwrap();
        assert!(world.start_bot_court_seeded(human, 10, SessionLayout(25)));
        let bot = human + 1;
        for (&id, fighter) in &mut world.bot_court.as_mut().unwrap().actors {
            fighter.shield = if id <= bot { 0 } else { 200 };
            fighter.next_action = if id == bot { 1 } else { 200 };
        }
        world.players.get_mut(&human).unwrap().hero.at = CENTER;
        world.players.get_mut(&bot).unwrap().hero.at = Point::new(CENTER.x + 30., CENTER.z);
        (world, human, bot)
    }

    #[test]
    fn committed_art_is_readable_and_uses_the_normal_parry_window() {
        let (mut world, human, bot) = duel();
        let full = world.players[&human].hero.hp;
        world.step();
        let warning = world.bot_court_status(human).unwrap().threat.unwrap();
        assert_eq!(warning.source, "AI Ren");
        assert_eq!(warning.art, School::JadeBlade.art());
        assert_eq!(warning.ticks, art_windup(School::JadeBlade));
        let release = world.bot_court.as_ref().unwrap().actors[&bot]
            .commit
            .unwrap()
            .release;
        while world.ticks + 1 < release {
            world.step();
            assert_eq!(world.players[&human].hero.hp, full);
        }
        world.input(
            human,
            Input {
                actions: GUARD,
                ..Default::default()
            },
        );
        world.step();
        assert_eq!(world.players[&human].hero.hp, full);
        assert_eq!(world.players[&human].hero.effect, Some(Effect::Parry));
        assert_eq!(
            world.bot_court.as_ref().unwrap().actors[&bot].next_action,
            release + BOT_RECOVERY
        );
        assert!(world.bot_court_status(human).unwrap().threat.is_none());
    }

    #[test]
    fn committed_art_cannot_retarget_when_the_original_target_moves_out_of_reach() {
        let (mut world, human, bot) = duel();
        world.step();
        let other = human + 2;
        let old = world.players[&other].hero.hp;
        let qi = world.players[&bot].hero.qi;
        assert!(world.bot_court_status(human).unwrap().threat.is_some());
        world
            .bot_court
            .as_mut()
            .unwrap()
            .actors
            .get_mut(&other)
            .unwrap()
            .shield = 0;
        world.players.get_mut(&other).unwrap().hero.at = CENTER;
        world.players.get_mut(&human).unwrap().hero.at = Point::new(CENTER.x - 100., CENTER.z);
        for _ in 0..art_windup(School::JadeBlade) {
            world.step();
        }
        assert_eq!(world.players[&other].hero.hp, old);
        assert_eq!(world.players[&bot].hero.qi, qi);
        assert!(world.bot_court_status(human).unwrap().threat.is_none());
    }

    #[test]
    fn focus_resists_small_distance_swaps_but_excludes_protected_fighters() {
        let (world, human, bot) = duel();
        let h = &world.players[&bot].hero;
        let at = |x| Point::new(CENTER.x + x, CENTER.z);
        let peers = [(human, at(50.), 50, 0), (human + 4, at(62.), 40, 0)];
        assert_eq!(
            choose_focus(&peers, h, Some(human + 4), 1).unwrap().0,
            human + 4
        );
        let peers = [(human, at(31.), 50, 0), (human + 4, at(70.), 40, 0)];
        assert_eq!(
            choose_focus(&peers, h, Some(human + 4), 1).unwrap().0,
            human
        );
        let peers = [(human, at(31.), 50, 20), (human + 4, at(70.), 40, 0)];
        assert_eq!(
            choose_focus(&peers, h, Some(human), 1).unwrap().0,
            human + 4
        );
    }

    #[test]
    fn archer_retreat_is_real_and_court_lunge_stays_inside_playable_ground() {
        let (mut world, human, bot) = duel();
        let origin = CENTER;
        world.players.get_mut(&human).unwrap().hero.school = School::MistFan;
        let near = world.players[&bot].hero.at;
        let feet = footwork(&world.players[&human].hero, near, 1., false);
        assert!(feet.0 < 0);
        world.players.get_mut(&human).unwrap().input = Input {
            second_art: true,
            target: Some(bot as usize),
            ..Default::default()
        };
        world.step();
        let player = &world.players[&human].hero;
        assert!((player.at.distance(origin) - 60.).abs() < 0.01);
        assert!(clear_combat_path(player.at, origin));
        assert_eq!(
            player.second_art_trace,
            Some(CastTrace { origin, end: near })
        );
        let edge = Point::new(CENTER.x + LIMIT - 5., CENTER.z);
        let end = free_step(edge, Point::new(CENTER.x + 200., CENTER.z), 60.);
        assert!(end.distance(CENTER) <= LIMIT);
        assert!(end.x > edge.x && clear_combat_path(edge, end));
    }

    #[test]
    fn returning_fighters_do_not_stack_on_the_same_safe_landing() {
        let a = Point::new(CENTER.x - 60., CENTER.z);
        let b = Point::new(CENTER.x + 55., CENTER.z);
        let crowded = Point::new(CENTER.x + 2., CENTER.z);
        let peers = [(30, crowded, 20, 0), (33, CENTER, 20, 0)];
        let first = safest_pad(&[a, b, crowded], &peers, &[]);
        let second = safest_pad(&[a, b, crowded], &peers, &[first]);
        assert_eq!((first, second), (a, b));
    }

    #[test]
    fn bots_fight_respawn_and_cannot_enter_shared_world() {
        let mut world = World::new();
        let id = world.join("Rook", School::JadeBlade).unwrap();
        assert!(world.start_bot_court_seeded(id, 20, SessionLayout(25)));
        assert!(world.progress(id).is_none());
        assert_eq!(world.view(id).heroes.len(), 21);
        for _ in 0..600 {
            world.step();
        }
        let court = world.bot_court.as_ref().unwrap();
        assert!(
            court.actors.values().any(|a| a.deaths > 0),
            "bots never fought"
        );
        assert_eq!(
            court.actors.values().map(|a| a.points).sum::<u32>(),
            court.actors.values().map(|a| a.deaths * 10).sum::<u32>()
        );
        assert!(
            world
                .view(id)
                .heroes
                .iter()
                .all(|h| h.at.distance(CENTER) <= LIMIT + 0.1 && walkable(h.at))
        );
        let mut shared = World::shared();
        let remote = shared.join("Road", School::JadeBlade).unwrap();
        assert!(!shared.start_bot_court(remote, 10));
    }
    #[test]
    fn player_and_bot_inputs_share_knockout_and_exact_return_ticks() {
        let mut world = World::new();
        let human = world.join("Rook", School::JadeBlade).unwrap();
        assert!(world.start_bot_court(human, 10));
        let mut court = world.bot_court.take().unwrap();
        let target_id = human + 1;
        for (&id, f) in court.actors.iter_mut() {
            f.shield = 100;
            f.next_action = 500;
            if id == human || id == target_id {
                f.shield = 0;
            }
        }
        world.players.get_mut(&human).unwrap().hero.at = CENTER;
        let p = world.players.get_mut(&target_id).unwrap();
        p.hero.at = Point::new(CENTER.x + 16., CENTER.z);
        p.hero.hp = 1;
        world.players.get_mut(&human).unwrap().input = Input {
            actions: BLADE,
            target: Some(target_id as usize),
            ..Default::default()
        };
        court.step(&mut world.players, 1);
        assert_eq!(court.actors[&human].points, 10);
        assert_eq!(world.players[&target_id].hero.hp, 0);
        for t in 2..=60 {
            court.step(&mut world.players, t);
            assert_eq!(world.players[&target_id].hero.hp, 0);
        }
        court.step(&mut world.players, 61);
        let p = &world.players[&target_id].hero;
        assert_eq!(p.hp, p.max_hp);
        assert_eq!(court.actors[&target_id].shield, 81);
    }
    #[test]
    fn seeded_pads_vary_and_a_bot_and_player_walk_and_dash_the_same_distance() {
        fn make(seed: u64) -> (World, u64) {
            let mut world = World::new();
            let human = world.join("Rook", School::JadeBlade).unwrap();
            assert!(world.start_bot_court_seeded(human, 10, SessionLayout(seed)));
            (world, human)
        }
        let (mut world, human) = make(21);
        let (other, _) = make(22);
        assert_ne!(world.players[&human].hero.at, other.players[&human].hero.at);
        let mut court = world.bot_court.take().unwrap();
        let bot = human + 1;
        let starts = [
            (human, Point::new(CENTER.x - 52., CENTER.z)),
            (bot, Point::new(CENTER.x + 52., CENTER.z)),
        ];
        for (&id, f) in &mut court.actors {
            f.shield = if id == human || id == bot { 0 } else { 500 };
            f.next_action = 500;
        }
        for (tick, actions, expected) in [(1, 0, 155. * TICK), (54, DASH, 155. * TICK + 81.)] {
            for (id, at) in starts {
                world.players.get_mut(&id).unwrap().hero.at = at;
            }
            if actions == DASH {
                court.actors.get_mut(&bot).unwrap().next_action = 0;
            }
            let p = world.players.get_mut(&human).unwrap();
            p.fresh = tick;
            p.input = Input {
                x: 127,
                actions,
                ..Default::default()
            };
            court.step(&mut world.players, tick);
            for (id, start) in starts {
                let traveled = start.distance(world.players[&id].hero.at);
                assert!(
                    (traveled - expected).abs() < 0.001,
                    "{id} moved {traveled}, expected {expected}"
                );
            }
        }
        assert_eq!(court.actors[&bot].next_action, 54 + 27);
    }
}
