//! One social ribbon under the character rather than three persistent
//! message panels. Invite / exchange state still comes only from the host.
use super::*;
use crate::ui::party::name;

const ROW: f32 = 27.;
fn ribbon(g: HudLayout, fox: bool) -> Rect {
    let h = if fox { g.player.h } else { 68. };
    let mut r = Rect::new(g.player.x, g.player.y + h + 1., g.player.w, ROW);
    if r.overlaps(&g.encounter) {
        r.w = (g.encounter.x - r.x - 6.).max(78.);
    }
    r
}
fn tab(r: Rect, index: usize) -> Rect {
    let stops = if r.w < 144. {
        [0., 1. / 3., 2. / 3., 1.]
    } else {
        [0., 0.31, 0.607, 1.]
    };
    let x = r.x + stops[index] * r.w;
    Rect::new(x, r.y, (stops[index + 1] - stops[index]) * r.w - 1., r.h)
}
fn detail(v: &View, entry: usize, success: bool) -> Option<String> {
    let seconds = crate::ui::workshop::seconds;
    match entry {
        0 => {
            let p = v.party.as_ref()?;
            if let Some(o) = p.incoming {
                Some(format!(
                    "{} · {}s",
                    name(v, o.leader),
                    seconds(o.ticks_left)
                ))
            } else if p.outgoing.is_some() {
                Some("Party invitation sent".into())
            } else if p.members.is_empty() {
                Some("Party   ·   Silk Gate".into())
            } else {
                Some(format!(
                    "Party {}/4   ·   {}",
                    p.members.len(),
                    if p.leader == Some(v.own) {
                        "Leader"
                    } else {
                        "Member"
                    }
                ))
            }
        }
        1 => {
            let t = v.trade.as_ref()?;
            if let Some(o) = t.offer {
                Some(format!(
                    "{}   ·   {}s",
                    if o.to == v.own {
                        "Offer received"
                    } else {
                        "Offer sent"
                    },
                    seconds(o.ticks_left)
                ))
            } else if success {
                Some("Exchange receipt saved".into())
            } else if t.available.is_empty() {
                Some("Jade Pass Exchange".into())
            } else {
                Some(format!("Trade   ·   {} nearby", t.available.len()))
            }
        }
        _ => {
            let g = v.guild.as_ref()?;
            if let Some(o) = &g.incoming {
                Some(format!("Join {} · {}s", o.company, seconds(o.ticks_left)))
            } else if let Some(c) = &g.company {
                Some(format!(
                    "{} · {} {}",
                    c.name,
                    c.marks,
                    if c.marks == 1 { "mark" } else { "marks" }
                ))
            } else {
                Some("Company charter".into())
            }
        }
    }
}
pub(super) fn draw(
    g: HudLayout,
    h: &Hero,
    v: &View,
    interactive: bool,
    success: bool,
    out: &mut HudEvent,
) {
    let available = [v.party.is_some(), v.trade.is_some(), v.guild.is_some()];
    if !available.into_iter().any(|x| x) {
        return;
    }
    let r = ribbon(g, h.companion_level() > 0);
    let u = g.u;
    let waiting = [
        v.party.as_ref().is_some_and(|p| p.incoming.is_some()),
        v.trade.as_ref().is_some_and(|t| t.offer.is_some()),
        v.guild.as_ref().is_some_and(|c| c.incoming.is_some()),
    ];
    let mut focus = None;
    let keys = ["F9", "O", "F7"];
    let labels = ["Party", "Trade", "Company"];
    let panels = [Overlay::Party, Overlay::Trade, Overlay::Company];
    let narrow = r.w < 144.;
    let font = if g.compact { 11. } else { 12. };
    wash(
        u,
        Rect::new(r.x + 2., r.y + 3., r.w - 4., r.h - 5.),
        22.,
        7.,
        opacity(INK, 0.84),
    );
    rule(u, r.x, r.y + 0.5, r.w, opacity(BRONZE, 0.71));
    for i in 0..3 {
        if !available[i] {
            continue;
        }
        let b = tab(r, i);
        let hot = interactive && !dialogue::active() && u.hit(b);
        let tint = if waiting[i] {
            SILK
        } else if hot {
            IVORY
        } else {
            GUARDING
        };
        if hot {
            focus = Some(i);
            if u.clicked(b) {
                out.open = Some(panels[i]);
            }
            u.fill(b, opacity(INK_LIGHT, 0.86));
        }
        if i > 0 {
            let x = b.x - 1.;
            u.line(vec2(x, b.y + 7.), vec2(x, b.bottom() - 7.), 1., HAIRLINE);
        }
        let key = keys[i];
        let label = labels[i];
        let kw = u.text_w(key, font);
        let lw = if narrow {
            0.
        } else {
            u.text_w(label, font) + 5.
        };
        let x = (b.center().x - (kw + lw) * 0.5).max(b.x + 2.);
        let y = b.y + 17.;
        u.text(key, x, y, font, tint);
        if !narrow {
            let lx = x + kw + 5.;
            u.typefit(
                label,
                lx,
                y,
                b.right() - lx - 1.,
                font,
                if waiting[i] { SILK } else { IVORY },
            );
        }
        if hot || waiting[i] {
            rule(u, b.x + 3., b.bottom() - 1., b.w - 6., tint);
        }
    }
    // Do not bury a timed invitation behind an idle mouse cursor.
    let highlight = focus
        .filter(|i| waiting[*i])
        .or_else(|| waiting.iter().position(|p| *p))
        .or_else(|| (success && available[1]).then_some(1))
        .or(focus);
    if let Some(i) = highlight
        && let Some(text) = detail(v, i, success)
    {
        let row = Rect::new(r.x, r.bottom() + 2., r.w, 21.);
        let active = waiting[i];
        let tint = if active { SILK } else { GUARDING };
        wash(u, row, 17., 6., INK);
        u.text(keys[i], row.x + 4., row.y + 15., 11., tint);
        u.typefit(&text, row.x + 25., row.y + 15., row.w - 25., 11.8, IVORY);
        if interactive && !dialogue::active() && u.clicked(row) {
            out.open = Some(panels[i]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn social_ribbon_keeps_three_click_targets_and_leaves_room_for_combat() {
        for (w, h) in [
            (320., 220.),
            (420., 300.),
            (640., 360.),
            (800., 600.),
            (960., 540.),
            (1280., 720.),
            (1920., 1080.),
        ] {
            let g = HudLayout::for_size(w, h);
            for fox in [false, true] {
                let r = ribbon(g, fox);
                assert!(!r.overlaps(&g.encounter), "{w}x{h}");
                for i in 0..3 {
                    let button = tab(r, i);
                    assert!(button.right() <= r.right());
                    if w >= 640. {
                        assert!(g.u.bounds(button).w >= 40.);
                    }
                }
            }
        }
    }
}
