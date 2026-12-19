//! Expeditions never resume from cached membership. In particular a public
//! guest (no PartyView), or a player absent from the server's invitation list,
//! cannot be selected by their name or by typing an arbitrary id.
use super::*;
use lantern_vale::{
    wire::{PARTY_CAP, PartyAction as Action, PartyView},
    world::View,
};

const ROWS: usize = 4;
const MINT: Color = Color::new(0.56, 0.91, 0.78, 1.);
const GOLD: Color = Color::new(0.985, 0.82, 0.54, 1.);
const DIM: Color = Color::new(0.76, 0.8, 0.75, 1.);
const EMBER: Color = Color::new(1., 0.62, 0.45, 1.);

pub(super) fn name(v: &View, id: u64) -> &str {
    v.party
        .as_ref()
        .and_then(|p| p.names.iter().find(|(who, _)| *who == id))
        .map(|(_, n)| n.as_str())
        .or_else(|| {
            v.heroes
                .iter()
                .find(|h| h.id == id)
                .map(|h| h.name.as_str())
        })
        .unwrap_or("Traveler")
}

fn ready(v: &View, id: u64) -> bool {
    v.heroes
        .iter()
        .any(|h| h.id == id && h.hp > 0 && !h.threatened && !h.wild_joined)
}

fn can_start(v: &View, p: &PartyView) -> bool {
    !p.running
        && p.run.is_none()
        && p.outgoing.is_none()
        && p.incoming.is_none()
        && p.leader == Some(v.own)
        && (2..=PARTY_CAP).contains(&p.members.len())
        && p.members.contains(&v.own)
        && p.members
            .iter()
            .all(|&id| ready(v, id) && (id == v.own || p.ready.contains(&id)))
}
fn can_ready(v: &View, p: &PartyView) -> bool {
    !p.running
        && p.run.is_none()
        && p.incoming.is_none()
        && p.outgoing.is_none()
        && p.members.contains(&v.own)
        && p.leader.is_some_and(|leader| leader != v.own)
        && (ready(v, v.own) || p.ready.contains(&v.own))
}
fn can_offer(v: &View, p: &PartyView) -> bool {
    !p.running
        && p.run.is_none()
        && p.outgoing.is_none()
        && p.incoming.is_none()
        && p.leader.is_none_or(|id| id == v.own)
        && p.members.len() < PARTY_CAP
}
pub fn party_pages(view: Option<&View>) -> usize {
    view.and_then(|v| v.party.as_ref().filter(|p| can_offer(v, p)))
        .map_or(1, |p| p.available.len().div_ceil(ROWS).max(1))
}

fn frame(w: f32, h: f32) -> (Layout, Rect) {
    let k = (w / 980.).min(h / 552.).clamp(0.28, 1.55);
    let u = Layout {
        k,
        w: w / k,
        h: h / k,
    };
    (u, u.fit(940., 512.))
}
fn command(u: Layout, r: Rect, title: &str, key: &str, primary: bool) -> bool {
    let hot = u.hit(r);
    let (bg, fg, accent) = if hot {
        (MINT, SOOT, SOOT)
    } else if primary {
        (GOLD, SOOT, SOOT)
    } else {
        (KEY, PAPER, MINT)
    };
    u.fill(r, bg);
    let right = r.right() - u.text_w(key, 15.) - 13.;
    let y = r.y + r.h * 0.5 + 6.;
    u.typefit(title, r.x + 13., y, right - r.x - 22., 18., fg);
    u.text(key, right, y, 15., accent);
    u.clicked(r)
}

fn roster(u: Layout, v: &View, p: &PartyView, x: f32, y: f32) {
    let count = p.members.len().max(1);
    u.text(
        &format!("TRAVELERS    {count} / {PARTY_CAP}"),
        x,
        y + 21.,
        16.,
        MINT,
    );
    for i in 0..PARTY_CAP {
        let top = y + 35. + i as f32 * 59.;
        let pos = p
            .members
            .get(i)
            .copied()
            .or_else(|| (i == 0).then_some(v.own));
        u.rule(x, top, 375.);
        let Some(id) = pos else {
            u.text("Open place", x + 14., top + 34., 17., DULL);
            continue;
        };
        let active = p
            .run
            .as_ref()
            .and_then(|r| r.members.iter().find(|m| m.id == id));
        let hero = v.heroes.iter().find(|h| h.id == id);
        let leader = p.leader == Some(id);
        let role = match (leader, id == v.own) {
            (true, true) => "Leader · You",
            (true, false) => "Leader",
            (false, true) => "You",
            _ => "Member",
        };
        if leader {
            // Three separate peaks, not an icon-font codepoint.
            for (j, h) in [7., 11., 7.].into_iter().enumerate() {
                u.fill(
                    Rect::new(x + 5. + j as f32 * 5., top + 28. - h, 4., h),
                    GOLD,
                );
            }
        }
        u.typefit(name(v, id), x + 25., top + 24., 223., 20., PAPER);
        u.text(
            role,
            x + 375. - u.text_w(role, 16.),
            top + 23.,
            16.,
            if leader { GOLD } else { MINT },
        );
        let school = p
            .schools
            .iter()
            .find(|(who, _)| *who == id)
            .map(|s| s.1)
            .or_else(|| hero.map(|h| h.school));
        let info = if let Some(m) = active {
            format!("{} HP", m.hp)
        } else if p.running {
            "Regrouping".to_owned()
        } else if !ready(v, id) {
            "In combat".to_owned()
        } else if p.members.is_empty() {
            "Online".to_owned()
        } else if !leader && !p.ready.contains(&id) {
            "Not ready".to_owned()
        } else {
            "Ready".to_owned()
        };
        u.text(
            &format!("{}  ·  #{}", school.map_or("Traveler", |s| s.name()), id),
            x + 25.,
            top + 47.,
            16.,
            DIM,
        );
        u.text(
            &info,
            x + 375. - u.text_w(&info, 16.),
            top + 47.,
            16.,
            if active.map_or(!ready(v, id), |m| m.hp == 0) {
                EMBER
            } else {
                DIM
            },
        );
    }
}
fn side(u: Layout, v: &View, p: &PartyView, x: f32, y: f32, page: &mut usize) -> Intent {
    let w = 475.;
    if let Some(i) = p.incoming {
        let seconds = (i.ticks_left as f32 * world::TICK).ceil();
        u.text(
            &format!("INVITATION    {seconds:.0}s"),
            x,
            y + 21.,
            16.,
            GOLD,
        );
        u.typefit(
            &format!("{}  ·  #{}", name(v, i.leader), i.leader),
            x,
            y + 69.,
            w,
            26.,
            PAPER,
        );
        u.text(
            "Join their party for the Silk Gate?",
            x,
            y + 106.,
            19.,
            PAPER,
        );
        u.two_lines(
            "After joining, mark yourself ready to enter with the leader.",
            x,
            y + 144.,
            w,
            17.,
            DIM,
        );
        if command(u, Rect::new(x, y + 196., 228., 54.), "Accept", "Y", true)
            || is_key_pressed(KeyCode::Y)
        {
            return Intent::Party(Action::Accept { leader: i.leader });
        }
        if command(
            u,
            Rect::new(x + 240., y + 196., 235., 54.),
            "Decline",
            "N",
            false,
        ) || is_key_pressed(KeyCode::N)
        {
            return Intent::Party(Action::Decline { leader: i.leader });
        }
    } else if let Some(o) = p.outgoing {
        u.text("INVITATION SENT", x, y + 21., 16., MINT);
        u.typefit(
            &format!("{}  ·  #{}", name(v, o.target), o.target),
            x,
            y + 74.,
            w,
            25.,
            PAPER,
        );
        u.text(
            &format!(
                "Waiting for an answer  ·  {:.0}s",
                (o.ticks_left as f32 * world::TICK).ceil()
            ),
            x,
            y + 113.,
            19.,
            GOLD,
        );
        u.text(
            "You may close this panel while you wait.",
            x,
            y + 154.,
            17.,
            DIM,
        );
    } else if can_offer(v, p) && !p.available.is_empty() {
        u.text("INVITE A TRAVELER", x, y + 21., 16., MINT);
        let count = party_pages(Some(v));
        *page = (*page).min(count - 1);
        if count > 1
            && (command(
                u,
                Rect::new(x + w - 161., y - 6., 161., 35.),
                &format!("{}/{}", *page + 1, count),
                "Tab ›",
                false,
            ) || is_key_pressed(KeyCode::Right))
        {
            *page = (*page + 1) % count;
        }
        if is_key_pressed(KeyCode::Left) {
            *page = (*page + count - 1) % count;
        }
        for (j, &id) in p.available.iter().skip(*page * ROWS).take(ROWS).enumerate() {
            let r = Rect::new(x, y + 38. + j as f32 * 57., w, 50.);
            let label = format!("{}   ·   #{}", name(v, id), id);
            if command(u, r, &label, &format!("Invite  {}", j + 1), false)
                || is_key_pressed([KeyCode::Key1, KeyCode::Key2, KeyCode::Key3, KeyCode::Key4][j])
            {
                return Intent::Party(Action::Invite { target: id });
            }
        }
    } else {
        u.text("SILK GATE    /    2–4 PLAYERS", x, y + 21., 16., MINT);
        let help = if p.run.is_some() {
            "The clock is running. Leaving forfeits credit. Two must stay to finish."
        } else if p.members.is_empty() {
            "No travelers available. A friend can join this host with their own invitation file."
        } else if p.leader != Some(v.own) {
            "Mark yourself ready to travel with your leader. New members reset readiness."
        } else {
            "Start when everyone is ready and out of combat."
        };
        u.two_lines(help, x, y + 65., w, 17., PAPER);
        u.rule(x, y + 112., w);
        for (i, line) in [
            "A / D    Split between the two seals.",
            "E / J     Approach the gate, then strike.",
            "Space / G    Dodge or parry at impact.",
        ]
        .into_iter()
        .enumerate()
        {
            u.text(line, x, y + 151. + i as f32 * 37., 18., DIM);
        }
    }
    Intent::None
}

pub fn party_ui(view: Option<&View>, page: &mut usize) -> Intent {
    let Some((v, p)) = view.and_then(|v| Some((v, v.party.as_ref()?))) else {
        return Intent::Close;
    };
    let (u, r) = frame(screen_width(), screen_height());
    u.fill(
        Rect::new(0., 0., u.w, u.h),
        Color::new(0.02, 0.035, 0.028, 0.55),
    );
    u.frame(r, SOOT);
    let x = r.x + 27.;
    let y = r.y;
    let right = r.right() - 28.;
    u.serif("Party", x, y + 49., 35., PAPER);
    u.text("PRIVATE HOST", x + 147., y + 48., 16., GOLD);
    if command(
        u,
        Rect::new(right - 162., y + 15., 162., 45.),
        "Close",
        "Esc",
        false,
    ) {
        return Intent::Close;
    }
    u.rule(x, y + 73., right - x);
    roster(u, v, p, x, y + 84.);
    let split = x + 392.;
    u.line(vec2(split, y + 93.), vec2(split, y + 354.), 1., KEY);
    let mut intent = side(u, v, p, right - 475., y + 84., page);
    u.rule(x, y + 358., right - x);
    let unlocked = v.heroes.iter().any(|h| h.id == v.own && h.silk_sigil);
    let note = if !p.notice.is_empty() {
        p.notice.as_str()
    } else if p.run.is_some() {
        "Land a hit on the Custodian and survive to earn credit."
    } else if !p.members.is_empty() && p.members.iter().any(|&id| !ready(v, id)) {
        "All travelers must finish combat or leave the hunt first."
    } else {
        "Claim the two seals, then strike the Custodian and survive."
    };
    u.typefit(note, x, y + 389., right - x, 18., PAPER);
    u.text("Silk Gate", x, y + 438., 22., GOLD);
    let reward = if unlocked {
        "Sigil unlocked  ·  No repeat loot"
    } else {
        "First clear  ·  Sigil, 30 silver, 60 XP"
    };
    u.text(reward, x, y + 470., 17., DIM);
    let alone = p.members.is_empty();
    if (!alone || p.outgoing.is_some())
        && (command(
            u,
            Rect::new(x + 385., y + 422., 213., 57.),
            if alone { "Cancel offer" } else { "Leave party" },
            "Del",
            false,
        ) || is_key_pressed(KeyCode::Delete))
    {
        intent = Intent::Party(Action::Leave);
    }
    if can_start(v, p) {
        if command(
            u,
            Rect::new(right - 271., y + 422., 271., 57.),
            "Start for all",
            "Enter",
            true,
        ) || is_key_pressed(KeyCode::Enter)
        {
            intent = Intent::Party(Action::Start);
        }
    } else if can_ready(v, p) {
        let marked = p.ready.contains(&v.own);
        if command(
            u,
            Rect::new(right - 271., y + 422., 271., 57.),
            if marked { "Unready" } else { "Ready up" },
            "Enter",
            !marked,
        ) || is_key_pressed(KeyCode::Enter)
        {
            intent = Intent::Party(Action::Ready);
        }
    } else if p.run.is_some() {
        if command(
            u,
            Rect::new(right - 271., y + 422., 271., 57.),
            "Return to gate",
            "F9",
            true,
        ) {
            intent = Intent::Close;
        }
    } else if p.incoming.is_none() {
        let reason = if p.outgoing.is_some() {
            "Pending invitation"
        } else if alone {
            "Invite a friend first"
        } else if p.running {
            "Party returning…"
        } else if p.members.iter().all(|&id| ready(v, id)) {
            "Waiting for party"
        } else {
            "Finish combat first"
        };
        u.text(reason, right - u.text_w(reason, 18.), y + 457., 18., DIM);
    }
    intent
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{School, World};

    #[test]
    fn a_party_requires_the_hosts_explicit_consent_and_readiness() {
        let mut w = World::shared();
        let a = w.join("Willow", School::JadeBlade).unwrap();
        let b = w.join("Juniper", School::MistFan).unwrap();
        let mut v = w.view(a);
        assert!(v.party.is_none());
        let mut p = PartyView {
            leader: Some(a),
            members: vec![a, b],
            ..Default::default()
        };
        assert!(!can_start(&v, &p));
        assert!(!can_ready(&v, &p));
        v.own = b;
        assert!(!can_start(&v, &p));
        assert!(can_ready(&v, &p));
        p.ready.push(b);
        v.own = a;
        assert!(can_start(&v, &p));
        v.heroes.iter_mut().find(|h| h.id == b).unwrap().threatened = true;
        assert!(!can_start(&v, &p));
        v.heroes.iter_mut().find(|h| h.id == b).unwrap().threatened = false;
        p.running = true;
        assert!(!can_start(&v, &p));
        assert!(!can_offer(&v, &p));
        v.own = b;
        assert!(!can_ready(&v, &p));
    }
    #[test]
    fn pagination_never_uses_all_connected_players_as_invitations() {
        let mut w = World::shared();
        let a = w.join("Willow", School::JadeBlade).unwrap();
        let mut v = w.view(a);
        v.party = Some(PartyView {
            available: (10..19).collect(),
            ..Default::default()
        });
        assert_eq!(party_pages(Some(&v)), 3);
        let p = v.party.as_mut().unwrap();
        p.leader = Some(5);
        p.names.push((5, "Far Traveler".into()));
        assert_eq!(name(&v, 5), "Far Traveler");
        assert_eq!(party_pages(Some(&v)), 1);
    }
    #[test]
    fn all_roster_and_invitation_rows_fit_while_actions_remain_clickable() {
        for (w, h) in [
            (320., 220.),
            (640., 360.),
            (800., 480.),
            (1280., 720.),
            (2560., 1080.),
        ] {
            let (u, r) = frame(w, h);
            assert!(r.w >= 940. && r.h >= 512.);
            let panel = u.bounds(r);
            assert!(panel.x > 0. && panel.y > 0. && panel.right() < w && panel.bottom() < h);
            if w >= 640. {
                assert!(u.k * 50. >= 32.);
            }
        }
    }
}
