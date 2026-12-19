//! Moonwater civic streets and their authoritative side quest.
use crate::world::Point;
use serde::{Deserialize, Serialize};

pub const ENTRY: Point = Point::new(1178., 843.);
pub const STEWARD: Point = Point::new(1177., 944.);
pub const DOCK: Point = Point::new(1007., 1068.);
/// Open stretch of quay used only by the client-side sparring rehearsal.
pub const SPAR_ENTRY: Point = Point::new(1174., 1011.);
pub const SPAR_RIVAL: Point = Point::new(1174., 1061.);
pub const SPAR_FOE_ID: usize = 0;
pub const WIDTH_X: (f32, f32) = (975., 1344.);
pub const DEPTH_Z: (f32, f32) = (819., 1152.);

/// Centers/footprints, array order shared by the meshes and physics.
pub const BUILDINGS: [(f32, f32, f32, f32); 5] = [
    (1259., 947., 86., 65.),  // Lantern Tea Guild
    (1073., 994., 54., 68.),  // riverside warehouse
    (1104., 890., 82., 39.),  // timber arcade
    (1259., 1080., 78., 54.), // shrine terraces
    (1120., 1114., 55., 40.), // customs storehouse
];

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum Quay {
    #[default]
    Unstarted,
    Inspect,
    Report,
    Complete,
}
impl Quay {
    pub fn unstarted(&self) -> bool {
        *self == Self::Unstarted
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Unstarted => "Speak to Harbormaster Lian in Moonwater Quay.",
            Self::Inspect => "Check the mooring ledger on the waterfront.",
            Self::Report => "Take the mooring ledger back to Lian.",
            Self::Complete => "Moonwater delivery logged.",
        }
    }
    pub fn destination(self) -> Point {
        if self == Self::Inspect { DOCK } else { STEWARD }
    }
    pub fn active(self) -> bool {
        matches!(self, Self::Inspect | Self::Report)
    }
}
pub fn contains(p: Point) -> bool {
    (WIDTH_X.0..=WIDTH_X.1).contains(&p.x) && (DEPTH_Z.0..=DEPTH_Z.1).contains(&p.z)
}
