//! The field hunt has no application-side combat or reward state. The
//! server decides consent, landed hits, patrol position and credit.
use super::*;
use lantern_vale::{wild, world::AttackKind};

pub(in crate::ui) fn target(v: &View) -> Option<&Foe> {
    v.foes
        .iter()
        .find(|f| f.wild && (f.hp > 0 || f.respawn_ticks() != u16::MAX))
}

pub(in crate::ui) fn returns(f: &Foe) -> String {
    let sec = (f32::from(f.respawn_ticks()) * world::TICK).ceil() as u32;
    format!("{}:{:02}", sec / 60, sec % 60)
}

pub(in crate::ui) fn reward(h: &Hero) -> String {
    if h.storm_pearl() {
        format!(
            "Pearl bound   ·   {} {}",
            h.wild_wins,
            if h.wild_wins == 1 { "win" } else { "wins" }
        )
    } else {
        format!("Storm Pearl   ·   +{} max HP", wild::PEARL_HP)
    }
}

pub(in crate::ui) fn credit(h: &Hero, f: &Foe) -> String {
    if f.hp == 0 {
        return format!("Returns in {}", returns(f));
    }
    if h.wild_joined {
        if h.wild_hit {
            format!("Hit counted   ·   Stay within {:.0}", wild::LEASH)
        } else {
            "Land a hit for credit".into()
        }
    } else if wild::can_join(h, f) {
        "Join and land a hit for credit".into()
    } else {
        format!("Join within {:.0}   ·   Land a hit", wild::JOIN_RADIUS)
    }
}

pub(in crate::ui) fn prompt(h: &Hero, v: &View) -> Option<&'static str> {
    let f = target(v)?;
    wild::can_join(h, f).then_some(if f.wild_engaged {
        "Join the Storm Antler hunt"
    } else {
        "Challenge Storm Antler"
    })
}

fn result(h: &Hero, f: &Foe) -> &'static str {
    if f.hp > 0 {
        if h.wild_joined {
            return "Hunting";
        }
        return if f.wild_engaged {
            "Hunt in progress"
        } else {
            "On patrol"
        };
    }
    if h.notice.starts_with("Storm Antler: Storm Pearl earned.") {
        "Pearl earned"
    } else if h.notice.starts_with("Storm Antler: Victory recorded.") {
        "Victory"
    } else if h.notice.starts_with("Storm Antler: Hunt ended without") {
        "No credit"
    } else {
        "Hunt ended"
    }
}

// Two branches sweeping out from a cut lapis stone. Repeated on the map so
// the key, boss bar and patrol have one recognizable silhouette.
pub(in crate::ui) fn crest(u: Layout, center: Vec2, scale: f32, tint: Color) {
    let p = |x: f32, y: f32| center + vec2(x, y) * scale;
    for s in [-1., 1.] {
        for (a, b) in [
            (p(0., 5.), p(8. * s, -2.)),
            (p(8. * s, -2.), p(10. * s, -10.)),
            (p(8. * s, -2.), p(15. * s, -7.)),
            (p(5. * s, 0.), p(4. * s, -7.)),
        ] {
            u.line(a, b, 1.9 * scale, tint);
        }
    }
    polygon(u, p(0., 6.), 4, 5. * scale, 0., tint);
    polygon(u, p(0., 6.), 4, 2.4 * scale, 0., INK_LIGHT);
}

const RISK: Color = Color::new(1., 0.65, 0.44, 1.);
const OPEN: Color = Color::new(0.45, 0.96, 0.92, 1.);

// The crest and words in the boss rail are the immediate movement read.
// The side ribbon holds one secondary option and earned credit. Never offer
// a counter to an observer or suggest leaving safety to chase a parry.
#[derive(Debug, Copy, Clone, PartialEq)]
enum Beat {
    Patrol,
    Watching,
    Between,
    Charge(bool),
    Ring(bool),
    Open(u8),
}

fn beat(h: &Hero, f: &Foe) -> Beat {
    if !f.wild_engaged || f.hp == 0 {
        return Beat::Patrol;
    }
    if !h.wild_joined {
        return Beat::Watching;
    }
    if let Some(t) = f.telegraph {
        let inside = t.contains(h.at);
        return if t.kind == AttackKind::WildCharge {
            Beat::Charge(inside)
        } else {
            Beat::Ring(inside)
        };
    }
    match f.storm_opening_ticks() {
        0 => Beat::Between,
        ticks => Beat::Open(ticks),
    }
}

impl Beat {
    fn tint(self) -> Color {
        match self {
            Self::Charge(true) | Self::Ring(true) => RISK,
            Self::Charge(false) | Self::Ring(false) => GUARDING,
            Self::Open(_) => OPEN,
            _ => SILK,
        }
    }
    fn instruction(self, f: &Foe) -> String {
        match self {
            Self::Patrol => "Peaceful until challenged".into(),
            Self::Watching => "Spectating   ·   Join to fight".into(),
            Self::Between if f.storm_wounded() => "Faster   ·   Two charges, then a ring".into(),
            Self::Between => "Pattern   ·   Charge, then ring".into(),
            Self::Charge(true) => "Charge   ·   Sidestep".into(),
            Self::Charge(false) => "Charge   ·   Lane clear".into(),
            Self::Ring(true) => "Ring   ·   Center or outside".into(),
            Self::Ring(false) => "Ring   ·   Stay clear".into(),
            Self::Open(_) => format!("Guard open   ·   +{}% damage", wild::STORM_OPENING_BONUS),
        }
    }
}

fn counter(h: &Hero, f: &Foe, state: Beat) -> (&'static str, Color) {
    let near = h.at.distance(f.at) <= h.school.reach();
    if let Beat::Open(ticks) = state {
        if !near {
            return ("Close in for bonus damage", OPEN);
        }
        if ticks > 1 && h.cooldowns[0] <= 1 {
            return ("J   Strike now", OPEN);
        }
        if ticks > 1 && h.cooldowns[1] <= 1 && h.qi >= h.art_cost() {
            return ("K   Cast your art", OPEN);
        }
        return ("Guard broken", OPEN);
    }
    if let Some(t) = f.telegraph {
        if h.vow_ticks > t.ticks && t.contains(h.at) {
            return ("Vow ready   ·   Hold fire", GUARDING);
        }
        if h.guard_ticks > t.ticks && t.contains(h.at) {
            return ("Guard raised   ·   Hold fire", GUARDING);
        }
        if h.combo == 2 && near && h.cooldowns[0] <= 1 {
            return ("J   Third hit interrupts", SILK);
        }
        if !t.contains(h.at) {
            return ("Clear   ·   Keep your footing", GUARDING);
        }
        let ready = h.guard_cooldown <= 1
            && h.qi >= world::GUARD_COST
            && h.guard_ticks == 0
            && !(h.effect == Some(Effect::Dash) && h.effect_ticks > 0);
        if ready {
            return ("G   Parry just before impact", IVORY);
        }
        return ("Guard unavailable   ·   Move", RISK);
    }
    if f.storm_wounded() {
        return ("Watch for the second charge", RISK);
    }
    ("Parry or interrupt the windup", IVORY)
}

fn details(h: &Hero, f: &Foe, state: Beat) -> ((String, Color), (String, Color)) {
    if f.hp == 0 {
        let line = match result(h, f) {
            "Pearl earned" => format!("Storm Pearl   ·   +{} max HP", wild::PEARL_HP),
            "Victory" => "Pearl already bound   ·   No extra HP".into(),
            "No credit" => "No hit landed   ·   No reward".into(),
            _ => "Await the next patrol".into(),
        };
        return ((line, IVORY), (credit(h, f), SOFT));
    }
    if !h.wild_joined {
        let hint = if wild::can_join(h, f) {
            "Join and land a hit for credit"
        } else if h.at.distance(f.at) <= wild::JOIN_RADIUS {
            "Find a clear approach"
        } else {
            "Move closer to join"
        };
        return ((hint.into(), IVORY), (reward(h), SILK));
    }
    let (text, tint) = counter(h, f, state);
    let proof = if !h.wild_hit {
        "Land a hit for credit".into()
    } else if h.at.distance(f.at) > wild::LEASH * 0.8 {
        "Hit counted   ·   Move closer".into()
    } else {
        "Hit counted   ·   Stay nearby".into()
    };
    (
        (text.into(), tint),
        (proof, if h.wild_hit { GUARDING } else { SILK }),
    )
}

pub(super) fn draw(
    g: HudLayout,
    h: &Hero,
    v: &View,
    rehearsal: bool,
    interactive: bool,
    out: &mut HudEvent,
) -> bool {
    let Some(f) = target(v) else {
        return false;
    };
    let u = g.u;
    let r = g.quest;
    let near = h.wild_joined || h.at.distance(f.at) <= 250.;
    let hot = near && interactive && u.hit(r);
    if interactive && !dialogue::active() && (is_key_pressed(KeyCode::F5) || (hot && u.clicked(r)))
    {
        crate::ui::atlas::select_hunt();
        out.open = Some(Overlay::Map);
    }
    if !near {
        return false;
    }
    let state = beat(h, f);
    let result_title = result(h, f);
    let title = match state {
        _ if rehearsal && f.hp == 0 && matches!(result_title, "Pearl earned" | "Victory") => {
            "Hunt cleared"
        }
        Beat::Patrol if rehearsal && f.hp > 0 => "Storm rehearsal",
        Beat::Between | Beat::Charge(_) | Beat::Ring(_) | Beat::Open(_) if f.storm_wounded() => {
            "Frenzy"
        }
        Beat::Between | Beat::Charge(_) | Beat::Ring(_) | Beat::Open(_) => "Highland hunt",
        _ => result(h, f),
    };
    let tint = if f.hp == 0 && matches!(result_title, "Pearl earned" | "Victory") {
        OPEN
    } else if f.storm_wounded() && h.wild_joined {
        RISK
    } else if h.wild_joined {
        GUARDING
    } else {
        SILK
    };
    wash(
        u,
        Rect::new(r.x, 0., u.w - r.x, r.bottom() - 2.),
        34.,
        28.,
        INK,
    );
    let cap = Rect::new(r.right() - 28., r.y, 28., 18.);
    keycap(u, cap, "F5", 12., tint, hot);
    let label = if hot { "Hunt map" } else { title };
    u.serif(label, r.x, r.y + 16., 17., tint);
    rule(u, r.x, r.y + 24., r.w, HAIRLINE);
    let ((mut line, tone), (mut detail, ink)) = details(h, f, state);
    if rehearsal && !h.wild_joined {
        if title == "Hunt cleared" {
            line = "Storm Pearl preview   ·   No save".into();
        }
        detail = "F7 Retry   ·   1/2/3 Schools".into();
    }
    let size = if u.text_w(&line, 14.) <= r.w {
        14.
    } else {
        12.
    };
    u.typefit(&line, r.x, r.y + 44., r.w, size, tone);
    u.typefit(&detail, r.x, r.y + 64., r.w, 12.5, ink);
    true
}

// Seconds are transmitted as 50ms simulation ticks. Two decimal places
// keep the last 0.05s distinguishable from zero.
fn clock(ticks: u8) -> String {
    format!("{:.2}s", ticks as f32 * world::TICK)
}

pub(super) fn bar(g: HudLayout, f: &Foe, h: &Hero) {
    let u = g.u;
    let r = g.encounter;
    let state = beat(h, f);
    let tint = state.tint();
    let x = r.x + 10.;
    let width = r.w - 20.;
    wash(u, r, 24., 18., INK);
    let center = vec2(r.x + 21., r.y + 13.);
    polygon(u, center, 8, 16., 22.5, blend(INK, tint, 0.36));
    polygon(u, center, 8, 14.8, 22.5, INK_LIGHT);
    crest(u, center, 0.74, tint);
    let hp = format!("{} / {} HP", f.hp, f.max_hp);
    let hx = x + width - u.text_w(&hp, 12.);
    let size = if title_width(u, wild::NAME, 17.) <= hx - r.x - 47. {
        17.
    } else {
        15.
    };
    u.serif(wild::NAME, r.x + 42., r.y + 18., size, IVORY);
    u.text(&hp, hx, r.y + 17., 12., IVORY);
    let life = (f.hp as f32 / f.max_hp.max(1) as f32).min(1.);
    let y = r.y + 27.;
    let fill = width * life;
    u.fill(Rect::new(x - 1., y - 1., width + 2., 8.), INK);
    u.fill(Rect::new(x, y, width, 6.), INK_LIGHT);
    u.fill(Rect::new(x, y, fill, 6.), blend(LIFE, INK, 0.34));
    u.fill(Rect::new(x, y, fill, 4.), LIFE);
    rule(u, x, y, fill, blend(LIFE, SILK, 0.52));
    for n in 1..4 {
        let x = x + width * n as f32 / 4.;
        u.fill(Rect::new(x - 0.65, y, 1.3, 6.), INK);
        if n == 2 {
            polygon(u, vec2(x, y + 3.), 4, 4., 0., INK);
            polygon(
                u,
                vec2(x, y + 3.),
                4,
                2.6,
                0.,
                if f.storm_wounded() { RISK } else { SILK },
            );
        }
    }
    let message = state.instruction(f);
    let clock_info = match state {
        Beat::Open(t) => Some((t, wild::STORM_OPENING_TICKS)),
        Beat::Charge(_) | Beat::Ring(_) => f.telegraph.map(|m| (m.ticks, m.initial)),
        _ => None,
    };
    if let Some((ticks, total)) = clock_info {
        let time = clock(ticks);
        let tx = x + width - u.text_w(&time, 13.5);
        let room = tx - x - 5.;
        let size = if u.text_w(&message, 14.) <= room {
            14.
        } else {
            12.
        };
        u.typefit(&message, x, r.y + 50., room, size, tint);
        u.text(&time, tx, r.y + 50., 13.5, tint);
        let frac = (ticks as f32 / total.max(1) as f32).min(1.);
        u.fill(Rect::new(x, r.y + 55., width, 2.5), INK_LIGHT);
        u.fill(Rect::new(x, r.y + 55., width * frac, 2.5), tint);
        polygon(u, vec2(x + width * frac, r.y + 56.25), 4, 2.8, 0., IVORY);
    } else {
        let size = if u.text_w(&message, 13.) <= width {
            13.
        } else {
            11.6
        };
        centered(
            u,
            &message,
            r.center().x,
            r.y + 51.,
            size,
            if f.storm_wounded() { RISK } else { SOFT },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Input, World};

    #[test]
    fn volunteering_and_hitting_are_distinct_credit_steps_on_a_wire_snapshot() {
        let mut w = World::new();
        let id = w.join("River", School::MistFan).unwrap();
        w.start_wild_preview(id);
        let before = w.view(id);
        let visitor = &before.heroes[0];
        assert!(prompt(visitor, &before).is_some());
        assert_eq!(place(visitor), "Highland Springs");
        assert_eq!(result(visitor, target(&before).unwrap()), "On patrol");
        for action in [TALK, BLADE] {
            w.input(
                id,
                Input {
                    actions: action,
                    ..Default::default()
                },
            );
            w.step();
            let v: View =
                serde_json::from_slice(&serde_json::to_vec(&w.view(id)).unwrap()).unwrap();
            let h = &v.heroes[0];
            let f = target(&v).unwrap();
            assert!(f.wild_engaged && h.wild_joined);
            assert!(prompt(h, &v).is_none());
            assert!(!h.storm_pearl());
            assert_eq!(h.wild_hit, action == BLADE);
            assert_eq!(credit(h, f).contains("Hit counted"), action == BLADE);
        }
    }

    #[test]
    fn ordinary_player_strikes_open_a_real_timed_counter_on_the_wire() {
        let mut w = World::new();
        let id = w.join("Hunter", School::MistFan).unwrap();
        w.start_wild_preview(id);
        for tick in 0..=17 {
            let actions = match tick {
                0 => TALK,
                1 | 9 | 17 => BLADE,
                _ => 0,
            };
            w.input(
                id,
                Input {
                    actions,
                    ..Default::default()
                },
            );
            w.step();
        }
        let v: View = serde_json::from_slice(&serde_json::to_vec(&w.view(id)).unwrap()).unwrap();
        let h = &v.heroes[0];
        let f = target(&v).unwrap();
        assert_eq!(beat(h, f), Beat::Open(wild::STORM_OPENING_TICKS));
        assert!(
            beat(h, f)
                .instruction(f)
                .contains(&format!("+{}%", wild::STORM_OPENING_BONUS))
        );
        let mut outside = h.clone();
        outside.wild_joined = false;
        assert_eq!(beat(&outside, f), Beat::Watching);
        assert!(!beat(&outside, f).instruction(f).contains('%'));
        assert_eq!(clock(1), "0.05s");
    }

    #[test]
    fn sidestep_ring_safety_and_exhaustion_use_actual_warning_and_resources() {
        let mut w = World::new();
        let id = w.join("Hunter", School::JadeBlade).unwrap();
        w.start_wild_preview(id);
        w.input(
            id,
            Input {
                actions: TALK,
                ..Default::default()
            },
        );
        w.step();
        let v = w.view(id);
        let mut h = v.heroes[0].clone();
        let mut f = target(&v).unwrap().clone();
        assert_eq!(beat(&h, &f), Beat::Charge(true));
        h.qi = 0;
        assert!(!counter(&h, &f, beat(&h, &f)).0.starts_with("G "));
        h.qi = world::GUARD_COST;
        h.guard_cooldown = 8;
        assert!(!counter(&h, &f, beat(&h, &f)).0.starts_with("G "));
        h.guard_cooldown = 0;
        assert!(counter(&h, &f, beat(&h, &f)).0.starts_with("G "));
        h.combo = 2;
        assert!(counter(&h, &f, beat(&h, &f)).0.starts_with("J "));
        h.at.x += wild::CHARGE_HALF_WIDTH + 5.;
        h.combo = 0;
        assert_eq!(beat(&h, &f), Beat::Charge(false));
        f.telegraph = Some(world::Telegraph {
            at: f.at,
            kind: AttackKind::WildRing,
            radius: wild::RING_OUTER,
            ticks: 12,
            initial: wild::RING_TICKS,
            direction: None,
        });
        h.at = f.at;
        assert_eq!(beat(&h, &f), Beat::Ring(false));
        h.at.z += wild::RING_INNER + 2.;
        assert_eq!(beat(&h, &f), Beat::Ring(true));
        h.at.z = f.at.z + wild::RING_OUTER + 1.;
        assert_eq!(beat(&h, &f), Beat::Ring(false));
        assert!(!counter(&h, &f, beat(&h, &f)).0.starts_with("G "));
        f.telegraph = None;
        f.hp = f.max_hp / 2;
        assert!(beat(&h, &f).instruction(&f).contains("Two charges"));
    }

    #[test]
    fn no_unearned_victory_label_for_bystanders_or_a_previous_win() {
        let mut w = World::new();
        let id = w.join("Bystander", School::StoneStaff).unwrap();
        let v = w.view(id);
        let mut h = v.heroes[0].clone();
        let mut f = target(&v).unwrap().clone();
        f.hp = 0;
        h.wild_wins = 1;
        assert_eq!(result(&h, &f), "Hunt ended");
        h.notice = "Storm Antler: Hunt ended without a landed hit.".into();
        assert_eq!(result(&h, &f), "No credit");
        h.notice = "Storm Antler: Victory recorded. Your Storm Pearl is already bound.".into();
        assert_eq!(result(&h, &f), "Victory");
        assert!(!reward(&h).contains("+8"));
    }
}
