//! Static meadow and two mountain ranges. Only the grass at the feet of
//! travelers enters the playfield. All large relief is beyond the world rim.
//! No extra per-frame work, generated overlay, collision or navigation state.
mod escarpment;
mod treeline;
use super::{hash, shade};
use lantern_vale::world::{DEPTH, WIDTH};
use macroquad::prelude::*;

#[derive(Clone, Copy)]
struct Ridge {
    x: f32,
    z: f32,
    width: f32,
    length: f32,
    height: f32,
    skew: f32,
}
impl Ridge {
    fn relief(self, x: f32, z: f32) -> f32 {
        let v = (z - self.z) / self.length;
        if v.abs() >= 1. {
            return 0.;
        }
        let phase = self.z * 0.006 + self.x * 0.002;
        // A folded ridge with an asymmetric scarp and a long weathered dip
        // slope. The crest wanders; it isn't the vertex of a radial mound.
        let fold = self.skew * v + 0.11 * ((v * 4.1 + phase).sin() - phase.sin());
        let u = (x - self.x) / self.width + fold;
        let scarp = if self.skew > 0. { -u } else { u };
        let across = (1.
            - if scarp > 0. {
                scarp * 1.23
            } else {
                -scarp * 0.82
            })
        .max(0.);
        let toe = 1. - v.abs().min(1.);
        let crest = toe
            * toe
            * (3. - 2. * toe)
            * (0.78 + 0.13 * (v * 7.3 + phase).cos() + 0.10 * (v * 3.0 - phase).sin());
        let strata = 0.97 + 0.023 * (v * 22. - u * 6. + phase).sin();
        self.height * across.powf(1.35) * crest.powf(0.64) * strata
    }
}

const RIDGES: [Ridge; 14] = [
    Ridge {
        x: 2190.,
        z: 430.,
        width: 400.,
        length: 490.,
        height: 555.,
        skew: 0.26,
    },
    Ridge {
        x: 2130.,
        z: 155.,
        width: 363.,
        length: 295.,
        height: 380.,
        skew: -0.32,
    },
    Ridge {
        x: 2325.,
        z: 640.,
        width: 460.,
        length: 390.,
        height: 430.,
        skew: -0.37,
    },
    Ridge {
        x: 2220.,
        z: 1105.,
        width: 405.,
        length: 490.,
        height: 474.,
        skew: 0.35,
    },
    Ridge {
        x: 2470.,
        z: 1320.,
        width: 560.,
        length: 580.,
        height: 445.,
        skew: -0.26,
    },
    Ridge {
        x: 2710.,
        z: 770.,
        width: 620.,
        length: 600.,
        height: 580.,
        skew: -0.30,
    },
    Ridge {
        x: 3090.,
        z: 1130.,
        width: 740.,
        length: 590.,
        height: 674.,
        skew: 0.30,
    },
    Ridge {
        x: 2900.,
        z: 190.,
        width: 690.,
        length: 555.,
        height: 633.,
        skew: 0.36,
    },
    Ridge {
        x: 420.,
        z: -325.,
        width: 640.,
        length: 401.,
        height: 288.,
        skew: 0.22,
    },
    Ridge {
        x: 1320.,
        z: -369.,
        width: 390.,
        length: 480.,
        height: 456.,
        skew: -0.27,
    },
    Ridge {
        x: 1600.,
        z: -375.,
        width: 580.,
        length: 460.,
        height: 341.,
        skew: 0.30,
    },
    Ridge {
        x: -360.,
        z: 228.,
        width: 470.,
        length: 427.,
        height: 261.,
        skew: 0.17,
    },
    Ridge {
        x: -340.,
        z: 960.,
        width: 445.,
        length: 515.,
        height: 316.,
        skew: -0.25,
    },
    Ridge {
        x: 1150.,
        z: 1500.,
        width: 670.,
        length: 380.,
        height: 264.,
        skew: 0.23,
    },
];

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// Smooth, deterministic world-space fields. No per-tile random tint or
// camera-dependent generation as the traveler crosses a mesh boundary.
pub(super) fn field(x: f32, z: f32) -> f32 {
    let (i, j) = (x.floor() as i32, z.floor() as i32);
    let (u, v) = (smooth(x - i as f32), smooth(z - j as f32));
    let along = |row: i32| {
        let sample = |col: i32| {
            hash((col as u32).wrapping_mul(0x9e3779b9) ^ (row as u32).wrapping_mul(0x85ebca6b))
        };
        sample(i) * (1. - u) + sample(i + 1) * u
    };
    along(j) * (1. - v) + along(j + 1) * v
}

fn height(x: f32, z: f32, distant: bool) -> f32 {
    let rim = (-x).max(x - WIDTH).max(-z).max(z - DEPTH);
    if rim <= 12. {
        return -3.;
    }
    let (mut tall, mut shoulder): (f32, f32) = (0., 0.);
    for (i, ridge) in RIDGES.iter().enumerate() {
        if distant != (5..8).contains(&i) {
            continue;
        }
        let h = ridge.relief(x, z);
        shoulder = shoulder.max(h.min(tall));
        tall = tall.max(h);
    }
    let saddle = (1. - (tall - shoulder) / 130.).clamp(0., 1.) * shoulder * 0.22;
    // Erosion follows connected gullies instead of scattering identical
    // pointed peaks. Two ridged scales expose rock around the clefts.
    // Streams erode the folds on either side of the divide. Domain warping
    // bends the watercourses; ridged octaves cut clefts through the crest.
    let warped = x + 97. * field(x / 176., z / 255.);
    let fold = z + 83. * field(z / 154., x / 216.);
    let watershed = field(warped / 214., fold / 179.);
    let fluting = 1. - (2. * field(warped / 88., fold / 74.) - 1.).abs();
    let cleft = field(warped / 37., fold / 39.);
    let rock = fluting * 0.50 + cleft * 0.30 + watershed * 0.20;
    // Joint-controlled gullies feed a distinct open pass at the end of
    // Reed Road. Keep the descending talus, cut the towering cliff behind
    // the player, and reveal a second, cooler watershed well beyond it.
    let east = smooth((x - WIDTH) / 130.);
    let north = smooth(-z / 112.);
    let road = 694. + 84. * (field(x / 165., 15.) - 0.5);
    let saddle_e = 1. - smooth((z - road).abs() / 319.);
    let saddle_n = 1. - smooth((x - 812.).abs() / 391.);
    let pass = (east * saddle_e + north * saddle_n).min(1.);
    let joint = field(warped / 62. + fold / 106., fold / 233.);
    let scar = smooth((joint - 0.56) * 3.8) * (0.61 + cleft * 0.39);
    let weather = 0.85 + watershed * 0.18 + fluting * 0.105 + cleft * 0.041;
    let crest = (tall + saddle) * weather * (1. - 0.145 * scar);
    let (north_crest, north_weight) = escarpment::section(x, z, distant);
    let north_mix = |other: f32| other * (1. - north_weight) + north_crest * north_weight;
    if distant {
        // The outer divide is not a copy of the nearer ridgeline. A broad
        // river basin frames two higher crags offset from the low saddle.
        let sharp = 1. - (field(x / 171., z / 209.) * 2. - 1.).abs();
        let spine = 985. + 143. * (watershed - 0.5);
        let slope = smooth(1. - ((rim - spine) / 548.).abs());
        let mass = (137. + watershed * 202. + sharp * 68. + cleft * 41.) * slope;
        let saddle = (1. - smooth((z - 720.).abs() / 210.)) * east;
        north_mix(crest.max(mass) * (1. - 0.47 * saddle) * smooth((rim - 490.) / 210.)) - 3.
    } else {
        let apron = smooth((rim - 12.) / 111.);
        let toe =
            (19. + 39. * watershed + 23. * fluting) * smooth(1. - ((rim - 103.) / 161.).abs());
        let outlier =
            (43. + 63. * watershed + 80. * rock) * smooth(1. - ((rim - 342.) / 304.).abs());
        let first = crest.max(outlier) * smooth((rim - 49.) / 204.);
        // Layers of harder sediment form interrupted shelves. Their
        // elevation varies slightly along the bed; no terrace runs unbroken.
        let bank = first * (1. - 0.73 * pass);
        let band = (bank * 0.18 + 2.4 * joint + fold * 0.015).sin();
        let shelf = (smooth((band + 0.55) * 0.92) - 0.5) * 12.;
        // Prominent buttresses alternate with draining re-entrants.
        // Fade them away at the low approaches and across the open pass;
        // each face and its shading still derives from the same height.
        let groove = 1. - (2. * field((warped + fold * 0.19) / 76., fold / 261.) - 1.).abs();
        let drainage = smooth((groove - 0.53) * 2.3);
        let uphill = smooth((bank - 87.) / 128.) * (1. - pass * 0.54);
        let buttress = uphill * (8. * fluting - 24. * drainage);
        let spurs = escarpment::vein_spurs(x, z, WIDTH);
        let relief = ((bank + shelf + buttress - 13. * scar) * (1. - 0.17 * smooth(spurs / 330.)))
            .max(spurs)
            .max(toe)
            + (cleft - 0.5) * 9.;
        north_mix((relief * apron).max(escarpment::headlands(x, z, WIDTH))) - 3.
    }
}

// A terrain chunk has at most 441 vertices and 2400 indices, below the
// existing static mesh limits. Adjacent chunks share analytic border values.
const SIDE: usize = 20;

fn grid(
    out: &mut Vec<Mesh>,
    texture: Option<&Texture2D>,
    width: usize,
    depth: usize,
    at: impl Fn(usize, usize) -> Vertex,
) {
    // The outer silhouette is long and shallow. Spend its budget on
    // horizontal relief instead of unseen faces beyond the divide.
    let step = if depth <= 4 { 40 } else { SIDE };
    for z0 in (0..depth).step_by(SIDE) {
        for x0 in (0..width).step_by(step) {
            let (w, d) = ((width - x0).min(step), (depth - z0).min(SIDE));
            let mut vertices = Vec::with_capacity((w + 1) * (d + 1));
            let mut indices = Vec::with_capacity(w * d * 6);
            for z in z0..=z0 + d {
                for x in x0..=x0 + w {
                    vertices.push(at(x, z));
                }
            }
            for z in 0..d {
                for x in 0..w {
                    let i = (z * (w + 1) + x) as u16;
                    let j = i + w as u16 + 1;
                    // The shorter diagonal keeps long razor-like ridges
                    // from stepping uniformly in one cardinal direction.
                    let y = |k: u16| vertices[usize::from(k)].position.y;
                    if (y(i) - y(j + 1)).abs() < (y(j) - y(i + 1)).abs() {
                        indices.extend([i, j, j + 1, i, j + 1, i + 1]);
                    } else {
                        indices.extend([i, j, i + 1, i + 1, j, j + 1]);
                    }
                }
            }
            out.push(Mesh {
                vertices,
                indices,
                texture: texture.cloned(),
            });
        }
    }
}

fn grass_vertex(x: f32, z: f32) -> Vertex {
    let flood = field(x / 111., z / 130.);
    let grain = field(x / 31., z / 34.);
    let shoulder = field(x / 61., z / 33. + flood * 1.7);
    let road = (z - 695. + 11. * (flood - 0.5)).abs();
    let verge = smooth((road - 48.) / 37.);
    // Drainage from the river bends inland at the bottoms of the gullies.
    let creek = ((x - 895.).abs() - 75. + 62. * (shoulder - 0.5)).abs();
    let wet = (1. - smooth(creek / 62.)) * 0.8 + 0.2 * (1. - flood);
    let track = (1. - smooth((road - 62.) / 42.)).max(
        (1. - smooth(((x - 488.) + 24. * (flood - 0.5)).abs() / 54.)) * smooth((z - 720.) / 74.),
    );
    // All actors and baked foot shadows rest on y=0. Keep micro-relief
    // shallower than the lowest paver and suppress it under roads.
    let border = smooth(
        (x + 60.)
            .min(WIDTH + 60. - x)
            .min(z + 60.)
            .min(DEPTH + 60. - z)
            / 58.,
    );
    let relief = (0.26 * (shoulder - 0.5) + 0.17 * (grain - 0.5)) * verge * border;
    let till = (track * 0.73 + shoulder * 0.34 + flood * 0.24 - wet * 0.47).clamp(0., 1.);
    let valley = field(x / 76. + flood, z / 96. - shoulder);
    let plant = vec3(0.59, 0.78, 0.74).lerp(vec3(0.93, 0.96, 0.76), valley);
    let base = plant.lerp(vec3(1., 0.824, 0.68), till);
    let shade = 0.85 + 0.09 * grain + 0.09 * shoulder - 0.16 * wet;
    let uv = vec2(x + z * 0.22 + 15. * shoulder, z - x * 0.22 + 12. * flood) / 75.;
    let normal = vec3(0.085 * (grain - 0.5), 1., 0.09 * (shoulder - 0.5)).normalize();
    let hue = base * shade;
    Vertex {
        position: vec3(x, relief, z),
        normal: normal.extend(-9.),
        uv,
        color: Color::new(hue.x, hue.y, hue.z, 1.).into(),
    }
}

pub(super) fn ground(grass: Texture2D, low: bool) -> Vec<Mesh> {
    floor_meshes(Some(&grass), low)
}

fn floor_meshes(grass: Option<&Texture2D>, low: bool) -> Vec<Mesh> {
    let (nx, nz) = if low { (40, 28) } else { (80, 55) };
    let mut out = Vec::new();
    grid(&mut out, grass, nx, nz, |ix, iz| {
        grass_vertex(
            -60. + ix as f32 * (WIDTH + 120.) / nx as f32,
            -60. + iz as f32 * (DEPTH + 120.) / nz as f32,
        )
    });
    out
}

const FRONT: [f32; 19] = [
    12., 40., 60., 77., 92., 113., 134., 158., 183., 212., 242., 273., 304., 339., 379., 417.,
    471., 549., 735.,
];
const BACK: [f32; 5] = [490., 841., 998., 1192., 1752.];

// Each side expands with distance to meet its neighbours precisely at the
// corners. Closest detail is sampled more densely without spending the same
// triangle budget on the far side of the distant mountains.
fn rim_point(side: usize, u: f32, rim: f32) -> Vec2 {
    match side {
        0 => vec2((WIDTH + 2. * rim) * u - rim, -rim),
        1 => vec2(WIDTH + rim, (DEPTH + 2. * rim) * u - rim),
        2 => vec2((WIDTH + 2. * rim) * (1. - u) - rim, DEPTH + rim),
        _ => vec2(-rim, (DEPTH + 2. * rim) * (1. - u) - rim),
    }
}

fn mountain(x: f32, z: f32, distant: bool) -> Vertex {
    let y = height(x, z, distant);
    let h = if distant { 58. } else { 31. };
    let west = height(x - h, z, distant);
    let east = height(x + h, z, distant);
    let north = height(x, z - h, distant);
    let south = height(x, z + h, distant);
    let normal = vec3(west - east, h * 2., north - south).normalize();
    let pocket = ((west + east + north + south - 4. * y) / (2. * h)).clamp(0., 1.);
    let forest = smooth((normal.y - 0.42) * 2.) * (1. - smooth((y - 61.) / 196.));
    let strata = field(x / 107. + z / 91., y / 21.);
    let mineral = field(x / 168. - z / 322., (y + x * 0.14 - z * 0.036) / 54.);
    let (mut stone, mut cedar) = if distant {
        (
            vec3(0.78, 0.84, 0.90).lerp(vec3(0.92, 0.92, 0.86), mineral),
            vec3(0.46, 0.64, 0.71),
        )
    } else {
        (
            vec3(0.65, 0.66, 0.64).lerp(vec3(0.84, 0.77, 0.64), mineral),
            vec3(0.23, 0.38, 0.25).lerp(vec3(0.36, 0.47, 0.29), mineral),
        )
    };
    // Exposed vertical fractures stay rocky. Sheltered sloping gullies
    // hold darker cedars, while old scree on higher ledges stays pale.
    let plant = field(x / 121. + strata * 0.4, z / 143. - strata * 0.4);
    let mut patches = (forest * (0.53 + plant * 0.73 + pocket * 0.25)).clamp(0., 1.);
    if !distant && (z < -24. || x > WIDTH + 96.) {
        let (_, north_base) = escarpment::section(x, z, false);
        let spurs = escarpment::vein_spurs(x, z, WIDTH);
        let east = smooth((escarpment::headlands(x, z, WIDTH).max(spurs) - 22.) / 131.);
        let north = north_base.max(east * 0.74);
        let (bed, face) = if east > north_base {
            escarpment::stone(z, x - WIDTH, y, normal.y, mineral)
        } else {
            escarpment::stone(x, z, y, normal.y, mineral)
        };
        let cool_seam = field(z / 71. + y / 106., x / 183.);
        let layered = bed.lerp(
            vec3(0.39, 0.44, 0.42),
            smooth((spurs - 94.) / 237.) * smooth((cool_seam - 0.30) / 0.49) * (0.22 + face * 0.47),
        );
        stone = stone.lerp(layered, north * (0.44 + face * 0.56));
        cedar = cedar.lerp(vec3(0.28, 0.43, 0.37), north * 0.62);
        let grove = smooth((normal.y - 0.47) / 0.32)
            * (1. - smooth((y - 97.) / 129.))
            * (0.65 + plant * 0.48);
        patches = (patches + (grove * (1. - face) - patches) * north * 0.84).clamp(0., 1.);
    }
    let ledge = smooth((normal.y - 0.51) / 0.42);
    let light = smooth((y - 227.) / 194.) * ledge * (0.61 + mineral * 0.39);
    let tint = stone
        .lerp(cedar, patches)
        .lerp(vec3(0.94, 0.91, 0.82), light);
    let colour = Color::new(tint.x, tint.y, tint.z, 1.);
    Vertex {
        position: vec3(x, y, z),
        normal: normal.extend(if distant { -2. } else { -1. }),
        uv: vec2(x * 0.83 + z * 0.38, z * 0.71 - y * 0.72) / 198.,
        color: shade(colour, (0.91 + 0.16 * strata) * (1. - 0.24 * pocket)).into(),
    }
}

pub(super) fn foothill_surface(x: f32, z: f32) -> f32 {
    height(x, z, false).max(0.)
}

pub(super) fn meshes(rock: Texture2D, low: bool) -> Vec<Mesh> {
    let cedar = treeline::canopy();
    mountain_meshes(Some(&rock), Some(&cedar), low)
}

// Trade rear-slope triangles for the shrine's north and eastern road views.
fn fore_columns(side: usize) -> usize {
    [120, 90, 80, 70][side]
}

fn mountain_meshes(rock: Option<&Texture2D>, foliage: Option<&Texture2D>, low: bool) -> Vec<Mesh> {
    let mut out = Vec::new();
    for (range, distant) in [(&FRONT[..], false), (&BACK[..], true)] {
        let skip = if low { 2 } else { 1 };
        for side in 0..4 {
            let columns = if distant {
                if side % 2 == 0 { 120 } else { 92 }
            } else {
                fore_columns(side)
            };
            grid(
                &mut out,
                rock,
                columns / skip,
                (range.len() - 1) / skip,
                |ix, iz| {
                    let p = rim_point(side, (ix * skip) as f32 / columns as f32, range[iz * skip]);
                    mountain(p.x, p.y, distant)
                },
            );
        }
    }
    treeline::plant(&mut out, foliage, low);
    out
}
#[cfg(test)]
mod tests {
    #[test]
    fn terrain_batches_preserve_world_limits_and_budget_at_both_detail_levels() {
        use super::*;
        for low in [true, false] {
            let floor = floor_meshes(None, low);
            let mountains = mountain_meshes(None, None, low);
            let mut triangles = 0;
            for mesh in floor.iter().chain(&mountains) {
                triangles += mesh.indices.len() / 3;
                assert!(mesh.indices.len() <= 2400 && mesh.vertices.len() <= 441);
                for v in &mesh.vertices {
                    let p = v.position;
                    assert!(p.is_finite() && v.uv.is_finite() && v.normal.is_finite());
                    assert!((v.normal.truncate().length() - 1.).abs() < 0.001);
                    if v.normal.w == -9. {
                        assert!(p.y.abs() < 0.22);
                        if (p.z - 695.).abs() <= 40. {
                            assert_eq!(p.y, 0.);
                        }
                    } else {
                        assert!(p.x < 0. || p.x > WIDTH || p.z < 0. || p.z > DEPTH);
                    }
                }
                for face in mesh.indices.chunks_exact(3) {
                    let p = |i: u16| mesh.vertices[usize::from(i)].position;
                    let [a, b, c] = [p(face[0]), p(face[1]), p(face[2])];
                    // No degenerate triangles or inward folding of the rings.
                    assert!((b - a).cross(c - a).y.abs() > 1.);
                }
            }
            eprintln!(
                "Terrain low={low}: {triangles} triangles in {} batches",
                floor.len() + mountains.len()
            );
            assert!(triangles <= if low { 6600 } else { 26100 });
            assert!(floor.len() + mountains.len() <= if low { 24 } else { 48 });
        }
    }

    #[test]
    fn treeline_roots_follow_both_rims_and_the_reed_pass_stays_open() {
        use super::*;
        // An actual gap through the near range, not atmospheric wash.
        assert!(height(2190., 695., false) < height(2190., 430., false) * 0.45);
        for low in [true, false] {
            let mut stands = Vec::new();
            treeline::plant(&mut stands, None, low);
            for m in stands {
                assert!(!m.vertices.is_empty());
                for row in m.vertices.chunks_exact(4) {
                    let a = row[0].position;
                    let b = row[3].position;
                    assert_eq!(a.y, b.y);
                    for p in [a, b, (a + b) * 0.5] {
                        assert!(p.y < height(p.x, p.z, false), "detached forest at {p:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn outer_rings_meet_exactly_on_all_four_corners() {
        use super::*;
        for side in 0..4 {
            for &rim in FRONT.iter().chain(&BACK) {
                assert_eq!(rim_point(side, 1., rim), rim_point((side + 1) % 4, 0., rim));
            }
        }
    }

    #[test]
    fn scenery_does_not_intrude_into_the_simulation() {
        use super::*;
        for x in [0., 18., 650., 900., 1450., WIDTH] {
            for z in [0., 18., 400., 690., 1030., DEPTH] {
                assert_eq!(height(x, z, false), -3.);
                assert_eq!(height(x, z, true), -3.);
            }
        }
        assert!(height(2190., 430., false) > 350.);
        assert!(height(3090., 1130., true) > 400.);
    }

    #[test]
    fn new_divides_expose_two_distinct_vertical_beds_and_preserve_eastern_pass() {
        use super::*;
        let north = |x, reach: f32| height(x, -reach, false);
        assert!(north(222., 189.) > north(222., 92.) + 60.);
        assert!(north(222., 340.) > north(222., 227.) + 70.);
        assert!(north(222., 340.) > north(629., 340.) + 80.);
        // The crags are connected but the low eastern shoulder and rear
        // divide do not line up; no new near peak clips over the shrine.
        assert!((330. ..470.).contains(&height(755., -1070., true)));
        for x in (75..=1025).step_by(25) {
            for depth in (95..=610).step_by(20) {
                let (h, mix) = escarpment::section(x as f32, -(depth as f32), false);
                assert!(h < 335. && (0. ..=1.).contains(&mix));
            }
        }
        let lens = |center: f32, distant: bool| {
            let range = if distant { 800..=1330 } else { 130..=630 };
            range
                .step_by(10)
                .map(|z| height(center, -(z as f32), distant))
                .fold(f32::NEG_INFINITY, f32::max)
        };
        assert!(lens(160., false) > lens(620., false) + 70.);
        assert!(lens(805., true) > lens(620., true) + 65.);
        assert!(escarpment::headlands(2120., 402., WIDTH) > 260.);
        assert_eq!(escarpment::headlands(2120., 705., WIDTH), 0.);
    }

    #[test]
    fn ridges_have_asymmetric_slopes_and_tapered_toes() {
        use super::*;
        for r in RIDGES {
            let west = r.relief(r.x - r.width * 0.50, r.z);
            let east = r.relief(r.x + r.width * 0.50, r.z);
            assert!((west - east).abs() > r.height * 0.09);
            assert_eq!(r.relief(r.x, r.z + r.length), 0.);
        }
    }
}
