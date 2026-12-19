//! Cloud Terrace. A real paved court follows the old Reed Road spur.
//! The upper gallery is built on the original pavilion foundation. Nothing
//! adds a collision surface or a fake door to the otherwise walkable plaza.
use super::{Builder, GOLD, INK, field, hash, highland, shade};
use macroquad::prelude::*;

const LIMESTONE: Color = Color::new(0.82, 0.77, 0.64, 1.);
const SLAB: Color = Color::new(0.68, 0.69, 0.63, 1.);
const SHALE: Color = Color::new(0.40, 0.49, 0.45, 1.);
const JADE: Color = Color::new(0.43, 0.62, 0.58, 1.);
const CEDAR: Color = Color::new(0.51, 0.34, 0.23, 1.);
const VERMILION: Color = Color::new(0.65, 0.31, 0.19, 1.);
const LIMEWASH: Color = Color::new(0.85, 0.77, 0.60, 1.);
const BRONZE: Color = Color::new(0.68, 0.48, 0.25, 1.);

pub(super) fn build(
    pave: &mut Builder,
    rock: &mut Builder,
    tile: &mut Builder,
    wood: &mut Builder,
    plain: &mut Builder,
    grass: &mut Builder,
    low: bool,
) {
    court(pave, rock, low);
    gallery(rock, tile, wood, plain, low);
    escarpment(rock, plain, grass, low);
    reservoir(rock, tile, wood, plain, low);
}

fn court(pave: &mut Builder, rock: &mut Builder, low: bool) {
    let road = [
        (713., 1590., 18.),
        (748., 1605., 19.),
        (776., 1642., 23.),
        (804., 1680., 26.),
        (818., 1698., 27.),
    ];
    super::super::street::ribbon(pave, &road, 0.54, SLAB, false);
    // A fan of larger dressed slabs instead of isolated little cobbles.
    // The tapered edge follows the bend, never the map grid.
    let row_count = if low { 8 } else { 12 };
    for i in 0..row_count {
        let k = i as f32 / row_count as f32;
        let z = 817. + i as f32 * 60. / row_count as f32;
        let long = 60. / row_count as f32 - 0.46;
        let left = 1675. + 10. * (k - 0.34).powi(2);
        let width = (1747. - left) / 6.;
        for j in 0..6 {
            let seed = 611 + i * 97 + j * 69;
            if j == 0 && i > row_count - 3 {
                continue;
            }
            let x = left + j as f32 * width;
            let inlay = i == 0 || j == 5;
            let tint = shade(if inlay { SHALE } else { SLAB }, 0.78 + 0.27 * hash(seed));
            let off = ((i % 2) as f32 - 0.5) * 0.95 + (hash(seed + 7) - 0.5) * 0.82;
            let x = (x + off).min(1746.7 - width);
            let y = 0.72 + hash(seed + 1) * 0.13;
            pave.poly(
                &[
                    vec3(x + 0.28, y, z + 0.32),
                    vec3(x + 0.44, y, z + long),
                    vec3(x + width - 0.35, y, z + long - 0.08),
                    vec3(x + width - 0.18, y, z + 0.45),
                ],
                tint,
            );
        }
    }
    // A broken border and the incised baseline of the terrace. All floor
    // pieces are below the eye/feet collision threshold and share the slope.
    for (i, z) in [818., 877.].into_iter().enumerate() {
        pave.rect(1683., z, 0.96, 64.0, 1.52, shade(LIMESTONE, 0.93));
        pave.rect(1690., z + 2.1, 0.89, 57., 0.62, shade(SHALE, 0.76));
        if i == 1 {
            pave.rect(1729., z + 2.8, 0.92, 18., 0.9, BRONZE);
        }
    }
    rock.block(
        vec3(1770., 3.5, 835.5),
        vec3(44.8, 8.0, 85.),
        shade(SHALE, 0.91),
    );
    rock.block(vec3(1770., 7.6, 835.5), vec3(44.0, 1.15, 85.2), LIMESTONE);
    for row in 0..2 {
        for j in 0..if low { 7 } else { 11 } {
            let gap = 80. / if low { 7. } else { 11. };
            rock.block(
                vec3(
                    1748.55 + row as f32 * 0.4,
                    1.58 + row as f32 * 2.58,
                    796. + gap * (j as f32 + 0.48),
                ),
                vec3(1.62, 2.35, gap - 0.45),
                shade(SLAB, 0.77 + hash(j + row * 73) * 0.28),
            );
        }
    }
}
fn collar(b: &mut Builder, x: f32, z: f32, y: f32, lo: f32, hi: f32, rise: f32, c: Color) {
    let v = |i, h, r| {
        let a = (i as f32 + 0.5) * std::f32::consts::TAU / 8.;
        vec3(x + r * a.cos(), h, z + r * a.sin())
    };
    for i in 0..8 {
        b.poly(
            &[
                v(i, y, lo),
                v(i + 1, y, lo),
                v(i + 1, y + rise, hi),
                v(i, y + rise, hi),
            ],
            shade(c, 0.90 + 0.026 * (i % 4) as f32),
        );
    }
}
fn roof(tile: &mut Builder, wood: &mut Builder, center: Vec3, span: Vec2, rise: f32, low: bool) {
    let at = |u: f32, t: f32| {
        // Long cedar ridge; the end rafters recede towards the spine.
        // Lift at the corners avoids pointed "wizard-hat" silhouettes.
        let curl = u.abs().powi(5) * (1. - t.abs()).max(0.) * 0.18;
        let lip = (t.abs().powi(5) * u.abs().powi(4)) * rise * 0.31;
        center
            + vec3(
                t * span.x,
                rise * (1. - t.abs()).powf(1.46) + lip + rise * curl,
                u * span.y,
            )
    };
    let count = if low { 7 } else { 12 };
    let rows = [-1., -0.74, -0.43, 0., 0.43, 0.74, 1.];
    for i in 0..count {
        let a = -1. + 2. * i as f32 / count as f32;
        let b = -1. + 2. * (i + 1) as f32 / count as f32;
        for j in 0..rows.len() - 1 {
            let q = [
                at(a, rows[j]),
                at(b, rows[j]),
                at(b, rows[j + 1]),
                at(a, rows[j + 1]),
            ];
            let c = if j == 0 || j == 5 { JADE } else { SHALE };
            tile.poly(
                &q,
                shade(c, 0.84 + hash(i as u32 * 51 + j as u32 * 37 + 75) * 0.22),
            );
        }
        for s in [-1., 1.] {
            let q = at(a, s);
            let r = at(b, s);
            wood.poly(
                &[q, r, r - Vec3::Y * 1.72, q - Vec3::Y * 1.72],
                shade(CEDAR, 0.85),
            );
        }
    }
    // Gable cheeks and a semi-cylindrical ridge course.
    for end in [-1., 1.] {
        for pair in rows.windows(2) {
            let a = at(end, pair[0]);
            let b = at(end, pair[1]);
            wood.poly(&[a, a - Vec3::Y * 2.1, b - Vec3::Y * 2.1, b], VERMILION);
        }
    }
    for (i, start) in [-1., -0.5, 0., 0.5].into_iter().enumerate() {
        let end = start + 0.5;
        let a = at(start, 0.) + Vec3::Y * 0.5;
        let b = at(end, 0.) + Vec3::Y * 0.5;
        let width = Vec3::X * 1.7;
        let cap = Vec3::Y * (1.36 + if i == 0 || i == 3 { 0.35 } else { 0. });
        tile.poly(&[a - width, b - width, b + cap, a + cap], shade(JADE, 1.04));
        tile.poly(&[a + cap, b + cap, b + width, a + width], shade(JADE, 0.88));
    }
}
fn gallery(
    rock: &mut Builder,
    tile: &mut Builder,
    wood: &mut Builder,
    plain: &mut Builder,
    low: bool,
) {
    let x = 1752.;
    for (i, z) in [800., 822., 849., 871.].into_iter().enumerate() {
        collar(rock, x, z, 7.5, 3.25, 2.59, 2.9, LIMESTONE);
        collar(
            wood,
            x,
            z,
            10.4,
            1.84,
            1.49,
            27.,
            if i == 1 || i == 2 { VERMILION } else { CEDAR },
        );
        wood.block(vec3(x, 36., z), vec3(6.6, 3.2, 5.0), CEDAR);
        for sign in [-1., 1.] {
            if !(800. ..872.).contains(&(z + sign * 5.)) {
                continue;
            }
            wood.poly(
                &[
                    vec3(x - 0.95, 29., z),
                    vec3(x - 0.95, 35., z + sign * 6.2),
                    vec3(x - 0.95, 36.4, z + sign * 4.2),
                    vec3(x - 0.95, 31.6, z),
                ],
                shade(VERMILION, 0.9),
            );
        }
    }
    wood.block(vec3(x + 0.25, 39.8, 835.5), vec3(6.4, 5.9, 78.), CEDAR);
    wood.block(vec3(1785., 37., 835.5), vec3(7., 4., 79.), CEDAR);
    // The shadowed back wall is set well behind the columns. An amber
    // inner screen sits on a separate plane, leaving an open-front gallery.
    rock.block(
        vec3(1788., 19.4, 835.5),
        vec3(4.5, 22.6, 75.5),
        shade(LIMEWASH, 0.79),
    );
    wood.block(
        vec3(1784.2, 19.7, 835.5),
        vec3(1.9, 18.3, 44.),
        shade(INK, 0.88),
    );
    for i in 0..if low { 9 } else { 13 } {
        let z = 815. + i as f32 * 42. / if low { 8. } else { 12. };
        wood.block(
            vec3(1782.8, 19.4, z),
            vec3(0.95, 18.9, 0.88),
            shade(BRONZE, 0.88),
        );
    }
    for y in [11., 16., 22., 28.] {
        wood.block(vec3(1782.2, y, 835.5), vec3(0.81, 0.70, 45.1), VERMILION);
    }
    roof(
        tile,
        wood,
        vec3(1768., 43.0, 835.5),
        vec2(28.6, 46.),
        12.0,
        low,
    );
    // A narrower upper lantern gallery raises a clear second roofline.
    // Its support volume sits within the pavilion’s real camera bounds.
    rock.block(
        vec3(1772., 53.9, 835.5),
        vec3(21., 11.4, 45.),
        shade(LIMEWASH, 0.91),
    );
    for z in [816., 829., 842., 855.] {
        wood.block(vec3(1760.8, 55.9, z), vec3(1.5, 7.0, 9.5), shade(INK, 1.12));
        wood.block(vec3(1760.1, 55.9, z), vec3(0.54, 7.1, 0.94), BRONZE);
    }
    wood.block(vec3(1772., 60.5, 835.5), vec3(25., 2.2, 52.), VERMILION);
    roof(
        tile,
        wood,
        vec3(1772., 62.0, 835.5),
        vec2(20.3, 31.6),
        10.6,
        low,
    );
    // Two separate paper lamps; leave the center as an uninterrupted view.
    let surface = plain.surface;
    plain.surface = -63.;
    for z in [807.0, 864.0] {
        wood.block(vec3(1751.55, 35.2, z), vec3(0.55, 5.1, 0.55), CEDAR);
        collar(plain, 1751.55, z, 28.5, 1.88, 2.23, 1.28, GOLD);
        collar(
            plain,
            1751.55,
            z,
            29.78,
            2.23,
            1.78,
            2.54,
            shade(GOLD, 1.04),
        );
        wood.block(
            vec3(1751.55, 28.1, z),
            vec3(3.1, 0.58, 3.1),
            shade(BRONZE, 0.8),
        );
    }
    plain.surface = surface;
}
fn escarpment(rock: &mut Builder, water: &mut Builder, grass: &mut Builder, low: bool) {
    // Exposed, staggered bedding just outside the playable world. At the foot
    // the join sinks into existing terrain; the upper ridges remain distinct.
    let sections = if low { 6 } else { 9 };
    let mut cap = [Vec3::ZERO; 10];
    for i in 0..=sections {
        let t = i as f32 / sections as f32;
        let z = 888. + 86. * t;
        let drift = 4.5 * (t * 6.7).sin() + 2.5 * field(z / 31., 18.7);
        let shoulder = 0.63 + 0.37 * (t * std::f32::consts::PI).sin();
        let breaks = 0.75 + 0.25 * (t * 12.4 + 0.73).cos();
        let high = (65. + 60. * field(z / 36., 22.7) + 13. * (t * 9.6).sin()) * shoulder * breaks;
        cap[i] = vec3(1817. + drift, high, z);
    }
    let layer = |i: usize, j: usize| {
        let c = cap[i];
        let (x, y, turn) = [
            (-10., 0., 0.),
            (-9., 0.32, 1.1),
            (-2.8, 0.39, -0.78),
            (-0.7, 0.73, 1.24),
            (4.45, 0.79, 0.65),
            (0., 1., 0.),
        ][j];
        let tilt = if j == 0 || j == 5 {
            0.
        } else {
            (hash((i * 17 + j * 31 + 400) as u32) - 0.5) * 6.2
        };
        vec3(
            (c.x + x + (i as f32 * 1.39).sin() * turn + tilt).max(1801.2),
            c.y * y,
            c.z + 1.3 * (j as f32 * 0.75).sin() * (i as f32 * 1.9).sin(),
        )
    };
    for i in 0..sections {
        for j in 0..5 {
            let [a, b, c, d] = [
                layer(i, j),
                layer(i + 1, j),
                layer(i + 1, j + 1),
                layer(i, j + 1),
            ];
            let shade_factor =
                [0.82, 0.74, 1.03, 0.78, 1.06][j] * (0.90 + 0.23 * hash(i as u32 * 31 + 628));
            // Face the open valley. Inverted winding made the whole cut
            // read as a black wall when inspected in native gameplay.
            rock.poly_marked(&[a, b, c, d], shade(SLAB, shade_factor), -34.);
        }
        let a = cap[i];
        let b = cap[i + 1];
        let top = |p: Vec3| p + vec3(29., -8.2, 0.);
        rock.poly_marked(&[a, b, top(b), top(a)], shade(SHALE, 1.05), -34.);
        for k in 0..if low { 2 } else { 4 } {
            let p = a.lerp(b, hash(i as u32 * 61 + k + 5)) + vec3(9. + 7. * hash(k + 21), -2.7, 0.);
            let width = 3.5 + 3. * hash(k + i as u32 * 81);
            highland::leaves(
                grass,
                p,
                vec3(0.3, 0., 0.88) * width,
                vec3(0.43, 0.88, 0.11) * width,
                shade(JADE, 0.62 + 0.19 * hash(k + 37)),
                true,
            );
        }
    }
    // Two spring-fed ribbons descend the exposed face, widening on each
    // outward bed. The sections follow the real rock mesh rather than a
    // floating rectangle; the water shader scrolls across these faces.
    let rock_at = |u: f32, j: usize| {
        let col = (u * sections as f32).clamp(0., sections as f32 - 0.001);
        let i = col.floor() as usize;
        layer(i, j).lerp(layer(i + 1, j), col.fract())
    };
    for (track, width, first) in [(0.58, 0.051, 5), (0.42, 0.019, 4)] {
        let at = |j: usize, t: f32, lift: f32| {
            let drift = [0.022, 0.002, -0.014, -0.004, 0.007, -0.004][j];
            let spread = [1.89, 1.38, 1.12, 0.87, 0.79, 0.75][j];
            let p = rock_at(track + drift + (t - 0.5) * width * spread * 2., j);
            vec3((p.x - lift).max(1801.04), p.y + 0.25, p.z)
        };
        for j in 0..first {
            // Dark wet substrate extends beyond the sheet. The sheet
            // itself has irregular, separate slim glints at the crest.
            rock.poly_marked(
                &[
                    at(j, -0.39, 0.18),
                    at(j, 1.39, 0.18),
                    at(j + 1, 1.39, 0.18),
                    at(j + 1, -0.39, 0.18),
                ],
                shade(SHALE, 0.68),
                -34.,
            );
            let cuts: &[f32] = if low {
                &[0., 0.29, 0.76, 1.]
            } else {
                &[0., 0.12, 0.24, 0.47, 0.62, 0.82, 1.]
            };
            for (row, pair) in cuts.windows(2).enumerate() {
                let shade_amount = [0.70, 0.89, 1.05, 0.82, 1.0, 0.69][row];
                water.poly_marked(
                    &[
                        at(j, pair[0], 3.75),
                        at(j, pair[1], 3.75),
                        at(j + 1, pair[1], 3.75),
                        at(j + 1, pair[0], 3.75),
                    ],
                    shade(Color::new(0.41, 0.53, 0.55, 1.), shade_amount),
                    -64.,
                );
            }
        }
    }
    // Stepped end returns make the mass read as rock rather than a thin
    // flat strip when walking around the southern edge of the pavilion.
    for i in [0, sections] {
        for j in 0..5 {
            let a = layer(i, j);
            let d = layer(i, j + 1);
            let out = |p: Vec3| p + vec3(26.0 + 1.1 * j as f32, -1.1 * j as f32, 0.);
            let face = if i == 0 {
                [a, d, out(d), out(a)]
            } else {
                [out(a), out(d), d, a]
            };
            rock.poly_marked(&face, shade(SLAB, 0.72 + j as f32 * 0.042), -34.);
        }
    }
}
/// The spring works are beyond the existing playable boundary; the old path
/// and the collision envelope stay fixed. Both springs feed the same cistern.
fn reservoir(
    rock: &mut Builder,
    tile: &mut Builder,
    wood: &mut Builder,
    water: &mut Builder,
    low: bool,
) {
    let (x, z) = (1841., 934.);
    // Angled foundation reads as real retaining masonry from the terrace.
    for (bottom, top, inset, lighter) in [(55., 73., 0., false), (73., 91., 2.8, true)] {
        let l = x - 22. + inset;
        let back = x + 20.;
        let a = z - 20. + inset * 0.48;
        let b = z + 20. - inset * 0.48;
        let front = |u: f32, y: f32| vec3(l + (y - bottom) * 0.14, y, a + u * (b - a));
        let count = if low { 5 } else { 8 };
        for i in 0..count {
            let step = 1. / count as f32;
            let u = i as f32 * step;
            rock.poly_marked(
                &[
                    front(u + 0.005, bottom),
                    front(u + step - 0.005, bottom),
                    front(u + step - 0.005, top),
                    front(u + 0.005, top),
                ],
                shade(
                    if lighter { SLAB } else { SHALE },
                    0.87 + 0.17 * hash(i + bottom as u32),
                ),
                -34.,
            );
        }
        for side in [0., 1.] {
            let a = front(side, bottom);
            let b = front(side, top);
            let c = vec3(back, top, b.z);
            let d = vec3(back, bottom, a.z);
            let quad = if side == 0. {
                [a, b, c, d]
            } else {
                [d, c, b, a]
            };
            rock.poly_marked(&quad, SHALE, -34.);
        }
    }
    rock.block(
        vec3(x + 0.5, 91., z),
        vec3(38., 2.6, 42.),
        shade(LIMESTONE, 0.87),
    );
    rock.block(
        vec3(x + 1.8, 98., z),
        vec3(24., 12., 33.),
        shade(LIMEWASH, 0.83),
    );
    for dz in [-8.5, 8.5] {
        wood.block(
            vec3(x - 10.45, 98.6, z + dz),
            vec3(0.9, 8.8, 9.8),
            shade(INK, 0.87),
        );
        for rail in [-2.8, 0., 2.8] {
            wood.block(
                vec3(x - 11., 98.6, z + dz + rail),
                vec3(0.48, 7.4, 0.40),
                CEDAR,
            );
        }
    }
    for dz in [-17.1, 0., 17.1] {
        wood.block(
            vec3(x - 11.9, 98.7, z + dz),
            vec3(2., 14.4, 1.5),
            shade(CEDAR, 0.86),
        );
    }
    roof(
        tile,
        wood,
        vec3(x + 0.6, 105., z),
        vec2(17.4, 21.8),
        11.2,
        low,
    );

    // Dark water below pale coping; rock lip partly hides the far edge.
    let (cx, cz, y) = (1812.7, 931.5, 1.17);
    let ellipse = |i: usize, rx: f32, rz: f32, h: f32| {
        let a = i as f32 * std::f32::consts::TAU / 16.;
        vec3(cx + rx * a.cos(), h, cz + rz * a.sin())
    };
    for i in 0..16 {
        let j = (i + 1) % 16;
        let a = ellipse(i, 9.2, 22., y);
        let b = ellipse(j, 9.2, 22., y);
        let c = ellipse(i, 11.1, 24., y + 0.76);
        let d = ellipse(j, 11.1, 24., y + 0.76);
        let e = ellipse(i, 11.45, 24.25, 0.13);
        let f = ellipse(j, 11.45, 24.25, 0.13);
        let tint = shade(SLAB, 0.84 + hash(i as u32 + 11) * 0.24);
        water.poly_marked(
            &[vec3(cx, y, cz), b, a],
            Color::new(0.28, 0.38, 0.39, 1.),
            -65.,
        );
        rock.poly(&[a, b, d, c], tint);
        rock.poly(&[c, d, f, e], shade(tint, 0.89));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::{
        navigation,
        world::{BRIDGE_Z, Point, REED_ENTRY, SILVERPASS_FOOT, SILVERPASS_LOOKOUT, walkable},
    };
    #[test]
    fn court_is_walkable_and_only_obstructs_the_real_pavilion() {
        for low in [true, false] {
            let [mut pave, mut rock, mut tile, mut wood, mut plain, mut grass] =
                std::array::from_fn(|_| Builder::new());
            build(
                &mut pave, &mut rock, &mut tile, &mut wood, &mut plain, &mut grass, low,
            );
            let (x0, z0, x1, z1) = SILVERPASS_FOOT;
            let mut triangles = 0;
            for m in [pave, rock, tile, wood, plain, grass]
                .into_iter()
                .flat_map(Builder::finish)
            {
                triangles += m.indices.len() / 3;
                for v in m.vertices {
                    let p = v.position;
                    assert!(p.is_finite() && v.normal.is_finite());
                    if p.x <= x1 && p.y > 2.57 && p.y < 40. {
                        assert!(
                            p.x > x0 && p.z > z0 && p.z < z1,
                            "solid outside collision: {p:?}"
                        );
                    }
                    if p.y >= 40. {
                        assert!(
                            super::super::REED_CLEARANCE
                                .iter()
                                .any(|&(a, b, c, d, h)| (a..=c).contains(&p.x)
                                    && (b..=d).contains(&p.z)
                                    && p.y <= h),
                            "camera has no bound for {p:?}"
                        );
                    }
                }
            }
            eprintln!("Silverpass pavilion: low={low}, {triangles} triangles");
            assert!(
                triangles < if low { 1920 } else { 2700 },
                "too many triangles: {triangles}"
            );
        }
        assert!(walkable(SILVERPASS_LOOKOUT));
        assert!(!walkable(Point::new(1757., 836.)));
        for from in [REED_ENTRY, Point::new(1660., BRIDGE_Z)] {
            let net = navigation::plan(from, SILVERPASS_LOOKOUT).expect("actual atlas route");
            assert_eq!(net.last().copied(), Some(SILVERPASS_LOOKOUT));
            assert!(net.iter().all(|p| walkable(*p)));
        }
    }
}
