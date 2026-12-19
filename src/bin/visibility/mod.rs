//! Conservative CPU frustum culling for static scenery. Bounds are rebuilt only
//! when the quality preset changes; gameplay and the sun-map keep the full scene.
use macroquad::prelude::*;

#[derive(Clone, Copy)]
pub struct Bounds {
    center: Vec3,
    half: Vec3,
}

impl Bounds {
    /// Conservative bounds for a traveler, including weapon trails.
    /// AI continue simulating when their render work is skipped.
    pub fn traveler(x: f32, z: f32) -> Self {
        Self { center: vec3(x, 27., z), half: vec3(70., 55., 70.) }
    }

    pub fn of(mesh: &Mesh) -> Self {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = Vec3::splat(f32::NEG_INFINITY);
        for v in &mesh.vertices {
            lo = lo.min(v.position);
            hi = hi.max(v.position);
        }
        Self {
            center: (lo + hi) * 0.5,
            // The Enhanced vertex shader displaces static banner vertices
            // by as much as two world units in either x direction.
            half: (hi - lo) * 0.5 + vec3(2.2, 0.1, 0.8),
        }
    }
}

pub struct Frustum([Vec4; 6]);

impl Frustum {
    pub fn from_clip(clip: Mat4) -> Self {
        let m = clip.transpose();
        let w = m.w_axis;
        Self([
            w + m.x_axis,
            w - m.x_axis,
            w + m.y_axis,
            w - m.y_axis,
            w + m.z_axis,
            w - m.z_axis,
        ])
    }

    pub fn includes(&self, bounds: Bounds) -> bool {
        self.0.iter().all(|p| {
            let normal = vec3(p.x, p.y, p.z);
            let furthest = normal.dot(bounds.center) + p.w + normal.abs().dot(bounds.half);
            // Keep invalid bounds visible so a bad asset cannot disappear
            // an entire batch. The comparison also keeps tangent geometry.
            !furthest.is_finite() || furthest >= 0.
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bbox(center: Vec3, half: f32) -> Bounds {
        Bounds {
            center,
            half: Vec3::splat(half),
        }
    }

    #[test]
    fn culls_only_boxes_entirely_outside_a_clip_plane() {
        let frustum = Frustum::from_clip(Mat4::IDENTITY);
        assert!(frustum.includes(bbox(Vec3::ZERO, 0.1)));
        assert!(frustum.includes(bbox(vec3(1.25, 0., 0.), 0.25)));
        for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
            assert!(!frustum.includes(bbox(axis * 1.5, 0.2)));
            assert!(!frustum.includes(bbox(axis * -1.5, 0.2)));
        }
    }

    #[test]
    fn perspective_keeps_eye_crossing_mesh_and_rejects_behind() {
        let clip = Mat4::perspective_rh_gl(1., 16. / 9., 2., 40.)
            * Mat4::look_at_rh(vec3(6., 10., 2.), vec3(6., 10., 3.), Vec3::Y);
        let frustum = Frustum::from_clip(clip);
        assert!(frustum.includes(bbox(vec3(6., 10., 8.), 1.)));
        assert!(frustum.includes(bbox(vec3(6., 10., 3.), 2.)));
        assert!(!frustum.includes(bbox(vec3(6., 10., -6.), 1.)));
        assert!(!frustum.includes(bbox(vec3(40., 10., 8.), 1.)));
        assert!(!frustum.includes(bbox(vec3(6., 10., 45.), 1.)));
    }
}
