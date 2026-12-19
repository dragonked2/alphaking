//! Kingfisher Post: a single cargo handoff with two different local outcomes.
use crate::world::{Point, TRADER};
use serde::{Deserialize, Serialize};

pub const MEI: Point = Point::new(568., 714.);
pub const REN: Point = Point::new(328., 633.);
pub const TALK_RANGE: f32 = 34.;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Delivery {
    Inn,
    Dyer,
}

impl Delivery {
    pub const fn recipient(self) -> Point {
        match self {
            Self::Inn => REN,
            Self::Dyer => TRADER,
        }
    }

    /// Route to the public approach, not to the space occupied by the NPC.
    pub const fn approach(self) -> Point {
        match self {
            Self::Inn => Point::new(352., 642.),
            Self::Dyer => Point::new(717., 656.),
        }
    }

    pub const fn reward(self) -> (u32, u8) {
        match self {
            Self::Inn => (8, 2),
            Self::Dyer => (18, 0),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Post {
    #[default]
    Unstarted,
    Carry,
    Complete(Delivery),
}

impl Post {
    pub fn unstarted(&self) -> bool {
        *self == Self::Unstarted
    }

    pub fn journal(self) -> &'static str {
        match self {
            Self::Unstarted => "Find Mei at Kingfisher Post.",
            Self::Carry => {
                "One parcel: deliver to Keeper Ren for 8 silver and two tonics, or Wen for 18 silver."
            }
            Self::Complete(Delivery::Inn) => {
                "Ren put the waterproof linen aside for stranded travelers."
            }
            Self::Complete(Delivery::Dyer) => {
                "Wen saved the dyers’ stock with the waterproof linen."
            }
        }
    }
}

/// A presentation-only porter circuit. Locations use the same town collision
/// as the player, but the porter doesn't block traffic or consume a server slot.
const PORTER_ROUTE: [(Point, f32); 6] = [
    (Point::new(601., 676.), 2.4),
    (Point::new(679., 676.), 0.45),
    (Point::new(704., 700.), 1.3),
    (Point::new(674., 720.), 0.55),
    (Point::new(622., 716.), 1.9),
    (Point::new(602., 701.), 0.40),
];
const PORTER_SPEED: f32 = 31.;

pub struct PorterPose {
    pub at: Point,
    pub facing: Point,
    pub walked: f32,
    pub pace: f32,
}

pub fn porter_at(seconds: f32) -> PorterPose {
    let edges = PORTER_ROUTE.iter().zip(PORTER_ROUTE.iter().cycle().skip(1));
    let period = edges
        .clone()
        .map(|(&(a, stop), &(b, _))| stop + a.distance(b) / PORTER_SPEED)
        .sum::<f32>();
    let mut phase = seconds.rem_euclid(period);
    let mut walked = 0.;
    for (&(a, stop), &(b, _)) in edges {
        let len = a.distance(b);
        let direction = Point::new((b.x - a.x) / len, (b.z - a.z) / len);
        if phase < stop {
            return PorterPose {
                at: a,
                facing: direction,
                walked,
                pace: 0.,
            };
        }
        phase -= stop;
        let travel = len / PORTER_SPEED;
        if phase < travel {
            let s = phase / travel;
            let t = s * s * (3. - 2. * s);
            return PorterPose {
                at: Point::new(a.x + (b.x - a.x) * t, a.z + (b.z - a.z) * t),
                facing: direction,
                walked: walked + len * t,
                pace: (6. * s * (1. - s)).min(1.),
            };
        }
        phase -= travel;
        walked += len;
    }
    PorterPose {
        at: PORTER_ROUTE[0].0,
        facing: Point::new(1., 0.),
        walked: 0.,
        pace: 0.,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn porter_round_stays_in_clear_streets_and_has_both_stops_and_travel() {
        for (&(a, _), &(b, _)) in PORTER_ROUTE.iter().zip(PORTER_ROUTE.iter().cycle().skip(1)) {
            assert!(crate::navigation::clear_path(a, b), "{a:?} towards {b:?}");
        }
        let mut still = false;
        let mut walking = false;
        for i in 0..600 {
            let p = porter_at(i as f32 * 0.05);
            assert!(crate::world::walkable(p.at));
            still |= p.pace == 0.;
            walking |= p.pace > 0.35;
        }
        assert!(still && walking);
    }

    #[test]
    fn delivery_routes_stop_near_but_not_on_the_recipient() {
        for (to, range) in [(Delivery::Inn, TALK_RANGE), (Delivery::Dyer, 64.)] {
            assert!(crate::world::walkable(to.approach()));
            let distance = to.approach().distance(to.recipient());
            assert!(distance >= 22. && distance + 8. <= range);
        }
    }
}
