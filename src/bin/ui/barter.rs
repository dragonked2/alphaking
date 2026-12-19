//! Two local perspectives on one server-owned offer. Neither changing targets
//! nor receiving a new offer may redirect an earlier confirmation.
use super::{DULL, Intent, KEY, Layout, MID, PAPER, SOOT, shell, workshop};
use lantern_vale::{
    trade::{
        self, EXCHANGE, Item, MAX_QTY, OFFER_TICKS, Stack, TradeAction, TradeOffer, TradeView,
    },
    works::{Inventory, Recipe, Resource, STACK_CAP, WorkAction},
    world::{Hero, Point, View},
};
use macroquad::prelude::*;

const GOLD: Color = Color::new(0.98, 0.82, 0.55, 1.);
const JADE: Color = Color::new(0.56, 0.92, 0.75, 1.);
const WARM: Color = Color::new(1., 0.65, 0.45, 1.);
const TEXT: Color = Color::new(0.8, 0.83, 0.77, 1.);

/// Keep arrivals clear of each other and of the roof. Neither path ever
/// travels to a selected player's position or starts a trade on arrival.
pub(super) fn walkup(id: u64) -> Point {
    let x = if id % 2 == 0 { 14. } else { -14. };
    Point::new(
        EXCHANGE.x + x,
        trade::PREVIEW.z + ((id / 2) % 3) as f32 * 2.,
    )
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Side {
    Draft,
    Sent(u64),
    Received(u64),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Terms {
    peer: u64,
    side: Side,
    give: Stack,
    get: Stack,
}
impl Terms {
    fn pending(own: u64, o: TradeOffer) -> Option<Self> {
        if o.from == o.to || o.ticks_left == 0 {
            return None;
        }
        let (peer, side, give, get) = if o.from == own {
            (o.to, Side::Sent(o.id), o.give, o.want)
        } else if o.to == own {
            (o.from, Side::Received(o.id), o.want, o.give)
        } else {
            return None;
        };
        Some(Self {
            peer,
            side,
            give,
            get,
        })
    }
    fn issue(&self, bag: &Inventory) -> Option<&'static str> {
        if !self.give.valid() || !self.get.valid() || self.give.item == self.get.item {
            Some("Choose two different items.")
        } else if self.give.item.count(bag) < self.give.qty {
            Some("You don't have enough to give.")
        } else if self.get.item.count(bag).saturating_add(self.get.qty) > STACK_CAP {
            Some("Not enough room in your stack.")
        } else {
            None
        }
    }
    fn commit(self, reviewed: Option<Self>, bag: &Inventory) -> Option<TradeAction> {
        if reviewed != Some(self) || self.issue(bag).is_some() {
            return None;
        }
        match self.side {
            Side::Draft => Some(TradeAction::Offer {
                to: self.peer,
                give: self.give,
                want: self.get,
            }),
            Side::Received(id) => Some(TradeAction::Accept { id }),
            Side::Sent(_) => None,
        }
    }
}

#[derive(Default)]
pub struct TradeDesk {
    draft: Option<Terms>,
    reviewed: Option<Terms>,
    focus: usize,
    last_offer: Option<u64>,
}

fn next_item(item: Item, delta: i8) -> Item {
    let i = Item::ALL.iter().position(|i| *i == item).unwrap_or(0);
    Item::ALL[(i as i32 + i32::from(delta)).rem_euclid(Item::ALL.len() as i32) as usize]
}

fn frame(w: f32, h: f32) -> (Layout, Rect) {
    let k = (w / 920.).min(h / 520.).clamp(0.29, 1.68);
    let u = Layout {
        k,
        w: w / k,
        h: h / k,
    };
    (u, u.fit(880., 482.))
}
fn center(u: Layout, r: Rect, label: &str, size: f32, c: Color) {
    u.text(
        label,
        r.center().x - u.text_w(label, size) * 0.5,
        r.center().y + size * 0.34,
        size,
        c,
    );
}
fn text_right(u: Layout, x: f32, y: f32, label: &str, size: f32, c: Color) {
    u.text(label, x - u.text_w(label, size), y, size, c)
}
fn action(u: Layout, r: Rect, text: &str, key: &str, primary: bool, enabled: bool) -> bool {
    let hot = enabled && u.hit(r);
    let tint = if !enabled {
        DULL
    } else if primary {
        GOLD
    } else {
        JADE
    };
    u.fill(r, if hot { KEY } else { MID });
    u.fill(
        Rect::new(r.x, r.y, r.w, if primary { 2. } else { 1. }),
        tint,
    );
    let tag = Rect::new(r.right() - 62., r.center().y - 13., 49., 26.);
    u.fill(tag, if hot { PAPER } else { tint });
    center(u, tag, key, 14., SOOT);
    u.typefit(
        text,
        r.x + 16.,
        r.center().y + 6.,
        r.w - 88.,
        18.,
        if enabled { PAPER } else { DULL },
    );
    enabled && (u.clicked(r))
}

fn item_draw(u: Layout, pt: Vec2, item: Item, c: Color) {
    match item {
        Item::Reed => workshop::glyph(u, pt, Resource::RiverReed, 1.3, c),
        Item::Clay => workshop::glyph(u, pt, Resource::KilnClay, 1.3, c),
        Item::Compress => workshop::product_mark(u, pt, Recipe::LinenCompress),
        Item::LanternKit => workshop::product_mark(u, pt, Recipe::KilnLantern),
    }
}

fn steps(u: Layout, r: Rect, active: bool, editable: bool, qty: bool) -> (i8, bool) {
    let mut delta = 0;
    let hot = editable && u.hit(r);
    if !editable {
        return (0, false);
    }
    let labels = if qty { ["−", "+"] } else { ["‹", "›"] };
    for (i, x) in [r.x, r.right() - 40.].into_iter().enumerate() {
        let b = Rect::new(x, r.y, 40., r.h);
        u.fill(b, if u.hit(b) { KEY } else { SOOT });
        center(
            u,
            b,
            labels[i],
            if qty { 24. } else { 30. },
            if active || hot { GOLD } else { TEXT },
        );
        if u.clicked(b) {
            delta = if i == 0 { -1 } else { 1 };
        }
    }
    if active && delta == 0 {
        let [l, r] = if qty {
            [KeyCode::A, KeyCode::D]
        } else {
            [KeyCode::Left, KeyCode::Right]
        };
        delta = i8::from(is_key_pressed(r)) - i8::from(is_key_pressed(l));
    }
    (delta, hot && is_mouse_button_pressed(MouseButton::Left))
}

fn nearby(
    u: Layout,
    r: Rect,
    peers: &[(u64, String)],
    id: &mut u64,
    focus: &mut usize,
    edit: bool,
) {
    let Some(i) = peers.iter().position(|(who, _)| who == id) else {
        return;
    };
    let active = *focus == 0 && edit;
    let (delta, hot) = steps(u, r, active, edit && peers.len() > 1, false);
    if hot {
        *focus = 0;
    }
    let j = (i as i32 + i32::from(delta)).rem_euclid(peers.len() as i32) as usize;
    let (other, name) = &peers[j];
    *id = *other;
    let x = r.x + if edit && peers.len() > 1 { 51. } else { 0. };
    u.typefit(
        &format!("{}  ·  #{}", name, id),
        x,
        r.center().y + 7.,
        r.w - 163.,
        22.,
        PAPER,
    );
    if edit && peers.len() > 1 {
        text_right(
            u,
            r.right() - 51.,
            r.center().y + 6.,
            &format!("{} / {}", j + 1, peers.len()),
            16.,
            if active { GOLD } else { DULL },
        );
        if active {
            u.fill(Rect::new(x, r.bottom() - 2., r.w - 102., 2.), GOLD);
        }
    }
}
fn item_row(
    u: Layout,
    r: Rect,
    bag: &Inventory,
    item: &mut Stack,
    give: bool,
    focus: &mut usize,
    edit: bool,
) {
    let index = if give { 1 } else { 2 };
    let active = *focus == index && edit;
    let tint = if give { GOLD } else { JADE };
    u.fill(r, if active { KEY } else { MID });
    u.fill(Rect::new(r.x, r.y, r.w, if active { 3. } else { 1. }), tint);
    u.text(
        if give { "YOU GIVE" } else { "YOU RECEIVE" },
        r.x + 16.,
        r.y + 28.,
        16.,
        tint,
    );
    if active {
        text_right(u, r.right() - 16., r.y + 28., "SELECTED", 13., TEXT)
    }
    let pick = Rect::new(r.x + 14., r.y + 39., r.w - 28., 44.);
    let count = Rect::new(r.x + 14., r.y + 96., 155., 42.);
    let (dir, click) = steps(u, pick, active, edit, false);
    let (change, press) = steps(u, count, active, edit, true);
    if edit && (click || press || u.clicked(r)) {
        *focus = index;
    }
    if dir != 0 {
        item.item = next_item(item.item, dir);
        item.qty = 1;
    }
    item.qty = (i16::from(item.qty) + i16::from(change)).clamp(1, i16::from(MAX_QTY)) as u8;
    item_draw(
        u,
        vec2(pick.x + if edit { 70. } else { 19. }, pick.center().y),
        item.item,
        tint,
    );
    u.text(
        item.item.name(),
        pick.x + if edit { 100. } else { 49. },
        pick.y + 30.,
        22.,
        PAPER,
    );
    let owned = item.item.count(bag);
    let after = i16::from(owned)
        + if give {
            -i16::from(item.qty)
        } else {
            i16::from(item.qty)
        };
    if edit {
        center(u, count, &item.qty.to_string(), 22., PAPER)
    } else {
        u.text(
            &format!("× {}", item.qty),
            count.x + 7.,
            count.center().y + 8.,
            26.,
            tint,
        )
    }
    let ok = (0..=i16::from(STACK_CAP)).contains(&after);
    text_right(
        u,
        r.right() - 18.,
        r.y + 123.,
        &format!("Your bag  {owned} → {after}"),
        17.,
        if ok { TEXT } else { WARM },
    );
}

impl TradeDesk {
    fn terms(&mut self, h: &Hero, trade: &TradeView) -> Option<Terms> {
        let offer = trade.offer.map(|o| o.id);
        if self.last_offer != offer {
            *self = Self {
                last_offer: offer,
                ..Self::default()
            };
        }
        let terms = if let Some(o) = trade.offer {
            Terms::pending(h.id, o)
        } else if let Some((id, _)) = trade.available.first() {
            if self
                .draft
                .is_none_or(|t| !trade.available.iter().any(|(id, _)| *id == t.peer))
            {
                let item = Item::ALL
                    .into_iter()
                    .find(|i| i.count(&h.works) > 0)
                    .unwrap_or(Item::Reed);
                self.draft = Some(Terms {
                    peer: *id,
                    side: Side::Draft,
                    give: Stack { item, qty: 1 },
                    get: Stack {
                        item: if item == Item::Reed {
                            Item::Clay
                        } else {
                            Item::Reed
                        },
                        qty: 1,
                    },
                });
                self.focus = usize::from(trade.available.len() == 1);
                self.reviewed = None;
            }
            self.draft
        } else {
            None
        };
        let available = terms
            .filter(|t| t.peer != h.id && trade.available.iter().any(|(who, _)| *who == t.peer));
        if self.reviewed != available || available.is_some_and(|t| t.issue(&h.works).is_some()) {
            self.reviewed = None;
        }
        if available.is_none() {
            self.draft = None
        }
        available
    }
    pub fn panel(&mut self, view: Option<&View>) -> Intent {
        let Some(v) = view else { return Intent::Close };
        let (Some(t), Some(h)) = (&v.trade, v.heroes.iter().find(|p| p.id == v.own)) else {
            return Intent::Close;
        };
        let (u, r) = frame(screen_width(), screen_height());
        u.fill(
            Rect::new(0., 0., u.w, u.h),
            Color::new(0.01, 0.02, 0.02, 0.56),
        );
        shell::panel(u, r);
        let x = r.x + 22.;
        let y = r.y;
        let right = r.right() - 22.;
        let width = right - x;
        let show = self.terms(h, t);
        let here = trade::in_exchange(h.at);
        let editing = show.is_some_and(|s| s.side == Side::Draft) && self.reviewed.is_none();
        let status = if self.reviewed.is_some() {
            "CONFIRM TERMS"
        } else if let Some(o) = t.offer {
            if o.from == h.id {
                "OFFER SENT"
            } else {
                "INCOMING OFFER"
            }
        } else if editing {
            "NEW OFFER"
        } else {
            "PRIVATE MARKET"
        };
        u.serif("Jade Pass Exchange", x, y + 41., 29., PAPER);
        u.text(status, x + 388., y + 39., 16., GOLD);
        if shell::button(
            u,
            Rect::new(right - 142., y + 12., 142., 42.),
            "Close",
            "Esc / O",
            false,
            true,
        ) {
            return Intent::Close;
        }
        u.rule(x, y + 65., width);
        let primary = Rect::new(right - 248., y + 329., 248., 52.);
        let other = Rect::new(x, y + 329., 248., 52.);
        let receipt = h
            .works
            .receipts
            .iter()
            .rev()
            .find(|r| matches!(r.action, WorkAction::Barter { .. }));
        if let Some(receipt) = receipt {
            u.typefit(
                &format!("Receipt #{}   ·   {}", receipt.seq, receipt.label()),
                x,
                y + 457.,
                width - 178.,
                17.,
                JADE,
            );
        } else {
            u.text(
                "Trade directly with one invited player. No silver changes hands.",
                x,
                y + 457.,
                16.,
                TEXT,
            );
        }
        text_right(u, right, y + 457., "Private   ·   Host save", 15., GOLD);
        u.rule(x, y + 428., width);
        let hint = if t.offer.is_some() {
            "Esc closes this window only. The offer stays open until canceled, declined or expired."
        } else {
            "Only your own inventory is shown. Both travelers must agree."
        };
        u.typefit(
            if t.notice.is_empty() { hint } else { &t.notice },
            x,
            y + 411.,
            width,
            17.,
            TEXT,
        );
        let Some(mut terms) = show else {
            u.serif(
                if here {
                    "Meet by the scales"
                } else {
                    "Meet at Jade Pass"
                },
                x,
                y + 112.,
                25.,
                GOLD,
            );
            let copy = if h.threatened || h.wild_joined || h.hp == 0 {
                "Leave combat to trade."
            } else if here {
                "No one available. Stand close together in the exchange with a clear path between you."
            } else {
                "Walk to the exchange and press O beside the player you want to trade with."
            };
            u.typefit(copy, x, y + 147., width, 18., PAPER);
            u.text("YOUR BAG", x, y + 196., 16., JADE);
            for (i, item) in Item::ALL.into_iter().enumerate() {
                let xx = x + i as f32 * width / 4.;
                item_draw(
                    u,
                    vec2(xx + 21., y + 235.),
                    item,
                    if i < 2 { JADE } else { GOLD },
                );
                u.text(item.name(), xx + 47., y + 241., 16., PAPER);
                u.text(
                    &format!("{} in pack", item.count(&h.works)),
                    xx + 47.,
                    y + 271.,
                    16.,
                    TEXT,
                );
            }
            if action(u, other, "Reedbank Works", "F6", false, true) {
                return Intent::Open(super::Overlay::Works);
            }
            if action(
                u,
                primary,
                if here {
                    "Meet at counter"
                } else {
                    "Walk to exchange"
                },
                "Enter",
                true,
                true,
            ) || is_key_pressed(KeyCode::Enter)
            {
                return Intent::Navigate(walkup(h.id));
            }
            return Intent::None;
        };
        let incoming = matches!(terms.side, Side::Received(_));
        let waiting = matches!(terms.side, Side::Sent(_));
        if editing {
            let first = usize::from(t.available.len() == 1);
            self.focus = self.focus.max(first);
            if is_key_pressed(KeyCode::Tab) || is_key_pressed(KeyCode::Down) {
                self.focus = if self.focus >= 2 {
                    first
                } else {
                    self.focus + 1
                };
            } else if is_key_pressed(KeyCode::Up) {
                self.focus = if self.focus == first {
                    2
                } else {
                    self.focus - 1
                };
            }
        }
        u.text("TRADER", x, y + 101., 15., JADE);
        nearby(
            u,
            Rect::new(x + 88., y + 76., 515., 40.),
            &t.available,
            &mut terms.peer,
            &mut self.focus,
            editing,
        );
        if let Some(o) = t.offer {
            text_right(
                u,
                right,
                y + 101.,
                &format!("Expires in {}s", workshop::seconds(o.ticks_left)),
                17.,
                GOLD,
            );
            u.fill(
                Rect::new(
                    right - 160.,
                    y + 110.,
                    160. * f32::from(o.ticks_left) / f32::from(OFFER_TICKS),
                    3.,
                ),
                GOLD,
            );
        } else {
            text_right(
                u,
                right,
                y + 101.,
                &format!("{} nearby", t.available.len()),
                16.,
                TEXT,
            );
        }
        let each = (width - 24.) * 0.5;
        item_row(
            u,
            Rect::new(x, y + 129., each, 152.),
            &h.works,
            &mut terms.give,
            true,
            &mut self.focus,
            editing,
        );
        item_row(
            u,
            Rect::new(x + each + 24., y + 129., each, 152.),
            &h.works,
            &mut terms.get,
            false,
            &mut self.focus,
            editing,
        );
        if editing {
            self.draft = Some(terms);
        }
        let issue = terms.issue(&h.works);
        let help = if self.reviewed.is_some() {
            if incoming {
                "Confirming exchanges these two stacks now. This cannot be undone."
            } else {
                "Send only these terms. Your partner can accept immediately. Nothing is reserved."
            }
        } else if waiting || incoming {
            "Esc closes only. Stay nearby. Leaving or fighting ends the offer."
        } else {
            "Tab   Select field      ← / →   Change item or trader      A / D   Adjust quantity"
        };
        u.typefit(help, x, y + 310., width, 17., TEXT);
        if self.reviewed.is_some() {
            // Confirm on a different button *and* key, so double-clicking
            // Review or hitting Enter again can never agree to new terms.
            if action(
                u,
                other,
                if incoming {
                    "Confirm exchange"
                } else {
                    "Send offer"
                },
                "Y",
                true,
                true,
            ) || is_key_pressed(KeyCode::Y)
            {
                if let Some(action) = terms.commit(self.reviewed.take(), &h.works) {
                    return Intent::Trade(action);
                }
            }
            if action(u, primary, "Go back", "Bksp", false, true)
                || is_key_pressed(KeyCode::Backspace)
            {
                self.reviewed = None;
            }
        } else if let Side::Sent(id) = terms.side {
            if action(u, primary, "Cancel offer", "X", false, true) || is_key_pressed(KeyCode::X) {
                return Intent::Trade(TradeAction::Cancel { id });
            }
            u.text("Waiting for a response", x, y + 362., 19., GOLD);
        } else {
            if let Side::Received(id) = terms.side {
                if action(u, other, "Decline", "N", false, true) || is_key_pressed(KeyCode::N) {
                    return Intent::Trade(TradeAction::Decline { id });
                }
            }
            if let Some(message) = issue {
                text_right(u, right, y + 361., message, 18., WARM);
            } else if action(
                u,
                primary,
                if incoming {
                    "Review trade"
                } else {
                    "Review offer"
                },
                "Enter",
                true,
                true,
            ) || is_key_pressed(KeyCode::Enter)
            {
                self.reviewed = Some(terms);
            }
        }
        Intent::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{School, World};
    fn pair() -> (Hero, TradeOffer) {
        let mut w = World::new();
        let oni = w.join("Rin", School::JadeBlade).unwrap();
        let mut h = w.view(oni).heroes.remove(0);
        h.works.clay = 3;
        (
            h,
            TradeOffer {
                id: 42,
                from: oni + 1,
                to: oni,
                give: Stack {
                    item: Item::Reed,
                    qty: 2,
                },
                want: Stack {
                    item: Item::Clay,
                    qty: 1,
                },
                ticks_left: 10,
            },
        )
    }
    #[test]
    fn direction_and_acceptance_match_the_exact_reviewed_offer() {
        let (mut h, o) = pair();
        let t = Terms::pending(h.id, o).unwrap();
        assert_eq!((t.give, t.get), (o.want, o.give));
        assert_eq!(t.commit(None, &h.works), None);
        assert_eq!(
            t.commit(Some(t), &h.works),
            Some(TradeAction::Accept { id: o.id })
        );
        let sender = Terms::pending(o.from, o).unwrap();
        assert_eq!((sender.give, sender.get), (o.give, o.want));
        assert_eq!(sender.commit(Some(sender), &h.works), None);
        assert!(Terms::pending(5, o).is_none());
        assert!(Terms::pending(h.id, TradeOffer { ticks_left: 0, ..o }).is_none());
        let new_terms = Terms::pending(h.id, TradeOffer { id: o.id + 1, ..o }).unwrap();
        assert_eq!(new_terms.commit(Some(t), &h.works), None);
        h.works.clay = 0;
        assert_eq!(t.commit(Some(t), &h.works), None);
        h.works.clay = 1;
        h.works.reed = STACK_CAP - 1;
        assert_eq!(t.commit(Some(t), &h.works), None);
    }
    #[test]
    fn review_expires_with_its_target_and_not_with_every_clock_tick() {
        let (h, o) = pair();
        let mut t = TradeView {
            available: vec![(o.from, "Lin".into())],
            offer: Some(o),
            notice: String::new(),
        };
        let mut desk = TradeDesk::default();
        desk.reviewed = desk.terms(&h, &t);
        assert!(desk.reviewed.is_some());
        t.offer.as_mut().unwrap().ticks_left -= 1;
        assert_eq!(desk.terms(&h, &t), desk.reviewed);
        t.offer.as_mut().unwrap().give.qty = 4;
        desk.terms(&h, &t);
        assert_eq!(desk.reviewed, None);
        t.offer = None;
        desk.reviewed = desk.terms(&h, &t);
        let old = desk.reviewed;
        t.available[0].0 += 1;
        let new = desk.terms(&h, &t).unwrap();
        assert_eq!(new.commit(old, &h.works), None);
        assert_eq!(desk.reviewed, None);
    }
    #[test]
    fn guided_arrivals_have_room_and_mutual_visibility() {
        for id in 1..=16 {
            let a = walkup(id);
            assert!(trade::in_exchange(a) && lantern_vale::world::walkable(a));
            for other in 1..id {
                let b = walkup(other);
                assert!(lantern_vale::navigation::clear_path(a, b));
                assert!(a.distance(b) + 2. * 8.2 < trade::MEET_RADIUS);
            }
        }
    }
    #[test]
    fn trade_sheet_stays_inside_compact_and_wide_frames() {
        for (width, height) in [
            (640., 360.),
            (800., 480.),
            (1280., 720.),
            (1920., 1080.),
            (2560., 1080.),
        ] {
            let (u, r) = frame(width, height);
            assert!(r.x >= 0. && r.y >= 0. && r.right() <= u.w && r.bottom() <= u.h);
            assert!(52. * u.k >= 35.);
        }
    }
}
