//! Late repairs to the old western cart lane. Let intact stone courses follow
//! drainage and doorways rather than scattering every detail evenly across town.
use super::*;
use std::f32::consts::{PI, TAU};

const BED: Color = Color::new(0.29, 0.28, 0.23, 1.);
const STONE: Color = Color::new(0.73, 0.72, 0.64, 1.);
const REPAIR: Color = Color::new(0.79, 0.75, 0.66, 1.);

pub(super) fn lane_repairs(granite: &mut Builder, low: bool) {
    // The two surviving stretches have different laying patterns. The last
    // course breaks into the dirt where carts leave the paved forecourt.
    for (start, end, center, offset, width, seed) in [
        (526., 591., 687., -8., 4.4, 117u32),
        (616., 740., 691., 13., 5.2, 445u32),
    ] {
        let rows = if low { 3 } else { 5 };
        for row in 0..rows {
            let v = (row as f32 - (rows as f32 - 1.) * 0.5) * width * 6. / rows as f32;
            let cross = 0.47 * width * 6. / rows as f32;
            let mut x = start + row as f32 * 1.69;
            let limit = end - 7. * (v.abs() / (width * 3.)).powi(2);
            let mut j = 0;
            while x + 2. < limit {
                let k = seed + row * 211 + j * 41;
                let step = (if low { 12.3 } else { 9.2 }) * (0.72 + 0.53 * hash(k));
                let next = (x + step).min(limit);
                let at = |x: f32, y: f32, side: f32| {
                    let t = (x - start) / (end - start);
                    vec3(x, y, center + t * offset + v + side)
                };
                let corners = [
                    at(x + 0.14, 0.665, -cross + hash(k + 7) * 0.69),
                    at(x + 0.28, 0.665, cross),
                    at(next - 0.11, 0.665, cross - hash(k + 9) * 0.58),
                    at(next - 0.19, 0.665, -cross),
                ];
                let tint = shade(
                    if row == 0 { STONE } else { REPAIR },
                    0.87 + 0.21 * hash(k + 18),
                );
                if !low && (row == 0 || row == rows - 1) && j % 2 == 0 {
                    let bevel = 0.7 + hash(k + 2) * 0.8;
                    let [a, b, c, d] = corners;
                    granite.poly(&[a + Vec3::Z * bevel, b, c, d, a + Vec3::X * bevel], tint);
                } else {
                    granite.poly(&corners, tint);
                }
                x = next;
                j += 1;
            }
        }
    }
}

pub(super) fn street_drains(granite: &mut Builder, low: bool) {
    // Distinct runs follow the actual shop frontages; gaps match side-lane
    // access and intact lintel stones bridge selected stretches. No mesh
    // point is high enough to read as a collision obstacle.
    for (start, end, z, slope, phase) in [
        (260., 454., 642., -5., 41u32),
        (514., 641., 640., 6., 97),
        (306., 622., 762., -6., 137),
        (656., 716., 756., -12., 181),
    ] {
        let n = ((end - start) / if low { 20.0_f32 } else { 12.4_f32 }).ceil() as u32;
        let at = |x: f32, y: f32, side: f32| {
            let s = (x - start) / (end - start);
            let meander = 2.4 * (s * PI).sin() - 1.25 * (s * TAU).sin();
            vec3(x, y, z + slope * s + meander + side)
        };
        let cut = |i: u32| {
            let t = i as f32 / n as f32;
            start + (end - start) * t + (hash(phase + i * 19) - 0.5) * 2.4 * (PI * t).sin()
        };
        for i in 0..n {
            let (x, next) = (cut(i), cut(i + 1));
            let k = phase + i * 73;
            let openness = |index: u32| {
                let t = index as f32 / n as f32;
                (6. * t.min(1. - t)).clamp(0., 1.)
            };
            // Dark silt, lime sidewalls and top course are joined, not
            // layered coplanar decals. Flared ends sink into the forecourt.
            let point = |edge: u32, height: f32, side: f32| {
                at(cut(edge), 0.562 + height * openness(edge), side)
            };
            for (l, h, r, g, c) in [
                (-2.9, 0.19, -1.4, 0.006, shade(BED, 1.24)),
                (-1.4, 0.006, 1.4, 0.006, BED),
                (1.4, 0.006, 2.9, 0.19, shade(BED, 1.41)),
            ] {
                granite.poly(
                    &[
                        point(i, h, l),
                        point(i, g, r),
                        point(i + 1, g, r),
                        point(i + 1, h, l),
                    ],
                    shade(c, 0.87 + hash(k + 5) * 0.25),
                );
            }
            for side in [-1., 1.] {
                let gap = 0.16 + hash(k + 25) * 0.27;
                let w = 5.1 + hash(k + 43) * 1.21;
                let h = 0.27 + hash(k + 50) * 0.106;
                let lip = at(x + gap, 0.562 + h * openness(i), side * 2.82);
                let lip1 = at(next - gap, 0.562 + h * openness(i + 1), side * 2.82);
                let rim = at(x + gap + 0.38, 0.562 + 0.184 * openness(i), side * w);
                let rim1 = at(
                    next - gap * 1.41,
                    0.562 + 0.184 * openness(i + 1),
                    side * (w - 0.22),
                );
                let c = shade(STONE, 0.81 + 0.26 * hash(k + 39 + (side > 0.) as u32));
                granite.poly(&[lip, rim, rim1, lip1], c);
                if !low && i % 3 == 0 {
                    granite.poly(
                        &[lip, lip1, lip1.with_y(0.562), lip.with_y(0.562)],
                        shade(c, 0.62),
                    );
                }
            }
            let is_cover = i % 7 == phase % 7 || (phase == 137 && i % 7 == 5);
            if i > 0 && i + 1 < n && is_cover {
                let step = (next - x) * 0.53;
                let a = at(x + step * 0.47, 0.96, -4.3);
                let b = at(x + step * 0.44, 0.96, 4.5);
                let c = at(x + step * 1.4, 0.96, 4.4);
                let d = at(x + step * 1.49, 0.96, -4.46);
                granite.poly(&[a, b, c, d], shade(REPAIR, 0.92));
                granite.poly(
                    &[a, b, b.with_y(0.741), a.with_y(0.741)],
                    shade(STONE, 0.52),
                );
            }
        }
    }
}
