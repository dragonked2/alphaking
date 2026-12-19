//! Lantern Vault. Only the walk uses client state; damage, attack geometry,
//! ward progress and the pendant are all read from the current snapshot.
use super::super::GuideAction;
use super::*;
use lantern_vale::{navigation, world::AttackKind};

const EMBER: Color = Color::new(1., 0.64, 0.39, 1.);
const GOLD: Color = Color::new(1., 0.87, 0.43, 1.);
const JADE: Color = Color::new(0.43, 0.96, 0.85, 1.);
const COURT: Point = Point::new(vault::GUARDIAN.x, vault::GUARDIAN.z + 54.);
// Stop shy of the NPC. Walking to his exact origin stacks two figures.
const TENDER: Point = Point::new(vault::KEEPER.x + 14., vault::KEEPER.z - 16.);

#[derive(Clone, Copy, PartialEq, Debug)]
enum Action {
    Walk(Point),
    Stop,
    Speak,
    Raise,
    Claim,
    Inspect,
}

fn action(h: &Hero, foe: Option<&Foe>, guiding: bool) -> Option<Action> {
    if guiding {
        return Some(Action::Stop);
    }
    Some(match h.vault {
        Vault::Unstarted | Vault::Claim => {
            if h.at.distance(vault::KEEPER) > 55. {
                Action::Walk(TENDER)
            } else if h.vault == Vault::Claim {
                Action::Claim
            } else {
                Action::Speak
            }
        }
        Vault::Ward if h.at.distance(vault::LEVER) <= 37. => Action::Raise,
        Vault::Ward => Action::Walk(vault::LEVER),
        Vault::Trial => {
            // Keep P stable at the lever even if the guardian has already
            // closed the gap. Never chase a moving foe once inside the court.
            if vault::contains(h.at)
                && (h.at.distance(COURT) < 24.
                    || h.at.z < vault::LEVER.z - 37.
                        && foe.is_some_and(|f| f.hp > 0 && f.at.distance(h.at) <= 128.))
            {
                return None;
            }
            Action::Walk(COURT)
        }
        Vault::Complete => Action::Inspect,
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Observer,
    Ready,
    Warning { sweep: bool, danger: bool },
    Exposed(u8),
    Recovery,
}

fn state(f: &Foe, h: &Hero) -> State {
    if f.hp == 0 || h.vault != Vault::Trial || !vault::contains(h.at) {
        return State::Observer;
    }
    if let Some(t) = f.telegraph.filter(|t| t.kind.is_vault()) {
        return State::Warning {
            sweep: t.kind == AttackKind::VaultSweep,
            danger: t.contains(h.at) && navigation::clear_path(t.at, h.at),
        };
    }
    if f.vault_opening_ticks() > 0 {
        State::Exposed(f.vault_opening_ticks())
    } else if f.vault_last_attack().is_some() && f.vault_recovery_ticks() > 0 {
        State::Recovery
    } else {
        State::Ready
    }
}

fn guard_available(h: &Hero) -> bool {
    h.guard_cooldown <= 1
        && h.qi >= world::GUARD_COST
        && h.guard_ticks == 0
        && !(h.effect == Some(Effect::Dash) && h.effect_ticks > 0)
}

fn tactic(f: &Foe, h: &Hero) -> &'static str {
    match state(f, h) {
        State::Warning { danger: true, .. } => {
            let ticks = f.telegraph.unwrap().ticks;
            if h.vow_ticks > ticks {
                "Vow active   ·   Hold fire"
            } else if h.guard_ticks > ticks {
                "Guard up   ·   Hold fire"
            } else if !guard_available(h) {
                "No guard   ·   Move clear"
            } else if ticks <= h.parry_window_ticks() {
                "G   Parry now"
            } else {
                "G   Parry at the gold mark"
            }
        }
        State::Warning { danger: false, .. } => "Clear   ·   Stay off the lines",
        State::Observer => "Enter the inner court",
        State::Ready if f.hp <= f.max_hp / 2 => "Two sweeps, then a cross",
        State::Ready => "Parry to expose its armor",
        State::Exposed(_) | State::Recovery => {
            if h.at.distance(f.at) > h.school.reach() || !navigation::clear_path(h.at, f.at) {
                "Close in to strike"
            } else if h.cooldowns[0] <= 1 {
                "J   Strike now"
            } else if h.cooldowns[1] <= 1 && h.qi >= h.art_cost() {
                "K   Cast your art"
            } else {
                "Watch your cooldowns"
            }
        }
    }
}

// A square-cut ward pendant echoes the four gates of the arena. The center
// changes between cross, lane and broken armor instead of relying on color.
fn seal(u: Layout, c: Vec2, state: State, color: Color) {
    polygon(u, c, 8, 15., 22.5, blend(INK, color, 0.58));
    polygon(u, c, 8, 13.5, 22.5, INK);
    let p = |x, y| c + vec2(x, y);
    for x in [-1., 1.] {
        for y in [-1., 1.] {
            let d = p(x * 8., y * 8.);
            u.line(d, p(x * 4., y * 8.), 1.3, color);
            u.line(d, p(x * 8., y * 4.), 1.3, color);
        }
    }
    match state {
        State::Warning { sweep, .. } => {
            u.line(p(0., -9.), p(0., 9.), 3., color);
            if !sweep {
                u.line(p(-9., 0.), p(9., 0.), 3., color);
            }
        }
        State::Exposed(_) => {
            for s in [-1., 1.] {
                u.line(p(2. * s, -5.), p(7. * s, 0.), 2., color);
                u.line(p(7. * s, 0.), p(2. * s, 5.), 2., color);
            }
        }
        _ => {
            polygon(u, c, 4, 7., 0., color);
            polygon(u, c, 4, 3., 0., INK);
        }
    }
}

pub(super) fn bar(g: HudLayout, f: &Foe, h: &Hero) {
    let u = g.u;
    let r = g.encounter;
    let beat = state(f, h);
    let second = f.hp <= f.max_hp / 2;
    let tint = match beat {
        State::Warning { danger: true, .. } => EMBER,
        State::Warning { danger: false, .. } | State::Exposed(_) => JADE,
        State::Observer => SOFT,
        _ if second => EMBER,
        _ => SILK,
    };
    wash(u, r, 23., 18., INK);
    seal(u, vec2(r.x + 19., r.y + 17.), beat, tint);
    let x = r.x + 41.;
    let w = r.right() - x - 8.;
    let hp = format!("{} / {} HP", f.hp, f.max_hp);
    let hx = x + w - u.text_w(&hp, 12.);
    let size = if title_width(u, "Vaultkeeper", 17.) <= hx - x - 4. {
        17.
    } else {
        14.
    };
    u.serif("Vaultkeeper", x, r.y + 17., size, IVORY);
    u.text(&hp, hx, r.y + 16., 12., IVORY);
    let y = r.y + 25.;
    let life = (f.hp as f32 / f.max_hp.max(1) as f32).min(1.);
    u.fill(Rect::new(x, y, w, 7.), INK_LIGHT);
    u.fill(Rect::new(x, y, w * life, 7.), blend(LIFE, INK, 0.34));
    u.fill(Rect::new(x, y, w * life, 4.), LIFE);
    let halfway = vec2(x + w * 0.5, y + 3.5);
    polygon(u, halfway, 4, 5., 0., INK);
    polygon(u, halfway, 4, 3., 0., if second { EMBER } else { SILK });

    let bonus;
    let (hint, clock) = match beat {
        State::Warning { sweep, danger } => {
            let t = f.telegraph.unwrap();
            let hint = match (sweep, danger) {
                (false, true) => "Cross   ·   Diagonal gap",
                (true, true) => "Sweep   ·   Sidestep",
                (false, false) => "Cross   ·   Clear",
                (true, false) => "Sweep   ·   Clear",
            };
            (hint, Some((t.ticks, t.initial)))
        }
        State::Exposed(ticks) => {
            bonus = format!("Armor open   ·   +{}% damage", vault::OPENING_BONUS);
            (bonus.as_str(), Some((ticks, vault::OPENING_TICKS)))
        }
        State::Observer => ("Watching the trial", None),
        State::Recovery => ("Recovering   ·   Counterattack", None),
        State::Ready if second => ("Phase II   ·   Faster wards", None),
        State::Ready => ("Phase I   ·   Cross and sweep", None),
    };
    let x = r.x + 8.;
    let w = r.w - 16.;
    let right = if let Some((ticks, total)) = clock {
        let secs = format!("{:.2}s", ticks as f32 * world::TICK);
        let right = x + w - u.text_w(&secs, 13.);
        u.text(&secs, right, r.y + 49., 13., tint);
        let unit = w / total.max(1) as f32;
        let y = r.y + 55.;
        let head = (ticks as f32 * unit).min(w);
        rule(u, x, y, w, INK_LIGHT);
        u.fill(Rect::new(x, y - 1., head, 2.), tint);
        if matches!(beat, State::Warning { danger: true, .. })
            && guard_available(h)
            && h.vow_ticks <= ticks
        {
            let zone = (h.parry_window_ticks() as f32 * unit).min(w);
            u.fill(Rect::new(x, y - 1.5, zone, 3.), GOLD);
            u.line(vec2(x + zone, y - 4.), vec2(x + zone, y + 4.), 1.5, GOLD);
        }
        polygon(u, vec2(x + head, y), 4, 3.5, 0., INK);
        polygon(u, vec2(x + head, y), 4, 2.3, 0., IVORY);
        right - 5.
    } else {
        x + w
    };
    u.typefit(hint, x, r.y + 49., right - x, 13.5, tint);
}

fn heading(h: &Hero, f: Option<&Foe>, rehearsal: bool) -> &'static str {
    match h.vault {
        Vault::Unstarted => "Meet the Vault Tender",
        Vault::Ward if rehearsal && h.notice.starts_with("You fell.") => "Raise the ward again",
        Vault::Ward => "Raise the bronze ward",
        Vault::Trial if f.is_some_and(|f| f.hp == 0) => "Await the Vaultkeeper",
        Vault::Trial if f.is_some_and(|f| f.vault_opening_ticks() > 0) => "Armor exposed",
        Vault::Trial if f.is_some_and(|f| f.hp <= f.max_hp / 2) => "Second ward",
        Vault::Trial => "Defeat the Vaultkeeper",
        Vault::Claim => "Claim the Ward Pendant",
        Vault::Complete if h.ward_pendant => "Pendant equipped",
        Vault::Complete => "Ward Pendant earned",
    }
}

pub(super) fn draw(
    g: HudLayout,
    h: &Hero,
    v: &View,
    rehearsal: bool,
    guiding: bool,
    interactive: bool,
    out: &mut HudEvent,
) -> bool {
    // A harbor job can still be active while visiting the vault. Restore
    // its navigation as soon as the player leaves the grounds.
    if !rehearsal
        && !tracks_vault(h)
        && !(h.expedition == Expedition::Complete && vault::contains(h.at))
    {
        return false;
    }
    let f = v.foes.iter().find(|f| f.vault);
    let cmd = action(h, f, guiding);
    let u = g.u;
    let r = g.quest;
    let interactive = interactive && !dialogue_active();
    let cap = Rect::new(r.x, r.y, r.w, 42.);
    let hot = interactive && u.hit(cap);
    let show_reset = rehearsal && !g.compact;
    let height = if show_reset {
        r.bottom() + 13.
    } else {
        r.bottom() - 3.
    };
    let tint = match h.vault {
        Vault::Complete | Vault::Claim => JADE,
        Vault::Trial if f.is_some_and(|f| f.vault_opening_ticks() > 0) => JADE,
        Vault::Trial if f.is_some_and(|f| f.hp > 0 && f.hp <= f.max_hp / 2) => EMBER,
        _ => SILK,
    };
    wash(u, Rect::new(r.x, 0., u.w - r.x, height), 36., 26., INK);
    let (step, label) = match h.vault {
        Vault::Unstarted => (0, "TENDER"),
        Vault::Ward => (1, "LEVER"),
        Vault::Trial => (2, "TRIAL"),
        Vault::Claim => (3, "RETURN"),
        Vault::Complete => (4, "CLEARED"),
    };
    let top = if hot {
        "OPEN VAULT JOURNAL".to_owned()
    } else if rehearsal && g.compact {
        "F7 Reset   ·   1/2/3   ·   No save".to_owned()
    } else {
        format!("LANTERN VAULT   /   {label}")
    };
    u.typefit(
        &top,
        r.x,
        r.y + 11.,
        r.w - 62.,
        11.,
        if hot { IVORY } else { tint },
    );
    for i in 0..4 {
        let at = vec2(r.right() - 50. + 15. * i as f32, r.y + 7.);
        if i < 3 {
            u.line(at + vec2(5., 0.), at + vec2(10., 0.), 1., HAIRLINE);
        }
        polygon(
            u,
            at,
            4,
            4.5,
            0.,
            if i < step {
                JADE
            } else if i == step {
                tint
            } else {
                HAIRLINE
            },
        );
        if i >= step {
            polygon(u, at, 4, 3., 0., INK);
        }
        if i == step {
            polygon(u, at, 4, 2., 0., tint);
        }
    }
    let title = match (cmd, f) {
        (Some(Action::Walk(_) | Action::Stop), Some(f))
            if matches!(state(f, h), State::Warning { danger: true, .. }) =>
        {
            tactic(f, h)
        }
        _ => heading(h, f, rehearsal),
    };
    if title_width(u, title, 17.) < r.w {
        u.serif(title, r.x, r.y + 32., 17., IVORY);
    } else {
        u.typefit(title, r.x, r.y + 32., r.w, 15., IVORY);
    }
    rule(u, r.x, r.y + 40., r.w, HAIRLINE);
    if hot && u.clicked(cap) {
        open_log(out);
        VAULT_LOG.set(Some(true));
    }

    let row = Rect::new(r.x, r.y + 42., r.w, 29.);
    let key = match cmd {
        Some(Action::Walk(_) | Action::Stop) => "P",
        Some(Action::Inspect) => "I",
        _ => "E",
    };
    let hover = interactive && cmd.is_some() && u.hit(row);
    let distance;
    let text = match cmd {
        Some(Action::Walk(goal)) => {
            let dest = match h.vault {
                Vault::Ward => "lever",
                Vault::Trial => "inner court",
                _ => "Tender",
            };
            let m = (h.at.distance(goal) / 24.).round().max(1.) as i32;
            distance = format!("Guide to {dest}   ·   {m} m");
            &distance
        }
        Some(Action::Stop) => "Stop guide",
        Some(Action::Raise) => "Pull the lever",
        Some(Action::Speak) => "Begin the trial",
        Some(Action::Claim) => "Claim   ·   45 silver + 175 XP",
        Some(Action::Inspect) if h.ward_pendant => "Pack   ·   Review pendant",
        Some(Action::Inspect) => "Equip in Pack",
        None => match f {
            Some(f) if f.hp > 0 => tactic(f, h),
            _ => "Wait in the inner court",
        },
    };
    let tone = if hover { IVORY } else { tint };
    let x = if cmd.is_some() {
        if hover {
            u.fill(row, INK_LIGHT);
        }
        let keybox = Rect::new(row.x + 1., row.center().y - 10., 20., 20.);
        u.fill(keybox, tone);
        centered(u, key, keybox.center().x, row.center().y + 4.5, 13., INK);
        keybox.right() + 7.
    } else {
        row.x
    };
    let width = row.right() - x;
    let size = if u.text_w(text, 13.5) <= width {
        13.5
    } else {
        12.
    };
    u.typefit(
        text,
        x,
        row.center().y + 5.,
        width,
        size,
        if cmd.is_some() { tone } else { IVORY },
    );
    if show_reset {
        u.typefit(
            "F7 Reset   ·   1/2/3 Schools   ·   No save",
            row.x,
            row.bottom() + 12.,
            row.w,
            11.5,
            SOFT,
        );
    }
    if interactive && (hover && u.clicked(row) || key == "P" && is_key_pressed(KeyCode::P)) {
        match cmd {
            Some(Action::Walk(p)) => out.guide = Some(GuideAction::Route(p)),
            Some(Action::Stop) => out.guide = Some(GuideAction::Stop),
            Some(Action::Inspect) => out.open = Some(Overlay::Pack),
            Some(Action::Claim | Action::Speak | Action::Raise) => out.action |= TALK,
            None => {}
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Input, World};

    fn step(w: &mut World, id: u64, actions: u8) -> View {
        w.input(
            id,
            Input {
                actions,
                ..Input::default()
            },
        );
        w.step();
        w.view(id)
    }

    fn arrive(w: &mut World, id: u64, goal: Point) -> View {
        let mut v = w.view(id);
        for waypoint in navigation::plan(v.heroes[0].at, goal).unwrap() {
            for _ in 0..60 {
                let at = v.heroes[0].at;
                if at.distance(waypoint) < 5. {
                    break;
                }
                let (x, z) = navigation::axes(waypoint.x - at.x, waypoint.z - at.z);
                w.input(
                    id,
                    Input {
                        x,
                        z,
                        ..Input::default()
                    },
                );
                w.step();
                v = w.view(id);
            }
            assert!(v.heroes[0].at.distance(waypoint) < 5.);
        }
        v
    }

    fn foe(v: &View) -> &Foe {
        v.foes.iter().find(|f| f.vault).unwrap()
    }

    #[test]
    fn guided_legs_reach_talk_ranges_and_waiting_at_the_lever_keeps_p() {
        let mut w = World::new();
        let id = w.join("Vault", School::JadeBlade).unwrap();
        w.start_vault_preview(id);
        let v = w.view(id);
        assert_eq!(action(&v.heroes[0], None, false), Some(Action::Speak));
        let v = step(&mut w, id, TALK);
        assert_eq!(
            action(&v.heroes[0], None, false),
            Some(Action::Walk(vault::LEVER))
        );
        assert_eq!(action(&v.heroes[0], None, true), Some(Action::Stop));
        let v = arrive(&mut w, id, vault::LEVER);
        assert_eq!(action(&v.heroes[0], None, false), Some(Action::Raise));
        step(&mut w, id, TALK);
        for _ in 0..18 {
            step(&mut w, id, 0);
        }
        let v = w.view(id);
        assert!(foe(&v).telegraph.is_some());
        assert_eq!(
            action(&v.heroes[0], Some(foe(&v)), false),
            Some(Action::Walk(COURT))
        );
        let v = arrive(&mut w, id, COURT);
        assert_eq!(action(&v.heroes[0], Some(foe(&v)), false), None);
        let mut h = v.heroes[0].clone();
        h.vault = Vault::Claim;
        assert_eq!(action(&h, None, false), Some(Action::Walk(TENDER)));
        let v = arrive(&mut w, id, TENDER);
        h.at = v.heroes[0].at;
        assert_eq!(action(&h, None, false), Some(Action::Claim));
        h.vault = Vault::Complete;
        assert_eq!(action(&h, None, false), Some(Action::Inspect));
    }

    #[test]
    fn perfect_parry_notch_and_armor_bonus_follow_wire_state() {
        let mut w = World::new();
        let id = w.join("Ward", School::MistFan).unwrap();
        w.start_vault_preview(id);
        step(&mut w, id, TALK);
        arrive(&mut w, id, vault::LEVER);
        step(&mut w, id, TALK);
        let mut v = arrive(&mut w, id, COURT);
        for _ in 0..40 {
            if foe(&v)
                .telegraph
                .is_some_and(|t| t.ticks <= v.heroes[0].parry_window_ticks())
            {
                break;
            }
            v = step(&mut w, id, 0);
        }
        let warning = foe(&v).telegraph.unwrap();
        assert_eq!(warning.kind, AttackKind::VaultCross);
        assert_eq!(tactic(foe(&v), &v.heroes[0]), "G   Parry now");
        let mut exhausted = v.heroes[0].clone();
        exhausted.qi = 0;
        assert!(!tactic(foe(&v), &exhausted).starts_with("G "));
        for i in 0..warning.ticks {
            v = step(&mut w, id, if i == 0 { GUARD } else { 0 });
        }
        let v: View = serde_json::from_slice(&serde_json::to_vec(&v).unwrap()).unwrap();
        let h = &v.heroes[0];
        assert_eq!(state(foe(&v), h), State::Exposed(vault::OPENING_TICKS));
        assert_eq!(tactic(foe(&v), h), "J   Strike now");
        let mut spectator = h.clone();
        spectator.vault = Vault::Ward;
        assert_eq!(state(foe(&v), &spectator), State::Observer);
    }

    #[test]
    fn sweep_clearance_is_measured_across_both_ends_and_respects_walls() {
        let mut w = World::new();
        let id = w.join("Sweep", School::StoneStaff).unwrap();
        w.start_vault_preview(id);
        w.awaken_vault();
        let v = w.view(id);
        let mut f = foe(&v).clone();
        let mut h = v.heroes[0].clone();
        h.vault = Vault::Trial;
        f.telegraph = Some(world::Telegraph {
            at: COURT,
            kind: AttackKind::VaultSweep,
            initial: 19,
            ticks: 10,
            radius: 108.,
            direction: Some(Point::new(0., 1.)),
        });
        for s in [-1., 1.] {
            h.at = Point::new(COURT.x, COURT.z + 45. * s);
            assert_eq!(
                state(&f, &h),
                State::Warning {
                    sweep: true,
                    danger: true
                }
            );
            h.at.x += vault::SWEEP_HALF_WIDTH + 1.;
            assert_eq!(
                state(&f, &h),
                State::Warning {
                    sweep: true,
                    danger: false
                }
            );
        }
        h.at = Point::new(192., 300.);
        f.telegraph.as_mut().unwrap().at = Point::new(192., 236.);
        assert!(f.telegraph.unwrap().contains(h.at));
        assert_eq!(
            state(&f, &h),
            State::Warning {
                sweep: true,
                danger: false
            }
        );
    }
}
