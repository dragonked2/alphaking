//! Reed Crossing. Terrain carries the permanent ferry works. Only phase,
//! count, or preset changes rebuild the small prop batches; timers do not.
use super::{
    Builder, hash,
    humans::{Kind, Pose, Roster},
    motion::WalkMotion,
    shade,
};
use lantern_vale::{
    road_event::{BUNDLE_GOAL, EAST_DEPOT, EAST_SKIFF, RoadPhase, WEST_DEPOT, WEST_SKIFF},
    world::{BRIDGE_Z, Point, RIVER_LEFT, RIVER_RIGHT, View},
};
use macroquad::prelude::*;
use std::{
    cell::RefCell,
    f32::consts::{PI, TAU},
};

const OAK: Color = Color::new(0.91, 0.77, 0.59, 1.);
const UMBER: Color = Color::new(0.29, 0.18, 0.115, 1.);
const WICK: Color = Color::new(0.79, 0.56, 0.28, 1.);
const JADE: Color = Color::new(0.106, 0.36, 0.34, 1.);
const BRICK: Color = Color::new(0.54, 0.175, 0.104, 1.);
const CANVAS: Color = Color::new(0.82, 0.72, 0.54, 1.);
const STONE: Color = Color::new(0.83, 0.84, 0.77, 1.);
const RIVER_X: f32 = (RIVER_LEFT + RIVER_RIGHT) * 0.5;
const WATER_Z: f32 = WEST_SKIFF.z;

/// Bridge surface follows the exact region used by actor foot placement.
/// Recess the guard rails and both loading platforms into non-walkable water.
pub(super) fn build(wood: &mut Builder, stone: &mut Builder, plain: &mut Builder, low: bool) {
    let w = RIVER_RIGHT - RIVER_LEFT;
    let n = if low { 16 } else { 24 };
    let spacing = w / n as f32;
    for i in 0..n {
        let x = RIVER_LEFT + (i as f32 + 0.5) * spacing;
        wood.block(
            vec3(x, 3.76, BRIDGE_Z),
            vec3(spacing - 0.16, 5., 91.4),
            shade(OAK, 0.80 + 0.20 * hash(i + 205)),
        );
    }
    for side in [-1., 1.] {
        let z = BRIDGE_Z + side * 47.6;
        wood.block(
            vec3(RIVER_X, 5., z),
            vec3(w - 1., 7., 4.4),
            shade(OAK, 0.71),
        );
        for y in [12.8, 20.4] {
            wood.block(
                vec3(RIVER_X, y, z),
                vec3(w - 1., 2.4, 3.8),
                shade(OAK, 0.66),
            );
        }
        for i in 0..=5 {
            let x = RIVER_LEFT + 3.5 + (w - 7.) * i as f32 / 5.;
            wood.block(vec3(x, 12.6, z), vec3(4., 23., 4.), shade(OAK, 0.69));
            plain.block(vec3(x, 21.9, z), vec3(4.7, 1.5, 4.6), shade(WICK, 0.67));
            if !low && i < 5 {
                for k in 0..4 {
                    let p = vec3(x + 2.8 + k as f32 * 4.9, 13., z);
                    wood.block(p, vec3(1.5, 14., 1.6), shade(OAK, 0.55));
                }
            }
        }
    }
    for (x, s) in [(RIVER_LEFT, 1.), (RIVER_RIGHT, -1.)] {
        // Bridge shoes span the water fringe. Feet are on the bank to
        // the last instant, so keep the first run of slabs nearly flush.
        for j in 0..3 {
            let height = [1.08, 1.39, 2.36][j];
            stone.block(
                vec3(x - s * (15. - 6. * j as f32), height * 0.5, BRIDGE_Z),
                vec3(6., height, 90.),
                shade(STONE, 0.90 + j as f32 * 0.05),
            );
        }
        // Small masonry abutments, split around the road, not across it.
        for z in [BRIDGE_Z - 55., BRIDGE_Z + 55.] {
            let p = vec3(x + s * 7.8, 5., z);
            stone.block(p, vec3(14., 10., 14.), STONE);
            stone.block(p + Vec3::Y * 5.8, vec3(15., 2., 15.), shade(STONE, 1.1));
        }
        // South landings: a low receiving platform with a mooring cleat,
        // and a separate finger pier in line with each boarding point.
        let berth = vec3(x + s * 22., 7., 755.);
        wood.block(berth, vec3(42., 3.4, 21.), OAK);
        wood.block(
            vec3(x + s * 4., 4., WATER_Z),
            vec3(7., 4., 27.),
            shade(OAK, 0.89),
        );
        for z in [WATER_Z - 13., WATER_Z + 13.] {
            let pier = vec3(x + s * 4., 6., z);
            wood.block(pier, vec3(3., 13., 3.), OAK);
            plain.block(pier + Vec3::Y * 4., vec3(3.5, 1.8, 3.5), WICK);
        }
        for dx in [4., 39.] {
            wood.block(
                vec3(x + s * dx, 5.6, 764.),
                vec3(3.4, 11., 3.4),
                shade(OAK, 0.8),
            );
        }
        // North side quay. Open trusses remain visible under the storm
        // shutter and the repair canopy, independently of event phase.
        wood.block(
            vec3(x + s * 22., 6., 631.),
            vec3(42., 4.5, 29.),
            shade(OAK, 0.83),
        );
        for dx in [3.9, 40.] {
            for z in [619., 642.] {
                wood.block(
                    vec3(x + s * dx, 27., z),
                    vec3(2.8, 52., 2.8),
                    shade(OAK, 0.80),
                );
            }
            wood.block(vec3(x + s * dx, 51., 630.5), vec3(2.6, 3., 29.), OAK);
        }
        for z in [619., 642.] {
            wood.block(vec3(x + s * 22., 50., z), vec3(40., 2.7, 2.7), OAK);
        }
        wood.block(
            vec3(x + s * 9., 14., 632.),
            vec3(14., 12., 23.),
            shade(OAK, 0.7),
        );
        wood.block(vec3(x + s * 9., 20., 632.), vec3(15., 2., 24.), OAK);
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Key {
    phase: RoadPhase,
    west: u8,
    east: u8,
    low: bool,
}

fn bundle(b: &mut Builder, p: Vec3) {
    // Salt-stained canvas falls around a folded bale; two indigo ties
    // and a central cross strap make each unit readable from the bridge.
    b.block(p, vec3(10., 9., 11.), CANVAS);
    b.block(p + Vec3::Y * 4.7, vec3(9.5, 1.8, 9.4), shade(CANVAS, 1.04));
    for x in [-2.85, 2.85] {
        b.block(p + vec3(x, 0.65, 0.), vec3(1.16, 10.24, 11.5), JADE);
    }
    b.block(
        p + vec3(0., 0.8, 0.),
        vec3(10.4, 1.3, 11.2),
        shade(UMBER, 1.28),
    );
}
fn awning(b: &mut Builder, x: f32, s: f32, span: f32, color: Color, low: bool) {
    let n = if low { 4 } else { 9 };
    let at = |u: f32, t: f32| {
        let a = u * span;
        vec3(
            x + s * (2. + 40. * a),
            53. - 3.8 * (a * PI).sin() - 2.1 * t + 0.73 * (t * PI).sin(),
            615. + 32. * t,
        )
    };
    for i in 0..n {
        let l = i as f32 / n as f32;
        let r = (i + 1) as f32 / n as f32;
        let c = shade(color, 0.94 + 0.12 * hash(i + 295));
        for (u, v) in [(0., 0.45), (0.45, 0.88), (0.88, 0.93), (0.93, 1.)] {
            b.poly_marked(
                &[at(l, u), at(l, v), at(r, v), at(r, u)],
                if u == 0.88 { CANVAS } else { c },
                -5.,
            );
        }
        let left = at(l, 1.);
        let right = at(r, 1.);
        let hang = Vec3::Y * (5. + 1.74 * hash(i + 917));
        b.poly_marked(
            &[left, left - hang, right - hang, right],
            shade(c, 0.82),
            -5.,
        );
    }
}

fn lamp(b: &mut Builder, p: Vec3, lit: bool, low: bool) {
    let n = if low { 6 } else { 9 };
    let c = if lit {
        Color::new(1., 0.58, 0.18, 1.)
    } else {
        Color::new(0.35, 0.30, 0.26, 1.)
    };
    for j in 0..n {
        let at = |k: u32, h: f32, r: f32| {
            let a = k as f32 * TAU / n as f32;
            p + vec3(a.sin() * r, h, a.cos() * r)
        };
        for (a, d, r, t) in [(-6., -3., 2., 4.), (-3., 3., 4., 4.), (3., 6., 4., 2.)] {
            b.poly_marked(
                &[at(j, a, r), at(j + 1, a, r), at(j + 1, d, t), at(j, d, t)],
                shade(c, 0.88 + hash(j + 130) * 0.16),
                if lit { -6. } else { 0. },
            );
        }
    }
    b.block(p - Vec3::Y * 6., vec3(4.6, 1.7, 4.6), UMBER);
}

fn work(key: Key) -> Vec<Mesh> {
    let mut b = Builder::new();
    let open = key.phase == RoadPhase::Restored;
    let shortage = key.phase == RoadPhase::Shortage;
    for (x, s, count) in [(RIVER_LEFT, 1., key.west), (RIVER_RIGHT, -1., key.east)] {
        let west = s > 0.;
        let fabric = if west {
            Color::new(0.31, 0.36, 0.42, 1.)
        } else {
            JADE
        };
        // West's indigo store packs up as the crossing reopens; east's
        // matching shop extends the full width only after the last bale.
        let span = match (key.phase, west) {
            (RoadPhase::Restored, false) | (RoadPhase::Ready, true) => 1.,
            (RoadPhase::Hauling, true) => 0.41 + 0.59 * key.west as f32 / BUNDLE_GOAL as f32,
            (RoadPhase::Hauling, false) => 0.20 + 0.19 * key.east as f32,
            _ => 0.16,
        };
        awning(&mut b, x, s, span, fabric, key.low);
        for i in 0..if shortage { 0 } else { count.min(BUNDLE_GOAL) } {
            bundle(&mut b, vec3(x + s * (10. + 11.7 * i as f32), 13.2, 756.));
        }
        let anchor = vec3(x + s * 38., 41., 641.);
        lamp(
            &mut b,
            anchor,
            open || key.phase == RoadPhase::Hauling,
            key.low,
        );
        if shortage {
            // The shutter drops, but over the river only. No invented gate
            // appears in the actual footpath, even in a failed run.
            for i in 0..7 {
                b.block(
                    vec3(x + s * 22., 14. + 4. * i as f32, 641.),
                    vec3(32., 3.6, 1.4),
                    shade(UMBER, 0.89 + hash(i + 413) * 0.27),
                );
            }
            for dir in [-1., 1.] {
                let a = vec3(x + s * 22. - dir * 12., 13., 643.);
                let d = vec3(x + s * 22. + dir * 12., 39., 643.);
                b.poly(
                    &[
                        a - Vec3::X * 2.,
                        d - Vec3::X * 2.,
                        d + Vec3::X * 2.,
                        a + Vec3::X * 2.,
                    ],
                    BRICK,
                );
            }
            // Folded storm tarps replace the empty pallet.
            b.block(
                vec3(x + s * 22., 10., 755.),
                vec3(31., 2.6, 12.),
                shade(BRICK, 0.88),
            );
        } else if open && !west {
            // A second working table, tonic pots, shop cloth and rope loops.
            b.block(
                vec3(x + s * 27., 13., 633.),
                vec3(18., 10., 18.),
                shade(UMBER, 1.14),
            );
            b.block(vec3(x + s * 27., 18.6, 633.), vec3(19., 1.6, 18.), JADE);
            for k in 0..3 {
                let at = vec3(x + s * (21. + k as f32 * 5.), 21.2, 634.);
                b.block(
                    at,
                    vec3(3.9, 5.6, 4.),
                    shade(WICK, 0.79 + 0.34 * hash(k + 87)),
                );
                b.block(at + Vec3::Y * 3., vec3(2.2, 1.74, 2.4), BRICK);
            }
        }
        // Small boarding signal is a real hinged plank: folded along
        // the pier until transit resumes; never crosses the walking bank.
        let p = vec3(x + s * 4., 7., WATER_Z);
        let rise = if open { 0.3 } else { 9. };
        let side = Vec3::Z * 5.8;
        let end = p + vec3(s * if open { 4.1 } else { 1.5 }, rise, 0.);
        b.poly(
            &[p - side, end - side, end + side, p + side],
            if open { WICK } else { BRICK },
        );
    }
    if open {
        // The hanging lantern line spans the upstream side, not the avatar lane.
        let at = |u: f32| vec3(RIVER_X - 22. + 44. * u, 48. - 6. * (u * PI).sin(), 641.);
        for i in 0..8 {
            let (a, d) = (at(i as f32 / 8.), at((i + 1) as f32 / 8.));
            b.poly(&[a, d, d - Vec3::Y * 0.9, a - Vec3::Y * 0.9], UMBER);
            if i == 2 || i == 6 {
                lamp(&mut b, a - Vec3::Y * 6., true, key.low);
            }
        }
    }
    b.finish()
}

// A shallow punt has identical ends, so the ferryman can reverse his
// crossing without spinning a long hull through the piers.
fn punt(open: bool, low: bool) -> Vec<Mesh> {
    let mut b = Builder::new();
    let station = |i: usize, side: f32, top: bool| {
        let x = [-27., -20., -10., 10., 20., 27.][i];
        let z = [2., 8., 10., 10., 8., 2.][i];
        let lift = [4., 1., 0., 0., 1., 4.][i];
        if top {
            vec3(x, 9. + lift, side * z)
        } else {
            vec3(x * 0.91, 0.33, side * z * 0.68)
        }
    };
    for s in [-1., 1.] {
        for i in 0..5 {
            let a = station(i, s, true);
            let c = station(i + 1, s, true);
            let l = station(i, s, false);
            let r = station(i + 1, s, false);
            b.poly(
                &[a, c, r, l],
                shade(UMBER, 1.02 + hash(i as u32 + 239) * 0.32),
            );
            b.poly(
                &[a, c, c - Vec3::Y * 1.15, a - Vec3::Y * 1.15].map(|p| p + s * Vec3::Z * 0.15),
                WICK,
            );
            b.poly(
                &[a, c, vec3(c.x, 6.27, 0.), vec3(a.x, 6.27, 0.)],
                shade(UMBER, 1.34),
            );
        }
    }
    b.block(vec3(0., 6., 0.), vec3(40., 0.63, 13.), shade(WICK, 0.88));
    for dx in [-18., -1.] {
        for dz in [-7., 7.] {
            b.block(vec3(dx, 14., dz), vec3(1., 18., 1.), shade(UMBER, 0.76));
        }
    }
    let n = if low { 5 } else { 9 };
    for j in 0..n {
        let f = |x, t: u32| {
            let a = PI * t as f32 / n as f32;
            vec3(x, 19. + 6.5 * a.sin(), 8.7 * a.cos())
        };
        b.poly_marked(
            &[f(-20., j), f(1., j), f(1., j + 1), f(-20., j + 1)],
            if j == 0 || j == n - 1 {
                JADE
            } else {
                shade(CANVAS, 0.83 + hash(j + 184) * 0.13)
            },
            -5.,
        );
    }
    if open {
        b.block(vec3(-2., 29., -6.), vec3(1., 14., 1.), UMBER);
        b.poly(
            &[
                vec3(-2., 35., -6.),
                vec3(-2., 29., -6.),
                vec3(-14., 34., -7.),
            ],
            JADE,
        );
    }
    b.finish()
}

// Keep the local vertices immutable and only translate the working copy.
// No global graphics-state switching or frame-dependent accumulated drift.
pub(super) struct Moving {
    original: Vec<Vec<Vertex>>,
    meshes: Vec<Mesh>,
}
impl Moving {
    pub(super) fn new(meshes: Vec<Mesh>) -> Self {
        let original = meshes.iter().map(|m| m.vertices.clone()).collect();
        Self { original, meshes }
    }
    pub(super) fn draw(&mut self, at: Vec3, rot: Quat) {
        for (batch, source) in self.meshes.iter_mut().zip(&self.original) {
            for (v, p) in batch.vertices.iter_mut().zip(source) {
                v.position = at + rot * p.position;
                v.normal = (rot * p.normal.truncate()).extend(p.normal.w);
            }
            draw_mesh(batch);
        }
    }
}
struct Scene {
    key: Key,
    props: Vec<Mesh>,
    skiff: Moving,
    pack: Moving,
}
impl Scene {
    fn new(key: Key) -> Self {
        let mut pack = Builder::new();
        bundle(&mut pack, Vec3::ZERO);
        Self {
            key,
            props: work(key),
            skiff: Moving::new(punt(key.phase == RoadPhase::Restored, key.low)),
            pack: Moving::new(pack.finish()),
        }
    }
}

fn boat_at(t: f32, open: bool) -> Point {
    let progress = if open {
        (0.5 - 0.6 * (t * TAU / 15.).cos()).clamp(0., 1.)
    } else {
        0.
    };
    Point::new(RIVER_X + (2. * progress - 1.) * 25., WATER_Z)
}

/// The stop is the spot where the traveler stands. Keep the crew on its
/// river side so both arrival by ferry and guided walking can land safely.
pub fn crossing_crew(stop: Point) -> Point {
    let delta = if stop.x < RIVER_X { 1. } else { -1. };
    Point::new(
        stop.x + delta * if stop.z == WATER_Z { 16. } else { 20. },
        stop.z,
    )
}

fn actor(humans: &mut Roster, kind: Kind, at: Point, look: Point, phase: f32) {
    humans.draw(
        kind,
        Pose {
            at,
            facing: look,
            scale: 0.90,
            phase,
            action_subtick: 0.,
            locomotion: None,
            effect: None,
        },
    );
}
thread_local! {static CACHE: RefCell<Option<Scene>>=const{RefCell::new(None)};}
pub fn reed_crossing(eye: Point, low: bool, view: &View, humans: &mut Roster) {
    if eye.distance(Point::new(RIVER_X, BRIDGE_Z)) > 480. {
        return;
    }
    let event = &view.road_event;
    let key = Key {
        phase: event.phase,
        west: event.stock(),
        east: event.delivered,
        low,
    };
    let open = event.skiff_open();
    let t = (get_time() % 900.) as f32;
    let boat = boat_at(t, open);
    CACHE.with(|cell| {
        let mut slot = cell.borrow_mut();
        if slot.as_ref().is_none_or(|s| s.key != key) {
            *slot = Some(Scene::new(key));
        }
        let scene = slot.as_mut().expect("crossing meshes");
        for mesh in &scene.props {
            draw_mesh(mesh);
        }
        scene
            .skiff
            .draw(vec3(boat.x, (t * 1.9).sin() * 0.13, boat.z), Quat::IDENTITY);
        for h in &view.heroes {
            if !event.carrying(h.id) || h.hp == 0 {
                continue;
            }
            let at = if h.id == view.own { eye } else { h.at };
            let turn = Quat::from_rotation_y(h.facing.x.atan2(h.facing.z));
            let y = if (RIVER_LEFT..RIVER_RIGHT).contains(&at.x) {
                28.3
            } else {
                22.8
            };
            scene
                .pack
                .draw(vec3(at.x, y, at.z) + turn * vec3(0., 0., -7.6), turn);
        }
    });
    if !open && eye.distance(WEST_DEPOT) < 340. {
        actor(
            humans,
            Kind::Worker,
            crossing_crew(WEST_DEPOT),
            Point::new(-0.92, 0.43),
            0.75,
        );
    }
    if !open && eye.distance(EAST_DEPOT) < 340. {
        actor(
            humans,
            Kind::Merchant,
            crossing_crew(EAST_DEPOT),
            Point::new(0.84, 0.49),
            2.9,
        );
    }
    if open {
        if eye.distance(WEST_SKIFF) < 265. {
            actor(
                humans,
                Kind::Keeper,
                crossing_crew(WEST_SKIFF),
                Point::new(-0.72, -0.64),
                2.8,
            );
        }
        if eye.distance(EAST_SKIFF) < 265. {
            actor(
                humans,
                Kind::Steward,
                crossing_crew(EAST_SKIFF),
                Point::new(0.79, -0.51),
                1.6,
            );
        }
        if eye.distance(boat) < 285. {
            actor(
                humans,
                Kind::Worker,
                Point::new(boat.x + 12., boat.z),
                Point::new(0.36, -0.94),
                4.3,
            );
        }
    } else if key.phase == RoadPhase::Hauling && eye.distance(Point::new(RIVER_X, BRIDGE_Z)) < 265.
    {
        let phase = t * TAU / 7.5;
        let distance = (phase.cos() + 1.) * 44.;
        let pace = phase.sin().abs();
        let stride = WalkMotion {
            cycle: (distance / super::motion::STRIDE_DISTANCE).fract(),
            run_cycle: (distance / 74.).fract(),
            blend: pace,
            braking: 0.,
            ..Default::default()
        };
        humans.draw(
            Kind::Worker,
            Pose {
                at: Point::new(RIVER_X - 44. + distance, 668.),
                facing: Point::new(-phase.sin().signum(), 0.),
                scale: 0.89,
                phase: 3.6,
                action_subtick: 0.,
                locomotion: Some(stride),
                effect: None,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::walkable;
    fn stats(batches: &[Mesh]) -> usize {
        batches.iter().map(|m| m.indices.len() / 3).sum()
    }
    fn safe(batches: &[Mesh]) {
        for v in batches.iter().flat_map(|m| &m.vertices) {
            let p = v.position;
            assert!(p.is_finite());
            let at = Point::new(p.x, p.z);
            if walkable(at) {
                assert!(p.y < 6.4, "walkable lane blocked: {p:?}");
            }
        }
    }
    #[test]
    fn changing_docks_keep_the_road_free_and_within_budget() {
        for low in [true, false] {
            let mut a = Builder::new();
            let mut b = Builder::new();
            let mut c = Builder::new();
            build(&mut a, &mut b, &mut c, low);
            let base: Vec<_> = [a, b, c].into_iter().flat_map(Builder::finish).collect();
            safe(&base);
            let mut peak = 0;
            for (phase, west, east) in [
                (RoadPhase::Ready, 3, 0),
                (RoadPhase::Hauling, 1, 1),
                (RoadPhase::Restored, 0, 3),
                (RoadPhase::Shortage, 3, 0),
            ] {
                let active = work(Key {
                    phase,
                    west,
                    east,
                    low,
                });
                safe(&active);
                peak = peak.max(stats(&active) + stats(&punt(phase == RoadPhase::Restored, low)));
            }
            eprintln!(
                "Reed low={low}: fixed={} maximum state={peak}",
                stats(&base)
            );
            assert!(stats(&base) + peak < if low { 2100 } else { 3000 });
        }
    }
    #[test]
    fn ferry_stays_in_water_and_closes_to_west_berth() {
        let skiff = punt(true, false);
        let mut west = false;
        let mut east = false;
        for i in 0..150 {
            let point = boat_at(i as f32 / 10., true);
            west |= point.x < 871.;
            east |= point.x > 919.;
            for v in skiff.iter().flat_map(|m| &m.vertices) {
                assert!(!walkable(Point::new(
                    point.x + v.position.x,
                    point.z + v.position.z
                )));
            }
            assert_eq!(boat_at(i as f32 / 10., false), boat_at(0., true));
        }
        assert!(west && east);
    }
}
