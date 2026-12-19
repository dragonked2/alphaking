//! Replies are a view of the most recent world notice, not a second quest
//! state machine. Only the server handles TALK, payment and delivery. Choosing
//! a destination here pins the atlas; it never commits a parcel or buys stock.
use super::super::atlas;
use super::{
    BRONZE, HAIRLINE, Hero, HudEvent, HudLayout, INK, INK_LIGHT, IVORY, Layout, Overlay, Point,
    Quest, SILK, SOFT, School, TALK, centered, opacity, polygon, rule, title_width, wash, world,
};
use lantern_vale::post::{self, Delivery, Post};
use macroquad::prelude::*;
use std::cell::RefCell;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Speaker {
    Lin,
    Wen,
    Mei,
    Ren,
}

impl Speaker {
    fn hear(text: &str) -> Option<Self> {
        if text.starts_with("Elder Lin:") || text.starts_with("Lantern Keeper earned.") {
            Some(Self::Lin)
        } else if text.starts_with("Merchant Wen:") {
            Some(Self::Wen)
        } else if text.starts_with("Mei:") {
            Some(Self::Mei)
        } else if text.starts_with("Keeper Ren:") {
            Some(Self::Ren)
        } else {
            None
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Lin => "Elder Lin",
            Self::Wen => "Merchant Wen",
            Self::Mei => "Mei",
            Self::Ren => "Keeper Ren",
        }
    }
    fn nearby(self, at: Point) -> bool {
        match self {
            Self::Lin => at.distance(world::ELDER) <= 75.,
            Self::Wen => at.distance(world::TRADER) <= 64.,
            Self::Mei => at.distance(post::MEI) <= post::TALK_RANGE,
            Self::Ren => at.distance(post::REN) <= post::TALK_RANGE,
        }
    }
}

pub(super) fn is_reply(text: &str) -> bool {
    Speaker::hear(text).is_some()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Choice {
    Ask,
    Journal,
    Pack,
    Route(Delivery),
    Guide(Point),
    Close,
}

struct Page<'a> {
    words: [&'a str; 2],
    buttons: [(&'static str, Choice); 2],
}
fn page(who: Speaker, h: &Hero, asked: bool) -> Page<'_> {
    use Choice::*;
    let question = |words, answer, ask, second| Page {
        words: if asked { answer } else { words },
        buttons: [(if asked { "Back" } else { ask }, Ask), second],
    };
    let pack = ("Open pack", Pack);
    let log = ("Journal", Journal);
    match who {
        Speaker::Lin if h.quest == Quest::Complete => question(
            [
                "Tonight the valley lights its lantern. The next choice is yours.",
                "Here at the shrine, take an oath in your pack.",
            ],
            [
                "Vanguard adds 4 damage to strikes and arts.",
                "Wayfarer gives you 24 more health. Choose in your pack.",
            ],
            "Which oath?",
            pack,
        ),
        Speaker::Lin if h.quest == Quest::Trial => question(
            [
                "The bridge is ours again. Rest here before you head north.",
                "The Iron Warden still bars the road beyond the river.",
            ],
            [
                "Watch his feet. When he plants them, expect a sweep.",
                "Tap G before impact or use Space to dodge clear.",
            ],
            "How to guard?",
            log,
        ),
        Speaker::Lin => question(
            if h.patrol_marks.is_some() {
                [
                    "We hung no lantern on Reed Bridge last night.",
                    "Drive off the Cutter, Lancer and Sapper on the east bank.",
                ]
            } else {
                [
                    "Three raiders stopped our tea carts at Reed Bridge.",
                    "Send them running. I’ll keep the kettle on.",
                ]
            },
            match h.school {
                School::JadeBlade => [
                    "Stay close. Three quick strikes finish the sequence.",
                    "J strikes. K uses Crescent Cut on nearby foes.",
                ],
                School::MistFan => [
                    "Keep a little road between you and the raiders.",
                    "Lock a target with Tab, then press K for Moonshot.",
                ],
                School::StoneStaff => [
                    "Let them come to you. Guard with G just before impact.",
                    "Press K for Runic Bell when you need to recover.",
                ],
            },
            "Any advice?",
            log,
        ),
        Speaker::Mei if h.post == Post::Carry => Page {
            words: [
                "One dry parcel left. Ren needs bedding; Wen needs vat covers.",
                "Ren offers 8 silver and up to two tonics. Wen offers 18 silver.",
            ],
            buttons: [
                ("Map to Ren", Route(Delivery::Inn)),
                ("Map to Wen", Route(Delivery::Dyer)),
            ],
        },
        Speaker::Mei => question(
            match h.post {
                Post::Complete(Delivery::Inn) => [
                    "Ren hung a lamp in the upstairs window last night.",
                    "That means every bed was taken. Every one was dry.",
                ],
                _ => [
                    "Wen sent me this blue thread. His dye vats survived.",
                    "By morning the whole street will be hung with silk.",
                ],
            },
            [
                "Floodwater rose past the third step of the post.",
                "I saved one parcel. You made sure it counted.",
            ],
            "What happened?",
            log,
        ),
        Speaker::Ren => question(
            if h.post == Post::Complete(Delivery::Inn) {
                [
                    "Six travelers can sleep dry tonight, thanks to you.",
                    "The inn pays 8 silver and up to two tonics for the linen.",
                ]
            } else {
                [
                    "The river sent me guests, then took the bedding.",
                    "There’s hot tea by the stove. Help yourself.",
                ]
            },
            [
                "The post is east along the market street.",
                "Mei has been drying parcels since the river rose.",
            ],
            "Where’s Mei?",
            pack,
        ),
        Speaker::Wen => {
            // A server receipt keeps its original price even when the road
            // changes while the conversation remains open. The E prompt below
            // this panel independently quotes the next purchase.
            let receipt = h.notice.strip_prefix("Merchant Wen: ").unwrap_or(&h.notice);
            let words = if h.notice.starts_with("Merchant Wen: That linen") {
                [
                    "Get that linen over the vats before the rain returns!",
                    "Eighteen silver for the delivery. Tell Mei I owe her.",
                ]
            } else if h.notice.starts_with("Merchant Wen: One trail tonic.") {
                [receipt, "Keep it upright. Ginger stains worse than indigo."]
            } else if h.tonics >= 9 {
                [
                    "Nine bottles? You’ll jingle all the way to the pass.",
                    "Your pack is full. Keep your silver for now.",
                ]
            } else {
                [
                    receipt,
                    "Come back when there’s a little more weight to it.",
                ]
            };
            question(
                words,
                [
                    "Ginger, dried plum, and one secret I keep to myself.",
                    "Press R when hurt. A tonic restores up to 55 health.",
                ],
                "What’s in it?",
                pack,
            )
        }
    }
}

#[derive(Default)]
struct Conversation {
    hero: u64,
    notice: String,
    origin: Option<Point>,
    asked: bool,
    pending: Option<Choice>,
}
impl Conversation {
    // Movement, danger, or a different UI ends the exchange. A notice can live
    // on the server indefinitely; walking back must not replay an old receipt.
    fn observe(&mut self, h: &Hero, interactive: bool, talk: bool) -> Option<Speaker> {
        let changed = self.hero != h.id || self.notice != h.notice;
        if changed {
            self.hero = h.id;
            self.notice.clone_from(&h.notice);
            self.origin = None;
            self.pending = None;
        }
        let who = Speaker::hear(&h.notice)?;
        if !interactive || h.threatened || !who.nearby(h.at) {
            self.origin = None;
            self.pending = None;
            return None;
        }
        if changed || talk {
            self.origin = Some(h.at);
            self.asked = false;
        } else if self.origin.is_some_and(|p| p.distance(h.at) > 9.) {
            self.origin = None;
            self.pending = None;
        }
        self.origin.map(|_| who)
    }
}
thread_local! {static SPEECH: RefCell<Conversation> = RefCell::new(Conversation::default());}

pub(super) fn lin_speaking(h: &Hero) -> bool {
    active() && Speaker::hear(&h.notice) == Some(Speaker::Lin)
}

pub fn active() -> bool {
    SPEECH.with(|s| s.borrow().origin.is_some())
}

pub fn dismiss() {
    SPEECH.with(|s| {
        let mut speech = s.borrow_mut();
        speech.origin = None;
        speech.pending = None;
    });
}

#[derive(Clone, Copy)]
struct Sheet {
    body: Rect,
    buttons: [Rect; 3],
    small: bool,
}

impl Sheet {
    fn layout(g: HudLayout) -> Self {
        let w = (g.u.w - 28.).min(640.);
        let small = w < 539. || g.u.h < 430.;
        let height = if small { 101. } else { 124. };
        let body = Rect::new((g.u.w - w) * 0.5, g.notice.y - height - 5., w, height);
        let by = body.bottom() - if small { 28. } else { 34. };
        let span = (body.w - 28.) / 3.;
        let buttons = std::array::from_fn(|i| {
            Rect::new(
                body.x + 14. + span * i as f32,
                by,
                span - 3.,
                if small { 23. } else { 28. },
            )
        });
        Self {
            body,
            buttons,
            small,
        }
    }
}

fn button(u: Layout, r: Rect, key: &str, label: &str, small: bool) -> bool {
    let hot = u.hit(r);
    if hot {
        u.fill(r, INK_LIGHT);
    }
    let size = if small { 11.5 } else { 13. };
    let kw = u.text_w(key, size) + 10.;
    let x = r.center().x - (kw + 7. + u.text_w(label, size)) * 0.5;
    let y = r.center().y;
    u.fill(
        Rect::new(x, y - 9., kw, 18.),
        if hot { SILK } else { opacity(BRONZE, 0.32) },
    );
    centered(
        u,
        key,
        x + kw * 0.5,
        y + size * 0.35,
        size,
        if hot { INK } else { SILK },
    );
    u.text(label, x + kw + 7., y + size * 0.35, size, IVORY);
    hot && u.clicked(r)
}

fn panel(g: HudLayout, who: Speaker, h: &Hero, page: &Page) -> Option<Choice> {
    let u = g.u;
    let next = super::oath::departure(h).filter(|_| who == Speaker::Lin);
    let mut sheet = Sheet::layout(g);
    let separate_guide = next.is_some() && sheet.body.w < 595.;
    // Lin uses the vacant context row instead of covering the actors. All
    // four choices share a line unless the measured sheet is too narrow.
    if who == Speaker::Lin && !separate_guide {
        let dy = g.deck.y - 13. - sheet.body.bottom();
        sheet.body.y += dy;
        for slot in &mut sheet.buttons {
            slot.y += dy;
        }
    }
    let b = sheet.body;
    let small = sheet.small;
    wash(u, b, 32., 9., INK);
    rule(u, b.x + 9., b.y, b.w - 18., opacity(BRONZE, 0.84));
    for dx in [b.x + 9., b.right() - 9.] {
        polygon(u, vec2(dx, b.y), 4, 2.8, 0., SILK);
    }
    let left = b.x + 19.;
    let top = b.y + if small { 19. } else { 23. };
    let accent = match who {
        Speaker::Lin | Speaker::Ren => SILK,
        _ => Color::new(0.66, 0.89, 0.79, 1.),
    };
    if who == Speaker::Lin && !small {
        super::oath::seal(u, vec2(left + 5., top - 7.), accent);
    } else {
        polygon(u, vec2(left + 5., top - 5.), 4, 6., 0., accent);
        polygon(u, vec2(left + 5., top - 5.), 4, 3., 0., INK);
    }
    let heading = if small { 16. } else { 19. };
    u.serif(who.name(), left + 20., top, heading, accent);
    let detail = match who {
        Speaker::Lin => match h.quest {
            Quest::Hunt(n) if h.patrol_marks.is_some() => {
                format!("Reed Bridge   ·   {} / 3 captains", n.min(3))
            }
            Quest::Trial if h.notice.starts_with("Elder Lin: The bridge is ours") => {
                "Bridge cleared   ·   40 silver   ·   115 XP".into()
            }
            Quest::Complete
                if h.notice.starts_with("Elder Lin: Tonight")
                    || h.notice.starts_with("Lantern Keeper earned.") =>
            {
                "Lantern Keeper   ·   80 silver   ·   180 XP".into()
            }
            _ => "Western Shrine".into(),
        },
        Speaker::Mei => "Kingfisher Post".to_string(),
        Speaker::Ren | Speaker::Wen => format!("{} silver   ·   {} / 9 tonics", h.coins, h.tonics),
    };
    let right = b.right() - 19.;
    let line = left + 20. + title_width(u, who.name(), heading) + 13.;
    let size = if u.text_w(&detail, 12.) <= right - line {
        12.
    } else {
        11.
    };
    let dx = right - u.text_w(&detail, size);
    if line < dx - 11. {
        rule(u, line, top - 5., dx - 11. - line, HAIRLINE);
    }
    u.text(&detail, dx, top - 1., size, SOFT);
    for (i, text) in page.words.iter().enumerate() {
        let max = right - left;
        let y = top
            + if small {
                21. + 17. * i as f32
            } else {
                25. + 20. * i as f32
            };
        let desired = if small { 13.5 } else { 15. };
        let size = desired * (max / u.text_w(text, desired)).min(1.);
        u.text(text, left, y, size, IVORY);
    }
    rule(u, left, sheet.buttons[0].y - 4., right - left, HAIRLINE);
    let mut picked = None;
    for (i, (name, choice)) in [
        page.buttons[0],
        page.buttons[1],
        ("Farewell", Choice::Close),
    ]
    .into_iter()
    .enumerate()
    {
        let (key, code) = [
            ("1", KeyCode::Key1),
            ("2", KeyCode::Key2),
            ("Enter", KeyCode::Enter),
        ][i];
        let mut slot = sheet.buttons[i];
        if next.is_some() && !separate_guide {
            let width = (b.w - 28.) / 4.;
            slot.x = b.x + 14. + width * i as f32;
            slot.w = width - 3.;
        }
        if button(u, slot, key, name, small || next.is_some()) || is_key_pressed(code) {
            picked = Some(choice);
        }
    }
    if let Some(goal) = next {
        let slot = if separate_guide {
            let width = 152.;
            Rect::new((u.w - width) * 0.5, g.notice.y + 1., width, 28.)
        } else {
            let width = (b.w - 28.) / 4.;
            Rect::new(
                b.right() - 14. - width,
                sheet.buttons[0].y,
                width - 3.,
                sheet.buttons[0].h,
            )
        };
        u.fill(slot, INK_LIGHT);
        rule(u, slot.x, slot.bottom() - 1., slot.w, opacity(accent, 0.74));
        let name = if h.quest == Quest::Trial {
            "To the camp"
        } else {
            "To the bridge"
        };
        if button(u, slot, "P", name, true) || is_key_pressed(KeyCode::P) {
            picked = Some(Choice::Guide(goal));
        }
    }
    picked
}

pub(super) fn draw(g: HudLayout, h: &Hero, interactive: bool, out: &mut HudEvent) {
    SPEECH.with(|cache| {
        let mut state = cache.borrow_mut();
        let talk = is_key_pressed(KeyCode::E) || out.action & TALK != 0;
        let Some(who) = state.observe(h, interactive && out.open.is_none(), talk) else {
            return;
        };
        // Defer opening a new overlay by one frame so the click that chose an
        // answer cannot also click a control behind it (especially a map pin).
        if let Some(choice) = state.pending.take() {
            match choice {
                Choice::Pack => out.open = Some(Overlay::Pack),
                Choice::Journal => super::open_log(out),
                Choice::Route(to) if h.post == Post::Carry => {
                    atlas::select_recipient(to);
                    out.open = Some(Overlay::Map);
                }
                _ => {}
            }
            state.origin = None;
            return;
        }
        let entry = page(who, h, state.asked);
        match panel(g, who, h, &entry) {
            Some(Choice::Ask) => state.asked = !state.asked,
            Some(Choice::Close) => state.origin = None,
            Some(Choice::Guide(goal)) => {
                out.guide = Some(super::super::GuideAction::Route(goal));
                state.origin = None;
            }
            action => state.pending = action,
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Input, World};

    #[test]
    fn actual_elder_reply_opens_only_after_talk_and_cannot_replay_on_approach() {
        let mut w = World::new();
        let id = w.join("Walker", School::JadeBlade).unwrap();
        w.start_adventure(id);
        let hero = |w: &World| w.view(id).heroes.remove(0);
        let mut c = Conversation::default();
        assert_eq!(c.observe(&hero(&w), true, false), None);
        w.input(
            id,
            Input {
                actions: TALK,
                ..Default::default()
            },
        );
        w.step();
        let mut h = hero(&w);
        assert_eq!(c.observe(&h, true, false), Some(Speaker::Lin));
        assert_eq!(h.quest, Quest::Hunt(0));
        assert_ne!(
            page(Speaker::Lin, &h, true).words,
            page(Speaker::Lin, &h, false).words
        );
        h.at = world::SPAWN;
        assert_eq!(c.observe(&h, true, false), None);
        h.at = world::CHAPTER_START;
        assert_eq!(c.observe(&h, true, false), None);
        assert_eq!(c.observe(&h, true, true), Some(Speaker::Lin));
        assert_eq!(c.observe(&h, false, false), None);
        assert_eq!(c.observe(&h, true, false), None);
    }

    #[test]
    fn wen_keeps_the_receipt_not_the_new_market_price() {
        let mut w = World::new();
        let id = w.join("Walker", School::JadeBlade).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        h.at = world::TRADER;
        h.coins = 25;
        h.notice = "Merchant Wen: One trail tonic. 5 silver.".into();
        let price_spike = lantern_vale::road_event::RoadEvent {
            phase: lantern_vale::road_event::RoadPhase::Shortage,
            ..Default::default()
        };
        let reply = page(Speaker::Wen, &h, false);
        assert!(reply.words[0].contains("5 silver"));
        assert!(
            super::super::interaction(&h, &price_spike)
                .unwrap()
                .contains("11 silver")
        );
        assert_eq!(reply.buttons[0].1, Choice::Ask);
        assert_eq!(reply.buttons[1].1, Choice::Pack);
    }

    #[test]
    fn mei_routes_are_choices_not_transactions() {
        let mut w = World::new();
        let id = w.join("Walker", School::MistFan).unwrap();
        w.start_market_preview(id);
        w.input(
            id,
            Input {
                actions: TALK,
                ..Default::default()
            },
        );
        w.step();
        let h = w.view(id).heroes.remove(0);
        assert_eq!(h.post, Post::Carry);
        let reply = page(Speaker::Mei, &h, false);
        assert_eq!(reply.buttons[0].1, Choice::Route(Delivery::Inn));
        assert_eq!(reply.buttons[1].1, Choice::Route(Delivery::Dyer));
        assert_eq!(w.progress(id).unwrap().post, Post::Carry);
    }

    #[test]
    fn panel_keeps_prompts_and_objectives_clear_at_small_and_full_sizes() {
        for (w, h) in [
            (320., 220.),
            (640., 360.),
            (800., 600.),
            (1280., 720.),
            (1920., 1080.),
            (3840., 2160.),
        ] {
            let g = HudLayout::for_size(w, h);
            let sheet = Sheet::layout(g);
            let body = sheet.body;
            assert!(body.y >= g.quest.bottom() && body.bottom() < g.notice.y);
            assert!(body.x > 0. && body.right() < g.u.w);
            for r in sheet.buttons {
                assert!(body.contains(r.center()));
                assert!(r.bottom() <= body.bottom());
            }
        }
    }
}
