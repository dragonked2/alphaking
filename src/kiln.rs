//! A persistent campaign contract and a shared, server-owned field encounter.
use crate::world::{AttackKind, Point, Telegraph};
use serde::{Deserialize, Serialize};

pub const NAME: &str = "The Cold Kiln";
pub const LEDGER: Point = Point::new(375., 1042.);
pub const WEST: Point = Point::new(159., 1113.);
pub const EAST: Point = Point::new(305., 1118.);
pub const HEARTH: Point = Point::new(232., 1094.);
pub const ENTRY: Point = Point::new(244., 1016.);
pub const USE: f32 = 23.;
pub const RANGE: f32 = 155.;
pub const FOE: usize = 11;
pub const REWARD: (u32, u32) = (190, 70);
pub const PAIRED_XP: u8 = 24;
pub const ASSAULT: u8 = 1;
pub const GUARD: u8 = 2;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Kiln {
    #[default]
    Unstarted,
    Valves(u8),
    Fight,
    Return {
        paired: bool,
    },
    Complete {
        paired: bool,
    },
}

impl Kiln {
    pub fn unstarted(&self) -> bool {
        *self == Self::Unstarted
    }
    pub fn active(self) -> bool {
        matches!(self, Self::Valves(_) | Self::Fight | Self::Return { .. })
    }
    pub fn fighting(self) -> bool {
        self == Self::Fight
    }
    pub fn valid(self, seal: bool) -> bool {
        (seal || self.unstarted()) && !matches!(self, Self::Valves(3..))
    }
    pub fn goal(self) -> Option<Point> {
        match self {
            Self::Valves(n) if n & 2 == 0 => Some(EAST),
            Self::Valves(_) => Some(WEST),
            Self::Fight => Some(ENTRY),
            Self::Return { .. } => Some(LEDGER),
            _ => None,
        }
    }
    pub fn objective(self) -> &'static str {
        match self {
            Self::Unstarted => "Read the Reedbank firing ledger",
            Self::Valves(0) => "Open both cooling sluices",
            Self::Valves(_) => "Open the other sluice",
            Self::Fight => "Defeat the Cinder Keeper",
            Self::Return { .. } => "File the firing report",
            Self::Complete { paired: true } => "Firing report filed with bond credit",
            Self::Complete { paired: false } => "Firing report filed",
        }
    }
    pub fn clue(self) -> &'static str {
        match self {
            Self::Unstarted => {
                "Earn the Warden Seal, then read the ledger south of Reedbank Works."
            }
            Self::Valves(_) => "Use E at the east and west wheels to drain both channels.",
            Self::Fight => {
                "Step outside the pulse or off the lane. Assault and Guard earn bonus bond XP."
            }
            Self::Return { paired: true } => "Return to the ledger. Your wolf earned bond credit.",
            Self::Return { paired: false } => "Return to the Reedbank firing ledger.",
            Self::Complete { .. } => "The old kiln is safe. The commission has been paid.",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Site {
    Ledger,
    West,
    East,
}
impl Site {
    pub const fn at(self) -> Point {
        match self {
            Self::Ledger => LEDGER,
            Self::West => WEST,
            Self::East => EAST,
        }
    }
    pub const fn action(self) -> &'static str {
        match self {
            Self::Ledger => "Read the firing ledger",
            Self::West => "Open the west sluice",
            Self::East => "Open the east sluice",
        }
    }
}
pub const SITES: [Site; 3] = [Site::Ledger, Site::West, Site::East];

pub fn nearby(at: Point) -> Option<Site> {
    SITES
        .into_iter()
        .find(|s| at.distance(s.at()) <= USE && crate::navigation::clear_path(at, s.at()))
}

pub fn in_ring(at: Point) -> bool {
    at.distance(HEARTH) <= RANGE
}

pub(crate) fn interact(state: &mut Kiln, site: Site, unlocked: bool) -> (&'static str, bool, bool) {
    let (next, text) = match (*state, site) {
        (Kiln::Unstarted, Site::Ledger) if unlocked => (
            Kiln::Valves(0),
            "Cold Kiln accepted. Open the two cooling sluices beside the old hearth.",
        ),
        (Kiln::Unstarted, Site::Ledger) => (*state, "The firing ledger requires the Warden Seal."),
        (Kiln::Valves(old), Site::West | Site::East) => {
            let bit = if site == Site::West { 1 } else { 2 };
            let new = old | bit;
            if new == old {
                (*state, "This sluice is already open.")
            } else if new == 3 {
                (
                    Kiln::Fight,
                    "Both sluices are open. The Cinder Keeper has awakened.",
                )
            } else {
                (
                    Kiln::Valves(new),
                    "One channel is cooling. Open the other sluice.",
                )
            }
        }
        (Kiln::Return { paired }, Site::Ledger) => (
            Kiln::Complete { paired },
            if paired {
                "Cold Kiln paid: 190 XP, 70 silver, and 24 Lantern Wolf XP."
            } else {
                "Cold Kiln paid: 190 XP and 70 silver."
            },
        ),
        (Kiln::Complete { .. }, Site::Ledger) => {
            (*state, "The Cold Kiln commission is already paid.")
        }
        _ => (
            *state,
            "This is not the next step in the Cold Kiln commission.",
        ),
    };
    let paid = matches!(next, Kiln::Complete { .. }) && next != *state;
    let paired = paid && matches!(next, Kiln::Complete { paired: true });
    *state = next;
    (text, paid, paired)
}

pub(crate) fn warning(at: Point, target: Point, sequence: u8, wounded: bool) -> Telegraph {
    let lane = (wounded && !sequence.is_multiple_of(3)) || (!wounded && sequence % 2 == 1);
    let (kind, radius, ticks, direction) = if lane {
        let d = at.distance(target);
        (
            AttackKind::KilnLane,
            118.,
            if wounded { 18 } else { 23 },
            Some(if d > 0.1 {
                Point::new((target.x - at.x) / d, (target.z - at.z) / d)
            } else {
                Point::new(0., -1.)
            }),
        )
    } else {
        (
            AttackKind::KilnPulse,
            if wounded { 70. } else { 56. },
            23,
            None,
        )
    };
    Telegraph {
        at,
        kind,
        radius,
        ticks,
        initial: ticks,
        direction,
    }
}

// min-x, min-z, max-x, max-z: three remnant walls and three actual fittings.
pub const fn solids() -> [(f32, f32, f32, f32); 6] {
    [
        (212., 1140., 252., 1161.),
        (164., 1134., 188., 1145.),
        (276., 1137., 297., 1148.),
        (152., 1086., 166., 1100.),
        (298., 1091., 312., 1105.),
        (361., 1016., 389., 1030.),
    ]
}
