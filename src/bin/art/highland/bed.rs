//! A single non-repeating quarry cut underneath the dais. Its tilted bedding,
//! flow scars and moss are baked once at landscape creation; no extra shader,
//! particles, collision or per-frame sampling on the CPU.
use super::super::{mipmap, ridges::field};
use super::*;

fn ramp(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Distance to the nearest two inclusions in the stone. The gap between
// them marks a hairline joint. Sediment softens each side of the lip.
fn cleft(p: Vec2) -> (f32, f32, Vec2) {
    let cell = p.floor();
    let mut closest = f32::MAX;
    let mut second = f32::MAX;
    let mut tint = 0.;
    let mut axis = Vec2::ZERO;
    for i in -1..=1 {
        for j in -1..=1 {
            let q = cell + vec2(i as f32, j as f32);
            let k =
                (q.x as i32 as u32).wrapping_mul(74579) ^ (q.y as i32 as u32).wrapping_mul(4177);
            let v = q + Vec2::splat(0.065) + vec2(hash(k), hash(k ^ 0x3edf98a)) * 0.87 - p;
            let s = v.length_squared();
            if s < closest {
                second = closest;
                closest = s;
                tint = hash(k ^ 0xd93ab88d);
                axis = v;
            } else {
                second = second.min(s);
            }
        }
    }
    (second.sqrt() - closest.sqrt(), tint, axis)
}

fn grit(at: Vec2) -> [u8; 4] {
    let Vec2 { x, y: z } = at;
    let pool = field(x / 31., z / 26.);
    let fold = field((x + z * 0.4) * 0.12, z * 0.26);
    let vein = field((x - z * 0.23) * 0.34, z * 0.66);
    let grit = field(x * 1.81, z * 1.76) - 0.5;
    let joint = vec2(x * 0.048 + z * 0.013, z * 0.088 - x * 0.017)
        + vec2(pool * 0.38, fold * 0.108)
        + Vec2::splat(vein * 0.041 + grit * 0.023);
    let (gap, slab, tilt) = cleft(joint);
    let left = (x - 1051. + (z * 0.041).sin() * 10. - pool * 18.).abs();
    let right = (x - 1185. - (z * 0.03).sin() * 22. + pool * 29.).abs();
    let wet = 1. - ramp(2., 24., left.min(right) + fold * 8. - vein * 4.);
    let split = 1. - ramp(0.006, 0.048, gap);
    let arris = ramp(0.009, 0.033, gap) * (1. - ramp(0.034, 0.094, gap));
    let minerals = (fold - 0.5) * 0.19 + (vein - 0.5) * 0.18 + grit * 0.21;
    let shade = 0.50 + (slab - 0.5) * 0.107 + minerals - split * (0.145 + 0.11 * vein)
        + arris * (tilt.x - tilt.y) * 0.157;
    let runoff = vec3(0.69, 0.87, 0.86) * (1. - 0.14 * wet);
    let dry = vec3(1.10, 1.04, 0.94);
    let slab = shade * dry.lerp(runoff, wet);
    let leaf = ramp(
        0.68,
        0.88,
        pool * 0.67 + wet * 0.22 + fold * 0.28 + vein * 0.22 + split * 0.17 + grit * 0.10,
    );
    let moss = vec3(0.34, 0.419, 0.205) * (0.9 + minerals * 1.8 + vein * 0.25);
    let c = slab.lerp(moss, leaf * 0.86);
    [
        (c.x * 255.) as u8,
        (c.y * 255.) as u8,
        (c.z * 255.) as u8,
        255,
    ]
}

fn bake(size: u16) -> Vec<u8> {
    let step = vec2(310., 287.) / size as f32;
    let mut rgba = Vec::with_capacity(size as usize * size as usize * 4);
    for j in 0..size {
        let p = vec2(957., 23.) + step * vec2(0.5, j as f32 + 0.5);
        for i in 0..size {
            rgba.extend(grit(p + vec2(step.x * i as f32, 0.)));
        }
    }
    rgba
}

/// The same worn bands cross every cell. Keep the scanned cobbled
/// backing and its fine grain visible between the wet beds.
pub(super) fn lay(b: &mut Builder, low: bool) {
    b.flush();
    let prior = b.texture.take();
    if prior.is_some() {
        let size = if low { 512 } else { 768 };
        let map = Texture2D::from_rgba8(size, size, &bake(size));
        mipmap(&map, false);
        b.texture = Some(map);
    }
    let (nx, nz) = if low { (10, 10) } else { (16, 15) };
    let node = |i: u32, j: u32| {
        vec3(
            957. + 310. * i as f32 / nx as f32,
            0.54,
            23. + 287. * j as f32 / nz as f32,
        )
    };
    for i in 0..nx {
        for j in 0..nz {
            let q = [
                node(i, j),
                node(i, j + 1),
                node(i + 1, j + 1),
                node(i + 1, j),
            ];
            let opacity = q.map(|v| {
                let rim = (v.x - 957.).min(1267. - v.x).min(v.z - 23.).min(310. - v.z);
                let bank = super::storm::bank(v.x, v.z);
                let width = ramp(1.09, 0.74, bank).min(ramp(1., 22., rim));
                width * (0.71 + 0.2 * field(v.x * 0.031, v.z * 0.052))
            });
            if opacity.iter().all(|&a| a < 0.06) {
                continue;
            }
            b.poly(&q, WHITE);
            let n = b.vertices.len();
            for (v, a) in b.vertices[n - 4..].iter_mut().zip(opacity) {
                let at = v.position;
                v.uv = vec2((at.x - 957.) / 310., (at.z - 23.) / 287.);
                v.color[3] = (255. * a) as u8;
            }
        }
    }
    b.flush();
    b.texture = prior;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fracture_map_is_repeatable_with_dark_joints_and_a_pale_lip() {
        let pixels = bake(80);
        assert_eq!(pixels, bake(80));
        assert!(pixels.chunks_exact(4).all(|p| p[3] == 255));
        assert!(pixels.chunks_exact(4).any(|p| p[0] < 56));
        assert!(pixels.chunks_exact(4).any(|p| p[0] > 167));
        assert!(pixels.chunks_exact(4).any(|p| p[1] > p[2] + 26));
    }
}
