//! The room uses its own positions, timers, and hit points. Don't borrow any
//! public-world vitals, targets or hotkeys, even on the result screen.
use super::*;
use crate::ui::{Intent, party::name};
use lantern_vale::{
    expedition::{
        SEAL_HOLD_TICKS, SILK_DEFENDER, SILK_DODGE_TICKS, SILK_HP, SILK_PARRY_TICKS,
        SilkAction as Act, SilkMember, SilkPhase as Phase, SilkPlace as Place, SilkView,
    },
    wire::PartyAction,
};
const FOCUS_SLASH: Color = Color::new(1., 0.63, 0.87, 1.);
const WARN: Color = Color::new(1., 0.56, 0.34, 1.);

fn scale(w: f32, h: f32) -> Layout {
    let k = (w / 940.).min(h / 520.).clamp(0.29, 1.85);
    Layout {
        k,
        w: w / k,
        h: h / k,
    }
}
fn meter(u: Layout, x: f32, y: f32, w: f32, f: f32, tint: Color) {
    u.fill(Rect::new(x, y, w, 5.), INK_LIGHT);
    u.fill(Rect::new(x, y, w * f.clamp(0., 1.), 5.), tint);
}
fn roster(u: Layout, v: &View, run: &SilkView) {
    let x = 19.;
    let y = 13.;
    let w = 218.;
    wash(
        u,
        Rect::new(0., 0., x + w, 42. * run.members.len() as f32 + 4.),
        33.,
        19.,
        INK,
    );
    for (i, m) in run.members.iter().enumerate() {
        let y = y + i as f32 * 42.;
        let own = v.own == m.id;
        let leader = v.party.as_ref().and_then(|p| p.leader) == Some(m.id);
        if leader {
            polygon(u, vec2(x - 9., y + 4.), 4, 4., 0., SILK);
        }
        let who = if own {
            format!("You · {}", name(v, m.id))
        } else {
            name(v, m.id).to_owned()
        };
        let label = match m.place {
            Place::LeftSeal => "Left",
            Place::RightSeal => "Right",
            Place::Entrance => "Entry",
            Place::Gate => "Gate",
        };
        u.typefit(
            &who,
            x,
            y + 9.,
            w - 76.,
            16.,
            if own { GUARDING } else { IVORY },
        );
        u.text(
            if m.hp == 0 { "Fallen" } else { label },
            x + w - 65.,
            y + 9.,
            14.,
            if m.hp == 0 { WARN } else { SILK },
        );
        meter(
            u,
            x,
            y + 19.,
            w - 54.,
            m.hp as f32 / SILK_HP as f32,
            if m.hp <= 35 { LIFE } else { FOCUS },
        );
        let hp = m.hp.to_string();
        u.text(&hp, x + w - u.text_w(&hp, 15.), y + 25., 15., IVORY);
    }
}
fn upper(u: Layout, run: &SilkView, m: &SilkMember) {
    let clear = run.phase == Phase::Victory;
    let title = match run.phase {
        Phase::Seals => "The Twin Seals",
        Phase::Defender => SILK_DEFENDER,
        Phase::Victory => "Silk Gate cleared",
        Phase::Failed => "Expedition ended",
    };
    let mid = u.w * 0.5;
    let w = 390.;
    let left = mid - w / 2.;
    wash(u, Rect::new(left, 0., w, 86.), 30., 17., INK);
    u.serif(
        title,
        mid - title_width(u, title, 25.) * 0.5,
        34.,
        25.,
        if clear { GUARDING } else { IVORY },
    );
    match run.phase {
        Phase::Seals => {
            meter(
                u,
                left + 12.,
                48.,
                w - 24.,
                run.hold_ticks as f32 / SEAL_HOLD_TICKS as f32,
                GUARDING,
            );
            let msg = if run.both_lit() {
                format!(
                    "Both lit    ·    Hold {:.1}s",
                    SEAL_HOLD_TICKS.saturating_sub(run.hold_ticks) as f32 * world::TICK
                )
            } else {
                "Occupy both seals together for 2s".into()
            };
            centered(u, &msg, mid, 78., 17., SILK);
        }
        Phase::Defender => {
            meter(
                u,
                left + 12.,
                47.,
                w - 24.,
                run.defender_hp as f32 / run.defender_max_hp.max(1) as f32,
                LIFE,
            );
            let hp = format!("{} / {} HP", run.defender_hp, run.defender_max_hp);
            u.text(&hp, left + 12., 76., 16., IVORY);
            let (state, tint) = if let Some(a) = run.warning {
                let targeted = a.targets(m.id);
                let urgent = targeted && a.ticks <= SILK_DODGE_TICKS;
                let active = targeted && m.dodge_ticks.max(m.parry_ticks) > a.ticks;
                let tone = if a.target.is_some() {
                    FOCUS_SLASH
                } else {
                    WARN
                };
                let t = if !targeted {
                    "Strike +25%"
                } else if active {
                    "Guarded"
                } else if urgent {
                    "Dodge now"
                } else {
                    a.name()
                };
                meter(
                    u,
                    left + 153.,
                    84.,
                    w - 165.,
                    a.ticks as f32 / a.initial.max(1) as f32,
                    tone,
                );
                (
                    format!("{t}  ·  {:.2}s", a.ticks as f32 * world::TICK),
                    if active || !targeted { GUARDING } else { tone },
                )
            } else if run.stagger_ticks > 0 {
                (
                    format!(
                        "+50% damage  ·  {:.1}s",
                        run.stagger_ticks as f32 * world::TICK
                    ),
                    GUARDING,
                )
            } else {
                ("On guard".into(), SOFT)
            };
            u.text(
                &state,
                left + w - 12. - u.text_w(&state, 16.),
                76.,
                16.,
                tint,
            );
        }
        _ => centered(u, "Returning to the valley", mid, 69., 17., SOFT),
    }
}
fn hint(run: &SilkView, m: &SilkMember) -> &'static str {
    if m.hp == 0 {
        return "Fallen   ·   Watching your party";
    }
    if run.phase == Phase::Seals {
        if run.both_lit() {
            return "Stay on your seals. The gate is opening.";
        }
        return match m.place {
            Place::LeftSeal => "You stand on the left. A friend must take the right.",
            Place::RightSeal => "You stand on the right. A friend must take the left.",
            _ => "Choose one seal. A friend must take the other.",
        };
    }
    if let Some(w) = run.warning {
        if !w.targets(m.id) {
            return if m.place == Place::Gate {
                "Ally targeted   ·   Strike now for +25% damage"
            } else {
                "Ally targeted   ·   Approach the gate"
            };
        }
        if m.dodge_ticks.max(m.parry_ticks) > w.ticks {
            return "Protected through impact";
        }
        if m.defense_cooldown > w.ticks {
            return "Impact soon   ·   Defense recovering";
        }
        return if w.ticks <= SILK_PARRY_TICKS {
            "Dodge or parry now!"
        } else if w.ticks <= SILK_DODGE_TICKS {
            "Dodge now   ·   Parry in the final 0.3s"
        } else {
            "Time your dodge to the final 0.5s"
        };
    }
    if m.place != Place::Gate {
        "Approach the gate to strike the Custodian."
    } else if !m.contributed {
        "Land a hit and survive to claim credit."
    } else if run.stagger_ticks > 0 {
        "Custodian exposed   ·   Strike for +50% damage"
    } else {
        "Hit counted   ·   Survive to claim credit"
    }
}
fn result<'a>(run: &SilkView, m: &SilkMember, notice: &'a str) -> &'a str {
    if run.phase == Phase::Failed {
        if run.ticks_left == 0 {
            "Time ran out. Regroup with F9 to try again."
        } else {
            "Too few travelers standing. Regroup with F9."
        }
    } else if m.hp == 0 {
        "Fallen   ·   Survive the fight to earn credit."
    } else if !m.contributed {
        "No credit   ·   Land a strike before the final blow."
    } else if m.eligible && !notice.is_empty() {
        notice
    } else {
        "Returning to the valley"
    }
}
fn action(u: Layout, r: Rect, key: &str, title: &str, focus: bool, cd: u8, on: bool) -> bool {
    let hot = on && u.hit(r);
    // Cut a stamped key and a double brass rail into dark lacquer. A broad
    // amber edge is reserved for moves that are useful in this exact tick.
    let tone = if focus {
        SILK
    } else if hot {
        GUARDING
    } else {
        BRONZE
    };
    let inset = Rect::new(r.x + 1., r.y + 3., r.w - 2., r.h - 6.);
    u.fill(inset, if hot { INK_LIGHT } else { INK });
    let top = inset.y;
    let mid = r.y + r.h * 0.5;
    u.fill(
        Rect::new(inset.x, top, inset.w, if focus { 3. } else { 1. }),
        tone,
    );
    rule(
        u,
        inset.x,
        inset.bottom() - 1.,
        inset.w,
        opacity(tone, 0.54),
    );
    if focus {
        u.fill(
            Rect::new(inset.x, top + 3., inset.w, 7.),
            opacity(tone, 0.16),
        );
        for x in [inset.x + 6., inset.right() - 6.] {
            polygon(u, vec2(x, top + 1.), 4, 4., 0., tone);
        }
    }
    let key_w = (u.text_w(key, 15.) + 14.).max(25.);
    let stamp = Rect::new(r.x + 12., mid - 12., key_w, 24.);
    u.fill(stamp, if cd > 0 { SOFT } else { SILK });
    centered(u, key, stamp.x + key_w * 0.5, mid + 5., 15., INK);
    let t = if cd > 0 {
        format!("{:.2}s", cd as f32 * world::TICK)
    } else {
        title.into()
    };
    let fg = if cd > 0 {
        SOFT
    } else if focus {
        SILK
    } else {
        IVORY
    };
    let mark = match key {
        "J" => Some(0),
        "Space" => Some(2),
        "G" => Some(3),
        _ => None,
    };
    let center = (stamp.right() + inset.right() - 4.) * 0.5;
    let mut shift = 0.;
    if let Some(kind) = mark {
        let x = center - u.text_w(&t, 17.) * 0.5;
        // Reuse the three silhouettes from the field combat bar.
        emblem(u, vec2(x - 6., mid), kind, School::JadeBlade, fg, tone);
        shift = 12.;
    } else if key == "A" || key == "D" {
        let x = center - u.text_w(&t, 17.) * 0.5 - 6.;
        ring(u, vec2(x, mid), 10., 1., tone);
        for offset in if key == "D" {
            &[-2., 2.][..]
        } else {
            &[0.][..]
        } {
            u.line(
                vec2(x + offset, mid - 5.),
                vec2(x + offset, mid + 5.),
                2.,
                tone,
            );
        }
        shift = 12.;
    }
    centered(u, &t, center + shift, mid + 6., 17., fg);
    hot && u.clicked(r)
}
pub fn silk_hud(v: &View, run: &SilkView, interactive: bool) -> Intent {
    let Some(m) = run.members.iter().find(|m| m.id == v.own) else {
        return Intent::None;
    };
    let u = scale(screen_width(), screen_height());
    roster(u, v, run);
    upper(u, run, m);
    let party = Rect::new(u.w - 175., 15., 155., 39.);
    u.fill(
        party,
        if interactive && u.hit(party) {
            INK_LIGHT
        } else {
            INK
        },
    );
    centered(u, "F9    Party", party.x + party.w / 2., 41., 17., GUARDING);
    let mut intent = if interactive && u.clicked(party) {
        Intent::Open(Overlay::Party)
    } else {
        Intent::None
    };
    let mid = u.w * 0.5;
    if matches!(run.phase, Phase::Failed | Phase::Victory) {
        let msg = result(run, m, v.party.as_ref().map_or("", |p| &p.notice));
        wash(
            u,
            Rect::new(mid - 320., u.h - 107., 640., 35.),
            37.,
            16.,
            INK,
        );
        centered(u, msg, mid, u.h - 83., 18., SILK);
        if let Some(p) = &v.party
            && p.result_ticks > 0
        {
            let label = format!(
                "Return now   ·   {:.0}s",
                (p.result_ticks as f32 * world::TICK).ceil()
            );
            let clicked = action(
                u,
                Rect::new(mid - 126., u.h - 63., 252., 51.),
                "E",
                &label,
                false,
                0,
                interactive,
            );
            if interactive && (clicked || is_key_pressed(KeyCode::E)) {
                return Intent::Party(PartyAction::Return);
            }
        }
        return intent;
    }
    let sec = (run.ticks_left as f32 * world::TICK).ceil() as u32;
    let t = format!("{}:{:02}   left", sec / 60, sec % 60);
    u.fill(Rect::new(party.x, party.bottom(), party.w, 35.), INK);
    centered(
        u,
        &t,
        party.x + party.w / 2.,
        78.,
        18.,
        if sec <= 10 { WARN } else { IVORY },
    );
    if let Some(w) = run.warning {
        let y = party.bottom() + 35.;
        let target = w.target.map_or(
            "Everyone",
            |id| if id == m.id { "YOU" } else { name(v, id) },
        );
        let tone = if w.target.is_some() {
            FOCUS_SLASH
        } else {
            WARN
        };
        u.fill(Rect::new(party.x, y, party.w, 53.), INK);
        u.typefit(
            &format!(
                "{}  ·  {} HP",
                if w.target.is_some() { "Slash" } else { "Wave" },
                w.damage()
            ),
            party.x + 8.,
            y + 18.,
            party.w - 16.,
            14.,
            tone,
        );
        u.typefit(target, party.x + 8., y + 42., party.w - 16., 17., IVORY);
    }
    let base = u.h - 72.;
    let msg = hint(run, m);
    let span = u.text_w(msg, 18.);
    wash(
        u,
        Rect::new(mid - span / 2. - 5., base - 40., span + 10., 31.),
        30.,
        9.,
        INK,
    );
    centered(u, msg, mid, base - 18., 18., IVORY);
    if m.hp == 0 {
        return intent;
    }
    let seals = run.phase == Phase::Seals;
    let mut act = None;
    let mut slot = |i: usize,
                    keycode: KeyCode,
                    key: &str,
                    title: &str,
                    skill: Act,
                    ready: bool,
                    accent: bool,
                    cd: u8| {
        let enabled = interactive && ready;
        let w = if seals { 242. } else { 206. };
        let count = if seals { 2. } else { 3. };
        let rect = Rect::new(mid + (i as f32 - count / 2.) * w + 4., base, w - 8., 53.);
        if (action(u, rect, key, title, accent, cd, enabled) || is_key_pressed(keycode)) && enabled
        {
            act = Some(skill);
        }
    };
    if seals {
        let left = m.place == Place::LeftSeal;
        let right = m.place == Place::RightSeal;
        slot(
            0,
            KeyCode::A,
            "A",
            if left { "Standing left" } else { "Left seal" },
            Act::LeftSeal,
            !left,
            left,
            0,
        );
        slot(
            1,
            KeyCode::D,
            "D",
            if right {
                "Standing right"
            } else {
                "Right seal"
            },
            Act::RightSeal,
            !right,
            right,
            0,
        );
    } else {
        if m.place != Place::Gate {
            slot(0, KeyCode::E, "E", "Approach", Act::Approach, true, true, 0);
        } else {
            slot(
                0,
                KeyCode::J,
                "J",
                "Strike",
                Act::Strike,
                m.attack_cooldown == 0,
                (run.stagger_ticks > 0 || run.warning.is_some_and(|a| !a.targets(m.id)))
                    && m.attack_cooldown == 0,
                m.attack_cooldown,
            );
        }
        let cd = m.defense_cooldown;
        slot(
            1,
            KeyCode::Space,
            "Space",
            "Dodge",
            Act::Dodge,
            cd == 0,
            cd == 0
                && run
                    .warning
                    .is_some_and(|w| w.targets(m.id) && w.ticks <= SILK_DODGE_TICKS),
            cd,
        );
        slot(
            2,
            KeyCode::G,
            "G",
            "Parry",
            Act::Parry,
            cd == 0,
            cd == 0
                && run
                    .warning
                    .is_some_and(|w| w.targets(m.id) && w.ticks <= SILK_PARRY_TICKS),
            cd,
        );
    }
    if let Some(a) = act {
        intent = Intent::Party(PartyAction::Expedition(a));
    }
    intent
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::expedition::{SilkRun, SilkWarning};
    #[test]
    fn different_seals_then_a_real_approach_are_required_before_striking() {
        let mut run = SilkRun::new(&[1, 2]).unwrap();
        run.input(1, Act::RightSeal).unwrap();
        run.step();
        let v = run.view();
        assert!(hint(&v, &v.members[0]).contains("friend must take the left"));
        run.input(2, Act::LeftSeal).unwrap();
        for _ in 0..SEAL_HOLD_TICKS {
            run.step();
        }
        let v = run.view();
        assert!(hint(&v, &v.members[0]).starts_with("Approach"));
        run.input(1, Act::Approach).unwrap();
        run.step();
        let v = run.view();
        assert!(hint(&v, &v.members[0]).contains("Land a hit"));
        run.input(1, Act::Strike).unwrap();
        run.step();
        let v = run.view();
        assert!(hint(&v, &v.members[0]).starts_with("Hit counted"));
    }
    #[test]
    fn slash_tells_the_target_to_dodge_and_allies_to_strike() {
        let mut v = SilkRun::new(&[1, 2]).unwrap().view();
        v.phase = Phase::Defender;
        for m in &mut v.members {
            m.place = Place::Gate;
        }
        v.warning = Some(SilkWarning {
            target: Some(1),
            ticks: 4,
            initial: 19,
        });
        assert!(hint(&v, &v.members[0]).contains("parry"));
        assert!(hint(&v, &v.members[1]).contains("+25%"));
        v.members[0].dodge_ticks = 5;
        assert_eq!(hint(&v, &v.members[0]), "Protected through impact");
        v.warning.as_mut().unwrap().target = None;
        assert!(hint(&v, &v.members[1]).contains("parry"));
    }
    #[test]
    fn no_repeat_or_ineligible_reward_is_invented() {
        let mut v = SilkRun::new(&[1, 2]).unwrap().view();
        let mut m = v.members[0];
        v.phase = Phase::Victory;
        let repeat = "Silk Gate cleared. This character already earned the Sigil.";
        assert!(result(&v, &m, repeat).starts_with("No credit"));
        m.contributed = true;
        m.eligible = true;
        assert_eq!(result(&v, &m, repeat), repeat);
        m.hp = 0;
        assert!(result(&v, &m, repeat).starts_with("Fallen"));
        v.phase = Phase::Failed;
        v.ticks_left = 0;
        assert!(result(&v, &m, repeat).starts_with("Time ran out"));
    }
}
