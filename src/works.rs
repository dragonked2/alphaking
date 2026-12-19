//! Reedbank Works. The world owns one gathering clock; each traveler owns
//! four bounded stacks and their own rolling receipts. The request contains
//! only intent. Position, wallet, health and availability come from the host.
use crate::{
    navigation::clear_path,
    trade::{Item, MAX_QTY, Stack},
    world::{Point, TICK, TRADER},
};
use serde::{Deserialize, Deserializer, Serialize};

pub const BENCH: Point = Point::new(490., 940.);
pub const COMMISSION: Point = TRADER;
pub const USE_RADIUS: f32 = 30.;
pub const STACK_CAP: u8 = 12;
pub const RECEIPT_CAP: usize = 8;
pub const COMPRESS_HP: u16 = 35;
pub const COMMISSION_SILVER: u32 = 12;
pub const REGROW_TICKS: u16 = (18. / TICK) as u16;
pub const COMMISSION_TICKS: u16 = (60. / TICK) as u16;
pub const POTTER_NAME: &str = "Potter Yue";
pub const POTTER_BENCH: Point = Point::new(472., 903.);
pub const POTTER_TURN: Point = Point::new(498., 898.);
pub const KILN: Point = Point::new(533., 905.);
pub const CYCLE_TICKS: u16 = (70. / TICK) as u16;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Resource {
    RiverReed,
    KilnClay,
}
impl Resource {
    pub const fn name(self) -> &'static str {
        match self {
            Self::RiverReed => "River Reed",
            Self::KilnClay => "Kiln Clay",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Node {
    pub id: u8,
    pub at: Point,
    pub resource: Resource,
}

// IDs are stable receipt provenance, not IDs allocated by a renderer.
pub const NODES: [Node; 4] = [
    Node {
        id: 0,
        at: Point::new(410., 890.),
        resource: Resource::RiverReed,
    },
    Node {
        id: 1,
        at: Point::new(410., 982.),
        resource: Resource::RiverReed,
    },
    Node {
        id: 2,
        at: Point::new(572., 890.),
        resource: Resource::KilnClay,
    },
    Node {
        id: 3,
        at: Point::new(572., 982.),
        resource: Resource::KilnClay,
    },
];

pub fn near(at: Point, landmark: Point) -> bool {
    at.distance(landmark) <= USE_RADIUS && clear_path(at, landmark)
}

pub fn node_at(at: Point) -> Option<Node> {
    NODES.into_iter().find(|node| near(at, node.at))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Recipe {
    LinenCompress,
    KilnLantern,
}
impl Recipe {
    pub const ALL: [Self; 2] = [Self::LinenCompress, Self::KilnLantern];
    pub const fn name(self) -> &'static str {
        match self {
            Self::LinenCompress => "Linen Compress",
            Self::KilnLantern => "Kiln Lantern Kit",
        }
    }
    /// River Reed, Kiln Clay; each successful craft yields one item.
    pub const fn cost(self) -> (u8, u8) {
        match self {
            Self::LinenCompress => (2, 0),
            Self::KilnLantern => (1, 2),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum WorkAction {
    Gather(u8),
    Craft(Recipe),
    UseCompress,
    DeliverLantern,
    /// Journal only. Not a work command. The invited host resolves the
    /// two parties' consent and commits both opposite receipts together.
    Barter {
        id: u64,
        give: Stack,
        want: Stack,
    },
}

/// Saved receipts and player inputs share the historical work action format.
/// Only receipts may contain a completed exchange.
pub fn deserialize_input_work<'de, D: Deserializer<'de>>(
    de: D,
) -> Result<Option<WorkAction>, D::Error> {
    let action = Option::<WorkAction>::deserialize(de)?;
    if matches!(action, Some(WorkAction::Barter { .. })) {
        return Err(serde::de::Error::custom("Barter is not a workshop input."));
    }
    Ok(action)
}

const fn slot(item: Item) -> usize {
    match item {
        Item::Reed => 0,
        Item::Clay => 1,
        Item::Compress => 2,
        Item::LanternKit => 3,
    }
}

impl WorkAction {
    /// Use one ledger for forward transactions and reverse save validation.
    fn deltas(self) -> Option<[i16; 4]> {
        Some(match self {
            Self::Gather(id) => match NODES.get(usize::from(id))?.resource {
                Resource::RiverReed => [1, 0, 0, 0],
                Resource::KilnClay => [0, 1, 0, 0],
            },
            Self::Craft(recipe) => {
                let (r, c) = recipe.cost();
                [
                    -i16::from(r),
                    -i16::from(c),
                    i16::from(recipe == Recipe::LinenCompress),
                    i16::from(recipe == Recipe::KilnLantern),
                ]
            }
            Self::UseCompress => [0, 0, -1, 0],
            Self::DeliverLantern => [0, 0, 0, -1],
            Self::Barter { id, give, want } => {
                if id == 0 || !give.valid() || !want.valid() || give.item == want.item {
                    return None;
                }
                let mut delta = [0; 4];
                delta[slot(give.item)] = -i16::from(give.qty);
                delta[slot(want.item)] = i16::from(want.qty);
                delta
            }
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    pub seq: u64,
    pub action: WorkAction,
    /// Units acquired, actual health restored, or silver received.
    pub amount: u16,
}
impl Receipt {
    fn valid_amount(self) -> bool {
        match self.action {
            WorkAction::Gather(_) | WorkAction::Craft(_) => self.amount == 1,
            WorkAction::UseCompress => (1..=COMPRESS_HP).contains(&self.amount),
            WorkAction::DeliverLantern => u32::from(self.amount) == COMMISSION_SILVER,
            WorkAction::Barter { want, .. } => self.amount == u16::from(want.qty),
        }
    }

    pub fn label(&self) -> String {
        match self.action {
            WorkAction::Gather(id) => NODES.get(usize::from(id)).map_or_else(
                || "Unknown gathering site".into(),
                |n| format!("+1 {} · Site {}", n.resource.name(), u16::from(id) + 1),
            ),
            WorkAction::Craft(recipe) => format!("Made {}", recipe.name()),
            WorkAction::UseCompress => format!("Compress · +{} HP", self.amount),
            WorkAction::DeliverLantern => format!("Wen’s order · +{} silver", self.amount),
            WorkAction::Barter { give, want, .. } => format!(
                "Trade · -{} {}  +{} {}",
                give.qty,
                give.item.name(),
                want.qty,
                want.item.name()
            ),
        }
    }
}

/// Only evicted exchanges enter this fixed-size summary. Ordinary v0.23
/// journals have no summary, so their serialized representation is unchanged.
/// This is a consistency check, not proof of the other party's consent: the
/// host checks that independently before its atomic two-player checkpoint.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct TradeTotals {
    deals: u64,
    sent: [u64; 4],
    received: [u64; 4],
}

impl TradeTotals {
    fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    fn absorb(&mut self, action: WorkAction) -> Option<()> {
        if let WorkAction::Barter { give, want, .. } = action {
            self.deals = self.deals.checked_add(1)?;
            let sent = &mut self.sent[slot(give.item)];
            *sent = sent.checked_add(u64::from(give.qty))?;
            let received = &mut self.received[slot(want.item)];
            *received = received.checked_add(u64::from(want.qty))?;
        }
        Some(())
    }

    /// Reverse omitted transfers to recover the net production from ordinary
    /// actions. A negative value is legitimate: a received item may have been
    /// consumed or used in a recipe before leaving the visible journal.
    fn valid_prefix(&self, seq: u64, stock: [i16; 4]) -> bool {
        if self.deals != 0 && self.deals >= seq {
            return false; // must gather at least one item before trading
        }
        let deals = i128::from(self.deals);
        let cap = i128::from(MAX_QTY);
        let mut net = stock.map(i128::from);
        let mut sent_min = 0;
        let mut received_min = 0;
        for (i, quantity) in net.iter_mut().enumerate() {
            let out = i128::from(self.sent[i]);
            let incoming = i128::from(self.received[i]);
            let offers = (out + cap - 1) / cap;
            let requests = (incoming + cap - 1) / cap;
            if offers + requests > deals {
                return false; // one item cannot be on both sides of a deal
            }
            sent_min += offers;
            received_min += requests;
            *quantity += out - incoming;
        }
        if sent_min > deals
            || received_min > deals
            || self.sent.into_iter().map(i128::from).sum::<i128>() < deals
            || self.received.into_iter().map(i128::from).sum::<i128>() < deals
        {
            return false;
        }
        let [reed, clay, compresses, kits] = net;
        // Each compress represents 2 reeds and a craft, each kit represents
        // 1 reed, 2 clay and a craft. Completed uses and sales account for
        // 4 and 5 actions respectively, even if ingredients came by trade.
        let spent = i128::from(seq) - deals - (reed + clay + 3 * compresses + 4 * kits);
        // For total clay gathers to be nonnegative, at least this many sales
        // are needed. The feasible sales counts are spaced four apart. Taking
        // the smallest one maximizes both compress crafts and reed gathers.
        let minimum_sales = (0.max((1 - clay) / 2) - kits).max(0);
        let sales = minimum_sales + (spent - minimum_sales).rem_euclid(4);
        let uses = (spent - 5 * sales) / 4;
        let made = compresses + uses;
        uses >= 0 && made >= 0 && reed + 2 * made + kits + sales >= 0
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Inventory {
    pub reed: u8,
    pub clay: u8,
    pub compresses: u8,
    pub kits: u8,
    pub seq: u64,
    pub receipts: Vec<Receipt>,
    #[serde(skip_serializing_if = "TradeTotals::is_empty")]
    trade_totals: TradeTotals,
}

impl Inventory {
    pub fn seq(&self) -> u64 {
        self.seq
    }

    pub fn quantity(&self, item: Item) -> u8 {
        [self.reed, self.clay, self.compresses, self.kits][slot(item)]
    }

    /// Also used for save omission. An empty bag that still has history must
    /// never lose its persisted sequence number.
    pub fn is_empty(&self) -> bool {
        self == &Self::default()
    }

    fn stock(&self) -> [i16; 4] {
        [self.reed, self.clay, self.compresses, self.kits].map(i16::from)
    }

    fn permitted(stock: [i16; 4]) -> bool {
        stock
            .into_iter()
            .all(|n| (0..=i16::from(STACK_CAP)).contains(&n))
    }

    /// Check every retained transition, not just the newest serial number.
    /// Before the ring filled there was no stock. After rollover the omitted
    /// prefix must still account for the materials needed to make each item.
    pub fn valid(&self) -> bool {
        let mut stock = self.stock();
        if !Self::permitted(stock)
            || self.receipts.len() != self.seq.min(RECEIPT_CAP as u64) as usize
        {
            return false;
        }
        let mut seq = self.seq;
        for (i, r) in self.receipts.iter().enumerate().rev() {
            if r.seq != seq || !r.valid_amount() {
                return false;
            }
            if let WorkAction::Barter { id, .. } = r.action
                && self.receipts[..i].iter().any(|prior|
                    matches!(prior.action, WorkAction::Barter { id: other, .. } if id == other))
            {
                return false;
            }
            let Some(delta) = r.action.deltas() else {
                return false;
            };
            for (s, d) in stock.iter_mut().zip(delta) {
                *s -= d;
            }
            if !Self::permitted(stock) {
                return false;
            }
            seq -= 1;
        }
        self.trade_totals.valid_prefix(seq, stock)
    }

    /// Stage one exact receipt and its inventory delta. Never mutate a live
    /// bag until *all* other effects (including the second bag) are valid.
    fn stage(&self, action: WorkAction, amount: u16) -> Result<Self, &'static str> {
        if !self.valid() {
            return Err("Check your workshop inventory.");
        }
        let seq = self.seq.checked_add(1).ok_or("Workshop journal is full.")?;
        let delta = action.deltas().ok_or("Invalid workshop terms.")?;
        if let WorkAction::Barter { id, .. } = action
            && self
                .receipts
                .iter()
                .any(|r| matches!(r.action, WorkAction::Barter { id: other, .. } if id == other))
        {
            return Err("That exchange has already settled.");
        }
        let mut stock = self.stock();
        for (s, d) in stock.iter_mut().zip(delta) {
            *s += d;
        }
        if stock.iter().any(|&s| s < 0) {
            return Err("Not enough items in stock.");
        }
        if !Self::permitted(stock) {
            return Err("That stack is full. Use or deliver some first.");
        }
        let mut next = self.clone();
        if next.receipts.len() == RECEIPT_CAP {
            let oldest = next.receipts.remove(0);
            next.trade_totals
                .absorb(oldest.action)
                .ok_or("Workshop journal is full.")?;
        }
        [next.reed, next.clay, next.compresses, next.kits] = stock.map(|v| v as u8);
        next.receipts.push(Receipt {
            seq,
            action,
            amount,
        });
        next.seq = seq;
        if !next.valid() {
            return Err("Workshop receipt did not balance.");
        }
        Ok(next)
    }

    /// Host checkpoint guard: require exact stock, retained entries and
    /// prefix totals, not only a plausible sequence number.
    pub fn valid_successor(&self, next: &Self) -> bool {
        next.receipts.last().is_some_and(|r| {
            self.stage(r.action, r.amount)
                .is_ok_and(|expected| &expected == next)
        })
    }
}

/// Apply an approved two-sided exchange; no world clocks or wallet effects.
/// The host owns consent, distance, expiry and the one-use offer ID.
pub fn barter(
    a: &mut Inventory,
    b: &mut Inventory,
    give: Stack,
    want: Stack,
    id: u64,
) -> Result<(), &'static str> {
    let left = a.stage(WorkAction::Barter { id, give, want }, u16::from(want.qty))?;
    let right = b.stage(
        WorkAction::Barter {
            id,
            give: want,
            want: give,
        },
        u16::from(give.qty),
    )?;
    (*a, *b) = (left, right);
    Ok(())
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PotterPhase {
    Bench,
    ToKiln,
    Kiln,
    Returning,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WorksView {
    pub depleted: [u16; 4],
    pub commission_ticks: u16,
    pub cycle_tick: u16,
}
impl WorksView {
    pub fn ready(&self, id: u8) -> bool {
        self.depleted.get(usize::from(id)) == Some(&0)
    }
    pub fn potter_phase(&self) -> PotterPhase {
        match self.cycle_tick % CYCLE_TICKS {
            0..500 => PotterPhase::Bench,
            500..600 => PotterPhase::ToKiln,
            600..1300 => PotterPhase::Kiln,
            _ => PotterPhase::Returning,
        }
    }
    pub fn phase_ticks_left(&self) -> u16 {
        let end = match self.potter_phase() {
            PotterPhase::Bench => 500,
            PotterPhase::ToKiln => 600,
            PotterPhase::Kiln => 1300,
            PotterPhase::Returning => CYCLE_TICKS,
        };
        end - self.cycle_tick % CYCLE_TICKS
    }
    /// Everyone sees the same craftsperson. The bench is self-service even
    /// while Yue tends the kiln. Follow the aisle at constant walking speed.
    pub fn potter_at(&self) -> Point {
        let progress = match self.potter_phase() {
            PotterPhase::Bench => return POTTER_BENCH,
            PotterPhase::Kiln => return KILN,
            PotterPhase::ToKiln => 1. - f32::from(self.phase_ticks_left()) / 100.,
            PotterPhase::Returning => f32::from(self.phase_ticks_left()) / 100.,
        };
        let first = POTTER_BENCH.distance(POTTER_TURN);
        let second = POTTER_TURN.distance(KILN);
        let traveled = progress * (first + second);
        let (a, b, t) = if traveled < first {
            (POTTER_BENCH, POTTER_TURN, traveled / first)
        } else {
            (POTTER_TURN, KILN, (traveled - first) / second)
        };
        Point::new(a.x + (b.x - a.x) * t, a.z + (b.z - a.z) * t)
    }
}

#[derive(Debug, Default)]
pub struct Gathering {
    state: WorksView,
}

impl Gathering {
    pub fn view(&self) -> WorksView {
        self.state
    }

    pub fn restore(state: WorksView) -> Result<Self, &'static str> {
        if state.depleted.iter().any(|&ticks| ticks > REGROW_TICKS)
            || state.commission_ticks > COMMISSION_TICKS
            || state.cycle_tick >= CYCLE_TICKS
        {
            return Err("Invalid Reedbank Works timer.");
        }
        Ok(Self { state })
    }

    pub fn restore_depleted(&mut self, remaining: [u16; 4]) {
        self.state.depleted = remaining.map(|ticks| ticks.min(REGROW_TICKS));
    }

    pub fn step(&mut self) {
        for ticks in &mut self.state.depleted {
            *ticks = ticks.saturating_sub(1);
        }
        self.state.commission_ticks = self.state.commission_ticks.saturating_sub(1);
        self.state.cycle_tick = (self.state.cycle_tick + 1) % CYCLE_TICKS;
    }

    /// Validate the entire exchange before mutating shared availability,
    /// inventory, health or wallet. A rejected request leaves no receipt.
    pub fn apply(
        &mut self,
        bag: &mut Inventory,
        at: Point,
        hp: &mut u16,
        max_hp: u16,
        coins: &mut u32,
        action: WorkAction,
    ) -> Result<String, &'static str> {
        if *hp == 0 || *hp > max_hp {
            return Err("Recover before using supplies.");
        }
        let amount = match action {
            WorkAction::Gather(id) => {
                let node = NODES
                    .get(usize::from(id))
                    .ok_or("Unknown gathering site.")?;
                if !near(at, node.at) {
                    return Err("Move closer to the gathering site.");
                }
                if !self.state.ready(id) {
                    return Err("This site is regrowing.");
                }
                1
            }
            WorkAction::Craft(recipe) => {
                if !near(at, BENCH) {
                    return Err("Craft at the Reedbank workbench.");
                }
                let (reed, clay) = recipe.cost();
                if bag.reed < reed || bag.clay < clay {
                    return Err("Gather the missing ingredients first.");
                }
                1
            }
            WorkAction::UseCompress => {
                if bag.compresses == 0 {
                    return Err("Craft a Linen Compress at Reedbank Works.");
                }
                if *hp == max_hp {
                    return Err("Health is full. Compress saved.");
                }
                (max_hp - *hp).min(COMPRESS_HP)
            }
            WorkAction::DeliverLantern => {
                if !near(at, COMMISSION) {
                    return Err("Deliver the kit to Merchant Wen.");
                }
                if bag.kits == 0 {
                    return Err("Craft a Kiln Lantern Kit first.");
                }
                if self.state.commission_ticks > 0 {
                    return Err("Wen’s lantern order is already filled.");
                }
                if *coins > 1_000_000 - COMMISSION_SILVER {
                    return Err("Make room in your silver purse.");
                }
                COMMISSION_SILVER as u16
            }
            WorkAction::Barter { .. } => {
                return Err("Confirm the exchange with the other traveler.");
            }
        };
        let next = bag.stage(action, amount)?;
        match action {
            WorkAction::Gather(id) => self.state.depleted[usize::from(id)] = REGROW_TICKS,
            WorkAction::Craft(_) => {}
            WorkAction::UseCompress => *hp += amount,
            WorkAction::DeliverLantern => {
                *coins += COMMISSION_SILVER;
                self.state.commission_ticks = COMMISSION_TICKS;
            }
            WorkAction::Barter { .. } => return Err("Barter is not a workshop input."),
        }
        let label = next.receipts.last().expect("staged receipt").label();
        *bag = next;
        Ok(label)
    }
}

#[cfg(test)]
mod tests {
    use super::Recipe::*;
    use super::WorkAction::*;
    use super::*;
    use crate::world::SPAWN;

    fn advance(g: &mut Gathering, ticks: u16) {
        for _ in 0..ticks {
            g.step();
        }
    }

    #[derive(Debug, Clone, PartialEq)]
    struct Traveler {
        bag: Inventory,
        hp: u16,
        silver: u32,
    }

    impl Traveler {
        fn new() -> Self {
            Self {
                bag: Inventory::default(),
                hp: 100,
                silver: 0,
            }
        }
        fn commit(&mut self, g: &mut Gathering, action: WorkAction) {
            let at = match action {
                Gather(id) => NODES[usize::from(id)].at,
                Craft(_) => BENCH,
                UseCompress => SPAWN,
                DeliverLantern => COMMISSION,
                Barter { .. } => panic!("barter must be approved by both parties"),
            };
            let seq = self.bag.seq() + 1;
            let label = g
                .apply(
                    &mut self.bag,
                    at,
                    &mut self.hp,
                    100,
                    &mut self.silver,
                    action,
                )
                .unwrap();
            let r = self.bag.receipts.last().unwrap();
            assert_eq!((r.seq, r.action, r.label()), (seq, action, label));
            assert_eq!(self.bag.seq(), seq);
            assert!(self.bag.valid());
        }
        fn rejects(&mut self, g: &mut Gathering, at: Point, action: WorkAction) {
            let before = (self.clone(), g.view());
            assert!(
                g.apply(
                    &mut self.bag,
                    at,
                    &mut self.hp,
                    100,
                    &mut self.silver,
                    action
                )
                .is_err()
            );
            assert_eq!((self.clone(), g.view()), before);
        }
        fn make_kit(&mut self, g: &mut Gathering) {
            for action in [Gather(0), Gather(2), Gather(3), Craft(KilnLantern)] {
                self.commit(g, action);
            }
        }
    }

    #[test]
    fn sites_are_distinct_local_and_shared_until_the_exact_regrowth_tick() {
        let mut g = Gathering::default();
        let (mut a, mut b) = (Traveler::new(), Traveler::new());
        for (i, n) in NODES.into_iter().enumerate() {
            assert_eq!(usize::from(n.id), i);
            assert_eq!(node_at(n.at), Some(n));
            assert!(
                NODES[..i]
                    .iter()
                    .all(|m| m.at.distance(n.at) > 2. * USE_RADIUS)
            );
        }
        let p = NODES[0].at;
        assert!(near(Point::new(p.x - USE_RADIUS, p.z), p));
        assert!(!near(Point::new(p.x - USE_RADIUS - 0.1, p.z), p));
        assert!(!g.view().ready(255));
        a.rejects(&mut g, p, Gather(255));
        a.rejects(&mut g, p, Gather(1));
        a.rejects(&mut g, Point::new(f32::NAN, p.z), Gather(0));
        a.commit(&mut g, Gather(0));
        assert_eq!(g.view().depleted, [REGROW_TICKS, 0, 0, 0]);
        b.rejects(&mut g, p, Gather(0));
        b.commit(&mut g, Gather(2));
        advance(&mut g, REGROW_TICKS - 1);
        b.rejects(&mut g, p, Gather(0));
        g.step();
        b.commit(&mut g, Gather(0));
        assert_eq!((a.bag.stock(), b.bag.stock()), ([1, 0, 0, 0], [1, 1, 0, 0]));
    }

    #[test]
    fn compress_is_consumed_only_for_real_healing_out_in_the_field() {
        let mut g = Gathering::default();
        let mut a = Traveler::new();
        a.commit(&mut g, Gather(0));
        a.rejects(&mut g, BENCH, Craft(LinenCompress));
        a.commit(&mut g, Gather(1));
        a.rejects(&mut g, SPAWN, Craft(LinenCompress));
        a.rejects(&mut g, BENCH, Craft(KilnLantern));
        a.commit(&mut g, Craft(LinenCompress));
        assert_eq!(a.bag.stock(), [0, 0, 1, 0]);
        for hp in [0, 100, 101] {
            a.hp = hp;
            a.rejects(&mut g, SPAWN, UseCompress);
        }
        a.hp = 97;
        a.commit(&mut g, UseCompress);
        assert_eq!((a.hp, a.bag.receipts[3].amount), (100, 3));
        assert_eq!(a.bag.stock(), [0; 4]);
        assert!(!a.bag.is_empty()); // retain journal even when all stock is spent
        a.hp = 40;
        a.rejects(&mut g, SPAWN, UseCompress);
        advance(&mut g, REGROW_TICKS);
        for action in [Gather(0), Gather(1), Craft(LinenCompress), UseCompress] {
            a.commit(&mut g, action);
        }
        assert_eq!(
            (a.hp, a.bag.receipts[7].amount),
            (40 + COMPRESS_HP, COMPRESS_HP)
        );
    }

    #[test]
    fn wen_pays_once_per_shared_order_without_overflow_or_consuming_on_failure() {
        let mut g = Gathering::default();
        let (mut a, mut b) = (Traveler::new(), Traveler::new());
        a.rejects(&mut g, COMMISSION, DeliverLantern);
        a.make_kit(&mut g);
        assert_eq!(a.bag.stock(), [0, 0, 0, 1]);
        advance(&mut g, REGROW_TICKS);
        b.make_kit(&mut g);
        a.rejects(&mut g, BENCH, DeliverLantern);
        a.silver = 1_000_001 - COMMISSION_SILVER;
        a.rejects(&mut g, COMMISSION, DeliverLantern);
        a.silver -= 1;
        a.commit(&mut g, DeliverLantern);
        assert_eq!((a.silver, a.bag.kits), (1_000_000, 0));
        assert_eq!(g.view().commission_ticks, COMMISSION_TICKS);
        b.rejects(&mut g, COMMISSION, DeliverLantern);
        advance(&mut g, COMMISSION_TICKS - 1);
        b.rejects(&mut g, COMMISSION, DeliverLantern);
        g.step();
        b.commit(&mut g, DeliverLantern);
        assert_eq!((b.silver, b.bag.kits), (COMMISSION_SILVER, 0));
    }

    #[test]
    fn full_stacks_leave_shared_nodes_and_recipes_untouched() {
        let mut g = Gathering::default();
        let mut a = Traveler::new();
        for _ in 0..STACK_CAP {
            a.commit(&mut g, Gather(0));
            a.commit(&mut g, Gather(1));
            a.commit(&mut g, Craft(LinenCompress));
            advance(&mut g, REGROW_TICKS);
        }
        for _ in 0..STACK_CAP {
            a.commit(&mut g, Gather(0));
            advance(&mut g, REGROW_TICKS);
        }
        assert_eq!((a.bag.compresses, a.bag.reed), (STACK_CAP, STACK_CAP));
        a.rejects(&mut g, BENCH, Craft(LinenCompress));
        a.rejects(&mut g, NODES[0].at, Gather(0));
        assert!(g.view().ready(0));
    }

    #[test]
    fn a_v23_ring_loads_without_changing_old_receipts_or_allowing_free_items() {
        // A full compress loop followed by a lantern order. Receipt 1 has
        // rolled off; its reed is still needed by the very first craft.
        let old = r#"{"reed":0,"clay":0,"compresses":0,"kits":0,"seq":9,"receipts":[{"seq":2,"action":{"Gather":1},"amount":1},{"seq":3,"action":{"Craft":"LinenCompress"},"amount":1},{"seq":4,"action":"UseCompress","amount":32},{"seq":5,"action":{"Gather":0},"amount":1},{"seq":6,"action":{"Gather":2},"amount":1},{"seq":7,"action":{"Gather":3},"amount":1},{"seq":8,"action":{"Craft":"KilnLantern"},"amount":1},{"seq":9,"action":"DeliverLantern","amount":12}]}"#;
        let mut bag: Inventory = serde_json::from_str(old).unwrap();
        assert!(bag.valid());
        assert_eq!(serde_json::to_string(&bag).unwrap(), old);
        bag.kits = 1;
        assert!(!bag.valid());
        bag.kits = 0;
        bag.receipts[0].action = Gather(2);
        assert!(!bag.valid());
    }

    fn stack(item: Item, qty: u8) -> Stack {
        Stack { item, qty }
    }

    fn denied(a: &mut Inventory, b: &mut Inventory, give: Stack, want: Stack, id: u64) {
        let before = (a.clone(), b.clone());
        assert!(barter(a, b, give, want, id).is_err());
        assert_eq!((a.clone(), b.clone()), before);
    }

    #[test]
    fn barter_conserves_every_item_with_exact_private_mirrored_receipts() {
        let mut g = Gathering::default();
        let (mut a, mut b) = (Traveler::new(), Traveler::new());
        for _ in 0..MAX_QTY {
            a.commit(&mut g, Gather(0));
            advance(&mut g, REGROW_TICKS);
        }
        b.commit(&mut g, Gather(2));
        b.commit(&mut g, Gather(3));
        let (left, right) = (a.bag.clone(), b.bag.clone());
        let (give, want) = (stack(Item::Reed, 6), stack(Item::Clay, 2));
        let id = u64::MAX;
        barter(&mut a.bag, &mut b.bag, give, want, id).unwrap();
        assert!(left.valid_successor(&a.bag) && right.valid_successor(&b.bag));
        for item in Item::ALL {
            assert_eq!(
                item.count(&a.bag) + item.count(&b.bag),
                item.count(&left) + item.count(&right)
            );
        }
        assert_eq!((a.bag.stock(), b.bag.stock()), ([0, 2, 0, 0], [6, 0, 0, 0]));
        for (bag, give, want) in [(&a.bag, give, want), (&b.bag, want, give)] {
            let receipt = *bag.receipts.last().unwrap();
            assert_eq!(receipt.action, Barter { id, give, want });
            assert_eq!(receipt.amount, u16::from(want.qty));
            assert!(receipt.label().contains(want.item.name()));
            assert!(receipt.label().contains(give.item.name()));
        }
        denied(&mut a.bag, &mut b.bag, want, give, id);
        let mut unrelated = a.bag.clone();
        unrelated.receipts[0].action = Gather(1);
        assert!(unrelated.valid());
        assert!(!left.valid_successor(&unrelated));
        barter(&mut a.bag, &mut b.bag, want, give, 1).unwrap();
        let last = a.bag.receipts.last_mut().unwrap();
        last.action = Barter {
            id,
            give: want,
            want: give,
        };
        assert!(!a.bag.valid());
    }

    #[test]
    fn exchange_checks_both_sides_before_any_commit_and_cannot_be_a_work_input() {
        use crate::world::Input;
        let mut g = Gathering::default();
        let (mut a, mut b) = (Traveler::new(), Traveler::new());
        a.commit(&mut g, Gather(0));
        b.commit(&mut g, Gather(2));
        let (give, want) = (stack(Item::Reed, 1), stack(Item::Clay, 1));
        for bad in [0, MAX_QTY + 1, u8::MAX] {
            denied(&mut a.bag, &mut b.bag, stack(Item::Reed, bad), want, 42);
            denied(&mut a.bag, &mut b.bag, give, stack(Item::Clay, bad), 42);
        }
        denied(&mut a.bag, &mut b.bag, give, want, 0);
        denied(&mut a.bag, &mut b.bag, give, give, 42);
        denied(&mut a.bag, &mut b.bag, give, stack(Item::Clay, 2), 42);
        let forged = Barter { id: 42, give, want };
        a.rejects(&mut g, BENCH, forged);
        let payload = serde_json::json!({ "work": forged, "work_seq": a.bag.seq() });
        assert!(serde_json::from_value::<Input>(payload).is_err());
        let normal = serde_json::json!({ "work": Gather(1), "work_seq": a.bag.seq() });
        assert_eq!(
            serde_json::from_value::<Input>(normal).unwrap().work,
            Some(Gather(1))
        );
        for _ in 0..STACK_CAP {
            advance(&mut g, REGROW_TICKS);
            b.commit(&mut g, Gather(0));
        }
        denied(&mut a.bag, &mut b.bag, give, want, 42); // second bag overflows
        denied(&mut b.bag, &mut a.bag, want, give, 42); // first bag overflows
        b.bag.receipts[0].seq = 0;
        denied(&mut a.bag, &mut b.bag, give, want, 42);
    }

    #[test]
    fn traded_ingredients_products_heals_and_sales_survive_repeated_rollover() {
        let mut g = Gathering::default();
        let (mut a, mut b) = (Traveler::new(), Traveler::new());
        for n in 1..=10 {
            a.hp = 30;
            a.commit(&mut g, Gather(0));
            a.commit(&mut g, Gather(1));
            b.commit(&mut g, Gather(2));
            b.commit(&mut g, Gather(3));
            advance(&mut g, REGROW_TICKS);
            a.commit(&mut g, Gather(0));
            // Exchange materials first, then exchange the finished goods.
            barter(
                &mut a.bag,
                &mut b.bag,
                stack(Item::Reed, 2),
                stack(Item::Clay, 2),
                2 * n,
            )
            .unwrap();
            a.commit(&mut g, Craft(KilnLantern));
            b.commit(&mut g, Craft(LinenCompress));
            let (left, right) = (a.bag.clone(), b.bag.clone());
            barter(
                &mut a.bag,
                &mut b.bag,
                stack(Item::LanternKit, 1),
                stack(Item::Compress, 1),
                2 * n + 1,
            )
            .unwrap();
            assert!(left.valid_successor(&a.bag) && right.valid_successor(&b.bag));
            a.commit(&mut g, UseCompress);
            b.commit(&mut g, DeliverLantern);
            assert_eq!(a.hp, 30 + COMPRESS_HP);
            assert_eq!(b.silver, n as u32 * COMMISSION_SILVER);
            for bag in [&mut a.bag, &mut b.bag] {
                assert_eq!(bag.stock(), [0; 4]);
                assert!(bag.receipts.len() <= RECEIPT_CAP);
                let encoded = serde_json::to_vec(&bag).unwrap();
                let loaded: Inventory = serde_json::from_slice(&encoded).unwrap();
                assert!(loaded.valid());
                assert_eq!(*bag, loaded);
                *bag = loaded;
            }
            advance(&mut g, COMMISSION_TICKS);
        }
        assert!(a.bag.trade_totals.deals > 0);
        let mut damaged = a.bag.clone();
        damaged.trade_totals.sent[0] = u64::MAX;
        assert!(!damaged.valid());
        damaged = a.bag.clone();
        damaged.trade_totals.deals = 0;
        assert!(!damaged.valid());
        damaged = a.bag;
        damaged
            .receipts
            .iter_mut()
            .find(|r| matches!(r.action, Barter { .. }))
            .unwrap()
            .amount += 1;
        assert!(!damaged.valid());
    }

    #[test]
    fn receipt_tail_rolls_over_and_rejects_invalid_saved_transitions() {
        let mut g = Gathering::default();
        let mut a = Traveler::new();
        assert_eq!(serde_json::from_str::<Inventory>("{}").unwrap(), a.bag);
        for _ in 0..6 {
            a.hp = 1;
            for action in [Gather(0), Gather(1), Craft(LinenCompress), UseCompress] {
                a.commit(&mut g, action);
            }
            advance(&mut g, REGROW_TICKS);
            a.make_kit(&mut g);
            a.commit(&mut g, DeliverLantern);
            advance(&mut g, COMMISSION_TICKS);
        }
        assert_eq!(a.bag.seq(), 54);
        assert_eq!(a.bag.receipts.len(), RECEIPT_CAP);
        assert_eq!(a.bag.receipts[0].seq, 47);
        let bytes = serde_json::to_vec(&a.bag).unwrap();
        assert_eq!(serde_json::from_slice::<Inventory>(&bytes).unwrap(), a.bag);
        let mut damaged = a.bag.clone();
        damaged.receipts[0].seq -= 1;
        assert!(!damaged.valid());
        damaged = a.bag.clone();
        damaged.receipts[0].action = Gather(4);
        assert!(!damaged.valid());
        damaged = a.bag.clone();
        damaged.receipts.last_mut().unwrap().amount += 1;
        assert!(!damaged.valid());
        damaged = a.bag.clone();
        damaged.receipts.pop();
        assert!(!damaged.valid());
        damaged = a.bag;
        damaged.clay = STACK_CAP + 1;
        assert!(!damaged.valid());
        assert!(
            !Inventory {
                reed: 1,
                ..Inventory::default()
            }
            .valid()
        );
    }

    #[test]
    fn omitted_prefix_needs_enough_transactions_for_the_carried_items() {
        let mut g = Gathering::default();
        let mut a = Traveler::new();
        for _ in 0..9 {
            a.commit(&mut g, Gather(0));
            advance(&mut g, REGROW_TICKS);
        }
        // A one-action prefix could never contain a craft, or be empty.
        a.bag.reed -= 1;
        assert!(!a.bag.valid());
        a.bag.kits = 1;
        assert!(!a.bag.valid());
        a.rejects(&mut g, NODES[0].at, Gather(0));
    }

    #[test]
    fn timer_restore_rejects_bad_snapshots_and_clamps_deadline_remainders() {
        let max = WorksView {
            depleted: [REGROW_TICKS; 4],
            commission_ticks: COMMISSION_TICKS,
            cycle_tick: CYCLE_TICKS - 1,
        };
        for invalid in [
            WorksView {
                depleted: [0, 0, REGROW_TICKS + 1, 0],
                ..max
            },
            WorksView {
                commission_ticks: COMMISSION_TICKS + 1,
                ..max
            },
            WorksView {
                cycle_tick: CYCLE_TICKS,
                ..max
            },
        ] {
            assert!(Gathering::restore(invalid).is_err());
        }
        let mut g = Gathering::restore(max).unwrap();
        assert_eq!(g.view(), max);
        g.restore_depleted([u16::MAX, 1, 2, 0]);
        g.step();
        assert_eq!(
            g.view(),
            WorksView {
                depleted: [REGROW_TICKS - 1, 0, 1, 0],
                commission_ticks: COMMISSION_TICKS - 1,
                cycle_tick: 0
            }
        );
    }

    #[test]
    fn new_traveler_can_walk_an_order_from_spawn_without_prior_quests() {
        use crate::{
            navigation::{axes, plan},
            world::{Input, School, World},
        };
        let mut w = World::new();
        let id = w.join("Ash", School::MistFan).unwrap();
        let hero = |w: &World| w.view(id).heroes.into_iter().find(|h| h.id == id).unwrap();
        let mut expected = w.progress(id).unwrap();
        assert_eq!(hero(&w).at, SPAWN);
        for (point, action) in [
            (NODES[0].at, Gather(0)),
            (NODES[2].at, Gather(2)),
            (NODES[3].at, Gather(3)),
            (BENCH, Craft(KilnLantern)),
            (COMMISSION, DeliverLantern),
        ] {
            for target in plan(hero(&w).at, point).unwrap() {
                for _ in 0..120 {
                    let at = hero(&w).at;
                    if at.distance(target) < 8.2 {
                        break;
                    }
                    let (x, z) = axes(target.x - at.x, target.z - at.z);
                    w.input(
                        id,
                        Input {
                            x,
                            z,
                            ..Default::default()
                        },
                    );
                    w.step();
                }
                let at = hero(&w).at;
                assert!(
                    at.distance(target) < 8.2,
                    "stalled at {at:?} toward {target:?}"
                );
            }
            let work_seq = hero(&w).works.seq();
            w.input(
                id,
                Input {
                    work: Some(action),
                    work_seq,
                    ..Default::default()
                },
            );
            w.step();
            let h = hero(&w);
            assert_eq!(h.works.seq(), work_seq + 1, "{action:?}: {}", h.notice);
        }
        expected.works = hero(&w).works;
        expected.coins += COMMISSION_SILVER;
        assert_eq!(expected.works.stock(), [0; 4]);
        assert_eq!(w.progress(id), Some(expected));
    }

    #[test]
    fn yue_walks_both_legs_continuously_and_never_locks_the_bench() {
        let mut g = Gathering::default();
        let mut a = Traveler::new();
        let mut counts = [0; 4];
        for t in 0..CYCLE_TICKS {
            let v = g.view();
            assert_eq!(v.cycle_tick, t);
            assert!(v.phase_ticks_left() > 0);
            let at = v.potter_at();
            match v.potter_phase() {
                PotterPhase::Bench => {
                    assert_eq!(at, POTTER_BENCH);
                    counts[0] += 1;
                }
                PotterPhase::ToKiln => counts[1] += 1,
                PotterPhase::Kiln => {
                    assert_eq!(at, KILN);
                    counts[2] += 1;
                }
                PotterPhase::Returning => counts[3] += 1,
            }
            if t == 600 {
                a.make_kit(&mut g);
            }
            g.step();
            assert!(at.distance(g.view().potter_at()) < 0.64);
        }
        assert_eq!(counts, [500, 100, 700, 100]);
        assert_eq!(g.view(), WorksView::default());
    }
}
