//! Animated shrine bowls for the self-contained night rehearsal. Geometry is
//! purely visual; plinth collision is shared by the world and pathfinder.
use super::pos;
use lantern_vale::world::{COURT_BRAZIERS, Point};
use macroquad::prelude::*;

use std::cell::OnceCell;

const EXHAUST: [Vec3; 2] = [vec3(1395., 117., 239.), vec3(1525., 117., 239.)];
pub struct Bowls(Mesh, Mesh, OnceCell<Option<Material>>);

fn smoke_material() -> Option<Material> {
    use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, Equation};
    load_material(
        ShaderSource::Glsl {
            vertex: r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Model;
uniform mat4 Projection;
varying mediump vec2 uv;
varying lowp vec4 dirt;
void main() {
    uv=texcoord;
    dirt=color0/255.;
    gl_Position=Projection*Model*vec4(position,1.);
}
"#,
            fragment: r#"#version 100
precision mediump float;
varying mediump vec2 uv;
varying lowp vec4 dirt;
void main() {
    vec2 p=uv;
    float swirl=sin(p.x*9.+p.y*7.);
    float core=1.-smoothstep(.20,1.,dot(p,p)+.13*swirl);
    float rim=(1.-smoothstep(.60,1.,dot(p,p)))-core*.77;
    float alpha=dirt.a*max(0.,core*.86+rim*.30);
    vec3 haze=dirt.rgb*(.79+.25*swirl+.15*p.y);
    gl_FragColor=vec4(haze*alpha,alpha);
}
"#,
        },
        MaterialParams {
            pipeline_params: PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write: false,
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::One,
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .map_err(|error| eprintln!("Furnace haze disabled: {error:?}"))
    .ok()
}

fn glow(r: f32, g: f32, b: f32, a: f32) -> Color {
    Color::new(r, g, b, a)
}

impl Bowls {
    pub fn new() -> Self {
        Self(
            Mesh {
                vertices: Vec::with_capacity(880),
                indices: Vec::with_capacity(1280),
                texture: None,
            },
            Mesh {
                vertices: Vec::with_capacity(64),
                indices: Vec::with_capacity(96),
                texture: None,
            },
            OnceCell::new(),
        )
    }
    fn quad(&mut self, p: [Vec3; 4], colors: [Color; 4]) {
        let n = self.0.vertices.len() as u16;
        self.0
            .vertices
            .extend(p.into_iter().zip(colors).map(|(position, c)| Vertex {
                position,
                uv: Vec2::ZERO,
                color: c.into(),
                normal: vec4(0., 1., 0., -21.),
            }));
        self.0.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
    }
    /// True means the caller needs to rebind the outdoor material.
    pub fn draw(&mut self, at: Point, eye: Vec3, low: bool, quiet: bool) -> bool {
        let t = if quiet {
            0.15
        } else {
            (get_time() % 900.) as f32
        };
        self.0.vertices.clear();
        self.0.indices.clear();
        for (i, bowl) in COURT_BRAZIERS.into_iter().enumerate() {
            if at.distance(bowl) > 380. {
                continue;
            }
            let root = pos(bowl, 22.4);
            let toward = eye - root;
            let direction = vec3(toward.x, 0., toward.z).normalize_or_zero();
            let across = Vec3::new(direction.z, 0., -direction.x);
            let u = t * 5.2 + i as f32 * 2.4;
            let amber = glow(1., 0.29, 0.047, 0.64);
            let gold = glow(1., 0.63, 0.14, 0.86);
            let white = glow(1., 0.88, 0.43, 0.92);
            let clear = glow(1., 0.18, 0.019, 0.);
            for layer in 0..if low { 3 } else { 6 } {
                let j = layer as f32 - 2.;
                let wave = (u * 1.31 + j * 1.64).sin();
                let rise = (u * 0.82 + j * 1.83).cos();
                let a = root + across * (j * 1.78);
                let b = a + Vec3::Y * (9. + wave * 3.1) + across * (wave * 1.2);
                let c = b + Vec3::Y * (8. + rise * 3.4) + across * (1.1 + wave * 1.8);
                let w = (2.65 + j.abs() * 0.24) * if layer == 0 { 1.2 } else { 1. };
                self.quad(
                    [
                        a - across * w,
                        b - across * w * 0.55,
                        b + across * w * 0.55,
                        a + across * w,
                    ],
                    [
                        amber,
                        if layer % 2 == 0 { gold } else { white },
                        gold,
                        amber,
                    ],
                );
                self.quad(
                    [
                        b - across * w * 0.55,
                        c,
                        c + across * 0.21,
                        b + across * w * 0.55,
                    ],
                    [gold, clear, clear, amber],
                );
            }
            let sparks = if quiet {
                0
            } else if low {
                8
            } else {
                19
            };
            for j in 0..sparks {
                let seed = j as f32 * 2.3998 + i as f32;
                let p = (t * (0.37 + 0.017 * (j % 7) as f32) + seed * 0.319).fract();
                let drift = (seed + t * 0.52).sin() * (4. + p * 9.);
                let at = root
                    + across * drift
                    + direction * ((seed * 1.73).sin() * (5. + p * 8.))
                    + Vec3::Y * (6. + p * (35. + j as f32 % 5. * 4.));
                let width = (1. - p) * 0.70 + 0.19;
                let core = glow(1., 0.52 + 0.36 * (1. - p), 0.14, 0.76 * (1. - p));
                self.quad(
                    [
                        at - across * width,
                        at + Vec3::Y * (width * 1.8),
                        at + across * width,
                        at - Vec3::Y * width,
                    ],
                    [core, core, core, clear],
                );
            }
        }
        if !self.0.indices.is_empty() {
            draw_mesh(&self.0);
        }
        if quiet || at.distance(Point::new(1460., 239.)) > 430. {
            return false;
        }
        self.1.vertices.clear();
        self.1.indices.clear();
        let mut emitters = EXHAUST;
        emitters.sort_by(|a, b| b.distance_squared(eye).total_cmp(&a.distance_squared(eye)));
        for (i, root) in emitters.into_iter().enumerate() {
            let count = if low { 3 } else { 7 };
            // Back-to-front up the column. Newer packets stay narrower and
            // lighter near the mouth; downwind layers coalesce as they rise.
            let mut phases = [0.; 7];
            for (j, v) in phases[..count].iter_mut().enumerate() {
                *v = (t * 0.19 + (j as f32 + i as f32 * 0.4) / count as f32).fract();
            }
            phases[..count].sort_by(|a, b| b.total_cmp(a));
            for p in phases[..count].iter().copied() {
                let drift = vec3(
                    24.0 * p * p + (t * 0.53 + p * 12.).sin() * p * 6.0,
                    3. + 61. * p,
                    -14. * p * p + (t * 0.35 + p * 8.).cos() * p * 7.,
                );
                let root = root + drift;
                let sight = (eye - root).normalize_or_zero();
                let side = Vec3::Y.cross(sight).normalize_or(Vec3::X) * (9.5 + 17.0 * p);
                let up = sight.cross(side).normalize_or(Vec3::Y) * (10.0 + 12.0 * p);
                let opacity = (1. - p) * (0.30 + 0.13 * (1. - p));
                let c = Color::new(
                    0.24 + p * 0.13,
                    0.137 + p * 0.125,
                    0.123 + p * 0.078,
                    opacity,
                );
                let index = self.1.vertices.len() as u16;
                for ((a, b), position) in [
                    ((-1., -1.), root - side - up),
                    ((1., -1.), root + side - up),
                    ((1., 1.), root + side + up),
                    ((-1., 1.), root - side + up),
                ] {
                    self.1
                        .vertices
                        .push(Vertex::new(position.x, position.y, position.z, a, b, c));
                }
                self.1
                    .indices
                    .extend([index, index + 1, index + 2, index, index + 2, index + 3]);
            }
        }
        if let Some(shader) = self.2.get_or_init(smoke_material) {
            gl_use_material(shader);
            draw_mesh(&self.1);
            true
        } else {
            false
        }
    }
}
