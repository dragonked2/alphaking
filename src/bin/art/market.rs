//! Authored, batched street furniture. Physics uses the counter positions from world.
mod clothiers;
mod guildhouse;
use super::{Builder, hash, shade};
use lantern_vale::world::{MARKET_COUNTERS, MarketTrade};
use macroquad::prelude::*;

const CEDAR: Color = Color::new(0.87, 0.72, 0.53, 1.);
const WICK: Color = Color::new(0.94, 0.68, 0.34, 1.);
const INK: Color = Color::new(0.16, 0.22, 0.22, 1.);
const RED: Color = Color::new(0.54, 0.22, 0.16, 1.);
const BLUE: Color = Color::new(0.20, 0.39, 0.45, 1.);

fn cylinder(b: &mut Builder, p: Vec3, r0: f32, r1: f32, height: f32, col: Color, sides: usize) {
    for i in 0..sides {
        let a = i as f32 * std::f32::consts::TAU / sides as f32;
        let f = (i + 1) as f32 * std::f32::consts::TAU / sides as f32;
        let a = vec3(a.cos(), 0., a.sin());
        let f = vec3(f.cos(), 0., f.sin());
        let l = p + Vec3::Y * height;
        b.poly(&[p + a * r0, l + a * r1, l + f * r1, p + f * r0], col);
    }
}

fn wagon(timber: &mut Builder, x: f32, z: f32, low: bool) {
    let n = if low { 10 } else { 18 };
    let wheel = Color::new(0.53, 0.38, 0.24, 1.);
    let pos = vec3(x, 7.9, z);
    for side in [-1., 1.] {
        let hub = pos + Vec3::Z * (side * 9.);
        for i in 0..n {
            let a = i as f32 * std::f32::consts::TAU / n as f32;
            let b = (i + 1) as f32 * std::f32::consts::TAU / n as f32;
            let rim = |t: f32, r: f32| hub + vec3(t.cos() * r, t.sin() * r, 0.);
            timber.poly(&[rim(a, 7.8), rim(b, 7.8), rim(b, 6.0), rim(a, 6.0)], wheel);
            timber.poly(
                &[
                    rim(a, 7.8),
                    rim(a, 7.8) + Vec3::Z * side * 0.9,
                    rim(b, 7.8) + Vec3::Z * side * 0.9,
                    rim(b, 7.8),
                ],
                shade(wheel, 0.63),
            );
            if i % 2 == 0 {
                timber.poly(
                    &[
                        rim(a - 0.08, 1.7),
                        rim(a - 0.04, 6.2),
                        rim(a + 0.04, 6.2),
                        rim(a + 0.08, 1.7),
                    ],
                    wheel,
                );
            }
        }
        timber.block(hub, vec3(3.9, 3.9, 2.7), shade(wheel, 0.79));
        timber.block(
            vec3(x + 19., 7., z + side * 7.1),
            vec3(23.5, 2.2, 1.6),
            CEDAR,
        );
    }
    timber.block(vec3(x, 11.8, z), vec3(27., 2.8, 15.), CEDAR);
    for side in [-1., 1.] {
        timber.block(
            vec3(x - 0.9, 15.1, z + side * 7.9),
            vec3(24., 5.7, 1.65),
            shade(CEDAR, 0.84),
        );
        timber.block(
            vec3(x + side * 12.8, 15.1, z),
            vec3(1.65, 5.7, 15.),
            shade(CEDAR, 0.87),
        );
    }
}

pub(super) fn jar(b: &mut Builder, p: Vec3, r: f32, h: f32, col: Color, low: bool) {
    let n = if low { 7 } else { 12 };
    for (ya, yb, a, f) in [
        (0., 0.20, 0.58, 0.93),
        (0.20, 0.55, 0.93, 1.),
        (0.55, 0.77, 1., 0.73),
        (0.77, 0.88, 0.73, 0.53),
        (0.88, 0.99, 0.53, 0.64),
    ] {
        cylinder(
            b,
            p + Vec3::Y * (ya * h),
            a * r,
            f * r,
            (yb - ya) * h,
            if ya > 0.87 { shade(col, 0.71) } else { col },
            n,
        );
    }
    let opening = p + Vec3::Y * (h * 0.91);
    for i in 0..n {
        let a = i as f32 * std::f32::consts::TAU / n as f32;
        let f = (i + 1) as f32 * std::f32::consts::TAU / n as f32;
        b.poly(
            &[
                opening,
                opening + vec3(a.cos(), 0., a.sin()) * r * 0.58,
                opening + vec3(f.cos(), 0., f.sin()) * r * 0.58,
            ],
            shade(col, 0.26),
        );
    }
}

pub(super) fn lantern_body(b: &mut Builder, base: Vec3, size: f32, low: bool) {
    let count = if low { 6 } else { 10 };
    let rings = [
        (0., 0.54),
        (0.16, 0.82),
        (0.48, 1.0),
        (0.77, 0.87),
        (1.0, 0.60),
    ];
    for j in 0..count {
        let a = j as f32 * std::f32::consts::TAU / count as f32;
        let f = (j + 1) as f32 * std::f32::consts::TAU / count as f32;
        let at = |t: f32, ring: (f32, f32)| {
            base + vec3(t.cos() * ring.1, ring.0 * 2.3, t.sin() * ring.1) * size
        };
        for i in 0..rings.len() - 1 {
            let x = at(a, rings[i]);
            let y = at(a, rings[i + 1]);
            let z = at(f, rings[i + 1]);
            let w = at(f, rings[i]);
            let mut c = Color::new(0.69, 0.32, 0.19, 1.);
            if j % 3 == 0 {
                c = shade(c, 1.11)
            }
            b.poly_marked(&[x, y, z, w], c, -6.);
            if !low {
                let tangent = (w - x).normalize_or_zero() * 0.117;
                b.poly(&[x, y, y + tangent, x + tangent], RED);
            }
        }
    }
    for (y, r) in [(0.02, 0.59), (2.28, 0.66)] {
        cylinder(
            b,
            base + Vec3::Y * y * size,
            r * size,
            r * size,
            size * 0.15,
            shade(INK, 0.7),
            count,
        );
    }
    b.block(
        base - Vec3::Y * size * 0.37,
        vec3(0.75, size * 0.72, 0.75),
        WICK,
    );
}

pub(super) fn dress(prop: &mut Builder, timber: &mut Builder, masonry: &mut Builder, low: bool) {
    for c in MARKET_COUNTERS {
        // The cloth seller uses a braced guild shade instead of a pole frame.
        let canopy = !matches!(c.trade, MarketTrade::Dyes | MarketTrade::Produce);
        let (x, z, w, d) = (c.x, c.z, c.w, c.d);
        let face = if z < 690. { 1. } else { -1. };
        let (tint, back, rise) = match c.trade {
            MarketTrade::Tea => (BLUE, 49., 3.),
            MarketTrade::Ceramics => (RED, 50., 2.),
            MarketTrade::Dyes => (Color::new(0.64, 0.49, 0.30, 1.), 51., 5.),
            MarketTrade::Produce => (Color::new(0.57, 0.62, 0.45, 1.), 47., 2.),
        };
        if canopy {
            for i in [-1., 1.] {
                for j in [-1., 1.] {
                    let post = vec3(x + i * (w * 0.57), 0., z + j * (d * 0.53 + 4.));
                    let high = back + rise * face * j;
                    timber.block(
                        post + Vec3::Y * high * 0.48,
                        vec3(2.5, high * 0.96, 2.5),
                        CEDAR,
                    );
                    masonry.block(post + Vec3::Y * 1.25, vec3(5.4, 2.5, 5.4), shade(INK, 1.54));
                    // Tenoned lateral brace.
                    prop.poly(
                        &[
                            post + Vec3::Y * (high - 3.),
                            post + Vec3::Y * (high - 12.),
                            post + vec3(-i * 8.8, high - 3., 0.),
                        ],
                        shade(CEDAR, 0.58),
                    );
                }
                timber.block(
                    vec3(x, back + i * rise - 1.2, z + i * face * (d * 0.54 + 5.)),
                    vec3(w * 1.25, 2.3, 2.3),
                    CEDAR,
                );
            }
        }
        let counter = vec3(x, 12.8, z);
        timber.block(counter, vec3(w, 2.0, d), CEDAR);
        for (dx, dz) in [(-1., -1.), (-1., 1.), (1., -1.), (1., 1.)] {
            timber.block(
                vec3(x + w * 0.40 * dx, 6., z + d * 0.36 * dz),
                vec3(2.6, 12., 2.6),
                shade(CEDAR, 0.84),
            );
        }
        timber.block(
            vec3(x, 3.8, z - face * d * 0.26),
            vec3(w * 0.88, 1.3, d * 0.53),
            shade(CEDAR, 0.77),
        );
        if canopy {
            clothiers::counter(timber, prop, c, back, rise, face, tint, low);
        }
        let on = |dx: f32, dz: f32| vec3(x + dx * w, 13.9, z + dz * d * face);
        match c.trade {
            MarketTrade::Tea => {
                super::post::dyes(prop, timber, on(0., 0.), low);
                lantern_body(
                    prop,
                    vec3(x + w * 0.52, back + rise - 13., z + face * (d * 0.66)),
                    3.7,
                    low,
                );
            }
            MarketTrade::Ceramics => {
                for j in 0..7 {
                    let p = on(
                        -0.36 + (j % 4) as f32 * 0.239,
                        -0.21 + (j / 4) as f32 * 0.47,
                    );
                    let clay = [
                        Color::new(0.68, 0.33, 0.22, 1.),
                        BLUE,
                        Color::new(0.76, 0.70, 0.58, 1.),
                    ][j % 3];
                    jar(
                        prop,
                        p,
                        2.0 + hash(j as u32 + 736) * 1.9,
                        2.35 + hash(j as u32 + 362) * 5.0,
                        clay,
                        low,
                    );
                }
                jar(
                    prop,
                    vec3(x - w * 0.32, 0., z - d * 0.33 * face),
                    4.6,
                    9.9,
                    RED,
                    low,
                );
            }
            MarketTrade::Dyes => {
                // Three different lengths after washing, hanging from one
                // plank. Leave room for folded bolts and the dyer's sample cord.
                let madder = Color::new(0.54, 0.265, 0.19, 1.);
                let unbleached = Color::new(0.79, 0.69, 0.55, 1.);
                let indigo = Color::new(0.25, 0.39, 0.47, 1.);
                for (j, (offset, width, drop, tone)) in [
                    (-0.32, 10.4, 9.2, indigo),
                    (-0.077, 8.8, 6.63, madder),
                    (0.14, 8., 8.78, unbleached),
                ]
                .into_iter()
                .enumerate()
                {
                    let p = on(offset, 0.);
                    let seam = |s: f32, t: f32| {
                        let u = s - 0.5;
                        let wave = (u * 8.44 + j as f32 * 0.91 + t * 3.).sin();
                        let y = if t < 0.5 {
                            1.46 + wave * 0.21
                        } else {
                            1.46 - (t - 0.5) * 2. * (drop + 0.77 * u)
                        };
                        let z = if t < 0.5 {
                            d * (t * 1.81 - 0.42)
                        } else {
                            d * 0.485 + 1.11 + wave * 0.55 + t * 0.61
                        };
                        p + vec3(u * width + t * t * (j as f32 - 1.) * 0.57, y, z * face)
                    };
                    timber.block(
                        p + Vec3::Y * 0.57,
                        vec3(width - 0.65, 1.18, d * 0.79),
                        shade(tone, 0.66),
                    );
                    let n = if low { 4 } else { 7 };
                    for i in 0..n {
                        let (l, r) = (i as f32 / n as f32, (i + 1) as f32 / n as f32);
                        for (a, b) in [
                            (0., 0.48),
                            (0.48, 0.5),
                            (0.5, 0.55),
                            (0.55, 0.82),
                            (0.82, 0.84),
                            (0.84, 1.),
                        ] {
                            let c = if a == 0.82 {
                                if j == 2 { indigo } else { unbleached }
                            } else {
                                tone
                            };
                            super::post::weave(
                                timber,
                                [seam(l, a), seam(r, a), seam(r, b), seam(l, b)],
                                [l, r],
                                [a, b],
                                c,
                            );
                        }
                    }
                }
                for k in 0..4 {
                    let p = on(0.37, 0.)
                        + vec3(
                            0.57 * (k as f32).sin(),
                            0.74 + 1.44 * k as f32,
                            hash(93 + k) * 1.28,
                        );
                    let c = [madder, unbleached, indigo, shade(indigo, 0.66)][k as usize];
                    timber.block(p, vec3(9.1, 1.47, 13.3), c);
                }
                let bundle = on(0.37, 0.) + Vec3::Y * 2.9;
                prop.block(bundle, vec3(0.45, 5.96, 16.), shade(WICK, 0.64));
            }
            MarketTrade::Produce => {
                for j in 0..3 {
                    let p = on((j as f32 - 1.) * 0.31, 0.09);
                    cylinder(prop, p, 4.6, 5.7, 2.1, WICK, if low { 7 } else { 10 });
                    for k in 0..if low { 4 } else { 8 } {
                        let at =
                            p + vec3((hash(k + 26) - 0.5) * 7., 2.1, (hash(k + 141) - 0.5) * 7.);
                        let col = [
                            RED,
                            Color::new(0.57, 0.59, 0.24, 1.),
                            Color::new(0.77, 0.54, 0.21, 1.),
                        ][j];
                        cylinder(
                            prop,
                            at,
                            1.0,
                            1.4,
                            1.5,
                            shade(col, 0.82 + hash(k + 581) * 0.24),
                            6,
                        );
                    }
                }
            }
        }
    }
    super::post::furnish(prop, timber, low);
    clothiers::guild(timber, prop, low);
    guildhouse::dress(timber, prop, masonry, low);
    wagon(timber, 604., 610., low);
    if !low {
        jar(prop, vec3(599., 13.3, 609.3), 3.75, 7.2, RED, false);
        jar(
            prop,
            vec3(607.5, 13.3, 612.8),
            3.15,
            6.0,
            shade(WICK, 0.69),
            false,
        );
    }
    // Reed Gate standards now hang from the actual gatehouse rather
    // than standing in the road. See oath_garden::dress.
}
