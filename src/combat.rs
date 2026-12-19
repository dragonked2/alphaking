//! School-specific follow-ups. Clients request an art and optionally a target;
//! the simulation owns aim, collision, movement, costs, timing and hit tests.
use super::*;

const REED_RANGE: f32 = 150.;
const SILK_RANGE: f32 = 180.;
const SILK_HALF_WIDTH: f32 = 24.;
const SILK_RETREAT: f32 = 60.;
const RECOVERY: u8 = 8;
const REED_CHAIN_RECOVERY: u8 = 4;
const SILK_PIERCING_REFUND: u16 = 8;
const VOW_TICKS: u8 = 20;
const VOW_TIMED_ELAPSED: u8 = 5;
const VOW_BELL_ACCELERATION: u8 = 12;

impl School {
    pub fn second_art(self) -> &'static str {
        match self {
            Self::JadeBlade => "Reed Flash",
            Self::MistFan => "Retreating Arrow",
            Self::StoneStaff => "Stone Ward",
        }
    }

    /// Reach of targeted arts. Area attacks and self-wards do not use a lock.
    pub const fn targeted_art_reach(self, follow_up: bool) -> Option<f32> {
        match (self, follow_up) {
            (Self::MistFan, _) => Some(SILK_RANGE),
            (Self::JadeBlade, true) => Some(REED_RANGE),
            _ => None,
        }
    }

    pub fn second_art_description(self) -> &'static str {
        match self {
            Self::JadeBlade => {
                "Lunge within 150. A 2+ hit chain adds 30 damage and speeds the next strike."
            }
            Self::MistFan => {
                "Fire through a lane and step back up to 60. Hit 2+ foes for 8 qi back."
            }
            Self::StoneStaff => {
                "Absorb a hit within 1s for 32 qi. Absorb in the first 0.25s to ready Bell faster. Attacking breaks it."
            }
        }
    }
}

impl Hero {
    pub fn second_art_cost(&self) -> u16 {
        let cost = match self.school {
            School::JadeBlade => 22,
            School::MistFan => 20,
            School::StoneStaff => 16,
        };
        cost + if self.ward_pendant { 2 } else { 0 }
    }

    /// Maximum cooldown in simulation ticks. The field is the remaining time.
    pub fn second_art_cooldown(&self) -> u8 {
        match self.school {
            School::JadeBlade => 90,
            School::MistFan => 100,
            School::StoneStaff => 120,
        }
    }

    /// Use the same calculations for the local gear preview and actual hits.
    pub fn strike_damage(&self, combo: u8) -> u16 {
        let chain = match combo {
            2 => 3,
            3 if self.mastery == Some(Mastery::Precision) && self.school == School::JadeBlade => 16,
            3 => 8,
            _ => 0,
        };
        (19 + crate::progression::strike_bonus(self.level) + self.seal_bonus() + chain)
            .saturating_add_signed(self.gear.strike_bonus())
    }

    fn damaging_art(&self, base: u16) -> u16 {
        (base + crate::progression::art_bonus(self.level) + self.seal_bonus())
            .saturating_add_signed(self.gear.art_bonus())
    }

    pub fn art_damage(&self) -> u16 {
        self.damaging_art(match self.school {
            School::JadeBlade => 60,
            School::MistFan if self.mastery == Some(Mastery::Precision) => 56,
            School::MistFan => 49,
            School::StoneStaff => 44,
        })
    }

    pub fn second_art_damage(&self) -> u16 {
        match self.school {
            School::JadeBlade => self.damaging_art(if self.combo >= 2 { 68 } else { 38 }),
            School::MistFan => self.damaging_art(34),
            School::StoneStaff => 0,
        }
    }

    // A shot at 180 followed by the forced retreat can put the attacker
    // beyond a raider's usual 200 leash before AI runs in this same tick.
    // Only hit foes can pursue the caster for this extra distance, and only
    // while the art recharges. Unhit patrols keep their normal detection.
    pub(super) fn pursuit_range(&self, foe: &Foe, normal: f32) -> f32 {
        if self.school == School::MistFan
            && self.second_art_cooldown > 0
            && foe.contributors.contains(&self.id)
        {
            normal + SILK_RETREAT
        } else {
            normal
        }
    }

    pub(super) fn equip_gear(&mut self, gear: Gear) {
        if !gear.unlocked(self.seal_unlocked, self.silk_sigil) {
            notice(self, gear.unlock_hint());
        } else if self.threatened {
            notice(self, "Leave combat before changing equipment.");
        } else {
            self.gear = gear;
            self.max_hp = self.health_cap();
            self.hp = self.hp.min(self.max_hp);
            notice(
                self,
                &format!("{} equipped. {}", gear.name(), gear.summary()),
            );
        }
    }

    pub(super) fn resolve_vow(&mut self) {
        let timed = self.vow_ticks >= VOW_TICKS - VOW_TIMED_ELAPSED;
        self.vow_ticks = 0;
        let before = self.qi;
        self.qi = (self.qi + 32).min(100);
        let bell = self.cooldowns[1];
        // A timed absorb removes remaining Bell recharge, never the art's
        // shared recovery window, and never adds cooldown to a ready Bell.
        if timed && bell > RECOVERY {
            self.cooldowns[1] = bell.saturating_sub(VOW_BELL_ACCELERATION).max(RECOVERY);
        }
        let recovered = self.qi - before;
        let message = if self.cooldowns[1] < bell {
            let saved = f32::from(bell - self.cooldowns[1]) * TICK;
            format!("Timed Ward. +{recovered} qi; Runic Bell ready {saved:.2}s sooner.")
        } else {
            format!("Mountain Vow absorbed the hit. Recovered {recovered} qi.")
        };
        notice(self, &message);
        fx(self, Effect::Parry);
    }
}

// Clip a straight movement or visual trace at the nearest wall. The exact
// segment test, not the width of a sample step, decides if crossing is safe.
fn clipped(origin: Point, dir: Point, distance: f32) -> Point {
    let at = |d| Point::new(origin.x + dir.x * d, origin.z + dir.z * d);
    if clear_combat_path(origin, at(distance)) {
        return at(distance);
    }
    let (mut ok, mut blocked) = (0., distance);
    for _ in 0..12 {
        let d = (ok + blocked) * 0.5;
        if clear_combat_path(origin, at(d)) {
            ok = d;
        } else {
            blocked = d;
        }
    }
    at(ok)
}

pub(super) fn can_hit(h: &Hero, foe: &Foe) -> bool {
    foe.hp > 0
        && (!foe.kiln_guardian() || (h.kiln.fighting() && crate::kiln::in_ring(h.at)))
        && (!foe.vault || h.vault == Vault::Trial)
        && (!foe.wild || (h.wild_joined && wild::in_range(h.at, foe.at)))
}

pub(super) fn cast_second_art(
    player: &mut Player,
    foes: &mut [Foe],
    defeated: &mut Vec<Defeat>,
    quay_sparring: bool,
    lock: Option<usize>,
) {
    let h = &mut player.hero;
    let cost = h.second_art_cost();
    if city::contains(h.at) && !quay_sparring {
        notice(h, "Weapons rest inside Moonwater Quay.");
        return;
    }
    if h.second_art_cooldown > 0 {
        return;
    }
    if h.qi < cost {
        notice(h, &format!("{} needs {cost} qi.", h.school.second_art()));
        return;
    }
    let origin = h.at;
    let end;
    let mut strike_recovery = RECOVERY;
    let mut refund = 0;
    if h.school == School::StoneStaff {
        if player.guard > 0 {
            notice(
                h,
                "Wait until your existing protection ends to take the vow.",
            );
            return;
        }
        h.vow_ticks = VOW_TICKS;
        end = origin;
    } else {
        let range = h.school.targeted_art_reach(true).expect("targeted art");
        let target = foes
            .iter()
            .enumerate()
            .filter(|(_, e)| {
                can_hit(h, e)
                    && lock.is_none_or(|id| id == e.id)
                    && origin.distance(e.at) <= range
                    && clear_combat_path(origin, e.at)
            })
            .min_by(|(_, a), (_, b)| origin.distance(a.at).total_cmp(&origin.distance(b.at)));
        let Some((index, target)) = target else {
            notice(
                h,
                &format!(
                    "{} needs a visible target within {range:.0}.",
                    h.school.second_art()
                ),
            );
            return;
        };
        let distance = origin.distance(target.at);
        h.face_point(target.at);
        let damage = h.second_art_damage();
        if h.school == School::JadeBlade {
            // Stay outside the target's center. Never step backward at close range.
            end = origin.toward(target.at, (distance - 30.).max(0.));
            h.at = end;
            damage_foe(h.id, &mut foes[index], damage, defeated);
            if h.combo >= 2 {
                strike_recovery = REED_CHAIN_RECOVERY;
                notice(h, "Reed Flash spent the chain. Follow with J.");
            }
            h.combo = 0;
            player.combo_ticks = 0;
        } else {
            // Resolve every hit from the pre-retreat origin. The center trace
            // stops at cover, and each potential victim still needs line of sight.
            let dir = h.facing;
            end = clipped(origin, dir, SILK_RANGE);
            let length = origin.distance(end);
            let mut pierced = 0;
            for (i, foe) in foes.iter_mut().enumerate() {
                let dx = foe.at.x - origin.x;
                let dz = foe.at.z - origin.z;
                let along = dx * dir.x + dz * dir.z;
                let across = dx * dir.z - dz * dir.x;
                if i == index
                    || (can_hit(h, foe)
                        && (-0.001..=length + 0.001).contains(&along)
                        && across.abs() <= SILK_HALF_WIDTH + 0.001
                        && clear_combat_path(origin, foe.at))
                {
                    damage_foe(h.id, foe, damage, defeated);
                    pierced += 1;
                }
            }
            if pierced >= 2 {
                refund = SILK_PIERCING_REFUND;
                notice(h, &format!("Pierced {pierced} foes. +{refund} qi."));
            }
            h.at = clipped(origin, dir, -SILK_RETREAT);
        }
    }
    h.second_art_trace = Some(CastTrace { origin, end });
    h.qi = h.qi - cost + refund;
    h.second_art_cooldown = h.second_art_cooldown();
    h.guard_ticks = 0;
    // Recovery cannot shorten a longer cooldown already in progress.
    h.cooldowns[0] = h.cooldowns[0].max(strike_recovery);
    for cd in &mut h.cooldowns[1..] {
        *cd = (*cd).max(RECOVERY);
    }
    h.guard_cooldown = h.guard_cooldown.max(RECOVERY);
    fx(h, Effect::SecondArt);
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: Point = Point::new(1100., 670.);

    fn fixture(school: School, offsets: &[(f32, f32)]) -> (World, u64) {
        let mut world = World::new();
        let id = world.join("Meilin", school).unwrap();
        world.players.get_mut(&id).unwrap().hero.at = AT;
        world.foes.truncate(offsets.len());
        for (foe, &(dx, dz)) in world.foes.iter_mut().zip(offsets) {
            foe.at = Point::new(AT.x + dx, AT.z + dz);
            foe.home = foe.at;
            foe.strike = u8::MAX;
            foe.hp = 300;
            foe.max_hp = 300;
        }
        (world, id)
    }

    fn press(w: &mut World, id: u64, input: Input) {
        w.input(id, input);
        w.step();
    }

    fn cast() -> Input {
        Input {
            second_art: true,
            ..Default::default()
        }
    }

    fn choose(gear: Gear) -> Input {
        Input {
            gear: Some(gear),
            ..Default::default()
        }
    }

    fn impact(w: &mut World, ticks: u8) {
        w.foes[0].telegraph = Some(Telegraph {
            at: AT,
            radius: 40.,
            kind: AttackKind::CrescentSweep,
            ticks,
            initial: ticks,
            direction: None,
        });
    }

    #[test]
    fn manual_offense_buffers_near_recovery_and_keeps_the_press_lock() {
        for (actions, second_art, timer) in [(BLADE, false, 0), (ART, false, 1), (0, true, 2)] {
            let (mut w, id) = fixture(School::MistFan, &[(32., 0.), (0., -39.)]);
            let h = &mut w.players.get_mut(&id).unwrap().hero;
            if timer < 2 {
                h.cooldowns[timer] = 4;
            } else {
                h.second_art_cooldown = 4;
            }
            w.input(id, Input {
                actions, second_art, target: Some(1), ..Default::default()
            });
            // A newer movement sample may carry a different selection.
            press(&mut w, id, Input { target: Some(0), ..Default::default() });
            for _ in 0..2 {
                press(&mut w, id, Input { target: Some(0), ..Default::default() });
                assert!(w.foes.iter().all(|f| f.hp == 300));
            }
            press(&mut w, id, Input { target: Some(0), ..Default::default() });
            assert_eq!(w.foes[0].hp, 300, "do not redirect a queued attack");
            let hp = w.foes[1].hp;
            assert!(hp < 300, "execute at the original cooldown and lock");
            for _ in 0..12 {
                w.step();
            }
            assert_eq!(w.foes[1].hp, hp, "one press means one attack");
        }
    }

    #[test]
    fn offense_buffer_cancels_on_defense_damage_and_invalid_target() {
        for cancel in [0, GUARD, DASH, TALK] {
            let (mut w, id) = fixture(School::JadeBlade, &[(35., 0.)]);
            w.players.get_mut(&id).unwrap().hero.cooldowns[0] = 4;
            press(&mut w, id, Input { actions: BLADE, target: Some(0), ..Default::default() });
            if cancel == 0 {
                impact(&mut w, 1);
            }
            press(&mut w, id, Input { actions: cancel, ..Default::default() });
            for _ in 0..4 {
                w.step();
            }
            assert_eq!(w.foes[0].hp, 300);
            assert_eq!(w.players[&id].hero.cooldowns[0], 0);
        }

        let (mut w, id) = fixture(School::MistFan, &[(55., 0.), (0., -85.)]);
        w.players.get_mut(&id).unwrap().hero.cooldowns[1] = 3;
        press(&mut w, id, Input { actions: ART, target: Some(1), ..Default::default() });
        w.foes[1].hp = 0;
        w.foes[1].respawn = u16::MAX;
        w.step();
        w.step();
        assert_eq!(w.foes[0].hp, 300);
        assert_eq!(w.players[&id].hero.qi, 100);
    }

    #[test]
    fn only_affordable_offense_near_recovery_can_be_buffered() {
        for (actions, second_art) in [(DASH, false), (GUARD, false), (0, true), (BLADE, false)] {
            let (mut w, id) = fixture(School::StoneStaff, &[(35., 0.)]);
            let h = &mut w.players.get_mut(&id).unwrap().hero;
            h.cooldowns = [5, 0, 3];
            h.guard_cooldown = 3;
            h.second_art_cooldown = 3;
            press(&mut w, id, Input { actions, second_art, ..Default::default() });
            for _ in 0..8 {
                w.step();
            }
            let h = &w.players[&id].hero;
            assert_eq!(h.at, AT);
            assert_eq!((h.vow_ticks, h.second_art_cooldown, h.guard_cooldown), (0, 0, 0));
            assert_eq!(h.cooldowns, [0; 3]);
            assert_eq!(w.foes[0].hp, 300);
        }

        let (mut w, id) = fixture(School::MistFan, &[(65., 0.)]);
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.second_art_cooldown = 4;
        h.qi = h.second_art_cost() - 1;
        press(&mut w, id, cast());
        for _ in 0..5 {
            w.step();
        }
        let h = &w.players[&id].hero;
        assert!(h.qi >= h.second_art_cost(), "qi eventually recovers");
        assert_eq!(h.second_art_cooldown, 0, "an unaffordable press never queues");
        assert_eq!(w.foes[0].hp, 300);
    }

    #[test]
    fn archer_focuses_moonshot_and_serializes_the_real_shot_path() {
        let (mut w, id) = fixture(School::MistFan, &[(91., 0.), (0., -135.), (0., 222.)]);
        press(
            &mut w,
            id,
            Input {
                actions: ART,
                target: Some(2),
                ..Default::default()
            },
        );
        let h = &w.players[&id].hero;
        assert_eq!(h.qi, 100);
        assert!(h.arrow_trace.is_none());
        let end = w.foes[1].at;
        press(
            &mut w,
            id,
            Input {
                actions: ART,
                target: Some(1),
                ..Default::default()
            },
        );
        let h = &w.players[&id].hero;
        let expected = Some(CastTrace { origin: AT, end });
        assert_eq!(
            (w.foes[0].hp, w.foes[1].hp, w.foes[2].hp),
            (300, 300 - h.art_damage(), 300)
        );
        assert_eq!(
            (h.qi, h.facing, h.arrow_trace),
            (77, Point::new(0., -1.), expected)
        );
        let snapshot: View =
            serde_json::from_slice(&serde_json::to_vec(&w.view(id)).unwrap()).unwrap();
        assert_eq!(snapshot.heroes[0].arrow_trace, expected);
        for _ in 0..9 {
            w.step();
        }
        assert!(w.players[&id].hero.arrow_trace.is_none());
    }

    #[test]
    fn landed_strike_faces_lock_and_art_recovery_allows_full_speed_strafing() {
        let (mut w, id) = fixture(School::JadeBlade, &[(10., 0.), (0., -45.)]);
        press(
            &mut w,
            id,
            Input {
                actions: BLADE,
                target: Some(1),
                ..Default::default()
            },
        );
        assert_eq!(w.players[&id].hero.facing, Point::new(0., -1.));
        press(
            &mut w,
            id,
            Input {
                target: Some(1),
                ..cast()
            },
        );
        let origin = w.players[&id].hero.at;
        press(
            &mut w,
            id,
            Input {
                x: 127,
                ..Default::default()
            },
        );
        let h = &w.players[&id].hero;
        assert_eq!(h.facing, Point::new(0., -1.));
        assert_eq!(h.at, Point::new(origin.x + 155. * TICK, origin.z));
        for _ in 1..RECOVERY {
            w.step();
        }
        assert_eq!(w.players[&id].hero.facing, Point::new(1., 0.));
    }

    #[test]
    fn reed_flash_preserves_locked_target_across_packets_and_spends_a_real_chain() {
        let (mut w, id) = fixture(School::JadeBlade, &[(15., 0.), (0., 110.)]);
        let strike = Input {
            actions: BLADE,
            target: Some(0),
            ..Default::default()
        };
        press(&mut w, id, strike);
        for _ in 0..7 {
            w.step();
        }
        press(&mut w, id, strike);
        assert_eq!(w.players[&id].hero.combo, 2);
        let target = w.foes[1].at;
        w.input(
            id,
            Input {
                target: Some(1),
                ..cast()
            },
        );
        press(
            &mut w,
            id,
            Input {
                target: Some(0),
                actions: BLADE | ART | GUARD | DASH,
                ..Default::default()
            },
        );
        let h = &w.players[&id].hero;
        assert_eq!((h.combo, h.qi, h.second_art_cooldown), (0, 78, 90));
        assert_eq!(w.foes[0].hp, 300 - 23 - 26);
        assert_eq!(w.foes[1].hp, 300 - 73);
        assert_eq!(h.at.distance(target), 30.);
        assert_eq!(h.facing, Point::new(0., 1.));
        assert_eq!(
            h.second_art_trace,
            Some(CastTrace {
                origin: AT,
                end: h.at
            })
        );
        assert_eq!(w.players[&id].combo_ticks, 0);
        let view: View = serde_json::from_slice(&serde_json::to_vec(&w.view(id)).unwrap()).unwrap();
        assert_eq!(view.heroes[0].second_art_trace, h.second_art_trace);
        for _ in 0..12 {
            w.step();
        }
        assert!(w.players[&id].hero.second_art_trace.is_none());
    }

    #[test]
    fn reed_chain_opens_j_early_without_skipping_the_last_strike_or_other_recovery() {
        let (mut w, id) = fixture(School::JadeBlade, &[(35., 0.)]);
        let strike = Input {
            actions: BLADE,
            ..Default::default()
        };
        press(&mut w, id, strike.clone());
        for _ in 0..7 {
            w.step();
        }
        press(&mut w, id, strike.clone());
        assert_eq!(w.players[&id].hero.combo, 2);
        for _ in 0..3 {
            w.step();
        }
        press(&mut w, id, cast());
        let hp_after_h = w.foes[0].hp;
        let h = &w.players[&id].hero;
        assert_eq!(h.cooldowns, [4, 8, 8]);
        assert_eq!(h.guard_cooldown, 8);
        assert!(h.notice.contains("spent the chain"));
        for _ in 0..3 {
            press(&mut w, id, strike.clone());
            assert_eq!(w.foes[0].hp, hp_after_h);
        }
        press(&mut w, id, strike.clone());
        let h = &w.players[&id].hero;
        assert_eq!(w.foes[0].hp, hp_after_h - h.strike_damage(1));
        assert_eq!((h.combo, h.cooldowns[1]), (1, 4));

        let (mut w, id) = fixture(School::JadeBlade, &[(35., 0.)]);
        press(&mut w, id, strike.clone());
        for _ in 0..7 {
            w.step();
        }
        press(&mut w, id, strike);
        press(&mut w, id, cast());
        assert_eq!(w.players[&id].hero.cooldowns, [7, 8, 8]);
    }

    #[test]
    fn timed_ward_shortens_bell_only_after_a_real_absorb_within_five_ticks() {
        for (age, reduction) in [(0, 12), (5, 12), (6, 0)] {
            let (mut w, id) = fixture(School::StoneStaff, &[(12., 0.)]);
            press(
                &mut w,
                id,
                Input {
                    actions: ART,
                    ..Default::default()
                },
            );
            let bell = w.players[&id].hero.art_cooldown();
            press(&mut w, id, cast());
            assert_eq!(w.players[&id].hero.second_art_cooldown, 0);
            for _ in 0..26 {
                w.step();
            }
            impact(&mut w, age + 1);
            press(&mut w, id, cast());
            for _ in 0..age {
                w.step();
            }
            let h = &w.players[&id].hero;
            assert_eq!(h.hp, h.max_hp);
            assert_eq!(h.vow_ticks, 0);
            assert_eq!(h.cooldowns[1], bell - 28 - age - reduction);
            assert_eq!(h.notice.contains("Runic Bell ready"), reduction > 0);
        }
        let (mut w, id) = fixture(School::StoneStaff, &[(12., 0.)]);
        w.players.get_mut(&id).unwrap().hero.cooldowns[1] = 11;
        impact(&mut w, 1);
        press(&mut w, id, cast());
        assert_eq!(w.players[&id].hero.cooldowns[1], RECOVERY);
    }

    #[test]
    fn silk_reversal_pierces_only_the_aimed_lane_then_retreats() {
        let (mut w, id) = fixture(
            School::MistFan,
            &[(90., 0.), (120., 22.), (70., -30.), (-30., 0.)],
        );
        press(
            &mut w,
            id,
            Input {
                target: Some(0),
                ..cast()
            },
        );
        let h = &w.players[&id].hero;
        assert_eq!(h.at, Point::new(1040., 670.));
        assert_eq!(
            h.second_art_trace,
            Some(CastTrace {
                origin: AT,
                end: Point::new(1280., 670.)
            })
        );
        assert_eq!(
            w.foes.iter().map(|f| f.hp).collect::<Vec<_>>(),
            [261, 261, 300, 300]
        );
        assert_eq!(h.qi, 88);
        assert!(h.notice.contains("Pierced 2 foes"));

        let (mut w, id) = fixture(School::MistFan, &[(90., 0.), (120., 0.)]);
        w.foes[1].hp = 0;
        w.foes[1].respawn = u16::MAX;
        press(&mut w, id, cast());
        assert_eq!(w.players[&id].hero.qi, 80, "corpses do not refund qi");

        let (mut w, id) = fixture(School::MistFan, &[(90., 0.), (120., 0.)]);
        w.players.get_mut(&id).unwrap().hero.qi = 12;
        press(&mut w, id, cast());
        assert_eq!(w.players[&id].hero.qi, 12, "pay full cost before refund");
        assert!(w.foes.iter().all(|f| f.hp == 300));
    }

    #[test]
    fn max_range_silk_does_not_reset_its_own_damage_or_pull_unhit_patrols() {
        let (mut w, id) = fixture(School::MistFan, &[(180., 0.), (180., 30.)]);
        press(&mut w, id, cast());
        assert_eq!(w.foes[0].hp, 261);
        assert!(w.players[&id].hero.threatened);
        assert_ne!(w.foes[0].at, w.foes[0].home);
        assert_eq!(w.foes[1].at, w.foes[1].home);
        w.step();
        assert_eq!(w.foes[0].hp, 261);
    }

    #[test]
    fn silk_cannot_pierce_the_gate_or_retreat_through_it() {
        let z = GATE_Z + 60.;
        for sign in [-1., 1.] {
            let (mut w, id) = fixture(School::MistFan, &[(0., 0.), (0., 0.)]);
            let origin = Point::new(GATE_X + 50., z);
            w.players.get_mut(&id).unwrap().hero.at = origin;
            w.foes[0].at = Point::new(origin.x + sign * 14., z);
            w.foes[1].at = Point::new(GATE_X - 50., z);
            press(
                &mut w,
                id,
                Input {
                    target: Some(0),
                    ..cast()
                },
            );
            let h = &w.players[&id].hero;
            let trace = h.second_art_trace.unwrap();
            assert!(clear_combat_path(origin, h.at) && clear_combat_path(origin, trace.end));
            assert_eq!(w.foes[0].last_hit, 39);
            assert_eq!(w.foes[1].last_hit, 0);
            let blocked = if sign < 0. { trace.end } else { h.at };
            assert!((blocked.x - (GATE_X + 28.)).abs() < 0.1);
        }
    }

    #[test]
    fn vow_converts_only_the_first_valid_hit_and_is_not_free_on_expiry() {
        let (mut w, id) = fixture(School::StoneStaff, &[(12., 0.)]);
        w.players.get_mut(&id).unwrap().hero.qi = 40;
        impact(&mut w, 2);
        press(&mut w, id, cast());
        assert_eq!(w.players[&id].hero.vow_ticks, 20);
        w.step();
        let h = &w.players[&id].hero;
        assert_eq!((h.qi, h.hp, h.vow_ticks), (56, 145, 0));
        assert_eq!(h.effect, Some(Effect::Parry));
        impact(&mut w, 1);
        press(&mut w, id, cast());
        assert_eq!(w.players[&id].hero.hp, 145 - 24);
        assert_eq!(w.players[&id].hero.qi, 56);

        let (mut w, id) = fixture(School::StoneStaff, &[(12., 0.)]);
        impact(&mut w, 21);
        press(&mut w, id, cast());
        for _ in 0..20 {
            w.step();
        }
        let h = &w.players[&id].hero;
        assert_eq!((h.vow_ticks, h.qi, h.hp), (0, 100 - 16 + 8, 145 - 24));
    }

    #[test]
    fn attacking_breaks_vow_instead_of_granting_free_offense() {
        let (mut w, id) = fixture(School::StoneStaff, &[(12., 0.)]);
        impact(&mut w, 9);
        press(&mut w, id, cast());
        for _ in 0..7 {
            w.step();
        }
        press(
            &mut w,
            id,
            Input {
                actions: BLADE,
                ..Default::default()
            },
        );
        let h = &w.players[&id].hero;
        assert_eq!(w.foes[0].hp, 277);
        assert_eq!((h.vow_ticks, h.hp), (0, 145 - 24));
    }

    #[test]
    fn second_press_does_not_chain_primary_or_overwrite_existing_cooldowns() {
        for (school, damage, cost, cd) in [
            (School::JadeBlade, 43, 22, 90),
            (School::MistFan, 39, 20, 100),
            (School::StoneStaff, 0, 16, 120),
        ] {
            let (mut w, id) = fixture(school, &[(18., 0.)]);
            w.players.get_mut(&id).unwrap().hero.cooldowns[2] = 36;
            let all = BLADE | ART | GUARD | DASH;
            press(
                &mut w,
                id,
                Input {
                    actions: all,
                    ..cast()
                },
            );
            let h = &w.players[&id].hero;
            assert_eq!(h.effect, Some(Effect::SecondArt));
            assert_eq!(h.cooldowns, [8, 8, 35]);
            assert_eq!(h.second_art_cooldown, cd);
            press(
                &mut w,
                id,
                Input {
                    actions: all,
                    ..Default::default()
                },
            );
            press(
                &mut w,
                id,
                Input {
                    actions: all,
                    ..cast()
                },
            );
            let h = &w.players[&id].hero;
            assert_eq!((h.second_art_cooldown, h.qi), (cd - 2, 100 - cost));
            assert_eq!(w.foes[0].hp, 300 - damage);
            for _ in 0..(cd - 2) {
                w.step();
            }
            assert_eq!(w.players[&id].hero.second_art_cooldown, 0);
            assert_eq!(w.foes[0].hp, 300 - damage, "no automatic recast");
            press(&mut w, id, cast());
            assert_eq!(w.players[&id].hero.second_art_cooldown, cd);
        }
    }

    #[test]
    fn blocked_invalid_or_ineligible_locks_never_charge_or_redirect() {
        for school in [School::JadeBlade, School::MistFan] {
            let (mut w, id) = fixture(school, &[(14., 0.), (40., 0.)]);
            w.foes[1].vault = true;
            for target in [1, usize::MAX] {
                press(
                    &mut w,
                    id,
                    Input {
                        target: Some(target),
                        ..cast()
                    },
                );
            }
            assert_eq!((w.foes[0].last_hit, w.foes[1].last_hit), (0, 0));
            let z = GATE_Z + 62.;
            let start = Point::new(GATE_X - 34., z);
            w.players.get_mut(&id).unwrap().hero.at = start;
            w.foes[0].at = Point::new(GATE_X + 34., z);
            press(
                &mut w,
                id,
                Input {
                    target: Some(0),
                    actions: ART | BLADE,
                    ..cast()
                },
            );
            let h = &w.players[&id].hero;
            assert_eq!((h.qi, h.second_art_cooldown, h.at), (100, 0, start));
            assert!(h.second_art_trace.is_none());
            assert_eq!(w.foes[0].last_hit, 0);
        }
    }

    #[test]
    fn no_cast_when_short_of_qi_or_in_the_quay() {
        for school in School::ALL {
            let (mut w, id) = fixture(school, &[(10., 0.)]);
            let h = &mut w.players.get_mut(&id).unwrap().hero;
            let cost = h.second_art_cost();
            h.ward_pendant = true;
            h.qi = cost + 1;
            press(&mut w, id, cast());
            assert_eq!(w.players[&id].hero.qi, cost + 1);
            let h = &mut w.players.get_mut(&id).unwrap().hero;
            h.at = city::ENTRY;
            h.qi = 100;
            w.foes[0].at = h.at;
            press(&mut w, id, cast());
            let h = &w.players[&id].hero;
            assert_eq!((h.qi, h.vow_ticks, h.second_art_cooldown), (100, 0, 0));
            assert_eq!(w.foes[0].last_hit, 0);
        }
    }

    #[test]
    fn gear_is_earned_persistent_and_swapping_never_heals() {
        let mut w = World::new();
        let id = w.join("Meilin", School::JadeBlade).unwrap();
        let old = serde_json::to_string(&w.progress(id).unwrap()).unwrap();
        assert!(!old.contains("gear") && !old.contains("second_art"));
        let mut save: Progress = serde_json::from_str(&old).unwrap();
        assert_eq!(save.gear, Gear::Traveler);
        save.gear = Gear::Ironbark;
        assert!(!w.restore_progress(id, save));
        press(&mut w, id, choose(Gear::RedJade));
        assert_eq!(w.players[&id].hero.gear, Gear::Traveler);

        w.start_warden_trial(id);
        let boss = w.foes.iter_mut().find(|e| e.boss).unwrap();
        boss.hp = 1;
        press(&mut w, id, cast());
        let h = &w.players[&id].hero;
        assert!(h.seal_unlocked && h.warden_wins == 1);
        let normal = h.max_hp;
        press(&mut w, id, choose(Gear::RedJade));
        assert_eq!(w.players[&id].hero.hp, normal - 15);
        press(&mut w, id, choose(Gear::Ironbark));
        let h = &w.players[&id].hero;
        assert_eq!((h.hp, h.max_hp), (normal - 15, normal + 20));
        let save: Progress =
            serde_json::from_str(&serde_json::to_string(&w.progress(id).unwrap()).unwrap())
                .unwrap();
        let mut fresh = World::new();
        let id = fresh.join("Meilin", School::JadeBlade).unwrap();
        assert!(fresh.restore_progress(id, save));
        let h = &fresh.players[&id].hero;
        assert_eq!((h.gear, h.max_hp), (Gear::Ironbark, normal + 20));
        assert!(h.second_art_trace.is_none());
        fresh.players.get_mut(&id).unwrap().hero.threatened = true;
        press(&mut fresh, id, choose(Gear::Traveler));
        assert_eq!(fresh.players[&id].hero.gear, Gear::Ironbark);
        fresh.step();
        assert_eq!(fresh.players[&id].hero.gear, Gear::Ironbark);
    }

    #[test]
    fn relics_affect_real_hits_not_misses_or_tooltips_only() {
        for (gear, basic, qi, primary, second) in [
            (Gear::Traveler, 23, 40, 65, 43),
            (Gear::RedJade, 31, 40, 65, 43),
            (Gear::RiverPearl, 18, 45, 65, 43),
            (Gear::Ironbark, 23, 40, 59, 37),
        ] {
            for (input, damage) in [
                (
                    Input {
                        actions: BLADE,
                        ..Default::default()
                    },
                    basic,
                ),
                (
                    Input {
                        actions: ART,
                        ..Default::default()
                    },
                    primary,
                ),
                (cast(), second),
            ] {
                let (mut w, id) = fixture(School::JadeBlade, &[(10., 0.)]);
                let h = &mut w.players.get_mut(&id).unwrap().hero;
                h.gear = gear;
                h.seal_unlocked = true;
                h.qi = 40;
                press(&mut w, id, input);
                assert_eq!(w.foes[0].last_hit, damage);
                if input.actions == BLADE {
                    assert_eq!(w.players[&id].hero.qi, qi);
                }
            }
        }
        let (mut w, id) = fixture(School::JadeBlade, &[(90., 0.)]);
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.gear = Gear::RiverPearl;
        h.seal_unlocked = true;
        h.qi = 40;
        press(
            &mut w,
            id,
            Input {
                actions: BLADE,
                ..Default::default()
            },
        );
        assert_eq!(w.players[&id].hero.qi, 40);
    }
}
