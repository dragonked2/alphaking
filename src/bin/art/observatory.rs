//! Windglass is a working mountain observatory, not an obstacle course.
//! Two covered stone galleries flank the meridian. The great instrument
//! stands on the outer ledge beyond the playable map. No per-frame geometry.
mod dial;
mod galleries;
mod instrument;
use super::{Builder, hash, shade};
use lantern_vale::expedition::{ARCADES, BEACON, KEEPER, SENTINEL};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const LIMESTONE: Color = Color::new(1., 0.90, 0.74, 1.);
const SLATE: Color = Color::new(0.47, 0.49, 0.51, 1.);
const PATINA: Color = Color::new(0.165, 0.305, 0.284, 1.);
const BRONZE: Color = Color::new(0.61, 0.397, 0.187, 1.);
const HONEY: Color = Color::new(0.91, 0.675, 0.32, 1.);
const IRON: Color = Color::new(0.128, 0.132, 0.137, 1.);
const COPPER: f32 = -27.;
const DARK: f32 = -29.;

pub(super) fn clearing(x: f32, z: f32) -> bool {
    ((1360. ..=1680.).contains(&x) && (824. ..=1198.).contains(&z))
        // Keep both chase cameras out of a pine branch on the approach.
        || ((1474. ..=1540.).contains(&x) && (778. ..=824.).contains(&z))
        || ((1372. ..=1474.).contains(&x) && (737. ..=847.).contains(&z))
}

struct Court<'a> {
    paver: &'a mut Builder,
    lime: &'a mut Builder,
    ashlar: &'a mut Builder,
    metal: &'a mut Builder,
    low: bool,
}

pub(super) fn dress(
    path: &mut Builder,
    stone: &mut Builder,
    rock: &mut Builder,
    decor: &mut Builder,
    economy: bool,
) {
    let scales = (path.tiling, stone.tiling, rock.tiling);
    path.tiling = 54.;
    stone.tiling = 45.;
    rock.tiling = 59.;
    let mut court = Court {
        paver: path,
        lime: stone,
        ashlar: rock,
        metal: decor,
        low: economy,
    };
    court.procession();
    court.dial();
    for bounds in ARCADES {
        court.arcade(bounds);
    }
    court.orrery();
    (path.tiling, stone.tiling, rock.tiling) = scales;
}
#[cfg(test)]
mod tests {
    use super::*;

    fn meshes(economy: bool) -> Vec<Mesh> {
        let (mut path, mut stone, mut rock, mut decor) = (
            Builder::new(),
            Builder::new(),
            Builder::new(),
            Builder::new(),
        );
        dress(&mut path, &mut stone, &mut rock, &mut decor, economy);
        [path, stone, rock, decor]
            .into_iter()
            .flat_map(Builder::finish)
            .collect()
    }

    #[test]
    fn gallery_clearance_and_floor_follow_the_map() {
        use lantern_vale::world::{Point, walkable};
        for low in [true, false] {
            let batches = meshes(low);
            let triangles = batches.iter().map(|m| m.indices.len() / 3).sum::<usize>();
            assert!(batches.len() <= 12 && triangles <= if low { 5000 } else { 8500 });
            let mut highs = [0.0f32; 2];
            for v in batches.iter().flat_map(|m| &m.vertices) {
                let p = v.position;
                assert!(v.normal.is_finite() && v.uv.is_finite());
                // The cloth bars overhang the leading edge at y=68. The
                // playable layer below is continuous everywhere else.
                if walkable(Point::new(p.x, p.z)) {
                    assert!(p.y <= 0.97 || p.y > 60., "walkable obstruction: {p:?}");
                }
                for (i, (x0, z0, x1, z1, _)) in ARCADES.iter().copied().enumerate() {
                    if (x0..=x1).contains(&p.x) && (z0..=z1).contains(&p.z) {
                        highs[i] = highs[i].max(p.y);
                    }
                }
            }
            for (i, h) in highs.into_iter().enumerate() {
                assert_eq!(h, ARCADES[i].4);
            }
        }
    }

    #[test]
    fn low_has_a_smaller_mesh_and_combat_spine_is_clear() {
        let enhanced = meshes(false);
        let low = meshes(true);
        let triangles = |meshes: &[Mesh]| meshes.iter().map(|m| m.indices.len() / 3).sum::<usize>();
        eprintln!(
            "Windglass court: {} low, {} high, {} / {} batches",
            triangles(&low),
            triangles(&enhanced),
            low.len(),
            enhanced.len()
        );
        assert!(triangles(&low) * 10 < triangles(&enhanced) * 8);
        for tier in [&low, &enhanced] {
            for mesh in tier {
                let count = mesh.vertices.len();
                assert!(mesh.indices.iter().all(|i| usize::from(*i) < count));
                assert!(mesh.vertices.iter().all(|v| v.position.is_finite()));
                // Tall ruins may border the arena but cannot occupy its central combat lane.
                assert!(mesh.vertices.iter().all(|v| {
                    let p = v.position;
                    (p.x - SENTINEL.x).abs() >= 42. || (p.z - SENTINEL.z).abs() >= 45. || p.y < 1.0
                }));
            }
        }
    }
}
