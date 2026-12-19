//! The broken seal of Springhead. Mossy sluice gates cut the north escarpment;
//! its spillway eroded the paving on the path from Reed Bridge. No walls are
//! added to the walkable meadow. The fight can move freely across its paths.
mod bed;
mod storm;
use super::{Builder, hash, shade};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
const X: f32 = 1119.;
const ROCK: Color = Color::new(0.61, 0.71, 0.71, 1.);
const LICHEN: Color = Color::new(0.55, 0.59, 0.47, 1.);

const BRONZE: Color = Color::new(0.70, 0.52, 0.27, 1.);
const SLATE: Color = Color::new(0.21, 0.32, 0.29, 1.);
const BONE: Color = Color::new(0.92, 0.82, 0.62, 1.);
pub(super) fn clearing(x: f32, z: f32) -> bool {
    (966. ..1240.).contains(&x) && z < 416.
        || (1240. ..1340.).contains(&x) && z < 243.
        || (x - track(z)).abs() < 36. && z < 652.
        // The opening from Moonwater to the rock seal, not a tree in
        // the middle of the north meadow path.
        || ((1168. ..=1186.).contains(&x)&&(563. ..=590.).contains(&z))
}
fn track(z: f32) -> f32 {
    X - 24. + 22. * (z * 0.018 + 1.4).sin() - ((z - 288.) * 0.13).clamp(0., 44.)
}

/// Weathered limestone spurs. Keep each footprint; break the uniform green
/// caps into connected tilted ledges and expose the cut sandstone underneath.
fn karst(rock: &mut Builder, p: Vec3, w: f32, d: f32, h: f32, k: u32, low: bool) {
    // Spend the extra silhouette samples only on the eight skyline
    // spurs visible behind the falls. The river stones keep their old LOD.
    let summit = (470..=799).contains(&k) && h > 120.;
    let n = if low { 7 } else { 11 } + if summit { 2 } else { 0 };
    let prior = rock.surface;
    rock.surface = -34.;
    let node = |i: u32, j: usize| {
        let v = i % n;
        let a = (v as f32 + hash(k + v) * 0.42) * TAU / n as f32;
        let (e, r) = [
            (-0.07, 1.0),
            (0.24, 0.91),
            (0.61, 0.76),
            (0.81, 0.64),
            (0.97, 0.58),
        ][j];
        // A joint in the upper beds undercuts one flank. The opposing
        // shoulder rounds into a narrowing crown instead of a flat cap.
        let tilt = (a + hash(k + 5) * TAU).cos();
        let r = if summit {
            r * [1., 1., 1.08, 0.95, 0.53][j] * (1. + 0.39 * tilt * e)
        } else {
            r
        };
        let e = if summit {
            [-0.07, 0.33, 0.61, 0.79, 0.947][j]
        } else {
            e
        };
        let broken = if h > 70. { 1. } else { 0. };
        let rad =
            r * (0.82 + 0.18 * hash(v * 69 + k) - broken * 0.13 * hash(k + v * 73 + j as u32 * 17));
        let joint = if j == 0 {
            0.
        } else {
            (2. * hash(k * 5 + v * 61 + j as u32 * 17) - 1.) * 0.042
        };
        let slope = if j == 0 {
            0.
        } else {
            (0.062 + 0.042 * broken) * (a + hash(k * 67 + 1) * TAU).sin() * e * e
        };
        let y = if summit {
            h * (e - 0.031 * hash(v + k + 60) + slope * 0.38 + joint * 0.56)
        } else {
            h * (e - 0.088 * hash(v + k + 60) + slope + joint)
        };
        p + vec3(
            w * (a.cos() * (rad + joint) - 0.15 * e),
            y,
            d * (a.sin() * (rad + joint) - 0.24 * e),
        )
    };
    // Triangles keep the outline sharp, but share a broad rounded
    // normal derived from the actual tilted central axis of the rock.
    let face = |batch: &mut Builder, triangle: [Vec3; 3], tone: Color| {
        batch.poly(&triangle, tone);
        let end = batch.vertices.len();
        for v in &mut batch.vertices[end - 3..] {
            let delta = v.position - p;
            let t = (delta.y / h).clamp(0., 1.);
            let broad = vec3(
                delta.x / w + 0.15 * t,
                0.16 + 0.59 * t.powi(4),
                delta.z / d + 0.24 * t,
            )
            .normalize();
            let mut plane = v.normal.truncate();
            if plane.dot(broad) < 0. {
                plane = -plane;
            }
            let worn = if summit { 0.96 } else { 0.78 };
            v.normal = plane.lerp(broad, worn).normalize_or_zero().extend(-34.);
            if summit {
                // Continuous mineral color across joints, not one tint
                // per triangle. Damp fingers follow the fractured cap.
                let damp = super::ridges::field(v.position.x / 31., v.position.z / 39.);
                let lip = super::ridges::field(v.position.y / 21., v.position.x / 187.);
                let tone = vec3(0.63, 0.74, 0.77).lerp(vec3(0.29, 0.51, 0.38), damp * damp * 0.84);
                let tint = tone * (0.69 + 0.19 * t + 0.2 * lip);
                v.color = Color::new(tint.x, tint.y, tint.z, 1.).into();
            }
        }
    };
    for i in 0..n {
        for j in 0..4 {
            let a = node(i, j);
            let b = node(i + 1, j);
            let c = node(i + 1, j + 1);
            let d = node(i, j + 1);
            let top = if hash(i * 31 + k + 192) > 0.46 {
                LICHEN
            } else {
                ROCK
            };
            let color = shade(
                [shade(ROCK, 0.73), ROCK, shade(ROCK, 0.96), top][j],
                0.87 + 0.23 * hash(k + i + 80),
            );
            face(rock, [a, b, c], color);
            face(rock, [a, c, d], shade(color, 0.98));
        }
        face(
            rock,
            [
                node(i, 4),
                node(i + 1, 4),
                p + vec3(-w * 0.15, h, -d * 0.24),
            ],
            if hash(i * 31 + k + 192) > 0.46 {
                LICHEN
            } else {
                ROCK
            },
        );
    }
    rock.surface = prior;
}
fn cliff(rock: &mut Builder, b: &mut Builder, low: bool) {
    for (i, (x, z, w, d, h)) in [
        (896., -65., 102., 71., 145.),
        (956., -31., 72., 49., 128.),
        (1005., -80., 100., 81., 166.),
        (1082., -99., 59., 66., 157.),
        (1153., -131., 104., 89., 180.),
        (1229., -55., 57., 71., 162.),
        (1280., -63., 114., 90., 176.),
        (1348., -73., 73., 65., 142.),
        (991., -10., 42., 35., 73.),
        (1015., 1., 28., 23., 49.),
        (1218., -3., 29., 24., 59.),
        (1265., -15., 49., 35., 92.),
        (918., 44., 37., 35., 66.),
        (939., 69., 14., 25., 36.),
        // Flood-scoured rock islands under the river cedars.
        (914., 129., 26., 41., 15.),
        (938., 97., 21., 39., 13.),
        (939., 218., 18., 47., 10.),
        (918., 189., 15., 24., 7.),
        (1321., -8., 63., 32., 118.),
        (1376., -13., 52., 39., 83.),
        (1289., -1., 29., 25., 55.),
        (1251., 10., 28., 16., 21.),
        (1033., 17., 15., 10., 14.),
        (1199., 16., 13., 10., 14.),
    ]
    .into_iter()
    .enumerate()
    {
        karst(
            rock,
            vec3(x, 0., z),
            w,
            d,
            h,
            470 + i as u32 * 47,
            low || i >= 12,
        );
    }
    // Narrow, broken lips over the plunge basin are set in front of quarry.
    for (x, top, w, seed) in [(1044., 95., 18., 700), (1188., 112., 14., 271)] {
        cataract(b, x, top, w, seed, low);
        karst(
            rock,
            vec3(x + 2., 0., -39.),
            w * 1.6,
            38.,
            top * 1.07,
            seed,
            low,
        );
        for i in 0..4 {
            let side = if i % 2 == 0 { 1. } else { -1. };
            karst(
                rock,
                vec3(x + side * (w + 4.), 0., if i < 2 { -7. } else { 14. }),
                14.,
                12.,
                if i < 2 {
                    top * (0.71 + hash(seed + i) * 0.36)
                } else {
                    9. + 18. * hash(seed + i)
                },
                seed + 16 * i,
                true,
            );
        }
    }
}

/// A stream breaks into separate accelerated chutes over a notched rim.
/// The longitudinal coordinate is time in free fall, not world height.
/// Alpha stays below the opaque sun-map threshold: spray casts no dark bar.
fn cataract(batch: &mut Builder, x: f32, top: f32, span: f32, seed: u32, low: bool) {
    let mut water = |points: [Vec3; 4], uv: [Vec2; 4], mark: f32| {
        batch.poly_marked(&points, Color::new(0.73, 0.84, 0.88, 0.38), mark);
        let n = batch.vertices.len();
        for (v, q) in batch.vertices[n - 4..].iter_mut().zip(uv) {
            v.uv = q;
        }
    };
    let face = |a, b, c, d| [vec2(a, b), vec2(a, d), vec2(c, d), vec2(c, b)];
    let jets = [
        (-0.19, 0.53, 0.0, 0.03),
        (0.47, 0.27, -1.8, 0.12),
        (-0.82, 0.16, -4.4, -0.21),
        (0.89, 0.094, -4.9, 0.22),
        (0.21, 0.086, 1.6, -0.52),
    ];
    let dir = if seed > 500 { 1. } else { -1. };
    let count = if low { 3 } else { 5 };
    let steps = if low { 5 } else { 8 };
    for (k, (shift, extent, depth, lean)) in jets.into_iter().take(count).enumerate() {
        let w = span * extent;
        let j = k as u32;
        let parts = if low {
            [4, 3, 2, 1, 1][k]
        } else {
            [6, 4, 3, 2, 2][k]
        };
        let curve = |u: f32, t: f32| {
            let fall = t * t;
            let off = shift + u * extent * (0.62 + 0.77 * fall);
            let spread = 1. + 0.17 * (2.7 * off + fall * 7.).sin();
            let cut = hash(seed + j * 31);
            let ledge = top + 4. * cut - shift.abs() * 10.;
            vec3(
                x + dir
                    * span
                    * (off * spread + lean * t + 0.12 * (t * 5.1 + k as f32 * 1.21).sin())
                    + dir * 2.55 * fall,
                ledge * (1. - fall) + 1.8 * (u * 4.1 + cut * 8.).sin() - 0.5,
                -15. + depth + 34. * t + 1.92 * (u * 4.1 + j as f32).sin() + 2.1 * fall * cut,
            )
        };
        for i in 0..parts {
            let u = |i: u32| i as f32 * 2. / parts as f32 - 1.;
            for m in 0..steps {
                let t = m as f32 / steps as f32;
                let b = (m + 1) as f32 / steps as f32;
                let (l, r) = (u(i), u(i + 1));
                water(
                    [curve(l, t), curve(l, b), curve(r, b), curve(r, t)],
                    face(l, t, r, b),
                    -22.,
                );
            }
        }
        let end = curve(0., 1.);
        let mid = vec3(end.x, 0.57, end.z);
        let a = Vec3::X * (w * 1.9 + 4.3);
        let d = Vec3::Z * 8.5;
        water(
            [mid - a - d, mid - a + d, mid + a + d, mid + a - d],
            face(-1., -1., 1., 1.),
            -37.,
        );
        for i in 0..if low { 1 } else { 3 } {
            let origin = mid
                + vec3(
                    (hash(i + j * 17 + seed) - 0.5) * w * 1.53,
                    -0.35,
                    1.5 + i as f32 * 1.24,
                );
            let spread = vec3(w * 1.55 + 3.4, 0., 1.);
            let rise = Vec3::Y * (8.3 + 8.4 * hash(i + j * 81 + seed + 83));
            water(
                [
                    origin - spread,
                    origin - spread + rise,
                    origin + spread + rise,
                    origin + spread,
                ],
                face(-1., 0., 1., 1.),
                -38.,
            );
        }
    }
}
/// A great interlocking stone moon, suspended on two different generations
/// of buttress. A blue-green bronze lining shows through a lost outer course.
fn seal(brick: &mut Builder, rock: &mut Builder, b: &mut Builder, low: bool) {
    let at = |u: f32, v: f32, w: f32| vec3(X + u, 63. + v, w + 4.);
    let anchor = |t: f32, r: f32, z: f32| at(t.cos() * r, t.sin() * r, z);
    let n = if low { 24 } else { 36 };
    for j in 0..n {
        let f = TAU * j as f32 / n as f32;
        let d = TAU / n as f32;
        for (a, r, z, w, c) in [
            (34., 38., -7., 10., SLATE),
            (38., 52., -12., 12., ROCK),
            (52., 56., -14., 13., LICHEN),
            (35., 36.2, 9., 11.4, BRONZE),
        ] {
            if (0.49..0.94).contains(&f) && a >= 52. {
                continue;
            }
            let h = hash(j + 330);
            let c = shade(c, 0.81 + 0.28 * h);
            let material = if a < 38. { &mut *b } else { &mut *brick };
            let u = f + 0.003;
            let v = f + d;
            let outer = if a == 52. { r + 1.6 * h } else { r };
            let front = w + 0.46 * h;
            material.poly(
                &[
                    anchor(u, a, front),
                    anchor(u, outer, front),
                    anchor(v, outer, front),
                    anchor(v, a, front),
                ],
                c,
            );
            for (edge, tint) in [(a, 0.61), (outer, 0.85)] {
                // Contiguous collars conceal their common return; the
                // bright brass fillet sits on the face, not inside it.
                if a == 35. || (edge == a && a >= 38.) || (a == 34. && edge == outer) {
                    continue;
                }
                material.poly(
                    &[
                        anchor(u, edge, z),
                        anchor(v, edge, z),
                        anchor(v, edge, front),
                        anchor(u, edge, front),
                    ],
                    shade(c, tint),
                );
            }
            if a == 38. && j % 3 == 0 {
                let t = u + d * 0.5;
                b.poly(
                    &[
                        anchor(t, 40., 13.),
                        anchor(t - 0.05, 45., 13.),
                        anchor(t, 50., 13.),
                        anchor(t + 0.05, 45., 13.),
                    ],
                    BRONZE,
                );
            }
        }
    }
    // Dark socket and cast bronze crest behind the opening.
    brick.block(at(0., -5., -37.), vec3(83., 108., 12.), shade(ROCK, 0.41));
    for s in [-1., 1.] {
        let x = s * 42.;
        let h = if s > 0. { 67. } else { 49. };
        let foot = vec3(X + x, 0., 13.);
        for (y, w, d, t) in [
            (4., 39., 26., 8.),
            (11., 35., 24., 6.),
            (15. + h * 0.5, 22., 18., h),
            (17. + h, 29., 23., 5.),
            (22. + h, 25., 22., 5.),
        ] {
            brick.block(
                foot + Vec3::Y * y,
                vec3(w, t, d),
                if y > h { LICHEN } else { ROCK },
            );
        }
        for u in [-1., 1.] {
            brick.block(
                foot + vec3(u * 8., 14. + h * 0.5, 10.),
                vec3(3., h, 3.),
                shade(ROCK, 1.14),
            );
        }
        b.block(foot + vec3(0., 14. + h * 0.5, 9.8), vec3(11., h, 1.), SLATE);
        for j in 0..4 {
            let p = foot + vec3(0., 25. + j as f32 * 9., 10.5);
            b.poly(
                &[
                    p + Vec3::Y * 3.,
                    p - Vec3::X * 2.6,
                    p - Vec3::Y * 3.,
                    p + Vec3::X * 2.6,
                ],
                BRONZE,
            );
        }
        // Long tapering prayer silks trail from the broken lintels.
        for j in 0..if low { 3 } else { 6 } {
            let p = foot + vec3(j as f32 * 3. - 5., 24. + h, 11.9);
            let length = 10. + 35. * hash(j + if s > 0. { 34 } else { 82 });
            let node =
                |k: f32| p + vec3(k * k * 4., -length * k, k * 2. + (k * PI * 2.).sin() * 0.77);
            for i in 0..5 {
                let a = node(i as f32 / 5.);
                let d = node((i + 1) as f32 / 5.);
                let half = Vec3::X * 1.25;
                b.poly_marked(
                    &[a - half, a + half, d + half, d - half],
                    if j % 3 == 1 {
                        BONE
                    } else {
                        Color::new(0.65, 0.24, 0.12, 1.)
                    },
                    -7.,
                );
            }
        }
        for i in 0..4 {
            let p = foot + vec3(-s * (7. + i as f32 * 7.), 0., 3.);
            karst(rock, p, 8., 8., 12. + hash(i + 972) * 19., 468 + i, true);
        }
    }
    for i in 0..4 {
        brick.block(
            vec3(X, 2. + i as f32 * 3., 17. - i as f32 * 3.),
            vec3(55. - i as f32 * 4., 3.6, 18.),
            shade(ROCK, 0.81 + i as f32 * 0.073),
        );
    }
    storm::crest(brick, b, low);
}

// A single deterministic cutout atlas shared by the meadow and the old cedar
// canopies. The left island is a clump of arching seed grasses, the right a
// spray of small leaflets with tonal variation all the way to the edges.
// Author a single small blade + branch atlas at landscape bake. Uncovered
// texels carry a mid-grey bleed colour so that filtering doesn't draw a black
// border around a stand of leaves. Both halves have a transparent gutter.
fn herbarium() -> Texture2D {
    let mut pixels = [172_u8, 173, 164, 0].repeat(512 * 256);
    let mut paint = |p: Vec2, r: f32, l: f32, bark: bool, canopy: bool| {
        let radius = r.ceil() as i32;
        let island = if canopy { 256 } else { 0 };
        for y in -radius..=radius {
            for x in -radius..=radius {
                if ((x * x + y * y) as f32) > r * r {
                    continue;
                }
                let i = p.x as i32 + x;
                let j = p.y as i32 + y;
                if !(3..253).contains(&i) || !(3..253).contains(&j) {
                    continue;
                }
                let index = ((j * 512 + i + island) * 4) as usize;
                let lum = 255. * l;
                let rgb = if bark {
                    [lum * 1.24, lum * 0.73, lum * 0.61]
                } else {
                    [lum, lum * 0.98, lum * 0.86]
                };
                pixels[index..index + 4].copy_from_slice(&[
                    rgb[0] as u8,
                    rgb[1] as u8,
                    rgb[2] as u8,
                    255,
                ]);
            }
        }
    };
    // Tussocks: a lighter sunward edge, tapered arch and seed-bearing
    // culms above a dark root mass. Tie the tip and seed to the same curve.
    for k in 0..116 {
        let root = 67. + hash(k + 26) * 122.;
        let seed = k % 13 == 0;
        let tip = if seed {
            root + 42. * (hash(k + 123) - 0.5)
        } else {
            6. + 244. * hash(k + 123)
        };
        let dx = tip - root;
        let span = if seed {
            207. + 26. * hash(k + 18)
        } else {
            83. + 122. * hash(k + 18) - dx.abs() * 0.19
        };
        for j in 0..250 {
            let u = j as f32 / 250.;
            let head = seed && u > 0.88;
            let p = vec2(
                root + dx * u.powf(1.75),
                251. - span * u - dx.abs() * 0.37 * (PI * u).sin(),
            );
            let radius = if head {
                1.95
            } else if seed {
                0.89
            } else {
                (2.2 - 1.85 * u) * (0.67 + 0.5 * hash(k + 132))
            };
            let l = 0.21 + 0.28 * hash(k + 472) + 0.56 * u;
            paint(p, radius, if head { l * 1.28 } else { l }, false, false);
            if j % 2 == 0 && head {
                paint(
                    p + vec2((hash(j * 41 + k) - 0.5) * 6.4, 0.),
                    1.14,
                    l,
                    false,
                    false,
                );
            }
        }
    }
    // Sixteen branching, wind-swept fronds, not a disc of leaf pixels.
    for k in 0..16 {
        let root = vec2(125. + (hash(71 * k + 313) - 0.5) * 24., 236.);
        let end = vec2(8. + 240. * hash(k + 97), 16. + 171. * hash(k + 4));
        let bow = vec2((hash(712 + k) - 0.5) * 42., -47. * hash(k + 179));
        let at = |u: f32| root.lerp(end, u) + bow * (u * PI).sin();
        for j in 0..225 {
            let u = j as f32 / 225.;
            paint(at(u), 2.1 - 1.6 * u, 0.38 + 0.09 * u, true, true);
        }
        for j in 0..14 {
            let seed = k * 37 + j;
            let t = 0.23 + j as f32 * 0.052;
            let start = at(t);
            let turn = (at(t + 0.013) - start).normalize_or_zero();
            let side = if j % 2 == 0 { 1. } else { -1. };
            let d = turn * (9. + 23. * hash(seed + 426))
                + turn.perp() * side * (10. + 25. * hash(673 + seed));
            let l = 0.48 + 0.35 * hash(seed + 587) + 0.21 * t;
            for m in 0..39 {
                let u = m as f32 / 39.;
                let p = start + d * u;
                paint(p, 1.15, 0.66 * l, true, true);
                if m % 4 != 0 {
                    continue;
                }
                let axis = d.normalize_or_zero();
                let tip = axis * (7. + 10. * hash(2298 + seed + m))
                    + axis.perp() * if m % 8 == 0 { 8. } else { -8. };
                let tone = l * (0.72 + hash(m + 97 * seed) * 0.52);
                for n in 0..21 {
                    let v = n as f32 / 21.;
                    let r = 3.13 * (PI * v).sin();
                    paint(p + tip * v, r, tone * (1. - 0.18 * v), false, true);
                }
            }
        }
    }
    let texture = Texture2D::from_rgba8(512, 256, &pixels);
    super::mipmap(&texture, false);
    texture
}
pub(super) fn leaves(b: &mut Builder, p: Vec3, w: Vec3, h: Vec3, c: Color, canopy: bool) {
    b.card([p - w - h, p - w + h, p + w + h, p + w - h], c);
    let n = b.vertices.len();
    for v in &mut b.vertices[n - 4..] {
        v.uv.x = v.uv.x * 0.5 + if canopy { 0.5 } else { 0. };
    }
}
fn cedar(
    timber: &mut Builder,
    leaf: &mut Builder,
    x: f32,
    y: f32,
    z: f32,
    h: f32,
    k: u32,
    low: bool,
) {
    let wood = Color::new(0.64, 0.54, 0.41, 1.);
    let branch = |b: &mut Builder, a: Vec3, d: Vec3, r: f32, q: f32| {
        let n = (d - a).normalize();
        let u = n.cross(Vec3::Z).normalize();
        let v = n.cross(u);
        let dir = |i: u32| {
            let t = i as f32 * TAU / 5.;
            u * t.cos() + v * t.sin()
        };
        for i in 0..5 {
            let (s, t) = (dir(i), dir(i + 1));
            b.poly(&[a + s * r, a + t * r, d + t * q, d + s * q], wood);
        }
    };
    let base = vec3(x, y, z);
    let trunk =
        |t: f32| base + h * vec3((k as f32 + t * 4.).sin() * 0.056 + t * 0.16, t, t * 0.045);
    for i in 0..4 {
        let t = i as f32 / 4.;
        let radius = |v: f32| h * (0.047 - 0.041 * v);
        branch(
            timber,
            trunk(t),
            trunk(t + 0.25),
            radius(t),
            radius(t + 0.25),
        );
    }
    let count = if low { 5 } else { 9 };
    for j in 0..count {
        let t = 0.51 + 0.42 * j as f32 / count as f32;
        let a = k as f32 * 0.83 + j as f32 * 2.40;
        let v = vec3(a.cos(), 0., a.sin());
        let span = h * (0.07 + 0.43 * (1. - t)) * (0.78 + 0.48 * hash(k + j + 83));
        let root = trunk(t);
        let elbow = root + v * span * 0.42 + Vec3::Y * h * 0.018;
        let end = root + v * span + Vec3::Y * h * 0.092;
        branch(timber, root, elbow, h * 0.020, h * 0.013);
        branch(timber, elbow, end, h * 0.013, h * 0.006);
        let c = shade(
            if k % 3 == 2 {
                Color::new(0.57, 0.65, 0.38, 1.)
            } else {
                Color::new(0.42, 0.57, 0.39, 1.)
            },
            0.98 + t * 0.35,
        );
        for i in 0..if low { 4 } else { 5 } {
            let turn = i as f32 * 1.618 + k as f32;
            let u = vec3(turn.cos(), 0., turn.sin());
            let p = end.lerp(elbow, hash(k + j * 83 + i) * 0.8) + u * h * 0.063;
            let w = (0.144 + 0.097 * hash(j + i * 71 + k)) * h;
            leaves(
                leaf,
                p,
                u * w,
                vec3(-u.z * 0.43, 0.53 + 0.25 * hash(i + k + 96), u.x * 0.48) * w,
                shade(c, 0.88 + i as f32 * 0.074),
                true,
            );
        }
    }
}
fn grove(timber: &mut Builder, leaf: &mut Builder, low: bool) {
    for (i, (x, y, z, h)) in [
        (911., -4., 126., 127.),
        (936., -4., 92., 106.),
        (931., -4., 216., 113.),
        (980., 28., 0., 95.),
        (998., 6., -3., 71.),
        (1225., 24., 0., 94.),
        (1263., 17., -1., 104.),
        (1294., 25., -7., 98.),
        (1161., 85., -44., 73.),
        (1047., 69., -25., 51.),
        (902., 0., 52., 64.),
    ]
    .into_iter()
    .enumerate()
    {
        if low && i >= 8 {
            break;
        }
        cedar(timber, leaf, x, y, z, h, 137 + i as u32 * 11, low);
    }
}
fn ivy(leaf: &mut Builder, low: bool) {
    // Swags growing from the wet courses break the circular outline.
    for k in 0..if low { 18 } else { 29 } {
        let a = 0.15 + hash(k + 531) * 2.8;
        let p = vec3(X + 53. * a.cos(), 63. + 53. * a.sin(), 18.3);
        let length = 1 + (hash(k + 129) * 4.) as u32;
        let c = shade(Color::new(0.45, 0.60, 0.20, 1.), 0.72 + 0.38 * hash(k + 18));
        for j in 0..length {
            let centre = p + vec3((j as f32 * 0.79).sin() * 1.5, -(j as f32) * 5., 0.);
            let w = (5.6 - j as f32 * 0.91) * (0.81 + hash(k + 136) * 0.45);
            leaves(
                leaf,
                centre,
                vec3(w, 0., 0.4),
                Vec3::Y * 5.6,
                shade(c, 1. - j as f32 * 0.1),
                true,
            );
        }
    }
}
fn meadow(b: &mut Builder, leaf: &mut Builder, low: bool) {
    // Keep knee-high clumps to the forest edge. The grazed middle has much
    // shorter stalks so warning marks and the feet of moving actors stay visible.
    for k in 0..if low { 130 } else { 287 } {
        let x = 968. + 325. * hash(k * 93 + 9);
        let z = 29. + 272. * hash(k * 93 + 72);
        let verge = (x - track(z)).abs();
        if verge < 25. {
            continue;
        }
        let lush = x < 991. || z < 51. || x > 1230. || z > 258.;
        if !lush && x > 1009. && x < 1206. && z < 239. {
            continue;
        }
        let h = if lush {
            9. + hash(k + 90) * 11.
        } else {
            1.1 + hash(k + 92) * 0.83
        };
        let c = if hash(k + 673) > 0.78 {
            Color::new(0.77, 0.71, 0.34, 1.)
        } else {
            Color::new(0.51, 0.65, 0.26, 1.)
        };
        let count = if lush { 4 } else { 2 };
        for j in 0..count {
            let t = hash(k + j * 37) * TAU;
            let u = vec3(t.cos(), 0., t.sin());
            let p = vec3(x, 0.45 * h, z) + u * hash(k + j * 36 + 55) * 11.;
            leaves(
                leaf,
                p,
                u * h * 0.99,
                Vec3::Y * h * 0.57,
                shade(c, 0.83 + hash(k + j + 183) * 0.28),
                false,
            );
        }
        if lush && k % 3 == 0 {
            for i in 0..5 {
                let q = vec3(
                    x + hash(k + 283 * i) * 11.,
                    h * (0.51 + hash(i * 100 + k) * 0.32),
                    z + hash(i + k + 188) * 12.,
                );
                let tip = Vec3::Y * (0.42 + hash(i + k * 29) * 0.63);
                let petal = vec3(0.59, 0., 0.41);
                b.poly(
                    &[q - tip, q - petal, q + tip, q + petal],
                    if k % 2 == 0 {
                        Color::new(0.78, 0.60, 0.85, 1.)
                    } else {
                        BONE
                    },
                );
            }
        }
    }
}
fn pilgrim_path(stone: &mut Builder, rock: &mut Builder, low: bool) {
    let at = |z: f32, j: f32| {
        vec3(
            track(z) + j * (22. + (z * 0.031).cos() * 6. + hash(z as u32) * 4.),
            0.31,
            z,
        )
    };
    let n = if low { 34 } else { 56 };
    for i in 0..n {
        let z = |j: u32| 26. + 635. * j as f32 / n as f32;
        if z(i) < 276. {
            continue;
        }
        for s in [-1., 1.] {
            stone.poly(
                &[at(z(i), 0.), at(z(i + 1), 0.), at(z(i + 1), s), at(z(i), s)],
                Color::new(0.80, 0.80, 0.62, 0.81),
            );
            let l = stone.vertices.len();
            for v in &mut stone.vertices[l - 2..] {
                v.color[3] = 0;
            }
        }
    }
    for k in 0..if low { 47 } else { 85 } {
        let z = 33. + k as f32 * if low { 12.8 } else { 7.24 };
        if z < 281. || (z > 272. && hash(k + 1521) > 0.43) {
            continue;
        }
        for side in [-1., 1.] {
            let width = 6. + hash(k + 157) * 5.;
            let p = vec3(track(z) + width * side, 0.55 + hash(k + 291) * 0.11, z);
            let u = vec3(width - 0.4, 0., hash(k + 73) * 3. - 1.4);
            let v = vec3(-0.65, 0., if low { 4.6 } else { 3.1 });
            let col = shade(
                Color::new(0.83, 0.96, 0.94, 1.),
                0.84 + hash(k + 517) * 0.25,
            );
            rock.poly(
                &[
                    p - u - v,
                    p - u + v,
                    p + u * 0.79 + v,
                    p + u + v * 0.44,
                    p + u - v,
                ],
                col,
            );
        }
    }
}
pub(super) fn dress(
    stone: &mut Builder,
    brick: &mut Builder,
    rock: &mut Builder,
    timber: &mut Builder,
    b: &mut Builder,
    leaf: &mut Builder,
    low: bool,
) {
    // Separate batches let the existing frustum culler skip these short
    // sightline features when the viewer turns back toward Jade Pass.
    for item in [&mut *stone, &mut *brick, &mut *rock, &mut *timber, &mut *b] {
        item.flush();
    }
    let old = (brick.tiling, rock.tiling);
    brick.tiling = 52.;
    rock.tiling = 78.;
    cliff(rock, b, low);
    seal(brick, rock, b, low);
    grove(timber, leaf, low);
    meadow(b, leaf, low);
    ivy(leaf, low);
    // Mottled crowns rooted into the broken skyline, with much
    // smaller silhouettes than the foreground cedars.
    for (x, y, z) in [
        (896., 139., -65.),
        (1005., 156., -80.),
        (1280., 167., -63.),
        (1229., 149., -55.),
        (1082., 141., -99.),
        (1153., 163., -131.),
    ] {
        for i in 0..if low { 7 } else { 12 } {
            let k = x as u32 + i * 719;
            let angle = hash(k + 5) * TAU;
            let radius = 4. + hash(k + 247) * 19.;
            let mid = vec3(
                x - 12. + angle.cos() * radius,
                y - 0.17 * radius + hash(k + 4) * 9.,
                z - 18. + angle.sin() * radius * 0.61,
            );
            let a = vec3(angle.cos(), 0., angle.sin());
            let crown = shade(Color::new(0.44, 0.56, 0.39, 1.), 0.78 + hash(k) * 0.47);
            let size = 7. + 10. * hash(k + 481);
            for axis in [a, vec3(-a.z, 0., a.x)] {
                leaves(leaf, mid, axis * size, Vec3::Y * (size * 0.83), crown, true);
            }
        }
    }
    storm::shelves(rock, timber, leaf, low);
    storm::terrace(stone, rock, low);
    pilgrim_path(stone, rock, low);
    (brick.tiling, rock.tiling) = old;
    for item in [stone, brick, rock, timber, b] {
        item.flush();
    }
}
pub(super) fn foliage() -> Builder {
    Builder::textured(herbarium(), 1.)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Point, walkable};
    #[test]
    fn cascades_descend_to_the_foot_of_the_scarp() {
        for low in [true, false] {
            let mut b = Builder::new();
            cataract(&mut b, 1044., 95., 18., 700, low);
            let mut count = 0;
            for piece in b.finish() {
                for quad in piece.vertices.chunks_exact(4) {
                    for v in quad {
                        assert!(v.position.is_finite() && v.uv.is_finite());
                        assert!(v.color[3] < 112, "spray must not shadow stone");
                    }
                    if quad[0].normal.w == -22. {
                        assert!(quad[0].position.y > quad[1].position.y);
                        assert!(quad[0].uv.y < quad[1].uv.y);
                        assert!(quad[1].position.z < 28.);
                        if quad[0].uv.x == -1. && quad[0].uv.y == 0. {
                            count += 1;
                        }
                    }
                }
            }
            assert_eq!(count, if low { 3 } else { 5 });
        }
    }
    #[test]
    fn shrines_keep_the_meadow_open() {
        for low in [true, false] {
            let [mut stone, mut brick, mut rock, mut timber, mut b, mut leaf] =
                std::array::from_fn(|_| Builder::new());
            dress(
                &mut stone,
                &mut brick,
                &mut rock,
                &mut timber,
                &mut b,
                &mut leaf,
                low,
            );
            let mut triangles = 0usize;
            for (label, builder) in [
                ("path", stone),
                ("brick", brick),
                ("crag", rock),
                ("trunk", timber),
                ("detail", b),
                ("leaf", leaf),
            ] {
                for m in builder.finish() {
                    triangles += m.indices.len() / 3;
                    for v in m.vertices {
                        let p = v.position;
                        assert!(p.is_finite() && v.normal.is_finite());
                        if walkable(Point::new(p.x, p.z)) && label != "leaf" && label != "detail" {
                            assert!(
                                p.y < 1.0 || (label == "trunk" && p.y > 45.),
                                "solid {label} inside meadow: {p:?}"
                            );
                        }
                    }
                }
            }
            eprintln!("Springhead low={low}: {triangles} triangles");
            assert!(triangles < if low { 7500 } else { 13000 });
        }
    }
}
