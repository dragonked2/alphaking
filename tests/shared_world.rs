use lantern_vale::{
    wire::{self, Command, Reply},
    world::{
        CHAT_CHARS, CHAT_HISTORY, CHAT_INTERVAL_TICKS, ChatLine, Input, MAX_PLAYERS, School, View,
        World,
    },
};
use std::{
    io::{BufRead, BufReader, Cursor},
    net::TcpStream,
    process::{Child, Command as Process, Stdio},
    time::Duration,
};

struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn server() -> (Server, String) {
    let mut p = Server(
        Process::new(env!("CARGO_BIN_EXE_vale-server"))
            .args(["--listen", "127.0.0.1:0"])
            .stdout(Stdio::piped())
            .spawn()
            .unwrap(),
    );
    let mut out = BufReader::new(p.0.stdout.take().unwrap());
    let mut line = String::new();
    out.read_line(&mut line).unwrap();
    let address = line
        .split_whitespace()
        .last()
        .expect("server startup address")
        .to_owned();
    (p, address)
}
struct Peer {
    out: TcpStream,
    input: BufReader<TcpStream>,
}
impl Peer {
    fn join(addr: &str, name: &str, school: School, version: u32) -> Self {
        let mut out = TcpStream::connect(addr).unwrap();
        out.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
        wire::send_frame(
            &mut out,
            &Command::Join {
                version,
                name: name.into(),
                school,
            },
        )
        .unwrap();
        Self {
            input: BufReader::new(out.try_clone().unwrap()),
            out,
        }
    }
    fn answer(&mut self) -> Reply {
        wire::read_frame(&mut self.input, wire::VIEW_LIMIT).unwrap()
    }
    fn view(&mut self) -> View {
        match self.answer() {
            Reply::State { view } => view,
            other => panic!("unexpected reply {other:?}"),
        }
    }
    fn play(&mut self, input: Input) -> View {
        wire::send_frame(&mut self.out, &Command::Play { input }).unwrap();
        self.view()
    }
    fn chat(&mut self, message: &str) -> View {
        wire::send_frame(
            &mut self.out,
            &Command::Chat {
                message: message.into(),
            },
        )
        .unwrap();
        self.view()
    }
}

#[test]
fn two_real_peers_chat_with_server_names_and_receive_private_rejections() {
    let (_server, addr) = server();
    let mut jade = Peer::join(&addr, " Jade! ", School::JadeBlade, wire::VERSION);
    assert!(jade.view().chat.is_empty());
    let mut mist = Peer::join(&addr, "Mist", School::MistFan, wire::VERSION);
    assert!(mist.view().chat.is_empty());

    // Oversized text under the frame limit is a recoverable user error.
    let rejected = jade.chat(&"x".repeat(CHAT_CHARS + 1));
    assert!(rejected.chat.is_empty() && rejected.chat_error.is_some());
    let rejected = jade.chat("/whisper Mist this must not be broadcast");
    assert!(rejected.chat.is_empty() && rejected.chat_error.is_some());
    assert!(mist.play(Input::default()).chat.is_empty());

    let sent = jade.chat("  Bridge   at   dusk?  灯  ");
    assert_eq!(
        sent.chat,
        [ChatLine {
            seq: 1,
            from: "Jade".into(),
            text: "Bridge at dusk? 灯".into()
        }]
    );
    assert!(sent.chat_error.is_none());
    let burst = jade.chat("second line too soon");
    assert_eq!(burst.chat, sent.chat);
    assert!(burst.chat_error.is_some());
    let received = mist.play(Input::default());
    assert_eq!(received.chat, sent.chat);
    assert!(received.chat_error.is_none());

    // Full-size four-byte Unicode fits the existing bounded command frame.
    let reply = "🌙".repeat(CHAT_CHARS);
    let answered = mist.chat(&reply);
    assert_eq!(answered.chat.len(), 2);
    assert_eq!(
        answered.chat[1],
        ChatLine {
            seq: 2,
            from: "Mist".into(),
            text: reply
        }
    );
    let delivered = jade.play(Input::default());
    assert_eq!(delivered.chat, answered.chat);
    assert!(delivered.chat_error.is_none());

    let mut later = Peer::join(&addr, "Later", School::StoneStaff, wire::VERSION);
    assert!(later.view().chat.is_empty());
    assert_eq!(later.chat("Hello").chat.len(), 1);
    let seen = jade.play(Input::default());
    assert_eq!(seen.chat[2].from, "Later");
}

#[test]
fn chat_rejects_controls_sender_overrides_and_commands_without_consuming_action_or_quota() {
    let forged = br#"{"type":"Chat","message":"hello","from":"Elder","seq":1}"#;
    assert!(serde_json::from_slice::<Command>(forged).is_err());
    let mut w = World::new();
    let id = w.join("Mei", School::JadeBlade).unwrap();
    let saved = w.progress(id).unwrap();
    let start = w.view(id).heroes[0].at;
    w.input(
        id,
        Input {
            x: 127,
            ..Default::default()
        },
    );
    for bad in [
        "  ",
        "\u{200d}",
        "a\nb",
        "a\rb",
        "a\u{1b}[31m",
        "a\u{202e}b",
        "ا\u{2028}ب",
        " /dm Mei test",
    ] {
        assert!(w.chat(id, bad).is_err());
    }
    assert!(w.chat(id + 1, "Not joined").is_err());
    assert!(w.chat(id, &"星".repeat(CHAT_CHARS + 1)).is_err());
    let line = r#"هيا  إلى  الجسر "🌙" \ 2"#;
    w.chat(id, line).unwrap();
    assert_eq!(w.view(id).chat[0].text, r#"هيا إلى الجسر "🌙" \ 2"#);
    for _ in 1..CHAT_INTERVAL_TICKS {
        w.step();
        assert!(w.chat(id, "please wait").is_err());
    }
    w.step();
    assert!(w.chat(id, "ready").is_ok());
    assert!(w.view(id).heroes[0].at.x > start.x);
    assert_eq!(saved, w.progress(id).unwrap());
    assert_eq!(w.view(id).chat.len(), 2);
    assert!(w.view(id + 1).chat.is_empty());
    w.leave(id);
    assert!(w.chat(id, "left").is_err());
    let next = w.join("Lian", School::StoneStaff).unwrap();
    assert!(w.view(next).chat.is_empty());
    let encoded = serde_json::to_value(w.view(next)).unwrap();
    assert!(encoded.get("chat").is_none() && encoded.get("chat_error").is_none());
    assert!(
        serde_json::from_value::<View>(encoded)
            .unwrap()
            .chat
            .is_empty()
    );
}

#[test]
fn chat_rolls_in_order_and_full_room_fits_the_view_limit() {
    let mut w = World::new();
    let peers: Vec<_> = (0..MAX_PLAYERS)
        .map(|n| {
            w.join(&format!("PrivateGuest{n:06}"), School::MistFan)
                .unwrap()
        })
        .collect();
    let line = "🌙".repeat(CHAT_CHARS);
    let mut command = Vec::new();
    wire::send_frame(
        &mut command,
        &Command::Chat {
            message: line.clone(),
        },
    )
    .unwrap();
    assert!(command.len() <= wire::COMMAND_LIMIT);
    for &id in &peers {
        w.chat(id, &line).unwrap();
    }
    let view = w.view(peers[0]);
    assert_eq!(view.chat.len(), CHAT_HISTORY);
    assert_eq!(view.chat[0].seq, (MAX_PLAYERS - CHAT_HISTORY + 1) as u64);
    assert!(view.chat.windows(2).all(|p| p[0].seq + 1 == p[1].seq));
    assert_eq!(view.chat.last().unwrap().seq, MAX_PLAYERS as u64);
    let mut frame = Vec::new();
    wire::send_frame(&mut frame, &Reply::State { view }).unwrap();
    assert!(frame.len() <= wire::VIEW_LIMIT);
}
#[test]
fn two_real_clients_observe_same_world_and_movement() {
    let (_server, addr) = server();
    let mut a = Peer::join(&addr, "Jade", School::JadeBlade, wire::VERSION);
    let v = a.view();
    let jade = v.own;
    let start = v.heroes[0].at;
    let mut b = Peer::join(&addr, "Mist", School::MistFan, wire::VERSION);
    let companion = b.view();
    let other = companion.own;
    let other_start = companion.heroes.iter().find(|h| h.id == other).unwrap().at;
    // Party membership and the expedition reward require a saved host slot.
    // Guest connections remain playable without gaining party state.
    assert!(companion.party.is_none());
    wire::send_frame(
        &mut a.out,
        &Command::Party {
            action: wire::PartyAction::Invite { target: other },
        },
    )
    .unwrap();
    assert!(a.view().party.is_none());
    assert!(b.play(Input::default()).party.is_none());
    // The transient host never creates a barter book for guest requests.
    wire::send_frame(
        &mut a.out,
        &Command::Trade {
            action: lantern_vale::trade::TradeAction::Accept { id: 1 },
        },
    )
    .unwrap();
    assert!(a.view().trade.is_none());
    assert!(b.play(Input::default()).trade.is_none());
    wire::send_frame(
        &mut a.out,
        &Command::Guild {
            action: lantern_vale::guild::GuildAction::Create {
                name: "Guest Hall".into(),
            },
        },
    )
    .unwrap();
    assert!(a.view().guild.is_none());
    let guest = b.play(Input::default());
    assert!(guest.guild.is_none() && guest.steward.is_none());
    assert_ne!(start, other_start);
    assert_ne!(jade, other);
    for _ in 0..7 {
        a.play(Input {
            x: 1,
            ..Default::default()
        });
    }
    let v = b.play(Input::default());
    assert_eq!(v.heroes.len(), 2);
    assert!(v.heroes.iter().find(|h| h.id == jade).unwrap().at.x > start.x + 6.);
    assert_eq!(
        v.heroes.iter().find(|h| h.id == other).unwrap().at,
        other_start
    );
    assert_eq!(v.foes.len(), 13);
    assert!(v.foes.iter().any(|f| f.kiln_guardian() && f.hp == 0));
    assert_eq!(v.foes.iter().filter(|e| e.wild && e.hp > 0).count(), 1);
    assert_eq!(v.foes.iter().filter(|e| e.vault && e.hp == 0).count(), 1);
    assert_eq!(v.foes.iter().filter(|e| e.hp > 0).count(), 10);
    assert_eq!(
        v.foes.iter().filter(|e| e.expedition && e.hp == 0).count(),
        1
    );
}
#[test]
fn rejects_incompatible_client_without_creating_a_player() {
    let (_server, addr) = server();
    let mut old = Peer::join(&addr, "Old", School::MistFan, wire::VERSION - 1);
    assert!(matches!(old.answer(), Reply::Error { .. }));
    let mut fresh = Peer::join(&addr, "Fresh", School::JadeBlade, wire::VERSION);
    assert_eq!(fresh.view().heroes.len(), 1);
}
#[test]
fn rejects_oversize_truncated_and_trailing_frames() {
    assert!(wire::read_frame::<Command>(&mut Cursor::new(vec![b'a'; 513]), 512).is_err());
    assert!(wire::read_frame::<Command>(&mut Cursor::new(b"{}"), 512).is_err());
    let mut out = vec![];
    wire::send_frame(
        &mut out,
        &Command::Play {
            input: Input::default(),
        },
    )
    .unwrap();
    wire::send_frame(
        &mut out,
        &Command::Play {
            input: Input {
                x: 1,
                ..Default::default()
            },
        },
    )
    .unwrap();
    let mut r = Cursor::new(out);
    assert!(matches!(
        wire::read_frame::<Command>(&mut r, 512).unwrap(),
        Command::Play {
            input: Input { x: 0, .. }
        }
    ));
    assert!(matches!(
        wire::read_frame::<Command>(&mut r, 512).unwrap(),
        Command::Play {
            input: Input { x: 1, .. }
        }
    ));
}
