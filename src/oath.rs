use serde::{Deserialize, Serialize};

/// One equipped chapter reward. Swapping is free at the shrine, not in combat.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Oath {
    Vanguard,
    Wayfarer,
}

impl Oath {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Vanguard => "Vanguard",
            Self::Wayfarer => "Wayfarer",
        }
    }
    pub const fn weapon_bonus(self) -> u16 {
        match self {
            Self::Vanguard => 4,
            Self::Wayfarer => 0,
        }
    }
    pub const fn health_bonus(self) -> u16 {
        match self {
            Self::Wayfarer => 24,
            Self::Vanguard => 0,
        }
    }
}
