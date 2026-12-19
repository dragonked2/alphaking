//! Jade Pass weigh-house. The brass balance is an ordinary part of the
//! street; only the two parties to a live offer see its goods on the trays.
use super::{
    Builder,
    crossing::Moving,
    hash, shade,
    works::{beam, turn},
};
use lantern_vale::{
    trade::{COUNTER, EXCHANGE, Item, MAX_QTY, Stack, TradeOffer},
    world::Point,
};
use macroquad::prelude::*;
use std::{
    cell::RefCell,
    f32::consts::{PI, TAU},
};

const X: f32 = (COUNTER.0 + COUNTER.2) * 0.5;
const Z: f32 = (COUNTER.1 + COUNTER.3) * 0.5;
const PIVOT: Vec3 = vec3(X, 43., Z + 1.4);
const OAK: Color = Color::new(0.88, 0.68, 0.48, 1.);
const INK: Color = Color::new(0.14, 0.19, 0.18, 1.);
const BRASS: Color = Color::new(0.80, 0.59, 0.34, 1.);
const TEAL: Color = Color::new(0.135, 0.29, 0.29, 1.);
const VERMILION: Color = Color::new(0.58, 0.20, 0.13, 1.);
const BONE: Color = Color::new(0.91, 0.83, 0.69, 1.);
const SLATE: Color = Color::new(0.55, 0.61, 0.61, 1.);
const TWINE: Color = Color::new(0.81, 0.68, 0.46, 1.);
const SCALE_SPAN: f32 = 13.6;
const DROP: f32 = 17.6;
const BRUSHED_BRASS: f32 = -27.;

/// A rectangular carpet of sawn stones with clipped corners and two long
/// slate borders. The pair of opposing keys is inlaid, not a glowing decal.
fn plaza(stone: &mut Builder, brick: &mut Builder, b: &mut Builder, low: bool) {
    let n = if low { 7 } else { 9 };
    let o = super::pos(EXCHANGE, 0.67);
    let at = |x: f32, z: f32| o + vec3(x, 0., z);
    let edge = |z: f32| 41. - (z.abs() - 16.).max(0.);
    let shade_at = |i: u32, j: u32| shade(BONE, 0.89 + hash(i + j * 79 + 620) * 0.11);
    let h = 52. / n as f32;
    for j in 0..n {
        let near = -26. + h * j as f32 + 0.08;
        let far = near + h - 0.16;
        let cols = if low { 5 } else { 7 };
        let along = |i: u32, z: f32, inset: f32| {
            let t = if i == 0 {
                0.
            } else if i == cols {
                1.
            } else {
                (i as f32 + if j % 2 == 1 { 0.31 } else { -0.23 }) / cols as f32
            };
            at((2. * t - 1.) * edge(z) + inset, z)
        };
        for i in 0..cols {
            brick.poly(
                &[
                    along(i, near, 0.11),
                    along(i, far, 0.11),
                    along(i + 1, far, -0.11),
                    along(i + 1, near, -0.11),
                ],
                shade_at(i, j),
            );
        }
    }
    let trim = |i: usize, d: f32| {
        let (x, z): (f32, f32) = [
            (-31., -26.),
            (-41., -16.),
            (-41., 16.),
            (-31., 26.),
            (31., 26.),
            (41., 16.),
            (41., -16.),
            (31., -26.),
        ][i % 8];
        at(x + x.signum() * d, z + z.signum() * d) + Vec3::Y * 0.036
    };
    for i in 0..8 {
        for (inner, outer, c) in [
            (0., 1.45, SLATE),
            (1.45, 3.65, shade(BONE, 0.82)),
            (3.65, 4.45, SLATE),
        ] {
            stone.poly(
                &[
                    trim(i, inner),
                    trim(i + 1, inner),
                    trim(i + 1, outer),
                    trim(i, outer),
                ],
                c,
            );
        }
    }
    // Split tally halves in stone, aligned with the two pans.
    for side in [-1., 1.] {
        let v = |x: f32, z: f32| at(x * side, z * side) + Vec3::Y * 0.15;
        for (l, r, f, g) in [
            (2., 23., -7., -5.2),
            (2., 3.8, -5.2, 7.),
            (3.8, 19., 5.2, 7.),
            (21.2, 23., -5.2, 1.7),
            (10., 21.2, 0., 1.7),
        ] {
            b.poly(&[v(l, f), v(l, g), v(r, g), v(r, f)], shade(INK, 1.37));
        }
        for z in [-12., 12.] {
            b.poly(
                &[v(16., z), v(20., z - 1.8), v(24., z), v(20., z + 1.8)],
                shade(BRASS, 0.74),
            );
        }
    }
    for j in 0..4 {
        for i in 0..5 {
            let width = 10.5 + hash(j * 17 + i + 724) * 0.7;
            stone.rect(
                X - 27. + i as f32 * 11.,
                651. + j as f32 * 3.22,
                0.61,
                width.min(10.78),
                3.07,
                shade(BONE, 0.74 + 0.16 * hash(i + 19 * j + 726)),
            );
        }
    }
    // Warm contact shadow where the wood meets the paving, also on Low.
    for (y, rx, rz, a) in [(0.74, 31., 12., 0.16), (0.80, 25., 8., 0.34)] {
        let c = Color::new(0.086, 0.062, 0.041, a);
        for i in 0..12 {
            let e = |k: u32| {
                let t = k as f32 * TAU / 12.;
                vec3(X + rx * t.cos(), y, Z + rz * t.sin())
            };
            b.poly(&[vec3(X, y, Z), e(i), e(i + 1)], c);
        }
    }
}

/// Open-front station: dark oiled wood, shoe stones, instrument cabinet
/// with pegged drawers, a folded daybook, and two wax seals left out.
pub(super) fn build(
    stone: &mut Builder,
    brick: &mut Builder,
    timber: &mut Builder,
    b: &mut Builder,
    low: bool,
) {
    plaza(stone, brick, b, low);
    let at = |x: f32, y: f32, z: f32| vec3(X + x, y, Z + z);
    for side in [-1., 1.] {
        for z in [-4.9, 4.9] {
            brick.block(
                at(side * 24., 2.2, z),
                vec3(5.1, 4., 5.2),
                shade(BONE, 0.84),
            );
            timber.block(
                at(side * 24., 10.1, z),
                vec3(2.8, 14.5, 2.7),
                shade(OAK, 0.86),
            );
        }
        timber.block(at(side * 24., 6.25, 0.), vec3(2.5, 1.8, 12.6), OAK);
        // Split silk panel and joinery frame leave a sightline through
        // the top rail so the counter doesn't read as a second building.
        let x = side * 24.;
        timber.block(at(x, 32.8, -5.), vec3(2.7, 38., 2.7), shade(OAK, 0.76));
        beam(
            timber,
            at(x, 40., -5.),
            at(x - side * 7.2, 50., -5.),
            2.15,
            OAK,
        );
        for h in [18., 46., 51.] {
            b.block(at(x, h, -5.), vec3(3.2, 1.18, 3.2), shade(BRASS, 0.77));
        }
        for j in 0..if low { 4 } else { 7 } {
            let n = if low { 4. } else { 7. };
            let point = |k: u32, v: f32| {
                let u = k as f32 / n;
                at(
                    side * (1.3 + 21.5 * u),
                    49.4 - 30. * v - (PI * u).sin() * 1.1,
                    -4.63 + 0.57 * (u * PI * 4. + v).sin(),
                )
            };
            for (top, bottom) in [
                (0., 0.12),
                (0.12, 0.152),
                (0.152, 0.91),
                (0.91, 0.95),
                (0.95, 1.),
            ] {
                b.poly_marked(
                    &[
                        point(j, top),
                        point(j, bottom),
                        point(j + 1, bottom),
                        point(j + 1, top),
                    ],
                    if top == 0.12 || top == 0.91 {
                        shade(BRASS, 0.89)
                    } else {
                        shade(TEAL, 0.87 + 0.22 * hash(j + 838))
                    },
                    -5.,
                );
            }
        }
        // Open ledger leaves, deckled paper and red sealing cord.
        let sp = at(side * 22., 17.33, 3.5);
        b.block(
            sp,
            vec3(5.8, 0.72, 5.6),
            if side > 0. { VERMILION } else { INK },
        );
        b.block(sp + Vec3::Y * 0.59, vec3(5.44, 0.56, 5.32), BONE);
        b.block(
            sp + vec3(-0.72, 0.93, 0.),
            vec3(0.35, 0.23, 5.46),
            VERMILION,
        );
        if !low {
            for j in 0..4 {
                b.rect(
                    sp.x + 0.21,
                    sp.z - 1.63 + j as f32 * 0.84,
                    18.28,
                    1.68,
                    0.16,
                    INK,
                );
            }
        }
    }
    timber.block(at(0., 11.4, 0.), vec3(47.3, 8.6, 11.7), shade(OAK, 0.53));
    timber.block(at(0., 16., 0.), vec3(54., 2., 14.5), OAK);
    timber.block(at(0., 5.1, 0.), vec3(49., 1.63, 11.9), shade(OAK, 0.80));
    for i in 0..4 {
        let x = -16.8 + 11.2 * i as f32;
        timber.block(
            at(x, 11.36, 6.),
            vec3(10.75, 6.43, 0.74),
            shade(OAK, 0.77 + 0.16 * hash(i + 65)),
        );
        b.block(
            at(x, 11.5, 6.53),
            vec3(2.05, 1.82, 0.39),
            shade(BRASS, 0.81),
        );
        b.block(at(x, 11.24, 6.92), vec3(0.98, 0.99, 0.7), INK);
    }
    timber.block(at(0., 50.3, -5.), vec3(54.6, 3., 3.6), OAK);
    timber.block(at(0., 52.6, -5.), vec3(54.8, 1.51, 4.25), shade(OAK, 0.63));
    // Old timber seal at centre of the lintel, backed by rubbed bronze.
    b.block(at(0., 51., -2.68), vec3(7.8, 7.3, 1.5), shade(BRASS, 0.76));
    b.block(at(0., 51., -1.81), vec3(6.65, 6.4, 0.52), VERMILION);
    let point = |x: f32, y: f32| at(x, 51. + y, -1.47);
    for side in [-1., 1.] {
        for (l, r, d, u) in [
            (0.34, 2.53, -1.95, -1.46),
            (0.34, 0.83, -1.46, 1.98),
            (0.83, 2., 1.48, 1.98),
            (1.7, 2.18, -1.46, 0.41),
        ] {
            let v = |x: f32, y: f32| point(x * side, y * side);
            b.poly(&[v(l, d), v(r, d), v(r, u), v(l, u)], BONE);
        }
    }
    // Thin, curved bronze brackets peeking out behind the draped panels.
    // Their weathered ends follow the span of the lintel, not the trays.
    let previous = b.surface;
    b.surface = BRUSHED_BRASS;
    for side in [-1., 1.] {
        let end = at(24. * side, 0., -5.);
        turn(
            b,
            end,
            &[
                (53.3, 2.1),
                (54.1, 2.1),
                (54.4, 1.29),
                (55.5, 1.33),
                (56.5, 0.23),
            ],
            if low { 6 } else { 9 },
            shade(BRASS, 0.86),
        );
        b.block(
            at(side * 21.9, 15.97, 7.29),
            vec3(2.6, 1.71, 0.33),
            shade(BRASS, 0.79),
        );
        // Two stacks of unit weights, conical lifting knobs.
        let weight = at(side * 7.1, 17., 2.36);
        turn(
            b,
            weight,
            &[
                (0., 1.98),
                (0.52, 2.21),
                (1.41, 1.51),
                (1.75, 0.71),
                (2.8, 0.56),
                (3.0, 0.06),
            ],
            if low { 6 } else { 9 },
            shade(BRASS, 0.72),
        );
    }
    // Lacquered foot, patinated column, brass pivot bearing.
    let base = at(0., 17., 1.4);
    let n = if low { 9 } else { 14 };
    turn(
        b,
        base,
        &[
            (0., 4.7),
            (1., 4.7),
            (1.9, 3.25),
            (3.4, 2.56),
            (4., 1.62),
            (25., 1.12),
        ],
        n,
        shade(BRASS, 0.74),
    );
    for (y, r) in [(0.84, 4.92), (3.7, 2.63), (20.4, 1.88), (23.6, 2.17)] {
        turn(b, base, &[(y, r), (y + 0.65, r)], n, BRASS);
    }
    b.block(PIVOT, vec3(3.4, 3.6, 3.96), shade(BRASS, 1.08));
    b.surface = previous;
    b.block(PIVOT + Vec3::Z * 2.24, vec3(1.78, 1.78, 0.73), INK);
    b.block(PIVOT + Vec3::Z * 2.64, vec3(0.87, 0.87, 0.14), BRASS);
}

fn sample(b: &mut Builder, item: Item, at: Vec3, low: bool) {
    match item {
        Item::Reed => {
            for i in 0..if low { 3 } else { 6 } {
                let t = i as f32 * 2.4;
                let v = vec3(t.cos(), 0., t.sin());
                let p = at + v * 0.48;
                let end = p + v * 0.73 + Vec3::Y * (4.2 + 1.5 * hash(i + 635));
                b.poly(
                    &[
                        p - Vec3::X * 0.37,
                        p + Vec3::X * 0.37,
                        end + Vec3::X * 0.27,
                        end - Vec3::X * 0.27,
                    ],
                    shade(TWINE, 0.8 + 0.27 * hash(i + 293)),
                );
            }
            b.block(at + Vec3::Y * 2.35, vec3(1.94, 0.68, 1.9), VERMILION);
        }
        Item::Clay => {
            turn(
                b,
                at,
                &[(0., 1.23), (1.45, 1.46), (2.61, 0.9), (2.72, 0.06)],
                5,
                Color::new(0.69, 0.365, 0.24, 1.),
            );
        }
        Item::Compress => {
            b.block(at + Vec3::Y * 1.1, vec3(2.5, 2.2, 2.3), BONE);
            b.block(at + Vec3::Y * 1.1, vec3(0.66, 2.34, 2.47), TEAL);
        }
        Item::LanternKit => {
            b.block(at + Vec3::Y * 1.85, vec3(2.1, 3.7, 2.1), VERMILION);
            for h in [0.25, 3.51] {
                b.block(at + Vec3::Y * h, vec3(2.42, 0.53, 2.42), shade(BRASS, 1.1));
            }
        }
    }
}
fn tray(stock: Option<Stack>, low: bool) -> Vec<Mesh> {
    let mut b = Builder::new();
    let n = if low { 10 } else { 16 };
    for j in 0..3 {
        let a = j as f32 * TAU / 3. + 0.46;
        let p = vec3(5.71 * a.cos(), -DROP + 1.75, 5.71 * a.sin());
        beam(&mut b, Vec3::ZERO, p, 0.31, shade(TWINE, 0.92));
    }
    b.surface = BRUSHED_BRASS;
    let base = -Vec3::Y * DROP;
    turn(
        &mut b,
        base,
        &[
            (0., 2.95),
            (0.5, 4.31),
            (1.64, 5.85),
            (2.23, 5.75),
            (2.23, 5.28),
            (0.66, 3.61),
        ],
        n,
        BRASS,
    );
    let face: Vec<_> = (0..n)
        .map(|i| {
            let a = i as f32 * TAU / n as f32;
            base + vec3(3.67 * a.sin(), 0.69, 3.67 * a.cos())
        })
        .collect();
    b.poly(&face, shade(BRASS, 0.63));
    b.surface = 0.;
    if let Some(stack) = stock {
        let count = stack.qty.min(MAX_QTY);
        for j in 0..count {
            let a = j as f32 * TAU / count as f32;
            let r = match count {
                1 => 0.,
                2 => 1.63,
                3 => 2.,
                _ => 2.67,
            };
            sample(
                &mut b,
                stack.item,
                base + vec3(a.sin() * r, 0.73, a.cos() * r),
                low,
            );
        }
    }
    b.finish()
}

#[derive(Copy, Clone, PartialEq, Eq)]
struct DisplayKey {
    low: bool,
    terms: Option<(Stack, Stack)>,
}
impl DisplayKey {
    fn new(low: bool, offer: Option<TradeOffer>) -> Self {
        Self {
            low,
            terms: offer.map(|p| (p.give, p.want)),
        }
    }
}
struct Scale {
    key: DisplayKey,
    arm: Moving,
    pans: [Moving; 2],
}
impl Scale {
    fn arm() -> Vec<Mesh> {
        let mut b = Builder::new().relief(BRUSHED_BRASS);
        b.block(Vec3::ZERO, vec3(30., 1.33, 1.48), shade(BRASS, 1.17));
        b.block(Vec3::Y * 0.84, vec3(25.4, 0.51, 1.04), INK);
        for s in [-1., 1.] {
            // Incised gradations on the pivot beam; geometry is animated
            // with the actual arm, so the marks do not slide while weighing.
            for i in 0..10 {
                let x = (i as f32 * 1.03 + 2.9) * s;
                let h = if i % 3 == 0 { 0.9 } else { 0.54 };
                b.poly_marked(
                    &[
                        vec3(x, 0.65, 0.762),
                        vec3(x, 0.65 - h, 0.762),
                        vec3(x + 0.18, 0.65 - h, 0.762),
                        vec3(x + 0.18, 0.65, 0.762),
                    ],
                    INK,
                    0.,
                );
            }
            let tip = Vec3::X * (SCALE_SPAN * s);
            b.block(tip, vec3(1.8, 2.6, 1.94), BRASS);
            b.block(tip - Vec3::Y * 1.72, vec3(0.75, 1.29, 0.8), INK);
        }
        b.finish()
    }
    fn new(key: DisplayKey) -> Self {
        let pans =
            [key.terms.map(|p| p.0), key.terms.map(|p| p.1)].map(|s| Moving::new(tray(s, key.low)));
        Self {
            key,
            arm: Moving::new(Self::arm()),
            pans,
        }
    }
}
thread_local! {static BALANCE:RefCell<Option<Scale>>=const{RefCell::new(None)};}
pub fn draw(tracker: Point, low: bool, offer: Option<TradeOffer>) {
    if tracker.distance(EXCHANGE) > if low { 380. } else { 505. } {
        return;
    }
    let key = DisplayKey::new(low, offer);
    let t = (get_time() % 1200.) as f32;
    // The balance is mechanical decoration. It deliberately doesn't imply
    // two players' prices are fair, or expose private terms to bystanders.
    let amplitude = if key.terms.is_some() { 0.098 } else { 0.024 };
    let tilt = Quat::from_rotation_z(amplitude * (t * 1.64).sin());
    BALANCE.with(|slot| {
        let mut cache = slot.borrow_mut();
        if cache.as_ref().is_none_or(|s| s.key != key) {
            *cache = Some(Scale::new(key));
        }
        if let Some(scale) = cache.as_mut() {
            scale.arm.draw(PIVOT, tilt);
            for (pan, s) in scale.pans.iter_mut().zip([-1., 1.]) {
                let centre = PIVOT + tilt * (Vec3::X * SCALE_SPAN * s);
                pan.draw(centre, Quat::IDENTITY);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{BRIDGE_Z, walkable};
    fn valid(meshes: &[Mesh]) -> usize {
        for m in meshes {
            assert!(m.indices.len().is_multiple_of(3));
            for v in &m.vertices {
                assert!(v.position.is_finite() && v.normal.is_finite() && v.uv.is_finite());
            }
            for f in m.indices.chunks_exact(3) {
                let p = |i: usize| m.vertices[f[i] as usize].position;
                assert!(
                    (p(1) - p(0)).cross(p(2) - p(0)).length_squared() > 1e-10,
                    "bad face {:?}",
                    p(0)
                );
            }
        }
        meshes.iter().map(|m| m.indices.len() / 3).sum()
    }

    #[test]
    fn plaza_is_walkable_and_all_stock_fits_the_counter() {
        assert!(walkable(EXCHANGE));
        for x in 552..726 {
            assert!(walkable(Point::new(x as f32, BRIDGE_Z)));
        }
        for low in [true, false] {
            let mut batches = std::array::from_fn::<_, 4, _>(|_| Builder::new());
            let [s, m, t, b] = &mut batches;
            build(s, m, t, b, low);
            let fixed: Vec<_> = batches.into_iter().flat_map(Builder::finish).collect();
            let count = valid(&fixed);
            for v in fixed.iter().flat_map(|m| &m.vertices) {
                let p = v.position;
                if p.y > 1.1 {
                    assert!(
                        !walkable(Point::new(p.x, p.z)) && p.y <= COUNTER.4,
                        "outside at {p:?}"
                    );
                }
            }
            let balance = valid(&Scale::arm());
            let mut peak = 0;
            for item in Item::ALL {
                let mut previous = valid(&tray(None, low));
                for qty in 1..=MAX_QTY {
                    let filled = tray(Some(Stack { item, qty }), low);
                    let n = valid(&filled);
                    assert!(n > previous, "a new unit must be visible");
                    previous = n;
                    peak = peak.max(n);
                    for v in filled.iter().flat_map(|m| &m.vertices) {
                        for angle in [-0.098, 0.098] {
                            for side in [-1., 1.] {
                                let p = PIVOT
                                    + Quat::from_rotation_z(angle) * (Vec3::X * SCALE_SPAN * side)
                                    + v.position;
                                assert!(
                                    p.y > 17. && p.y < COUNTER.4 && !walkable(Point::new(p.x, p.z)),
                                    "pan blocked at {p:?}"
                                );
                            }
                        }
                    }
                }
            }
            let total = count + balance + 2 * peak;
            eprintln!(
                "Exchange low={low}, fixed={count} beam={balance} max_per_tray={peak} max_total={total}"
            );
            assert!(total < if low { 2100 } else { 2700 });
        }
    }

    #[test]
    fn no_terms_on_empty_desk_and_countdown_does_not_rebuild_goods() {
        let offer = TradeOffer {
            id: 3,
            from: 1,
            to: 2,
            give: Stack {
                item: Item::Reed,
                qty: 2,
            },
            want: Stack {
                item: Item::Compress,
                qty: 1,
            },
            ticks_left: 511,
        };
        let key = DisplayKey::new(true, Some(offer));
        assert!(DisplayKey::new(true, None).terms.is_none());
        assert!(
            key == DisplayKey::new(
                true,
                Some(TradeOffer {
                    ticks_left: 200,
                    ..offer
                })
            )
        );
        assert!(
            key != DisplayKey::new(
                true,
                Some(TradeOffer {
                    want: Stack {
                        item: Item::Clay,
                        qty: 3
                    },
                    ..offer
                })
            )
        );
        assert!(key != DisplayKey::new(true, None));
    }
}
