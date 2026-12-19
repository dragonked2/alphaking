//! Warden objective panel. The authoritative simulation records solo times
//! and awards credit to nearby participants, not everyone in sight.
use super::*;
use lantern_vale::companion::{GOLD_TICKS, SILVER_TICKS, WARDEN_SILVER, WARDEN_XP, warden_grade};

pub(super) fn time(ticks: u32) -> String {
    // The server steps every 50 ms. Retain hundredths to distinguish runs one tick apart.
    let hundredths = u64::from(ticks) * (world::TICK * 100.).round() as u64;
    format!(
        "{}:{:02}.{:02}",
        hundredths / 6000,
        hundredths / 100 % 60,
        hundredths % 100
    )
}
fn tiers() -> String {
    format!(
        "Gold ≤{:.0}s    ·    Silver ≤{:.0}s",
        GOLD_TICKS as f32 * world::TICK,
        SILVER_TICKS as f32 * world::TICK
    )
}
fn next_unlock(h: &Hero) -> String {
    match h.companion_level() {
        0 => "Warden Seal · 3 relics · Lantern Wolf".to_owned(),
        1 | 2 => {
            let (earned, next) = h.fox_progress().expect("training level");
            format!(
                "Wolf Lv {}  ·  {earned}/{next} XP  ·  {}",
                h.companion_level(),
                if h.companion_level() == 1 {
                    "Mark next"
                } else {
                    "Ward next"
                }
            )
        }
        level => match h.fox_progress() {
            Some((earned, next)) => format!(
                "Wolf Lv {level}  ·  {} XP to next",
                next.saturating_sub(earned)
            ),
            None => format!("Lantern Wolf Lv {level}  ·  MAX"),
        },
    }
}
struct Challenge {
    heading: String,
    detail: String,
    reward: String,
    note: String,
    grade: Option<&'static str>,
    elapsed: Option<u32>,
}

fn summary(h: &Hero, v: &View, online: bool) -> Option<Challenge> {
    let f = v
        .foes
        .iter()
        .find(|f| f.boss && !f.wild && !f.expedition && !f.vault && f.at.distance(h.at) < 250.)?;
    if f.hp == 0 {
        if !online && let Some(t) = h.warden_result {
            return Some(Challenge {
                heading: format!("{}   ·   {}", warden_grade(t), time(t)),
                detail: h.warden_best.map_or_else(
                    || "Trial complete".to_owned(),
                    |t| format!("Personal best    {}", time(t)),
                ),
                reward: "I    Review your gear and wolf".to_owned(),
                note: if h.quest == Quest::Claim {
                    "Return to Elder Lin".to_owned()
                } else {
                    next_unlock(h)
                },
                grade: Some(warden_grade(t)),
                elapsed: None,
            });
        }
        return None;
    }
    if !online && h.warden_measure == world::WardenMeasure::Accepted {
        let first = if h.warden_measure_parries & 1 != 0 {
            "done"
        } else {
            "open"
        };
        let second = if h.warden_measure_parries & 2 != 0 {
            "done"
        } else {
            "open"
        };
        return Some(Challenge {
            heading: "Warden's Measure".to_owned(),
            detail: format!("Opening: {first} · Enraged: {second}"),
            reward: "One clean parry in each phase".to_owned(),
            note: "No healing items or Wolf Mend".to_owned(),
            grade: None,
            elapsed: None,
        });
    }
    let timer = if online { None } else { h.warden_time };
    let heading = if online {
        "Group challenge".to_owned()
    } else {
        timer.map_or_else(
            || "Warden trial".to_owned(),
            |t| format!("Trial   ·   {}", time(t)),
        )
    };
    let detail = if online {
        "Land a hit and stay nearby".to_owned()
    } else {
        tiers()
    };
    let note = if !online
        && h.companion_level() > 0
        && let Some(best) = h.warden_best
    {
        format!("Best    {}   ·   {}", time(best), warden_grade(best))
    } else {
        next_unlock(h)
    };
    Some(Challenge {
        heading,
        detail,
        reward: format!("{WARDEN_XP} XP    ·    {WARDEN_SILVER} silver"),
        note,
        grade: None,
        elapsed: timer,
    })
}

pub(super) fn draw(
    g: HudLayout,
    h: &Hero,
    v: &View,
    online: bool,
    interactive: bool,
    rehearsal: bool,
    guiding: bool,
    out: &mut HudEvent,
) -> bool {
    // The timed result used to consume the entire card, making P stop
    // working after the Warden. Keep the grade and restore the return route.
    // The boss can chase beyond the camp; the result must never hide P
    // merely because a player drew him out to the Reed Road.
    if !rehearsal && h.quest == Quest::Claim && super::oath::draw(g, h, interactive, guiding, out) {
        return true;
    }
    let Some(state) = summary(h, v, online) else {
        return false;
    };
    let u = g.u;
    let mut r = g.quest;
    if !g.compact {
        r.h += 20.;
    }
    let hot = interactive && u.hit(r);
    let graded = state.grade.is_some();
    let practice = rehearsal && !online;
    let accent = match state.grade {
        Some("Silver") => Color::new(0.81, 0.90, 0.96, 1.),
        Some("Bronze") => Color::new(0.97, 0.66, 0.43, 1.),
        _ => SILK,
    };
    wash(
        u,
        Rect::new(r.x + 9., 0., u.w - r.x - 9., r.bottom() - 7.),
        72.,
        61.,
        INK,
    );
    polygon(u, vec2(r.x + 6., r.y + 10.), 4, 5., 0., accent);
    polygon(u, vec2(r.x + 6., r.y + 10.), 4, 2., 0., INK);
    if title_width(u, &state.heading, 16.5) < r.w - 19. {
        u.serif(&state.heading, r.x + 19., r.y + 16., 16.5, accent);
    } else {
        u.typefit(&state.heading, r.x + 19., r.y + 16., r.w - 19., 14., accent);
    }
    rule(u, r.x + 1., r.y + 24., r.w - 2., HAIRLINE);
    if let Some(elapsed) = state.elapsed {
        let usable = r.w - 2.;
        let taken = (elapsed as f32 / SILVER_TICKS as f32).min(1.);
        let gold = GOLD_TICKS as f32 / SILVER_TICKS as f32;
        let track = Rect::new(r.x + 1., r.y + 23., usable, 3.);
        u.fill(track, INK_LIGHT);
        u.fill(
            Rect::new(track.x, track.y, track.w * taken, track.h),
            if elapsed <= GOLD_TICKS {
                SILK
            } else if elapsed <= SILVER_TICKS {
                Color::new(0.67, 0.79, 0.83, 1.)
            } else {
                BRONZE
            },
        );
        u.fill(
            Rect::new(track.x + track.w * gold, track.y - 1., 1.2, track.h + 2.),
            IVORY,
        );
    }
    u.typefit(&state.detail, r.x + 1., r.y + 42., r.w - 2., 12.5, IVORY);
    let current = if g.compact && !h.seal_unlocked {
        &state.note
    } else {
        &state.reward
    };
    u.typefit(
        if hot {
            "L   Open journal"
        } else if practice && (graded || g.compact) {
            "F7 Retry   ·   Practice, no save"
        } else {
            current
        },
        r.x + 1.,
        r.y + 61.,
        r.w - 2.,
        12.,
        SILK,
    );
    if !g.compact {
        u.typefit(
            if practice && !graded {
                "F7 Retry   ·   Practice, no save"
            } else {
                &state.note
            },
            r.x + 1.,
            r.y + 80.,
            r.w - 2.,
            12.,
            SOFT,
        );
    }
    if hot && u.clicked(r) {
        open_log(out);
    }
    true
}

thread_local! {
    static GUARDIAN_PORTRAITS: RefCell<[Option<Texture2D>;2]> = const {RefCell::new([None,None])};
}
pub(in crate::ui) fn release_portrait() {
    GUARDIAN_PORTRAITS.with(|cache| *cache.borrow_mut() = [None, None]);
}

fn badge(u: Layout, c: Vec2, windglass: bool) {
    let p = |x, y| (c + vec2(x, y)) * u.k;
    let rim = if windglass {
        Color::new(0.48, 0.61, 0.59, 1.)
    } else {
        BRONZE
    };
    polygon(u, c, 8, 25., 22.5, rim);
    polygon(
        u,
        c,
        8,
        23.8,
        22.5,
        if windglass {
            Color::new(0.092, 0.15, 0.184, 1.)
        } else {
            Color::new(0.18, 0.091, 0.063, 1.)
        },
    );
    GUARDIAN_PORTRAITS.with(|cache| {
        let mut cache = cache.borrow_mut();
        let image = cache[usize::from(windglass)].get_or_insert_with(|| {
            let png: &[u8] = if windglass {
                include_bytes!("../../../../assets/windglass-sentinel-portrait.png")
            } else {
                include_bytes!("../../../../assets/iron-warden-portrait.png")
            };
            let texture = Texture2D::from_file_with_format(png, Some(ImageFormat::Png));
            texture.set_filter(FilterMode::Linear);
            texture
        });
        let tl = p(-22., -22.);
        draw_texture_ex(
            image,
            tl.x,
            tl.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(44., 44.) * u.k),
                ..Default::default()
            },
        );
    });
    let diamond = c + vec2(0., 21.);
    polygon(
        u,
        diamond,
        4,
        4.2,
        0.,
        if windglass { GUARDING } else { SILK },
    );
}

fn hazard(w: world::Telegraph, hero: &Hero) -> (&'static str, &'static str) {
    if w.wind_lane().is_some() {
        return if w.contains(hero.at) {
            ("In wind lane", "Sidestep the lane")
        } else {
            ("Outside lane", "Hold the flank")
        };
    }
    if !w.contains(hero.at) {
        ("Outside ring", "Stay clear")
    } else if hero.cooldowns[2] == 0 && hero.qi >= 10 {
        ("In ring", "Aim out + Space")
    } else {
        ("In ring", "Move out")
    }
}

pub(super) fn guardian_header(g: HudLayout, foe: &Foe, hero: &Hero) {
    let u = g.u;
    let r = g.encounter;
    let x = r.x + 54.;
    let w = (r.right() - x - 9.).max(1.);
    let windglass = foe.expedition;
    let enrage = !windglass && foe.hp <= foe.max_hp / 2;
    let hot = Color::new(1., 0.62, 0.31, 1.);
    let clear = Color::new(0.72, 0.88, 0.83, 1.);
    let accent = if windglass {
        GUARDING
    } else if enrage {
        hot
    } else {
        SILK
    };
    // Compact plate leaves the middle of the arena free. The portrait is a
    // native crop of this model, not a generic icon or another character.
    wash(u, r, 23., 19., INK);
    u.fill(
        Rect::new(r.x + 9., r.y + 3., r.w - 18., 1.2),
        blend(BRONZE, INK, 0.24),
    );
    badge(u, vec2(r.x + 27., r.y + 28.), windglass);
    let health = format!("{} / {}", foe.hp, foe.max_hp);
    let health_w = u.text_w(&health, 12.3);
    let caption = if windglass {
        "WINDGLASS"
    } else if enrage {
        "PHASE II"
    } else {
        "PHASE I"
    };
    let phase_w = u.text_w(caption, 10.4);
    let name_width = w - health_w - 10.;
    let name = foe.name();
    if title_width(u, name, 16.6) <= name_width {
        u.serif(name, x, r.y + 18., 16.6, IVORY);
    } else {
        u.typefit(name, x, r.y + 18., name_width, 14.8, IVORY);
    }
    u.text(&health, x + w - health_w, r.y + 17., 12.3, IVORY);
    let rail_y = r.y + 22.;
    let pct = (foe.hp as f32 / foe.max_hp.max(1) as f32).clamp(0., 1.);
    let rail = Rect::new(x, rail_y, w, 7.);
    u.fill(rail, Color::new(0.20, 0.12, 0.095, 1.));
    u.fill(
        Rect::new(x, rail_y, w * pct, 7.),
        if enrage {
            Color::new(0.89, 0.29, 0.13, 1.)
        } else {
            LIFE
        },
    );
    u.fill(
        Rect::new(x, rail_y, w * pct, 1.5),
        if enrage {
            hot
        } else {
            Color::new(1., 0.51, 0.35, 1.)
        },
    );
    // The half-health gate conveys phase without relying only on colour.
    if !windglass {
        u.fill(Rect::new(x + w * 0.5 - 0.6, rail_y - 1., 1.2, 9.), IVORY);
    }
    if let Some(mark) = foe.telegraph {
        let (status, hint) = hazard(mark, hero);
        let in_ring = mark.contains(hero.at);
        let tone = if in_ring { hot } else { clear };
        let remaining = f32::from(mark.ticks) * world::TICK;
        let seconds = format!("{:.1}s", (remaining * 10.).ceil() * 0.1);
        let seconds_w = u.text_w(&seconds, 12.);
        u.typefit(
            mark.kind.name(),
            x,
            r.y + 42.,
            w - seconds_w - 7.,
            12.7,
            IVORY,
        );
        u.text(&seconds, x + w - seconds_w, r.y + 42., 12., tone);
        let hint_text = if g.compact {
            format!("{status}  ·  {hint}")
        } else {
            format!("{status}   ·   {hint}")
        };
        u.typefit(&hint_text, x, r.y + 56., w, 11.5, tone);
        let left = f32::from(mark.ticks) / f32::from(mark.initial.max(1));
        u.fill(Rect::new(x, r.y + 58., w, 2.), INK_LIGHT);
        u.fill(Rect::new(x, r.y + 58., w * left.clamp(0., 1.), 2.), hot);
    } else {
        u.text(caption, x, r.y + 47., 10.4, accent);
        let label = if windglass {
            "Watch the lane and pulse"
        } else if enrage {
            "Sweeps and quakes"
        } else {
            "Watch for the sweep"
        };
        u.typefit(
            label,
            x + phase_w + 9.,
            r.y + 47.,
            w - phase_w - 9.,
            11.4,
            SOFT,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::World;
    #[test]
    fn danger_uses_authoritative_radius_and_does_not_offer_spent_dash() {
        let mut w = World::new();
        let id = w.join("Test", School::JadeBlade).unwrap();
        let mut h = w.view(id).heroes.remove(0);
        let mark = world::Telegraph {
            at: h.at,
            kind: world::AttackKind::IronQuake,
            radius: 74.,
            ticks: 4,
            initial: 26,
            direction: None,
        };
        assert_eq!(hazard(mark, &h), ("In ring", "Aim out + Space"));
        h.qi = 9;
        assert_eq!(hazard(mark, &h), ("In ring", "Move out"));
        h.qi = 100;
        h.cooldowns[2] = 4;
        assert_eq!(hazard(mark, &h), ("In ring", "Move out"));
        h.at.x += 74.01;
        assert_eq!(hazard(mark, &h), ("Outside ring", "Stay clear"));
    }

    #[test]
    fn portrait_is_the_small_native_alpha_asset() {
        let iron: &[u8] = include_bytes!("../../../../assets/iron-warden-portrait.png");
        let sentinel: &[u8] = include_bytes!("../../../../assets/windglass-sentinel-portrait.png");
        assert_ne!(iron, sentinel);
        for b in [iron, sentinel] {
            let im = Image::from_file_with_format(b, Some(ImageFormat::Png)).unwrap();
            assert_eq!((im.width, im.height), (192, 192));
            assert!(b.len() < 128 * 1024);
            assert!(im.bytes.chunks_exact(4).any(|p| p[3] < 100));
        }
    }

    #[test]
    fn shared_group_rewards_never_show_a_solo_record() {
        let mut w = World::new();
        let id = w.join("Lin", School::JadeBlade).unwrap();
        w.start_warden_trial(id);
        let mut v = w.view(id);
        let mut h = v.heroes[0].clone();
        h.warden_time = Some(GOLD_TICKS + 1);
        let trial = summary(&h, &v, false).unwrap();
        assert!(trial.heading.contains(&time(GOLD_TICKS + 1)));
        assert!(trial.heading.starts_with("Trial"));
        assert!(trial.grade.is_none());
        assert_eq!(trial.detail, tiers());
        assert!(trial.note.contains("Lantern Wolf"));
        let group = summary(&h, &v, true).unwrap();
        assert!(group.grade.is_none());
        assert!(group.reward.contains(&WARDEN_XP.to_string()));
        v.foes.iter_mut().find(|f| f.boss).unwrap().hp = 0;
        assert!(summary(&h, &v, true).is_none());
        h.warden_result = Some(SILVER_TICKS + 1);
        h.warden_best = Some(GOLD_TICKS);
        let finish = summary(&h, &v, false).unwrap();
        assert_eq!(finish.grade, Some("Bronze"));
        assert!(finish.detail.contains(&time(GOLD_TICKS)));
    }
}
