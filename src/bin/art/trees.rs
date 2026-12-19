//! Foliage uses a single isolated pine-needle sprig, not the full glTF atlas.
//! The stem and curved branch hierarchy create volume without millions of needles.
use super::{Builder, hash, mipmap, shade, tiled};
use lantern_vale::world::{DEPTH, WIDTH};
use macroquad::prelude::*;

fn needle(alpha: &[u8], uv: (f32, f32)) -> u8 {
    // The source alpha atlas uses white outside the isolated twig island too.
    // Clip to the black island's interior before making the foliage atlas.
    let outline = [
        (0., 8.),
        (106., 8.),
        (119., 58.),
        (117., 112.),
        (106., 177.),
        (82., 211.),
        (66., 219.),
        (44., 220.),
        (20., 208.),
        (11., 169.),
        (1., 136.),
    ];
    let mut inside = false;
    for k in 0..outline.len() {
        let (a, b) = outline[k];
        let (c, d) = outline[(k + 1) % outline.len()];
        if (b > uv.1) != (d > uv.1) && uv.0 < (c - a) * (uv.1 - b) / (d - b) + a {
            inside = !inside;
        }
    }
    if !inside { 0 } else { alpha[0] }
}

fn twigs(low: bool) -> Texture2D {
    let colour = Image::from_file_with_format(
        include_bytes!("../../../assets/pine-twig.jpg"),
        Some(ImageFormat::Jpeg),
    )
    .expect("pine color");
    let mask = Image::from_file_with_format(
        include_bytes!("../../../assets/pine-alpha.jpg"),
        Some(ImageFormat::Jpeg),
    )
    .expect("pine mask");
    let (w, h) = (if low { 96 } else { 192 }, if low { 176 } else { 352 });
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for j in 0..h {
        for i in 0..w {
            let u = 4. + 109. * i as f32 / (w - 1) as f32;
            let v = 16. + 201. * j as f32 / (h - 1) as f32;
            let sx = (u / 490. * colour.width as f32) as usize;
            let sy = (v / 490. * colour.height as f32) as usize;
            let at = (sy * colour.width as usize + sx) * 4;
            let c = &colour.bytes[at..at + 4];
            out.extend([c[0], c[1], c[2], needle(&mask.bytes[at..at + 4], (u, v))]);
        }
    }
    let tex = Texture2D::from_rgba8(w as u16, h as u16, &out);
    mipmap(&tex, false);
    tex
}

fn limb(b: &mut Builder, a: Vec3, z: Vec3, ra: f32, rz: f32, n: usize, tint: Color) {
    let v = (z - a).normalize_or_zero();
    let u = v
        .cross(if v.y.abs() > 0.91 { Vec3::X } else { Vec3::Y })
        .normalize_or_zero();
    let w = v.cross(u);
    for i in 0..n {
        let dir = |j: usize| {
            let t = j as f32 * std::f32::consts::TAU / n as f32;
            u * t.cos() + w * t.sin()
        };
        let (l, r) = (dir(i), dir(i + 1));
        b.poly(&[a + l * ra, a + r * ra, z + r * rz, z + l * rz], tint);
    }
}
fn sprig(b: &mut Builder, root: Vec3, tip: Vec3, width: f32, roll: f32, c: Color) {
    let forward = (tip - root).normalize_or_zero();
    let at = forward.cross(Vec3::Y).normalize_or_zero();
    let u = (at * roll.cos() + forward.cross(at) * roll.sin()) * width;
    // The opaque stem is around the middle of the source island. UV v=1 is at root.
    b.card(
        [
            root - u * 0.31,
            tip - u * 0.63,
            tip + u * 0.71,
            root + u * 0.31,
        ],
        c,
    );
}

fn pine(bark: &mut Builder, leaves: &mut Builder, base: Vec3, seed: u32, h: f32, low: bool) {
    let n = if low { 5 } else { 8 };
    let k = seed * 37;
    // Sheltered spires, old open-grown crowns and ridge-bent trees use
    // different growth constraints. The atlas and alpha budget stay shared.
    let mature = seed % 5 == 1 || (seed >= 200 && seed % 3 == 1);
    let ridge = !mature && seed % 4 == 2;
    let wind = vec3(0.72, 0., -0.69);
    let random = vec3((hash(k + 1) - 0.5) * 0.20, 0., (hash(k + 2) - 0.5) * 0.20);
    let lean = (random + if ridge { wind * 0.15 } else { Vec3::ZERO }) * h;
    let node = |f: f32| {
        let bowed = if mature {
            (f * 2.7).sin() * 0.06 * h * f
        } else {
            0.
        };
        base + Vec3::Y * (h * f) + lean * f.powf(1.60) + Vec3::X * bowed
    };
    let wood = if ridge {
        Color::new(0.77, 0.72, 0.67, 1.)
    } else {
        Color::new(0.82, 0.76, 0.68, 1.)
    };
    let leaf = Color::new(
        0.87 + hash(k + 18) * 0.08,
        0.96,
        0.76 + hash(k + 35) * 0.10,
        1.,
    );
    for i in 0..if low { 3 } else { 5 } {
        let count = if low { 3. } else { 5. };
        let a = i as f32 / count;
        let z = (i + 1) as f32 / count;
        let r = |f: f32| h * (0.035 * (1. - f).powf(0.78) + 0.0028);
        limb(bark, node(a), node(z), r(a), r(z), n, wood);
    }
    if !low {
        for j in 0..5 {
            let a = j as f32 * 1.2566 + hash(k + 80) * 0.9;
            let end = base + vec3(a.cos() * h * 0.12, 0.12, a.sin() * h * 0.12);
            limb(
                bark,
                node(0.042),
                end,
                h * 0.015,
                0.37,
                4,
                shade(wood, 0.83),
            );
        }
    }
    let layers = if low { 5 } else { 7 };
    let base_tier = if mature {
        0.43
    } else if ridge {
        0.32
    } else {
        0.32
    };
    for tier in 0..layers {
        let phase = tier as f32 / (layers - 1) as f32;
        let f = base_tier + phase * (0.91 - base_tier);
        let envelope = if mature {
            0.59 + 0.43 * (phase * std::f32::consts::PI).sin()
        } else {
            (1. - f).powf(0.53)
        };
        let width = h * (if mature { 0.31 } else { 0.38 } * envelope + 0.023);
        let count = if low { 3 } else { 4 + (tier + 1) % 2 };
        for ar in 0..count {
            let k = k + tier * 15 + ar * 5;
            let a =
                ar as f32 * std::f32::consts::TAU / count as f32 + f * 7.9 + hash(k + 250) * 0.52;
            let dir = vec3(a.cos(), 0., a.sin());
            let side = vec3(-dir.z, 0., dir.x);
            let root = node(f + (hash(k + 58) - 0.5) * 0.064);
            let bias = if ridge {
                0.85 + 0.26 * dir.dot(wind)
            } else {
                1.
            };
            let spread = width * bias * (0.69 + 0.47 * hash(k + 59));
            let elbow = root + dir * spread * 0.46 + Vec3::Y * (0.65 + f * 3.4);
            let rise = if mature { 0.22 } else { 0.13 };
            let tip =
                root + dir * spread + Vec3::Y * (spread * (rise + (hash(k + 67) - 0.4) * 0.29));
            if !low && tier < 5 {
                limb(bark, root, elbow, spread * 0.042, spread * 0.026, 4, wood);
                limb(bark, elbow, tip, spread * 0.026, 0.24, 4, shade(wood, 1.06));
            }
            let col = shade(leaf, 0.64 + hash(k + 156) * 0.27 + f * 0.16);
            sprig(
                leaves,
                root,
                tip,
                spread * if mature { 0.74 } else { 0.60 },
                0.70 + hash(k + 35) * 0.75,
                col,
            );
            sprig(
                leaves,
                elbow,
                tip + Vec3::Y * spread * 0.15 + side * spread * 0.26,
                spread * 0.48,
                -0.29 - 0.29 * hash(k + 45),
                shade(col, 1.1),
            );
            if !low {
                for side_sign in [-1., 1.] {
                    let branch = elbow
                        + dir * spread * 0.19
                        + side * side_sign * spread * 0.57
                        + Vec3::Y * spread * 0.26;
                    sprig(
                        leaves,
                        root.lerp(elbow, 0.77),
                        branch,
                        spread * 0.38,
                        side_sign * 0.9,
                        shade(col, 0.94),
                    );
                }
            }
        }
    }
    for side in [-1., 1.] {
        sprig(
            leaves,
            node(0.81),
            node(1.025) + vec3(side * 3., 0., 0.),
            h * 0.092,
            side * 0.80,
            leaf,
        );
    }
}

fn silverpass_sightline(x: f32, z: f32) -> bool {
    ((1619. ..=1775.).contains(&x) && (783. ..=897.).contains(&z))
        || ((1648. ..=1788.).contains(&x) && (897. ..=992.).contains(&z))
}

#[derive(Clone, Copy)]
struct Plant {
    x: f32,
    z: f32,
    seed: u32,
    height: f32,
}

fn terrain_exclusions(x: f32, z: f32) -> bool {
    (786.0..987.0).contains(&x)
            || (615.0..778.0).contains(&z)
            || super::highland::clearing(x, z)
            || super::observatory::clearing(x, z)
            || (super::waygates::clearing(x, z) || super::floodmarks::clearing(x, z) || super::cold_kiln::clearing(x, z))
            || super::vault::clearing(x, z)
            || super::works::clearing(x, z)
            // Preserve the actual walk-in shot on both presets. Previously
            // an Enhanced-only pine filled the entire Silverpass viewport.
            || silverpass_sightline(x, z)
            || lantern_vale::city::contains(lantern_vale::world::Point::new(x, z))
            || lantern_vale::vault::contains(lantern_vale::world::Point::new(x, z))
            || ((100.0..760.0).contains(&x) && (377.0..882.0).contains(&z))
            || ((1250.0..1665.0).contains(&x) && (170.0..557.0).contains(&z))
            // Keep the fixed Warden workshop chase boom out of a pine crown.
            || ((1482.0..1530.0).contains(&x) && (557.0..575.0).contains(&z))
}

fn shrine_camera_corridors(x: f32, z: f32) -> bool {
    // Broad enough to clear both trunks and crowns beside the follow camera.
    // Ridge cedars are separate meshes and still frame the horizon.
    ((248. ..=535.).contains(&x) && (508. ..=865.).contains(&z))
        || ((573. ..=772.).contains(&x) && (583. ..=822.).contains(&z))
        || ((774. ..=1092.).contains(&x) && (603. ..=787.).contains(&z))
        || silverpass_sightline(x, z)
}

const GROVES: [(f32, f32, f32, f32); 10] = [
    // West slope folds, in separate stands rather than a uniform forest.
    (154., 280., 142., 165.),
    (581., 252., 160., 112.),
    (135., 985., 129., 117.),
    (548., 1073., 198., 104.),
    // East floodplain, away from the centerline of bridges and road.
    (1080., 190., 137., 158.),
    (1118., 461., 126., 103.),
    (1160., 915., 132., 124.),
    (1457., 1041., 149., 116.),
    (1668., 550., 122., 68.),
    (1718., 201., 108., 136.),
];

fn planting(low: bool) -> Vec<Plant> {
    let mut trees = Vec::new();
    let mut add = |x, z, seed, height| trees.push(Plant { x, z, seed, height });
    // Low is a strict subset; the valley composition survives the preset
    // switch. Thin tails first, leaving room for negative space between groves.
    let n = if low { 66 } else { 136 };
    for seed in 0..n {
        let x = 25. + hash(seed * 3 + 61) * (WIDTH - 50.);
        let z = 25. + hash(seed * 3 + 62) * (DEPTH - 50.);
        if terrain_exclusions(x, z) || shrine_camera_corridors(x, z) {
            continue;
        }
        let reaches_grove = GROVES.iter().any(|&(gx, gz, rx, rz)| {
            ((x - gx) / rx).powi(2) + ((z - gz) / rz).powi(2) < 0.85 + 0.31 * hash(seed * 7 + 497)
        });
        if reaches_grove {
            add(x, z, seed, 44. + hash(seed * 3 + 63) * 50.);
        }
    }
    // Retain heritage pines as landmarks behind shop rooflines rather than
    // placing equal-height pairs on both sides of every road and roof. Smaller
    // companions sit in the lee and do not obstruct routes on either preset.
    for (seed, x, z, height, core) in [
        (201, 761., 551., 95., true),
        (202, 740., 905., 86., true),
        (204, 1010., 570., 87., true),
        (205, 1046., 834., 93., true),
        (206, 1087., 853., 58., false),
        (207, 1303., 881., 97., true),
        (208, 1325., 903., 64., false),
        (209, 1655., 1018., 89., true),
        (210, 1742., 1010., 82., true),
        (211, 184., 476., 91., false),
        (213, 207., 519., 137., true),
        (215, 330., 435., 88., true),
        (217, 625., 487., 147., true),
        (216, 658., 464., 79., false),
        (220, 344., 935., 83., false),
    ] {
        if (!low || core)
            && !shrine_camera_corridors(x, z)
            && !lantern_vale::city::contains(lantern_vale::world::Point::new(x, z))
        {
            add(x, z, seed, height);
        }
    }
    trees
}

pub(super) fn meshes(low: bool) -> Vec<Mesh> {
    let mut wood = Builder::textured(tiled(include_bytes!("../../../assets/pine-bark.jpg")), 32.);
    let mut leaf = Builder::textured(twigs(low), 1.);
    for Plant { x, z, seed, height } in planting(low) {
        pine(&mut wood, &mut leaf, vec3(x, 0.1, z), seed, height, low);
    }
    let mut meshes = wood.finish();
    meshes.extend(leaf.finish());
    meshes
}

#[cfg(test)]
fn legacy_planting(low: bool) -> Vec<Plant> {
    let mut out = Vec::new();
    let mut tree = |x, z, seed, height| out.push(Plant { x, z, seed, height });
    let n = if low { 66 } else { 136 };
    for i in 0..n {
        let x = 25. + hash(i * 3 + 61) * (WIDTH - 50.);
        let z = 25. + hash(i * 3 + 62) * (DEPTH - 50.);
        if terrain_exclusions(x, z) {
            continue;
        }
        tree(x, z, i, 44. + hash(i * 3 + 63) * 54.);
    }
    // Taller focal trees frame the temple and the two river crossings.
    for (i, (x, z, h)) in [
        (734., 555., 112.),
        (764., 591., 84.),
        (749., 849., 105.),
        (700., 862., 72.),
        (1003., 613., 102.),
        (1006., 781., 115.),
        (1062., 803., 83.),
        (1303., 881., 108.),
        (1332., 809., 82.),
        (1655., 1018., 89.),
        (1742., 1010., 92.),
        (188., 492., 128.),
        (159., 564., 101.),
        (209., 526., 150.),
        (382., 497., 129.),
        (391., 458., 148.),
        (589., 490., 131.),
        (617., 503., 160.),
        (624., 567., 88.),
        (698., 506., 112.),
        (344., 893., 92.),
        (322., 936., 70.),
        (618., 879., 102.),
        (646., 908., 67.),
    ]
    .into_iter()
    .enumerate()
    {
        if (!low || i % 2 == 0)
            && !silverpass_sightline(x, z)
            && !lantern_vale::city::contains(lantern_vale::world::Point::new(x, z))
        {
            tree(x, z, 200 + i as u32, h);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn jade_sightlines_open_with_fewer_floor_pines() {
        let chapter = lantern_vale::world::CHAPTER_START;
        let count = |trees: &[Plant]| {
            let near = |p: &&Plant| (p.x - chapter.x).hypot(p.z - chapter.z);
            (
                trees.iter().filter(|p| near(p) <= 245.).count(),
                trees
                    .iter()
                    .filter(|p| near(p) > 245. && near(p) <= 510.)
                    .count(),
                trees.len(),
            )
        };
        let tris = |trees: &[Plant], low| {
            let (mut bark, mut leaves) = (Builder::new(), Builder::new());
            for &Plant { x, z, seed, height } in trees {
                pine(&mut bark, &mut leaves, vec3(x, 0.1, z), seed, height, low);
            }
            bark.finish()
                .into_iter()
                .chain(leaves.finish())
                .map(|m| m.indices.len() / 3)
                .sum::<usize>()
        };
        let detailed = planting(false);
        for low in [true, false] {
            let old = legacy_planting(low);
            let new = planting(low);
            let (v75, v76) = (count(&old), count(&new));
            let (legacy_poly, new_poly) = (tris(&old, low), tris(&new, low));
            println!(
                "Floor pine counts (Jade near, Jade medium, whole map) low={low}: {v75:?} -> {v76:?}; actual mesh triangles {legacy_poly} -> {new_poly}"
            );
            assert!(v76.0 < v75.0 && v76.1 <= v75.1 && v76.2 <= v75.2 * 3 / 4);
            assert!(v76.0 + v76.1 >= 6 && v76.2 >= 20);
            assert!(new_poly <= legacy_poly * 3 / 4);
            for p in &new {
                assert!(!shrine_camera_corridors(p.x, p.z));
                assert!(
                    detailed
                        .iter()
                        .any(|q| p.seed == q.seed && p.x == q.x && p.z == q.z)
                );
            }
        }
    }

    #[test]
    fn the_silverpass_walkup_is_a_clear_sightline_not_a_tree_spawn_strip() {
        use lantern_vale::world::SILVERPASS_LOOKOUT;
        let start = SILVERPASS_LOOKOUT;
        assert!(silverpass_sightline(start.x, start.z));
        assert!(silverpass_sightline(1678., 852.));
        assert!(silverpass_sightline(1669., 934.));
        assert!(!silverpass_sightline(1655., 1018.));
        assert!(silverpass_sightline(1742., 928.));
        assert!(!silverpass_sightline(1742., 1010.));
    }
    #[test]
    fn varied_crowns_remain_anchored_and_have_bounded_geometry() {
        for low in [true, false] {
            let mut levels = Vec::new();
            for k in [200, 201, 202] {
                let mut bark = Builder::new();
                let mut leaves = Builder::new();
                let base = vec3(800., 0.1, 421.);
                pine(&mut bark, &mut leaves, base, k, 99., low);
                let bark = bark.finish();
                let leaves = leaves.finish();
                let tops: Vec<_> = leaves
                    .iter()
                    .flat_map(|m| &m.vertices)
                    .map(|v| v.position.y)
                    .collect();
                levels.push(tops.iter().sum::<f32>() / tops.len() as f32);
                assert!(
                    bark.iter()
                        .flat_map(|m| &m.vertices)
                        .any(|v| (v.position.y - base.y).abs() < 0.6)
                );
                assert!(
                    leaves.iter().map(|m| m.indices.len() / 3).sum::<usize>()
                        < if low { 70 } else { 300 }
                );
                for v in leaves.iter().flat_map(|m| &m.vertices) {
                    assert!(v.position.is_finite() && v.position.y > 12. && v.position.y < 133.);
                }
            }
            assert!(
                (levels[0] - levels[1]).abs() > 2. || (levels[0] - levels[2]).abs() > 2.,
                "{levels:?}"
            );
        }
    }
}
