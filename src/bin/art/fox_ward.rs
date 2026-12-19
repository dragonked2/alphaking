//! Bond kit and Ember Ward. The appearance is bounded per rank and never
//! accumulates across players; only the tail of the final batch changes.
use super::*;

pub(super) struct RankKit {
    lengths: [usize; 7],
    entire: Vec<u16>,
}
impl RankKit {
    pub fn dress(body: &mut Model, low: bool) -> Self {
        let count = body.parts.len();
        let len = |m: &Model| m.parts.last().unwrap().mesh.indices.len();
        let base = len(body);
        for side in [-1., 1.] {
            side_buckle(body, side, low);
        }
        let bag = len(body);
        for side in [-1., 1.] {
            collar_keeper(body, side);
        }
        let brow = len(body);
        let mut lengths = [base, bag, brow, 0, 0, 0, 0];
        for tier in 0..4 {
            for side in [-1., 1.] {
                maker_stamp(body, side, tier);
            }
            lengths[tier + 3] = len(body);
        }
        assert_eq!(count, body.parts.len());
        let entire = body.parts.last().unwrap().mesh.indices.clone();
        Self { lengths, entire }
    }
    pub fn select(&self, b: &mut Patch, rank: u8) {
        let n = self.lengths[visible_rank(rank)];
        let indices = &mut b.mesh.indices;
        if indices.len() < n {
            indices.extend_from_slice(&self.entire[indices.len()..n]);
        } else {
            indices.truncate(n);
        }
    }
}

// A progression kit is assembled in the same patch as the original
// leather pouch. Each real training milestone earns one new stamped
// clasp on either flank; nothing adds a draw or a separate texture.
fn visible_rank(level: u8) -> usize {
    match level {
        0 | 1 => 0,
        2 => 1,
        3..=29 => 2,
        30..=59 => 3,
        60..=89 => 4,
        90..=119 => 5,
        _ => 6,
    }
}

/// Rolled silver with a dark opening, attached directly to a leather strap.
pub(super) fn buckle(m: &mut Model, bone: usize, p: Vec3, across: Vec3, r: f32, dye: u32) {
    let at = |i, size| {
        let a = i as f32 * TAU / 8.;
        p + r * size * (across * a.cos() + Vec3::Y * a.sin())
    };
    for i in 0..8 {
        m.panel(
            bone,
            [at(i, 1.), at(i + 1, 1.), at(i + 1, 0.62), at(i, 0.62)],
            tone(dye, COAL, if i < 4 { 0.1 } else { 0.36 }),
        );
    }
}

fn side_buckle(m: &mut Model, s: f32, low: bool) {
    let p = vec3(s * 2.78, 9.71, 4.13);
    buckle(m, CORE, p, Vec3::Z, 0.63, SILVER);
    if !low {
        let v = |y, z| p + vec3(s * 0.05, y, z);
        m.panel(
            CORE,
            [v(-0.1, -0.42), v(-0.1, 0.40), v(0.08, 0.40), v(0.08, -0.42)],
            SILVER,
        );
    }
}

fn collar_keeper(m: &mut Model, s: f32) {
    let p = |y: f32, h: f32| vec3(s * (2.03 - y * 0.63), 9.22 + y * 0.52, 5.08 + y * 0.66 + h);
    m.panel(
        CORE,
        [
            p(-0.35, -0.16),
            p(0.35, -0.16),
            p(0.35, 0.12),
            p(-0.35, 0.12),
        ],
        SILVER,
    );
}

fn maker_stamp(m: &mut Model, s: f32, tier: usize) {
    let a = (tier as f32 + 0.75) * 0.29;
    let p = |d: f32, z: f32| {
        vec3(
            s * 3.03 * (a + d).sin(),
            9.47 + 3.64 * (a + d).cos(),
            3.29 + 1.33 * (1. - (a + d).cos()) + z,
        )
    };
    m.panel(
        CORE,
        [p(0., -0.16), p(-0.034, 0.), p(0., 0.17), p(0.036, 0.)],
        tone(SILVER, EDGE, tier as f32 * 0.15),
    );
}

pub(super) struct Ward {
    pub mesh: Mesh,
    columns: usize,
}
impl Ward {
    pub fn new(low: bool) -> Self {
        let columns = if low { 10 } else { 20 };
        let mut mesh = Mesh {
            texture: None,
            vertices: Vec::new(),
            indices: Vec::new(),
        };
        // Pulse shadow, lifted hem and bright rolled upper edge of
        // two unfurling halves; a darker trailing edge stays translucent.
        for _ in 0..2 {
            for i in 0..=columns {
                for k in 0..5 {
                    let n = mesh.vertices.len() as u16;
                    mesh.vertices.push(Vertex {
                        position: Vec3::ZERO,
                        normal: Vec3::Y.extend(-21.),
                        color: [0; 4],
                        uv: Vec2::ZERO,
                    });
                    if i > 0 && k > 0 {
                        mesh.indices.extend([n - 6, n - 5, n, n - 6, n, n - 1]);
                    }
                }
            }
        }
        for _ in 0..if low { 11 } else { 23 } {
            let i = mesh.vertices.len() as u16;
            mesh.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
            for _ in 0..4 {
                mesh.vertices.push(Vertex {
                    position: Vec3::ZERO,
                    normal: Vec3::Y.extend(-21.),
                    color: [0; 4],
                    uv: Vec2::ZERO,
                });
            }
        }
        Self { mesh, columns }
    }
    // Reset every vertex: one mesh can serve the next fox in the same
    // draw pass without retaining another pet's particles or silhouette.
    pub fn reaction(&mut self, base: Mat4, t: f32, guard: bool) {
        let first = 2 * (self.columns + 1) * 5;
        for v in &mut self.mesh.vertices[..first] {
            v.position = base.transform_point3(Vec3::ZERO);
            v.color = [0; 4];
        }
        let t = t.clamp(0., 1.);
        let fade = smooth(t * 9.) * (1. - smooth((t - 0.24) / 0.76));
        for (i, verts) in self.mesh.vertices[first..].chunks_exact_mut(4).enumerate() {
            let f = i as f32;
            let r = (f * 0.618034).fract();
            let a = if guard {
                (r - 0.5) * 2.83
            } else {
                f * 2.3999631 + t * 1.8
            };
            let outward = vec3(a.sin(), 0., a.cos());
            let tangent = vec3(a.cos(), 0., -a.sin());
            let drift = if guard { 7.3 + 12.5 * t } else { 5.2 + t * 3.8 };
            let rise = if guard {
                2.5 + (t * 0.82 * PI).sin() * (4.8 + 4.8 * r)
            } else {
                2.1 + 8.2 * t + 4. * r
            };
            let mid = outward * drift + Vec3::Y * rise;
            let length = if guard { 0.55 + 1.3 * r } else { 0.58 };
            let tint = if guard {
                [226, 169, 102]
            } else {
                [128, 211, 178]
            };
            let alpha = (fade * (153. + r * 75.)) as u8;
            for (k, v) in verts.iter_mut().enumerate() {
                let offset = [
                    Vec3::Y * length + outward * 0.65,
                    tangent * 0.31,
                    -Vec3::Y * length - outward * 0.45,
                    -tangent * 0.31,
                ][k];
                v.position = base.transform_point3(mid + offset);
                v.color = [
                    tint[0],
                    tint[1],
                    tint[2],
                    if k % 2 == 0 { alpha / 6 } else { alpha },
                ];
            }
        }
    }
    pub fn sample(&mut self, base: Mat4, t: f32) {
        let spread = smooth((t - 0.08) / 0.36);
        let after = smooth((t - 0.54) / 0.46);
        let strength = smooth((t - 0.06) / 0.17) * (1. - after);
        let radius = 4.2 + 9.24 * spread + 4.9 * after;
        let rise = 0.34 + 6.52 * smooth((t - 0.09) / 0.31) * (1. - after);
        for (side, s) in [-1., 1.].into_iter().enumerate() {
            for i in 0..=self.columns {
                let u = i as f32 / self.columns as f32;
                let a = s * (u * (0.13 + spread * 2.47 + after * 0.31));
                let wave = (u * 11.3 - t * 10.8).sin();
                let shoulder = (0.78 + 0.18 * wave + 0.24 * (u * 6.34).cos())
                    * (1. - smooth((u - 0.59) / 0.41));
                let height = rise * shoulder;
                let d = vec3(a.sin(), 0., a.cos());
                let edge = (1. - smooth((u - 0.7) / 0.3)) * strength;
                let peak = smooth((0.32 - (u - 0.94 * t).abs()) * 3.125);
                let points = [
                    (-2.96, 0.23, 0xb73812, 0.),
                    (-0.27, 0.39, 0xf48425, 0.6),
                    (0.50, 0.57 + height * 0.72, 0xe25123, 0.12 + 0.24 * peak),
                    (0.65, 0.82 + height, 0xffdb80, 0.86),
                    (0.82, 1.47 + height + 0.72 * wave, 0xff8542, 0.),
                ];
                for (k, (r, y, dye, alpha)) in points.into_iter().enumerate() {
                    let v = &mut self.mesh.vertices[(side * (self.columns + 1) + i) * 5 + k];
                    v.position = base.transform_point3(d * (radius + r) + Vec3::Y * y);
                    v.color = rgb(tone(dye, 0xfff8db, peak * 0.34));
                    v.color[3] = (255. * edge * alpha) as u8;
                }
            }
        }
        // Three hanging seams echo the little diamond clasp on the
        // mantle. Narrow drifting embers lift off the rim, not a sphere.
        let first = 2 * (self.columns + 1) * 5;
        for (index, verts) in self.mesh.vertices[first..].chunks_exact_mut(4).enumerate() {
            let charm = index < 3;
            let f = index as f32;
            let q = if charm {
                [0., -0.46, 0.46][index]
            } else {
                (f * 0.6180339).fract() * 1.75 - 0.87
            };
            let u = q.abs();
            let a = q * (0.13 + spread * 2.47 + after * 0.31);
            let wave = (u * 11.3 - t * 10.8).sin();
            let shoulder =
                (0.78 + 0.18 * wave + 0.24 * (u * 6.34).cos()) * (1. - smooth((u - 0.59) / 0.41));
            let height = rise * shoulder;
            let age = (t * 2.1 + f * 0.412).fract();
            let tail = if charm { 0. } else { age };
            let out = vec3(a.sin(), 0., a.cos());
            let axis = vec3(a.cos(), 0., -a.sin());
            let mid = out * (radius + 0.95 + tail * 1.36) + Vec3::Y * (0.82 + height + tail * 4.61);
            let broad = if charm { 0.86 * spread } else { 0.149 };
            let tall = if charm {
                1.54 * spread * (1. - after)
            } else {
                0.47
            };
            let strength = strength * if charm { 1. } else { (age * PI).sin() };
            for (k, v) in verts.iter_mut().enumerate() {
                let p = [Vec3::Y * tall, axis * broad, -Vec3::Y * tall, -axis * broad][k];
                v.position = base.transform_point3(mid + p);
                v.color = rgb([0xfb7d21, 0xffdd89, 0xff6a11, 0xffefaf][k]);
                v.color[3] = (strength * if k == 0 || k == 2 { 132. } else { 246. }) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ward_and_reaction_reuse_the_same_batch_without_stale_colour() {
        for low in [true, false] {
            let mut aura = Ward::new(low);
            let vertices = aura.mesh.vertices.capacity();
            let indices = aura.mesh.indices.capacity();
            let first = 2 * (aura.columns + 1) * 5;
            let base = Mat4::from_translation(vec3(617., 6., 32.));
            for guard in [true, false, true] {
                aura.sample(base, 0.45);
                assert!(aura.mesh.vertices[..first].iter().any(|v| v.color[3] > 0));
                aura.reaction(base, 0.45, guard);
                assert!(
                    aura.mesh.vertices[..first]
                        .iter()
                        .all(|v| v.color == [0; 4])
                );
                for v in &aura.mesh.vertices[first..] {
                    assert!(v.position.distance(vec3(617., 6., 32.)) < 30.);
                }
                assert!(aura.mesh.vertices[first..].iter().any(|v| v.color[3] > 0));
                assert_eq!(aura.mesh.vertices.capacity(), vertices);
                assert_eq!(aura.mesh.indices.capacity(), indices);
            }
        }
    }
    #[test]
    fn rank_changes_do_not_duplicate_parts_or_truncate_another_companion() {
        for low in [true, false] {
            let mut body = shape(low);
            let kit = RankKit::dress(&mut body, low);
            let last = body.parts.len() - 1;
            let capacity = body.parts[last].mesh.indices.capacity();
            let mut counts = [0; 7];
            for level in [1, 2, 3, 30, 60, 90, 120, 4, 0, 255, 29, 59, 89, 119] {
                kit.select(&mut body.parts[last], level);
                let n = body
                    .parts
                    .iter()
                    .map(|p| p.mesh.indices.len() / 3)
                    .sum::<usize>();
                assert!(n <= if low { 1200 } else { 2400 });
                assert_eq!(last, if low { 0 } else { 1 });
                assert_eq!(body.parts[last].mesh.indices.capacity(), capacity);
                let rank = visible_rank(level);
                if counts[rank] > 0 {
                    assert_eq!(counts[rank], n);
                }
                counts[rank] = n;
                for part in &body.parts {
                    assert!(part.mesh.indices.len() <= 3600);
                    assert!(
                        part.mesh
                            .indices
                            .iter()
                            .all(|&i| (i as usize) < part.bind.len())
                    );
                }
            }
            assert!(counts.windows(2).all(|pair| pair[0] < pair[1]));
            println!("Fox kit low={low}: {counts:?}");
        }
    }
    #[test]
    fn cast_gathers_then_calls_and_closes_on_a_planted_stance() {
        let pose = |w| animate(0.6, 0.3, 0.61, 0.38, None, None, w);
        for t in [0., 1.] {
            assert_eq!(pose(None), pose(Some(t)));
        }
        let low = pose(Some(0.14));
        let high = pose(Some(0.39));
        let nose = NOSE_TIP;
        assert!(high[HEAD].transform_point3(nose).y > low[HEAD].transform_point3(nose).y + 5.);
        assert!(low[LEGS + 7].transform_point3(rest(1)[3]).y > 2.);
        for i in 0..4 {
            let paw = rest(i)[3];
            assert!((high[LEGS + 4 * i + 3].transform_point3(paw).y - paw.y).abs() < 0.001);
        }
        for low in [true, false] {
            let mut aura = Ward::new(low);
            assert!(aura.mesh.indices.len() <= if low { 600 } else { 1200 });
            let mut body = shape(low);
            RankKit::dress(&mut body, low);
            for index in 0..=100 {
                let t = index as f32 / 100.;
                let bones = pose(Some(t));
                for b in body.parts.iter().flat_map(|p| &p.bind) {
                    let point = b.position(&bones);
                    assert!(
                        point.is_finite() && point.y > -0.08,
                        "{index} {point} bone {}",
                        b.bone
                    );
                }
                aura.sample(Mat4::IDENTITY, t);
                for v in &aura.mesh.vertices {
                    assert!(v.position.is_finite() && v.position.y > -0.1 && v.position.y < 15.);
                    if index == 0 || index == 100 {
                        assert_eq!(v.color[3], 0);
                    }
                }
            }
        }
    }
}
