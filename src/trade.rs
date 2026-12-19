//! The Jade Pass exchange protocol. Offers carry terms, never client-supplied
//! balances, account identifiers, or mutable prices. The host owns consent.
use crate::{works::Inventory, world::Point};
use serde::{Deserialize, Serialize};

pub const EXCHANGE: Point = Point::new(630., 695.);
pub const PREVIEW: Point = Point::new(616., 665.);
pub const EXCHANGE_RADIUS: f32 = 72.;
pub const MEET_RADIUS: f32 = 56.;
pub const MAX_QTY: u8 = 6;
pub const OFFER_TICKS: u16 = 600;
/// Counter extents and roof height for movement and camera.
pub const COUNTER: (f32, f32, f32, f32, f32) = (601., 637., 657., 653., 57.);

pub fn in_exchange(at: Point) -> bool {
    at.distance(EXCHANGE) <= EXCHANGE_RADIUS
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Item {
    Reed,
    Clay,
    Compress,
    LanternKit,
}

impl Item {
    pub const ALL: [Self; 4] = [Self::Reed, Self::Clay, Self::Compress, Self::LanternKit];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Reed => "River Reed",
            Self::Clay => "Kiln Clay",
            Self::Compress => "Linen Compress",
            Self::LanternKit => "Lantern Kit",
        }
    }

    pub fn count(self, stock: &Inventory) -> u8 {
        stock.quantity(self)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stack {
    pub item: Item,
    pub qty: u8,
}

impl Stack {
    pub fn valid(self) -> bool {
        (1..=MAX_QTY).contains(&self.qty)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum TradeAction {
    Offer { to: u64, give: Stack, want: Stack },
    Accept { id: u64 },
    Decline { id: u64 },
    Cancel { id: u64 },
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TradeOffer {
    pub id: u64,
    pub from: u64,
    pub to: u64,
    pub give: Stack,
    pub want: Stack,
    pub ticks_left: u16,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TradeView {
    pub available: Vec<(u64, String)>,
    pub offer: Option<TradeOffer>,
    pub notice: String,
}
