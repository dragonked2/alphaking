use super::{hash, mipmap};
use macroquad::prelude::*;

struct Piece {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> &'a [u8] {
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        a
    }
    fn word(&mut self) -> usize {
        u16::from_le_bytes(self.take(2).try_into().unwrap()) as usize
    }
    fn float(&mut self) -> f32 {
        f32::from_le_bytes(self.take(4).try_into().unwrap())
    }
}
const FOOTHILL_OUTCROPS: [(f32, f32, f32, f32, f32, usize); 5] = [
    (1980., 772., 149., 115., 0.16, 0usize),
    (990., 1335., 159., 100., 1.23, 1),
    (710., 1321., 115., 86., 2.10, 1),
    (-155., 480., 127., 97., 0.64, 0),
    (1312., -160., 138., 95., 0.33, 1),
];

pub fn river_rocks(low: bool) -> Vec<Mesh> {
    let mut r = Reader(include_bytes!("../../../assets/river-stones.vrm"));
    assert_eq!(r.take(4), b"VRM1");
    let n = r.word();
    let mut models = Vec::with_capacity(n);
    for _ in 0..n {
        let pieces = r.word();
        let mut model = Vec::with_capacity(pieces);
        for _ in 0..pieces {
            let count = r.word();
            let size = r.word();
            let mut vertices = Vec::with_capacity(count);
            for _ in 0..count {
                let position = vec3(r.float(), r.float(), r.float());
                let normal = vec3(r.float(), r.float(), r.float()).extend(0.);
                let uv = vec2(r.float(), r.float());
                vertices.push(Vertex {
                    position,
                    normal,
                    uv,
                    color: [255; 4],
                });
            }
            let indices = (0..size).map(|_| r.word() as u16).collect();
            model.push(Piece { vertices, indices });
        }
        models.push(model);
    }
    assert!(r.0.is_empty());
    let texture = Texture2D::from_file_with_format(
        include_bytes!("../../../assets/river-stones.jpg"),
        Some(ImageFormat::Jpeg),
    );
    mipmap(&texture, false);
    let placed = [
        (799., 583., 33., 42.),
        (804., 569., 14., 10.),
        (827., 596., 17., 21.),
        (805., 875., 36., 37.),
        (789., 869., 17., 20.),
        (815., 849., 23., 21.),
        (980., 568., 28., 34.),
        (950., 564., 21., 18.),
        (962., 856., 35., 32.),
        (1039., 812., 42., 42.),
        (969., 928., 27., 25.),
        (817., 1010., 41., 28.),
        (636., 896., 29., 26.),
        (613., 911., 13., 16.),
    ];
    let mut meshes = Vec::new();
    for (i, &(x, z, sx, sy)) in placed.iter().enumerate() {
        if low && i % 3 == 2 {
            continue;
        }
        let shape = i % 2;
        let sub = usize::from(low || i > 8 || i % 3 != 0);
        let a = hash(i as u32 + 88) * std::f32::consts::TAU;
        let q = Quat::from_rotation_y(a);
        let tint = if (778. ..=1040.).contains(&x) {
            Color::new(
                0.58 + 0.11 * hash(i as u32 + 30),
                0.67 + 0.13 * hash(i as u32 + 21),
                0.62 + 0.14 * hash(i as u32 + 23),
                1.,
            )
        } else {
            Color::new(
                0.86 + hash(i as u32 + 30) * 0.14,
                0.89 + hash(i as u32 + 21) * 0.10,
                0.78 + hash(i as u32 + 23) * 0.15,
                1.,
            )
        };
        for piece in &models[shape * 2 + sub] {
            let scale = vec3(sx, sy, sx);
            let vertices = piece
                .vertices
                .iter()
                .map(|v| Vertex {
                    position: q * (v.position * scale) + vec3(x, 0.14, z),
                    normal: (q * (v.normal.truncate() / scale).normalize_or_zero()).extend(0.),
                    uv: v.uv,
                    color: tint.into(),
                })
                .collect();
            meshes.push(Mesh {
                vertices,
                indices: piece.indices.clone(),
                texture: Some(texture.clone()),
            });
        }
    }
    // Exposed toes of the valley scarps: the same licensed photogrammetry
    // at the coarse authored LOD. They are completely beyond the physics
    // bounds and partially buried in the analytic foothill surface.
    for (i, &(x, z, sx, sy, a, shape)) in FOOTHILL_OUTCROPS.iter().enumerate() {
        if low && i > 1 {
            continue;
        }
        let rotation = Quat::from_rotation_y(a);
        // Lower into the lowest neighbouring sampled bed, not merely the
        // analytical height at the pivot which can overhang a steep grid.
        let t = sx * 0.19;
        let bed = [(x - t, z), (x + t, z), (x, z - t), (x, z + t), (x, z)]
            .into_iter()
            .map(|(px, pz)| super::ridges::foothill_surface(px, pz))
            .fold(f32::INFINITY, f32::min);
        let rest = vec3(x, bed - sy * 0.23 - 4., z);
        let scale = vec3(sx, sy, sx);
        for piece in &models[shape * 2 + 1] {
            let vertices = piece
                .vertices
                .iter()
                .map(|v| Vertex {
                    position: rest + rotation * (v.position * scale),
                    normal: (rotation * (v.normal.truncate() / scale).normalize_or_zero())
                        .extend(0.),
                    color: [187, 181, 163, 255],
                    uv: v.uv,
                })
                .collect();
            meshes.push(Mesh {
                vertices,
                indices: piece.indices.clone(),
                texture: Some(texture.clone()),
            });
        }
    }
    meshes
}

#[cfg(test)]
mod realism_tests {
    use super::*;
    #[test]
    fn scanned_outcrops_are_entirely_beyond_the_collision_map() {
        use lantern_vale::world::{DEPTH, WIDTH};
        for (x, z, sx, sy, a, shape) in FOOTHILL_OUTCROPS {
            let extent = sx * std::f32::consts::FRAC_1_SQRT_2;
            assert!(x + extent < 0. || x - extent > WIDTH || z + extent < 0. || z - extent > DEPTH);
            assert!(shape < 2 && a.is_finite() && sy > 0.);
            assert!(super::super::ridges::foothill_surface(x, z).is_finite());
        }
    }
}
