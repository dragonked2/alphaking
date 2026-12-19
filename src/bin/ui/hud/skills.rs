//! Client-side readout of server skill timers and costs. Requests always go
//! through the same simulation as a keyboard press; no predicted resources.
use super::*;
use lantern_vale::world::{Foe, TargetAim};
mod sigils;
pub(super) const COUNT: usize = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    Basic(u8),
    Second,
}
#[derive(Clone, Copy)]
struct Skill {
    key: &'static str,
    label: &'static str,
    action: Action,
    cooldown: u8,
    recovery: u8,
    cost: u16,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Blocked {
    SafeZone,
    NoTonic,
    FullHealth,
    Qi(u16),
    Cooldown(u8),
}

impl Skill {
    fn blocked(self, h: &Hero, sparring: bool) -> Option<Blocked> {
        if matches!(self.action, Action::Basic(BLADE | ART) | Action::Second)
            && city::contains(h.at)
            && !sparring
        {
            Some(Blocked::SafeZone)
        } else if matches!(self.action, Action::Basic(TONIC)) && h.tonics == 0 {
            Some(Blocked::NoTonic)
        } else if matches!(self.action, Action::Basic(TONIC)) && h.hp >= h.max_hp {
            Some(Blocked::FullHealth)
        } else if let Some(gap) = self.cost.checked_sub(h.qi).filter(|&gap| gap > 0) {
            Some(Blocked::Qi(gap))
        } else if self.cooldown > 0 {
            Some(Blocked::Cooldown(self.cooldown))
        } else {
            None
        }
    }

    fn aim_hint(self, h: &Hero, target: Option<&Foe>) -> Option<TargetAim> {
        let reach = match self.action {
            Action::Basic(BLADE) => Some(h.school.reach()),
            Action::Basic(ART) => h.school.targeted_art_reach(false),
            Action::Second => h.school.targeted_art_reach(true),
            _ => None,
        }?;
        let aim = h.target_aim(target?, reach);
        (aim != TargetAim::Clear).then_some(aim)
    }

    fn disabled(self, h: &Hero, sparring: bool) -> bool {
        self.blocked(h, sparring).is_some()
    }

    fn request(self, h: &Hero, sparring: bool, out: &mut HudEvent) {
        if !self.disabled(h, sparring) {
            match self.action {
                Action::Basic(action) => out.action |= action,
                Action::Second => out.second_art = true,
            }
        }
    }
}
fn skills(h: &Hero) -> [Skill; COUNT] {
    use Action::*;
    let skill = |key, label, action, cooldown, recovery, cost| Skill {
        key,
        label,
        action,
        cooldown,
        recovery,
        cost,
    };
    [
        skill(
            "J",
            if h.school == School::MistFan {
                "Arrow"
            } else if h.combo == 2 {
                "Finish"
            } else {
                "Strike"
            },
            Basic(BLADE),
            h.cooldowns[0],
            8,
            0,
        ),
        skill(
            "K",
            match h.school {
                School::JadeBlade => "Crescent",
                School::MistFan => "Moonshot",
                School::StoneStaff => "Bell",
            },
            Basic(ART),
            h.cooldowns[1],
            h.art_cooldown(),
            h.art_cost(),
        ),
        skill(
            "H",
            match h.school {
                School::JadeBlade => "Flash",
                School::MistFan => "Retreat",
                School::StoneStaff => "Ward",
            },
            Second,
            h.second_art_cooldown,
            h.second_art_cooldown(),
            h.second_art_cost(),
        ),
        skill("SPC", "Dash", Basic(DASH), h.cooldowns[2], 46, 10),
        skill("G", "Guard", Basic(GUARD), h.guard_cooldown, 30, 12),
        skill("R", "Tonic", Basic(TONIC), 0, 1, 0),
    ]
}

const WARNING: Color = Color::new(1., 0.60, 0.47, 1.);

fn school_accent(s: School) -> Color {
    match s {
        School::JadeBlade => color_u8!(150, 177, 151, 255),
        School::MistFan => color_u8!(151, 174, 192, 255),
        School::StoneStaff => color_u8!(203, 169, 117, 255),
    }
}

/// A technique always keeps its silhouette and name. State text takes the
/// resource cell, never the artwork; the detailed cost stays in the tooltip.
fn status(
    blocked: Option<Blocked>,
    warning: Option<&str>,
    live: Option<u8>,
) -> Option<(String, Color)> {
    if let Some(t) = live {
        return Some((format!("{}s", countdown(t)), GUARDING));
    }
    match blocked {
        Some(Blocked::Cooldown(t)) => Some((format!("{}s", countdown(t)), IVORY)),
        Some(Blocked::SafeZone) => Some(("Safe".into(), SOFT)),
        Some(Blocked::Qi(_)) => Some(("Qi!".into(), WARNING)),
        Some(Blocked::NoTonic) => Some(("×0".into(), WARNING)),
        Some(Blocked::FullHealth) => None,
        None => warning.map(|label| (label.to_owned(), WARNING)),
    }
}

fn compact_label(label: &'static str) -> &'static str {
    match label {
        "Crescent" => "Sweep",
        "Moonshot" => "Moon",
        "Retreat" => "Back",
        "Absorb" => "Vow",
        "Finish" => "End",
        _ => label,
    }
}

fn tooltip(s: Skill, h: &Hero, sparring: bool) -> String {
    let prefix = format!("[{}] {}", s.key, s.label);
    if let Some(blocked) = s.blocked(h, sparring) {
        return match blocked {
            Blocked::SafeZone => format!("{prefix} · Weapons rest inside Moonwater Quay."),
            Blocked::NoTonic => {
                format!("{prefix} · None left. Merchant Wen at Jade Pass sells tonics.")
            }
            Blocked::FullHealth => format!("{prefix} · Health is full; save this tonic for later."),
            Blocked::Qi(gap) => format!("{prefix} · Need {gap} more Qi (cost {})", s.cost),
            Blocked::Cooldown(ticks) => format!("{prefix} · Ready in {}s", countdown(ticks)),
        };
    }
    let timing = format!(
        "{} Qi · {:.1}s recovery",
        s.cost,
        f32::from(s.recovery) * world::TICK
    );
    let readout = match s.action {
        Action::Basic(BLADE) if h.school == School::MistFan => format!(
            "Arrow · {} / {} / {} damage on consecutive shots. Click or Tab to lock a foe.",
            h.strike_damage(1),
            h.strike_damage(2),
            h.strike_damage(3)
        ),
        Action::Basic(BLADE) => format!(
            "Strike   ·   {} / {} / {} damage on consecutive hits. The third finishes the chain.",
            h.strike_damage(1),
            h.strike_damage(2),
            h.strike_damage(3)
        ),
        Action::Basic(ART) => format!(
            "{}   ·   {} damage   ·   {timing}   ·   {}",
            h.school.art(),
            h.art_damage(),
            match h.school {
                School::JadeBlade => "Sweep nearby foes.",
                School::MistFan => "Target one enemy at long range. A missed lock spends no Qi.",
                School::StoneStaff => "Guard and recover up to 32 HP.",
            }
        ),
        Action::Second => {
            let hit = h.second_art_damage();
            let dmg = if hit > 0 {
                format!("{hit} damage   ·   ")
            } else {
                String::new()
            };
            format!(
                "{}   ·   {dmg}{timing}   ·   {}",
                h.school.second_art(),
                h.school.second_art_description()
            )
        }
        Action::Basic(DASH) => format!("Dash   ·   {timing}   ·   Burst in your facing direction."),
        Action::Basic(GUARD) => {
            format!("Guard   ·   {timing}   ·   Time it just before impact to parry.")
        }
        _ => format!(
            "Trail tonic   ·   Restore {} health.",
            (h.max_hp - h.hp).min(55)
        ),
    };
    format!("[{}] {readout}", s.key)
}

// Round up to avoid showing '0.0' while the action is still on cooldown.
fn countdown(ticks: u8) -> String {
    let tenths = (ticks as f32 * world::TICK * 10. - 0.0001).ceil() as u32;
    format!("{}.{}", tenths / 10, tenths % 10)
}

pub(super) fn draw(
    g: HudLayout,
    h: &Hero,
    interactive: bool,
    sparring: bool,
    target: Option<&Foe>,
    out: &mut HudEvent,
) -> Option<String> {
    let u = g.u;
    let d = g.deck;
    let mut tip = None;
    let school_tone = school_accent(h.school);
    let plate = Color::new(0.038, 0.064, 0.068, 0.91);
    wash(u, d, 14., 5., plate);
    let rail = opacity(SILK, 0.57);
    for y in [d.y, d.bottom()] {
        rule(u, d.x + 2., y, d.w - 4., rail);
    }

    for (i, s) in skills(h).into_iter().enumerate() {
        let slot = g.slot(i);
        let x = slot.center().x;
        let hot = interactive && u.hit(slot);
        let blocked = s.blocked(h, sparring);
        let disabled = blocked.is_some();
        let aim = (!disabled).then(|| s.aim_hint(h, target)).flatten();
        let warning = match aim {
            Some(TargetAim::Unavailable) => Some(("Wait", "Cannot hit this target yet.")),
            Some(TargetAim::OutOfRange) => Some(("Range", "Locked target is out of range.")),
            Some(TargetAim::Obstructed) => Some(("Cover", "Locked target is behind cover.")),
            _ => None,
        };
        let parry = s.action == Action::Basic(GUARD)
            && h.effect == Some(Effect::Parry)
            && h.effect_ticks > 0;
        let vow = s.action == Action::Second && h.vow_ticks > 0;
        let guard = s.action == Action::Basic(GUARD) && h.guard_ticks > 0;
        let empower = s.action == Action::Second
            && h.school == School::JadeBlade
            && h.combo >= 2
            && !disabled;
        let active = parry || vow || guard || empower;
        let used = h.effect_ticks > 0
            && matches!(
                (h.effect, s.action),
                (Some(Effect::Strike), Action::Basic(BLADE))
                    | (Some(Effect::Art), Action::Basic(ART))
                    | (Some(Effect::SecondArt), Action::Second)
                    | (Some(Effect::Dash), Action::Basic(DASH))
                    | (Some(Effect::Guard | Effect::Parry), Action::Basic(GUARD))
                    | (Some(Effect::Heal), Action::Basic(TONIC))
            );
        let accent = if active {
            GUARDING
        } else if i < 3 {
            school_tone
        } else {
            SILK
        };
        if hot || active || used {
            let panel = Rect::new(slot.x + 1., slot.y + 1., slot.w - 2., slot.h - 2.);
            u.fill(
                panel,
                blend(
                    plate,
                    accent,
                    if active {
                        0.16
                    } else if hot {
                        0.11
                    } else {
                        0.07
                    },
                ),
            );
        }
        if i > 0 {
            u.line(
                vec2(slot.x - 1., slot.y + 6.),
                vec2(slot.x - 1., slot.bottom() - 6.),
                1.,
                opacity(HAIRLINE, 0.43),
            );
        }
        // Short ruled accents on used / selected actions, a thin duration rail
        // below the key while cooling. Never dim the whole deck or cover artwork.
        if active || hot || used {
            let span = (slot.w - 7.) * if active || hot { 1. } else { 0.65 };
            rule(u, x - span * 0.5, slot.y + 1., span, accent);
        }
        let live_time = if vow {
            Some((h.vow_ticks, 20))
        } else if guard && !parry {
            Some((h.guard_ticks, 7))
        } else {
            None
        };
        if let Some((ticks, total)) = live_time
            .or_else(|| (s.cooldown > 0 && !parry).then_some((s.cooldown, s.recovery.max(1))))
        {
            let span = (slot.w - 8.) * f32::from(ticks.min(total)) / f32::from(total);
            rule(
                u,
                slot.x + 4.,
                slot.bottom() - 1.,
                span,
                opacity(accent, 0.85),
            );
        }
        let c = vec2(x, slot.y + if slot.h < 62. { 17. } else { 19. });
        sigils::draw(
            u,
            c,
            s.action,
            h.school,
            slot.w,
            slot.h,
            disabled && !active && !hot,
            active || used || hot,
        );
        let label = if parry {
            "Parry"
        } else if vow {
            "Absorb"
        } else if empower {
            "Flash +"
        } else {
            s.label
        };
        let label_y = slot.bottom() - 20.5;
        let size = if slot.w < 49. {
            11.
        } else if slot.w < 64. {
            12.5
        } else {
            13.
        };
        let label = if u.text_w(label, size) > slot.w - 5. {
            compact_label(label)
        } else {
            label
        };
        let name_w = u.text_w(label, size).min(slot.w - 5.);
        u.typefit(
            label,
            x - name_w * 0.5,
            label_y,
            slot.w - 5.,
            size,
            if active {
                GUARDING
            } else if disabled {
                SOFT
            } else {
                IVORY
            },
        );

        let space = s.key == "SPC";
        let key_text = if space && slot.w >= 65. {
            "Space"
        } else {
            s.key
        };
        let key_size = if space { 9. } else { 11. };
        let key_w = (u.text_w(key_text, key_size) + 7.).max(14.);
        let key = Rect::new(slot.x + 3., slot.bottom() - 15., key_w, 12.);
        let key_tint = if hot || used {
            IVORY
        } else if disabled && !active {
            SOFT
        } else {
            accent
        };
        super::keycap(u, key, key_text, key_size, key_tint, used || active || hot);

        let read_left = key.right() + 2.;
        let read_w = (slot.right() - 3. - read_left).max(1.);
        let read_center = read_left + read_w * 0.5;
        if let Some((label, tint)) = status(
            blocked.filter(|_| !parry),
            warning.map(|(s, _)| s),
            live_time.map(|(t, _)| t),
        ) {
            let size = if read_w < 24. { 8.5 } else { 10. };
            let label = if read_w < u.text_w(&label, size) {
                // Keep the actual number at tiny sizes, omit only its unit.
                label
                    .strip_suffix('s')
                    .filter(|v| v.contains('.'))
                    .unwrap_or(&label)
            } else {
                &label
            };
            let width = u.text_w(label, size);
            u.typefit(
                label,
                read_left + (read_w - width).max(0.) * 0.5,
                key.bottom() - 1.,
                read_w,
                size,
                tint,
            );
        } else if s.action == Action::Basic(BLADE) {
            let separation = (read_w / 3.).min(6.);
            for n in 0..3 {
                let p = vec2(
                    read_center + separation * (n as f32 - 1.),
                    key.center().y + 0.4,
                );
                let lit = n < h.combo;
                polygon(
                    u,
                    p,
                    4,
                    (separation * 0.38).min(2.65),
                    0.,
                    if lit { SILK } else { HAIRLINE },
                );
                if !lit {
                    polygon(u, p, 4, (separation * 0.22).min(1.55), 0., INK);
                }
            }
        } else {
            let amount = if s.action == Action::Basic(TONIC) {
                format!("×{}", h.tonics)
            } else if read_w >= 30. {
                format!("{} qi", s.cost)
            } else {
                format!("{}", s.cost)
            };
            let tint = if s.action == Action::Basic(TONIC) {
                SOFT
            } else {
                accent
            };
            centered(u, &amount, read_center, key.bottom() - 1., 10., tint);
        }
        if hot {
            tip = Some(warning.map_or_else(
                || tooltip(s, h, sparring),
                |(_, message)| format!("[{}] {} · {message}", s.key, s.label),
            ));
            if u.clicked(slot) {
                s.request(h, sparring, out);
            }
        }
    }
    tip
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::World;
    #[test]
    fn compact_readout_prioritizes_active_duration_and_eligibility() {
        assert_eq!(compact_label("Moonshot"), "Moon");
        assert_eq!(compact_label("Retreat"), "Back");
        assert_eq!(compact_label("Guard"), "Guard");
        assert_eq!(
            status(Some(Blocked::Cooldown(8)), Some("Cover"), Some(3))
                .unwrap()
                .0,
            "0.2s"
        );
        assert_eq!(
            status(Some(Blocked::Cooldown(8)), Some("Cover"), None)
                .unwrap()
                .0,
            "0.4s"
        );
        assert!(status(Some(Blocked::FullHealth), None, None).is_none());
        assert_eq!(status(None, Some("Cover"), None).unwrap().0, "Cover");
        assert!(status(None, None, None).is_none());
    }

    #[test]
    fn block_reason_matches_the_actual_click_gate() {
        let mut w = World::new();
        let id = w.join("Walker", School::JadeBlade).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        h.at = city::SPAR_ENTRY;
        h.qi = 0;
        h.tonics = 0;
        assert_eq!(skills(&h)[1].blocked(&h, false), Some(Blocked::SafeZone));
        assert_eq!(
            skills(&h)[1].blocked(&h, true),
            Some(Blocked::Qi(h.art_cost()))
        );
        assert_eq!(skills(&h)[5].blocked(&h, true), Some(Blocked::NoTonic));
        h.tonics = 1;
        h.hp = h.max_hp;
        assert_eq!(skills(&h)[5].blocked(&h, true), Some(Blocked::FullHealth));
        h.qi = 100;
        h.cooldowns[1] = 3;
        let skill = skills(&h)[1];
        assert_eq!(skill.blocked(&h, true), Some(Blocked::Cooldown(3)));
        assert!(tooltip(skill, &h, true).contains("Ready in"));
        let mut event = HudEvent::default();
        skill.request(&h, true, &mut event);
        assert_eq!(event.action, 0);
    }

    #[test]
    fn lock_hint_tracks_range_cover_and_eligibility_without_changing_clicks() {
        use lantern_vale::world::{GATE_X, GATE_Z, Point};
        let mut world = World::new();
        let id = world.join("Keeper", School::MistFan).unwrap();
        let view = world.view(id);
        let mut hero = view.heroes[0].clone();
        let mut foe = view.foes[0].clone();
        hero.at = Point::new(GATE_X - 60., GATE_Z + 58.);
        foe.at = Point::new(GATE_X + 60., GATE_Z + 58.);
        let bar = skills(&hero);
        assert_eq!(
            bar[0].aim_hint(&hero, Some(&foe)),
            Some(TargetAim::OutOfRange)
        );
        assert_eq!(
            bar[1].aim_hint(&hero, Some(&foe)),
            Some(TargetAim::Obstructed)
        );
        hero.at = Point::new(GATE_X - 60., GATE_Z);
        foe.at = Point::new(GATE_X + 60., GATE_Z);
        assert_eq!(bar[1].aim_hint(&hero, Some(&foe)), None);
        assert_eq!(bar[2].aim_hint(&hero, Some(&foe)), None);
        assert_eq!(bar[3].aim_hint(&hero, Some(&foe)), None);
        foe.hp = 0;
        assert_eq!(
            bar[1].aim_hint(&hero, Some(&foe)),
            Some(TargetAim::Unavailable)
        );
        let mut event = HudEvent::default();
        bar[1].request(&hero, false, &mut event);
        assert_eq!(event.action, ART);
    }

    #[test]
    fn secondary_skill_recovery_uses_authoritative_full_duration() {
        for school in School::ALL {
            let mut w = World::new();
            let id = w.join("Keeper", school).unwrap();
            let mut view = w.view(id);
            let h = view.heroes.iter_mut().find(|h| h.id == id).unwrap();
            let duration = h.second_art_cooldown();
            h.second_art_cooldown = duration / 2;
            let second = skills(h)[2];
            assert_eq!(second.recovery, duration);
            assert!(second.cooldown < second.recovery && second.disabled(h, true));
        }
    }

    #[test]
    fn school_art_cost_and_clicks_track_the_snapshot() {
        for school in School::ALL {
            let mut w = World::new();
            let id = w.join("Walker", school).unwrap();
            let mut h = w.view(id).heroes.remove(0);
            let mut out = HudEvent::default();
            h.ward_pendant = true;
            let bar = skills(&h);
            assert_eq!(bar.map(|s| s.key), ["J", "K", "H", "SPC", "G", "R"]);
            let s = bar[2];
            assert_eq!(
                (s.cost, s.recovery),
                (h.second_art_cost(), h.second_art_cooldown())
            );
            assert!(tooltip(s, &h, false).contains(h.school.second_art()));
            h.qi = s.cost - 1;
            s.request(&h, false, &mut out);
            assert!(!out.second_art);
            h.qi = s.cost;
            h.second_art_cooldown = 1;
            skills(&h)[2].request(&h, false, &mut out);
            assert!(!out.second_art);
            h.second_art_cooldown = 0;
            skills(&h)[2].request(&h, false, &mut out);
            assert!(out.second_art);
            assert_eq!(out.action, 0);
            assert_eq!(countdown(1), "0.1");
            assert_eq!(countdown(120), "6.0");
        }
    }
}
