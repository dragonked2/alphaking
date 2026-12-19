//! One OS-locked invited world directory. The progress ledger contains
//! no keys, network identity, chat, coordinates or current health. Shared
//! deadlines and character receipts belong to the same save transaction.
//! The keys directory and exported invitations are private host credentials.
mod council;
mod party;
mod trades;

use lantern_vale::{
    companies::Directory,
    road_event::RoadPhase,
    trade::{TradeAction, TradeOffer},
    wire::{self, Invite},
    works::{COMMISSION_TICKS, Inventory, REGROW_TICKS, WorkAction, WorksView},
    world::{Progress, School, World},
};
use serde::{Deserialize, Serialize};
#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

const RECORD_LIMIT: u64 = 1024 * 1024;
const MAX_SLOTS: usize = 128;
const HELP: &str = "vale-server [--listen IP:PORT] [--host DIRECTORY] [--create-slot SLOT --name NAME --school jade|mist|stone [--advertise IP:PORT]]";

pub struct Options {
    pub listen: String,
    pub host: Option<Host>,
}

pub fn options() -> io::Result<Option<Options>> {
    let mut args = std::env::args().skip(1);
    let mut listen = wire::DEFAULT_ADDR.to_owned();
    let (mut dir, mut slot, mut name, mut school, mut advertise) = (None, None, None, None, None);
    while let Some(key) = args.next() {
        if matches!(key.as_str(), "--help" | "-h") {
            println!("{HELP}");
            return Ok(None);
        }
        let value = args.next().ok_or_else(|| io::Error::other(HELP))?;
        match key.as_str() {
            "--listen" => listen = value,
            "--host" => dir = Some(PathBuf::from(value)),
            "--advertise" => advertise = Some(value),
            "--create-slot" => slot = Some(value),
            "--name" => name = Some(value),
            "--school" => {
                school = Some(match value.as_str() {
                    "jade" => School::JadeBlade,
                    "mist" => School::MistFan,
                    "stone" => School::StoneStaff,
                    _ => return Err(io::Error::other(HELP)),
                })
            }
            _ => return Err(io::Error::other(HELP)),
        }
    }
    if slot.is_none() && (name.is_some() || school.is_some() || advertise.is_some()) {
        return Err(io::Error::other(HELP));
    }
    let Some(dir) = dir else {
        if slot.is_some() {
            return Err(io::Error::other(HELP));
        }
        return Ok(Some(Options { listen, host: None }));
    };
    wire::private_endpoint(&listen)?;
    if let Some(slot) = slot {
        let invite = Invite::issue(
            slot,
            name.ok_or_else(|| io::Error::other(HELP))?,
            school.ok_or_else(|| io::Error::other(HELP))?,
            advertise.unwrap_or(listen),
        )?;
        let mut host = Host::open(dir, true)?;
        host.create(&invite)?;
        println!(
            "Slot created. Share only invites/{}.json privately with its owner.",
            invite.slot
        );
        return Ok(None);
    }
    Ok(Some(Options {
        listen,
        host: Some(Host::open(dir, false)?),
    }))
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Record {
    name: String,
    progress: Progress,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Ledger {
    schema: u8,
    slots: BTreeMap<String, Record>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    market: Option<Market>,
    #[serde(default, skip_serializing_if = "WorkDeadlines::idle")]
    works: WorkDeadlines,
    #[serde(default, skip_serializing_if = "Directory::is_empty")]
    companies: Directory,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Market {
    phase: RoadPhase,
    expires_ms: u64,
}

// No live server IDs or NPC timetable are durable. Absolute UTC deadlines
// count time while the host is offline, without rewriting a countdown at 20 Hz.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct WorkDeadlines {
    nodes_until_ms: [u64; 4],
    commission_until_ms: u64,
}

impl WorkDeadlines {
    fn idle(&self) -> bool {
        *self == Self::default()
    }

    fn resume(self, now: u64) -> WorksView {
        let remaining = |end: u64, limit: u16| {
            end.saturating_sub(now)
                .div_ceil(TICK_MS)
                .min(u64::from(limit)) as u16
        };
        WorksView {
            depleted: self.nodes_until_ms.map(|end| remaining(end, REGROW_TICKS)),
            commission_ticks: remaining(self.commission_until_ms, COMMISSION_TICKS),
            ..WorksView::default()
        }
    }

    fn next(mut self, before: &WorksView, after: &WorksView) -> io::Result<Self> {
        fn advance(deadline: &mut u64, old: u16, new: u16) -> io::Result<()> {
            if new == 0 {
                *deadline = 0;
            }
            // Also catches a new claim on the first tick of availability,
            // for which the server never observes an intermediate zero.
            else if new > old || *deadline == 0 {
                *deadline = now_ms()?.saturating_add(u64::from(new) * TICK_MS);
            }
            Ok(())
        }
        for (i, deadline) in self.nodes_until_ms.iter_mut().enumerate() {
            advance(deadline, before.depleted[i], after.depleted[i])?;
        }
        advance(
            &mut self.commission_until_ms,
            before.commission_ticks,
            after.commission_ticks,
        )?;
        Ok(self)
    }
}

// A changed workshop inventory must carry the exact next committed receipt,
// not an inferred guess based on the net change to coins or materials. The
// simulation accepts at most one work intent per player per tick. A trade
// always has its own immediate checkpoint outside the simulation tick.
fn valid_work_transition(before: &Inventory, after: &Inventory) -> bool {
    before == after || before.valid_successor(after)
}

const TICK_MS: u64 = (lantern_vale::world::TICK * 1_000.) as u64;

fn now_ms() -> io::Result<u64> {
    Ok(SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| io::Error::other("Check host system clock."))?
        .as_millis() as u64)
}

pub struct Host {
    dir: PathBuf,
    _lock: File,
    ledger: Ledger,
    previous_works: WorksView,
    keys: BTreeMap<String, Invite>,
    active: BTreeMap<u64, String>,
    pub parties: party::Parties,
    pub trades: trades::Trades,
    pub council: council::Council,
}

impl Host {
    fn open(dir: PathBuf, create: bool) -> io::Result<Self> {
        if create {
            private_dir(&dir)?;
        }
        let lock = private_file(&dir.join("world.lock"), false)?;
        lock.try_lock()
            .map_err(|_| io::Error::other("Stop the other host using this directory first."))?;
        let path = dir.join("progress.json");
        let ledger = match File::open(path) {
            Ok(file) => {
                let mut buf = Vec::new();
                file.take(RECORD_LIMIT + 1).read_to_end(&mut buf)?;
                if buf.len() as u64 > RECORD_LIMIT {
                    return Err(invalid());
                }
                serde_json::from_slice::<Ledger>(&buf).map_err(|_| invalid())?
            }
            Err(e)
                if e.kind() == io::ErrorKind::NotFound
                    && create
                    && !dir.join("keys").try_exists()? =>
            {
                Ledger {
                    schema: 1,
                    slots: BTreeMap::new(),
                    market: None,
                    works: WorkDeadlines::default(),
                    companies: Directory::default(),
                }
            }
            Err(_) => return Err(invalid()),
        };
        if ledger.schema != 1
            || ledger.slots.len() > MAX_SLOTS
            || (!create && ledger.slots.is_empty())
            || !ledger
                .companies
                .valid_at(now_ms()?, |s| ledger.slots.contains_key(s))
        {
            return Err(invalid());
        }
        let mut keys = BTreeMap::new();
        for (slot, record) in &ledger.slots {
            if !wire::valid_slot(slot) {
                return Err(invalid());
            }
            let invite = Invite::read(dir.join("keys").join(format!("{slot}.json")))
                .map_err(|_| invalid())?;
            if invite.slot != *slot
                || invite.name != record.name
                || invite.school != record.progress.school
            {
                return Err(invalid());
            }
            // Validate without mutating the live world. Reject save data that
            // solo loading would clamp instead of silently rewriting it.
            let mut check = World::shared();
            let id = check
                .join(&record.name, invite.school)
                .ok_or_else(invalid)?;
            if !check.restore_progress(id, record.progress.clone())
                || check.progress(id).as_ref() != Some(&record.progress)
            {
                return Err(invalid());
            }
            keys.insert(slot.clone(), invite);
        }
        Ok(Self {
            dir,
            _lock: lock,
            ledger,
            previous_works: WorksView::default(),
            keys,
            active: BTreeMap::new(),
            parties: party::Parties::default(),
            trades: trades::Trades::default(),
            council: council::Council::default(),
        })
    }

    fn create(&mut self, invite: &Invite) -> io::Result<()> {
        if self.ledger.slots.len() >= MAX_SLOTS
            || self.ledger.slots.contains_key(&invite.slot)
            || self
                .ledger
                .slots
                .values()
                .any(|r| r.name.eq_ignore_ascii_case(&invite.name))
        {
            return Err(io::Error::other(
                "Choose a unique slot and name (up to 128 host slots).",
            ));
        }
        let file = format!("{}.json", invite.slot);
        let key = self.dir.join("keys").join(&file);
        let exported = self.dir.join("invites").join(&file);
        if key.try_exists()? || exported.try_exists()? {
            return Err(io::Error::other(
                "Existing invitation files will not be overwritten.",
            ));
        }
        let mut world = World::shared();
        let id = world
            .join(&invite.name, invite.school)
            .ok_or_else(invalid)?;
        let progress = world.progress(id).ok_or_else(invalid)?;
        self.ledger.slots.insert(
            invite.slot.clone(),
            Record {
                name: invite.name.clone(),
                progress,
            },
        );
        private_dir(&self.dir.join("keys"))?;
        private_dir(&self.dir.join("invites"))?;
        commit(&key, invite)?;
        commit(&self.dir.join("progress.json"), &self.ledger)?;
        commit(&exported, invite)
    }

    pub fn invite(&self, slot: &str) -> Option<Invite> {
        self.keys.get(slot).cloned()
    }

    pub fn join(&mut self, world: &mut World, slot: &str) -> Result<u64, &'static str> {
        if self.active.values().any(|s| s == slot) {
            return Err("This invited slot is already playing.");
        }
        let record = self
            .ledger
            .slots
            .get(slot)
            .ok_or("Invitation unavailable.")?;
        let id = world
            .join(&record.name, record.progress.school)
            .ok_or("The playtest is full.")?;
        if !world.restore_progress(id, record.progress.clone()) {
            world.leave(id);
            return Err("The host could not restore this slot.");
        }
        world.local_notice(
            id,
            "Private world. Your host saves character progress automatically.",
        );
        self.parties
            .connect(id, record.name.clone(), record.progress.school);
        self.active.insert(id, slot.to_owned());
        Ok(id)
    }

    pub fn leave(&mut self, world: &mut World, id: u64) {
        self.council.disconnect(id);
        self.trades.disconnect(id);
        self.parties.disconnect(world, id);
        self.active.remove(&id);
    }

    pub fn trade(&mut self, world: &mut World, id: u64, action: TradeAction) -> io::Result<()> {
        if !self.active.contains_key(&id) {
            return Ok(());
        }
        let Some(offer) = self.trades.action(world, id, action) else {
            return Ok(());
        };
        let TradeOffer {
            from,
            to,
            give,
            want,
            id,
            ..
        } = offer;
        if !self.active.contains_key(&from) || !self.active.contains_key(&to) {
            self.trades
                .finish(offer, "A traveler disconnected. Nothing exchanged.");
        } else if let Err(reason) = world.settle_trade(from, to, give, want, id) {
            self.trades.finish(offer, reason);
        } else {
            self.save(world, Some(offer))?;
            self.trades
                .finish(offer, "Exchange complete. Receipt saved.");
        }
        Ok(())
    }

    // Spend downtime against the original wall-clock expiry. Never migrate
    // active bundles, carrier IDs, and other in-flight interaction state.
    pub fn restore_world(&mut self, world: &mut World) -> io::Result<()> {
        let now = now_ms()?;
        self.restore_at(world, now);
        let view = self.ledger.works.resume(now);
        if !world.restore_works_watermark(view) {
            return Err(invalid());
        }
        self.previous_works = world.works_watermark();
        self.sync_steward(world, now);
        Ok(())
    }

    pub fn step(&mut self, world: &mut World) -> io::Result<()> {
        // An OS pause must not extend the price benefit at the next purchase.
        self.sync_steward(world, now_ms()?);
        world.step();
        self.parties.step(world);
        self.trades.step(world);
        self.council.step(world);
        self.checkpoint(world)?;
        // A newly earned term only becomes visible after its save succeeds.
        self.sync_steward(world, now_ms()?);
        Ok(())
    }

    fn restore_at(&self, world: &mut World, now: u64) {
        if let Some(market) = &self.ledger.market {
            let ticks = market.expires_ms.saturating_sub(now).div_ceil(TICK_MS);
            world.restore_market_outcome(market.phase, ticks.min(u16::MAX as u64) as u16);
        }
    }

    /// One atomic transaction per changed tick, even for shared rewards.
    /// The room holds back new views until this succeeds; on I/O failure
    /// it stops simulation and disconnects instead of accepting stale saves.
    pub fn checkpoint(&mut self, world: &World) -> io::Result<()> {
        self.save(world, None)
    }

    fn save(&mut self, world: &World, exchange: Option<TradeOffer>) -> io::Result<()> {
        // Record a deadline on phase transition, not a new timer on every
        // save. Otherwise reconnects could indefinitely extend the benefit.
        let outcome = world.market_outcome();
        let mut staged: Option<Ledger> = None;
        let now = now_ms()?;
        if self.ledger.companies.expired(now) {
            staged
                .get_or_insert_with(|| self.ledger.clone())
                .companies
                .expire(now);
        }
        if outcome.map(|(phase, _)| phase) != self.ledger.market.as_ref().map(|m| m.phase) {
            staged.get_or_insert_with(|| self.ledger.clone()).market = match outcome {
                Some((phase, ticks)) => Some(Market {
                    phase,
                    expires_ms: now_ms()?.saturating_add(u64::from(ticks) * TICK_MS),
                }),
                None => None,
            };
        }
        let current = world.works_watermark();
        let deadlines = self.ledger.works.next(&self.previous_works, &current)?;
        if deadlines != self.ledger.works {
            staged.get_or_insert_with(|| self.ledger.clone()).works = deadlines;
        }
        let mut counterparties = 0;
        let mut commissioned = false;
        for (&id, slot) in &self.active {
            let next = world.progress(id).ok_or_else(invalid)?;
            let before = &self.ledger.slots.get(slot).ok_or_else(invalid)?.progress;
            if *before == next {
                continue;
            }
            if !valid_work_transition(&before.works, &next.works) {
                return Err(invalid());
            }
            if before.works != next.works {
                let latest = next.works.receipts.last().ok_or_else(invalid)?;
                // Only a validated, exact successor can advance company
                // standing. A resumed receipt is never a new sale.
                if latest.action == WorkAction::DeliverLantern {
                    // One shared order per refresh. The payment, new order
                    // deadline and consumed kit must agree before attribution.
                    if commissioned
                        || current.commission_ticks != COMMISSION_TICKS
                        || self.previous_works.commission_ticks > 1
                        || next
                            .coins
                            .checked_sub(before.coins)
                            .is_none_or(|delta| delta < u32::from(latest.amount))
                    {
                        return Err(invalid());
                    }
                    commissioned = true;
                    staged
                        .get_or_insert_with(|| self.ledger.clone())
                        .companies
                        .record_commission(slot, now);
                }
                if let WorkAction::Barter {
                    id: deal,
                    give,
                    want,
                } = latest.action
                {
                    let Some(offer) = exchange else {
                        return Err(invalid());
                    };
                    if offer.id != deal || before.coins != next.coins {
                        return Err(invalid());
                    }
                    if id == offer.from && (give, want) == (offer.give, offer.want) {
                        counterparties |= 1;
                    } else if id == offer.to && (give, want) == (offer.want, offer.give) {
                        counterparties |= 2;
                    } else {
                        return Err(invalid());
                    }
                }
            }
            let pending = staged.get_or_insert_with(|| self.ledger.clone());
            pending.slots.get_mut(slot).ok_or_else(invalid)?.progress = next;
        }
        // Never publish one side alone, even if the simulation regresses.
        if exchange.is_some() && counterparties != 3 {
            return Err(invalid());
        }
        // Swap the in-memory ledger only after the new file has been synced
        // and atomically renamed. An I/O error must not mark the tick saved.
        if let Some(pending) = staged {
            self.install(pending)?;
        }
        self.previous_works = current;
        Ok(())
    }

    fn install(&mut self, pending: Ledger) -> io::Result<()> {
        if !pending
            .companies
            .valid(|slot| pending.slots.contains_key(slot))
        {
            return Err(invalid());
        }
        commit(&self.dir.join("progress.json"), &pending)?;
        self.ledger = pending;
        Ok(())
    }
}

fn invalid() -> io::Error {
    io::Error::other(
        "Missing or invalid private host data. Check keys and progress.json. No automatic reset.",
    )
}

fn private_dir(path: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder.recursive(true).create(path)
}

fn private_file(path: &Path, exclusive: bool) -> io::Result<File> {
    let mut options = OpenOptions::new();
    #[cfg(unix)]
    options.mode(0o600);
    options
        .read(true)
        .write(true)
        .create(!exclusive)
        .create_new(exclusive)
        .truncate(false)
        .open(path)
}

fn commit(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let bytes = serde_json::to_vec(value).map_err(|_| invalid())?;
    if bytes.len() as u64 > RECORD_LIMIT {
        return Err(invalid());
    }
    let suffix = wire::random_nonce()?;
    let temporary = path.with_extension(format!(
        "{:016x}.pending",
        u64::from_le_bytes(suffix[..8].try_into().unwrap())
    ));
    let mut tmp = private_file(&temporary, true)?;
    let result = (|| {
        tmp.write_all(&bytes)?;
        tmp.sync_all()?;
        drop(tmp);
        fs::rename(&temporary, path)?;
        #[cfg(unix)]
        File::open(path.parent().ok_or_else(invalid)?)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_market_spends_downtime_and_expiry_clears_the_ledger() {
        let nonce = wire::random_nonce().unwrap();
        let directory = std::env::temp_dir().join(format!(
            "vale-market-{:016x}",
            u64::from_le_bytes(nonce[..8].try_into().unwrap())
        ));
        fs::create_dir(&directory).unwrap();
        let mut host = Host::open(directory.clone(), true).unwrap();
        let invite = Invite::issue(
            "lian".into(),
            "Lian".into(),
            School::MistFan,
            wire::DEFAULT_ADDR.into(),
        )
        .unwrap();
        host.create(&invite).unwrap();
        for phase in [RoadPhase::Restored, RoadPhase::Shortage] {
            let mut first = World::shared();
            first.restore_market_outcome(phase, 200);
            host.checkpoint(&first).unwrap();
            let end = host.ledger.market.as_ref().unwrap().expires_ms;
            first.step();
            host.checkpoint(&first).unwrap();
            drop(host);
            host = Host::open(directory.clone(), false).unwrap();
            assert_eq!(host.ledger.market.as_ref().unwrap().expires_ms, end);
            let mut resumed = World::shared();
            host.restore_at(&mut resumed, end - 5 * TICK_MS);
            assert_eq!(resumed.market_outcome(), Some((phase, 5)));
            assert!(resumed.view(0).road_event.carriers.is_empty());
            let mut late = World::shared();
            host.restore_at(&mut late, end);
            assert!(late.market_outcome().is_none());
            for _ in 0..5 {
                resumed.step();
                host.checkpoint(&resumed).unwrap();
            }
            drop(host);
            host = Host::open(directory.clone(), false).unwrap();
            assert!(host.ledger.market.is_none());
        }
        drop(host);
        fs::remove_dir_all(directory).unwrap();
    }
}

#[cfg(test)]
mod work_tests {
    use super::*;
    use lantern_vale::works::{Gathering, NODES, RECEIPT_CAP, WorkAction};

    #[test]
    fn regrowth_and_order_expiry_spend_downtime_without_rewriting_live_timers() {
        let before = WorksView::default();
        let open = WorksView {
            depleted: [10, 0, 0, 20],
            commission_ticks: 50,
            cycle_tick: 12,
        };
        let deadlines = WorkDeadlines::default().next(&before, &open).unwrap();
        let elapsed = WorksView {
            depleted: [9, 0, 0, 19],
            commission_ticks: 49,
            cycle_tick: 13,
        };
        assert_eq!(deadlines.next(&open, &elapsed).unwrap(), deadlines);
        let expiry = deadlines.nodes_until_ms[0];
        let restored = deadlines.resume(expiry - 3 * TICK_MS);
        assert_eq!(restored.depleted[0], 3);
        assert_eq!(restored.cycle_tick, 0);
        assert_eq!(deadlines.resume(expiry).depleted[0], 0);
        assert_eq!(
            deadlines
                .resume(deadlines.commission_until_ms)
                .commission_ticks,
            0
        );
        assert_eq!(
            deadlines.next(&elapsed, &before).unwrap(),
            WorkDeadlines::default()
        );
        let recut = WorksView {
            depleted: [REGROW_TICKS, 0, 0, 18],
            commission_ticks: 48,
            cycle_tick: 14,
        };
        let updated = deadlines.next(&elapsed, &recut).unwrap();
        assert!(updated.nodes_until_ms[0] > deadlines.nodes_until_ms[0]);
        assert_eq!(updated.commission_until_ms, deadlines.commission_until_ms);
    }

    #[test]
    fn receipt_ring_advances_exactly_one_real_transaction_at_a_time() {
        let mut gathering = Gathering::default();
        let mut inventory = Inventory::default();
        let (mut hp, mut silver) = (100, 0);
        for seq in 1..=RECEIPT_CAP + 2 {
            let previous = inventory.clone();
            gathering
                .apply(
                    &mut inventory,
                    NODES[0].at,
                    &mut hp,
                    100,
                    &mut silver,
                    WorkAction::Gather(0),
                )
                .unwrap();
            assert!(valid_work_transition(&previous, &inventory));
            assert_eq!(inventory.seq(), seq as u64);
            assert_eq!(inventory.receipts.len(), seq.min(RECEIPT_CAP));
            for _ in 0..REGROW_TICKS {
                gathering.step();
            }
        }
        assert!(!valid_work_transition(&Inventory::default(), &inventory));
        let mut broken = inventory.clone();
        broken.receipts[0].seq += 1;
        assert!(!valid_work_transition(&inventory, &broken));
    }

    #[test]
    fn failed_atomic_save_keeps_the_last_committed_image_and_allows_exact_retry() {
        let nonce = wire::random_nonce().unwrap();
        let directory = std::env::temp_dir().join(format!(
            "vale-works-{:016x}",
            u64::from_le_bytes(nonce[..8].try_into().unwrap())
        ));
        fs::create_dir(&directory).unwrap();
        let mut host = Host::open(directory.clone(), true).unwrap();
        let invite = Invite::issue(
            "ren".into(),
            "Ren".into(),
            School::MistFan,
            wire::DEFAULT_ADDR.into(),
        )
        .unwrap();
        host.create(&invite).unwrap();
        let mut world = World::shared();
        host.restore_world(&mut world).unwrap();
        let id = host.join(&mut world, "ren").unwrap();
        let mut progress = world.progress(id).unwrap();
        let mut hp = 100;
        Gathering::default()
            .apply(
                &mut progress.works,
                NODES[0].at,
                &mut hp,
                100,
                &mut progress.coins,
                WorkAction::Gather(0),
            )
            .unwrap();
        assert!(world.restore_progress(id, progress.clone()));
        let path = directory.join("progress.json");
        let prior = fs::read(&path).unwrap();
        // Test-only write destination that is a file, not a directory.
        host.dir = path.clone();
        assert!(host.checkpoint(&world).is_err());
        assert_eq!(fs::read(&path).unwrap(), prior);
        assert!(host.ledger.slots["ren"].progress.works.is_empty());
        host.dir = directory.clone();
        host.checkpoint(&world).unwrap();
        host.checkpoint(&world).unwrap();
        drop(host);
        let host = Host::open(directory.clone(), false).unwrap();
        assert_eq!(host.ledger.slots["ren"].progress, progress);
        drop(host);
        fs::remove_dir_all(directory).unwrap();
    }
}
