//! Read-only window onto server chat. No optimistic echoes, synthesized
//! announcements or guessed sender identity (two players may share a name).
use super::*;
use lantern_vale::world::{CHAT_CHARS, ChatLine};

const LEADING: f32 = 16.;
const HEADER: f32 = 24.;
const INPUT: f32 = 28.;
const TEXT: f32 = 12.5;
const WARNING: Color = Color::new(1., 0.68, 0.55, 1.);

#[derive(Clone, Copy)]
struct Window {
    area: Rect,
    rows: usize,
    header: bool,
}
fn layout(g: HudLayout, typing: bool, lines: usize) -> Window {
    let x = g.location.x;
    let left_space = g.notice.x.min(g.auto.x) - x - 10.;
    // Beside the prompt on desktop, above it on narrow monitors. The combat
    // bar and objective stay in the same place as the conversation grows.
    let beside = left_space >= 220. && !g.compact;
    let width = if beside {
        left_space.min(336.)
    } else {
        (g.u.w * 0.46).min(281.)
    };
    let bottom = if beside {
        g.location.y - 9.
    } else if g.u.h >= 405. {
        // A two-line host receipt can appear above the contextual E prompt.
        g.notice.y - 51.
    } else {
        g.notice.y - 8.
    };
    // The private social ribbon has one optional invitation line.
    let below_party = g.player.bottom() + 51.;
    let top = if x + width > g.encounter.x {
        g.encounter.bottom().max(below_party) + 6.
    } else {
        below_party + 6.
    };
    let entry = if typing { INPUT } else { 0. };
    let header = bottom - top >= HEADER + entry;
    let base = entry + if header { HEADER } else { 0. };
    let limit = if typing {
        8
    } else if beside {
        5
    } else {
        3
    };
    let rows = lines
        .min(limit)
        .min(((bottom - top - base) / LEADING).max(0.) as usize);
    let height = base + rows as f32 * LEADING;
    Window {
        area: Rect::new(x, bottom - height, width, height),
        rows,
        header,
    }
}

// Split only on UTF-8 scalar boundaries, preferring word boundaries. A
// character is always consumed even if the available width is extremely small.
fn take_line<'a>(text: &'a str, width: f32, measure: &impl Fn(&str) -> f32) -> (&'a str, &'a str) {
    if text.is_empty() || measure(text) <= width {
        return (text, "");
    }
    let mut split = 0;
    let mut word = 0;
    for (i, c) in text.char_indices() {
        let end = i + c.len_utf8();
        if c.is_whitespace() {
            word = i;
        }
        if split > 0 && measure(&text[..end]) > width {
            break;
        }
        split = end;
    }
    let cut = if word > 0 { word } else { split };
    (&text[..cut], text[cut..].trim_start())
}
fn tail<'a>(text: &'a str, width: f32, measure: impl Fn(&str) -> f32) -> &'a str {
    if measure(text) <= width {
        return text;
    }
    let mut start = text.len();
    for (i, _) in text.char_indices().rev() {
        if measure(&text[i..]) > width {
            break;
        }
        start = i;
    }
    &text[start..]
}
struct Row {
    name: String,
    body: String,
    inset: f32,
    private: bool,
}

#[derive(Default)]
struct History {
    source: Vec<ChatLine>,
    error: Option<String>,
    width: f32,
    scale: f32,
    rows: Vec<Row>,
    offset: usize,
}
impl History {
    // Wrap on receipt or resize, not every frame, even with a full history.
    fn sync(
        &mut self,
        lines: &[ChatLine],
        error: Option<&str>,
        width: f32,
        scale: f32,
        measure: impl Fn(&str) -> f32,
    ) {
        if self.width == width
            && self.scale == scale
            && self.source == lines
            && self.error.as_deref() == error
        {
            return;
        }
        let same_session = self.source.last().is_some_and(|last| lines.contains(last));
        let previous = self.rows.len();
        self.width = width;
        self.scale = scale;
        self.source.clear();
        self.source.extend_from_slice(lines);
        self.error = error.map(str::to_owned);
        self.rows.clear();
        for (from, text, private) in lines
            .iter()
            .map(|m| (m.from.as_str(), m.text.as_str(), false))
            .chain(error.map(|s| ("Not sent", s, true)))
        {
            let name = format!("{from}:");
            let first = measure(&name) + 6.;
            let mut remaining = text;
            let mut prefix = name;
            let mut inset = first;
            if first > width - 36. {
                self.rows.push(Row {
                    name: std::mem::take(&mut prefix),
                    body: String::new(),
                    inset: 0.,
                    private,
                });
                inset = 10.;
            }
            while !remaining.is_empty() {
                let (piece, rest) = take_line(remaining, width - inset, &measure);
                self.rows.push(Row {
                    name: std::mem::take(&mut prefix),
                    body: piece.to_owned(),
                    inset,
                    private,
                });
                remaining = rest;
                inset = 10.;
            }
        }
        if !same_session || error.is_some() {
            self.offset = 0;
        } else if self.offset > 0 {
            self.offset += self.rows.len().saturating_sub(previous);
        }
    }
    fn scroll(&mut self, visible: usize, older: bool, newer: bool, typing: bool) {
        if !typing {
            self.offset = 0;
        } else if older {
            self.offset = self.offset.saturating_add(visible);
        } else if newer {
            self.offset = self.offset.saturating_sub(visible);
        }
        self.offset = self.offset.min(self.rows.len().saturating_sub(visible));
    }
}

thread_local! {static HISTORY: RefCell<History> = RefCell::new(History::default());}

fn edit(u: Layout, r: Rect, text: &str) {
    let count = text.chars().count();
    let label = format!("{count}/{CHAT_CHARS}");
    let counter = r.right() - 8. - u.text_w(&label, 10.);
    let y = r.bottom() - 9.;
    let x = r.x + 10.;
    u.fill(Rect::new(r.x, y - 19., r.w, INPUT), INK_LIGHT);
    rule(u, r.x, y - 19., r.w, GUARDING);
    u.text(
        &label,
        counter,
        y,
        10.,
        if count >= CHAT_CHARS { WARNING } else { SOFT },
    );
    let shown = tail(text, counter - x - 12., |s| u.text_w(s, TEXT));
    if text.is_empty() {
        u.typefit("Message everyone", x + 4., y, counter - x - 11., TEXT, SOFT);
    } else {
        if shown.len() != text.len() {
            u.text("‹", r.x + 1., y, 13., SILK);
        }
        u.text(shown, x, y, TEXT, IVORY);
    }
    let cursor = x + u.text_w(shown, TEXT) + 1.;
    u.line(vec2(cursor, y - 12.), vec2(cursor, y + 2.), 1.2, GUARDING);
}

pub fn social_panel(v: &View, online: bool, draft: Option<&str>) {
    if (!online || dialogue::active()) && draft.is_none() {
        return;
    }
    let g = HudLayout::screen();
    let u = g.u;
    let typing = draft.is_some();
    if !typing && v.chat.is_empty() && v.chat_error.is_none() {
        // Without any messages the chat window is just a shortcut. Tuck it
        // over the location so it cannot cover the world on a small panel.
        let w = g.auto.x - g.location.x - 12.;
        if w >= 115. {
            let x = g.location.x;
            let y = g.location.y - 11.;
            wash(
                u,
                Rect::new(x, y - 13., 116., 17.),
                14.,
                7.,
                opacity(INK, 0.76),
            );
            u.text("Enter", x + 3., y, 11.5, GUARDING);
            u.text("World chat", x + 41., y, 11.5, IVORY);
            return;
        }
    }
    let w = layout(g, typing, 0).area.w - 21.;
    HISTORY.with(|cell| {
        let mut log = cell.borrow_mut();
        log.sync(&v.chat, v.chat_error.as_deref(), w, u.k, |t| {
            u.text_w(t, TEXT)
        });
        let panel = layout(g, typing, log.rows.len());
        let r = panel.area;
        if r.h == 0. {
            return;
        }
        log.scroll(
            panel.rows,
            is_key_pressed(KeyCode::PageUp),
            is_key_pressed(KeyCode::PageDown),
            typing,
        );
        wash(u, r, 14., 5., if typing { INK } else { opacity(INK, 0.93) });
        let x = r.x + 10.;
        let mut y = r.y + 15.;
        if panel.header {
            polygon(u, vec2(x + 3., y - 4.), 4, 3.5, 0., GUARDING);
            u.text("World", x + 13., y, 12.5, GUARDING);
            let action = if typing {
                "Enter  Send    Esc  Cancel"
            } else {
                "Enter  Chat"
            };
            let right = r.right() - 10. - u.text_w(action, 10.5);
            u.text(action, right, y, 10.5, if typing { SILK } else { SOFT });
            if typing && log.rows.len() > panel.rows && right - x > 125. {
                let scroll = if log.offset > 0 { "PgDn" } else { "PgUp" };
                u.text(scroll, x + 61., y, 10., SOFT);
            }
            if panel.rows > 0 {
                rule(u, x, y + 6., r.w - 20., HAIRLINE);
            }
            y += 20.;
        }
        let end = log.rows.len() - log.offset;
        for row in &log.rows[end.saturating_sub(panel.rows)..end] {
            if !row.name.is_empty() {
                u.typefit(
                    &row.name,
                    x,
                    y,
                    w,
                    TEXT,
                    if row.private { WARNING } else { SILK },
                );
            }
            if !row.body.is_empty() {
                u.text(
                    &row.body,
                    x + row.inset,
                    y,
                    TEXT,
                    if row.private { WARNING } else { IVORY },
                );
            }
            y += LEADING;
        }
        if let Some(text) = draft {
            edit(u, r, text);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{School, World};
    #[test]
    fn chat_stays_clear_of_the_six_skills_and_combat_timer() {
        for (w, h) in [
            (320., 220.),
            (420., 300.),
            (640., 360.),
            (800., 600.),
            (960., 540.),
            (1280., 720.),
            (1920., 1080.),
            (2560., 1080.),
            (3840., 2160.),
        ] {
            let g = HudLayout::for_size(w, h);
            for typing in [false, true] {
                for lines in [0, 2, 90] {
                    let r = layout(g, typing, lines).area;
                    assert!(r.y >= 0. && r.x >= 0. && r.right() < g.u.w && r.bottom() < g.u.h);
                    assert!(!r.contains(vec2(g.u.w / 2., g.u.h / 2.)));
                    for b in [
                        g.location,
                        g.encounter,
                        g.nav,
                        g.deck,
                        g.auto,
                        g.bag,
                        g.xp,
                        g.player,
                        g.quest,
                        g.notice,
                    ] {
                        assert!(!r.overlaps(&b), "{w}x{h}: {r:?} overlaps {b:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn editor_tail_and_history_wrap_utf8_without_inventing_messages() {
        let measure = |s: &str| s.chars().count() as f32;
        assert_eq!(tail("abc茶你好", 3., measure), "茶你好");
        assert_eq!(take_line("reed bridge", 8., &measure), ("reed", "bridge"));
        let mut world = World::new();
        let id = world.join("Yan", School::MistFan).unwrap();
        let mut log = History::default();
        log.sync(&world.view(id).chat, None, 64., 1., measure);
        assert!(log.rows.is_empty());
        let text = "雨".repeat(CHAT_CHARS);
        world.chat(id, &text).unwrap();
        let v = world.view(id);
        log.sync(&v.chat, None, 64., 1., measure);
        assert_eq!(log.rows[0].name, "Yan:");
        assert_eq!(
            log.rows.iter().map(|r| r.body.as_str()).collect::<String>(),
            text
        );
        log.scroll(1, true, false, true);
        assert_eq!(log.offset, 1);
        log.scroll(1, false, true, true);
        assert_eq!(log.offset, 0);
        log.sync(&v.chat, Some("Wait a second."), 64., 1., measure);
        assert!(log.rows.last().unwrap().private);
        assert_eq!(world.view(id).chat.len(), 1);
    }
}
