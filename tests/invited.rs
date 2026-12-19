//! End-to-end: a real dedicated process, two invited clients, a real
//! one-time reward, forced shutdown, restart and a second hand-off attempt.
use lantern_vale::{
    post::{self, Delivery, Post},
    wire::{self, Command, Invite, PartyAction, Reply},
    world::{Hero, Input, Point, School, TALK, View},
};
use std::{
    fs,
    io::{BufRead, BufReader},
    net::TcpStream,
    path::PathBuf,
    process::{Child, Command as Process, Stdio},
    time::{Duration, Instant},
};

struct Fixture(PathBuf);
impl Fixture {
    fn new() -> Self {
        let bytes = wire::random_nonce().unwrap();
        let dir = std::env::temp_dir().join(format!(
            "vale-{:x}",
            u64::from_ne_bytes(bytes[..8].try_into().unwrap())
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
    fn cmd(&self) -> Process {
        let mut cmd = Process::new(env!("CARGO_BIN_EXE_vale-server"));
        cmd.arg("--host").arg(&self.0);
        cmd
    }
    fn provision(&self, slot: &str, name: &str, school: &str) -> Invite {
        let out = self
            .cmd()
            .args(["--create-slot", slot, "--name", name, "--school", school])
            .output()
            .unwrap();
        assert!(out.status.success());
        assert!(out.stderr.is_empty());
        assert!(out.stdout.len() < 160);
        let path = self.0.join("invites").join(format!("{slot}.json"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o077, 0);
        }
        Invite::read(path).unwrap()
    }
    fn start(&self) -> Server {
        let mut proc = self
            .cmd()
            .args(["--listen", "127.0.0.1:0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut header = String::new();
        BufReader::new(proc.stdout.take().unwrap())
            .read_line(&mut header)
            .unwrap();
        Server(proc, header.split_whitespace().last().unwrap().into())
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

struct Server(Child, String);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
struct Peer {
    writer: TcpStream,
    reader: BufReader<TcpStream>,
}
impl Peer {
    fn new(s: &Server) -> Self {
        let writer = TcpStream::connect(&s.1).unwrap();
        writer
            .set_read_timeout(Some(Duration::from_secs(3)))
            .unwrap();
        writer.set_nodelay(true).unwrap();
        Self {
            reader: BufReader::new(writer.try_clone().unwrap()),
            writer,
        }
    }
    fn connect(s: &Server, invite: &Invite) -> Self {
        let mut p = Self::new(s);
        let mut config = invite.clone();
        // Test listener allocates a different loopback port each restart.
        config.address = s.1.clone();
        wire::join_invited(&mut p.writer, &mut p.reader, &config).unwrap();
        p
    }
    fn reply(&mut self) -> Reply {
        wire::read_frame(&mut self.reader, wire::VIEW_LIMIT).unwrap()
    }
    fn view(&mut self) -> View {
        let Reply::State { view } = self.reply() else {
            panic!("Expected a world state")
        };
        view
    }
    fn play(&mut self, input: Input) -> View {
        wire::send_frame(&mut self.writer, &Command::Play { input }).unwrap();
        self.view()
    }
    fn party(&mut self, action: PartyAction) -> View {
        wire::send_frame(&mut self.writer, &Command::Party { action }).unwrap();
        self.view()
    }
    fn trade(&mut self, action: lantern_vale::trade::TradeAction) -> View {
        wire::send_frame(&mut self.writer, &Command::Trade { action }).unwrap();
        self.view()
    }
    fn guild(&mut self, action: lantern_vale::guild::GuildAction) -> View {
        wire::send_frame(&mut self.writer, &Command::Guild { action }).unwrap();
        self.view()
    }
    fn snapshot(&mut self) -> View {
        self.play(Input::default())
    }
    fn walk_and_talk(&mut self, other: &mut Peer, at: Point) -> Hero {
        let mut hero = own(self.play(Input::default()));
        let start = Instant::now();
        for i in 0..150 {
            if hero.at.distance(at) <= 24. {
                break;
            }
            let (x, z) = lantern_vale::navigation::axes(at.x - hero.at.x, at.z - hero.at.z);
            hero = own(self.play(Input {
                x,
                z,
                ..Default::default()
            }));
            if i % 12 == 0 {
                other.play(Input::default());
            }
            assert!(start.elapsed() < Duration::from_secs(9));
        }
        assert!(hero.at.distance(at) <= post::TALK_RANGE);
        self.play(Input {
            actions: TALK,
            ..Default::default()
        });
        for _ in 0..3 {
            self.play(Input::default());
        }
        own(self.play(Input::default()))
    }
}
fn own(view: View) -> Hero {
    view.heroes.into_iter().find(|h| h.id == view.own).unwrap()
}

#[test]
fn two_network_players_observe_the_same_gateway_but_only_one_has_access() {
    use lantern_vale::waygate::{GATES, USE_RADIUS};
    let data = Fixture::new();
    let cleared = data.provision("cleared", "Ledger Keeper", "jade");
    let fresh = data.provision("fresh", "Stranger", "mist");
    let progress = data.0.join("progress.json");
    let mut roster: serde_json::Value =
        serde_json::from_slice(&fs::read(&progress).unwrap()).unwrap();
    // This invited slot represents a character who completed the real ledger
    // quest (covered end to end in first_adventure); the other stays locked.
    roster["slots"]["cleared"]["progress"]["quay"] = serde_json::json!("Complete");
    fs::write(&progress, serde_json::to_vec(&roster).unwrap()).unwrap();
    let server = data.start();
    let mut cleared = Peer::connect(&server, &cleared);
    let mut fresh = Peer::connect(&server, &fresh);
    let talk = Input {
        actions: TALK,
        ..Input::default()
    };
    let here = GATES[0].at;
    let travel = |peer: &mut Peer, spectator: &mut Peer| {
        let h = own(peer.snapshot());
        let route = lantern_vale::navigation::plan(h.at, here).unwrap();
        let mut h = h;
        for next in route {
            let start = Instant::now();
            while h.at.distance(next) >= 8.2 {
                let (x, z) = lantern_vale::navigation::axes(next.x - h.at.x, next.z - h.at.z);
                h = own(peer.play(Input {
                    x,
                    z,
                    ..Default::default()
                }));
                spectator.snapshot();
                assert!(start.elapsed() < Duration::from_secs(10), "{:?}", h.at);
            }
        }
        assert!(h.at.distance(here) < USE_RADIUS);
        own(peer.snapshot())
    };
    let outsider = travel(&mut fresh, &mut cleared);
    fresh.play(talk);
    let mut blocked = own(fresh.snapshot());
    for _ in 0..25 {
        if blocked.notice.contains("mooring ledger") {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        blocked = own(fresh.snapshot());
    }
    assert_eq!(blocked.at, outsider.at);
    assert!(blocked.notice.contains("mooring ledger"));
    let insider = travel(&mut cleared, &mut fresh);
    assert_eq!(insider.quay, lantern_vale::city::Quay::Complete);
    cleared.play(talk);
    let mut moved = own(cleared.snapshot());
    for _ in 0..25 {
        if moved.at == GATES[1].arrival {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        moved = own(cleared.snapshot());
    }
    assert_eq!(moved.at, GATES[1].arrival, "{}", moved.notice);
    let mut view = fresh.snapshot();
    for _ in 0..25 {
        if view
            .heroes
            .iter()
            .any(|h| h.id == insider.id && h.at == moved.at)
        {
            break;
        }
        std::thread::sleep(Duration::from_millis(20));
        view = fresh.snapshot();
    }
    assert!(view.waygates);
    assert_eq!(
        view.heroes.iter().find(|h| h.id == insider.id).unwrap().at,
        moved.at
    );
    assert_eq!(own(view).at, outsider.at);
}

#[test]
fn two_invited_peers_one_reward_disconnect_and_hard_restart() {
    let data = Fixture::new();
    let a = data.provision("jade", "Jade", "jade");
    let b = data.provision("mist", "Mist", "mist");
    let server = data.start();
    let mut jade = Peer::connect(&server, &a);
    let start = own(jade.view());
    assert_eq!(start.name, "Jade");
    assert_eq!(start.school, School::JadeBlade);
    let mut mist = Peer::connect(&server, &b);
    assert_eq!(mist.view().heroes.len(), 2);
    assert!(matches!(
        Peer::connect(&server, &a).reply(),
        Reply::Error { .. }
    ));
    let mut guest = Peer::new(&server);
    wire::send_frame(
        &mut guest.writer,
        &Command::Join {
            version: wire::VERSION,
            name: "Guest".into(),
            school: School::StoneStaff,
        },
    )
    .unwrap();
    assert!(matches!(guest.reply(), Reply::Error { .. }));
    drop(guest);
    assert_eq!(jade.walk_and_talk(&mut mist, post::MEI).post, Post::Carry);
    drop(jade);
    // Reconnect to the same host after a client drop. Active leases must
    // release, but only after that connection has actually left the world.
    let mut jade = (0..20)
        .find_map(|_| {
            let mut peer = Peer::connect(&server, &a);
            if let Reply::State { view } = peer.reply() {
                assert_eq!(own(view).post, Post::Carry);
                Some(peer)
            } else {
                std::thread::sleep(Duration::from_millis(25));
                None
            }
        })
        .expect("slot did not release");
    let reward = jade.walk_and_talk(&mut mist, post::REN);
    assert_eq!(reward.post, Post::Complete(Delivery::Inn));
    assert_eq!(
        (reward.coins, reward.tonics),
        (start.coins + 8, start.tonics + 2)
    );
    drop(server);
    drop((jade, mist));
    let saved = fs::read_to_string(data.0.join("progress.json")).unwrap();
    assert!(!saved.contains("\"key\"") && !saved.contains("\"chat\""));
    let server = data.start();
    let mut jade = Peer::connect(&server, &a);
    let restored = own(jade.view());
    assert_eq!(restored.post, reward.post);
    assert_eq!(
        (restored.coins, restored.tonics),
        (reward.coins, reward.tonics)
    );
    let mut mist = Peer::connect(&server, &b);
    let other = own(mist.view());
    assert_eq!(other.school, School::MistFan);
    assert_eq!(other.post, Post::Unstarted);
    let again = jade.walk_and_talk(&mut mist, post::REN);
    assert_eq!((again.coins, again.tonics), (reward.coins, reward.tonics));
}

#[test]
fn private_slots_require_consistent_ledgers_and_exclusive_ownership() {
    let data = Fixture::new();
    data.provision("river", "River", "mist");
    let duplicate = [
        "--create-slot",
        "river",
        "--name",
        "Other",
        "--school",
        "jade",
    ];
    assert!(
        !data
            .cmd()
            .args(duplicate)
            .output()
            .unwrap()
            .status
            .success()
    );
    let host = data.start();
    assert!(
        !data
            .cmd()
            .args(["--create-slot", "oak", "--name", "Oak", "--school", "stone"])
            .output()
            .unwrap()
            .status
            .success()
    );
    drop(host);
    let path = data.0.join("progress.json");
    fs::write(&path, b"not a valid ledger").unwrap();
    assert!(
        !data
            .cmd()
            .args(["--listen", "127.0.0.1:0"])
            .output()
            .unwrap()
            .status
            .success()
    );
    assert_eq!(fs::read(&path).unwrap(), b"not a valid ledger");
    for alias in ["", "A", "slot.name", "con", "ab/c", "a b", "lpt1"] {
        assert!(!wire::valid_slot(alias));
    }
    for address in ["0.0.0.0:8000", "[::]:8000", "host:9000", "192.0.2.1:8000"] {
        assert!(wire::private_endpoint(address).is_err());
    }
}

#[test]
fn authenticated_party_controls_are_private_and_disconnect_returns_survivors() {
    let data = Fixture::new();
    let jade = data.provision("jade", "Jade", "jade");
    let mist = data.provision("mist", "Mist", "mist");
    let stone = data.provision("stone", "Stone", "stone");
    let server = data.start();
    let mut a = Peer::connect(&server, &jade);
    let leader = a.view().own;
    let mut b = Peer::connect(&server, &mist);
    let target = b.view().own;
    let mut c = Peer::connect(&server, &stone);
    let observer = c.view().own;
    let sent = a.party(PartyAction::Invite { target }).party.unwrap();
    assert_eq!(sent.outgoing.unwrap().leader, leader);
    let private = b.snapshot().party.unwrap();
    assert_eq!(private.incoming.unwrap().target, target);
    let outside = c.snapshot().party.unwrap();
    assert!(outside.incoming.is_none() && outside.outgoing.is_none() && outside.members.is_empty());
    assert!(
        c.party(PartyAction::Accept { leader })
            .party
            .unwrap()
            .members
            .is_empty()
    );
    b.party(PartyAction::Decline { leader });
    assert!(a.snapshot().party.unwrap().outgoing.is_none());
    a.party(PartyAction::Invite { target });
    let group = b.party(PartyAction::Accept { leader }).party.unwrap();
    assert_eq!(group.members, [leader, target]);
    assert_eq!(group.names[0].1, "Jade");
    assert_eq!(group.schools[1].1, School::MistFan);
    assert!(b.party(PartyAction::Start).party.unwrap().run.is_none());
    assert!(
        b.party(PartyAction::Invite { target: observer })
            .party
            .unwrap()
            .outgoing
            .is_none()
    );
    assert!(a.party(PartyAction::Start).party.unwrap().run.is_none());
    assert_eq!(b.party(PartyAction::Ready).party.unwrap().ready, [target]);
    assert!(a.party(PartyAction::Start).party.unwrap().run.is_some());
    let active = b.snapshot();
    assert_eq!(active.heroes.len(), 1);
    assert!(active.foes.is_empty() && active.chat.is_empty());
    let public = c.snapshot();
    assert_eq!(public.heroes.len(), 1);
    assert_eq!(public.heroes[0].id, observer);
    assert!(!public.foes.is_empty());
    assert!(public.party.unwrap().run.is_none());
    drop(a);
    let mut detached = None;
    for _ in 0..40 {
        let v = b.snapshot();
        if v.party.as_ref().unwrap().members.is_empty() {
            detached = Some(v);
            break;
        }
    }
    let detached = detached.expect("Leaving the last pair must end its instance.");
    assert!(detached.party.unwrap().run.is_none());
    assert!(!detached.foes.is_empty());
    assert!(detached.heroes.iter().all(|h| !h.silk_sigil));
    b.party(PartyAction::Invite { target: observer });
    c.party(PartyAction::Accept { leader: target });
    assert!(
        b.party(PartyAction::Leave)
            .party
            .unwrap()
            .members
            .is_empty()
    );
    assert!(c.snapshot().party.unwrap().members.is_empty());
}

/// Drive the same bounded Play and Party frames as the native client. No
/// state edits, debug flags, shortened timers or host-side test controls.
fn clear_silk_gate(a: &mut Peer, b: &mut Peer) -> (View, View) {
    use lantern_vale::expedition::{SilkAction as Move, SilkPhase as Phase, SilkPlace};
    let leader = a.snapshot().own;
    let target = b.snapshot().own;
    a.party(PartyAction::Invite { target });
    b.party(PartyAction::Accept { leader });
    b.party(PartyAction::Ready);
    assert!(a.party(PartyAction::Start).party.unwrap().running);
    let mut av = a.party(PartyAction::Expedition(Move::LeftSeal));
    let mut bv = b.party(PartyAction::Expedition(Move::RightSeal));
    let advance = |peer: &mut Peer, view: &View| {
        let run = view.party.as_ref().unwrap().run.as_ref().unwrap();
        let player = run.members.iter().find(|m| m.id == view.own).unwrap();
        let action = match run.phase {
            Phase::Seals | Phase::Victory => None,
            Phase::Failed => panic!("The pair failed to coordinate the seals or survive"),
            Phase::Defender if player.place != SilkPlace::Gate => Some(Move::Approach),
            Phase::Defender
                if player.defense_cooldown == 0 && run.warning.is_some_and(|w| w.ticks <= 8) =>
            {
                Some(Move::Dodge)
            }
            Phase::Defender if player.attack_cooldown <= 1 => Some(Move::Strike),
            _ => None,
        };
        match action {
            Some(movement) => peer.party(PartyAction::Expedition(movement)),
            None => peer.snapshot(),
        }
    };
    let deadline = Instant::now() + Duration::from_secs(40);
    loop {
        av = advance(a, &av);
        bv = advance(b, &bv);
        if [&av, &bv]
            .iter()
            .all(|v| v.party.as_ref().unwrap().run.as_ref().unwrap().phase == Phase::Victory)
        {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "Two peers did not finish the private encounter"
        );
    }
    for v in [&av, &bv] {
        assert!(v.foes.is_empty() && v.heroes.len() == 1);
        let party = v.party.as_ref().unwrap();
        assert!(party.result_ticks > 0 && party.running);
        assert!(
            party
                .run
                .as_ref()
                .unwrap()
                .members
                .iter()
                .all(|m| m.eligible)
        );
        let h = &v.heroes[0];
        assert!(h.silk_sigil);
        assert_eq!((h.coins, h.xp), (30, 60));
    }
    (av, bv)
}

#[test]
fn two_party_members_clear_then_reconnect_and_repeat_without_duplicate_loot() {
    let data = Fixture::new();
    let jade = data.provision("jade", "Jade", "jade");
    let mist = data.provision("mist", "Mist", "mist");
    let server = data.start();
    let mut a = Peer::connect(&server, &jade);
    let mut b = Peer::connect(&server, &mist);
    a.view();
    b.view();
    clear_silk_gate(&mut a, &mut b);
    // A visible victory must already have paid both players in one commit.
    drop(server);
    drop((a, b));
    let server = data.start();
    let mut a = Peer::connect(&server, &jade);
    let mut b = Peer::connect(&server, &mist);
    for v in [a.view(), b.view()] {
        assert!(v.party.as_ref().unwrap().members.is_empty());
        let h = own(v);
        assert!(h.silk_sigil);
        assert_eq!((h.coins, h.xp), (30, 60));
    }
    clear_silk_gate(&mut a, &mut b);
    let first = a.party(PartyAction::Return);
    assert!(!first.foes.is_empty());
    let p = first.party.unwrap();
    assert!(p.run.is_none() && p.running);
    assert_eq!(p.members.len(), 2);
    assert!(b.snapshot().foes.is_empty());
    let second = b.party(PartyAction::Return);
    assert!(!second.party.unwrap().running);
    assert!(
        a.party(PartyAction::Start).party.unwrap().run.is_none(),
        "New runs need fresh consent"
    );
}

/// Walk and interact through the actual Play protocol. A player's last
/// observed receipt sequence is carried on every work intent.
mod economy {
    use super::*;
    use lantern_vale::guild::{GuildAction, GuildSummary};
    use lantern_vale::works::{BENCH, COMMISSION, COMMISSION_SILVER, NODES, Recipe, WorkAction};

    fn approach(peer: &mut Peer, at: Point) -> Hero {
        let mut hero = own(peer.snapshot());
        for _ in 0..180 {
            if hero.at.distance(at) < 9. {
                break;
            }
            let (x, z) = lantern_vale::navigation::axes(at.x - hero.at.x, at.z - hero.at.z);
            hero = own(peer.play(Input {
                x,
                z,
                ..Default::default()
            }));
        }
        let hero = own(peer.snapshot());
        assert!(
            hero.at.distance(at) < 20.,
            "Route to {at:?} stopped at {:?}",
            hero.at
        );
        hero
    }

    fn work(peer: &mut Peer, hero: Hero, action: WorkAction) -> Hero {
        let seq = hero.works.seq();
        let mut result = own(peer.play(Input {
            work: Some(action),
            work_seq: seq,
            ..Default::default()
        }));
        for _ in 0..12 {
            if result.works.seq() != seq {
                break;
            }
            result = own(peer.snapshot());
        }
        assert_eq!(result.works.seq(), seq + 1, "{action:?}: {}", result.notice);
        let receipt = result.works.receipts.last().unwrap();
        assert_eq!((receipt.seq, receipt.action), (seq + 1, action));
        assert!(!receipt.label().is_empty());
        result
    }

    #[test]
    fn company_consent_real_deliveries_discount_and_succession_survive_restarts() {
        campaign(false);
    }

    #[test]
    #[ignore = "takes a full minute waiting for Wen's shared order to reopen"]
    fn company_full_commission_wait_with_no_timer_adjustments() {
        campaign(true);
    }

    // Fixture preparation only. Build valid workshop histories through normal
    // recipes. The visitor sold a kit before joining; both sellers have one
    // ready. No membership, award, countdown or direct wallet edits here.
    fn supply_profiles(data: &Fixture) {
        use lantern_vale::{works::Gathering, world::Progress};
        let file = data.0.join("progress.json");
        let mut ledger: serde_json::Value =
            serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert!(
            ledger.get("companies").is_none(),
            "v24 empty-ledger compatibility"
        );
        for slot in ["west_slot", "east_slot", "visitor_slot"] {
            let entry = &mut ledger["slots"][slot]["progress"];
            let mut profile: Progress = serde_json::from_value(entry.take()).unwrap();
            let mut hp = 100;
            let mut gathering = Gathering::default();
            let mut actions = vec![
                (NODES[0].at, WorkAction::Gather(0)),
                (NODES[2].at, WorkAction::Gather(2)),
                (NODES[3].at, WorkAction::Gather(3)),
                (BENCH, WorkAction::Craft(Recipe::KilnLantern)),
            ];
            if slot == "visitor_slot" {
                actions.push((COMMISSION, WorkAction::DeliverLantern));
            }
            for (at, action) in actions {
                gathering
                    .apply(
                        &mut profile.works,
                        at,
                        &mut hp,
                        100,
                        &mut profile.coins,
                        action,
                    )
                    .unwrap();
            }
            assert!(profile.works.valid());
            *entry = serde_json::to_value(profile).unwrap();
        }
        fs::write(file, serde_json::to_vec(&ledger).unwrap()).unwrap();
    }

    fn company(v: View) -> GuildSummary {
        v.guild.unwrap().company.unwrap()
    }

    fn to_wen(peer: &mut Peer) -> Hero {
        approach(peer, Point::new(438., 700.));
        approach(peer, Point::new(714., 691.));
        approach(peer, COMMISSION)
    }

    fn campaign(real_time: bool) {
        use GuildAction::*;
        let data = Fixture::new();
        let west = data.provision("west_slot", "Jun", "jade");
        let east = data.provision("east_slot", "Lian", "mist");
        let third = data.provision("visitor_slot", "Bai", "stone");
        supply_profiles(&data);
        let file = data.0.join("progress.json");
        let server = data.start();
        let mut jun = Peer::connect(&server, &west);
        let mut lian = Peer::connect(&server, &east);
        let mut bai = Peer::connect(&server, &third);
        let j = jun.view().own;
        let l = lian.view().own;
        bai.view();
        let created = company(jun.guild(Create {
            name: "Jade  Ferries".into(),
        }));
        assert_eq!(created.name, "Jade Ferries");
        assert!(created.members[0].own && created.members[0].leader);
        let offer = jun.guild(Invite { to: l }).guild.unwrap().outgoing.unwrap();
        assert_eq!((offer.from, offer.to), (j, l));
        let observer = bai.snapshot();
        assert!(
            !serde_json::to_string(&observer)
                .unwrap()
                .contains("Jade Ferries")
        );
        assert_eq!(observer.guild.unwrap(), Default::default());
        assert!(
            bai.guild(Accept { id: offer.id })
                .guild
                .unwrap()
                .company
                .is_none()
        );
        assert_eq!(company(jun.guild(Accept { id: offer.id })).members.len(), 1);
        let seen = lian.snapshot().guild.unwrap();
        assert!(seen.company.is_none());
        assert_eq!(seen.incoming.unwrap().id, offer.id);
        let joined = company(lian.guild(Accept { id: offer.id }));
        assert_eq!(joined.members.len(), 2);
        assert!(joined.members[1].own && !joined.members[1].leader);
        drop(server);
        drop((jun, lian, bai));

        // Reconnect the second member first. Connection IDs change; company
        // status and admission order must follow the authenticated slots.
        let server = data.start();
        let mut lian = Peer::connect(&server, &east);
        let roster = company(lian.view());
        assert!(roster.members[0].leader && !roster.members[0].online);
        assert!(roster.members[1].online && roster.members[1].own);
        assert_eq!(
            company(lian.guild(Accept { id: offer.id })).members.len(),
            2
        );
        let mut jun = Peer::connect(&server, &west);
        jun.view();
        let h = to_wen(&mut jun);
        let paid_a = work(&mut jun, h, WorkAction::DeliverLantern);
        assert_eq!(paid_a.coins, COMMISSION_SILVER);
        let first = lian.snapshot();
        assert!(first.steward.is_none() && first.works.commission_ticks > 0);
        let status = company(first);
        assert_eq!((status.marks, status.qualifying_members), (1, 1));
        assert!(status.members[0].contributed && !status.members[1].contributed);
        drop(server);
        drop((jun, lian));
        if real_time {
            std::thread::sleep(Duration::from_secs(61));
        } else {
            // Fast path simulates just the offline wait between live sales.
            let mut save: serde_json::Value =
                serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
            assert!(save["works"]["commission_until_ms"].as_u64().unwrap() > 0);
            save["works"]["commission_until_ms"] = 1.into();
            fs::write(&file, serde_json::to_vec(&save).unwrap()).unwrap();
        }
        let server = data.start();
        let mut lian = Peer::connect(&server, &east);
        let ready = lian.view();
        assert_eq!(ready.works.commission_ticks, 0);
        assert_eq!(company(ready).marks, 1);
        let h = to_wen(&mut lian);
        let paid_b = work(&mut lian, h, WorkAction::DeliverLantern);
        assert_eq!(paid_b.coins, COMMISSION_SILVER);
        // Hard kill on the first observed sale. The term and second receipt
        // must already be in the same commit, with no replay on recovery.
        drop(server);
        drop(lian);
        let save: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        let term = save["companies"]["term"].clone();
        assert_eq!(
            term["expires_ms"].as_u64().unwrap() - term["started_ms"].as_u64().unwrap(),
            lantern_vale::guild::TERM_MS
        );
        let server = data.start();
        let mut bai = Peer::connect(&server, &third);
        let public = bai.view();
        assert_eq!(public.steward.as_ref().unwrap().company, "Jade Ferries");
        assert_eq!(public.tonic_price(), public.road_event.tonic_price() - 1);
        let price = public.tonic_price();
        let json = serde_json::to_string(&public).unwrap();
        assert!(
            !json.contains("_slot") && !json.contains("pledge") && !json.contains("members\":[{")
        );
        assert_eq!(public.guild.unwrap(), Default::default());
        let buyer = to_wen(&mut bai);
        bai.play(Input {
            actions: TALK,
            ..Default::default()
        });
        let mut bought = own(bai.snapshot());
        for _ in 0..10 {
            if bought.tonics != buyer.tonics {
                break;
            }
            bought = own(bai.snapshot());
        }
        assert_eq!(
            (bought.coins, bought.tonics),
            (buyer.coins - price, buyer.tonics + 1)
        );
        let mut jun = Peer::connect(&server, &west);
        let mut lian = Peer::connect(&server, &east);
        assert_eq!(own(jun.view()).works, paid_a.works);
        assert_eq!(own(lian.view()).works, paid_b.works);
        let repeated = lian.play(Input {
            work: Some(WorkAction::DeliverLantern),
            work_seq: paid_b.works.seq() - 1,
            ..Default::default()
        });
        assert_eq!(company(repeated).marks, 2);
        let new = jun
            .guild(Invite { to: buyer.id })
            .guild
            .unwrap()
            .outgoing
            .unwrap();
        assert_eq!(company(bai.guild(Accept { id: new.id })).members.len(), 3);
        assert!(jun.guild(Leave).guild.unwrap().company.is_none());
        let inherited = company(lian.snapshot());
        assert_eq!((inherited.marks, inherited.qualifying_members), (2, 0));
        assert!(inherited.members[0].own && inherited.members[0].leader);
        assert_eq!(inherited.members[1].name, "Bai");
        drop(server);
        drop((jun, lian, bai));
        let saved: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert_eq!(saved["companies"]["term"], term, "no timer refresh");
        let server = data.start();
        let mut bai = Peer::connect(&server, &third);
        let mut lian = Peer::connect(&server, &east);
        assert_eq!(own(bai.view()).coins, bought.coins);
        let leader = lian.view();
        assert!(leader.steward.is_some());
        assert_eq!(company(leader).members[0].name, "Lian");
        lian.guild(Leave);
        let solo = bai.snapshot();
        assert!(solo.steward.is_none());
        assert_eq!(solo.tonic_price(), price + 1);
        assert!(company(solo).members[0].leader);
    }

    #[test]
    fn private_exchange_cancel_accept_and_forced_restart_settle_both_once() {
        use lantern_vale::trade::{EXCHANGE, Item, Stack, TradeAction::*};
        let data = Fixture::new();
        let a = data.provision("slot_a", "Jun", "jade");
        let b = data.provision("slot_b", "Lian", "mist");
        let c = data.provision("observer", "Bai", "stone");
        let server = data.start();
        let mut jun = Peer::connect(&server, &a);
        let j = jun.view().own;
        let west = Point::new(432., 699.);
        let bend = Point::new(429., 958.);
        approach(&mut jun, west);
        let h = approach(&mut jun, NODES[0].at);
        let before_j = work(&mut jun, h, WorkAction::Gather(0));
        approach(&mut jun, west);
        approach(&mut jun, EXCHANGE);
        let mut lian = Peer::connect(&server, &b);
        let l = lian.view().own;
        let reed = Stack {
            item: Item::Reed,
            qty: 1,
        };
        let clay = Stack {
            item: Item::Clay,
            qty: 1,
        };
        let terms = Offer {
            to: l,
            give: reed,
            want: clay,
        };
        // Both must be at Jade Pass, not just connected to the same host.
        assert!(jun.trade(terms).trade.unwrap().offer.is_none());
        for p in [west, bend] {
            approach(&mut lian, p);
            jun.snapshot();
        }
        let h = approach(&mut lian, NODES[3].at);
        let before_l = work(&mut lian, h, WorkAction::Gather(3));
        for p in [bend, west, EXCHANGE] {
            jun.snapshot();
            approach(&mut lian, p);
        }
        let mut bai = Peer::connect(&server, &c);
        bai.view();
        approach(&mut bai, west);
        approach(&mut bai, EXCHANGE);
        let initial = jun.trade(terms);
        let proposal = initial.trade.as_ref().unwrap().offer.unwrap();
        assert_eq!(
            (proposal.from, proposal.to, proposal.give, proposal.want),
            (j, l, reed, clay)
        );
        assert_eq!(own(initial).works, before_j.works);
        let seen = lian.snapshot();
        assert_eq!(seen.trade.as_ref().unwrap().offer.unwrap().id, proposal.id);
        assert_eq!(
            seen.trade.as_ref().unwrap().available,
            vec![(j, "Jun".to_string())]
        );
        assert_eq!(own(seen).works, before_l.works);
        let outside = bai.snapshot();
        let public = serde_json::to_string(&outside).unwrap();
        assert!(!public.contains("slot_a") && !public.contains("slot_b"));
        assert!(!public.contains(&proposal.id.to_string()));
        assert!(outside.heroes.iter().all(|h| h.works.is_empty()));
        assert_eq!(outside.trade.unwrap(), Default::default());
        assert!(
            bai.trade(Accept { id: proposal.id })
                .trade
                .unwrap()
                .offer
                .is_none()
        );
        assert_eq!(jun.snapshot().trade.unwrap().offer.unwrap().id, proposal.id);
        let cancelled = jun.trade(Cancel { id: proposal.id });
        assert!(cancelled.trade.as_ref().unwrap().offer.is_none());
        assert_eq!(own(cancelled).works, before_j.works);
        assert_eq!(
            own(lian.trade(Accept { id: proposal.id })).works,
            before_l.works
        );
        // Opposite direction, now Lian gives clay. An old acceptance may
        // not consume or replace the current proposal.
        let next = lian
            .trade(Offer {
                to: j,
                give: clay,
                want: reed,
            })
            .trade
            .unwrap()
            .offer
            .unwrap();
        let id = next.id;
        assert!(id != proposal.id && id != 0);
        assert_eq!(
            jun.trade(Accept { id: proposal.id })
                .trade
                .unwrap()
                .offer
                .unwrap()
                .id,
            id
        );
        let result = jun.trade(Accept { id });
        assert!(result.trade.as_ref().unwrap().offer.is_none());
        assert!(result.trade.as_ref().unwrap().notice.contains("complete"));
        // Kill after the very first receipt, before the sender polls again.
        drop(server);
        drop((jun, lian, bai));
        let completed = own(result);
        let server = data.start();
        let mut jun = Peer::connect(&server, &a);
        let mut lian = Peer::connect(&server, &b);
        let restored_j = own(jun.view());
        let restored_l = own(lian.view());
        assert_eq!(restored_j.works, completed.works);
        assert_eq!((restored_j.works.reed, restored_j.works.clay), (0, 1));
        assert_eq!((restored_l.works.reed, restored_l.works.clay), (1, 0));
        for (h, before, give, want) in [
            (&restored_j, &before_j, reed, clay),
            (&restored_l, &before_l, clay, reed),
        ] {
            assert_eq!(h.coins, before.coins);
            assert_eq!(h.works.seq(), before.works.seq() + 1);
            assert_eq!(
                h.works.receipts.last().unwrap().action,
                WorkAction::Barter { id, give, want }
            );
        }
        assert_eq!(own(jun.trade(Accept { id })).works, restored_j.works);
        assert_eq!(own(lian.snapshot()).works, restored_l.works);
        let mut bai = Peer::connect(&server, &c);
        assert!(bai.view().heroes.iter().all(|h| h.works.is_empty()));
    }

    #[test]
    fn competing_invited_gatherers_receive_one_private_receipt_and_one_shared_timer() {
        let data = Fixture::new();
        let a = data.provision("azur", "Azur", "jade");
        let b = data.provision("mira", "Mira", "mist");
        let server = data.start();
        let mut first = Peer::connect(&server, &a);
        let mut second = Peer::connect(&server, &b);
        first.view();
        second.view();
        for peer in [&mut first, &mut second] {
            approach(peer, Point::new(426., 729.));
            approach(peer, NODES[0].at);
        }
        let intent = Command::Play {
            input: Input {
                work: Some(WorkAction::Gather(0)),
                work_seq: 0,
                ..Default::default()
            },
        };
        // Issue both requests before consuming either response. Admission
        // order can vary; the invariant is one claim across both snapshots.
        wire::send_frame(&mut first.writer, &intent).unwrap();
        wire::send_frame(&mut second.writer, &intent).unwrap();
        first.view();
        second.view();
        for _ in 0..4 {
            first.snapshot();
            second.snapshot();
        }
        let check = |v: View| {
            assert!(v.works.depleted[0] > 0);
            assert!(
                v.heroes
                    .iter()
                    .filter(|h| h.id != v.own)
                    .all(|h| h.works.is_empty())
            );
            let stock = own(v).works;
            assert_eq!(stock.reed as usize, stock.receipts.len());
            stock
        };
        let one = check(first.snapshot());
        let two = check(second.snapshot());
        assert_eq!(one.reed + two.reed, 1);
        drop(server);
        drop((first, second));
        let server = data.start();
        let mut first = Peer::connect(&server, &a);
        let mut second = Peer::connect(&server, &b);
        assert_eq!(one, check(first.view()));
        assert_eq!(two, check(second.view()));
    }

    #[test]
    fn gathered_materials_crafted_lantern_and_silver_survive_a_hard_restart() {
        use WorkAction::*;
        let data = Fixture::new();
        let invite = data.provision("mei", "Mei", "jade");
        let second = data.provision("lin", "Lin", "mist");
        let file = data.0.join("progress.json");
        // These empty records deliberately have the v0.22 shape.
        let first: serde_json::Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
        assert!(first.get("works").is_none());
        assert!(first["slots"]["mei"]["progress"].get("works").is_none());
        let server = data.start();
        let mut peer = Peer::connect(&server, &invite);
        let start = own(peer.view());
        approach(&mut peer, Point::new(426., 729.));
        let h = approach(&mut peer, NODES[0].at);
        let h = work(&mut peer, h, Gather(0));
        assert_eq!(h.works.reed, 1);
        approach(&mut peer, Point::new(429., 958.));
        let h = approach(&mut peer, NODES[3].at);
        work(&mut peer, h, Gather(3));
        let h = approach(&mut peer, NODES[2].at);
        let h = work(&mut peer, h, Gather(2));
        assert_eq!((h.works.reed, h.works.clay), (1, 2));
        approach(&mut peer, Point::new(561., 952.));
        let h = approach(&mut peer, BENCH);
        let h = work(&mut peer, h, Craft(Recipe::KilnLantern));
        assert_eq!((h.works.reed, h.works.clay, h.works.kits), (0, 0, 1));
        // Stop immediately after the first observed craft. A successful
        // response must already have committed output, inputs and receipts.
        drop(server);
        drop(peer);
        let server = data.start();
        let mut peer = Peer::connect(&server, &invite);
        let resumed = peer.view();
        for i in [0, 2, 3] {
            assert!(resumed.works.depleted[i] > 0);
        }
        assert_eq!(own(resumed).works, h.works);
        approach(&mut peer, Point::new(438., 700.));
        let h = approach(&mut peer, Point::new(714., 691.));
        assert!(h.works.valid());
        let h = approach(&mut peer, COMMISSION);
        // A stale order is otherwise affordable and in range. It must not
        // consume the kit or reserve the shared commission.
        let order = Input {
            work: Some(DeliverLantern),
            work_seq: h.works.seq() - 1,
            ..Default::default()
        };
        peer.play(order);
        for _ in 0..3 {
            peer.snapshot();
        }
        let refused = peer.snapshot();
        assert_eq!(refused.works.commission_ticks, 0);
        let before = own(refused);
        assert_eq!((&before.works, before.coins), (&h.works, start.coins));
        let paid = work(&mut peer, before, DeliverLantern);
        assert_eq!(paid.coins, start.coins + COMMISSION_SILVER);
        assert_eq!(paid.works.kits, 0);
        assert_eq!(paid.works.seq(), 5);
        assert_eq!(paid.works.receipts.len(), 5);
        drop(server);
        drop(peer);
        let server = data.start();
        let mut peer = Peer::connect(&server, &invite);
        let v = peer.view();
        assert!(v.works.commission_ticks > 0);
        let after = own(v);
        assert_eq!((after.coins, &after.works), (paid.coins, &paid.works));
        let mut other = Peer::connect(&server, &second);
        let other_view = other.view();
        assert!(other_view.works.commission_ticks > 0);
        assert!(
            other_view.heroes.iter().all(|h| h.works.is_empty()),
            "Receipts are private to the slot."
        );
        peer.play(Input {
            work_seq: 4,
            ..order
        });
        for _ in 0..3 {
            peer.snapshot();
        }
        let again = own(peer.snapshot());
        assert_eq!((again.coins, again.works), (paid.coins, paid.works));
    }
}
