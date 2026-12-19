//! A compact, server-driven companion strip beside the character. Temporary
//! effects never overwrite the experience threshold or the two commands.
use super::*;
use crate::ui::iconography::{Inlay, Mark, glyph};
use lantern_vale::companion::{
    CompanionCommand, FOX_COOLDOWN_TICKS, FOX_STANCE_RECOVERY, FOX_WARD_RECOVERY, FOX_WARD_TICKS,
    FoxMove, FoxStance, fox_level_xp,
};

pub(in crate::ui) const EMBER: Color = Color::new(1., 0.67, 0.35, 1.);
const WARD: Color = Color::new(0.502, 0.85, 1., 1.);

pub(in crate::ui) fn seconds(ticks: u16) -> String {
    let tenths = ((f32::from(ticks) * world::TICK * 10.) - 0.0001).ceil() as u32;
    format!("{}.{:01}s", tenths / 10, tenths % 10)
}

pub(in crate::ui) fn progress(h: &Hero) -> (f32, String) {
    if let Some((xp, next)) = h.fox_progress() {
        // The simulation stores cumulative XP. Only paint the current
        // level's interval so level 119 doesn't start at a nearly full rail.
        let floor = fox_level_xp(h.companion_level());
        let need = next.saturating_sub(floor).max(1);
        let have = xp.saturating_sub(floor).min(need);
        (
            f32::from(have) / f32::from(need),
            format!("{have}/{need} XP"),
        )
    } else if h.companion_level() == 0 {
        (0., "Locked".into())
    } else {
        (1., "MAX".into())
    }
}

// A profile, not the old fox's symmetrical mask. The square nose and
// heavy ruff still read at handheld size next to the actual bond progress.
pub(in crate::ui) fn crest(u: Layout, c: Vec2, r: f32, h: &Hero) {
    let p = |x, y| (c + vec2(x, y) * (r / 16.)) * u.k;
    let ash = if h.companion_active {
        Color::new(0.72, 0.81, 0.83, 1.)
    } else {
        SOFT
    };
    let slate = blend(ash, INK, 0.46);
    let shadow = blend(ash, INK, 0.72);
    let tint = if h.fox_ward_ticks > 0 {
        WARD
    } else if h.fox_mark.is_some() {
        GUARDING
    } else if h.companion_active {
        WARD
    } else {
        slate
    };
    polygon(u, c, 28, r + 1., 0., blend(INK, tint, 0.56));
    polygon(u, c, 28, r - 0.4, 0., Color::new(0.06, 0.12, 0.17, 1.));
    ring(u, c, r, progress(h).0, tint);
    for (pts, colour) in [
        ([(-10., 7.), (-6., -5.), (1., 6.)], slate),
        ([(-11., 4.), (-5., -10.), (0., 2.)], slate),
        ([(-7., -3.), (-5., -11.), (-0.4, -5.)], ash),
        ([(-6., -3.), (1., -6.), (6., -1.)], ash),
        ([(-6., -3.), (7., -0.8), (1., 6.)], ash),
        ([(1., 6.), (6., -0.8), (12., 0.9)], ash),
        ([(1., 6.), (12., 0.9), (11.5, 4.2)], ash),
        ([(-8., 10.), (-6., 1.), (2., 6.1)], slate),
        ([(-8., 10.), (2., 6.1), (0., 10.6)], slate),
        ([(-6., 5.), (-10., 8.), (-12., 5.)], ash),
        ([(1., 6.), (11.5, 4.2), (10.4, 5.5)], shadow),
        ([(9.4, 0.4), (12.7, 1.1), (11.5, 4.)], INK),
        ([(1.3, -2.9), (4.5, -2.), (2., -1.1)], INK),
        ([(2.2, -2.5), (3.8, -2.2), (2.5, -1.65)], EMBER),
    ] {
        let [a, b, c] = pts.map(|(x, y)| p(x, y));
        draw_triangle(a, b, c, colour);
    }
}

const LINEN: Color = Color::new(0.86, 0.77, 0.62, 1.);
const DRESSING: Color = Color::new(0.65, 0.77, 0.68, 1.);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum State {
    Ready,
    Resting,
    Locked,
    Full,
    Down,
    Practice,
    Acting,
    Cooldown(u16, u16),
    Effect(u16, u16),
}

impl State {
    fn timer(self) -> Option<(u16, u16)> {
        match self {
            Self::Cooldown(left, total) | Self::Effect(left, total) => Some((left, total)),
            _ => None,
        }
    }

    fn caption(self) -> Option<String> {
        Some(match self {
            Self::Ready => return None,
            Self::Resting => "Rest".into(),
            Self::Locked => "Lv 3".into(),
            Self::Full => "Full".into(),
            Self::Down => "Down".into(),
            Self::Practice => "Locked".into(),
            Self::Acting => "Busy".into(),
            Self::Cooldown(left, _) | Self::Effect(left, _) => seconds(left),
        })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Control {
    Mend,
    Ward,
    Stance,
}

impl Control {
    const ALL: [Self; 3] = [Self::Mend, Self::Ward, Self::Stance];

    fn state(self, h: &Hero, ward_allowed: bool) -> State {
        if self == Self::Ward && h.companion_level() < 3 {
            return State::Locked;
        }
        if !h.companion_active {
            return State::Resting;
        }
        match self {
            Self::Mend if h.hp == 0 => State::Down,
            Self::Mend if h.companion_cooldown > 0 => {
                State::Cooldown(h.companion_cooldown, FOX_COOLDOWN_TICKS)
            }
            Self::Mend if h.hp >= h.max_hp => State::Full,
            Self::Ward if !ward_allowed => State::Practice,
            Self::Ward if h.fox_ward_ticks > 0 => {
                State::Effect(h.fox_ward_ticks.into(), FOX_WARD_TICKS.into())
            }
            Self::Ward if h.fox_ward_cooldown > 0 => {
                State::Cooldown(h.fox_ward_cooldown, FOX_WARD_RECOVERY)
            }
            Self::Stance if h.hp == 0 => State::Down,
            Self::Stance if h.fox_stance_cooldown > 0 => {
                State::Cooldown(h.fox_stance_cooldown, FOX_STANCE_RECOVERY)
            }
            Self::Stance if h.fox_move.is_some_and(|m| m.ticks > 0) => State::Acting,
            _ => State::Ready,
        }
    }

    fn request(self, h: &Hero, ward_allowed: bool) -> Option<CompanionCommand> {
        (self.state(h, ward_allowed) == State::Ready).then_some(match self {
            Self::Mend => CompanionCommand::Assist,
            Self::Ward => CompanionCommand::Ward,
            Self::Stance => CompanionCommand::CycleStance,
        })
    }

    fn visual(self, stance: FoxStance) -> (&'static str, Mark, Color) {
        match self {
            Self::Mend => ("Mend", Mark::Mend, DRESSING),
            Self::Ward => ("Ward", Mark::Ward, WARD),
            Self::Stance => match stance {
                FoxStance::Balanced => ("Balance", Mark::Balance, LINEN),
                FoxStance::Assault => ("Assault", Mark::Pounce, EMBER),
                FoxStance::Guard => ("Guard", Mark::Guard, WARD),
            },
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Mend => "N",
            Self::Ward => "Shift+N",
            Self::Stance => "Shift+B",
        }
    }

    fn help(self, h: &Hero, state: State) -> (String, String) {
        let heading = match self {
            Self::Mend => format!("Wolf Mend   ·   {}", self.key()),
            Self::Ward => format!("Ember Ward   ·   {}", self.key()),
            Self::Stance => format!("{} posture   ·   {}", h.fox_stance.label(), self.key()),
        };
        let msg = match state {
            State::Locked => "Unlock Ember Ward at Lantern Wolf level 3.".into(),
            State::Practice => "Ember Ward is unavailable in scored practice.".into(),
            State::Resting => "Click Call on the wolf crest to activate these commands.".into(),
            State::Down => "Unavailable while you are down.".into(),
            State::Full => "You are at full health. Mend only heals missing HP.".into(),
            State::Acting => "Wait for the wolf to finish its current action.".into(),
            State::Cooldown(t, _) => format!("Recovering for {}.", seconds(t)),
            State::Effect(t, _) => {
                format!("Your next unguarded hit is covered for {}.", seconds(t))
            }
            State::Ready => match self {
                Self::Mend => format!("Restore up to {} missing HP.", h.companion_heal()),
                Self::Ward => format!(
                    "Reduce the next hit by {}%, up to {} damage.",
                    h.fox_ward_percent(),
                    h.fox_ward_limit()
                ),
                Self::Stance => format!(
                    "{} Click or press {} to cycle.",
                    h.fox_stance.description(),
                    self.key()
                ),
            },
        };
        (heading, msg)
    }
}

fn bond_card(g: HudLayout) -> Rect {
    Rect::new(g.player.x, g.player.y + 68., g.player.w, 48.)
}

fn tiles(card: Rect) -> [Rect; 3] {
    let start = card.x + 46.;
    let w = (card.right() - 5. - start - 4.) / 3.;
    std::array::from_fn(|i| Rect::new(start + i as f32 * (w + 2.), card.y + 22., w, 24.))
}

fn effect(h: &Hero) -> Option<(String, Color)> {
    if !h.companion_active {
        return None;
    }
    if h.fox_ward_ticks > 0 {
        Some((
            format!("Ember Ward   {}", seconds(h.fox_ward_ticks.into())),
            WARD,
        ))
    } else if let Some(m) = h.fox_mark.filter(|m| m.ticks > 0) {
        Some((
            format!(
                "Mark +{}   {}",
                h.fox_mark_damage(),
                seconds(m.ticks.into())
            ),
            EMBER,
        ))
    } else if let Some(m) = h.fox_move.filter(|m| m.ticks > 0) {
        Some((
            match m.kind {
                FoxMove::Pounce => "Wolf pounce",
                FoxMove::Guard => "Wolf guarded",
                FoxMove::Ward => "Ember Ward",
            }
            .into(),
            LINEN,
        ))
    } else if let Some(gain) = h.fox_xp_gain.filter(|g| g.amount > 0 && g.ticks > 0) {
        Some((
            format!(
                "+{} bond XP{}",
                gain.amount,
                if gain.leveled { "  ·  Level up" } else { "" }
            ),
            GUARDING,
        ))
    } else {
        None
    }
}

/// Snapshot-backed controls. Keyboard and mouse queue the same authoritative
/// simulation commands. Hover/readout never spends resources or changes stance.
pub(super) fn vitals(
    g: HudLayout,
    h: &Hero,
    interactive: bool,
    ward_allowed: bool,
    out: &mut HudEvent,
) {
    let u = g.u;
    let card = bond_card(g);
    let x = card.x + 46.;
    let right = card.right() - 5.;
    let on = h.companion_active;
    let level = h.companion_level();
    let edge = opacity(if on { LINEN } else { SOFT }, 0.58);
    u.fill(card, Color::new(0.040, 0.072, 0.082, 0.95));
    rule(u, card.x, card.y, card.w, edge);
    rule(u, card.x, card.bottom(), card.w, opacity(edge, 0.34));

    let toggle = Rect::new(card.x + 2., card.y + 2., 40., card.h - 4.);
    let on_crest = interactive && u.hit(toggle);
    let mut help = None;
    if on_crest {
        u.fill(toggle, blend(INK_LIGHT, LINEN, 0.13));
        if u.clicked(toggle) {
            out.companion = Some(CompanionCommand::Toggle);
        }
        help = Some((
            "Lantern Wolf".into(),
            if on {
                "Click to rest the wolf; bond and posture are kept."
            } else {
                "Click to call the wolf and enable its commands."
            }
            .into(),
        ));
    }
    u.line(
        vec2(x - 3., card.y + 4.),
        vec2(x - 3., card.bottom() - 4.),
        1.,
        edge,
    );
    crest(u, vec2(toggle.center().x, card.y + 19.5), 14., h);
    centered(
        u,
        if on { "Rest" } else { "Call" },
        toggle.center().x,
        card.bottom() - 5.,
        10.,
        if on_crest { IVORY } else { SOFT },
    );

    let (fill, xp) = progress(h);
    let tint = if on { WARD } else { SOFT };
    let s = if g.compact { 10.5 } else { 12. };
    let xp_x = right - u.text_w(&xp, s);
    let full = format!("Lantern Wolf  Lv {level}");
    let short = format!("Wolf  Lv {level}");
    let title = if u.text_w(&full, s) < xp_x - x - 4. {
        &full
    } else {
        &short
    };
    u.typefit(title, x, card.y + 12.8, xp_x - x - 4., s, IVORY);
    u.text(&xp, xp_x, card.y + 12.8, s, tint);
    u.fill(Rect::new(x, card.y + 16.7, right - x, 2.8), INK_LIGHT);
    u.fill(Rect::new(x, card.y + 16.7, (right - x) * fill, 2.8), tint);

    for (control, rect) in Control::ALL.into_iter().zip(tiles(card)) {
        let state = control.state(h, ward_allowed);
        let (label, icon, accent) = control.visual(h.fox_stance);
        let hovered = interactive && u.hit(rect);
        let ready = state == State::Ready;
        let lit = ready || matches!(state, State::Effect(_, _));
        let shade = if lit { accent } else { blend(SOFT, INK, 0.17) };
        u.fill(
            rect,
            if hovered {
                blend(INK_LIGHT, shade, 0.18)
            } else {
                INK_LIGHT
            },
        );
        if hovered || lit {
            rule(
                u,
                rect.x + 1.,
                rect.y,
                rect.w - 2.,
                opacity(shade, if hovered { 0.78 } else { 0.40 }),
            );
        }
        if let Some((left, total)) = state.timer() {
            let progress = f32::from(left.min(total)) / f32::from(total);
            rule(
                u,
                rect.x + 1.,
                rect.bottom() - 1.,
                (rect.w - 2.) * progress,
                shade,
            );
        }
        glyph(
            u,
            vec2(rect.x + 7., rect.y + 7.4),
            0.39,
            icon,
            Inlay {
                face: shade,
                light: blend(shade, IVORY, 0.57),
                shade: blend(shade, INK, 0.51),
            },
        );
        let title = match (label, rect.w < 48.) {
            ("Balance", true) => "Bal.",
            ("Assault", true) => "Atk",
            _ => label,
        };
        u.typefit(
            title,
            rect.x + 14.,
            rect.y + 11.,
            rect.w - 16.,
            if rect.w < 49. { 9. } else { 10. },
            IVORY,
        );

        let caption = state.caption();
        let key = control.key();
        let font = if rect.w < 49. { 8.1 } else { 9. };
        let baseline = rect.bottom() - 3.8;
        let room = rect.w - 4.;
        let fits_both = caption
            .as_ref()
            .is_some_and(|txt| u.text_w(txt, font) + u.text_w(key, font) + 3. <= room);
        if fits_both {
            u.text(key, rect.x + 2., baseline, font, LINEN);
            let txt = caption.as_deref().unwrap();
            u.text(
                txt,
                rect.right() - 2. - u.text_w(txt, font),
                baseline,
                font,
                shade,
            );
        } else {
            let txt = caption.as_deref().unwrap_or(key);
            centered(
                u,
                txt,
                rect.center().x,
                baseline,
                font,
                if caption.is_some() { shade } else { LINEN },
            );
        }
        if hovered {
            help = Some(control.help(h, state));
            if u.clicked(rect) {
                out.companion = control.request(h, ward_allowed);
            }
        }
    }

    let y = card.bottom() + 3.;
    let mut help_top = y;
    if let Some((text, tint)) = effect(h) {
        let w = u.text_w(&text, 10.) + 13.;
        let r = Rect::new(card.x + 1., y, w, 17.);
        wash(u, r, 5., 2., INK);
        u.text(&text, r.x + 6., r.y + 12., 10., tint);
        help_top = r.bottom() + 4.;
    }
    if let Some((title, detail)) = help {
        let w = (u.text_w(&detail, 11.) + 18.)
            .max(u.text_w(&title, 12.) + 18.)
            .clamp(145., 368.)
            .min(u.w - card.x - 12.);
        let r = Rect::new(card.x + 1., help_top, w, 53.);
        u.fill(r, INK);
        rule(u, r.x, r.y, r.w, LINEN);
        u.typefit(&title, r.x + 8., r.y + 16., w - 16., 12., IVORY);
        u.two_lines(&detail, r.x + 8., r.y + 31., w - 16., 11., SOFT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::{
        companion::{FOX_LEVEL_2_XP, FOX_MAX_XP, FoxMark},
        world::World,
    };

    #[test]
    fn dedicated_companion_card_fits_compact_and_desktop_hud() {
        for (w, h) in [(640., 360.), (1024., 640.), (1920., 1080.), (2560., 1080.)] {
            let g = HudLayout::for_size(w, h);
            let r = bond_card(g);
            assert!(r.right() <= g.player.right() && r.bottom() <= g.player.bottom());
            assert!(r.y >= g.player.y + 68. && !r.overlaps(&g.quest));
            let tiles = tiles(r);
            for i in 0..tiles.len() {
                assert!(tiles[i].w >= 42. && tiles[i].right() < r.right());
                assert!(tiles[i].y >= r.y && tiles[i].bottom() <= r.bottom());
                assert!(tiles[..i].iter().all(|other| !tiles[i].overlaps(other)));
            }
        }
    }

    #[test]
    fn fox_strip_tracks_unlocks_marks_and_the_last_tick() {
        let mut w = World::new();
        let id = w.join("Ming", School::JadeBlade).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        assert_eq!(progress(&h), (0., "Locked".into()));
        h.seal_unlocked = true;
        h.companion_active = true;
        h.fox_xp = Some(FOX_LEVEL_2_XP);
        assert_eq!(progress(&h).0, 0.);
        assert!(progress(&h).1.starts_with("0/"));
        h.fox_mark = Some(FoxMark { foe: 0, ticks: 1 });
        assert!(effect(&h).unwrap().0.contains("0.1s"));
        h.fox_mark = None;
        use lantern_vale::companion::FOX_MAX_LEVEL;
        for level in [3, FOX_MAX_LEVEL - 1] {
            h.fox_xp = Some(fox_level_xp(level));
            assert_eq!(progress(&h).0, 0.);
            assert!(!progress(&h).1.contains("MAX"));
            h.fox_xp = Some(fox_level_xp(level + 1) - 1);
            assert!((0.9..1.).contains(&progress(&h).0));
        }
        h.fox_xp = Some(FOX_MAX_XP);
        assert!(progress(&h).1.contains("MAX"));
        assert_eq!(Control::Ward.key(), "Shift+N");
        h.fox_ward_ticks = 80;
        assert!(effect(&h).unwrap().0.contains("4.0s"));
        assert_eq!(Control::Ward.state(&h, false), State::Practice);
        h.fox_ward_ticks = 0;
        h.fox_ward_cooldown = 1;
        assert_eq!(
            Control::Ward.state(&h, true).caption().as_deref(),
            Some("0.1s")
        );
    }

    #[test]
    fn command_tiles_follow_unlock_eligibility_and_never_predict_posture() {
        let mut w = World::new();
        let id = w.join("Ming", School::JadeBlade).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        h.seal_unlocked = true;
        assert_eq!(Control::Mend.state(&h, true), State::Resting);
        assert_eq!(Control::Ward.state(&h, true), State::Locked);
        assert!(Control::Stance.request(&h, true).is_none());
        h.companion_active = true;
        assert_eq!(Control::Mend.state(&h, true), State::Full);
        h.hp -= 1;
        assert_eq!(
            Control::Mend.request(&h, true),
            Some(CompanionCommand::Assist)
        );
        assert_eq!(Control::Stance.key(), "Shift+B");
        assert_eq!(
            Control::Stance.request(&h, true),
            Some(CompanionCommand::CycleStance)
        );
        assert_eq!(h.fox_stance, FoxStance::Balanced);
        h.fox_stance_cooldown = 1;
        assert!(Control::Stance.request(&h, true).is_none());
        h.fox_stance_cooldown = 0;
        h.fox_move = Some(lantern_vale::companion::FoxBeat {
            kind: FoxMove::Guard,
            at: h.at,
            foe: None,
            ticks: 1,
        });
        assert_eq!(Control::Stance.state(&h, true), State::Acting);
        h.fox_xp = Some(fox_level_xp(3));
        assert_eq!(
            Control::Ward.request(&h, true),
            Some(CompanionCommand::Ward)
        );
        assert!(Control::Ward.request(&h, false).is_none());
    }
}
