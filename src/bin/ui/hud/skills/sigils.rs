//! Narrow, beveled field badges. Gameplay state stays in the parent skill bar;
//! these shapes draw no textures and never alter a hit box.
use super::*;
use crate::ui::iconography::{Inlay, Mark, glyph, school_mark};

fn mark(action: Action, school: School) -> Mark {
    match (action, school) {
        (Action::Basic(BLADE), _) => school_mark(school),
        (Action::Basic(ART), School::JadeBlade) => Mark::Crescent,
        (Action::Basic(ART), School::MistFan) => Mark::Moonshot,
        (Action::Basic(ART), School::StoneStaff) => Mark::Bell,
        (Action::Second, School::JadeBlade) => Mark::Lunge,
        (Action::Second, School::MistFan) => Mark::Retreat,
        (Action::Second, School::StoneStaff) => Mark::Ward,
        (Action::Basic(DASH), _) => Mark::Dash,
        (Action::Basic(GUARD), _) => Mark::Guard,
        _ => Mark::Tonic,
    }
}

pub(super) fn draw(
    u: Layout,
    c: Vec2,
    action: Action,
    school: School,
    slot_width: f32,
    slot_height: f32,
    dim: bool,
    lit: bool,
) {
    let emblem = mark(action, school);
    let metal = match emblem {
        Mark::Dash => color_u8!(173, 190, 183, 255),
        Mark::Guard => color_u8!(214, 185, 131, 255),
        Mark::Tonic => color_u8!(181, 114, 89, 255),
        _ => match school {
            School::JadeBlade => color_u8!(166, 190, 167, 255),
            School::MistFan => color_u8!(168, 187, 205, 255),
            School::StoneStaff => color_u8!(204, 177, 131, 255),
        },
    };
    // Fill the available die without framing unrelated weapons in the same
    // glowing polygon. Preserve the silhouette during recovery and at 640px.
    let scale = (slot_width / 38.)
        .min((slot_height - 29.) / 29.)
        .clamp(0.75, 1.23);
    let face = blend(INK_LIGHT, metal, if dim { 0.56 } else { 1. });
    let light = blend(
        face,
        IVORY,
        if lit {
            0.88
        } else if dim {
            0.34
        } else {
            0.66
        },
    );
    let shade = blend(face, INK, 0.50);
    // The blackened die and its inlaid top lip are opaque behind the
    // symbol, so silhouettes keep contrast on snow, grass, and water.
    let at = |x: f32, y: f32| (c + vec2(x, y) * scale) * u.k;
    let dark = blend(INK, metal, if lit { 0.27 } else { 0.11 });
    let lip = opacity(
        light,
        if lit {
            0.69
        } else if dim {
            0.27
        } else {
            0.47
        },
    );
    let corners = [
        (-11., -14.),
        (11., -14.),
        (15., -10.),
        (15., 10.),
        (11., 14.),
        (-11., 14.),
        (-15., 10.),
        (-15., -10.),
    ];
    for i in 0..corners.len() {
        let (ax, ay) = corners[i];
        let (bx, by) = corners[(i + 1) % corners.len()];
        draw_triangle(c * u.k, at(ax, ay), at(bx, by), dark);
    }
    u.line(
        c + vec2(-10.2, -13.2) * scale,
        c + vec2(10.2, -13.2) * scale,
        0.8,
        lip,
    );
    u.line(
        c + vec2(-10.2, 13.3) * scale,
        c + vec2(10.2, 13.3) * scale,
        0.7,
        opacity(metal, 0.29),
    );
    // A single opaque ink underprint, not a colored bloom or busy frame.
    glyph(
        u,
        c + vec2(0.65, 1.2),
        scale * 0.87,
        emblem,
        Inlay {
            face: INK,
            light: INK,
            shade: INK,
        },
    );
    glyph(u, c, scale * 0.87, emblem, Inlay { face, light, shade });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_school_uses_three_distinct_readable_technique_marks() {
        let marks = School::ALL.map(|s| {
            [Action::Basic(BLADE), Action::Basic(ART), Action::Second].map(|a| mark(a, s))
        });
        for i in 0..marks.len() {
            for (j, mark) in marks[i].into_iter().enumerate() {
                assert!(!marks[..i].iter().flatten().any(|other| *other == mark));
                assert!(!marks[i][..j].contains(&mark));
            }
        }
    }
}
