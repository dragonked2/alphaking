//! Abandoned brick kiln, with low stonework that leaves world collision intact.
use super::{Builder, hash, shade};
use lantern_vale::kiln::{EAST, HEARTH, LEDGER, WEST};
use macroquad::prelude::*;
const STONE: Color = Color::new(0.65, 0.61, 0.49, 1.);
const ASH: Color = Color::new(0.40, 0.39, 0.34, 1.);
const BRICK: Color = Color::new(0.69, 0.46, 0.34, 1.);
const BRASS: Color = Color::new(0.52, 0.47, 0.29, 1.);
const PATINA: Color = Color::new(0.30, 0.43, 0.37, 1.);
const PAPER: Color = Color::new(0.77, 0.68, 0.51, 1.);
const SOOT: Color = Color::new(0.17, 0.13, 0.11, 1.);
pub(super) fn clearing(x: f32, z: f32) -> bool {
    (x - HEARTH.x).abs() < 92. && (z - HEARTH.z).abs() < 73.
        || (x - LEDGER.x).abs() < 26. && (z - LEDGER.z).abs() < 28.
}
pub(super) fn dress(stone: &mut Builder, wood: &mut Builder, trim: &mut Builder, low: bool) {
    let x = HEARTH.x;
    let z = HEARTH.z;
    let n = if low { 12 } else { 28 };
    let polar = |i: usize, r: f32, y: f32| {
        let a = i as f32 * std::f32::consts::TAU / n as f32;
        vec3(x + r * a.sin(), y, z + r * a.cos())
    };
    // Curved firing bed: broken flagstone segments and two reclaimed clay
    // courses built as surfaces, not decals or a depth-equal overlay.
    for i in 0..n {
        let shade_at = |c| shade(c, 0.78 + hash(i as u32 * 31 + 4) * 0.39);
        stone.poly(
            &[
                vec3(x, 0.28, z),
                polar(i, 42., 0.28),
                polar(i + 1, 42., 0.28),
            ],
            shade_at(ASH),
        );
        for (a, b, c) in [(42., 48., BRICK), (48., 54., ASH), (54., 68., STONE)] {
            stone.poly(
                &[
                    polar(i, a, 0.33),
                    polar(i, b, 0.33),
                    polar(i + 1, b, 0.33),
                    polar(i + 1, a, 0.33),
                ],
                shade_at(c),
            );
        }
    }
    // Remnant brick stacks are entirely inside registered collision boxes.
    for (i, (a, b, c, d)) in lantern_vale::kiln::solids().into_iter().take(3).enumerate() {
        let x = (a + c) * 0.5;
        let z = (b + d) * 0.5;
        let wide = c - a;
        let deep = d - b;
        let rows = if i == 0 { 5 } else { 3 };
        for j in 0..rows {
            let shrink = j as f32 * 0.76;
            let rock = shade(BRICK, 0.76 + hash((i * 23 + j * 11) as u32) * 0.36);
            stone.block(
                vec3(x, 2.9 + j as f32 * 5.8, z),
                vec3(wide - shrink, 5.8, deep - shrink),
                rock,
            );
            stone.block(
                vec3(x, 5.65 + j as f32 * 5.8, z),
                vec3(wide - shrink, 0.33, deep - shrink),
                shade(ASH, 0.83),
            );
        }
        let top = rows as f32 * 5.8;
        stone.block(
            vec3(x, top + 0.69, z),
            vec3(wide - 3., 1.4, deep - 2.7),
            STONE,
        );
        trim.block(
            vec3(x, top + 1.42, z),
            vec3(wide * 0.53, 0.18, deep * 0.55),
            SOOT,
        );
    }
    // A shallow visual channel between the sluice heads and the main firing bed.
    for p in [WEST, EAST] {
        let west = p.x < x;
        let edge = if west { p.x } else { x + 46. };
        let width = if west { x - 46. - p.x } else { p.x - x - 46. };
        stone.rect(edge, p.z - 3.1, 0.49, width, 6.2, SOOT);
        for s in [-1., 1.] {
            stone.rect(edge, p.z + s * 3.4 - 0.43, 0.54, width, 0.86, STONE);
        }
        let l = vec3(p.x, 0., p.z - 20.);
        stone.block(l + Vec3::Y * 4.9, vec3(13., 9.8, 13.), STONE);
        wood.block(l + Vec3::Y * 9.6, vec3(4.6, 15.5, 4.6), SOOT);
        trim.block(l + vec3(0., 15., 3.), vec3(7.2, 2.3, 6.4), BRASS);
        let center = l + vec3(0., 15., 5.3);
        let sides = if low { 10 } else { 18 };
        let at = |i: usize, r: f32| {
            let a = i as f32 * std::f32::consts::TAU / sides as f32;
            center + vec3(a.sin() * r, a.cos() * r, 0.)
        };
        for j in 0..sides {
            trim.poly_marked(
                &[at(j, 6.6), at(j + 1, 6.6), at(j + 1, 5.5), at(j, 5.5)],
                PATINA,
                -27.,
            );
        }
        trim.block(center, vec3(11., 1.05, 0.48), BRASS);
        trim.block(center, vec3(1.0, 11., 0.50), BRASS);
    }
    let d = vec3(LEDGER.x, 0., LEDGER.z - 19.);
    stone.block(d + Vec3::Y * 2., vec3(26., 4., 12.), STONE);
    for s in [-1., 1.] {
        wood.block(d + vec3(s * 10., 8.5, 0.), vec3(3., 15., 5.), SOOT);
    }
    wood.block(d + Vec3::Y * 16.6, vec3(27., 3.2, 13.4), shade(BRICK, 0.68));
    let p = |x, y, z| d + vec3(x, y, z);
    trim.poly(
        &[
            p(-9., 18.3, 6.),
            p(9., 18.3, 6.),
            p(9., 21., -5.),
            p(-9., 21., -5.),
        ],
        PAPER,
    );
    for j in 0..4 {
        let z = 4.3 - j as f32 * 2.35;
        let y = 18.4 + (6. - z) * 2.7 / 11.;
        trim.poly(
            &[
                p(-7.6, y, z),
                p(7.0 - j as f32 * 0.9, y, z),
                p(6.8 - j as f32 * 0.9, y + 0.07, z - 0.31),
                p(-7.7, y + 0.07, z - 0.31),
            ],
            SOOT,
        );
    }
}
