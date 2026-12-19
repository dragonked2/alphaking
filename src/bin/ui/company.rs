//! An invited account reads its own company; only the term and Wen's price
//! are public. No charter, invite, leave or commission is simulated locally.
use super::{DULL, Intent, KEY, Layout, MID, PAPER, party, shell, workshop};
use lantern_vale::{
    guild::{self, GuildAction as Action, GuildOffer, GuildSummary, GuildView, MEMBER_CAP},
    world::View,
};
use macroquad::prelude::*;

const GOLD: Color = Color::new(0.97, 0.8, 0.52, 1.);
const MINT: Color = Color::new(0.57, 0.91, 0.77, 1.);
const TEXT: Color = Color::new(0.81, 0.84, 0.78, 1.);
const WARN: Color = Color::new(1., 0.66, 0.48, 1.);

#[derive(Default)]
pub struct CompanyDesk {
    name: String,
    initialized: bool,
    page: usize,
    review: Option<u64>,
    leaving: Option<(String, usize, bool)>,
}
fn frame(w: f32, h: f32) -> (Layout, Rect) {
    let k = (w / 960.).min(h / 550.).clamp(0.29, 1.67);
    let u = Layout {
        k,
        w: w / k,
        h: h / k,
    };
    (u, u.fit(920., 512.))
}
fn right(u: Layout, x: f32, y: f32, text: &str, size: f32, c: Color) {
    u.text(text, x - u.text_w(text, size), y, size, c);
}
fn clock(ticks: u16) -> String {
    let s = workshop::seconds(ticks);
    format!("{}:{:02}", s / 60, s % 60)
}
fn choice(
    u: Layout,
    r: Rect,
    title: &str,
    shortcut: &str,
    key: KeyCode,
    enabled: bool,
    accent: Color,
) -> bool {
    let hot = u.hit(r) && enabled;
    u.fill(r, if hot { KEY } else { MID });
    let tint = if !enabled {
        DULL
    } else if hot {
        PAPER
    } else {
        accent
    };
    u.fill(Rect::new(r.x, r.y, 2., r.h), tint);
    let y = r.center().y + 6.;
    u.typefit(
        title,
        r.x + 13.,
        y,
        r.w - u.text_w(shortcut, 15.) - 36.,
        17.,
        if enabled { PAPER } else { DULL },
    );
    right(u, r.right() - 12., y, shortcut, 15., tint);
    enabled && (u.clicked(r) || is_key_pressed(key))
}
fn leader(c: &GuildSummary) -> bool {
    c.members.iter().any(|m| m.own && m.leader)
}
fn record(u: Layout, r: Rect, c: &GuildSummary) {
    u.text("COMPANY ROLL", r.x, r.y + 20., 16., GOLD);
    right(
        u,
        r.right(),
        r.y + 20.,
        &format!("{} / {MEMBER_CAP}", c.members.len()),
        16.,
        TEXT,
    );
    for (i, m) in c.members.iter().take(MEMBER_CAP).enumerate() {
        let y = r.y + 37. + i as f32 * 31.;
        u.rule(r.x, y - 5., r.w);
        let tint = if m.online { MINT } else { DULL };
        u.circle(r.x + 6., y + 11., 4., tint);
        u.typefit(
            &m.name,
            r.x + 18.,
            y + 16.,
            168.,
            16.,
            if m.own { GOLD } else { PAPER },
        );
        let role = match (m.own, m.leader) {
            (true, true) => "You · Lead",
            (true, false) => "You",
            (false, true) => "Leader",
            _ => "Member",
        };
        u.text(
            role,
            r.x + 194.,
            y + 16.,
            15.,
            if m.leader { GOLD } else { TEXT },
        );
        if m.contributed {
            u.text("Pledged", r.x + 281., y + 16., 14.5, GOLD);
        }
        right(
            u,
            r.right(),
            y + 16.,
            if m.online { "Online" } else { "Offline" },
            15.,
            tint,
        );
    }
}
fn board(u: Layout, r: Rect, v: &View, g: &GuildView) {
    u.fill(r, MID);
    let active = v.steward.as_ref().filter(|s| s.ticks_left > 0);
    let price = v.tonic_price();
    let (title, detail) = if let Some(s) = active {
        (
            format!("Steward   ·   {}", s.company),
            format!(
                "{} remaining   ·   Tonics {price} silver   ·   Everyone saves 1",
                clock(s.ticks_left)
            ),
        )
    } else {
        let pledge = g
            .company
            .as_ref()
            .map(|c| c.qualifying_members)
            .unwrap_or(0);
        (
            "Market stewardship".into(),
            format!("Pledges   {pledge} / 2    ·    Wen’s tonics   {price} silver"),
        )
    };
    u.typefit(&title, r.x + 15., r.y + 24., r.w - 332., 19., GOLD);
    u.typefit(&detail, r.x + 15., r.y + 48., r.w - 332., 16., PAPER);
    let (marks, count) = g
        .company
        .as_ref()
        .map_or((0, 0), |c| (c.marks, c.members.len()));
    right(
        u,
        r.right() - 15.,
        r.y + 24.,
        &format!("Lanterns delivered   {marks}"),
        17.,
        MINT,
    );
    let next = if active.is_some() {
        "Marks only until the term ends"
    } else if count < 2 {
        "Two members required"
    } else {
        "Two distinct couriers required"
    };
    right(u, r.right() - 15., r.y + 48., next, 15., TEXT);
}
fn duties(u: Layout, r: Rect, v: &View, g: &GuildView) {
    let first = if v.steward.as_ref().is_some_and(|s| s.ticks_left > 0) {
        "Pledges reopen when this term ends."
    } else if g
        .company
        .as_ref()
        .is_some_and(|c| c.members.iter().any(|m| m.own && m.contributed))
    {
        "Your pledge counts. Another member must deliver."
    } else {
        "Two members each deliver a lantern kit to Wen."
    };
    u.typefit(first, r.x, r.y + 20., r.w, 16., PAPER);
    u.typefit(
        "Earn a 5-minute discount of 1 silver per tonic.",
        r.x,
        r.y + 45.,
        r.w,
        16.,
        TEXT,
    );
    let order = if v.works.commission_ticks == 0 {
        "Wen’s order is open".into()
    } else {
        format!(
            "Next order in {}s",
            workshop::seconds(v.works.commission_ticks)
        )
    };
    u.typefit(&order, r.x, r.y + 71., r.w, 16., MINT);
}

impl CompanyDesk {
    fn charter(&mut self, u: Layout, r: Rect) -> Intent {
        if is_key_pressed(KeyCode::Backspace) {
            self.name.pop();
        }
        while let Some(c) = get_char_pressed() {
            if self.name.len() < 20 && (c.is_ascii_alphanumeric() || c == ' ') {
                self.name.push(c);
            }
        }
        u.serif("Found a company", r.x, r.y + 35., 26., PAPER);
        u.text("COMPANY NAME", r.x, r.y + 80., 15., GOLD);
        right(
            u,
            r.right(),
            r.y + 80.,
            &format!("{} / 20", self.name.len()),
            15.,
            TEXT,
        );
        u.fill(Rect::new(r.x, r.y + 94., r.w, 52.), KEY);
        u.fill(Rect::new(r.x, r.y + 145., r.w, 2.), GOLD);
        u.text(&self.name, r.x + 12., r.y + 128., 20., PAPER);
        let caret = r.x + u.text_w(&self.name, 20.) + 15.;
        u.fill(Rect::new(caret, r.y + 108., 1., 24.), GOLD);
        if self.name.is_empty() {
            u.text("Type a name", caret + 8., r.y + 127., 18., DULL);
        }
        u.two_lines(
            "3–20 characters. Use letters, numbers and spaces, with at least one letter.",
            r.x,
            r.y + 173.,
            r.w,
            16.,
            TEXT,
        );
        let name = guild::clean_name(&self.name);
        if choice(
            u,
            Rect::new(r.x, r.y + 221., r.w, 49.),
            "Create company",
            "Enter",
            KeyCode::Enter,
            name.is_some(),
            GOLD,
        ) && let Some(name) = name
        {
            return Intent::Guild(Action::Create { name });
        }
        Intent::None
    }
    fn incoming(&mut self, u: Layout, r: Rect, v: &View, offer: &GuildOffer) -> Intent {
        let id = offer.id;
        u.text("COMPANY INVITATION", r.x, r.y + 24., 16., GOLD);
        right(u, r.right(), r.y + 24., &clock(offer.ticks_left), 17., GOLD);
        u.typefit(&offer.company, r.x, r.y + 75., r.w, 26., PAPER);
        u.typefit(
            &format!("From {}   ·   #{}", party::name(v, offer.from), offer.from),
            r.x,
            r.y + 112.,
            r.w,
            17.,
            MINT,
        );
        u.two_lines(
            "Join this company on the current host? Your membership persists when you sign out.",
            r.x,
            r.y + 149.,
            r.w,
            17.,
            TEXT,
        );
        let yes = Rect::new(r.x, r.y + 219., 202., 49.);
        let no = Rect::new(r.x + 215., r.y + 219., r.w - 215., 49.);
        if self.review == Some(id) {
            if choice(u, yes, "Join company", "Y", KeyCode::Y, true, MINT) {
                self.review = None;
                return Intent::Guild(Action::Accept { id });
            }
        } else if choice(u, yes, "Review", "Enter", KeyCode::Enter, true, GOLD) {
            self.review = Some(id);
        }
        if choice(u, no, "Decline", "N", KeyCode::N, true, WARN) {
            return Intent::Guild(Action::Decline { id });
        }
        Intent::None
    }
    fn member(&mut self, u: Layout, r: Rect, v: &View, g: &GuildView, c: &GuildSummary) -> Intent {
        let lead = leader(c);
        let key = (c.name.clone(), c.members.len(), lead);
        if self.leaving.as_ref().is_some_and(|k| k != &key) {
            self.leaving = None;
        }
        if self.leaving.is_some() {
            u.text("LEAVE COMPANY?", r.x, r.y + 22., 17., WARN);
            u.typefit(&c.name, r.x, r.y + 57., r.w, 22., PAPER);
            let msg = if c.members.len() == 1 {
                "You are the last member. Leaving will dissolve this company and its history."
            } else if lead {
                "The next member becomes leader. Your pledge will be removed."
            } else {
                "You will lose your membership and pledge. You need an invitation to rejoin."
            };
            u.two_lines(msg, r.x, r.y + 96., r.w, 17., TEXT);
            if c.members.len() == 2
                && v.steward
                    .as_ref()
                    .is_some_and(|s| s.ticks_left > 0 && s.company == c.name)
            {
                u.text(
                    "Leaving ends the tonic discount for everyone.",
                    r.x,
                    r.y + 164.,
                    16.,
                    WARN,
                );
            }
            if choice(
                u,
                Rect::new(r.x, r.y + 212., 185., 46.),
                "Leave now",
                "Y",
                KeyCode::Y,
                true,
                WARN,
            ) {
                self.leaving = None;
                return Intent::Guild(Action::Leave);
            }
            if choice(
                u,
                Rect::new(r.x + 196., r.y + 212., r.w - 196., 46.),
                "Stay",
                "N",
                KeyCode::N,
                true,
                MINT,
            ) {
                self.leaving = None;
            }
            return Intent::None;
        }
        if let Some(offer) = g.outgoing.as_ref() {
            u.text("INVITATION SENT", r.x, r.y + 24., 16., GOLD);
            u.typefit(
                &format!("{}  ·  #{}", party::name(v, offer.to), offer.to),
                r.x,
                r.y + 61.,
                r.w,
                20.,
                PAPER,
            );
            u.text(
                &format!("Expires in {}", clock(offer.ticks_left)),
                r.x,
                r.y + 89.,
                16.,
                TEXT,
            );
            if choice(
                u,
                Rect::new(r.x, r.y + 113., r.w, 43.),
                "Cancel invitation",
                "X",
                KeyCode::X,
                true,
                WARN,
            ) {
                return Intent::Guild(Action::Cancel { id: offer.id });
            }
        } else if lead && c.members.len() < MEMBER_CAP && !g.available.is_empty() {
            let pages = g.available.len().div_ceil(4);
            self.page %= pages;
            u.text("INVITE A TRAVELER", r.x, r.y + 20., 16., GOLD);
            if pages > 1
                && choice(
                    u,
                    Rect::new(r.right() - 145., r.y - 6., 145., 32.),
                    &format!("{} / {}", self.page + 1, pages),
                    "Tab",
                    KeyCode::Tab,
                    true,
                    MINT,
                )
            {
                self.page = (self.page + 1) % pages;
            }
            for (j, (id, name)) in g.available.iter().skip(self.page * 4).take(4).enumerate() {
                let row = Rect::new(r.x, r.y + 30. + j as f32 * 35., r.w, 32.);
                if choice(
                    u,
                    row,
                    &format!("{name}   ·   #{id}"),
                    &format!("Invite  {}", j + 1),
                    [KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4][j],
                    true,
                    MINT,
                ) {
                    return Intent::Guild(Action::Invite { to: *id });
                }
            }
        } else {
            let detail = if !lead {
                "Only the company leader can invite new members."
            } else if c.members.len() >= MEMBER_CAP {
                "The company is full."
            } else {
                "No available travelers. A friend can join this host with a private invitation."
            };
            u.text("MEMBERSHIP", r.x, r.y + 22., 16., GOLD);
            u.two_lines(detail, r.x, r.y + 55., r.w, 17., TEXT);
        }
        duties(u, Rect::new(r.x, r.y + 174., r.w, 77.), v, g);
        if choice(
            u,
            Rect::new(r.x, r.y + 260., r.w, 38.),
            "Leave company",
            "Del",
            KeyCode::Delete,
            true,
            WARN,
        ) {
            self.leaving = Some(key);
        }
        Intent::None
    }

    pub fn panel(&mut self, view: Option<&View>) -> Intent {
        let Some(v) = view else { return Intent::Close };
        let Some(g) = v.guild.as_ref() else {
            return Intent::Close;
        };
        let (u, r) = frame(screen_width(), screen_height());
        u.fill(
            Rect::new(0., 0., u.w, u.h),
            Color::new(0.01, 0.02, 0.02, 0.56),
        );
        shell::panel(u, r);
        let x = r.x + 22.;
        let y = r.y;
        let right = r.right() - 22.;
        let w = right - x;
        let title = g
            .company
            .as_ref()
            .map_or("Lantern Companies", |c| c.name.as_str());
        u.typefit(title, x, y + 42., 422., 26., PAPER);
        if shell::button(
            u,
            Rect::new(right - 133., y + 13., 133., 42.),
            "Close",
            "F7 / Esc",
            false,
            true,
        ) {
            return Intent::Close;
        }
        if choice(
            u,
            Rect::new(right - 310., y + 13., 164., 42.),
            "Board",
            "Home",
            KeyCode::Home,
            true,
            MINT,
        ) {
            return Intent::Navigate(guild::BOARD_WALKUP);
        }
        if choice(
            u,
            Rect::new(right - 450., y + 13., 128., 42.),
            "Works",
            "F6",
            KeyCode::F6,
            true,
            MINT,
        ) {
            return Intent::Open(super::Overlay::Works);
        }
        board(u, Rect::new(x, y + 69., w, 63.), v, g);
        let left = Rect::new(x, y + 145., 425., 299.);
        let side = Rect::new(x + 457., y + 145., 419., 299.);
        u.rule(x, y + 458., w);
        u.typefit(
            if g.notice.is_empty() {
                "Private host   ·   The company roll is saved. Invitations expire."
            } else {
                &g.notice
            },
            x,
            y + 491.,
            w,
            16.,
            TEXT,
        );
        if !self.initialized || g.company.is_some() || g.incoming.is_some() {
            while get_char_pressed().is_some() {}
            self.initialized = true;
        }
        if self.review != g.incoming.as_ref().map(|o| o.id) {
            self.review = None;
        }
        if let Some(c) = &g.company {
            self.name.clear();
            record(u, left, c);
            self.member(u, side, v, g, c)
        } else {
            self.leaving = None;
            u.text("THE LANTERN PLEDGE", side.x, side.y + 27., 16., GOLD);
            duties(u, Rect::new(side.x, side.y + 51., side.w, 89.), v, g);
            u.rule(side.x, side.y + 154., side.w);
            u.two_lines("A company holds up to eight travelers. Your membership stays with this private host.",side.x,side.y+191.,side.w,17.,TEXT);
            u.two_lines(
                "Use F6 to find river reeds, kiln clay and the workbench.",
                side.x,
                side.y + 252.,
                side.w,
                17.,
                MINT,
            );
            if let Some(o) = &g.incoming {
                self.incoming(u, left, v, o)
            } else {
                self.charter(u, left)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::guild::{GuildMember, TERM_TICKS};
    #[test]
    fn private_role_uses_identity_not_duplicate_names() {
        let mut c = GuildSummary {
            name: "River".into(),
            marks: 1,
            qualifying_members: 1,
            members: vec![
                GuildMember {
                    name: "Ming".into(),
                    leader: true,
                    own: false,
                    online: false,
                    contributed: false,
                },
                GuildMember {
                    name: "Ming".into(),
                    leader: false,
                    own: true,
                    online: true,
                    contributed: true,
                },
            ],
        };
        assert!(!leader(&c));
        c.members[0].leader = false;
        c.members[1].leader = true;
        assert!(leader(&c));
    }
    #[test]
    fn compact_desktop_and_expiry() {
        for (w, h) in [(640., 360.), (1280., 720.), (1920., 1080.)] {
            let (u, frame) = frame(w, h);
            assert!(
                frame.x >= 0. && frame.y >= 0. && frame.right() <= u.w && frame.bottom() <= u.h
            );
            assert!(u.k * 38. >= 24.);
        }
        assert_eq!(clock(TERM_TICKS), "5:00");
        assert_eq!(clock(1), "0:01");
    }
}
