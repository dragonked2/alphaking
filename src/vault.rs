//! The Lantern Vault ruin. Its wall rectangles are shared by rendering and
//! combat, so navigating, taking cover and drawing walls agree.
use crate::world::{AttackKind, Point};
use serde::{Deserialize, Serialize};

pub const KEEPER: Point = Point::new(272., 412.);
// Offset the rehearsal start so its camera does not stack the player
// directly behind the Tender, while leaving E available without movement.
pub const ENTRY: Point = Point::new(300., 411.);
pub const LEVER: Point = Point::new(272., 315.);
pub const OPENING_TICKS: u8 = 36;
pub const OPENING_BONUS: u16 = 40;
pub const SWEEP_HALF_WIDTH: f32 = 22.;

pub(crate) fn guardian_warning(
    origin: Point,
    target: Point,
    sequence: u8,
    wounded: bool,
) -> (Point, f32, u8, AttackKind, Option<Point>) {
    let cross = if wounded {
        sequence % 3 == 2
    } else {
        sequence % 2 == 0
    };
    let mut heading = (target.z - origin.z).atan2(target.x - origin.x);
    // Rotated crosses force a different quarter in the faster phase.
    if cross && wounded {
        heading += std::f32::consts::FRAC_PI_4;
    }
    let (z, x) = heading.sin_cos();
    let (radius, ticks, kind) = match (cross, wounded) {
        (true, false) => (104., 24, AttackKind::VaultCross),
        (false, false) => (108., 22, AttackKind::VaultSweep),
        (true, true) => (104., 22, AttackKind::VaultCross),
        (false, true) => (108., 19, AttackKind::VaultSweep),
    };
    (origin, radius, ticks, kind, Some(Point::new(x, z)))
}
pub const GUARDIAN: Point = Point::new(272., 176.);
/// Bounds are min x, min z, max x, max z. Entrances deliberately remain open.
pub const WALLS: [(f32, f32, f32, f32); 7] = [
    (115., 98., 429., 105.),
    (115., 98., 125., 386.),
    (419., 98., 429., 386.),
    (115., 375., 248., 386.),
    (295., 375., 429., 386.),
    (125., 270., 233., 279.),
    (312., 270., 419., 279.),
];

pub fn contains(at: Point) -> bool {
    (115. ..=429.).contains(&at.x) && (98. ..=426.).contains(&at.z)
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum Vault {
    #[default]
    Unstarted,
    Ward,
    Trial,
    Claim,
    Complete,
}
impl Vault {
    pub fn unstarted(&self) -> bool {
        *self == Self::Unstarted
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Unstarted => "Speak to the Vault Tender after completing Windglass.",
            Self::Ward => "Raise the bronze ward at the vault lever.",
            Self::Trial => {
                "Defeat the Vaultkeeper. Evade marked lines or time a parry to expose its armor."
            }
            Self::Claim => "Return to the Vault Tender to claim the Ward Pendant.",
            Self::Complete => "Lantern Vault cleared. Ward Pendant available in Pack.",
        }
    }
    pub fn destination(self) -> Point {
        match self {
            Self::Ward => LEVER,
            Self::Trial => GUARDIAN,
            _ => KEEPER,
        }
    }
    pub fn active(self) -> bool {
        matches!(self, Self::Ward | Self::Trial | Self::Claim)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vault_warning_patterns_and_double_ended_footprint() {
        let target = Point::new(GUARDIAN.x + 52., GUARDIAN.z);
        assert_eq!(
            guardian_warning(GUARDIAN, target, 0, false).3,
            AttackKind::VaultCross
        );
        assert_eq!(
            guardian_warning(GUARDIAN, target, 1, false).3,
            AttackKind::VaultSweep
        );
        assert_eq!(
            (0..6)
                .map(|i| guardian_warning(GUARDIAN, target, i, true).3)
                .collect::<Vec<_>>(),
            [
                AttackKind::VaultSweep,
                AttackKind::VaultSweep,
                AttackKind::VaultCross
            ]
            .repeat(2)
        );
        let (at, radius, ticks, kind, direction) = guardian_warning(GUARDIAN, target, 0, true);
        let m = crate::world::Telegraph {
            at,
            radius,
            ticks,
            initial: ticks,
            kind,
            direction,
        };
        for side in [-1., 1.] {
            assert!(m.contains(Point::new(
                at.x + side * 108.,
                at.z + side * SWEEP_HALF_WIDTH
            )));
            assert!(!m.contains(Point::new(at.x + side * 108.02, at.z)));
            assert!(!m.contains(Point::new(at.x, at.z + side * (SWEEP_HALF_WIDTH + 0.02))));
        }
    }

    #[test]
    fn rehearsal_start_is_walkable_and_does_not_hide_behind_tender() {
        assert!(crate::world::walkable(ENTRY));
        assert!((ENTRY.x - KEEPER.x).abs() >= 25.);
        assert!(ENTRY.distance(KEEPER) <= 55.);
    }
}
