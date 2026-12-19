//! Native scene resolve. Linear depth is sampled while presenting the existing
//! offscreen scene, before the HUD, without a second depth render or readback.
use macroquad::prelude::*;
pub mod adaptive;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
uniform mat4 Model;
uniform mat4 Projection;
varying highp vec2 uv;
void main() {
    uv=texcoord;
    gl_Position=Projection*Model*vec4(position,1.0);
}
"#;
const FRAGMENT: &str = include_str!("scene.frag");

pub struct EdgeResolve(Material);
impl EdgeResolve {
    pub fn build() -> Option<Self> {
        load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: FRAGMENT,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("pixel", UniformType::Float2),
                    UniformDesc::new("depth_range", UniformType::Float2),
                    UniformDesc::new("project_scale", UniformType::Float2),
                    UniformDesc::new("mode", UniformType::Float3),
                ],
                textures: vec!["SceneDepth".to_owned()],
                ..Default::default()
            },
        )
        .ok()
        .map(Self)
    }

    pub fn begin(
        &self,
        surface: &RenderTarget,
        camera: &Camera3D,
        edge: bool,
        cinema: bool,
        contact: bool,
        mask: bool,
    ) {
        let width = surface.texture.width().max(1.);
        let height = surface.texture.height().max(1.);
        let tan_y = (camera.fovy * 0.5).tan().clamp(0.03, 4.);
        let aspect = camera.aspect.unwrap_or(width / height);
        let depth = surface.render_pass.depth_texture.as_ref();
        let contact = contact && depth.is_some();
        // Always update the sampler. The previous target might have been
        // destroyed during a resize or graphics preset switch.
        self.0
            .set_texture("SceneDepth", depth.unwrap_or(&surface.texture).clone());
        self.0.set_uniform("pixel", vec2(1. / width, 1. / height));
        self.0
            .set_uniform("depth_range", vec2(camera.z_near, camera.z_far));
        self.0
            .set_uniform("project_scale", vec2(tan_y * aspect, tan_y));
        self.0.set_uniform(
            "mode",
            vec3(
                if cinema { 2. } else { edge as u8 as f32 },
                contact as u8 as f32,
                (mask && contact) as u8 as f32,
            ),
        );
        gl_use_material(&self.0);
    }
}

/// A shallow material-detail resolve for the 75% Low render. It samples
/// only the current colour buffer, and is never used for the UI.
pub struct LowResolve(Material);
impl LowResolve {
    pub fn build() -> Option<Self> {
        load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: include_str!("low.frag"),
            },
            MaterialParams {
                uniforms: vec![UniformDesc::new("pixel", UniformType::Float2)],
                ..Default::default()
            },
        )
        .ok()
        .map(Self)
    }

    pub fn begin(&self, surface: &RenderTarget) {
        let v = vec2(
            surface.texture.width().max(1.),
            surface.texture.height().max(1.),
        );
        self.0.set_uniform("pixel", Vec2::ONE / v);
        gl_use_material(&self.0);
    }
}

pub fn low_detail(width: u32, height: u32) -> bool {
    width >= 1024 && height >= 640 && u64::from(width) * u64::from(height) <= 2_100_000
}

pub fn full_size(width: u32, height: u32) -> Option<(u32, u32)> {
    // Bound cost and leave the small-window and Low paths unchanged.
    (width >= 1024 && height >= 640 && u64::from(width) * u64::from(height) <= 2_600_000)
        .then_some((width, height))
}

/// QHD still benefits from grounding; the lighter anti-alias resolve can
/// remain disabled there. At 4K the desktop resolves directly.
pub fn contact_size(width: u32, height: u32) -> Option<(u32, u32)> {
    (width >= 1024 && height >= 640 && u64::from(width) * u64::from(height) <= 3_850_000)
        .then_some((width, height))
}

#[cfg(test)]
mod tests {
    use super::{contact_size, full_size, low_detail};

    #[test]
    fn bounded_render_target_is_only_used_at_deliberate_sizes() {
        assert_eq!(full_size(1280, 800), Some((1280, 800)));
        assert_eq!(full_size(1920, 1080), Some((1920, 1080)));
        assert_eq!(full_size(640, 360), None);
        assert_eq!(full_size(3840, 2160), None);
    }
    #[test]
    fn contact_depth_remains_enabled_at_qhd_but_not_4k_or_tiny_windows() {
        assert_eq!(contact_size(2560, 1440), Some((2560, 1440)));
        assert_eq!(contact_size(3840, 2160), None);
        assert_eq!(contact_size(800, 600), None);
    }
    #[test]
    fn low_detail_is_bounded_to_the_main_desktop_range() {
        assert!(low_detail(1280, 720));
        assert!(low_detail(1920, 1080));
        assert!(!low_detail(3840, 2160));
        assert!(!low_detail(640, 480));
        assert!(!low_detail(u32::MAX, u32::MAX));
    }

    #[test]
    fn inverse_perspective_depth_preserves_the_camera_distances() {
        let n = 10_f32;
        let f = 3750_f32;
        let project = |z| f / (f - n) - n * f / ((f - n) * z);
        let inverse = |raw| n * f / (f - raw * (f - n));
        for z in [n, 38., 80., 320., 1250., f] {
            assert!((inverse(project(z)) - z).abs() < 0.11);
        }
    }
}
