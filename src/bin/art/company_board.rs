//! Board of the Lantern Companies. Local membership never selects the seal:
//! every visitor sees the same raised standard for the public civic term.
use super::{
    Builder, hash, shade,
    works::{beam, turn},
};
use lantern_vale::{guild::BOARD, world::Point};
use macroquad::prelude::*;
use std::{
    cell::RefCell,
    f32::consts::{PI, TAU},
};

const OAK: Color = Color::new(0.92, 0.73, 0.49, 1.);
const INK: Color = Color::new(0.13, 0.14, 0.12, 1.);
const STONE: Color = Color::new(0.76, 0.80, 0.75, 1.);
const BRASS: Color = Color::new(0.91, 0.67, 0.35, 1.);
const SLATE: Color = Color::new(0.60, 0.75, 0.73, 1.);
const VERMILION: Color = Color::new(0.65, 0.17, 0.087, 1.);
const PARCHMENT: Color = Color::new(0.96, 0.83, 0.60, 1.);
const JADE: Color = Color::new(0.14, 0.30, 0.29, 1.);
const BRUSHED: f32 = -27.;
const TWILL: f32 = -5.;

fn at(x: f32, y: f32, z: f32) -> Vec3 {
    vec3(BOARD.x + x, y, BOARD.z + z)
}
fn mark(name: &str) -> u32 {
    name.bytes().fold(2166136261, |k, c| {
        (k ^ c.to_ascii_lowercase() as u32).wrapping_mul(16777619)
    })
}
/// Cloth dyed to a consistent house colour without transmitting an extra ID.
pub fn dye(name: &str) -> Color {
    [
        Color::new(0.62, 0.158, 0.086, 1.),
        Color::new(0.064, 0.37, 0.34, 1.),
        Color::new(0.18, 0.24, 0.41, 1.),
        Color::new(0.64, 0.36, 0.10, 1.),
    ][(mark(name) % 4) as usize]
}

fn paper(b: &mut Builder, centre: Vec3, w: f32, h: f32, roll: f32, k: u32, low: bool) {
    // Sun-faded contract slips, cocked and pulled away from the dark wood
    // under the wax. One regional route map sits in the large central frame.
    let pt = |u: f32, v: f32, d: f32| {
        let x = w * u;
        let y = h * v;
        centre + vec3(x - roll * y, y + roll * x, d)
    };
    let rect = |b: &mut Builder, x: f32, y: f32, dx: f32, dy: f32, d: f32, c: Color| {
        b.poly(
            &[
                pt(x, y, d),
                pt(x + dx, y, d),
                pt(x + dx, y + dy, d),
                pt(x, y + dy, d),
            ],
            c,
        )
    };
    let paper = shade(PARCHMENT, 0.85 + hash(k + 13) * 0.16);
    rect(b, -0.487, -0.52, 1., 1., -0.093, shade(INK, 0.69));
    b.poly_marked(
        &[
            pt(-0.5, -0.45, 0.),
            pt(0.5, -0.45, 0.),
            pt(0.497, 0.48, 0.),
            pt(-0.49, 0.5, 0.),
        ],
        paper,
        TWILL,
    );
    b.poly(
        &[
            pt(-0.5, -0.45, 0.),
            pt(0.5, -0.45, 0.),
            pt(0.5, -0.477, 0.35),
            pt(-0.5, -0.51, 0.53),
        ],
        shade(paper, 0.82),
    );
    rect(b, -0.046, 0.400, 0.092, 0.057, 0.122, INK);
    rect(b, -0.026, 0.420, 0.052, 0.029, 0.17, BRASS);
    rect(b, 0.21, -0.35, 0.18, 0.15, 0.081, VERMILION);
    if k == 0 {
        // River, bridge and two banks of the trade road, painted on paper.
        let river = [
            (-0.095, 0.365),
            (-0.153, 0.21),
            (-0.13, 0.02),
            (-0.073, -0.15),
            (-0.145, -0.355),
        ];
        // Burnished border and a dotted mule track from crossing to kiln.
        let ochre = shade(BRASS, 0.78);
        for edge in [-0.455, 0.428] {
            rect(b, edge, -0.418, 0.014, 0.866, 0.05, ochre);
        }
        for edge in [-0.418, 0.427] {
            rect(b, -0.455, edge, 0.896, 0.011, 0.05, ochre);
        }
        for i in 0..6 {
            let t = (i as f32 + 0.5) / 6.;
            rect(
                b,
                0.127 + 0.089 * (t * PI).sin() - 0.055 * t,
                -0.024 - t * 0.18,
                0.025,
                0.015,
                0.07,
                VERMILION,
            );
        }
        for pair in river.windows(2) {
            let (a, y) = pair[0];
            let (d, z) = pair[1];
            b.poly(
                &[
                    pt(a, y, 0.09),
                    pt(a + 0.098, y, 0.09),
                    pt(d + 0.098, z, 0.09),
                    pt(d, z, 0.09),
                ],
                shade(JADE, 1.32),
            );
        }
        rect(b, -0.38, 0.01, 0.76, 0.018, 0.15, shade(INK, 1.61));
        for foot in [-0.178, -0.011] {
            rect(b, foot, -0.021, 0.016, 0.085, 0.18, INK);
        }
        // Faded ink wash for the hills west of the river.
        for (x, y, h) in [
            (-0.388, 0.184, 0.084),
            (-0.315, 0.208, 0.118),
            (-0.36, -0.253, 0.137),
        ] {
            b.poly(
                &[
                    pt(x, y, 0.095),
                    pt(x + 0.062, y + h, 0.095),
                    pt(x + 0.124, y, 0.095),
                ],
                shade(ochre, 1.08),
            );
        }
        for (x, y, r) in [
            (-0.30, 0.055, 0.072),
            (0.24, 0.065, 0.056),
            (0.08, -0.245, 0.043),
        ] {
            rect(b, x - r, y - r, 2. * r, 2. * r, 0.18, VERMILION);
            rect(
                b,
                x - r * 0.56,
                y - r * 0.56,
                r * 1.12,
                r * 1.12,
                0.225,
                PARCHMENT,
            );
        }
        for i in 0..if low { 4 } else { 7 } {
            let x = 0.045 + hash(7 + i * 13) * 0.26;
            let y = 0.15 + hash(146 + i) * 0.14;
            b.poly(
                &[
                    pt(x, y, 0.076),
                    pt(x + 0.046, y + 0.08, 0.076),
                    pt(x + 0.10, y, 0.076),
                ],
                JADE,
            );
        }
    } else {
        let n = if low { 3 } else { 5 };
        for i in 0..n {
            let x = -0.34 + i as f32 * 0.62 / n as f32;
            // Break up the descending ink columns at different points so
            // the posted notices do not read as a row of black bars.
            let seed = k * 31 + i + 77;
            let count = if low { 3 } else { 4 };
            let stride = (0.32 + hash(seed) * 0.31) / count as f32;
            for line in 0..count {
                let key = seed * 11 + line;
                let y = 0.32 - line as f32 * stride;
                let width = 0.023 + hash(key + 47) * 0.031;
                let end = y - stride * (0.61 + 0.26 * hash(key));
                b.poly(
                    &[
                        pt(x, y, 0.088),
                        pt(x + width, y - 0.003, 0.088),
                        pt(x + width * 0.8, end + 0.009, 0.088),
                        pt(x - 0.008, end, 0.088),
                    ],
                    shade(INK, 1.42 + hash(key + 78) * 0.74),
                );
                if !low && hash(key + 104) > 0.46 {
                    rect(
                        b,
                        x - 0.024,
                        y - 0.043,
                        0.084,
                        0.012,
                        0.127,
                        shade(INK, 1.81),
                    );
                }
            }
        }
    }
}
fn canopy(tile: &mut Builder, timber: &mut Builder, b: &mut Builder, low: bool) {
    let count = if low { 10 } else { 18 };
    for s in [-1., 1.] {
        let pos = |i: u32, t: f32| {
            let u = i as f32 / count as f32 * 2. - 1.;
            let flare = u.powi(4) * t * t;
            at(
                u * (19.2 + t * 3.32),
                58.9 - 10.2 * (1. - (1. - t).powf(1.72)) + 3.58 * flare,
                s * (7.96 + 0.40 * flare) * t,
            )
        };
        for i in 0..count {
            for j in 0..3 {
                let v = j as f32 / 3.;
                let w = (j + 1) as f32 / 3.;
                tile.poly(
                    &[pos(i, v), pos(i, w), pos(i + 1, w), pos(i + 1, v)],
                    shade(SLATE, 0.83 + hash(i + 256) * 0.27),
                );
            }
            let l = pos(i, 1.);
            let r = pos(i + 1, 1.);
            let drop = Vec3::Y * 1.33;
            timber.poly(&[l, r, r - drop, l - drop], shade(OAK, 0.64));
            let lip = vec3(0., 0.25, s * 0.33);
            tile.poly(&[l, r, r + lip, l + lip], SLATE);
        }
        for i in [0, count] {
            let end = pos(i, 1.);
            b.block(
                end - Vec3::Y * 0.59,
                vec3(0.84, 1.82, 1.08),
                shade(BRASS, 0.72),
            );
            for j in 0..3 {
                let a = pos(i, j as f32 / 3.);
                let z = pos(i, (j + 1) as f32 / 3.);
                beam(tile, a, z, 0.88, SLATE);
            }
        }
    }
    tile.block(at(0., 59.1, 0.), vec3(40., 1.54, 2.05), SLATE);
    for s in [-1., 1.] {
        tile.block(at(19.62 * s, 60.13, 0.), vec3(2.26, 2.56, 2.43), SLATE);
        b.block(at(19.62 * s, 61.55, 0.), vec3(1.82, 0.61, 1.81), BRASS);
    }
}

/// The pavilion is a compact local landmark at the edge of the shrine,
/// not a gate across the plaza. High work fits the shared server footprint.
pub(super) fn build(
    stone: &mut Builder,
    tile: &mut Builder,
    timber: &mut Builder,
    b: &mut Builder,
    low: bool,
) {
    for i in 0..5 {
        stone.block(
            at(i as f32 * 8.5 - 17., 0.79, 9.),
            vec3(8.27, 1.38, 6.5 + hash(i + 799)),
            shade(STONE, 0.83 + hash(73 + i) * 0.22),
        );
    }
    for s in [-1., 1.] {
        stone.block(
            at(s * 18., 2.48, 0.),
            vec3(8., 4.6, 15.6),
            shade(STONE, 0.81),
        );
        stone.block(at(s * 18., 5.72, 0.), vec3(6.94, 2.11, 12.6), STONE);
        timber.block(at(s * 18., 27.6, 0.), vec3(3.61, 44., 4.), OAK);
        for h in [7.48, 13.9, 43.7] {
            b.block(
                at(s * 18., h, 0.),
                vec3(3.98, 1.36, 4.49),
                shade(BRASS, 0.70),
            );
        }
        for v in [-1., 1.] {
            beam(
                timber,
                at(s * 18., 6.35, 5.11 * v),
                at(s * 18., 16., 0.),
                1.92,
                shade(OAK, 0.79),
            );
            beam(
                timber,
                at(s * 18., 40., 0.),
                at(s * 18., 47.6, 5.76 * v),
                1.82,
                OAK,
            );
        }
        timber.block(at(s * 18., 47.3, 0.), vec3(5., 2.56, 14.91), OAK);
        timber.block(at(s * 18., 45.6, 0.), vec3(4., 1.7, 9.4), shade(OAK, 0.78));
        // Wrought pin and stone shoes for the lateral brace.
        b.block(at(s * 18., 40., 2.06), vec3(1.46, 1.28, 0.37), BRASS);
        b.block(at(s * 18., 10., 2.06), vec3(1.38, 1.42, 0.4), INK);
    }
    for (h, w, d) in [(14.2, 39.8, 3.9), (45.3, 40.4, 4.8), (48.25, 41.1, 7.8)] {
        timber.block(at(0., h, 0.), vec3(w, 2.2, d), shade(OAK, 0.89));
    }
    timber.block(at(0., 12., 2.), vec3(34., 1.66, 6.34), OAK);
    for i in 0..7 {
        let x = (i as f32 - 3.) * 4.58;
        timber.block(
            at(x, 29.8, 0.),
            vec3(4.54, 29.4, 2.26),
            shade(OAK, 0.65 + 0.12 * hash(i + 667)),
        );
    }
    // A map under the civic seal, notices of differing size and age.
    paper(b, at(-4.2, 30.2, 1.44), 13.76, 22.74, 0.017, 0, low);
    for (i, (x, y, w, h, r)) in [
        (-13.64, 37.2, 4.1, 8.7, -0.015),
        (-13.85, 24.4, 4.3, 11.7, 0.063),
        (7.24, 36.1, 6.25, 12.69, 0.025),
        (13.25, 35.2, 4.1, 10.19, -0.08),
        (10.16, 23., 10.12, 10.38, 0.036),
    ]
    .into_iter()
    .enumerate()
    {
        paper(b, at(x, y, 1.49), w, h, r, i as u32 + 1, low);
    }
    // Ink tray, seal block and rolled proclamations wait at the clerk's end.
    b.block(at(8.65, 13.42, 3.4), vec3(5.5, 1.26, 2.56), INK);
    b.block(at(8.36, 14.11, 3.4), vec3(3.48, 0.24, 1.41), VERMILION);
    b.block(
        at(13., 14.13, 3.4),
        vec3(2.3, 2.55, 2.24),
        shade(BRASS, 0.78),
    );
    for i in 0..3 {
        let p = at(-9.9 + i as f32 * 2.12, 12.86, 3.7);
        let h = 4.2 + hash(i + 874) * 3.14;
        turn(
            b,
            p,
            &[(0., 0.92), (h, 0.88), (h, 0.53), (h - 0.89, 0.57)],
            6,
            PARCHMENT,
        );
        turn(b, p, &[(2., 1.), (2.61, 1.)], 6, VERMILION);
    }
    let y = 0.82;
    b.rect(
        BOARD.x - 22.,
        BOARD.z - 4.5,
        y,
        44.,
        13.,
        Color::new(0.083, 0.082, 0.06, 0.36),
    );
    canopy(tile, timber, b, low);
}

/// A folded split-tail standard, held by a three-dimensional brass badge.
/// The palette and flower-cut die are both derived from the public name.
fn raised(name: &str, low: bool) -> Vec<Mesh> {
    let mut b = Builder::new();
    let dye = dye(name);
    let n = if low { 8 } else { 16 };
    let side = |i: u32, t: f32| {
        let u = i as f32 / n as f32 * 2. - 1.;
        let notch = (1. - u.abs()) * t.powi(6) * 5.12;
        at(
            -4.2 + 9.52 * u,
            45.5 - 28.8 * t + notch,
            3.45 + (u * PI * 2.5 + 0.7 * t).sin() * 0.33 + 0.25 * t * t,
        )
    };
    for i in 0..n {
        for (u, v) in [
            (0., 0.061),
            (0.061, 0.09),
            (0.09, 0.50),
            (0.50, 0.8),
            (0.8, 0.91),
            (0.91, 0.948),
            (0.948, 1.),
        ] {
            b.poly_marked(
                &[side(i, u), side(i, v), side(i + 1, v), side(i + 1, u)],
                if u == 0.061 || u == 0.91 {
                    BRASS
                } else {
                    shade(dye, 0.91 + hash(i + 332) * 0.11)
                },
                TWILL,
            );
        }
    }
    let crest = at(-4.2, 33.1, 4.42);
    let steps = if low { 14 } else { 22 };
    let ring = |i: u32, r: f32, z: f32| {
        let a = i as f32 * TAU / steps as f32;
        crest + vec3(r * a.sin(), r * a.cos(), z)
    };
    for j in 0..steps {
        for (r0, z0, r1, z1, c) in [
            (6.89, -0.63, 6.89, 0., shade(BRASS, 0.80)),
            (6.89, 0., 6.46, 0.39, BRASS),
            (6.46, 0.39, 5.63, 0.47, shade(BRASS, 1.13)),
            (5.63, 0.47, 5.31, 0.13, BRASS),
        ] {
            b.poly_marked(
                &[
                    ring(j, r0, z0),
                    ring(j + 1, r0, z0),
                    ring(j + 1, r1, z1),
                    ring(j, r1, z1),
                ],
                c,
                BRUSHED,
            );
        }
        b.poly(
            &[
                ring(j, 5.34, 0.18),
                ring(j + 1, 5.34, 0.18),
                crest + Vec3::Z * 0.18,
            ],
            shade(dye, 0.53),
        );
    }
    let petals = 5 + (mark(name) / 4) % 4;
    for j in 0..petals {
        let a = j as f32 * TAU / petals as f32;
        let d = vec3(a.sin(), a.cos(), 0.);
        let u = vec3(d.y, -d.x, 0.);
        let p = crest + Vec3::Z * 0.48;
        for s in [-1., 1.] {
            b.poly_marked(
                &[
                    p + d * 0.78,
                    p + d * 2.81 + u * (1.07 * s),
                    p + d * 4.83,
                    p + d * 2.34 + Vec3::Z * 0.43,
                ],
                BRASS,
                BRUSHED,
            );
        }
    }
    b.block(crest + Vec3::Z * 0.54, vec3(1.62, 1.62, 0.76), BRASS);
    // A raised civic flag also changes the silhouette from the street.
    for s in [-1., 1.] {
        let origin = at(18. * s, 45.3, 4.7);
        b.block(origin, vec3(7., 1.05, 1.24), BRASS);
        for i in 0..4 {
            let cord = |v: f32, t: f32| {
                origin
                    + vec3(
                        v * 1.38,
                        (v - 2.).abs() * t * 0.67 - t * 32.,
                        0.46 * (t * 7. + v).sin() + 0.55 * t,
                    )
            };
            for (top, bot) in [
                (0., 0.26),
                (0.26, 0.56),
                (0.56, 0.82),
                (0.82, 0.87),
                (0.87, 1.),
            ] {
                let u = i as f32 - 2.;
                b.poly_marked(
                    &[
                        cord(u, top),
                        cord(u, bot),
                        cord(u + 1., bot),
                        cord(u + 1., top),
                    ],
                    if top == 0.82 {
                        BRASS
                    } else {
                        shade(dye, 0.87 + 0.04 * i as f32)
                    },
                    TWILL,
                );
            }
        }
    }
    b.finish()
}
struct Seal {
    name: String,
    low: bool,
    batches: Vec<Mesh>,
}
thread_local! {static TERM:RefCell<Option<Seal>>=const{RefCell::new(None)};}
fn prepare(slot: &mut Option<Seal>, tracker: Point, low: bool, steward: Option<&str>) {
    let Some(name) = steward.filter(|s| !s.is_empty()) else {
        *slot = None;
        return;
    };
    if tracker.distance(BOARD) > if low { 400. } else { 530. } {
        *slot = None;
        return;
    }
    if slot.as_ref().is_none_or(|s| s.name != name || s.low != low) {
        *slot = Some(Seal {
            name: name.to_owned(),
            low,
            batches: raised(name, low),
        });
    }
}
pub fn draw(tracker: Point, low: bool, steward: Option<&str>) {
    TERM.with(|slot| {
        let mut slot = slot.borrow_mut();
        prepare(&mut slot, tracker, low, steward);
        if let Some(seal) = slot.as_ref() {
            for m in &seal.batches {
                draw_mesh(m);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::{
        guild::{BOARD_SOLID, BOARD_WALKUP},
        world::walkable,
    };
    fn verify(meshes: &[Mesh]) -> usize {
        for m in meshes {
            for v in &m.vertices {
                let p = v.position;
                assert!(p.is_finite() && v.normal.is_finite() && v.uv.is_finite());
                if p.y > 2. {
                    assert!(
                        p.x >= BOARD_SOLID.0
                            && p.x <= BOARD_SOLID.2
                            && p.z >= BOARD_SOLID.1
                            && p.z <= BOARD_SOLID.3
                            && p.y <= BOARD_SOLID.4,
                        "outside {p:?}"
                    );
                }
            }
            for f in m.indices.chunks_exact(3) {
                let p = |i: usize| m.vertices[f[i] as usize].position;
                assert!(
                    (p(1) - p(0)).cross(p(2) - p(0)).length_squared() > 1e-9,
                    "degenerate face {:?}",
                    p(0)
                );
            }
        }
        meshes.iter().map(|m| m.indices.len() / 3).sum()
    }
    #[test]
    fn kiosk_misses_the_walkup_and_keeps_authority_bounds() {
        assert!(walkable(BOARD_WALKUP));
        assert!(!walkable(BOARD));
        for low in [true, false] {
            let mut batches = std::array::from_fn::<_, 4, _>(|_| Builder::new());
            let [stone, tile, timber, b] = &mut batches;
            build(stone, tile, timber, b, low);
            let fixed: Vec<_> = batches.into_iter().flat_map(Builder::finish).collect();
            let base = verify(&fixed);
            let peak = (0..32)
                .map(|i| verify(&raised(&format!("Lotus {i}"), low)))
                .max()
                .unwrap();
            eprintln!("Jade Pass company board low={low} fixed={base} maximum active={peak}");
            assert!(base + peak < if low { 2050 } else { 2950 });
        }
    }
    #[test]
    fn seal_uses_only_active_civic_name_and_drops_immediately_on_expiry() {
        let mut slot = None;
        prepare(&mut slot, BOARD_WALKUP, false, None);
        assert!(slot.is_none());
        prepare(&mut slot, BOARD_WALKUP, false, Some("Silk Lotus"));
        let before = slot.as_ref().unwrap().batches[0].vertices.as_ptr();
        prepare(&mut slot, BOARD_WALKUP, false, Some("Silk Lotus"));
        assert_eq!(before, slot.as_ref().unwrap().batches[0].vertices.as_ptr());
        prepare(&mut slot, BOARD_WALKUP, true, Some("Reed House"));
        assert!(
            slot.as_ref()
                .is_some_and(|s| s.name == "Reed House" && s.low)
        );
        prepare(&mut slot, BOARD_WALKUP, true, None);
        assert!(slot.is_none());
        prepare(&mut slot, Point::new(1450., 392.), true, Some("Reed House"));
        assert!(slot.is_none());
        assert_eq!(dye("Reed House"), dye("REED HOUSE"));
    }
}
