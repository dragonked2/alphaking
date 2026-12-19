pub(crate) mod activities;
mod atlas;
mod company;
pub use company::CompanyDesk;
mod barter;
mod hud;
mod iconography;
mod mastery;
mod pack;
pub mod spoils;
mod workshop;
pub use barter::TradeDesk;
pub use workshop::{panel as workshop_ui, works_labels};
mod party;
pub use party::{party_pages, party_ui};
mod shell;
pub use atlas::atlas_ui;
pub(crate) use hud::reed_contract_bounds;
pub use hud::{
    Practice, crossing_goal, dialogue_active, dismiss_dialogue, encounter, hud, reed_encounter,
    silk_hud, social_panel,
};
pub(crate) use hud::{
    bot_court_hud, class_trial_hud, inspect_actor_card, living_road_badge, pointer_over_hud,
};

use super::{Field, Menu, Session, art, measure, text_at};
use lantern_vale::city::{self, Quay};
use lantern_vale::expedition::{self, Expedition};
use lantern_vale::vault::{self, Vault};
use lantern_vale::world::{self, Hero, Point, Quest};
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

const PAPER: Color = Color::new(0.95, 0.91, 0.82, 1.);
const DULL: Color = Color::new(0.68, 0.73, 0.67, 1.);
const BRASS: Color = Color::new(0.83, 0.65, 0.40, 1.);
const JADE: Color = Color::new(0.33, 0.67, 0.53, 1.);
const SOOT: Color = Color::new(0.045, 0.070, 0.066, 0.95);
const MID: Color = Color::new(0.085, 0.13, 0.115, 0.90);
const KEY: Color = Color::new(0.13, 0.21, 0.18, 1.);
const RED_HP: Color = Color::new(0.68, 0.22, 0.23, 1.);

pub fn invite_status(invited: bool) {
    INVITED.set(invited);
}

thread_local! {
    static INVITED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static SERIF: std::cell::RefCell<Option<Font>>=const {std::cell::RefCell::new(None)};
    static SURVEY_LOG: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CHAPTER_ONE_LOG: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CITY_LOG: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    static VAULT_LOG: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    static POST_LOG: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}
pub fn setup() {
    SERIF.with(|f| {
        *f.borrow_mut() =
            load_ttf_font_from_bytes(include_bytes!("../../../assets/DejaVuSerif.ttf")).ok()
    });
}
pub fn release_fonts() {
    hud::portrait::release();
    hud::challenge::release_portrait();
    SERIF.with(|f| {
        f.borrow_mut().take();
    });
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Fog {
    #[default]
    Off,
    Light,
    Full,
}
impl Fog {
    pub fn factor(self) -> f32 {
        match self {
            Self::Off => 0.,
            Self::Light => 0.22,
            Self::Full => 0.70,
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Light => "Light",
            Self::Full => "Full",
        }
    }
    pub fn cycle(self) -> Self {
        match self {
            Self::Off => Self::Light,
            Self::Light => Self::Full,
            Self::Full => Self::Off,
        }
    }
}
/// Cosmetic ensembles reuse the game's existing modeled cloth, jewelry,
/// armor and weapon finishes, without granting the gear's stats or unlocks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Wardrobe {
    #[default]
    Equipped,
    Traveler,
    Cinnabar,
    River,
    Iron,
    Silk,
}
impl Wardrobe {
    pub const ALL: [Self; 6] = [
        Self::Equipped,
        Self::Traveler,
        Self::Cinnabar,
        Self::River,
        Self::Iron,
        Self::Silk,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Equipped => "Match equipment",
            Self::Traveler => "Traveler linen",
            Self::Cinnabar => "Cinnabar",
            Self::River => "River pearl",
            Self::Iron => "Ironbark",
            Self::Silk => "Moonlit silk",
        }
    }
    pub fn cycle(self) -> Self {
        match self {
            Self::Equipped => Self::Traveler,
            Self::Traveler => Self::Cinnabar,
            Self::Cinnabar => Self::River,
            Self::River => Self::Iron,
            Self::Iron => Self::Silk,
            Self::Silk => Self::Equipped,
        }
    }
    pub fn appearance(self, equipped: lantern_vale::gear::Gear) -> lantern_vale::gear::Gear {
        use lantern_vale::gear::Gear;
        match self {
            Self::Equipped => equipped,
            Self::Traveler => Gear::Traveler,
            Self::Cinnabar => Gear::RedJade,
            Self::River => Gear::RiverPearl,
            Self::Iron => Gear::Ironbark,
            Self::Silk => Gear::SilkSigil,
        }
    }
}
fn wardrobe_slot(school: world::School) -> usize {
    match school {
        world::School::JadeBlade => 0,
        world::School::MistFan => 1,
        world::School::StoneStaff => 2,
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Display {
    pub fog: Fog,
    pub fullscreen: bool,
    pub economy: bool,
    pub cinematic: bool,
    pub fps: bool,
    pub mute: bool,
    pub quiet_effects: bool,
    pub wardrobes: [Wardrobe; 3],
}
impl Display {
    pub fn graphics_quality(self) -> &'static str {
        if self.economy {
            "Low"
        } else if self.cinematic {
            "Cinematic"
        } else {
            "Enhanced"
        }
    }
    pub fn cinematic_enabled(self) -> bool {
        self.cinematic && !self.economy
    }
    pub fn cycle_graphics(&mut self) {
        (self.economy, self.cinematic) = if self.economy {
            (false, false)
        } else if self.cinematic {
            (true, false)
        } else {
            (false, true)
        };
    }
    pub fn apply_graphics_flags(&mut self, low: bool, cinema: bool) {
        // Low remains a guaranteed rescue path even with a saved high quality
        // preference, and the explicit showcase launcher now actually wins
        // over old saved Low settings.
        if low {
            (self.economy, self.cinematic) = (true, false);
        } else if cinema {
            (self.economy, self.cinematic) = (false, true);
        }
    }
    pub fn style(self, school: world::School) -> Wardrobe {
        self.wardrobes[wardrobe_slot(school)]
    }
    pub fn set_style(&mut self, school: world::School, style: Wardrobe) {
        self.wardrobes[wardrobe_slot(school)] = style;
    }
    #[cfg(test)]
    fn next_style(&mut self, school: world::School) {
        self.set_style(school, self.style(school).cycle());
    }
    fn path() -> Option<std::path::PathBuf> {
        #[cfg(target_os = "windows")]
        let home = std::env::var_os("LOCALAPPDATA").map(std::path::PathBuf::from);
        #[cfg(target_os = "macos")]
        let home = std::env::var_os("HOME").map(|x| {
            std::path::PathBuf::from(x)
                .join("Library")
                .join("Application Support")
        });
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        let home = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME").map(|x| std::path::PathBuf::from(x).join(".config"))
            });
        Some(home?.join("Lantern Vale").join("display.json"))
    }
    pub fn load() -> Self {
        Self::path()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
    pub fn save(self) {
        if let Some(p) = Self::path()
            && let Some(parent) = p.parent()
            && std::fs::create_dir_all(parent).is_ok()
            && let Ok(b) = serde_json::to_vec_pretty(&self)
        {
            let _ = std::fs::write(p, b);
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Overlay {
    Pause,
    Activities,
    Party,
    Trade,
    Company,
    Works,
    Settings,
    Journal,
    Map,
    Pack,
    Spoils,
    Mastery,
    Controls,
    Leave,
}
pub enum Intent {
    None,
    Activity(activities::Activity),
    ReturnFromActivity,
    Party(lantern_vale::wire::PartyAction),
    Trade(lantern_vale::trade::TradeAction),
    Guild(lantern_vale::guild::GuildAction),
    Close,
    Back,
    Open(Overlay),
    Navigate(Point),
    Fullscreen,
    Fog,
    Graphics,
    Fps,
    Mute,
    QuietEffects,
    Leave,
    Tonic,
    Seal,
    VanguardOath,
    WayfarerOath,
    MasteryPrecision,
    MasteryFlow,
    WardPendant,
    Gear(lantern_vale::gear::Gear),
    Work(lantern_vale::works::WorkAction),
    Loot(lantern_vale::loot::LootAction),
    Companion(lantern_vale::companion::CompanionCommand),
}
#[derive(Clone, Copy)]
pub enum GuideAction {
    Route(Point),
    Stop,
    Talk,
}

#[derive(Default)]
pub struct HudEvent {
    pub toggle_auto: bool,
    pub companion: Option<lantern_vale::companion::CompanionCommand>,
    pub action: u8,
    pub work: Option<lantern_vale::works::WorkAction>,
    pub second_art: bool,
    pub inspect: bool,
    pub open: Option<Overlay>,
    pub guide: Option<GuideAction>,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PortraitAction {
    None,
    Outfit,
    Face,
    Style(Wardrobe),
    Close,
}

pub use shell::wardrobe::portrait_panel;

#[derive(Default)]
pub struct Click {
    pub class_trial: bool,
    pub activity: Option<activities::Activity>,
    pub overlay: Option<Overlay>,
    pub session: Option<Session>,
}

#[derive(Clone, Copy)]
struct Layout {
    k: f32,
    w: f32,
    h: f32,
}
impl Layout {
    fn new(w: f32, h: f32) -> Self {
        let k = (w / 1120.).min(h / 690.).clamp(0.29, 1.56);
        Self {
            k,
            w: w / k,
            h: h / k,
        }
    }
    fn screen() -> Self {
        Self::new(screen_width().max(1.), screen_height().max(1.))
    }
    fn fit(self, w: f32, h: f32) -> Rect {
        let w = w.min((self.w - 38.).max(1.));
        let h = h.min((self.h - 32.).max(1.));
        Rect::new((self.w - w) / 2., (self.h - h) / 2., w, h)
    }
    fn bounds(self, r: Rect) -> Rect {
        Rect::new(r.x * self.k, r.y * self.k, r.w * self.k, r.h * self.k)
    }
    fn text(self, t: &str, x: f32, y: f32, s: f32, c: Color) {
        text_at(t, x * self.k, y * self.k, s * self.k, c);
    }
    fn typefit(self, t: &str, x: f32, y: f32, w: f32, s: f32, c: Color) {
        if self.text_w(t, s) <= w {
            self.text(t, x, y, s, c);
            return;
        }
        let mut prefix = String::new();
        for ch in t.chars() {
            prefix.push(ch);
            if self.text_w(&format!("{prefix}…"), s) > w {
                prefix.pop();
                break;
            }
        }
        self.text(&format!("{prefix}…"), x, y, s, c);
    }
    fn two_lines(self, t: &str, x: f32, y: f32, w: f32, s: f32, c: Color) {
        if self.text_w(t, s) <= w {
            self.text(t, x, y, s, c);
            return;
        }
        let mut first = String::new();
        let mut rest = String::new();
        for word in t.split_whitespace() {
            if !rest.is_empty() || self.text_w(&format!("{first} {word}"), s) > w {
                if !rest.is_empty() {
                    rest.push(' ');
                }
                rest.push_str(word);
            } else {
                if !first.is_empty() {
                    first.push(' ');
                }
                first.push_str(word);
            }
        }
        self.typefit(&first, x, y, w, s, c);
        self.typefit(&rest, x, y + s + 3., w, s, c);
    }
    fn text_w(self, t: &str, s: f32) -> f32 {
        measure(t, (s * self.k).round().max(1.) as u16).width / self.k
    }
    fn serif(self, t: &str, x: f32, y: f32, s: f32, c: Color) {
        SERIF.with(|f| {
            let f = f.borrow();
            draw_text_ex(
                t,
                x * self.k,
                y * self.k,
                TextParams {
                    font: f.as_ref(),
                    font_size: (s * self.k).round() as u16,
                    color: c,
                    ..Default::default()
                },
            );
        });
    }
    fn fill(self, r: Rect, c: Color) {
        let r = self.bounds(r);
        draw_rectangle(r.x, r.y, r.w, r.h, c);
    }
    fn line(self, a: Vec2, b: Vec2, s: f32, c: Color) {
        draw_line(
            a.x * self.k,
            a.y * self.k,
            b.x * self.k,
            b.y * self.k,
            (s * self.k).max(1.),
            c,
        );
    }
    fn hit(self, r: Rect) -> bool {
        let (x, y) = mouse_position();
        self.bounds(r).contains(vec2(x, y))
    }
    fn clicked(self, r: Rect) -> bool {
        self.hit(r) && is_mouse_button_pressed(MouseButton::Left)
    }
    fn circle(self, x: f32, y: f32, r: f32, c: Color) {
        draw_circle(x * self.k, y * self.k, r * self.k, c);
    }
    fn frame(self, r: Rect, c: Color) {
        self.fill(r, c);
        let r = self.bounds(r);
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 1., Color::new(0.51, 0.52, 0.40, 0.62));
    }
    fn rule(self, x: f32, y: f32, w: f32) {
        self.line(
            vec2(x, y),
            vec2(x + w, y),
            1.,
            Color::new(0.68, 0.56, 0.35, 0.45),
        );
    }
    fn cmd(self, r: Rect, title: &str, key: &str, primary: bool, enabled: bool) -> bool {
        let hot = enabled && self.hit(r);
        let c = if hot {
            Color::new(0.25, 0.42, 0.35, 0.97)
        } else if primary {
            Color::new(0.17, 0.34, 0.27, 0.98)
        } else {
            MID
        };
        self.frame(r, c);
        if primary || hot {
            self.fill(Rect::new(r.x, r.y, 3., r.h), if hot { BRASS } else { JADE });
        }
        self.typefit(
            title,
            r.x + 13.,
            r.y + r.h * 0.5 + 5.,
            r.w - 25. - if key.is_empty() { 0. } else { 74. },
            16.,
            if enabled { PAPER } else { DULL },
        );
        if !key.is_empty() {
            self.text(
                key,
                r.x + r.w - self.text_w(key, 12.) - 11.,
                r.y + r.h * 0.5 + 5.,
                12.,
                BRASS,
            );
        }
        enabled && self.clicked(r)
    }
}

fn crest(u: Layout, x: f32, y: f32, r: f32, c: Color) {
    u.circle(x, y, r, Color::new(0.24, 0.38, 0.30, 0.93));
    for (a, b) in [
        (vec2(x, y - r + 4.), vec2(x + r - 4., y)),
        (vec2(x + r - 4., y), vec2(x, y + r - 4.)),
        (vec2(x, y + r - 4.), vec2(x - r + 4., y)),
        (vec2(x - r + 4., y), vec2(x, y - r + 4.)),
    ] {
        u.line(a, b, 1.4, c);
    }
    u.line(vec2(x - 5., y + 5.), vec2(x + 5., y - 5.), 2., PAPER);
    u.line(vec2(x - 7., y + 1.), vec2(x - 1., y + 7.), 1.2, PAPER);
}
fn card(u: Layout, r: Rect) {
    u.fill(
        Rect::new(r.x + 6., r.y + 8., r.w, r.h),
        Color::new(0.018, 0.027, 0.024, 0.4),
    );
    u.frame(r, SOOT);
    u.rule(r.x + 18., r.y + 12., r.w - 36.);
    for x in [r.x + 10., r.x + r.w - 10.] {
        u.circle(x, r.y + 12., 2., BRASS);
    }
}
fn banner(u: Layout, x: f32, y: f32, w: f32) {
    u.line(vec2(x, y), vec2(x + w, y), 1., BRASS);
    u.line(
        vec2(x + 5., y + 3.),
        vec2(x + w - 5., y + 3.),
        1.,
        Color::new(0.70, 0.55, 0.32, 0.33),
    );
}

pub fn title(menu: &mut Menu, interactive: bool) -> Click {
    atlas::reset_selection();
    workshop::reset();
    CHAPTER_ONE_LOG.set(false);
    SURVEY_LOG.set(false);
    CITY_LOG.set(None);
    VAULT_LOG.set(None);
    POST_LOG.set(None);
    shell::title(menu, interactive)
}

fn place(h: &Hero) -> &'static str {
    if lantern_vale::guild::at_board(h.at) {
        "Jade Pass Board"
    } else if h.at.distance(lantern_vale::trade::EXCHANGE) < 50. {
        "Jade Pass Exchange"
    } else if lantern_vale::kiln::in_ring(h.at) {
        "Cold Kiln · Reedbank"
    } else if workshop::local(h.at) {
        "Reedbank Works"
    } else if vault::contains(h.at) {
        "Lantern Vault"
    } else if city::contains(h.at) {
        "Moonwater Quay"
    } else if h.at.distance(world::SILVERPASS_LOOKOUT) < 42. {
        "Silverpass Lookout"
    } else if expedition::is_observatory(h.at) {
        "Windglass Observatory"
    } else if h.at.x >= 636. && h.at.x < world::RIVER_LEFT {
        "Jade Pass"
    } else if h.at.x < world::RIVER_LEFT {
        "Western Shrine"
    } else if (960. ..=1270.).contains(&h.at.x) && h.at.z < 265. {
        "Highland Springs"
    } else if h.at.z < 520. {
        "Iron Warden Camp"
    } else {
        "The Reed Road"
    }
}
const fn objective(q: Quest) -> Point {
    match q {
        Quest::Hunt(_) => Point::new(1138., 674.),
        Quest::Trial => world::CAMP,
        _ => world::ELDER,
    }
}
fn active_destination(quest: Quest, expedition: Expedition) -> Option<Point> {
    match (quest, expedition) {
        (Quest::Complete, Expedition::Complete) => None,
        (Quest::Complete, expedition) => Some(expedition.destination()),
        (quest, _) => Some(objective(quest)),
    }
}

fn tracks_quay(h: &Hero) -> bool {
    quay_tracking(h.quay, h.at)
}

fn quay_tracking(quay: Quay, at: Point) -> bool {
    quay.active() || (quay == Quay::Unstarted && city::contains(at))
}

fn tracks_vault(h: &Hero) -> bool {
    vault_tracking(h.expedition, h.vault, h.quay, h.at)
}

fn vault_tracking(e: Expedition, stage: Vault, quay: Quay, at: Point) -> bool {
    e == Expedition::Complete
        && stage != Vault::Complete
        && !quay.active()
        && (stage.active() || !quay_tracking(quay, at))
}

fn survey_destination(h: &Hero) -> Option<Point> {
    use lantern_vale::survey::{Site, Survey};
    if h.survey == Survey::Sun && h.expedition != Expedition::Complete {
        return active_destination(h.quest, h.expedition);
    }
    if h.survey == Survey::Unstarted && h.quay == Quay::Complete {
        return Some(Site::Desk.at());
    }
    h.survey.site().map(Site::at)
}

fn tracked_destination(h: &Hero) -> Option<Point> {
    if let Some(measure) = h.warden_measure.destination() {
        Some(measure)
    } else if h.kiln.active() {
        h.kiln.goal()
    } else if h.survey.active() {
        survey_destination(h)
    } else if tracks_vault(h) {
        Some(h.vault.destination())
    } else if tracks_quay(h) {
        Some(h.quay.destination())
    } else {
        h.patrol_remaining()
            .map(|role| role.patrol_home())
            .min_by(|a, b| h.at.distance(*a).total_cmp(&h.at.distance(*b)))
            .or_else(|| active_destination(h.quest, h.expedition))
    }
}

fn vault_tip(stage: Vault, at: Point) -> &'static str {
    let radius = if stage == Vault::Ward { 37. } else { 55. };
    let near = at.distance(stage.destination()) <= radius;
    match stage {
        Vault::Unstarted if near => "Press E to speak with the Vault Tender.",
        Vault::Unstarted => "Go northwest of the Western Shrine · Atlas M.",
        Vault::Ward if near => "Press E to raise the bronze ward.",
        Vault::Ward => "Go to the lever beyond the entrance · Atlas M.",
        Vault::Trial => "Cross: diagonal gap. Sweep: sidestep. Time G to open armor.",
        Vault::Claim if near => "Press E to claim the Ward Pendant.",
        Vault::Claim => "Return to the Vault Tender · Atlas M.",
        Vault::Complete => "Equip the Ward Pendant in Pack when out of combat.",
    }
}

fn quay_tip(q: Quay, at: Point) -> &'static str {
    let range = if q == Quay::Inspect { 46. } else { 56. };
    let near = at.distance(q.destination()) <= range;
    match q {
        Quay::Unstarted if near => "Press E to speak with Harbormaster Lian.",
        Quay::Unstarted => "Find Harbormaster Lian · Atlas M.",
        Quay::Inspect if near => "Press E to read the mooring ledger.",
        Quay::Inspect => "Go to the waterfront ledger · Atlas M.",
        Quay::Report if near => "Press E to report to Lian.",
        Quay::Report => "Return the ledger to Lian · Atlas M.",
        Quay::Complete => "Harbor contract complete; reward paid once.",
    }
}

fn expedition_progress(e: Expedition) -> usize {
    match e {
        Expedition::Dormant => 0,
        Expedition::Hunt => 1,
        Expedition::Attune => 2,
        Expedition::Claim => 3,
        Expedition::Complete => 4,
    }
}

fn expedition_tip(e: Expedition, at: Point) -> &'static str {
    let interact_range = if e == Expedition::Attune { 52. } else { 65. };
    let near = at.distance(e.destination()) <= interact_range;
    match e {
        Expedition::Dormant if near => "Press E to speak with Archivist Suyin.",
        Expedition::Dormant => "Cross the bridge, then head southeast · M.",
        Expedition::Hunt => "Read the wind-up · G guards · Space dodges.",
        Expedition::Attune if near => "Press E to relight the beacon.",
        Expedition::Attune => "Go to the beacon · M marks its position.",
        Expedition::Claim if near => "Press E to claim Windglass Resonance.",
        Expedition::Claim => "Return to Archivist Suyin · M.",
        Expedition::Complete => "Windglass Resonance stays with your character.",
    }
}

fn chapter_tip(quest: Quest, near_elder: bool, has_oath: bool) -> &'static str {
    match quest {
        Quest::Unstarted if near_elder => "Press E to speak with Elder Lin.",
        Quest::Unstarted => "WASD to move · M shows Elder Lin.",
        Quest::Hunt(_) => "Cross the bridge · J strikes · K uses your art.",
        Quest::Return if near_elder => "Press E to report the hunt to Elder Lin.",
        Quest::Return => "Cross back west · M marks Elder Lin.",
        Quest::Trial => "Watch the wind-up · G guards · Space dodges.",
        Quest::Claim if near_elder => "Press E to finish the chapter with Elder Lin.",
        Quest::Claim => "Return to Elder Lin · M marks the shrine.",
        Quest::Complete if !has_oath && near_elder => "Choose your oath in Pack · I.",
        Quest::Complete if !has_oath => "Return to Elder Lin to choose your oath.",
        Quest::Complete => "Your oath and equipment are in Pack · I.",
    }
}

pub fn message(title: &str, body: &str) {
    let u = Layout::screen();
    let r = u.fit(510., 104.);
    shell::panel(u, r);
    u.serif(title, r.x + 23., r.y + 43., 25., PAPER);
    u.typefit(body, r.x + 24., r.y + 74., r.w - 47., 15., DULL);
}

pub fn overlay_ui(
    o: Overlay,
    display: Display,
    hero: Option<&Hero>,
    online: bool,
    from_title: bool,
    saves_progress: bool,
    focus: usize,
) -> Intent {
    if o == Overlay::Map {
        return atlas_ui(hero, None);
    }
    if o == Overlay::Pack {
        return pack::panel(hero);
    }
    if o == Overlay::Mastery {
        return mastery::panel(hero);
    }
    let u = Layout::screen();
    draw_rectangle(
        0.,
        0.,
        screen_width(),
        screen_height(),
        Color::new(0.016, 0.025, 0.021, 0.58),
    );
    let r = u.fit(
        550.,
        if o == Overlay::Leave {
            260.
        } else if o == Overlay::Pause {
            430.
        } else if o == Overlay::Settings {
            506.
        } else if o == Overlay::Controls {
            535.
        } else {
            458.
        },
    );
    shell::panel(u, r);
    let show_survey = o == Overlay::Journal
        && hero.is_some_and(|h| h.quay == Quay::Complete || !h.survey.unstarted());
    if show_survey && is_key_pressed(KeyCode::S) {
        SURVEY_LOG.set(!SURVEY_LOG.get());
    }
    let survey_journal = show_survey && SURVEY_LOG.get();
    let chapter_finished = hero.is_some_and(|h| h.quest == Quest::Complete);
    let vault_journal = hero.is_some_and(|h| VAULT_LOG.get().unwrap_or_else(|| tracks_vault(h)));
    let quay_journal =
        !vault_journal && hero.is_some_and(|h| CITY_LOG.get().unwrap_or_else(|| tracks_quay(h)));
    let expedition_journal =
        chapter_finished && !CHAPTER_ONE_LOG.get() && !quay_journal && !vault_journal;
    let x = r.x + 26.;
    let y = r.y;
    let w = r.w - 52.;
    let post_journal = hero.is_some_and(|h| {
        POST_LOG.get().unwrap_or(
            h.post == lantern_vale::post::Post::Carry
                && h.at.distance(lantern_vale::post::MEI) < 330.,
        )
    });
    let (title, desc) = match o {
        Overlay::Pause => ("Campfire", "Traveler's menu"),
        Overlay::Leave => (
            "Leave the world?",
            if online && INVITED.get() {
                "The host saves your character. Keep the invitation to return."
            } else if saves_progress {
                "Your solo experience, journal and pack are saved automatically."
            } else {
                if online {
                    "Shared-world progress is not saved in a local slot."
                } else {
                    "Progress from this practice run is not saved."
                }
            },
        ),
        Overlay::Settings => (
            "Display & sound",
            "Changes apply immediately and are saved on this computer.",
        ),
        Overlay::Journal if hero.is_some_and(|h| h.kiln.active()) => {
            ("Journal", "Reedbank  /  The Cold Kiln")
        }
        Overlay::Journal if survey_journal => ("Journal", "Field commission  /  Valley survey"),
        Overlay::Journal if post_journal => ("Journal", "Jade Pass  /  Kingfisher Post"),
        Overlay::Journal if vault_journal => ("Journal", "Encounter  /  Lantern Vault"),
        Overlay::Journal if quay_journal => ("Journal", "Harbor contract  /  Moonwater Quay"),
        Overlay::Journal if expedition_journal => {
            ("Journal", "Expedition  /  Windglass Observatory")
        }
        Overlay::Journal => ("Journal", "Chapter One  /  The Lantern Oath"),
        Overlay::Activities
        | Overlay::Map
        | Overlay::Party
        | Overlay::Company
        | Overlay::Trade
        | Overlay::Works
        | Overlay::Mastery
        | Overlay::Pack
        | Overlay::Spoils => {
            unreachable!("handled above")
        }
        Overlay::Controls => ("Field guide", "Control the game with keyboard or mouse."),
    };
    let tag = match o {
        Overlay::Settings => "SYSTEM  /  PRESENTATION",
        Overlay::Journal => "ADVENTURE  /  QUESTS",
        Overlay::Controls => "SYSTEM  /  CONTROLS",
        _ => "TRAVELLER  /  CAMPFIRE",
    };
    shell::header(u, x, y, w, tag, title, desc);
    if shell::button(
        u,
        Rect::new(r.x + r.w - 70., y + 25., 45., 27.),
        "×",
        "",
        false,
        true,
    ) {
        return Intent::Close;
    }
    if o == Overlay::Journal
        && !survey_journal
        && !hero.is_some_and(|h| h.kiln.active())
        && !post_journal
        && u.cmd(
            Rect::new(r.right() - 177., y + 25., 97., 27.),
            "Local jobs",
            "",
            false,
            true,
        )
    {
        POST_LOG.set(Some(true));
    }
    let active = |row: usize| focus == row;
    let activate = |row: usize| active(row) && is_key_pressed(KeyCode::Enter);
    let button = |row: usize, text: &str, key: &str, enabled: bool| {
        shell::button(
            u,
            Rect::new(x, y + 131. + row as f32 * 49., w, 39.),
            text,
            key,
            active(row),
            enabled,
        ) || (enabled && activate(row))
    };
    match o {
        Overlay::Pause => {
            for (i, (text, key, event)) in [
                ("Resume", "ESC", Intent::Close),
                ("Display settings", "F10", Intent::Open(Overlay::Settings)),
                ("Controls", "F1", Intent::Open(Overlay::Controls)),
                ("World atlas", "M", Intent::Open(Overlay::Map)),
                (
                    "Return to character select",
                    "",
                    Intent::Open(Overlay::Leave),
                ),
            ]
            .into_iter()
            .enumerate()
            {
                if button(i, text, key, true) {
                    return event;
                }
            }
            u.typefit(
                if online && INVITED.get() {
                    "Host save active. The shared world is not paused."
                } else if online {
                    "Guest session. No save. The shared world is not paused."
                } else {
                    "Solo simulation is paused."
                },
                x,
                y + 403.,
                w,
                13.,
                DULL,
            );
        }
        Overlay::Leave => {
            if button(0, "Keep playing", "ESC", true) {
                return Intent::Back;
            }
            if button(1, "Leave world", "", true) {
                return Intent::Leave;
            }
        }
        Overlay::Settings => {
            let details = [
                (
                    "Window mode",
                    if display.fullscreen {
                        "Fullscreen"
                    } else {
                        "Windowed"
                    },
                    Intent::Fullscreen,
                ),
                ("Distance fog", display.fog.label(), Intent::Fog),
                (
                    "Graphics quality",
                    display.graphics_quality(),
                    Intent::Graphics,
                ),
                (
                    "Frame-rate counter",
                    if display.fps { "On" } else { "Off" },
                    Intent::Fps,
                ),
                (
                    "Sound effects",
                    if display.mute { "Muted" } else { "On" },
                    Intent::Mute,
                ),
                (
                    "Combat effects",
                    if display.quiet_effects {
                        "Reduced motion"
                    } else {
                        "Full"
                    },
                    Intent::QuietEffects,
                ),
                (
                    "Back",
                    "ESC",
                    if from_title {
                        Intent::Close
                    } else {
                        Intent::Back
                    },
                ),
            ];
            for (i, (title, value, act)) in details.into_iter().enumerate() {
                if button(i, title, value, true) {
                    return act;
                }
            }
            u.typefit(
                "Reduced motion keeps attacks and danger warnings visible.",
                x,
                y + 484.,
                w,
                13.,
                DULL,
            );
        }
        Overlay::Activities
        | Overlay::Map
        | Overlay::Party
        | Overlay::Company
        | Overlay::Trade
        | Overlay::Works
        | Overlay::Mastery
        | Overlay::Pack
        | Overlay::Spoils => {
            unreachable!("handled above")
        }
        Overlay::Journal => {
            if let Some(h) = hero {
                if h.kiln.active() {
                    u.serif("The Cold Kiln", x, y + 152., 27., PAPER);
                    u.typefit(h.kiln.objective(), x, y + 184., w, 18., JADE);
                    u.two_lines(h.kiln.clue(), x, y + 220., w, 15., DULL);
                    u.text("Reward: 190 XP and 70 silver", x, y + 275., 14., PAPER);
                    u.text("Paired clear: +24 Lantern Wolf XP", x, y + 303., 13., DULL);
                    if let Some(goal) = h.kiln.goal()
                        && (u.cmd(
                            Rect::new(x, y + 330., w, 40.),
                            "Walk to the next stop",
                            "ENTER",
                            true,
                            true,
                        ) || is_key_pressed(KeyCode::Enter))
                    {
                        return Intent::Navigate(goal);
                    }
                    return Intent::None;
                }
                use lantern_vale::survey::{self, Survey};
                if survey_journal {
                    u.serif(survey::NAME, x, y + 151., 27., PAPER);
                    let stage = h.survey.site().map_or(
                        if h.survey == Survey::Complete {
                            "Charter filed"
                        } else {
                            "Jade Survey Desk"
                        },
                        survey::Site::name,
                    );
                    u.typefit(stage, x, y + 181., w, 18., JADE);
                    u.two_lines(h.survey.clue(), x, y + 215., w, 15., DULL);
                    u.text("Commission: 180 XP and 76 silver", x, y + 271., 14., PAPER);
                    if let Some(goal) = survey_destination(h)
                        && (u.cmd(
                            Rect::new(x, y + 290., w, 40.),
                            "Walk to next stop",
                            "ENTER",
                            true,
                            true,
                        ) || is_key_pressed(KeyCode::Enter))
                    {
                        return Intent::Navigate(goal);
                    }
                    if u.cmd(
                        Rect::new(x, y + 399., w, 34.),
                        "Story journal",
                        "S",
                        false,
                        true,
                    ) {
                        SURVEY_LOG.set(false);
                    }
                    return Intent::None;
                }
                if show_survey
                    && u.cmd(
                        Rect::new(x, y + 94., (w * 0.47).min(178.), 27.),
                        "The Floodmarks",
                        "S",
                        false,
                        true,
                    )
                {
                    SURVEY_LOG.set(true);
                    return Intent::None;
                }
                if post_journal {
                    use lantern_vale::post::{Delivery, MEI, Post};
                    u.serif("Dry Linen", x, y + 157., 27., PAPER);
                    u.two_lines(h.post.journal(), x, y + 196., w, 15., DULL);
                    match h.post {
                        Post::Unstarted => {
                            if button(2, "Walk to Mei", "ENTER", true) {
                                return Intent::Navigate(MEI);
                            }
                        }
                        Post::Carry => {
                            if button(2, "Inn   /   8 silver + up to 2 tonics", "1", true)
                                || is_key_pressed(KeyCode::Key1)
                            {
                                return Intent::Navigate(Delivery::Inn.approach());
                            }
                            if button(3, "Dye House   /   18 silver", "2", true)
                                || is_key_pressed(KeyCode::Key2)
                            {
                                return Intent::Navigate(Delivery::Dyer.approach());
                            }
                            u.text(
                                "Only E at the recipient hands over the parcel.",
                                x,
                                y + 348.,
                                13.,
                                DULL,
                            );
                        }
                        Post::Complete(_) => u.text("DELIVERED", x, y + 300., 15., JADE),
                    }
                    if u.cmd(
                        Rect::new(x, y + 399., w, 34.),
                        "Main journal",
                        "",
                        false,
                        true,
                    ) {
                        POST_LOG.set(Some(false));
                    }
                    return Intent::None;
                }
                if vault_journal {
                    let stage = match h.vault {
                        Vault::Unstarted => 0,
                        Vault::Ward => 1,
                        Vault::Trial => 2,
                        Vault::Claim => 3,
                        Vault::Complete => 4,
                    };
                    let unlocked = h.expedition == Expedition::Complete;
                    for (i, (label, action)) in [
                        (
                            "Meet the Vault Tender",
                            "After completing Windglass Observatory",
                        ),
                        (
                            "Raise the bronze ward",
                            "Press E at the lever beyond the entrance",
                        ),
                        (
                            "Defeat the Vaultkeeper",
                            "Dodge the lines or parry at the gold mark",
                        ),
                        (
                            "Claim the Ward Pendant",
                            "Return to the Vault Tender and press E",
                        ),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let row = Rect::new(x, y + 132. + i as f32 * 48., w, 43.);
                        if i == stage && unlocked {
                            u.frame(row, MID);
                        }
                        u.circle(
                            row.x + 12.,
                            row.y + 17.,
                            5.,
                            if i < stage {
                                JADE
                            } else if i == stage && unlocked {
                                BRASS
                            } else {
                                KEY
                            },
                        );
                        u.text(
                            label,
                            row.x + 25.,
                            row.y + 19.,
                            16.,
                            if i <= stage && unlocked { PAPER } else { DULL },
                        );
                        u.typefit(action, row.x + 25., row.y + 35., row.w - 37., 11.5, DULL);
                    }
                    u.rule(x, y + 329., w);
                    u.typefit(
                        "Ward Pendant · 20% less telegraph damage, +2 qi on arts",
                        x,
                        y + 351.,
                        w,
                        13.,
                        BRASS,
                    );
                    u.typefit(
                        if unlocked {
                            vault_tip(h.vault, h.at)
                        } else {
                            "Locked · Finish Windglass Observatory first."
                        },
                        x,
                        y + 376.,
                        w,
                        13.,
                        PAPER,
                    );
                    let width = (w - 16.) / 3.;
                    if u.cmd(
                        Rect::new(x, y + 398., width, 34.),
                        "Main story",
                        "",
                        false,
                        true,
                    ) {
                        VAULT_LOG.set(Some(false));
                        CITY_LOG.set(Some(false));
                        CHAPTER_ONE_LOG.set(false);
                    }
                    if u.cmd(
                        Rect::new(x + width + 8., y + 398., width, 34.),
                        "Atlas",
                        "M",
                        true,
                        true,
                    ) {
                        atlas::select_vault();
                        return Intent::Open(Overlay::Map);
                    }
                    if u.cmd(
                        Rect::new(x + 2. * (width + 8.), y + 398., width, 34.),
                        "Gear",
                        "I",
                        false,
                        h.vault == Vault::Complete,
                    ) {
                        return Intent::Open(Overlay::Pack);
                    }
                    return Intent::None;
                }
                if quay_journal {
                    let stage = match h.quay {
                        Quay::Unstarted => 0,
                        Quay::Inspect => 1,
                        Quay::Report => 2,
                        Quay::Complete => 3,
                    };
                    for (i, (headline, note)) in [
                        ("Talk to Harbormaster Lian", "Start at the harbor plaza"),
                        (
                            "Inspect a mooring ledger",
                            "Read the ledger at the waterfront",
                        ),
                        ("Report to Lian", "Return to the harbor plaza"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let row = Rect::new(x, y + 132. + i as f32 * 49., w, 42.);
                        if i == stage {
                            u.frame(row, MID);
                        }
                        u.circle(
                            row.x + 12.,
                            row.y + 18.,
                            5.,
                            if i < stage {
                                JADE
                            } else if i == stage {
                                BRASS
                            } else {
                                KEY
                            },
                        );
                        u.text(
                            headline,
                            row.x + 26.,
                            row.y + 18.,
                            16.,
                            if i <= stage { PAPER } else { DULL },
                        );
                        u.typefit(note, row.x + 26., row.y + 34., row.w - 37., 11.5, DULL);
                    }
                    u.typefit(h.quay.label(), x, y + 312., w, 15., PAPER);
                    u.typefit(quay_tip(h.quay, h.at), x, y + 333., w, 13., DULL);
                    u.rule(x, y + 347., w);
                    u.typefit(
                        if h.quay == Quay::Complete {
                            "Paid · 24 silver and up to 2 trail tonics"
                        } else {
                            "One-time reward · 24 silver and up to 2 trail tonics"
                        },
                        x,
                        y + 371.,
                        w,
                        13.,
                        BRASS,
                    );
                    let half = (w - 10.) * 0.5;
                    if u.cmd(
                        Rect::new(x, y + 399., half, 34.),
                        "Main story",
                        "",
                        false,
                        true,
                    ) {
                        CITY_LOG.set(Some(false));
                    }
                    if u.cmd(
                        Rect::new(x + half + 10., y + 399., half, 34.),
                        "Atlas",
                        "M",
                        true,
                        true,
                    ) {
                        atlas::select_quay();
                        return Intent::Open(Overlay::Map);
                    }
                    return Intent::None;
                }
                if expedition_journal {
                    let stage = expedition_progress(h.expedition);
                    for (i, (label, action)) in [
                        ("Meet Archivist Suyin", "At the Observatory entrance"),
                        ("Defeat the Windglass Sentinel", "In the central court"),
                        ("Relight the beacon", "Press E at the beacon"),
                        ("Claim Windglass Resonance", "Return to Suyin and press E"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let row = Rect::new(x, y + 132. + i as f32 * 48., w, 43.);
                        if i == stage {
                            u.frame(row, MID);
                        }
                        u.circle(
                            row.x + 12.,
                            row.y + 17.,
                            5.,
                            if i < stage {
                                JADE
                            } else if i == stage {
                                BRASS
                            } else {
                                KEY
                            },
                        );
                        u.text(
                            label,
                            row.x + 25.,
                            row.y + 19.,
                            16.,
                            if i <= stage { PAPER } else { DULL },
                        );
                        u.typefit(action, row.x + 25., row.y + 35., row.w - 38., 12., DULL);
                    }
                    u.rule(x, y + 329., w);
                    u.typefit(
                        if h.expedition == Expedition::Complete {
                            "Resonance active · Permanent qi recovery: 2 → 3 per pulse."
                        } else {
                            "Reward · Windglass Resonance: permanent qi gain 2 → 3 per pulse."
                        },
                        x,
                        y + 352.,
                        w,
                        13.,
                        BRASS,
                    );
                    u.typefit(
                        expedition_tip(h.expedition, h.at),
                        x,
                        y + 376.,
                        w,
                        13.,
                        PAPER,
                    );
                    let third = (w - 24.) / 4.;
                    if u.cmd(
                        Rect::new(x, y + 398., third, 34.),
                        "Chapter I",
                        "",
                        false,
                        true,
                    ) {
                        CHAPTER_ONE_LOG.set(true);
                    }
                    if u.cmd(
                        Rect::new(x + third + 8., y + 398., third, 34.),
                        "Moonwater",
                        "",
                        false,
                        true,
                    ) {
                        CITY_LOG.set(Some(true));
                    }
                    if u.cmd(
                        Rect::new(x + 2. * (third + 8.), y + 398., third, 34.),
                        "Vault",
                        "",
                        false,
                        true,
                    ) {
                        VAULT_LOG.set(Some(true));
                    }
                    if u.cmd(
                        Rect::new(x + 3. * (third + 8.), y + 398., third, 34.),
                        "Atlas",
                        "M",
                        true,
                        true,
                    ) {
                        return Intent::Open(Overlay::Map);
                    }
                    return Intent::None;
                }
                let state = match h.quest {
                    Quest::Unstarted => 0,
                    Quest::Hunt(_) => 1,
                    Quest::Return => 2,
                    Quest::Trial => 3,
                    Quest::Claim => 4,
                    Quest::Complete => 5,
                };
                for (i, text) in [
                    "Speak with Elder Lin",
                    "Defeat the Reed Raiders",
                    "Report back to Elder Lin",
                    "Defeat the Iron Warden",
                    "Return to light the lantern",
                ]
                .into_iter()
                .enumerate()
                {
                    let yp = y + 151. + i as f32 * 39.;
                    u.circle(
                        x + 9.,
                        yp - 5.,
                        6.,
                        if i < state {
                            JADE
                        } else if i == state {
                            BRASS
                        } else {
                            KEY
                        },
                    );
                    u.text(
                        text,
                        x + 24.,
                        yp,
                        16.,
                        if i <= state { PAPER } else { DULL },
                    );
                    if i == state
                        && let Quest::Hunt(n) = h.quest
                    {
                        u.text(&format!("{n}/3"), x + w - 41., yp, 15., BRASS);
                    }
                }
                u.typefit(&h.quest.objective(), x, y + 348., w, 15., BRASS);
                u.typefit(
                    chapter_tip(
                        h.quest,
                        h.at.distance(world::ELDER) <= 75.,
                        h.oath.is_some(),
                    ),
                    x,
                    y + 373.,
                    w,
                    13.,
                    PAPER,
                );
                if chapter_finished {
                    let half = (w - 10.) * 0.5;
                    if u.cmd(
                        Rect::new(x, y + 398., half, 34.),
                        "Windglass journal",
                        "",
                        true,
                        true,
                    ) {
                        CHAPTER_ONE_LOG.set(false);
                    }
                    if u.cmd(
                        Rect::new(x + half + 10., y + 398., half, 34.),
                        "Oath in Pack",
                        "I",
                        false,
                        true,
                    ) {
                        return Intent::Open(Overlay::Pack);
                    }
                    return Intent::None;
                }
                let half = (w - 10.) * 0.5;
                if u.cmd(
                    Rect::new(x, y + 399., half, 34.),
                    "Kingfisher Post",
                    "",
                    false,
                    true,
                ) {
                    POST_LOG.set(Some(true));
                }
                if u.cmd(
                    Rect::new(x + half + 10., y + 399., half, 34.),
                    "Moonwater Quay",
                    "",
                    false,
                    true,
                ) {
                    CITY_LOG.set(Some(true));
                }
            } else {
                u.text(
                    "Enter a world to open your journal.",
                    x,
                    y + 155.,
                    17.,
                    DULL,
                );
            }
        }
        Overlay::Controls => {
            for (i, (key, text)) in [
                ("WASD / arrows", "Move relative to the camera"),
                ("Left-click ground", "Walk to that point"),
                (
                    "Left-click a character",
                    "Target a foe or inspect another player",
                ),
                ("Right-drag", "Rotate the camera"),
                (
                    "J / K / H / Space",
                    "Strike / school art / second art / dash",
                ),
                ("G", "Time a guard as the hit lands (costs 12 qi)"),
                (
                    "E / R / N",
                    "Talk or trade / tonic / wolf aid (Shift+N: Ward)",
                ),
                ("Q / F / wheel / V", "Orbit / zoom / camera height"),
                ("C", "Inspect character / return to play"),
                ("M / L / Tab", "Map / journal / lock target"),
                ("B / I", "Mastery / equipment pack"),
                (
                    "Shift+I / Shift+J",
                    "Loot bag / chase and strike nearby enemies",
                ),
                ("F10 / F11", "Display settings / fullscreen"),
                ("Enter / F9 / O / F7", "Chat / party / trade / company"),
                ("F4 / P", "Reed Crossing: walk to stop / preview route"),
                ("F5 / F6", "Hunt / workshop · Z heal · X deliver to Wen"),
            ]
            .into_iter()
            .enumerate()
            {
                let yp = y + 139. + i as f32 * 24.;
                u.text(key, x, yp, 14., BRASS);
                u.typefit(text, x + 167., yp, w - 170., 15., PAPER);
                u.rule(x, yp + 8., w);
            }
        }
    }
    Intent::None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn graphics_presets_read_old_settings_and_respect_the_safe_launcher() {
        let mut display: Display = serde_json::from_str(r#"{"economy":true,"mute":true}"#).unwrap();
        assert_eq!(display.graphics_quality(), "Low");
        assert!(!display.cinematic_enabled());
        display.apply_graphics_flags(false, true);
        assert_eq!(display.graphics_quality(), "Cinematic");
        assert!(display.cinematic_enabled() && display.mute);
        let saved: Display =
            serde_json::from_str(&serde_json::to_string(&display).unwrap()).unwrap();
        assert_eq!(saved.graphics_quality(), "Cinematic");
        display.cycle_graphics();
        assert_eq!(display.graphics_quality(), "Low");
        display.cycle_graphics();
        assert_eq!(display.graphics_quality(), "Enhanced");
        display.cycle_graphics();
        assert_eq!(display.graphics_quality(), "Cinematic");
        display.apply_graphics_flags(true, true);
        assert_eq!(display.graphics_quality(), "Low");
        assert!(!display.cinematic_enabled());
    }

    #[test]
    fn title_and_overlay_fit_laptop_compact_ultrawide_and_tiny_windows() {
        for (w, h) in [
            (640., 480.),
            (800., 600.),
            (1366., 768.),
            (1920., 1080.),
            (3440., 1440.),
            (320., 220.),
        ] {
            let u = Layout::new(w, h);
            let r = u.bounds(u.fit(550., 570.));
            assert!(r.x >= 0. && r.y >= 0. && r.x + r.w <= w + 0.1 && r.y + r.h <= h + 0.1);
            let title = u.bounds(shell::title_rect(u));
            assert!(
                title.x >= 0.
                    && title.y >= 0.
                    && title.x + title.w <= w + 0.1
                    && title.y + title.h <= h + 0.1,
                "title would clip at {w}x{h}"
            );
        }
    }
    #[test]
    fn chapter_tips_switch_to_interaction_when_the_player_reaches_elder_lin() {
        assert!(chapter_tip(Quest::Unstarted, false, false).contains("WASD"));
        assert!(chapter_tip(Quest::Unstarted, true, false).contains("Press E"));
        assert!(chapter_tip(Quest::Hunt(2), false, false).contains("Cross the bridge"));
        assert!(chapter_tip(Quest::Trial, false, false).contains("G guards"));
        assert!(chapter_tip(Quest::Complete, true, false).contains("Pack"));
        assert!(chapter_tip(Quest::Complete, false, false).contains("Return to Elder Lin"));
    }
    #[test]
    fn expedition_pointers_and_tips_follow_authoritative_stage() {
        let far = Point::new(600., 698.);
        assert_eq!(
            active_destination(Quest::Hunt(0), Expedition::Dormant),
            Some(objective(Quest::Hunt(0)))
        );
        for e in [
            Expedition::Dormant,
            Expedition::Hunt,
            Expedition::Attune,
            Expedition::Claim,
        ] {
            assert_eq!(
                active_destination(Quest::Complete, e),
                Some(e.destination())
            );
        }
        assert_eq!(
            active_destination(Quest::Complete, Expedition::Complete),
            None
        );
        assert!(expedition_tip(Expedition::Dormant, far).contains("southeast"));
        assert!(expedition_tip(Expedition::Dormant, expedition::KEEPER).contains("Press E"));
        assert!(expedition_tip(Expedition::Attune, expedition::BEACON).contains("Press E"));
        assert!(expedition_tip(Expedition::Claim, expedition::KEEPER).contains("Resonance"));
    }
    #[test]
    fn quay_hints_match_real_interact_radius_and_tracking() {
        assert!(!quay_tracking(Quay::Unstarted, world::SPAWN));
        assert!(quay_tracking(Quay::Unstarted, city::ENTRY));
        assert!(quay_tracking(Quay::Inspect, world::SPAWN));
        assert!(!quay_tracking(Quay::Complete, city::DOCK));
        assert!(quay_tip(Quay::Inspect, city::DOCK).contains("Press E"));
        assert!(
            !quay_tip(Quay::Inspect, Point::new(city::DOCK.x + 47., city::DOCK.z))
                .contains("Press E")
        );
        assert!(quay_tip(Quay::Report, city::STEWARD).contains("Press E"));
    }

    #[test]
    fn vault_tracking_requires_windglass_and_preserves_active_harbor_jobs() {
        assert!(!vault_tracking(
            Expedition::Claim,
            Vault::Unstarted,
            Quay::Complete,
            vault::KEEPER
        ));
        assert!(vault_tracking(
            Expedition::Complete,
            Vault::Unstarted,
            Quay::Complete,
            world::SPAWN
        ));
        assert!(!vault_tracking(
            Expedition::Complete,
            Vault::Unstarted,
            Quay::Inspect,
            vault::KEEPER
        ));
        assert!(vault_tracking(
            Expedition::Complete,
            Vault::Claim,
            Quay::Complete,
            vault::KEEPER
        ));
        assert!(!vault_tracking(
            Expedition::Complete,
            Vault::Complete,
            Quay::Complete,
            vault::KEEPER
        ));
        assert!(vault_tip(Vault::Claim, vault::KEEPER).contains("Press E"));
        assert!(vault_tip(Vault::Ward, vault::LEVER).contains("Press E"));
        assert!(
            !vault_tip(
                Vault::Ward,
                Point::new(vault::LEVER.x + 38., vault::LEVER.z)
            )
            .contains("Press E")
        );
    }
    #[test]
    fn wardrobes_cycle_independently_without_touching_equipment() {
        use lantern_vale::gear::Gear;
        let mut settings = Display::default();
        let mut seen = Vec::new();
        for _ in 0..5 {
            settings.next_style(world::School::MistFan);
            seen.push(
                settings
                    .style(world::School::MistFan)
                    .appearance(Gear::Traveler),
            );
        }
        assert_eq!(seen, Gear::ALL);
        settings.next_style(world::School::MistFan);
        assert_eq!(
            settings
                .style(world::School::MistFan)
                .appearance(Gear::Ironbark),
            Gear::Ironbark
        );
        assert_eq!(settings.style(world::School::JadeBlade), Wardrobe::Equipped);
        assert_eq!(
            settings.style(world::School::StoneStaff),
            Wardrobe::Equipped
        );
    }

    #[test]
    fn fog_off_is_the_default_and_settings_round_trip() {
        assert_eq!(Display::default().fog.factor(), 0.);
        let s = Display {
            fog: Fog::Light,
            fullscreen: true,
            economy: true,
            cinematic: false,
            fps: true,
            mute: true,
            quiet_effects: true,
            wardrobes: [Wardrobe::Cinnabar, Wardrobe::Iron, Wardrobe::Silk],
        };
        let b = serde_json::to_vec(&s).unwrap();
        assert_eq!(serde_json::from_slice::<Display>(&b).unwrap(), s);
        assert_eq!(s.fog.cycle().cycle(), Fog::Off);
        assert_eq!(
            serde_json::from_str::<Display>("{}").unwrap(),
            Display::default()
        );
    }
}

pub use hud::waygate_arrival;
