//! The Floodmarks, a durable route through the physical world. The client
//! may suggest a path, but only the server can stamp the charter or pay it.
use crate::{
    city::Quay,
    expedition::Expedition,
    world::{Hero, Point},
};
use serde::{Deserialize, Serialize};

pub const NAME: &str = "The Floodmarks";
pub const REWARD: (u32, u32) = (180, 76);
pub const RADIUS: f32 = 22.;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum Survey {
    #[default]
    Unstarted,
    Tide,
    Sun,
    Well,
    Crown,
    Return,
    Complete,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Site {
    Desk,
    Gauge,
    Dial,
    Reed,
    Crown,
}

pub const SITES: [Site; 5] = [Site::Desk, Site::Gauge, Site::Dial, Site::Reed, Site::Crown];

impl Site {
    pub fn action(self, stage: Survey) -> &'static str {
        match (self, stage) {
            (Self::Desk, Survey::Unstarted) => "Read the flood survey charter",
            (Self::Desk, Survey::Return) => "File the completed charter",
            (Self::Desk, _) => "Read the survey desk",
            (Self::Gauge, _) => "Copy the tide line",
            (Self::Dial, _) => "Read the shadow dial",
            (Self::Reed, _) => "Take the reed rubbing",
            (Self::Crown, _) => "Turn the crown seal",
        }
    }
    pub const fn at(self) -> Point {
        match self {
            Self::Desk => Point::new(745., 882.),
            Self::Gauge => Point::new(1020., 1132.),
            Self::Dial => Point::new(1450., 1103.),
            Self::Reed => Point::new(476., 312.),
            Self::Crown => Point::new(535., 312.),
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Desk => "Jade Survey Desk",
            Self::Gauge => "Moonwater Tide Gauge",
            Self::Dial => "Windglass Shadow Dial",
            Self::Reed => "Lower Reed Seal",
            Self::Crown => "Upper Crown Seal",
        }
    }

    /// All five footprints sit north of their clear player approach.
    pub fn solid(self) -> (f32, f32, f32, f32, f32) {
        let p = self.at();
        let (w, d, h) = match self {
            Self::Desk => (16., 8., 29.),
            Self::Gauge => (7., 7., 30.),
            Self::Dial => (12., 9., 24.),
            Self::Reed => (9., 7., 18.),
            Self::Crown => (9., 7., 26.),
        };
        (p.x - w, p.z - 23. - d, p.x + w, p.z - 23. + d, h)
    }
}

pub fn nearby(p: Point) -> Option<Site> {
    SITES
        .into_iter()
        .find(|site| p.distance(site.at()) <= RADIUS && crate::navigation::clear_path(p, site.at()))
}

impl Survey {
    pub fn unstarted(&self) -> bool {
        *self == Self::Unstarted
    }
    pub fn active(self) -> bool {
        !matches!(self, Self::Unstarted | Self::Complete)
    }
    pub fn site(self) -> Option<Site> {
        match self {
            Self::Unstarted | Self::Complete => None,
            Self::Tide => Some(Site::Gauge),
            Self::Sun => Some(Site::Dial),
            Self::Well => Some(Site::Reed),
            Self::Crown => Some(Site::Crown),
            Self::Return => Some(Site::Desk),
        }
    }
    pub fn clue(self) -> &'static str {
        match self {
            Self::Unstarted => "After Lian's ledger, look for the survey desk south of Jade Pass.",
            Self::Tide => "Read the old flood line beyond the harbor ledger on the south quay.",
            Self::Sun => {
                "Suyin must entrust you with Resonance. Then read the dial behind the beacon."
            }
            Self::Well => "The flood reached the reeds before it reached the crown. Begin low.",
            Self::Crown => "The reed is set. Turn the taller crown seal to complete the rubbing.",
            Self::Return => "Return the completed charter to the Jade Survey Desk.",
            Self::Complete => "The valley's flood line is recorded. Your charter has been paid.",
        }
    }
    pub fn valid(self, quay: Quay, expedition: Expedition) -> bool {
        (self.unstarted() || quay == Quay::Complete)
            && (!matches!(
                self,
                Self::Well | Self::Crown | Self::Return | Self::Complete
            ) || expedition == Expedition::Complete)
    }
}

/// A shortcut is a separate walk-to target, never a transport action.
pub fn route_target(hero: &Hero, goal: Point, can_use_gate: bool) -> Point {
    use crate::{navigation::plan, waygate::GATES};
    if !can_use_gate || hero.threatened || hero.wild_joined {
        return goal;
    }
    let span = |from: Point, to: Point| {
        let mut previous = from;
        plan(from, to).map_or(f32::INFINITY, |route| {
            route
                .into_iter()
                .map(|point| {
                    let distance = previous.distance(point);
                    previous = point;
                    distance
                })
                .sum()
        })
    };
    let mut best = span(hero.at, goal);
    let mut target = goal;
    for gate in GATES.iter().filter(|gate| gate.unlocked(hero)) {
        let d = span(hero.at, gate.at) + span(GATES[gate.destination].arrival, goal) + 80.;
        if d < best {
            target = gate.at;
            best = d;
        }
    }
    target
}

pub(crate) fn interact(h: &mut Hero, site: Site) -> (&'static str, bool) {
    let (after, text) = match (h.survey, site) {
        (Survey::Unstarted, Site::Desk) if h.quay == Quay::Complete => (
            Survey::Tide,
            "Survey accepted. Start at the old tide gauge on Moonwater's south quay.",
        ),
        (Survey::Unstarted, Site::Desk) => (
            h.survey,
            "The survey desk opens once you've returned Lian's mooring ledger.",
        ),
        (Survey::Tide, Site::Gauge) => (
            Survey::Sun,
            "Tide line copied. Read the Windglass shadow dial after earning Resonance.",
        ),
        (Survey::Sun, Site::Dial) if h.expedition == Expedition::Complete => (
            Survey::Well,
            "Shadow aligned. At the Vault, read the reed before the crown.",
        ),
        (Survey::Sun, Site::Dial) => (
            h.survey,
            "The dial is uncalibrated. Complete Suyin's Windglass expedition first.",
        ),
        (Survey::Well, Site::Crown) => (
            h.survey,
            "The upper seal won't catch. The charter says the reed flooded first.",
        ),
        (Survey::Well, Site::Reed) => (
            Survey::Crown,
            "Reed rubbing complete. The higher crown seal is ready.",
        ),
        (Survey::Crown, Site::Crown) => (
            Survey::Return,
            "Crown rubbing complete. The charter is ready for Jade Pass.",
        ),
        (Survey::Return, Site::Desk) => (
            Survey::Complete,
            "Floodmarks recorded. You earned 180 XP and 76 silver.",
        ),
        (Survey::Complete, _) => (h.survey, "The valley's flood line is recorded."),
        _ => (
            h.survey,
            "This survey marker isn't the next stop in your charter.",
        ),
    };
    let reward = h.survey != after && after == Survey::Complete;
    h.survey = after;
    (text, reward)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        navigation,
        waygate::GATES,
        world::{School, World, walkable},
    };
    #[test]
    fn shortcut_requires_the_real_unlock_and_never_replaces_a_short_walk() {
        let mut world = World::new();
        let id = world.join("Walker", School::JadeBlade).unwrap();
        let mut h = world.view(id).heroes.remove(0);
        h.at = Site::Desk.at();
        let gauge = Site::Gauge.at();
        assert_eq!(route_target(&h, gauge, true), gauge);
        h.quay = Quay::Complete;
        assert_eq!(route_target(&h, gauge, true), GATES[0].at);
        assert_eq!(route_target(&h, gauge, false), gauge);
        h.threatened = true;
        assert_eq!(route_target(&h, gauge, true), gauge);
        h.threatened = false;
        h.at = GATES[1].arrival;
        assert_eq!(route_target(&h, gauge, true), gauge);
    }

    #[test]
    fn instruments_block_their_footprint_but_approaches_are_reachable() {
        for site in SITES {
            let (x0, z0, x1, z1, _) = site.solid();
            let instrument = Point::new((x0 + x1) / 2., (z0 + z1) / 2.);
            assert!(!walkable(instrument));
            assert!(walkable(site.at()));
            assert_eq!(nearby(site.at()), Some(site));
            assert!(navigation::plan(crate::world::SPAWN, site.at()).is_some());
        }
    }
}
