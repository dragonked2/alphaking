//! The Bellows Court. The workshop and daylight Warden share one physical kiln:
//! its exhausts never leave the existing hall's collision footprint, and the
//! hearthstones, cooling channels and scorched casting bed stay below all tells.
use super::{Builder, hash, shade};
use lantern_vale::world::{BUILDINGS, CAMP, COURT_BRAZIERS};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const GREY: Color = Color::new(0.79, 0.81, 0.80, 1.);

const BRASS: Color = Color::new(0.63, 0.47, 0.24, 1.);

const DEEP: Color = Color::new(0.095, 0.085, 0.073, 1.);

pub(super) fn clearing(x: f32, z: f32) -> bool {
    (x - CAMP.x).hypot(z - CAMP.z) < 155.
}

#[allow(clippy::too_many_arguments)]
pub(super) fn dress(
    stone: &mut Builder,
    brick: &mut Builder,
    wood: &mut Builder,
    tile: &mut Builder,
    lime: &mut Builder,
    trim: &mut Builder,
    rock: &mut Builder,
    low: bool,
    bond_trial: bool,
) {
    let scales = (stone.tiling, brick.tiling, wood.tiling, tile.tiling);
    stone.tiling = 116.;
    brick.tiling = 54.;
    wood.tiling = 50.;
    tile.tiling = 45.;
    quarry(rock, low);
    if bond_trial {
        super::bondring::floor(stone, brick, trim, rock, low);
    } else {
        hearth(stone, brick, trim, rock, low);
    }
    for p in COURT_BRAZIERS {
        furnace(brick, trim, vec3(p.x, 0., p.z), low);
    }
    foundry(brick, wood, tile, lime, trim, low);
    (stone.tiling, brick.tiling, wood.tiling, tile.tiling) = scales;
}

// Broad saw cuts, recessed shelves and spalled faces framing the tree line.
// This vertical scenery only lives past the world's north boundary.
fn quarry(rock: &mut Builder, low: bool) {
    let blocks = if low { 16 } else { 30 };
    // Use shared edge samples so cracks between the strata never reveal sky.
    let q = |i: u32, j: u32| {
        let x = 974. + 878. * i as f32 / blocks as f32;
        let shoulder = ((x - 970.) / 170.).clamp(0., 1.);
        let peak = (108. + 40. * (x * 0.024).sin() + 23. * (x * 0.047).sin() + 33. * hash(i + 331))
            * shoulder
            + 12.;
        let z = 3. + 17. * hash(i + 53);
        let (y, d) = [
            (-8., 0.),
            (0.23 * peak, -13.),
            (0.27 * peak, -32.),
            (0.68 * peak, -43.),
            (0.71 * peak, -64.),
            (peak, -92.),
            (peak * 0.76, -133.),
        ][j as usize];
        vec3(
            x + 12. * hash(i * 38 + j * 9) + d * 0.25,
            y + 5. * hash(i * 29 + j * 5),
            z + d - 20. * hash(i * 57 + j * 17),
        )
    };
    for i in 0..blocks {
        for j in 0..6 {
            let tint = match j {
                1 | 3 | 5 => Color::new(0.65, 0.75, 0.58, 1.),
                _ => GREY,
            };
            let tint = shade(tint, 0.65 + 0.37 * hash(i * 43 + j));
            let [a, b, c, d] = [q(i, j), q(i + 1, j), q(i + 1, j + 1), q(i, j + 1)];
            rock.poly_marked(&[a, b, c], tint, -1.);
            rock.poly_marked(&[a, c, d], shade(tint, 0.92), -1.);
        }
    }
}

const COPPER: Color = Color::new(0.67, 0.37, 0.16, 1.);
const FIRE: Color = Color::new(1., 0.42, 0.065, 1.);
const CHAR: Color = Color::new(0.17, 0.155, 0.15, 1.);
const LAVA: f32 = -17.;
const BASALT: f32 = -16.;
const BRONZE: f32 = -27.;
const IRON: f32 = -29.;
const CAST: Color = Color::new(0.37, 0.32, 0.29, 1.);
const KILN: Color = Color::new(0.61, 0.50, 0.44, 1.);
const SMUT: Color = Color::new(0.42, 0.43, 0.43, 1.);
const COAL: Color = Color::new(0.077, 0.061, 0.053, 1.);
fn panel(b: &mut Builder, p: Vec3, w: f32, h: f32, c: Color) {
    let x = Vec3::X * w * 0.5;
    let y = Vec3::Y * h * 0.5;
    b.poly(&[p - x - y, p + x - y, p + x + y, p - x + y], c);
}

// Cast-iron exhaust bells with a chipped brick taper. The open crown is also
// the source of the workshop smoke. No bright flames are painted onto the sky.
fn stack(brick: &mut Builder, trim: &mut Builder, p: Vec3, low: bool) {
    let n = if low { 8 } else { 12 };
    let at = |i: u32, y: f32, r: f32| {
        let a = i as f32 * TAU / n as f32;
        p + vec3(r * a.cos(), y, r * a.sin())
    };
    for i in 0..n {
        let patch = |a, b, c, d| [at(i, a, b), at(i + 1, a, b), at(i + 1, c, d), at(i, c, d)];
        for (a, r, b, s, tint) in [(63., 23., 87., 14., KILN), (87., 14., 109., 13., GREY)] {
            brick.poly(&patch(a, r, b, s), shade(tint, 0.77 + hash(i + 76) * 0.19));
        }
        for (a, r, b, s, tint) in [
            (72., 21., 76., 20., CAST),
            (86., 15., 90., 15., BRASS),
            (100., 14., 103., 14., CAST),
            (108., 13., 114., 17., CAST),
            (114., 17., 117., 17., BRASS),
            (117., 17., 117., 11., COPPER),
            (117., 11., 105., 10., CHAR),
        ] {
            trim.poly_marked(&patch(a, r, b, s), tint, IRON);
        }
        trim.poly_marked(
            &[at(i, 107., 11.), at(i + 1, 107., 11.), p + Vec3::Y * 106.],
            FIRE,
            -6.,
        );
        if i % 2 == 0 {
            let latch = at(i, 117.6, 14.);
            trim.block(latch, vec3(2., 4.8, 2.), CAST);
        }
        if !low {
            trim.poly_marked(
                &patch(108.1, 13.72, 109.4, 14.13),
                shade(COPPER, 1.16),
                LAVA,
            );
        }
    }
}

// Real negative space between a brick mouth, iron lip, the angled inner wall
// and a grate twelve units behind the teeth. The ash doors never open onto an
// unwalkable path: the bright internal surface is behind a continuous grate.
fn iris(brick: &mut Builder, b: &mut Builder, p: Vec3, low: bool) {
    let n = if low { 24 } else { 40 };
    let arc = |a: f32, r: f32, z: f32| p + vec3(r * a.cos(), r * a.sin(), z);
    for i in 0..n {
        let a = i as f32 * TAU / n as f32;
        let q = (i + 1) as f32 * TAU / n as f32;
        let strip = |r, h, d, z| [arc(a, r, h), arc(q, r, h), arc(q, d, z), arc(a, d, z)];
        let amount = 0.77 + hash(i + 35) * 0.28;
        brick.poly(&strip(49., -17., 46., 0.), shade(KILN, amount));
        brick.poly(&strip(46., 0., 39., 3.), shade(GREY, amount));
        b.poly_marked(&strip(39., 3., 36., 4.2), shade(CAST, amount), IRON);
        b.poly_marked(&strip(36., 4.2, 34., 3.6), shade(COPPER, amount), BRONZE);
        b.poly_marked(&strip(34., 3.6, 29., -4.), CHAR, IRON);
        b.poly_marked(&strip(29., -4., 27., -4.85), FIRE, LAVA);
        b.poly_marked(&strip(27., -4.85, 24., -12.), shade(COPPER, 0.65), IRON);
        // Ember centre gradients through each bar, fading to garnet near the rim.
        b.poly_marked(
            &[arc(a, 24.4, -12.6), arc(q, 24.4, -12.6), p - Vec3::Z * 12.7],
            Color::new(0.72, 0.13, 0.044, 1.),
            -6.,
        );
        let end = b.vertices.len();
        b.vertices[end - 1].color = Color::new(1., 0.80, 0.16, 1.).into();
        if i % 2 == 0 {
            let a = arc(a, 42.4, 1.72);
            let x = Vec3::X * 2.1;
            let y = Vec3::Y * 2.1;
            let head = a + Vec3::Z * 2.74;
            for (s, t) in [(x, y), (y, -x), (-x, -y), (-y, x)] {
                b.poly_marked(&[a + s, a + t, head], BRASS, BRONZE);
            }
        }
        if !low {
            b.poly_marked(
                &[
                    arc(a, 45.4, 0.54),
                    arc(a + 0.011, 45.4, 0.54),
                    arc(a + 0.011, 39.5, 3.17),
                    arc(a, 39.5, 3.17),
                ],
                CHAR,
                IRON,
            );
            b.poly_marked(
                &strip(31.2, -0.16, 30.7, -0.62),
                shade(COPPER, 1.12),
                BRONZE,
            );
        }
    }
    for j in -4..=4 {
        let x = j as f32 * 5.78;
        let reach = (28.1 * 28.1 - x * x).sqrt();
        let at = p + vec3(x, 0., -7.);
        b.block(at, vec3(2.62, reach * 2., 3.56), shade(CHAR, 0.73));
        if !low {
            panel(b, at + vec3(0.95, 0., 1.91), 0.63, reach * 1.85, COPPER);
        }
    }
    for s in [-1., 1.] {
        b.block(p + vec3(0., s * 12., -4.72), vec3(51., 2.35, 3.1), CAST);
        let a = arc(if s > 0. { 0. } else { PI }, 44., 4.);
        b.block(a, vec3(13., 12., 6.), CHAR);
        b.block(a + Vec3::Z * 3., vec3(9.3, 7.6, 1.7), BRASS);
        b.block(a + Vec3::Z * 4., vec3(5., 3., 1.4), DEEP);
    }
}

// Corrugated air channels between heat-darkened brick piers. The repeating
// herringbone baffles are individually tilted to reveal a little ember light.
fn flue(brick: &mut Builder, b: &mut Builder, p: Vec3, low: bool) {
    let n = if low { 6 } else { 9 };
    brick.block(p - Vec3::Z * 8., vec3(33., 65., 15.), SMUT);
    let corner = |x: f32, y: f32| p + vec3(x, y, 0.18);
    b.poly_marked(
        &[
            corner(-11., -23.),
            corner(11., -23.),
            corner(11., 24.),
            corner(-11., 24.),
        ],
        shade(FIRE, 0.86),
        -6.,
    );
    for dir in [-1., 1.] {
        b.block(p + vec3(dir * 12., 0., 1.), vec3(3., 54., 4.4), CAST);
        b.block(p + vec3(0., dir * 25., 1.), vec3(29., 3.3, 4.24), BRASS);
        for i in 0..n {
            let h = 48. / n as f32;
            let edge = p + vec3(dir * 11.5, i as f32 * h - 21., 3.);
            let mid = p + vec3(0., i as f32 * h - 23., 3.);
            let down = Vec3::Y * h * 0.74;
            b.poly_marked(&[edge, mid, mid + down, edge + down], CHAR, IRON);
            b.poly_marked(
                &[
                    edge + down,
                    mid + down,
                    mid + down - Vec3::Z * 2.3,
                    edge + down - Vec3::Z * 2.3,
                ],
                shade(COPPER, 0.74),
                BRONZE,
            );
        }
    }
    brick.block(p + vec3(0., -30., 0.), vec3(32., 7., 8.), KILN);
}

fn hoist(b: &mut Builder, base: Vec3, to: Vec3, low: bool) {
    let n = if low { 18 } else { 29 };
    let cable = |i: u32| {
        let t = i as f32 / n as f32;
        base.lerp(to, t) - Vec3::Y * 142. * t * (1. - t)
    };
    for i in 0..n {
        let a = cable(i);
        let c = cable(i + 1);
        let s = (c - a).normalize();
        let u = if i % 2 == 0 {
            Vec3::Y * 2.32
        } else {
            Vec3::Y * 0.63
        };
        let first = a - s;
        let last = c + s;
        if i % 2 == 1 {
            b.poly_marked(&[first - u, last - u, last + u, first + u], CHAR, IRON);
        } else {
            let edge = [first + u, first - u, last - u, last + u];
            for j in 0..4 {
                let z = edge[j];
                let q = edge[(j + 1) % 4];
                let mid = (a + c) * 0.5;
                b.poly_marked(
                    &[z, q, q.lerp(mid, 0.45), z.lerp(mid, 0.45)],
                    if j == 3 { CAST } else { CHAR },
                    IRON,
                );
            }
        }
    }
}

fn foundry(
    brick: &mut Builder,
    wood: &mut Builder,
    tile: &mut Builder,
    lime: &mut Builder,
    b: &mut Builder,
    low: bool,
) {
    let (x, z, _, _) = BUILDINGS[4];
    let p = |u: f32, y: f32, d: f32| vec3(x + u, y, z + d);
    // Deep ash-black mass behind the kiln, flanked by shorter burnt-sienna
    // wings. A second roof shelters the attendants' end of the works.
    brick.block(p(0., 34., -12.), vec3(164., 68., 73.), shade(GREY, 0.61));
    lime.block(p(0., 73., -16.), vec3(104., 29., 62.), shade(KILN, 0.58));
    brick.block(p(0., 42., 19.), vec3(96., 83., 10.), SMUT);
    brick.block(p(0., 7., 29.), vec3(168., 14., 14.), KILN);
    brick.block(p(0., 14., 29.), vec3(173., 2.8, 16.), GREY);
    for i in 0..8 {
        let t = i as f32;
        let step = p(0., 0.8 + t * 1.8, 59. - 3. * t);
        brick.block(
            step,
            vec3(72. - t * 1.8, 2.2, 3.16),
            shade(GREY, 0.8 + hash(i + 130) * 0.22),
        );
        panel(b, step + vec3(0., -0.56, 1.68), 72. - t * 1.8, 0.51, DEEP);
    }
    for s in [-1., 1.] {
        let u = 65. * s;
        brick.block(
            p(61. * s, 6.95, 44.),
            vec3(49., 14., 30.),
            shade(GREY, 0.67),
        );
        brick.block(p(61. * s, 14., 44.), vec3(51., 2., 31.), GREY);
        for i in 0..4 {
            let t = i as f32;
            let buttress = p(36. * s, 4.8 + t * 3.2, 56. - t * 5.4);
            brick.block(buttress, vec3(5., 9.25, 6.), GREY);
            b.block(buttress + Vec3::Y * 4.4, vec3(5.49, 1.53, 6.18), BRASS);
        }
        let apron = p(62. * s, 7., 59.4);
        for i in -3..=3 {
            let x = 5.9 * i as f32;
            panel(b, apron + Vec3::X * x, 4.66, 7., COAL);
            panel(b, apron + vec3(x, 0., 0.18), 1.2, 8., COPPER);
        }
        brick.block(p(u, 34., 20.), vec3(40., 68., 46.), KILN);
        brick.block(p(u, 68., 13.), vec3(44., 7.8, 66.), SMUT);
        wood.block(p(u, 62., 35.), vec3(42., 5., 17.), shade(COPPER, 0.81));
        flue(brick, b, p(u, 42., 52.), low);
        stack(brick, b, p(u, 0., 9.), low);
        for v in [47., 83.] {
            brick.block(p(s * v, 37., 48.), vec3(7., 63., 11.), shade(GREY, 0.69));
            for h in [14., 61.] {
                b.block(p(s * v, h, 49.), vec3(8.3, 3., 13.), shade(BRASS, 0.81));
            }
        }
        for i in 0..4 {
            let at = p(s * i as f32 * 13., 52., -49.);
            wood.block(at, vec3(3., 67., 4.), shade(BRASS, 0.83));
        }
        hoist(b, p(u, 103., 9.), vec3(x + s * 344., 115., -21.), low);
        let arch = vec3(x + s * 344., 60., -21.);
        brick.block(arch, vec3(32., 135., 38.), SMUT);
        b.block(arch + Vec3::Y * 55., vec3(38., 6., 44.), CAST);
    }
    tile.roof(x, z - 10., 83., 108., 86., 22., shade(GREY, 0.67));
    wood.block(p(0., 84., -10.), vec3(104., 5., 81.), CHAR);
    iris(brick, b, p(0., 49., 43.), low);
}

// Four perforated iron collars over sandstone piers. Keep the same cup height
// as the live flame origins and all rigid silhouettes inside the blocked box.
fn furnace(brick: &mut Builder, b: &mut Builder, p: Vec3, low: bool) {
    let n = if low { 8 } else { 12 };
    let at = |i: u32, r: f32, y: f32| {
        let a = TAU * i as f32 / n as f32;
        p + vec3(a.sin() * r, y, a.cos() * r)
    };
    brick.block(p + Vec3::Y * 1.81, vec3(24., 3.62, 24.), shade(GREY, 0.72));
    for i in 0..n {
        let patch = |r, y, t, h| [at(i, r, y), at(i + 1, r, y), at(i + 1, t, h), at(i, t, h)];
        brick.poly(
            &patch(11.6, 3.42, 8.8, 8.8),
            shade(KILN, 0.87 + hash(i) * 0.27),
        );
        b.poly_marked(&patch(8.8, 8., 8.1, 16.5), shade(FIRE, 0.91), -6.);
        b.poly_marked(&patch(10., 7.3, 9.5, 9.6), BRASS, BRONZE);
        b.poly_marked(&patch(9., 14.5, 11.74, 19.2), CAST, IRON);
        b.poly_marked(&patch(11.86, 19., 11.86, 21.95), COPPER, BRONZE);
        b.poly_marked(&patch(11.86, 21.95, 9.25, 21.95), CAST, IRON);
        b.poly_marked(
            &[
                at(i, 9.41, 21.74),
                at(i + 1, 9.41, 21.74),
                p + Vec3::Y * 22.,
            ],
            FIRE,
            -6.,
        );
        if !low {
            for j in 0..2 {
                let a = at(i, 4.11 * j as f32 + 1.15, 22.15);
                let s = Vec3::X * (1.56 + hash(i + 32) * 0.94);
                let t = Vec3::Z * (1.31 + hash(i + 87) * 0.83);
                let top = a + Vec3::Y * (1.14 + hash(i * 7 + 3) * 2.);
                b.poly(&[a - s, a + t, top], CHAR);
                b.poly(&[a + t, a + s, top], shade(COPPER, 0.72));
            }
        }
        let side = (at(i, 1., 0.) - p).cross(Vec3::Y);
        let foot = at(i, 10., 8.2);
        let fin = at(i, 12.6, 22.);
        let jaw = at(i, 9.3, 15.);
        b.poly_marked(
            &[
                foot - side * 1.85,
                foot + side * 1.85,
                jaw + side * 1.54,
                jaw - side * 1.54,
            ],
            CHAR,
            IRON,
        );
        if i % 2 == 0 {
            b.poly_marked(
                &[jaw - side * 1.6, fin, at(i, 11.45, 26.), jaw + side * 1.6],
                BRASS,
                BRONZE,
            );
        }
        if !low {
            b.poly_marked(
                &[
                    jaw - side * 1.64,
                    fin - side * 1.54,
                    fin + side * 1.54,
                    jaw + side * 1.64,
                ],
                CHAR,
                IRON,
            );
        }
    }
}

// Hand-set radial flags. Thin joints expose the underlying casting bed;
// glints are confined to the outer gutter, not the combat warning radius.
fn hearth(
    stone: &mut Builder,
    brick: &mut Builder,
    b: &mut Builder,
    rock: &mut Builder,
    low: bool,
) {
    let p = vec3(CAMP.x, 0., CAMP.z);
    let at = |a: f32, r: f32, h: f32| p + vec3(a.cos() * r, h, a.sin() * r);
    let n = if low { 32 } else { 48 };
    let blocks = if low { 16 } else { 24 };
    let paving = Color::new(0.53, 0.60, 0.66, 1.);
    let under = Color::new(0.43, 0.40, 0.40, 1.);
    for j in 0..n {
        let a = TAU * j as f32 / n as f32;
        let q = TAU * (j + 1) as f32 / n as f32;
        let face = |r, h, d, y| [at(a, r, h), at(q, r, h), at(q, d, y), at(a, d, y)];
        let edge = |i: u32| 166. + hash(i % n + 11) * 22.;
        let u = at(a, edge(j), 0.22);
        let v = at(q, edge(j + 1), 0.22);
        rock.poly_marked(&[p + Vec3::Y * 0.14, u, v], under, BASALT);
        let far = |i: u32| {
            at(
                TAU * i as f32 / n as f32,
                219. + hash(77 + i % n) * 49.,
                0.12,
            )
        };
        rock.poly_marked(&[u, v, far(j + 1), far(j)], under, BASALT);
        let end = rock.vertices.len();
        for k in [end - 1, end - 2] {
            rock.vertices[k].color[3] = 0;
        }
        let ash = shade(SMUT, 0.79 + 0.26 * hash(44 + j));
        let shelf = |k: u32| {
            at(
                TAU * k as f32 / n as f32,
                153. + hash(10 + k % n) * 15.,
                0.36,
            )
        };
        brick.poly(
            &[at(a, 121., 0.48), at(q, 121., 0.48), shelf(j + 1), shelf(j)],
            ash,
        );
        if !low {
            for k in 0..3 {
                let seed = 172 + j * 11 + k;
                let t = 0.08 + hash(seed) * 0.84;
                let edge = shelf(j).lerp(shelf(j + 1), t);
                let side = (u - v).normalize() * (1.8 + hash(seed + 13) * 3.);
                let h = (edge - p).normalize() * (4. + hash(seed + 9) * 9.);
                rock.poly(
                    &[
                        edge + side,
                        edge + h + side * 0.69,
                        edge + h * 0.81 - side * 0.48,
                        edge - side,
                    ],
                    shade(GREY, 0.39 + hash(seed + 28) * 0.31),
                );
            }
        }
        // Heat channels are interrupted by load-bearing iron shoes, and sit
        // well outside the mostly unmarked centre.
        if j % 4 != 0 {
            b.poly_marked(&face(106., 0.39, 111., 0.39), shade(COPPER, 0.78), IRON);
            if j % 4 == 2 {
                let hot = |t: f32, r: f32| at(a + (q - a) * t, r, 0.51);
                for k in 0..4 {
                    let t = k as f32 * 0.237 + 0.045;
                    b.poly_marked(
                        &[
                            hot(t, 106.6),
                            hot(t + 0.14, 106.6),
                            hot(t + 0.15, 110.3),
                            hot(t + 0.01, 110.3),
                        ],
                        shade(FIRE, 0.66),
                        -6.,
                    );
                }
            }
            if !low {
                let flare = face(105., 0.80, 112., 0.80);
                b.poly_marked(&flare, Color::new(0.56, 0.18, 0.049, 0.15), -6.);
            }
        } else {
            brick.poly(&face(100., 0.78, 117., 0.78), shade(SMUT, 0.92));
            for r in [102.4, 114.5] {
                let clamp = |u: f32, x: f32| at(a + (q - a) * u, r + x, 0.94);
                b.poly_marked(
                    &[
                        clamp(0.18, -0.51),
                        clamp(0.82, -0.51),
                        clamp(0.82, 0.51),
                        clamp(0.18, 0.51),
                    ],
                    shade(BRASS, 0.71),
                    BRONZE,
                );
            }
        }
        let plate = |r: f32, d: f32, y: f32| {
            let mut tile = face(r, y, d, y);
            let l = tile[0].lerp(tile[1], 0.023);
            tile[1] = tile[0].lerp(tile[1], 0.976);
            tile[0] = l;
            tile[2] = tile[2].lerp(tile[3], 0.02);
            tile[3] = tile[3].lerp(tile[2], 0.02);
            tile
        };
        brick.poly(
            &plate(98., 105.8, 0.66),
            shade(GREY, 0.61 + hash(j + 72) * 0.19),
        );
        brick.poly(
            &plate(111.5, 123., 0.62),
            shade(GREY, 0.68 + hash(j + 45) * 0.25),
        );
        if j % 4 != 0 {
            let f = |r: f32| at(a, r, 0.83);
            let x = (at(q, 1., 0.) - at(a, 1., 0.)).normalize() * 1.4;
            b.poly_marked(
                &[f(104.) - x, f(113.) - x, f(113.) + x, f(104.) + x],
                CHAR,
                IRON,
            );
        }
    }
    // Narrow broken casting scars continue across the bed without forming
    // another live ring. Their tips and side branches taper into cool stone.
    for i in 0..if low { 8 } else { 14 } {
        let seed = 387 + i * 57;
        let a = TAU * hash(seed);
        let t = vec3(a.sin(), 0., -a.cos());
        let start = 97. - hash(seed + 9) * 19.;
        let end = 29. + hash(seed + 6) * 24.;
        let crack = |j: u32| {
            let r = j as f32 / 6.;
            at(a, start + (end - start) * r, 0.78) + t * (hash(seed + 83 + j) - 0.5) * 11.
        };
        for j in 0..6 {
            let l = crack(j);
            let h = crack(j + 1);
            let w = t * (0.82 - 0.13 * j as f32);
            b.poly(
                &[l - w, l + w, h + w * 0.71, h - w * 0.71],
                shade(CHAR, 0.88),
            );
            if !low && j == 2 {
                b.poly(&[l - w, l + w, l + t * 8. + Vec3::X * 3.], COAL);
            }
        }
    }
    for j in 0..blocks {
        let a = TAU * j as f32 / blocks as f32;
        let q = TAU * (j + 1) as f32 / blocks as f32;
        stone.poly_marked(
            &[p + Vec3::Y * 0.56, at(a, 38., 0.56), at(q, 38., 0.56)],
            shade(paving, 0.9 + hash(j + 59) * 0.12),
            BASALT,
        );
        for (k, (r, d, turn)) in [(38.6, 68., 0.), (68.7, 97.4, 0.5)].into_iter().enumerate() {
            let offset = (q - a) * turn;
            let x = a + offset + 0.005;
            let y = q + offset - 0.005;
            let span = |aa: f32, rr: f32| at(aa, rr, 0.61);
            let stoneface = [span(x, r), span(y, r), span(y, d), span(x, d)];
            let tint = shade(paving, 0.87 + 0.18 * hash(j * 4 + k as u32 + 9));
            stone.poly_marked(&stoneface, tint, BASALT);
            let [l, m, v, u] = stoneface;
            if !low {
                let shift = 0.44 * (m - l).normalize() - Vec3::Y * 0.23;
                stone.poly_marked(&[m, m + shift, v + shift, v], shade(tint, 0.48), BASALT);
                let dr = 0.67 * (u - l).normalize() - Vec3::Y * 0.22;
                stone.poly_marked(&[u, v, v + dr, u + dr], shade(tint, 1.24), BASALT);
            }
            if k == 1 && j % 2 == 0 {
                let pin = |r: f32, w: f32| at(x + w * 0.011, r, 0.85);
                b.poly_marked(
                    &[pin(94., -4.), pin(94., 4.), pin(91., 2.), pin(91., -2.)],
                    shade(BRASS, 0.51),
                    BRONZE,
                );
                b.poly_marked(
                    &[pin(91., -2.), pin(91., 2.), pin(88., 4.), pin(88., -4.)],
                    shade(BRASS, 0.51),
                    BRONZE,
                );
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Point, walkable};

    fn geometry(low: bool, bond_trial: bool) -> Vec<Mesh> {
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g] =
            std::array::from_fn(|_| Builder::new());
        dress(
            &mut a, &mut b, &mut c, &mut d, &mut e, &mut f, &mut g, low, bond_trial,
        );
        [a, b, c, d, e, f, g]
            .into_iter()
            .flat_map(Builder::finish)
            .collect()
    }

    #[test]
    fn keeps_the_floor_route_and_cliff_clear_of_obstacles() {
        for low in [true, false] {
            let mut high = 0f32;
            for vertex in geometry(low, false).iter().flat_map(|m| &m.vertices) {
                let p = vertex.position;
                assert!(p.is_finite() && vertex.uv.is_finite());
                // No unwalkable geometry where actors walk. Roof overhang
                // is above head height and the rock face is beyond the field.
                if p.z < 28. {
                    continue;
                }
                high = high.max(p.y);
                if walkable(Point::new(p.x, p.z)) {
                    assert!(p.y < 1. || p.y > 60., "stray geometry {p:?}");
                }
                if Point::new(p.x, p.z).distance(CAMP) <= 100. {
                    assert!(p.y < 1., "arena intrusion {p:?}");
                }
            }
            let roof = super::super::building_height(4);
            assert!(high <= roof && roof - high < 5.);
        }
    }

    #[test]
    fn quarry_uses_bounded_static_batches() {
        for bond_trial in [false, true] {
            let count = |low| {
                let meshes = geometry(low, bond_trial);
                let triangles = meshes.iter().map(|m| m.indices.len() / 3).sum::<usize>();
                assert!(meshes.len() <= 16, "{} draw batches", meshes.len());
                triangles
            };
            let (low, full) = (count(true), count(false));
            eprintln!(
                "Iron Court static triangles: low={low}, enhanced={full}, bond_trial={bond_trial}"
            );
            assert!(
                low < 5100 && full < 7700 && low * 5 < full * 4,
                "{low} / {full} triangles"
            );
        }
    }
}
