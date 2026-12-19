//! Use the local objective rail for in-world work only. At Wen the existing
//! E purchase remains distinct from the explicit X commission.
use super::*;
use crate::ui::workshop::{self, seconds};
use lantern_vale::works::{
    self, BENCH, COMMISSION, COMMISSION_SILVER, STACK_CAP, WorkAction, WorksView,
};
pub(super) fn interaction(h: &Hero, w: &WorksView) -> Option<(String, Prompt)> {
    if works::near(h.at, BENCH) {
        return Some(("Open the workbench".to_owned(), Prompt::Bench));
    }
    let node = works::node_at(h.at)?;
    if !w.ready(node.id) {
        let time = seconds(w.depleted[usize::from(node.id)]);
        return Some((
            format!("Regrows in {time}s   ·   Find another site"),
            Prompt::Recipes,
        ));
    }
    if workshop::stock(h, node.resource) >= STACK_CAP {
        return Some(("Stack full   ·   View recipes".into(), Prompt::Recipes));
    }
    if h.threatened {
        return Some(("Leave combat before gathering".into(), Prompt::Recipes));
    }
    Some((
        format!("Gather {}", node.resource.name()),
        Prompt::Gather(node.id),
    ))
}
pub(super) fn draw(
    g: HudLayout,
    h: &Hero,
    w: &WorksView,
    interactive: bool,
    out: &mut HudEvent,
) -> bool {
    let order = h.works.kits > 0 && works::near(h.at, COMMISSION);
    if !order && !workshop::local(h.at) {
        return false;
    }
    let r = g.quest;
    let u = g.u;
    let hot = interactive && u.hit(r) && !dialogue::active();
    wash(
        u,
        Rect::new(r.x + 5., 0., u.w - r.x - 5., r.bottom() - 3.),
        55.,
        43.,
        INK,
    );
    let title = if order {
        "Wen’s order"
    } else {
        "Reedbank Works"
    };
    let can_send = order && workshop::commission(h, w).is_ok();
    let key = if can_send { "X" } else { "F6" };
    u.serif(title, r.x, r.y + 16., 16., SILK);
    rule(u, r.x, r.y + 24., r.w, HAIRLINE);
    u.fill(
        Rect::new(r.x, r.y + 30., 26., 18.),
        if hot { IVORY } else { SILK },
    );
    centered(u, key, r.x + 13., r.y + 43., 12.5, INK);
    let label = if order {
        workshop::commission(h, w)
            .err()
            .unwrap_or_else(|| format!("Give 1 kit   ·   +{COMMISSION_SILVER} silver"))
    } else {
        "Workshop & routes".to_owned()
    };
    u.typefit(&label, r.x + 33., r.y + 44., r.w - 33., 13.5, IVORY);
    let summary = if order {
        format!(
            "Kits {}   ·   {}",
            h.works.kits,
            if h.post == Post::Carry {
                "E delivers post"
            } else {
                "E trades tonics"
            }
        )
    } else {
        format!(
            "Reed {}    Clay {}    Kits {}",
            h.works.reed, h.works.clay, h.works.kits
        )
    };
    u.typefit(&summary, r.x, r.y + 65., r.w, 13., GUARDING);
    if hot && u.clicked(r) {
        if can_send {
            out.work = Some(WorkAction::DeliverLantern);
        } else {
            out.open = Some(Overlay::Works);
        }
    }
    true
}
