//! The wet and dry trades of Reedbank. Permanent construction belongs in
//! the shadow pass. Harvests are tiny replaceable meshes, never baked into it.
use super::{Builder, hash, shade};
use lantern_vale::{
    works::{BENCH, NODES, REGROW_TICKS, Resource, WorksView},
    world::Point,
};
use macroquad::prelude::*;
use std::{
    cell::RefCell,
    f32::consts::{PI, TAU},
};

const CEDAR: Color = Color::new(0.92, 0.72, 0.53, 1.);
const CLAY: Color = Color::new(0.78, 0.40, 0.235, 1.);
const IRON: Color = Color::new(0.20, 0.165, 0.14, 1.);
const SAND: Color = Color::new(0.94, 0.79, 0.57, 1.);
const INDIGO: Color = Color::new(0.19, 0.32, 0.37, 1.);
const RAW: Color = Color::new(0.64, 0.31, 0.17, 1.);
const BONE: Color = Color::new(0.88, 0.83, 0.70, 1.);
const MOSS: Color = Color::new(0.34, 0.42, 0.17, 1.);
const EMBER: Color = Color::new(1., 0.52, 0.10, 1.);
const KILN: Vec3 = vec3(519., 0., 872.);
const FRONT: Vec3 = vec3(0.5, 0., 0.8660254);

pub(super) fn clearing(x: f32, z: f32) -> bool {
    (357.0..620.0).contains(&x) && (845.0..1022.0).contains(&z)
}

// Polygon of revolution with shared, correctly oriented rows; applies to
// everything from hand-thrown jars to a broad, soot-blackened firing dome.
pub(super) fn turn(b: &mut Builder, p: Vec3, rows: &[(f32, f32)], n: u32, tint: Color) {
    for (k, pair) in rows.windows(2).enumerate() {
        let v = |i: u32, (h, r): (f32, f32)| {
            let a = TAU * i as f32 / n as f32;
            p + vec3(a.sin() * r, h, a.cos() * r)
        };
        for i in 0..n {
            let c = shade(tint, 0.91 + 0.12 * hash(k as u32 * 129 + i + 73));
            b.poly(
                &[
                    v(i, pair[0]),
                    v(i + 1, pair[0]),
                    v(i + 1, pair[1]),
                    v(i, pair[1]),
                ],
                c,
            );
        }
    }
}

pub(super) fn beam(b: &mut Builder, start: Vec3, end: Vec3, w: f32, c: Color) {
    let along = (end - start).normalize();
    let a = along
        .cross(if along.z.abs() < 0.85 {
            Vec3::Z
        } else {
            Vec3::X
        })
        .normalize()
        * w
        * 0.5;
    let d = along.cross(a);
    let corners = [-a - d, a - d, a + d, -a + d];
    for i in 0..4 {
        let l = corners[i];
        let r = corners[(i + 1) % 4];
        b.poly(&[start + l, start + r, end + r, end + l], c);
    }
}

fn pot(b: &mut Builder, p: Vec3, c: Color, s: f32, low: bool) {
    let rings = [
        (0., 1.55),
        (2.1, 2.8),
        (4.4, 2.35),
        (5.3, 1.5),
        (5.9, 1.93),
        (6.2, 1.91),
        (6.2, 1.36),
    ];
    let n = if low { 7 } else { 10 };
    turn(b, p, &rings.map(|(h, r)| (h * s, r * s)), n, c);
    turn(
        b,
        p,
        &[(5.3 * s, 1.48 * s), (6.2 * s, 1.36 * s)],
        n,
        shade(c, 0.32),
    );
    let face: Vec<_> = (0..n)
        .map(|i| {
            let a = i as f32 * TAU / n as f32;
            p + vec3(1.48 * a.sin(), 5.32, 1.48 * a.cos()) * s
        })
        .collect();
    b.poly(&face, shade(c, 0.22));
}

fn kiln(masonry: &mut Builder, lime: &mut Builder, b: &mut Builder, low: bool) {
    let n = if low { 14 } else { 22 };
    let p = KILN;
    // Egg kiln, shell reinforced with two cinch bands and a tapered flue.
    turn(
        masonry,
        p,
        &[(0.1, 19.), (4.8, 19.), (5.8, 18.2), (16., 17.9)],
        n,
        shade(CLAY, 0.84),
    );
    turn(
        lime,
        p,
        &[
            (15., 18.2),
            (23., 17.2),
            (30., 14.9),
            (34.5, 11.),
            (36., 7.),
            (36., 1.),
        ],
        n,
        Color::new(0.85, 0.51, 0.32, 1.),
    );
    for (h, r) in [(5., 19.25), (20., 17.95)] {
        turn(b, p, &[(h, r), (h + 1.2, r - 0.04)], n, IRON);
    }
    let vent = p + vec3(4., 0., -4.);
    turn(
        masonry,
        vent,
        &[(31., 8.6), (40., 7.8), (48., 5.75), (52., 5.35)],
        n,
        shade(CLAY, 0.84),
    );
    turn(
        masonry,
        vent,
        &[(49., 5.9), (53., 6.), (54., 7.1), (57., 7.1), (57.5, 4.9)],
        n,
        shade(CLAY, 0.54),
    );
    turn(b, vent, &[(51., 5.), (57.5, 4.9)], n, IRON);
    for (h, r) in [(39., 8.1), (46., 6.6), (49., 6.2)] {
        turn(b, vent, &[(h, r), (h + 1., r - 0.07)], n, shade(IRON, 1.25));
    }
    // Radial arch made of individual wedge bricks, not a flat painted spot.
    let local =
        |x: f32, h: f32, z: f32| p + FRONT * z + vec3(FRONT.z, 0., -FRONT.x) * x + Vec3::Y * h;
    let arc = |i: u32, r: f32, d: f32| {
        let a = i as f32 * PI / 11.;
        local(r * a.cos(), 11. + r * a.sin(), d)
    };
    for i in 0..11 {
        let z = 20.1 + hash(i + 22) * 0.64;
        let c = shade(SAND, 0.71 + 0.21 * hash(i + 42));
        masonry.poly(
            &[
                arc(i, 7., z),
                arc(i, 10., z),
                arc(i + 1, 10., z),
                arc(i + 1, 7., z),
            ],
            c,
        );
        for r in [7., 10.] {
            masonry.poly(
                &[
                    arc(i, r, 13.),
                    arc(i + 1, r, 13.),
                    arc(i + 1, r, z),
                    arc(i, r, z),
                ],
                shade(c, 0.72),
            );
        }
        b.poly(
            &[
                local(0., 11., 19.),
                arc(i, 7.05, 19.),
                arc(i + 1, 7.05, 19.),
            ],
            Color::new(0.26, 0.09, 0.057, 1.),
        );
    }
    for side in [-1., 1.] {
        let at = |x: f32, h: f32, z: f32| local(x * side, h, z);
        for j in 0..3 {
            let h = j as f32 * 3.7;
            let c = shade(SAND, 0.72 + 0.07 * j as f32);
            masonry.poly(
                &[
                    at(7., h, 20.3),
                    at(10., h, 20.3),
                    at(10., h + 3.65, 20.3),
                    at(7., h + 3.65, 20.3),
                ],
                c,
            );
            for x in [7., 10.] {
                masonry.poly(
                    &[
                        at(x, h, 13.),
                        at(x, h, 20.3),
                        at(x, h + 3.65, 20.3),
                        at(x, h + 3.65, 13.),
                    ],
                    shade(c, 0.66),
                );
            }
        }
    }
    b.poly(
        &[
            local(-7., 0., 19.2),
            local(7., 0., 19.2),
            local(7., 11., 19.2),
            local(-7., 11., 19.2),
        ],
        Color::new(0.32, 0.08, 0.034, 1.),
    );
    for i in 0..9 {
        let x = i as f32 * 1.33 - 5.4;
        let h = 4.5 + 8.8 * hash(47 + i);
        b.poly_marked(
            &[
                local(x - 1.7, 1., 19.5),
                local(x + 1.72, 1., 19.5),
                local(x + 0.76, h, 19.5),
            ],
            if i % 2 == 0 {
                EMBER
            } else {
                Color::new(0.98, 0.27, 0.037, 1.)
            },
            -6.,
        );
    }
    for h in [2., 5.6] {
        beam(b, local(-7., h, 20.2), local(7., h, 20.2), 0.73, IRON);
    }
    for x in [-5., 0., 5.] {
        beam(b, local(x, 0.0, 20.1), local(x, 6., 20.1), 0.67, IRON);
    }
}

fn stall(t: &mut Builder, m: &mut Builder, b: &mut Builder, low: bool) {
    // The actor's wheel is at (472,912). Leave the middle aisle and open
    // east side free for the potter's journey to and from the firebox.
    for x in [460., 509.] {
        for z in [887., 916.] {
            m.block(vec3(x, 2.8, z), vec3(5.2, 5.6, 5.2), shade(BONE, 0.85));
            t.block(vec3(x, 25., z), vec3(3.3, 47., 3.3), CEDAR);
            for h in [6.8, 42.] {
                b.block(vec3(x, h, z), vec3(3.66, 1.6, 3.66), shade(IRON, 1.48));
            }
            beam(
                t,
                vec3(x, 35., z),
                vec3(x + if x < 485. { 10. } else { -10. }, 46., z),
                2.2,
                CEDAR,
            );
        }
        t.block(vec3(x, 46., 901.), vec3(3., 2.6, 41.), CEDAR);
        beam(t, vec3(x, 46., 882.), vec3(x, 56., 896.), 2., CEDAR);
        beam(t, vec3(x, 56., 896.), vec3(x, 46., 921.), 2., CEDAR);
    }
    for (y, z) in [(46., 886.), (55.5, 896.), (46., 917.)] {
        t.block(vec3(484., y, z), vec3(60., 2.2, 2.8), CEDAR);
    }
    // Indigo-dipped roof linen, heavy belly and a narrow woven border.
    let n = if low { 12 } else { 23 };
    let roof = |i: u32, v: f32| {
        let u = i as f32 / n as f32;
        let back = v < 0.;
        let z = 896. + if back { 16. * v } else { 24.9 * v };
        let sag = (u * PI).sin() * (0.66 + v.abs() * 1.4);
        let fold = (u * PI * 7.).sin() * 0.36;
        vec3(
            454. + 61. * u,
            57.56 - v.abs() * 10.3 - sag - 2.8 * (PI * v.abs()).sin() + fold,
            z,
        )
    };
    for i in 0..n {
        let c = shade(
            if i == 1 || i == n - 2 {
                INDIGO
            } else {
                Color::new(0.73, 0.52, 0.31, 1.)
            },
            0.93 + hash(i + 105) * 0.14,
        );
        for (a, z) in [
            (-1., -0.5),
            (-0.5, 0.),
            (0., 0.35),
            (0.35, 0.67),
            (0.67, 0.9),
            (0.9, 1.),
        ] {
            b.poly_marked(
                &[roof(i, a), roof(i, z), roof(i + 1, z), roof(i + 1, a)],
                if a == 0.9 { shade(INDIGO, 1.2) } else { c },
                -5.,
            );
        }
        let a = roof(i, 1.);
        let z = roof(i + 1, 1.);
        let hem = Vec3::Y * (3.45 + 0.9 * hash(i + 380));
        b.poly_marked(
            &[a, a - hem, z - hem, z],
            shade(INDIGO, 0.86 + 0.14 * hash(i + 41)),
            -5.,
        );
        b.poly_marked(
            &[
                a - hem,
                a - hem - Vec3::Y * 0.57,
                z - hem - Vec3::Y * 0.57,
                z - hem,
            ],
            SAND,
            -5.,
        );
    }
    // Rear timber screen, open shelves, thrown bowls in different stages of drying.
    for x in [466., 486., 504.] {
        t.block(vec3(x, 17., 886.), vec3(2., 33., 2.), shade(CEDAR, 0.78));
    }
    for y in [5., 17., 29.] {
        t.block(vec3(485., y, 889.), vec3(46., 1.44, 6.1), CEDAR);
    }
    for (i, (x, y, s)) in [
        (467., 17.7, 1.23),
        (477., 17.7, 1.44),
        (495., 5.7, 1.4),
        (501., 29.7, 1.08),
    ]
    .into_iter()
    .enumerate()
    {
        pot(
            b,
            vec3(x, y, 889.),
            if i == 1 { shade(INDIGO, 1.56) } else { CLAY },
            s,
            low,
        );
    }
    for x in [488., 505.] {
        for z in [908., 914.] {
            t.block(vec3(x, 9., z), vec3(2.1, 18., 2.1), CEDAR);
        }
        t.block(vec3(x, 5., 911.), vec3(2., 2., 8.), shade(CEDAR, 0.85));
    }
    t.block(
        vec3(496.5, 5., 911.),
        vec3(19., 1.7, 1.7),
        shade(CEDAR, 0.8),
    );
    t.block(vec3(496.5, 18., 911.), vec3(22., 2., 10.), CEDAR);
    pot(b, vec3(490., 19., 911.), shade(INDIGO, 1.62), 0.89, low);
    for i in 0..5 {
        let dx = i as f32 - 2.;
        let a = vec3(490. + dx * 0.4, 23., 911.);
        beam(
            b,
            a,
            a + vec3(dx * 1.2, 5. + hash(i + 47) * 3.2, 0.78),
            0.42,
            SAND,
        );
    }
    // Lantern, confined to the edge of the stall away from the workers.
    let lamp = vec3(463., 31.5, 917.3);
    beam(b, lamp + Vec3::Y * 6., lamp + Vec3::Y * 14., 0.38, IRON);
    turn(
        b,
        lamp,
        &[(0., 2.), (1.6, 3.4), (5.9, 3.4), (7.4, 2.)],
        8,
        Color::new(0.96, 0.56, 0.22, 1.),
    );
    for h in [0., 2.1, 5.5, 7.4] {
        let r = if h == 0. || h == 7.4 { 2.62 } else { 3.56 };
        turn(
            b,
            lamp,
            &[(h - 0.3, r), (h + 0.27, r)],
            8,
            shade(IRON, 1.25),
        );
    }
}

fn linen(t: &mut Builder, b: &mut Builder, low: bool) {
    for z in [922., 950.] {
        t.block(vec3(382., 20., z), vec3(2.6, 40., 2.6), CEDAR);
        t.block(vec3(382., 2., z), vec3(14., 3., 3.4), shade(CEDAR, 0.86));
        for side in [-1., 1.] {
            beam(
                t,
                vec3(382. + 6. * side, 2., z),
                vec3(382., 15., z),
                1.86,
                CEDAR,
            );
        }
    }
    t.block(vec3(382., 38., 936.), vec3(2.5, 2., 35.), CEDAR);
    let n = if low { 6 } else { 11 };
    for j in 0..3 {
        let cloth = [BONE, INDIGO, shade(CLAY, 0.9)][j as usize];
        let at = |i: u32, v: f32| {
            let u = i as f32 / n as f32;
            let edge = (u * PI * 4.).sin();
            vec3(
                383.4 + 0.76 * edge + 0.79 * (v * 5. + u).sin() + v * v * 2.1,
                39. - v * (29. - 2.5 * j as f32 + edge * 0.46),
                923.1 + 8.96 * j as f32 + u * 7.9,
            )
        };
        for i in 0..n {
            for (a, z) in [
                (0., 0.42),
                (0.42, 0.75),
                (0.75, 0.87),
                (0.87, 0.92),
                (0.92, 1.),
            ] {
                b.poly_marked(
                    &[at(i, a), at(i + 1, a), at(i + 1, z), at(i, z)],
                    if a == 0.87 { SAND } else { cloth },
                    -5.,
                );
            }
        }
    }
}

fn bed(b: &mut Builder, p: Vec3, rx: f32, rz: f32, color: Color, seed: u32) {
    let n = 15;
    let at = |i: u32| {
        let a = (i % n) as f32 * TAU / n as f32;
        p + vec3(rx * a.sin(), 0., rz * a.cos()) * (0.8 + 0.26 * hash(seed + i % n))
    };
    for i in 0..n {
        b.poly(
            &[p, at(i), at(i + 1)],
            shade(color, 0.955 + 0.065 * hash(i + seed + 50)),
        );
    }
}

pub(super) fn build(
    stone: &mut Builder,
    masonry: &mut Builder,
    timber: &mut Builder,
    lime: &mut Builder,
    b: &mut Builder,
    leaf: &mut Builder,
    low: bool,
) {
    use super::street::ribbon;
    // Join the south edge of the stone forecourt at its feathered verge;
    // no second coplanar road below the main market. Bend west of the shed.
    let trail = Color::new(0.92, 0.77, 0.57, 1.);
    ribbon(
        stone,
        &[
            (800., 458., 30.),
            (829., 448., 31.),
            (876., 436., 23.),
            (929., 434., 27.),
            (983., 437., 19.),
            (1010., 434., 6.),
        ],
        0.34,
        trail,
        false,
    );
    ribbon(
        stone,
        &[
            (402., 934., 11.),
            (436., 941., 23.),
            (468., 940., 36.),
            (504., 939., 37.),
            (540., 942., 28.),
            (589., 938., 3.),
        ],
        0.42,
        trail,
        true,
    );
    ribbon(
        stone,
        &[
            (885., 549., 14.),
            (908., 543., 24.),
            (943., 542., 21.),
            (971., 545., 17.),
            (1000., 553., 4.),
        ],
        0.30,
        shade(trail, 0.89),
        false,
    );
    ribbon(
        stone,
        &[
            (451., 873., 12.),
            (490., 870., 19.),
            (521., 879., 25.),
            (553., 890., 11.),
        ],
        0.31,
        shade(trail, 0.74),
        true,
    );
    // Worn drag marks between the cart alley and the counter. Offset
    // flagstones pick out the natural turn toward the covered work surface.
    for i in 0..12 {
        let x = 435. + i as f32 * 7.4;
        let z = 938. + (i as f32 * 0.56).sin() * 3.4;
        let v = vec3(x, 0.54 + hash(i + 281) * 0.08, z);
        let a = vec3(3.5, 0., hash(813 + i) - 0.5);
        let d = vec3(hash(i + 73) * 1.7 - 0.56, 0., 3.4 + hash(i + 385) * 1.25);
        masonry.poly(
            &[v - a - d, v - a + d, v + a + d, v + a - d],
            shade(SAND, 0.82 + hash(i + 19) * 0.16),
        );
    }
    // Wild flax grows beside the washed channels and under old timber,
    // never concealing an interactable or blocking vision at foot level.
    for (j, (x, z, rx, rz)) in [
        (351., 883., 42., 18.),
        (348., 940., 38., 58.),
        (398., 947., 12., 20.),
        (610., 910., 31., 34.),
        (603., 992., 24., 18.),
        (493., 990., 38., 6.),
        (551., 852., 32., 12.),
        (395., 850., 30., 11.),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..if low { 8 } else { 17 } {
            let k = i + 281 * j as u32;
            let a = hash(k + 711) * TAU;
            let w = vec3(a.cos(), 0., a.sin());
            let p = vec3(
                x + rx * (2. * hash(k + 14) - 1.),
                3.,
                z + rz * (2. * hash(k + 736) - 1.),
            );
            for d in [w, vec3(-w.z, 0., w.x)] {
                let h = 2.2 + hash(k + 41) * 1.6;
                super::highland::leaves(
                    leaf,
                    p,
                    d * h * 2.6,
                    Vec3::Y * h,
                    shade(MOSS, 1.13 + hash(k + 248) * 0.47),
                    false,
                );
            }
        }
    }
    // Earthen work floor and threshold at the foot of the front posts.
    stone.rect(456., 883., 0.55, 56., 36., shade(trail, 0.86));
    for i in 0..7 {
        masonry.block(
            vec3(463. + 7. * i as f32, 0.69, 919.4 + hash(i + 21)),
            vec3(6.8, 0.84, 4. + hash(i + 817)),
            shade(BONE, 0.79 + 0.15 * hash(i + 617)),
        );
    }
    for (x, z, rx, rz) in [
        (485., 902., 39., 26.),
        (519., 872., 27., 23.),
        (382., 936., 10., 24.),
    ] {
        bed(
            b,
            vec3(x, 0.68, z),
            rx,
            rz,
            Color::new(0.11, 0.069, 0.045, 0.4),
            x as u32,
        );
    }
    kiln(masonry, lime, b, low);
    stall(timber, masonry, b, low);
    linen(timber, b, low);
    for node in NODES {
        let reed = node.resource == Resource::RiverReed;
        let s = if reed { -1. } else { 1. };
        let p = super::pos(node.at, 0.58) + Vec3::X * s * 8.;
        let seed = 248 + node.id as u32 * 29;
        bed(
            stone,
            p,
            27.,
            21.,
            if reed {
                Color::new(0.60, 0.55, 0.38, 1.)
            } else {
                shade(CLAY, 1.19)
            },
            seed,
        );
        let surface = b.surface;
        if reed {
            b.surface = -24.;
        }
        bed(
            b,
            p + Vec3::Y * 0.14,
            21.,
            16.,
            if reed {
                Color::new(0.20, 0.31, 0.28, 1.)
            } else {
                shade(RAW, 0.80)
            },
            seed + 617,
        );
        b.surface = surface;
        for i in 0..if low { 9 } else { 18 } {
            let a = i as f32 * 2.40;
            let u = vec3(a.cos(), 0., a.sin());
            let q = p + vec3(u.x * 24., 2.8, u.z * 19.);
            let h = 1.9 + hash(i + seed + 41) * 1.4;
            for d in [u, vec3(-u.z, 0., u.x)] {
                super::highland::leaves(
                    leaf,
                    q,
                    d * h * 2.1,
                    Vec3::Y * h,
                    shade(MOSS, 0.96 + hash(seed + i + 27) * 0.55),
                    false,
                );
            }
        }
        // Worn retaining planks bound the shallow cut; no invisible boulders
        // or tall blockers on the walk-up side of either bed.
        for j in 0..4 {
            let q = p + vec3(18.5 * s, 1.0, -11. + j as f32 * 7.8);
            timber.block(q, vec3(1.8, 2.6, 7.54), shade(CEDAR, 0.85));
            timber.block(
                q + vec3(s, 1., 1.),
                vec3(2.5, 5. + hash(seed + j) * 2., 2.2),
                shade(CEDAR, 0.68),
            );
        }
        for i in 0..if low { 9 } else { 16 } {
            let a = hash(seed + i + 680) * PI * 1.7 + 0.31;
            let q = p + vec3(21. * a.cos() * s, 0.26, 17. * a.sin());
            let r = 0.78 + hash(i + 419) * 2.;
            masonry.cone(
                q.x,
                q.z,
                q.y,
                r,
                r * 0.74,
                if reed { shade(SAND, 0.68) } else { CLAY },
            );
        }
    }
}

/// A harvested bed retains cut stalks or shovel gouges, sprouts part way
/// through cooldown, and only has full flower heads / slabs when usable.
fn maturity(view: &WorksView, id: u8) -> u8 {
    if view.ready(id) {
        3
    } else if view.depleted[id as usize] <= REGROW_TICKS / 3 {
        2
    } else if view.depleted[id as usize] <= REGROW_TICKS * 2 / 3 {
        1
    } else {
        0
    }
}
fn harvest(p: Vec3, reed: bool, seed: u32, stage: u8, low: bool) -> Vec<Mesh> {
    let mut b = Builder::new();
    let amount = [0.07, 0.26, 0.52, 1.][stage as usize];
    if reed {
        b.surface = -26.;
        for j in 0..if low { 29 } else { 48 } {
            let i = j * 29 + seed;
            let a = hash(i + 65) * TAU;
            let r = hash(i + 817).sqrt();
            let root = p + vec3(15. * a.cos() * r, 0., 10.7 * a.sin() * r);
            let height = (9. + 18. * hash(i + 50)) * amount;
            let lean = vec3(a.cos(), 0., a.sin()) * height * 0.18;
            let tip = root + Vec3::Y * height + lean;
            let side = vec3(a.sin(), 0., -a.cos());
            let color = shade(
                if j % 4 == 0 {
                    Color::new(0.62, 0.49, 0.24, 1.)
                } else {
                    MOSS
                },
                0.78 + 0.42 * hash(i + 308),
            );
            b.poly(
                &[
                    root - side * 0.38,
                    root + side * 0.38,
                    tip + side * 0.17,
                    tip - side * 0.17,
                ],
                color,
            );
            if stage == 0 {
                b.poly(
                    &[
                        root - Vec3::X * 0.52,
                        root + Vec3::X * 0.52,
                        tip + Vec3::X * 0.24,
                        tip - Vec3::X * 0.24,
                    ],
                    SAND,
                );
                continue;
            }
            for s in [-1., 1.] {
                let base = root.lerp(tip, 0.16 + 0.25 * hash(i + 193));
                let elbow = base + Vec3::Y * height * 0.34 + side * s * height * 0.11;
                b.poly(&[base, elbow + side * 0.62, elbow - side * 0.62], color);
                b.poly(
                    &[
                        elbow - side * 0.62,
                        elbow + side * 0.62,
                        elbow + Vec3::Y * height * 0.11 + side * s * height * 0.24 + lean,
                    ],
                    shade(color, 1.13),
                );
            }
            if stage == 3 && j % 3 != 1 {
                let end = tip + Vec3::Y * (3.9 + hash(i + 711) * 2.) + lean * 0.35;
                let gold = shade(SAND, 0.81 + 0.24 * hash(i + 33));
                let side = Vec3::X * 0.54;
                b.poly(&[tip - side, tip + side, end], gold);
                b.poly(
                    &[tip + side, tip - side, end - Vec3::Y * 1.9 - Vec3::Z * 1.34],
                    shade(gold, 0.8),
                );
            }
        }
    } else {
        // Faceted chunks of damp clay rise out of a worked seam. Dark
        // mineral striations and shiny sheared faces survive the first cut.
        b.surface = -25.;
        for j in 0..8 {
            let i = j * 43 + seed;
            let a = j as f32 * 2.40;
            let radial = (j as f32 / 8.).sqrt();
            let root = p + vec3(12.4 * radial * a.sin(), 0.08, 9.5 * radial * a.cos());
            let top = root
                + vec3(
                    3. * hash(i + 49) - 1.5,
                    (3.6 + 7. * hash(i + 792)) * amount,
                    3.1 * hash(i + 24) - 1.55,
                );
            let r = 3.8 + hash(i + 677) * 2.66;
            let edge = |k: u32| {
                let angle = a + TAU * (k % 6) as f32 / 6.;
                vec3(angle.sin(), 0., angle.cos()) * r * (0.89 + 0.22 * hash(i + k % 6 + 24))
            };
            let c = shade(
                Color::new(0.645, 0.388, 0.284, 1.),
                0.77 + 0.31 * hash(i + 345),
            );
            for k in 0..6 {
                let q = edge(k);
                let t = edge(k + 1);
                let v = |d: Vec3| {
                    top + d * 0.49
                        + Vec3::Y
                            * ((d.x * 0.23 + d.z * 0.14 + 0.76 * (d.z + d.x).sin() - 0.56) * amount)
                };
                let m = root.lerp(top, 0.68);
                b.poly(
                    &[root + q, root + t, m + t * 0.82, m + q * 0.82],
                    shade(c, 0.69),
                );
                b.poly(&[m + q * 0.82, m + t * 0.82, v(t), v(q)], c);
                b.poly(&[v(q), v(t), top], shade(c, 1.04));
            }
        }
    }
    b.finish()
}

#[derive(Default)]
struct Growth {
    beds: [Option<(bool, u8, Vec<Mesh>)>; 4],
}
thread_local! {static GROWTH:RefCell<Growth>=RefCell::new(Growth::default());}
pub fn draw(view: &WorksView, tracker: Point, low: bool) {
    if tracker.distance(BENCH) > if low { 500. } else { 650. } {
        return;
    }
    GROWTH.with(|cache| {
        let mut cache = cache.borrow_mut();
        for node in NODES {
            let stage = maturity(view, node.id);
            let slot = &mut cache.beds[node.id as usize];
            if !slot
                .as_ref()
                .is_some_and(|(l, s, _)| *l == low && *s == stage)
            {
                let reed = node.resource == Resource::RiverReed;
                let at = super::pos(node.at, 0.81) + Vec3::X * if reed { -8. } else { 8. };
                *slot = Some((
                    low,
                    stage,
                    harvest(at, reed, 682 + node.id as u32 * 41, stage, low),
                ));
            }
            if let Some((_, _, meshes)) = slot {
                for m in meshes {
                    draw_mesh(m);
                }
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{WORKS_OBSTACLES, walkable};
    fn triangles(batches: &[Mesh]) -> usize {
        batches.iter().map(|m| m.indices.len() / 3).sum()
    }
    fn valid(m: &Mesh) {
        assert!(m.indices.len().is_multiple_of(3));
        for v in &m.vertices {
            assert!(v.position.is_finite() && v.normal.is_finite() && v.uv.is_finite());
        }
        for face in m.indices.chunks_exact(3) {
            let p = |i: usize| m.vertices[face[i] as usize].position;
            assert!(
                (p(1) - p(0)).cross(p(2) - p(0)).length_squared() > 1e-8,
                "bad face at {:?}",
                p(0)
            );
        }
    }
    #[test]
    fn routes_clear_and_workshop_bounded() {
        assert!(walkable(BENCH) && NODES.iter().all(|n| walkable(n.at)));
        for (x, z) in [
            (477., 755.),
            (466., 780.),
            (448., 829.),
            (436., 876.),
            (434., 929.),
            (487., 940.),
        ] {
            assert!(walkable(Point::new(x, z)));
        }
        for low in [true, false] {
            let mut builders = std::array::from_fn::<_, 6, _>(|_| Builder::new());
            let [s, m, t, l, b, leaf] = &mut builders;
            build(s, m, t, l, b, leaf, low);
            let fixed: Vec<_> = builders.into_iter().flat_map(Builder::finish).collect();
            for m in &fixed {
                valid(m);
                for v in &m.vertices {
                    let p = v.position;
                    if p.y > 7. {
                        assert!(
                            WORKS_OBSTACLES.iter().any(|&(x0, z0, x1, z1, h)| {
                                let clearance = if p.y > 41. { 4. } else { 2. };
                                p.x >= x0 - clearance
                                    && p.x <= x1 + clearance
                                    && p.z >= z0 - clearance
                                    && p.z <= z1 + clearance
                                    && p.y <= h
                            }),
                            "outside collision footprint at {p:?}"
                        );
                    }
                }
            }
            let mut peak = 0;
            for node in NODES {
                let beds = harvest(
                    super::super::pos(node.at, 0.81),
                    node.resource == Resource::RiverReed,
                    682 + node.id as u32 * 41,
                    3,
                    low,
                );
                peak += triangles(&beds);
            }
            eprintln!(
                "Reedbank low={low}: fixed={} harvest={peak}",
                triangles(&fixed)
            );
            assert!(triangles(&fixed) + peak < if low { 5200 } else { 7600 });
        }
    }

    #[test]
    fn four_host_driven_stages_recover_without_resetting_other_beds() {
        for low in [true, false] {
            for node in NODES {
                let mut view = WorksView::default();
                let mut prev = 0.;
                for (stage, time) in [REGROW_TICKS, REGROW_TICKS * 2 / 3, REGROW_TICKS / 3, 0]
                    .into_iter()
                    .enumerate()
                {
                    view.depleted[node.id as usize] = time;
                    assert_eq!(maturity(&view, node.id), stage as u8);
                    assert_eq!(maturity(&view, (node.id + 1) % 4), 3);
                    let m = harvest(
                        super::super::pos(node.at, 0.81),
                        node.resource == Resource::RiverReed,
                        682 + node.id as u32 * 41,
                        stage as u8,
                        low,
                    );
                    assert_eq!(m.len(), 1);
                    valid(&m[0]);
                    let height = m[0]
                        .vertices
                        .iter()
                        .map(|v| v.position.y)
                        .fold(0_f32, f32::max);
                    assert!(height > prev);
                    prev = height;
                }
            }
        }
    }
}
