#![cfg_attr(
    all(target_os = "windows", not(debug_assertions)),
    windows_subsystem = "windows"
)]
mod art;
mod contracts;
mod frame_report;
mod portrait_studio;
mod profile;
mod rehearsal;
mod resolve;
mod soundscape;
mod ui;
mod visibility;
use macroquad::camera::Camera;
use ui::{Intent, Overlay};

use lantern_vale::{
    city,
    companion::{CompanionCommand, FOX_ASSIST_TICKS, FoxBeat, FoxMove},
    expedition,
    gear::Gear,
    guild::{self, GuildAction},
    navigation, post,
    road_event::{self, RoadPhase},
    survey,
    trade::{self, TradeAction},
    vault, waygate, wild,
    wire::{self, Command, PartyAction, Reply},
    works::{self, WorkAction},
    world::{
        self, ART, BLADE, DASH, ELDER, EQUIP_SEAL, GUARD, Input, Mastery, Oath, Point, School,
        TALK, TONIC, View, WARD_PENDANT, World,
    },
};
use macroquad::prelude::*;
use std::{
    collections::HashMap,
    io::{self, BufReader},
    net::{TcpStream, ToSocketAddrs},
    path::Path,
    sync::{Arc, Mutex},
    thread,
    time::Duration,
};

fn conf() -> Conf {
    let size = std::env::args()
        .skip_while(|a| a != "--size")
        .nth(1)
        .and_then(|x| {
            x.split_once('x')
                .and_then(|(w, h)| Some((w.parse::<i32>().ok()?, h.parse::<i32>().ok()?)))
        })
        .map(|(w, h)| (w.clamp(320, 3840), h.clamp(220, 2160)))
        .unwrap_or((1280, 800));
    Conf {
        window_title: "Lantern Vale | The Reed Road".into(),
        window_width: size.0,
        window_height: size.1,
        window_resizable: true,
        high_dpi: false,
        sample_count: 1,
        ..Default::default()
    }
}

fn low_scene_size(width: u32, height: u32) -> Option<(u32, u32)> {
    // Small Windows keep their full resolution. At 720p or above, Low
    // trades 3D sharpness for fewer shaded pixels; text stays native-size.
    if u64::from(width) * u64::from(height) < 1280 * 720 {
        return None;
    }
    let scale = |n: u32| (n.saturating_mul(3) / 4).clamp(16, 4096);
    Some((scale(width), scale(height)))
}

const OUTFIT_DISTANCE: f32 = 80.;
const FACE_DISTANCE: f32 = 21.;

/// Dolly from the complete silhouette to eye level. Coupling aim and range
/// keeps the face in frame instead of zooming into the chest.
fn portrait_frame(distance: f32, aspect: f32) -> (f32, f32, f32) {
    let radius = distance.clamp(FACE_DISTANCE, 112.);
    let detail = ((OUTFIT_DISTANCE - radius) / (OUTFIT_DISTANCE - FACE_DISTANCE)).clamp(0., 1.);
    let detail = detail * detail * (3. - 2. * detail);
    let narrow = (0.85 / aspect.max(0.3)).clamp(1., 1.7);
    (radius * narrow, 19.8 + 17.5 * detail, 0.12 - 0.081 * detail)
}

// An opt-in scene sampling mode. Only the 3D renderer is oversampled;
/// menus, cast warnings in the HUD and text use the native window pixels.
fn cinema_size(width: u32, height: u32) -> Option<(u32, u32)> {
    if width < 960 || height < 540 {
        return None;
    }
    let scale = |n: u32| n.saturating_mul(5).div_ceil(4);
    let (w, h) = (scale(width), scale(height));
    (w <= 2560 && h <= 1600 && u64::from(w) * u64::from(h) <= 3_450_000).then_some((w, h))
}

/// Only the first invitation uses the intimate framing. Casting, combat,
/// remote play and manual camera input keep their ordinary view.
fn shrine_frame(h: &world::Hero, radius: f32) -> (Vec2, f32, f32) {
    let toward = vec2(ELDER.x - h.at.x, ELDER.z - h.at.z);
    let dist = toward.length();
    let broad = (radius * 0.70).clamp(134., 178.);
    (
        toward.normalize_or_zero() * (dist * 0.36).min(21.),
        broad,
        0.183,
    )
}

fn lens_fovy(workshop: bool, portrait: bool, vista: bool, preserve_preview: bool) -> f32 {
    if workshop && !portrait {
        50.0_f32.to_radians()
    } else if preserve_preview {
        // Prior versions handed the camera 45 radians by accident. Preserve
        // only its *effective* lens in authored scenes and controlled A/B tests.
        2. * (45.0_f32 * 0.5).tan().atan()
    } else if portrait {
        42.0_f32.to_radians()
    } else if vista {
        46.0_f32.to_radians()
    } else {
        52.0_f32.to_radians()
    }
}

/// Small fixed caster budget for actual nearby actors. Feed their displayed
/// positions so the soft footprint cannot lag one network snapshot behind.
fn nearby_shadow_positions(
    view: Option<&View>,
    focus: Point,
    heroes: &HashMap<u64, Point>,
    foes: &HashMap<usize, Point>,
) -> [Vec3; 4] {
    let mut values = [Vec3::ZERO; 4];
    let mut range = [f32::INFINITY; 4];
    let mut include = |loc: Point, scale: f32, priority: bool| {
        let d = if priority { -1. } else { loc.distance(focus) };
        if !d.is_finite() || d > 235. {
            return;
        }
        if let Some(i) = range.iter().position(|old| d < *old) {
            for j in (i + 1..range.len()).rev() {
                range[j] = range[j - 1];
                values[j] = values[j - 1];
            }
            range[i] = d;
            values[i] = vec3(loc.x, loc.z, scale);
        }
    };
    if let Some(v) = view {
        for p in &v.heroes {
            if p.hp > 0 {
                include(
                    heroes.get(&p.id).copied().unwrap_or(p.at),
                    1.,
                    p.id == v.own,
                );
            }
        }
        for f in &v.foes {
            if f.hp > 0 {
                include(
                    foes.get(&f.id).copied().unwrap_or(f.at),
                    if f.wild || f.boss || f.vault {
                        1.44
                    } else {
                        1.
                    },
                    false,
                );
            }
        }
        include(ELDER, 1.04, false);
        include(world::TRADER, 1., false);
        include(post::MEI, 0.94, false);
    }
    values
}

/// Keeps one early normal strike, not a repeat macro. Release only in the
/// same target context; guard/dash, UI, and school arts discard stale input.
#[derive(Default)]
struct StrikeBuffer(Option<(f64, Option<usize>)>);
impl StrikeBuffer {
    fn update(
        &mut self,
        now: f64,
        pressed: bool,
        cooldown: u8,
        target: Option<usize>,
        cancelled: bool,
    ) -> bool {
        if cancelled {
            self.0 = None;
            return pressed;
        }
        if pressed {
            self.0 = None;
            if cooldown <= 1 {
                return true;
            }
            if cooldown <= 4 {
                self.0 = Some((now + 0.195, target));
            }
            return false;
        }
        let Some((expires, original)) = self.0 else {
            return false;
        };
        if now > expires || target != original {
            self.0 = None;
            return false;
        }
        if cooldown <= 1 {
            self.0 = None;
            return true;
        }
        false
    }
}

fn aligned_shadow(rig: Option<(Point, [Vec3; 5])>, rendered: Option<Point>) -> Option<[Vec3; 5]> {
    let (origin, joints) = rig?;
    let rendered = rendered?;
    // Only the previous rendered orientation is needed. Translate it to
    // the displayed position so there is no shadow tail during a chase.
    let delta = vec3(rendered.x - origin.x, 0., rendered.z - origin.z);
    (delta.length_squared() < 49. * 49. && joints.iter().all(|v| v.is_finite()))
        .then(|| joints.map(|v| v + delta))
}

/// A fractional tick for animation only. It never predicts a hit, starts a
/// cast, or changes the wire/authoritative countdown.
#[derive(Default)]
struct ActionClock {
    last: Option<(world::Effect, u8)>,
    elapsed: f32,
}

impl ActionClock {
    fn observe(&mut self, action: Option<(world::Effect, u8)>, dt: f32) {
        if action.is_none() || self.last != action {
            self.elapsed = 0.;
        } else if dt.is_finite() {
            self.elapsed = (self.elapsed + (dt / world::TICK).max(0.)).min(1.);
        }
        self.last = action;
    }
}

#[derive(Default)]
struct LinDialogue {
    last_notice: String,
    remaining: f32,
}
impl LinDialogue {
    fn update(&mut self, h: Option<&world::Hero>, dt: f32) {
        self.remaining = (self.remaining - dt.clamp(0., 0.1)).max(0.);
        let Some(hero) = h else { return };
        if self.last_notice != hero.notice {
            self.last_notice.clone_from(&hero.notice);
            if hero.at.distance(ELDER) <= 75.
                && (hero.notice.starts_with("Elder Lin:")
                    || hero.notice.starts_with("Lantern Keeper earned."))
            {
                self.remaining = 26. * world::TICK;
            }
        }
    }
    fn pose(&self) -> (Option<(world::Effect, u8)>, f32) {
        let ticks = (self.remaining / world::TICK).clamp(0., 26.);
        (
            (ticks > 0.).then_some((world::Effect::Exchange, ticks.ceil() as u8)),
            ticks.ceil() - ticks,
        )
    }
}

struct AvatarPresentation {
    motion: art::motion::HeroMotion,
    action: ActionClock,
}

#[derive(Default)]
struct Mail {
    input: Input,
    view: Option<View>,
    error: Option<String>,
    stop: bool,
    socket: Option<TcpStream>,
    outgoing_chat: Option<String>,
    party: Option<PartyAction>,
    trade: Option<TradeAction>,
    guild: Option<GuildAction>,
    guild_in_flight: bool,
    trade_in_flight: bool,
    waypoint: Option<Point>,
    in_silk: bool,
    work_in_flight: bool,
    chat_problem: Option<String>,
}
impl Mail {
    fn queue(&mut self, input: Input) {
        self.input.x = input.x;
        self.input.z = input.z;
        self.input.auto_target = input.auto_target;
        self.input.auto_engage = input.auto_engage;
        if !self.in_silk && self.input.loot.is_none() && input.loot.is_some() {
            self.input.loot = input.loot;
        }
        let queued_offense = self.input.actions & (BLADE | ART);
        self.input.actions |= input.actions;
        // Preserve the first manual attack's lock until this wire packet
        // is sent. H still has priority and carries its own selection.
        if !self.input.second_art && (queued_offense == 0 || input.second_art) {
            self.input.target = input.target;
            self.input.second_art = input.second_art;
        }
        if input.oath.is_some() {
            self.input.oath = input.oath;
        }
        if input.mastery.is_some() {
            self.input.mastery = input.mastery;
        }
        if input.gear.is_some() {
            self.input.gear = input.gear;
        }
        // Keep the server-issued revision paired with the exact click. Later
        // render frames may move the player but cannot replace a pending debit.
        if !self.in_silk
            && !self.work_in_flight
            && self.input.work.is_none()
            && input.work.is_some()
        {
            self.input.work = input.work;
            self.input.work_seq = input.work_seq;
        }
        if input.companion.is_some() {
            self.input.companion = input.companion;
        }
    }
}
struct Remote(Arc<Mutex<Mail>>);
impl Remote {
    fn join(address: String, name: String, school: School) -> Self {
        Self::connect(address, name, school, None)
    }
    fn invited(invite: wire::Invite) -> Self {
        Self::connect(
            invite.address.clone(),
            invite.name.clone(),
            invite.school,
            Some(invite),
        )
    }
    fn connect(
        address: String,
        name: String,
        school: School,
        invite: Option<wire::Invite>,
    ) -> Self {
        let mail = Arc::new(Mutex::new(Mail::default()));
        let worker = mail.clone();
        thread::spawn(move || {
            let result = exchange(&worker, &address, name, school, invite.as_ref());
            let mut slot = worker.lock().expect("mail");
            slot.socket.take();
            if let Err(e) = result
                && !slot.stop
            {
                slot.error = Some(format!("Connection ended: {e}"));
            }
        });
        Self(mail)
    }
}
impl Drop for Remote {
    fn drop(&mut self) {
        let socket = self.0.lock().ok().and_then(|mut m| {
            m.stop = true;
            m.socket.take()
        });
        if let Some(socket) = socket {
            // Copies share the same connection, so this also wakes a worker
            // blocked in read_frame instead of waiting for the read timeout.
            let _ = socket.shutdown(std::net::Shutdown::Both);
        }
    }
}
fn exchange(
    mail: &Mutex<Mail>,
    address: &str,
    name: String,
    school: School,
    invite: Option<&wire::Invite>,
) -> io::Result<()> {
    let mut last = None;
    let mut stream = None;
    if mail.lock().expect("mail").stop {
        return Ok(());
    }
    for ip in address.to_socket_addrs()?.take(6) {
        if mail.lock().expect("mail").stop {
            return Ok(());
        }
        match TcpStream::connect_timeout(&ip, Duration::from_secs(2)) {
            Ok(s) => {
                stream = Some(s);
                break;
            }
            Err(e) => last = Some(e),
        }
    }
    let mut stream = stream.ok_or_else(|| {
        last.unwrap_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "No usable server address")
        })
    })?;
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))?;
    {
        let mut m = mail.lock().expect("mail");
        if m.stop {
            return Ok(());
        }
        m.socket = Some(stream.try_clone()?);
    }
    let mut reader = BufReader::new(stream.try_clone()?);
    if let Some(invite) = invite {
        wire::join_invited(&mut stream, &mut reader, invite)?;
    } else {
        wire::send_frame(
            &mut stream,
            &Command::Join {
                version: wire::VERSION,
                name,
                school,
            },
        )?;
    }
    let interval = Duration::from_millis(46);
    let mut next_send = std::time::Instant::now() + interval;
    loop {
        let authoritative_at;
        match wire::read_frame(&mut reader, wire::VIEW_LIMIT)? {
            Reply::State { view } => {
                authoritative_at = view.heroes.iter().find(|h| h.id == view.own).map(|h| h.at);
                let mut pending = mail.lock().expect("mail");
                if view.chat_error.is_some() {
                    pending.chat_problem = view.chat_error.clone();
                }
                // Never carry queued attacks or held movement over a scene boundary.
                if arena(&view).is_some() != pending.in_silk {
                    pending.in_silk = !pending.in_silk;
                    pending.input = Input::default();
                    pending.party = None;
                    pending.guild = None;
                    pending.trade = None;
                    pending.waypoint = None;
                    pending.outgoing_chat = None;
                }
                pending.work_in_flight = false;
                pending.trade_in_flight = false;
                pending.guild_in_flight = false;
                if view.guild.is_none() {
                    pending.guild = None;
                }
                if view.trade.is_none() {
                    pending.trade = None;
                }
                pending.view = Some(view);
            }
            Reply::Error { message } => return Err(io::Error::other(message)),
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "Unexpected reply after joining.",
                ));
            }
        }
        // Cap outgoing input at ~22 Hz without adding a full fixed delay
        // after each network round trip or sending bursty catch-up frames.
        thread::sleep(next_send.saturating_duration_since(std::time::Instant::now()));
        let command = {
            let mut m = mail.lock().expect("mail");
            if m.stop {
                return Ok(());
            }
            if let Some(action) = m.party.take() {
                Command::Party { action }
            } else if let Some(action) = m.trade.take() {
                m.trade_in_flight = true;
                Command::Trade { action }
            } else if let Some(action) = m.guild.take() {
                m.guild_in_flight = true;
                Command::Guild { action }
            } else if let Some(message) = m.outgoing_chat.take() {
                Command::Chat { message }
            } else {
                let mut input = if m.in_silk { Input::default() } else { m.input };
                // Use the latest server position for an active guided step.
                // On slower GPUs multiple network sends may fit in one render
                // frame; replaying the old axes would overshoot the stop.
                if let (Some(at), Some(next)) = (authoritative_at, m.waypoint)
                    && !m.in_silk
                    && (input.x != 0 || input.z != 0)
                {
                    (input.x, input.z) = guided_axes(at, next);
                }
                m.input.actions = 0;
                m.input.oath = None;
                m.input.mastery = None;
                m.input.gear = None;
                m.input.loot = None;
                m.input.second_art = false;
                m.input.companion = None;
                m.input.work = None;
                m.input.work_seq = 0;
                m.work_in_flight = input.work.is_some();
                Command::Play { input }
            }
        };
        wire::send_frame(&mut stream, &command)?;
        next_send = std::time::Instant::now() + interval;
    }
}

#[cfg(test)]
mod network_tests {
    use super::*;
    use std::{net::TcpListener, sync::mpsc};

    #[test]
    fn outbound_bag_retains_first_item_action_and_auto_is_never_sticky() {
        use lantern_vale::loot::{LootAction, LootKind};
        let mut m = Mail::default();
        m.queue(Input {
            auto_target: Some(2),
            loot: Some(LootAction::UseSalve),
            ..Default::default()
        });
        m.queue(Input {
            loot: Some(LootAction::Sell(LootKind::RaiderIron)),
            ..Default::default()
        });
        assert_eq!(m.input.auto_target, None);
        assert_eq!(m.input.loot, Some(LootAction::UseSalve));
    }

    #[test]
    fn guided_snapshots_stop_moving_inside_the_waypoint() {
        let goal = trade::PREVIEW;
        let near = Point::new(goal.x - 7., goal.z + 4.);
        assert_eq!(guided_axes(near, goal), (0, 0));
        let before = Point::new(goal.x - 10., goal.z);
        let after = Point::new(goal.x + 11., goal.z);
        assert!(guided_axes(before, goal).0 > 0);
        assert!(guided_axes(after, goal).0 < 0);
    }
    #[test]
    fn work_request_and_revision_stay_paired_and_only_queue_once() {
        let order = |work, work_seq| Input {
            work: Some(work),
            work_seq,
            ..Input::default()
        };
        let mut mail = Mail::default();
        mail.queue(order(WorkAction::Gather(1), 7));
        mail.queue(order(WorkAction::DeliverLantern, 8));
        mail.queue(Input {
            z: 87,
            ..Input::default()
        });
        assert_eq!(mail.input.work, Some(WorkAction::Gather(1)));
        assert_eq!(mail.input.work_seq, 7);
        assert_eq!(mail.input.z, 87);
        mail.input = Input::default();
        mail.work_in_flight = true;
        mail.queue(order(WorkAction::UseCompress, 7));
        assert_eq!(mail.input.work, None);
        mail.work_in_flight = false;
        mail.in_silk = true;
        mail.queue(order(WorkAction::Gather(2), 8));
        assert_eq!(mail.input.work, None);
        mail.in_silk = false;
        mail.queue(order(WorkAction::Gather(3), 8));
        assert_eq!(mail.input.work, Some(WorkAction::Gather(3)));
        assert_eq!(mail.input.work_seq, 8);
    }

    #[test]
    fn second_art_keeps_its_lock_until_the_next_wire_send() {
        let mut mail = Mail::default();
        mail.queue(Input {
            second_art: true,
            target: Some(5),
            ..Input::default()
        });
        mail.queue(Input {
            x: 127,
            target: Some(7),
            gear: Some(Gear::RedJade),
            ..Input::default()
        });
        assert_eq!(mail.input.target, Some(5));
        assert!(mail.input.second_art);
        assert_eq!(mail.input.x, 127);
        assert_eq!(mail.input.gear, Some(Gear::RedJade));
        mail.input.second_art = false;
        mail.queue(Input {
            target: Some(7),
            ..Input::default()
        });
        assert_eq!(mail.input.target, Some(7));
    }

    #[test]
    fn movement_does_not_redirect_latched_manual_strike_or_art() {
        for action in [BLADE, ART] {
            let mut m = Mail::default();
            m.queue(Input {
                actions: action,
                target: Some(5),
                ..Input::default()
            });
            m.queue(Input {
                x: 80,
                target: Some(8),
                ..Input::default()
            });
            assert_eq!(m.input.target, Some(5));
            assert_eq!(m.input.x, 80);
            m.queue(Input {
                second_art: true,
                target: Some(12),
                ..Input::default()
            });
            m.queue(Input {
                z: 80,
                target: Some(4),
                ..Input::default()
            });
            assert_eq!(m.input.target, Some(12));
            assert!(m.input.second_art);
        }
    }

    #[test]
    fn dropping_remote_closes_a_connection_waiting_on_its_first_view() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let remote = Remote::join(
            listener.local_addr().unwrap().to_string(),
            "Jade".into(),
            School::JadeBlade,
        );
        let (joined, join_seen) = mpsc::channel();
        let worker = thread::spawn(move || {
            let (stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_millis(1200)))
                .unwrap();
            let mut reader = BufReader::new(stream);
            assert!(matches!(
                wire::read_frame(&mut reader, wire::COMMAND_LIMIT).unwrap(),
                Command::Join {
                    version: wire::VERSION,
                    ..
                }
            ));
            joined.send(()).unwrap();
            let closed = wire::read_frame::<Command>(&mut reader, wire::COMMAND_LIMIT)
                .unwrap_err()
                .kind();
            assert!(matches!(
                closed,
                io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset
            ));
        });
        join_seen.recv_timeout(Duration::from_secs(3)).unwrap();
        let mail = remote.0.clone();
        drop(remote);
        worker.join().unwrap();
        let m = mail.lock().unwrap();
        assert!(m.stop);
        assert!(m.error.is_none());
    }
}
fn arena(v: &View) -> Option<&expedition::SilkView> {
    v.party.as_ref()?.run.as_ref()
}

enum Session {
    Solo {
        world: World,
        id: u64,
        elapsed: f32,
        view: View,
        profile: Option<profile::Profile>,
    },
    Remote {
        client: Remote,
        invited: bool,
        view: Option<View>,
        error: Option<String>,
        chat_problem: Option<(String, f64)>,
    },
}
impl Session {
    fn solo(name: &str, school: School) -> Self {
        Self::solo_mode(name, school, true)
    }
    fn solo_mode(name: &str, school: School, save: bool) -> Self {
        let mut world = World::new();
        let id = world.join(name, school).unwrap();
        let profile =
            if save && let Some((mut p, data, warning)) = profile::Profile::open(name, school) {
                if let Some(data) = data
                    && !world.restore_progress(id, data)
                {
                    p.disable();
                    world.local_notice(
                        id,
                        "Save format not recognized. The existing file was kept intact.",
                    );
                } else if let Some(note) = warning {
                    world.local_notice(id, note);
                }
                Some(p)
            } else {
                None
            };
        if save {
            world.start_adventure(id);
            let populated = world.populate_solo_adventure(id);
            debug_assert!(populated, "fresh solo campaign admits travelers");
        }
        let view = world.view(id);
        Self::Solo {
            world,
            id,
            elapsed: 0.,
            view,
            profile,
        }
    }
    fn class_trial(name: &str, school: School) -> Option<Self> {
        let mut session = Self::solo_mode(name, school, false);
        let Self::Solo {
            world, id, view, ..
        } = &mut session
        else {
            return None;
        };
        if !world.start_class_trial(*id) {
            return None;
        }
        *view = world.view(*id);
        Some(session)
    }

    fn practice(name: &str, school: School, activity: ui::activities::Activity) -> Option<Self> {
        let mut session = Self::solo_mode(name, school, false);
        let Self::Solo {
            world, id, view, ..
        } = &mut session
        else {
            unreachable!()
        };
        let loaded = match activity {
            ui::activities::Activity::Court => world.start_bot_court(*id, 15),
            ui::activities::Activity::Road => world.start_road_company(*id, 20),
        };
        if loaded {
            if activity == ui::activities::Activity::Road {
                // Start on the actual road, in sight of the first travelers.
                world.start_adventure(*id);
            }
            *view = world.view(*id);
        }
        loaded.then_some(session)
    }
    fn remote(address: String, name: String, school: School) -> Self {
        Self::Remote {
            client: Remote::join(address, name, school),
            invited: false,
            view: None,
            error: None,
            chat_problem: None,
        }
    }
    fn invited(path: &str) -> Result<Self, String> {
        let path = Path::new(path.trim());
        if path.as_os_str().is_empty() {
            return Err("Choose the invitation JSON file your host gave you.".into());
        }
        let invite = wire::Invite::read(path).map_err(|_| {
            "Could not read a valid private-world invitation from that file.".to_string()
        })?;
        Ok(Self::Remote {
            client: Remote::invited(invite),
            invited: true,
            view: None,
            error: None,
            chat_problem: None,
        })
    }
    fn is_invited(&self) -> bool {
        matches!(self, Self::Remote { invited: true, .. })
    }
    fn update(&mut self, input: Input, dt: f32, waypoint: Option<Point>) {
        match self {
            Self::Solo {
                world,
                id,
                elapsed,
                view,
                profile,
            } => {
                *elapsed += dt;
                world.input(*id, input);
                let mut changed = false;
                while *elapsed >= world::TICK {
                    *elapsed -= world::TICK;
                    world.step();
                    changed = true;
                }
                if changed {
                    if let Some(p) = profile
                        && let Some(progress) = world.progress(*id)
                        && p.checkpoint(progress).is_err()
                    {
                        p.disable();
                        world.local_notice(
                            *id,
                            "Solo save could not be written. The previous file was kept.",
                        );
                    }
                    *view = world.view(*id);
                }
            }
            Self::Remote {
                client,
                view,
                error,
                chat_problem,
                ..
            } => {
                let mut m = client.0.lock().expect("mail");
                m.queue(input);
                m.waypoint = waypoint;
                if let Some(new) = m.view.take() {
                    *view = Some(new);
                }
                let now = get_time();
                if let Some(problem) = m.chat_problem.take() {
                    *chat_problem = Some((problem, now + 5.));
                }
                if chat_problem.as_ref().is_some_and(|p| now >= p.1) {
                    *chat_problem = None;
                }
                if let Some(v) = view {
                    v.chat_error = chat_problem.as_ref().map(|p| p.0.clone());
                }
                if let Some(new) = m.error.take() {
                    *error = Some(new);
                }
            }
        }
    }
    fn queue_party(&self, action: PartyAction) {
        if let Self::Remote {
            client,
            invited: true,
            view: Some(view),
            error: None,
            ..
        } = self
            && view.party.is_some()
        {
            let mut slot = client.0.lock().expect("mail");
            if slot.in_silk == arena(view).is_some() {
                // One command per fresh input. A second click before the worker
                // wakes must never replace an already committed decision.
                slot.party.get_or_insert(action);
            }
        }
    }
    fn queue_guild(&self, action: GuildAction) {
        if let Self::Remote {
            client,
            invited: true,
            view: Some(v),
            error: None,
            ..
        } = self
            && v.guild.is_some()
            && arena(v).is_none()
        {
            let mut slot = client.0.lock().expect("mail");
            if !slot.in_silk && !slot.guild_in_flight {
                slot.guild.get_or_insert(action);
            }
        }
    }
    fn queue_trade(&self, action: TradeAction) {
        if let Self::Remote {
            client,
            invited: true,
            view: Some(v),
            error: None,
            ..
        } = self
            && v.trade.is_some()
            && arena(v).is_none()
        {
            let mut slot = client.0.lock().expect("mail");
            if !slot.in_silk && !slot.trade_in_flight {
                // Never replace a commitment with another click. The receiver
                // still validates terms, proximity, offer ID and inventory.
                slot.trade.get_or_insert(action);
            }
        }
    }
    fn queue_chat(&mut self, text: &str) -> bool {
        if let Self::Remote {
            client,
            view: Some(_),
            ..
        } = self
        {
            let mut slot = client.0.lock().expect("mail");
            if slot.outgoing_chat.is_none() {
                slot.outgoing_chat = Some(text.into());
                return true;
            }
        }
        false
    }
    fn view(&self) -> Option<&View> {
        match self {
            Self::Solo { view, .. } => Some(view),
            Self::Remote { view, .. } => view.as_ref(),
        }
    }
    fn error(&self) -> Option<&str> {
        match self {
            Self::Remote { error, .. } => error.as_deref(),
            _ => None,
        }
    }
    fn saving(&self) -> bool {
        matches!(self, Self::Solo{profile:Some(p),..} if p.writable())
    }
    fn online(&self) -> bool {
        matches!(self, Self::Remote { .. })
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Field {
    Name,
    Address,
    InvitePath,
}
struct Menu {
    school: usize,
    name: String,
    address: String,
    invite_path: String,
    field: Option<Field>,
    error: String,
    solo_slot: Option<(String, usize, bool)>,
}

thread_local! { static UI_FONT: std::cell::RefCell<Option<Font>> = const { std::cell::RefCell::new(None) }; }
fn text_at(t: &str, x: f32, y: f32, sz: f32, c: Color) {
    UI_FONT.with(|f| {
        let f = f.borrow();
        draw_text_ex(
            t,
            x,
            y,
            TextParams {
                font: f.as_ref(),
                font_size: sz.round() as u16,
                color: c,
                ..Default::default()
            },
        );
    });
}
fn measure(t: &str, size: u16) -> TextDimensions {
    UI_FONT.with(|f| measure_text(t, f.borrow().as_ref(), size, 1.))
}

fn bar(x: f32, y: f32, w: f32, h: f32, p: f32, c: Color) {
    draw_rectangle(x, y, w, h, Color::new(0.12, 0.19, 0.18, 1.));
    draw_rectangle(x, y, w * p.clamp(0., 1.), h, c);
}
/// Model and nameplate share one distance budget. Width and crowding
/// change the treatment of a name, never whether a live visible foe has one.
fn foe_rendered(hp: u16, distance: f32, economy: bool) -> bool {
    hp > 0 && distance < if economy { 390. } else { 550. }
}

fn foe_crown(foe: &world::Foe) -> f32 {
    if foe.wild {
        78.
    } else if foe.boss || foe.expedition || foe.vault || foe.kiln_guardian() {
        66.
    } else {
        49.
    }
}

fn monster_plate(
    anchor: Vec2,
    title: &str,
    foe: &world::Foe,
    marked: bool,
    selected: bool,
    summarize_health: bool,
    used: &mut Vec<Rect>,
) -> Rect {
    let viewport = vec2(screen_width(), screen_height());
    let size = (viewport.y * if selected { 0.021 } else { 0.018 })
        .clamp(10., 16.)
        .round();
    let tw = measure(title, size as u16).width;
    let health = selected || (summarize_health && (foe.hp < foe.max_hp || foe.telegraph.is_some()));
    let width = tw + if marked { 18. } else { 12. };
    let r = nameplate_position(
        anchor,
        vec2(width, size + if health { 8. } else { 4. }),
        viewport,
        used,
    );
    let tint = if marked {
        art::MINT
    } else if selected {
        art::GOLD
    } else {
        Color::new(1., 0.85, 0.73, 1.)
    };
    plate_leader(anchor, r, tint);
    draw_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        Color::new(0.065, 0.036, 0.029, if selected { 0.88 } else { 0.69 }),
    );
    if selected {
        draw_line(r.x, r.y, r.right(), r.y, 1., tint);
    }
    if marked {
        draw_poly(r.x + 5., r.y + r.h * 0.5, 4, 2.8, 0., tint);
    }
    text_at(
        title,
        r.x + if marked { 12. } else { 6. },
        r.y + size + 1.,
        size,
        tint,
    );
    if health {
        bar(
            r.x + 5.,
            r.bottom() - 4.,
            r.w - 10.,
            2.,
            f32::from(foe.hp) / f32::from(foe.max_hp.max(1)),
            RED,
        );
    }
    used.push(r);
    r
}

fn label(p: Vec2, caption: &str, c: Color) {
    let size = (screen_height() * 0.019)
        .min(screen_width() * 0.026)
        .clamp(9., 16.);
    let d = measure(caption, size as u16);
    let x = p.x - d.width * 0.5;
    if x < 1. || x + d.width > screen_width() - 1. || p.y < size || p.y > screen_height() - 3. {
        return;
    }
    text_at(
        caption,
        x + 1.,
        p.y + 1.5,
        size,
        Color::new(0.015, 0.023, 0.031, 0.96),
    );
    text_at(
        caption,
        x - 0.75,
        p.y + 0.75,
        size,
        Color::new(0.015, 0.023, 0.031, 0.81),
    );
    text_at(caption, x, p.y, size, c);
}
/// Keep every projected player and AI label. When silhouettes overlap, move the name
/// a few lines with a leader instead of arbitrarily hiding all but the nearest.
fn nameplate_position(anchor: Vec2, size: Vec2, viewport: Vec2, used: &[Rect]) -> Rect {
    let base = (anchor - vec2(size.x * 0.5, size.y + 4.)).clamp(
        vec2(4., 4.),
        (viewport - size - vec2(4., 4.)).max(vec2(4., 4.)),
    );
    let card = |d: Vec2| {
        let p = (base + d).clamp(
            vec2(4., 4.),
            (viewport - size - vec2(4., 4.)).max(vec2(4., 4.)),
        );
        Rect::new(p.x, p.y, size.x, size.y)
    };
    let stride = size.y + 2.;
    let side = size.x * 0.55;
    for k in 0..9 {
        let d = k as f32 * stride;
        for offset in [vec2(0., -d), vec2(0., d), vec2(-side, -d), vec2(side, -d)] {
            let candidate = card(offset);
            if used.iter().all(|prior| !candidate.overlaps(prior)) {
                return candidate;
            }
        }
    }
    // At the sides several local candidates clamp to the same point. Look
    // inward before falling back, so edge crowds keep individual labels.
    let can_move_right = anchor.x <= viewport.x * 0.5;
    let inward = if can_move_right { 1. } else { -1. };
    for column in 1..=4 {
        for row in 0..=9 {
            for dy in [row as f32 * stride, -(row as f32) * stride] {
                let candidate = card(vec2(inward * column as f32 * (size.x + 3.), dy));
                if used.iter().all(|prior| !candidate.overlaps(prior)) {
                    return candidate;
                }
            }
        }
    }
    card(Vec2::ZERO)
}

fn plate_leader(anchor: Vec2, r: Rect, tint: Color) {
    if (r.bottom() - anchor.y).abs() > 11. || (r.center().x - anchor.x).abs() > 9. {
        draw_line(
            anchor.x,
            anchor.y - 1.,
            r.center().x,
            r.bottom(),
            1.,
            Color::new(tint.r, tint.g, tint.b, 0.49),
        );
    }
}

fn draw_actor_names(
    v: &View,
    shown: &HashMap<u64, Point>,
    camera: &Camera3D,
    selected: Option<usize>,
    hitbox: &mut Vec<(u64, Rect)>,
    used: &mut Vec<Rect>,
    tracker: Point,
    economy: bool,
) {
    let viewport = vec2(screen_width(), screen_height());
    let fontsize = (viewport.y * 0.018).clamp(9., 15.).round();
    let mut visible = Vec::with_capacity(v.heroes.len());
    for p in v.heroes.iter().filter(|p| p.id != v.own && p.hp > 0) {
        let pos = shown.get(&p.id).copied().unwrap_or(p.at);
        if !foe_rendered(p.hp, pos.distance(tracker), economy) {
            continue;
        }
        if let Some(anchor) = art::project(camera, art::pos(pos, 46.))
            .or_else(|| art::project(camera, art::pos(pos, 31.)))
            && (0. ..=viewport.x).contains(&anchor.x)
            && (0. ..=viewport.y).contains(&anchor.y)
        {
            visible.push((p, anchor));
        }
    }
    visible.sort_by(|(a, pa), (b, pb)| {
        (Some(b.id as usize) == selected)
            .cmp(&(Some(a.id as usize) == selected))
            .then(pa.y.total_cmp(&pb.y))
            .then(a.id.cmp(&b.id))
    });
    for (p, anchor) in visible {
        let dims = vec2(measure(&p.name, fontsize as u16).width + 12., fontsize + 4.);
        let r = nameplate_position(anchor, dims, viewport, used);
        let tint = if Some(p.id as usize) == selected {
            art::GOLD
        } else {
            art::MINT
        };
        plate_leader(anchor, r, tint);
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.028, 0.052, 0.046, 0.84));
        text_at(&p.name, r.x + 6., r.bottom() - 3., fontsize, tint);
        hitbox.push((p.id, r));
        used.push(r);
    }
}

/// Distance to the visible portion of the model, not just its feet.
/// A missing sample splits the segment so a hidden body is not clickable
/// through a wall, but a visible head or shoulder can still be selected.
fn projected_hit(samples: [Option<Vec2>; 5], radius: f32, cursor: Vec2) -> bool {
    let r2 = radius * radius;
    samples
        .into_iter()
        .flatten()
        .any(|p| p.distance_squared(cursor) <= r2)
        || samples.windows(2).any(|pair| {
            let [Some(a), Some(b)] = [pair[0], pair[1]] else {
                return false;
            };
            let d = b - a;
            let t = ((cursor - a).dot(d) / d.length_squared().max(0.01)).clamp(0., 1.);
            cursor.distance_squared(a + t * d) <= r2
        })
}

fn body_hit(camera: &Camera3D, at: Point, height: f32, pointer: Vec2) -> Option<f32> {
    let feet = art::pos(at, 0.);
    let depth = (camera.position - feet).length();
    // Scale on angular size, not on how many points happen to be unoccluded.
    let screen_scale = screen_height() / (2. * (camera.fovy * 0.5).tan());
    let radius = (height * 0.27 * screen_scale / depth.max(1.)).clamp(6., 47.);
    let samples =
        [0.12, 0.33, 0.54, 0.77, 1.].map(|u| art::project(camera, art::pos(at, height * u)));
    projected_hit(samples, radius, pointer).then_some(depth)
}

fn sample_ease(dt: f32, rate: f32) -> f32 {
    if !dt.is_finite() || dt <= 0. {
        return 0.;
    }
    1. - (-rate * dt).exp()
}

fn approach(old: Point, new: Point, dt: f32) -> Point {
    if old.distance(new) > 130. {
        return new;
    }
    // About the same response as before at 60 Hz, but a slow frame no
    // longer snaps the camera and all the rendered poses onto a snapshot.
    let k = sample_ease(dt, 18.61);
    Point::new(old.x + (new.x - old.x) * k, old.z + (new.z - old.z) * k)
}
fn guided_axes(at: Point, next: Point) -> (i8, i8) {
    if at.distance(next) < 8.2 {
        (0, 0)
    } else {
        navigation::axes(next.x - at.x, next.z - at.z)
    }
}
fn shift_held() -> bool {
    is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift)
}

fn direction(angle: f32, x: f32, z: f32) -> (i8, i8) {
    let (s, c) = angle.sin_cos();
    navigation::axes(x * c + z * s, -x * s + z * c)
}

fn follow_offset(target: Vec3, angle: f32, zoom: f32, pitch: f32) -> Vec3 {
    let (x, z) = angle.sin_cos();
    let mut safe_zoom = zoom;
    // Intersect the horizontal camera ray with expanded building footprints.
    // Stop in front of a roof rather than flying through it during orbit.
    let intersects = |center: Vec2, half: Vec2, height: f32| -> Option<f32> {
        let mut near: f32 = 0.;
        let mut far: f32 = zoom;
        for (origin, heading, c, extent) in [
            (target.x, x, center.x, half.x),
            (target.z, z, center.y, half.y),
        ] {
            if heading.abs() < 0.0001 {
                if (origin - c).abs() > extent {
                    return None;
                }
            } else {
                let a = (c - extent - origin) / heading;
                let b = (c + extent - origin) / heading;
                near = near.max(a.min(b));
                far = far.min(a.max(b));
            }
        }
        // Small clearances are common beside Wen and other stalls. Ignoring the
        // first 22 units lets the view cross the near face of the wall.
        (near > 0.25 && near <= far && target.y + pitch * near <= height).then_some(near)
    };
    for (i, (bx, bz, w, d)) in world::BUILDINGS.into_iter().enumerate() {
        let half = vec2(w * 0.5 + 9., d * 0.5 + 9.);
        if let Some(near) = intersects(vec2(bx, bz), half, art::building_height(i)) {
            safe_zoom = safe_zoom.min((near - 12.).max(3.));
        }
    }
    for (i, (bx, bz, w, d)) in city::BUILDINGS.into_iter().enumerate() {
        let height = [121., 82., 72., 82., 66.][i];
        let center = vec2(bx, bz);
        let solid = vec2(w * 0.5, d * 0.5);
        // The traveler can stand inside the camera's padding, but cannot
        // stand inside the solid. Retry the real wall in that case so an
        // inward ray cannot disappear through a building or its eaves.
        if let Some(near) = intersects(center, solid + vec2(7., 7.), height).or_else(|| {
            let local = (vec2(target.x, target.z) - center).abs();
            (local.cmple(solid + vec2(7., 7.)).all() && !local.cmple(solid).all())
                .then(|| intersects(center, solid, height))
                .flatten()
        }) {
            safe_zoom = safe_zoom.min((near - 11.).max(2.));
        }
    }
    for (x0, z0, x1, z1, height) in world::WORKS_OBSTACLES
        .into_iter()
        .chain([
            lantern_vale::trade::COUNTER,
            lantern_vale::guild::BOARD_SOLID,
        ])
        .chain(art::QUAY_CLEARANCE)
        .chain(art::REED_CLEARANCE)
        .chain(expedition::ARCADES)
        .chain(waygate::solids())
        .chain(
            lantern_vale::kiln::solids()
                .into_iter()
                .enumerate()
                .map(|(i, (x0, z0, x1, z1))| (x0, z0, x1, z1, if i == 0 { 31. } else { 22. })),
        )
        .chain(survey::SITES.map(survey::Site::solid))
    {
        let center = vec2((x0 + x1) * 0.5, (z0 + z1) * 0.5);
        let half = vec2((x1 - x0) * 0.5 + 3., (z1 - z0) * 0.5 + 3.);
        if let Some(near) = intersects(center, half, height) {
            safe_zoom = safe_zoom.min((near - 10.).max(3.));
        }
    }
    for sign in [-1., 1.] {
        let span = world::GATE_HALF_SPAN - world::GATE_HALF_DOOR;
        let mid = world::GATE_HALF_DOOR + span * 0.5;
        if let Some(near) = intersects(
            vec2(world::GATE_X, world::GATE_Z + sign * mid),
            vec2(30., span * 0.5),
            89.,
        ) {
            safe_zoom = safe_zoom.min((near - 12.).max(3.));
        }
    }
    vec3(x * safe_zoom, safe_zoom * pitch, z * safe_zoom)
}

/// Select a single nearby Reed threat for framing and HUD. A manual lock
/// wins, then the auto's actual target; a cast or hit starts passive focus.
fn reed_focus(
    foes: &[world::Foe],
    player: Point,
    explicit: Option<usize>,
    previous: Option<usize>,
) -> Option<&world::Foe> {
    let alive = |f: &&world::Foe| f.hp > 0 && f.raider_role().is_some();
    if let Some(f) = explicit.and_then(|id| {
        foes.iter()
            .filter(alive)
            .find(|f| f.id == id && player.distance(f.at) < 310.)
    }) {
        return Some(f);
    }
    let nearby = |f: &&world::Foe| alive(f) && player.distance(f.at) <= 154.;
    let signal = |f: &world::Foe| {
        player.distance(f.at) <= 108. && (f.telegraph.is_some() || f.hit > 0 || f.hp < f.max_hp)
    };
    let remaining = foes.iter().filter(nearby).filter(|f| signal(f));
    if let Some(f) = remaining.clone().find(|f| Some(f.id) == previous) {
        return Some(f);
    }
    remaining.min_by(|a, b| {
        player
            .distance(a.at)
            .total_cmp(&player.distance(b.at))
            .then(a.id.cmp(&b.id))
    })
}

/// Higher pitch, a small target bias, and only the extra distance needed
/// on narrow windows. This does not change orbital yaw or movement axes.
fn reed_frame(delta: Vec2, aspect: f32) -> (Vec2, f32) {
    let bias = (delta * 0.34).clamp_length_max(39.);
    let narrow = (1.4 / aspect.max(0.55) - 1.).clamp(0., 0.65);
    let radius = 173. + (delta.length() * 0.31).min(48.) + 33. * narrow;
    (bias, radius)
}

fn short_turn(angle: f32, toward: f32) -> f32 {
    let half = std::f32::consts::PI;
    (toward - angle + half).rem_euclid(2. * half) - half
}

/// The market stalls sit to either side of an east-west lane. From inside
/// that lane, loose follows point along the route instead of into a shop.
fn market_route_camera(at: Point, goal: Point, angle: f32) -> f32 {
    if !(557. ..=805.).contains(&at.x)
        || !(658. ..=727.).contains(&at.z)
        || (goal.x - at.x).abs() < 34.
    {
        return 0.;
    }
    let behind = if goal.x > at.x { -1.38 } else { 1.38 };
    let weight = ((at.x - 557.) / 31.).clamp(0., 1.) * ((805. - at.x) / 35.).clamp(0., 1.);
    short_turn(angle, behind) * weight * 0.84
}

fn gate_camera_assist(target: Vec3, angle: f32, zoom: f32, pitch: f32) -> f32 {
    if (target.x - world::GATE_X).abs() > 110.
        || (target.z - world::GATE_Z).abs() > world::GATE_HALF_SPAN + 16.
    {
        return 0.;
    }
    let baseline = follow_offset(target, angle, zoom, pitch).length();
    if baseline > zoom * 0.58 {
        return 0.;
    }
    let mut best = 0.;
    let mut score = baseline + 30.;
    for nudge in [-0.22_f32, 0.22, -0.43, 0.43, -0.64, 0.64] {
        let value = follow_offset(target, angle + nudge, zoom, pitch).length() - 85. * nudge.abs();
        if value > score {
            score = value;
            best = nudge;
        }
    }
    // A wagon-length orbit against a gate wing has no good solution with
    // only ±0.64 rad. In that case choose the clear side of the street.
    if best == 0. && baseline < 28. {
        for nudge in [-0.95_f32, 0.95, -1.25, 1.25, -1.58, 1.58] {
            let value =
                follow_offset(target, angle + nudge, zoom, pitch).length() - 58. * nudge.abs();
            if value > score {
                score = value;
                best = nudge;
            }
        }
    }
    best
}

/// A guided traveler can pass between the exchange and the west arcade.
/// If the route-preferred boom collapses into a stall, sample the open
/// street and a modest raised view before committing to a close crop.
fn guided_market_boom(target: Vec3, yaw: f32, zoom: f32, pitch: f32) -> Vec3 {
    let normal = follow_offset(target, yaw, zoom, pitch);
    if normal.length() >= 77. {
        return normal;
    }
    let mut best = normal;
    let mut score = normal.length();
    for tilt in [pitch, pitch.max(0.58), pitch.max(0.83)] {
        for turn in [0., -0.22, 0.22, -0.44, 0.44, -0.70, 0.70, -1.08, 1.08] {
            let candidate = follow_offset(target, yaw + turn, zoom, tilt);
            let value = candidate.length().min(145.) - 40. * f32::abs(turn) - 22. * (tilt - pitch);
            if value > score {
                best = candidate;
                score = value;
            }
        }
    }
    best
}

const STORM_ANGLE: f32 = 0.68;
const STORM_ZOOM: f32 = 157.;

const VAULT_ANGLE: f32 = -0.08;
const VAULT_ZOOM: f32 = 161.;

fn vault_radius(zoom: f32, separation: f32, warning: bool, aspect: f32) -> f32 {
    let pad = (1.60 - aspect).clamp(0., 0.72) * 49.;
    let framing = if warning { 147. } else { 130. } + separation.min(165.) * 0.33;
    zoom.min(194.).max(framing) + pad
}

fn storm_radius(zoom: f32, distance: f32, warning: bool, aspect: f32) -> f32 {
    let framing = (1.31 / aspect.max(0.65)).clamp(1., 1.43);
    let widen = if warning { 17. } else { 0. };
    zoom.max((139. + distance.clamp(0., 188.) * 0.31 + widen) * framing)
}

const SPAR_ANGLE: f32 = -1.18;
const SPAR_ZOOM: f32 = 108.;
const SPAR_FOV: f32 = 0.75;

fn sparring_radius(zoom: f32, separation: f32, aspect: f32) -> f32 {
    let narrow = (1.27 / aspect.max(0.48)).clamp(1., 1.75);
    zoom.max(89. + separation.clamp(0., 200.) * 0.36) * narrow
}

/// Keep the quay camera on the same side of the eaves as the traveler
/// when a walk along the facade would otherwise reduce it to a wall view.
fn quay_camera_assist(target: Vec3, angle: f32, zoom: f32, pitch: f32) -> f32 {
    let near = follow_offset(target, angle, zoom, pitch).length();
    if near > zoom * 0.55 {
        return 0.;
    }
    let mut best = 0.;
    let mut score = near + 14.;
    for a in [0.43_f32, -0.43, 0.80, -0.80, 1.16, -1.16, 1.61, -1.61] {
        let value = follow_offset(target, angle + a, zoom, pitch).length() - a.abs() * 29.;
        if value > score {
            best = a;
            score = value;
        }
    }
    best
}

fn sparring_camera_assist(target: Vec3, angle: f32, zoom: f32, pitch: f32) -> f32 {
    let reach = |yaw: f32| follow_offset(target, yaw, zoom, pitch).length();
    let base = reach(angle);
    if base >= zoom * 0.90 {
        return 0.;
    }
    let mut best = (base + 9., 0.);
    for nudge in [-0.21_f32, 0.21, -0.43, 0.43, -0.65, 0.65, -0.86, 0.86] {
        let score = reach(angle + nudge) - nudge.abs() * 27.;
        if score > best.0 {
            best = (score, nudge);
        }
    }
    best.1
}

fn sparring_fovy(requested: f32, reached: f32, short: bool) -> f32 {
    let compensation = (requested / reached.max(1.)).clamp(1., 1.48);
    let safe_margin = if short { 1.10 } else { 1.035 };
    2. * ((SPAR_FOV * 0.5).tan() * compensation * safe_margin).atan()
}

fn ground_target(camera: &Camera3D, x: f32, y: f32) -> Option<Point> {
    let inv = camera.matrix().inverse();
    let cx = 2. * x / screen_width() - 1.;
    let cy = 1. - 2. * y / screen_height();
    let near = inv * vec4(cx, cy, -1., 1.);
    let far = inv * vec4(cx, cy, 1., 1.);
    let a = near.truncate() / near.w;
    let b = far.truncate() / far.w;
    let line = b - a;
    if line.y.abs() < 0.001 {
        return None;
    }
    let t = -a.y / line.y;
    if !(0. ..=1.).contains(&t) {
        return None;
    }
    let v = a + line * t;
    let p = Point::new(v.x, v.z);
    world::walkable(p).then_some(p)
}

fn start_workshop(world: &mut World, id: u64, direct_duel: bool, measure: bool) {
    if measure {
        assert!(
            world.start_warden_measure_rehearsal(id),
            "fresh local Measure rehearsal"
        );
        return;
    }
    world.start_warden_trial(id);
    if let Some(mut rehearsal) = world.progress(id) {
        rehearsal.seal_unlocked = true;
        rehearsal.companion_active = true;
        let _ = world.restore_progress(id, rehearsal);
    }
    world.local_notice(
        id,
        if direct_duel {
            "Solo duel. J strike, K/H school arts, G parry, F7 retry. No save."
        } else {
            "No-save combat workshop. H second art, N wolf aid, I loadout, F7 reset."
        },
    );
}

struct FoxFollow {
    at: Point,
    facing: Point,
    stride: f32,
    moving: f32,
    beat_key: Option<(FoxMove, u8)>,
    beat_phase: f32,
}

fn fox_destination(at: Point, facing: Point) -> Point {
    for (side, behind) in [(26., 15.), (-26., 15.), (16., 23.), (-16., 23.), (0., 26.)] {
        let target = Point::new(
            at.x + facing.z * side - facing.x * behind,
            at.z - facing.x * side - facing.z * behind,
        );
        if target.distance(at) > 17.
            && world::walkable(target)
            && navigation::clear_path(at, target)
        {
            return target;
        }
    }
    at
}

fn wolf_contact(home: Point, target: Point, fallback: Point) -> Point {
    let radius = home.distance(target);
    let dir = if radius > 0.1 {
        Point::new((target.x - home.x) / radius, (target.z - home.z) / radius)
    } else {
        fallback
    };
    Point::new(target.x - dir.x * 21., target.z - dir.z * 21.)
}

impl FoxFollow {
    fn new(at: Point, facing: Point) -> Self {
        Self {
            at: fox_destination(at, facing),
            facing,
            stride: 0.,
            moving: 0.,
            beat_key: None,
            beat_phase: 0.,
        }
    }
    fn face(&mut self, direction: Point, dt: f32, rate: f32) {
        let a = self.facing.x.atan2(self.facing.z);
        let b = direction.x.atan2(direction.z);
        let turn =
            (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
        let y = a + turn.clamp(-rate * dt, rate * dt);
        self.facing = Point::new(y.sin(), y.cos());
    }
    fn update(&mut self, owner: Point, facing: Point, dt: f32) {
        self.beat_key = None;
        self.beat_phase = 0.;
        let goal = fox_destination(owner, facing);
        let distance = self.at.distance(goal);
        if distance > 145. || !world::walkable(self.at) {
            *self = Self::new(owner, facing);
            return;
        }
        // Run speed can exceed the hero's 155 units/s once the gap grows;
        // the old short-legged catch-up could only fall behind on a long run.
        let speed = (111. + (distance - 19.).clamp(0., 37.) * 2.0).min(185.);
        let step = (((distance - 2.4).max(0.) * 5.8).min(speed) * dt).min(distance);
        if step > 0.01 {
            let dir = Point::new(
                (goal.x - self.at.x) / distance,
                (goal.z - self.at.z) / distance,
            );
            // Try the direct line first. If it is blocked, skirt the edge
            // at paw scale rather than immediately snapping to the owner.
            for angle in [0_f32, 0.62, -0.62, 1.16, -1.16] {
                let (sin, cos) = angle.sin_cos();
                let d = Point::new(dir.x * cos - dir.z * sin, dir.z * cos + dir.x * sin);
                let next = Point::new(self.at.x + step * d.x, self.at.z + step * d.z);
                if next.distance(goal) < distance && navigation::clear_path(self.at, next) {
                    self.at = next;
                    self.stride = (self.stride + step / art::fox::WOLF_STRIDE).fract();
                    self.face(d, dt, 12.5);
                    self.moving += (step / dt.max(0.001) / 48. - self.moving) * (dt * 10.).min(1.);
                    return;
                }
            }
            // A short sidestep can still handle an owner already around a
            // corner. Re-seat only for a truly separated partner.
            if distance > 76. && !navigation::clear_path(self.at, owner) {
                *self = Self::new(owner, facing);
                return;
            }
        }
        self.face(facing, dt, 4.2);
        self.moving *= 1. - (dt * 12.).min(1.);
    }
    fn fight(&mut self, owner: Point, facing: Point, beat: FoxBeat, dt: f32) -> f32 {
        let key = (beat.kind, beat.ticks);
        if self.beat_key == Some(key) {
            self.beat_phase = (self.beat_phase + dt / world::TICK).min(0.95);
        } else {
            self.beat_key = Some(key);
            self.beat_phase = 0.;
        }
        let span = match beat.kind {
            FoxMove::Pounce => lantern_vale::companion::FOX_POUNCE_TICKS,
            FoxMove::Guard => lantern_vale::companion::FOX_GUARD_TICKS,
            FoxMove::Ward => lantern_vale::companion::FOX_WARD_CAST_TICKS,
        };
        let age = (beat.age() + self.beat_phase / f32::from(span)).clamp(0., 1.);
        let home = fox_destination(owner, facing);
        let near = |from: Point, to: Point, amount: f32| {
            Point::new(
                from.x + (to.x - from.x) * amount,
                from.z + (to.z - from.z) * amount,
            )
        };
        let smooth = |a: f32| {
            let x = a.clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let d = owner.distance(beat.at);
        let (terminal, t) = match beat.kind {
            FoxMove::Pounce => (
                wolf_contact(home, beat.at, facing),
                smooth((age - 0.055) / 0.54) * (1. - smooth((age - 0.63) / 0.37)),
            ),
            FoxMove::Guard => (
                near(
                    home,
                    near(owner, beat.at, (19. / d.max(1.)).clamp(0., 1.)),
                    0.82,
                ),
                smooth(age / 0.21) * (1. - smooth((age - 0.70) / 0.30)),
            ),
            FoxMove::Ward => (home, 0.),
        };
        let desired = near(home, terminal, t);
        let distance = self.at.distance(desired);
        let step = distance.min(dt * 230.);
        let next = near(self.at, desired, step / distance.max(0.01));
        let travelled = if navigation::clear_path(self.at, next) {
            self.at = next;
            self.stride = (self.stride + step / art::fox::WOLF_STRIDE).fract();
            step
        } else {
            0.
        };
        let aim = self.at.distance(beat.at);
        if beat.kind == FoxMove::Ward {
            self.face(facing, dt, 10.);
        } else if aim > 0.5 {
            self.face(
                Point::new((beat.at.x - self.at.x) / aim, (beat.at.z - self.at.z) / aim),
                dt,
                28.,
            );
        }
        self.moving = (travelled / dt.max(0.001) / 75.).min(1.);
        age
    }
}
#[macroquad::main(conf)]
async fn main() {
    prevent_quit();
    ui::setup();
    UI_FONT.with(|f| {
        *f.borrow_mut() =
            load_ttf_font_from_bytes(include_bytes!("../../assets/DejaVuSans.ttf")).ok()
    });
    let mut argv = std::env::args().skip(1);
    let mut capture = None;
    let mut preset = None;
    let mut launch_invite = None;
    let mut launch_name = None;
    let mut join_now = false;
    let mut quick = false;
    let mut close_view = false;
    let mut gate_view = false;
    let mut adventure = false;
    let mut shrine_tour = false;
    let mut reed_patrol = false;
    let mut fox_patrol = false;
    let mut reed_contract = None;
    let mut contract_change = None;
    let mut mastery_preview = false;
    let mut fittings = false;
    let mut studio = false;
    let mut studio_yaw = 0.09_f32;
    let mut studio_outfit = false;
    let mut ascension = false;
    let mut observatory = false;
    let mut windglass_duel = false;
    let mut detail_shadows = true;
    let mut force_cinematic = false;
    let mut force_enhanced = false;
    let mut fixed_resolution = false;
    let mut contact_ao = true;
    let mut contact_mask = false;
    let mut vault_preview = false;
    let mut moonwater = false;
    let mut sparring = false;
    let mut waterfront = false;
    let mut portrait = false;
    let mut face_view = false;
    let mut market_view = false;
    let mut company_preview = false;
    let mut exchange_preview = false;
    let mut works_preview = false;
    let mut lookout_walk = false;
    let mut wolf_walk = false;
    let mut crossing_preview = false;
    let mut vista = false;
    let mut preview_school = 0;
    let mut trial = false;
    let mut wild_preview = false;
    let mut workshop = false;
    let mut warden_measure = false;
    let mut bond_trial = false;
    let mut bots = None;
    let mut road_company = None;
    let mut direct_duel = false;
    let mut display = ui::Display::load();
    let mut soundscape = soundscape::Soundscape::load().await;
    let mut preview_overlay = None;
    let mut capture_title = false;
    let mut force_low = false;
    let mut debug_shadow = false;
    let mut shade_test = false;
    let mut report = None;
    let mut report_frames = frame_report::DEFAULT_FRAMES;
    let mut override_fullscreen = None;
    let mut force_fog = None;
    let mut matched_camera = false;
    let mut waygate_tour = None;
    let mut floodmarks = false;
    let mut kiln_tour = None;
    let mut no_edge_smooth = false;
    let mut quiet_fx_override = false;
    while let Some(arg) = argv.next() {
        match arg.as_str() {
            "--matched-camera" => matched_camera = true,
            "--single-shadow" => detail_shadows = false,
            "--cinema" => force_cinematic = true,
            "--enhanced" => force_enhanced = true,
            "--fixed-resolution" => fixed_resolution = true,
            "--no-contact-ao" => contact_ao = false,
            "--contact-mask" => contact_mask = true,
            "--no-edge-smooth" => no_edge_smooth = true,
            "--quiet-effects" => quiet_fx_override = true,
            "--connect" => preset = argv.next(),
            "--invite-file" => launch_invite = argv.next(),
            "--name" => launch_name = argv.next(),
            "--join" => {
                preset = argv.next();
                join_now = preset.is_some();
            }
            "--capture" => {
                capture = argv.next();
                quick = true;
            }
            "--solo" => quick = true,
            "--cold-kiln" | "--cold-kiln-fight" => {
                kiln_tour = Some(arg == "--cold-kiln-fight");
                quick = true;
                vista = true;
            }
            "--floodmarks" => {
                floodmarks = true;
                quick = true;
                vista = true;
            }
            "--waygate-tour" => {
                waygate_tour = Some(match argv.next().as_deref() {
                    Some("jade") => 0,
                    Some("moonwater") => 1,
                    Some("windglass") => 2,
                    Some("vault") => 3,
                    _ => {
                        eprintln!("Use --waygate-tour jade, moonwater, windglass or vault.");
                        return;
                    }
                });
                quick = true;
                vista = true;
            }
            "--fittings" => fittings = true,
            "--portrait-studio" => studio = true,
            "--studio-outfit" => studio_outfit = true,
            "--studio-yaw" => {
                if let Some(yaw) = argv
                    .next()
                    .and_then(|a| a.parse::<f32>().ok())
                    .filter(|a| a.is_finite())
                {
                    studio_yaw = yaw;
                }
            }
            "--ascension" => ascension = true,
            "--mastery-preview" => {
                mastery_preview = true;
                quick = true;
                preview_overlay = Some(Overlay::Mastery);
            }
            "--bot-court" => {
                let count = argv.next().and_then(|s| s.parse::<usize>().ok());
                let Some(count) = count.filter(|n| (10..=20).contains(n)) else {
                    eprintln!("Use --bot-court followed by a bot count from 10 to 20.");
                    return;
                };
                bots = Some(count);
                quick = true;
            }
            "--lookout-walk" => {
                lookout_walk = true;
                quick = true;
            }
            "--wolf-walk" => {
                wolf_walk = true;
                lookout_walk = true;
                quick = true;
            }
            "--living-road" => {
                let count = argv.next().and_then(|n| n.parse::<usize>().ok());
                let Some(count) = count.filter(|n| (10..=20).contains(n)) else {
                    eprintln!("Use --living-road followed by a count from 10 to 20.");
                    return;
                };
                road_company = Some(count);
                quick = true;
                adventure = true;
            }
            "--adventure" | "--shrine-tour" => {
                quick = true;
                adventure = true;
                vista = true;
                shrine_tour |= arg == "--shrine-tour";
            }
            "--wolf-patrol" | "--fox-patrol" => {
                reed_patrol = true;
                fox_patrol = true;
                quick = true;
                vista = true;
            }
            "--reed-raiders" => {
                quick = true;
                reed_patrol = true;
                vista = true;
            }
            "--reed-contract" => {
                reed_contract = Some(contracts::parse(argv.next().as_deref()));
                quick = true;
                reed_patrol = true;
                vista = true;
            }
            "--close" => close_view = true,
            "--vista" => vista = true,
            "--school" => {
                preview_school = match argv.next().as_deref() {
                    Some("archer" | "mist") => 1,
                    Some("magic" | "stone") => 2,
                    _ => 0,
                }
            }
            "--sparring" => {
                sparring = true;
                quick = true;
                vista = true;
            }
            "--moonwater" => {
                moonwater = true;
                quick = true;
                vista = true;
            }
            "--waterfront" => {
                moonwater = true;
                waterfront = true;
                quick = true;
                vista = true;
            }
            "--portrait" => portrait = true,
            "--face-view" => {
                portrait = true;
                face_view = true;
            }
            "--vault" => {
                vault_preview = true;
                quick = true;
                vista = true;
            }
            "--observatory" | "--windglass-duel" => {
                observatory = true;
                windglass_duel = arg == "--windglass-duel";
                quick = true;
                vista = true;
            }
            "--trial" => {
                trial = true;
                quick = true;
            }
            "--wild" => {
                wild_preview = true;
                quick = true;
                vista = true;
            }
            "--company" => {
                company_preview = true;
                quick = true;
                vista = true;
            }
            "--exchange" => {
                exchange_preview = true;
                quick = true;
                vista = true;
            }
            "--works" => {
                works_preview = true;
                quick = true;
                vista = true;
            }
            "--bond-trial" => {
                bond_trial = true;
                direct_duel = true;
                workshop = true;
                trial = true;
                quick = true;
            }
            "--workshop" | "--duel" | "--warden-measure" => {
                direct_duel = arg != "--workshop";
                warden_measure = arg == "--warden-measure";
                workshop = true;
                trial = true;
                quick = true;
            }
            "--market" => {
                gate_view = true;
                market_view = true;
                vista = true;
                quick = true;
            }
            "--crossing" => {
                crossing_preview = true;
                quick = true;
                vista = true;
            }
            "--gate" => {
                gate_view = true;
                quick = true;
            }
            "--low" => force_low = true,
            "--shadow-debug" => debug_shadow = true,
            "--shade-test" => shade_test = true,
            "--frame-report" => report = argv.next(),
            "--report-frames" => report_frames = frame_report::sample_limit(argv.next().as_deref()),
            "--fullscreen" => override_fullscreen = Some(true),
            "--windowed" => override_fullscreen = Some(false),
            "--fog" => {
                force_fog = match argv.next().as_deref() {
                    Some("off") => Some(ui::Fog::Off),
                    Some("light") => Some(ui::Fog::Light),
                    Some("full") => Some(ui::Fog::Full),
                    _ => None,
                }
            }
            "--capture-title" => capture_title = true,
            "--capture-settings" => preview_overlay = Some(Overlay::Settings),
            "--capture-journal" => preview_overlay = Some(Overlay::Journal),
            "--capture-map" => preview_overlay = Some(Overlay::Map),
            "--size" => {
                let _ = argv.next();
            }
            _ => {}
        }
    }
    if studio {
        portrait_studio::run(
            portrait_studio::Studio {
                school: School::ALL[preview_school],
                low: force_low,
                full_length: studio_outfit,
                yaw: studio_yaw,
            },
            capture.as_deref(),
        )
        .await;
        UI_FONT.with(|f| {
            f.borrow_mut().take();
        });
        ui::release_fonts();
        return;
    }
    sparring = sparring && !join_now && launch_invite.is_none() && !capture_title;
    reed_patrol &= !join_now && launch_invite.is_none() && !capture_title;
    reed_contract = reed_contract.filter(|_| reed_patrol);
    if reed_contract.is_some() {
        sparring = false;
        adventure = false;
    }
    if ascension {
        launch_invite = None;
        join_now = false;
        quick = true;
        reed_patrol = true;
        vista = true;
    }
    if fittings {
        // An explicit local preview: flag combinations cannot open a
        // remote room or write the temporary stock into a real profile.
        launch_invite = None;
        join_now = false;
        quick = true;
        moonwater = true;
        waterfront = true;
        vista = true;
        preview_overlay = Some(Overlay::Pack);
    }
    if lookout_walk
        && (road_company.is_some()
            || bots.is_some()
            || launch_invite.is_some()
            || join_now
            || reed_patrol
            || adventure
            || trial
            || wild_preview
            || observatory
            || moonwater
            || gate_view
            || vault_preview
            || works_preview
            || exchange_preview
            || company_preview
            || crossing_preview
            || portrait
            || sparring
            || mastery_preview
            || capture_title
            || fittings)
    {
        eprintln!("The Silverpass walk cannot be combined with another mode.");
        return;
    }
    if road_company.is_some()
        && (bots.is_some()
            || join_now
            || launch_invite.is_some()
            || !quick
            || reed_patrol
            || trial
            || wild_preview
            || observatory
            || moonwater
            || sparring
            || mastery_preview
            || fittings
            || vault_preview
            || company_preview
            || exchange_preview
            || works_preview
            || crossing_preview
            || gate_view
            || capture_title
            || portrait)
    {
        eprintln!("Living Road is a standalone solo mode; do not combine it with another mode.");
        return;
    }
    if bond_trial
        && (join_now
            || launch_invite.is_some()
            || adventure
            || fittings
            || warden_measure
            || reed_patrol
            || wild_preview
            || observatory
            || sparring
            || vault_preview
            || gate_view
            || moonwater
            || lookout_walk
            || works_preview
            || crossing_preview
            || company_preview
            || exchange_preview
            || mastery_preview
            || bots.is_some()
            || road_company.is_some()
            || capture_title
            || !direct_duel)
    {
        eprintln!("Bond Trial is a standalone local no-save mode.");
        return;
    }
    if kiln_tour.is_some()
        && (join_now
            || launch_invite.is_some()
            || adventure
            || fittings
            || portrait
            || bots.is_some()
            || road_company.is_some()
            || gate_view
            || lookout_walk
            || moonwater
            || observatory
            || vault_preview
            || trial
            || workshop
            || wild_preview
            || reed_patrol
            || works_preview
            || crossing_preview
            || exchange_preview
            || company_preview
            || mastery_preview
            || capture_title
            || sparring
            || floodmarks
            || waygate_tour.is_some())
    {
        eprintln!("Cold Kiln is a standalone local no-save tour.");
        return;
    }
    if (waygate_tour.is_some() || floodmarks)
        && (join_now
            || launch_invite.is_some()
            || adventure
            || fittings
            || portrait
            || bots.is_some()
            || road_company.is_some()
            || gate_view
            || lookout_walk
            || moonwater
            || observatory
            || vault_preview
            || trial
            || workshop
            || wild_preview
            || reed_patrol
            || works_preview
            || crossing_preview
            || exchange_preview
            || company_preview
            || mastery_preview
            || capture_title
            || sparring
            || floodmarks && waygate_tour.is_some())
    {
        eprintln!("The valley tours are standalone local no-save modes.");
        return;
    }
    if capture_title {
        quick = false;
    }
    if workshop
        && !direct_duel
        && capture.is_none()
        && report.is_none()
        && preview_overlay.is_none()
    {
        preview_overlay = Some(Overlay::Pack);
    }
    if capture.is_some() || report.is_some() {
        display = ui::Display::default();
    }
    if let Some(f) = force_fog {
        display.fog = f;
    }
    if let Some(value) = override_fullscreen {
        display.fullscreen = value;
    }
    if force_enhanced {
        display.economy = false;
        display.cinematic = false;
    }
    display.apply_graphics_flags(force_low, force_cinematic);
    #[cfg(target_os = "windows")]
    let mut windowed_size = (screen_width(), screen_height());
    if display.fullscreen {
        set_fullscreen(true);
    }
    let mut economy = display.economy;
    let mut menu = Menu {
        school: preview_school,
        name: launch_name.unwrap_or_else(|| "Wanderer".into()),
        address: preset.unwrap_or_else(|| wire::DEFAULT_ADDR.into()),
        invite_path: launch_invite.clone().unwrap_or_default(),
        field: None,
        error: String::new(),
        solo_slot: None,
    };
    let mut session = if let Some(path) = launch_invite {
        match Session::invited(&path) {
            Ok(online) => Some(online),
            Err(problem) => {
                menu.error = problem;
                None
            }
        }
    } else if join_now {
        Some(Session::remote(
            menu.address.clone(),
            menu.name.clone(),
            School::ALL[preview_school],
        ))
    } else if quick {
        Some(Session::solo_mode(
            &menu.name,
            School::ALL[preview_school],
            bots.is_none()
                && !floodmarks
                && kiln_tour.is_none()
                && waygate_tour.is_none()
                && road_company.is_none()
                && !lookout_walk
                && !shrine_tour
                && capture.is_none()
                && report.is_none()
                && !gate_view
                && !trial
                && !wild_preview
                && !observatory
                && !moonwater
                && !sparring
                && !reed_patrol
                && !mastery_preview
                && !fittings
                && !vault_preview
                && !company_preview
                && !exchange_preview
                && !works_preview
                && !crossing_preview,
        ))
    } else {
        None
    };
    let mut terrain = art::landscape(economy, bond_trial);
    let mut terrain_bounds: Vec<_> = terrain.iter().map(visibility::Bounds::of).collect();
    let mut humans = art::humans::Roster::load(economy);
    let mut stag = art::stag::Stag::new(economy);
    let mut keeper_rig = art::vaultkeeper::Vaultkeeper::new(economy);
    let mut potter = art::potter::Potter::new(economy);
    let mut silk_stage = None;
    let mut fight_fx = art::fight_fx::FightFx::new();
    let mut warden_fx = art::warden_fx::Warden::new();
    let mut windglass_fx = art::windglass_fx::Windglass::new();
    let mut bowls = art::embers::Bowls::new();
    let mut fox_mesh = art::fox::Fox::new(economy);
    if mastery_preview
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        if let Some(mut p) = world.progress(*id) {
            p.level = 2;
            p.seal_unlocked = true;
            // This is a rehearsal save-state only. Open next to Elder Lin.
            if world.restore_progress(*id, p) {
                world.start_adventure(*id);
                world.local_notice(
                    *id,
                    "Mastery practice near Elder Lin. Choices in this rehearsal do not save.",
                );
            }
        }
        *view = world.view(*id);
    }
    if vault_preview
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        world.start_vault_preview(*id);
        *view = world.view(*id);
    }
    if sparring
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        if world.start_quay_sparring(*id) {
            *view = world.view(*id);
        }
    }
    if moonwater
        && !sparring
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        world.start_quay_preview(*id, waterfront);
        *view = world.view(*id);
    }
    if fittings
        && let Some(Session::Solo {
            world,
            id,
            view,
            profile: None,
            ..
        }) = &mut session
        && let Some(mut stock) = world.progress(*id)
    {
        stock.seal_unlocked = true;
        stock.silk_sigil = true;
        if world.restore_progress(*id, stock) {
            world.local_notice(
                *id,
                "Fitting room: test any gear. This preview does not save.",
            );
            *view = world.view(*id);
        }
    }
    if observatory
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        if windglass_duel {
            world.start_windglass_duel(*id);
        } else {
            world.start_observatory_preview(*id);
        }
        *view = world.view(*id);
    }
    if reed_patrol
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        if ascension {
            world.start_ascension_rehearsal(*id);
        } else if let Some(contract) = reed_contract {
            world.start_reed_contract(*id, contract);
        } else {
            if fox_patrol {
                world.start_fox_patrol_preview(*id);
            } else {
                world.start_reed_patrol_preview(*id);
            }
        }
        *view = world.view(*id);
    }
    if adventure
        && !reed_patrol
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        world.start_adventure(*id);
        *view = world.view(*id);
    }
    if gate_view
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        if market_view {
            world.start_market_preview(*id);
        } else {
            world.start_trade_gate(*id);
        }
        *view = world.view(*id);
    }
    if crossing_preview
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        world.start_crossing_preview(*id);
        *view = world.view(*id);
    }
    if trial
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        if bond_trial {
            assert!(world.start_bond_trial(*id), "fresh local Bond Trial");
        } else if workshop {
            start_workshop(world, *id, direct_duel, warden_measure);
        } else {
            world.start_warden_trial(*id);
        }
        *view = world.view(*id);
    }
    if wild_preview
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        world.start_storm_rehearsal(*id);
        *view = world.view(*id);
    }
    if works_preview
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        world.start_works_preview(*id);
        *view = world.view(*id);
    }
    if exchange_preview
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        world.start_exchange_preview(*id);
        *view = world.view(*id);
    }
    if company_preview
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        world.start_company_preview(*id);
        *view = world.view(*id);
    }
    if let Some(count) = bots
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        if !world.start_bot_court(*id, count) {
            eprintln!("Bot court needs a fresh local no-save world.");
            return;
        }
        *view = world.view(*id);
    } else {
        bots = None;
    }
    if let Some(count) = road_company
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        if !world.start_road_company(*id, count) {
            eprintln!("Living Road needs a fresh local no-save world.");
            return;
        }
        *view = world.view(*id);
    }
    if lookout_walk
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        let started = if wolf_walk {
            world.start_wolf_walk(*id)
        } else {
            world.start_lookout_walk(*id)
        };
        if !started {
            return;
        }
        *view = world.view(*id);
    }
    if let Some(index) = waygate_tour
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        if !world.start_waygate_tour(*id, index) {
            eprintln!("Waygate tour needs a fresh local world.");
            return;
        }
        *view = world.view(*id);
    }
    if floodmarks
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        if !world.start_survey_rehearsal(*id) {
            return;
        }
        *view = world.view(*id);
    }
    if let Some(combat) = kiln_tour
        && let Some(Session::Solo {
            world, id, view, ..
        }) = &mut session
    {
        assert!(world.start_kiln_rehearsal(*id, combat));
        *view = world.view(*id);
    }
    let mut tracker = if let Some(combat) = kiln_tour {
        if combat {
            lantern_vale::kiln::ENTRY
        } else {
            lantern_vale::kiln::LEDGER
        }
    } else if bond_trial {
        session
            .as_ref()
            .and_then(Session::view)
            .and_then(|v| v.heroes.iter().find(|h| h.id == v.own))
            .map_or(world::CAMP, |h| h.at)
    } else if floodmarks {
        survey::Site::Desk.at()
    } else if let Some(index) = waygate_tour {
        waygate::GATES[index].at
    } else if lookout_walk {
        world::SILVERPASS_LOOKOUT
    } else if bots.is_some() {
        world::bot_court::CENTER
    } else if company_preview {
        Point::new(528., 668.)
    } else if exchange_preview {
        trade::PREVIEW
    } else if works_preview {
        Point::new(500., 963.)
    } else if wild_preview {
        wild::ENTRY
    } else if crossing_preview {
        Point::new(800., 702.)
    } else if vault_preview {
        vault::ENTRY
    } else if sparring {
        city::SPAR_ENTRY
    } else if waterfront {
        city::DOCK
    } else if moonwater {
        city::ENTRY
    } else if windglass_duel {
        expedition::DUEL_ENTRY
    } else if observatory {
        expedition::ENTRY
    } else if trial {
        Point::new(world::CAMP.x - 19., world::CAMP.z + 31.)
    } else if reed_patrol {
        world::REED_ENTRY
    } else if adventure || mastery_preview {
        session
            .as_ref()
            .and_then(Session::view)
            .and_then(|v| v.heroes.iter().find(|h| h.id == v.own))
            .map_or(world::CHAPTER_START, |h| h.at)
    } else if market_view {
        world::MARKET_WALKUP
    } else if gate_view {
        world::GATE_WALKUP
    } else {
        Point::new(460., 628.)
    };
    let mut angle = if kiln_tour.is_some() {
        2.89
    } else if floodmarks {
        0.30
    } else if let Some(i) = waygate_tour {
        [-1.03, -0.30, 1.18, 0.53][i]
    } else if wolf_walk {
        // A natural three-quarter view of the wolf's face and shoulder,
        // with the boom outside both the gallery and the old pine crown.
        0.23
    } else if lookout_walk {
        -1.36
    } else if bots.is_some() {
        0.
    } else if company_preview {
        0.10
    } else if exchange_preview {
        0.76
    } else if works_preview {
        0.07
    } else if wild_preview {
        STORM_ANGLE
    } else if crossing_preview {
        0.08
    } else if direct_duel {
        // Face the Warden at the start while keeping the hero between
        // the camera and the live hit circle.
        -0.28
    } else if workshop {
        0.46
    } else if vault_preview {
        VAULT_ANGLE
    } else if sparring {
        SPAR_ANGLE
    } else if waterfront {
        -2.13_f32
    } else if moonwater {
        2.68_f32
    } else if windglass_duel {
        -3.04_f32
    } else if observatory {
        -2.96_f32
    } else if market_view {
        // Keep the old yaw for repeatable captures; the normal launcher
        // looks along the merchant frontage instead of through the notice roof.
        if matched_camera { -2.31 } else { -3.77 }
    } else if gate_view {
        -1.56
    } else if reed_patrol {
        -1.43
    } else if adventure {
        -0.19
    } else {
        0.35f32
    };
    let mut normal_angle = angle;
    let mut shrine_camera_manual = false;
    let mut shrine_camera_blend = 0.0_f32;
    let mut portrait_distance = if face_view {
        FACE_DISTANCE
    } else {
        OUTFIT_DISTANCE
    };
    let mut portrait_radius = portrait_distance;
    let (_, first_portrait_height, first_portrait_pitch) =
        portrait_frame(portrait_distance, screen_width() / screen_height().max(1.));
    if portrait
        && let Some(s) = &session
        && let Some(v) = s.view()
        && let Some(h) = v.heroes.iter().find(|h| h.id == v.own)
    {
        angle = h.facing.x.atan2(h.facing.z) + 0.34;
    }
    let mut camera_reach = 0.0_f32;
    let mut camera_nudge = 0.0_f32;
    let mut reed_camera_weight = 0.0_f32;
    let mut reed_camera_enabled = true;
    let mut reed_focus_id = None;
    let mut reed_radius = 173.0_f32;
    let mut workshop_focus = Vec2::ZERO;
    let mut spar_change = None;
    let mut lin_dialogue = LinDialogue::default();
    let mut tender_dialogue = LinDialogue::default();
    let mut tender_yaw = -0.14_f32;
    let chapter_lamp = art::oath_lamp::OathLamp::new();
    let mut shrine_wind = art::shrine_wind::ShrineWind::new();
    let mut warm_lantern = 0_f32;
    let mut ward_light = 0_f32;
    let mut player_shadow = None;
    let mut keeper_fall: Option<(Point, Point, f32)> = None;
    let mut chapter_guiding = false;
    let mut last_chapter_leg = None;
    let mut chapter_route_error_until = 0.;
    let mut pitch = if portrait && !matched_camera {
        first_portrait_pitch
    } else if portrait {
        0.12
    } else if bots.is_some() {
        0.77
    } else if company_preview {
        0.37
    } else if exchange_preview {
        0.42
    } else if works_preview {
        0.39
    } else if wild_preview {
        0.34
    } else if sparring {
        0.23
    } else if workshop {
        0.29
    } else if vista {
        0.29
    } else if matched_camera {
        0.52
    } else {
        0.445
    };
    let mut target_height = if portrait && !matched_camera {
        first_portrait_height
    } else if portrait {
        27.0
    } else if sparring {
        23.
    } else if workshop {
        24.
    } else if vista {
        27.
    } else {
        20.
    };
    let mut lighting = art::lighting::Lighting::configured(&terrain, economy, detail_shadows);
    let mut zoom = if kiln_tour.is_some() {
        176.
    } else if wolf_walk {
        113.
    } else if lookout_walk {
        182.
    } else if bots.is_some() {
        217.
    } else if company_preview {
        94.
    } else if exchange_preview {
        76.
    } else if works_preview {
        145.
    } else if wild_preview {
        STORM_ZOOM
    } else if crossing_preview {
        219.
    } else if sparring {
        SPAR_ZOOM
    } else if close_view {
        130.
    } else if vault_preview {
        VAULT_ZOOM
    } else if waterfront {
        215.
    } else if moonwater {
        216.
    } else if windglass_duel {
        172.
    } else if observatory {
        224.
    } else if gate_view && vista {
        218.
    } else if direct_duel {
        173.
    } else if workshop {
        185.
    } else if trial {
        219.
    } else if reed_patrol {
        173.
    } else if adventure {
        if matched_camera { 211. } else { 188. }
    } else {
        270.
    };
    let mut frames = 0;
    let mut frame_ms = Vec::with_capacity(if report.is_some() { report_frames } else { 0 });
    let mut low_surface: Option<RenderTarget> = None;
    let mut surface_enhanced = false;
    let mut edge_resolve = None;
    let mut resolve_attempted = false;
    let mut low_resolve = None;
    let mut low_resolve_attempted = false;

    let mut shown: HashMap<u64, Point> = HashMap::new();
    let mut shown_foes: HashMap<usize, Point> = HashMap::new();
    let mut hero_walk = HashMap::<u64, AvatarPresentation>::new();
    let mut foe_walk = HashMap::<usize, art::motion::WalkMotion>::new();
    let mut overlay = preview_overlay;
    let mut focus = 0usize;
    let mut queued_action = 0u8;
    let mut strike_buffer = StrikeBuffer::default();
    let mut guild_desk = ui::CompanyDesk::default();
    let mut trade_desk = ui::TradeDesk::default();
    let mut trade_success_until = 0.;
    let mut exchange_camera: Option<Point> = None;
    let mut queued_work: Option<(WorkAction, u64)> = None;
    let mut queued_oath = None;
    let mut queued_mastery = None;
    let mut queued_gear: Option<Gear> = None;
    let mut queued_loot: Option<lantern_vale::loot::LootAction> = None;
    let mut auto_combat = false;
    let mut queued_second_art = false;
    let mut queued_companion: Option<CompanionCommand> = None;
    let mut fox_followers: HashMap<u64, FoxFollow> = HashMap::new();
    let mut chat_draft: Option<String> = None;
    let mut move_goal: Option<Point> = None;
    let mut lock_target = None;
    let mut inspected_actor = None;
    let mut actor_name_rects = Vec::<(u64, Rect)>::new();
    let mut foe_name_rects = Vec::<(usize, Rect)>::new();
    let mut previous_cursor = None::<Vec2>;
    let mut drag_pitch = 0.0_f32;
    let mut previous_at = None;
    let mut blocked = 0.;
    let mut waypoints = Vec::<Point>::new();
    let mut waypoint = 0usize;
    let mut rerouted = false;
    let mut suspended_adventure = None;
    let mut gate_card = None::<(&'static str, f64)>;
    let mut adaptive = resolve::adaptive::Adaptive::default();
    loop {
        if is_quit_requested() {
            break;
        }
        let frame_interval = get_frame_time();
        let dt = frame_interval.clamp(0., 0.07);
        let mut return_to_classes = false;
        use ui::activities::Activity;
        let activity = bots
            .map(|_| Activity::Court)
            .or(road_company.map(|_| Activity::Road));
        let can_choose_activity = capture.is_none()
            && (session.is_none()
                || activity.is_some()
                || (adventure
                    && !reed_patrol
                    && !portrait
                    && session.as_ref().is_some_and(|s| !s.online())));
        let previous = session.as_ref().and_then(Session::view);
        let in_silk = previous.and_then(arena).is_some();
        let previous_stock = previous
            .filter(|v| v.trade.is_some())
            .and_then(|v| v.heroes.iter().find(|h| h.id == v.own))
            .map(|h| h.works.seq());
        let party_enabled = previous.is_some_and(|v| v.party.is_some())
            && session.as_ref().is_some_and(Session::is_invited);
        let trade_enabled = !in_silk
            && session.as_ref().is_some_and(Session::is_invited)
            && previous.is_some_and(|v| v.trade.is_some());
        if overlay != Some(Overlay::Trade) {
            trade_desk = ui::TradeDesk::default();
        }
        let guild_enabled = !in_silk
            && !workshop
            && session.as_ref().is_some_and(Session::is_invited)
            && previous.is_some_and(|v| v.guild.is_some());
        let charter_input = overlay == Some(Overlay::Company)
            && previous
                .and_then(|v| v.guild.as_ref())
                .is_some_and(|g| g.company.is_none());
        if overlay != Some(Overlay::Company) {
            guild_desk = ui::CompanyDesk::default();
        }
        let mut chat_blocks = chat_draft.is_some();
        let cursor: Vec2 = mouse_position().into();
        if is_mouse_button_down(MouseButton::Right)
            && overlay.is_none()
            && !chat_blocks
            && !in_silk
            && !ui::dialogue_active()
        {
            if let Some(old) = previous_cursor {
                let d = cursor - old;
                if d.length_squared() > 0.001 {
                    angle -= (d.x * 0.006).clamp(-0.38, 0.38);
                    drag_pitch =
                        (drag_pitch + (d.y * 0.0034).clamp(-0.13, 0.13)).clamp(-0.30, 0.54);
                    shrine_camera_manual = true;
                    exchange_camera = None;
                }
            }
            previous_cursor = Some(cursor);
        } else {
            previous_cursor = None;
        }
        if let Some(draft) = &mut chat_draft {
            if is_key_pressed(KeyCode::Escape) {
                chat_draft = None;
            } else if is_key_pressed(KeyCode::Enter) {
                if draft.trim().is_empty()
                    || session.as_mut().is_some_and(|s| s.queue_chat(draft.trim()))
                {
                    chat_draft = None;
                }
            } else {
                if is_key_pressed(KeyCode::Backspace) {
                    draft.pop();
                }
                let mut count = draft.chars().count();
                while let Some(c) = get_char_pressed() {
                    if count < world::CHAT_CHARS && !c.is_control() {
                        draft.push(c);
                        count += 1;
                    }
                }
            }
        } else if overlay.is_none()
            && is_key_pressed(KeyCode::Enter)
            && !in_silk
            && !ui::dialogue_active()
            && session
                .as_ref()
                .is_some_and(|s| s.online() && s.view().is_some())
        {
            while get_char_pressed().is_some() {}
            chat_draft = Some(String::new());
            chat_blocks = true;
            move_goal = None;
        }
        if (sparring || wild_preview || vault_preview || bond_trial)
            && overlay.is_none()
            && !chat_blocks
        {
            for (code, school) in [
                (KeyCode::Key1, School::JadeBlade),
                (KeyCode::Key2, School::MistFan),
                (KeyCode::Key3, School::StoneStaff),
            ] {
                if is_key_pressed(code) {
                    spar_change = Some(rehearsal::Change::School(school));
                }
            }
        }
        if let Some(current) = reed_contract
            && overlay.is_none()
            && !chat_blocks
        {
            for (key, selection) in [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3]
                .into_iter()
                .zip(world::ReedContract::ALL)
            {
                if current != selection && is_key_pressed(key) {
                    contract_change = Some(contracts::Change::Contract(selection));
                }
            }
        }
        if (trial || windglass_duel || sparring || reed_patrol || wild_preview || vault_preview)
            && (is_key_pressed(KeyCode::F7)
                || ((sparring || wild_preview || vault_preview || bond_trial)
                    && spar_change.is_some())
                || (reed_contract.is_some() && contract_change.is_some()))
            && let Some(Session::Solo {
                world,
                id,
                view,
                profile: None,
                elapsed,
            }) = &mut session
        {
            let name = view
                .heroes
                .iter()
                .find(|h| h.id == *id)
                .map(|h| h.name.clone())
                .unwrap_or_else(|| "Wanderer".into());
            let school = view
                .heroes
                .iter()
                .find(|h| h.id == *id)
                .map(|h| h.school)
                .unwrap_or(School::JadeBlade);
            let school = match spar_change.take() {
                Some(rehearsal::Change::School(selected)) => selected,
                _ => school,
            };
            let mut next = World::new();
            let new_id = next.join(&name, school).expect("empty workshop has a slot");
            if wild_preview {
                next.start_storm_rehearsal(new_id);
            } else if vault_preview {
                next.start_vault_preview(new_id);
            } else if sparring {
                next.start_class_trial(new_id);
                if let Some(index) = School::ALL.iter().position(|&class| class == school) {
                    menu.school = index;
                }
            } else if reed_patrol {
                if ascension {
                    next.start_ascension_rehearsal(new_id);
                } else if let Some(current) = reed_contract {
                    let selected = match contract_change.take() {
                        Some(contracts::Change::Contract(next)) => next,
                        _ => current,
                    };
                    reed_contract = Some(selected);
                    next.start_reed_contract(new_id, selected);
                } else {
                    if fox_patrol {
                        next.start_fox_patrol_preview(new_id);
                    } else {
                        next.start_reed_patrol_preview(new_id);
                    }
                }
            } else if windglass_duel {
                next.start_windglass_duel(new_id);
            } else if bond_trial {
                assert!(next.start_bond_trial(new_id), "fresh local Bond Trial");
            } else if workshop {
                start_workshop(&mut next, new_id, direct_duel, warden_measure);
            } else {
                next.start_warden_trial(new_id);
            }
            *view = next.view(new_id);
            *world = next;
            *id = new_id;
            *elapsed = 0.;
            warden_fx.reset();
            fight_fx.reset();
            ward_light = 0.;
            player_shadow = None;
            keeper_fall = None;
            tender_dialogue = LinDialogue::default();
            overlay = (workshop && !direct_duel).then_some(Overlay::Pack);
            focus = 0;
            queued_action = 0;
            strike_buffer.0 = None;
            queued_work = None;
            queued_second_art = false;
            queued_companion = None;
            queued_gear = None;
            queued_loot = None;
            auto_combat = false;
            queued_oath = None;
            queued_mastery = None;
            lock_target = sparring.then_some(city::SPAR_FOE_ID);
            move_goal = None;
            chapter_guiding = false;
            waypoints.clear();
            waypoint = 0;
            blocked = 0.;
            previous_at = None;
            rerouted = false;
            shown.clear();
            shown_foes.clear();
            hero_walk.clear();
            fox_followers.clear();
            foe_walk.clear();
            tracker = if wild_preview {
                wild::ENTRY
            } else if vault_preview {
                vault::ENTRY
            } else if sparring {
                city::SPAR_ENTRY
            } else if reed_patrol {
                world::REED_ENTRY
            } else if windglass_duel {
                expedition::DUEL_ENTRY
            } else {
                Point::new(world::CAMP.x - 19., world::CAMP.z + 31.)
            };
            angle = if wild_preview {
                STORM_ANGLE
            } else if vault_preview {
                VAULT_ANGLE
            } else if sparring {
                SPAR_ANGLE
            } else if reed_patrol {
                -1.43
            } else if windglass_duel {
                -3.04
            } else if direct_duel {
                -0.28
            } else {
                0.46
            };
            zoom = if wild_preview {
                STORM_ZOOM
            } else if vault_preview {
                VAULT_ZOOM
            } else if sparring {
                SPAR_ZOOM
            } else if reed_patrol {
                173.
            } else if windglass_duel {
                172.
            } else if direct_duel {
                173.
            } else {
                185.
            };
            portrait = false;
            camera_reach = 0.;
            camera_nudge = 0.;
            workshop_focus = Vec2::ZERO;
        }
        // Replace GPU assets only before enqueuing any draw calls for this frame.
        if economy != display.economy {
            economy = display.economy;
            terrain = art::landscape(economy, bond_trial);
            terrain_bounds = terrain.iter().map(visibility::Bounds::of).collect();
            humans = art::humans::Roster::load(economy);
            stag = art::stag::Stag::new(economy);
            keeper_rig = art::vaultkeeper::Vaultkeeper::new(economy);
            potter = art::potter::Potter::new(economy);
            silk_stage = None;
            fox_mesh = art::fox::Fox::new(economy);
            if let Some(light) = &mut lighting {
                light.bake(&terrain, economy);
            }
        }
        let old_settings = display;
        let frame_cinematic = display.cinematic_enabled();
        let frame_quality = display.graphics_quality();
        if is_key_pressed(KeyCode::F12) {
            display.mute = !display.mute;
        }
        if is_key_pressed(KeyCode::F11) {
            display.fullscreen = !display.fullscreen;
        }
        if is_key_pressed(KeyCode::F8) {
            display.fog = display.fog.cycle();
        }
        if is_key_pressed(KeyCode::F2) {
            display.cycle_graphics();
        }
        if is_key_pressed(KeyCode::F3) {
            display.fps = !display.fps;
        }
        if !chat_blocks && is_key_pressed(KeyCode::F10) {
            overlay = if overlay == Some(Overlay::Settings) {
                None
            } else {
                Some(Overlay::Settings)
            };
            focus = 0;
        }
        if !chat_blocks && is_key_pressed(KeyCode::F1) {
            overlay = if overlay == Some(Overlay::Controls) {
                None
            } else {
                Some(Overlay::Controls)
            };
            focus = 0;
        }
        if session.is_some() && !chat_blocks {
            if is_key_pressed(KeyCode::Escape) && portrait && overlay.is_none() {
                portrait = false;
                angle = normal_angle;
                camera_reach = 0.;
            } else if is_key_pressed(KeyCode::Escape) {
                overlay = if overlay.is_some() {
                    None
                } else if in_silk {
                    Some(Overlay::Party)
                } else {
                    Some(Overlay::Pause)
                };
                focus = 0;
                move_goal = None;
            }
            if guild_enabled && is_key_pressed(KeyCode::F7) {
                overlay = if overlay == Some(Overlay::Company) {
                    None
                } else {
                    Some(Overlay::Company)
                };
                focus = 0;
                move_goal = None;
            }
            if !charter_input && trade_enabled && is_key_pressed(KeyCode::O) {
                overlay = if overlay == Some(Overlay::Trade) {
                    None
                } else {
                    Some(Overlay::Trade)
                };
                focus = 0;
                move_goal = None;
            }
            if party_enabled && is_key_pressed(KeyCode::F9) {
                overlay = if overlay == Some(Overlay::Party) {
                    None
                } else {
                    Some(Overlay::Party)
                };
                focus = 0;
                move_goal = None;
            }
            if !in_silk
                && session.as_ref().and_then(Session::view).is_some()
                && is_key_pressed(KeyCode::F6)
            {
                overlay = if overlay == Some(Overlay::Works) {
                    None
                } else {
                    Some(Overlay::Works)
                };
                focus = 0;
                move_goal = None;
            }
            if !in_silk && !charter_input && is_key_pressed(KeyCode::L) {
                overlay = if overlay == Some(Overlay::Journal) {
                    None
                } else {
                    Some(Overlay::Journal)
                };
                move_goal = None;
            }
            if !in_silk && !charter_input && !shift_held() && is_key_pressed(KeyCode::B) {
                overlay = if overlay == Some(Overlay::Mastery) {
                    None
                } else {
                    Some(Overlay::Mastery)
                };
                focus = 0;
                move_goal = None;
            }
            if !in_silk && !charter_input && is_key_pressed(KeyCode::M) {
                overlay = if overlay == Some(Overlay::Map) {
                    None
                } else {
                    Some(Overlay::Map)
                };
                focus = 0;
                move_goal = None;
            }
            if !in_silk && !charter_input && is_key_pressed(KeyCode::I) {
                let requested = if shift_held() {
                    Overlay::Spoils
                } else {
                    Overlay::Pack
                };
                overlay = if overlay == Some(requested) {
                    None
                } else {
                    Some(requested)
                };
                focus = 0;
                move_goal = None;
            }
        } else if is_key_pressed(KeyCode::Escape) && overlay.is_some() {
            overlay = None;
        }
        if !chat_blocks
            && overlay.is_none()
            && !in_silk
            && !reed_patrol
            && is_key_pressed(KeyCode::F4)
            && let Some(v) = session.as_ref().and_then(Session::view)
            && let Some(h) = v.heroes.iter().find(|h| h.id == v.own)
            && let Some(goal) = ui::crossing_goal(h, &v.road_event)
            && let Some(path) = navigation::plan(h.at, goal)
        {
            waypoints = path;
            move_goal = waypoints.last().copied();
            waypoint = 0;
            blocked = 0.;
            previous_at = None;
            rerouted = false;
        }
        if can_choose_activity
            && !chat_blocks
            && (session.is_some() || menu.field.is_none())
            && matches!(overlay, None | Some(Overlay::Activities))
            && is_key_pressed(KeyCode::Key0)
        {
            overlay = if overlay.is_none() {
                ui::dismiss_dialogue();
                Some(Overlay::Activities)
            } else {
                None
            };
            focus = 0;
            move_goal = None;
        }
        if let Some(s) = &mut session {
            if let Some(v) = s.view()
                && let Some(h) = v.heroes.iter().find(|h| h.id == v.own)
            {
                if bots.is_some() {
                    if lock_target
                        .is_some_and(|id| !v.heroes.iter().any(|a| a.id as usize == id && a.hp > 0))
                    {
                        lock_target = None;
                    }
                    if !chat_blocks && overlay.is_none() && is_key_pressed(KeyCode::Tab) {
                        let mut actors: Vec<_> = v
                            .heroes
                            .iter()
                            .filter(|a| a.id != h.id && a.hp > 0)
                            .collect();
                        actors.sort_by(|a, b| {
                            h.at.distance(a.at)
                                .total_cmp(&h.at.distance(b.at))
                                .then(a.id.cmp(&b.id))
                        });
                        let pos = actors
                            .iter()
                            .position(|a| Some(a.id as usize) == lock_target);
                        lock_target = pos
                            .and_then(|i| actors.get(i + 1))
                            .or_else(|| actors.first())
                            .map(|a| a.id as usize);
                    }
                } else {
                    if lock_target.is_some_and(|id| {
                        !v.foes
                            .iter()
                            .any(|e| e.id == id && e.hp > 0 && e.at.distance(h.at) < 500.)
                    }) {
                        lock_target = None;
                    }
                    if !in_silk && !chat_blocks && overlay.is_none() && is_key_pressed(KeyCode::Tab)
                    {
                        let mut choices = v
                            .foes
                            .iter()
                            .filter(|e| e.hp > 0 && e.at.distance(h.at) < 285.)
                            .collect::<Vec<_>>();
                        choices.sort_by(|a, b| {
                            let priority = |f: &world::Foe| {
                                h.needs_patrol_slot(f.id)
                                    || (h.quest == world::Quest::Trial && f.boss)
                            };
                            priority(b)
                                .cmp(&priority(a))
                                .then_with(|| a.at.distance(h.at).total_cmp(&b.at.distance(h.at)))
                        });
                        lock_target = choices
                            .iter()
                            .position(|e| Some(e.id) == lock_target)
                            .map_or_else(|| choices.first(), |i| choices.get(i + 1))
                            .map(|e| e.id);
                    }
                }
            }
            if !in_silk && overlay.is_none() && !chat_blocks {
                if mouse_wheel().1 != 0.
                    || is_key_down(KeyCode::Q)
                    || is_key_down(KeyCode::F)
                    || is_key_pressed(KeyCode::V)
                {
                    shrine_camera_manual = true;
                }
                angle += (i32::from(is_key_down(KeyCode::Q)) - i32::from(is_key_down(KeyCode::F)))
                    as f32
                    * dt
                    * 1.65;
                if portrait {
                    portrait_distance =
                        (portrait_distance - mouse_wheel().1 * 7.).clamp(FACE_DISTANCE, 112.);
                } else {
                    zoom = (zoom - mouse_wheel().1 * 31.).clamp(
                        if company_preview {
                            94.
                        } else if exchange_preview {
                            76.
                        } else if sparring {
                            89.
                        } else {
                            130.
                        },
                        if sparring { 280. } else { 660. },
                    );
                }
                if is_key_pressed(KeyCode::V) {
                    if reed_focus_id.is_some() && !portrait {
                        reed_camera_enabled = !reed_camera_enabled;
                        vista = !reed_camera_enabled;
                    } else {
                        vista = !vista;
                        reed_camera_enabled = !vista;
                    }
                }
                if is_key_pressed(KeyCode::C) {
                    if portrait {
                        angle = normal_angle;
                        portrait = false;
                    } else if let Some(v) = s.view()
                        && let Some(h) = v.heroes.iter().find(|h| h.id == v.own)
                    {
                        normal_angle = angle;
                        angle = h.facing.x.atan2(h.facing.z) + 0.18;
                        portrait = true;
                        portrait_distance = OUTFIT_DISTANCE;
                        portrait_radius = OUTFIT_DISTANCE;
                        move_goal = None;
                    }
                    camera_reach = 0.;
                }
            }
            let b = |k| i8::from(is_key_down(k)) as f32;
            let t = |k| i8::from(is_key_pressed(k)) as u8;
            let (mut x, mut z) = direction(
                if sparring && !portrait {
                    angle + camera_nudge
                } else {
                    angle
                },
                b(KeyCode::D) + b(KeyCode::Right) - b(KeyCode::A) - b(KeyCode::Left),
                b(KeyCode::S) + b(KeyCode::Down) - b(KeyCode::W) - b(KeyCode::Up),
            );
            if x != 0 || z != 0 {
                move_goal = None;
                chapter_guiding = false;
                if overlay.is_none() && !chat_blocks {
                    exchange_camera = None;
                }
                blocked = 0.;
            }
            if let Some(goal) = move_goal
                && let Some(view) = s.view()
                && let Some(h) = view.heroes.iter().find(|h| h.id == view.own)
            {
                if h.post == post::Post::Carry
                    && h.at.distance(goal) < 165.
                    && !portrait
                    && !is_key_down(KeyCode::Q)
                    && !is_key_down(KeyCode::F)
                {
                    for (delivery, desired_yaw) in
                        [(post::Delivery::Inn, 0.35), (post::Delivery::Dyer, -0.95)]
                    {
                        if goal.distance(delivery.approach()) < 0.5 {
                            // Ease around to the open courtyard, rather than
                            // finishing the guided walk with a tree in front.
                            let half = std::f32::consts::PI;
                            let turn = (desired_yaw - angle + half).rem_euclid(2. * half) - half;
                            angle += turn * (dt * 3.8).min(1.);
                        }
                    }
                }
                while waypoint < waypoints.len() && h.at.distance(waypoints[waypoint]) < 8.2 {
                    waypoint += 1;
                }
                if previous_at.is_some_and(|last| h.at.distance(last) < 0.2) {
                    blocked += dt;
                } else {
                    blocked = 0.;
                }
                previous_at = Some(h.at);
                if blocked >= 1.0 && !rerouted {
                    waypoints = navigation::plan(h.at, goal).unwrap_or_default();
                    waypoint = 0;
                    rerouted = true;
                    blocked = 0.;
                }
                if let Some(&next) = waypoints.get(waypoint)
                    && blocked < 1.0
                {
                    (x, z) = navigation::axes(next.x - h.at.x, next.z - h.at.z);
                } else {
                    move_goal = None;
                    blocked = 0.;
                }
            }
            let queued = std::mem::take(&mut queued_action);
            let oath = std::mem::take(&mut queued_oath);
            let mastery = std::mem::take(&mut queued_mastery);
            let gear = std::mem::take(&mut queued_gear);
            let loot = queued_loot.take();
            let second_art = std::mem::take(&mut queued_second_art);
            let companion = std::mem::take(&mut queued_companion);
            let h = s
                .view()
                .and_then(|v| v.heroes.iter().find(|h| h.id == v.own));
            let mut work = queued_work.take();
            let mut talk = t(KeyCode::E) * TALK;
            if !in_silk
                && overlay.is_none()
                && !chat_blocks
                && let Some(h) = h
            {
                if talk != 0 && works::near(h.at, works::BENCH) {
                    overlay = Some(Overlay::Works);
                    move_goal = None;
                    talk = 0;
                } else if talk != 0
                    && let Some(node) = works::node_at(h.at)
                {
                    work.get_or_insert((WorkAction::Gather(node.id), h.works.seq()));
                    talk = 0;
                } else if is_key_pressed(KeyCode::X)
                    && works::near(h.at, works::COMMISSION)
                    && h.works.kits > 0
                {
                    work.get_or_insert((WorkAction::DeliverLantern, h.works.seq()));
                } else if is_key_pressed(KeyCode::Z) && h.works.compresses > 0 {
                    work.get_or_insert((WorkAction::UseCompress, h.works.seq()));
                }
            }
            if in_silk {
                auto_combat = false;
            }
            let auto_toggle_key = shift_held() && t(KeyCode::J) != 0;
            if auto_toggle_key && !in_silk && overlay.is_none() && !chat_blocks {
                auto_combat = !auto_combat;
            }
            let requested = queued
                | (u8::from(!shift_held()) * t(KeyCode::J) * BLADE)
                | (t(KeyCode::K) * ART)
                | (t(KeyCode::Space) * DASH)
                | talk
                | (t(KeyCode::R) * TONIC)
                | (t(KeyCode::T) * EQUIP_SEAL)
                | (t(KeyCode::G) * GUARD);
            // Bot Court has its own resolver. The regular world now
            // buffers manual attacks authoritatively; do not queue twice.
            let can_strike = if bots.is_some() {
                strike_buffer.update(
                    get_time(),
                    requested & BLADE != 0,
                    h.map_or(0, |h| h.cooldowns[0]),
                    lock_target,
                    in_silk
                        || chat_blocks
                        || overlay.is_some()
                        || work.is_some()
                        || second_art
                        || is_key_pressed(KeyCode::H)
                        || requested & (ART | DASH | GUARD | TONIC | TALK) != 0,
                )
            } else {
                strike_buffer.0 = None;
                requested & BLADE != 0
            };
            let input = if !in_silk && overlay == Some(Overlay::Spoils) && loot.is_some() {
                Input {
                    loot,
                    ..Input::default()
                }
            } else if !in_silk && let Some((action, seq)) = work {
                Input {
                    work: Some(action),
                    work_seq: seq,
                    ..Input::default()
                }
            } else if in_silk || overlay.is_some() || chat_blocks {
                Input::default()
            } else {
                Input {
                    x,
                    z,
                    actions: (requested & !BLADE) | (u8::from(can_strike) * BLADE),
                    target: lock_target.or_else(|| h.and_then(|h| h.auto_focus)),
                    auto_target: lock_target,
                    auto_engage: auto_combat,
                    loot: None,
                    work: None,
                    work_seq: 0,
                    mastery,
                    gear,
                    second_art: second_art || is_key_pressed(KeyCode::H),
                    companion: companion.or_else(|| {
                        if shift_held() && is_key_pressed(KeyCode::B) {
                            return Some(CompanionCommand::CycleStance);
                        }
                        is_key_pressed(KeyCode::N).then(|| {
                            if shift_held() {
                                CompanionCommand::Ward
                            } else {
                                CompanionCommand::Assist
                            }
                        })
                    }),
                    oath: oath.or_else(|| {
                        if is_key_pressed(KeyCode::Y) {
                            Some(Oath::Vanguard)
                        } else if is_key_pressed(KeyCode::U) {
                            Some(Oath::Wayfarer)
                        } else {
                            None
                        }
                    }),
                }
            };
            // Workbench is a live view: local regrowth, pending receipts and
            // shared commission expiry must advance while choosing a recipe.
            if overlay.is_none()
                || matches!(overlay, Some(Overlay::Works | Overlay::Spoils))
                || input.work.is_some()
                || s.online()
            {
                s.update(
                    input,
                    // Gameplay uses its own fixed clock. Catch up at most
                    // three ticks after a slow frame; animation still uses dt.
                    frame_interval.clamp(0., 3. * world::TICK),
                    move_goal.and_then(|_| waypoints.get(waypoint).copied()),
                );
            }
        }
        let road_population = match &session {
            Some(Session::Solo { world, .. }) => world.road_population(),
            _ => None,
        };
        let view = session.as_ref().and_then(Session::view);
        let own = view.and_then(|v| v.heroes.iter().find(|h| h.id == v.own));
        lin_dialogue.update(own, dt);
        tender_dialogue.remaining = (tender_dialogue.remaining - dt).max(0.);
        if let Some(h) = own
            && h.notice != tender_dialogue.last_notice
        {
            tender_dialogue.last_notice.clone_from(&h.notice);
            if h.at.distance(vault::KEEPER) <= 55.
                && (h.notice.starts_with("Vault tender:")
                    || h.notice.starts_with("Ward Pendant earned."))
            {
                tender_dialogue.remaining = 26. * world::TICK;
            }
        }

        let earned_lantern = own.is_some_and(|h| h.quest == world::Quest::Complete);
        warm_lantern = if earned_lantern {
            (warm_lantern + dt * 1.8).min(1.)
        } else {
            0.
        };
        let chapter_leg = own.map(|h| (h.quest, h.vault, h.survey, h.kiln));
        if chapter_guiding && last_chapter_leg != chapter_leg {
            // A ranged blow can finish the objective while still walking.
            // Drop the obsolete waypoint so P offers the new leg at once,
            // rather than asking the player to stop the old route first.
            move_goal = None;
            waypoints.clear();
            waypoint = 0;
        }
        last_chapter_leg = chapter_leg;
        chapter_guiding &= move_goal.is_some();
        let run = view.and_then(arena);
        let mut footstep = false;
        if run.is_none()
            && let Some(v) = view
        {
            shown.retain(|id, _| v.heroes.iter().any(|h| h.id == *id));
            fox_followers
                .retain(|id, _| v.heroes.iter().any(|h| h.id == *id && h.companion_active));
            hero_walk.retain(|id, _| shown.contains_key(id));
            foe_walk.retain(|id, _| v.foes.iter().any(|e| e.id == *id && e.hp > 0));
            for h in &v.heroes {
                let old = shown.entry(h.id).or_insert(h.at);
                let crossed = v
                    .waygates
                    .then(|| waygate::transferred(*old, h.at))
                    .flatten();
                if let Some(destination) = crossed {
                    *old = h.at;
                    hero_walk.remove(&h.id);
                    fox_followers.remove(&h.id);
                    if h.id == v.own {
                        gate_card = Some((waygate::GATES[destination].label, get_time()));
                        // Reset the boom from the origin's street geometry to
                        // the arrival court's clear viewing side.
                        angle = [-1.86, -1.03, 1.18, 0.53][destination];
                        normal_angle = angle;
                        camera_nudge = 0.;
                        drag_pitch = 0.;
                        move_goal = None;
                        waypoints.clear();
                        waypoint = 0;
                        previous_at = None;
                        lock_target = None;
                        auto_combat = false;
                        strike_buffer = StrikeBuffer::default();
                        camera_reach = 0.;
                        chapter_guiding = false;
                    }
                }
                let next = approach(*old, h.at, dt);
                let avatar = hero_walk.entry(h.id).or_insert_with(|| AvatarPresentation {
                    motion: art::motion::HeroMotion::new(h.facing),
                    action: ActionClock::default(),
                });
                let effect = h.effect.filter(|_| h.effect_ticks > 0);
                avatar
                    .action
                    .observe(effect.map(|fx| (fx, h.effect_ticks)), dt);
                let previous_cycle = avatar.motion.stride.run_cycle;
                avatar.motion.update(*old, next, h.facing, effect, dt);
                if h.id == v.own {
                    footstep = soundscape::foot_plant(
                        previous_cycle,
                        avatar.motion.stride.run_cycle,
                        avatar.motion.stride.blend,
                    );
                }
                *old = next;
            }
            for e in &v.foes {
                let old = shown_foes.entry(e.id).or_insert(e.at);
                let next = approach(*old, e.at, dt);
                if e.hp > 0 {
                    foe_walk.entry(e.id).or_default().update(*old, next, dt);
                }
                *old = next;
            }
        }
        soundscape.tick(
            view,
            footstep,
            display.mute || capture.is_some() || report.is_some(),
        );
        // Never infer success from a disappearing offer. The private server
        // includes a new barter receipt only after the combined checkpoint.
        if previous_stock.is_none() {
            trade_success_until = 0.;
        } else if view.is_some_and(|v| v.trade.is_some())
            && let (Some(was), Some(h)) = (previous_stock, own)
            && h.works.seq() > was
            && h.works
                .receipts
                .iter()
                .rev()
                .take_while(|r| r.seq > was)
                .any(|r| matches!(r.action, WorkAction::Barter { .. }))
        {
            trade_success_until = get_time() + 6.;
            if overlay == Some(Overlay::Trade) {
                overlay = None;
                focus = 0;
                chat_blocks = true;
                move_goal = None;
            }
        }
        if run.is_some() != in_silk {
            // A teammate may have started or ended the expedition while this
            // player was in a menu. Do not replay that menu's keystroke.
            overlay = None;
            focus = 0;
            chat_draft = None;
            chat_blocks = true;
            move_goal = None;
            lock_target = None;
        }
        let mut visible_static = 0;
        let mut static_triangles = 0;
        let low_size = economy
            .then(|| low_scene_size(screen_width() as u32, screen_height() as u32))
            .flatten();
        let want_low_detail = low_size.is_some()
            && run.is_none()
            && !no_edge_smooth
            && resolve::low_detail(screen_width() as u32, screen_height() as u32);
        if want_low_detail && !low_resolve_attempted {
            low_resolve_attempted = true;
            low_resolve = resolve::LowResolve::build();
        }
        let low_detail_active = want_low_detail && low_resolve.is_some();
        let cinema_size = (frame_cinematic && run.is_none())
            .then(|| cinema_size(screen_width() as u32, screen_height() as u32))
            .flatten();
        let adaptive_enabled = !fixed_resolution
            && !economy
            && !frame_cinematic
            && run.is_none()
            && !contact_mask
            && !shade_test;
        let (w, h) = (screen_width() as u32, screen_height() as u32);
        let adaptive_size = if adaptive_enabled {
            if session.is_some() && overlay.is_none() {
                adaptive.observe(frame_interval);
            }
            adaptive.size(w, h)
        } else {
            None
        };
        // Do not run a depth-based fullscreen filter on the frames the
        // controller is trying to recover. The baked scenery shadows and
        // grounding of boots still run on the main scene.
        let native_resolution = adaptive_size.is_none_or(|s| s == (w, h));
        let standard_size = (!economy && run.is_none() && native_resolution)
            .then(|| resolve::full_size(w, h))
            .flatten();
        let contact_candidate = (!economy && run.is_none() && contact_ao && native_resolution)
            .then(|| resolve::contact_size(w, h))
            .flatten();
        if !resolve_attempted
            && (cinema_size.is_some() || standard_size.is_some() || contact_candidate.is_some())
        {
            resolve_attempted = true;
            edge_resolve = resolve::EdgeResolve::build();
        }
        let resolve_enabled = edge_resolve.is_some();
        let smooth_size =
            standard_size.filter(|_| resolve_enabled && !no_edge_smooth && cinema_size.is_none());
        let contact_size = contact_candidate.filter(|_| resolve_enabled);
        let enhanced_size = cinema_size
            .or(contact_size)
            .or(smooth_size)
            .or(adaptive_size);
        let contact_active =
            contact_ao && native_resolution && resolve_enabled && enhanced_size.is_some();
        let render_size = low_size.or(enhanced_size);
        let party_was_open = overlay == Some(Overlay::Party);
        let works_was_open = overlay == Some(Overlay::Works);
        let spoils_was_open = overlay == Some(Overlay::Spoils);
        let trade_was_open = overlay == Some(Overlay::Trade);
        let company_was_open = overlay == Some(Overlay::Company);
        if let (Some(v), Some(run)) = (view, run) {
            let stage = silk_stage.get_or_insert_with(|| art::silk::Stage::new(economy));
            stage.draw(v, run, &mut humans, &lighting);
            match ui::silk_hud(v, run, overlay.is_none() && !chat_blocks) {
                Intent::Party(action) => {
                    if let Some(s) = &session {
                        s.queue_party(action);
                    }
                }
                Intent::Open(o) => {
                    overlay = Some(o);
                    focus = 0;
                }
                _ => {}
            }
        } else {
            tracker = approach(
                tracker,
                own.and_then(|h| shown.get(&h.id).copied())
                    .unwrap_or(Point::new(462., 610.)),
                dt,
            );
            let camera_blend = (dt * 9.).clamp(0., 1.);
            let in_vault = vault::contains(tracker) && tracker.z < 345.;
            let vault_camera =
                in_vault && !portrait && own.is_some_and(|hero| hero.vault == vault::Vault::Trial);
            // Guided arrivals frame the two travelers from opposite sides.
            // Preserve the normal zoom and release the assist on user input.
            if portrait
                || view.is_none()
                || (overlay.is_none()
                    && !chat_blocks
                    && (mouse_wheel().1 != 0.
                        || is_key_down(KeyCode::Q)
                        || is_key_down(KeyCode::F)
                        || is_key_pressed(KeyCode::V)))
            {
                exchange_camera = None;
            }
            let counter = exchange_camera.filter(|goal| tracker.distance(*goal) < 72.);
            if let Some(goal) = counter {
                let yaw = if goal == guild::BOARD_WALKUP {
                    -0.56
                } else if goal.x < trade::EXCHANGE.x {
                    0.76
                } else {
                    -0.76
                };
                let half = std::f32::consts::PI;
                let turn = (yaw - angle + half).rem_euclid(2. * half) - half;
                angle += turn * camera_blend;
            }
            let explicit = own.and_then(|h| lock_target.or(h.auto_focus));
            let reed_target = match (view, own) {
                (Some(v), Some(h)) if h.hp > 0 => {
                    reed_focus(&v.foes, h.at, explicit, reed_focus_id)
                }
                _ => None,
            };
            reed_focus_id = reed_target.map(|f| f.id);
            let reed_framing = reed_target.filter(|foe| {
                let other_encounter = view.is_some_and(|v| {
                    v.foes.iter().any(|f| {
                        (f.boss || f.vault || f.wild || f.expedition)
                            && f.hp > 0
                            && f.at.distance(tracker) < 250.
                    })
                });
                !portrait
                    && !matched_camera
                    && reed_camera_enabled
                    && !workshop
                    && !in_vault
                    && !windglass_duel
                    && !sparring
                    && !wild_preview
                    && counter.is_none()
                    && !other_encounter
                    && foe.at.distance(tracker) <= 154.
            });
            let aspect = screen_width() / screen_height().max(1.);
            let (reed_bias, radius) = reed_framing.map_or((Vec2::ZERO, reed_radius), |f| {
                let at = shown_foes.get(&f.id).copied().unwrap_or(f.at);
                let (bias, radius) = reed_frame(vec2(at.x - tracker.x, at.z - tracker.z), aspect);
                let center = Point::new(tracker.x + bias.x, tracker.z + bias.y);
                (
                    if navigation::clear_path(tracker, center) {
                        bias
                    } else {
                        Vec2::ZERO
                    },
                    radius,
                )
            });
            // Independent damping prevents the view snapping when a target dies.
            let weight = if reed_framing.is_some() { 1. } else { 0. };
            let damping = 1. - (-6. * dt).exp();
            reed_camera_weight += (weight - reed_camera_weight) * damping;
            reed_radius += (radius - reed_radius) * damping;
            let (portrait_target, portrait_height, portrait_pitch) =
                portrait_frame(portrait_distance, screen_width() / screen_height().max(1.));
            portrait_radius += (portrait_target - portrait_radius) * camera_blend;
            let shrine = own.filter(|h| {
                adventure
                    && !portrait
                    && !matched_camera
                    && !shrine_camera_manual
                    && !chapter_guiding
                    && !h.threatened
                    && h.at.distance(ELDER) < 88.
                    && (h.quest == world::Quest::Unstarted
                        || (h.quest == world::Quest::Hunt(0) && lin_dialogue.remaining > 0.08))
            });
            let (shrine_center, shrine_radius, shrine_pitch) =
                own.map_or((Vec2::ZERO, zoom, 0.29), |h| shrine_frame(h, zoom));
            shrine_camera_blend += (f32::from(u8::from(shrine.is_some())) - shrine_camera_blend)
                * (1. - (-5.6 * dt).exp());
            if matched_camera || portrait {
                shrine_camera_blend = 0.;
            }
            let aim_pitch = if portrait && !matched_camera {
                portrait_pitch
            } else if portrait {
                0.12
            } else if (company_preview && vista) || counter == Some(guild::BOARD_WALKUP) {
                0.37
            } else if counter.is_some() || (exchange_preview && vista) {
                0.42
            } else if works_preview && vista {
                0.39
            } else if wild_preview && vista {
                0.34
            } else if vault_camera {
                0.66
            } else if bots.is_some() {
                0.77
            } else if in_vault {
                0.49
            } else if sparring {
                if vista { 0.23 } else { 0.42 }
            } else if workshop {
                if vista { 0.24 } else { 0.29 }
            } else if wolf_walk {
                0.22
            } else if vista {
                0.29
            } else if matched_camera {
                0.52
            } else {
                0.445
            };
            let w = if portrait
                || matched_camera
                || in_vault
                || workshop
                || sparring
                || counter.is_some()
            {
                0.
            } else {
                reed_camera_weight
            };
            let aim_pitch = aim_pitch + (shrine_pitch - aim_pitch) * shrine_camera_blend;
            let aim_pitch = (aim_pitch + (0.70 - aim_pitch) * w + drag_pitch).clamp(0.10, 1.19);
            pitch += (aim_pitch - pitch) * camera_blend;
            let aim_height = if portrait && !matched_camera {
                portrait_height
            } else if sparring && !portrait {
                23.
            } else if vault_camera {
                24.
            } else if portrait || vista || counter.is_some() {
                27.
            } else if workshop {
                24.
            } else {
                20.
            };
            let aim_height = aim_height + (31. - aim_height) * shrine_camera_blend;
            target_height += (aim_height + (19. - aim_height) * w - target_height) * camera_blend;
            let storm_camera = !portrait && (wild_preview || own.is_some_and(|h| h.wild_joined));
            let workshop_boss =
                if (workshop || windglass_duel || sparring || storm_camera || vault_camera)
                    && !portrait
                {
                    view.and_then(|v| {
                        v.foes.iter().find(|foe| {
                            (if storm_camera {
                                foe.wild
                            } else if vault_camera {
                                foe.vault
                            } else if sparring {
                                foe.id == city::SPAR_FOE_ID
                            } else if windglass_duel {
                                foe.expedition
                            } else {
                                foe.boss
                            }) && foe.hp > 0
                                && tracker.distance(foe.at) < 245.
                        })
                    })
                } else {
                    None
                };
            let court_bias = if bots.is_some() && !portrait {
                let center = world::bot_court::CENTER;
                vec2(center.x - tracker.x, center.z - tracker.z).clamp_length_max(110.) * 0.49
            } else {
                Vec2::ZERO
            };
            let center_bias = workshop_boss.map_or(court_bias, |boss| {
                let drawn = shown_foes.get(&boss.id).copied().unwrap_or(boss.at);
                (vec2(drawn.x - tracker.x, drawn.z - tracker.z)
                    * if sparring || storm_camera || vault_camera {
                        0.43
                    } else {
                        0.25
                    })
                .clamp_length_max(
                    if sparring || storm_camera || vault_camera {
                        52.
                    } else {
                        28.
                    },
                )
            });
            workshop_focus = workshop_focus.lerp(center_bias + reed_bias * w, (dt * 6.).min(1.));
            let target = art::pos(tracker, target_height)
                + vec3(workshop_focus.x, 0., workshop_focus.y)
                + vec3(shrine_center.x, 0., shrine_center.y) * shrine_camera_blend;
            let target = if wolf_walk {
                // Just shift the ordinary follow camera toward the visible
                // companion. All travel, terrain and camera inputs stay live.
                let side = own
                    .filter(|h| h.companion_active)
                    .and_then(|h| fox_followers.get(&h.id))
                    .map_or(Vec2::ZERO, |f| vec2(f.at.x - tracker.x, f.at.z - tracker.z));
                target + vec3(side.x, 0., side.y).clamp_length_max(36.) * 0.36
            } else {
                target
            };
            let orbit_radius = if portrait && matched_camera {
                69.
            } else if portrait {
                portrait_radius
            } else if sparring {
                let separation = workshop_boss.map_or(0., |foe| tracker.distance(foe.at));
                sparring_radius(zoom, separation, screen_width() / screen_height().max(1.))
            } else if storm_camera {
                let separation = workshop_boss.map_or(0., |foe| tracker.distance(foe.at));
                let warned = workshop_boss.is_some_and(|foe| foe.telegraph.is_some());
                storm_radius(
                    zoom,
                    separation,
                    warned,
                    screen_width() / screen_height().max(1.),
                )
            } else if vault_camera {
                let separation = workshop_boss.map_or(0., |foe| tracker.distance(foe.at));
                let warned = workshop_boss.is_some_and(|foe| foe.telegraph.is_some());
                vault_radius(
                    zoom,
                    separation,
                    warned,
                    screen_width() / screen_height().max(1.),
                )
            } else if counter.is_some() {
                76.
            } else if in_vault {
                zoom.min(149.)
            } else {
                if let Some(boss) = workshop_boss {
                    // The workshop starts closer than the world camera. Ease
                    // out only enough to keep the ring and both silhouettes
                    // readable when the combatants separate.
                    zoom.max(145. + (tracker.distance(boss.at) * 0.30).min(65.))
                } else {
                    zoom
                }
            };
            let orbit_radius = orbit_radius + (shrine_radius - orbit_radius) * shrine_camera_blend;
            let orbit_radius = orbit_radius + (orbit_radius.max(reed_radius) - orbit_radius) * w;
            let route_camera = if chapter_guiding
                && !portrait
                && !matched_camera
                && !is_key_down(KeyCode::Q)
                && !is_key_down(KeyCode::F)
            {
                move_goal.map_or(0., |goal| market_route_camera(tracker, goal, angle))
            } else {
                0.
            };
            let assist = if route_camera.abs() > 0.025 {
                route_camera
            } else if portrait || counter.is_some() {
                0.
            } else if sparring {
                sparring_camera_assist(target, angle, orbit_radius, pitch)
            } else if city::contains(tracker) {
                quay_camera_assist(target, angle, orbit_radius, pitch)
            } else {
                gate_camera_assist(target, angle, orbit_radius, pitch)
            };
            camera_nudge += (assist - camera_nudge)
                * (dt
                    * if route_camera.abs() > 0.025 {
                        4.8
                    } else if assist == 0. {
                        5.
                    } else {
                        14.
                    })
                .min(1.);
            let yaw = angle + if portrait { 0. } else { camera_nudge };
            let market_guide = chapter_guiding
                && !portrait
                && !matched_camera
                && (553. ..=811.).contains(&tracker.x)
                && (626. ..=771.).contains(&tracker.z);
            let desired_offset = if market_guide {
                guided_market_boom(target, yaw, orbit_radius, pitch)
            } else {
                follow_offset(target, yaw, orbit_radius, pitch)
            };
            let distance = desired_offset.length();
            let recovered = market_guide && camera_reach < 59. && distance >= 79.;
            camera_reach = if camera_reach <= 0. || distance < camera_reach || recovered {
                distance
            } else {
                camera_reach + (distance - camera_reach) * sample_ease(dt, 12.15)
            };
            let offset = desired_offset.normalize_or_zero() * camera_reach;
            if let Some((width, height)) = render_size {
                let enhanced = contact_active;
                if surface_enhanced != enhanced
                    || !low_surface.as_ref().is_some_and(|s| {
                        s.texture.width() as u32 == width && s.texture.height() as u32 == height
                    })
                {
                    let surface = if enhanced {
                        macroquad::texture::render_target_precise_depth(width, height)
                    } else {
                        render_target_ex(
                            width,
                            height,
                            RenderTargetParams {
                                sample_count: 1,
                                depth: true,
                            },
                        )
                    };
                    surface.texture.set_filter(FilterMode::Linear);
                    if let Some(depth) = &surface.render_pass.depth_texture {
                        depth.set_filter(FilterMode::Nearest);
                    }
                    surface_enhanced = enhanced;
                    low_surface = Some(surface);
                }
            } else {
                low_surface = None;
            }
            if frame_cinematic && let Some(light) = &mut lighting {
                light.track_detail(
                    &terrain,
                    &terrain_bounds,
                    vec2(tracker.x, tracker.z),
                    get_time(),
                );
            }
            let camera = Camera3D {
                position: target + offset,
                target,
                up: Vec3::Y,
                fovy: if sparring && !portrait {
                    sparring_fovy(orbit_radius, camera_reach, screen_height() < 640.)
                } else {
                    lens_fovy(
                        workshop,
                        portrait,
                        vista,
                        matched_camera
                            || (!portrait
                                && (counter.is_some()
                                    || company_preview
                                    || exchange_preview
                                    || works_preview
                                    || wild_preview
                                    || crossing_preview
                                    || vault_preview
                                    || waterfront
                                    || moonwater
                                    || (observatory && !windglass_duel)
                                    || trial)),
                    )
                },
                // Offscreen targets can have 16-bit depth. Use the same tighter
                // near plane on both tiers when the camera is far enough.
                z_near: if low_surface.is_some() && camera_reach >= 38. {
                    if economy { 6. } else { 10. }
                } else {
                    2.
                },
                z_far: 3750.,
                aspect: Some(screen_width() / screen_height().max(1.)),
                render_target: low_surface.clone(),
                ..Default::default()
            };
            if overlay.is_none()
                && !chat_blocks
                && !portrait
                && !ui::dialogue_active()
                && let Some(h) = own
                && let Some(v) = view
                && is_mouse_button_pressed(MouseButton::Left)
                && !(sparring && rehearsal::pointer_over_controls(cursor))
                && !ui::pointer_over_hud(
                    cursor,
                    inspected_actor.is_some(),
                    road_population.is_some(),
                    bots.is_some(),
                    session.as_ref().is_some_and(Session::online),
                )
            {
                let actor_at = |p: &world::Hero| shown.get(&p.id).copied().unwrap_or(p.at);
                let foe_at = |e: &world::Foe| shown_foes.get(&e.id).copied().unwrap_or(e.at);
                let label = actor_name_rects
                    .iter()
                    .rev()
                    .find(|(_, r)| r.contains(cursor))
                    .and_then(|(id, _)| {
                        v.heroes.iter().find(|p| {
                            p.id == *id
                                && foe_rendered(p.hp, actor_at(p).distance(tracker), economy)
                        })
                    });
                let enemy_label = foe_name_rects
                    .iter()
                    .rev()
                    .find(|(_, r)| r.contains(cursor))
                    .and_then(|(id, _)| {
                        v.foes.iter().find(|e| {
                            e.id == *id && foe_rendered(e.hp, e.at.distance(tracker), economy)
                        })
                    });
                let own_body = || {
                    v.heroes
                        .iter()
                        .filter(|p| {
                            p.id != h.id
                                && foe_rendered(p.hp, actor_at(p).distance(tracker), economy)
                        })
                        .filter_map(|p| Some((p, body_hit(&camera, actor_at(p), 48., cursor)?)))
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                };
                let enemy_body = || {
                    v.foes
                        .iter()
                        .filter(|e| foe_rendered(e.hp, e.at.distance(tracker), economy))
                        .filter_map(|e| {
                            Some((e, body_hit(&camera, foe_at(e), foe_crown(e), cursor)?))
                        })
                        .min_by(|a, b| a.1.total_cmp(&b.1))
                };
                let (other, enemy) = if label.is_none() && enemy_label.is_none() {
                    (own_body(), enemy_body())
                } else {
                    (None, None)
                };
                if let Some(p) = label.or_else(|| {
                    other
                        .filter(|(_, d)| enemy.as_ref().is_none_or(|(_, e)| d <= e))
                        .map(|(p, _)| p)
                }) {
                    chapter_guiding = false;
                    move_goal = None;
                    inspected_actor = Some(p.id);
                    lock_target = bots.is_some().then_some(p.id as usize);
                } else if let Some(foe) = enemy_label.or_else(|| enemy.map(|(e, _)| e)) {
                    chapter_guiding = false;
                    move_goal = None;
                    inspected_actor = None;
                    lock_target = Some(foe.id);
                } else if let Some(route) = ground_target(&camera, cursor.x, cursor.y)
                    .and_then(|goal| navigation::plan(h.at, goal))
                    .filter(|path| !path.is_empty())
                {
                    chapter_guiding = false;
                    inspected_actor = None;
                    waypoints = route;
                    move_goal = waypoints.last().copied();
                    waypoint = 0;
                    blocked = 0.;
                    previous_at = None;
                    rerouted = false;
                }
            }
            actor_name_rects.clear();
            foe_name_rects.clear();
            let scene_clear = if workshop {
                art::lighting::DUSK_CLEAR
            } else {
                art::SKY
            };
            if let Some(surface) = &low_surface {
                // The sky is a single background draw in the same target as
                // the scene, at the selected render scale and before depth.
                let overlay_camera = Camera2D {
                    render_target: Some(surface.clone()),
                    ..Camera2D::from_display_rect(Rect::new(
                        0.,
                        0.,
                        screen_width(),
                        screen_height(),
                    ))
                };
                set_camera(&overlay_camera);
                clear_background(scene_clear);
                if let Some(light) = &lighting {
                    light.draw_sky(&camera, economy, workshop);
                }
                set_camera(&camera);
            } else {
                clear_background(scene_clear);
                if let Some(light) = &lighting {
                    light.draw_sky(&camera, economy, workshop);
                }
                set_camera(&camera);
            }
            let ward_raised = own.is_some_and(|h| {
                matches!(
                    h.vault,
                    vault::Vault::Trial | vault::Vault::Claim | vault::Vault::Complete
                )
            });
            ward_light +=
                (f32::from(u8::from(ward_raised)) - ward_light) * (dt * 2.9).clamp(0., 1.);
            if let Some(light) = &lighting {
                light.vault_ward(ward_light);
                light.actor_shadows(nearby_shadow_positions(view, tracker, &shown, &shown_foes));
                light.local_actor_rig(aligned_shadow(
                    player_shadow,
                    own.filter(|h| h.hp > 0)
                        .map(|h| shown.get(&h.id).copied().unwrap_or(h.at)),
                ));
                light.chapter_lamp(art::oath_lamp::WICK, warm_lantern);
                light.scene(
                    camera.position,
                    display.fog.factor(),
                    economy,
                    shade_test,
                    workshop,
                );
            }
            let frustum = visibility::Frustum::from_clip(camera.matrix());
            for (mesh, bounds) in terrain.iter().zip(&terrain_bounds) {
                if frustum.includes(*bounds) {
                    visible_static += 1;
                    static_triangles += mesh.indices.len() / 3;
                    draw_mesh(mesh);
                }
            }
            chapter_lamp.draw(tracker, earned_lantern);
            if !portrait {
                shrine_wind.draw(
                    tracker,
                    economy,
                    display.quiet_effects || own.is_some_and(|h| h.threatened),
                );
            }
            art::courier_flock(tracker, economy, own.map(|h| h.post).unwrap_or_default());
            if let Some(view) = view {
                if reed_contract.is_none() {
                    art::reed_crossing(tracker, economy, view, &mut humans);
                }
                art::works::draw(&view.works, tracker, economy);
                art::company_board::draw(
                    tracker,
                    economy,
                    view.steward
                        .as_ref()
                        .filter(|s| s.ticks_left > 0)
                        .map(|s| s.company.as_str()),
                );
                art::exchange::draw(tracker, economy, view.trade.as_ref().and_then(|t| t.offer));
                potter.draw(&view.works, tracker);
            }
            use art::humans::{Kind, Pose};
            let (lin_effect, lin_subtick) = lin_dialogue.pose();
            let lin_facing = own
                .filter(|_| lin_effect.is_some())
                .map_or(Point::new(0., 1.), |h| {
                    let dx = h.at.x - ELDER.x;
                    let dz = h.at.z - ELDER.z;
                    if dx.hypot(dz) <= 2. {
                        return Point::new(0., 1.);
                    }
                    let ticks = lin_dialogue.remaining / world::TICK;
                    let smoothstep = |value: f32| {
                        let t = value.clamp(0., 1.);
                        t * t * (3. - 2. * t)
                    };
                    let turn = smoothstep((26. - ticks) / 6.) * smoothstep(ticks / 5.);
                    let yaw = dx.atan2(dz) * turn * 0.57;
                    Point::new(yaw.sin(), yaw.cos())
                });
            humans.draw(
                Kind::Elder,
                Pose {
                    at: ELDER,
                    facing: lin_facing,
                    scale: 1.04,
                    phase: 0.,
                    action_subtick: lin_subtick,
                    locomotion: None,
                    effect: lin_effect,
                },
            );
            for (kind, at, facing, phase) in [
                (
                    Kind::Clerk,
                    Point::new(577., 651.),
                    Point::new(-0.53, 0.85),
                    0.7,
                ),
                (Kind::Postmaster, post::MEI, Point::new(-0.32, -1.), 1.6),
                (Kind::Innkeeper, post::REN, Point::new(0.62, 1.), 3.4),
            ] {
                if tracker.distance(at) < 340. {
                    let scale = if matches!(kind, Kind::Clerk) {
                        1.02
                    } else {
                        0.95
                    };
                    humans.draw(
                        kind,
                        Pose {
                            at,
                            facing,
                            scale,
                            phase,
                            action_subtick: 0.,
                            locomotion: None,
                            effect: None,
                        },
                    );
                }
            }
            if tracker.distance(world::TRADER) < 540. {
                humans.draw(
                    Kind::Merchant,
                    Pose {
                        at: world::TRADER,
                        facing: Point::new(-1., 0.35),
                        scale: 0.94,
                        phase: 0.,
                        action_subtick: 0.,
                        locomotion: None,
                        effect: None,
                    },
                );
            }
            if !sparring && tracker.distance(post::MEI) < 310. {
                let porter = post::porter_at(get_time() as f32 + 1.3);
                humans.draw(
                    Kind::Worker,
                    Pose {
                        at: porter.at,
                        facing: porter.facing,
                        scale: 0.96,
                        phase: 2.4,
                        action_subtick: 0.,
                        locomotion: Some(art::motion::WalkMotion {
                            cycle: (porter.walked / art::motion::STRIDE_DISTANCE).fract(),
                            run_cycle: (porter.walked / 74.).fract(),
                            blend: porter.pace,
                            braking: 0.,
                            ..Default::default()
                        }),
                        effect: None,
                    },
                );
            }
            if tracker.distance(vault::KEEPER) < 360. {
                let aim = own
                    .filter(|h| h.at.distance(vault::KEEPER) <= 67.)
                    .map_or(-0.14, |h| {
                        (h.at.x - vault::KEEPER.x).atan2(h.at.z - vault::KEEPER.z)
                    });
                tender_yaw += short_turn(tender_yaw, aim) * (4.4 * dt).clamp(0., 1.);
                let (effect, action_subtick) = tender_dialogue.pose();
                humans.draw(
                    Kind::VaultTender,
                    Pose {
                        at: vault::KEEPER,
                        facing: Point::new(tender_yaw.sin(), tender_yaw.cos()),
                        scale: 1.0,
                        phase: 0.,
                        action_subtick,
                        locomotion: None,
                        effect,
                    },
                );
            }
            if tracker.distance(expedition::KEEPER) < 500. {
                humans.draw(
                    Kind::Keeper,
                    Pose {
                        at: expedition::KEEPER,
                        facing: Point::new(-0.6, -0.8),
                        scale: 1.0,
                        phase: 0.,
                        action_subtick: 0.,
                        locomotion: None,
                        effect: None,
                    },
                );
            }
            if !sparring && tracker.distance(city::STEWARD) < 380. {
                humans.draw(
                    Kind::Steward,
                    Pose {
                        at: city::STEWARD,
                        facing: Point::new(-0.6, -0.8),
                        scale: 1.04,
                        phase: 1.6,
                        action_subtick: 0.,
                        locomotion: None,
                        effect: None,
                    },
                );
            }
            if !sparring && !economy && tracker.distance(city::DOCK) < 310. {
                for at in [Point::new(1019., 1049.), Point::new(1148., 1035.)] {
                    humans.draw(
                        Kind::Worker,
                        Pose {
                            at,
                            facing: Point::new(0.68, 0.3),
                            scale: 0.93,
                            phase: 0.,
                            action_subtick: 0.,
                            locomotion: None,
                            effect: None,
                        },
                    );
                }
            }
            // Market extras are presentation-only and do not consume network slots.
            for (kind, at, dir) in [
                (Kind::Worker, Point::new(686., 795.), Point::new(0.12, -1.)),
                (
                    Kind::Merchant,
                    Point::new(518., 800.),
                    Point::new(-0.16, -1.),
                ),
                (
                    Kind::Innkeeper,
                    Point::new(373., 795.),
                    Point::new(0.03, -1.),
                ),
            ]
            .into_iter()
            .take(if economy { 1 } else { 3 })
            {
                if tracker.distance(at) < 320. {
                    humans.draw(
                        kind,
                        Pose {
                            at,
                            facing: dir,
                            scale: 0.90,
                            phase: 0.,
                            action_subtick: 0.,
                            locomotion: None,
                            effect: None,
                        },
                    );
                }
            }
            fight_fx.quiet = quiet_fx_override || display.quiet_effects;
            fight_fx.begin(dt, own.map(|h| h.id), view.map_or(0, |v| v.heroes.len()));
            let auto_focus = own.and_then(|h| h.auto_focus);
            let ground_focus = view.and_then(|v| {
                let target = lock_target.or(auto_focus)?;
                let foe = v.foes.iter().find(|e| {
                    e.id == target && foe_rendered(e.hp, e.at.distance(tracker), economy)
                })?;
                Some((
                    shown_foes.get(&foe.id).copied().unwrap_or(foe.at),
                    foe.boss || foe.wild || foe.vault || foe.expedition || foe.kiln_guardian(),
                    lock_target.is_none(),
                ))
            });
            let visible_route = move_goal.filter(|p| p.distance(tracker) < 480.);
            let next_leg = move_goal.and_then(|goal| {
                let at = *waypoints.get(waypoint)?;
                let to = *waypoints.get(waypoint + 1)?;
                (at.distance(goal) > 14. && at.distance(tracker) < 175.).then_some((at, to))
            });
            fight_fx.guide(
                visible_route,
                next_leg,
                ground_focus,
                (get_time() % 90.) as f32,
                economy,
            );
            if let Some(v) = view {
                for e in &v.foes {
                    if e.hp == 0 && e.at.distance(tracker) < 390. {
                        if e.vault {
                            if keeper_fall.is_some_and(|(at, _, _)| at != e.at) {
                                keeper_fall = None;
                            }
                            if e.hit > 0 && keeper_fall.is_none() {
                                let facing = Point::new(tracker.x - e.at.x, tracker.z - e.at.z);
                                keeper_fall = Some((e.at, facing, 0.));
                            }
                            if let Some((at, facing, age)) = &mut keeper_fall {
                                *age += dt;
                                // Keep the defeated figure grounded; don't swap
                                // back to the old humanoid on the lethal frame.
                                if *age < 1.60
                                    || (own.is_some_and(|h| h.vault == vault::Vault::Claim)
                                        && tracker.distance(*at) < 145.)
                                {
                                    keeper_rig.draw_fallen(
                                        *at,
                                        *facing,
                                        if fight_fx.quiet { 0.94 } else { *age },
                                    );
                                }
                            }
                            fight_fx.vault_defeat(e, economy);
                        } else {
                            fight_fx.fallen(e, tracker, &mut humans, economy);
                        }
                    }
                    if foe_rendered(e.hp, e.at.distance(tracker), economy)
                        && (!e.kiln_guardian() || own.is_some_and(|h| h.kiln.fighting()))
                    {
                        let at = shown_foes.get(&e.id).copied().unwrap_or(e.at);
                        let tracked =
                            Vec2::new(tracker.x - at.x, tracker.z - at.z).normalize_or_zero();
                        let dir = e
                            .telegraph
                            .and_then(|mark| mark.wind_lane())
                            .map_or(tracked, |(d, _)| vec2(d.x, d.z));
                        if e.wild {
                            stag.draw(
                                at,
                                Point::new(dir.x, dir.y),
                                e.telegraph,
                                e.hit,
                                e.wild_engaged,
                                e.storm_opening_ticks(),
                            );
                            fight_fx.hit(at, true, e.hit, e.last_hit, economy);
                            continue;
                        }
                        if e.vault {
                            keeper_fall = None;
                            keeper_rig.draw(
                                at,
                                Point::new(dir.x, dir.y),
                                e.telegraph,
                                e.hit,
                                foe_walk.get(&e.id).copied(),
                                e.vault_recovery_ticks(),
                                e.vault_opening_ticks(),
                                e.vault_last_attack(),
                            );
                            fight_fx.hit(at, true, e.hit, e.last_hit, economy);
                            continue;
                        }
                        let practice_rival = sparring && e.id == city::SPAR_FOE_ID;
                        let cadence = fight_fx.raider_phase(e, at, dir);
                        humans.draw(
                            if practice_rival {
                                Kind::SparringRival(rehearsal::rival_school(
                                    own.map_or(School::JadeBlade, |h| h.school),
                                ))
                            } else if e.expedition || e.kiln_guardian() {
                                Kind::Sentinel {
                                    warning: e.telegraph,
                                    cinder: e.kiln_guardian(),
                                }
                            } else if e.boss {
                                Kind::IronWarden {
                                    warning: e.telegraph,
                                    id: e.id,
                                }
                            } else {
                                Kind::Raider {
                                    role: e.raider_role(),
                                    warning: e.telegraph,
                                    recovery: e.raider_recovery(),
                                }
                            },
                            Pose {
                                at,
                                facing: Point::new(cadence.facing.x, cadence.facing.y),
                                scale: if e.expedition || e.kiln_guardian() {
                                    1.22
                                } else if e.boss {
                                    1.35
                                } else {
                                    1.
                                },
                                phase: e.id as f32 * 0.23,
                                action_subtick: cadence.subtick,
                                locomotion: foe_walk.get(&e.id).copied(),
                                effect: if practice_rival {
                                    e.telegraph
                                        .map(|t| {
                                            if t.ticks > 3 {
                                                (world::Effect::Guard, t.ticks.min(8))
                                            } else {
                                                (world::Effect::Strike, t.ticks + 3)
                                            }
                                        })
                                        .or_else(|| {
                                            (e.hit > 0).then_some((world::Effect::Hurt, e.hit))
                                        })
                                } else if (e.boss || e.expedition || e.vault)
                                    && e.telegraph.is_some()
                                {
                                    e.telegraph.map(|t| {
                                        (
                                            world::Effect::Strike,
                                            ((t.ticks as u16 * 8) / t.initial.max(1) as u16) as u8,
                                        )
                                    })
                                } else {
                                    (e.hit > 0).then_some((world::Effect::Hurt, e.hit))
                                },
                            },
                        );
                        fight_fx.foe(e, at, economy, humans.reed_sockets());
                    }
                }
                for h in &v.heroes {
                    if bots.is_some() && h.hp == 0 {
                        continue;
                    }
                    let at = shown.get(&h.id).copied().unwrap_or(h.at);
                    if h.id != v.own
                        && (bots.is_some() || road_population.is_some())
                        && !frustum.includes(visibility::Bounds::traveler(at.x, at.z))
                    {
                        continue;
                    }
                    if at.distance(tracker) < if economy { 390. } else { 550. } {
                        let motion = hero_walk.get(&h.id);
                        let appearance = if h.id == v.own {
                            display.style(h.school).appearance(h.gear)
                        } else if bots.is_some() || road_population.is_some() {
                            // Visible AI variety, not secretly equipped stats.
                            let gear = lantern_vale::gear::Gear::ALL;
                            gear[(h.id as usize / 3 + h.id as usize % 3 * 2) % gear.len()]
                        } else {
                            h.gear
                        };
                        humans.draw_person(
                            appearance,
                            h.ward_pendant,
                            h.post == post::Post::Carry,
                            Kind::Wayfarer(h.school, h.combo),
                            Pose {
                                at,
                                facing: motion.map_or(h.facing, |m| m.motion.facing()),
                                scale: 1.,
                                phase: (h.id % 19) as f32 * 0.17,
                                action_subtick: motion.map_or(0., |m| m.action.elapsed),
                                locomotion: motion.map(|m| m.motion.stride),
                                effect: h
                                    .effect
                                    .filter(|_| h.effect_ticks > 0)
                                    .map(|effect| (effect, h.effect_ticks)),
                            },
                        );
                        if own.is_some_and(|local| local.id == h.id) {
                            player_shadow = humans.shadow_rig().map(|rig| (at, rig));
                        }
                        fight_fx.player(h, at, economy, humans.stroke());
                        if h.companion_active {
                            let pet = fox_followers
                                .entry(h.id)
                                .or_insert_with(|| FoxFollow::new(at, h.facing));
                            let (pounce, guard, ward) = if let Some(beat) = h.fox_move {
                                let age = pet.fight(at, h.facing, beat, dt);
                                match beat.kind {
                                    FoxMove::Pounce => (Some(age), None, None),
                                    FoxMove::Guard => (None, Some(age), None),
                                    FoxMove::Ward => (None, None, Some(age)),
                                }
                            } else {
                                pet.update(at, h.facing, dt);
                                (None, None, None)
                            };
                            fox_mesh.draw_combat(
                                pet.at,
                                pet.facing,
                                pet.stride,
                                pet.moving.clamp(0., 1.),
                                h.companion_assist_ticks as f32 / FOX_ASSIST_TICKS as f32,
                                pounce,
                                guard,
                                ward,
                                h.companion_level(),
                            );
                        }
                    }
                }
            } else {
                humans.draw(
                    Kind::Wayfarer(School::ALL[menu.school], 0),
                    Pose {
                        at: world::SPAWN,
                        facing: Point::new(0., -1.),
                        scale: 1.,
                        phase: 0.,
                        action_subtick: 0.,
                        locomotion: None,
                        effect: None,
                    },
                );
            }
            if fight_fx.draw() {
                if let Some(light) = &lighting {
                    light.scene(
                        camera.position,
                        display.fog.factor(),
                        economy,
                        shade_test,
                        workshop,
                    );
                } else {
                    gl_use_default_material();
                }
            }
            if workshop && bowls.draw(tracker, camera.position, economy, fight_fx.quiet) {
                if let Some(light) = &lighting {
                    light.scene(
                        camera.position,
                        display.fog.factor(),
                        economy,
                        shade_test,
                        workshop,
                    );
                } else {
                    gl_use_default_material();
                }
            }
            warden_fx.draw(view, tracker, economy, fight_fx.quiet);
            windglass_fx.draw(view, tracker, camera.position, economy, fight_fx.quiet);
            if let Some(v) = view {
                for e in &v.foes {
                    if let Some(mark) = e.telegraph
                        && !e.boss
                        && e.hp > 0
                        && mark.at.distance(tracker) < 550.
                    {
                        if !windglass_fx.warning(mark, economy, fight_fx.quiet) {
                            art::combat_ring(mark, economy);
                        }
                    }
                }
            }
            gl_use_default_material();
            set_default_camera();
            if let Some(surface) = &low_surface {
                if low_detail_active && let Some(filter) = &low_resolve {
                    filter.begin(surface);
                } else if (smooth_size.is_some() || contact_active || cinema_size.is_some())
                    && let Some(filter) = &edge_resolve
                {
                    filter.begin(
                        surface,
                        &camera,
                        smooth_size.is_some(),
                        cinema_size.is_some(),
                        contact_active,
                        contact_mask,
                    );
                }
                draw_texture_ex(
                    &surface.texture,
                    0.,
                    0.,
                    WHITE,
                    DrawTextureParams {
                        dest_size: Some(vec2(screen_width(), screen_height())),
                        flip_y: true,
                        ..Default::default()
                    },
                );
                gl_use_default_material();
            }
            let portrait_subject = own.zip(view).and_then(|(h, v)| {
                (portrait
                    && !matched_camera
                    && overlay.is_none()
                    && !chat_blocks
                    && !ui::dialogue_active()
                    && !v
                        .foes
                        .iter()
                        .any(|f| f.hp > 0 && f.at.distance(h.at) < 170.))
                .then_some(h)
            });
            if let Some(h) = portrait_subject {
                match ui::portrait_panel(h, portrait_distance < 39., display.style(h.school)) {
                    ui::PortraitAction::None => {}
                    ui::PortraitAction::Outfit => portrait_distance = OUTFIT_DISTANCE,
                    ui::PortraitAction::Face => portrait_distance = FACE_DISTANCE,
                    ui::PortraitAction::Style(style) => {
                        display.set_style(h.school, style);
                    }
                    ui::PortraitAction::Close => {
                        portrait = false;
                        angle = normal_angle;
                        camera_reach = 0.;
                    }
                }
            }
            if let (Some(h), Some(v)) = (own, view)
                && portrait_subject.is_none()
            {
                let plate_range: f32 = if screen_width() < 640. { 135. } else { 290. };
                let primary_scene = adventure
                    && h.quest == world::Quest::Unstarted
                    && h.at.distance(ELDER) < 76.
                    && !h.threatened;
                ui::works_labels(h, &v.works, &camera);
                if h.at.distance(trade::EXCHANGE) < (if primary_scene { 58. } else { 170. })
                    && let Some(p) = art::project(&camera, art::pos(Point::new(629., 645.), 57.))
                    && p.x > 75.
                    && p.x < screen_width() - 75.
                    && p.y > screen_height() * 0.18
                    && p.y < screen_height() * 0.73
                {
                    label(
                        p,
                        if v.trade.is_some() {
                            "Jade Pass Exchange   [O]"
                        } else {
                            "Jade Pass Exchange"
                        },
                        art::GOLD,
                    );
                }
                if h.at.distance(guild::BOARD) < (if primary_scene { 40. } else { 115. })
                    && let Some(p) = art::project(&camera, art::pos(guild::BOARD, 56.))
                    && p.y < screen_height() * 0.75
                {
                    let p = vec2(p.x, p.y.max(screen_height() * 0.147));
                    label(
                        p,
                        if v.guild.is_some() {
                            "Company board   [F7]"
                        } else {
                            "Company board"
                        },
                        art::GOLD,
                    );
                    if let Some(s) = v.steward.as_ref().filter(|s| s.ticks_left > 0) {
                        label(
                            p + vec2(0., 17.),
                            &format!("{}   ·   {} silver tonics", s.company, v.tonic_price()),
                            art::MINT,
                        );
                    }
                }
                let crew = match v.road_event.phase {
                    RoadPhase::Ready | RoadPhase::Hauling => [
                        (road_event::WEST_DEPOT, "Relief crew"),
                        (road_event::EAST_DEPOT, "Supply depot"),
                    ],
                    RoadPhase::Restored => [
                        (road_event::WEST_SKIFF, "West ferry crew"),
                        (road_event::EAST_SKIFF, "East ferry crew"),
                    ],
                    RoadPhase::Shortage => [
                        (road_event::WEST_DEPOT, "Relief post"),
                        (road_event::EAST_DEPOT, "Recovery crew"),
                    ],
                };
                for (at, name) in crew {
                    let speaker = art::crossing_crew(at);
                    if !reed_patrol
                        && !h.threatened
                        && h.at.distance(at) < plate_range.min(124.)
                        && let Some(p) = art::project(&camera, art::pos(speaker, 49.))
                    {
                        label(p, name, art::MINT);
                    }
                }
                for (at, name) in [
                    (post::MEI, "Mei · Kingfisher Post"),
                    (post::REN, "Keeper Ren"),
                ] {
                    if h.at.distance(at) < plate_range.min(if primary_scene { 55. } else { 170. })
                        && let Some(p) = art::project(&camera, art::pos(at, 48.))
                    {
                        label(p, name, art::GOLD);
                    }
                }
                if v.waygates {
                    for site in lantern_vale::kiln::SITES {
                        let at = site.at();
                        if (h.kiln.active() || site == lantern_vale::kiln::Site::Ledger)
                            && h.at.distance(at) < 98.
                            && let Some(p) =
                                art::project(&camera, art::pos(Point::new(at.x, at.z - 19.), 28.))
                        {
                            label(p, site.action(), art::GOLD);
                        }
                    }
                    for site in survey::SITES {
                        if (h.survey.site() == Some(site)
                            || site == survey::Site::Desk
                            || h.survey == survey::Survey::Well && site == survey::Site::Crown)
                            && h.at.distance(site.at()) < 110.
                            && let Some(p) = art::project(&camera, art::pos(site.at(), 39.))
                        {
                            label(p, site.name(), art::GOLD);
                        }
                    }
                    for gate in &waygate::GATES {
                        if h.at.distance(gate.at) < 108.
                            && let Some(p) = art::project(&camera, art::pos(gate.at, 76.))
                        {
                            label(
                                p,
                                "Waygate",
                                if gate.unlocked(h) {
                                    art::MINT
                                } else {
                                    art::GOLD
                                },
                            );
                        }
                    }
                }
                if h.at.distance(vault::KEEPER) < plate_range
                    && let Some(p) = art::project(&camera, art::pos(vault::KEEPER, 48.))
                {
                    label(p, "Vault Tender", art::GOLD);
                }
                if h.vault == vault::Vault::Ward
                    && h.at.distance(vault::LEVER) < 135.
                    && let Some(p) = art::project(&camera, art::pos(vault::LEVER, 24.))
                {
                    label(p, "Bronze ward", art::MINT);
                }
                if !sparring
                    && h.at.distance(city::STEWARD) < plate_range
                    && let Some(p) = art::project(&camera, art::pos(city::STEWARD, 48.))
                {
                    label(p, "Harbormaster Lian", art::GOLD);
                }
                if h.quay == city::Quay::Inspect
                    && h.at.distance(city::DOCK) < 140.
                    && let Some(p) = art::project(&camera, art::pos(city::DOCK, 15.))
                {
                    label(p, "Mooring ledger", art::MINT);
                }
                if h.at.distance(expedition::KEEPER) < plate_range
                    && let Some(p) = art::project(&camera, art::pos(expedition::KEEPER, 48.))
                {
                    label(p, "Archivist Suyin", art::GOLD);
                }
                if h.at.distance(expedition::BEACON) < 160.
                    && matches!(h.expedition, expedition::Expedition::Attune)
                    && let Some(p) = art::project(&camera, art::pos(expedition::BEACON, 26.))
                {
                    label(p, "Windglass Beacon", art::MINT);
                }
                if h.at.distance(world::TRADER)
                    < plate_range.min(if primary_scene { 68. } else { plate_range })
                    && let Some(p) = art::project(&camera, art::pos(world::TRADER, 49.))
                {
                    label(p, "Merchant Wen", art::GOLD);
                }

                if h.at.distance(ELDER) < plate_range
                    && let Some(p) = art::project(&camera, art::pos(ELDER, 54.))
                {
                    label(
                        p,
                        if primary_scene {
                            "Elder Lin · Chapter I"
                        } else {
                            "Elder Lin"
                        },
                        art::GOLD,
                    );
                }
                let focus_foe = lock_target.or(h.auto_focus);
                let aimed_foe = focus_foe.and_then(|id| v.foes.iter().find(|f| f.id == id));
                let boss_header = v
                    .foes
                    .iter()
                    .filter(|e| {
                        (e.boss
                            || e.expedition
                            || e.vault
                            || e.wild
                            || e.kiln_guardian() && h.kiln.fighting())
                            && e.hp > 0
                            && e.at.distance(h.at) < 250.
                    })
                    .min_by(|a, b| a.at.distance(h.at).total_cmp(&b.at.distance(h.at)));
                let reed_header = if boss_header.is_none() && !sparring && !portrait {
                    reed_target.or_else(|| {
                        h.riposte.and_then(|r| {
                            v.foes
                                .iter()
                                .find(|e| e.id == r.foe && e.hp > 0 && e.at.distance(h.at) < 135.)
                        })
                    })
                } else {
                    None
                };
                let nearest_warning = v
                    .foes
                    .iter()
                    .filter(|e| {
                        e.hp > 0
                            && e.raider_role().is_some()
                            && e.telegraph.is_some()
                            && h.at.distance(e.at) < 113.
                    })
                    .min_by(|a, b| {
                        h.at.distance(a.at)
                            .total_cmp(&h.at.distance(b.at))
                            .then(a.id.cmp(&b.id))
                    })
                    .filter(|e| Some(e.id) != reed_header.map(|f| f.id))
                    .map(|e| e.id);
                let mut occupied = Vec::with_capacity(v.foes.len() + v.heroes.len());
                let mut visible_foes = v
                    .foes
                    .iter()
                    .filter_map(|e| {
                        if !foe_rendered(e.hp, e.at.distance(tracker), economy)
                            || e.kiln_guardian() && !h.kiln.fighting()
                        {
                            return None;
                        }
                        let at = shown_foes.get(&e.id).copied().unwrap_or(e.at);
                        let height = foe_crown(e);
                        let crown = art::project(&camera, art::pos(at, height));
                        let viewport = vec2(screen_width(), screen_height());
                        let on_screen = |q: Vec2| {
                            (0. ..=viewport.x).contains(&q.x) && (0. ..=viewport.y).contains(&q.y)
                        };
                        // Reserve edge room if the model is still visible even though its crown
                        // projects just outside the viewport.
                        if let Some(p) = crown.filter(|q| on_screen(*q)) {
                            Some((e, p))
                        } else {
                            let torso = art::project(&camera, art::pos(at, height * 0.5))
                                .filter(|q| on_screen(*q))?;
                            Some((e, crown.unwrap_or(torso - vec2(0., 12.))))
                        }
                    })
                    .collect::<Vec<_>>();
                visible_foes.sort_by(|(a, pa), (b, pb)| {
                    (Some(b.id) == focus_foe)
                        .cmp(&(Some(a.id) == focus_foe))
                        .then(pa.y.total_cmp(&pb.y))
                        .then(a.id.cmp(&b.id))
                });
                for (e, p) in visible_foes {
                    let foil = bond_trial
                        && session.as_ref().is_some_and(|s| match s {
                            Session::Solo { world, .. } => world
                                .bond_trial()
                                .is_some_and(|run| run.lane_foil == Some(e.id)),
                            _ => false,
                        });
                    let local_label = if foil {
                        "Lane foil".into()
                    } else if sparring && e.id == city::SPAR_FOE_ID {
                        format!("{} rival", rehearsal::rival_school(h.school).name())
                    } else if let Some(role) = e.raider_role() {
                        format!("Reed {}", role.name())
                    } else {
                        e.name().into()
                    };
                    let selected = Some(e.id) == focus_foe;
                    let marked = h
                        .fox_mark
                        .is_some_and(|mark| mark.foe == e.id && mark.ticks > 0);
                    let readable = selected
                        || marked
                        || e.boss
                        || e.vault
                        || e.wild
                        || h.at.distance(e.at) < 120.;
                    let already_in_header = boss_header.is_some_and(|f| f.id == e.id)
                        || reed_header.is_some_and(|f| f.id == e.id);
                    let plate = monster_plate(
                        p,
                        &local_label,
                        e,
                        marked,
                        selected && !already_in_header,
                        readable && !already_in_header,
                        &mut occupied,
                    );
                    foe_name_rects.push((e.id, plate));
                    if readable && e.hit > 0 && e.last_hit > 0 {
                        let reed = e.raider_role().is_some();
                        let size = if reed {
                            (screen_height() * 0.022).clamp(12., 20.)
                        } else {
                            22.
                        };
                        let lift = if reed { 10. } else { 20. };
                        let x = p.x + size * 0.8;
                        let y = p.y - lift - (5 - e.hit.min(5)) as f32 * 3.;
                        let damage = format!("−{}", e.last_hit);
                        text_at(
                            &damage,
                            x + 1.,
                            y + 1.,
                            size,
                            Color::new(0.05, 0.04, 0.03, 0.9),
                        );
                        text_at(&damage, x, y, size, art::GOLD);
                    }
                    if !(workshop && e.boss) && !e.expedition {
                        if !sparring
                            && nearest_warning == Some(e.id)
                            && let Some(role) = e.raider_role()
                            && let Some(mark) = e.telegraph
                        {
                            let timing = mark.ticks as f32 * world::TICK;
                            let advice = if e.sapper_interruptible(h.at) {
                                "J  Interrupt"
                            } else {
                                role.hint()
                            };
                            label(
                                p + vec2(0., 27.),
                                &format!("{advice}  ·  {timing:.1}s"),
                                art::GOLD,
                            );
                        }
                    }
                }
                draw_actor_names(
                    v,
                    &shown,
                    &camera,
                    lock_target
                        .filter(|_| bots.is_some())
                        .or(inspected_actor.map(|id| id as usize)),
                    &mut actor_name_rects,
                    &mut occupied,
                    tracker,
                    economy,
                );
                if let Some(id) = inspected_actor {
                    if let Some(peer) = v.heroes.iter().find(|p| p.id == id) {
                        if overlay.is_none() && ui::inspect_actor_card(peer, !chat_blocks) {
                            inspected_actor = None;
                        }
                    } else {
                        inspected_actor = None;
                    }
                }
                if let Some(foe) = boss_header {
                    ui::encounter(foe, h);
                } else if let Some(foe) = reed_header {
                    ui::reed_encounter(foe, h, Some(foe.id) == focus_foe);
                }
                if sparring
                    && overlay.is_none()
                    && let Some(Session::Solo { world, .. }) = &session
                    && let Some(status) = world.sparring_status()
                {
                    match rehearsal::draw(
                        h,
                        v.foes.iter().find(|f| f.id == city::SPAR_FOE_ID),
                        status,
                        !chat_blocks,
                    ) {
                        Some(rehearsal::Change::Exit) => return_to_classes = true,
                        choice => spar_change = choice,
                    }
                }
                if reed_contract.is_some()
                    && overlay.is_none()
                    && let Some(Session::Solo { world, .. }) = &session
                    && let Some(status) = world.reed_contract_status()
                {
                    contract_change = contracts::draw(status, !chat_blocks);
                }
                ui::invite_status(session.as_ref().is_some_and(Session::is_invited));
                let court = match &session {
                    Some(Session::Solo { world, .. }) if bots.is_some() => {
                        world.bot_court_status(h.id)
                    }
                    _ => None,
                };
                let opponent = v
                    .heroes
                    .iter()
                    .find(|p| p.id != h.id && Some(p.id as usize) == lock_target);
                let outcome = if let Some(status) = court {
                    ui::bot_court_hud(h, opponent, v, &status, overlay.is_none() && !chat_blocks)
                } else if sparring {
                    ui::class_trial_hud(h, aimed_foe, overlay.is_none() && !chat_blocks)
                } else {
                    ui::hud(
                        h,
                        v,
                        session.as_ref().is_some_and(Session::online),
                        display,
                        render_size.map(|(w, _)| {
                            (w as f32 / screen_width().max(1.) * 100.).round() as u32
                        }),
                        overlay.is_none() && !chat_blocks,
                        get_time() < trade_success_until,
                        if let Some(run) = session.as_ref().and_then(|s| match s {
                            Session::Solo { world, .. } => world.bond_trial(),
                            _ => None,
                        }) {
                            ui::Practice::BondTrial(run)
                        } else if sparring {
                            ui::Practice::Sparring
                        } else if reed_contract.is_some() {
                            ui::Practice::ReedContract
                        } else if reed_patrol {
                            ui::Practice::RaiderPatrol
                        } else if wild_preview {
                            ui::Practice::StormRehearsal
                        } else if vault_preview {
                            ui::Practice::VaultRehearsal
                        } else if trial {
                            ui::Practice::Warden
                        } else if adventure && h.quest != world::Quest::Complete {
                            ui::Practice::GuideChapter
                        } else {
                            ui::Practice::None
                        },
                        chapter_guiding,
                        auto_combat,
                        can_choose_activity,
                        aimed_foe,
                    )
                };
                if let Some(population) = road_population
                    && overlay.is_none()
                    && !chat_blocks
                    && !ui::dialogue_active()
                    && (!h.threatened || road_company.is_some())
                {
                    if let Some(at) =
                        ui::living_road_badge(population, v, h, !ui::dialogue_active())
                    {
                        let nearest_free = [
                            Point::new(at.x - 17., at.z),
                            Point::new(at.x, at.z + 17.),
                            Point::new(at.x + 17., at.z),
                            Point::new(at.x, at.z - 17.),
                            at,
                        ];
                        if let Some(route) = nearest_free
                            .into_iter()
                            .find_map(|goal| navigation::plan(h.at, goal))
                        {
                            waypoints = route;
                            move_goal = waypoints.last().copied();
                            waypoint = 0;
                            blocked = 0.;
                            previous_at = None;
                            rerouted = false;
                            chapter_guiding = false;
                        }
                    }
                }
                if outcome.toggle_auto && !in_silk && overlay.is_none() && !chat_blocks {
                    auto_combat = !auto_combat;
                }
                queued_action |= outcome.action;
                if let Some(command) = outcome.companion {
                    queued_companion = Some(command);
                }
                match outcome.guide {
                    Some(ui::GuideAction::Stop) => {
                        move_goal = None;
                        chapter_guiding = false;
                    }
                    Some(ui::GuideAction::Route(goal)) => {
                        if let Some(route) = navigation::plan(h.at, goal) {
                            waypoints = route;
                            move_goal = waypoints.last().copied();
                            waypoint = 0;
                            blocked = 0.;
                            previous_at = None;
                            rerouted = false;
                            chapter_guiding = move_goal.is_some();
                        } else {
                            chapter_route_error_until = get_time() + 3.;
                        }
                    }
                    _ => {}
                }
                if get_time() < chapter_route_error_until && overlay.is_none() {
                    label(
                        vec2(screen_width() * 0.5, screen_height() * 0.76),
                        "No clear route from here. Open the atlas with M.",
                        art::GOLD,
                    );
                }
                if let Some(work) = outcome.work {
                    queued_work = Some((work, h.works.seq()));
                }
                queued_second_art |= outcome.second_art;
                if outcome.inspect && !portrait {
                    normal_angle = angle;
                    angle = h.facing.x.atan2(h.facing.z) + 0.18;
                    portrait = true;
                    portrait_distance = OUTFIT_DISTANCE;
                    portrait_radius = OUTFIT_DISTANCE;
                    camera_reach = 0.;
                    move_goal = None;
                }
                if let Some(o) = outcome.open {
                    if o == Overlay::Activities {
                        ui::dismiss_dialogue();
                    }
                    overlay = Some(o);
                    focus = 0;
                    move_goal = None;
                }
                if overlay.is_none() && !ui::dialogue_active() {
                    ui::social_panel(
                        v,
                        session.as_ref().is_some_and(Session::online),
                        chat_draft.as_deref(),
                    );
                }
            }
        }
        if let Some((name, since)) = gate_card {
            let elapsed = (get_time() - since) as f32;
            if elapsed >= 2.45 || own.is_none() || run.is_some() {
                gate_card = None;
            } else if overlay.is_none() {
                ui::waygate_arrival(name, elapsed);
            }
        }
        let is_ready = own.is_some();
        let trial_ready = (!trial && !windglass_duel)
            || view.is_some_and(|v| {
                v.foes.iter().any(|e| {
                    (if windglass_duel { e.expedition } else { e.boss }) && e.telegraph.is_some()
                })
            });
        let online = session.as_ref().is_some_and(Session::online);
        let mut begin = None;
        let mut start_class_trial = false;
        let mut switch_activity = None;
        if session.is_none() {
            let picked = ui::title(&mut menu, overlay.is_none());
            if let Some(o) = picked.overlay {
                overlay = Some(o);
                focus = 0;
            }
            start_class_trial = picked.class_trial;
            begin = picked.session;
            switch_activity = picked.activity;
        } else if let Some(error) = session.as_ref().and_then(Session::error) {
            ui::message("Could not join", error);
        } else if own.is_none() {
            ui::message("Joining the world", "Connecting to the dedicated server…");
        }
        let mut leave = return_to_classes;
        let mut return_from_activity = false;
        // Do not forward the click that opened Party to its Close or Invite buttons.
        if let Some(o) = overlay
            && (party_was_open || o != Overlay::Party)
            && (works_was_open || o != Overlay::Works)
            && (trade_was_open || o != Overlay::Trade)
            && (spoils_was_open || o != Overlay::Spoils)
            && (company_was_open || o != Overlay::Company)
        {
            let count = match o {
                Overlay::Pause => 5,
                Overlay::Activities => {
                    if activity.is_some() {
                        4
                    } else {
                        3
                    }
                }
                Overlay::Party => ui::party_pages(view),
                Overlay::Settings => 7,
                Overlay::Leave => 2,
                _ => 1,
            };
            if o != Overlay::Spoils
                && (is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Tab))
            {
                focus = (focus + 1) % count;
            }
            if o != Overlay::Spoils && is_key_pressed(KeyCode::Up) {
                focus = (focus + count - 1) % count;
            }
            let intent = if o == Overlay::Activities {
                ui::activities::draw(
                    focus.min(count - 1),
                    activity,
                    suspended_adventure.is_some(),
                )
            } else if o == Overlay::Company {
                guild_desk.panel(view)
            } else if o == Overlay::Trade {
                trade_desk.panel(view)
            } else if o == Overlay::Spoils {
                own.map_or(Intent::Close, |hero| ui::spoils::draw(hero, &mut focus))
            } else if o == Overlay::Works {
                ui::workshop_ui(own, view)
            } else if o == Overlay::Party {
                ui::party_ui(view, &mut focus)
            } else if run.is_some() && o == Overlay::Map {
                Intent::Open(Overlay::Party)
            } else if o == Overlay::Map {
                ui::atlas_ui(own, view)
            } else {
                ui::overlay_ui(
                    o,
                    display,
                    own,
                    online,
                    session.is_none(),
                    session.as_ref().is_some_and(Session::saving),
                    focus.min(count - 1),
                )
            };
            match intent {
                Intent::None => {}
                Intent::Activity(mode) if can_choose_activity => switch_activity = Some(mode),
                Intent::ReturnFromActivity if activity.is_some() => return_from_activity = true,
                Intent::Activity(_) | Intent::ReturnFromActivity => {}
                Intent::Party(action) => {
                    if let Some(s) = &session {
                        s.queue_party(action);
                    }
                }
                Intent::Guild(action) => {
                    if let Some(s) = &session {
                        s.queue_guild(action);
                    }
                }
                Intent::Trade(action) => {
                    if let Some(s) = &session {
                        s.queue_trade(action);
                    }
                }
                Intent::Work(work) => {
                    if let Some(h) = own {
                        queued_work = Some((work, h.works.seq()));
                        if o != Overlay::Works {
                            overlay = None;
                        }
                    }
                }
                Intent::Close => overlay = None,
                Intent::Back => {
                    overlay = Some(Overlay::Pause);
                    focus = 0;
                }
                Intent::Open(o) => {
                    overlay = Some(o);
                    focus = 0;
                }
                Intent::Navigate(goal) => {
                    chapter_guiding = false;
                    if let Some(h) = own
                        && let Some(route) = navigation::plan(h.at, goal)
                    {
                        exchange_camera = ((goal.distance(trade::PREVIEW) < 34. && goal.z < 678.)
                            || goal == guild::BOARD_WALKUP)
                            .then_some(goal);
                        waypoints = route;
                        move_goal = waypoints.last().copied();
                        waypoint = 0;
                        blocked = 0.;
                        previous_at = None;
                        rerouted = false;
                        overlay = None;
                    }
                }
                Intent::Fullscreen => display.fullscreen = !display.fullscreen,
                Intent::Fog => display.fog = display.fog.cycle(),
                Intent::Graphics => display.cycle_graphics(),
                Intent::Fps => display.fps = !display.fps,
                Intent::Mute => display.mute = !display.mute,
                Intent::QuietEffects => display.quiet_effects = !display.quiet_effects,
                Intent::Leave => {
                    leave = true;
                    overlay = None;
                    move_goal = None;
                }
                Intent::Tonic => {
                    queued_action |= TONIC;
                    overlay = None;
                }
                Intent::MasteryPrecision | Intent::MasteryFlow => {
                    queued_mastery = Some(if matches!(intent, Intent::MasteryPrecision) {
                        Mastery::Precision
                    } else {
                        Mastery::Flow
                    });
                    overlay = None;
                }
                Intent::VanguardOath | Intent::WayfarerOath => {
                    queued_oath = Some(if matches!(intent, Intent::VanguardOath) {
                        Oath::Vanguard
                    } else {
                        Oath::Wayfarer
                    });
                    overlay = None;
                }
                Intent::WardPendant => {
                    queued_action |= WARD_PENDANT;
                    overlay = None;
                }
                Intent::Gear(gear) => {
                    queued_gear = Some(gear);
                    overlay = None;
                }
                Intent::Loot(action) => queued_loot = Some(action),
                Intent::Companion(command) => {
                    queued_companion = Some(command);
                    overlay = None;
                }
                Intent::Seal => {
                    queued_action |= EQUIP_SEAL;
                    overlay = None;
                }
            }
        }
        if leave && activity.is_some() && suspended_adventure.is_some() {
            return_from_activity = true;
            leave = false;
        }
        let mut changed_activity = false;
        if let Some(mode) = switch_activity {
            let (name, school) = own.map_or_else(
                || (menu.name.as_str(), School::ALL[menu.school]),
                |hero| (hero.name.as_str(), hero.school),
            );
            if let Some(next) = Session::practice(name, school, mode) {
                if activity.is_none() && adventure {
                    suspended_adventure = session.take();
                }
                session = Some(next);
                bots = (mode == Activity::Court).then_some(15);
                road_company = (mode == Activity::Road).then_some(20);
                adventure = false;
                changed_activity = true;
            }
        } else if return_from_activity {
            session = suspended_adventure.take();
            bots = None;
            road_company = None;
            adventure = session.is_some();
            changed_activity = true;
        }
        if changed_activity {
            tracker = session
                .as_ref()
                .and_then(Session::view)
                .and_then(|v| v.heroes.iter().find(|h| h.id == v.own))
                .map_or(Point::new(462., 610.), |h| h.at);
            angle = if bots.is_some() {
                0.
            } else if road_company.is_some() {
                -1.1
            } else {
                -0.19
            };
            zoom = if bots.is_some() { 217. } else { 211. };
            pitch = if bots.is_some() { 0.77 } else { 0.52 };
            normal_angle = angle;
            portrait = false;
            camera_reach = 0.;
            camera_nudge = 0.;
            reed_camera_weight = 0.;
            reed_focus_id = None;
            workshop_focus = Vec2::ZERO;
            exchange_camera = None;
            shrine_camera_manual = false;
            shrine_camera_blend = 0.;
            chapter_guiding = false;
            last_chapter_leg = None;
            chapter_route_error_until = 0.;
            lin_dialogue = LinDialogue::default();
            tender_dialogue = LinDialogue::default();
            move_goal = None;
            waypoints.clear();
            waypoint = 0;
            previous_at = None;
            blocked = 0.;
            rerouted = false;
            lock_target = None;
            inspected_actor = None;
            previous_cursor = None;
            drag_pitch = 0.;
            auto_combat = false;
            queued_action = 0;
            queued_companion = None;
            queued_loot = None;
            queued_work = None;
            queued_gear = None;
            queued_mastery = None;
            queued_oath = None;
            queued_second_art = false;
            strike_buffer.0 = None;
            shown.clear();
            shown_foes.clear();
            hero_walk.clear();
            foe_walk.clear();
            fox_followers.clear();
            warden_fx.reset();
            fight_fx.reset();
            player_shadow = None;
            keeper_fall = None;
            focus = 0;
            overlay = None;
        }
        if leave {
            trial = false;
            observatory = false;
            windglass_duel = false;
            workshop = false;
            bots = None;
            road_company = None;

            sparring = false;
            wild_preview = false;
            vault_preview = false;
            player_shadow = None;
            strike_buffer.0 = None;
            queued_loot = None;
            auto_combat = false;
            reed_patrol = false;
            fox_patrol = false;
            wolf_walk = false;
            lookout_walk = false;
            reed_contract = None;
            contract_change = None;
            adventure = false;
            spar_change = None;
            chapter_guiding = false;
            lin_dialogue = LinDialogue::default();
            direct_duel = false;
            warden_fx.reset();
            fight_fx.reset();
            if portrait {
                portrait = false;
                angle = normal_angle;
                camera_reach = 0.;
            }
            chat_draft = None;
            lock_target = None;
            inspected_actor = None;
            previous_cursor = None;
            drag_pitch = 0.;
            session = None;
            queued_work = None;
            shown.clear();
            shown_foes.clear();
            hero_walk.clear();
            fox_followers.clear();
            foe_walk.clear();
        }
        if let Some(s) = begin {
            sparring = start_class_trial;
            adventure = !start_class_trial && matches!(&s, Session::Solo { .. });
            if start_class_trial {
                tracker = s
                    .view()
                    .and_then(|v| v.heroes.iter().find(|h| h.id == v.own))
                    .map_or(city::SPAR_ENTRY, |h| h.at);
                angle = SPAR_ANGLE;
                normal_angle = angle;
                pitch = 0.42;
                zoom = SPAR_ZOOM;
                target_height = 23.;
                camera_reach = 0.;
                camera_nudge = 0.;
                workshop_focus = Vec2::ZERO;
                portrait = false;
                drag_pitch = 0.;
                previous_cursor = None;
            } else {
                tracker = s
                    .view()
                    .and_then(|v| v.heroes.iter().find(|h| h.id == v.own))
                    .map_or(Point::new(462., 610.), |h| h.at);
                angle = -0.19;
                normal_angle = angle;
                zoom = if matched_camera { 211. } else { 188. };
                pitch = 0.52;
                camera_reach = 0.;
                camera_nudge = 0.;
            }
            shrine_camera_manual = false;
            shrine_camera_blend = 0.;
            warden_fx.reset();
            fight_fx.reset();
            lock_target = start_class_trial.then_some(city::SPAR_FOE_ID);
            session = Some(s);
            shown.clear();
            shown_foes.clear();
            hero_walk.clear();
            foe_walk.clear();
        }
        if old_settings.fullscreen != display.fullscreen {
            #[cfg(target_os = "windows")]
            if display.fullscreen {
                windowed_size = (screen_width().max(320.), screen_height().max(220.));
            }
            set_fullscreen(display.fullscreen);
            // Miniquad restores the current (fullscreen) dimensions on Windows.
            // Explicitly restore the dimensions the player left behind instead.
            #[cfg(target_os = "windows")]
            if !display.fullscreen {
                request_new_screen_size(windowed_size.0, windowed_size.1);
            }
        }
        if old_settings != display && capture.is_none() && report.is_none() {
            display.save();
        }
        if debug_shadow && let Some(light) = &lighting {
            light.debug();
        }
        frames += 1;
        if let Some(path) = &report
            && frames >= 25
        {
            let interval = f64::from(get_frame_time()) * 1000.;
            if interval.is_finite() && interval > 0. {
                frame_ms.push(interval);
            }
            if frame_ms.len() == report_frames {
                let t = frame_report::summarize(&mut frame_ms);
                let value = serde_json::json!({"sample_count":frame_ms.len(),
                    "game_version":env!("CARGO_PKG_VERSION"),
                    "os":std::env::consts::OS,
                    "arch":std::env::consts::ARCH,
                    "preset":frame_quality,
                    "resolution":[screen_width(),screen_height()],
                    "scene_resolution":render_size.unwrap_or((screen_width() as u32,screen_height() as u32)),
                    "measurement":"Native frame interval including swap, display and scheduling",
                    "edge_resolve":smooth_size.is_some(),
                    "cinema_footprint_resolve":cinema_size.is_some() && enhanced_size.is_some(),
                    "low_detail_resolve":low_detail_active,
                    "depth_contacts":contact_active,
                    "adaptive_resolution":adaptive_enabled,
                    "adaptive_preset_percent":if adaptive_enabled {adaptive.percent()} else {100},
                    "adaptive_tier_changes":adaptive.changes,
                    "cinematic_shadow_refreshes":lighting.as_ref().map_or(0, |l| l.detail_refreshes()),
                    "last_frame_static_batches_visible":visible_static,
                    "static_batches_total":terrain.len(),
                    "last_frame_static_triangles_submitted":static_triangles,
                    "static_triangles_total":terrain.iter().map(|mesh| mesh.indices.len()/3).sum::<usize>(),
                    "p50_ms":t.p50_ms, "p95_ms":t.p95_ms, "p99_ms":t.p99_ms,
                    "frames_over_60hz_budget":t.over_60hz_budget,
                    "frames_over_30hz_budget":t.over_30hz_budget,
                    "frames_over_50ms":t.over_50ms});
                std::fs::write(
                    path,
                    serde_json::to_vec_pretty(&value).expect("serialize frame measurements"),
                )
                .expect("save frame-report");
                std::process::exit(0);
            }
        }
        if frames >= 12
            && (trial_ready || frames > 220)
            && (!join_now || is_ready || frames > 320)
            && let Some(p) = capture.as_ref()
        {
            let mut captured = get_screen_data();
            // The desktop window displays the final RGB framebuffer as
            // opaque. Preserve that presentation in PNGs instead of letting
            // the chat/image viewer re-composite grass, hair and HUD edges.
            for pixel in captured.bytes.chunks_exact_mut(4) {
                pixel[3] = 255;
            }
            captured.export_png(p);
            // A headless capture is a deliberately one-shot process.
            std::process::exit(0);
        }
        next_frame().await;
    }
    // TLS destructors run after the window has torn down its graphics
    // context. Release the last shared font textures while GL is alive.
    UI_FONT.with(|f| {
        f.borrow_mut().take();
    });
    ui::release_fonts();
}

#[cfg(test)]
mod camera_tests {
    use super::*;
    #[test]
    fn market_guide_restores_clear_booms_beside_stalls() {
        let mut rescued = 0;
        for x in (560..792).step_by(8) {
            let at = Point::new(x as f32, 690.);
            if !world::walkable(at) {
                continue;
            }
            let target = art::pos(at, 27.);
            for yaw in [-1.51, -0.95, 0.14] {
                let normal = follow_offset(target, yaw, 211., 0.29);
                let guided = guided_market_boom(target, yaw, 211., 0.29);
                assert!(guided.is_finite() && guided.length() >= normal.length() - 0.01);
                if normal.length() >= 77. {
                    assert_eq!(normal, guided);
                }
                if normal.length() < 54. && guided.length() > 84. {
                    rescued += 1;
                }
            }
        }
        assert!(rescued >= 4, "expected clear market sightlines; {rescued}");
    }

    #[test]
    fn western_opening_frames_the_speaker_without_a_clipping_boom() {
        let mut w = World::new();
        let id = w.join("Lin", School::JadeBlade).unwrap();
        w.start_adventure(id);
        let v = w.view(id);
        let h = v.heroes.iter().find(|h| h.id == id).unwrap();
        let (toward, radius, slope) = shrine_frame(h, 211.);
        let target = art::pos(h.at, 31.) + vec3(toward.x, 0., toward.y);
        assert!((134. ..=178.).contains(&radius));
        assert!(toward.x > 0. && toward.length() <= 21.);
        let boom = follow_offset(target, -0.19, radius, slope);
        assert!(boom.is_finite() && boom.length() > 65., "{boom:?}");
        let aim = Point::new(target.x, target.z);
        assert!(aim.distance(ELDER) < h.at.distance(ELDER));
        assert!(world::walkable(aim));
    }

    #[test]
    fn reed_camera_does_not_grab_idle_foes_and_respects_a_live_lock() {
        let mut w = World::new();
        let player = w.join("Camera test", School::JadeBlade).unwrap();
        let mut foes = w.view(player).foes;
        foes.retain(|f| f.raider_role().is_some());
        foes.truncate(2);
        assert_eq!(foes.len(), 2);
        let p = Point::new(1100., 700.);
        foes[0].at = Point::new(1100., 670.);
        foes[1].at = Point::new(1160., 734.);
        let first = foes[0].id;
        let second = foes[1].id;
        assert!(reed_focus(&foes, p, None, None).is_none());
        assert_eq!(reed_focus(&foes, p, Some(second), None).unwrap().id, second);
        foes[0].hit = 2;
        foes[1].hit = 2;
        assert_eq!(reed_focus(&foes, p, None, Some(second)).unwrap().id, second);
        foes[1].hp = 0;
        assert_eq!(
            reed_focus(&foes, p, Some(second), Some(second)).unwrap().id,
            first
        );
        foes[0].at = Point::new(1330., 700.);
        assert_eq!(
            reed_focus(&foes, p, Some(first), Some(first)).unwrap().id,
            first
        );
        assert!(reed_focus(&foes, p, None, Some(first)).is_none());
        foes[0].at = Point::new(1430., 700.);
        assert!(reed_focus(&foes, p, Some(first), Some(first)).is_none());
    }

    #[test]
    fn narrow_reed_framing_relaxes_dolly_but_not_yaw_or_target_bias() {
        let delta = vec2(95., -42.);
        let (wide_focus, wide) = reed_frame(delta, 16. / 9.);
        let (narrow_focus, narrow) = reed_frame(delta, 4. / 3.);
        assert_eq!(wide_focus, narrow_focus);
        assert!((narrow_focus.length() / delta.length() - 0.34).abs() < 0.001);
        assert!(wide >= 173. && narrow > wide);
        let (bounded, extreme) = reed_frame(vec2(900., 900.), 0.2);
        assert!(bounded.length() <= 39.01);
        assert!(extreme < 245.);
    }

    #[test]
    fn wolf_spawn_and_contact_leave_room_for_its_larger_body() {
        let player = Point::new(1060., 695.);
        let facing = Point::new(1., 0.);
        let home = fox_destination(player, facing);
        assert!(world::walkable(home) && navigation::clear_path(player, home));
        assert!(player.distance(home) > 24.);
        let target = Point::new(1102., 697.);
        let brace = wolf_contact(home, target, facing);
        assert!((brace.distance(target) - 21.).abs() < 0.001);
        assert!(brace.distance(player) > 16.);
    }

    #[test]
    fn wolf_keeps_up_with_the_actual_player_run_speed() {
        let p = Point::new(1000., 696.);
        let dir = Point::new(1., 0.);
        let mut wolf = FoxFollow::new(p, dir);
        for frame in 1..=171 {
            let runner = Point::new(p.x + 155. * frame as f32 / 60., p.z);
            let before = wolf.at;
            wolf.update(runner, dir, 1. / 60.);
            assert!(before.distance(wolf.at) <= 3.1);
            assert!(world::walkable(wolf.at));
            assert!(runner.distance(wolf.at) < 68.);
        }
    }

    #[test]
    fn fox_follow_catches_up_continuously_and_stops_with_its_handler() {
        let facing = Point::new(1., 0.);
        let start = Point::new(835., world::BRIDGE_Z);
        let mut fox = FoxFollow::new(start, facing);
        for i in 0..120 {
            let at = Point::new(start.x + i as f32, start.z);
            let before = fox.at;
            fox.update(at, facing, 1. / 60.);
            assert!(navigation::clear_path(before, fox.at));
            assert!(before.distance(fox.at) <= 3.1);
        }
        let goal = Point::new(start.x + 119., start.z);
        for _ in 0..100 {
            fox.update(goal, facing, 1. / 60.);
        }
        assert!(fox.at.distance(fox_destination(goal, facing)) < 3.);
        assert!(fox.moving < 0.1);
    }

    #[test]
    fn lin_only_acknowledges_a_fresh_nearby_authoritative_reply() {
        let mut world = World::new();
        let id = world.join("Wanderer", School::JadeBlade).unwrap();
        world.start_adventure(id);
        let mut h = world.view(id).heroes.remove(0);
        let mut response = LinDialogue::default();
        response.update(Some(&h), 0.016);
        assert_eq!(response.pose().0, None);
        h.notice = "Elder Lin: Speak to me again.".into();
        response.update(Some(&h), 0.016);
        assert_eq!(response.pose().0, Some((world::Effect::Exchange, 26)));
        for _ in 0..15 {
            response.update(Some(&h), 0.1);
        }
        assert_eq!(response.pose().0, None);
        h.at = Point::new(900., 900.);
        h.notice = "Elder Lin: The valley awaits.".into();
        response.update(Some(&h), 0.016);
        assert_eq!(response.pose().0, None);
    }

    #[test]
    fn guided_market_camera_faces_clear_lane_without_affecting_atlas_targets() {
        let market = Point::new(628., 688.);
        let east = Point::new(1138., 674.);
        let west = Point::new(480., 680.);
        assert!(market_route_camera(market, east, -0.20) < -0.8);
        assert!(market_route_camera(market, west, -0.20) > 0.8);
        assert_eq!(market_route_camera(Point::new(835., 689.), east, 0.), 0.);
        assert_eq!(market_route_camera(market, Point::new(629., 650.), 0.), 0.);
        assert!(short_turn(6.20, 0.03).abs() < 0.12);
    }

    #[test]
    fn storm_hunt_keeps_at_least_the_users_zoom_and_widens_for_danger() {
        assert!(storm_radius(210., 50., false, 1.6) >= 210.);
        assert!(storm_radius(150., 85., true, 1.6) > storm_radius(150., 85., false, 1.6));
        assert!(storm_radius(150., 85., true, 0.8) > storm_radius(150., 85., true, 1.6));
    }

    #[test]
    fn quay_camera_no_longer_ignores_walls_inside_the_camera_padding() {
        let target = vec3(1212., 27., 947.);
        let angle = std::f32::consts::FRAC_PI_2;
        let zoom = 130.;
        let pitch = 0.29;
        let inward = follow_offset(target, angle, zoom, pitch).length();
        assert!(inward < 7., "inward ray penetrated a nearby wall");
        let nudge = quay_camera_assist(target, angle, zoom, pitch);
        assert!(
            nudge.abs() > 0.75,
            "without a clear alternative angle the wall fills the screen"
        );
        assert!(follow_offset(target, angle + nudge, zoom, pitch).length() > 60.);
        assert!(follow_offset(target, -angle, zoom, pitch).length() > 70.);
    }

    #[test]
    fn sparring_camera_expands_coverage_before_profile_is_lost() {
        assert!(sparring_fovy(120., 70., false) > sparring_fovy(120., 120., false));
        assert!(sparring_fovy(120., 120., true) > sparring_fovy(120., 120., false));
        assert!(sparring_fovy(120., 0., false) < 1.15);
        let target = art::pos(city::SPAR_ENTRY, 23.);
        let adjust = sparring_camera_assist(target, SPAR_ANGLE, SPAR_ZOOM, 0.23);
        assert!((-0.86..=0.86).contains(&adjust));
        assert!(
            follow_offset(target, SPAR_ANGLE + adjust, SPAR_ZOOM, 0.23).length()
                >= follow_offset(target, SPAR_ANGLE, SPAR_ZOOM, 0.23).length()
        );
    }

    #[test]
    fn sparring_lens_preserves_readable_scale_and_fits_narrow_views() {
        let near = sparring_radius(SPAR_ZOOM, 35., 16. / 9.);
        let wide = sparring_radius(SPAR_ZOOM, 99., 16. / 9.);
        let phone = sparring_radius(SPAR_ZOOM, 35., 0.55);
        assert_eq!(near, SPAR_ZOOM);
        assert!(wide > near && wide < 130.);
        assert!(phone > near && phone <= near * 1.75);
        assert!(SPAR_FOV > 0.6 && SPAR_FOV < 0.9);
    }

    #[test]
    fn action_clock_is_bounded_and_reanchors_on_each_authoritative_key() {
        let mut clock = ActionClock::default();
        let first = Some((world::Effect::Strike, 8));
        clock.observe(first, 0.04);
        assert_eq!(clock.elapsed, 0.);
        clock.observe(first, 0.018);
        assert!((clock.elapsed - 0.36).abs() < 1e-5);
        clock.observe(first, 0.6);
        assert_eq!(clock.elapsed, 1.);
        clock.observe(first, 0.2);
        assert_eq!(clock.elapsed, 1.);
        for key in [
            Some((world::Effect::Strike, 7)),
            first,
            Some((world::Effect::Parry, 8)),
            None,
            None,
        ] {
            clock.observe(key, 0.02);
            assert_eq!(clock.elapsed, 0.);
        }
    }

    #[test]
    fn cinematic_sampling_respects_the_window_and_gpu_budget() {
        assert_eq!(cinema_size(1280, 800), Some((1600, 1000)));
        assert_eq!(cinema_size(1920, 1080), Some((2400, 1350)));
        assert_eq!(cinema_size(2560, 1440), None);
        assert_eq!(cinema_size(640, 360), None);
        assert_eq!(cinema_size(u32::MAX, u32::MAX), None);
    }

    #[test]
    fn portrait_dolly_centers_the_face_and_respects_the_viewport() {
        let face = portrait_frame(FACE_DISTANCE, 16. / 9.);
        let outfit = portrait_frame(OUTFIT_DISTANCE, 16. / 9.);
        let middle = portrait_frame(49., 16. / 9.);
        assert!(face.0 < middle.0 && middle.0 < outfit.0);
        assert!(face.1 > middle.1 && middle.1 > outfit.1);
        assert!(face.1 > 36. && face.1 < 39.);
        assert!(portrait_frame(FACE_DISTANCE, 0.5).0 > face.0);
        assert!(portrait_frame(-100., 0.0).0.is_finite());
    }

    #[test]
    fn title_class_trial_loads_the_chosen_real_rival_without_touching_a_save() {
        for school in School::ALL {
            let session = Session::class_trial("Newcomer", school).unwrap();
            let Session::Solo {
                mut world,
                id,
                view,
                profile: None,
                ..
            } = session
            else {
                panic!("class trial must be an isolated offline round");
            };
            assert_eq!(
                world.sparring_status().unwrap().0,
                world::SparringOutcome::Waiting
            );
            let h = view.heroes.iter().find(|h| h.id == id).unwrap();
            assert_eq!(h.school, school);
            let rival = view
                .foes
                .iter()
                .find(|f| f.id == city::SPAR_FOE_ID)
                .unwrap();
            let expected = match school {
                School::JadeBlade => 50.,
                School::MistFan => 88.,
                School::StoneStaff => 62.,
            };
            assert_eq!(h.at.distance(rival.at), expected);
            let hp = rival.hp;
            world.input(
                id,
                Input {
                    actions: ART,
                    target: Some(city::SPAR_FOE_ID),
                    ..Input::default()
                },
            );
            world.step();
            assert_eq!(
                world.sparring_status().unwrap().0,
                world::SparringOutcome::Fighting
            );
            assert!(world.view(id).foes[city::SPAR_FOE_ID].hp < hp);
        }
    }

    #[test]
    fn a_live_monster_stays_labelable_at_the_model_draw_limit() {
        assert!(foe_rendered(1, 389., true));
        assert!(!foe_rendered(1, 390., true));
        assert!(foe_rendered(1, 549., false));
        assert!(!foe_rendered(1, 550., false));
        assert!(!foe_rendered(0, 5., false));
    }

    #[test]
    fn compact_monster_and_actor_plates_do_not_overlap_in_edge_crowds() {
        for anchor in [vec2(2., 2.), vec2(638., 357.)] {
            let mut used: Vec<Rect> = Vec::new();
            for i in 0..25 {
                let size = vec2(64. + (i % 4) as f32 * 8., 14. + (i % 3) as f32 * 2.);
                let r = nameplate_position(anchor, size, vec2(640., 360.), &used);
                assert!(r.x >= 4. && r.y >= 4. && r.right() <= 636. && r.bottom() <= 356.);
                assert!(used.iter().all(|p| !p.overlaps(&r)), "plate {i}: {r:?}");
                used.push(r);
            }
        }
    }

    #[test]
    fn crowded_ai_names_find_individual_onscreen_rows() {
        let mut used = Vec::new();
        for _ in 0..15 {
            let r = nameplate_position(vec2(319., 178.), vec2(70., 16.), vec2(640., 360.), &used);
            assert!(r.x >= 4. && r.y >= 4. && r.right() <= 636. && r.bottom() <= 356.);
            assert!(used.iter().all(|p: &Rect| !p.overlaps(&r)));
            used.push(r);
        }
    }

    #[test]
    fn activity_choices_build_separate_save_free_worlds_with_live_actors() {
        use ui::activities::Activity;
        for (activity, count) in [(Activity::Court, 15), (Activity::Road, 20)] {
            let session = Session::practice("Guide", School::MistFan, activity).unwrap();
            assert!(!session.saving() && !session.online());
            let Session::Solo {
                world,
                id,
                view,
                profile: None,
                ..
            } = session
            else {
                panic!("practice opened a profile");
            };
            assert_eq!(view.heroes.len(), count + 1);
            let h = view.heroes.iter().find(|p| p.id == id).unwrap();
            assert_eq!(h.school, School::MistFan);
            if activity == Activity::Court {
                assert!(world.road_population().is_none());
                assert_eq!(world.bot_court_status(id).unwrap().bots, count);
            } else {
                assert!(world.bot_court_status(id).is_none());
                assert_eq!(world.road_population().unwrap().travelers, count);
                assert_eq!(h.at, world::CHAPTER_START);
                assert!(view.heroes.iter().all(|p| world::walkable(p.at)));
            }
        }
    }

    #[test]
    fn camera_uses_bounded_real_radian_lenses_and_preserves_authored_view() {
        let regular = lens_fovy(false, false, false, false);
        let detail = lens_fovy(false, false, true, false);
        let portrait = lens_fovy(false, true, false, false);
        assert!(regular > detail && detail > portrait);
        assert!(regular < std::f32::consts::FRAC_PI_2);
        let matched = lens_fovy(false, false, false, true);
        assert!(((matched * 0.5).tan() - 22.5_f32.tan()).abs() < 0.001);
    }

    #[test]
    fn shadows_use_displayed_hero_position_with_a_bounded_budget() {
        let mut world = World::new();
        let own = world.join("Test", School::JadeBlade).unwrap();
        let mut heroes = HashMap::new();
        heroes.insert(own, Point::new(555., 668.));
        let view = world.view(own);
        let casts = nearby_shadow_positions(
            Some(&view),
            Point::new(550., 660.),
            &heroes,
            &HashMap::new(),
        );
        assert_eq!(casts[0], vec3(555., 668., 1.));
        assert!(casts.iter().all(|cast| cast.is_finite()));
        assert_eq!(
            nearby_shadow_positions(None, Point::new(550., 660.), &heroes, &HashMap::new()),
            [Vec3::ZERO; 4]
        );
    }

    #[test]
    fn lower_camera_shortens_in_front_of_buildings_but_keeps_open_road_view() {
        let west = -std::f32::consts::FRAC_PI_2;
        let near_house = follow_offset(vec3(390., 25., 567.), west, 200., 0.31);
        assert!(near_house.x > -45. && near_house.x < -15.);
        let open = follow_offset(vec3(650., 25., 695.), west, 238., 0.31);
        assert!((open.x + 238.).abs() < 0.1);
        let at_eaves = follow_offset(vec3(390., 76., 567.), west, 200., 0.61);
        assert!(
            at_eaves.x > -45.,
            "camera must not pass through taller eaves"
        );
        let elevated = follow_offset(vec3(390., 165., 567.), west, 200., 0.61);
        assert!((elevated.x + 200.).abs() < 0.1);
    }

    #[test]
    fn strike_buffer_consumes_once_and_drops_old_context_or_defensive_input() {
        let mut buffer = StrikeBuffer::default();
        assert!(!buffer.update(1., true, 4, Some(3), false));
        assert!(!buffer.update(1.05, false, 2, Some(3), false));
        assert!(buffer.update(1.14, false, 1, Some(3), false));
        assert!(!buffer.update(1.18, false, 0, Some(3), false));
        for (time, target, cancelled) in [
            (2.05, Some(4), false),
            (2.05, Some(3), true),
            (2.20, Some(3), false),
        ] {
            assert!(!buffer.update(2., true, 3, Some(3), false));
            assert!(!buffer.update(time, false, 0, target, cancelled));
            assert!(!buffer.update(2.21, false, 0, Some(3), false));
        }
        assert!(!buffer.update(3., true, 5, Some(3), false));
        assert!(!buffer.update(3.1, false, 0, Some(3), false));
        assert!(buffer.update(4., true, 0, None, false));
    }

    #[test]
    fn skinned_ground_shadow_tracks_camera_interpolation_and_rejects_a_teleport() {
        let shoulders = vec3(260., 30., 140.);
        let rig = [shoulders; 5];
        assert_eq!(
            aligned_shadow(
                Some((Point::new(260., 140.), rig)),
                Some(Point::new(266., 141.))
            ),
            Some([vec3(266., 30., 141.); 5])
        );
        assert!(
            aligned_shadow(
                Some((Point::new(260., 140.), rig)),
                Some(Point::new(400., 141.))
            )
            .is_none()
        );
        assert!(aligned_shadow(None, Some(Point::new(260., 140.))).is_none());
        assert!(
            aligned_shadow(
                Some((Point::new(260., 140.), [Vec3::NAN; 5])),
                Some(Point::new(260., 140.))
            )
            .is_none()
        );
    }

    #[test]
    fn vault_camera_backs_out_for_warnings_and_narrow_windows() {
        let rest = vault_radius(149., 68., false, 1.60);
        let alert = vault_radius(149., 68., true, 1.60);
        assert!(alert > rest + 10.);
        assert!(vault_radius(149., 68., true, 1.17) > alert + 15.);
    }

    #[test]
    fn low_scales_3d_at_full_window_size_but_not_small_hud() {
        assert_eq!(low_scene_size(1280, 720), Some((960, 540)));
        assert_eq!(low_scene_size(1920, 1080), Some((1440, 810)));
        assert_eq!(low_scene_size(420, 300), None);
        assert_eq!(low_scene_size(0, 0), None);
    }

    #[test]
    fn camera_near_wen_stays_on_the_street_side_of_the_wall() {
        let near_wen = vec3(world::TRADER.x, 25., world::TRADER.z);
        let angle = 0.88;
        let cut = follow_offset(near_wen, angle, 220., 0.29);
        assert!(near_wen.x + cut.x < world::GATE_X - 30.);
        let nudge = gate_camera_assist(near_wen, angle, 220., 0.29);
        let clear = follow_offset(near_wen, angle + nudge, 220., 0.29);
        assert!(clear.length() > cut.length() + 40., "{cut:?} -> {clear:?}");
    }

    #[test]
    fn gate_assist_opens_a_side_view_without_turning_the_market_camera() {
        let gate = vec3(700., 27., 700.);
        let angle = 0.8;
        let before = follow_offset(gate, angle, 220., 0.29).length();
        let nudge = gate_camera_assist(gate, angle, 220., 0.29);
        assert!(nudge.abs() <= 0.64);
        assert!(follow_offset(gate, angle + nudge, 220., 0.29).length() > before + 60.);
        assert_eq!(
            gate_camera_assist(vec3(550., 27., 710.), -1.77, 220., 0.29),
            0.
        );
    }
}

#[cfg(test)]
mod selection_tests {
    use super::*;

    #[test]
    fn rendered_hitbox_accepts_exposed_shoulders_without_clicking_through_cover() {
        let samples = [None, None, None, Some(vec2(30., 30.)), Some(vec2(30., 19.))];
        assert!(projected_hit(samples, 5., vec2(33., 24.)));
        assert!(!projected_hit(samples, 5., vec2(30., 43.)));
        let gap = [Some(vec2(30., 65.)), None, None, Some(vec2(30., 30.)), None];
        assert!(!projected_hit(gap, 6., vec2(30., 46.)));
        assert!(!projected_hit([None; 5], 6., vec2(30., 24.)));
    }
}

#[cfg(test)]
mod interpolation_tests {
    use super::*;

    #[test]
    fn equal_elapsed_time_means_equal_camera_and_pose_smoothing() {
        let a = Point::new(330., 690.);
        let b = Point::new(377., 718.);
        let at_fps = |steps| (0..steps).fold(a, |p, _| approach(p, b, 0.2 / steps as f32));
        assert!(at_fps(6).distance(at_fps(24)) < 0.001);
        assert_eq!(approach(a, b, f32::NAN), a);
        assert_eq!(
            approach(a, Point::new(550., 690.), 0.016),
            Point::new(550., 690.)
        );
    }
}
