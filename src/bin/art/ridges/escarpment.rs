//! Sandstone country north of the shrine. The two strata are height fields on
//! the shared terrain rings, not scenery cards; orbiting reveals their folds.
//! Water drains through three persistent gullies rather than random cusps.

use super::{field, smooth};
use macroquad::prelude::*;

fn mound(x: f32, center: f32, radius: f32) -> f32 {
    smooth(1. - ((x - center) / radius).abs())
}

// Longitudinal profiles are authored survey points along a shared bed, not
// unrelated starter peaks. The grouped heights keep one dominant shoulder,
// a lower linking crest and a gradual fall towards the river saddle.
const NEAR: &[(f32, f32)] = &[
    (-380., 115.),
    (-145., 222.),
    (38., 270.),
    (152., 304.),
    (231., 294.),
    (291., 275.),
    (403., 258.),
    (533., 229.),
    (629., 164.),
    (701., 174.),
    (802., 205.),
    (894., 196.),
    (1001., 147.),
    (1155., 118.),
    (1480., 82.),
];
const FAR: &[(f32, f32)] = &[
    (-380., 206.),
    (-181., 304.),
    (31., 346.),
    (233., 385.),
    (372., 377.),
    (496., 352.),
    (609., 324.),
    (725., 418.),
    (824., 457.),
    (928., 411.),
    (1026., 379.),
    (1175., 332.),
    (1430., 205.),
    (1530., 169.),
];

fn profile(x: f32, curve: &[(f32, f32)]) -> f32 {
    for pair in curve.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if x < b.0 {
            let t = ((x - a.0) / (b.0 - a.0)).clamp(0., 1.);
            // A little easing at the join, but keep the measured slope
            // through most of the bed so it doesn't turn into bump beads.
            return a.1 + (b.1 - a.1) * (t * 0.62 + smooth(t) * 0.38);
        }
    }
    curve.last().map_or(0., |p| p.1)
}

pub(super) fn section(x: f32, z: f32, distant: bool) -> (f32, f32) {
    let north = -z;
    let lateral = smooth((x + 290.) / 359.) * (1. - smooth((x - 1140.) / 385.));
    if north <= 28. || lateral <= 0. {
        return (0., 0.);
    }
    if distant {
        // Across the watershed, distinct stretched backs form a lower,
        // cooler silhouette. The foreground notch never lines up with it.
        let bend = 42. * (x / 277.).sin() + 16. * (x / 121. + 1.6).sin();
        let d = north - 1060. - bend;
        let climb = smooth((d + 525.) / 428.);
        let back = 1. - smooth((d - 43.) / 528.);
        let seam = field(x / 173., north / 248.);
        let split = smooth((field(x / 128. + north / 949., north / 296.) - 0.59) / 0.29);
        let shape = profile(x, FAR) * (0.88 + 0.10 * seam - 0.10 * split);
        return (
            shape * climb * back,
            lateral * smooth((north - 482.) / 215.),
        );
    }
    // Inclined strata and asymmetric talus. Lower resistant caps project
    // at ~170 and 280 depth; the upper bench rolls into a long back slope.
    let art_axis = 29. * (x / 263.).sin() + 13. * (x / 111. + 1.7).sin();
    let d = north - art_axis;
    let toe = smooth((d - 31.) / 155.);
    let lower_ledge = smooth((d - 104.) / 76.);
    let mid_ledge = smooth((d - 196.) / 68.);
    let upper_ledge = smooth((d - 264.) / 84.);
    let backslope = 1. - smooth((d - 368.) / 343.);
    let grade =
        (0.17 * toe + 0.29 * lower_ledge + 0.16 * mid_ledge + 0.38 * upper_ledge) * backslope;
    // Three watersheds interrupt the strata without erasing the shared
    // longitudinal contour. Tributaries fan out at the greener foothill.
    let tributary = |mouth: f32, tilt: f32, width: f32| {
        let axis = mouth + tilt * d + 16. * (d / 139. + mouth / 249.).sin();
        smooth(1. - (x - axis).abs() / (width + 19. * (1. - toe)))
    };
    let main = tributary(414., -0.27, 101.);
    let side = tributary(722., 0.19, 99.).max(tributary(993., 0.12, 83.));
    let stream = main.max(side * 0.78);
    let catchment = smooth((d - 84.) / 160.) * (1. - smooth((d - 351.) / 216.));
    let facets = field(x / 84. + d / 795., d / 148.);
    let fine = field(x / 49. + d / 370., d / 107.);
    let weather = 0.91 + 0.12 * facets + 0.055 * fine - 0.24 * stream * catchment;
    let wall = grade * profile(x, NEAR) * weather;
    let fan = (16. + 29. * field(x / 127. + 3., 2.7)) * toe * (1. - smooth((d - 127.) / 278.));
    let foothills = (38. * mound(x, 142., 356.) + 25. * mound(x, 890., 281.))
        * smooth((d - 43.) / 87.)
        * (1. - smooth((d - 153.) / 138.))
        * (1. - 0.31 * stream);
    (
        wall.max(fan + foothills),
        lateral * smooth((north - 28.) / 59.),
    )
}

pub(super) fn stone(x: f32, z: f32, y: f32, normal_y: f32, geology: f32) -> (Vec3, f32) {
    let fork = field(x / 112. + z / 675., z / 196.);
    // Render the same coherent dip along the bed as the stepped mesh.
    let bedding = (y + x * 0.15 - z * 0.13 + fork * 10.) / 38.;
    let boundary = smooth(((bedding.fract().abs() - 0.42) / 0.28).clamp(0., 1.));
    let face = (1. - smooth((normal_y - 0.43) / 0.40)) * smooth((y - 34.) / 67.);
    let lower = vec3(0.47, 0.46, 0.415);
    let brighter = vec3(0.78, 0.73, 0.63);
    let colour = lower
        .lerp(brighter, (0.1 + boundary * 0.66 + geology * 0.22).min(1.))
        .lerp(vec3(0.82, 0.77, 0.66), smooth((y - 241.) / 180.) * 0.38);
    (colour, face)
}

/// Two faulted headlands on either side of the playable eastern road.
/// Valleys between them retain the old sight line to the distant divide.
pub(super) fn headlands(x: f32, z: f32, world_edge: f32) -> f32 {
    let d = x - world_edge;
    let north = mound(z, 402., 245.);
    let south = mound(z, 1088., 270.);
    let span = (north * 420.).max(south * 386.);
    let d = d - (z / 177.).sin() * 28. - (z / 53.).sin() * 6.;
    let fold = (0.16 * smooth((d - 88.) / 92.)
        + 0.51 * smooth((d - 175.) / 87.)
        + 0.33 * smooth((d - 269.) / 69.))
        * (1. - smooth((d - 353.) / 262.));
    let gut = smooth((field(z / 42., d / 231.) - 0.49) / 0.42);
    fold * span * (0.91 + 0.14 * field(z / 94., d / 65.) - 0.19 * gut)
}

/// Two exposed spurs, carved by one longitudinal gully on the eastern face.
/// Fade before the playfield and preserve the dry approach to the customs.
pub(super) fn vein_spurs(x: f32, z: f32, world_edge: f32) -> f32 {
    let e = x - world_edge;
    let skirt = smooth((e - 116.) / 146.);
    if skirt <= 0. {
        return 0.;
    }
    // Shift the two ridge axes independently with distance. The result is
    // a folded stone face and V-shaped notch rather than cloned cones.
    let rib = |center: f32, depth: f32, span: f32, height: f32, tilt: f32| {
        let dm = e - depth;
        let run = (1. - if dm < 0. { -dm / 260. } else { dm / 465. }).max(0.);
        let axis = center + dm * tilt + 11. * (e * 0.018).sin();
        let q = (z - axis) / span;
        let cross = (1. - if q < 0. { -q / 1.26 } else { q }).max(0.);
        let joints = 0.81 + 0.18 * field(e / 64., z / 93.);
        height * run.powf(0.88) * cross.powf(0.83) * joints
    };
    let north = rib(405., 431., 157., 626., 0.27).max(rib(249., 518., 173., 529., -0.16));
    let south = rib(1041., 469., 155., 486., -0.22).max(rib(1172., 537., 133., 548., 0.14));
    let dry_valley = smooth(((z - 695.).abs() - 112.) / 112.);
    skirt * dry_valley * north.max(south)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eastern_spurs_are_split_and_clear_of_the_pass() {
        let rim = 1812.;
        assert_eq!(vein_spurs(rim + 25., 405., rim), 0.);
        assert_eq!(vein_spurs(rim + 435., 695., rim), 0.);
        assert!(vein_spurs(rim + 435., 411., rim) > 450.);
        assert!(vein_spurs(rim + 435., 320., rim) < vein_spurs(rim + 435., 411., rim) * 0.86);
        assert!(vein_spurs(rim + 493., 1178., rim) > 320.);
    }
}
