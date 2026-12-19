//! Bounded route planning for click-to-move; the simulation still validates
//! actual movement. Only the authored world geometry enters the search.
use crate::world::{DEPTH, Point, WIDTH, obstacle_rects, walkable};
use std::{cmp::Reverse, collections::BinaryHeap};

const CELL: f32 = 12.;
const COLS: usize = WIDTH as usize / CELL as usize + 1;
const ROWS: usize = DEPTH as usize / CELL as usize + 1;
const N: usize = COLS * ROWS;

pub fn clear_path(a: Point, b: Point) -> bool {
    // Exact segment/rectangle slab test. Sampling alone can miss clipped
    // corners of narrow blockers when smoothing an otherwise valid route.
    walkable(a)
        && walkable(b)
        && !obstacle_rects().any(|(x0, z0, x1, z1)| {
            let mut enter = 0.0_f32;
            let mut exit = 1.0_f32;
            for (from, delta, lo, hi) in [(a.x, b.x - a.x, x0, x1), (a.z, b.z - a.z, z0, z1)] {
                if delta.abs() < 0.00001 {
                    if from <= lo || from >= hi {
                        return false;
                    }
                } else {
                    let t0 = (lo - from) / delta;
                    let t1 = (hi - from) / delta;
                    enter = enter.max(t0.min(t1));
                    exit = exit.min(t0.max(t1));
                }
            }
            enter < exit
        })
}

fn at(id: usize) -> Point {
    Point::new((id % COLS) as f32 * CELL, (id / COLS) as f32 * CELL)
}
fn cell(p: Point) -> (isize, isize) {
    ((p.x / CELL).round() as isize, (p.z / CELL).round() as isize)
}
fn id(x: isize, z: isize) -> Option<usize> {
    if x >= 0 && z >= 0 && x < COLS as isize && z < ROWS as isize {
        Some(z as usize * COLS + x as usize)
    } else {
        None
    }
}
fn nearby(p: Point, reachable: bool) -> Option<usize> {
    let (x, z) = cell(p);
    (-2..=2)
        .flat_map(|i| (-2..=2).filter_map(move |j| id(x + i, z + j)))
        .filter(|&i| walkable(at(i)) && (!reachable || clear_path(p, at(i))))
        .filter(|&i| p.distance(at(i)) <= 24.)
        .min_by(|&a, &b| p.distance(at(a)).total_cmp(&p.distance(at(b))))
}
fn heuristic(a: usize, b: usize) -> u32 {
    let x = (a % COLS).abs_diff(b % COLS) as u32;
    let z = (a / COLS).abs_diff(b / COLS) as u32;
    14 * x.min(z) + 10 * x.abs_diff(z)
}

/// Returns walkable waypoints, without mutating the player's authoritative state.
pub fn plan(from: Point, requested: Point) -> Option<Vec<Point>> {
    if ![from.x, from.z, requested.x, requested.z]
        .into_iter()
        .all(f32::is_finite)
        || !walkable(from)
        || !(0.0..=WIDTH).contains(&requested.x)
        || !(0.0..=DEPTH).contains(&requested.z)
    {
        return None;
    }
    let wanted = if walkable(requested) {
        requested
    } else {
        at(nearby(requested, false)?)
    };
    if clear_path(from, wanted) {
        return Some(vec![wanted]);
    }
    let start = nearby(from, true)?;
    let end = nearby(wanted, true)?;
    let mut costs = vec![u32::MAX; N];
    let mut back = vec![usize::MAX; N];
    let mut open = BinaryHeap::new();
    open.push(Reverse((heuristic(start, end), 0, start)));
    costs[start] = 0;
    while let Some(Reverse((_, cost, cur))) = open.pop() {
        if cost != costs[cur] {
            continue;
        }
        if cur == end {
            let mut steps = vec![wanted];
            let mut node = end;
            while node != start {
                steps.push(at(node));
                node = back[node];
            }
            steps.push(at(start));
            steps.reverse();
            // Keep the route legible while enforcing actual line clearance on each shortcut.
            let mut out = Vec::new();
            let mut last = from;
            let mut begin = 0;
            while begin < steps.len() {
                let next = (begin..steps.len())
                    .rev()
                    .find(|&i| clear_path(last, steps[i]))?;
                last = steps[next];
                out.push(last);
                begin = next + 1;
            }
            return Some(out);
        }
        let (x, z) = ((cur % COLS) as isize, (cur / COLS) as isize);
        for dz in -1isize..=1 {
            for dx in -1isize..=1 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let Some(next) = id(x + dx, z + dz) else {
                    continue;
                };
                let step = if dx == 0 || dz == 0 { 10 } else { 14 };
                let nc = cost + step;
                if nc < costs[next] && clear_path(at(cur), at(next)) {
                    costs[next] = nc;
                    back[next] = cur;
                    open.push(Reverse((nc + heuristic(next, end), nc, next)));
                }
            }
        }
    }
    None
}

pub fn axes(x: f32, z: f32) -> (i8, i8) {
    let mag = x.hypot(z);
    if !mag.is_finite() || mag <= f32::EPSILON {
        (0, 0)
    } else {
        (
            (x / mag * 127.).round() as i8,
            (z / mag * 127.).round() as i8,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{BRIDGE_Z, RIVER_LEFT, RIVER_RIGHT};
    #[test]
    fn routes_to_the_bridge_when_clicking_across_open_water() {
        let a = Point::new(797., 546.);
        let b = Point::new(1005., 546.);
        assert!(!clear_path(a, b));
        let route = plan(a, b).unwrap();
        assert!(route.len() >= 2);
        assert_eq!(route.last().copied(), Some(b));
        let mut start = a;
        let mut bridge = false;
        for end in route {
            assert!(clear_path(start, end));
            for i in 0..=64 {
                let t = i as f32 / 64.;
                let x = start.x + (end.x - start.x) * t;
                let z = start.z + (end.z - start.z) * t;
                if (RIVER_LEFT..RIVER_RIGHT).contains(&x) {
                    bridge = true;
                    assert!((z - BRIDGE_Z).abs() <= 45.);
                }
            }
            start = end;
        }
        assert!(bridge);
    }

    #[test]
    fn player_walks_a_planned_route_in_the_authoritative_simulation() {
        use crate::world::{Input, MARKET_WALKUP, School, World};
        let mut w = World::new();
        let id = w.join("Routed Walk", School::JadeBlade).unwrap();
        w.start_market_preview(id);
        let destination = Point::new(989., 580.);
        let path = plan(MARKET_WALKUP, destination).unwrap();
        let mut cursor = 0;
        for _ in 0..220 {
            let v = w.view(id);
            let at = v.heroes.iter().find(|p| p.id == id).unwrap().at;
            assert!(walkable(at));
            while cursor < path.len() && at.distance(path[cursor]) < 8.2 {
                cursor += 1;
            }
            let Some(aim) = path.get(cursor) else {
                assert!(at.distance(destination) < 8.2);
                return;
            };
            let (x, z) = axes(aim.x - at.x, aim.z - at.z);
            w.input(
                id,
                Input {
                    x,
                    z,
                    ..Input::default()
                },
            );
            w.step();
        }
        panic!(
            "route stalled at waypoint {cursor}; final position {:?}",
            w.view(id).heroes[0].at
        );
    }

    #[test]
    fn direct_route_and_nonfinite_clicks_and_axis_resolution() {
        let a = Point::new(436., 695.);
        let b = Point::new(530., 695.);
        assert_eq!(plan(a, b), Some(vec![b]));
        assert_eq!(plan(a, Point::new(WIDTH + 1., 695.)), None);
        assert_eq!(plan(a, Point::new(f32::NAN, 695.)), None);
        assert_eq!(plan(a, Point::new(889., 530.)), None);
        assert_eq!(axes(0., 0.), (0, 0));
        let (x, z) = axes(1., 0.23);
        assert!(x > 120 && (27..31).contains(&z));
    }
}
