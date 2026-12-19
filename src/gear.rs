//! School-neutral equipment. Authority owns unlocks/equipping and uses
//! these values directly; the item comparison doesn't maintain a second ledger.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Gear {
    #[default]
    Traveler,
    RedJade,
    RiverPearl,
    Ironbark,
    SilkSigil,
}

impl Gear {
    pub const ALL: [Self; 5] = [
        Self::Traveler,
        Self::RedJade,
        Self::RiverPearl,
        Self::Ironbark,
        Self::SilkSigil,
    ];

    pub fn is_traveler(&self) -> bool {
        *self == Self::Traveler
    }

    pub const fn unlocked(self, warden_seal: bool, silk_sigil: bool) -> bool {
        match self {
            Self::Traveler => true,
            Self::SilkSigil => silk_sigil,
            _ => warden_seal,
        }
    }

    pub const fn unlock_hint(self) -> &'static str {
        match self {
            Self::SilkSigil => "Help clear the Silk Gate Expedition to earn this sigil.",
            _ => "Earn the Warden Seal to unlock this item.",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Traveler => "Traveler's Knot",
            Self::RedJade => "Red Jade Edge",
            Self::RiverPearl => "River Pearl Cord",
            Self::Ironbark => "Ironbark Guard",
            Self::SilkSigil => "Silk Gate Sigil",
        }
    }

    pub const fn summary(self) -> &'static str {
        match self {
            Self::Traveler => "No bonus or penalty.",
            Self::RedJade => "+8 basic strike damage; -15 maximum HP.",
            Self::RiverPearl => "+5 qi on a landed basic strike; -5 strike damage.",
            Self::Ironbark => "+20 maximum HP; -6 damage to school arts.",
            Self::SilkSigil => "+7 damage to school arts; -12 maximum HP.",
        }
    }

    pub const fn strike_bonus(self) -> i16 {
        match self {
            Self::RedJade => 8,
            Self::RiverPearl => -5,
            _ => 0,
        }
    }
    pub const fn strike_qi(self) -> u16 {
        if matches!(self, Self::RiverPearl) {
            5
        } else {
            0
        }
    }
    pub const fn health_bonus(self) -> i16 {
        match self {
            Self::RedJade => -15,
            Self::Ironbark => 20,
            Self::SilkSigil => -12,
            _ => 0,
        }
    }
    pub const fn art_bonus(self) -> i16 {
        match self {
            Self::Ironbark => -6,
            Self::SilkSigil => 7,
            _ => 0,
        }
    }
}
