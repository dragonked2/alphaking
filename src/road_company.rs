//! Local AI travelers. Their decisions submit normal inputs to the world;
//! the simulation, not the AI, owns every reward, pickup, and transaction.
use super::*;
use crate::{
    loot::{LootAction, LootKind},
    navigation,
};
use std::collections::VecDeque;

const DECISION: u64 = 27;
const POST_APPROACH: Point = Point::new(570., 696.);
const WEN_APPROACH: Point = Point::new(717., 656.);
// Authored traversable overworld frontage: shrine, market, west works,
// vault road, highlands, Reed Road, foothills, quay, Windglass, Silverpass.
// These are not teleports after initial admission; ordinary input follows
// the same world collision map as the player.
const SCENIC: [Point; 10] = [
    Point::new(395., 720.),
    Point::new(590., 684.),
    Point::new(425., 905.),
    Point::new(314., 432.),
    Point::new(1090., 230.),
    Point::new(1091., 551.),
    Point::new(1464., 548.),
    Point::new(1166., 1009.),
    Point::new(1512., 1010.),
    Point::new(1715., 813.),
];
const GIVEN_NAMES: [&str; 20] = [
    "A-Lin", "Bo", "Chun", "Dai", "En", "Fei", "Huan", "Jin", "Lan", "Ming", "Nan", "Qiu", "Rong",
    "Shen", "Tao", "Wei", "Xia", "Yan", "Yun", "Zhen",
];

// Small per-session stream used only for local cosmetic population layout.
pub(super) struct SessionLayout(pub u64);

impl SessionLayout {
    pub(super) fn fresh() -> Self {
        let mut bytes = [0_u8; 8];
        let seed = if getrandom::getrandom(&mut bytes).is_ok() {
            u64::from_le_bytes(bytes)
        } else {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64
        };
        Self(seed)
    }

    pub(super) fn pick(&mut self, len: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut x = self.0;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((x ^ (x >> 31)) % len as u64) as usize
    }

    pub(super) fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            items.swap(i, self.pick(i + 1));
        }
    }
}

#[derive(Default)]
pub(super) struct Company {
    save_owner: Option<u64>,
    bots: BTreeMap<u64, Traveler>,
}
struct Traveler {
    toward: Option<Point>,
    route: VecDeque<Point>,
    plan_after: u64,
    next_action: u64,
    branch: Delivery,
    slot: usize,
    scout: bool,
    lap: usize,
    itinerary: [usize; SCENIC.len()],
    first_stop: Option<Point>,
    bridge_lane: f32,
    post_after: u64,
    hunt_after: u64,
    hunt_until: u64,
    quarry: usize,
    roam_until: u64,
    roam_zone: Option<usize>,
    flow: SessionLayout,
    resupply: bool,
    linger_until: u64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct RoadPopulation {
    pub travelers: usize,
    pub delivered: usize,
    pub hunting: usize,
}

pub(super) fn regular_foe(foe: &Foe) -> bool {
    (3..8).contains(&foe.id) && !foe.boss && !foe.wild && !foe.expedition && !foe.vault
}

impl World {
    pub fn start_road_company(&mut self, own: u64, count: usize) -> bool {
        self.populate_road(own, count, false)
    }

    /// Visible only in the normal native solo adventure. Bot jobs and
    /// rewards are simulated in memory and never written to the profile.
    pub fn populate_solo_adventure(&mut self, own: u64) -> bool {
        self.populate_road(own, 10, true)
    }

    fn populate_road(&mut self, own: u64, count: usize, save: bool) -> bool {
        self.populate_road_seeded(own, count, save, SessionLayout::fresh())
    }

    fn populate_road_seeded(
        &mut self,
        own: u64,
        count: usize,
        save: bool,
        mut layout: SessionLayout,
    ) -> bool {
        if self.warden_trial.is_none()
            || self.players.len() != 1
            || !self.players.contains_key(&own)
            || self.ticks != 0
            || !(10..=20).contains(&count)
            || self.road_company.is_some()
            || self.bot_court.is_some()
            || self.reed_contract.is_some()
            || self.quay_sparring
            || self.storm_rehearsal
            || self.vault_rehearsal
            || self.fox_rehearsal
        {
            return false;
        }
        let human = self.players[&own].hero.at;
        let mut districts: [Vec<Point>; SCENIC.len()] = std::array::from_fn(|i| {
            let base = SCENIC[i];
            [(-17., -11.), (17., 11.), (-17., 11.), (17., -11.)]
                .map(|(x, z)| Point::new(base.x + x, base.z + z))
                .into_iter()
                .filter(|at| {
                    at.distance(human) > 19.
                        && walkable(*at)
                        && navigation::plan(*at, POST_APPROACH).is_some()
                })
                .collect()
        });
        for district in &mut districts {
            layout.shuffle(district);
        }
        let mut order = std::array::from_fn::<_, { SCENIC.len() }, _>(|i| i);
        // Keep a few people near the player initially without making the
        // west plaza the origin for all travelers.
        layout.shuffle(&mut order[2..]);
        let mut pads = Vec::new();
        for _ in 0..4 {
            for &i in &order {
                if let Some(at) = districts[i].pop() {
                    pads.push((i, at));
                }
            }
        }
        if pads.len() < count {
            return false;
        }
        let mut permits = (0..count as u64).collect::<Vec<_>>();
        layout.shuffle(&mut permits);
        self.road_company = Some(Company {
            save_owner: save.then_some(own),
            ..Company::default()
        });
        for (i, name) in GIVEN_NAMES.iter().enumerate().take(count) {
            let id = self
                .join(
                    &format!("AI {name}"),
                    School::ALL[(i + i / 3) % School::ALL.len()],
                )
                .expect("local traveler capacity was reserved");
            let p = self.players.get_mut(&id).unwrap();
            let (home, pad) = pads[i];
            p.hero.at = pad;
            let mut itinerary = std::array::from_fn(|n| n);
            layout.shuffle(&mut itinerary);
            // First free-roam destination is balanced across the map,
            // then everyone's seed gives them an independent full tour.
            let first_region = order[(i * 3 + 2 + i / SCENIC.len()) % SCENIC.len()];
            let assigned = itinerary.iter().position(|n| *n == first_region).unwrap();
            itinerary.swap(0, assigned);
            // Couriers on the first outing visit one local landmark before
            // collecting a job, so not everyone converges on the post at once.
            let first_stop = (i % 3 != 1).then_some(SCENIC[home]);
            p.hero.face_point(first_stop.unwrap_or(POST_APPROACH));
            self.road_company.as_mut().unwrap().bots.insert(
                id,
                Traveler {
                    toward: None,
                    route: VecDeque::new(),
                    plan_after: 0,
                    next_action: 12 + i as u64 * 5,
                    branch: if i % 2 == 0 {
                        Delivery::Inn
                    } else {
                        Delivery::Dyer
                    },
                    slot: i,
                    scout: i % 3 == 0,
                    lap: 0,
                    itinerary,
                    first_stop,
                    bridge_lane: BRIDGE_Z + ((permits[i] % 10) as f32 - 4.5) * 4.5,
                    post_after: 80 + permits[i] * 36 + layout.pick(21) as u64,
                    hunt_after: 150 + permits[i] * 47 + layout.pick(211) as u64,
                    hunt_until: 0,
                    quarry: 3 + i / 3 % 5,
                    roam_until: 0,
                    roam_zone: None,
                    flow: SessionLayout(layout.0 ^ id.wrapping_mul(0xd6e8_feb8_6659_fd93)),
                    resupply: false,
                    linger_until: 16 + i as u64 * 13 + layout.pick(12) as u64,
                },
            );
        }
        true
    }

    pub(super) fn road_allows_save(&self, id: u64) -> bool {
        self.road_company
            .as_ref()
            .is_none_or(|road| road.save_owner == Some(id))
    }

    pub fn road_population(&self) -> Option<RoadPopulation> {
        let c = self.road_company.as_ref()?;
        let mut status = RoadPopulation {
            travelers: c.bots.len(),
            ..Default::default()
        };
        for (&id, bot) in &c.bots {
            let h = &self.players[&id].hero;
            status.delivered += usize::from(matches!(h.post, Post::Complete(_)));
            status.hunting +=
                usize::from(bot.hunt_until > self.ticks && h.at.x > RIVER_RIGHT && !bot.resupply);
        }
        Some(status)
    }

    pub(super) fn road_company_inputs(&mut self) {
        let Some(mut company) = self.road_company.take() else {
            return;
        };
        let mut reserved = [0_u8; SCENIC.len()];
        for zone in company.bots.values().filter_map(|bot| bot.roam_zone) {
            reserved[zone] += 1;
        }
        for (&id, brain) in &mut company.bots {
            if let Some(p) = self.players.get_mut(&id) {
                // The post assigns a Lantern Fox only to its field scouts
                // after they complete a legitimate parcel delivery. Reuse
                // the companion unlock/command path without awarding a
                // Warden clear or writing any of this to a player profile.
                let adopted = brain.scout
                    && matches!(p.hero.post, Post::Complete(_))
                    && !p.hero.seal_unlocked;
                if adopted {
                    p.hero.seal_unlocked = true;
                    p.hero.fox_xp = Some(0);
                }
                let mut input = brain.decide(
                    &p.hero,
                    &self.foes,
                    self.ticks,
                    &mut reserved,
                    guild::tonic_price(self.road_event.tonic_price(), self.steward.as_ref()),
                );
                if adopted {
                    input.companion = Some(CompanionCommand::Toggle);
                }
                self.input(id, input);
            }
        }
        self.road_company = Some(company);
    }
}
impl Company {
    pub(super) fn contains(&self, id: u64) -> bool {
        self.bots.contains_key(&id)
    }
    pub(super) fn remove(&mut self, id: u64) {
        self.bots.remove(&id);
    }
}

impl Traveler {
    fn travel(&mut self, h: &Hero, to: Point, tick: u64, input: &mut Input) -> bool {
        if h.at.distance(to) <= 4. {
            return true;
        }
        let cross = if h.at.x < RIVER_LEFT && to.x > RIVER_RIGHT {
            Some((RIVER_LEFT - 9., RIVER_RIGHT + 11.))
        } else if h.at.x > RIVER_RIGHT && to.x < RIVER_LEFT {
            Some((RIVER_RIGHT + 9., RIVER_LEFT - 11.))
        } else if (RIVER_LEFT..=RIVER_RIGHT).contains(&h.at.x) {
            Some((
                h.at.x,
                if to.x > RIVER_RIGHT {
                    RIVER_RIGHT + 11.
                } else {
                    RIVER_LEFT - 11.
                },
            ))
        } else {
            None
        };
        let to = if let Some((lip, far)) = cross {
            let across = Point::new(far, self.bridge_lane);
            if navigation::clear_path(h.at, across) {
                across
            } else {
                Point::new(lip, self.bridge_lane)
            }
        } else {
            to
        };
        // Moving targets don't trigger a full grid search each frame. A clear
        // local walk is free of path allocations; blocked routes have a backoff.
        let changed = self.toward.is_none_or(|p| p.distance(to) > 14.);
        if navigation::clear_path(h.at, to) {
            self.route.clear();
            self.toward = None;
            (input.x, input.z) = navigation::axes(to.x - h.at.x, to.z - h.at.z);
            return false;
        }
        if tick >= self.plan_after && (changed || self.route.is_empty()) {
            self.plan_after = tick + 28 + h.id % 13;
            self.toward = Some(to);
            self.route = navigation::plan(h.at, to).unwrap_or_default().into();
        }
        // A full walking tick spans 7.75 units. Give grid corners just
        // over a half-step of arrival tolerance; only take the next leg
        // early when the actual actor has a clear line to it.
        while self.route.front().is_some_and(|p| {
            h.at.distance(*p) <= 5.
                && self
                    .route
                    .get(1)
                    .is_none_or(|next| navigation::clear_path(h.at, *next))
        }) {
            self.route.pop_front();
        }
        if let Some(&p) = self.route.front() {
            (input.x, input.z) = navigation::axes(p.x - h.at.x, p.z - h.at.z);
            if let Some(&next) = self.route.get(1).filter(|_| h.at.distance(p) <= 11.) {
                // The sparse grid may put the turn closer than a full
                // walking step. Check alternative full-speed headings at
                // the corner instead of oscillating across its one point.
                let turn = (p.z - h.at.z).atan2(p.x - h.at.x);
                let opposite = (next.z - h.at.z).atan2(next.x - h.at.x);
                let mut best = None;
                for a in (0..16)
                    .map(|i| turn + i as f32 * std::f32::consts::TAU / 16.)
                    .chain([opposite])
                {
                    let (sin, cos) = a.sin_cos();
                    let (x, z) = navigation::axes(cos, sin);
                    let len = (x as f32).hypot(z as f32);
                    let mut land = h.at;
                    move_to(
                        &mut land,
                        x as f32 * (155. * TICK / len),
                        z as f32 * (155. * TICK / len),
                    );
                    if land.distance(h.at) > 3.
                        && navigation::clear_path(land, next)
                        && land.distance(next) < p.distance(next) + 3.
                        && best.is_none_or(|(cost, _, _)| land.distance(next) < cost)
                    {
                        best = Some((land.distance(next), x, z));
                    }
                }
                if let Some((_, x, z)) = best {
                    (input.x, input.z) = (x, z);
                    self.route.pop_front();
                }
            }
        }
        false
    }

    fn stop(&self, anchor: Point, spread: f32) -> Point {
        let col = (self.slot % 5) as f32 - 2.;
        let row = (self.slot / 5) as f32;
        let offset = Point::new(anchor.x + spread * col, anchor.z + 5.0 * row);
        if walkable(offset) { offset } else { anchor }
    }

    fn release_roam(&mut self, reserved: &mut [u8; SCENIC.len()]) {
        if let Some(zone) = self.roam_zone.take() {
            reserved[zone] -= 1;
        }
        self.roam_until = 0;
    }

    fn roam(&mut self, h: &Hero, now: u64, input: &mut Input, reserved: &mut [u8; SCENIC.len()]) {
        if self.roam_zone.is_none() {
            // A free-roam waypoint hosts at most two assigned arrivals.
            // Existing travelers keep their route; only new legs consult
            // the reservations, avoiding synchronized retargeting.
            let Some(lap) = (0..SCENIC.len())
                .map(|n| (self.lap + n) % SCENIC.len())
                .find(|lap| reserved[self.itinerary[*lap]] < 2)
            else {
                return;
            };
            self.lap = lap;
            let zone = self.itinerary[self.lap];
            self.roam_zone = Some(zone);
            reserved[zone] += 1;
            // Abandon a stale sightseeing leg rather than pinning a living
            // traveler at a mesh corner. Job legs remain authoritative.
            self.roam_until = now + 500 + self.flow.pick(170) as u64;
        }
        let point = self.stop(SCENIC[self.itinerary[self.lap]], 4.);
        let arrived = self.travel(h, point, now, input);
        if arrived || now >= self.roam_until {
            self.lap = (self.lap + 1) % SCENIC.len();
            if arrived {
                self.linger_until = now + 22 + self.flow.pick(109) as u64;
                // Hold the spot for the duration of the dwell.
                self.roam_until = 0;
            } else {
                self.release_roam(reserved);
            }
        }
    }

    fn decide(
        &mut self,
        h: &Hero,
        foes: &[Foe],
        now: u64,
        reserved: &mut [u8; SCENIC.len()],
        tonic_price: u32,
    ) -> Input {
        let mut input = Input::default();
        if h.hp == 0 || now < self.linger_until {
            return input;
        }
        if self.roam_until == 0 {
            self.release_roam(reserved);
        }
        let ready = now >= self.next_action;
        if now >= self.post_after && h.post == Post::Unstarted {
            self.first_stop = None;
        }
        if let Some(first) = self.first_stop {
            if self.travel(h, first, now, &mut input) {
                self.first_stop = None;
                self.linger_until = now + 20 + self.slot as u64 % 7 * 6;
            }
            return input;
        }
        let iron = h.loot.count(LootKind::RaiderIron);
        self.resupply |= self.scout && (iron >= 2 || (h.hp * 4 < h.max_hp && h.tonics == 0));
        if self.resupply {
            self.release_roam(reserved);
            if self.travel(h, WEN_APPROACH, now, &mut input) && ready {
                if iron > 0 && !h.threatened {
                    input.loot = Some(LootAction::Sell(LootKind::RaiderIron));
                } else if !h.threatened && h.tonics < 3 && h.coins >= tonic_price {
                    input.actions = TALK;
                } else if !h.threatened && h.hp * 2 < h.max_hp && h.tonics > 0 {
                    input.actions = TONIC;
                } else if !h.threatened {
                    self.resupply = false;
                }
            }
            if input.actions != 0 || input.loot.is_some() || input.companion.is_some() {
                self.next_action = now + DECISION;
            }
            return input;
        }
        let finished = matches!(h.post, Post::Complete(_));
        if self.scout && finished && self.hunt_until == 0 && now >= self.hunt_after {
            self.hunt_until = now + 1000 + self.flow.pick(560) as u64;
        } else if self.hunt_until != 0 && now >= self.hunt_until {
            self.hunt_until = 0;
            self.hunt_after = now + 520 + self.flow.pick(720) as u64;
            self.quarry = 3 + (self.quarry - 3 + 1 + self.flow.pick(4)) % 5;
        }
        if self.hunt_until > now && h.at.x > RIVER_RIGHT {
            let danger = foes.iter().any(|f| {
                regular_foe(f)
                    && f.telegraph.is_some_and(|t| {
                        t.ticks <= 5 && t.contains(h.at) && clear_combat_path(t.at, h.at)
                    })
            });
            if ready
                && danger
                && h.companion_active
                && h.companion_level() >= 3
                && h.fox_ward_cooldown <= 1
                && h.fox_ward_ticks <= 1
                && h.hp * 3 < h.max_hp * 2
            {
                input.companion = Some(CompanionCommand::Ward);
            } else if ready && danger && h.guard_cooldown <= 1 && h.qi >= GUARD_COST {
                input.actions = GUARD;
            } else if ready
                && h.companion_active
                && h.companion_cooldown <= 1
                && h.hp * 2 < h.max_hp
            {
                input.companion = Some(CompanionCommand::Assist);
            } else if ready && h.hp * 2 < h.max_hp && h.tonics > 0 {
                input.actions = TONIC;
            } else if ready
                && h.hp * 2 < h.max_hp
                && h.loot_cooldown <= 1
                && h.loot.count(LootKind::ReedSalve) > 0
            {
                input.loot = Some(LootAction::UseSalve);
            } else if h.hp * 4 < h.max_hp && h.tonics == 0 && h.loot.count(LootKind::ReedSalve) == 0
            {
                self.travel(h, WEN_APPROACH, now, &mut input);
            } else if let Some(target) = foes
                .iter()
                .filter(|f| regular_foe(f) && f.hp > 0 && f.at.x > RIVER_RIGHT + 30.)
                .min_by(|a, b| {
                    let cost =
                        |f: &Foe| h.at.distance(f.at) + if f.id == self.quarry { 0. } else { 530. };
                    cost(a).total_cmp(&cost(b))
                })
            {
                self.release_roam(reserved);
                let range = h.at.distance(target.at);
                if range <= h.school.reach() - 2. && clear_combat_path(h.at, target.at) {
                    if ready {
                        input.actions = if h.cooldowns[1] <= 1
                            && h.qi >= h.art_cost()
                            && (h.id + now / DECISION) % 3 == 0
                        {
                            ART
                        } else {
                            BLADE
                        };
                        input.target = Some(target.id);
                    }
                } else {
                    self.travel(h, target.at, now, &mut input);
                }
            } else {
                self.roam(h, now, &mut input, reserved);
            }
        } else {
            let objective = match h.post {
                Post::Unstarted if now >= self.post_after => {
                    Some((self.stop(POST_APPROACH, 7.), TALK))
                }
                Post::Carry => Some((
                    match self.branch {
                        Delivery::Inn => self.stop(Point::new(345., 636.), 3.4),
                        Delivery::Dyer => self.stop(WEN_APPROACH, 6.),
                    },
                    TALK,
                )),
                Post::Complete(_) if self.hunt_until > now => {
                    let home = foes
                        .iter()
                        .find(|f| f.id == self.quarry)
                        .map_or(SCENIC[5], |f| f.home);
                    Some((home, 0))
                }
                _ => None,
            };
            if let Some((point, action)) = objective {
                self.release_roam(reserved);
                if self.travel(h, point, now, &mut input) && ready {
                    input.actions = action;
                } else if action == 0
                    && ready
                    && h.cooldowns[2] <= 1
                    && h.qi >= 10
                    && h.at.distance(point) > 117.
                    && (input.x != 0 || input.z != 0)
                    && navigation::clear_path(h.at, point)
                {
                    let x = input.x as f32;
                    let z = input.z as f32;
                    let n = x.hypot(z);
                    let landing = Point::new(h.at.x + x * 90. / n, h.at.z + z * 90. / n);
                    if navigation::clear_path(h.at, landing)
                        && foes
                            .iter()
                            .all(|f| f.hp == 0 || f.at.distance(landing) > 125.)
                    {
                        input.actions = DASH;
                    }
                }
            } else {
                self.roam(h, now, &mut input, reserved);
            }
        }
        if input.actions != 0 || input.loot.is_some() || input.companion.is_some() {
            self.next_action = now + DECISION;
        }
        input
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn road_is_local_bounded_and_bots_walk_at_player_speed() {
        let mut world = World::shared();
        let own = world.join("Me", School::JadeBlade).unwrap();
        assert!(!world.start_road_company(own, 20));
        assert!(!world.populate_solo_adventure(own));
        let mut world = World::new();
        let own = world.join("Me", School::JadeBlade).unwrap();
        world.start_adventure(own);
        assert!(!world.start_road_company(own, 9));
        assert!(!world.start_road_company(own, 21));
        assert!(world.populate_road_seeded(own, 20, false, SessionLayout(19)));
        assert!(world.progress(own).is_none());
        assert!(world.join("Over capacity", School::JadeBlade).is_none());
        assert!(!world.start_bot_court(own, 10));
        assert!(world.players.values().all(|p| walkable(p.hero.at)));
        let bot = own + 1;
        let start = world.players[&bot].hero.at;
        let wake = world.road_company.as_ref().unwrap().bots[&bot].linger_until;
        for _ in 0..wake - 1 {
            world.step();
        }
        assert_eq!(world.players[&bot].hero.at, start);
        let own_at = world.players[&own].hero.at;
        world.input(
            own,
            Input {
                x: 127,
                ..Default::default()
            },
        );
        world.step();
        let step = start.distance(world.players[&bot].hero.at);
        let own_step = own_at.distance(world.players[&own].hero.at);
        assert!((step - own_step).abs() < 0.001, "{step} != {own_step}");
    }

    #[test]
    fn sessions_vary_spawn_and_waypoints_without_a_single_convoy() {
        fn make(seed: u64) -> (World, u64) {
            let mut world = World::new();
            let own = world.join("Me", School::JadeBlade).unwrap();
            world.start_adventure(own);
            assert!(world.populate_road_seeded(own, 20, false, SessionLayout(seed)));
            (world, own)
        }
        let (world, own) = make(42);
        let (other, _) = make(61);
        let company = &world.road_company.as_ref().unwrap().bots;
        let mut paths = std::collections::BTreeSet::new();
        let starts = company
            .keys()
            .map(|id| world.players[id].hero.at)
            .collect::<Vec<_>>();
        for (i, a) in starts.iter().enumerate() {
            assert!(walkable(*a));
            assert!(a.distance(world.players[&own].hero.at) > 18.);
            assert!(starts[..i].iter().all(|b| b.distance(*a) >= 10.));
        }
        for (&id, traveler) in company {
            assert!(paths.insert(traveler.itinerary));
            assert!(traveler.first_stop.is_none_or(walkable));
            assert!((traveler.bridge_lane - BRIDGE_Z).abs() < 23.);
            assert!(company.iter().all(|(&other_id, t)| id == other_id || traveler.linger_until != t.linger_until));
        }
        assert!(
            company
                .keys()
                .filter(|id| world.players[id].hero.at != other.players[id].hero.at)
                .count()
                >= 15
        );
    }

    #[test]
    fn travelers_finish_real_deliveries_then_earn_spoils_without_advancing_the_human() {
        let mut world = World::new();
        let own = world.join("Me", School::JadeBlade).unwrap();
        world.start_adventure(own);
        assert!(world.populate_road_seeded(own, 20, false, SessionLayout(19)));
        assert!(world.progress(own).is_none());
        let mut sales = 0;
        let mut fox_actions = 0;
        assert!(world.players.values().all(|p| !p.hero.companion_active));
        for _ in 0..6200 {
            world.step();
            sales += world
                .players
                .values()
                .filter(|p| p.hero.notice.starts_with("Sold Raider Iron"))
                .count();
            fox_actions += world
                .players
                .values()
                .filter(|p| {
                    p.hero.fox_move.is_some_and(|b| {
                        matches!(
                            b.kind,
                            crate::companion::FoxMove::Pounce
                                | crate::companion::FoxMove::Guard
                                | crate::companion::FoxMove::Ward
                        )
                    })
                })
                .count();
        }
        let s = world.road_population().unwrap();
        let people = world
            .players
            .values()
            .filter(|p| p.hero.id != own)
            .map(|p| &p.hero)
            .collect::<Vec<_>>();
        assert_eq!(
            s.delivered,
            20,
            "{s:?} {:?}",
            people
                .iter()
                .filter(|h| !matches!(h.post, Post::Complete(_)))
                .map(|h| (&h.name, h.at, h.post))
                .collect::<Vec<_>>()
        );
        assert!(
            people
                .iter()
                .any(|h| h.post == Post::Complete(Delivery::Inn))
        );
        assert!(
            people
                .iter()
                .any(|h| h.post == Post::Complete(Delivery::Dyer))
        );
        assert!(
            people
                .iter()
                .any(|h| h.xp > 0 && (h.loot.total() > 0 || sales > 0))
        );
        assert!(sales > 0, "expected at least one real Wen sale");
        assert!(fox_actions > 0, "expected real fox combat actions");
        assert!(people.iter().any(|h| h.companion_level() >= 2));
        assert!(people.iter().any(|h| h.level >= 2));
        assert!(people.iter().all(|h| h.warden_wins == 0));
        assert!(
            people
                .iter()
                .filter(|h| h.companion_active)
                .all(|h| matches!(h.post, Post::Complete(_))
                    && world.road_company.as_ref().unwrap().bots[&h.id].scout)
        );
        let human = &world.players[&own].hero;
        assert!(!human.companion_active && !human.seal_unlocked);
        assert_eq!(
            (
                human.xp,
                human.coins,
                human.loot.total(),
                human.post,
                human.quest
            ),
            (0, 0, 0, Post::Unstarted, Quest::Unstarted)
        );
        assert!(
            world
                .foes
                .iter()
                .filter(|f| !regular_foe(f))
                .all(|f| f.contributors.is_empty())
        );
    }

    #[test]
    fn random_route_layouts_keep_all_delivery_jobs_reachable() {
        for seed in 0..16 {
            let mut world = World::new();
            let own = world.join("Me", School::JadeBlade).unwrap();
            world.start_adventure(own);
            assert!(world.populate_road_seeded(own, 20, false, SessionLayout(seed)));
            for _ in 0..1600 {
                world.step();
            }
            let jobs = world.road_population().unwrap().delivered;
            assert_eq!(
                jobs,
                20,
                "layout seed {seed}: {:?}",
                world
                    .players
                    .values()
                    .filter(|p| p.hero.id != own && !matches!(p.hero.post, Post::Complete(_)))
                    .map(|p| (
                        &p.hero.name,
                        p.hero.at,
                        p.hero.post,
                        &world.road_company.as_ref().unwrap().bots[&p.hero.id].route
                    ))
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn long_live_roam_reaches_all_districts_without_a_world_convoy() {
        for seed in [19, 43, 83] {
            let mut world = World::new();
            let own = world.join("Me", School::JadeBlade).unwrap();
            world.start_adventure(own);
            assert!(world.populate_road_seeded(own, 20, false, SessionLayout(seed)));
            let mut sampled: BTreeMap<u64, u16> = BTreeMap::new();
            let mut spread_frames = 0;
            let mut frames = 0;
            for tick in 1..=6200 {
                world.step();
                if !(1600..=6200).contains(&tick) || tick % 20 != 0 {
                    continue;
                }
                let mut goals = [0_u8; SCENIC.len()];
                let mut active_sectors = BTreeSet::new();
                let company = world.road_company.as_ref().unwrap();
                for (&id, bot) in &company.bots {
                    let at = world.players[&id].hero.at;
                    assert!(walkable(at), "out of bounds/inside obstacle: {at:?}");
                    active_sectors.insert(((at.x / 265.) as usize, (at.z / 245.) as usize));
                    if let Some(zone) = bot.roam_zone {
                        goals[zone] += 1;
                    }
                    for (region, &landmark) in SCENIC.iter().enumerate() {
                        if at.distance(landmark) <= 64. {
                            *sampled.entry(id).or_default() |= 1 << region;
                        }
                    }
                }
                assert!(
                    goals.iter().all(|&n| n <= 2),
                    "overbooked roam goal: {goals:?}"
                );
                frames += 1;
                spread_frames += usize::from(active_sectors.len() >= 5);
            }
            let all = sampled.values().fold(0, |a, n| a | n);
            assert_eq!(
                all.count_ones() as usize,
                SCENIC.len(),
                "district coverage seed {seed}: {sampled:?}"
            );
            let civilians = world
                .road_company
                .as_ref()
                .unwrap()
                .bots
                .iter()
                .filter(|(_, bot)| !bot.scout)
                .map(|(id, _)| sampled.get(id).copied().unwrap_or_default().count_ones())
                .collect::<Vec<_>>();
            assert!(
                civilians.iter().all(|&n| n >= 5),
                "low individual coverage seed {seed}: {civilians:?}"
            );
            assert!(
                spread_frames * 10 >= frames * 9,
                "seed {seed}: {spread_frames}/{frames} spread frames"
            );
        }
    }

    #[test]
    fn local_ai_cannot_draw_quest_captains_or_the_warden() {
        let mut world = World::new();
        let own = world.join("Me", School::JadeBlade).unwrap();
        assert!(world.start_road_company(own, 10));
        let bot = own + 1;
        let foe = world.foes[0].at;
        world.players.get_mut(&bot).unwrap().hero.at = foe;
        world.input(
            bot,
            Input {
                actions: ART | BLADE,
                target: Some(0),
                ..Default::default()
            },
        );
        world.step();
        assert_eq!(world.foes[0].hp, world.foes[0].max_hp);
        assert_eq!(world.foes[0].at, foe);
        assert!(world.foes[0].telegraph.is_none());
    }
}
