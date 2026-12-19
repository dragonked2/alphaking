//! Street elevation of Kingfisher Post. The projecting timber gallery
//! stays on its existing stone footing. Rainwear, panels and hanging
//! screens use existing material groups; no separate shader or update.
use super::{Builder, hash, shade};
use crate::art::{post::weave, works::beam};
use lantern_vale::world::BUILDINGS;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const FRONT: f32 = BUILDINGS[3].1 - BUILDINGS[3].3 * 0.5;
const MID: f32 = BUILDINGS[3].0;
const TEAK: Color = Color::new(0.83, 0.54, 0.32, 1.);
const OAK: Color = Color::new(0.60, 0.41, 0.28, 1.);
const SHADOW: Color = Color::new(0.26, 0.20, 0.16, 1.);
const OXIDE: Color = Color::new(0.62, 0.20, 0.12, 1.);
const GILT: Color = Color::new(0.73, 0.54, 0.30, 1.);
const PATINA: Color = Color::new(0.23, 0.36, 0.35, 1.);
const SATIN: Color = Color::new(0.81, 0.69, 0.50, 1.);
const CHALK: Color = Color::new(0.90, 0.87, 0.79, 1.);
const BLUE: Color = Color::new(0.21, 0.40, 0.45, 1.);
const SLATE: Color = Color::new(0.45, 0.55, 0.58, 1.);

fn street(x: f32, y: f32, out: f32) -> Vec3 {
    vec3(MID + x, y, FRONT - out)
}

// The wall's three masonry arches carry one continuous tiled eyebrow.
// A kicked gutter sheds water clear of each drip edge. Its return rolls
// around the corner rather than cutting off flush with the arcade.
fn gallery(wood: &mut Builder, trim: &mut Builder, stone: &mut Builder, low: bool) {
    let half = 67.;
    let shape = |a: f32, v: f32| {
        let wing = a.abs().powi(6);
        let rise = wing * (1. + 3.48 * v * v);
        street(a * half, 65.7 - 6.2 * v + 1.1 * v * v + rise, 1. + 7.05 * v)
    };
    let n = if low { 28 } else { 54 };
    for j in 0..n {
        let l = j as f32 * 2. / n as f32 - 1.;
        let r = (j + 1) as f32 * 2. / n as f32 - 1.;
        let c = shade(SLATE, 0.76 + hash(j + 318) * 0.38);
        for (t, u) in [(0., 0.49), (0.49, 1.)] {
            let (p, q) = (shape(l, t), shape(l, u));
            stone.poly(&[p, q, shape(r, u), shape(r, t)], c);
            let up = vec3(0.31, 0.43, 0.);
            stone.poly(&[p, q, q + up, p + up], shade(c, 1.36));
            if !low {
                let w = Vec3::X * 0.65;
                stone.poly(&[p + up, q + up, q + w, p + w], shade(c, 0.72));
            }
        }
        let (p, q) = (shape(l, 1.), shape(r, 1.));
        let under = Vec3::Y * 2.18;
        wood.poly(&[p, q, q - under, p - under], OAK);
        wood.poly(
            &[
                p - under,
                q - under,
                shape(r, 0.) - under,
                shape(l, 0.) - under,
            ],
            SHADOW,
        );
        let t = Vec3::Z * 0.28;
        trim.poly_marked(
            &[p - t, q - t, q - t - Vec3::Y * 0.51, p - t - Vec3::Y * 0.51],
            PATINA,
            -27.,
        );
    }
    for j in 0..4 {
        let u = (j as f32 - 1.5) * (BUILDINGS[3].2 - 7.) / 3.;
        let outer = j == 0 || j == 3;
        // Two stepped dougong blocks bear the end of the roof; rain
        // sleeves and the iron shoe return down the limestone pier.
        beam(wood, street(u, 51., 1.5), street(u, 58.9, 7.1), 1.48, TEAK);
        for (y, w, d) in [(55., 4.6, 5.), (56.9, 7., 6.8), (58.6, 11., 7.5)] {
            wood.block(
                street(u, y, d * 0.5),
                vec3(w, 1.74, d),
                if y == 56.9 { TEAK } else { OAK },
            );
        }
        wood.block(street(u, 46.2, 1.81), vec3(3., 20.8, 2.1), TEAK);
        for y in [37., 39.1, 51.6, 54.7] {
            trim.block(
                street(u, y, 2.),
                vec3(3.6, 0.6, 2.4),
                if outer { GILT } else { PATINA },
            );
        }
        if outer {
            let p = street(u, 0., 4.28);
            pendant(trim, p, low);
        }
    }
    // A drying rail runs along the upper windows. There is a real slot in
    // the rail where the existing kingfisher sign is bolted to the wall.
    for (x, width) in [(-46.5, 34.), (18., 88.)] {
        for y in [66.2, 74.2] {
            wood.block(street(x, y, 7.25), vec3(width, 1.25, 1.52), TEAK);
        }
        let n = (width / 8.).round() as u32;
        for j in 0..=n {
            let u = x + (j as f32 / n as f32 - 0.5) * width;
            wood.block(street(u, 70., 7.25), vec3(1.23, 10.6, 1.35), OAK);
            if j % 2 == 0 {
                trim.block(street(u, 75.7, 7.25), vec3(1.38, 0.93, 1.57), GILT);
            }
            if j < n && !low {
                let a = street(u + 0.64, 67., 7.24);
                let b = street(u + width / n as f32 - 0.64, 73.9, 7.24);
                beam(wood, a, b, 0.55, OAK);
            }
        }
    }
}

// Ribbed, waxed paper sleeve with an inset brass collar. No large flat
// orange disc or new light source; amber varies from wick to weathered edge.
fn pendant(trim: &mut Builder, base: Vec3, low: bool) {
    let n = if low { 8 } else { 14 };
    let ring = |i: i32, y: f32, r: f32| {
        let a = TAU * i as f32 / n as f32;
        base + vec3(r * a.cos(), y, r * a.sin())
    };
    for i in 0..n {
        let edges = [
            (44., 0.52),
            (43., 2.64),
            (42., 2.86),
            (39.6, 3.36),
            (35., 3.12),
            (33.6, 2.43),
            (32.8, 2.51),
            (32., 0.64),
        ];
        for (j, pair) in edges.windows(2).enumerate() {
            let ((a, r), (b, s)) = (pair[0], pair[1]);
            let (p, q) = (ring(i, a, r), ring(i, b, s));
            let (c, t) = match j {
                2 | 4 => (Color::new(0.85, 0.49, 0.24, 1.), -6.),
                3 => (Color::new(0.99, 0.75, 0.41, 1.), -6.),
                1 | 5 => (GILT, -27.),
                _ => (SHADOW, -29.),
            };
            trim.poly_marked(
                &[p, q, ring(i + 1, b, s), ring(i + 1, a, r)],
                shade(c, 0.84 + 0.12 * (i as f32 * TAU / n as f32).cos()),
                t,
            );
            if !low && (2..=4).contains(&j) {
                let d = (ring(i + 1, b, s) - q).normalize() * 0.22;
                trim.poly(&[p, q, q + d, p + d], OAK);
            }
        }
    }
    trim.block(base + Vec3::Y * 50.3, vec3(0.61, 13.3, 0.64), GILT);
    trim.block(base + Vec3::Y * 30., vec3(0.87, 4.4, 0.87), OXIDE);
}

// Individually cut shop curtains. Adjacent panels part at head height,
// with a block-printed running border and a resist-dyed feather motif.
fn drop(
    wood: &mut Builder,
    trim: &mut Builder,
    origin: Vec3,
    width: f32,
    height: f32,
    c: Color,
    low: bool,
) {
    let cloth = |s: f32, t: f32| {
        let crease = (s * TAU * 1.44 + t * 0.76).sin();
        let roll = (s * PI).cos() * t;
        origin
            + vec3(
                s * width + roll * 0.4,
                -height * t + 0.46 * crease * t * t,
                -0.74 * crease - 1.14 * t * t,
            )
    };
    let n = if low { 5 } else { 9 };
    for j in 0..n {
        let a = j as f32 / n as f32;
        let b = (j + 1) as f32 / n as f32;
        for (t, u) in [
            (0., 0.12),
            (0.12, 0.79),
            (0.79, 0.84),
            (0.84, 0.92),
            (0.92, 0.95),
            (0.95, 1.),
        ] {
            let col = if t == 0.79 || t == 0.92 {
                SATIN
            } else if t == 0. {
                shade(c, 0.62)
            } else {
                c
            };
            weave(
                wood,
                [cloth(a, t), cloth(b, t), cloth(b, u), cloth(a, u)],
                [a, b],
                [t, u],
                col,
            );
        }
    }
    let at = |s, t| cloth(s, t) - Vec3::Z * 0.46;
    for j in 0..4 {
        let t = 0.26 + j as f32 * 0.088;
        for s in [-1., 1.] {
            trim.poly_marked(
                &[
                    at(0.5, t + 0.09),
                    at(0.5 + s * 0.235, t),
                    at(0.5 + s * 0.161, t + 0.082),
                    at(0.5, t + 0.138),
                ],
                SATIN,
                -5.,
            );
        }
    }
}

fn shop(wood: &mut Builder, trim: &mut Builder, low: bool) {
    // Trim only the two outlying openings. The parcel shelf and the
    // existing delivery flag at the first bay are left unobstructed.
    for j in [0, 1] {
        let center = j as f32 * (BUILDINGS[3].2 - 7.) / 3.;
        let rail = street(center, 41.8, -1.);
        wood.block(rail, vec3(31.8, 1.28, 1.6), OAK);
        let n = if j == 0 { 3 } else { 2 };
        for k in 0..n {
            let offset = if j == 0 {
                -14.25 + 9.6 * k as f32
            } else {
                -14.6 + 20.7 * k as f32
            };
            let c = if j == 0 { BLUE } else { OXIDE };
            let len = if j == 0 {
                14.3 + 1.6 * k as f32
            } else {
                23. - 4.6 * k as f32
            };
            drop(
                wood,
                trim,
                rail + vec3(offset, -0.22, -0.15),
                8.7,
                len,
                c,
                low,
            );
        }
    }
}

// Merchant silk bolts and the sculpted folded edges of an uncut roll.
// Everything sits inside the existing dyer's counter volume.
fn bolts(wood: &mut Builder, trim: &mut Builder, low: bool) {
    let stall = lantern_vale::world::MARKET_COUNTERS[2];
    let p = vec3(stall.x, 14.06, stall.z + stall.d * 0.32);
    let roll = |a: f32, r: f32| vec3(0., r * a.cos(), r * a.sin());
    let n = if low { 7 } else { 11 };
    for (i, dyed) in [PATINA, OXIDE, BLUE, GILT].into_iter().enumerate() {
        let center = p + vec3(-13.6 + 8.1 * i as f32, 4.73, 0.);
        let a = center - Vec3::X * 3.72;
        let b = center + Vec3::X * 3.72;
        for k in 0..n {
            let t = k as f32 * TAU / n as f32;
            let u = (k + 1) as f32 * TAU / n as f32;
            let (l, r) = (roll(t, 2.61), roll(u, 2.61));
            weave(wood, [a + l, b + l, b + r, a + r], [0., 1.], [t, u], dyed);
            trim.poly(&[a, a + l, a + r], shade(dyed, 0.65));
            trim.poly(&[b, b + r, b + l], shade(dyed, 0.72));
            if !low {
                let m = center - Vec3::X * 1.78;
                let d = Vec3::X * 0.73;
                trim.poly(
                    &[
                        m + l * 1.04,
                        m + r * 1.04,
                        m + r * 1.04 + d,
                        m + l * 1.04 + d,
                    ],
                    SATIN,
                );
            }
        }
    }
    wood.block(p + Vec3::Y * 1.18, vec3(34., 2.36, 5.93), OAK);
}

// Family dye workshop under the folding canopy. Its horizontal winding
// reel stands behind the bolts; a hanging skein is looped over two of the
// spokes, not floating over the pavement. The two ends remain open.
fn reel(wood: &mut Builder, trim: &mut Builder, low: bool) {
    let center = vec3(515.7, 30.7, 793.5);
    let hub = |s: f32| center + Vec3::X * s * 4.65;
    let n = if low { 6 } else { 8 };
    let point = |i: u32, s: f32| {
        let a = TAU * i as f32 / n as f32 + 0.16;
        hub(s) + vec3(0., a.sin(), a.cos()) * 6.16
    };
    for s in [-1., 1.] {
        let p = hub(s);
        wood.block(p - Vec3::Y * 6.9, vec3(1.3, 16.4, 1.52), OAK);
        for i in 0..n {
            let q = point(i, s);
            beam(wood, p, q, 0.53, TEAK);
            if s > 0. {
                beam(wood, q, point(i, -1.), 0.59, OAK);
            }
        }
    }
    trim.block(center, vec3(12., 1., 1.), GILT);
    for i in 0..n {
        let thread = |i: u32, t: f32| point(i, 0.) + Vec3::X * t;
        for (a, b, c) in [
            (-3.6, -0.9, SATIN),
            (-0.5, 0.64, OXIDE),
            (1., 3.49, shade(BLUE, 1.15)),
        ] {
            weave(
                wood,
                [
                    thread(i, a),
                    thread(i, b),
                    thread(i + 1, b),
                    thread(i + 1, a),
                ],
                [0., 1.],
                [0., 1.],
                c,
            );
        }
    }
}

// A thin dark rain channel elbows around the corner and through the
// cartway. Chipped gneiss headers and a few brass catch gratings are
// kept low enough for feet, projected warnings and the gliding camera.
fn paving(stone: &mut Builder, trim: &mut Builder, low: bool) {
    let scale = stone.tiling;
    stone.tiling = 72.;
    for (o, axis, len) in [
        (vec3(513., 0., 719.), Vec3::X, 164.),
        (vec3(541., 0., 724.), Vec3::Z, 46.),
    ] {
        let side = axis.cross(Vec3::Y);
        let at = |x: f32, y: f32, z: f32| o + axis * x + side * z + Vec3::Y * y;
        for (a, b) in [(-4.8, -2.), (2., 4.8)] {
            let n = (len / 11.0_f32).ceil() as u32;
            let step = len / n as f32;
            for i in 0..n {
                let seed = i * 113 + if a < 0. { 201 } else { 422 };
                let t = i as f32 * step;
                let y = 0.91 + 0.10 * hash(seed + 18);
                let p = at(t + 0.07, y, a);
                let q = at(t + step - 0.11, y, b);
                let chip = 0.24 + 0.39 * hash(seed + 71);
                let c = shade(CHALK, 0.62 + 0.21 * hash(seed));
                stone.poly(
                    &[
                        p,
                        p + side * (b - a),
                        q - axis * chip,
                        q - side * chip,
                        q - side * (b - a),
                    ],
                    c,
                );
                if !low {
                    let p = at(t + 0.1, y, if a < 0. { b } else { a });
                    let q = p + axis * (step - 0.2);
                    stone.poly(
                        &[p, q, q - Vec3::Y * 0.54, p - Vec3::Y * 0.54],
                        shade(c, 0.49),
                    );
                }
            }
        }
        stone.poly(
            &[
                at(0., 0.74, -2.),
                at(0., 0.74, 2.),
                at(len, 0.74, 2.),
                at(len, 0.74, -2.),
            ],
            shade(SLATE, 0.67),
        );
        let count = (len / 8.).floor() as usize;
        for i in 0..count {
            let p = i as f32 * len / count as f32;
            let q = (i + 1) as f32 * len / count as f32;
            if i % 5 != 2 {
                let c = shade(SLATE, 0.91 + hash(i as u32 + 39) * 0.24);
                stone.poly(
                    &[
                        at(p + 0.11, 0.89, -2.),
                        at(p + 0.16, 0.89, 2.),
                        at(q - 0.13, 0.89, 2.),
                        at(q - 0.08, 0.89, -2.),
                    ],
                    c,
                );
            } else {
                for k in 0..6 {
                    let x = p + (q - p) * k as f32 / 6.;
                    trim.poly_marked(
                        &[
                            at(x, 0.96, -2.),
                            at(x + 0.74, 0.96, -2.),
                            at(x + 0.74, 0.96, 2.),
                            at(x, 0.96, 2.),
                        ],
                        PATINA,
                        -27.,
                    );
                }
            }
        }
    }
    // Three staggered courses at the receiving threshold. Leave the
    // stonecutters' original central stamp and Mei's step uncovered.
    for j in 0..3 {
        let mut x = 509.5 + hash(j + 56) * 5.;
        let z = 702.5 + j as f32 * 3.67;
        for i in 0..9 {
            let seed = i * 111 + j * 47;
            let end = x + 7.25 + hash(seed) * 4.85;
            let y = 0.76 + hash(seed + 42) * 0.10;
            stone.rect(
                x,
                z,
                y,
                end - x - 0.25,
                3.53,
                shade(CHALK, 0.64 + 0.25 * hash(seed + 25)),
            );
            x = end;
        }
    }
    stone.tiling = scale;
    // Fallen copper leaves are blown into pockets beside the drain.
    // Curl and contact come from two faces at different angles.
    for j in 0..if low { 33 } else { 67 } {
        let k = j * 53 + 14;
        let a = TAU * hash(k);
        let dir = vec3(a.sin(), 0., a.cos());
        let (x, z) = [(534., 721.), (566., 725.), (538., 748.), (547., 734.)][j as usize % 4];
        let p = vec3(x, 1.14, z) + dir * (hash(k + 11) * 9.);
        let wing = dir.cross(Vec3::Y) * 0.42;
        let tip = p + dir * (1.64 + hash(k + 7));
        let mid = p.lerp(tip, 0.53) + Vec3::Y * 0.21;
        let c = shade(Color::new(0.56, 0.31, 0.11, 1.), 0.61 + 0.65 * hash(k + 9));
        trim.poly(&[p, mid + wing, tip], c);
        trim.poly(&[p, mid - wing, tip], shade(c, 0.74));
    }
}

// Recessed grille catches the warm paper behind the existing fanlight.
fn fretwork(wood: &mut Builder, trim: &mut Builder, low: bool) {
    let sides = if low { 9 } else { 16 };
    for j in -1..=1 {
        let p = street(j as f32 * (BUILDINGS[3].2 - 7.) / 3., 42.1, -1.14);
        let hit = |i: u32, r: f32| {
            let a = PI * i as f32 / sides as f32;
            p + vec3(a.cos() * 14.9 * r, a.sin() * 11.9 * r, 0.)
        };
        for k in 0..sides {
            let (a, b) = (hit(k, 0.82), hit(k + 1, 0.82));
            let (c, d) = (hit(k, 0.69), hit(k + 1, 0.69));
            wood.poly(&[a, b, d, c], OAK);
            let mid = (a + b) * 0.5 - Vec3::Z * 0.29;
            let q = (b - a).normalize_or_zero() * 0.61;
            trim.poly_marked(
                &[mid - q, mid + Vec3::Y * 0.87, mid + q, mid - Vec3::Y * 0.87],
                GILT,
                -27.,
            );
        }
    }
}

pub(super) fn dress(wood: &mut Builder, trim: &mut Builder, stone: &mut Builder, low: bool) {
    let scale = (wood.tiling, stone.tiling);
    wood.tiling = 53.;
    stone.tiling = 36.;
    gallery(wood, trim, stone, low);
    shop(wood, trim, low);
    bolts(wood, trim, low);
    reel(wood, trim, low);
    fretwork(wood, trim, low);
    paving(stone, trim, low);
    (wood.tiling, stone.tiling) = scale;
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{MARKET_WALKUP, Point, walkable};
    #[test]
    fn the_guildhouse_stays_inside_existing_counter_and_arcade() {
        for low in [true, false] {
            let [mut wood, mut trim, mut stone] = std::array::from_fn(|_| Builder::new());
            dress(&mut wood, &mut trim, &mut stone, low);
            let mut count = 0;
            for mesh in [wood, trim, stone].into_iter().flat_map(Builder::finish) {
                assert!(mesh.indices.len() < 3740);
                count += mesh.indices.len() / 3;
                for f in mesh.indices.chunks_exact(3) {
                    let p = [f[0], f[1], f[2]].map(|i| {
                        let v = &mesh.vertices[i as usize];
                        assert!(v.position.is_finite() && v.uv.is_finite() && v.normal.is_finite());
                        v.position
                    });
                    assert!(
                        (p[1] - p[0]).cross(p[2] - p[0]).length_squared() > 1e-8,
                        "degenerate: {p:?}"
                    );
                    if p.iter().any(|v| v.y > 1.4) {
                        assert!(
                            p.iter().all(|v| v.y < crate::art::building_height(3)
                                && !walkable(Point::new(v.x, v.z))),
                            "overhang beyond the arcade: {p:?}"
                        );
                    }
                }
            }
            eprintln!("Guildhouse relief low={low}: {count} triangles");
            assert!(count < if low { 3200 } else { 5700 });
            for at in [MARKET_WALKUP, lantern_vale::post::MEI] {
                assert!(walkable(at));
            }
        }
    }
}
