#[path = "bot_court.rs"]
pub mod bot_court;
#[path = "road_company.rs"]
pub mod road_company;
use crate::city::{self, Quay};
use crate::companion::{CompanionCommand, SoloTrial, WARDEN_SILVER, WARDEN_XP};
use crate::expedition::{self, Expedition};
use crate::gear::Gear;
use crate::guild::{self, GuildView, StewardView};
use crate::navigation;
pub use crate::oath::Oath;
use crate::post::{self, Delivery, Post};
use crate::road_event::{self, RoadEvent};
use crate::trade::{self, Stack, TradeView};
use crate::vault::{self, Vault};
use crate::works::{Gathering, Inventory, WorkAction, WorksView};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

#[path = "combat.rs"]
mod combat;
#[path = "raider.rs"]
mod raider;
pub use raider::{REED_ENTRY, RaiderRole};
#[path = "reed_contract.rs"]
mod reed_contract;
pub use reed_contract::{ReedContract, ReedStatus};
#[path = "wild.rs"]
pub mod wild;

pub const TICK: f32 = 0.05;
pub const WIDTH: f32 = 1800.;
pub const DEPTH: f32 = 1200.;
pub const MAX_PLAYERS: usize = 16;
pub const CHAT_HISTORY: usize = 12;
pub const CHAT_CHARS: usize = 120;
pub const CHAT_INTERVAL_TICKS: u64 = 20;
pub const SPAWN: Point = Point::new(380., 700.);
pub const CHAPTER_START: Point = Point::new(429., 690.);
pub const ELDER: Point = Point::new(480., 680.);
pub const CHAPTER_LAMP: Point = Point::new(511., 646.);
pub const BRIDGE_Z: f32 = 695.;
/// Ground-level court at the southern end of the eastern customs road.
pub const SILVERPASS_LOOKOUT: Point = Point::new(1722., 836.);
/// Rock foot, pavilion and retaining wall; the forecourt is not blocked.
pub const SILVERPASS_FOOT: (f32, f32, f32, f32) = (1747., 789., 1800., 880.);
/// Foundation of the old Reed Road weighhouse, outside the fighting lanes.
pub const REED_WEIGHHOUSE: (f32, f32, f32, f32) = (1281., 556., 1341., 600.);
pub const GATE_X: f32 = 756.;
pub const GATE_Z: f32 = 695.;
pub const GATE_HALF_DOOR: f32 = 37.;
pub const GATE_HALF_SPAN: f32 = 141.;
pub const TRADER: Point = Point::new(716., 627.);
pub const MARKET_WALKUP: Point = Point::new(550., 711.);
pub const GATE_WALKUP: Point = Point::new(650., 695.);

pub const RIVER_LEFT: f32 = 834.;
pub const RIVER_RIGHT: f32 = 956.;
pub const CAMP: Point = Point::new(1450., 392.);
pub const COURT_BRAZIERS: [Point; 4] = [
    Point::new(1330., 362.),
    Point::new(1330., 444.),
    Point::new(1580., 362.),
    Point::new(1580., 444.),
];
pub const BLADE: u8 = 1;
pub const ART: u8 = 2;
// Shared coverage for walkability and the chase camera. Final component is roof height.
pub const WORKS_OBSTACLES: [(f32, f32, f32, f32, f32); 3] = [
    (500., 853., 539., 895., 79.),
    (456., 883., 513., 919., 58.),
    (373., 918., 391., 954., 41.),
];
pub const DASH: u8 = 4;
pub const TALK: u8 = 8;
pub const TONIC: u8 = 16;
pub const EQUIP_SEAL: u8 = 32;
pub const GUARD: u8 = 64;
pub const WARD_PENDANT: u8 = 128;
const COMBO_WINDOW: u8 = 23;
const GUARD_WINDOW: u8 = 7;
const PARRY_TICKS_REMAINING: u8 = 5;
/// Temporary counter window. It is sent only to the player who earned it.
pub const RIPOSTE_TICKS: u8 = 28;
pub const RIPOSTE_BONUS: u16 = 8;
pub const GUARD_COST: u16 = 12;
const GUARD_COOLDOWN: u8 = 30;

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Point {
    pub x: f32,
    pub z: f32,
}
impl Point {
    pub const fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }
    pub fn distance(self, other: Self) -> f32 {
        (self.x - other.x).hypot(self.z - other.z)
    }
    fn toward(self, other: Self, length: f32) -> Self {
        let d = self.distance(other);
        if d <= length {
            return other;
        }
        Self::new(
            self.x + (other.x - self.x) * length / d,
            self.z + (other.z - self.z) * length / d,
        )
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub enum School {
    #[default]
    JadeBlade,
    MistFan,
    StoneStaff,
}
impl School {
    pub const ALL: [Self; 3] = [Self::JadeBlade, Self::MistFan, Self::StoneStaff];
    pub fn name(self) -> &'static str {
        match self {
            Self::JadeBlade => "Warrior",
            Self::MistFan => "Archer",
            Self::StoneStaff => "Magic",
        }
    }
    pub fn art(self) -> &'static str {
        match self {
            Self::JadeBlade => "Crescent Cut",
            Self::MistFan => "Moonshot",
            Self::StoneStaff => "Runic Bell",
        }
    }
    pub fn spec(self) -> &'static str {
        match self {
            Self::JadeBlade => "Sword and counters",
            Self::MistFan => "Bow and retreat",
            Self::StoneStaff => "Spells and wards",
        }
    }
    pub const fn health(self) -> u16 {
        match self {
            Self::JadeBlade => 115,
            Self::MistFan => 90,
            Self::StoneStaff => 145,
        }
    }
    pub const fn reach(self) -> f32 {
        match self {
            Self::JadeBlade => 56.,
            Self::MistFan => 118.,
            Self::StoneStaff => 67.,
        }
    }
}
#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize)]
pub enum Quest {
    #[default]
    Unstarted,
    Hunt(u8),
    Return,
    Trial,
    Claim,
    Complete,
}
impl Quest {
    pub fn objective(self) -> String {
        match self {
            Self::Unstarted => "Meet Elder Lin at the western shrine.".into(),
            Self::Hunt(n) => format!("Clear the Reed Bridge patrol.  {n}/3"),
            Self::Return => "Return to Elder Lin for your first reward.".into(),
            Self::Trial => "Defeat the Iron Warden in the northeast camp.".into(),
            Self::Claim => "Return to Elder Lin to light the valley lantern.".into(),
            Self::Complete => "Chapter complete. Choose or swap your oath at Elder Lin.".into(),
        }
    }
}
/// Optional, solo post-chapter feat. Only the durable quest stage is saved;
/// neither the current fight nor the parry score can survive a reload.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub enum WardenMeasure {
    #[default]
    Unstarted,
    Accepted,
    Claim,
    Complete,
}
impl WardenMeasure {
    pub fn unstarted(&self) -> bool {
        *self == Self::Unstarted
    }

    pub fn destination(self) -> Option<Point> {
        match self {
            Self::Accepted => Some(CAMP),
            Self::Claim => Some(ELDER),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Unstarted => "Choose an oath, then speak to Elder Lin in solo play.",
            Self::Accepted => {
                "Parry the Warden above and below half health. Win without healing items, Wolf Mend or falling."
            }
            Self::Claim => "Return to Elder Lin for 220 XP and 70 silver.",
            Self::Complete => "Warden's Measure completed. Elder Lin paid the prize.",
        }
    }
}

const MEASURE_XP: u32 = 220;
const MEASURE_SILVER: u32 = 70;
const MEASURE_OPENING: u8 = 1;
const MEASURE_ENRAGED: u8 = 2;
const MEASURE_BOTH: u8 = MEASURE_OPENING | MEASURE_ENRAGED;
const MEASURE_RANGE: f32 = 235.;

fn fail_measure(active: &mut bool, h: &mut Hero, message: &str) {
    if std::mem::take(active) {
        h.warden_measure_parries = 0;
        notice(h, message);
    }
}

/// A school specialization earned after the Iron Warden. The server owns
/// the selected branch and resolves all combat changes from it.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Mastery {
    Precision,
    Flow,
}
impl Mastery {
    pub fn name(self) -> &'static str {
        match self {
            Self::Precision => "Precision",
            Self::Flow => "Flow",
        }
    }
    pub fn description(self, school: School) -> &'static str {
        match (self, school) {
            (Self::Precision, School::JadeBlade) => {
                "Wider perfect-parry window; third strike deals +8 damage."
            }
            (Self::Precision, School::MistFan) => {
                "Wider perfect-parry window; Moonshot deals +7 damage."
            }
            (Self::Precision, School::StoneStaff) => {
                "Wider perfect-parry window; a perfect parry refunds up to 12 qi."
            }
            (Self::Flow, School::JadeBlade) => {
                "Crescent Cut costs 19 qi and refreshes in 3 seconds."
            }
            (Self::Flow, School::MistFan) => "Moonshot costs 17 qi instead of 23.",
            (Self::Flow, School::StoneStaff) => {
                "Runic Bell costs 19 qi and guards for 1.8 seconds."
            }
        }
    }
}
#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Input {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loot: Option<crate::loot::LootAction>,
    /// Held mode. This is never part of a saved character.
    #[serde(default, skip_serializing_if = "is_false")]
    pub auto_engage: bool,
    /// Preferred manual lock, if the player has picked one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_target: Option<usize>,
    pub x: i8,
    pub z: i8,
    pub actions: u8,
    pub target: Option<usize>,
    pub oath: Option<Oath>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mastery: Option<Mastery>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub second_art: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gear: Option<Gear>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companion: Option<CompanionCommand>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::works::deserialize_input_work"
    )]
    pub work: Option<WorkAction>,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub work_seq: u64,
}
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum Effect {
    Strike,
    Art,
    SecondArt,
    Dash,
    Heal,
    Hurt,
    Guard,
    Parry,
    Exchange,
}
/// Server-resolved geometry, in world coordinates before the caster moves.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct CastTrace {
    pub origin: Point,
    pub end: Point,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq, Deserialize, Serialize)]
pub struct Riposte {
    pub foe: usize,
    pub ticks: u8,
}
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Hero {
    pub id: u64,
    pub name: String,
    pub school: School,
    pub at: Point,
    pub hp: u16,
    pub max_hp: u16,
    pub qi: u16,
    pub level: u8,
    pub xp: u32,
    pub coins: u32,
    pub tonics: u8,
    pub quest: Quest,
    #[serde(default, skip_serializing_if = "WardenMeasure::unstarted")]
    pub warden_measure: WardenMeasure,
    #[serde(default, skip_serializing_if = "wild::no_opening")]
    pub warden_measure_parries: u8,
    /// Named bridge leads seen during the main chapter; absent in old saves or rehearsals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patrol_marks: Option<u8>,
    pub cooldowns: [u8; 3],
    #[serde(default)]
    pub combo: u8,
    #[serde(default)]
    pub guard_ticks: u8,
    #[serde(default)]
    pub guard_cooldown: u8,
    #[serde(default)]
    pub second_art_cooldown: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub second_art_trace: Option<CastTrace>,
    /// Exact shot origin and target for the Archer's resolved J/K actions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrow_trace: Option<CastTrace>,
    #[serde(default)]
    pub vow_ticks: u8,
    #[serde(default, skip_serializing_if = "Gear::is_traveler")]
    pub gear: Gear,
    pub facing: Point,
    pub effect: Option<Effect>,
    pub effect_ticks: u8,
    pub notice: String,
    pub seal_unlocked: bool,
    pub seal_equipped: bool,
    pub warden_wins: u16,
    #[serde(default, skip_serializing_if = "wild::no_wins")]
    pub wild_wins: u16,
    #[serde(default, skip_serializing_if = "is_false")]
    pub silk_sigil: bool,
    #[serde(default, skip_serializing_if = "Inventory::is_empty")]
    pub works: Inventory,
    #[serde(default, skip_serializing_if = "is_false")]
    pub companion_active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warden_best: Option<u32>,
    #[serde(default)]
    pub companion_cooldown: u16,
    #[serde(default)]
    pub companion_assist_ticks: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fox_move: Option<crate::companion::FoxBeat>,
    #[serde(default, skip_serializing_if = "crate::companion::no_cooldown")]
    pub fox_strike_cooldown: u16,
    #[serde(default, skip_serializing_if = "crate::companion::no_cooldown")]
    pub fox_guard_cooldown: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fox_xp: Option<u16>,
    #[serde(
        default,
        skip_serializing_if = "crate::companion::FoxStance::is_balanced"
    )]
    pub fox_stance: crate::companion::FoxStance,
    #[serde(default, skip_serializing_if = "crate::companion::no_cooldown")]
    pub fox_stance_cooldown: u16,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fox_mark: Option<crate::companion::FoxMark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fox_xp_gain: Option<crate::companion::FoxGain>,
    #[serde(default, skip_serializing_if = "crate::companion::no_cooldown")]
    pub fox_ward_cooldown: u16,
    #[serde(default, skip_serializing_if = "wild::no_opening")]
    pub fox_ward_ticks: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warden_time: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warden_result: Option<u32>,
    #[serde(default)]
    pub skiff_cooldown: u8,
    #[serde(default, skip_serializing_if = "is_false")]
    pub wild_joined: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub wild_hit: bool,
    pub threatened: bool,
    #[serde(default)]
    pub oath: Option<Oath>,
    #[serde(default)]
    pub expedition: Expedition,
    #[serde(default)]
    pub quay: Quay,
    #[serde(default, skip_serializing_if = "crate::survey::Survey::unstarted")]
    pub survey: crate::survey::Survey,
    #[serde(default, skip_serializing_if = "crate::kiln::Kiln::unstarted")]
    pub kiln: crate::kiln::Kiln,
    #[serde(default)]
    pub mastery: Option<Mastery>,
    #[serde(default)]
    pub vault: Vault,
    #[serde(default)]
    pub ward_pendant: bool,
    #[serde(default, skip_serializing_if = "Post::unstarted")]
    pub post: Post,
    #[serde(default, skip_serializing_if = "crate::loot::Pouch::is_empty")]
    pub loot: crate::loot::Pouch,
    #[serde(default, skip_serializing_if = "wild::no_opening")]
    pub loot_cooldown: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loot_gain: Option<crate::loot::LootGain>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_focus: Option<usize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub riposte: Option<Riposte>,
}
/// Advisory targeting state, based on the same geometry and eligibility as combat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetAim {
    Clear,
    Unavailable,
    OutOfRange,
    Obstructed,
}

impl Hero {
    pub fn target_aim(&self, target: &Foe, reach: f32) -> TargetAim {
        if !combat::can_hit(self, target) {
            TargetAim::Unavailable
        } else if self.at.distance(target.at) > reach {
            TargetAim::OutOfRange
        } else if !clear_combat_path(self.at, target.at) {
            TargetAim::Obstructed
        } else {
            TargetAim::Clear
        }
    }

    pub fn riposte_against(&self, foe: usize) -> Option<Riposte> {
        self.riposte.filter(|r| r.foe == foe && r.ticks > 0)
    }

    pub fn xp_needed(&self) -> Option<u32> {
        crate::progression::xp_needed(self.level)
    }

    pub fn can_auto_strike(&self, target: &Foe) -> bool {
        self.hp > 0
            && self.cooldowns[0] <= 1
            && self.guard_ticks == 0
            && self.vow_ticks == 0
            && !(self.effect == Some(Effect::Dash) && self.effect_ticks > 0)
            && combat::can_hit(self, target)
            && self.at.distance(target.at) <= self.school.reach()
            && clear_combat_path(self.at, target.at)
    }

    pub(super) fn add_loot(&mut self, item: crate::loot::LootKind) {
        if self.loot.collect(item) {
            let count = self
                .loot_gain
                .filter(|g| g.kind == item)
                .map_or(1, |g| g.count.saturating_add(1));
            self.loot_gain = Some(crate::loot::LootGain {
                kind: item,
                count,
                ticks: 76,
            });
        }
    }

    pub fn parry_window_ticks(&self) -> u8 {
        GUARD_WINDOW - PARRY_TICKS_REMAINING
            + 1
            + u8::from(self.mastery == Some(Mastery::Precision))
    }

    /// True only for a specific uncredited chapter captain, not for a
    /// different raider sharing the same movement/attack role.
    pub fn needs_patrol_slot(&self, id: usize) -> bool {
        id < 3 && self.patrol_marks.is_some_and(|mask| mask & (1 << id) == 0)
    }

    pub fn patrol_remaining(&self) -> impl Iterator<Item = RaiderRole> + '_ {
        [RaiderRole::Cutter, RaiderRole::Lancer, RaiderRole::Sapper]
            .into_iter()
            .filter(|role| {
                self.patrol_marks
                    .is_some_and(|mask| mask & role.patrol_bit() == 0)
            })
    }

    fn face_point(&mut self, target: Point) {
        let distance = self.at.distance(target);
        if distance > f32::EPSILON {
            self.facing = Point::new(
                (target.x - self.at.x) / distance,
                (target.z - self.at.z) / distance,
            );
        }
    }

    pub fn art_cost(&self) -> u16 {
        let base = match (self.mastery, self.school) {
            (Some(Mastery::Flow), School::MistFan) => 17,
            (Some(Mastery::Flow), _) => 19,
            _ => 23,
        };
        base + if self.ward_pendant { 2 } else { 0 }
    }

    pub fn art_cooldown(&self) -> u8 {
        if self.mastery == Some(Mastery::Flow) && self.school == School::JadeBlade {
            60
        } else {
            72
        }
    }

    pub fn mastery_unlocked(&self) -> bool {
        self.level >= 2 && self.seal_unlocked
    }

    fn seal_bonus(&self) -> u16 {
        let seal = if self.seal_equipped { 8 } else { 0 };
        seal + self.oath.map_or(0, Oath::weapon_bonus)
    }
    fn health_cap(&self) -> u16 {
        (self.school.health()
            + crate::progression::health_bonus(self.level)
            + self.oath.map_or(0, Oath::health_bonus)
            + if self.storm_pearl() {
                wild::PEARL_HP
            } else {
                0
            })
        .saturating_add_signed(self.gear.health_bonus())
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum AttackKind {
    RaiderSwing,
    CrescentSweep,
    IronQuake,
    WindglassGust,
    GlassPulse,
    VaultCross,
    VaultSweep,
    WildCharge,
    WildRing,
    KilnPulse,
    KilnLane,
}
impl AttackKind {
    pub fn is_kiln(self) -> bool {
        matches!(self, Self::KilnPulse | Self::KilnLane)
    }
    pub fn is_vault(self) -> bool {
        matches!(self, Self::VaultCross | Self::VaultSweep)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::RaiderSwing => "Raider swing",
            Self::CrescentSweep => "Crescent sweep",
            Self::IronQuake => "Iron quake",
            Self::WindglassGust => "Sentinel wind lane",
            Self::GlassPulse => "Shattering pulse",
            Self::VaultCross => "Crossed ward lines",
            Self::VaultSweep => "Threshing sweep",
            Self::WildCharge => "Antler rush",
            Self::WildRing => "Storm ring",
            Self::KilnPulse => "Furnace pulse",
            Self::KilnLane => "Cinder lane",
        }
    }
    fn damage(self) -> u16 {
        match self {
            Self::RaiderSwing => 8,
            Self::CrescentSweep => 24,
            Self::IronQuake => 34,
            Self::WindglassGust => 26,
            Self::GlassPulse => 20,
            Self::VaultCross => 30,
            Self::VaultSweep => 24,
            Self::WildCharge => 29,
            Self::WildRing => 34,
            Self::KilnPulse => 25,
            Self::KilnLane => 30,
        }
    }
}
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Telegraph {
    pub at: Point,
    pub kind: AttackKind,
    pub radius: f32,
    pub ticks: u8,
    pub initial: u8,
    #[serde(default)]
    pub direction: Option<Point>,
}
impl Telegraph {
    pub fn wind_lane(self) -> Option<(Point, f32)> {
        match self.kind {
            AttackKind::RaiderSwing => self.direction.map(|dir| (dir, raider::HALF_WIDTH)),
            AttackKind::WindglassGust => self.direction.map(|dir| (dir, 25.)),
            AttackKind::KilnLane => self.direction.map(|dir| (dir, 22.)),
            AttackKind::WildCharge => self.direction.map(|dir| (dir, wild::CHARGE_HALF_WIDTH)),
            _ => None,
        }
    }

    pub fn ring_inner(self) -> Option<f32> {
        (self.kind == AttackKind::WildRing).then_some(wild::RING_INNER)
    }

    pub fn sweep_lane(self) -> Option<(Point, f32)> {
        if self.kind == AttackKind::VaultSweep {
            self.direction.map(|dir| (dir, vault::SWEEP_HALF_WIDTH))
        } else {
            None
        }
    }

    pub fn cross_lane(self) -> Option<(Point, f32)> {
        if self.kind == AttackKind::VaultCross {
            self.direction.map(|dir| (dir, 17.))
        } else {
            None
        }
    }

    pub fn contains(self, at: Point) -> bool {
        if let Some(inner) = self.ring_inner() {
            let d = at.distance(self.at);
            d > inner && d <= self.radius
        } else if let Some((dir, width)) = self.sweep_lane() {
            let dx = at.x - self.at.x;
            let dz = at.z - self.at.z;
            let u = (dx * dir.x + dz * dir.z).abs();
            let v = (dx * dir.z - dz * dir.x).abs();
            u <= self.radius + 0.001 && v <= width + 0.001
        } else if let Some((dir, width)) = self.cross_lane() {
            let dx = at.x - self.at.x;
            let dz = at.z - self.at.z;
            let u = (dx * dir.x + dz * dir.z).abs();
            let v = (dx * dir.z - dz * dir.x).abs();
            (u <= self.radius + 0.001 && v <= width + 0.001)
                || (v <= self.radius + 0.001 && u <= width + 0.001)
        } else if let Some((dir, half_width)) = self.wind_lane() {
            let dx = at.x - self.at.x;
            let dz = at.z - self.at.z;
            let along = dx * dir.x + dz * dir.z;
            let across = dx * dir.z - dz * dir.x;
            (-0.001..=self.radius + 0.001).contains(&along) && across.abs() <= half_width + 0.001
        } else {
            at.distance(self.at) <= self.radius
        }
    }
}
fn kiln_marks_empty(v: &u8) -> bool {
    *v == 0
}
fn is_zero(v: &u64) -> bool {
    *v == 0
}
fn is_false(v: &bool) -> bool {
    !*v
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Progress {
    pub schema: u8,
    pub school: School,
    pub level: u8,
    pub xp: u32,
    pub coins: u32,
    pub tonics: u8,
    pub quest: Quest,
    #[serde(default, skip_serializing_if = "WardenMeasure::unstarted")]
    pub warden_measure: WardenMeasure,
    /// Named bridge leads seen during the main chapter; absent in old saves or rehearsals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patrol_marks: Option<u8>,
    pub seal_unlocked: bool,
    pub seal_equipped: bool,
    pub warden_wins: u16,
    #[serde(default, skip_serializing_if = "wild::no_wins")]
    pub wild_wins: u16,
    #[serde(default, skip_serializing_if = "is_false")]
    pub silk_sigil: bool,
    #[serde(default, skip_serializing_if = "Inventory::is_empty")]
    pub works: Inventory,
    #[serde(default, skip_serializing_if = "is_false")]
    pub companion_active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fox_xp: Option<u16>,
    #[serde(
        default,
        skip_serializing_if = "crate::companion::FoxStance::is_balanced"
    )]
    pub fox_stance: crate::companion::FoxStance,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub warden_best: Option<u32>,
    #[serde(default)]
    pub oath: Option<Oath>,
    #[serde(default)]
    pub expedition: Expedition,
    #[serde(default, skip_serializing_if = "Quay::unstarted")]
    pub quay: Quay,
    #[serde(default, skip_serializing_if = "crate::survey::Survey::unstarted")]
    pub survey: crate::survey::Survey,
    #[serde(default, skip_serializing_if = "crate::kiln::Kiln::unstarted")]
    pub kiln: crate::kiln::Kiln,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mastery: Option<Mastery>,
    #[serde(default, skip_serializing_if = "Vault::unstarted")]
    pub vault: Vault,
    #[serde(default, skip_serializing_if = "is_false")]
    pub ward_pendant: bool,
    #[serde(default, skip_serializing_if = "Post::unstarted")]
    pub post: Post,
    #[serde(default, skip_serializing_if = "Gear::is_traveler")]
    pub gear: Gear,
    #[serde(default, skip_serializing_if = "crate::loot::Pouch::is_empty")]
    pub loot: crate::loot::Pouch,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Foe {
    pub id: usize,
    pub at: Point,
    pub home: Point,
    pub hp: u16,
    pub max_hp: u16,
    pub boss: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub wild: bool,
    #[serde(default, skip_serializing_if = "is_false")]
    pub wild_engaged: bool,
    #[serde(skip)]
    wild_waypoint: usize,
    #[serde(skip)]
    wild_rush: Option<(Point, u8)>,
    #[serde(default, skip_serializing_if = "wild::no_opening")]
    storm_opening: u8,
    #[serde(default, skip_serializing_if = "wild::no_opening")]
    vault_opening: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    vault_impact: Option<AttackKind>,
    #[serde(skip)]
    raider_drive: Option<Point>,
    #[serde(default)]
    pub expedition: bool,
    #[serde(default)]
    pub vault: bool,
    pub hit: u8,
    pub last_hit: u16,
    pub telegraph: Option<Telegraph>,
    #[serde(skip)]
    sequence: u8,
    respawn: u16,
    strike: u8,
    #[serde(skip)]
    contributors: BTreeSet<u64>,
}
impl Foe {
    pub fn vault_opening_ticks(&self) -> u8 {
        self.vault_opening
    }

    pub fn vault_recovery_ticks(&self) -> u8 {
        if self.vault { self.strike } else { 0 }
    }

    pub fn vault_last_attack(&self) -> Option<AttackKind> {
        self.vault_impact
    }

    pub fn kiln_guardian(&self) -> bool {
        self.id == crate::kiln::FOE
    }

    pub fn name(&self) -> &'static str {
        if self.kiln_guardian() {
            "Cinder Keeper"
        } else if self.wild {
            wild::NAME
        } else if self.vault {
            "Lantern Vaultkeeper"
        } else if self.expedition {
            "Windglass Sentinel"
        } else if self.boss {
            "Iron Warden"
        } else {
            "Reed Raider"
        }
    }
}
/// A single shared-world message. The sender is always the joined hero's name.
#[derive(Clone, Debug, Deserialize, Serialize, Eq, PartialEq)]
pub struct ChatLine {
    pub seq: u64,
    pub from: String,
    pub text: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct View {
    pub own: u64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub waygates: bool,
    #[serde(default, skip_serializing_if = "kiln_marks_empty")]
    pub kiln_signals: u8,
    pub heroes: Vec<Hero>,
    pub foes: Vec<Foe>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chat: Vec<ChatLine>,
    /// Feedback for this connection only. Never stored on the public hero.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_error: Option<String>,
    #[serde(default)]
    pub road_event: RoadEvent,
    /// Personalized by the authenticated host, never broadcast by World.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub party: Option<crate::wire::PartyView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trade: Option<TradeView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guild: Option<GuildView>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steward: Option<StewardView>,
    #[serde(default)]
    pub works: WorksView,
}
impl View {
    pub fn tonic_price(&self) -> u32 {
        guild::tonic_price(self.road_event.tonic_price(), self.steward.as_ref())
    }
}
// Up to 150 ms of leniency, confined to the existing cooldown.
const OFFENSE_BUFFER_TICKS: u8 = 3;

#[derive(Clone, Copy)]
enum Offense {
    Strike,
    Art,
    FollowUp,
}

impl Offense {
    fn cooldown(self, h: &Hero) -> u8 {
        match self {
            Self::Strike => h.cooldowns[0],
            Self::Art => h.cooldowns[1],
            Self::FollowUp => h.second_art_cooldown,
        }
    }

    fn affordable(self, h: &Hero) -> bool {
        match self {
            Self::Strike => true,
            Self::Art => h.qi >= h.art_cost(),
            Self::FollowUp => h.qi >= h.second_art_cost(),
        }
    }
}

#[derive(Clone, Copy)]
struct PendingOffense {
    skill: Offense,
    target: Option<usize>,
    expires: u64,
}

struct Player {
    offense: Option<PendingOffense>,
    measure_active: bool,
    auto_origin: Option<Point>,
    hero: Hero,
    input: Input,
    fresh: u64,
    guard: u8,
    combo_ticks: u8,
    chat_since: u64,
    chat_ready: u64,
    in_silk: bool,
    kiln_signals: u8,
}
/// Local practice presentation; deliberately absent from View and saved progress.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SparringOutcome {
    Waiting,
    Fighting,
    Won,
    Lost,
}

#[derive(Default)]
struct SparringClock {
    first: Option<u64>,
    final_result: Option<(u64, SparringOutcome)>,
}

impl SparringClock {
    fn engage(&mut self, tick: u64) {
        self.first.get_or_insert(tick);
    }
    fn finish(&mut self, tick: u64, result: SparringOutcome) {
        self.engage(tick);
        self.final_result.get_or_insert((tick, result));
    }
    fn status(&self, tick: u64) -> (SparringOutcome, u64) {
        let Some(first) = self.first else {
            return (SparringOutcome::Waiting, 0);
        };
        let (end, result) = self
            .final_result
            .unwrap_or((tick, SparringOutcome::Fighting));
        (result, end.saturating_sub(first))
    }
}

pub struct World {
    bot_court: Option<bot_court::Court>,
    road_company: Option<road_company::Company>,
    players: BTreeMap<u64, Player>,
    foes: Vec<Foe>,
    next: u64,
    ticks: u64,
    expedition_allowed: bool,
    vault_allowed: bool,
    quay_sparring: bool,
    storm_rehearsal: bool,
    vault_rehearsal: bool,
    fox_rehearsal: bool,
    measure_rehearsal: bool,
    bond_trial: Option<crate::bond::BondTrial>,
    survey_rehearsal: bool,
    kiln_rehearsal: bool,
    sparring_clock: SparringClock,
    reed_contract: Option<ReedStatus>,
    chat: VecDeque<ChatLine>,
    next_chat: u64,
    warden_trial: Option<SoloTrial>,
    road_event: RoadEvent,
    works: Gathering,
    steward: Option<StewardView>,
}

fn spawn_position(id: u64) -> Point {
    if id == 1 {
        return SPAWN;
    }
    let slot = (id.saturating_sub(2) % 15) as f32;
    let theta = slot * std::f32::consts::TAU / 15.;
    let at = Point::new(SPAWN.x + 43. * theta.cos(), SPAWN.z + 40. * theta.sin());
    if walkable(at) { at } else { SPAWN }
}

pub(crate) fn obstacle_rects() -> impl Iterator<Item = (f32, f32, f32, f32)> {
    let gate_dx = 28.;
    let inner = GATE_HALF_DOOR - 8.;
    let outer = GATE_HALF_SPAN + 8.;
    [
        (RIVER_LEFT, 0., RIVER_RIGHT, BRIDGE_Z - 45.),
        (RIVER_LEFT, BRIDGE_Z + 45., RIVER_RIGHT, DEPTH),
        (
            GATE_X - gate_dx,
            GATE_Z - outer,
            GATE_X + gate_dx,
            GATE_Z - inner,
        ),
        (
            GATE_X - gate_dx,
            GATE_Z + inner,
            GATE_X + gate_dx,
            GATE_Z + outer,
        ),
        (589., 599., 619., 621.),
        SILVERPASS_FOOT,
        REED_WEIGHHOUSE,
        (
            CHAPTER_LAMP.x - 8.,
            CHAPTER_LAMP.z - 13.5,
            CHAPTER_LAMP.x + 8.,
            CHAPTER_LAMP.z + 2.5,
        ),
    ]
    .into_iter()
    .chain(vault::WALLS)
    .chain(crate::kiln::solids())
    .chain(crate::survey::SITES.into_iter().map(|site| {
        let (x0, z0, x1, z1, _) = site.solid();
        (x0, z0, x1, z1)
    }))
    .chain(crate::waygate::solids().map(|(a, b, c, d, _)| (a, b, c, d)))
    .chain(std::iter::once({
        let (x0, z0, x1, z1, _) = guild::BOARD_SOLID;
        (x0, z0, x1, z1)
    }))
    .chain(std::iter::once({
        let (x0, z0, x1, z1, _) = trade::COUNTER;
        (x0, z0, x1, z1)
    }))
    .chain(
        WORKS_OBSTACLES
            .into_iter()
            .chain(expedition::ARCADES)
            .map(|(x0, z0, x1, z1, _)| (x0, z0, x1, z1)),
    )
    .chain(
        COURT_BRAZIERS
            .into_iter()
            .map(|p| (p.x - 13., p.z - 13., p.x + 13., p.z + 13.)),
    )
    .chain(MARKET_COUNTERS.into_iter().map(|c| {
        (
            c.x - c.w * 0.5 - 3.,
            c.z - c.d * 0.5 - 3.,
            c.x + c.w * 0.5 + 3.,
            c.z + c.d * 0.5 + 3.,
        )
    }))
    .chain(
        BUILDINGS
            .into_iter()
            .chain(city::BUILDINGS)
            .map(|(x, z, w, d)| {
                (
                    x - w * 0.5 - 9.,
                    z - d * 0.5 - 9.,
                    x + w * 0.5 + 9.,
                    z + d * 0.5 + 9.,
                )
            }),
    )
}

pub fn walkable(p: Point) -> bool {
    (28.0..=WIDTH - 28.).contains(&p.x)
        && (28.0..=DEPTH - 28.).contains(&p.z)
        && !obstacle_rects().any(|(x0, z0, x1, z1)| p.x > x0 && p.x < x1 && p.z > z0 && p.z < z1)
}
#[derive(Clone, Copy)]
pub enum MarketTrade {
    Tea,
    Ceramics,
    Dyes,
    Produce,
}

#[derive(Clone, Copy)]
pub struct MarketCounter {
    pub x: f32,
    pub z: f32,
    pub w: f32,
    pub d: f32,
    pub trade: MarketTrade,
}

pub const MARKET_COUNTERS: [MarketCounter; 4] = [
    MarketCounter {
        x: 665.,
        z: 619.,
        w: 46.,
        d: 20.,
        trade: MarketTrade::Tea,
    },
    MarketCounter {
        x: 687.,
        z: 779.,
        w: 49.,
        d: 23.,
        trade: MarketTrade::Ceramics,
    },
    MarketCounter {
        x: 527.,
        z: 787.,
        w: 43.,
        d: 20.,
        trade: MarketTrade::Dyes,
    },
    MarketCounter {
        x: 370.,
        z: 780.,
        w: 43.,
        d: 18.,
        trade: MarketTrade::Produce,
    },
];

pub const BUILDINGS: [(f32, f32, f32, f32); 5] = [
    (480., 555., 190., 104.),
    (290., 567., 108., 77.),
    (278., 797., 114., 82.),
    (614., 781., 122., 91.),
    (1460., 230., 165., 104.),
];
fn move_to(pos: &mut Point, dx: f32, dz: f32) {
    let x = Point::new(pos.x + dx, pos.z);
    if walkable(x) {
        pos.x = x.x;
    }
    let z = Point::new(pos.x, pos.z + dz);
    if walkable(z) {
        pos.z = z.z;
    }
}
// The shared collision map is also the authoritative combat cover map. Sample
// the straight path rather than trusting the client's target selection.
fn clear_combat_path(a: Point, b: Point) -> bool {
    crate::navigation::clear_path(a, b)
}

fn move_foe_toward(at: &mut Point, target: Point, speed: f32) {
    let next = at.toward(target, speed);
    // Apply the same per-axis sliding as players so a diagonal chase can
    // continue along a wall, but can't enter the wall itself.
    move_to(at, next.x - at.x, next.z - at.z);
}

fn deliver_post(h: &mut Hero, branch: Delivery) {
    debug_assert_eq!(h.post, Post::Carry);
    let (coins, tonics) = branch.reward();
    h.post = Post::Complete(branch);
    h.coins = (h.coins + coins).min(1_000_000);
    h.tonics = h.tonics.saturating_add(tonics).min(9);
    notice(
        h,
        match branch {
            Delivery::Inn => {
                "Keeper Ren: The inn can take in six more tonight. Here, 8 silver and up to two tonics from our stores."
            }
            Delivery::Dyer => {
                "Merchant Wen: That linen will keep the rain off the dye vats. Take these 18 silver, and tell Mei the dye house owes her."
            }
        },
    );
}

fn notice(h: &mut Hero, msg: &str) {
    h.notice = msg.into();
}
fn fx(h: &mut Hero, fx: Effect) {
    h.arrow_trace = None;
    h.effect = Some(fx);
    h.effect_ticks = match fx {
        Effect::SecondArt => 12,
        Effect::Exchange => 26,
        _ => 8,
    };
    if fx != Effect::SecondArt {
        h.second_art_trace = None;
    }
}
fn reward(h: &mut Hero, xp: u32, coins: u32) {
    h.coins = h.coins.saturating_add(coins);
    let old_level = h.level;
    (h.level, h.xp) = crate::progression::advance(h.level, h.xp.saturating_add(xp));
    if h.level > old_level {
        h.max_hp = h.health_cap();
        h.hp = h.max_hp;
        h.qi = 100;
    }
}
const AUTO_REACH: f32 = 154.;
const AUTO_PURSUIT: f32 = 205.;
const AUTO_LEASH: f32 = 238.;

fn auto_foe<'a>(
    h: &Hero,
    origin: Point,
    preferred: Option<usize>,
    foes: &'a [Foe],
    sparring: bool,
) -> Option<&'a Foe> {
    let eligible = |e: &&Foe| {
        let permitted = preferred == Some(e.id)
            || (!e.boss && !e.expedition)
            || (e.boss && h.quest == Quest::Trial)
            || (e.expedition && h.expedition == Expedition::Hunt);
        let radius = if h.auto_focus == Some(e.id) || preferred == Some(e.id) {
            AUTO_PURSUIT
        } else {
            AUTO_REACH
        };
        permitted
            && combat::can_hit(h, e)
            && (sparring || !city::contains(e.at))
            && e.at.distance(origin) <= AUTO_LEASH
            && h.at.distance(e.at) <= radius
            && clear_combat_path(h.at, e.at)
    };
    let mut eligible = foes.iter().filter(eligible);
    let preferred = preferred.or(h.auto_focus);
    eligible
        .clone()
        .find(|e| Some(e.id) == preferred)
        .or_else(|| {
            eligible.by_ref().min_by(|a, b| {
                h.at.distance(a.at)
                    .total_cmp(&h.at.distance(b.at))
                    .then_with(|| a.id.cmp(&b.id))
            })
        })
}

fn fox_eligible(h: &Hero, foe: &Foe) -> bool {
    combat::can_hit(h, foe)
        && foe.contributors.contains(&h.id)
        && h.at.distance(foe.at) <= crate::companion::FOX_REACH
        && clear_combat_path(h.at, foe.at)
}

fn apply_loot(h: &mut Hero, action: crate::loot::LootAction, danger: bool) {
    use crate::loot::{LootAction, LootKind, SALVE_COOLDOWN, SALVE_HEAL, WEN_RANGE};
    match action {
        LootAction::UseSalve => {
            if h.hp == 0 || h.hp >= h.max_hp || h.loot_cooldown > 0 {
                notice(h, "Reed Salve: needs missing health and a ready pouch.");
            } else if h.loot.spend(LootKind::ReedSalve) {
                let healed = SALVE_HEAL.min(h.max_hp - h.hp);
                h.hp += healed;
                h.loot_cooldown = SALVE_COOLDOWN;
                fx(h, Effect::Heal);
                notice(h, &format!("Reed Salve: recovered {healed} HP."));
            } else {
                notice(h, "No Reed Salve in your bag.");
            }
        }
        LootAction::Sell(kind) => {
            let silver = kind.silver_value();
            if h.at.distance(TRADER) > WEN_RANGE || danger {
                notice(h, "Take your spoils to Wen outside combat to sell.");
            } else if h.coins > 1_000_000 - silver {
                notice(h, "Make room for the silver before selling.");
            } else if h.loot.spend(kind) {
                h.coins += silver;
                notice(h, &format!("Sold {} for {silver} silver.", kind.name()));
            } else {
                notice(h, "That item is not in your bag.");
            }
        }
    }
}
pub fn safe_name(value: &str) -> String {
    let result: String = value
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '-' | '_'))
        .take(18)
        .collect();
    let s = result.trim();
    if s.is_empty() {
        "Wanderer".into()
    } else {
        s.into()
    }
}

// Plain text, one line. Reject embedded controls and direction overrides rather
// than joining fragments that could change the intended recipient or meaning.
fn chat_text(message: &str) -> Result<String, &'static str> {
    if message.chars().nth(CHAT_CHARS).is_some() {
        return Err("Keep world chat to 120 characters.");
    }
    if message.chars().any(|c| {
        c.is_control()
            || matches!(c,
            '\u{00ad}' | '\u{061c}' | '\u{200b}' | '\u{200e}' | '\u{200f}'
            | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')
    }) {
        return Err("World chat accepts one line of plain text.");
    }
    let text = message.split_whitespace().collect::<Vec<_>>().join(" ");
    if text
        .trim_matches(['\u{200c}', '\u{200d}', '\u{fe0f}', ' '])
        .is_empty()
    {
        return Err("Enter a message first.");
    }
    if text.starts_with('/') {
        return Err("No slash commands or whispers. World chat is shared with everyone here.");
    }
    Ok(text)
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod checkpoint_market_test {
    use super::*;
    use crate::road_event::{BUNDLE_GOAL, RoadPhase::*};

    #[test]
    fn saved_market_stage_never_restores_obsolete_carriers_or_invalid_phases() {
        let mut w = World::shared();
        w.restore_market_outcome(Hauling, 100);
        w.restore_market_outcome(Restored, 0);
        assert_eq!(w.market_outcome(), None);
        w.restore_market_outcome(Restored, u16::MAX);
        assert_eq!(
            w.market_outcome(),
            Some((Restored, road_event::RESTORED_TICKS))
        );
        let mut next = World::shared();
        let (phase, remaining) = w.market_outcome().unwrap();
        next.restore_market_outcome(phase, remaining - 4);
        let id = next.join("Guest", School::StoneStaff).unwrap();
        let road = next.view(id).road_event;
        assert_eq!(road.delivered, BUNDLE_GOAL);
        assert!(road.carriers.is_empty() && road.skiff_open());
        assert_eq!(road.tonic_price(), 5);
        next.restore_market_outcome(Shortage, 20);
        assert_eq!(next.view(id).road_event.phase, Restored);
    }
}
impl World {
    /// Shared worlds never issue solo trial records, even for the first joiner.
    pub fn shared() -> Self {
        Self {
            bot_court: None,
            road_company: None,
            warden_trial: None,
            ..Self::new()
        }
    }

    pub fn new() -> Self {
        let patrols = [
            (
                RaiderRole::Cutter.patrol_home().x,
                RaiderRole::Cutter.patrol_home().z,
            ),
            (
                RaiderRole::Lancer.patrol_home().x,
                RaiderRole::Lancer.patrol_home().z,
            ),
            (
                RaiderRole::Sapper.patrol_home().x,
                RaiderRole::Sapper.patrol_home().z,
            ),
            (1165., 505.),
            (1355., 710.),
            (1530., 660.),
            (1290., 330.),
            (1570., 488.),
            (wild::ROUTE[0].x, wild::ROUTE[0].z),
            (expedition::SENTINEL.x, expedition::SENTINEL.z),
            (crate::vault::GUARDIAN.x, crate::vault::GUARDIAN.z),
            (CAMP.x, CAMP.z),
        ];
        let mut foes: Vec<Foe> = patrols
            .into_iter()
            .enumerate()
            .map(|(id, (x, z))| {
                let boss = id == patrols.len() - 1;
                let vault = id == patrols.len() - 2;
                let expedition = id == patrols.len() - 3;
                let wild = id == patrols.len() - 4;
                let hp = if wild {
                    wild::MAX_HP
                } else if boss {
                    270
                } else if expedition {
                    216
                } else if vault {
                    285
                } else {
                    64
                };
                let at = Point::new(x, z);
                Foe {
                    id,
                    at,
                    home: at,
                    hp: if expedition || vault { 0 } else { hp },
                    max_hp: hp,
                    boss,
                    wild,
                    wild_engaged: false,
                    wild_waypoint: 1,
                    wild_rush: None,
                    storm_opening: 0,
                    vault_opening: 0,
                    vault_impact: None,
                    raider_drive: None,
                    expedition,
                    vault,
                    hit: 0,
                    last_hit: 0,
                    telegraph: None,
                    sequence: 0,
                    respawn: if expedition || vault { u16::MAX } else { 0 },
                    strike: 0,
                    contributors: BTreeSet::new(),
                }
            })
            .collect();
        let mut kiln_guardian = foes.iter().find(|f| f.expedition).unwrap().clone();
        kiln_guardian.id = crate::kiln::FOE;
        kiln_guardian.at = crate::kiln::HEARTH;
        kiln_guardian.home = kiln_guardian.at;
        kiln_guardian.max_hp = 204;
        kiln_guardian.expedition = false;
        let mut warden = foes.pop().expect("Warden slot");
        debug_assert!(warden.boss);
        debug_assert_eq!(foes.len(), kiln_guardian.id);
        warden.id += 1;
        foes.push(kiln_guardian);
        foes.push(warden);
        Self {
            players: BTreeMap::new(),
            bot_court: None,
            road_company: None,
            foes,
            next: 1,
            ticks: 0,
            expedition_allowed: true,
            vault_allowed: true,
            quay_sparring: false,
            storm_rehearsal: false,
            vault_rehearsal: false,
            fox_rehearsal: false,
            measure_rehearsal: false,
            bond_trial: None,
            survey_rehearsal: false,
            kiln_rehearsal: false,
            sparring_clock: SparringClock::default(),
            reed_contract: None,
            chat: VecDeque::with_capacity(CHAT_HISTORY),
            next_chat: 1,
            warden_trial: Some(SoloTrial::default()),
            road_event: RoadEvent::default(),
            works: Gathering::default(),
            steward: None,
        }
    }
    pub fn join(&mut self, name: &str, school: School) -> Option<u64> {
        if self.bond_trial.is_some()
            || self.kiln_rehearsal
            || self.reed_contract.is_some()
            || self.storm_rehearsal
            || self.vault_rehearsal
            || self.fox_rehearsal
            || self.measure_rehearsal
            || self.players.len()
                >= if self.bot_court.is_some() || self.road_company.is_some() {
                    21
                } else {
                    MAX_PLAYERS
                }
        {
            return None;
        }
        let id = self.next;
        self.next += 1;
        let max_hp = school.health();
        let hero = Hero {
            id,
            name: safe_name(name),
            school,
            at: spawn_position(id),
            hp: max_hp,
            max_hp,
            qi: 100,
            level: 1,
            xp: 0,
            coins: 0,
            tonics: 3,
            quest: Quest::Unstarted,
            warden_measure: WardenMeasure::Unstarted,
            warden_measure_parries: 0,
            patrol_marks: None,
            cooldowns: [0; 3],
            combo: 0,
            guard_ticks: 0,
            guard_cooldown: 0,
            second_art_cooldown: 0,
            second_art_trace: None,
            arrow_trace: None,
            vow_ticks: 0,
            gear: Gear::Traveler,
            facing: Point::new(1., 0.),
            effect: None,
            effect_ticks: 0,
            notice: "Speak to Elder Lin to begin.".into(),
            seal_unlocked: false,
            seal_equipped: false,
            warden_wins: 0,
            wild_wins: 0,
            silk_sigil: false,
            works: Inventory::default(),
            wild_joined: false,
            wild_hit: false,
            companion_active: false,
            companion_cooldown: 0,
            companion_assist_ticks: 0,
            fox_move: None,
            fox_strike_cooldown: 0,
            fox_guard_cooldown: 0,
            fox_xp: None,
            fox_stance: Default::default(),
            fox_stance_cooldown: 0,
            fox_mark: None,
            fox_xp_gain: None,
            fox_ward_cooldown: 0,
            fox_ward_ticks: 0,
            warden_time: None,
            warden_result: None,
            warden_best: None,
            skiff_cooldown: 0,
            threatened: false,
            oath: None,
            expedition: Expedition::Dormant,
            quay: Quay::Unstarted,
            survey: crate::survey::Survey::Unstarted,
            kiln: crate::kiln::Kiln::Unstarted,
            mastery: None,
            vault: Vault::Unstarted,
            ward_pendant: false,
            post: Post::Unstarted,
            loot: crate::loot::Pouch::default(),
            loot_cooldown: 0,
            loot_gain: None,
            auto_focus: None,
            riposte: None,
        };
        self.players.insert(
            id,
            Player {
                offense: None,
                measure_active: false,
                auto_origin: None,
                hero,
                input: Input::default(),
                fresh: self.ticks,
                guard: 0,
                combo_ticks: 0,
                chat_since: self.next_chat,
                in_silk: false,
                kiln_signals: 0,
                chat_ready: 0,
            },
        );
        Some(id)
    }
    /// Start or resume beside the Western Shrine. Positions never persist
    /// mid-combat: a reloaded solo trail always starts on safe ground.
    pub fn start_adventure(&mut self, id: u64) {
        if let Some(p) = self.players.get_mut(&id) {
            p.hero.at = CHAPTER_START;
            p.hero.facing = Point::new(1., 0.);
            if p.hero.quest == Quest::Unstarted {
                notice(
                    &mut p.hero,
                    "Elder Lin is ahead. Press E to begin The Lantern Oath.",
                );
            }
        }
    }
    pub fn start_kiln_rehearsal(&mut self, id: u64, combat: bool) -> bool {
        if self.warden_trial.is_none()
            || self.ticks != 0
            || self.players.len() != 1
            || !self.public_waygates()
            || self.road_company.is_some()
            || self.survey_rehearsal
            || self.kiln_rehearsal
        {
            return false;
        }
        let Some(p) = self.players.get_mut(&id) else {
            return false;
        };
        self.kiln_rehearsal = true;
        for e in self.foes.iter_mut().filter(|e| !e.kiln_guardian()) {
            e.hp = 0;
            e.respawn = u16::MAX;
            e.telegraph = None;
        }
        let h = &mut p.hero;
        h.at = if combat {
            crate::kiln::ENTRY
        } else {
            crate::kiln::LEDGER
        };
        h.face_point(crate::kiln::HEARTH);
        h.quest = Quest::Complete;
        h.level = 3;
        h.seal_unlocked = true;
        h.companion_active = true;
        h.fox_xp = Some(crate::companion::FOX_LEVEL_3_XP);
        h.max_hp = h.health_cap();
        h.hp = h.max_hp;
        h.tonics = 4;
        if combat {
            h.kiln = crate::kiln::Kiln::Fight;
            notice(
                h,
                "Cinder Keeper rehearsal. Firing report and rewards do not save.",
            );
        } else {
            notice(
                h,
                "Cold Kiln tour. E at the ledger starts the full contract. No save.",
            );
        }
        true
    }

    pub fn start_survey_rehearsal(&mut self, id: u64) -> bool {
        if self.survey_rehearsal
            || self.warden_trial.is_none()
            || self.ticks != 0
            || self.players.len() != 1
            || !self.public_waygates()
            || self.road_company.is_some()
        {
            return false;
        }
        let Some(p) = self.players.get_mut(&id) else {
            return false;
        };
        self.survey_rehearsal = true;
        let h = &mut p.hero;
        h.at = crate::survey::Site::Desk.at();
        h.facing = Point::new(0., -1.);
        h.quest = Quest::Complete;
        h.quay = Quay::Complete;
        h.expedition = Expedition::Complete;
        notice(
            h,
            "Floodmarks tour. Press E at the survey desk. This tour does not save.",
        );
        true
    }
    /// Stand at a real gate in a fresh local tour, with temporary unlocks.
    /// This is not dispatched by the host and is never written by the client.
    pub fn start_waygate_tour(&mut self, id: u64, index: usize) -> bool {
        if self.warden_trial.is_none()
            || self.ticks != 0
            || self.players.len() != 1
            || !self.expedition_allowed
            || !self.vault_allowed
            || self.reed_contract.is_some()
            || self.bot_court.is_some()
            || self.road_company.is_some()
            || self.fox_rehearsal
            || self.storm_rehearsal
        {
            return false;
        }
        let Some(gate) = crate::waygate::GATES.get(index) else {
            return false;
        };
        let Some(p) = self.players.get_mut(&id) else {
            return false;
        };
        let h = &mut p.hero;
        let n = gate.landing_facing();
        h.at = Point::new(gate.at.x + 19. * n.x, gate.at.z + 19. * n.z);
        h.face_point(gate.at);
        if index < 2 {
            h.quay = Quay::Complete;
        } else {
            h.quest = Quest::Complete;
            h.expedition = Expedition::Complete;
        }
        notice(
            h,
            "Waygate tour. Press E to cross. M then K opens the register. No save.",
        );
        true
    }

    /// Select an authored start point for a local preview; not a network command.
    pub fn start_trade_gate(&mut self, id: u64) {
        if let Some(p) = self.players.get_mut(&id) {
            p.hero.at = GATE_WALKUP;
            p.hero.facing = Point::new(1., 0.);
            notice(
                &mut p.hero,
                "Walk through Jade Pass or speak to Merchant Wen.",
            );
        }
    }
    pub fn start_crossing_preview(&mut self, id: u64) {
        if let Some(p) = self.players.get_mut(&id) {
            p.hero.at = Point::new(800., 702.);
            p.hero.facing = Point::new(1., 0.);
            notice(
                &mut p.hero,
                "No-save Reed Crossing rehearsal. Speak to the west relief crew to start.",
            );
        }
    }
    pub fn start_lookout_walk(&mut self, id: u64) -> bool {
        if self.warden_trial.is_none() || self.ticks != 0 || self.players.len() != 1 {
            return false;
        }
        let Some(p) = self.players.get_mut(&id) else {
            return false;
        };
        p.hero.at = SILVERPASS_LOOKOUT;
        p.hero.face_point(Point::new(1782., 824.));
        notice(
            &mut p.hero,
            "Silverpass Lookout. Walk west to return to Reed Road.",
        );
        true
    }
    /// The same whole, interactive world, with a temporary companion in
    /// an isolated rehearsal. Never grant equipment to a campaign or host.
    pub fn start_wolf_walk(&mut self, id: u64) -> bool {
        if !self.start_lookout_walk(id) {
            return false;
        }
        self.fox_rehearsal = true;
        let h = &mut self.players.get_mut(&id).expect("lookout handler").hero;
        h.face_point(Point::new(1760., 791.));
        h.seal_unlocked = true;
        h.companion_active = true;
        h.fox_xp = Some(0);
        notice(
            h,
            "Wolf walk. Right-drag to look around, or click the wolf crest to rest or call.",
        );
        true
    }
    pub fn start_market_preview(&mut self, id: u64) {
        if let Some(p) = self.players.get_mut(&id) {
            p.hero.at = MARKET_WALKUP;
            p.hero.facing = Point::new(1., 0.);
            notice(
                &mut p.hero,
                "Kingfisher Post is just ahead. Find Mei or follow the market road east.",
            );
        }
    }
    /// Wakes the sentinel once. Multiple quest accepts do not reset a live fight or its respawn timer.
    pub fn awaken_expedition(&mut self) {
        if self.expedition_allowed
            && let Some(foe) = self
                .foes
                .iter_mut()
                .find(|foe| foe.expedition && foe.respawn == u16::MAX)
        {
            foe.at = foe.home;
            foe.hp = foe.max_hp;
            foe.strike = 14;
            foe.respawn = 0;
            foe.sequence = 0;
            foe.telegraph = None;
        }
    }
    /// Starts the world encounter without resetting health or a normal respawn.
    pub fn awaken_vault(&mut self) {
        if self.vault_allowed
            && let Some(foe) = self
                .foes
                .iter_mut()
                .find(|foe| foe.vault && foe.respawn == u16::MAX)
        {
            foe.at = foe.home;
            foe.hp = foe.max_hp;
            foe.strike = 9;
            foe.vault_opening = 0;
            foe.vault_impact = None;
            foe.respawn = 0;
            foe.sequence = 0;
            foe.telegraph = None;
        }
    }
    /// Authored local practice start. The client intentionally disables saving here.
    pub fn start_warden_trial(&mut self, id: u64) {
        self.vault_allowed = false;
        self.expedition_allowed = false;
        for foe in &mut self.foes {
            if !foe.boss {
                foe.hp = 0;
                foe.respawn = u16::MAX;
                foe.telegraph = None;
            }
        }
        if let Some(player) = self.players.get_mut(&id) {
            let h = &mut player.hero;
            h.at = Point::new(CAMP.x - 19., CAMP.z + 31.);
            h.facing = Point::new(0., -1.);
            h.quest = Quest::Trial;
            h.level = 2;
            h.max_hp = h.health_cap();
            h.hp = h.max_hp;
            h.tonics = 4;
            notice(
                h,
                "Practice: dodge amber rings with Space. J strikes, K and H use your school arts.",
            );
        }
    }
    pub fn bond_trial(&self) -> Option<crate::bond::BondTrial> {
        self.bond_trial
    }

    pub fn start_bond_trial(&mut self, id: u64) -> bool {
        if self.warden_trial.is_none()
            || self.ticks != 0
            || self.players.len() != 1
            || !self.players.contains_key(&id)
            || !self.public_waygates()
            || self.survey_rehearsal
            || self.road_company.is_some()
            || self.bond_trial.is_some()
        {
            return false;
        }
        self.start_warden_trial(id);
        let h = &mut self.players.get_mut(&id).unwrap().hero;
        h.seal_unlocked = true;
        h.companion_active = true;
        h.fox_xp = Some(crate::companion::FOX_LEVEL_3_XP);
        h.tonics = 4;
        let mut run = crate::bond::BondTrial::default();
        if h.school == School::MistFan {
            // A stationary, valid focus behind Warden. It uses the real
            // damage/collider pipeline but never adds a surprise attack.
            h.at = Point::new(CAMP.x, CAMP.z + 55.);
            if let Some(foil) = self
                .foes
                .iter_mut()
                .find(|f| !f.boss && !f.wild && !f.expedition && !f.vault)
            {
                foil.at = Point::new(CAMP.x, CAMP.z - 45.);
                foil.home = foil.at;
                foil.hp = 60;
                foil.max_hp = 60;
                foil.respawn = 0;
                run.lane_foil = Some(foil.id);
            }
        }
        notice(
            h,
            "Bond Trial. Shift+B changes posture. Land an Assault pounce and block damage in Guard.",
        );
        self.bond_trial = Some(run);
        true
    }

    pub fn start_warden_measure_rehearsal(&mut self, id: u64) -> bool {
        if self.warden_trial.is_none()
            || self.ticks != 0
            || self.players.len() != 1
            || !self.players.contains_key(&id)
            || self.quay_sparring
            || self.reed_contract.is_some()
            || self.road_company.is_some()
            || self.storm_rehearsal
            || self.vault_rehearsal
            || self.fox_rehearsal
            || self.bot_court.is_some()
            || self.measure_rehearsal
        {
            return false;
        }
        self.start_warden_trial(id);
        self.measure_rehearsal = true;
        let p = self.players.get_mut(&id).unwrap();
        let h = &mut p.hero;
        h.quest = Quest::Complete;
        h.warden_measure = WardenMeasure::Accepted;
        h.oath = Some(Oath::Vanguard);
        h.seal_unlocked = true;
        h.seal_equipped = true;
        h.warden_wins = 1;
        h.max_hp = h.health_cap();
        h.hp = h.max_hp;
        notice(
            h,
            "Warden's Measure rehearsal. G parry once in each phase, then win. No healing items or Wolf Mend. F7 retries; no save.",
        );
        true
    }

    /// Local rehearsal for the second chapter. The client never saves this run.
    pub fn start_observatory_preview(&mut self, id: u64) {
        self.vault_allowed = false;
        for foe in &mut self.foes {
            if !foe.expedition {
                foe.hp = 0;
                foe.respawn = u16::MAX;
                foe.telegraph = None;
            }
        }
        if let Some(p) = self.players.get_mut(&id) {
            let h = &mut p.hero;
            h.quest = Quest::Complete;
            h.expedition = Expedition::Dormant;
            h.at = expedition::ENTRY;
            h.facing = Point::new(0., 1.);
            h.level = 3;
            h.max_hp = h.health_cap();
            h.hp = h.max_hp;
            h.tonics = 4;
            h.seal_unlocked = true;
            h.seal_equipped = true;
            notice(
                h,
                "Windglass rehearsal. Press E beside Archivist Suyin to begin. Preview rewards do not save.",
            );
        }
    }
    /// Start at the real Sentinel encounter with the normal chapter gear.
    /// The caller is the isolated no-save duel client, not a network command.
    pub fn start_windglass_duel(&mut self, id: u64) {
        self.start_observatory_preview(id);
        if let Some(player) = self.players.get_mut(&id) {
            let h = &mut player.hero;
            h.expedition = Expedition::Hunt;
            h.at = expedition::DUEL_ENTRY;
            h.facing = Point::new(0., 1.);
            notice(
                h,
                "Practice duel. J strikes, K/H school arts, G parry, F7 retry. No save.",
            );
        }
        self.awaken_expedition();
    }
    /// The district preview uses a fresh local world and never writes over a save.
    pub fn start_quay_preview(&mut self, id: u64, waterfront: bool) {
        self.vault_allowed = false;
        self.expedition_allowed = false;
        for foe in &mut self.foes {
            foe.hp = 0;
            foe.respawn = u16::MAX;
            foe.telegraph = None;
        }
        if let Some(p) = self.players.get_mut(&id) {
            p.hero.at = if waterfront { city::DOCK } else { city::ENTRY };
            p.hero.facing = Point::new(0., 1.);
            notice(
                &mut p.hero,
                "Moonwater Quay. Follow the street to Lian; this preview does not save.",
            );
        }
    }
    /// Put a real human enemy in the quay's no-save client rehearsal.
    /// This sandbox cannot be reached through wire commands or a shared world.
    pub fn start_quay_sparring(&mut self, id: u64) -> bool {
        if self.reed_contract.is_some()
            || self.warden_trial.is_none()
            || self.players.len() != 1
            || !self.players.contains_key(&id)
        {
            return false;
        }
        self.start_quay_preview(id, false);
        self.quay_sparring = true;
        self.sparring_clock = SparringClock::default();
        let h = &mut self
            .players
            .get_mut(&id)
            .expect("checked solo participant")
            .hero;
        h.at = city::SPAR_ENTRY;
        h.facing = Point::new(0., 1.);
        h.tonics = 4;
        notice(
            h,
            "Moonwater Sparring. J strikes, K/H arts, G guard, F7 retry. No save.",
        );
        let challenger = &mut self.foes[city::SPAR_FOE_ID];
        challenger.at = city::SPAR_RIVAL;
        challenger.home = city::SPAR_RIVAL;
        challenger.max_hp = 128;
        challenger.hp = challenger.max_hp;
        challenger.respawn = 0;
        challenger.strike = 11;
        true
    }

    /// The class entrance's live spar teaches each class from a sensible
    /// starting distance. It uses the same rival and same combat rules.
    pub fn start_class_trial(&mut self, id: u64) -> bool {
        if !self.start_quay_sparring(id) {
            return false;
        }
        let h = &mut self
            .players
            .get_mut(&id)
            .expect("fresh trial participant")
            .hero;
        let offset = match h.school {
            School::MistFan => 38.,
            School::StoneStaff => 12.,
            School::JadeBlade => 0.,
        };
        let entry = Point::new(city::SPAR_ENTRY.x, city::SPAR_ENTRY.z - offset);
        if walkable(entry) && clear_combat_path(entry, city::SPAR_RIVAL) {
            h.at = entry;
            h.face_point(city::SPAR_RIVAL);
        }
        true
    }

    pub fn sparring_status(&self) -> Option<(SparringOutcome, u64)> {
        self.quay_sparring
            .then(|| self.sparring_clock.status(self.ticks))
    }

    /// Isolated local combat rehearsal. Progress changes are not written by the client.
    /// Real patrol opponents, but a temporary trained fox. This shortcut
    /// exists only for a fresh local rehearsal; it has no host wire command.
    pub fn start_fox_patrol_preview(&mut self, id: u64) -> bool {
        if !self.start_reed_patrol_preview(id) {
            return false;
        }
        self.fox_rehearsal = true;
        if let Some(player) = self.players.get_mut(&id) {
            let h = &mut player.hero;
            h.seal_unlocked = true;
            h.companion_active = true;
            h.fox_xp = Some(0);
            h.tonics = 5;
            notice(
                h,
                "Lantern Wolf patrol: land a hit to call a pounce. Your wolf also shields you. No save.",
            );
        }
        true
    }

    pub fn start_vault_preview(&mut self, id: u64) {
        if self.players.len() != 1 || !self.players.contains_key(&id) {
            return;
        }
        self.vault_rehearsal = true;
        self.expedition_allowed = false;
        for e in &mut self.foes {
            if !e.vault {
                e.hp = 0;
                e.respawn = u16::MAX;
                e.telegraph = None;
            }
        }
        if let Some(p) = self.players.get_mut(&id) {
            let h = &mut p.hero;
            h.at = vault::ENTRY;
            h.facing = Point::new(0., -1.);
            h.level = 4;
            h.quest = Quest::Complete;
            h.expedition = Expedition::Complete;
            h.seal_unlocked = true;
            h.seal_equipped = true;
            h.vault = Vault::Unstarted;
            h.max_hp = h.health_cap();
            h.hp = h.max_hp;
            h.tonics = 5;
            notice(
                h,
                "Lantern Vault rehearsal. Press E near the tender to begin. Preview rewards do not save.",
            );
        }
    }
    pub fn local_notice(&mut self, id: u64, msg: &str) {
        if let Some(p) = self.players.get_mut(&id) {
            notice(&mut p.hero, msg);
        }
    }
    pub fn progress(&self, id: u64) -> Option<Progress> {
        if self.bond_trial.is_some() || self.survey_rehearsal || self.kiln_rehearsal {
            return None;
        }
        if self.bot_court.is_some() || !self.road_allows_save(id) {
            return None;
        }
        if self.reed_contract.is_some()
            || self.storm_rehearsal
            || self.vault_rehearsal
            || self.fox_rehearsal
            || self.measure_rehearsal
        {
            return None;
        }
        let h = &self.players.get(&id)?.hero;
        Some(Progress {
            schema: 1,
            school: h.school,
            level: h.level,
            xp: h.xp,
            coins: h.coins,
            tonics: h.tonics,
            quest: h.quest,
            warden_measure: h.warden_measure,
            patrol_marks: h.patrol_marks,
            seal_unlocked: h.seal_unlocked,
            seal_equipped: h.seal_equipped,
            warden_wins: h.warden_wins,
            wild_wins: h.wild_wins,
            silk_sigil: h.silk_sigil,
            works: h.works.clone(),
            companion_active: h.companion_active,
            fox_xp: h.seal_unlocked.then(|| h.fox_experience()),
            fox_stance: h.fox_stance,
            warden_best: h.warden_best,
            oath: h.oath,
            expedition: h.expedition,
            quay: h.quay,
            survey: h.survey,
            kiln: h.kiln,
            mastery: h.mastery,
            vault: h.vault,
            ward_pendant: h.ward_pendant,
            post: h.post,
            gear: h.gear,
            loot: h.loot,
        })
    }
    pub fn restore_progress(&mut self, id: u64, progress: Progress) -> bool {
        if self.bond_trial.is_some() || self.survey_rehearsal || self.kiln_rehearsal {
            return false;
        }
        if self.reed_contract.is_some()
            || self.storm_rehearsal
            || self.vault_rehearsal
            || self.fox_rehearsal
            || self.measure_rehearsal
        {
            return false;
        }
        let Some(p) = self.players.get_mut(&id) else {
            return false;
        };
        let Some((level, xp)) = crate::progression::restore(progress.level, progress.xp) else {
            return false;
        };
        if progress.schema != 1
            || !progress.works.valid()
            || !progress.loot.valid()
            || progress.school != p.hero.school
            || matches!(progress.quest, Quest::Hunt(3..))
            || progress.patrol_marks.is_some_and(|mask| {
                mask >= 7 || !matches!(progress.quest, Quest::Hunt(n) if u32::from(n) == mask.count_ones())
            })
            || ((progress.seal_equipped || progress.companion_active) && !progress.seal_unlocked)
            || (!progress.fox_stance.is_balanced() && !progress.seal_unlocked)
            || progress.fox_xp.is_some_and(|xp| !progress.seal_unlocked || xp > crate::companion::FOX_MAX_XP)
            || progress.warden_best.is_some_and(|ticks| {
                ticks == 0 || !progress.seal_unlocked || progress.warden_wins == 0
            })
            || !progress
                .gear
                .unlocked(progress.seal_unlocked, progress.silk_sigil)
            || (progress.mastery.is_some() && (progress.level < 2 || !progress.seal_unlocked))
            || (progress.oath.is_some() && progress.quest != Quest::Complete)
            || (!progress.warden_measure.unstarted()
                && (self.warden_trial.is_none() || progress.quest != Quest::Complete
                    || progress.oath.is_none() || !progress.seal_unlocked || progress.warden_wins == 0
                    || (matches!(progress.warden_measure, WardenMeasure::Claim | WardenMeasure::Complete)
                        && progress.warden_wins < 2)))
            || (progress.expedition != Expedition::Dormant && progress.quest != Quest::Complete)
            || (progress.vault != Vault::Unstarted && progress.expedition != Expedition::Complete)
            || !progress.survey.valid(progress.quay, progress.expedition)
            || !progress.kiln.valid(progress.seal_unlocked)
            || (progress.ward_pendant && progress.vault != Vault::Complete)
        {
            return false;
        }
        let h = &mut p.hero;
        h.level = level;
        h.xp = xp;
        h.coins = progress.coins.min(1_000_000);
        h.tonics = progress.tonics.min(9);
        h.quest = progress.quest;
        h.warden_measure = progress.warden_measure;
        h.warden_measure_parries = 0;
        p.measure_active = false;
        h.patrol_marks = progress.patrol_marks;
        h.seal_unlocked = progress.seal_unlocked;
        h.seal_equipped = progress.seal_equipped;
        h.warden_wins = progress.warden_wins;
        h.wild_wins = progress.wild_wins;
        h.silk_sigil = progress.silk_sigil;
        h.works = progress.works;
        h.companion_active = progress.companion_active;
        h.companion_assist_ticks = 0;
        h.fox_move = None;
        h.fox_stance = progress.fox_stance;
        h.fox_stance_cooldown = 0;
        h.fox_strike_cooldown = 0;
        h.fox_guard_cooldown = 0;
        h.fox_ward_cooldown = 0;
        h.fox_ward_ticks = 0;
        h.fox_mark = None;
        h.fox_xp_gain = None;
        h.fox_xp = progress.seal_unlocked.then(|| {
            progress
                .fox_xp
                .unwrap_or_else(|| crate::companion::legacy_fox_xp(progress.warden_wins))
        });
        h.warden_time = None;
        h.warden_result = None;
        h.warden_best = progress.warden_best;
        h.oath = progress.oath;
        h.expedition = progress.expedition;
        h.quay = progress.quay;
        h.survey = progress.survey;
        h.kiln = progress.kiln;
        p.kiln_signals = 0;
        h.mastery = progress.mastery;
        h.vault = progress.vault;
        h.ward_pendant = progress.ward_pendant;
        h.post = progress.post;
        h.gear = progress.gear;
        h.loot = progress.loot;
        h.loot_cooldown = 0;
        h.loot_gain = None;
        h.max_hp = h.health_cap();
        h.hp = h.max_hp;
        let awaiting_sentinel = h.expedition == Expedition::Hunt;
        let awaiting_vault = h.vault == Vault::Trial;
        notice(
            h,
            "Welcome back. Your solo trail journal and pack were restored.",
        );
        if awaiting_sentinel {
            self.awaken_expedition();
        }
        if awaiting_vault {
            self.awaken_vault();
        }
        true
    }
    /// Expedition admission must not become an escape from an ongoing fight.
    pub fn can_enter_silk(&self, id: u64) -> bool {
        self.players.get(&id).is_some_and(|p| {
            !p.in_silk && !p.hero.threatened && !p.hero.wild_joined && p.hero.hp > 0
        })
    }

    pub fn set_in_silk(&mut self, id: u64, active: bool) -> bool {
        if active && !self.can_enter_silk(id) {
            return false;
        }
        let Some(p) = self.players.get_mut(&id) else {
            return false;
        };
        if p.in_silk == active {
            return true;
        }
        p.in_silk = active;
        p.input = Input::default();
        p.offense = None;
        p.chat_since = self.next_chat;
        if active {
            // Do not carry a surface target or stored protection through
            // the party-instance boundary. Learned XP and recovery remain.
            p.hero.fox_move = None;
            p.hero.fox_mark = None;
            p.hero.riposte = None;
            p.hero.fox_ward_ticks = 0;
            p.hero.companion_assist_ticks = 0;
            p.hero.fox_xp_gain = None;
            self.road_event.release(id);
            for foe in &mut self.foes {
                foe.contributors.remove(&id);
            }
        }
        true
    }

    /// Only the host calls this after verified expedition contribution. The
    /// existing host transaction commits the sigil, XP, and money together.
    pub fn silk_reward(&mut self, id: u64) -> bool {
        let Some(p) = self
            .players
            .get_mut(&id)
            .filter(|p| p.in_silk && !p.hero.silk_sigil)
        else {
            return false;
        };
        p.hero.silk_sigil = true;
        reward(&mut p.hero, 60, 30);
        notice(
            &mut p.hero,
            "Silk Gate Sigil earned. Open your Pack to compare it.",
        );
        true
    }

    pub fn leave(&mut self, id: u64) {
        self.players.remove(&id);
        if let Some(company) = &mut self.road_company {
            company.remove(id);
        }
        wild::reconcile(&self.players, &mut self.foes);
        self.road_event.release(id);
        if self.players.is_empty() {
            self.chat.clear();
            self.next_chat = 1;
        }
    }
    /// Session-only broadcast. Chat cannot alter movement, queued combat
    /// actions, progress or the inactivity timer of a player's last input.
    pub fn chat(&mut self, id: u64, message: &str) -> Result<(), &'static str> {
        let p = self
            .players
            .get_mut(&id)
            .ok_or("Join the world before chatting.")?;
        if p.in_silk {
            return Err("World chat is unavailable inside an expedition.");
        }
        if self.ticks < p.chat_ready {
            return Err("Please wait a second before sending another message.");
        }
        let text = chat_text(message)?;
        let seq = self.next_chat;
        self.next_chat = seq.checked_add(1).ok_or("World chat unavailable.")?;
        p.chat_ready = self.ticks.saturating_add(CHAT_INTERVAL_TICKS);
        if self.chat.len() == CHAT_HISTORY {
            self.chat.pop_front();
        }
        self.chat.push_back(ChatLine {
            seq,
            from: p.hero.name.clone(),
            text,
        });
        Ok(())
    }
    pub fn start_works_preview(&mut self, id: u64) {
        if let Some(p) = self.players.get_mut(&id) {
            p.hero.at = Point::new(500., 963.);
            p.hero.facing = Point::new(0., -1.);
            notice(
                &mut p.hero,
                "Reedbank Works rehearsal. Gather at marked nodes, then open the workbench. This preview is not saved.",
            );
        }
    }

    pub fn start_exchange_preview(&mut self, id: u64) {
        if let Some(p) = self.players.get_mut(&id) {
            p.hero.at = trade::PREVIEW;
            p.hero.facing = Point::new(0., -1.);
            notice(
                &mut p.hero,
                "Jade Pass Exchange preview. Visit with another invited player to barter. This preview is not saved.",
            );
        }
    }

    fn trade_position(p: &Player) -> bool {
        !p.in_silk
            && !p.hero.threatened
            && !p.hero.wild_joined
            && p.hero.hp > 0
            && trade::in_exchange(p.hero.at)
    }

    pub fn trade_eligible(&self, a: u64, b: u64) -> bool {
        if a == b {
            return false;
        }
        match (self.players.get(&a), self.players.get(&b)) {
            (Some(left), Some(right)) => {
                Self::trade_position(left)
                    && Self::trade_position(right)
                    && left.hero.at.distance(right.hero.at) <= trade::MEET_RADIUS
                    && navigation::clear_path(left.hero.at, right.hero.at)
            }
            _ => false,
        }
    }

    /// This contains display names and transient player IDs only. The host
    /// also filters out players who are unavailable or unauthenticated.
    pub fn trade_candidates(&self, own: u64) -> Vec<(u64, String)> {
        self.players
            .iter()
            .filter(|(id, _)| self.trade_eligible(own, **id))
            .map(|(&id, player)| (id, player.hero.name.clone()))
            .collect()
    }

    /// Exclusive mutable access prevents either profile changing between
    /// validation and committing both bags. Host snapshots are held back
    /// until the durable combined save succeeds.
    pub fn settle_trade(
        &mut self,
        a: u64,
        b: u64,
        give: Stack,
        want: Stack,
        id: u64,
    ) -> Result<(), &'static str> {
        if !self.trade_eligible(a, b) {
            return Err("Both traders must be nearby at Jade Pass Exchange.");
        }
        let (left, right) = (&self.players[&a].hero, &self.players[&b].hero);
        let (left_at, right_at) = (left.at, right.at);
        let (mut left_bag, mut right_bag) = (left.works.clone(), right.works.clone());
        crate::works::barter(&mut left_bag, &mut right_bag, give, want, id)?;
        // Play the hand-off only. Names, quantities, receipts and terms never
        // enter the public notice or the visual effect.
        let left = &mut self.players.get_mut(&a).expect("eligible trader").hero;
        left.works = left_bag;
        left.face_point(right_at);
        fx(left, Effect::Exchange);
        let right = &mut self.players.get_mut(&b).expect("eligible trader").hero;
        right.works = right_bag;
        right.face_point(left_at);
        fx(right, Effect::Exchange);
        Ok(())
    }

    pub fn company_available(&self, id: u64) -> bool {
        self.players
            .get(&id)
            .is_some_and(|p| !p.in_silk && !p.hero.threatened && p.hero.hp > 0)
    }

    /// Host supplies the active term with the exact remaining time. Never
    /// revive an expired or invalid term or trust a client-supplied price.
    pub fn set_steward(&mut self, state: Option<StewardView>) {
        self.steward = state.filter(|s| {
            (1..=guild::TERM_TICKS).contains(&s.ticks_left)
                && guild::clean_name(&s.company).as_deref() == Some(s.company.as_str())
        });
    }

    pub fn start_company_preview(&mut self, id: u64) {
        if let Some(p) = self.players.get_mut(&id) {
            p.hero.at = Point::new(528., 668.);
            p.hero.facing = Point::new(0., -1.);
            notice(
                &mut p.hero,
                "Jade Pass notice board preview. Active stewardship requires a saved invited host.",
            );
        }
    }

    pub fn works_watermark(&self) -> WorksView {
        self.works.view()
    }

    /// The host restores timers before the first player joins. Never let a
    /// client snapshot replace the authority's live node state.
    pub fn restore_works_watermark(&mut self, view: WorksView) -> bool {
        if !self.players.is_empty() {
            return false;
        }
        let Ok(state) = Gathering::restore(view) else {
            return false;
        };
        self.works = state;
        true
    }

    pub fn input(&mut self, id: u64, input: Input) {
        let input = if let Some(run) = self.reed_contract {
            if run.outcome != SparringOutcome::Fighting {
                return;
            }
            // Keep story, work and market actions out of a local run.
            Input {
                x: input.x,
                z: input.z,
                actions: input.actions & (BLADE | ART | DASH | GUARD | TONIC),
                target: input.target,
                auto_target: input.auto_target,
                auto_engage: input.auto_engage,
                second_art: input.second_art,
                ..Input::default()
            }
        } else {
            input
        };
        if let Some(p) = self.players.get_mut(&id).filter(|p| !p.in_silk) {
            p.input.x = input.x.max(-127);
            p.input.z = input.z.max(-127);
            p.input.auto_target = input.auto_target;
            p.input.auto_engage = input.auto_engage;
            if p.input.loot.is_none() && input.loot.is_some() {
                p.input.loot = input.loot;
            }
            // Preserve the explicit keypress's lock across later movement packets.
            // H retains its existing precedence over same-tick J or K.
            if !p.input.second_art {
                if input.second_art || p.input.actions & (BLADE | ART) == 0 {
                    p.input.target = input.target;
                }
                p.input.second_art = input.second_art;
            }
            p.input.actions |= input.actions
                & (BLADE | ART | DASH | TALK | TONIC | EQUIP_SEAL | GUARD | WARD_PENDANT);
            if input.companion.is_some() {
                p.input.companion = input.companion;
            }
            if input.gear.is_some() {
                p.input.gear = input.gear;
            }
            if input.oath.is_some() {
                p.input.oath = input.oath;
            }
            if input.mastery.is_some() {
                p.input.mastery = input.mastery;
            }
            if p.input.work.is_none() && input.work.is_some() {
                p.input.work = input.work;
                p.input.work_seq = input.work_seq;
            }
            p.fresh = self.ticks;
        }
    }
    /// A durable host may checkpoint a *completed* market outcome. Never
    /// carry unfinished material, transient player IDs or skiff locks into
    /// a newly started world.
    pub fn market_outcome(&self) -> Option<(road_event::RoadPhase, u16)> {
        use road_event::RoadPhase::{Restored, Shortage};
        (matches!(self.road_event.phase, Restored | Shortage) && self.road_event.ticks_left > 0)
            .then_some((self.road_event.phase, self.road_event.ticks_left))
    }

    pub fn restore_market_outcome(&mut self, phase: road_event::RoadPhase, ticks_left: u16) {
        use road_event::RoadPhase::{Ready, Restored, Shortage};
        if !self.players.is_empty() || self.road_event.phase != Ready || ticks_left == 0 {
            return;
        }
        let (delivered, ceiling) = match phase {
            Restored => (road_event::BUNDLE_GOAL, road_event::RESTORED_TICKS),
            Shortage => (0, road_event::SHORTAGE_TICKS),
            _ => return,
        };
        self.road_event = RoadEvent {
            phase,
            delivered,
            ticks_left: ticks_left.min(ceiling),
            carriers: Vec::new(),
        };
    }

    fn public_waygates(&self) -> bool {
        self.expedition_allowed
            && self.vault_allowed
            && !self.storm_rehearsal
            && !self.fox_rehearsal
            && self.reed_contract.is_none()
            && self.bot_court.is_none()
    }

    pub fn view(&self, own: u64) -> View {
        // No replay to late joins or unknown IDs. Only current session
        // participants see messages sent while they were in the room.
        let in_silk = self.players.get(&own).is_some_and(|p| p.in_silk);
        let chat = self
            .players
            .get(&own)
            .filter(|p| !p.in_silk)
            .map_or_else(Vec::new, |p| {
                self.chat
                    .iter()
                    .filter(|line| line.seq >= p.chat_since)
                    .cloned()
                    .collect()
            });
        View {
            own,
            waygates: !in_silk && self.public_waygates(),
            kiln_signals: self
                .players
                .get(&own)
                .filter(|p| !p.in_silk)
                .map_or(0, |p| p.kiln_signals),
            heroes: self
                .players
                .values()
                .filter(|p| {
                    if in_silk {
                        p.hero.id == own
                    } else {
                        !p.in_silk
                    }
                })
                .map(|p| {
                    let mut hero = p.hero.clone();
                    if hero.id != own {
                        hero.works = Inventory::default();
                        hero.loot = crate::loot::Pouch::default();
                        hero.loot_cooldown = 0;
                        hero.loot_gain = None;
                        hero.fox_xp_gain = None;
                        hero.fox_mark = None;
                        hero.auto_focus = None;
                        hero.riposte = None;
                    }
                    hero
                })
                .collect(),
            foes: if in_silk {
                Vec::new()
            } else {
                self.foes.clone()
            },
            chat,
            chat_error: None,
            road_event: if in_silk {
                RoadEvent::default()
            } else {
                self.road_event.clone()
            },
            party: None,
            trade: None,
            guild: None,
            steward: if in_silk { None } else { self.steward.clone() },
            works: if in_silk {
                WorksView::default()
            } else {
                self.works.view()
            },
        }
    }
    pub fn step(&mut self) {
        if self
            .bond_trial
            .is_some_and(|run| run.outcome != crate::bond::BondOutcome::Fighting)
        {
            // Freeze the result, not the last render trails.
            for e in &mut self.foes {
                e.telegraph = None;
                e.hit = e.hit.saturating_sub(1);
            }
            for p in self.players.values_mut() {
                p.hero.effect_ticks = p.hero.effect_ticks.saturating_sub(1);
                p.hero.fox_move = p.hero.fox_move.and_then(|mut beat| {
                    beat.ticks = beat.ticks.saturating_sub(1);
                    (beat.ticks > 0).then_some(beat)
                });
            }
            return;
        }
        if let Some(mut court) = self.bot_court.take() {
            self.ticks += 1;
            court.step(&mut self.players, self.ticks);
            self.bot_court = Some(court);
            return;
        }
        if let Some(run) = &mut self.reed_contract {
            if run.outcome != SparringOutcome::Fighting {
                // Let the last five-tick impact and cast trail finish, but
                // do not keep simulating damage or rewards after the result.
                for foe in &mut self.foes {
                    foe.hit = foe.hit.saturating_sub(1);
                }
                for p in self.players.values_mut() {
                    p.hero.effect_ticks = p.hero.effect_ticks.saturating_sub(1);
                    if p.hero.effect_ticks == 0 {
                        p.hero.second_art_trace = None;
                        p.hero.arrow_trace = None;
                    }
                }
                return;
            }
            run.advance(&mut self.foes);
        }
        // The solo practice floor is safe to read and set up until the
        // player commits a real attack. Regular road encounters are unchanged.
        if let Some(run) = &mut self.bond_trial
            && !run.engaged
            && self.players.values().any(|p| {
                (p.input.actions & (BLADE | ART) != 0 || p.input.second_art || p.input.auto_engage)
                    && p.hero.at.distance(CAMP) <= 205.
            })
        {
            run.engaged = true;
        }
        self.ticks += 1;
        self.road_company_inputs();
        let public_waygates = self.public_waygates();
        let road_company = self.road_company.as_ref();
        let road_bot = |id| road_company.is_some_and(|c| c.contains(id));
        self.works.step();
        // A handoff by another player during this tick must not change a
        // purchase price halfway through processing the sorted player list.
        let road_phase = self.road_event.phase;
        let tonic_price = guild::tonic_price(self.road_event.tonic_price(), self.steward.as_ref());
        for foe in &mut self.foes {
            foe.hit = foe.hit.saturating_sub(1);
            foe.storm_opening = foe.storm_opening.saturating_sub(1);
            foe.vault_opening = foe.vault_opening.saturating_sub(1);
            if foe.strike <= 1 {
                foe.vault_impact = None;
            }
            foe.strike = foe.strike.saturating_sub(1);
            if foe.hp == 0 && foe.respawn != u16::MAX {
                foe.respawn = foe.respawn.saturating_sub(1);
                if foe.respawn == 0 {
                    foe.at = foe.home;
                    foe.hp = foe.max_hp;
                    foe.strike = 18;
                    foe.vault_opening = 0;
                    foe.vault_impact = None;
                    if foe.wild {
                        foe.wild_waypoint = 1;
                        foe.wild_rush = None;
                        foe.last_hit = 0;
                    }
                    foe.sequence = 0;
                }
            }
        }
        let mut defeated = Vec::new();
        let mut awaken_observatory = false;
        let mut awaken_ruin = false;
        let measure_world = self.warden_trial.is_some()
            && !self.storm_rehearsal
            && !self.vault_rehearsal
            && !self.fox_rehearsal
            && !self.quay_sparring
            && self.reed_contract.is_none()
            && self.players.keys().filter(|id| !road_bot(**id)).count() == 1;
        let fresh_warden = self
            .foes
            .iter()
            .find(|f| f.boss && f.hp == f.max_hp && f.hp > 0 && f.contributors.is_empty())
            .map(|f| f.at);

        for player in self.players.values_mut().filter(|p| !p.in_silk) {
            let h = &mut player.hero;
            let traveler = road_bot(h.id);
            if !crate::kiln::in_ring(h.at) || !h.kiln.fighting() {
                player.kiln_signals = 0;
            }
            let speed = 155. * TICK;
            h.riposte = h.riposte.and_then(|mut r| {
                r.ticks = r.ticks.saturating_sub(1);
                (r.ticks > 0 && self.foes.iter().any(|f| f.id == r.foe && f.hp > 0)).then_some(r)
            });
            h.effect_ticks = h.effect_ticks.saturating_sub(1);
            if h.effect_ticks == 0 {
                h.second_art_trace = None;
                h.arrow_trace = None;
            }
            h.second_art_cooldown = h.second_art_cooldown.saturating_sub(1);
            h.vow_ticks = h.vow_ticks.saturating_sub(1);
            for c in &mut h.cooldowns {
                *c = c.saturating_sub(1);
            }
            player.guard = player.guard.saturating_sub(1);
            player.combo_ticks = player.combo_ticks.saturating_sub(1);
            if player.combo_ticks == 0 {
                h.combo = 0;
            }
            h.guard_ticks = h.guard_ticks.saturating_sub(1);
            h.guard_cooldown = h.guard_cooldown.saturating_sub(1);
            if self.ticks.is_multiple_of(5) {
                h.qi = (h.qi
                    + if h.expedition == Expedition::Complete {
                        3
                    } else {
                        2
                    })
                .min(100);
            }
            if self.ticks.saturating_sub(player.fresh) > 8 {
                player.input = Input::default();
                player.offense = None;
            }
            h.warden_time = None;
            h.loot_cooldown = h.loot_cooldown.saturating_sub(1);
            if let Some(gain) = &mut h.loot_gain {
                gain.ticks = gain.ticks.saturating_sub(1);
                if gain.ticks == 0 {
                    h.loot_gain = None;
                }
            }
            let companion = player.input.companion.take();
            let ward_blocked = companion == Some(CompanionCommand::Ward)
                && (self.quay_sparring || self.reed_contract.is_some());
            let before_aid = h.hp;
            h.companion_step(companion.filter(|_| !ward_blocked));
            let used_mend = companion == Some(CompanionCommand::Assist) && h.hp > before_aid;
            if ward_blocked && h.companion_active {
                notice(h, "Ember Ward is unavailable during scored practice.");
            }
            h.skiff_cooldown = h.skiff_cooldown.saturating_sub(1);
            let mut action = std::mem::take(&mut player.input.actions);
            let mut second_art = std::mem::take(&mut player.input.second_art);
            let mut attack_target = player.input.target;
            let input_interrupts = player.input.loot.is_some()
                || player.input.work.is_some()
                || companion.is_some()
                || player.input.gear.is_some()
                || player.input.mastery.is_some()
                || player.input.oath.is_some()
                || h.hp == 0
                || (!self.quay_sparring && city::contains(h.at));
            if input_interrupts || action != 0 || second_art {
                // New explicit input supersedes any pending attack. On a
                // combined command preserve the existing immediate priorities;
                // only a single deliberate offensive press can be deferred.
                player.offense = None;
                let skill = match (second_art, action) {
                    (true, 0) if h.school != School::StoneStaff => Some(Offense::FollowUp),
                    (false, BLADE) => Some(Offense::Strike),
                    (false, ART) => Some(Offense::Art),
                    _ => None,
                };
                if !traveler
                    && !input_interrupts
                    && let Some(skill) = skill
                    && (1..=OFFENSE_BUFFER_TICKS).contains(&skill.cooldown(h))
                    && skill.affordable(h)
                {
                    player.offense = Some(PendingOffense {
                        skill,
                        target: attack_target,
                        expires: self.ticks.saturating_add(u64::from(OFFENSE_BUFFER_TICKS)),
                    });
                    action = 0;
                    second_art = false;
                }
            } else if let Some(pending) = player.offense {
                if self.ticks > pending.expires || !pending.skill.affordable(h) {
                    player.offense = None;
                } else if pending.skill.cooldown(h) == 0 {
                    player.offense = None;
                    attack_target = pending.target;
                    match pending.skill {
                        Offense::Strike => action = BLADE,
                        Offense::Art => action = ART,
                        Offense::FollowUp => second_art = true,
                    }
                }
            }
            // Resolve the physical interaction at the start of the movement
            // tick. A single packet cannot dash into range or strike across
            // the valley, and this never consumes an NPC interaction elsewhere.
            if public_waygates
                && !traveler
                && action & TALK != 0
                && let Some(gate) = crate::waygate::nearby(h.at)
            {
                let destination = &crate::waygate::GATES[gate.destination];
                let danger = |h: &Hero, at: Point| {
                    self.foes.iter().any(|e| {
                        combat::can_hit(h, e)
                            && (!city::contains(at) || e.contributors.contains(&h.id))
                            && (!e.expedition
                                || h.expedition == Expedition::Hunt
                                || e.contributors.contains(&h.id))
                            && at.distance(e.at) <= 115.
                            && clear_combat_path(at, e.at)
                    })
                };
                let denial = if h.hp == 0
                    || h.threatened
                    || h.wild_joined
                    || h.guard_ticks > 0
                    || player.guard > 0
                    || (h.effect == Some(Effect::Dash) && h.effect_ticks > 0)
                    || danger(h, h.at)
                {
                    Some("Leave combat before using a waygate.")
                } else if self.road_event.carrying(h.id) {
                    Some("Deliver the crossing bundle by road before using a waygate.")
                } else if let Some(reason) = gate.lock_reason(h) {
                    Some(reason)
                } else if !walkable(destination.arrival) || danger(h, destination.arrival) {
                    Some("The other landing is unsafe. Try again when it is clear.")
                } else {
                    None
                };
                if let Some(reason) = denial {
                    notice(h, reason);
                    action &= !TALK;
                } else {
                    h.at = destination.arrival;
                    h.facing = destination.landing_facing();
                    h.effect = None;
                    h.effect_ticks = 0;
                    h.arrow_trace = None;
                    h.second_art_trace = None;
                    h.auto_focus = None;
                    h.combo = 0;
                    h.riposte = None;
                    player.auto_origin = None;
                    player.combo_ticks = 0;
                    player.input = Input::default();
                    player.offense = None;
                    notice(h, &format!("Waygate arrival: {}.", destination.label));
                    continue;
                }
            }
            if second_art {
                // Never queue a fallback hit, dodge, or guard, even if the
                // cast fails: its target may have died in this very tick.
                action &= !(BLADE | ART | DASH | GUARD | TONIC);
            }
            let dx = player.input.x as f32;
            let dz = player.input.z as f32;
            let length = dx.hypot(dz);
            let loot_action = player.input.loot.take();
            let hp_before_loot = h.hp;
            if let Some(loot_action) = loot_action {
                let danger = h.threatened
                    || self.foes.iter().any(|e| {
                        combat::can_hit(h, e)
                            && h.at.distance(e.at) <= 110.
                            && clear_combat_path(h.at, e.at)
                    });
                apply_loot(h, loot_action, danger);
            }
            let automatic_mode =
                player.input.auto_engage && (!city::contains(h.at) || self.quay_sparring);
            let automatic = if !automatic_mode {
                player.auto_origin = None;
                h.auto_focus = None;
                None
            } else {
                if length > 0. {
                    // The player can move the search origin with normal control.
                    player.auto_origin = Some(h.at);
                }
                let origin = *player.auto_origin.get_or_insert(h.at);
                let can_act = length == 0.
                    && !second_art
                    && player.offense.is_none()
                    && loot_action.is_none()
                    && action == 0
                    && player.guard == 0
                    && h.guard_ticks == 0
                    && h.vow_ticks == 0
                    && !(h.effect == Some(Effect::Dash) && h.effect_ticks > 0);
                let mut strike = None;
                if can_act {
                    let selected = auto_foe(
                        h,
                        origin,
                        player.input.auto_target,
                        &self.foes,
                        self.quay_sparring,
                    );
                    h.auto_focus = selected.map(|f| f.id);
                    if let Some(foe) = selected {
                        if h.can_auto_strike(foe) {
                            strike = Some(foe.id);
                            action |= BLADE;
                        } else if h.at.distance(foe.at) > h.school.reach() {
                            // Move with the real collision rules, never path
                            // through cover or pull past the search origin's leash.
                            let wanted = h.at.toward(foe.at, 135. * TICK);
                            h.face_point(foe.at);
                            let d = Point::new(wanted.x - h.at.x, wanted.z - h.at.z);
                            move_to(&mut h.at, d.x, d.z);
                        }
                    }
                }
                strike
            };
            if length > 0. {
                let heading = Point::new(dx / length, dz / length);
                // Strafe freely during Reed/Silk recovery without turning the
                // caster away from the cast trace while the attack lands.
                if h.second_art_trace.is_none()
                    || h.cooldowns[0] == 0
                    || h.school == School::StoneStaff
                {
                    h.facing = heading;
                }
                move_to(&mut h.at, heading.x * speed, heading.z * speed);
            }
            if action & DASH != 0 && h.cooldowns[2] == 0 && h.qi >= 10 {
                // A skill trail may hold the facing briefly, but it must
                // never send an explicitly directed dodge the wrong way.
                if length > 0. {
                    h.facing = Point::new(dx / length, dz / length);
                }
                for _ in 0..9 {
                    move_to(&mut h.at, h.facing.x * 9., h.facing.z * 9.);
                }
                h.cooldowns[2] = 46;
                h.qi -= 10;
                player.guard = 7;
                h.guard_ticks = 0;
                h.vow_ticks = 0;
                fx(h, Effect::Dash);
            }
            if !measure_world
                || traveler
                || h.warden_measure != WardenMeasure::Accepted
                || h.at.distance(CAMP) > MEASURE_RANGE + 25.
            {
                fail_measure(
                    &mut player.measure_active,
                    h,
                    "Measure reset. Return for a fresh Warden.",
                );
            } else if !player.measure_active
                && fresh_warden.is_some_and(|at| h.at.distance(at) <= MEASURE_RANGE)
            {
                player.measure_active = true;
                h.warden_measure_parries = 0;
            }
            if used_mend || h.hp > hp_before_loot {
                fail_measure(
                    &mut player.measure_active,
                    h,
                    "Measure reset: healing aid used. Retry against a fresh Warden.",
                );
            }
            if !self.quay_sparring && city::contains(h.at) && action & (BLADE | ART) != 0 {
                action &= !(BLADE | ART);
                notice(h, "Weapons rest inside Moonwater Quay.");
            }
            if action & GUARD != 0
                && player.guard == 0
                && h.guard_cooldown == 0
                && h.qi >= GUARD_COST
            {
                h.qi -= GUARD_COST;
                h.guard_ticks = GUARD_WINDOW;
                h.vow_ticks = 0;
                h.guard_cooldown = GUARD_COOLDOWN;
                // No simultaneous free offense: a later strike or art
                // deliberately opens the guard, but DASH|ART is unchanged.
                action &= !(BLADE | ART);
                fx(h, Effect::Guard);
            }
            if let Some(work) = player.input.work.take() {
                // Work must resolve before legacy E / tonic actions; one
                // keypress cannot both gather and interact with a vendor.
                action &= !TALK;
                if work == WorkAction::UseCompress {
                    action &= !TONIC;
                }
                let result = if player.input.work_seq != h.works.seq() {
                    Err("That workshop request was already handled. Check your supplies.")
                } else if h.threatened && work != WorkAction::UseCompress {
                    Err("Leave combat before gathering or working.")
                } else {
                    self.works
                        .apply(&mut h.works, h.at, &mut h.hp, h.max_hp, &mut h.coins, work)
                };
                match result {
                    Ok(message) => {
                        notice(h, &message);
                        if work == WorkAction::UseCompress {
                            fail_measure(
                                &mut player.measure_active,
                                h,
                                "Measure reset: healing item used. Retry against a fresh Warden.",
                            );
                            fx(h, Effect::Heal);
                        }
                    }
                    Err(reason) => notice(h, &format!("Workshop: {reason}")),
                }
            }
            if action & TALK != 0 {
                if public_waygates
                    && !traveler
                    && let Some(site) = crate::kiln::nearby(h.at)
                {
                    if h.hp == 0 || h.threatened || h.wild_joined {
                        notice(h, "Leave combat before using the kiln fittings.");
                    } else {
                        let (message, paid, paired) =
                            crate::kiln::interact(&mut h.kiln, site, h.seal_unlocked);
                        if paid {
                            let (xp, silver) = crate::kiln::REWARD;
                            reward(h, xp, silver);
                            if paired {
                                h.reward_bond_contract(crate::kiln::PAIRED_XP);
                            }
                        }
                        notice(h, message);
                    }
                } else if public_waygates
                    && !traveler
                    && let Some(site) = crate::survey::nearby(h.at)
                {
                    if h.threatened || h.wild_joined || h.hp == 0 {
                        notice(h, "Leave combat before working on the flood survey.");
                    } else {
                        let (message, paid) = crate::survey::interact(h, site);
                        if paid {
                            let (xp, coins) = crate::survey::REWARD;
                            reward(h, xp, coins);
                        }
                        notice(h, message);
                    }
                } else if guild::at_board(h.at) {
                    h.notice = if let Some(term) = self.steward.as_ref() {
                        let time = (f32::from(term.ticks_left) * TICK).ceil() as u32;
                        format!(
                            "Jade Pass Board: {} is steward for {}:{:02}. Wen’s tonic costs {tonic_price} silver for everyone.",
                            term.company,
                            time / 60,
                            time % 60
                        )
                    } else {
                        format!(
                            "Jade Pass Board: No company holds the current term. Wen’s tonic costs {tonic_price} silver."
                        )
                    };
                } else if h.at.distance(post::MEI) <= post::TALK_RANGE {
                    match h.post {
                        Post::Unstarted => {
                            h.post = Post::Carry;
                            notice(
                                h,
                                "Mei: The flood soaked our supplies. I've one parcel of dry linen. Take it to Ren at the inn or Wen at the dyers' stalls. The Journal can guide you.",
                            );
                        }
                        Post::Carry => notice(
                            h,
                            "Mei: Ren needs bedding for stranded travelers. Wen needs covers for his dyes. One parcel, one delivery. Choose a recipient in the Journal.",
                        ),
                        Post::Complete(Delivery::Inn) => notice(
                            h,
                            "Mei: Ren says the guests could sleep dry last night. You were there when it mattered.",
                        ),
                        Post::Complete(Delivery::Dyer) => notice(
                            h,
                            "Mei: Wen's bolts are safe. The dyers are hanging their colours again.",
                        ),
                    }
                } else if h.at.distance(post::REN) <= post::TALK_RANGE {
                    if h.post == Post::Carry {
                        deliver_post(h, Delivery::Inn);
                    } else {
                        notice(
                            h,
                            if h.post == Post::Complete(Delivery::Inn) {
                                "Keeper Ren: There’s a dry bed here any night you need it."
                            } else {
                                "Keeper Ren: The river brought us more guests than beds."
                            },
                        );
                    }
                } else if h.at.distance(vault::KEEPER) <= 55. {
                    if h.expedition != Expedition::Complete {
                        notice(
                            h,
                            "Vault tender: Light Windglass first. The old ward needs its resonance.",
                        );
                    } else {
                        match h.vault {
                            Vault::Unstarted => {
                                h.vault = Vault::Ward;
                                notice(
                                    h,
                                    "Vault tender: Enter the south arch and raise the bronze ward.",
                                );
                            }
                            Vault::Ward => notice(h, "The bronze lever is inside the south arch."),
                            Vault::Trial => notice(
                                h,
                                "Cross: step diagonally. Sweep: step across the line. A perfect parry exposes the keeper.",
                            ),
                            Vault::Claim => {
                                h.vault = Vault::Complete;
                                reward(h, 175, 45);
                                notice(
                                    h,
                                    "Ward Pendant earned. Equip it in Pack for protection at a small qi cost.",
                                );
                            }
                            Vault::Complete => {
                                notice(h, "The lanterns burn steadily. This vault remembers you.")
                            }
                        }
                    }
                } else if h.at.distance(vault::LEVER) <= 37. {
                    if h.vault == Vault::Ward {
                        h.vault = Vault::Trial;
                        awaken_ruin = true;
                        notice(
                            h,
                            "The ward rises. Crossed lines leave diagonal gaps; sidestep straight sweeps or parry.",
                        );
                    } else {
                        notice(h, "The bronze ward stands silent until the tender calls.");
                    }
                } else if h.at.distance(city::STEWARD) <= 56. {
                    match h.quay {
                        Quay::Unstarted => {
                            h.quay = Quay::Inspect;
                            notice(
                                h,
                                "Lian: Check the mooring ledger at the west landing. M shows the way.",
                            );
                        }
                        Quay::Inspect => {
                            notice(h, "Lian: Follow the river wall south and check the ledger.")
                        }
                        Quay::Report => {
                            h.quay = Quay::Complete;
                            h.coins = (h.coins + 24).min(1_000_000);
                            h.tonics = (h.tonics + 2).min(9);
                            notice(
                                h,
                                "Mooring ledger recorded. Earned 24 silver and up to two trail tonics.",
                            );
                        }
                        Quay::Complete => notice(h, "Lian: The harbor is open to you, traveler."),
                    }
                } else if h.at.distance(city::DOCK) <= 46. {
                    if h.quay == Quay::Inspect {
                        h.quay = Quay::Report;
                        notice(
                            h,
                            "The mooring ledger is intact. Return it to Lian in the plaza.",
                        );
                    } else {
                        notice(h, "Cargo lines sway beneath the mooring posts.");
                    }
                } else if h.at.distance(expedition::KEEPER) <= 65. {
                    if h.quest != Quest::Complete {
                        notice(
                            h,
                            "Archivist Suyin: Finish Elder Lin’s oath first. Windglass will wait.",
                        );
                    } else {
                        match h.expedition {
                            Expedition::Dormant => {
                                h.expedition = Expedition::Hunt;
                                awaken_observatory = true;
                                notice(
                                    h,
                                    "Suyin: The Sentinel sweeps a straight lane. Step sideways or time a guard.",
                                );
                            }
                            Expedition::Hunt => {
                                notice(h, "Suyin: Watch the blue lane, then strike between gusts.")
                            }
                            Expedition::Attune => notice(
                                h,
                                "Suyin: Relight the beacon at the south end of the court.",
                            ),
                            Expedition::Claim => {
                                h.expedition = Expedition::Complete;
                                reward(h, 155, 60);
                                notice(
                                    h,
                                    "Windglass Resonance earned. You now recover 3 qi per pulse instead of 2.",
                                );
                            }
                            Expedition::Complete => notice(
                                h,
                                "Suyin: Windglass is lit. Your resonance will travel with you.",
                            ),
                        }
                    }
                } else if h.at.distance(expedition::BEACON) <= 52. {
                    if h.expedition == Expedition::Attune {
                        h.expedition = Expedition::Claim;
                        notice(
                            h,
                            "The beacon is lit. Return to Suyin to claim the Windglass Resonance.",
                        );
                    } else if matches!(h.expedition, Expedition::Claim | Expedition::Complete) {
                        notice(h, "The Windglass Beacon holds a steady blue flame.");
                    } else {
                        notice(h, "The dormant beacon is under the Sentinel's watch.");
                    }
                } else if h.at.distance(TRADER) <= 64. {
                    if h.post == Post::Carry {
                        deliver_post(h, Delivery::Dyer);
                    } else if h.coins >= tonic_price && h.tonics < 9 {
                        h.coins -= tonic_price;
                        h.tonics += 1;
                        h.notice = format!("Merchant Wen: One trail tonic. {tonic_price} silver.");
                    } else {
                        h.notice = format!("Merchant Wen: Trail tonics cost {tonic_price} silver.");
                    }
                } else if let Some(stop) = road_event::stop_at(h.at) {
                    self.road_event.interact(h, stop);
                } else if let Some(f) = self.foes.iter_mut().find(|f| wild::can_join(h, f)) {
                    wild::join(h, f);
                } else if h.at.distance(ELDER) > 75. {
                    if vault::contains(h.at) {
                        notice(h, h.vault.label());
                    } else {
                        notice(h, "Move closer to an NPC or marked interaction.");
                    }
                } else {
                    match h.quest {
                        Quest::Unstarted => {
                            h.quest = Quest::Hunt(0);
                            h.patrol_marks = Some(0);
                            notice(
                                h,
                                "Elder Lin: We hung no lantern on Reed Bridge last night. Three raider captains hold the east bank. Drive off their Cutter, Lancer, and Sapper.",
                            );
                        }
                        Quest::Return => {
                            h.quest = Quest::Trial;
                            reward(h, 115, 40);
                            h.tonics = (h.tonics + 2).min(9);
                            h.hp = h.max_hp;
                            notice(
                                h,
                                "Elder Lin: The bridge is ours again. Take these tonics. Upstream, the Iron Warden still bars the road. Guard just before its blow or dodge out of the ring.",
                            );
                        }
                        Quest::Claim => {
                            h.quest = Quest::Complete;
                            reward(h, 180, 80);
                            notice(
                                h,
                                "Elder Lin: Tonight the valley lights its lantern. You earned the right to choose an oath. Open your Pack (I), or press Y for damage or U for health.",
                            );
                        }
                        Quest::Complete => {
                            if measure_world
                                && !traveler
                                && !self.measure_rehearsal
                                && h.oath.is_some()
                                && h.seal_unlocked
                                && h.warden_wins > 0
                            {
                                match h.warden_measure {
                                    WardenMeasure::Unstarted => {
                                        h.warden_measure = WardenMeasure::Accepted;
                                        notice(
                                            h,
                                            "Elder Lin: Take the Warden's Measure. Parry him once above and once below half health, then win without healing items or Wolf Mend. The atlas has the route.",
                                        );
                                    }
                                    WardenMeasure::Accepted => notice(
                                        h,
                                        "Elder Lin: Return to the northeast camp and time one clean parry in each phase. No healing items or Wolf Mend.",
                                    ),
                                    WardenMeasure::Claim => {
                                        h.warden_measure = WardenMeasure::Complete;
                                        reward(h, MEASURE_XP, MEASURE_SILVER);
                                        notice(
                                            h,
                                            "Elder Lin: Warden's Measure complete. Earned 220 XP and 70 silver.",
                                        );
                                    }
                                    WardenMeasure::Complete => notice(
                                        h,
                                        "Elder Lin: You've proven your timing. Y selects Vanguard, U selects Wayfarer.",
                                    ),
                                }
                            } else {
                                notice(
                                    h,
                                    "Elder Lin: Y equips Vanguard (+4 damage). U equips Wayfarer (+24 maximum health).",
                                );
                            }
                        }
                        Quest::Hunt(_) => {
                            let remaining = h
                                .patrol_remaining()
                                .map(RaiderRole::name)
                                .collect::<Vec<_>>();
                            if remaining.is_empty() {
                                notice(h, "Elder Lin: The patrol is still across Reed Bridge.");
                            } else {
                                notice(
                                    h,
                                    &format!(
                                        "Elder Lin: Still holding the crossing: {}.",
                                        remaining.join(", ")
                                    ),
                                );
                            }
                        }
                        Quest::Trial => notice(
                            h,
                            "Elder Lin: Follow the road north. You will see the Warden's camp before it sees you.",
                        ),
                    }
                }
            }
            if let Some(oath) = player.input.oath.take() {
                let nearby_threat = self.foes.iter().any(|e| {
                    e.hp > 0 && h.at.distance(e.at) < 125. && clear_combat_path(h.at, e.at)
                });
                if h.quest == Quest::Complete
                    && h.at.distance(ELDER) <= 75.
                    && !h.threatened
                    && !nearby_threat
                {
                    h.oath = Some(oath);
                    h.max_hp = h.health_cap();
                    h.hp = h.hp.min(h.max_hp);
                    notice(
                        h,
                        match oath {
                            Oath::Vanguard => {
                                "Vanguard oath equipped. Strikes and arts deal 4 extra damage."
                            }
                            Oath::Wayfarer => {
                                "Wayfarer oath equipped. Maximum health increased by 24."
                            }
                        },
                    );
                } else {
                    notice(
                        h,
                        "Finish the chapter and return to Elder Lin out of combat to choose an oath.",
                    );
                }
            }
            if let Some(mastery) = player.input.mastery.take() {
                if !h.mastery_unlocked() {
                    notice(
                        h,
                        "Reach level 2 and earn the Warden Seal to unlock school mastery.",
                    );
                } else if h.at.distance(ELDER) > 75. {
                    notice(
                        h,
                        "Return to Elder Lin at the western shrine to change mastery.",
                    );
                } else if h.threatened
                    || self.foes.iter().any(|e| {
                        e.hp > 0 && h.at.distance(e.at) < 125. && clear_combat_path(h.at, e.at)
                    })
                {
                    notice(h, "Leave combat before choosing a school mastery.");
                } else {
                    h.mastery = Some(mastery);
                    notice(
                        h,
                        &format!(
                            "{} mastery equipped. {}",
                            mastery.name(),
                            mastery.description(h.school)
                        ),
                    );
                }
            }
            if let Some(gear) = player.input.gear.take() {
                h.equip_gear(gear);
            }
            if action & WARD_PENDANT != 0 {
                let nearby = self.foes.iter().any(|e| {
                    combat::can_hit(h, e)
                        && h.at.distance(e.at) < 100.
                        && clear_combat_path(e.at, h.at)
                });
                if h.vault != Vault::Complete {
                    notice(h, "Clear Lantern Vault and claim its pendant first.");
                } else if h.threatened || nearby {
                    notice(h, "Leave combat before changing the Ward Pendant.");
                } else {
                    h.ward_pendant = !h.ward_pendant;
                    notice(
                        h,
                        if h.ward_pendant {
                            "Ward Pendant equipped: 20% less telegraph damage, arts cost 2 more qi."
                        } else {
                            "Ward Pendant returned to your pack."
                        },
                    );
                }
            }
            if action & EQUIP_SEAL != 0 && h.seal_unlocked {
                if h.threatened {
                    notice(h, "Leave combat before changing equipment.");
                } else {
                    h.seal_equipped = !h.seal_equipped;
                    let msg = if h.seal_equipped {
                        "Warden Seal equipped: +8 strike and art damage."
                    } else {
                        "Warden Seal returned to your pack."
                    };
                    notice(h, msg);
                }
            }
            if action & TONIC != 0 && h.tonics > 0 && h.hp < h.max_hp {
                fail_measure(
                    &mut player.measure_active,
                    h,
                    "Measure reset: tonic used. Retry against a fresh Warden.",
                );
                h.tonics -= 1;
                h.hp = (h.hp + 55).min(h.max_hp);
                fx(h, Effect::Heal);
            }
            if second_art {
                combat::cast_second_art(
                    player,
                    &mut self.foes,
                    &mut defeated,
                    self.quay_sparring,
                    attack_target,
                );
                continue;
            }
            if action & BLADE != 0 && h.cooldowns[0] == 0 {
                h.guard_ticks = 0;
                h.vow_ticks = 0;
                let hit = self
                    .foes
                    .iter_mut()
                    .filter(|e| {
                        combat::can_hit(h, e)
                            && (!traveler || road_company::regular_foe(e))
                            && automatic
                                .or(attack_target)
                                .is_none_or(|id| id == e.id)
                            && e.at.distance(h.at) <= h.school.reach()
                            && clear_combat_path(h.at, e.at)
                    })
                    .min_by(|a, b| a.at.distance(h.at).total_cmp(&b.at.distance(h.at)));
                let mut shot = None;
                if let Some(e) = hit {
                    if length == 0. || h.school == School::MistFan {
                        h.face_point(e.at);
                    }
                    if h.school == School::MistFan {
                        shot = Some(CastTrace {
                            origin: h.at,
                            end: e.at,
                        });
                    }
                    h.combo = (h.combo % 3) + 1;
                    if !e.wild {
                        raider::interrupt(h, e);
                        e.strike = e.strike.max(3);
                    }
                    player.combo_ticks = COMBO_WINDOW;
                    let marked = h.apply_fox_mark(e.id);
                    let counter = h.riposte_against(e.id).is_some();
                    let extra = if counter { RIPOSTE_BONUS } else { 0 };
                    if counter {
                        h.riposte = None;
                    }
                    damage_foe(
                        h.id,
                        e,
                        h.strike_damage(h.combo) + marked + extra,
                        &mut defeated,
                    );
                    if counter {
                        notice(h, &format!("Riposte: +{RIPOSTE_BONUS} damage."));
                    }
                    if e.wild {
                        wild::interrupt(h, e);
                    }
                    if e.last_hit > 0 {
                        h.qi = (h.qi + h.gear.strike_qi()).min(100);
                        if marked > 0 {
                            let before = h.qi;
                            h.qi = (before + h.fox_mark_qi()).min(100);
                            let gain = h.qi - before;
                            if gain > 0 {
                                notice(h, &format!("Ember Mark: +{marked} damage, +{gain} qi."));
                            } else {
                                notice(h, &format!("Ember Mark: +{marked} strike damage."));
                            }
                        }
                    }
                } else {
                    h.combo = 0;
                    player.combo_ticks = 0;
                }
                h.cooldowns[0] = 8;
                fx(h, Effect::Strike);
                h.arrow_trace = shot;
            }
            let art_cost = h.art_cost();
            if action & ART != 0 && h.cooldowns[1] == 0 && h.qi >= art_cost {
                if h.school == School::MistFan {
                    // Moonshot is a targeted bow art, not the old spherical
                    // pulse. Respect an explicit lock even when it is invalid.
                    let lock = attack_target;
                    let range = h.school.targeted_art_reach(false).expect("Moonshot range");
                    let target = self
                        .foes
                        .iter_mut()
                        .filter(|e| {
                            combat::can_hit(h, e)
                                && (!traveler || road_company::regular_foe(e))
                                && lock.is_none_or(|id| id == e.id)
                                && e.at.distance(h.at) <= range
                                && clear_combat_path(h.at, e.at)
                        })
                        .min_by(|a, b| {
                            a.at.distance(h.at)
                                .total_cmp(&b.at.distance(h.at))
                                .then(a.id.cmp(&b.id))
                        });
                    let Some(e) = target else {
                        if !traveler {
                            notice(h, "Moonshot needs a visible target within bow range.");
                        }
                        continue;
                    };
                    let shot = CastTrace {
                        origin: h.at,
                        end: e.at,
                    };
                    h.face_point(e.at);
                    h.guard_ticks = 0;
                    h.vow_ticks = 0;
                    damage_foe(h.id, e, h.art_damage(), &mut defeated);
                    if !e.wild {
                        e.strike = e.strike.max(8);
                    }
                    h.cooldowns[1] = h.art_cooldown();
                    h.qi -= art_cost;
                    fx(h, Effect::Art);
                    h.arrow_trace = Some(shot);
                    continue;
                }
                h.guard_ticks = 0;
                h.vow_ticks = 0;
                let reach = match h.school {
                    School::JadeBlade => 98.,
                    School::MistFan => 180.,
                    School::StoneStaff => 85.,
                };
                let damage = h.art_damage();
                for e in &mut self.foes {
                    if combat::can_hit(h, e)
                        && (!traveler || road_company::regular_foe(e))
                        && e.at.distance(h.at) < reach
                        && clear_combat_path(h.at, e.at)
                    {
                        damage_foe(h.id, e, damage, &mut defeated);
                        if !e.wild {
                            e.strike = e.strike.max(8);
                        }
                    }
                }
                if h.school == School::StoneStaff {
                    h.hp = (h.hp + 32).min(h.max_hp);
                    player.guard = if h.mastery == Some(Mastery::Flow) {
                        36
                    } else {
                        28
                    };
                }
                h.cooldowns[1] = h.art_cooldown();
                h.qi -= art_cost;
                fx(h, Effect::Art);
            }
        }
        if !self.quay_sparring && self.reed_contract.is_none() {
            let mut assisted_warden = false;
            for p in self.players.values_mut().filter(|p| !p.in_silk) {
                let h = &mut p.hero;
                if !h.fox_can_pounce() || h.hp == 0 || city::contains(h.at) {
                    continue;
                }
                if let Some(beat) = h.fox_move {
                    if beat.kind == crate::companion::FoxMove::Pounce
                        && beat.ticks == crate::companion::FOX_POUNCE_IMPACT
                        && let Some(e) = self.foes.iter_mut().find(|e| {
                            beat.foe == Some(e.id)
                                && fox_eligible(h, e)
                                && e.at.distance(beat.at) <= 26.
                        })
                    {
                        assisted_warden |= e.boss;
                        damage_foe(h.id, e, h.fox_bite_damage(), &mut defeated);
                        if e.kiln_guardian()
                            && h.fox_stance == crate::companion::FoxStance::Assault
                            && e.last_hit > 0
                        {
                            p.kiln_signals |= crate::kiln::ASSAULT;
                        }
                        if h.fox_stance == crate::companion::FoxStance::Assault
                            && let Some(run) = &mut self.bond_trial
                        {
                            run.pounce_damage = run.pounce_damage.saturating_add(e.last_hit);
                        }
                        if e.hp > 0 {
                            if h.companion_level() >= 2 {
                                h.fox_mark = Some(crate::companion::FoxMark {
                                    foe: e.id,
                                    ticks: crate::companion::FOX_MARK_TICKS,
                                });
                                notice(
                                    h,
                                    &format!(
                                        "Lantern Wolf pounced for {} damage. Ember Mark ready.",
                                        e.last_hit
                                    ),
                                );
                            } else {
                                notice(
                                    h,
                                    &format!("Lantern Wolf pounced for {} damage.", e.last_hit),
                                );
                            }
                        }
                    }
                } else if h.fox_strike_cooldown == 0
                    && let Some(e) =
                        self.foes
                            .iter()
                            .filter(|e| fox_eligible(h, e))
                            .min_by(|a, b| {
                                let focus = p.input.target.or(h.auto_focus);
                                (Some(a.id) != focus)
                                    .cmp(&(Some(b.id) != focus))
                                    .then_with(|| {
                                        h.at.distance(a.at).total_cmp(&h.at.distance(b.at))
                                    })
                                    .then(a.id.cmp(&b.id))
                            })
                {
                    h.fox_strike_cooldown = h.fox_pounce_recovery();
                    h.fox_move = Some(crate::companion::FoxBeat {
                        kind: crate::companion::FoxMove::Pounce,
                        at: e.at,
                        foe: Some(e.id),
                        ticks: crate::companion::FOX_POUNCE_TICKS,
                    });
                }
            }
            if assisted_warden && let Some(trial) = &mut self.warden_trial {
                trial.abandon();
            }
        }
        if awaken_observatory {
            self.awaken_expedition();
        }
        if awaken_ruin {
            self.awaken_vault();
        }
        let road_company = self.road_company.as_ref();
        let road_bot = |id| road_company.is_some_and(|c| c.contains(id));
        let warden_won = defeated.iter().any(|d| d.kind == DefeatKind::Warden);
        if let Some(run) = &mut self.bond_trial
            && warden_won
        {
            run.finish();
            // Do not process the Warden's extinguished attack on the finish tick.
            return;
        }
        let mut measure_winner = None;
        for Defeat {
            at,
            kind,
            foe_id,
            contributors,
        } in defeated
        {
            // Clear every contributor's mark even if a different traveler
            // delivered the killing blow, or the credit is out of range.
            for id in &contributors {
                if let Some(p) = self.players.get_mut(id)
                    && p.hero.fox_mark.is_some_and(|m| m.foe == foe_id)
                {
                    p.hero.fox_mark = None;
                }
            }
            if let Some(run) = &mut self.reed_contract {
                if kind == DefeatKind::Raider {
                    run.kills = run.kills.saturating_add(1);
                }
                continue;
            }
            if kind == DefeatKind::Wild {
                wild::finish(&mut self.players, at, &contributors);
                continue;
            }
            for id in contributors {
                if let Some(p) = self.players.get_mut(&id)
                    && !p.in_silk
                    && p.hero.at.distance(at) <= 380.
                {
                    if kind == DefeatKind::Kiln {
                        if p.hero.kiln.fighting() && crate::kiln::in_ring(p.hero.at) {
                            let paired =
                                p.kiln_signals == (crate::kiln::ASSAULT | crate::kiln::GUARD);
                            p.hero.kiln = crate::kiln::Kiln::Return { paired };
                            p.kiln_signals = 0;
                            notice(
                                &mut p.hero,
                                "Cinder Keeper defeated. Return to the firing ledger.",
                            );
                        }
                    } else if kind == DefeatKind::Vault {
                        if p.hero.vault == Vault::Trial {
                            p.hero.vault = Vault::Claim;
                            p.hero.reward_fox(32);
                            p.hero.add_loot(crate::loot::LootKind::VaultBronze);
                            notice(
                                &mut p.hero,
                                "Vaultkeeper defeated. Return to the tender for the Ward Pendant.",
                            );
                        }
                    } else if kind == DefeatKind::Sentinel {
                        if p.hero.expedition == Expedition::Hunt {
                            p.hero.expedition = Expedition::Attune;
                            p.hero.reward_fox(28);
                            p.hero.add_loot(crate::loot::LootKind::WindglassChip);
                            reward(&mut p.hero, 72, 25);
                            notice(
                                &mut p.hero,
                                "Sentinel defeated. Relight the beacon at the south end of the court.",
                            );
                        }
                    } else {
                        if !self.quay_sparring && p.hero.at.distance(at) <= 175. {
                            p.hero.reward_fox(if kind == DefeatKind::Warden {
                                36
                            } else {
                                crate::companion::FOX_RAIDER_XP
                            });
                        }
                        if kind == DefeatKind::Warden
                            && p.measure_active
                            && measure_world
                            && !road_bot(id)
                            && p.hero.at.distance(CAMP) <= MEASURE_RANGE + 25.
                        {
                            measure_winner = Some(id);
                        }
                        credit(&mut p.hero, kind == DefeatKind::Warden, Some(foe_id));
                        if !self.quay_sparring && p.hero.at.distance(at) <= 215. {
                            for item in crate::loot::patrol_drops(
                                foe_id,
                                kind == DefeatKind::Warden,
                                p.hero.level,
                            ) {
                                p.hero.add_loot(item);
                            }
                        }
                    }
                }
            }
        }
        for player in self.players.values_mut() {
            player.hero.threatened = false;
        }
        let mut impacts = Vec::new();
        // Geometry is not identity: charges and circles can be placed off
        // their caster. Remember only captains' real release indices here.
        let mut released_raiders = Vec::new();
        for foe in &mut self.foes {
            if foe.kiln_guardian() {
                if !public_waygates {
                    continue;
                }
                let target = self
                    .players
                    .values_mut()
                    .filter(|p| {
                        !p.in_silk
                            && p.hero.hp > 0
                            && p.hero.kiln.fighting()
                            && crate::kiln::in_ring(p.hero.at)
                            && clear_combat_path(foe.at, p.hero.at)
                    })
                    .map(|p| {
                        p.hero.threatened = foe.hp > 0;
                        p.hero.at
                    })
                    .min_by(|a, b| a.distance(foe.at).total_cmp(&b.distance(foe.at)));
                let Some(target) = target else {
                    foe.hp = 0;
                    foe.at = foe.home;
                    foe.telegraph = None;
                    foe.contributors.clear();
                    foe.respawn = u16::MAX;
                    foe.sequence = 0;
                    continue;
                };
                if foe.hp == 0 {
                    if foe.respawn == u16::MAX {
                        foe.hp = foe.max_hp;
                        foe.strike = 23;
                        foe.respawn = 0;
                    } else {
                        continue;
                    }
                }
                if let Some(mut ring) = foe.telegraph.take() {
                    ring.ticks = ring.ticks.saturating_sub(1);
                    if ring.ticks == 0 {
                        impacts.push(ring);
                        foe.strike = if foe.hp <= foe.max_hp / 2 { 19 } else { 25 };
                    } else {
                        foe.telegraph = Some(ring);
                    }
                } else if foe.at.distance(target) > 48. {
                    if foe.at.distance(foe.home) < 64. || target.distance(foe.home) < 64. {
                        move_foe_toward(&mut foe.at, target, 2.75);
                    }
                } else if foe.strike == 0 {
                    foe.telegraph = Some(crate::kiln::warning(
                        foe.at,
                        target,
                        foe.sequence,
                        foe.hp <= foe.max_hp / 2,
                    ));
                    foe.sequence = foe.sequence.wrapping_add(1);
                }
                continue;
            }
            if foe.hp == 0
                || self
                    .bond_trial
                    .is_some_and(|run| !run.engaged || run.lane_foil == Some(foe.id))
            {
                continue;
            }
            if foe.wild {
                wild::step(foe, &mut self.players, &mut impacts);
                continue;
            }
            let aggro = if foe.boss {
                355.
            } else if foe.expedition {
                245.
            } else if foe.vault {
                159.
            } else {
                200.
            };
            let mut candidates = self
                .players
                .values_mut()
                .filter(|p| !p.in_silk && (!road_bot(p.hero.id) || road_company::regular_foe(foe)))
                .filter(|p| {
                    (if foe.vault {
                        p.hero.vault == crate::vault::Vault::Trial
                            && crate::vault::contains(p.hero.at)
                    } else {
                        p.hero.at.x > RIVER_RIGHT
                            && (self.quay_sparring || !city::contains(p.hero.at))
                    }) && p.hero.at.distance(foe.home) < p.hero.pursuit_range(foe, aggro)
                        && (!foe.expedition
                            || p.hero.expedition == Expedition::Hunt
                            || foe.contributors.contains(&p.hero.id))
                })
                .peekable();
            if candidates.peek().is_none() {
                foe.telegraph = None;
                foe.raider_drive = None;
                move_foe_toward(&mut foe.at, foe.home, 4.2);
                if foe.at == foe.home {
                    foe.hp = foe.max_hp;
                    foe.contributors.clear();
                    if foe.vault {
                        foe.sequence = 0;
                        foe.vault_opening = 0;
                        foe.vault_impact = None;
                    }
                    if foe.boss
                        && let Some(trial) = &mut self.warden_trial
                    {
                        *trial = SoloTrial::default();
                    }
                }
                continue;
            }
            let mut closest = None;
            let mut best = f32::MAX;
            for p in candidates {
                let d = p.hero.at.distance(foe.at);
                if d < p.hero.pursuit_range(foe, aggro) {
                    p.hero.threatened = true;
                }
                if d < best {
                    best = d;
                    closest = Some(p.hero.at);
                }
            }
            let Some(target) = closest else {
                continue;
            };
            if let Some(mut ready) = foe.telegraph.take() {
                ready.ticks = ready.ticks.saturating_sub(1);
                if ready.ticks == 0 {
                    if foe.raider_role().is_some() {
                        released_raiders.push((impacts.len(), foe.id));
                    }
                    impacts.push(ready);
                    foe.strike = if foe.boss && foe.hp <= foe.max_hp / 2 {
                        19
                    } else if foe.boss {
                        26
                    } else if foe.expedition {
                        28
                    } else if foe.vault {
                        foe.vault_impact = Some(ready.kind);
                        if foe.hp <= foe.max_hp / 2 { 13 } else { 22 }
                    } else {
                        raider::release(foe, ready)
                    };
                } else {
                    foe.telegraph = Some(ready);
                }
                continue;
            }
            if foe.vault && foe.vault_opening > 0 {
                continue;
            }
            // The heavy weapon finishes its recovery on planted feet.
            if foe.vault && foe.vault_impact.is_some() {
                continue;
            }
            if !foe.boss && !foe.vault && !foe.expedition {
                raider::approach(foe, target, best);
                continue;
            }
            let raged = foe.boss && foe.hp <= foe.max_hp / 2;
            let quake = raged && foe.sequence % 2 == 0;
            let reach = if foe.vault {
                95.
            } else if foe.expedition {
                150.
            } else if quake {
                130.
            } else {
                51.
            };
            if best > reach || !clear_combat_path(foe.at, target) {
                move_foe_toward(
                    &mut foe.at,
                    target,
                    if raged {
                        5.2
                    } else if foe.boss {
                        4.4
                    } else {
                        4.0
                    },
                );
            } else if foe.strike == 0 {
                let (at, radius, ticks, kind, direction) = if foe.vault {
                    vault::guardian_warning(foe.at, target, foe.sequence, foe.hp <= foe.max_hp / 2)
                } else if foe.expedition {
                    if foe.sequence % 2 != 0 && best < 63. {
                        (foe.at, 64., 17, AttackKind::GlassPulse, None)
                    } else {
                        let dir = if best > f32::EPSILON {
                            Point::new((target.x - foe.at.x) / best, (target.z - foe.at.z) / best)
                        } else {
                            Point::new(0., 1.)
                        };
                        (foe.at, 163., 23, AttackKind::WindglassGust, Some(dir))
                    }
                } else if quake {
                    (target, 74., 26, AttackKind::IronQuake, None)
                } else {
                    (foe.at, 66., 18, AttackKind::CrescentSweep, None)
                };
                foe.sequence = foe.sequence.wrapping_add(1);
                foe.telegraph = Some(Telegraph {
                    at,
                    radius,
                    ticks,
                    initial: ticks,
                    kind,
                    direction,
                });
            }
        }
        let warden_phase = self.foes.iter().find(|f| f.boss && f.hp > 0).map(|f| {
            if f.hp <= f.max_hp / 2 {
                MEASURE_ENRAGED
            } else {
                MEASURE_OPENING
            }
        });
        let mut wild_knockout = false;
        let mut vault_knockout = false;
        let mut releases = released_raiders.into_iter().peekable();
        for (index, impact) in impacts.into_iter().enumerate() {
            let raider = releases.next_if(|(n, _)| *n == index).map(|(_, id)| id);
            for p in self.players.values_mut().filter(|p| !p.in_silk) {
                let h = &mut p.hero;
                if h.hp == 0
                    || (city::contains(h.at) && !self.quay_sparring)
                    || (matches!(impact.kind, AttackKind::WildCharge | AttackKind::WildRing)
                        && !h.wild_joined)
                    || (impact.kind.is_vault()
                        && (h.vault != crate::vault::Vault::Trial || !vault::contains(h.at)))
                    || (impact.kind.is_kiln()
                        && (!h.kiln.fighting() || !crate::kiln::in_ring(h.at)))
                    || !impact.contains(h.at)
                    || p.guard > 0
                    || !clear_combat_path(impact.at, h.at)
                {
                    continue;
                }
                if h.vow_ticks > 0 {
                    h.resolve_vow();
                    continue;
                }
                let raw = impact.kind.damage();
                let damage = if h.ward_pendant {
                    (raw * 4).div_ceil(5)
                } else {
                    raw
                };
                let precision = h.mastery == Some(Mastery::Precision);
                let parry_remaining = PARRY_TICKS_REMAINING - u8::from(precision);
                if h.guard_ticks >= parry_remaining {
                    if let Some(run) = &mut self.reed_contract {
                        run.parries = run.parries.saturating_add(1);
                    }
                    h.guard_ticks = 0;
                    let refund = if precision && h.school == School::StoneStaff {
                        12
                    } else {
                        8
                    };
                    let before = h.qi;
                    h.qi = (h.qi + refund).min(100);
                    if matches!(impact.kind, AttackKind::WildCharge | AttackKind::WildRing) {
                        wild::parry(&mut self.foes);
                        notice(h, "Storm Antler: Perfect parry. Guard open!");
                    } else if p.measure_active
                        && matches!(
                            impact.kind,
                            AttackKind::IronQuake | AttackKind::CrescentSweep
                        )
                        && let Some(phase) = warden_phase
                        && h.warden_measure_parries & phase == 0
                    {
                        h.warden_measure_parries |= phase;
                        let total = h.warden_measure_parries.count_ones();
                        notice(
                            h,
                            &format!("Warden's Measure: {total}/2 phase parries. True parry!"),
                        );
                    } else if impact.kind.is_vault() {
                        if let Some(foe) = self.foes.iter_mut().find(|foe| foe.vault && foe.hp > 0)
                            && foe.vault_opening == 0
                        {
                            foe.vault_opening = vault::OPENING_TICKS;
                        }
                        notice(h, "Vaultkeeper: Perfect parry. Armor open!");
                    } else if let Some(f) =
                        raider.and_then(|id| self.foes.iter_mut().find(|f| f.id == id && f.hp > 0))
                    {
                        h.riposte = Some(Riposte {
                            foe: f.id,
                            ticks: RIPOSTE_TICKS,
                        });
                        f.raider_drive = None;
                        f.strike = f.strike.max(RIPOSTE_TICKS);
                        notice(h, "Perfect parry. J to riposte against the opened raider.");
                    } else {
                        notice(
                            h,
                            &format!("Perfect parry: no damage. Recovered {} qi.", h.qi - before),
                        );
                    }
                    fx(h, Effect::Parry);
                    continue;
                }
                if let Some(run) = &mut self.reed_contract {
                    run.hits_taken = run.hits_taken.saturating_add(1);
                }
                if h.guard_ticks > 0 {
                    h.guard_ticks = 0;
                    let reduced = (damage * 2).div_ceil(5);
                    h.hp = h.hp.saturating_sub(reduced);
                    notice(
                        h,
                        &format!("Guarded: {reduced} damage instead of {damage}."),
                    );
                    fx(h, Effect::Guard);
                } else {
                    let ember = h.fox_ward_ticks > 0;
                    let shield = if self.quay_sparring || self.reed_contract.is_some() {
                        0
                    } else {
                        h.fox_protect(damage, impact.at)
                    };
                    if shield > 0 {
                        if impact.kind.is_kiln()
                            && !ember
                            && h.fox_stance == crate::companion::FoxStance::Guard
                        {
                            p.kiln_signals |= crate::kiln::GUARD;
                        }
                        if !ember
                            && h.fox_stance == crate::companion::FoxStance::Guard
                            && let Some(run) = &mut self.bond_trial
                        {
                            run.guard_damage = run.guard_damage.saturating_add(shield);
                        }
                        if ember {
                            notice(h, &format!("Ember Ward blocked {shield} damage."));
                        } else {
                            notice(h, &format!("Lantern Wolf blocked {shield} damage."));
                        }
                        if matches!(
                            impact.kind,
                            AttackKind::IronQuake | AttackKind::CrescentSweep
                        ) && let Some(trial) = &mut self.warden_trial
                        {
                            trial.abandon();
                        }
                    }
                    h.hp = h.hp.saturating_sub(damage - shield);
                    if damage > shield {
                        p.offense = None;
                        h.riposte = None;
                    }
                    h.combo = 0;
                    p.combo_ticks = 0;
                    fx(h, Effect::Hurt);
                }
                if h.hp == 0 {
                    p.offense = None;
                    p.kiln_signals = 0;
                    if let Some(run) = &mut self.bond_trial {
                        run.outcome = crate::bond::BondOutcome::KnockedOut;
                        h.threatened = false;
                        notice(h, "Bond Trial stopped. F7 starts a fresh run.");
                        break;
                    }
                    fail_measure(
                        &mut p.measure_active,
                        h,
                        "Measure reset: you fell. Retry against a fresh Warden.",
                    );
                    if let Some(run) = &mut self.reed_contract {
                        run.outcome = SparringOutcome::Lost;
                        h.threatened = false;
                        notice(h, "Patrol stopped. Retry with a fresh starter.");
                        break;
                    }
                    if self.quay_sparring {
                        self.sparring_clock
                            .finish(self.ticks, SparringOutcome::Lost);
                    }
                    if !road_bot(h.id)
                        && let Some(trial) = &mut self.warden_trial
                    {
                        trial.abandon();
                    }
                    self.road_event.release(h.id);
                    if h.wild_joined {
                        h.wild_joined = false;
                        h.wild_hit = false;
                        h.threatened = false;
                        wild_knockout = true;
                    }
                    if self.storm_rehearsal {
                        h.at = wild::ENTRY;
                        h.facing = Point::new(0., -1.);
                    } else if self.vault_rehearsal {
                        vault_knockout = true;
                        h.at = vault::ENTRY;
                        h.facing = Point::new(0., -1.);
                        h.vault = Vault::Ward;
                        h.threatened = false;
                        h.tonics = 5;
                    } else {
                        h.at = spawn_position(h.id);
                    }
                    h.auto_focus = None;
                    h.riposte = None;
                    h.fox_move = None;
                    h.fox_mark = None;
                    h.fox_ward_ticks = 0;
                    p.auto_origin = None;
                    p.input.auto_engage = false;
                    h.hp = h.max_hp;
                    h.qi = 100;
                    h.tonics = h.tonics.max(1);
                    h.combo = 0;
                    p.combo_ticks = 0;
                    h.guard_ticks = 0;
                    notice(
                        h,
                        if self.storm_rehearsal {
                            "Storm Antler: Rehearsal stopped. F7 starts a fresh rematch."
                        } else if self.vault_rehearsal {
                            "You fell. Return to the ward lever or press F7 for a fresh attempt."
                        } else {
                            "You were carried back to the shrine. Your quest progress is safe."
                        },
                    );
                }
            }
        }
        if let Some(id) = measure_winner
            && let Some(p) = self.players.get_mut(&id)
            && std::mem::take(&mut p.measure_active)
        {
            if p.hero.warden_measure_parries == MEASURE_BOTH {
                p.hero.warden_measure = if self.measure_rehearsal {
                    WardenMeasure::Complete
                } else {
                    WardenMeasure::Claim
                };
                notice(
                    &mut p.hero,
                    if self.measure_rehearsal {
                        "Warden's Measure passed. This rehearsal saves no rewards. F7 to try again."
                    } else {
                        "Warden's Measure passed. Return to Elder Lin to claim your prize."
                    },
                );
            } else {
                notice(
                    &mut p.hero,
                    "Measure not completed: one parry in each phase is required. Retry when the Warden returns.",
                );
            }
            p.hero.warden_measure_parries = 0;
        }
        if let Some(run) = &mut self.reed_contract {
            run.settle(&mut self.foes);
        }
        if self.quay_sparring {
            let rival = &mut self.foes[city::SPAR_FOE_ID];
            if rival.hp == 0 {
                self.sparring_clock.finish(self.ticks, SparringOutcome::Won);
                // The result screen is stable until Retry; no automatic respawn.
                rival.respawn = u16::MAX;
            } else if rival.hit > 0 || rival.telegraph.is_some() {
                self.sparring_clock.engage(self.ticks);
            }
        }
        if vault_knockout && let Some(foe) = self.foes.iter_mut().find(|foe| foe.vault) {
            foe.at = foe.home;
            foe.hp = 0;
            foe.respawn = u16::MAX;
            foe.telegraph = None;
            foe.vault_opening = 0;
            foe.vault_impact = None;
            foe.contributors.clear();
        }
        if wild_knockout {
            wild::reconcile(&self.players, &mut self.foes);
        }
        self.road_event.finish_step(road_phase);
        if let Some(term) = &mut self.steward {
            term.ticks_left = term.ticks_left.saturating_sub(1);
            if term.ticks_left == 0 {
                self.steward = None;
            }
        }
        // Start on the first actual hit or telegraph; simply approaching
        // the camp or opening a menu does not start a ranked attempt.
        let Some(trial) = &mut self.warden_trial else {
            return;
        };
        let engaged = self
            .foes
            .iter()
            .any(|foe| foe.boss && (foe.telegraph.is_some() || !foe.contributors.is_empty()));
        let solo = if self.players.len() == 1 {
            self.players.values_mut().next().map(|p| &mut p.hero)
        } else {
            None
        };
        trial.tick(solo, engaged, warden_won);
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum DefeatKind {
    Raider,
    Warden,
    Sentinel,
    Vault,
    Wild,
    Kiln,
}

struct Defeat {
    at: Point,
    foe_id: usize,
    kind: DefeatKind,
    contributors: BTreeSet<u64>,
}
fn damage_foe(id: u64, e: &mut Foe, dmg: u16, defeated: &mut Vec<Defeat>) {
    let dmg = if e.vault && e.vault_opening > 0 {
        dmg.saturating_add(((u32::from(dmg) * u32::from(vault::OPENING_BONUS)) / 100) as u16)
    } else {
        wild::attack_damage(e, dmg)
    };
    e.contributors.insert(id);
    e.last_hit = dmg.min(e.hp);
    let hp_before = e.hp;
    e.hp = e.hp.saturating_sub(dmg);
    if e.vault && hp_before > e.max_hp / 2 && e.hp <= e.max_hp / 2 {
        // Finish the footprint already on the floor; then start the
        // wounded rhythm at sweep, sweep, cross, irrespective of phase I.
        e.sequence = 0;
    }
    e.hit = 5;
    if e.hp == 0 {
        e.telegraph = None;
        e.raider_drive = None;
        let (kind, cooldown) = if e.kiln_guardian() {
            (DefeatKind::Kiln, 135)
        } else if e.wild {
            e.wild_engaged = false;
            e.wild_rush = None;
            e.storm_opening = 0;
            (DefeatKind::Wild, wild::RESPAWN_TICKS)
        } else if e.boss {
            (DefeatKind::Warden, 520)
        } else if e.expedition {
            (DefeatKind::Sentinel, 620)
        } else if e.vault {
            e.vault_opening = 0;
            e.vault_impact = None;
            (DefeatKind::Vault, 320)
        } else {
            (DefeatKind::Raider, 200)
        };
        e.respawn = cooldown;
        defeated.push(Defeat {
            at: e.at,
            kind,
            foe_id: e.id,
            contributors: std::mem::take(&mut e.contributors),
        });
    }
}
fn credit(h: &mut Hero, boss: bool, foe_id: Option<usize>) {
    if boss {
        let first = !h.seal_unlocked;
        if !h.seal_unlocked {
            h.fox_xp = Some(0);
        }
        h.warden_wins = h.warden_wins.saturating_add(1);
        h.seal_unlocked = true;
        if first {
            notice(
                h,
                "Warden Seal, Lantern Wolf and three relics unlocked. Open your pack.",
            );
        }
    }
    if boss {
        reward(h, WARDEN_XP, WARDEN_SILVER);
    } else {
        reward(h, 22, 6);
    }
    if !boss && h.coins.is_multiple_of(18) {
        h.tonics = (h.tonics + 1).min(9);
    }
    if boss && h.quest == Quest::Trial {
        h.quest = Quest::Claim;
        notice(
            h,
            "Warden defeated. Seal, Lantern Wolf and relics unlocked. Return to Elder Lin.",
        );
    }
    if !boss && let Quest::Hunt(n) = h.quest {
        let credited = if let Some(mask) = h.patrol_marks {
            let Some(slot @ 0..=2) = foe_id else {
                return; // Other enemies still grant ordinary loot and experience.
            };
            let bit = 1_u8 << slot;
            if mask & bit != 0 {
                return; // Respawns do not let one enemy clear the whole quest.
            }
            let updated = mask | bit;
            h.patrol_marks = (updated < 7).then_some(updated);
            updated.count_ones() as u8
        } else {
            n + 1 // Continue existing count-based saves and the old rehearsal.
        };
        h.quest = if credited >= 3 {
            Quest::Return
        } else {
            Quest::Hunt(credited)
        };
        if h.quest == Quest::Return {
            notice(
                h,
                "The bridge is clear. Report to Elder Lin at the Western Shrine.",
            );
        } else if h.patrol_marks.is_some() {
            let remaining = h
                .patrol_remaining()
                .map(RaiderRole::name)
                .collect::<Vec<_>>();
            notice(
                h,
                &format!(
                    "Reed Bridge secured: {credited}/3. Remaining: {}.",
                    remaining.join(", ")
                ),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn choose(w: &mut World, id: u64, mastery: Mastery) {
        w.input(
            id,
            Input {
                mastery: Some(mastery),
                ..Input::default()
            },
        );
        // A subsequent movement-only packet before the tick cannot erase it.
        w.input(id, Input::default());
        w.step();
    }

    #[test]
    fn waygate_requires_local_origin_and_per_hero_unlock_without_consuming_progress() {
        use crate::waygate::GATES;
        let mut w = World::shared();
        let first = w.join("Porter", School::StoneStaff).unwrap();
        let second = w.join("Watcher", School::MistFan).unwrap();
        let step = |w: &mut World, id| {
            w.input(
                id,
                Input {
                    actions: TALK,
                    ..Input::default()
                },
            );
            w.step();
        };
        for i in [0, 2] {
            let gate = GATES[i];
            w.players.get_mut(&first).unwrap().hero.at = gate.at;
            step(&mut w, first);
            assert_eq!(w.players[&first].hero.at, gate.at);
            assert_eq!(
                w.players[&first].hero.notice,
                gate.lock_reason(&w.players[&first].hero).unwrap()
            );
        }
        let peer_at = w.players[&second].hero.at;
        for i in 0..GATES.len() {
            let g = GATES[i];
            let arrival = GATES[g.destination].arrival;
            let p = w.players.get_mut(&first).unwrap();
            p.hero.quest = Quest::Complete;
            p.hero.expedition = Expedition::Complete;
            p.hero.quay = Quay::Complete;
            p.hero.at = g.at;
            p.hero.qi = 78;
            let progress = w.progress(first);
            w.input(
                first,
                Input {
                    x: 127,
                    actions: TALK | DASH | TONIC | BLADE,
                    second_art: true,
                    auto_engage: true,
                    ..Input::default()
                },
            );
            w.step();
            assert_eq!(w.players[&first].hero.at, arrival);
            assert_eq!(
                w.players[&first].hero.facing,
                GATES[g.destination].landing_facing()
            );
            assert_eq!(w.players[&second].hero.at, peer_at);
            assert!(w.players[&first].hero.qi >= 78);
            assert_eq!(w.progress(first), progress);
            // A repeated interact on the landing does not send the player back.
            step(&mut w, first);
            assert_eq!(w.players[&first].hero.at, arrival);
            assert!(!w.players[&first].input.auto_engage);
        }
    }

    #[test]
    fn waygate_has_combat_cargo_and_practice_boundaries() {
        use crate::waygate::GATES;
        let gate = GATES[0];
        let mut w = World::new();
        let id = w.join("Test", School::JadeBlade).unwrap();
        assert!(w.start_waygate_tour(id, 0));
        assert!(w.view(id).waygates);
        let talk = Input {
            actions: TALK,
            ..Input::default()
        };
        let origin = w.players[&id].hero.at;
        w.players.get_mut(&id).unwrap().hero.threatened = true;
        w.input(id, talk);
        w.step();
        assert_eq!(w.players[&id].hero.at, origin);
        assert!(w.players[&id].hero.notice.contains("Leave combat"));
        w.road_event.carriers.push(id);
        w.input(id, talk);
        w.step();
        assert_eq!(w.players[&id].hero.at, origin);
        assert!(w.players[&id].hero.notice.contains("crossing bundle"));
        w.road_event.carriers.clear();
        w.players.get_mut(&id).unwrap().hero.at = Point::new(gate.at.x - 24., gate.at.z);
        // A simultaneous normal movement may step into range but cannot cross.
        w.input(id, Input { x: 127, ..talk });
        w.step();
        assert!(crate::waygate::nearby(w.players[&id].hero.at).is_some());
        w.input(id, talk);
        w.step();
        assert_eq!(w.players[&id].hero.at, GATES[1].arrival);
        w.start_warden_trial(id);
        w.players.get_mut(&id).unwrap().hero.at = gate.at;
        assert!(!w.view(id).waygates);
        w.input(id, talk);
        w.step();
        assert_eq!(w.players[&id].hero.at, gate.at);
        assert!(!World::shared().start_waygate_tour(id, 0));
    }

    #[test]
    fn vault_cross_is_a_union_of_two_strips_and_not_a_circle() {
        let m = Telegraph {
            at: Point::new(50., 40.),
            kind: AttackKind::VaultCross,
            radius: 104.,
            ticks: 21,
            initial: 21,
            direction: Some(Point::new(1., 0.)),
        };
        assert!(m.wind_lane().is_none());
        for (x, z) in [
            (0., 0.),
            (100., 16.),
            (-103., -17.),
            (16., 100.),
            (17., -103.),
        ] {
            assert!(m.contains(Point::new(m.at.x + x, m.at.z + z)));
        }
        for (x, z) in [
            (25., 25.),
            (17.1, 30.),
            (105., 0.),
            (0., -105.),
            (-25., -25.),
        ] {
            assert!(!m.contains(Point::new(m.at.x + x, m.at.z + z)));
        }
        let diag = std::f32::consts::FRAC_1_SQRT_2;
        let rotated = Telegraph {
            direction: Some(Point::new(diag, diag)),
            ..m
        };
        assert!(rotated.contains(Point::new(m.at.x + 51., m.at.z + 51.)));
        assert!(!rotated.contains(Point::new(m.at.x + 71., m.at.z)));
    }

    #[test]
    fn vaultkeeper_wakes_only_by_request_and_trial_controls_combat() {
        use crate::vault::{GUARDIAN, Vault};
        let mut w = World::new();
        let lead = w.join("Lead", School::MistFan).unwrap();
        let dodge = w.join("Dodge", School::JadeBlade).unwrap();
        let observer = w.join("Observer", School::MistFan).unwrap();
        let idx = w.foes.iter().position(|e| e.vault).unwrap();
        assert!(w.foes.iter().any(|f| f.boss));
        assert_eq!(w.foes[idx].hp, 0);
        w.awaken_vault();
        assert_eq!(w.foes[idx].hp, w.foes[idx].max_hp);
        let (danger, safe) = (
            Point::new(GUARDIAN.x + 57., GUARDIAN.z),
            Point::new(GUARDIAN.x + 61., GUARDIAN.z + 29.),
        );
        for (id, at) in [(lead, danger), (dodge, safe), (observer, danger)] {
            assert!(walkable(at));
            w.players.get_mut(&id).unwrap().hero.at = at;
        }
        w.foes[idx].strike = 0;
        w.input(
            observer,
            Input {
                actions: BLADE | ART,
                target: Some(idx),
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.foes[idx].hp, w.foes[idx].max_hp);
        assert!(w.foes[idx].telegraph.is_none());
        for id in [lead, dodge] {
            w.players.get_mut(&id).unwrap().hero.vault = Vault::Trial;
        }
        w.step();
        let m = w.foes[idx]
            .telegraph
            .expect("active trial triggers a windup");
        assert_eq!(m.kind, AttackKind::VaultCross);
        assert!(m.contains(danger) && !m.contains(safe));
        w.foes[idx].hp -= 5;
        w.awaken_vault();
        assert_eq!(w.foes[idx].hp, w.foes[idx].max_hp - 5);
        for _ in 0..m.ticks {
            w.step();
        }
        let h = |id| &w.players[&id].hero;
        assert_eq!(h(lead).max_hp - h(lead).hp, AttackKind::VaultCross.damage());
        assert_eq!(h(dodge).hp, h(dodge).max_hp);
        assert_eq!(h(observer).hp, h(observer).max_hp);
        w.start_warden_trial(lead);
        w.awaken_vault();
        assert_eq!(w.foes[idx].hp, 0);
    }

    #[test]
    fn credited_monsters_level_an_active_fox_without_another_warden_win() {
        let mut w = World::new();
        let hero = w.join("Aster", School::JadeBlade).unwrap();
        let bystander = w.join("Ellen", School::MistFan).unwrap();
        for id in [hero, bystander] {
            let player = &mut w.players.get_mut(&id).unwrap().hero;
            player.seal_unlocked = true;
            player.companion_active = true;
            player.fox_xp = Some(0);
        }
        for id in 0..5 {
            let home = w.foes[id].home;
            let at = Point::new(home.x, home.z + 25.);
            w.foes[id].at = home;
            w.foes[id].hp = 1;
            w.foes[id].strike = u8::MAX;
            w.players.get_mut(&hero).unwrap().hero.at = at;
            w.players.get_mut(&hero).unwrap().hero.cooldowns[0] = 0;
            w.players.get_mut(&bystander).unwrap().hero.at = at;
            w.input(
                hero,
                Input {
                    actions: BLADE,
                    target: Some(id),
                    ..Default::default()
                },
            );
            w.step();
            let h = &w.players[&hero].hero;
            assert_eq!(h.fox_experience(), ((id + 1) * 12) as u16);
            assert_eq!(
                h.companion_level(),
                if id == 0 {
                    1
                } else if id == 4 {
                    3
                } else {
                    2
                }
            );
            assert_eq!(h.warden_wins, 0);
            assert_eq!(w.players[&bystander].hero.fox_experience(), 0);
        }
        let save = w.progress(hero).unwrap();
        let mut there = World::new();
        let id = there.join("Aster", School::JadeBlade).unwrap();
        assert!(there.restore_progress(
            id,
            serde_json::from_str(&serde_json::to_string(&save).unwrap()).unwrap()
        ));
        let h = &there.players[&id].hero;
        assert_eq!(h.fox_progress(), Some((60, 90)));
        assert_eq!(h.companion_level(), 3);
        assert!(h.fox_xp_gain.is_none());
    }

    #[test]
    fn legacy_level_migrates_once_and_invalid_xp_cannot_be_restored() {
        let mut w = World::new();
        let id = w.join("Aster", School::JadeBlade).unwrap();
        let mut save = w.progress(id).unwrap();
        save.seal_unlocked = true;
        save.companion_active = true;
        save.warden_wins = 3;
        assert!(w.restore_progress(id, save));
        assert_eq!(w.players[&id].hero.fox_experience(), 22);
        w.players.get_mut(&id).unwrap().hero.warden_wins = 8;
        assert_eq!(w.players[&id].hero.companion_level(), 2);
        let mut forged = w.progress(id).unwrap();
        forged.fox_xp = Some(crate::companion::FOX_MAX_XP + 1);
        assert!(!w.restore_progress(id, forged));
        assert_eq!(w.players[&id].hero.companion_level(), 2);
    }

    #[test]
    fn active_fox_reaches_levels_four_and_120_on_full_raiders_and_resumes_from_disk_data() {
        use crate::companion::{FOX_MAX_LEVEL, FOX_RAIDER_XP, fox_level_xp};
        for level in [4, FOX_MAX_LEVEL] {
            let mut w = World::new();
            let id = w.join("Aster", School::JadeBlade).unwrap();
            let mut save = w.progress(id).unwrap();
            save.seal_unlocked = true;
            save.companion_active = true;
            save.fox_xp = Some(fox_level_xp(level) - u16::from(FOX_RAIDER_XP));
            assert!(w.restore_progress(id, save));
            let home = w.foes[0].home;
            w.players.get_mut(&id).unwrap().hero.at = Point::new(home.x, home.z + 30.);
            assert_eq!(w.foes[0].hp, w.foes[0].max_hp);
            assert_eq!(w.players[&id].hero.companion_level(), level - 1);
            for _ in 0..60 {
                w.input(
                    id,
                    Input {
                        actions: BLADE,
                        target: Some(0),
                        ..Default::default()
                    },
                );
                w.step();
                if w.foes[0].hp == 0 {
                    break;
                }
            }
            assert_eq!(w.foes[0].hp, 0);
            let h = &w.players[&id].hero;
            assert_eq!(h.companion_level(), level);
            assert_eq!(h.fox_experience(), fox_level_xp(level));
            assert!(h.fox_xp_gain.unwrap().leveled);
            let bytes = serde_json::to_vec(&w.progress(id).unwrap()).unwrap();
            let mut other = World::new();
            let new_id = other.join("Aster", School::JadeBlade).unwrap();
            assert!(other.restore_progress(new_id, serde_json::from_slice(&bytes).unwrap()));
            let h = &other.players[&new_id].hero;
            assert_eq!(h.companion_level(), level);
            assert_eq!(h.fox_experience(), fox_level_xp(level));
            assert!(h.fox_xp_gain.is_none() && h.fox_mark.is_none());
        }
    }

    #[test]
    fn resonance_is_earned_by_landing_a_marked_strike_not_by_the_pounce() {
        use crate::companion::{FOX_POUNCE_IMPACT, FOX_POUNCE_TICKS, fox_level_xp};
        for (level, bonus) in [(4, 0), (29, 0), (30, 4), (60, 6), (90, 8), (120, 10)] {
            let mut w = World::new();
            let id = w.join("Aster", School::JadeBlade).unwrap();
            w.start_warden_trial(id);
            let boss = w.foes.iter().position(|e| e.boss).unwrap();
            let h = &mut w.players.get_mut(&id).unwrap().hero;
            h.seal_unlocked = true;
            h.companion_active = true;
            h.fox_xp = Some(fox_level_xp(level));
            h.qi = 0;
            let strike = Input {
                actions: BLADE,
                target: Some(w.foes[boss].id),
                ..Default::default()
            };
            w.input(id, strike);
            w.step();
            let before = w.foes[boss].hp;
            for _ in 0..FOX_POUNCE_TICKS - FOX_POUNCE_IMPACT {
                w.step();
            }
            let h = &w.players[&id].hero;
            assert_eq!(h.fox_mark.unwrap().foe, w.foes[boss].id);
            let hp = w.foes[boss].hp;
            assert_eq!(before - hp, h.fox_bite_damage());
            let damage = h.strike_damage(2) + h.fox_mark_damage();
            let qi = h.qi + h.gear.strike_qi() + bonus;
            w.input(id, strike);
            w.step();
            let h = &w.players[&id].hero;
            assert_eq!(w.foes[boss].hp, hp - damage);
            assert_eq!(h.qi, qi);
            assert!(h.fox_mark.is_none());
        }
    }

    #[test]
    fn ember_mark_amplifies_exactly_one_matching_strike() {
        use crate::companion::{FOX_MARK_DAMAGE, FOX_POUNCE_IMPACT, FOX_POUNCE_TICKS};
        let mut w = World::new();
        let id = w.join("Aster", School::JadeBlade).unwrap();
        let a = w.foes[0].home;
        w.foes[0].strike = u8::MAX;
        w.foes[0].hp = 120;
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.seal_unlocked = true;
        h.companion_active = true;
        h.fox_xp = Some(22);
        h.at = Point::new(a.x, a.z + 35.);
        let strike = Input {
            actions: BLADE,
            target: Some(0),
            ..Default::default()
        };
        w.input(id, strike);
        w.step();
        for _ in 0..FOX_POUNCE_TICKS - FOX_POUNCE_IMPACT {
            w.step();
        }
        let (_, hp) = (w.players[&id].hero.fox_mark.unwrap(), w.foes[0].hp);
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        assert_eq!(h.apply_fox_mark(1), 0);
        assert!(h.fox_mark.is_some());
        let hit = h.strike_damage(2);
        w.input(id, strike);
        w.step();
        assert_eq!(w.foes[0].hp, hp - hit - FOX_MARK_DAMAGE);
        let h = &w.players[&id].hero;
        assert!(h.fox_mark.is_none());
        assert!(h.notice.contains("Ember Mark"));
    }

    #[test]
    fn fox_prefers_the_handlers_eligible_locked_foe_and_clears_a_dead_mark() {
        use crate::companion::FoxMark;
        let mut w = World::new();
        let user = w.join("Handler", School::JadeBlade).unwrap();
        let ally = w.join("Ally", School::JadeBlade).unwrap();
        let point = w.foes[0].home;
        for (foe, z) in w.foes.iter_mut().take(2).zip([34., 22.]) {
            foe.at = Point::new(point.x, point.z - z);
            foe.strike = u8::MAX;
            foe.contributors.insert(user);
        }
        let h = &mut w.players.get_mut(&user).unwrap().hero;
        h.at = point;
        h.seal_unlocked = true;
        h.companion_active = true;
        h.fox_xp = Some(22);

        w.input(
            user,
            Input {
                target: Some(0),
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.players[&user].hero.fox_move.unwrap().foe, Some(0));
        let h = &mut w.players.get_mut(&user).unwrap().hero;
        h.fox_mark = Some(FoxMark { foe: 0, ticks: 30 });
        w.foes[0].hp = 1;
        w.players.get_mut(&ally).unwrap().hero.at = point;
        w.input(
            ally,
            Input {
                actions: BLADE,
                target: Some(0),
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.foes[0].hp, 0);
        assert!(w.players[&user].hero.fox_mark.is_none());
    }

    #[test]
    fn entering_silk_clears_overworld_pet_actions_but_keeps_earned_xp_and_recovery() {
        use crate::companion::{FoxBeat, FoxMark, FoxMove};
        let mut w = World::new();
        let id = w.join("Handler", School::JadeBlade).unwrap();
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.seal_unlocked = true;
        h.companion_active = true;
        h.fox_xp = Some(54);
        h.fox_mark = Some(FoxMark { foe: 0, ticks: 20 });
        h.fox_move = Some(FoxBeat {
            kind: FoxMove::Pounce,
            at: h.at,
            foe: Some(0),
            ticks: 15,
        });
        h.fox_ward_ticks = 30;
        h.fox_ward_cooldown = 130;
        assert!(w.set_in_silk(id, true));
        assert!(w.set_in_silk(id, false));
        let h = &w.players[&id].hero;
        assert_eq!(h.companion_level(), 3);
        assert!(h.fox_mark.is_none() && h.fox_move.is_none());
        assert_eq!((h.fox_ward_ticks, h.fox_ward_cooldown), (0, 130));
    }

    #[test]
    fn pet_targeting_does_not_pull_an_unengaged_locked_foe() {
        let mut w = World::new();
        let id = w.join("Handler", School::JadeBlade).unwrap();
        let point = w.foes[0].home;
        for (foe, z) in w.foes.iter_mut().take(2).zip([34., 22.]) {
            foe.at = Point::new(point.x, point.z - z);
            foe.strike = u8::MAX;
        }
        w.foes[1].contributors.insert(id);
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.at = point;
        h.seal_unlocked = true;
        h.companion_active = true;
        w.input(
            id,
            Input {
                target: Some(0),
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.fox_move.unwrap().foe, Some(1));
    }

    #[test]
    fn ember_ward_unlocks_at_three_and_survives_a_normal_guard() {
        use crate::companion::{FOX_WARD_RECOVERY, FOX_WARD_TICKS, FoxMove};
        let mut w = World::new();
        let id = w.join("Aster", School::JadeBlade).unwrap();
        let a = w.foes[0].home;
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.seal_unlocked = true;
        h.companion_active = true;
        h.fox_xp = Some(22);
        h.at = Point::new(a.x, a.z + 30.);
        let cast = Input {
            companion: Some(CompanionCommand::Ward),
            ..Default::default()
        };
        w.input(id, cast);
        w.step();
        assert_eq!(w.players[&id].hero.fox_ward_ticks, 0);
        w.players.get_mut(&id).unwrap().hero.fox_xp = Some(54);
        w.input(id, cast);
        w.step();
        assert_eq!(w.players[&id].hero.fox_ward_ticks, FOX_WARD_TICKS);
        assert_eq!(w.players[&id].hero.fox_move.unwrap().kind, FoxMove::Ward);
        let start = w.players[&id].hero.hp;
        let swing = Telegraph {
            at: a,
            kind: AttackKind::CrescentSweep,
            radius: 66.,
            ticks: 1,
            initial: 20,
            direction: None,
        };
        w.foes[0].telegraph = Some(swing);
        w.input(
            id,
            Input {
                actions: GUARD,
                ..Default::default()
            },
        );
        w.step();
        assert!(w.players[&id].hero.fox_ward_ticks > 0);
        assert_eq!(w.players[&id].hero.hp, start);
        w.foes[0].telegraph = Some(swing);
        w.step();
        let h = &w.players[&id].hero;
        assert_eq!(h.hp, start - 9);
        assert_eq!(h.fox_ward_ticks, 0);
        assert!(h.fox_ward_cooldown >= FOX_WARD_RECOVERY - 2);
        assert!(h.notice.contains("Ember Ward blocked 15 damage"));
        w.foes[0].telegraph = Some(swing);
        w.step();
        assert_eq!(w.players[&id].hero.hp, start - 9 - 24);
    }

    #[test]
    fn fox_launches_only_after_a_real_player_strike_and_lands_once() {
        use crate::companion::{FOX_POUNCE_IMPACT, FOX_POUNCE_TICKS, FoxMove};
        let mut w = World::new();
        let id = w.join("Handler", School::JadeBlade).unwrap();
        assert!(w.start_fox_patrol_preview(id));
        assert!(w.progress(id).is_none());
        assert!(w.join("Guest", School::MistFan).is_none());
        let at = w.foes[0].at;
        w.foes[0].strike = u8::MAX;
        w.players.get_mut(&id).unwrap().hero.at = Point::new(at.x, at.z + 33.);
        w.step();
        assert!(w.players[&id].hero.fox_move.is_none());
        assert_eq!(w.foes[0].hp, 64);
        w.input(
            id,
            Input {
                actions: BLADE,
                target: Some(0),
                ..Input::default()
            },
        );
        w.step();
        let landed = w.foes[0].hp;
        let beat = w.players[&id].hero.fox_move.unwrap();
        assert_eq!(beat.kind, FoxMove::Pounce);
        assert_eq!(beat.foe, Some(0));
        assert_eq!(beat.ticks, FOX_POUNCE_TICKS);
        for _ in 1..(FOX_POUNCE_TICKS - FOX_POUNCE_IMPACT) {
            w.step();
            assert_eq!(w.foes[0].hp, landed);
        }
        w.step();
        assert_eq!(w.foes[0].hp, landed - 9);
        for _ in 0..7 {
            w.step();
        }
        assert_eq!(w.foes[0].hp, landed - 9);
    }

    #[test]
    fn wolf_walk_is_live_and_cannot_export_to_a_profile() {
        let mut world = World::new();
        let id = world.join("Walker", School::JadeBlade).unwrap();
        assert!(world.start_wolf_walk(id));
        assert!(world.progress(id).is_none());
        assert!(world.join("Guest", School::MistFan).is_none());
        let view = world.view(id);
        let hero = view.heroes.iter().find(|h| h.id == id).unwrap();
        assert_eq!(hero.at, SILVERPASS_LOOKOUT);
        assert_eq!(hero.companion_level(), 1);
        assert!(hero.companion_active);
        world.input(
            id,
            Input {
                x: -1,
                companion: Some(CompanionCommand::Toggle),
                ..Input::default()
            },
        );
        world.step();
        let new = world.view(id);
        let h = new.heroes.iter().find(|h| h.id == id).unwrap();
        assert!(h.at.x < SILVERPASS_LOOKOUT.x && !h.companion_active);
        assert!(world.progress(id).is_none());
    }

    #[test]
    fn fox_guard_blocks_part_of_one_real_monster_hit_and_then_cools_down() {
        use crate::companion::{FOX_GUARD_RECOVERY, FoxMove};
        let mut w = World::new();
        let id = w.join("Handler", School::JadeBlade).unwrap();
        assert!(w.start_fox_patrol_preview(id));
        let at = w.foes[0].at;
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.at = Point::new(at.x, at.z + 23.);
        let hp = h.hp;
        let swing = Telegraph {
            at,
            radius: 57.,
            ticks: 1,
            initial: 21,
            kind: AttackKind::RaiderSwing,
            direction: Some(Point::new(0., 1.)),
        };
        w.foes[0].telegraph = Some(swing);
        w.step();
        let h = &w.players[&id].hero;
        assert_eq!(h.hp, hp - 4);
        assert_eq!(h.fox_move.unwrap().kind, FoxMove::Guard);
        assert_eq!(h.fox_guard_cooldown, FOX_GUARD_RECOVERY);
        w.foes[0].telegraph = Some(swing);
        w.step();
        let h = &w.players[&id].hero;
        assert_eq!(h.hp, hp - 12);
        assert_eq!(h.fox_guard_cooldown, FOX_GUARD_RECOVERY - 1);
    }

    #[test]
    fn fox_rechecks_that_target_and_handler_are_still_close_on_impact() {
        use crate::companion::FOX_POUNCE_IMPACT;
        let mut w = World::new();
        let id = w.join("Handler", School::JadeBlade).unwrap();
        assert!(w.start_fox_patrol_preview(id));
        let at = w.foes[0].at;
        w.players.get_mut(&id).unwrap().hero.at = Point::new(at.x, at.z + 32.);
        w.foes[0].strike = u8::MAX;
        w.input(
            id,
            Input {
                actions: BLADE,
                target: Some(0),
                ..Input::default()
            },
        );
        w.step();
        let hp = w.foes[0].hp;
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        assert!(h.fox_move.is_some());
        h.at = Point::new(at.x, at.z + 125.);
        h.fox_move.as_mut().unwrap().ticks = FOX_POUNCE_IMPACT + 1;
        w.step();
        assert_eq!(w.foes[0].hp, hp);
    }

    #[test]
    fn auto_strike_has_no_chase_or_retarget_and_pauses_to_defend() {
        let mut w = World::new();
        let id = w.join("Auto", School::JadeBlade).unwrap();
        let home = w.foes[0].home;
        let hook = Point::new(home.x, home.z + 34.);
        w.players.get_mut(&id).unwrap().hero.at = hook;
        w.foes[0].hp = 64;
        w.foes[0].strike = u8::MAX;
        w.foes[1].at = Point::new(hook.x + 6., hook.z);
        w.foes[1].strike = u8::MAX;
        let other = w.foes[1].hp;
        w.input(
            id,
            Input {
                auto_target: Some(0),
                auto_engage: true,
                ..Default::default()
            },
        );
        w.step();
        assert!(w.foes[0].hp < 64);
        assert_eq!(w.foes[1].hp, other);
        assert_eq!(
            w.players[&id].hero.at, hook,
            "auto mode must not move the hero"
        );
        let hp = w.foes[0].hp;
        {
            let hero = &mut w.players.get_mut(&id).unwrap().hero;
            hero.cooldowns[0] = 0;
            hero.qi = 100;
        }
        w.input(
            id,
            Input {
                auto_target: Some(0),
                auto_engage: true,
                actions: GUARD,
                ..Default::default()
            },
        );
        w.step();
        w.step();
        assert_eq!(w.foes[0].hp, hp);
        assert!(w.players[&id].hero.guard_ticks > 0);
        w.input(id, Input::default());
        for _ in 0..10 {
            w.step();
        }
        assert_eq!(w.foes[0].hp, hp, "clearing intent must stop repetition");
        let p = w.players.get_mut(&id).unwrap();
        p.hero.at = Point::new(home.x, home.z + 210.);
        let prior = p.hero.at;
        w.input(
            id,
            Input {
                auto_target: Some(0),
                auto_engage: true,
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.at, prior);
        assert!(
            w.foes[0].hp >= hp,
            "retreat may reset the foe but cannot damage it"
        );
    }

    #[test]
    fn auto_mode_acquires_and_walks_into_reach_without_a_manual_target() {
        let mut w = World::new();
        let id = w.join("Scout", School::JadeBlade).unwrap();
        let home = w.foes[0].home;
        let start = Point::new(home.x, home.z + 114.);
        w.players.get_mut(&id).unwrap().hero.at = start;
        w.foes[0].strike = u8::MAX;
        let before = w.foes[0].hp;
        for _ in 0..28 {
            w.input(
                id,
                Input {
                    auto_engage: true,
                    ..Default::default()
                },
            );
            w.step();
            if w.foes[0].hp < before {
                break;
            }
        }
        let hero = &w.players[&id].hero;
        assert!(
            hero.at.distance(start) > 12.,
            "first contact used real movement"
        );
        assert!(
            w.foes[0].hp < before,
            "started a fight without manual strike input"
        );
        assert_eq!(hero.auto_focus, Some(0));
        let frozen = hero.at;
        w.input(id, Input::default());
        w.step();
        assert_eq!(w.players[&id].hero.at, frozen);
        assert!(w.players[&id].hero.auto_focus.is_none());
    }

    #[test]
    fn real_foe_defeat_drops_once_privately_and_the_bag_round_trips() {
        use crate::loot::LootKind;
        let mut w = World::new();
        let killer = w.join("Killer", School::JadeBlade).unwrap();
        let watcher = w.join("Watcher", School::MistFan).unwrap();
        let foot = Point::new(w.foes[0].at.x, w.foes[0].at.z + 28.);
        w.players.get_mut(&killer).unwrap().hero.at = foot;
        w.players.get_mut(&watcher).unwrap().hero.at = foot;
        w.foes[0].hp = 1;
        w.input(
            killer,
            Input {
                auto_target: Some(0),
                auto_engage: true,
                ..Default::default()
            },
        );
        w.step();
        let saved = w.progress(killer).unwrap();
        assert_eq!(saved.loot.count(LootKind::ReedSalve), 1);
        assert!(saved.xp > 0);
        assert!(w.progress(watcher).unwrap().loot.is_empty());
        let lookout = w.view(watcher);
        let public = lookout.heroes.iter().find(|h| h.id == killer).unwrap();
        assert!(public.loot.is_empty() && public.loot_gain.is_none());
        for _ in 0..12 {
            w.step();
        }
        assert_eq!(w.players[&killer].hero.loot.count(LootKind::ReedSalve), 1);
        let mut next = World::new();
        let id = next.join("Killer", School::JadeBlade).unwrap();
        let encoded = serde_json::to_string(&saved).unwrap();
        assert!(next.restore_progress(id, serde_json::from_str(&encoded).unwrap()));
        assert_eq!(next.players[&id].hero.loot.count(LootKind::ReedSalve), 1);
        let bad = encoded.replace(r#""loot":[0,1,0,0,0,0]"#, r#""loot":[0,100,0,0,0,0]"#);
        assert_ne!(encoded, bad);
        assert!(!next.restore_progress(id, serde_json::from_str(&bad).unwrap()));
        assert_eq!(next.players[&id].hero.loot.count(LootKind::ReedSalve), 1);
    }

    #[test]
    fn salve_is_consumed_exactly_once_and_sales_require_wen_and_safety() {
        use crate::loot::{LootAction, LootKind, SALVE_COOLDOWN};
        let mut w = World::new();
        let id = w.join("Buyer", School::StoneStaff).unwrap();
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.add_loot(LootKind::ReedSalve);
        h.add_loot(LootKind::ReedSalve);
        h.add_loot(LootKind::RaiderIron);
        h.hp -= 40;
        let hp = h.hp;
        for _ in 0..2 {
            w.input(
                id,
                Input {
                    loot: Some(LootAction::UseSalve),
                    ..Default::default()
                },
            );
        }
        w.step();
        let h = &w.players[&id].hero;
        assert_eq!(h.hp, hp + 32);
        assert_eq!(h.loot.count(LootKind::ReedSalve), 1);
        assert_eq!(h.loot_cooldown, SALVE_COOLDOWN);
        w.input(
            id,
            Input {
                loot: Some(LootAction::UseSalve),
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.loot.count(LootKind::ReedSalve), 1);
        let sale = Input {
            loot: Some(LootAction::Sell(LootKind::RaiderIron)),
            ..Default::default()
        };
        w.input(id, sale);
        w.step();
        assert_eq!(w.players[&id].hero.loot.count(LootKind::RaiderIron), 1);
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.at = TRADER;
        h.threatened = true;
        let purse = h.coins;
        w.input(id, sale);
        w.step();
        assert_eq!(w.players[&id].hero.coins, purse);
        w.input(id, sale);
        w.step();
        let h = &w.players[&id].hero;
        assert_eq!(h.coins, purse + LootKind::RaiderIron.silver_value());
        assert_eq!(h.loot.count(LootKind::RaiderIron), 0);
        w.input(id, sale);
        w.step();
        assert_eq!(
            w.players[&id].hero.coins,
            purse + LootKind::RaiderIron.silver_value()
        );
    }

    #[test]
    fn vault_guard_opens_armor_for_all_schools_without_stack_or_permanent_bonus() {
        use crate::vault::{GUARDIAN, OPENING_TICKS, Vault};
        for school in School::ALL {
            let mut w = World::new();
            let id = w.join("Hunter", school).unwrap();
            let p = w.players.get_mut(&id).unwrap();
            p.hero.vault = Vault::Trial;
            p.hero.at = Point::new(GUARDIAN.x, GUARDIAN.z + 35.);
            let hp = p.hero.hp;
            let idx = w.foes.iter().position(|f| f.vault).unwrap();
            w.awaken_vault();
            w.foes[idx].telegraph = Some(Telegraph {
                kind: AttackKind::VaultSweep,
                at: GUARDIAN,
                radius: 108.,
                ticks: 2,
                initial: 22,
                direction: Some(Point::new(0., 1.)),
            });
            assert_eq!(w.players[&id].hero.parry_window_ticks(), 3);
            w.input(
                id,
                Input {
                    actions: GUARD,
                    ..Input::default()
                },
            );
            w.step();
            w.step();
            assert_eq!(w.players[&id].hero.hp, hp);
            assert_eq!(w.foes[idx].vault_opening_ticks(), OPENING_TICKS);
            let start = w.foes[idx].hp;
            w.input(
                id,
                Input {
                    actions: BLADE,
                    target: Some(idx),
                    ..Input::default()
                },
            );
            w.step();
            let raw = w.players[&id].hero.strike_damage(1);
            assert_eq!(
                start - w.foes[idx].hp,
                raw + raw * crate::vault::OPENING_BONUS / 100
            );
            assert!(w.foes[idx].telegraph.is_none());
            for _ in 1..OPENING_TICKS {
                w.step();
            }
            assert_eq!(w.foes[idx].vault_opening_ticks(), 0);
            let start = w.foes[idx].hp;
            w.input(
                id,
                Input {
                    actions: BLADE,
                    target: Some(idx),
                    ..Input::default()
                },
            );
            w.step();
            assert_eq!(start - w.foes[idx].hp, raw);
        }
    }

    #[test]
    fn vault_rehearsal_never_exports_progress_and_knockout_resets_to_the_lever() {
        let mut w = World::new();
        let id = w.join("Hunter", School::JadeBlade).unwrap();
        let old = w.progress(id).unwrap();
        w.start_vault_preview(id);
        assert!(w.progress(id).is_none());
        assert!(!w.restore_progress(id, old));
        assert!(w.join("Bystander", School::MistFan).is_none());
        let p = w.players.get_mut(&id).unwrap();
        p.hero.vault = Vault::Trial;
        p.hero.hp = 1;
        p.hero.at = Point::new(vault::GUARDIAN.x, vault::GUARDIAN.z + 22.);
        w.awaken_vault();
        let idx = w.foes.iter().position(|f| f.vault).unwrap();
        w.foes[idx].telegraph = Some(Telegraph {
            kind: AttackKind::VaultCross,
            at: vault::GUARDIAN,
            radius: 104.,
            ticks: 1,
            initial: 24,
            direction: Some(Point::new(0., 1.)),
        });
        w.step();
        let h = &w.players[&id].hero;
        assert_eq!(h.at, vault::ENTRY);
        assert_eq!(h.vault, Vault::Ward);
        assert_eq!(h.hp, h.max_hp);
        assert_eq!(w.foes[idx].hp, 0);
        w.awaken_vault();
        assert_eq!(w.foes[idx].hp, w.foes[idx].max_hp);
    }

    #[test]
    fn vault_campaign_clear_unlocks_equippable_ward_once_and_round_trips() {
        let mut w = World::new();
        let id = w.join("Hunter", School::JadeBlade).unwrap();
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.at = vault::KEEPER;
        h.quest = Quest::Complete;
        h.expedition = Expedition::Complete;
        w.input(
            id,
            Input {
                actions: TALK,
                ..Input::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.vault, Vault::Ward);
        w.players.get_mut(&id).unwrap().hero.at = vault::LEVER;
        w.input(
            id,
            Input {
                actions: TALK,
                ..Input::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.vault, Vault::Trial);
        let idx = w.foes.iter().position(|f| f.vault).unwrap();
        w.foes[idx].hp = 1;
        w.players.get_mut(&id).unwrap().hero.at =
            Point::new(vault::GUARDIAN.x, vault::GUARDIAN.z + 28.);
        w.input(
            id,
            Input {
                actions: BLADE,
                target: Some(idx),
                ..Input::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.vault, Vault::Claim);
        w.players.get_mut(&id).unwrap().hero.at = vault::KEEPER;
        for _ in 0..2 {
            w.input(
                id,
                Input {
                    actions: TALK,
                    ..Input::default()
                },
            );
            w.step();
        }
        assert_eq!(w.players[&id].hero.vault, Vault::Complete);
        assert_eq!(w.players[&id].hero.coins, 45);
        w.input(
            id,
            Input {
                actions: WARD_PENDANT,
                ..Input::default()
            },
        );
        w.step();
        let earned = w.progress(id).unwrap();
        assert!(earned.ward_pendant);
        let id2 = w.join("Returner", School::JadeBlade).unwrap();
        assert!(w.restore_progress(id2, earned));
        assert!(w.players[&id2].hero.ward_pendant);
    }

    #[test]
    fn mastery_requires_earned_seal_level_two_and_safe_training() {
        let mut w = World::new();
        let id = w.join("Mastery", School::JadeBlade).unwrap();
        w.players.get_mut(&id).unwrap().hero.at = ELDER;
        choose(&mut w, id, Mastery::Precision);
        assert_eq!(w.players[&id].hero.mastery, None);
        {
            let h = &mut w.players.get_mut(&id).unwrap().hero;
            h.level = 2;
            h.seal_unlocked = true;
            h.threatened = true;
        }
        choose(&mut w, id, Mastery::Precision);
        assert_eq!(w.players[&id].hero.mastery, None);
        w.foes[0].at = Point::new(ELDER.x + 1., ELDER.z);
        w.foes[0].home = w.foes[0].at;
        choose(&mut w, id, Mastery::Precision);
        assert_eq!(w.players[&id].hero.mastery, None);
        assert!(w.players[&id].hero.notice.contains("Leave combat"));
        w.foes[0].hp = 0;
        w.foes[0].respawn = u16::MAX;
        w.players.get_mut(&id).unwrap().hero.at = SPAWN;
        choose(&mut w, id, Mastery::Precision);
        assert_eq!(w.players[&id].hero.mastery, None);
        assert!(w.players[&id].hero.notice.contains("Return to Elder"));
        w.players.get_mut(&id).unwrap().hero.at = ELDER;
        choose(&mut w, id, Mastery::Precision);
        assert_eq!(w.players[&id].hero.mastery, Some(Mastery::Precision));
        choose(&mut w, id, Mastery::Flow);
        assert_eq!(w.players[&id].hero.mastery, Some(Mastery::Flow));
        assert!(
            !w.players[&id].hero.seal_equipped,
            "earning the seal is sufficient"
        );
    }

    fn mastery_sparring(school: School, m: Option<Mastery>) -> (World, u64) {
        let mut w = World::new();
        let id = w.join("Sparring", school).unwrap();
        w.foes.truncate(1);
        w.foes[0].max_hp = 200;
        w.foes[0].hp = 200;
        w.foes[0].strike = u8::MAX;
        let p = w.players.get_mut(&id).unwrap();
        p.hero.at = w.foes[0].at;
        p.hero.mastery = m;
        p.hero.seal_unlocked = true;
        p.hero.level = 2;
        (w, id)
    }

    #[test]
    fn precision_modifies_jade_finishers_mist_arts_and_stone_parries() {
        for (m, bonus) in [(None, 0), (Some(Mastery::Precision), 8)] {
            let (mut w, id) = mastery_sparring(School::JadeBlade, m);
            let p = w.players.get_mut(&id).unwrap();
            p.hero.combo = 2;
            p.combo_ticks = 5;
            w.input(
                id,
                Input {
                    actions: BLADE,
                    ..Input::default()
                },
            );
            w.step();
            assert_eq!(w.foes[0].last_hit, 35 + bonus);
        }
        for (m, bonus) in [(None, 0), (Some(Mastery::Precision), 7)] {
            let (mut w, id) = mastery_sparring(School::MistFan, m);
            w.input(
                id,
                Input {
                    actions: ART,
                    ..Input::default()
                },
            );
            w.step();
            assert_eq!(w.foes[0].last_hit, 59 + bonus);
        }
        for (m, loss, qi) in [(None, 10, 88), (Some(Mastery::Precision), 0, 100)] {
            let (mut w, id) = mastery_sparring(School::StoneStaff, m);
            guard_impact(&mut w, 4);
            w.input(
                id,
                Input {
                    actions: GUARD,
                    ..Input::default()
                },
            );
            for _ in 0..4 {
                w.step();
            }
            let h = &w.players[&id].hero;
            assert_eq!(h.max_hp - h.hp, loss);
            assert_eq!(h.qi, qi);
        }
    }

    #[test]
    fn flow_changes_real_cost_cooldown_and_iron_bell_protection() {
        for (school, cost, cooldown, guard) in [
            (School::JadeBlade, 19, 60, 0),
            (School::MistFan, 17, 72, 0),
            (School::StoneStaff, 19, 72, 36),
        ] {
            let (mut w, id) = mastery_sparring(school, Some(Mastery::Flow));
            w.players.get_mut(&id).unwrap().hero.qi = cost;
            w.input(
                id,
                Input {
                    actions: ART,
                    ..Input::default()
                },
            );
            w.step();
            let p = &w.players[&id];
            assert_eq!(p.hero.art_cost(), cost);
            assert_eq!(p.hero.cooldowns[1], cooldown);
            assert_eq!(p.hero.qi, 0);
            assert_eq!(p.guard, guard);
        }
    }

    #[test]
    fn older_save_defaults_to_no_mastery_and_earned_mastery_roundtrips() {
        let mut old = World::new();
        let id = old.join("Mastery Save", School::MistFan).unwrap();
        let base = old.progress(id).unwrap();
        let raw = serde_json::to_value(base.clone()).unwrap();
        assert!(raw.get("mastery").is_none());
        assert_eq!(serde_json::from_value::<Progress>(raw).unwrap(), base);
        let mut earned = base;
        earned.level = 2;
        earned.seal_unlocked = true;
        earned.mastery = Some(Mastery::Flow);
        let saved = serde_json::to_string(&earned).unwrap();
        assert!(old.restore_progress(id, serde_json::from_str(&saved).unwrap()));
        earned.fox_xp = Some(0); // this seal-bearing legacy profile is migrated once
        assert_eq!(old.progress(id), Some(earned.clone()));
        earned.seal_unlocked = false;
        assert!(!old.restore_progress(id, earned));
        let h = old.view(id).heroes.pop().unwrap();
        assert_eq!(h.mastery, Some(Mastery::Flow));
        assert_eq!(h.art_cost(), 17);
    }

    #[test]
    fn sentinel_sleeps_until_requested_and_stays_out_of_warden_practice() {
        let mut w = World::new();
        let id = w.join("Expedition", School::JadeBlade).unwrap();
        for _ in 0..4 {
            w.step();
        }
        let idx = w.foes.iter().position(|f| f.expedition).unwrap();
        assert!(w.foes.iter().any(|f| f.boss));
        assert_eq!(w.foes[idx].hp, 0);
        assert_eq!(w.foes[idx].home, expedition::SENTINEL);
        w.awaken_expedition();
        assert_eq!(w.foes[idx].hp, w.foes[idx].max_hp);
        w.foes[idx].hp -= 20;
        w.awaken_expedition();
        assert_eq!(w.foes[idx].hp, w.foes[idx].max_hp - 20);
        w.start_warden_trial(id);
        w.awaken_expedition();
        w.step();
        assert_eq!(w.foes[idx].hp, 0);
        assert!(w.foes.iter().any(|f| f.boss && f.hp > 0));
    }

    #[test]
    fn sentinel_targets_expedition_members_and_its_fixed_lane_can_be_sidestepped() {
        let mut w = World::new();
        let inside = w.join("Inside", School::JadeBlade).unwrap();
        let outside = w.join("Outside", School::JadeBlade).unwrap();
        let origin = expedition::SENTINEL;
        let in_lane = Point::new(origin.x + 70., origin.z);
        let sidestep = Point::new(origin.x + 85., origin.z + 36.);
        w.players.get_mut(&inside).unwrap().hero.at = in_lane;
        w.players.get_mut(&outside).unwrap().hero.at = sidestep;
        w.awaken_expedition();
        let idx = w.foes.iter().position(|f| f.expedition).unwrap();
        w.foes[idx].strike = 0;
        w.step();
        assert!(
            w.foes[idx].telegraph.is_none(),
            "untagged visitors do not pull the Sentinel"
        );
        for id in [inside, outside] {
            w.players.get_mut(&id).unwrap().hero.expedition = Expedition::Hunt;
        }
        w.step();
        let wind = w.foes[idx].telegraph.unwrap();
        assert_eq!(wind.kind, AttackKind::WindglassGust);
        assert!(wind.contains(in_lane));
        assert!(origin.distance(sidestep) < wind.radius && !wind.contains(sidestep));
        assert!(!wind.contains(Point::new(origin.x - 1., origin.z)));
        let in_hp = w.players[&inside].hero.hp;
        let out_hp = w.players[&outside].hero.hp;
        for _ in 0..wind.ticks - 1 {
            w.step();
        }
        assert_eq!(w.players[&inside].hero.hp, in_hp);
        w.step();
        assert_eq!(
            w.players[&inside].hero.hp,
            in_hp - AttackKind::WindglassGust.damage()
        );
        assert_eq!(w.players[&outside].hero.hp, out_hp);
    }

    fn sparring_fixture() -> (World, u64) {
        let mut w = World::new();
        let id = w.join("Sparring", School::JadeBlade).unwrap();
        w.foes.truncate(1);
        w.foes[0].max_hp = 200;
        w.foes[0].hp = 200;
        w.foes[0].strike = u8::MAX;
        w.players.get_mut(&id).unwrap().hero.at = w.foes[0].at;
        (w, id)
    }

    #[test]
    fn basic_chain_uses_three_distinct_damage_steps_then_restarts() {
        let (mut w, id) = sparring_fixture();
        for (step, damage) in [(1, 23), (2, 26), (3, 31), (1, 23)] {
            let before = w.foes[0].hp;
            w.input(
                id,
                Input {
                    actions: BLADE,
                    target: Some(0),
                    ..Input::default()
                },
            );
            w.step();
            assert_eq!(w.players[&id].hero.combo, step);
            assert_eq!(before - w.foes[0].hp, damage);
            for _ in 0..7 {
                w.step();
            }
        }
        for _ in 0..COMBO_WINDOW {
            w.step();
        }
        assert_eq!(w.players[&id].hero.combo, 0);
    }

    #[test]
    fn missed_strike_breaks_chain() {
        let (mut w, id) = sparring_fixture();
        w.input(
            id,
            Input {
                actions: BLADE,
                ..Input::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.combo, 1);
        for _ in 0..7 {
            w.step();
        }
        w.players.get_mut(&id).unwrap().hero.at = SPAWN;
        w.input(
            id,
            Input {
                actions: BLADE,
                ..Input::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.combo, 0);
    }

    fn guard_impact(w: &mut World, ticks: u8) {
        w.foes[0].telegraph = Some(Telegraph {
            at: w.foes[0].at,
            radius: 40.,
            kind: AttackKind::CrescentSweep,
            ticks,
            initial: ticks,
            direction: None,
        });
    }

    #[test]
    fn precise_guard_parries_once_and_enforces_qi_and_cooldown() {
        let (mut w, id) = sparring_fixture();
        guard_impact(&mut w, 1);
        w.input(
            id,
            Input {
                actions: GUARD | BLADE,
                ..Input::default()
            },
        );
        w.step();
        let h = &w.players[&id].hero;
        assert_eq!(h.hp, h.max_hp);
        assert_eq!(h.effect, Some(Effect::Parry));
        assert_eq!(h.guard_ticks, 0);
        assert_eq!(h.guard_cooldown, GUARD_COOLDOWN);
        assert_eq!(h.qi, 100 - GUARD_COST + 8);
        assert_eq!(w.foes[0].hp, 200, "guard must not queue a free attack");
        guard_impact(&mut w, 1);
        w.input(
            id,
            Input {
                actions: GUARD,
                ..Input::default()
            },
        );
        w.step();
        let h = &w.players[&id].hero;
        assert_eq!(h.max_hp - h.hp, 24);
        assert_eq!(h.guard_cooldown, GUARD_COOLDOWN - 1);
        let (mut w, id) = sparring_fixture();
        w.players.get_mut(&id).unwrap().hero.qi = GUARD_COST - 1;
        w.input(
            id,
            Input {
                actions: GUARD,
                ..Input::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.guard_ticks, 0);
        assert_eq!(w.players[&id].hero.guard_cooldown, 0);
    }

    #[test]
    fn late_guard_reduces_but_does_not_cancel_damage() {
        let (mut w, id) = sparring_fixture();
        guard_impact(&mut w, 4);
        w.input(
            id,
            Input {
                actions: GUARD,
                ..Input::default()
            },
        );
        for _ in 0..4 {
            w.step();
        }
        let h = &w.players[&id].hero;
        assert_eq!(h.max_hp - h.hp, 10);
        assert_eq!(h.effect, Some(Effect::Guard));
        assert_eq!(h.guard_ticks, 0);
        assert_eq!(h.qi, 100 - GUARD_COST);
    }

    #[test]
    fn attacks_respect_gate_cover_but_cross_the_open_arch() {
        for (z, should_hit) in [(GATE_Z + 58., false), (GATE_Z, true)] {
            let mut w = World::new();
            let id = w.join("Traveler", School::MistFan).unwrap();
            let source = Point::new(GATE_X - 34., z);
            let target = Point::new(GATE_X + 34., z);
            assert!(walkable(source) && walkable(target));
            w.players.get_mut(&id).unwrap().hero.at = source;
            w.foes[0].at = target;
            w.foes[0].home = target;
            w.input(
                id,
                Input {
                    actions: BLADE | ART,
                    target: Some(0),
                    ..Default::default()
                },
            );
            w.step();
            assert_eq!(w.foes[0].hp < w.foes[0].max_hp, should_hit);
        }
    }

    #[test]
    fn enemy_movement_cannot_enter_a_wall_and_can_slide_along_it() {
        let mut p = Point::new(GATE_X - 33., GATE_Z + 70.);
        let destination = Point::new(GATE_X + 45., GATE_Z + 110.);
        for _ in 0..10 {
            move_foe_toward(&mut p, destination, 5.2);
            assert!(walkable(p));
            assert!(p.x <= GATE_X - 28.);
        }
        assert!(p.z > GATE_Z + 80.);
    }

    #[test]
    fn an_enemy_impact_does_not_damage_through_cover() {
        let mut w = World::new();
        let victim = w.join("Traveler", School::MistFan).unwrap();
        let bait = w.join("Friend", School::MistFan).unwrap();
        // An uncovered aggro target keeps the synthetic swing active while
        // a different player is inside its radius but behind the wall.
        let center = Point::new(GATE_X + 29., GATE_Z + 58.);
        let covered = Point::new(GATE_X - 29., GATE_Z + 58.);
        w.players.get_mut(&victim).unwrap().hero.at = covered;
        let boss = w.foes.len() - 1;
        w.foes[boss].home = Point::new(RIVER_RIGHT + 25., GATE_Z + 58.);
        w.players.get_mut(&bait).unwrap().hero.at = w.foes[boss].home;
        w.foes[boss].telegraph = Some(Telegraph {
            at: center,
            kind: AttackKind::CrescentSweep,
            radius: 66.,
            ticks: 1,
            initial: 18,
            direction: None,
        });
        assert!(covered.distance(center) < 66.);
        let hp = w.players[&victim].hero.hp;
        w.step();
        assert!(w.foes[boss].telegraph.is_none(), "impact must resolve");
        assert_eq!(w.players[&victim].hero.hp, hp);
    }

    #[test]
    fn boss_telegraphs_before_impact_and_ground_dodge_changes_outcome() {
        let mut w = World::new();
        let id = w.join("Stone", School::StoneStaff).unwrap();
        w.start_warden_trial(id);
        w.step();
        let b = w.foes.len() - 1;
        let warning = w.foes[b].telegraph.unwrap();
        assert_eq!(warning.kind, AttackKind::CrescentSweep);
        assert!((warning.initial as f32 * TICK - 0.9).abs() < 0.001);
        let hp = w.players[&id].hero.hp;
        for _ in 1..warning.initial {
            w.step();
            assert_eq!(w.players[&id].hero.hp, hp, "no damage before the countdown");
        }
        w.step();
        assert_eq!(w.players[&id].hero.hp, hp - 24);
        w.foes[b].hp = w.foes[b].max_hp / 2;
        w.foes[b].strike = 0;
        w.foes[b].sequence = 0;
        w.step();
        let warning = w.foes[b].telegraph.unwrap();
        assert_eq!(warning.kind, AttackKind::IronQuake);
        let hp = w.players[&id].hero.hp;
        w.input(
            id,
            Input {
                x: -1,
                actions: DASH,
                ..Default::default()
            },
        );
        w.step();
        assert!(w.players[&id].hero.at.distance(warning.at) > warning.radius);
        for _ in 1..warning.initial {
            w.step();
        }
        assert_eq!(
            w.players[&id].hero.hp, hp,
            "dodging outside the marked ground radius avoided the quake"
        );
    }

    #[test]
    fn seal_bonus_and_solo_progress_survive_a_fresh_world() {
        let mut w = World::new();
        let id = w.join("Jade", School::JadeBlade).unwrap();
        w.start_warden_trial(id);
        credit(&mut w.players.get_mut(&id).unwrap().hero, true, None);
        w.input(
            id,
            Input {
                actions: EQUIP_SEAL,
                ..Default::default()
            },
        );
        w.step();
        let progress = w.progress(id).unwrap();
        assert!(progress.seal_unlocked && progress.seal_equipped);
        assert_eq!(progress.warden_wins, 1);
        let mut after = World::new();
        let id2 = after.join("Jade", School::JadeBlade).unwrap();
        assert!(after.restore_progress(id2, progress.clone()));
        assert_eq!(after.progress(id2), Some(progress.clone()));
        assert_eq!(after.players[&id2].hero.at, SPAWN);
        assert_eq!(after.players[&id2].hero.seal_bonus(), 8);
        assert!(!after.restore_progress(
            id2,
            Progress {
                schema: 99,
                ..progress
            }
        ));
    }

    #[test]
    fn windglass_arcades_keep_the_authoritative_quest_path_and_duel_open() {
        for (x0, z0, x1, z1, _) in expedition::ARCADES {
            assert!(!walkable(Point::new((x0 + x1) * 0.5, (z0 + z1) * 0.5)));
        }
        for (start, end) in [
            (expedition::ENTRY, expedition::KEEPER),
            (expedition::KEEPER, expedition::SENTINEL),
            (expedition::SENTINEL, expedition::BEACON),
        ] {
            assert!(crate::navigation::plan(start, end).is_some());
        }
        let mut w = World::new();
        let id = w.join("Test", School::StoneStaff).unwrap();
        w.start_windglass_duel(id);
        let before = w.view(id);
        assert_eq!(before.heroes[0].expedition, Expedition::Hunt);
        assert_eq!(before.heroes[0].at, expedition::DUEL_ENTRY);
        assert_eq!(before.foes.iter().filter(|f| f.hp > 0).count(), 1);
        for _ in 0..18 {
            w.step();
        }
        let view = w.view(id);
        let f = view.foes.iter().find(|f| f.expedition).unwrap();
        assert!(
            f.telegraph
                .is_some_and(|w| w.kind == AttackKind::WindglassGust)
        );
    }

    #[test]
    fn all_three_schools_can_win_the_authored_duel_using_attacks_and_dodges() {
        for school in School::ALL {
            let mut w = World::new();
            let id = w.join("Tester", school).unwrap();
            w.start_warden_trial(id);
            let b = w.foes.len() - 1;
            let mut dodges = 0;
            for _ in 0..1200 {
                let e = &w.foes[b];
                let h = &w.players[&id].hero;
                if h.warden_wins > 0 {
                    break;
                }
                assert!(
                    h.at.distance(CAMP) < 355.,
                    "{} died or left the duel",
                    school.name()
                );
                let mut input = Input {
                    actions: BLADE | ART,
                    target: Some(b),
                    ..Default::default()
                };
                if h.hp < h.max_hp / 2 && h.tonics > 0 {
                    input.actions |= TONIC;
                }
                if let Some(mark) = e.telegraph
                    && mark.ticks <= 5
                    && h.at.distance(mark.at) < mark.radius
                {
                    let dx = h.at.x - mark.at.x;
                    let dz = h.at.z - mark.at.z;
                    if dx.abs() + dz.abs() < 0.1 {
                        input.z = 1;
                    } else if dx.abs() >= dz.abs() {
                        input.x = if dx > 0. { 1 } else { -1 };
                    } else {
                        input.z = if dz > 0. { 1 } else { -1 };
                    }
                    if h.cooldowns[2] == 0 && h.qi >= 10 {
                        input.actions |= DASH;
                        dodges += 1;
                    }
                } else if e.telegraph.is_none() && h.at.distance(e.at) > school.reach() - 5. {
                    let dx = e.at.x - h.at.x;
                    let dz = e.at.z - h.at.z;
                    let d = dx.hypot(dz);
                    input.x = (dx / d).round() as i8;
                    input.z = (dz / d).round() as i8;
                }
                w.input(id, input);
                w.step();
            }
            let h = &w.players[&id].hero;
            assert!(
                h.warden_wins > 0 && h.seal_unlocked && h.quest == Quest::Claim,
                "{} did not finish the scripted encounter, remaining boss HP {}, dodges {} / remaining hero HP {}",
                school.name(),
                w.foes[b].hp,
                dodges,
                h.hp
            );
        }
    }

    #[test]
    fn movement_blockers_and_bridge_bounds() {
        assert!(walkable(SPAWN));
        assert!(walkable(ELDER));
        assert!(!walkable(Point::new(CHAPTER_LAMP.x, CHAPTER_LAMP.z - 5.5)));
        assert!(walkable(Point::new(CHAPTER_LAMP.x + 10., CHAPTER_LAMP.z)));
        assert!(walkable(TRADER));
        assert!(walkable(GATE_WALKUP));
        assert!(walkable(MARKET_WALKUP));
        for c in MARKET_COUNTERS {
            assert!(!walkable(Point::new(c.x, c.z)));
        }
        for x in (200..=1020).step_by(10) {
            assert!(walkable(Point::new(x as f32, BRIDGE_Z)));
        }
        assert!(!walkable(Point::new(880., 400.)));
        assert!(walkable(Point::new(880., BRIDGE_Z)));
        assert!(!walkable(Point::new(480., 555.)));
        assert!(!walkable(Point::new(-2., 800.)));
        let mut w = World::new();
        let id = w.join("Traveler", School::JadeBlade).unwrap();
        w.input(
            id,
            Input {
                x: 127,
                z: 127,
                ..Input::default()
            },
        );
        w.step();
        let h = &w.players[&id].hero;
        assert!((h.at.distance(SPAWN) - 155. * TICK).abs() < 0.01);
        for _ in 0..10 {
            w.step();
        }
        let stopped = w.players[&id].hero.at;
        for _ in 0..10 {
            w.step();
        }
        assert_eq!(w.players[&id].hero.at, stopped);
    }

    #[test]
    fn chapter_patrol_goals_survive_reload_and_reject_duplicate_or_unrelated_targets() {
        let mut w = World::new();
        let id = w.join("Checkpoint", School::JadeBlade).unwrap();
        w.start_adventure(id);
        w.input(
            id,
            Input {
                actions: TALK,
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.patrol_remaining().count(), 3);

        // Award the second named captain first. A respawn and another
        // far-camp raider of the same role can each earn ordinary combat
        // rewards, but must not advance the chapter.
        let hero = &mut w.players.get_mut(&id).unwrap().hero;
        credit(hero, false, Some(1));
        credit(hero, false, Some(1));
        credit(hero, false, Some(4));
        assert_eq!(hero.quest, Quest::Hunt(1));
        assert_eq!(hero.patrol_marks, Some(2));
        assert_eq!(
            hero.patrol_remaining().collect::<Vec<_>>(),
            [RaiderRole::Cutter, RaiderRole::Sapper]
        );
        let saved = w.progress(id).unwrap();
        let bytes = serde_json::to_vec(&saved).unwrap();
        let mut next = World::new();
        let new_id = next.join("Checkpoint", School::JadeBlade).unwrap();
        assert!(next.restore_progress(new_id, serde_json::from_slice(&bytes).unwrap()));
        let mut corrupt = saved.clone();
        corrupt.patrol_marks = Some(7);
        assert!(!next.restore_progress(new_id, corrupt));
        let hero = &mut next.players.get_mut(&new_id).unwrap().hero;
        credit(hero, false, Some(0));
        assert_eq!(hero.quest, Quest::Hunt(2));
        credit(hero, false, Some(2));
        assert_eq!(hero.quest, Quest::Return);
        assert_eq!(hero.patrol_marks, None);

        // Older in-progress saves must retain their count without the
        // game guessing which role they had already defeated.
        let mut legacy = saved;
        legacy.patrol_marks = None;
        assert!(next.restore_progress(new_id, legacy));
        let hero = &mut next.players.get_mut(&new_id).unwrap().hero;
        credit(hero, false, Some(0));
        credit(hero, false, Some(0));
        assert_eq!(hero.quest, Quest::Return);
    }

    #[test]
    fn two_contributors_get_quest_credit_and_story_reaches_completion() {
        let mut w = World::new();
        let a = w.join("Jade", School::JadeBlade).unwrap();
        let b = w.join("Mist", School::MistFan).unwrap();
        for id in [a, b] {
            w.players.get_mut(&id).unwrap().hero.at = ELDER;
            w.input(
                id,
                Input {
                    actions: TALK,
                    ..Default::default()
                },
            );
        }
        w.step();
        for i in 0..3 {
            for id in [a, b] {
                w.players.get_mut(&id).unwrap().hero.at = w.foes[i].at;
            }
            let mut defeated = Vec::new();
            damage_foe(a, &mut w.foes[i], 24, &mut defeated);
            damage_foe(b, &mut w.foes[i], 80, &mut defeated);
            let Defeat {
                kind,
                foe_id,
                contributors: team,
                ..
            } = defeated.pop().unwrap();
            assert_eq!(kind, DefeatKind::Raider);
            assert_eq!(team.iter().copied().collect::<Vec<_>>(), vec![a, b]);
            for id in team {
                credit(
                    &mut w.players.get_mut(&id).unwrap().hero,
                    kind == DefeatKind::Warden,
                    Some(foe_id),
                );
            }
        }
        assert_eq!(w.players[&a].hero.quest, Quest::Return);
        assert_eq!(w.players[&b].hero.quest, Quest::Return);
        w.players.get_mut(&a).unwrap().hero.at = ELDER;
        w.input(
            a,
            Input {
                actions: TALK,
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.players[&a].hero.quest, Quest::Trial);
        let last = w.foes.len() - 1;
        w.foes[last].hp = 20;
        w.players.get_mut(&a).unwrap().hero.at = w.foes[last].at;
        w.input(
            a,
            Input {
                actions: ART,
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.players[&a].hero.quest, Quest::Claim);
        w.players.get_mut(&a).unwrap().hero.at = ELDER;
        w.input(
            a,
            Input {
                actions: TALK,
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.players[&a].hero.quest, Quest::Complete);
        assert!(w.players[&a].hero.level > 1);
    }

    #[test]
    fn progression_repeatable_wins_reach_cap_and_later_kills_only_grant_loot() {
        let mut world = World::new();
        let id = world.join("Traveler", School::StoneStaff).unwrap();
        let h = &mut world.players.get_mut(&id).unwrap().hero;
        // 1,034 ordinary Warden payouts leave exactly one payout to go.
        for _ in 0..1_034 {
            credit(h, true, None);
        }
        assert_eq!((h.level, h.xp, h.xp_needed()), (99, 1_760, Some(1_890)));
        h.hp = 1;
        h.qi = 0;
        credit(h, true, None);
        assert_eq!((h.level, h.xp, h.xp_needed()), (100, 0, None));
        assert_eq!((h.hp, h.max_hp, h.qi), (361, 361, 100));
        let before = h.coins;
        h.hp = 1;
        h.qi = 0;
        credit(h, false, Some(0));
        credit(h, true, None);
        assert_eq!(h.coins, before + 6 + WARDEN_SILVER);
        assert_eq!((h.level, h.xp, h.hp, h.qi), (100, 0, 1, 0));
        let save = world.progress(id).unwrap();
        assert!(world.restore_progress(id, save));
        assert_eq!(world.players[&id].hero.max_hp, 361);
    }

    #[test]
    fn gate_arch_can_be_crossed_but_wall_blocks_movement() {
        let mut w = World::new();
        let id = w.join("Traveler", School::JadeBlade).unwrap();
        w.start_trade_gate(id);
        for _ in 0..25 {
            w.input(
                id,
                Input {
                    x: 1,
                    ..Default::default()
                },
            );
            w.step();
        }
        assert!(w.players[&id].hero.at.x > RIVER_LEFT);
        w.players.get_mut(&id).unwrap().hero.at = Point::new(GATE_X - 34., GATE_Z + 58.);
        for _ in 0..12 {
            w.input(
                id,
                Input {
                    x: 1,
                    ..Default::default()
                },
            );
            w.step();
        }
        assert!(w.players[&id].hero.at.x < GATE_X - 25.);
    }

    #[test]
    fn merchant_tonic_respects_distance_wallet_and_inventory() {
        let mut w = World::new();
        let id = w.join("Traveler", School::StoneStaff).unwrap();
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.at = TRADER;
        h.coins = 8;
        w.input(
            id,
            Input {
                actions: TALK,
                ..Default::default()
            },
        );
        w.step();
        let h = &w.players[&id].hero;
        assert_eq!((h.tonics, h.coins), (4, 0));
    }

    #[test]
    fn local_sparring_clock_waits_for_contact_and_freezes_first_result() {
        let mut c = SparringClock::default();
        assert_eq!(c.status(100), (SparringOutcome::Waiting, 0));
        c.engage(112);
        c.engage(113);
        assert_eq!(c.status(124), (SparringOutcome::Fighting, 12));
        c.finish(141, SparringOutcome::Won);
        c.finish(168, SparringOutcome::Lost);
        assert_eq!(c.status(300), (SparringOutcome::Won, 29));
        assert!(World::shared().sparring_status().is_none());
    }

    #[test]
    fn quay_sparring_is_local_and_uses_a_real_walkable_opponent() {
        let mut shared = World::shared();
        let i = shared.join("Visitor", School::JadeBlade).unwrap();
        assert!(!shared.start_quay_sparring(i));
        assert_ne!(shared.view(i).heroes[0].at, city::SPAR_ENTRY);
        let mut local = World::new();
        let i = local.join("Visitor", School::JadeBlade).unwrap();
        assert!(local.start_quay_sparring(i));
        let view = local.view(i);
        let active: Vec<_> = view.foes.iter().filter(|f| f.hp > 0).collect();
        assert_eq!(active.len(), 1);
        let rival = active[0];
        assert_eq!(
            (rival.id, rival.at, rival.hp),
            (city::SPAR_FOE_ID, city::SPAR_RIVAL, 128)
        );
        assert!(!(rival.boss || rival.wild || rival.vault || rival.expedition));
        assert!(walkable(city::SPAR_ENTRY) && walkable(city::SPAR_RIVAL));
        assert!(clear_combat_path(city::SPAR_ENTRY, city::SPAR_RIVAL));
        assert!(local.progress(i).is_some_and(|p| p.level == 1));
    }

    #[test]
    fn quay_sparring_allows_arts_and_incoming_attacks_but_quay_stays_safe() {
        let mut local = World::new();
        let id = local.join("Visitor", School::JadeBlade).unwrap();
        local.start_quay_sparring(id);
        local.input(
            id,
            Input {
                actions: ART,
                ..Input::default()
            },
        );
        local.step();
        let v = local.view(id);
        assert_eq!(v.heroes[0].effect, Some(Effect::Art));
        assert!(v.foes[city::SPAR_FOE_ID].hp < 128);
        for _ in 0..58 {
            local.step();
        }
        assert!(local.view(id).heroes[0].hp < local.view(id).heroes[0].max_hp);

        let mut regular = World::new();
        let id = regular.join("Visitor", School::JadeBlade).unwrap();
        regular.start_quay_preview(id, false);
        regular.input(
            id,
            Input {
                actions: ART,
                ..Input::default()
            },
        );
        regular.step();
        assert_ne!(regular.view(id).heroes[0].effect, Some(Effect::Art));
        assert!(regular.view(id).heroes[0].notice.contains("Weapons rest"));
    }

    #[test]
    fn art_and_dash_have_cost_cooldown_and_safe_movement() {
        let mut w = World::new();
        let id = w.join("Staff", School::StoneStaff).unwrap();
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.at = Point::new(799., 445.);
        h.hp = 66;
        w.input(
            id,
            Input {
                actions: DASH | ART,
                ..Default::default()
            },
        );
        w.step();
        let h = &w.players[&id].hero;
        assert!(h.at.x < RIVER_LEFT);
        assert_eq!(h.qi, 67);
        assert_eq!(h.hp, 98);
        assert!(h.cooldowns[1] > 0 && h.cooldowns[2] > 0);
        w.input(
            id,
            Input {
                actions: DASH | ART,
                ..Default::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.qi, 67);
    }

    #[test]
    fn ids_names_and_capacity_are_server_owned() {
        let mut w = World::new();
        let id = w.join(" !! ", School::MistFan).unwrap();
        assert_eq!(w.view(id).heroes[0].name, "Wanderer");
        for _ in 1..MAX_PLAYERS {
            assert!(w.join("Friend", School::JadeBlade).is_some());
        }
        assert!(w.join("Extra", School::StoneStaff).is_none());
        w.leave(id);
        assert!(w.join("New", School::StoneStaff).unwrap() > id);
    }
}

#[cfg(test)]
mod silk_world_tests {
    use super::*;

    #[test]
    fn private_expedition_parks_public_character_and_drops_queued_requests() {
        let mut w = World::new();
        let a = w.join("Explorer", School::JadeBlade).unwrap();
        let b = w.join("Town watch", School::MistFan).unwrap();
        let at = w.players[&a].hero.at;
        w.chat(b, "Before departure").unwrap();
        w.input(
            a,
            Input {
                x: 127,
                actions: TONIC,
                ..Input::default()
            },
        );
        assert!(w.set_in_silk(a, true));
        w.input(
            a,
            Input {
                z: 127,
                actions: TALK,
                ..Input::default()
            },
        );
        assert!(w.chat(a, "This should stay private").is_err());
        let own = w.view(a);
        assert_eq!(own.heroes.iter().map(|h| h.id).collect::<Vec<_>>(), vec![a]);
        assert!(own.foes.is_empty() && own.chat.is_empty() && own.party.is_none());
        assert!(!w.view(b).heroes.iter().any(|h| h.id == a));
        for _ in 0..CHAT_INTERVAL_TICKS {
            w.step();
        }
        w.chat(b, "During the run").unwrap();
        assert!(w.set_in_silk(a, false));
        w.step();
        let after = w.view(a);
        assert!(after.chat.is_empty());
        assert_eq!(w.players[&a].hero.at, at);
        assert!(after.heroes.iter().any(|h| h.id == b));
        assert_eq!(w.progress(a).unwrap().quest, Quest::Unstarted);
    }

    #[test]
    fn earned_sigil_is_independent_of_warden_and_survives_old_and_new_saves() {
        let mut w = World::new();
        let a = w.join("Explorer", School::JadeBlade).unwrap();
        let before = w.progress(a).unwrap();
        let old = serde_json::to_value(&before).unwrap();
        assert!(old.get("silk_sigil").is_none());
        let mut corrupt = before.clone();
        corrupt.gear = Gear::SilkSigil;
        assert!(!w.restore_progress(a, corrupt));
        assert!(!w.silk_reward(a));
        w.players.get_mut(&a).unwrap().hero.threatened = true;
        assert!(!w.can_enter_silk(a) && !w.set_in_silk(a, true));
        w.players.get_mut(&a).unwrap().hero.threatened = false;
        assert!(w.set_in_silk(a, true));
        assert!(w.silk_reward(a));
        assert!(!w.silk_reward(a));
        assert!(w.set_in_silk(a, false));
        let art = w.players[&a].hero.art_damage();
        let cap = w.players[&a].hero.max_hp;
        w.input(
            a,
            Input {
                gear: Some(Gear::SilkSigil),
                ..Input::default()
            },
        );
        w.step();
        let p = w.progress(a).unwrap();
        assert!(p.silk_sigil && !p.seal_unlocked);
        assert_eq!((p.gear, p.coins, p.xp), (Gear::SilkSigil, 30, 60));
        assert_eq!(w.players[&a].hero.max_hp, cap - 12);
        assert_eq!(w.players[&a].hero.art_damage(), art + 7);
        let saved = serde_json::to_string(&p).unwrap();
        let mut second = World::new();
        let b = second.join("Explorer", School::JadeBlade).unwrap();
        assert!(second.restore_progress(b, serde_json::from_str(&saved).unwrap()));
        assert_eq!(second.progress(b), Some(p));
        assert!(second.set_in_silk(b, true));
        assert!(!second.silk_reward(b));
        assert!(second.restore_progress(b, serde_json::from_value(old).unwrap()));
        assert_eq!(second.progress(b), Some(before));
    }
}

#[cfg(test)]
mod works_world_tests {
    use super::*;
    use crate::works::{BENCH, NODES, Recipe};

    fn command(w: &mut World, who: u64, seq: u64, work: WorkAction) {
        w.input(
            who,
            Input {
                work: Some(work),
                work_seq: seq,
                ..Default::default()
            },
        );
        w.step();
    }

    #[test]
    fn work_uses_real_positions_and_public_players_share_each_claim_but_not_receipts() {
        let mut w = World::shared();
        let a = w.join("Reed gatherer", School::JadeBlade).unwrap();
        let b = w.join("Clay gatherer", School::MistFan).unwrap();
        assert!(walkable(BENCH));
        assert!(NODES.iter().all(|n| walkable(n.at)));
        for point in NODES
            .iter()
            .map(|node| node.at)
            .chain([BENCH, crate::works::COMMISSION])
        {
            let path = crate::navigation::plan(SPAWN, point).expect("ordinary road remains open");
            assert_eq!(path.last().copied(), Some(point));
        }

        command(&mut w, a, 0, WorkAction::Gather(0));
        assert_eq!(w.progress(a).unwrap().works.seq(), 0);
        w.players.get_mut(&a).unwrap().hero.at = NODES[0].at;
        w.players.get_mut(&b).unwrap().hero.at = NODES[0].at;
        let claim = Input {
            work: Some(WorkAction::Gather(0)),
            ..Default::default()
        };
        w.input(a, claim);
        w.input(b, claim);
        w.step();
        assert_eq!(w.progress(a).unwrap().works.seq(), 1);
        assert_eq!(w.progress(b).unwrap().works.seq(), 0);
        assert!(w.view(b).works.depleted[0] > 0);
        assert_eq!(
            w.view(b)
                .heroes
                .iter()
                .find(|h| h.id == a)
                .unwrap()
                .works
                .seq(),
            0
        );
        assert_eq!(
            w.view(a)
                .heroes
                .iter()
                .find(|h| h.id == a)
                .unwrap()
                .works
                .seq(),
            1
        );
    }

    #[test]
    fn observed_sequence_survives_reload_and_rejects_old_commands_even_at_an_unspent_node() {
        let mut w = World::new();
        let id = w.join("Reed worker", School::JadeBlade).unwrap();
        w.players.get_mut(&id).unwrap().hero.at = NODES[0].at;
        command(&mut w, id, 0, WorkAction::Gather(0));
        w.players.get_mut(&id).unwrap().hero.at = NODES[1].at;
        command(&mut w, id, 1, WorkAction::Gather(1));
        w.players.get_mut(&id).unwrap().hero.at = BENCH;
        command(&mut w, id, 2, WorkAction::Craft(Recipe::LinenCompress));
        let state = w.progress(id).unwrap();
        assert_eq!((state.works.compresses, state.works.seq()), (1, 3));
        let encoded = serde_json::to_string(&state).unwrap();
        let mut after = World::new();
        let id = after.join("Reed worker", School::JadeBlade).unwrap();
        assert!(after.restore_progress(id, serde_json::from_str(&encoded).unwrap()));
        assert_eq!(after.progress(id), Some(state));
        let h = &mut after.players.get_mut(&id).unwrap().hero;
        h.at = NODES[0].at;
        h.hp -= 41;
        let wounded = h.hp;
        command(&mut after, id, 0, WorkAction::Gather(0));
        assert_eq!(after.progress(id).unwrap().works.seq(), 3);
        command(&mut after, id, 3, WorkAction::UseCompress);
        let h = &after.players[&id].hero;
        assert_eq!(h.hp, wounded + crate::works::COMPRESS_HP);
        assert_eq!(h.effect, Some(Effect::Heal));
        assert_eq!((h.works.compresses, h.works.seq()), (0, 4));
    }
}

#[cfg(test)]
mod trade_world_tests {
    use super::*;
    use crate::{trade::Item, works::NODES};

    fn stock(w: &World, id: u64) -> Inventory {
        w.progress(id).unwrap().works
    }

    #[test]
    fn barter_is_local_and_changes_both_private_bags_or_neither() {
        let mut w = World::shared();
        let a = w.join("Mei", School::MistFan).unwrap();
        let b = w.join("Dao", School::JadeBlade).unwrap();
        let stranger = w.join("Bao", School::StoneStaff).unwrap();
        for (who, n) in [(a, 0), (b, 2)] {
            w.players.get_mut(&who).unwrap().hero.at = NODES[n].at;
            w.input(
                who,
                Input {
                    work: Some(WorkAction::Gather(n as u8)),
                    ..Input::default()
                },
            );
            w.step();
        }
        let reed = Stack {
            item: Item::Reed,
            qty: 1,
        };
        let clay = Stack {
            item: Item::Clay,
            qty: 1,
        };
        assert!(!w.trade_eligible(a, b));
        let before = (stock(&w, a), stock(&w, b));
        assert!(w.settle_trade(a, b, reed, clay, 701).is_err());
        assert_eq!((stock(&w, a), stock(&w, b)), before);
        w.players.get_mut(&a).unwrap().hero.at = Point::new(616., 696.);
        w.players.get_mut(&b).unwrap().hero.at = Point::new(644., 707.);
        assert!(walkable(trade::EXCHANGE));
        assert!(navigation::plan(SPAWN, trade::EXCHANGE).is_some());
        assert_eq!(w.trade_candidates(a), vec![(b, "Dao".to_owned())]);
        assert!(w.settle_trade(a, a, reed, clay, 703).is_err());
        assert!(
            w.settle_trade(a, b, Stack { qty: 2, ..reed }, clay, 703)
                .is_err()
        );
        assert_eq!((stock(&w, a), stock(&w, b)), before);
        w.players.get_mut(&b).unwrap().hero.threatened = true;
        assert!(w.settle_trade(a, b, reed, clay, 704).is_err());
        w.players.get_mut(&b).unwrap().hero.threatened = false;
        assert!(w.set_in_silk(b, true));
        assert!(w.settle_trade(a, b, reed, clay, 705).is_err());
        assert!(w.set_in_silk(b, false));
        assert_eq!((stock(&w, a), stock(&w, b)), before);
        w.settle_trade(a, b, reed, clay, 707).unwrap();
        let (left, right) = (stock(&w, a), stock(&w, b));
        assert_eq!((left.reed, left.clay, right.reed, right.clay), (0, 1, 1, 0));
        assert_eq!((left.seq(), right.seq()), (2, 2));
        assert!(left.valid() && right.valid());
        assert_eq!(w.players[&a].hero.effect, Some(Effect::Exchange));
        assert_eq!(w.players[&b].hero.effect, Some(Effect::Exchange));
        assert!(w.players[&a].hero.facing.x > 0.);
        assert!(w.players[&b].hero.facing.x < 0.);
        assert!(w.view(stranger).heroes.iter().all(|h| h.works.is_empty()));
        assert!(w.view(stranger).trade.is_none());
        assert!(w.settle_trade(a, b, reed, clay, 707).is_err());
        assert_eq!((stock(&w, a), stock(&w, b)), (left, right));
    }
}

#[cfg(test)]
mod stewardship_world_tests {
    use super::*;

    #[test]
    fn active_steward_discount_changes_a_real_wen_purchase_then_expires() {
        let mut w = World::shared();
        let visitor = w.join("Tao", School::MistFan).unwrap();
        {
            let p = w.players.get_mut(&visitor).unwrap();
            p.hero.at = TRADER;
            p.hero.coins = 30;
        }
        assert_eq!(w.view(visitor).tonic_price(), 8);
        w.set_steward(Some(StewardView {
            company: "Reed Lanterns".into(),
            ticks_left: 3,
        }));
        assert_eq!(w.view(visitor).tonic_price(), 7);
        w.input(
            visitor,
            Input {
                actions: TALK,
                ..Input::default()
            },
        );
        w.step();
        assert_eq!(w.progress(visitor).unwrap().coins, 23);
        assert_eq!(w.progress(visitor).unwrap().tonics, 4);
        assert!(w.players[&visitor].hero.notice.contains("7 silver"));
        w.step();
        w.step();
        assert!(w.view(visitor).steward.is_none());
        assert_eq!(w.view(visitor).tonic_price(), 8);
        w.input(
            visitor,
            Input {
                actions: TALK,
                ..Input::default()
            },
        );
        w.step();
        assert_eq!(w.progress(visitor).unwrap().coins, 15);
        assert_eq!(w.progress(visitor).unwrap().tonics, 5);
    }

    #[test]
    fn board_preserves_routes_and_invalid_stewardship_is_inert() {
        let mut w = World::shared();
        let visitor = w.join("Visitor", School::JadeBlade).unwrap();
        assert!(walkable(guild::BOARD_WALKUP));
        for target in [
            guild::BOARD_WALKUP,
            trade::EXCHANGE,
            TRADER,
            crate::works::BENCH,
        ] {
            assert!(navigation::plan(SPAWN, target).is_some());
        }
        for term in [
            StewardView {
                company: "Reed Lanterns".into(),
                ticks_left: 0,
            },
            StewardView {
                company: "🌕".into(),
                ticks_left: 200,
            },
            StewardView {
                company: "Jade Watch".into(),
                ticks_left: u16::MAX,
            },
        ] {
            w.set_steward(Some(term));
            assert!(w.view(visitor).steward.is_none());
            assert_eq!(w.view(visitor).tonic_price(), 8);
        }
        let mut w = World::shared();
        w.restore_market_outcome(road_event::RoadPhase::Restored, 120);
        let visitor = w.join("Visitor", School::JadeBlade).unwrap();
        w.set_steward(Some(StewardView {
            company: "Jade Watch".into(),
            ticks_left: 120,
        }));
        assert_eq!(w.view(visitor).tonic_price(), 4);
        w.players.get_mut(&visitor).unwrap().hero.at = guild::BOARD_WALKUP;
        w.input(
            visitor,
            Input {
                actions: TALK,
                ..Input::default()
            },
        );
        w.step();
        let hero = &w.players[&visitor].hero;
        assert!(hero.notice.contains("Jade Watch") && hero.notice.contains("4 silver"));
        assert_eq!(hero.quest, Quest::Unstarted);
        assert!(w.set_in_silk(visitor, true));
        assert!(!w.company_available(visitor));
        assert!(w.view(visitor).steward.is_none());
    }
}

#[cfg(test)]
mod warden_measure_tests {
    use super::*;

    fn veteran(world: &mut World) -> u64 {
        let id = world.join("Kite", School::JadeBlade).unwrap();
        let mut p = world.progress(id).unwrap();
        p.quest = Quest::Complete;
        p.level = 3;
        p.oath = Some(Oath::Vanguard);
        p.warden_wins = 1;
        p.seal_unlocked = true;
        p.seal_equipped = true;
        assert!(world.restore_progress(id, p));
        world.players.get_mut(&id).unwrap().hero.at = ELDER;
        id
    }

    fn send(w: &mut World, id: u64, actions: u8) {
        w.input(
            id,
            Input {
                actions,
                ..Default::default()
            },
        );
        w.step();
    }

    fn launch(w: &mut World, id: u64) {
        send(w, id, TALK);
        assert_eq!(w.players[&id].hero.warden_measure, WardenMeasure::Accepted);
        w.players.get_mut(&id).unwrap().hero.at = CAMP;
        w.foes.retain(|f| f.boss);
        assert!(w.foes[0].hp > 0);
        assert!(crate::navigation::plan(ELDER, CAMP).is_some());
    }

    #[test]
    fn rematch_earns_two_actual_parries_and_the_clerk_pays_once_after_reload() {
        let mut w = World::new();
        let id = veteran(&mut w);
        launch(&mut w, id);
        for _ in 0..420 {
            let h = &w.players[&id].hero;
            let boss = &w.foes[0];
            let needed = if boss.hp <= boss.max_hp / 2 {
                MEASURE_ENRAGED
            } else {
                MEASURE_OPENING
            };
            let action = if boss.telegraph.is_some_and(|t| t.ticks == 1) {
                GUARD
            } else if h.warden_measure_parries & needed != 0 {
                BLADE | ART
            } else {
                0
            };
            send(&mut w, id, action);
            if w.foes[0].hp == 0 {
                break;
            }
        }
        assert_eq!(w.foes[0].hp, 0);
        assert_eq!(w.players[&id].hero.warden_measure, WardenMeasure::Claim);
        let raw = serde_json::to_vec(&w.progress(id).unwrap()).unwrap();
        assert!(!String::from_utf8_lossy(&raw).contains("warden_measure_parries"));
        let p: Progress = serde_json::from_slice(&raw).unwrap();
        let mut next = World::new();
        let id = next.join("Kite", School::JadeBlade).unwrap();
        assert!(next.restore_progress(id, p.clone()));
        next.players.get_mut(&id).unwrap().hero.at = ELDER;
        send(&mut next, id, TALK);
        let paid = next.progress(id).unwrap();
        assert_eq!(paid.warden_measure, WardenMeasure::Complete);
        assert_eq!(paid.coins, p.coins + MEASURE_SILVER);
        assert_eq!(
            (paid.level, paid.xp),
            crate::progression::advance(p.level, p.xp + MEASURE_XP)
        );
        send(&mut next, id, TALK);
        assert_eq!(next.progress(id), Some(paid));
    }

    #[test]
    fn healing_cancel_does_not_allow_restart_on_a_wounded_boss() {
        let mut w = World::new();
        let id = veteran(&mut w);
        launch(&mut w, id);
        send(&mut w, id, BLADE);
        assert!(w.players[&id].measure_active);
        assert!(w.foes[0].hp < w.foes[0].max_hp);
        let p = w.players.get_mut(&id).unwrap();
        p.hero.hp -= 50;
        p.hero.warden_measure_parries = MEASURE_BOTH;
        send(&mut w, id, TONIC);
        assert!(!w.players[&id].measure_active);
        assert_eq!(w.players[&id].hero.warden_measure_parries, 0);
        assert_eq!(w.players[&id].hero.warden_measure, WardenMeasure::Accepted);
        send(&mut w, id, 0);
        assert!(!w.players[&id].measure_active);
        let p = w.progress(id).unwrap();
        let mut restored = World::new();
        let id = restored.join("Kite", School::JadeBlade).unwrap();
        assert!(restored.restore_progress(id, p));
        assert!(!restored.players[&id].measure_active);
        assert_eq!(restored.players[&id].hero.warden_measure_parries, 0);
    }

    #[test]
    fn older_profiles_load_and_non_solo_or_practice_cannot_grant_a_saved_reward() {
        let mut shared = World::shared();
        let id = veteran(&mut shared);
        let original = serde_json::to_string(&shared.progress(id).unwrap()).unwrap();
        assert!(!original.contains("warden_measure"));
        send(&mut shared, id, TALK);
        assert_eq!(
            shared.players[&id].hero.warden_measure,
            WardenMeasure::Unstarted
        );
        let mut synthesized: Progress = serde_json::from_str(&original).unwrap();
        synthesized.warden_measure = WardenMeasure::Claim;
        let mut local = World::new();
        let id = veteran(&mut local);
        assert!(!local.restore_progress(id, synthesized)); // no rematch win yet
        let mut rehearsal = World::new();
        let id = rehearsal.join("Kite", School::JadeBlade).unwrap();
        assert!(rehearsal.start_warden_measure_rehearsal(id));
        assert_eq!(
            rehearsal.players[&id].hero.warden_measure,
            WardenMeasure::Accepted
        );
        assert!(rehearsal.progress(id).is_none());
        assert!(rehearsal.join("Peer", School::MistFan).is_none());
        assert!(!rehearsal.restore_progress(id, serde_json::from_str(&original).unwrap()));
    }
}

#[cfg(test)]
mod bond_tests {
    use super::*;
    use crate::{
        bond::BondOutcome,
        companion::{CompanionCommand, FoxStance},
    };

    #[test]
    fn trial_waits_for_the_first_attack_so_the_wolf_can_be_prepared() {
        let mut w = World::new();
        let id = w.join("Starter", School::StoneStaff).unwrap();
        assert!(w.start_bond_trial(id));
        let health = w.players[&id].hero.hp;
        for _ in 0..52 {
            w.step();
        }
        assert!(!w.bond_trial().unwrap().engaged);
        assert_eq!(w.players[&id].hero.hp, health);
        assert!(w.foes.iter().all(|e| e.telegraph.is_none()));
        w.input(
            id,
            Input {
                companion: Some(CompanionCommand::CycleStance),
                ..Input::default()
            },
        );
        w.step();
        assert_eq!(w.players[&id].hero.fox_stance, FoxStance::Assault);
        assert!(!w.bond_trial().unwrap().engaged);
        w.input(
            id,
            Input {
                actions: BLADE,
                ..Input::default()
            },
        );
        w.step();
        assert!(w.bond_trial().unwrap().engaged);
    }

    #[test]
    fn real_pounce_guard_and_warden_defeat_complete_the_no_save_trial() {
        let mut world = World::new();
        let id = world.join("Bond tester", School::JadeBlade).unwrap();
        let ordinary = world.progress(id).unwrap();
        assert!(world.start_bond_trial(id));
        assert!(world.join("Peer", School::MistFan).is_none());
        assert!(world.progress(id).is_none());
        assert!(!world.restore_progress(id, ordinary));
        let boss = world.foes.iter().find(|f| f.boss).unwrap().id;
        // This places the fixture at melee range. Every action from here
        // uses ordinary World input/step and the real boss AI.
        world.players.get_mut(&id).unwrap().hero.at = Point::new(CAMP.x, CAMP.z + 15.);
        let tick = |w: &mut World, actions, companion| {
            w.input(
                id,
                Input {
                    actions,
                    target: Some(boss),
                    companion,
                    ..Input::default()
                },
            );
            w.step();
        };
        tick(&mut world, BLADE, Some(CompanionCommand::CycleStance));
        assert_eq!(world.players[&id].hero.fox_stance, FoxStance::Assault);
        for _ in 0..150 {
            let h = &world.players[&id].hero;
            if world.bond_trial().unwrap().pounce_damage > 0
                && h.fox_stance_cooldown == 0
                && h.fox_move.is_none()
            {
                break;
            }
            let action = if h.hp < 58 {
                TONIC
            } else if world.foes[boss].telegraph.is_some_and(|m| m.ticks == 1) {
                GUARD
            } else {
                0
            };
            tick(&mut world, action, None);
        }
        assert!(world.bond_trial().unwrap().pounce_damage > 0);
        assert_eq!(world.bond_trial().unwrap().guard_damage, 0);
        tick(&mut world, 0, Some(CompanionCommand::CycleStance));
        assert_eq!(world.players[&id].hero.fox_stance, FoxStance::Guard);
        for _ in 0..130 {
            if world.bond_trial().unwrap().guard_damage > 0 {
                break;
            }
            let action = if world.players[&id].hero.hp < 58 {
                TONIC
            } else {
                0
            };
            tick(&mut world, action, None);
        }
        assert!(world.bond_trial().unwrap().guard_damage > 0);
        for _ in 0..240 {
            if world.bond_trial().unwrap().outcome != BondOutcome::Fighting {
                break;
            }
            let h = &world.players[&id].hero;
            let action = if world.foes[boss].telegraph.is_some_and(|m| m.ticks == 1) {
                GUARD
            } else if h.hp < 48 {
                TONIC
            } else {
                BLADE | ART
            };
            tick(&mut world, action, None);
        }
        let result = world.bond_trial().unwrap();
        assert_eq!(result.outcome, BondOutcome::Paired);
        assert_eq!(world.foes[boss].hp, 0);
        tick(&mut world, BLADE, None);
        assert_eq!(world.bond_trial(), Some(result));
        assert!(world.progress(id).is_none());
    }

    #[test]
    fn trial_foil_is_a_real_archer_target_and_never_joins_shared_ai() {
        let mut w = World::new();
        let id = w.join("Archer", School::MistFan).unwrap();
        assert!(w.start_bond_trial(id));
        let foil = w.bond_trial().unwrap().lane_foil.unwrap();
        let was = w.foes[foil].hp;
        let boss = w.foes.iter().find(|e| e.boss).unwrap().id;
        w.input(
            id,
            Input {
                target: Some(boss),
                second_art: true,
                ..Input::default()
            },
        );
        w.step();
        assert!(w.foes[foil].hp < was);
        assert!(w.players[&id].hero.notice.contains("Pierced 2"));
        assert!(w.foes[foil].telegraph.is_none());
        let mut shared = World::shared();
        let id = shared.join("Visitor", School::MistFan).unwrap();
        assert!(!shared.start_bond_trial(id));
    }
}

#[cfg(test)]
mod kiln_tests {
    use super::*;
    use crate::{
        companion::{CompanionCommand, FoxStance},
        kiln::{self, Kiln},
    };

    fn play(w: &mut World, id: u64, at: Point, action: u8, companion: Option<CompanionCommand>) {
        let h = &mut w.players.get_mut(&id).unwrap().hero;
        h.at = at;
        h.face_point(kiln::HEARTH);
        w.input(
            id,
            Input {
                actions: action,
                target: Some(kiln::FOE),
                companion,
                ..Input::default()
            },
        );
        w.step();
    }

    #[test]
    fn kiln_commission_unlocks_in_order_and_pays_paired_credit_once() {
        let mut w = World::new();
        let id = w.join("Kiln walker", School::JadeBlade).unwrap();
        for p in [
            kiln::LEDGER,
            kiln::WEST,
            kiln::EAST,
            kiln::ENTRY,
            kiln::HEARTH,
        ] {
            assert!(walkable(p));
            assert!(crate::navigation::plan(SPAWN, p).is_some());
        }
        play(&mut w, id, kiln::LEDGER, TALK, None);
        assert_eq!(w.players[&id].hero.kiln, Kiln::Unstarted);
        let mut p = w.progress(id).unwrap();
        p.seal_unlocked = true;
        p.companion_active = true;
        p.fox_xp = Some(crate::companion::FOX_LEVEL_3_XP);
        assert!(w.restore_progress(id, p));
        play(&mut w, id, kiln::LEDGER, TALK, None);
        assert_eq!(w.players[&id].hero.kiln, Kiln::Valves(0));
        play(&mut w, id, kiln::WEST, TALK, None);
        play(&mut w, id, kiln::WEST, TALK, None);
        assert_eq!(w.players[&id].hero.kiln, Kiln::Valves(1));
        let save = serde_json::to_vec(&w.progress(id).unwrap()).unwrap();
        let mut w = World::new();
        let id = w.join("Kiln walker", School::JadeBlade).unwrap();
        assert!(w.restore_progress(id, serde_json::from_slice(&save).unwrap()));
        play(&mut w, id, kiln::EAST, TALK, None);
        assert_eq!(w.players[&id].hero.kiln, Kiln::Fight);
        assert!(w.foes[kiln::FOE].hp > 0);
        let at = Point::new(kiln::HEARTH.x, kiln::HEARTH.z - 13.);
        play(&mut w, id, at, BLADE, Some(CompanionCommand::CycleStance));
        for _ in 0..140 {
            let h = &w.players[&id].hero;
            if w.players[&id].kiln_signals == kiln::ASSAULT
                && h.fox_stance_cooldown == 0
                && h.fox_move.is_none()
            {
                break;
            }
            let action = if h.hp < 51 {
                TONIC
            } else if w.foes[kiln::FOE].telegraph.is_some_and(|t| t.ticks == 1) {
                GUARD
            } else {
                0
            };
            play(&mut w, id, at, action, None);
        }
        assert_eq!(w.players[&id].kiln_signals, kiln::ASSAULT);
        play(&mut w, id, at, 0, Some(CompanionCommand::CycleStance));
        assert_eq!(w.players[&id].hero.fox_stance, FoxStance::Guard);
        for _ in 0..130 {
            if w.players[&id].kiln_signals == (kiln::ASSAULT | kiln::GUARD) {
                break;
            }
            let action = if w.players[&id].hero.hp < 50 {
                TONIC
            } else {
                0
            };
            play(&mut w, id, at, action, None);
        }
        assert_eq!(w.players[&id].kiln_signals, kiln::ASSAULT | kiln::GUARD);
        for _ in 0..250 {
            if !w.players[&id].hero.kiln.fighting() {
                break;
            }
            let action = if w.foes[kiln::FOE].telegraph.is_some_and(|t| t.ticks == 1) {
                GUARD
            } else if w.players[&id].hero.hp < 46 {
                TONIC
            } else {
                BLADE | ART
            };
            play(&mut w, id, at, action, None);
        }
        assert_eq!(w.players[&id].hero.kiln, Kiln::Return { paired: true });
        let before = w.progress(id).unwrap();
        let wolf = w.players[&id].hero.fox_experience();
        let save = serde_json::to_vec(&before).unwrap();
        let mut w = World::new();
        let id = w.join("Kiln walker", School::JadeBlade).unwrap();
        assert!(w.restore_progress(id, serde_json::from_slice(&save).unwrap()));
        play(&mut w, id, kiln::LEDGER, 0, Some(CompanionCommand::Toggle));
        assert!(!w.players[&id].hero.companion_active);
        play(&mut w, id, kiln::LEDGER, TALK, None);
        assert_eq!(w.players[&id].hero.kiln, Kiln::Complete { paired: true });
        assert_eq!(w.players[&id].hero.coins, before.coins + kiln::REWARD.1);
        assert_eq!(
            w.players[&id].hero.fox_experience(),
            wolf + u16::from(kiln::PAIRED_XP)
        );
        play(&mut w, id, kiln::LEDGER, TALK, None);
        assert_eq!(w.players[&id].hero.coins, before.coins + kiln::REWARD.1);
    }

    #[test]
    fn kiln_bystanders_are_not_targeted_or_credited_and_preview_cannot_save() {
        let mut preview = World::new();
        let id = preview.join("Guest", School::StoneStaff).unwrap();
        let starting = preview.progress(id).unwrap();
        assert!(preview.start_kiln_rehearsal(id, true));
        assert!(preview.progress(id).is_none());
        assert!(preview.join("Another", School::JadeBlade).is_none());
        assert!(!preview.restore_progress(id, starting));
        let mut w = World::shared();
        let a = w.join("Stonemason", School::StoneStaff).unwrap();
        let b = w.join("Walker", School::JadeBlade).unwrap();
        let mut p = w.progress(a).unwrap();
        p.seal_unlocked = true;
        p.kiln = Kiln::Fight;
        assert!(w.restore_progress(a, p));
        let at = Point::new(kiln::HEARTH.x, kiln::HEARTH.z - 15.);
        play(&mut w, a, at, 0, None);
        let b_hp = w.players[&b].hero.hp;
        let before = w.foes[kiln::FOE].hp;
        for _ in 0..25 {
            play(&mut w, b, at, BLADE, None);
        }
        assert_eq!(w.players[&b].hero.hp, b_hp);
        assert_eq!(w.foes[kiln::FOE].hp, before);
        assert!(!w.players[&b].hero.threatened);
        assert_eq!(w.players[&b].hero.kiln, Kiln::Unstarted);
    }
}
