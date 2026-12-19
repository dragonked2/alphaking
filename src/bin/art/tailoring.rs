//! Small school-specific pieces in the courier's joint space. One reusable
//! triangle batch shares a small fibre map generated once at load.
use super::Landmarks;
use lantern_vale::world::School;
use macroquad::prelude::*;

const BRONZE: f32 = -27.;
const SILK: f32 = -31.;
const LEATHER: f32 = -32.;
const STEEL: f32 = -29.;
const OLD_GOLD: Vec3 = vec3(0.57, 0.44, 0.28);
const THREAD: Vec3 = vec3(0.71, 0.592, 0.384);
const LEAF: Vec3 = vec3(0.171, 0.348, 0.303);
const INK: Vec3 = vec3(0.095, 0.12, 0.139);

pub(super) struct Tailor {
    mesh: Mesh,
    low: bool,
}
impl Tailor {
    pub(super) fn new(low: bool) -> Self {
        let limit = if low { 780 } else { 1980 };
        Self {
            mesh: Mesh {
                vertices: Vec::with_capacity(limit),
                indices: Vec::with_capacity(limit),
                texture: None,
            },
            low,
        }
    }
    pub(super) fn load(low: bool) -> Self {
        let mut out = Self::new(low);
        // Concentric bindings intersect longitudinal reeds on the hat.
        // A second lane carries rubbed grain for the buckle and straps.
        let mut reed = Image::gen_image_color(512, 256, WHITE);
        for v in 0..256 {
            for u in 0..256 {
                let p = vec2(u as f32 - 127.5, v as f32 - 127.5);
                let scuff = 0.905
                    + 0.062 * (p.x * 0.71 + p.y * 0.18).sin()
                    + 0.096 * (p.x * 1.737 - p.y * 0.924).cos() * (p.y * 0.47).sin()
                    - 0.111 * (p.x * 1.51 + (p.y * 0.11).sin() * 4.).sin().powi(8);
                reed.set_pixel(256 + u, v, Color::new(scuff, scuff, scuff, 1.));
                let radius = p.length();
                if radius > 124. {
                    continue;
                }
                let a = p.y.atan2(p.x);
                let cane = (radius * 2.32 + (a * 23.).sin() * 0.45).sin();
                let strut = (a * 64. + radius * 0.069).cos();
                let rub = 0.88 + 0.094 * cane + 0.074 * strut - 0.094 * (strut * 8. - 7.).max(0.)
                    + 0.033 * (a * 21. + radius * 0.3).sin();
                reed.set_pixel(u, v, Color::new(rub, rub * 0.967, rub * 0.914, 1.));
            }
        }
        out.mesh.texture = Some(super::courier::texture(reed, low));
        out
    }
    pub(super) fn draw(&mut self, school: School, marks: &Landmarks) {
        self.fit(school, marks);
        draw_mesh(&self.mesh);
    }
    fn fit(&mut self, school: School, m: &Landmarks) {
        self.mesh.vertices.clear();
        self.mesh.indices.clear();
        let dye = match school {
            School::JadeBlade => LEAF,
            School::MistFan => vec3(0.26, 0.335, 0.53),
            School::StoneStaff => vec3(0.49, 0.21, 0.095),
        };
        if school != School::MistFan {
            self.mantle(m, dye);
            self.seal(m, dye);
        }
        match school {
            School::JadeBlade => self.knot(m),
            School::MistFan => self.coat_pin(m),
            School::StoneStaff => self.pauldrons(m),
        }
        debug_assert!(self.mesh.indices.len() <= if self.low { 810 } else { 1980 });
    }
    fn face(&mut self, p: [Vec3; 3], orient: Vec3, tint: Vec3, tag: f32) {
        let mut n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(orient);
        if n.dot(orient) < 0. {
            n = -n;
        }
        let color = Color::new(tint.x, tint.y, tint.z, 1.);
        for point in p {
            let uv = vec2(
                0.75 + (point.x + point.z * 0.43) / 46.,
                0.5 + (point.y - 32. + point.z * 0.36) / 24.,
            );
            let mut v = Vertex::new2(point, uv.clamp(vec2(0.504, 0.01), vec2(0.995, 0.99)), color);
            v.normal = n.extend(tag);
            self.mesh.indices.push(self.mesh.vertices.len() as u16);
            self.mesh.vertices.push(v);
        }
    }
    fn panel(&mut self, [a, b, c, d]: [Vec3; 4], n: Vec3, tint: Vec3, tag: f32) {
        self.face([a, b, c], n, tint, tag);
        self.face([a, c, d], n, tint, tag);
    }
    fn binding(&mut self, a: Vec3, b: Vec3, w: f32, normal: Vec3, tint: Vec3, tag: f32) {
        let side = (b - a).cross(normal).normalize_or(Vec3::Y) * w;
        self.panel([a - side, b - side, b + side, a + side], normal, tint, tag);
    }
    fn boss(&mut self, center: Vec3, up: Vec3, r: f32, metal: Vec3) {
        let left = Vec3::X * r;
        let tip = up * r * 0.93;
        let front = Vec3::X.cross(up).normalize_or(Vec3::Z);
        for (i, p) in [left, tip, -left, -tip].into_iter().enumerate() {
            let q = [tip, -left, -tip, left][i];
            self.face(
                [center + p, center + q, center + front * r * 0.36],
                front,
                metal * [1., 0.92, 0.69, 0.82][i],
                BRONZE,
            );
        }
    }
    fn mantle(&mut self, m: &Landmarks, dye: Vec3) {
        let p = |x, y, z| m.spine.transform_point3(vec3(x, y, z) / 24.) * 24.;
        // Layered reed motif, stitched on the front cape rather than a decal.
        let front = m.spine.transform_vector3(Vec3::Z);
        let up = m.spine.transform_vector3(Vec3::Y);
        let a = p(-1.74, 33.57, 3.31);
        let b = p(0.24, 32.04, 4.24);
        let c = p(1.72, 31.03, 4.88);
        let d = p(3.71, 29.74, 4.53);
        for (u, v) in [(a, b), (b, c), (c, d)] {
            self.binding(u, v, 0.425, front, dye * 0.71, SILK);
            let offset = up * 0.39 + front * 0.06;
            self.binding(u + offset, v + offset, 0.066, front, OLD_GOLD, BRONZE);
        }
        self.boss(b + front * 0.13, up, 0.78, THREAD);
        self.boss(b + front * 0.32, up, 0.44, dye);
        if !self.low {
            self.boss(b + front * 0.51, up, 0.14, THREAD);
            for (a, b) in [(a, b), (b, c), (c, d)] {
                for i in 0..3 {
                    let s = i as f32 / 3.;
                    let k = a.lerp(b, s + 0.09) + front * 0.094 - up * 0.22;
                    let j = a.lerp(b, s + 0.23) + front * 0.094 - up * 0.22;
                    self.binding(k, j, 0.04, front, THREAD, SILK);
                }
            }
        }
    }
    fn seal(&mut self, m: &Landmarks, dye: Vec3) {
        let p = |x, y, z| m.spine.transform_point3(vec3(x, y, z) / 24.) * 24.;
        let back = m.spine.transform_vector3(Vec3::NEG_Z);
        let up = m.spine.transform_vector3(Vec3::Y);
        let place = |r: f32, a: f32, z: f32| p(a.cos() * r, 31.49 + a.sin() * r, z);
        let n = if self.low { 9 } else { 16 };
        let turn = std::f32::consts::TAU / n as f32;
        for i in 0..n {
            let a = i as f32 * turn;
            let b = a + turn;
            let inner = place(1.1, a, -4.66);
            let next = place(1.1, b, -4.66);
            self.face([inner, next, p(0., 31.49, -4.78)], back, dye * 0.8, SILK);
            self.panel(
                [inner, place(1.38, a, -4.48), place(1.38, b, -4.48), next],
                back,
                OLD_GOLD,
                BRONZE,
            );
            if !self.low {
                self.panel(
                    [
                        place(1.38, a, -4.48),
                        place(1.63, a, -4.15),
                        place(1.63, b, -4.15),
                        place(1.38, b, -4.48),
                    ],
                    back,
                    INK,
                    LEATHER,
                );
            }
        }
        self.boss(p(0., 31.49, -4.82), -up, 0.59, THREAD);
        for side in [-1., 1.] {
            let l = p(1.09 * side, 31.68, -4.47);
            let q = p(2.51 * side, 32.04, -3.86);
            let r = p(4.74 * side, 32.41, -2.89);
            for (a, b) in [(l, q), (q, r)] {
                self.binding(a, b, 0.25, back, dye * 0.7, SILK);
                self.binding(
                    a + up * 0.212 + back * 0.038,
                    b + up * 0.212 + back * 0.038,
                    0.061,
                    back,
                    OLD_GOLD,
                    BRONZE,
                );
            }
        }
    }
    fn knot(&mut self, m: &Landmarks) {
        let p = |x, y, z| m.head.transform_point3(vec3(x, y, z) / 24.) * 24.;
        let n = m.head.transform_vector3(Vec3::Z);
        let up = m.head.transform_vector3(Vec3::Y);
        let segments = if self.low { 9 } else { 18 };
        for i in 0..segments {
            let at = |k: i32, y: f32| {
                let a = std::f32::consts::TAU * k as f32 / segments as f32;
                p(1.28 * a.cos(), y - 0.33 * a.sin(), -1.96 + 1.15 * a.sin())
            };
            self.panel(
                [
                    at(i, 38.87),
                    at(i + 1, 38.87),
                    at(i + 1, 39.36),
                    at(i, 39.36),
                ],
                -n,
                LEAF * 0.81,
                SILK,
            );
            self.panel(
                [
                    at(i, 39.36),
                    at(i + 1, 39.36),
                    at(i + 1, 39.49),
                    at(i, 39.49),
                ],
                -n,
                OLD_GOLD,
                BRONZE,
            );
        }
        self.binding(
            p(-2.15, 39.54, -1.68),
            p(2.82, 39.03, -1.68),
            0.087,
            n,
            THREAD,
            BRONZE,
        );
        self.boss(p(2.25, 39.10, -1.68), up, 0.44, OLD_GOLD);
        self.boss(p(2.25, 39.10, -1.54), up, 0.29, LEAF);
    }
    fn coat_pin(&mut self, m: &Landmarks) {
        // A low bronze fastening on the upper breast, not a prop over
        // the head. The new cut and hair remain visible from every angle.
        let p = |x, y, z| m.spine.transform_point3(vec3(x, y, z) / 24.) * 24.;
        let normal = m.spine.transform_vector3(Vec3::Z);
        let up = m.spine.transform_vector3(Vec3::Y);
        let a = p(-1.01, 31.72, 3.56);
        let b = p(-0.21, 31.21, 3.69);
        self.binding(a, b, 0.086, normal, OLD_GOLD, BRONZE);
        self.boss(a, up, 0.177, THREAD * 0.84);
        self.boss(b, up, 0.205, OLD_GOLD * 0.82);
    }
    fn pauldrons(&mut self, m: &Landmarks) {
        let n = if self.low { 6 } else { 11 };
        for (side, root) in [1., -1.].into_iter().zip(m.shoulders) {
            let outward = Vec3::X * side;
            let at = |u: f32, t: f32| {
                let a = t * 2.07;
                let (s, c) = a.sin_cos();
                let width = 1.77 + 1.57 * u;
                let x = side * (-0.42 + width * c + 0.58 * u);
                root + vec3(
                    x,
                    2.90 - 4.14 * u - 0.62 * (1. - c) - 0.68 * u * u,
                    width * 1.08 * s,
                )
            };
            for band in 0..3 {
                let k = band as f32 * 0.287;
                let tint = vec3(0.338, 0.207, 0.119) * (1. - k * 0.44);
                for i in 0..n {
                    let a = i as f32 * 2. / n as f32 - 1.;
                    let b = a + 2. / n as f32;
                    let norm =
                        (outward * (a * 2.07).cos() + Vec3::Z * (a * 2.07).sin() + Vec3::Y * 0.33)
                            .normalize();
                    let p = at(k, a);
                    let q = at(k, b);
                    let r = at(k + 0.238, b);
                    let s = at(k + 0.238, a);
                    self.panel([p, q, r, s], norm, tint, LEATHER);
                    self.panel(
                        [s, r, at(k + 0.287, b), at(k + 0.287, a)],
                        norm,
                        OLD_GOLD * (1. - 0.24 * k),
                        BRONZE,
                    );
                    if band == 0 {
                        self.face(
                            [root + Vec3::Y * 3.05 - outward * 0.9, p, q],
                            Vec3::Y,
                            INK * 1.4,
                            STEEL,
                        );
                    }
                    if !self.low && i % 2 == 0 {
                        self.binding(p + norm * 0.03, s + norm * 0.03, 0.044, norm, INK, SILK);
                        let center = s.lerp(p, 0.32) + norm * 0.07;
                        self.boss(center, Vec3::Y, 0.134, THREAD);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
impl Tailor {
    pub(super) fn check_batch(&mut self, school: School, marks: &Landmarks) -> usize {
        self.fit(school, marks);
        assert_eq!(self.mesh.vertices.len(), self.mesh.indices.len());
        assert!(self.mesh.indices.len() < if self.low { 810 } else { 1980 });
        for (i, v) in self.mesh.vertices.iter().enumerate() {
            assert_eq!(i, self.mesh.indices[i] as usize);
            assert!(v.position.is_finite() && v.position.length() < 55.);
            assert!(v.normal.is_finite() && v.normal.truncate().length() > 0.98);
        }
        self.mesh.indices.len() / 3
    }
}
