//! Kingfisher Post occupies the first arch of Jade's dyers' arcade. The
//! pigeonholes, inn bench and pigment table stay inside existing footprints.
use super::{Builder, hash, market, shade};
use lantern_vale::{
    post::{Delivery, MEI, Post, REN},
    world::{BUILDINGS, MARKET_COUNTERS, Point},
};
use macroquad::prelude::*;
use std::{
    cell::RefCell,
    f32::consts::{PI, TAU},
};

const WALNUT: Color = Color::new(0.65, 0.46, 0.34, 1.);
const OAK: Color = Color::new(0.91, 0.74, 0.54, 1.);
const BRONZE: Color = Color::new(0.73, 0.53, 0.28, 1.);
const INK: Color = Color::new(0.085, 0.089, 0.095, 1.);
const INDIGO: Color = Color::new(0.12, 0.25, 0.35, 1.);
const VERMILION: Color = Color::new(0.52, 0.18, 0.11, 1.);
const PARCHMENT: Color = Color::new(0.89, 0.79, 0.60, 1.);
const LAUREL: Color = Color::new(0.24, 0.44, 0.38, 1.);
const HONEY: Color = Color::new(0.67, 0.47, 0.25, 1.);

const LOFT_X: f32 = BUILDINGS[3].0 - BUILDINGS[3].2 * 0.5;
const LOFT_Z: f32 = BUILDINGS[3].1;

fn parcel(b: &mut Builder, p: Vec3, w: f32, h: f32, d: f32, color: Color) {
    let center = p + Vec3::Y * (h * 0.5);
    b.block(center, vec3(w, h, d), color);
    b.block(center, vec3(0.56, h + 0.25, d + 0.26), INK);
    b.block(center, vec3(w + 0.21, h + 0.27, 0.54), INK);
    b.block(
        center + Vec3::Y * (h * 0.5 + 0.21),
        vec3(1.55, 0.38, 1.42),
        VERMILION,
    );
}

// Linen parcels use the same binding and wax mark on the shelf and on a sash.
pub(super) fn traveling_linen() -> Vec<Mesh> {
    let mut b = Builder::new();
    parcel(&mut b, vec3(-5.9, 16.6, -2.8), 4.4, 6.0, 5.5, PARCHMENT);
    b.finish()
}

// Curved reed covers and pigment vats share a profile. The flared rim is
// continuous even on Low; the contents are recessed into its opening.
fn basin(b: &mut Builder, p: Vec3, r: f32, h: f32, pigment: Color, low: bool) {
    let n = if low { 7 } else { 12 };
    for i in 0..n {
        let rim = |j, y, rad| {
            let a = j as f32 * TAU / n as f32;
            p + vec3(r * rad * a.cos(), y * h, r * rad * a.sin())
        };
        for (y1, r1, y2, r2, c) in [
            (0., 0.80, 0.83, 1., shade(HONEY, 0.79 + hash(i + 17) * 0.16)),
            (0.83, 1., 1., 1.02, INK),
            (1., 1.02, 1., 0.84, BRONZE),
        ] {
            b.poly(
                &[
                    rim(i, y1, r1),
                    rim(i, y2, r2),
                    rim(i + 1, y2, r2),
                    rim(i + 1, y1, r1),
                ],
                c,
            );
        }
        b.poly(
            &[
                p + Vec3::Y * (h * 0.88),
                rim(i, 1., 0.84),
                rim(i + 1, 1., 0.84),
            ],
            pigment,
        );
    }
}

fn desk(b: &mut Builder, timber: &mut Builder, low: bool) {
    let (x, z, w, d) = BUILDINGS[3];
    let mid = vec3(x - (w - 7.) / 3., 0., z - d * 0.5);
    let at = |u, y, v| mid + vec3(u, y, v);
    // Behind each parcel is a dark compartment, with continuous separators
    // rather than dozens of separate boxes hidden inside one another.
    timber.block(at(0., 30., 12.3), vec3(29., 24., 2.), WALNUT);
    b.block(at(0., 30., 11.), vec3(27., 22., 1.), INK);
    for i in 0..5 {
        timber.block(at(i as f32 * 7. - 14., 30., 8.5), vec3(1., 23.7, 6.1), OAK);
    }
    for j in 0..4 {
        timber.block(
            at(0., 18.5 + j as f32 * 7.7, 8.3),
            vec3(28., 0.94, 7.2),
            OAK,
        );
    }
    for (idx, (col, row)) in [(0, 2), (0, 1), (1, 0), (2, 2), (2, 1), (3, 0)]
        .into_iter()
        .enumerate()
    {
        let c = [PARCHMENT, HONEY, LAUREL][idx % 3];
        let corner = at(col as f32 * 7. - 10.5, 19. + row as f32 * 7.7, 7.6);
        parcel(b, corner, 5.1, 3.3 + hash(idx as u32 + 34) * 1.98, 5., c);
    }
    timber.block(at(0., 13., 0.), vec3(27., 10.2, 10.), WALNUT);
    timber.block(at(0., 18.6, 0.), vec3(30., 1.15, 13.), OAK);
    timber.block(at(0., 9., -4.7), vec3(28., 1.5, 1.25), OAK);
    b.block(at(3.9, 19.43, -1.2), vec3(8.5, 0.53, 7.6), PARCHMENT);
    b.block(at(11.4, 20.21, 1.2), vec3(3.1, 2.05, 2.86), VERMILION);
    if !low {
        for i in 0..5 {
            b.rect(
                mid.x + 1.4,
                mid.z - 3. + i as f32 * 0.99,
                19.78,
                3. + hash(i + 71) * 2.1,
                0.27,
                INK,
            );
        }
        for j in [-1., 1.] {
            let q = at(11.34, 21.18, 1.2);
            let tip = q + vec3(0.44 * j, 4.7 + j, 0.64);
            b.poly(
                &[
                    q - Vec3::X * 0.19,
                    q + Vec3::X * 0.19,
                    tip + Vec3::X * 0.24,
                    tip - Vec3::X * 0.24,
                ],
                BRONZE,
            );
        }
    }
}

// A small hand-cut brass kingfisher. The pieces deliberately have thickness
// and separate seams so edge lighting comes from geometry, not painted bloom.
fn seal(b: &mut Builder, p: Vec3, wing: Vec3, axis: Vec3) {
    let at =
        |x: f32, y: f32, depth: f32| p + wing * (x * 0.79) + Vec3::Y * (y * 0.79) + axis * depth;
    let mut panel = |corners: &[(f32, f32)], c: Color| {
        let top: Vec<_> = corners.iter().map(|&(x, y)| at(x, y, 0.26)).collect();
        b.poly_marked(&top, c, -27.);
        for i in 0..corners.len() {
            let (x, y) = corners[i];
            let (xx, yy) = corners[(i + 1) % corners.len()];
            b.poly_marked(
                &[
                    at(x, y, 0.),
                    at(xx, yy, 0.),
                    at(xx, yy, 0.26),
                    at(x, y, 0.26),
                ],
                shade(c, 0.57),
                -27.,
            );
        }
    };
    let copper = Color::new(0.42, 0.255, 0.15, 1.);
    let brass = Color::new(0.60, 0.52, 0.32, 1.);
    panel(
        &[
            (-3.2, -2.9),
            (-1.55, -0.77),
            (-0.16, 1.45),
            (2.6, 0.5),
            (2.0, -0.43),
            (-1.1, -2.0),
        ],
        copper,
    );
    panel(
        &[
            (1.7, 0.44),
            (2.45, 1.6),
            (3.68, 1.55),
            (4.52, 0.83),
            (3.49, 0.25),
        ],
        brass,
    );
    panel(
        &[(3.95, 1.06), (7.0, 0.34), (4.07, 0.55)],
        shade(brass, 0.91),
    );
    panel(
        &[
            (0.2, 0.91),
            (-1.34, 3.35),
            (-3.6, 4.8),
            (-5.85, 4.6),
            (-3.8, 2.3),
            (-0.8, 0.34),
        ],
        brass,
    );
    panel(
        &[
            (-0.9, 1.05),
            (-3.87, 2.87),
            (-6.21, 3.2),
            (-4.63, 1.61),
            (-1.95, -0.15),
        ],
        shade(brass, 0.79),
    );
    panel(
        &[
            (-1.68, -1.39),
            (-3.0, -1.77),
            (-6.25, -3.24),
            (-5.4, -3.41),
            (-2.76, -2.9),
        ],
        shade(copper, 0.86),
    );
    let e = at(3.47, 1.10, 0.42);
    b.poly_marked(
        &[
            e + wing * 0.19,
            e + Vec3::Y * 0.23,
            e - wing * 0.19,
            e - Vec3::Y * 0.19,
        ],
        INK,
        -29.,
    );
}

// Removable inset plates use a beveled perimeter and tiny iron pins. They
// break up the perfectly flat sign silhouette at actual playing distance.
fn framed_panel(b: &mut Builder, at: Vec3, along: Vec3, normal: Vec3, w: f32, h: f32) {
    let px = |x, y, z| at + along * x + Vec3::Y * y + normal * z;
    let w = w * 0.5;
    let h = h * 0.5;
    let lip = (w.min(h) * 0.135).clamp(0.44, 0.94);
    let outer = [(-w, -h), (w, -h), (w, h), (-w, h)];
    let inner = [
        (-w + lip, -h + lip),
        (w - lip, -h + lip),
        (w - lip, h - lip),
        (-w + lip, h - lip),
    ];
    for i in 0..4 {
        let (a, b0) = outer[i];
        let (x, y) = outer[(i + 1) % 4];
        let (c, d) = inner[i];
        let (e, f) = inner[(i + 1) % 4];
        let c0 = shade(BRONZE, [0.56, 0.84, 1.18, 0.72][i]);
        b.poly_marked(
            &[
                px(a, b0, 0.08),
                px(x, y, 0.08),
                px(e, f, 0.42),
                px(c, d, 0.42),
            ],
            c0,
            -27.,
        );
    }
    // The field is burnished indigo lacquer, not a full-bright banner.
    b.poly_marked(
        &inner.map(|(x, y)| px(x, y, 0.39)),
        Color::new(0.083, 0.178, 0.195, 1.),
        -28.,
    );
    for x in [-w + lip * 0.54, w - lip * 0.54] {
        for y in [-h + lip * 0.48, h - lip * 0.48] {
            b.poly_marked(
                &[
                    px(x - 0.23, y, 0.46),
                    px(x, y + 0.17, 0.5),
                    px(x + 0.23, y, 0.46),
                    px(x, y - 0.17, 0.5),
                ],
                INK,
                -29.,
            );
        }
    }
}

fn pennant(b: &mut Builder, wood: &mut Builder, low: bool) {
    // A double-sided carved shop sign visible on approach from both houses.
    let p = vec3(
        LOFT_X + 32.7,
        0.,
        BUILDINGS[3].1 - BUILDINGS[3].3 * 0.5 - 13.9,
    );
    wood.block(p + vec3(0., 68., 5.), vec3(1.9, 1.9, 25.4), OAK);
    for z in [-5., 5.] {
        let base = p + vec3(0., 65.4, z);
        b.block(base, vec3(0.48, 5.1, 0.56), BRONZE);
    }
    let center = p + Vec3::Y * 56.9;
    wood.block(center, vec3(1.73, 13.3, 13.8), WALNUT);
    for s in [-1., 1.] {
        let face = center + Vec3::X * s * 0.96;
        framed_panel(b, face, Vec3::Z * s, Vec3::X * s, 13., 12.4);
        seal(b, face + Vec3::X * s * 0.67, Vec3::Z * s, Vec3::X * s);
    }
    // An iron throat brace runs into the actual overhanging lintel.
    // One double-sided maker's mark is enough, even on a direct approach.
    let hook = p + vec3(0., 66.9, -4.68);
    let end = p + vec3(0., 58.3, 13.46);
    for v in [-1., 1.] {
        let dx = Vec3::X * v * 0.41;
        b.poly_marked(
            &[end + dx, hook + dx, hook + dx + Vec3::Y, end + dx + Vec3::Y],
            INK,
            -29.,
        );
    }
    if !low {
        for i in 0..6 {
            let q = p + vec3(0., 50.55, i as f32 * 1.71 - 4.3);
            b.poly(
                &[
                    q - Vec3::Z * 0.51,
                    q + Vec3::Z * 0.51,
                    q + vec3(0.4, -1.53 - hash(i + 29), 0.38),
                ],
                BRONZE,
            );
        }
    }
}

/// Reuse the hardware-free central grain of one board as tiny fibres.
/// Coordinates follow the cloth, not the wall projection: no hard seam as
/// the drape curls around an edge. The existing cloth response stays active.
pub(super) fn weave(b: &mut Builder, corners: [Vec3; 4], u: [f32; 2], v: [f32; 2], c: Color) {
    b.poly_marked(&corners, c, -5.);
    let n = b.vertices.len();
    for (p, (s, t)) in
        b.vertices[n - 4..]
            .iter_mut()
            .zip([(u[0], v[0]), (u[1], v[0]), (u[1], v[1]), (u[0], v[1])])
    {
        p.uv = vec2(0.304 + s * 0.037, 0.13 + t * 0.262);
        p.color = shade(c, 0.88 + 0.18 * (s * 9. + 2.1 * t).sin() + 0.13 * t).into();
    }
}

fn drying_rack(b: &mut Builder, timber: &mut Builder, low: bool) {
    let x = LOFT_X - 6.;
    let z = LOFT_Z + 9.;
    timber.block(vec3(x, 65., z), vec3(2., 2., 51.), OAK);
    for dir in [-1., 1.] {
        timber.block(
            vec3(x + 3.2, 65., z + dir * 22.),
            vec3(10., 2.5, 1.7),
            WALNUT,
        );
    }
    // Real draped daub-resist linen: the colour deepens at the lower edge
    // where the dye has pooled. Each suspended length has a different cut.
    for (i, (color, len)) in [
        (Color::new(0.24, 0.44, 0.54, 1.), 36.),
        (Color::new(0.73, 0.60, 0.41, 1.), 27.),
        (Color::new(0.42, 0.53, 0.46, 1.), 32.),
    ]
    .into_iter()
    .enumerate()
    {
        let u = i as f32;
        let sample = |side: f32, t: f32| {
            let fold = (side * PI * 1.71 + u * 1.8 + t * 0.85).sin();
            vec3(
                x - 1.03 + fold * 0.63 - (1.3 * t).sin() * 0.74,
                64.8 - len * t + t * t * side * 1.42 - 0.56 * fold,
                z + (u - 1.) * 15.5 + side * 6.48 + t * t * (u - 1.3) * 0.79,
            )
        };
        let n = if low { 3 } else { 6 };
        for j in 0..n {
            let l = -1. + j as f32 * 2. / n as f32;
            let r = -1. + (j + 1) as f32 * 2. / n as f32;
            for (a, d, k) in [
                (0., 0.38, 1.08),
                (0.38, 0.69, 0.98),
                (0.69, 0.79, 0.90),
                (0.79, 0.83, 1.0),
                (0.83, 0.92, 0.88),
                (0.92, 0.95, 1.),
                (0.95, 1., 0.79),
            ] {
                let tint = if a == 0.79 || a == 0.92 {
                    if i == 1 {
                        shade(INDIGO, 1.2)
                    } else {
                        shade(PARCHMENT, 0.76)
                    }
                } else {
                    shade(color, k)
                };
                weave(
                    timber,
                    [sample(l, a), sample(r, a), sample(r, d), sample(l, d)],
                    [(l + 1.) / 2., (r + 1.) / 2.],
                    [a, d],
                    tint,
                );
            }
            if !low {
                let q = sample(l, 1.);
                b.poly(
                    &[q, q + Vec3::Z * 0.5, q + vec3(0.26, -2.3, 0.45)],
                    shade(color, 0.8),
                );
            }
        }
    }
}

fn loft(wood: &mut Builder, trim: &mut Builder, low: bool) {
    let ledge = vec3(LOFT_X, 98.5, LOFT_Z);
    wood.block(ledge + vec3(-3., 4.9, 0.), vec3(8., 11., 36.), WALNUT);
    wood.block(ledge + vec3(-5., -0.39, 0.), vec3(14., 1.4, 38.), OAK);
    for j in 0..4 {
        let m = ledge + vec3(-7.45, 4.7, (j as f32 - 1.5) * 8.35);
        trim.block(m, vec3(0.94, 6., 5.44), INK);
        if !low {
            for k in 0..6 {
                let rim = |i: i32| {
                    let a = i as f32 * PI / 6.;
                    m + vec3(-0.60, 2.66 + a.sin() * 2.09, a.cos() * 2.75)
                };
                trim.poly(&[m - Vec3::X * 0.64, rim(k), rim(k + 1)], INK);
            }
        }
    }
    for side in [-1., 1.] {
        let at = |x, y, z: f32| ledge + vec3(x, y, z * side);
        wood.poly(
            &[
                at(-11., 10.2, 20.),
                at(3., 10.2, 20.),
                at(3., 16., 0.),
                at(-11., 16., 0.),
            ],
            shade(OAK, 0.86),
        );
        wood.poly(
            &[at(-11., 10.2, 20.), at(-11., 16., 0.), at(-11., 10.2, 0.)],
            OAK,
        );
        wood.block(at(-4., 10.15, 19.), vec3(14., 1.3, 2.), WALNUT);
    }
}

fn inn_bench(timber: &mut Builder, b: &mut Builder, low: bool) {
    let p = vec3(REN.x - 6., 0., BUILDINGS[1].1 + BUILDINGS[1].3 * 0.5 + 4.55);
    timber.block(p + Vec3::Y * 9.8, vec3(32., 1.75, 7.9), OAK);
    timber.block(p + Vec3::Y * 3.4, vec3(22., 1.35, 1.35), WALNUT);
    for side in [-1., 1.] {
        timber.block(
            p + vec3(11.4 * side, 4.95, 0.),
            vec3(2.65, 9.4, 5.85),
            WALNUT,
        );
    }
    let steamer = p + vec3(-9., 10.68, 0.);
    basin(b, steamer, 3.78, 3.46, PARCHMENT, low);
    basin(b, steamer + Vec3::Y * 3.4, 3.78, 3.25, HONEY, low);
    market::jar(b, p + vec3(6.8, 10.68, 0.), 2.96, 4.15, LAUREL, low);
    // A deep shaded split curtain under the inn's eave, with a cup crest.
    let q = p + vec3(-9.7, 58., -2.);
    timber.block(q + Vec3::Y * 8., vec3(41., 1.6, 1.65), OAK);
    for j in 0..3 {
        let center = q + Vec3::X * (j as f32 - 1.) * 12.2;
        let hem = center + vec3(0., -7.2 + 0.4 * j as f32, 1.2);
        b.poly_marked(
            &[
                center + vec3(-5.86, 7.71, 0.),
                center + vec3(5.86, 7.71, 0.),
                hem + Vec3::X * 5.74,
                hem - Vec3::X * 5.86,
            ],
            shade(VERMILION, 0.79 + j as f32 * 0.08),
            -5.,
        );
        b.block(
            hem + vec3(0., 1.7, 0.65),
            vec3(11.55, 0.66, 0.31),
            PARCHMENT,
        );
    }
    let cup = |x, y| q + vec3(x, y, 1.85);
    b.poly(
        &[
            cup(-4.45, 1.8),
            cup(4.45, 1.8),
            cup(2.33, -2.34),
            cup(-2.33, -2.34),
        ],
        PARCHMENT,
    );
    b.block(cup(0., -3.1), vec3(7.4, 0.78, 0.47), PARCHMENT);
}

/// Dipping tubs, mallets and a rod of hanging swatches sit above the same
/// collision rectangle as the tea merchant's former counter.
pub(super) fn dyes(b: &mut Builder, wood: &mut Builder, p: Vec3, low: bool) {
    for (i, c) in [INDIGO, VERMILION, HONEY].into_iter().enumerate() {
        let q = p + vec3((i as f32 - 1.) * 13.3, 0., 0.6);
        basin(b, q, 5.3, 6.52, c, low);
        let a = q + Vec3::Y * 6.;
        let t = a + vec3(3.1, 10.8, -1.8);
        let wing = Vec3::X * 0.72;
        wood.poly(&[a - wing, a + wing, t + wing, t - wing], OAK);
        wood.poly(
            &[
                a - Vec3::Z * 0.71,
                t - Vec3::Z * 0.71,
                t + Vec3::Z * 0.71,
                a + Vec3::Z * 0.71,
            ],
            OAK,
        );
    }
    let line = p + vec3(0., 27.25, -14.);
    wood.block(line, vec3(54., 1.88, 1.65), OAK);
    for j in 0..5 {
        let q = line + vec3((j as f32 - 2.) * 8.82, 0., 1.);
        let pigment = [LAUREL, INDIGO, VERMILION, HONEY, INDIGO][j];
        let point = |i: f32, t: f32| {
            q + vec3(
                i * 3.7,
                t * (-10.7 - hash(j as u32 + 7) * 6.),
                (t * 2.14 + i * 2.).sin() * 1.1,
            )
        };
        for k in 0..3 {
            let a = k as f32 * 0.33;
            let d = a + 0.33;
            b.poly_marked(
                &[point(-1., a), point(1., a), point(1., d), point(-1., d)],
                shade(pigment, 0.89 + hash(k + 6) * 0.16),
                -5.,
            );
        }
    }
}

pub(super) fn furnish(b: &mut Builder, timber: &mut Builder, low: bool) {
    desk(b, timber, low);
    pennant(b, timber, low);
    drying_rack(b, timber, low);
    loft(timber, b, low);
    inn_bench(timber, b, low);
}

struct DeliveryScene(Post, Vec<Mesh>);

/// A delivery changes the scene for its owner only. The one marked parcel
/// disappears from the counter and the same bordered linen is put to use.
fn linen(state: Post) -> Vec<Mesh> {
    let mut b = Builder::new();
    match state {
        Post::Unstarted => {
            let (x, z, w, d) = BUILDINGS[3];
            let center = vec3(x - (w - 7.) / 3. - 8.3, 19.22, z - d * 0.5 - 0.35);
            parcel(&mut b, center, 10.2, 6.2, 8.7, PARCHMENT);
        }
        Post::Carry => {}
        Post::Complete(Delivery::Inn) => {
            // A guest receives folded, bound bedding on the courtyard bench;
            // two lengths of pale woven linen air on the inn's side gallery.
            let p = vec3(
                REN.x - 6.8,
                10.7,
                BUILDINGS[1].1 + BUILDINGS[1].3 * 0.5 + 4.55,
            );
            for i in 0..3 {
                let m = p + vec3((i as f32 * 3.8).sin() * 0.47, 1.09 + i as f32 * 2.09, 0.);
                b.block(
                    m,
                    vec3(9.24, 2.04, 7.72),
                    shade(PARCHMENT, 0.89 + hash(i + 8) * 0.11),
                );
                b.block(m + Vec3::Z * 3.96, vec3(9.24, 0.57, 0.44), INDIGO);
            }
            let rail = vec3(258.4, 50., 609.8);
            b.block(rail, vec3(27., 1.66, 1.6), shade(OAK, 0.63));
            for d in [-1., 1.] {
                b.block(
                    rail + vec3(d * 12.1, 0., -5.),
                    vec3(1.86, 1.8, 12.),
                    shade(OAK, 0.53),
                );
                let panel = |s: f32, t: f32| {
                    rail + vec3(
                        6.5 * d + 6.1 * s,
                        -t * (18. + d * 2.3),
                        0.58 + 0.58 * (3.4 * s + t).cos(),
                    )
                };
                cloth(&mut b, panel);
            }
        }
        Post::Complete(Delivery::Dyer) => {
            let c = MARKET_COUNTERS[0];
            let p = vec3(c.x, 0., c.z);
            // A rain cover is drawn down from Wen's rod over all three vats.
            // The lip on each side is tied beneath the dipping mallets.
            for dir in [-1., 1.] {
                let panel = |s: f32, t: f32| {
                    let x = s * 22.4;
                    let slope = (t * 1.8).sin();
                    let roof = (t * 1.45).min(1.);
                    let y = 33.9 - 3.3 * roof - 12.4 * (t - 0.69).max(0.) / 0.31;
                    p + vec3(
                        x,
                        y - 0.67 * s * s + 0.52 * slope * (s * 6.25).sin(),
                        -1. + dir * (roof * 9.6 + (t - 0.69).max(0.) * 2.),
                    )
                };
                cloth(&mut b, panel);
            }
            for end in [-1., 1.] {
                let peg = p + vec3(22. * end, 25., -1.);
                b.block(peg, vec3(1.23, 17.6, 1.2), shade(OAK, 0.51));
            }
            b.block(
                p + vec3(0., 33.4, -1.),
                vec3(46., 1.35, 1.4),
                shade(OAK, 0.63),
            );
        }
    }
    b.finish()
}
fn cloth(b: &mut Builder, point: impl Fn(f32, f32) -> Vec3) {
    for j in 0..8 {
        let (l, r) = (j as f32 * 0.25 - 1., (j + 1) as f32 * 0.25 - 1.);
        for (a, d, line) in [
            (0., 0.35, false),
            (0.35, 0.69, false),
            (0.69, 0.85, false),
            (0.85, 0.91, true),
            (0.91, 1., false),
        ] {
            let tint = if line {
                INDIGO
            } else {
                shade(PARCHMENT, 0.9 + 0.10 * hash(j + 40))
            };
            b.poly_marked(
                &[point(l, a), point(l, d), point(r, d), point(r, a)],
                tint,
                -5.,
            );
        }
    }
}

thread_local! {
    static LINEN: RefCell<DeliveryScene> = const { RefCell::new(DeliveryScene(Post::Carry,Vec::new())) };
    static FLOCK: RefCell<Mesh> = RefCell::new(Mesh {
        vertices:Vec::with_capacity(768), indices:Vec::with_capacity(1024), texture:None
    });
}

/// One dynamic batch, retained between frames. These local birds are not
/// interactable actors and never consume a server player slot.
pub fn courier_flock(eye: Point, low: bool, state: Post) {
    let location = match state {
        Post::Complete(branch) => branch.recipient(),
        _ => MEI,
    };
    if eye.distance(location) < 410. {
        LINEN.with(|slot| {
            let mut item = slot.borrow_mut();
            if item.0 != state {
                *item = DeliveryScene(state, linen(state));
            }
            for mesh in &item.1 {
                draw_mesh(mesh);
            }
        });
    }
    if eye.distance(MEI) > 460. {
        return;
    }
    let t = (get_time() % 448.) as f32;
    FLOCK.with(|slot| {
        let mut mesh = slot.borrow_mut();
        flock_mesh(&mut mesh, t, low);
        draw_mesh(&mesh);
    });
}

fn flock_mesh(mesh: &mut Mesh, t: f32, low: bool) {
    mesh.indices.clear();
    mesh.vertices.clear();
    for i in 0..if low { 2 } else { 4 } {
        let phase = (t + 1.7 - i as f32 * 0.48).rem_euclid(14.);
        let (p, along, flight, ground) = route(i, phase);
        bird(mesh, p, along, flight, ground, t + i as f32 * 0.52, i, low);
    }
}

fn route(i: usize, phase: f32) -> (Vec3, Vec3, f32, bool) {
    let k = i as f32;
    let perch = vec3(LOFT_X - 10.4, 100.46, LOFT_Z + (k - 1.5) * 8.35);
    let yard = vec3(422. + k * 12., 2.51, 744. + (k * 3.82).cos() * 6.);
    let (a, b, c, d, t, ground) = if phase < 4. {
        (
            perch,
            perch + vec3(-61., 15., -3.),
            yard + vec3(16., 12., -35.),
            yard,
            phase / 4.,
            false,
        )
    } else if phase < 8. {
        let ang = phase * 0.91 + k * 2.;
        return (yard, vec3(ang.cos(), 0., ang.sin()), 0., true);
    } else if phase < 12. {
        (
            yard,
            yard + vec3(-14., 51., -54.),
            perch + vec3(-65., 51., -48.),
            perch,
            (phase - 8.) / 4.,
            false,
        )
    } else {
        return (perch, -Vec3::X, 0., false);
    };
    let left = a.lerp(b, t).lerp(b.lerp(c, t), t);
    let right = b.lerp(c, t).lerp(c.lerp(d, t), t);
    let mut along = right - left;
    along.y = 0.;
    (
        left.lerp(right, t),
        along.normalize_or_zero(),
        (t.min(1. - t) * 10.).clamp(0., 1.),
        ground,
    )
}

fn bird(
    mesh: &mut Mesh,
    p: Vec3,
    along: Vec3,
    flight: f32,
    ground: bool,
    t: f32,
    index: usize,
    low: bool,
) {
    let side = along.cross(Vec3::Y);
    let at = |x, y, z| p + side * x + Vec3::Y * y + along * z;
    let color = [
        Color::new(0.72, 0.73, 0.71, 1.),
        Color::new(0.46, 0.49, 0.51, 1.),
        PARCHMENT,
        Color::new(0.57, 0.56, 0.53, 1.),
    ][index];
    let mut tri = |a: Vec3, b: Vec3, c: Vec3, tone: Color| {
        let base = mesh.vertices.len() as u16;
        let n = (b - a).cross(c - a).normalize_or_zero();
        let n = if n.y < 0. { -n } else { n };
        for point in [a, b, c] {
            mesh.vertices.push(Vertex {
                position: point,
                uv: Vec2::ZERO,
                color: tone.into(),
                normal: n.extend(0.),
            });
        }
        mesh.indices.extend([base, base + 1, base + 2]);
    };
    let flight_angle = (t * 24.).sin() * flight;
    let peck = if ground {
        (t * 8.).sin().max(0.).powi(3)
    } else {
        0.
    };
    let head = at(0., 1.39 - 0.82 * flight - 1.7 * peck, 1.58 + 0.5 * peck);
    let beak = head + along * 1.31 - Vec3::Y * (0.2 + peck * 0.51);
    let tail = at(0., 0.2, -3.26);
    for s in [-1., 1.] {
        let shoulder = at(s * 1.01, 0.16, 0.8);
        let spine = at(0., 1.06, -0.25);
        let belly = at(0., -0.99, 0.);
        let ear = head + side * s * 0.62;
        tri(shoulder, spine, tail, color);
        tri(shoulder, belly, tail, shade(color, 0.83));
        tri(ear, shoulder, spine, shade(INDIGO, 1.33));
        tri(ear, shoulder, belly, color);
        tri(ear, beak, head + Vec3::Y * 0.6, shade(INK, 1.68));
        tri(ear, beak, head - Vec3::Y * 0.61, shade(BRONZE, 0.73));
        tri(ear, spine, head + Vec3::Y * 0.6, INDIGO);
        tri(ear, belly, head - Vec3::Y * 0.61, color);
        let wrist = at(
            s * (1.1 + 3.6 * flight),
            0.29 + flight_angle * 2.2,
            -1.42 + flight * 1.95,
        );
        let tip = at(
            s * (0.71 + 6.05 * flight),
            0.45 + flight_angle * 4.66,
            -2.93 + flight * 1.71,
        );
        let back = at(s * (0.85 + 3.41 * flight), 0.18 + flight_angle * 2., -2.);
        tri(shoulder, wrist, spine, shade(color, 1.22));
        tri(spine, wrist, back, color);
        tri(wrist, tip, back, shade(color, 0.69));
        tri(back, tail, spine, shade(color, 0.73));
        if !low && flight > 0.1 {
            tri(
                back,
                tip,
                tip - side * s * 1.22 - along * 0.67,
                shade(color, 0.55),
            );
        }
        if flight < 0.3 {
            let foot = at(s * 0.45, if ground { -1.8 } else { -1.65 }, 0.02);
            tri(
                foot - along * 0.24,
                foot + along * 0.48,
                shoulder - Vec3::Y * 0.68,
                shade(VERMILION, 0.78),
            );
        }
    }
    if ground {
        let shade = Color::new(0.058, 0.044, 0.032, 0.34);
        let point = |i| {
            let a = i as f32 * TAU / 8.;
            at(1.88 * a.cos(), -1.58, 3.1 * a.sin())
        };
        for j in 0..8 {
            tri(at(0., -1.58, 0.), point(j), point(j + 1), shade);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{TRADER, walkable};

    #[test]
    fn mail_changes_only_at_the_chosen_recipient() {
        assert!(linen(Post::Carry).is_empty());
        for (state, anchor) in [
            (Post::Unstarted, MEI),
            (Post::Complete(Delivery::Inn), REN),
            (Post::Complete(Delivery::Dyer), TRADER),
        ] {
            let scene = linen(state);
            assert_eq!(scene.len(), 1);
            assert!(!scene[0].indices.is_empty());
            for v in &scene[0].vertices {
                let p = Point::new(v.position.x, v.position.z);
                assert!(anchor.distance(p) < 90.);
                assert!(!walkable(p) || v.position.y > 40.);
            }
        }
    }

    #[test]
    fn the_flock_lands_on_the_perch_and_stays_in_one_batch() {
        for i in 0..4 {
            assert!(route(i, 0.).0.distance(route(i, 13.999).0) < 0.01);
            for phase in [4., 8., 12.] {
                assert!(route(i, phase).0.distance(route(i, phase - 0.001).0) < 0.1);
            }
        }
        let mut mesh = Mesh {
            vertices: Vec::with_capacity(768),
            indices: Vec::with_capacity(1024),
            texture: None,
        };
        for step in 0..140 {
            let t = step as f32 * 0.1;
            flock_mesh(&mut mesh, t, false);
            let full = mesh.indices.len();
            assert!(full <= 768);
            assert!(
                mesh.vertices
                    .iter()
                    .all(|v| v.position.is_finite() && v.position.y > 0.)
            );
            flock_mesh(&mut mesh, t, true);
            assert!(!mesh.indices.is_empty() && mesh.indices.len() < full);
            assert!(
                mesh.indices
                    .iter()
                    .all(|i| usize::from(*i) < mesh.vertices.len())
            );
        }
    }

    #[test]
    fn fixtures_do_not_block_the_walkable_approach() {
        for low in [true, false] {
            let (mut detail, mut wood) = (Builder::new(), Builder::new());
            furnish(&mut detail, &mut wood, low);
            let scene: Vec<_> = [detail, wood]
                .into_iter()
                .flat_map(Builder::finish)
                .collect();
            let triangles: usize = scene.iter().map(|m| m.indices.len() / 3).sum();
            assert!(triangles < 2200, "exceeded landmark budget: {triangles}");
            for v in scene.iter().flat_map(|mesh| &mesh.vertices) {
                let p = Point::new(v.position.x, v.position.z);
                assert!(
                    !walkable(p) || v.position.y > 40.,
                    "fixture at {:?} clips walking route",
                    v.position
                );
            }
        }
    }
}
