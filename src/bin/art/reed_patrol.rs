//! Reed Road between the old weighhouse, Silverpass Lookout, and the closed
//! eastern customs. The approach and fighting lanes remain open ground.
use super::{Builder, hash, highland, ridges::field, shade};
use macroquad::prelude::*;
mod lookout;
mod quarter;
mod sluice;
mod weighhouse;
use std::f32::consts::PI;

pub const REED_CLEARANCE: [(f32, f32, f32, f32, f32); 6] = [
    (1812., 557., 1960., 833., 199.),
    (1832., 319., 1990., 558., 130.),
    (1832., 832., 1990., 1071., 130.),
    (1737., 783., 1814., 885., 115.),
    (1801., 883., 1879., 979., 158.),
    weighhouse::CLEARANCE,
];

const LIME: Color = Color::new(0.80, 0.78, 0.69, 1.);
const IRON: Color = Color::new(0.20, 0.23, 0.23, 1.);
const RED: Color = Color::new(0.76, 0.32, 0.16, 1.);
const GOLD: Color = Color::new(0.74, 0.56, 0.31, 1.);
const INK: Color = Color::new(0.125, 0.095, 0.073, 1.);
const BEAM: Color = Color::new(0.72, 0.56, 0.39, 1.);
const SLATE: Color = Color::new(0.55, 0.64, 0.65, 1.);
const Z: f32 = 695.;

// A tiled hip with an upswept drip edge, dark timber fascia and ridge caps.
// One shared strip profile scales down to both of the spur towers.
fn hip(tile: &mut Builder, wood: &mut Builder, base: Vec3, half: f32, rise: f32, low: bool) {
    let depth = half * 0.52;
    let corner = |i: usize| {
        vec3(
            [-depth, depth, depth, -depth][i % 4],
            0.,
            [-half, -half, half, half][i % 4],
        )
    };
    let n = if low { 6 } else { 12 };
    for face in 0..4 {
        let at = |u: f32, t: f32| {
            let p = corner(face).lerp(corner(face + 1), u);
            let e = (2. * u - 1.).powi(4) * (1. - t).powi(2);
            let lift = rise * (t.powf(1.65) + 0.31 * e);
            base + vec3(p.x * (1. - t), lift, p.z * (1. - 0.56 * t))
        };
        for j in 0..n {
            let a = j as f32 / n as f32;
            let b = (j + 1) as f32 / n as f32;
            for m in 0..3 {
                let t = m as f32 / 3.;
                let u = (m + 1) as f32 / 3.;
                let p = [at(a, t), at(b, t), at(b, u), at(a, u)];
                let hue = shade(SLATE, 0.88 + 0.13 * hash(j + face as u32));
                let end = if m == 2 && face % 2 == 0 { 3 } else { 4 };
                tile.poly(&p[..end], hue);
            }
            let l = at(a, 0.);
            let r = at(b, 0.);
            let lip = Vec3::Y * 3.6;
            wood.poly(&[l, r, r - lip, l - lip], BEAM);
            let curb = Vec3::Y * 1.1;
            tile.poly(&[l + curb, r + curb, r, l], LIME);
        }
        for j in 0..5 {
            let a = at(0., j as f32 / 5.);
            let b = at(0., (j + 1) as f32 / 5.);
            let dir = (b - a).cross(Vec3::Y).normalize() * 1.6;
            tile.poly(
                &[a - dir, b - dir, b + Vec3::Y * 2.6, a + Vec3::Y * 2.6],
                LIME,
            );
            tile.poly(
                &[a + dir, b + dir, b + Vec3::Y * 2.6, a + Vec3::Y * 2.6],
                SLATE,
            );
        }
    }
    tile.block(
        base + Vec3::Y * (rise + 1.4),
        vec3(4., 3.8, half * 1.09),
        LIME,
    );
    for s in [-1., 1.] {
        tile.block(
            base + vec3(0., rise + 4.5, s * half * 0.53),
            vec3(4., 8., 4.),
            LIME,
        );
    }
}

// Deep shutter recesses under the projecting lintel. Even at the
// patrol entry the open bays break the silhouette against the mountain.
fn gallery(
    wood: &mut Builder,
    plain: &mut Builder,
    base: Vec3,
    half: f32,
    h: f32,
    bays: i32,
    low: bool,
) {
    let depth = half * 0.48;
    wood.block(
        base + Vec3::Y * h * 0.5,
        vec3(depth * 1.56, h, half * 1.95),
        INK,
    );
    for (y, w, t) in [(0., 5., 1.1), (h - 4., 5., 1.08), (h, 3., 1.21)] {
        wood.block(
            base + Vec3::Y * y,
            vec3(depth * 2.1 * t, w, 2. * half * t),
            BEAM,
        );
    }
    for j in 0..=bays {
        let z = half * (2. * j as f32 / bays as f32 - 1.);
        let p = base + vec3(-depth, 0., z);
        wood.block(p + Vec3::Y * h * 0.5, vec3(4.3, h, 4.2), RED);
        wood.block(p + Vec3::Y * (h - 8.), vec3(9., 5., 10.), RED);
        if !low {
            plain.block(p + Vec3::Y * (h - 11.), vec3(4.8, 1.7, 6.), GOLD);
            if j < bays {
                let bay = 2. * half / bays as f32;
                let shutter = p + vec3(1., h * 0.23, bay * 0.5);
                wood.block(shutter, vec3(3., h * 0.38, bay - 4.), RED);
                for k in 1..5 {
                    let bar = p + vec3(2., h * 0.6, k as f32 * bay / 5.);
                    wood.block(bar, vec3(1.3, h * 0.6, 1.2), BEAM);
                }
            }
        }
    }
    wood.block(
        base + vec3(-depth - 1., h * 0.4, 0.),
        vec3(3., 2.4, 2. * half + 6.),
        RED,
    );
}

fn pass(
    stone: &mut Builder,
    tile: &mut Builder,
    wood: &mut Builder,
    plain: &mut Builder,
    low: bool,
) {
    let (stone_scale, tile_scale) = (stone.tiling, tile.tiling);
    stone.tiling = 30.;
    tile.tiling = 39.;
    let front = 1839.0;
    let door = |y: f32, z: f32| vec3(front, y, Z + z);
    // A shadowed, closed door is not an exit. The arched voussoirs follow
    // a recessed timber leaf rather than being painted on a flat wall.
    wood.block(door(30., 0.) + Vec3::X * 7., vec3(5., 64., 57.), INK);
    for j in -5..=5 {
        wood.block(
            door(28., j as f32 * 4.6) + Vec3::X * 4.,
            vec3(1.8, 59., 4.36),
            shade(RED, 0.54),
        );
    }
    for y in [9., 26., 41.] {
        wood.block(door(y, 0.) + Vec3::X * 2.8, vec3(1.6, 2.7, 49.), BEAM);
    }
    let arc = |t: f32, r: f32| door(27. + r * t.sin(), r * t.cos());
    let n = if low { 12 } else { 22 };
    for j in 0..n {
        let a = j as f32 * PI / n as f32;
        let b = (j + 1) as f32 * PI / n as f32;
        let (u, v) = (arc(a, 25.), arc(b, 25.));
        let h = |p: Vec3| vec3(front, 74., p.z);
        stone.poly(&[u, v, h(v), h(u)], LIME);
        let e = Vec3::X * 2.5;
        let d = arc(a, 31.);
        let c = arc(b, 31.);
        stone.poly(
            &[u - e, v - e, c - e, d - e],
            shade(LIME, 0.70 + 0.25 * hash(j)),
        );
        stone.poly(&[u - e, v - e, v + Vec3::X * 5., u + Vec3::X * 5.], IRON);
        stone.poly(&[d - e, c - e, c, d], LIME);
    }
    for s in [-1., 1.] {
        stone.block(
            door(35., s * 64.) + Vec3::X * 39.,
            vec3(78., 78., 78.),
            LIME,
        );
        stone.block(door(13., s * 28.), vec3(5., 28., 6.), LIME);
        stone.block(
            door(4., s * 64.) - Vec3::X * 1.4,
            vec3(5., 10., 78.),
            shade(LIME, 0.69),
        );
        // The descending rampart meets the mountain apron on one
        // continuous battered revetment. Each run shares its end profile
        // with the next; the buried toe continues below the ridge grid.
        let sections = [
            (26., 1818., 1832., 5.),
            (95., 1818., 1832., 9.),
            (123., 1834., 1856., 16.),
            (205., 1834., 1856., 21.),
            (250., 1834., 1852., 17.),
            (264., 1834., 1843., 14.),
            (336., 1834., 1843., 14.),
            (369., 1834., 1851., 9.),
        ];
        for pair in sections.windows(2) {
            let section = |(d, foot, lip, h)| {
                [
                    vec3(foot, -5., Z + s * d),
                    vec3(lip, h - 3., Z + s * d),
                    vec3(lip - 1., h, Z + s * d),
                    vec3(1917., h, Z + s * d),
                ]
            };
            let (a, b) = (section(pair[0]), section(pair[1]));
            for (i, tint) in [0.53, 0.83, 0.72].into_iter().enumerate() {
                stone.poly(&[a[i], a[i + 1], b[i + 1], b[i]], shade(LIME, tint));
            }
        }
        // Receding guard walls, vaulted shoulder towers and pennants.
        let guard = vec3(1886., 0., Z + 298. * s);
        stone.block(guard + Vec3::Y * 31., vec3(66., 68., 73.), LIME);
        stone.block(guard + Vec3::Y * 65., vec3(72., 6., 78.), LIME);
        gallery(wood, plain, guard + Vec3::Y * 68., 39., 24., 4, low);
        hip(tile, wood, guard + Vec3::Y * 92., 55., 18., low);
        for i in 0..2 {
            let (offset, w) = if i == 0 { (177., 179.) } else { (353., 38.) };
            let at = vec3(1897., 0., Z + s * offset);
            stone.block(at + Vec3::Y * 20., vec3(46., 48., w), shade(LIME, 0.92));
            stone.block(at + Vec3::Y * 44., vec3(49., 3., w + 1.), LIME);
            let merlons = if i == 0 { 10 } else { 2 };
            for j in 0..merlons {
                let z = (j as f32 + 0.5) * w / merlons as f32 - w * 0.5;
                stone.block(at + vec3(-20., 49., z), vec3(8., 7., 10.), LIME);
            }
        }
        // Projecting stone buttresses and narrow, downward-facing arrow
        // lights along the wall. The banners hang below the eaves.
        for z in [37., 92.] {
            let at = door(33., s * z) - Vec3::X * 3.;
            stone.block(at, vec3(7., 67., 10.), shade(LIME, 0.84));
            for y in [11., 59., 64.] {
                stone.block(door(y, s * z) - Vec3::X * 4., vec3(7., 2.3, 13.), LIME);
            }
        }
        for z in [49., 80.] {
            for y in [22., 46.] {
                let slit = door(y, s * z) - Vec3::X;
                plain.block(slit, vec3(2.4, 9., 2.5), INK);
                stone.block(slit + Vec3::Y * 5., vec3(4., 1.7, 5.), LIME);
            }
        }
        for j in 0..6 {
            let q = door(39., s * (118. + 25. * j as f32)) + Vec3::X * 32.;
            stone.block(q - Vec3::Y * 20., vec3(8., 40., 7.), shade(LIME, 0.77));
            plain.block(q + vec3(2., -8., s * 11.), vec3(3., 8., 2.8), INK);
        }
        let pole = door(66., s * 64.) - Vec3::X * 7.;
        wood.block(pole, vec3(2., 2., 25.), BEAM);
        let edge = |f: f32, side: f32| {
            pole + vec3(
                -3.6 * (f * PI).sin() - 1.7 * (f * PI * 2.).sin(),
                -f * 49. - 2.6 * side.abs() * f.powi(6),
                side * 10. + 2.4 * (f * PI).sin(),
            )
        };
        for k in 0..12 {
            let t = k as f32 / 12.;
            let u = t + 1. / 12.;
            for l in [-1., 0.] {
                let quad = [edge(t, l), edge(u, l), edge(u, l + 1.), edge(t, l + 1.)];
                let tint = if k == 9 || k == 11 {
                    GOLD
                } else {
                    Color::new(0.45, 0.082, 0.051, 1.)
                };
                let pleat = 0.81 + 0.16 * (t * PI * 2.7).cos();
                plain.poly_marked(
                    &quad,
                    shade(tint, pleat * if l < 0. { 0.87 } else { 1. }),
                    -5.,
                );
                if !low {
                    let outer = 2. * l + 1.;
                    let piping = |v, u| edge(v, u) - Vec3::X * 0.36;
                    plain.poly(
                        &[
                            piping(t, outer),
                            piping(u, outer),
                            piping(u, outer * 0.91),
                            piping(t, outer * 0.91),
                        ],
                        shade(GOLD, 0.78),
                    );
                }
            }
        }
        let seal = |f, u| edge(f, u) - Vec3::X * 1.2;
        plain.poly(
            &[
                seal(0.18, 0.),
                seal(0.35, -0.55),
                seal(0.52, 0.),
                seal(0.35, 0.55),
            ],
            GOLD,
        );
        let inner = |t, v| seal(t, v) - Vec3::X * 1.2;
        plain.poly(
            &[
                inner(0.26, 0.),
                inner(0.35, -0.26),
                inner(0.44, 0.),
                inner(0.35, 0.26),
            ],
            INK,
        );
    }
    let base = vec3(1878., 74., Z);
    stone.block(base, vec3(84., 5., 211.), LIME);
    stone.block(base - Vec3::Y * 6., vec3(81., 3., 209.), shade(LIME, 0.73));
    wood.block(door(61., 0.) - Vec3::X * 1.8, vec3(4., 12., 38.), BEAM);
    plain.block(door(61., 0.) - Vec3::X * 4., vec3(1., 9., 34.), IRON);
    gallery(wood, plain, base + Vec3::Y * 4., 86., 36., 8, low);
    hip(tile, wood, base + Vec3::Y * 40., 119., 23., low);
    gallery(wood, plain, base + Vec3::Y * 51., 53., 22., 5, low);
    hip(tile, wood, base + Vec3::Y * 73., 80., 22., low);
    stone.tiling = stone_scale;
    tile.tiling = tile_scale;
}

// The western end is still maintained; east of the hub the stone breaks
// back into the original earth ribbon. Broken joints reveal that ribbon.
// Keep even the kerbs below the boots and warning geometry on both tiers.
fn causeway(pave: &mut Builder, stone: &mut Builder, low: bool) {
    let z_at = |x: f32| 695. - (x - 960.) * 0.013 + 0.6 * (x * 0.031).sin();
    let original = stone.tiling;
    stone.tiling = 84.;
    let mut seed = 732;
    for lane in -4_i32..=4 {
        let mut x = 975. + hash(seed) * 6.;
        let fringe = lane.abs() == 4;
        let center = lane as f32 * 10.3;
        while x < 1336. {
            seed += 103;
            let length = if fringe { 9. } else { 12. } + hash(seed) * 11.;
            let next = x + length;
            let wear = ((x - 1145.) / 176.).clamp(0., 1.);
            let rut = if lane.abs() == 2 { 0.34 } else { 0. };
            let lost = field(x / 35., center / 26. + 2.4);
            let erosion = wear * 0.59 + rut + 0.41 * lost + if fringe { 0.14 } else { 0. };
            if hash(seed + 14) < (erosion - 0.36) * 1.34 {
                x = next;
                continue;
            }
            let gap = 0.15 + 0.81 * erosion;
            let y = 0.78 + 0.12 * hash(seed + 3) - rut * 0.19;
            let corner = |x: f32, d: f32| vec3(x, y, z_at(x) + center + d);
            let h = 5.15 - gap * 0.43;
            let l = x + gap;
            let r = next - gap;
            let cut = 0.32 + 2.57 * hash(seed + 6);
            let p = [
                corner(l + cut, -h),
                corner(l, -h + cut),
                corner(l, h),
                corner(r - cut, h),
                corner(r, h - cut),
                corner(r, -h),
            ];
            let shade_factor = (0.97 + 0.18 * hash(seed + 7) - rut * 0.36) * (1. - 0.23 * lost);
            let c = shade(
                if fringe {
                    SLATE
                } else {
                    Color::new(0.78, 0.79, 0.79, 1.)
                },
                shade_factor,
            );
            stone.poly(&p, c);
            let n = stone.vertices.len();
            for v in &mut stone.vertices[n - 6..] {
                let q = v.position;
                let dirt = field(q.x / 23., q.z / 20.);
                v.color = shade(c, 0.82 + 0.28 * dirt).into();
            }
            for i in 0..6 {
                // Low omits just the two tiny chamfer skirts.
                if low && (i == 0 || i == 3) {
                    continue;
                }
                let a = p[i];
                let b = p[(i + 1) % 6];
                let sink = Vec3::Y * 0.92;
                stone.poly(&[a, b, b - sink, a - sink], shade(c, 0.54));
            }
            if !low && hash(seed + 9) > 0.6 {
                let a = p[1].lerp(p[2], 0.48);
                let tip = a + vec3(length * 0.44, 0.03, -1.7);
                let c = shade(c, 0.43);
                pave.poly(&[a + Vec3::Y * 0.06, a + vec3(0., 0.06, 0.66), tip], c);
            }
            x = next;
        }
    }
    stone.tiling = original;
    // Continuation towards a barred customs gate, on the same rising terrain.
    super::street::ribbon(
        pave,
        &[(1715., 696., 33.), (1760., 696., 31.), (1839., Z, 35.)],
        0.41,
        LIME,
        true,
    );
}

fn verge(grass: &mut Builder, low: bool) {
    // Wild hedges at the base of the wall. All sprays remain behind
    // the eastern rim and use the existing shared leaf atlas.
    for k in 0..if low { 107 } else { 190 } {
        let s = if k % 2 == 0 { 1. } else { -1. };
        let reach = 51. + 297. * hash(k + 711);
        let x = if reach < 96. { 1824. } else { 1845. };
        let z = Z + s * reach;
        let h = (7. + 22. * field(x / 28., z / 37.)) * (0.61 + 0.74 * hash(k + 112));
        // A tilted card reaches 1.35 times its height sideways. Clip the
        // profile before generating it instead of hiding it in the door.
        let rim = if reach < 96. { 137. } else { 375. };
        let h = h.min((rim - reach).min(reach - 26.) / 1.35);
        let h = if (88. ..266.).contains(&reach) {
            h * 0.29
        } else {
            h
        };
        let p = vec3(x + 6. * hash(k), 0.44 * h, z);
        let tone = Color::new(0.36, 0.45, 0.25, 1.);
        for j in 0..3 {
            let right = vec3(0.21 * hash(k + j), 0., 0.85);
            let upward = vec3(0.05, 0.64, hash(k + 17 + j) - 0.5);
            highland::leaves(
                grass,
                p,
                right * h,
                upward * h,
                shade(tone, 0.72 + hash(k + j) * 0.6),
                true,
            );
        }
    }
    // Flattened sedges mapping the former drainage ditches without adding
    // a camera blocker. Gaps align with the quay and Springhead turn-offs.
    let clusters = if low { 88 } else { 163 };
    for j in 0..clusters {
        let s = if j % 2 == 0 { -1. } else { 1. };
        let k = j * 61 + 287;
        let x = 982. + hash(k) * 365.;
        if (s < 0. && (1024. ..1084.).contains(&x)) || (s > 0. && (1149. ..1217.).contains(&x)) {
            continue;
        }
        let z = 692. + s * (45. + hash(k + 8) * 19.) + 4. * (x * 0.046).sin();
        let healthy = field(x / 48., z / 32.);
        for q in 0..if low { 3 } else { 6 } {
            let seed = k + q * 107;
            let p = vec3(x + hash(seed + 17) * 9., -0.08, z + hash(seed + 44) * 5.);
            let size = 0.73 + 0.60 * hash(seed + 63);
            let tilt = vec3(0.51, 0.96, 0.23) * size;
            let w = vec3(hash(seed + 5) - 0.5, 0., 0.85) * size * 4.2;
            let c = Color::new(
                0.46 + healthy * 0.36,
                0.53 + healthy * 0.19,
                0.28 + healthy * 0.16,
                1.,
            );
            highland::leaves(grass, p + tilt, w, tilt, c, false);
        }
    }
}

pub(super) fn dress(
    pave: &mut Builder,
    stone: &mut Builder,
    tile: &mut Builder,
    wood: &mut Builder,
    plain: &mut Builder,
    grass: &mut Builder,
    low: bool,
) {
    customs(pave, stone, tile, wood, plain, grass, low);
    lookout::build(pave, stone, tile, wood, plain, grass, low);
    weighhouse::build(pave, stone, tile, wood, low);
}

fn customs(
    pave: &mut Builder,
    stone: &mut Builder,
    tile: &mut Builder,
    wood: &mut Builder,
    plain: &mut Builder,
    grass: &mut Builder,
    low: bool,
) {
    pass(stone, tile, wood, plain, low);
    quarter::build(stone, tile, wood, plain, low);
    causeway(pave, stone, low);
    verge(grass, low);
    sluice::cut(pave, stone, plain, grass, low);
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Point, REED_ENTRY, RaiderRole, WIDTH, walkable};

    #[test]
    fn pass_does_not_encroach_on_the_patrol() {
        for low in [true, false] {
            let [
                mut floor,
                mut stone,
                mut roof,
                mut wood,
                mut silk,
                mut foliage,
            ] = std::array::from_fn(|_| Builder::new());
            customs(
                &mut floor,
                &mut stone,
                &mut roof,
                &mut wood,
                &mut silk,
                &mut foliage,
                low,
            );
            let mut triangles = 0;
            for m in [floor, stone, roof, wood, silk, foliage]
                .into_iter()
                .flat_map(Builder::finish)
            {
                assert!(m.indices.len() < 3730);
                triangles += m.indices.len() / 3;
                for f in m.indices.chunks_exact(3) {
                    let p = [f[0], f[1], f[2]].map(|i| {
                        let v = &m.vertices[i as usize];
                        assert!(v.position.is_finite() && v.uv.is_finite() && v.normal.is_finite());
                        v.position
                    });
                    if p.iter().any(|v| v.y > 2.57) {
                        assert!(
                            p.iter().all(|v| v.x > WIDTH
                                && !walkable(Point::new(v.x, v.z))
                                && REED_CLEARANCE
                                    .iter()
                                    .any(|&(x0, z0, x1, z1, h)| (x0..=x1).contains(&v.x)
                                        && (z0..=z1).contains(&v.z)
                                        && v.y <= h)),
                            "outside gate camera bounds: {p:?}"
                        );
                    }
                    assert!(
                        (p[1] - p[0]).cross(p[2] - p[0]).length_squared() > 0.000001,
                        "degenerate {p:?}"
                    );
                }
            }
            for p in [
                REED_ENTRY,
                RaiderRole::Cutter.patrol_home(),
                RaiderRole::Lancer.patrol_home(),
                RaiderRole::Sapper.patrol_home(),
            ] {
                assert!(walkable(p));
            }
            eprintln!("Reed Road low={low}: {triangles} triangles");
            // Meter the incremental scenery separately: preserve the old
            // gate budget, and forbid any new blockers at the crossroads.
            let [
                mut pavement,
                mut clay,
                mut roof,
                mut boards,
                mut trim,
                mut leaves,
            ] = std::array::from_fn(|_| Builder::new());
            sluice::cut(&mut pavement, &mut clay, &mut trim, &mut leaves, low);
            let parcels = [pavement, clay, trim, leaves]
                .into_iter()
                .flat_map(Builder::finish)
                .collect::<Vec<_>>();
            assert!(
                parcels
                    .iter()
                    .flat_map(|m| &m.vertices)
                    .all(|v| v.position.y < 2.57 && v.position.x < WIDTH)
            );
            let mut masonry = Builder::new();
            let mut silk = Builder::new();
            quarter::build(&mut masonry, &mut roof, &mut boards, &mut silk, low);
            let addition = parcels
                .into_iter()
                .chain(
                    [masonry, roof, boards, silk]
                        .into_iter()
                        .flat_map(Builder::finish),
                )
                .map(|m| m.indices.len() / 3)
                .sum::<usize>();
            eprintln!("Trading facades and plots low={low}: {addition} triangles");
            assert!(addition < if low { 3300 } else { 6100 });
            assert!(triangles - addition < if low { 7000 } else { 13500 });
        }
    }
}
