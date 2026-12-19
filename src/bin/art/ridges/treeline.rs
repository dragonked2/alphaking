//! Small overlapping groups of valley cedars anchor the scale of each
//! watershed. Their roots are real vertices of the selected terrain LOD.
use super::{FRONT, fore_columns, hash, height, rim_point};
use macroquad::prelude::*;

/// Four distinct multi-tree silhouettes painted once at landscape creation.
/// The entire canopy atlas is 256 KiB before the mip chain.
pub(super) fn canopy() -> Texture2D {
    const N: usize = 128;
    let mut pixels = [70_u8, 88, 62, 0].repeat(4 * N * N);
    for group in 0..4u32 {
        let mut dab = |p: Vec2, r: f32, c: Vec3| {
            let n = r.ceil() as i32;
            for j in -n..=n {
                for i in -n..=n {
                    let x = p.x.round() as i32 + i;
                    let y = p.y.round() as i32 + j;
                    if (i * i + j * j) as f32 > r * r
                        || !(2..126).contains(&x)
                        || !(2..126).contains(&y)
                    {
                        continue;
                    }
                    let col = x as usize + group as usize % 2 * N;
                    let row = y as usize + group as usize / 2 * N;
                    let at = (row * N * 2 + col) * 4;
                    pixels[at..at + 4].copy_from_slice(&[c.x as u8, c.y as u8, c.z as u8, 255]);
                }
            }
        };
        for k in 0..8u32 {
            let seed = group * 1149 + k * 41;
            let x = 14. + k as f32 * 13.8 + 8. * (hash(seed + 61) - 0.5);
            let top = if k == 2 + group {
                5.
            } else {
                14. + hash(seed + 83) * 45.
            };
            let sway = hash(seed + 491) * 13. - 6.5;
            let trunk = |t: f32| vec2(x + sway * t * t, top + (1. - t) * (124. - top));
            for j in 0..120 {
                let t = j as f32 / 120.;
                dab(trunk(t), 1.96 - 1.3 * t, vec3(72., 66., 49.));
            }
            for j in 0..40u32 {
                let key = seed + j;
                let h = 0.15 + 0.84 * j as f32 / 40.;
                let span = (1. - h).powf(0.82) * (8. + 16. * hash(key + 318)) + 0.9;
                let axis = if j % 2 == 0 { 1. } else { -1. };
                let base = trunk(h);
                let tone = (0.69 + 0.35 * hash(key + 928)) * (0.81 + 0.31 * h);
                let color = vec3(65. + 13. * hash(seed), 91., 74.) * tone;
                for m in 0..17 {
                    let t = m as f32 / 17.;
                    let p = base
                        + vec2(
                            axis * span * t,
                            span * (0.19 * t + 0.26 * (t * std::f32::consts::PI).sin()),
                        );
                    let scatter = hash(key * 97 + m);
                    dab(p, 0.86 + 1.31 * (1. - t), color * 0.65);
                    dab(p - Vec2::Y * scatter * 4.2, 0.66 + scatter * 1.34, color);
                }
            }
        }
    }
    let atlas = Texture2D::from_rgba8(256, 256, &pixels);
    super::super::mipmap(&atlas, false);
    atlas
}

pub(super) fn plant(out: &mut Vec<Mesh>, foliage: Option<&Texture2D>, low: bool) {
    let mut vertices = Vec::with_capacity(400);
    let mut indices = Vec::with_capacity(600);
    for side in 0..4 {
        let columns = fore_columns(side);
        let count = if low { 30 } else { 98 };
        let skip = if low { 2 } else { 1 };

        let outwards = [-Vec3::Z, Vec3::X, Vec3::Z, -Vec3::X][side];
        for i in 0..count {
            let key = (side * 500 + i) as u32;
            let col = (hash(key + 17) * (columns / skip - 5) as f32).floor() as usize + 3;
            let ring = if side == 0 && i % 3 != 0 {
                // Fir banks around the low apron and the first rock bench,
                // leaving a discontinuity where the bare wall rises behind.
                [2, 4, 6][(i / 3 + i % 3) % 3]
            } else {
                (hash(key + 134) * 5.).floor() as usize * 2 + 2
            };
            let row = ring;
            let rim = FRONT[row];
            let point = rim_point(side, (col * skip) as f32 / columns as f32, rim);
            let y = height(point.x, point.y, false);
            if !(14.0..=if side == 0 { 113. } else { 84. }).contains(&y) {
                continue;
            }
            let h = (42. + 42. * hash(key + 122)) * (1. - y / 540.);
            // Keep the lower edge below *every* terrain vertex spanned
            // by this stand, including intermediate dips in the ridge.
            // Both resolutions sample exactly the ring used by the mesh.
            let half = if low {
                1
            } else if hash(key + 16) < 0.6 {
                2
            } else {
                3
            };
            let node = |j: f32| rim_point(side, j * skip as f32 / columns as f32, rim);
            let bed = ((col - half) * 2..=(col + half) * 2)
                .map(|j| {
                    let p = node(j as f32 * 0.5);
                    height(p.x, p.y, false)
                })
                .fold(y, f32::min);
            if y - bed > h * 0.58 {
                continue;
            }
            let root = |j| {
                let p = node(j as f32);
                vec3(p.x, bed - h * 0.295, p.y)
            };
            let left = root(col - half);
            let right = root(col + half);
            let v = (Vec3::Y + outwards * 0.09) * h;
            let n = (-outwards + Vec3::Y * 0.86).normalize().extend(-23.);
            let k = (hash(key + 427) * 4.).floor();
            let offset = vec2(k % 2., (k / 2.).floor()) * 0.5;
            let tint = 0.76 + hash(key + 786) * 0.24;
            let color = Color::new(tint * 0.94, tint, tint, 1.).into();
            let first = vertices.len() as u16;
            for (p, uv) in [
                (left, Vec2::Y),
                (left + v, Vec2::ZERO),
                (right + v, Vec2::X),
                (right, Vec2::ONE),
            ] {
                vertices.push(Vertex {
                    position: p,
                    normal: n,
                    uv: offset + uv * 0.5,
                    color,
                });
            }
            indices.extend([first, first + 1, first + 2, first, first + 2, first + 3]);
        }
        if !low || side % 2 == 1 {
            out.push(Mesh {
                vertices: std::mem::take(&mut vertices),
                indices: std::mem::take(&mut indices),
                texture: foliage.cloned(),
            });
        }
    }
}
