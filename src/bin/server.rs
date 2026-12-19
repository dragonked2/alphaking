mod host;

use lantern_vale::{
    guild::GuildAction,
    trade::TradeAction,
    wire::{self, Command, PartyAction, Reply, private_address as private_chat_address},
    world::{MAX_PLAYERS, TICK, World},
};
use std::{
    io::{self, BufReader},
    net::{TcpListener, TcpStream},
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
struct Room {
    world: World,
    host: Option<host::Host>,
    failed: bool,
}
impl Room {
    fn step(&mut self) {
        if self.failed {
            return;
        }
        if let Some(host) = &mut self.host {
            let saved = host.step(&mut self.world);
            self.require_save(saved);
        } else {
            self.world.step();
        }
    }
    fn require_save(&mut self, saved: io::Result<()>) {
        if saved.is_err() {
            self.failed = true;
            eprintln!(
                "Private world paused: checkpoint failed. Check storage, restore the last save if needed and restart."
            );
        }
    }
    fn join(&mut self, admission: Admission) -> Result<u64, &'static str> {
        if self.failed {
            return Err("Host storage unavailable.");
        }
        match (&mut self.host, admission) {
            (None, Admission::Guest(name, school)) => self
                .world
                .join(&name, school)
                .ok_or("The playtest is full."),
            (Some(host), Admission::Slot(slot)) => host.join(&mut self.world, &slot),
            _ => Err("This private world requires a player invitation."),
        }
    }
    fn party(&mut self, id: u64, action: PartyAction) {
        if !self.failed
            && let Some(host) = &mut self.host
        {
            host.parties.action(&mut self.world, id, action);
            // Entering Silk Gate invalidates offers even between ticks.
            host.trades.prune(&self.world);
            host.council.prune(&self.world);
        }
    }
    fn trade(&mut self, id: u64, action: TradeAction) {
        if !self.failed
            && let Some(host) = &mut self.host
        {
            // Keep the room mutex through the two-character transaction.
            // Other peers can see neither a tentative fill nor one side only.
            let saved = host.trade(&mut self.world, id, action);
            self.require_save(saved);
        }
    }
    fn guild(&mut self, id: u64, action: GuildAction) {
        if !self.failed
            && let Some(host) = &mut self.host
        {
            let saved = host.guild(&mut self.world, id, action);
            self.require_save(saved);
        }
    }
    fn leave(&mut self, id: u64) {
        if let Some(host) = &mut self.host {
            host.leave(&mut self.world, id);
        }
        self.world.leave(id);
    }
}
enum Admission {
    Guest(String, lantern_vale::world::School),
    Slot(String),
}

fn main() -> io::Result<()> {
    let Some(mut options) = host::options()? else {
        return Ok(());
    };
    let mut shared = World::shared();
    if let Some(host) = &mut options.host {
        host.restore_world(&mut shared)?;
    }
    let listener = TcpListener::bind(&options.listen)?;
    println!(
        "Lantern Vale server listening on {}",
        listener.local_addr()?
    );
    let world = Arc::new(Mutex::new(Room {
        world: shared,
        host: options.host,
        failed: false,
    }));
    let running = world.clone();
    thread::spawn(move || {
        let interval = Duration::from_secs_f32(TICK);
        loop {
            let began = Instant::now();
            running.lock().expect("world").step();
            thread::sleep(interval.saturating_sub(began.elapsed()));
        }
    });
    let connections = Arc::new(AtomicUsize::new(0));
    for stream in listener.incoming() {
        let Ok(stream) = stream else {
            continue;
        };
        if connections.fetch_add(1, Ordering::Relaxed) >= MAX_PLAYERS {
            connections.fetch_sub(1, Ordering::Relaxed);
            continue;
        }
        let counter = Ticket(connections.clone());
        let world = world.clone();
        if let Err(e) = thread::Builder::new().spawn(move || {
            let _ticket = counter;
            let _ = serve(stream, world);
        }) {
            eprintln!("Connection could not be started: {e}");
        }
    }
    Ok(())
}
struct Ticket(Arc<AtomicUsize>);
impl Drop for Ticket {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

fn reject(out: &mut TcpStream, reason: &str) -> io::Result<()> {
    wire::send_frame(
        out,
        &Reply::Error {
            message: reason.into(),
        },
    )
}
fn serve(mut stream: TcpStream, world: Arc<Mutex<Room>>) -> io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    stream.set_write_timeout(Some(Duration::from_secs(3)))?;
    stream.set_nodelay(true)?;
    let can_chat = private_chat_address(stream.local_addr()?.ip())
        && private_chat_address(stream.peer_addr()?.ip());
    let mut reader = BufReader::new(stream.try_clone()?);
    let version_error = "Client and server versions differ.";
    let admission = match wire::read_frame(&mut reader, wire::COMMAND_LIMIT)? {
        Command::Join {
            version,
            name,
            school,
        } => {
            if version != wire::VERSION {
                return reject(&mut stream, version_error);
            }
            Admission::Guest(name, school)
        }
        Command::Invite {
            version,
            slot,
            nonce,
        } => {
            if version != wire::VERSION {
                return reject(&mut stream, version_error);
            }
            if !can_chat {
                return reject(&mut stream, "Invited play requires a private connection.");
            }
            let invite = world
                .lock()
                .expect("room")
                .host
                .as_ref()
                .and_then(|host| host.invite(&slot));
            let Some(invite) = invite else {
                return reject(&mut stream, "Invitation unavailable.");
            };
            let host = wire::random_nonce()?;
            wire::send_frame(&mut stream, &invite.challenge(&nonce, &host))?;
            let Command::Authenticate { proof } =
                wire::read_frame(&mut reader, wire::COMMAND_LIMIT)?
            else {
                return reject(&mut stream, "Invitation unavailable.");
            };
            if !invite.accepts(&nonce, &host, &proof) {
                return reject(&mut stream, "Invitation unavailable.");
            }
            Admission::Slot(slot)
        }
        _ => return reject(&mut stream, "Join the world first."),
    };
    let joined = world.lock().expect("room").join(admission);
    let id = match joined {
        Ok(id) => id,
        Err(reason) => return reject(&mut stream, reason),
    };
    let result = (|| {
        let mut chat_error = None;
        loop {
            let snapshot = {
                let room = world.lock().expect("room");
                (!room.failed).then(|| {
                    let mut view = room.world.view(id);
                    view.party = room.host.as_ref().and_then(|host| host.parties.view(id));
                    view.guild = room
                        .host
                        .as_ref()
                        .and_then(|host| host.guild_view(&room.world, id));
                    view.trade = room
                        .host
                        .as_ref()
                        .map(|host| host.trades.view(&room.world, id));
                    view
                })
            };
            let Some(mut view) = snapshot else {
                return reject(
                    &mut stream,
                    "Host save failed. The world is paused until the host restarts.",
                );
            };
            if !can_chat {
                view.chat.clear();
            }
            view.chat_error = chat_error.take();
            wire::send_frame(&mut stream, &Reply::State { view })?;
            match wire::read_frame(&mut reader, wire::COMMAND_LIMIT)? {
                Command::Play { input } => world.lock().expect("world").world.input(id, input),
                Command::Party { action } => world.lock().expect("room").party(id, action),
                Command::Trade { action } => world.lock().expect("room").trade(id, action),
                Command::Guild { action } => world.lock().expect("room").guild(id, action),
                Command::Chat { message } => {
                    // One response per command, including a rejected message.
                    // Never echo the attempted text in errors or server logs.
                    let accepted = if can_chat {
                        world.lock().expect("world").world.chat(id, &message)
                    } else {
                        Err("World chat requires a local or private connection.")
                    };
                    chat_error = accepted.err().map(str::to_owned);
                }
                _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "already joined")),
            }
            thread::sleep(Duration::from_millis(25));
        }
    })();
    world.lock().expect("world").leave(id);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chat_address_scope_uses_both_ip_families_and_mapped_ipv4() {
        for ip in [
            "127.0.0.1",
            "10.0.0.1",
            "192.168.0.9",
            "172.16.1.5",
            "100.64.0.1",
            "100.127.255.255",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:127.0.0.1",
        ] {
            assert!(private_chat_address(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "0.0.0.0",
            "100.63.0.1",
            "100.128.0.1",
            "192.0.2.9",
            "::",
            "2001:db8::1",
            "::ffff:192.0.2.9",
        ] {
            assert!(!private_chat_address(ip.parse().unwrap()), "{ip}");
        }
    }
}
