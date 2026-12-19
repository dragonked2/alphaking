use lantern_vale::{
    gear::Gear,
    navigation::{axes, plan},
    post::{self, Delivery, Post},
    world::{
        ART, BLADE, CAMP, DASH, ELDER, GUARD, Hero, Input, Oath, Point, Quest, School, TALK, TONIC,
        World,
    },
};

#[test]
fn the_floodmarks_walks_real_regions_uses_portals_and_pays_once() {
    use lantern_vale::{
        city::Quay,
        expedition::Expedition,
        survey::{self, Site, Survey},
        waygate::GATES,
    };
    let school = School::StoneStaff;
    let talk = Input {
        actions: TALK,
        ..Input::default()
    };
    let mut world = World::new();
    let id = world.join("Surveyor", school).unwrap();
    let mut chapter = world.progress(id).unwrap();
    assert!(
        !serde_json::to_value(&chapter)
            .unwrap()
            .as_object()
            .unwrap()
            .contains_key("survey")
    );
    walk(&mut world, id, Site::Desk.at());
    tick(&mut world, id, talk);
    assert_eq!(hero(&world, id).survey, Survey::Unstarted);
    chapter.quay = Quay::Complete;
    chapter.quest = Quest::Complete;
    chapter.expedition = Expedition::Complete;
    assert!(world.restore_progress(id, chapter));
    let check = |w: &mut World, id, site: Site, step: Survey| {
        walk(w, id, site.at());
        tick(w, id, talk);
        assert_eq!(
            hero(w, id).survey,
            step,
            "{}: {}",
            site.name(),
            hero(w, id).notice
        );
    };
    check(&mut world, id, Site::Desk, Survey::Tide);
    let cross = |w: &mut World, id, index: usize| {
        walk(w, id, GATES[index].at);
        tick(w, id, talk);
        assert_eq!(hero(w, id).at, GATES[GATES[index].destination].arrival);
    };
    cross(&mut world, id, 0);
    check(&mut world, id, Site::Gauge, Survey::Sun);
    check(&mut world, id, Site::Dial, Survey::Well);
    cross(&mut world, id, 2);
    check(&mut world, id, Site::Crown, Survey::Well);
    check(&mut world, id, Site::Reed, Survey::Crown);
    let save = serde_json::to_vec(&world.progress(id).unwrap()).unwrap();
    let mut next = World::new();
    let id = next.join("Surveyor", school).unwrap();
    assert!(next.restore_progress(id, serde_json::from_slice(&save).unwrap()));
    check(&mut next, id, Site::Crown, Survey::Return);
    let before = hero(&next, id);
    check(&mut next, id, Site::Desk, Survey::Complete);
    let after = hero(&next, id);
    assert_eq!(after.coins, before.coins + survey::REWARD.1);
    assert!(after.level > before.level || after.xp > before.xp);
    tick(&mut next, id, talk);
    assert_eq!(hero(&next, id).coins, after.coins);
    let mut impossible = next.progress(id).unwrap();
    impossible.expedition = Expedition::Dormant;
    assert!(!next.restore_progress(id, impossible));
    let saved = next.progress(id).unwrap();
    let mut preview = World::new();
    let preview_id = preview.join("Preview", school).unwrap();
    assert!(preview.start_survey_rehearsal(preview_id));
    tick(&mut preview, preview_id, talk);
    assert_eq!(hero(&preview, preview_id).survey, Survey::Tide);
    assert!(preview.progress(preview_id).is_none());
    assert!(!preview.restore_progress(preview_id, saved));
}

#[test]
fn moonwater_ledger_opens_the_return_route_and_survives_reload() {
    use lantern_vale::{
        city::{self, Quay},
        waygate::GATES,
    };
    let talk = Input {
        actions: TALK,
        ..Input::default()
    };
    let school = School::StoneStaff;
    let mut w = World::new();
    let id = w.join("Ledger carrier", school).unwrap();
    walk(&mut w, id, GATES[0].at);
    tick(&mut w, id, talk);
    assert!(hero(&w, id).notice.contains("mooring ledger"));
    for (at, stage) in [
        (city::STEWARD, Quay::Inspect),
        (city::DOCK, Quay::Report),
        (city::STEWARD, Quay::Complete),
    ] {
        walk(&mut w, id, at);
        tick(&mut w, id, talk);
        assert_eq!(hero(&w, id).quay, stage);
    }
    walk(&mut w, id, GATES[1].at);
    tick(&mut w, id, talk);
    assert_eq!(hero(&w, id).at, GATES[0].arrival);
    let save = serde_json::to_vec(&w.progress(id).unwrap()).unwrap();
    let mut after = World::new();
    let player = after.join("Ledger carrier", school).unwrap();
    assert!(after.restore_progress(player, serde_json::from_slice(&save).unwrap()));
    walk(&mut after, player, GATES[0].at);
    tick(&mut after, player, talk);
    assert_eq!(hero(&after, player).at, GATES[1].arrival);
    assert_eq!(hero(&after, player).quay, Quay::Complete);
}

#[test]
fn workshop_gear_and_second_arts_can_be_used_to_clear_the_real_warden() {
    for (school, gear) in
        School::ALL
            .into_iter()
            .zip([Gear::RedJade, Gear::RiverPearl, Gear::Ironbark])
    {
        let mut w = World::new();
        let id = w.join("Workshop player", school).unwrap();
        w.start_warden_trial(id);
        let mut training = w.progress(id).unwrap();
        training.seal_unlocked = true;
        assert!(w.restore_progress(id, training));
        let was_hp = hero(&w, id).max_hp;
        tick(
            &mut w,
            id,
            Input {
                gear: Some(gear),
                ..Input::default()
            },
        );
        assert_eq!(hero(&w, id).gear, gear);
        assert_eq!(
            hero(&w, id).max_hp,
            was_hp.saturating_add_signed(gear.health_bonus())
        );
        let boss = w.view(id).foes.iter().find(|e| e.boss).unwrap().id;
        tick(
            &mut w,
            id,
            Input {
                second_art: true,
                target: Some(boss),
                ..Input::default()
            },
        );
        assert!(
            hero(&w, id).second_art_cooldown > 0,
            "{} should cast in the workshop",
            school.name()
        );
        assert!(hero(&w, id).second_art_trace.is_some());
        for _ in 0..1300 {
            if hero(&w, id).warden_wins > 0 {
                break;
            }
            step_combat(&mut w, id, true);
        }
        let h = hero(&w, id);
        assert!(
            h.warden_wins > 0 && h.quest == Quest::Claim,
            "{} should win using {}",
            school.name(),
            gear.name()
        );
        let saved = serde_json::to_vec(&w.progress(id).unwrap()).unwrap();
        let mut reload = World::new();
        let restored = reload.join("Workshop player", school).unwrap();
        assert!(reload.restore_progress(restored, serde_json::from_slice(&saved).unwrap()));
        assert_eq!(hero(&reload, restored).gear, gear);
    }
}

#[test]
fn kingfisher_post_delivers_to_only_one_recipient_and_reloads() {
    let talk = Input {
        actions: TALK,
        ..Input::default()
    };
    for branch in [Delivery::Inn, Delivery::Dyer] {
        let mut w = World::new();
        let id = w.join("Courier", School::JadeBlade).unwrap();
        let pre_018 = serde_json::to_value(w.progress(id).unwrap()).unwrap();
        assert!(!pre_018.as_object().unwrap().contains_key("post"));
        let old = serde_json::from_value(pre_018).unwrap();
        assert!(w.restore_progress(id, old));
        tick(&mut w, id, talk);
        assert_eq!(
            hero(&w, id).post,
            Post::Unstarted,
            "cannot accept from spawn"
        );
        walk(&mut w, id, post::MEI);
        tick(&mut w, id, talk);
        assert_eq!(hero(&w, id).post, Post::Carry);
        let partial_json = serde_json::to_vec(&w.progress(id).unwrap()).unwrap();

        let mut w = World::new();
        let id = w.join("Courier", School::JadeBlade).unwrap();
        assert!(w.restore_progress(id, serde_json::from_slice(&partial_json).unwrap()));
        assert_eq!(hero(&w, id).post, Post::Carry);
        walk(&mut w, id, branch.approach());
        tick(&mut w, id, talk);
        let delivered = w.progress(id).unwrap();
        assert_eq!(delivered.post, Post::Complete(branch));
        assert_eq!((delivered.coins, delivered.tonics - 3), branch.reward());
        walk(&mut w, id, post::MEI);
        tick(&mut w, id, talk);
        assert_eq!(w.progress(id), Some(delivered.clone()));

        let encoded = serde_json::to_vec(&delivered).unwrap();
        let mut after = World::new();
        let id = after.join("Courier", School::JadeBlade).unwrap();
        assert!(after.restore_progress(id, serde_json::from_slice(&encoded).unwrap()));
        assert_eq!(after.progress(id), Some(delivered));
        let alternate = match branch {
            Delivery::Inn => Delivery::Dyer,
            Delivery::Dyer => Delivery::Inn,
        };
        walk(&mut after, id, alternate.approach());
        tick(&mut after, id, talk);
        assert_eq!(hero(&after, id).post, Post::Complete(branch));
        assert!(hero(&after, id).coins <= branch.reward().0);
    }
}

#[test]
fn populated_solo_allows_a_real_detour_before_the_main_story() {
    let mut w = World::new();
    let id = w.join("Rambler", School::JadeBlade).unwrap();
    w.start_adventure(id);
    assert!(w.populate_solo_adventure(id));
    assert_eq!(w.road_population().unwrap().travelers, 10);
    assert!(!w.populate_solo_adventure(id));
    assert!(w.progress(id + 1).is_none());
    let talk = Input {
        actions: TALK,
        ..Input::default()
    };
    walk(&mut w, id, post::MEI);
    tick(&mut w, id, talk);
    assert_eq!(hero(&w, id).post, Post::Carry);
    walk(&mut w, id, Delivery::Inn.approach());
    tick(&mut w, id, talk);
    let progress = w.progress(id).unwrap();
    assert_eq!(progress.quest, Quest::Unstarted);
    assert_eq!(progress.post, Post::Complete(Delivery::Inn));
    assert_eq!(progress.coins, Delivery::Inn.reward().0);
    let mut fresh = World::new();
    let restored = fresh.join("Rambler", School::JadeBlade).unwrap();
    assert!(fresh.restore_progress(restored, progress.clone()));
    assert!(fresh.populate_solo_adventure(restored));
    assert_eq!(fresh.progress(restored), Some(progress));
    assert_eq!(fresh.road_population().unwrap().delivered, 0);
}

fn hero(w: &World, id: u64) -> Hero {
    w.view(id).heroes.into_iter().find(|h| h.id == id).unwrap()
}
fn tick(w: &mut World, id: u64, input: Input) {
    w.input(id, input);
    w.step();
}
fn walk(w: &mut World, id: u64, goal: Point) {
    let path = plan(hero(w, id).at, goal).expect("landmark should be reachable");
    for point in path {
        let mut arrived = false;
        for _ in 0..250 {
            let h = hero(w, id);
            if h.at.distance(point) < 8.2 {
                arrived = true;
                break;
            }
            let (x, z) = axes(point.x - h.at.x, point.z - h.at.z);
            tick(
                w,
                id,
                Input {
                    x,
                    z,
                    actions: if h.hp < h.max_hp / 2 { TONIC } else { 0 },
                    ..Input::default()
                },
            );
        }
        assert!(
            arrived,
            "could not reach {point:?} from {:?}",
            hero(w, id).at
        );
    }
}
fn step_combat(w: &mut World, id: u64, boss: bool) {
    let view = w.view(id);
    let h = view.heroes.iter().find(|h| h.id == id).unwrap();
    let foe = view
        .foes
        .iter()
        .filter(|f| f.hp > 0 && f.boss == boss)
        .filter(|f| {
            boss || h
                .patrol_marks
                .is_none_or(|mask| f.id <= 2 && mask & (1 << f.id) == 0)
        })
        .min_by(|a, b| a.at.distance(h.at).total_cmp(&b.at.distance(h.at)))
        .expect("target should be alive");
    let distance = h.at.distance(foe.at);
    let mut input = Input {
        target: Some(foe.id),
        ..Input::default()
    };
    if h.hp < h.max_hp / 2 && h.tonics > 0 {
        input.actions |= TONIC;
    }
    if let Some(mark) = foe.telegraph
        && h.at.distance(mark.at) <= mark.radius
    {
        if mark.ticks <= 3 && h.guard_cooldown == 0 && h.qi >= 12 {
            input.actions |= GUARD;
            return tick(w, id, input);
        }
        if mark.ticks <= 5 {
            (input.x, input.z) = axes(h.at.x - mark.at.x, h.at.z - mark.at.z);
            if h.cooldowns[2] == 0 {
                input.actions |= DASH;
            }
            return tick(w, id, input);
        }
    }
    if distance > 105. {
        (input.x, input.z) = axes(foe.at.x - h.at.x, foe.at.z - h.at.z);
    }
    if distance < 88. {
        input.actions |= BLADE;
    }
    if distance < 156. {
        input.actions |= ART;
    }
    tick(w, id, input);
}

#[test]
fn guided_chapter_is_finishable_and_its_reward_reloads() {
    let mut w = World::new();
    let id = w.join("Chapter playtest", School::MistFan).unwrap();
    w.start_adventure(id);
    assert!(hero(&w, id).at.distance(ELDER) < 75.);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).quest, Quest::Hunt(0));
    tick(
        &mut w,
        id,
        Input {
            oath: Some(Oath::Vanguard),
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).oath, None, "cannot earn chapter gear early");
    walk(&mut w, id, Point::new(1012., 691.));
    for _ in 0..1500 {
        if hero(&w, id).quest == Quest::Return {
            break;
        }
        step_combat(&mut w, id, false);
    }
    assert_eq!(
        hero(&w, id).quest,
        Quest::Return,
        "first hunt did not progress"
    );
    walk(&mut w, id, ELDER);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).quest, Quest::Trial);
    // Approach the north camp through the clear central road.
    walk(&mut w, id, Point::new(1300., 470.));
    assert!(hero(&w, id).at.distance(CAMP) < 240.);
    for _ in 0..1700 {
        if hero(&w, id).quest == Quest::Claim {
            break;
        }
        step_combat(&mut w, id, true);
    }
    assert_eq!(
        hero(&w, id).quest,
        Quest::Claim,
        "Warden encounter did not finish: {:?}",
        hero(&w, id)
    );
    assert!(hero(&w, id).seal_unlocked);
    walk(&mut w, id, ELDER);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).quest, Quest::Complete);
    let before_oath = hero(&w, id);
    let base = before_oath.max_hp;
    tick(
        &mut w,
        id,
        Input {
            oath: Some(Oath::Wayfarer),
            ..Input::default()
        },
    );
    let earned = hero(&w, id);
    assert_eq!(earned.oath, Some(Oath::Wayfarer));
    assert_eq!(earned.max_hp, base + 24);
    assert_eq!(
        earned.hp, before_oath.hp,
        "equipping Wayfarer must not grant free healing"
    );
    // Both schools are selected by actual game input once the earned Seal unlocks them.
    use lantern_vale::world::Mastery;
    tick(
        &mut w,
        id,
        Input {
            mastery: Some(Mastery::Precision),
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).mastery, Some(Mastery::Precision));
    // A motion-only packet in the same tick must not clear the choice.
    w.input(
        id,
        Input {
            mastery: Some(Mastery::Flow),
            ..Input::default()
        },
    );
    w.input(id, Input::default());
    w.step();
    assert_eq!(hero(&w, id).mastery, Some(Mastery::Flow));
    assert_eq!(hero(&w, id).art_cost(), 17);
    let bytes = serde_json::to_vec(&w.progress(id).unwrap()).unwrap();
    let mut restored = World::new();
    let restored_id = restored.join("Chapter playtest", School::MistFan).unwrap();
    assert!(restored.restore_progress(restored_id, serde_json::from_slice(&bytes).unwrap()));
    assert_eq!(hero(&restored, restored_id).oath, Some(Oath::Wayfarer));
    assert_eq!(hero(&restored, restored_id).max_hp, base + 24);
    assert_eq!(hero(&restored, restored_id).mastery, Some(Mastery::Flow));
}

#[test]
fn previous_save_without_an_oath_is_restored_and_can_choose_one() {
    let mut w = World::new();
    let id = w.join("Old character", School::JadeBlade).unwrap();
    let json = r#"{"schema":1,"school":"JadeBlade","level":3,"xp":17,"coins":91,"tonics":4,
         "quest":"Complete","seal_unlocked":true,"seal_equipped":true,"warden_wins":1}"#;
    assert!(w.restore_progress(id, serde_json::from_str(json).unwrap()));
    assert_eq!(hero(&w, id).oath, None);
    tick(
        &mut w,
        id,
        Input {
            oath: Some(Oath::Vanguard),
            ..Input::default()
        },
    );
    assert_eq!(
        hero(&w, id).oath,
        None,
        "cannot swap equipment away from Elder Lin"
    );
    walk(&mut w, id, ELDER);
    tick(
        &mut w,
        id,
        Input {
            oath: Some(Oath::Vanguard),
            ..Input::default()
        },
    );
    let selected = hero(&w, id);
    assert_eq!(selected.oath, Some(Oath::Vanguard));
    assert_eq!(selected.coins, 91);
    assert!(selected.seal_equipped);
}

#[test]
fn windglass_is_connected_and_awards_durable_resonance() {
    use lantern_vale::expedition::{BEACON, Expedition, KEEPER};
    use lantern_vale::world::AttackKind;
    let mut w = World::new();
    let id = w.join("Windglass traveler", School::StoneStaff).unwrap();
    let previous = r#"{"schema":1,"school":"StoneStaff","level":4,"xp":0,"coins":90,"tonics":5,
        "quest":"Complete","seal_unlocked":true,"seal_equipped":true,"warden_wins":1}"#;
    assert!(w.restore_progress(id, serde_json::from_str(previous).unwrap()));
    assert_eq!(hero(&w, id).expedition, Expedition::Dormant);
    assert_eq!(w.view(id).foes.iter().find(|e| e.expedition).unwrap().hp, 0);
    walk(&mut w, id, KEEPER);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).expedition, Expedition::Hunt);
    let mut gust_seen = false;
    for _ in 0..900 {
        let view = w.view(id);
        let h = view.heroes.iter().find(|h| h.id == id).unwrap();
        if h.expedition == Expedition::Attune {
            break;
        }
        let foe = view.foes.iter().find(|e| e.expedition).unwrap();
        let distance = h.at.distance(foe.at);
        let mut input = Input {
            target: Some(foe.id),
            ..Input::default()
        };
        if distance > 74. {
            (input.x, input.z) = axes(foe.at.x - h.at.x, foe.at.z - h.at.z);
        }
        if h.hp < h.max_hp / 2 {
            input.actions |= TONIC;
        }
        if let Some(mark) = foe.telegraph {
            if mark.kind == AttackKind::WindglassGust {
                gust_seen = true;
            }
            if mark.ticks <= 3 && mark.contains(h.at) {
                if h.guard_cooldown == 0 && h.qi >= 12 {
                    input.actions |= GUARD;
                } else if let Some(dir) = mark.direction {
                    (input.x, input.z) = axes(dir.z, -dir.x);
                    input.actions |= DASH;
                } else {
                    (input.x, input.z) = axes(h.at.x - mark.at.x, h.at.z - mark.at.z);
                    input.actions |= DASH;
                }
                tick(&mut w, id, input);
                continue;
            }
        }
        if gust_seen && distance < 87. {
            input.actions |= BLADE | ART;
        }
        tick(&mut w, id, input);
    }
    assert!(gust_seen);
    assert_eq!(hero(&w, id).expedition, Expedition::Attune);
    walk(&mut w, id, BEACON);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).expedition, Expedition::Claim);
    walk(&mut w, id, KEEPER);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).expedition, Expedition::Complete);
    let progress = w.progress(id).unwrap();
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(
        w.progress(id).unwrap(),
        progress,
        "cannot farm rewards via dialogue"
    );
    let mut next = World::new();
    let nid = next.join("Windglass traveler", School::StoneStaff).unwrap();
    assert!(next.restore_progress(
        nid,
        serde_json::from_slice(&serde_json::to_vec(&progress).unwrap()).unwrap()
    ));
    assert_eq!(hero(&next, nid).expedition, Expedition::Complete);
    tick(
        &mut next,
        nid,
        Input {
            actions: DASH,
            ..Input::default()
        },
    );
    let qi = hero(&next, nid).qi;
    for _ in 0..5 {
        tick(&mut next, nid, Input::default());
    }
    assert_eq!(hero(&next, nid).qi - qi, 3);
}

#[test]
fn moonwater_is_walkable_from_the_shrine_and_delivery_is_paid_once() {
    use lantern_vale::city::{self, Quay};
    use lantern_vale::world::{SPAWN, walkable};
    for (x, z, _, _) in city::BUILDINGS {
        assert!(!walkable(Point::new(x, z)), "exterior wall should be solid");
    }
    assert!(walkable(city::ENTRY) && walkable(city::STEWARD) && walkable(city::DOCK));
    assert!(plan(SPAWN, city::STEWARD).is_some());
    let mut w = World::new();
    let id = w.join("Moonwater traveler", School::StoneStaff).unwrap();
    walk(&mut w, id, city::STEWARD);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).quay, Quay::Inspect);
    walk(&mut w, id, city::DOCK);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).quay, Quay::Report);
    walk(&mut w, id, city::STEWARD);
    let coins = hero(&w, id).coins;
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).quay, Quay::Complete);
    assert_eq!(hero(&w, id).coins, coins + 24);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).coins, coins + 24);
    let encoded = serde_json::to_vec(&w.progress(id).unwrap()).unwrap();
    let mut reloaded = World::new();
    let next = reloaded
        .join("Moonwater traveler", School::StoneStaff)
        .unwrap();
    assert!(reloaded.restore_progress(next, serde_json::from_slice(&encoded).unwrap()));
    assert_eq!(hero(&reloaded, next).quay, Quay::Complete);
}

#[test]
fn vault_clear_yields_a_real_persistent_equipment_slot() {
    use lantern_vale::vault::{self, Vault};
    use lantern_vale::world::{AttackKind, WARD_PENDANT};
    let mut w = World::new();
    let id = w.join("Lantern Keeper", School::StoneStaff).unwrap();
    let v = r#"{"schema":1,"school":"StoneStaff","level":4,"xp":0,"coins":140,"tonics":6,
       "quest":"Complete","seal_unlocked":true,"seal_equipped":true,
       "warden_wins":1,"expedition":"Complete"}"#;
    assert!(w.restore_progress(id, serde_json::from_str(v).unwrap()));
    assert_eq!(hero(&w, id).vault, Vault::Unstarted);
    assert!(w.view(id).foes.iter().any(|e| e.vault && e.hp == 0));
    walk(&mut w, id, vault::KEEPER);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).vault, Vault::Ward);
    walk(&mut w, id, vault::LEVER);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).vault, Vault::Trial);
    let mut seen_cross = false;
    for _ in 0..1300 {
        let v = w.view(id);
        let h = v.heroes.iter().find(|h| h.id == id).unwrap();
        if h.vault == Vault::Claim {
            break;
        }
        let e = v.foes.iter().find(|e| e.vault).unwrap();
        let d = h.at.distance(e.at);
        let mut i = Input {
            target: Some(e.id),
            ..Input::default()
        };
        if h.hp < h.max_hp / 2 && h.tonics > 0 {
            i.actions |= TONIC;
        }
        if let Some(mark) = e.telegraph {
            if mark.kind == AttackKind::VaultCross {
                seen_cross = true;
            }
            if mark.ticks <= 5 && mark.contains(h.at) {
                if h.guard_cooldown == 0 && h.qi >= 12 && mark.ticks <= 3 {
                    i.actions |= GUARD;
                    tick(&mut w, id, i);
                    continue;
                }
                let heading = mark.direction.unwrap_or(Point::new(1., 0.));
                let goals = [(1., 1.), (1., -1.), (-1., 1.), (-1., -1.)].map(|(a, b)| {
                    Point::new(
                        mark.at.x + (heading.x * a - heading.z * b) * 53.,
                        mark.at.z + (heading.z * a + heading.x * b) * 53.,
                    )
                });
                let target = goals
                    .into_iter()
                    .filter(|p| lantern_vale::world::walkable(*p))
                    .min_by(|a, b| a.distance(h.at).total_cmp(&b.distance(h.at)))
                    .unwrap();
                (i.x, i.z) = axes(target.x - h.at.x, target.z - h.at.z);
                if h.cooldowns[2] == 0 {
                    i.actions |= DASH;
                }
                tick(&mut w, id, i);
                continue;
            }
        }
        if d > 59. {
            (i.x, i.z) = axes(e.at.x - h.at.x, e.at.z - h.at.z);
        }
        if seen_cross && d < 82. {
            i.actions |= BLADE | ART;
        }
        tick(&mut w, id, i);
    }
    assert!(seen_cross);
    assert_eq!(hero(&w, id).vault, Vault::Claim);
    walk(&mut w, id, vault::KEEPER);
    tick(
        &mut w,
        id,
        Input {
            actions: TALK,
            ..Input::default()
        },
    );
    assert_eq!(hero(&w, id).vault, Vault::Complete);
    let old_cost = hero(&w, id).art_cost();
    tick(
        &mut w,
        id,
        Input {
            actions: WARD_PENDANT,
            ..Input::default()
        },
    );
    assert!(hero(&w, id).ward_pendant);
    assert_eq!(hero(&w, id).art_cost(), old_cost + 2);
    let bytes = serde_json::to_vec(&w.progress(id).unwrap()).unwrap();
    let mut fresh = World::new();
    let saved = fresh.join("Lantern Keeper", School::StoneStaff).unwrap();
    assert!(fresh.restore_progress(saved, serde_json::from_slice(&bytes).unwrap()));
    assert!(hero(&fresh, saved).ward_pendant);
    assert_eq!(hero(&fresh, saved).vault, Vault::Complete);
}

#[test]
fn two_eligible_players_can_earn_credit_from_the_same_vaultkeeper() {
    use lantern_vale::vault::{self, Vault};
    let mut w = World::new();
    let a = w.join("First ally", School::StoneStaff).unwrap();
    let b = w.join("Second ally", School::StoneStaff).unwrap();
    for id in [a, b] {
        // Rehearsal is isolated by design. These players are in the real
        // shared world and resume ordinary, eligible campaign checkpoints.
        let mut progress = w.progress(id).unwrap();
        progress.quest = Quest::Complete;
        progress.expedition = lantern_vale::expedition::Expedition::Complete;
        progress.level = 4;
        progress.tonics = 5;
        progress.seal_unlocked = true;
        progress.seal_equipped = true;
        progress.warden_wins = 1;
        assert!(w.restore_progress(id, progress));
        walk(&mut w, id, vault::KEEPER);
        tick(
            &mut w,
            id,
            Input {
                actions: TALK,
                ..Input::default()
            },
        );
        walk(&mut w, id, vault::LEVER);
        tick(&mut w, id, Input::default());
        assert_eq!(hero(&w, id).vault, Vault::Ward);
    }
    for id in [a, b] {
        w.input(
            id,
            Input {
                actions: TALK,
                ..Input::default()
            },
        );
    }
    w.step();
    assert_eq!(hero(&w, a).vault, Vault::Trial);
    assert_eq!(hero(&w, b).vault, Vault::Trial);
    for _ in 0..600 {
        let v = w.view(a);
        if v.heroes.iter().all(|h| h.vault == Vault::Claim) {
            return;
        }
        let e = v.foes.iter().find(|e| e.vault).unwrap();
        assert!(e.hp > 0, "both contributors should receive the same clear");
        for h in &v.heroes {
            let mut input = Input {
                target: Some(e.id),
                ..Input::default()
            };
            if h.at.distance(e.at) > 55. {
                (input.x, input.z) = axes(e.at.x - h.at.x, e.at.z - h.at.z);
            } else {
                input.actions |= BLADE | ART;
            }
            if h.hp < h.max_hp / 2 && h.tonics > 0 {
                input.actions |= TONIC;
            }
            if let Some(mark) = e.telegraph
                && mark.ticks <= 3
                && mark.contains(h.at)
                && h.guard_cooldown == 0
                && h.qi >= 12
            {
                input.actions = GUARD;
            }
            w.input(h.id, input);
        }
        w.step();
    }
    panic!("the shared fight did not clear");
}
