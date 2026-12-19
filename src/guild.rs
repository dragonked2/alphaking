//! Public contract for the private host's Lantern Companies. Stable account
//! slots never cross this boundary. Only the civic term is public.
use crate::world::{Point, TICK};
use serde::{Deserialize, Serialize};

pub const COMPANY_CAP: usize = 32;
pub const MEMBER_CAP: usize = 8;
pub const TERM_MS: u64 = 300_000;
pub const TERM_TICKS: u16 = (300. / TICK) as u16;
pub const BOARD: Point = Point::new(550., 637.);
pub const BOARD_WALKUP: Point = Point::new(548., 666.);
pub const BOARD_SOLID: (f32, f32, f32, f32, f32) = (527., 628., 573., 648., 62.);

pub fn at_board(at: Point) -> bool {
    at.distance(BOARD_WALKUP) <= 24. && crate::navigation::clear_path(at, BOARD_WALKUP)
}

pub fn clean_name(raw: &str) -> Option<String> {
    // Cap work on untrusted room text even before whitespace normalization.
    if raw.len() > 80 || !raw.bytes().all(|c| c.is_ascii_alphanumeric() || c == b' ') {
        return None;
    }
    let name = raw.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    ((3..=20).contains(&name.len()) && name.bytes().any(|b| b.is_ascii_alphabetic()))
        .then_some(name)
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum GuildAction {
    Create { name: String },
    Invite { to: u64 },
    Accept { id: u64 },
    Decline { id: u64 },
    Cancel { id: u64 },
    Leave,
}

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct GuildView {
    pub company: Option<GuildSummary>,
    pub available: Vec<(u64, String)>,
    pub incoming: Option<GuildOffer>,
    pub outgoing: Option<GuildOffer>,
    pub notice: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildSummary {
    pub name: String,
    pub members: Vec<GuildMember>,
    pub marks: u32,
    pub qualifying_members: u8,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildMember {
    pub name: String,
    pub leader: bool,
    pub online: bool,
    pub own: bool,
    pub contributed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GuildOffer {
    pub id: u64,
    pub from: u64,
    pub to: u64,
    pub company: String,
    pub ticks_left: u16,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StewardView {
    pub company: String,
    pub ticks_left: u16,
}

pub fn tonic_price(base: u32, stewardship: Option<&StewardView>) -> u32 {
    if stewardship.is_some_and(|s| s.ticks_left > 0) {
        base.saturating_sub(1).max(1)
    } else {
        base
    }
}
