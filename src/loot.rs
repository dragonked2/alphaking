//! Small authoritative monster-spoils pouch. Separate from equipped gear,
//! campaign key items, currencies, and the co-op exchange ledger.
use serde::{Deserialize, Serialize};

pub const STACK_CAP: u16 = 99;
pub const SALVE_HEAL: u16 = 32;
pub const SALVE_COOLDOWN: u8 = 160;
pub const WEN_RANGE: f32 = 75.;
pub const STACKS: usize = 6;

#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LootKind {
    RaiderIron,
    ReedSalve,
    WindglassChip,
    VaultBronze,
    AntlerTine,
    IronSeal,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LootRarity {
    Common,
    Uncommon,
    Rare,
}

impl LootKind {
    pub const ALL: [Self; STACKS] = [
        Self::RaiderIron,
        Self::ReedSalve,
        Self::WindglassChip,
        Self::VaultBronze,
        Self::AntlerTine,
        Self::IronSeal,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::RaiderIron => "Raider Iron",
            Self::ReedSalve => "Reed Salve",
            Self::WindglassChip => "Windglass Chip",
            Self::VaultBronze => "Vault Bronze",
            Self::AntlerTine => "Storm Antler Tine",
            Self::IronSeal => "Warden's Seal Fragment",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::RaiderIron => "A battered iron fitting. Wen buys this salvage at Jade Pass.",
            Self::ReedSalve => "A reed-wrapped salve. Use it to recover up to 32 HP.",
            Self::WindglassChip => "Polished glass from the Sentinel's armor. Sell it to Wen.",
            Self::VaultBronze => "A fragment from the Vaultkeeper's plated armor. Sell it to Wen.",
            Self::AntlerTine => {
                "A tine shed by the Storm Antler. Wen buys it; your Storm Pearl stays bound."
            }
            Self::IronSeal => {
                "A broken camp insignia. Sell it to Wen; it isn't your equippable Warden Seal."
            }
        }
    }

    pub fn silver_value(self) -> u32 {
        match self {
            Self::RaiderIron => 4,
            Self::ReedSalve => 6,
            Self::WindglassChip => 14,
            Self::VaultBronze => 22,
            Self::AntlerTine => 26,
            Self::IronSeal => 18,
        }
    }

    pub fn rarity(self) -> LootRarity {
        match self {
            Self::RaiderIron | Self::ReedSalve => LootRarity::Common,
            Self::WindglassChip | Self::IronSeal => LootRarity::Uncommon,
            Self::VaultBronze | Self::AntlerTine => LootRarity::Rare,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LootAction {
    UseSalve,
    Sell(LootKind),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct LootGain {
    pub kind: LootKind,
    pub count: u8,
    pub ticks: u8,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Pouch([u16; STACKS]);

impl Pouch {
    pub fn count(&self, kind: LootKind) -> u16 {
        self.0[kind as usize]
    }
    pub fn total(&self) -> u32 {
        self.0.iter().copied().map(u32::from).sum()
    }
    pub fn is_empty(&self) -> bool {
        self.total() == 0
    }
    pub fn valid(&self) -> bool {
        self.0.iter().all(|&n| n <= STACK_CAP)
    }

    pub(crate) fn collect(&mut self, kind: LootKind) -> bool {
        let stack = &mut self.0[kind as usize];
        if *stack >= STACK_CAP {
            return false;
        }
        *stack += 1;
        true
    }

    pub(crate) fn spend(&mut self, kind: LootKind) -> bool {
        let stack = &mut self.0[kind as usize];
        if *stack == 0 {
            return false;
        }
        *stack -= 1;
        true
    }
}

/// Number of pieces in an eligible patrol drop at the character's current
/// level. One shared table powers both the simulation and the bag field guide.
/// Camp bonuses apply only outside the three named bridge slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatrolYield {
    pub standard: u8,
    pub outer: u8,
    /// Earliest next increase: (level, quantity, outer camps only).
    pub next: Option<(u8, u8, bool)>,
}

impl LootKind {
    pub fn patrol_yield(self, level: u8) -> Option<PatrolYield> {
        // One useful item per defeat at first. Patrols can never award
        // expedition relics, battle trophies or an equippable Warden Seal.
        let (second, third, outer_only) = match self {
            Self::RaiderIron => (2, 6, true),
            Self::ReedSalve => (4, 8, true),
            Self::IronSeal => (5, 10, false),
            _ => return None,
        };
        const VETERAN: [u8; 3] = [25, 60, 100];
        let bonus = VETERAN.iter().filter(|&&at| level >= at).count() as u8;
        let base = 1 + u8::from(level >= second) + bonus;
        let standard = base + u8::from(!outer_only && level >= third);
        Some(PatrolYield {
            standard,
            outer: base + u8::from(level >= third),
            next: if level < second {
                Some((second, 2, false))
            } else if level < third {
                Some((third, 3, outer_only))
            } else {
                VETERAN
                    .into_iter()
                    .find(|&at| at > level)
                    .map(|at| (at, standard + 1, false))
            },
        })
    }
}

/// Called once per credited, nearby contributor *after* the kill's XP is
/// applied. Preserve the old patrol slot affinities. The caller applies each
/// piece through Hero::add_loot so partial stacks and gain receipts stay exact.
/// Never call this for the Sentinel, Vaultkeeper or Storm Antler.
pub fn patrol_drops(
    foe_id: usize,
    warden: bool,
    level: u8,
) -> impl ExactSizeIterator<Item = LootKind> {
    let kind = if warden {
        LootKind::IronSeal
    } else if matches!(foe_id, 0 | 2 | 4 | 7) {
        LootKind::ReedSalve
    } else {
        LootKind::RaiderIron
    };
    let pieces = kind.patrol_yield(level).map_or(1, |y| {
        if !warden && foe_id >= 3 {
            y.outer
        } else {
            y.standard
        }
    });
    std::iter::repeat_n(kind, usize::from(pieces))
}

#[cfg(test)]
mod tests {
    use super::*;
    use LootKind::*;

    #[test]
    fn named_slots_keep_affinity_and_outer_patrol_tiers_are_not_bridge_tiers() {
        for (i, wanted) in [
            ReedSalve, RaiderIron, ReedSalve, RaiderIron, ReedSalve, RaiderIron, RaiderIron,
            ReedSalve,
        ]
        .into_iter()
        .enumerate()
        {
            for level in 1..=10 {
                let count = match wanted {
                    RaiderIron if level < 2 => 1,
                    ReedSalve if level < 4 => 1,
                    RaiderIron if i >= 3 && level >= 6 => 3,
                    ReedSalve if i >= 3 && level >= 8 => 3,
                    _ => 2,
                };
                assert!(patrol_drops(i, false, level).eq(std::iter::repeat_n(wanted, count)));
            }
        }
        for level in 1..=10 {
            let n = if level < 5 {
                1
            } else if level < 10 {
                2
            } else {
                3
            };
            assert!(patrol_drops(11, true, level).eq(std::iter::repeat_n(IronSeal, n)));
        }
        for special in [WindglassChip, VaultBronze, AntlerTine] {
            assert!(special.patrol_yield(10).is_none());
        }
    }

    #[test]
    fn veteran_thresholds_advance_once_and_never_diverge_from_the_guide() {
        for (slot, warden, kind, outer) in [
            (0, false, ReedSalve, false),
            (1, false, RaiderIron, false),
            (4, false, ReedSalve, true),
            (5, false, RaiderIron, true),
            (11, true, IronSeal, false),
        ] {
            for level in 1..=100 {
                let n = patrol_drops(slot, warden, level).len();
                let guide = kind.patrol_yield(level).unwrap();
                assert_eq!(
                    n,
                    usize::from(if outer { guide.outer } else { guide.standard })
                );
                if level > 10 {
                    let prev = patrol_drops(slot, warden, level - 1).len();
                    assert_eq!(n - prev, usize::from(matches!(level, 25 | 60 | 100)));
                }
                assert_eq!(guide.next.is_none(), level == 100);
            }
        }
    }

    #[test]
    fn a_full_stack_accepts_no_excess_and_does_not_convert_another_stack() {
        let mut pouch = Pouch::default();
        for _ in 0..STACK_CAP - 1 {
            assert!(pouch.collect(RaiderIron));
        }
        let accepted = patrol_drops(3, false, 6)
            .filter(|&k| pouch.collect(k))
            .count();
        assert_eq!(accepted, 1);
        assert_eq!(pouch.count(RaiderIron), STACK_CAP);
        assert_eq!(pouch.total(), u32::from(STACK_CAP));
        assert!(pouch.valid());
        assert_eq!(
            patrol_drops(3, false, 10)
                .filter(|&k| pouch.collect(k))
                .count(),
            0
        );
    }
}
