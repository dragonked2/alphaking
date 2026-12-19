//! Physical public-world shortcuts. The server selects both endpoints from
//! this table; the client never submits a destination or grants an unlock.
use crate::{
    city::Quay,
    expedition::Expedition,
    world::{Hero, Point, Quest},
};

pub const USE_RADIUS: f32 = 23.;
const POST_OFFSET: f32 = 22.;
const POST_HALF: f32 = 7.2;

#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub label: &'static str,
    pub at: Point,
    pub arrival: Point,
    pub destination: usize,
    pub requirement: &'static str,
}

pub const GATES: [Gate; 4] = [
    Gate {
        label: "Jade Pass",
        at: Point::new(700., 695.),
        arrival: Point::new(666., 695.),
        destination: 1,
        requirement: "Finish Lian's mooring ledger in Moonwater Quay.",
    },
    Gate {
        label: "Moonwater Quay",
        at: Point::new(1196., 855.),
        arrival: Point::new(1196., 889.),
        destination: 0,
        requirement: "Finish Lian's mooring ledger in Moonwater Quay.",
    },
    Gate {
        label: "Windglass Observatory",
        at: Point::new(1590., 1104.),
        arrival: Point::new(1590., 1138.),
        destination: 3,
        requirement: "Complete Windglass and claim Suyin's resonance.",
    },
    Gate {
        label: "Lantern Vault",
        at: Point::new(510., 358.),
        arrival: Point::new(510., 392.),
        destination: 2,
        requirement: "Complete Windglass and claim Suyin's resonance.",
    },
];

impl Gate {
    pub fn unlocked(&self, h: &Hero) -> bool {
        self.lock_reason(h).is_none()
    }

    pub fn lock_reason(&self, h: &Hero) -> Option<&'static str> {
        match self.destination {
            0 | 1 if h.quay != Quay::Complete => Some(self.requirement),
            2 | 3 if h.quest != Quest::Complete => Some("Finish Elder Lin's Lantern Oath first."),
            2 | 3 if h.expedition != Expedition::Complete => Some(self.requirement),
            _ => None,
        }
    }

    pub fn landing_facing(&self) -> Point {
        let d = self.at.distance(self.arrival);
        Point::new(
            (self.arrival.x - self.at.x) / d,
            (self.arrival.z - self.at.z) / d,
        )
    }
}

pub fn nearby(at: Point) -> Option<&'static Gate> {
    GATES
        .iter()
        .find(|g| g.at.distance(at) <= USE_RADIUS && crate::navigation::clear_path(at, g.at))
}

/// Crown beams have headroom; only the full-height piers block walking and
/// the camera. The same rectangles are consumed by cover and route planning.
pub fn solids() -> impl Iterator<Item = (f32, f32, f32, f32, f32)> {
    GATES.into_iter().flat_map(|g| {
        [-POST_OFFSET, POST_OFFSET].into_iter().map(move |offset| {
            let (x, z) = if g.arrival.x != g.at.x {
                (g.at.x, g.at.z + offset)
            } else {
                (g.at.x + offset, g.at.z)
            };
            (
                x - POST_HALF,
                z - POST_HALF,
                x + POST_HALF,
                z + POST_HALF,
                61.,
            )
        })
    })
}

/// Directional match for view changes after real travel; no separate wire
/// event is required, and a death/ordinary dash cannot look like a transfer.
pub fn transferred(from: Point, to: Point) -> Option<usize> {
    GATES.iter().find_map(|g| {
        let dest = &GATES[g.destination];
        (from.distance(g.at) <= 45. && to.distance(dest.arrival) <= 65.).then_some(g.destination)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{city, expedition, navigation, vault, world};
    #[test]
    fn both_ends_link_to_clear_approaches_with_walkable_alternatives() {
        let destinations = [
            world::TRADER,
            city::STEWARD,
            expedition::KEEPER,
            vault::KEEPER,
        ];
        for (i, g) in GATES.iter().enumerate() {
            let dest = &GATES[g.destination];
            assert_eq!(dest.destination, i);
            assert!(world::walkable(g.at) && world::walkable(g.arrival));
            assert!(navigation::clear_path(g.at, g.arrival));
            assert!(nearby(g.arrival).is_none());
            assert!(nearby(g.at).is_some());
            assert!(navigation::plan(g.arrival, destinations[g.destination]).is_some());
            assert!(
                navigation::plan(g.at, dest.at).is_some(),
                "No on-foot alternate for {}",
                g.label
            );
            assert_eq!(transferred(g.at, dest.arrival), Some(g.destination));
            assert!(transferred(g.at, g.arrival).is_none());
        }
        for (x0, z0, x1, z1, _) in solids() {
            assert!(!world::walkable(Point::new(
                (x0 + x1) * 0.5,
                (z0 + z1) * 0.5
            )));
        }
    }
}
