//! Springhead's old water court. Broken limestone follows the high-water
//! mark, not a circle or a lane that can be mistaken for a combat warning.
//! The only raised masonry is beyond the northern limit or in the river.
use super::super::ridges::field;
use super::*;
use lantern_vale::wild;

const WET: Color = Color::new(0.47, 0.56, 0.56, 1.);
const SUN: Color = Color::new(0.77, 0.86, 0.88, 1.);
const PATINA: Color = Color::new(0.27, 0.47, 0.43, 1.);

pub(super) fn bank(x: f32, z: f32) -> f32 {
    let dx = (x - wild::ROUTE[0].x - 13. - (z * 0.024).sin() * 12.) / 134.;
    let dz = (z - 146.) / 133.;
    let gravel = field(x * 0.023, z * 0.025);
    (dx.abs().powi(3) + dz.abs().powi(3)).cbrt() + 0.22 * (gravel - 0.5)
}

pub(super) fn terrace(stone: &mut Builder, rock: &mut Builder, low: bool) {
    let scale = (stone.tiling, rock.tiling);
    stone.tiling = 60.;
    rock.tiling = 45.;
    let (nx, nz) = if low { (9, 8) } else { (14, 12) };
    let node = |i: u32, j: u32| {
        let x = 957. + i as f32 * 310. / nx as f32;
        let z = 23. + j as f32 * 287. / nz as f32;
        vec3(x, 0.323, z)
    };
    // A darker damp core washes out to grass in disconnected tongues.
    // The alpha drops to zero all along the outer four sides.
    for i in 0..nx {
        for j in 0..nz {
            let q = [
                node(i, j),
                node(i, j + 1),
                node(i + 1, j + 1),
                node(i + 1, j),
            ];
            let a = q.map(|p| {
                let rim = (p.x - 957.).min(1267. - p.x).min(p.z - 23.).min(310. - p.z);
                ((1.12 - bank(p.x, p.z)) * 3.9).min(rim / 18.).clamp(0., 1.)
            });
            if a.iter().all(|&v| v < 0.06) {
                continue;
            }
            stone.poly(&q, SUN);
            let n = stone.vertices.len();
            for (v, t) in stone.vertices[n - 4..].iter_mut().zip(a) {
                let p = v.position;
                let s = field(p.x * 0.058, p.z * 0.037);
                let belt = (p.x - 1047. - (p.z * 0.032).sin() * 13.).abs();
                let wet = 0.72 + 0.28 * (belt / 22.).min(1.);
                let mut c = shade(SUN, (0.65 + s * 0.39) * wet);
                c.a = t * (0.79 + 0.14 * s);
                v.color = c.into();
                v.uv = vec2(p.x + p.z * 0.26, p.z - p.x * 0.26) / stone.tiling;
            }
        }
    }
    super::bed::lay(rock, low);
    (stone.tiling, rock.tiling) = scale;
}

/// Heraldic bronze repoussé. The two bevels meet at a raised central
/// crest, so the metal reads from either side of the roaming encounter.
pub(super) fn crest(brick: &mut Builder, b: &mut Builder, low: bool) {
    let o = vec3(X, 63., 7.);
    let n = if low { 24 } else { 40 };
    for j in 0..n {
        let p = |i: u32, r: f32, d: f32| {
            let a = i as f32 * TAU / n as f32;
            o + vec3(r * a.cos(), r * a.sin(), d)
        };
        brick.poly(
            &[o + Vec3::Z * 1.6, p(j, 35., 0.), p(j + 1, 35., 0.)],
            shade(ROCK, 0.79 + 0.07 * hash(241 + j)),
        );
        b.poly_marked(
            &[
                p(j, 30., 1.6),
                p(j + 1, 30., 1.6),
                p(j + 1, 32., 1.1),
                p(j, 32., 1.1),
            ],
            shade(BRONZE, 1. + 0.23 * hash(431 + j)),
            -27.,
        );
        // Paired, time-darkened returns behind the polished edge.
        b.poly_marked(
            &[
                p(j, 30., 1.6),
                p(j + 1, 30., 1.6),
                p(j + 1, 28.7, 2.1),
                p(j, 28.7, 2.1),
            ],
            shade(PATINA, 0.68 + hash(j + 317) * 0.55),
            -27.,
        );
        if !low && j % 2 == 0 {
            let a = p(j, 27.5, 1.8);
            let t = (p(j + 1, 27.5, 1.8) - p(j, 27.5, 1.8)) * 0.19;
            b.poly_marked(&[a - t, a + t, p(j, 23.6, 2.2)], PATINA, -27.);
        }
    }
    for s in [-1., 1.] {
        let at = |u: f32, v: f32, d: f32| o + vec3(s * u, v, d + 2.1);
        // Crown, branching tines and ears in weathered gilt.
        for ((a, h), (q, k), w, r) in [
            ((5., -1.), (11., 6.), 1.85, 1.64),
            ((11., 6.), (19., 9.), 1.69, 1.44),
            ((19., 9.), (23., 18.), 1.44, 0.14),
            ((16., 8.), (15., 19.), 1.16, 0.35),
            ((15., 15.), (19., 21.), 0.79, 0.17),
            ((11., 5.), (7., 13.), 1.43, 1.17),
            ((7., 13.), (9., 24.), 1.08, 0.14),
            ((8., 16.), (4., 21.), 0.74, 0.11),
            ((21., 12.), (26., 13.), 0.74, 0.14),
            ((6., -5.), (18., -1.), 3.1, 0.15),
        ] {
            let (l, z) = (at(a, h, 1.), at(q, k, 1.2));
            let across = (z - l).cross(Vec3::Z).normalize() * s;
            for bside in [-1., 1.] {
                b.poly_marked(
                    &[
                        l + across * w * bside,
                        z + across * r * bside,
                        z + Vec3::Z * 0.66,
                        l + Vec3::Z * 1.01,
                    ],
                    shade(BRONZE, if bside > 0. { 0.73 } else { 1.26 }),
                    -27.,
                );
            }
        }
        let brow = at(8.8, -3., 0.9);
        let cheek = at(6.2, -13., 2.87);
        let nose = at(3.7, -21., 4.5);
        let bridge = at(0., -9., 5.42);
        let temple = at(4., 1.6, 3.42);
        b.poly_marked(
            &[at(0., 3., 2.5), temple, bridge],
            shade(BRONZE, 1.32),
            -27.,
        );
        b.poly_marked(&[temple, brow, bridge], shade(BRONZE, 1.17), -27.);
        b.poly_marked(&[brow, cheek, bridge], shade(BRONZE, 0.91), -27.);
        b.poly_marked(
            &[bridge, cheek, nose, at(0., -21., 5.7)],
            shade(BRONZE, 1.01 + s * 0.18),
            -27.,
        );
        b.poly_marked(
            &[
                at(0., -19., 6.31),
                at(3., -19., 5.61),
                nose,
                at(0., -22., 5.6),
            ],
            SLATE,
            -29.,
        );
        // A recessed cheek and the turned rim of each ear; the crest
        // reads in profile too, rather than a flat bright cutout.
        let cheek_rim = at(7.1, -15.3, 1.3);
        b.poly_marked(&[brow, at(10.1, -4., -0.2), cheek_rim, cheek], PATINA, -27.);
        b.poly_marked(
            &[cheek, cheek_rim, at(3., -22., 1.3), nose],
            shade(BRONZE, 0.64),
            -27.,
        );
        b.poly_marked(
            &[at(6., -5.7, 2.3), at(14.6, -2., 1.8), at(8., -5., 2.1)],
            PATINA,
            -27.,
        );
        b.poly_marked(
            &[at(0., 1.5, 3.2), at(2.2, -3., 4.15), at(0., -8., 5.51)],
            shade(BONE, 0.92),
            -27.,
        );
        b.poly_marked(
            &[at(7.5, -7., 3.4), at(3.7, -8.1, 4.89), at(4.5, -10.1, 4.46)],
            Color::new(0.73, 0.89, 0.76, 1.),
            -6.,
        );
    }
}

/// Scoured lobe below the three cedars. A continuous, undercut bank
/// joins the isolated basalt shelves along the existing river. Coarse
/// root fans cast broken shadows along the waterline.
fn root_bank(rock: &mut Builder, leaf: &mut Builder, low: bool) {
    let count = if low { 18 } else { 32 };
    let section = |i: u32| {
        let u = i as f32 / count as f32;
        let z = 54. + 231. * u;
        let taper = (u * (1. - u) * 5.).min(1.);
        let tilt = (z * 0.066).sin();
        let height = (6.8 + 2.5 * tilt + 4. * hash(i + 691)) * taper - 1.;
        let x = 949. + 1.9 * tilt + 2.4 * hash(i + 407);
        [
            vec3(x - 37., -3., z),
            vec3(x - 10., height, z),
            vec3(x, height * 0.57, z + 1.1 * hash(i + 79)),
            vec3(955., -2.3, z),
        ]
    };
    for i in 0..count {
        let a = section(i);
        let b = section(i + 1);
        for (j, tint) in [shade(WET, 0.8), shade(LICHEN, 1.16), shade(ROCK, 0.85)]
            .into_iter()
            .enumerate()
        {
            rock.poly_marked(&[a[j], b[j], b[j + 1], a[j + 1]], tint, -34.);
        }
        if a[1].y < 1. {
            continue;
        }
        let foot = a[1].lerp(a[2], 0.72);
        let cards = if low { 3 } else { 6 };
        for j in 0..cards {
            let seed = i * 23 + j * 473;
            let t = hash(seed + 7) * TAU;
            let side = vec3(t.cos(), 0., t.sin());
            let size = 5.2 + hash(seed + 245) * 7.2;
            let root = foot + side * 4.;
            let top = Vec3::Y * size * 0.6 + Vec3::X * 1.5;
            let colour = if i % 4 == 1 {
                Color::new(0.74, 0.59, 0.31, 1.)
            } else {
                Color::new(0.43, 0.59, 0.31, 1.)
            };
            leaves(
                leaf,
                root + top * 0.65,
                side * size,
                top,
                shade(colour, 0.73 + hash(seed + 201) * 0.45),
                j % 3 == 0,
            )
        }
    }
}

/// Low shelves of tilted basalt around the root islands. Each ledge
/// belongs entirely to the already-unwalkable river. Offset, broken bed
/// joints give a long horizontal silhouette instead of repeated cones.
pub(super) fn shelves(rock: &mut Builder, wood: &mut Builder, leaf: &mut Builder, low: bool) {
    let prior = rock.tiling;
    rock.tiling = 54.;
    root_bank(rock, leaf, low);
    for (k, (x, z, w, d, h)) in [
        (871., 151., 31., 54., 40.),
        (876., 178., 31., 22., 25.),
        (884., 126., 34., 43., 61.),
        (914., 110., 20., 42., 28.),
        (929., 137., 22., 27., 17.),
        (919., 151., 23., 18., 11.),
        (926., 201., 23., 31., 14.),
        (941., 218., 13., 32., 8.),
        (927., 242., 19., 26., 11.),
        (918., 253., 23., 29., 5.),
        (866., 176., 21., 24., 15.),
        (930., 74., 21., 22., 19.),
        (890., 119., 22., 20., 25.),
        (942., 127., 10., 20., 11.),
        (949., 159., 6., 13., 5.),
        (945., 182., 8., 15., 4.),
        (935., 268., 14., 23., 7.),
        (920., 281., 18., 11., 4.),
    ]
    .into_iter()
    .enumerate()
    {
        if low && k >= 12 {
            break;
        }
        let seed = 83 + k as u32 * 117;
        let ring = |i: u32, level: usize| {
            let a = TAU * (i % 7) as f32 / 7. + hash(seed) * 1.5;
            let (r, t) = [(1., -0.12), (0.94, 0.67), (0.69, 0.93)][level];
            let v = hash(seed + (i % 7) * 64);
            let u = (a.cos() * r * (0.76 + v * 0.24) - 0.15 * t).clamp(-0.997, 0.997);
            let y = if level == 0 {
                -h * 0.16
            } else {
                h * (t + 0.16 * u + 0.12 * (v - 0.51))
            };
            vec3(x + w * u, y, z + d * a.sin() * r * (0.84 + 0.16 * v))
        };
        for i in 0..7 {
            for j in 0..2 {
                let c = if j == 0 {
                    shade(WET, 1.31)
                } else {
                    shade(LICHEN, 1.38)
                };
                let q = [
                    ring(i, j),
                    ring(i + 1, j),
                    ring(i + 1, j + 1),
                    ring(i, j + 1),
                ];
                rock.poly_marked(&q, shade(c, 0.81 + hash(seed + i + 23) * 0.34), -34.);
                let last = rock.vertices.len();
                for v in &mut rock.vertices[last - 4..last - 2] {
                    v.color = shade(c, 0.73).into();
                }
            }
            rock.poly_marked(
                &[ring(i, 2), ring(i + 1, 2), vec3(x, h, z)],
                shade(LICHEN, 1.23),
                -34.,
            );
        }
        for i in 0..if low { 1 } else { 2 } {
            let a = ring(i, 2);
            let dir = vec3(1., 0., hash(seed + i) * 1.27 - 0.8);
            leaves(
                leaf,
                a + Vec3::Y * 3.,
                dir * 8.,
                Vec3::Y * 4.1,
                LICHEN,
                false,
            );
        }
    }
    rock.tiling = prior;
    // The old island cedars shed their low limbs. Four surviving boughs
    // break the vertical silhouettes with short flattened fans.
    for (i, (p, v)) in [
        (vec3(919., 40., 128.), vec3(-19., 7., 4.)),
        (vec3(936., 31., 94.), vec3(-22., 5., 4.)),
        (vec3(936., 33., 218.), vec3(-6., 3., -28.)),
        (vec3(935., 26., 217.), vec3(13., 8., 16.)),
    ]
    .into_iter()
    .enumerate()
    {
        let m = p + v * 0.56 - Vec3::Y * 3.;
        let tip = p + v;
        super::super::works::beam(wood, p, m, 1.84, shade(BRONZE, 0.64));
        super::super::works::beam(wood, m, tip, 1.17, shade(BRONZE, 0.71));
        for j in 0..if low { 5 } else { 10 } {
            let k = i as u32 * 87 + j * 47;
            let a = hash(k) * TAU;
            let axis = vec3(a.cos(), 0., a.sin());
            let pos = tip.lerp(m, hash(k + 14)) + axis * 5.;
            let tint = shade(Color::new(0.42, 0.56, 0.33, 1.), 0.82 + hash(k + 43) * 0.33);
            leaves(
                leaf,
                pos,
                axis * (9. + hash(k + 51) * 6.),
                vec3(-axis.z * 3., 6., axis.x * 3.),
                tint,
                true,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Point, walkable};
    #[test]
    fn stone_and_boughs_do_not_block_hunters_or_hide_telegraphs() {
        for low in [true, false] {
            let [
                mut rock,
                mut timber,
                mut leaf,
                mut paving,
                mut flags,
                mut brass,
                mut backing,
            ] = std::array::from_fn(|_| Builder::new());
            shelves(&mut rock, &mut timber, &mut leaf, low);
            terrace(&mut paving, &mut flags, low);
            crest(&mut backing, &mut brass, low);
            for (name, group) in [
                ("rocks", rock),
                ("branches", timber),
                ("crest", brass),
                ("backing", backing),
                ("paving", paving),
                ("flags", flags),
            ] {
                for mesh in group.finish() {
                    for v in mesh.vertices {
                        let p = v.position;
                        assert!(p.is_finite() && v.normal.is_finite() && v.uv.is_finite());
                        if name == "paving" || name == "flags" {
                            assert!(p.y < 0.8);
                        } else {
                            assert!(!walkable(Point::new(p.x, p.z)), "{name} at {p:?}");
                        }
                    }
                }
            }
            for p in wild::ROUTE.into_iter().chain([wild::ENTRY]) {
                assert!(bank(p.x, p.z) < 0.95);
            }
        }
    }
}
