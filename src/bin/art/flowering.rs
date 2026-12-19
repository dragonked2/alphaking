//! Terminal shoots, not a picture of a crown. All three islands have the
//! attachment centred at V=1 to keep motion pinned to each 3D branch.
use super::{Builder, PI, TAU, hash, shade};
use macroquad::prelude::*;

const N: usize = 160;
const TILES: usize = 3;
const STEM: Vec3 = vec3(84., 59., 44.);
const EDGE: Vec3 = vec3(194., 164., 123.);

struct Press {
    rgba: Vec<u8>,
    tile: usize,
}
impl Press {
    fn dot(&mut self, p: Vec2, r: f32, c: Vec3) {
        let cx = p.x.round() as i32;
        let cy = p.y.round() as i32;
        let extent = r.ceil() as i32;
        let rgb = [c.x as u8, c.y as u8, c.z as u8, 255];
        for y in (cy - extent).max(2)..=(cy + extent).min(N as i32 - 3) {
            for x in (cx - extent).max(2)..=(cx + extent).min(N as i32 - 3) {
                if ((x - cx).pow(2) + (y - cy).pow(2)) as f32 <= r * r {
                    let at = (x as usize + self.tile * N + y as usize * N * TILES) * 4;
                    self.rgba[at..at + 4].copy_from_slice(&rgb);
                }
            }
        }
    }
    fn stroke(&mut self, a: Vec2, b: Vec2, ra: f32, rb: f32, c: Vec3) {
        let steps = a.distance(b).ceil().max(1.) as usize;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            self.dot(a.lerp(b, t), ra + (rb - ra) * t, c);
        }
    }
    fn leaf(&mut self, start: Vec2, axis: Vec2, width: f32, k: u32, hue: Vec3) {
        let bend = axis.perp() * (hash(k + 174) - 0.5) * 0.32;
        let n = axis.perp().normalize_or_zero();
        let side = if k % 2 == 0 { 1. } else { -1. };
        for j in 0..=24 {
            let v = j as f32 / 24.;
            let wave = (PI * v).sin();
            let p = start + axis * v + bend * wave;
            let span = width * wave * (1.12 - 0.51 * v);
            self.dot(p, span, hue * (0.55 + 0.32 * v));
            self.dot(
                p + n * span * 0.39 * side,
                span * 0.59,
                hue * (0.90 + 0.24 * v),
            );
        }
    }
    fn plum(&mut self, seed: u32) {
        let rose = self.tile == 1;
        let mut florets = Vec::new();
        // Jagged woody stems diverge from a common heel. Buds and petals
        // are born at a fork or shoot, never generated in empty air.
        for k in 0..5 {
            let n = k * 37 + seed;
            let root = vec2(80., 157.);
            let tip = vec2(
                14. + k as f32 * 32. + (hash(n) - 0.5) * 15.,
                14. + hash(n + 123) * 37.,
            );
            let bow = vec2((hash(n + 273) - 0.5) * 38., -13. - hash(n + 31) * 14.);
            let limb = |v: f32| {
                root.lerp(tip, v)
                    + bow * (PI * v).sin()
                    + vec2((k as f32 + v * 16.).sin() * 2.4, 0.)
            };
            for i in 1..=12 {
                let a = (i - 1) as f32 / 12.;
                let b = i as f32 / 12.;
                self.stroke(
                    limb(a),
                    limb(b),
                    1.83 - 1.42 * a,
                    1.83 - 1.42 * b,
                    STEM * (0.78 + 0.51 * a),
                );
            }
            for j in 0..11 {
                let m = seed + 67 * k + 321 * j;
                let side = if j % 2 == 0 { 1. } else { -1. };
                let foot = limb(0.16 + j as f32 * 0.077);
                let tip = foot + vec2(side * (8. + 17. * hash(m + 49)), -3. - 16. * hash(m + 79));
                self.stroke(foot, tip, 0.91, 0.54, STEM * 1.25);
                for q in 0..if rose { 3 } else { 5 } {
                    let id = m + q * 113;
                    let a = -0.76 + hash(id + 3) * 2.87;
                    let axis = vec2(a.cos() * side, -a.sin()) * (7. + 14. * hash(id + 432));
                    let l = 0.58 + 0.55 * hash(id + 64);
                    let dye = if j < 5 {
                        vec3(88., 119., 57.)
                    } else {
                        vec3(137., 157., 69.)
                    };
                    self.leaf(
                        foot.lerp(tip, 0.24 * q as f32),
                        axis,
                        3.18 + 2.81 * hash(id + 2),
                        id,
                        dye * l,
                    );
                }
                if j > 0 && (rose || hash(m + 138) > 0.34) {
                    for q in 0..if rose { 3 } else { 2 } {
                        let id = m + q * 43;
                        let angle = TAU * hash(id + 237);
                        let petiole = vec2(angle.cos(), angle.sin()) * (2.7 + hash(id) * 7.2);
                        self.stroke(tip, tip + petiole, 0.76, 0.3, vec3(154., 82., 49.));
                        florets.push((tip + petiole, id));
                    }
                }
            }
        }
        for (p, k) in florets {
            let r = 1.31 + hash(k + 7) * 2.44;
            let glow = 0.76 + 0.28 * hash(k + 2);
            let colour = if rose {
                vec3(234., 160., 159.)
            } else {
                vec3(236., 218., 205.)
            } * glow;
            for j in 0..5 {
                let a = j as f32 * TAU / 5. + hash(k + 79);
                let d = vec2(a.cos(), a.sin()) * r;
                self.dot(p + d, r * 0.89, colour * (0.97 - 0.135 * a.sin()));
                self.dot(p + d * 1.24, r * 0.53, colour * (1.17 - 0.094 * a.sin()));
            }
            self.dot(p, r * 0.69, vec3(168., 81., 47.));
            self.dot(p - Vec2::Y, r * 0.34, vec3(254., 198., 124.));
        }
    }
    fn willow(&mut self) {
        for j in 0..9 {
            let k = j * 951 + 229;
            let foot = vec2(80. + (hash(k + 37) - 0.5) * 27., 157.);
            let end = vec2(11. + j as f32 * 17., 6. + 46. * hash(k + 83));
            let bend = vec2((hash(k) - 0.5) * 30., 15.);
            let stem = |f: f32| foot.lerp(end, f) + bend * (PI * f).sin();
            for n in 0..12 {
                let f = n as f32 / 12.;
                self.stroke(
                    stem(f),
                    stem(f + 1. / 12.),
                    1.33 - 0.82 * f,
                    1.24 - 0.82 * f,
                    STEM * 1.37,
                );
            }
            for i in 0..36 {
                let id = k + i * 61;
                let light = 0.58 + hash(id + 35) * 0.51;
                let side = if i % 2 == 0 { 1. } else { -1. };
                let f = i as f32 / 37.;
                let axis = vec2(
                    side * (6. + hash(id + 99) * 14.),
                    -4. - 19. * hash(id + 293),
                );
                let green = vec3(126., 151., 78.).lerp(EDGE, 0.15 + 0.17 * hash(id + 213));
                self.leaf(stem(f), axis, 2.4 + hash(id + 82), id, green * light);
            }
        }
    }
    fn make() -> Self {
        let mut s = Self {
            rgba: vec![0; 4 * N * N * TILES],
            tile: 0,
        };
        for i in 0..TILES {
            s.tile = i;
            // Mipmap colours at sparse edges should sample leaves, not a
            // black background. Keep the two-pixel gutters transparent.
            for row in s.rgba.chunks_exact_mut(4 * N * TILES) {
                for p in row[i * 4 * N..(i + 1) * 4 * N].chunks_exact_mut(4) {
                    p.copy_from_slice(if i == 2 {
                        &[95, 109, 52, 0]
                    } else {
                        &[121, 98, 68, 0]
                    });
                }
            }
            if i < 2 {
                s.plum(317 + i as u32 * 233)
            } else {
                s.willow()
            }
        }
        s
    }
}
pub(in crate::art) fn blossom() -> Builder {
    let map = Texture2D::from_rgba8((N * TILES) as u16, N as u16, &Press::make().rgba);
    super::super::mipmap(&map, false);
    Builder::textured(map, 1.)
}

/// Attach at the wood, varying pitch, roll, and the light across the twig.
/// Narrow heels prevent sprays from filling the entire silhouette at their base.
pub(in crate::art) fn shoot(
    b: &mut Builder,
    base: Vec3,
    tip: Vec3,
    wing: Vec3,
    tile: usize,
    tint: Color,
) {
    // At a low arch, fold just the transverse span inward. The heel
    // remains on the bough while its lowest corner clears a traveller.
    let mut wing = wing;
    if tile < 2 {
        let clearance = (tip.y - 31.).min((base.y - 31.) / 0.72).max(0.);
        wing.y = wing.y.clamp(-clearance, clearance);
    }
    let heel = wing * 0.72;
    b.card([base - heel, tip - wing, tip + wing, base + heel], tint);
    let start = b.vertices.len() - 4;
    for v in &mut b.vertices[start..] {
        let t = 1. - v.uv.y;
        let outward = (v.position - base).normalize_or_zero();
        v.normal = (Vec3::Y * 0.71 + outward * 0.47 + Vec3::Z * 0.41)
            .normalize()
            .extend(if tile == 2 { -23. } else { -40. });
        v.uv.x = (tile as f32 + v.uv.x) / TILES as f32;
        v.color = shade(tint, 0.64 + 0.41 * t).into();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distinct_shoot_tiles_have_coverage_and_clear_gutters() {
        let press = Press::make();
        assert_eq!(press.rgba.len(), 4 * N * N * TILES);
        for i in 0..TILES {
            let mut count = 0;
            for (y, row) in press.rgba.chunks_exact(4 * N * TILES).enumerate() {
                for (x, p) in row[i * 4 * N..(i + 1) * 4 * N].chunks_exact(4).enumerate() {
                    if p[3] == 0 {
                        continue;
                    }
                    assert!(x >= 2 && y >= 2 && x < N - 2 && y < N - 2);
                    count += 1;
                }
            }
            assert!(
                (N * N / 5..N * N * 4 / 5).contains(&count),
                "tile {i}: {count}"
            );
        }
    }
}
