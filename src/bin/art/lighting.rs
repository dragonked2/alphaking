//! Outdoor light uses a cached sun projection plus a ground-contact field
//! derived from the actual static meshes. Low allocates neither texture.
use macroquad::{camera::Camera, prelude::*};
const MAP: u32 = 2048;
const SUN: Vec3 = vec3(-0.617, 0.473, -0.629);
const SHADOW_SPAN: f32 = 2460.;
const SHADOW_NEAR: f32 = 350.;
const SHADOW_FAR: f32 = 3900.;
const FOCUS_SPAN: f32 = 600.;
const FOCUS_NEAR: f32 = 430.;
const FOCUS_FAR: f32 = 1550.;
const FOCUS_CENTER: Vec3 = vec3(1510., 37., 985.);
const FOCUS_STEP: f32 = 96.;
const FOCUS_MOVE: f32 = 164.;
const FOCUS_INTERVAL: f64 = 1.25;

/// Use a fixed world-space grid, not the vibrating follow camera. A broad
/// texel-band overlap is left between focus cells to keep the blend stable.
fn near_shadow_center(at: Vec2, prior: Option<(Vec2, f64)>, now: f64) -> Option<Vec2> {
    if !at.is_finite() || !now.is_finite() {
        return None;
    }
    if let Some((center, last)) = prior
        && (center.distance_squared(at) <= FOCUS_MOVE * FOCUS_MOVE || now - last < FOCUS_INTERVAL)
    {
        return None;
    }
    Some((at / FOCUS_STEP).round() * FOCUS_STEP)
}
pub const DUSK_CLEAR: Color = Color::new(0.29, 0.14, 0.20, 1.);

pub struct Lighting {
    scene: Material,
    low_scene: Option<Material>,
    depth: Option<Material>,
    depth_detail: Option<Material>,
    detail_clear: Option<Material>,
    detail_matrix: Option<Mat4>,
    detail_origin: Option<(Vec2, f64)>,
    detail_refreshes: u32,
    cinema_detail: bool,
    use_detail_shadow: bool,
    sky: Option<Material>,
    cloud_map: Option<(bool, Texture2D)>,
    light: Option<Camera3D>,
    fallback: Texture2D,
    camera_matrix: Mat4,
    relief_maps: Option<[Texture2D; 4]>,
    contact_map: Option<Texture2D>,
}
impl Lighting {
    #[allow(dead_code)] // Asset bakers use the default configuration.
    pub fn new(scene: &[Mesh], low: bool) -> Option<Self> {
        Self::configured(scene, low, true)
    }

    pub fn configured(scene: &[Mesh], low: bool, use_detail_shadow: bool) -> Option<Self> {
        use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, Equation};
        let params = |enhanced| MaterialParams {
            pipeline_params: PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write: true,
                color_blend: Some(BlendState::new(
                    Equation::Add,
                    BlendFactor::Value(BlendValue::SourceAlpha),
                    BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                )),
                ..Default::default()
            },
            uniforms: vec![
                UniformDesc::new("eye", UniformType::Float3),
                UniformDesc::new("tide", UniformType::Float1),
                UniformDesc::new("mist", UniformType::Float1),
                UniformDesc::new("shadows", UniformType::Float1),
                UniformDesc::new("shade_debug", UniformType::Float1),
                UniformDesc::new("light_matrix", UniformType::Mat4),
                UniformDesc::new("shadow_params", UniformType::Float2),
                UniformDesc::new("detail_matrix", UniformType::Mat4),
                UniformDesc::new("detail_shadow", UniformType::Float1),
                UniformDesc::new("detail_scale", UniformType::Float1),
                UniformDesc::new("cinema_detail", UniformType::Float1),
                UniformDesc::new("ember_court", UniformType::Float1),
                UniformDesc::new("oath_lamp", UniformType::Float4),
                UniformDesc::new("studio", UniformType::Float1),
                UniformDesc::new("vault_ward", UniformType::Float1),
                UniformDesc::new("actor0", UniformType::Float3),
                UniformDesc::new("actor1", UniformType::Float3),
                UniformDesc::new("actor2", UniformType::Float3),
                UniformDesc::new("actor3", UniformType::Float3),
                UniformDesc::new("rig_heel_a", UniformType::Float3),
                UniformDesc::new("rig_heel_b", UniformType::Float3),
                UniformDesc::new("rig_hip", UniformType::Float3),
                UniformDesc::new("rig_chest", UniformType::Float3),
                UniformDesc::new("rig_head", UniformType::Float3),
                UniformDesc::new("rig_visible", UniformType::Float1),
            ],
            textures: if enhanced {
                vec![
                    "SunMap".into(),
                    "RoofNormal".into(),
                    "StoneNormal".into(),
                    "PlasterNormal".into(),
                    "MasonryNormal".into(),
                    "ContactMap".into(),
                    "SkyTex".into(),
                ]
            } else {
                vec!["ContactMap".into(), "SkyTex".into()]
            },
        };
        let scene_source = SCENE.replace("// VALE_DAY_SKY", DAY_SKY);
        let sky_source = SKY_FS.replace("// VALE_DAY_SKY", DAY_SKY);
        let scene_material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: &scene_source,
            },
            params(true),
        )
        .map_err(|error| eprintln!("Enhanced scenery shader unavailable: {error:?}"))
        .ok()?;
        // Compile out the sun projection, normal maps, embroidery and waves
        // detail on Low. Merely switching a draw uniform can leave those
        // branches and sampler bindings resident on an older GL driver.
        let low_shader =
            |src: &str| src.replacen("#version 100", "#version 100\n#define VALE_LOW", 1);
        let low_scene = load_material(
            ShaderSource::Glsl {
                vertex: &low_shader(VERTEX),
                fragment: &low_shader(&scene_source),
            },
            params(false),
        )
        .map_err(|error| eprintln!("Low scenery shader unavailable: {error:?}"))
        .ok();
        let depth_params = |focus| MaterialParams {
            pipeline_params: PipelineParams {
                depth_test: Comparison::LessOrEqual,
                depth_write: true,
                color_write: if focus {
                    (false, false, true, true)
                } else {
                    (true, true, false, false)
                },
                ..Default::default()
            },
            uniforms: vec![
                UniformDesc::new("light_matrix", UniformType::Mat4),
                UniformDesc::new("tide", UniformType::Float1),
                UniformDesc::new("shadows", UniformType::Float1),
                UniformDesc::new("detail_matrix", UniformType::Mat4),
            ],
            ..Default::default()
        };
        let make_depth = |focus| {
            let program = if focus {
                DEPTH.replacen("#version 100", "#version 100\n#define WINDGLASS_DEPTH", 1)
            } else {
                DEPTH.to_owned()
            };
            load_material(
                ShaderSource::Glsl {
                    vertex: VERTEX,
                    fragment: &program,
                },
                depth_params(focus),
            )
            .ok()
        };
        let depth = make_depth(false);
        let depth_detail = use_detail_shadow.then(|| make_depth(true)).flatten();
        let detail_clear = use_detail_shadow
            .then(|| {
                load_material(
                    ShaderSource::Glsl {
                        vertex: r#"#version 100
attribute vec3 position;
uniform mat4 Model;
uniform mat4 Projection;
void main(){gl_Position=Projection*Model*vec4(position,1.);}
"#,
                        fragment: r#"#version 100
precision mediump float;
void main(){gl_FragColor=vec4(1.);}
"#,
                    },
                    MaterialParams {
                        pipeline_params: PipelineParams {
                            color_write: (false, false, true, true),
                            depth_test: Comparison::Always,
                            depth_write: false,
                            ..Default::default()
                        },
                        ..Default::default()
                    },
                )
                .map_err(|e| eprintln!("Local shadow reset unavailable: {e:?}"))
                .ok()
            })
            .flatten();
        let sky = load_material(
            ShaderSource::Glsl {
                vertex: SKY_VS,
                fragment: &sky_source,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("inverse_view", UniformType::Mat4),
                    UniformDesc::new("eye", UniformType::Float3),
                    UniformDesc::new("ember_court", UniformType::Float1),
                    UniformDesc::new("economy", UniformType::Float1),
                    UniformDesc::new("wind_turn", UniformType::Float1),
                ],
                textures: vec!["SkyTex".into()],
                ..Default::default()
            },
        )
        .ok();
        let fallback = Texture2D::from_rgba8(1, 1, &[255, 255, 255, 255]);
        let mut lighting = Self {
            scene: scene_material,
            low_scene,
            depth,
            depth_detail,
            detail_clear,
            detail_matrix: None,
            detail_origin: None,
            detail_refreshes: 0,
            cinema_detail: false,
            use_detail_shadow,
            sky,
            cloud_map: None,
            light: None,
            fallback,
            camera_matrix: Mat4::IDENTITY,
            relief_maps: None,
            contact_map: None,
        };
        lighting.bake(scene, low);
        Some(lighting)
    }
    pub fn bake(&mut self, scene: &[Mesh], low: bool) {
        self.detail_origin = None;
        if self
            .cloud_map
            .as_ref()
            .is_none_or(|(existing, _)| *existing != low)
        {
            let encoded: &[u8] = if low {
                include_bytes!("../../../assets/cloud-layers-low.jpg")
            } else {
                include_bytes!("../../../assets/cloud-layers.jpg")
            };
            let map = Texture2D::from_file_with_format(encoded, Some(ImageFormat::Jpeg));
            super::mipmap(&map, true);
            // A strong texture handle must outlive every sampler submission.
            // Swapping presets replaces the texture instead of holding both.
            if let Some(sky) = &self.sky {
                sky.set_texture("SkyTex", map.clone());
            }
            self.scene.set_texture("SkyTex", map.clone());
            if let Some(scene) = &self.low_scene {
                scene.set_texture("SkyTex", map.clone());
            }
            self.cloud_map = Some((low, map));
        }
        if !low && self.relief_maps.is_none() {
            let load = |bytes| {
                let t = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Jpeg));
                super::mipmap(&t, true);
                t
            };
            let maps = [
                load(include_bytes!("../../../assets/roof_09-normal.jpg")),
                load(include_bytes!(
                    "../../../assets/cobblestone_floor_001-normal.jpg"
                )),
                load(include_bytes!("../../../assets/plaster-normal-1k.jpg")),
                load(include_bytes!("../../../assets/masonry-normal-1k.jpg")),
            ];
            for (name, map) in [
                "RoofNormal",
                "StoneNormal",
                "PlasterNormal",
                "MasonryNormal",
            ]
            .into_iter()
            .zip(&maps)
            {
                self.scene.set_texture(name, map.clone());
            }
            self.relief_maps = Some(maps);
        } else if low {
            for name in [
                "RoofNormal",
                "StoneNormal",
                "PlasterNormal",
                "MasonryNormal",
            ] {
                self.scene.set_texture(name, self.fallback.clone());
            }
            self.relief_maps = None;
        }
        if low || self.depth.is_none() {
            self.scene.set_texture("SunMap", self.fallback.clone());
            self.scene.set_texture("ContactMap", self.fallback.clone());
            self.contact_map = low.then(|| contact_field(scene, true));
            if let Some(material) = &self.low_scene {
                material.set_texture(
                    "ContactMap",
                    self.contact_map.as_ref().unwrap_or(&self.fallback).clone(),
                );
            }
            self.light = None;
            self.detail_matrix = None;
            self.camera_matrix = Mat4::IDENTITY;
            return;
        }
        if let Some(material) = &self.low_scene {
            material.set_texture("ContactMap", self.fallback.clone());
        }
        let contact_map = contact_field(scene, false);
        self.scene.set_texture("ContactMap", contact_map.clone());
        self.contact_map = Some(contact_map);
        let target = render_target_ex(
            MAP,
            MAP,
            RenderTargetParams {
                sample_count: 1,
                depth: true,
            },
        );
        target.texture.set_filter(FilterMode::Nearest);
        let focus = vec3(900., 32., 590.);
        let light = Camera3D {
            position: focus + SUN * 2460.,
            target: focus,
            up: Vec3::Y,
            projection: Projection::Orthographics,
            fovy: SHADOW_SPAN,
            z_near: SHADOW_NEAR,
            z_far: SHADOW_FAR,
            render_target: Some(target),
            ..Default::default()
        };
        self.camera_matrix = light.matrix();
        set_camera(&light);
        unmask_shadow_clear();
        clear_background(WHITE);
        gl_use_material(self.depth.as_ref().unwrap());
        for mesh in scene {
            draw_mesh(mesh);
        }
        gl_use_default_material();
        // Keep the RG coarse projection. B and A contain a second separate
        // 2048² depth projection, refreshed only when static scenery is
        // baked. No larger render target, texture binding or extra frame pass.
        self.detail_matrix = None;
        if self.use_detail_shadow
            && let Some(detail) = &self.depth_detail
        {
            let target = light.render_target.as_ref().expect("owned sun target");
            let focused = Camera3D {
                position: FOCUS_CENTER + SUN * 1000.,
                target: FOCUS_CENTER,
                up: Vec3::Y,
                projection: Projection::Orthographics,
                fovy: FOCUS_SPAN,
                z_near: FOCUS_NEAR,
                z_far: FOCUS_FAR,
                render_target: Some(target.clone()),
                ..Default::default()
            };
            set_camera(&focused); // Flush the first pass before clearing depth.
            let matrix = focused.matrix();
            {
                use macroquad::miniquad::PassAction;
                // Both cameras own a clone of this render pass. Clear only
                // the shared scratch depth, not either encoded color pair.
                unsafe {
                    let g = get_internal_gl();
                    g.quad_context.begin_pass(
                        Some(target.render_pass.raw_miniquad_id()),
                        PassAction::Clear {
                            color: None,
                            depth: Some(1.),
                            stencil: None,
                        },
                    );
                    g.quad_context.end_render_pass();
                }
            }
            gl_use_material(detail);
            for mesh in scene {
                draw_mesh(mesh);
            }
            gl_use_default_material();
            self.detail_matrix = Some(matrix);
        }
        set_default_camera();
        unmask_shadow_clear();
        self.scene.set_texture(
            "SunMap",
            light.render_target.as_ref().unwrap().texture.clone(),
        );
        self.light = Some(light);
    }
    /// Refresh only the packed local projection. Coarse RG never changes,
    /// the B/A target is reused, and Low never calls this. Skip meshes whose
    /// entire world bounds lie outside the local sun frustum.
    pub fn track_detail(
        &mut self,
        scene: &[Mesh],
        bounds: &[crate::visibility::Bounds],
        at: Vec2,
        now: f64,
    ) {
        use macroquad::miniquad::PassAction;
        self.cinema_detail = true;
        let Some(center) = near_shadow_center(at, self.detail_origin, now) else {
            return;
        };
        let (Some(pass), Some(clear), Some(shader)) = (
            self.light
                .as_ref()
                .and_then(|l| l.render_target.as_ref())
                .cloned(),
            self.detail_clear.as_ref(),
            self.depth_detail.as_ref(),
        ) else {
            return;
        };
        let center_3d = vec3(center.x, 37., center.y);
        let focused = Camera3D {
            position: center_3d + SUN * 1000.,
            target: center_3d,
            up: Vec3::Y,
            projection: Projection::Orthographics,
            fovy: FOCUS_SPAN,
            z_near: FOCUS_NEAR,
            z_far: FOCUS_FAR,
            render_target: Some(pass.clone()),
            ..Default::default()
        };
        let mut wipe = Camera2D::from_display_rect(Rect::new(0., 0., MAP as f32, MAP as f32));
        wipe.render_target = Some(pass.clone());
        set_camera(&wipe);
        gl_use_material(clear);
        draw_rectangle(0., 0., MAP as f32, MAP as f32, WHITE);
        gl_use_default_material();
        set_camera(&focused); // Flush the B/A-only wipe before resetting depth.
        unsafe {
            let g = get_internal_gl();
            g.quad_context.begin_pass(
                Some(pass.render_pass.raw_miniquad_id()),
                PassAction::Clear {
                    color: None,
                    depth: Some(1.),
                    stencil: None,
                },
            );
            g.quad_context.end_render_pass();
        }
        let matrix = focused.matrix();
        let light_frustum = crate::visibility::Frustum::from_clip(matrix);
        gl_use_material(shader);
        for (i, mesh) in scene.iter().enumerate() {
            if bounds.get(i).is_none_or(|b| light_frustum.includes(*b)) {
                draw_mesh(mesh);
            }
        }
        gl_use_default_material();
        set_default_camera();
        unmask_shadow_clear();
        self.detail_matrix = Some(matrix);
        self.detail_origin = Some((center, now));
        self.detail_refreshes += 1;
    }

    pub fn detail_refreshes(&self) -> u32 {
        self.detail_refreshes
    }

    pub fn draw_sky(&self, viewpoint: &Camera3D, low: bool, ember_court: bool) {
        let Some(s) = &self.sky else {
            return;
        };
        s.set_uniform("inverse_view", viewpoint.matrix().inverse());
        s.set_uniform("eye", viewpoint.position);
        s.set_uniform("ember_court", ember_court as u8 as f32);
        s.set_uniform("economy", low as u8 as f32);
        s.set_uniform("wind_turn", ((get_time() % 900.) / 900.) as f32);
        gl_use_material(s);
        draw_rectangle(0., 0., screen_width(), screen_height(), WHITE);
        gl_use_default_material();
    }
    pub fn debug(&self) {
        if let Some(light) = &self.light
            && let Some(map) = &light.render_target
        {
            draw_texture_ex(
                &map.texture,
                100.,
                90.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(590., 590.)),
                    flip_y: true,
                    ..Default::default()
                },
            );
        }
    }
    /// X, Z, scale. Set immediately before drawing the outdoor camera;
    /// zero scale disables a caster. Detached rooms ignore these uniforms.
    pub fn actor_shadows(&self, actors: [Vec3; 4]) {
        for (name, actor) in ["actor0", "actor1", "actor2", "actor3"]
            .into_iter()
            .zip(actors)
        {
            self.scene.set_uniform(name, actor);
            if let Some(low) = &self.low_scene {
                low.set_uniform(name, actor);
            }
        }
    }
    pub fn local_actor_rig(&self, rig: Option<[Vec3; 5]>) {
        let visible = f32::from(u8::from(rig.is_some()));
        self.scene.set_uniform("rig_visible", visible);
        if let Some(low) = &self.low_scene {
            low.set_uniform("rig_visible", visible);
        }
        if let Some(points) = rig {
            for (i, (name, point)) in [
                "rig_heel_a",
                "rig_heel_b",
                "rig_hip",
                "rig_chest",
                "rig_head",
            ]
            .into_iter()
            .zip(points)
            .enumerate()
            {
                self.scene.set_uniform(name, point);
                if i < 3
                    && let Some(low) = &self.low_scene
                {
                    low.set_uniform(name, point);
                }
            }
        }
    }

    // Negative profile is reserved for the detached gatehouse. Its lights
    // must not sample the outdoor sun map at the same numeric coordinates.
    pub fn silk_scene(&self, eye: Vec3, low: bool) {
        self.scene(eye, 0., low, false, false);
        let shader = if low {
            self.low_scene.as_ref().unwrap_or(&self.scene)
        } else {
            &self.scene
        };
        shader.set_uniform("ember_court", -1.0_f32);
    }
    pub fn studio_scene(&self, eye: Vec3, low: bool) {
        self.scene(eye, 0., low, false, false);
        let shader = if low { self.low_scene.as_ref().unwrap_or(&self.scene) } else { &self.scene };
        shader.set_uniform("studio", 1.0_f32);
    }

    pub fn chapter_lamp(&self, wick: Vec3, strength: f32) {
        let value = wick.extend(strength.clamp(0., 1.));
        self.scene.set_uniform("oath_lamp", value);
        if let Some(low) = &self.low_scene {
            low.set_uniform("oath_lamp", value);
        }
    }

    pub fn vault_ward(&self, strength: f32) {
        let strength = strength.clamp(0., 1.);
        self.scene.set_uniform("vault_ward", strength);
        if let Some(low) = &self.low_scene {
            low.set_uniform("vault_ward", strength);
        }
    }

    pub fn scene(&self, eye: Vec3, fog: f32, low: bool, debug: bool, ember_court: bool) {
        if low && let Some(material) = &self.low_scene {
            material.set_uniform("eye", eye);
            material.set_uniform("studio", 0.0_f32);
            material.set_uniform("tide", (get_time() % 900.) as f32);
            material.set_uniform("mist", fog);
            material.set_uniform("shade_debug", if debug { 1.0_f32 } else { 0.0_f32 });
            material.set_uniform("ember_court", ember_court as u8 as f32);
            gl_use_material(material);
            return;
        }
        self.scene.set_uniform("eye", eye);
        self.scene.set_uniform("studio", 0.0_f32);
        self.scene.set_uniform(
            "cinema_detail",
            f32::from(u8::from(self.cinema_detail && !low)),
        );
        self.scene
            .set_uniform("shade_debug", if debug { 1.0_f32 } else { 0.0_f32 });
        self.scene.set_uniform("tide", (get_time() % 900.) as f32);
        self.scene.set_uniform("mist", fog);
        self.scene
            .set_uniform("ember_court", ember_court as u8 as f32);
        self.scene.set_uniform("light_matrix", self.camera_matrix);
        self.scene.set_uniform(
            "detail_matrix",
            self.detail_matrix.unwrap_or(Mat4::IDENTITY),
        );
        self.scene.set_uniform(
            "detail_shadow",
            if self.detail_matrix.is_some() && !low {
                1.0_f32
            } else {
                0.0_f32
            },
        );
        self.scene
            .set_uniform("detail_scale", FOCUS_SPAN / (FOCUS_FAR - FOCUS_NEAR));
        self.scene.set_uniform(
            "shadow_params",
            vec2(MAP as f32, SHADOW_SPAN / (SHADOW_FAR - SHADOW_NEAR)),
        );
        self.scene.set_uniform(
            "shadows",
            if self.light.is_some() && !low {
                1.0_f32
            } else {
                0.0_f32
            },
        );
        gl_use_material(&self.scene);
    }
}

// Miniquad's OpenGL clear honors the last pipeline's write-mask. The
// near bake writes only BA, so explicitly expose all buffers after the
// flushed bake (and before an all-channel clear). The next scene uses its
// ordinary full-color pipeline; masks aren't touched in per-frame drawing.
fn unmask_shadow_clear() {
    use macroquad::miniquad::{Backend, gl};
    unsafe {
        let ctx = get_internal_gl();
        if ctx.quad_context.info().backend == Backend::OpenGl {
            gl::glColorMask(1, 1, 1, 1);
            gl::glDepthMask(1);
        }
    }
}

// Rasterize three horizontal cuts through posts, steps, walls, stalls and
// low branches. A two-way chamfer pass feathers each cut over a different
// radius. One filtered texel now approximates local contact and sky occlusion
// on the ground, independent of screen resolution or the viewer's direction.
// Coordinate origin (0,0). Low uses four units per texel and keeps a
// compact CPU bake; Enhanced uses two and three longer contact gradients.
const CONTACT_W: usize = 1024;
const CONTACT_H: usize = 704;
fn contact_field(scene: &[Mesh], low: bool) -> Texture2D {
    let divisor = if low { 2 } else { 1 };
    let (w, h) = (CONTACT_W / divisor, CONTACT_H / divisor);
    let unit = 2. * divisor as f32;
    let data = contact_pixels(
        scene,
        w,
        h,
        unit,
        if low { [152, 87, 52] } else { [88, 47, 25] },
    );
    let map = Texture2D::from_rgba8(w as u16, h as u16, data.as_flattened());
    map.set_filter(FilterMode::Linear);
    map
}
fn contact_pixels(
    scene: &[Mesh],
    width: usize,
    height: usize,
    unit: f32,
    steps: [u8; 3],
) -> Vec<[u8; 4]> {
    let mut data = vec![[0_u8, 0, 0, 255]; width * height];
    for mesh in scene {
        for tri in mesh.indices.chunks_exact(3) {
            let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| &mesh.vertices[i as usize]);
            if a.color[3] < 112 || matches!(a.normal.w as i32, -23 | -21 | -9 | -2 | -1) {
                continue;
            }
            let (a, b, c) = (a.position, b.position, c.position);
            let lo = a.y.min(b.y).min(c.y);
            let hi = a.y.max(b.y).max(c.y);
            if lo > 26. || hi < 2.5 {
                continue;
            }
            for (ch, y) in [2.5, 9., 26.].into_iter().enumerate() {
                if !(lo..hi).contains(&y) {
                    continue;
                }
                let mut ends = [Vec2::ZERO; 2];
                let mut count = 0;
                for (p, q) in [(a, b), (b, c), (c, a)] {
                    if (p.y > y) != (q.y > y) {
                        let v = p.lerp(q, (y - p.y) / (q.y - p.y));
                        ends[count] = vec2(v.x, v.z) / unit;
                        count += 1;
                    }
                }
                if count != 2 {
                    continue;
                }
                let samples =
                    ((ends[1] - ends[0]).abs().max_element().ceil() as usize).clamp(1, 2048);
                for k in 0..=samples {
                    let v = ends[0].lerp(ends[1], k as f32 / samples as f32);
                    if v.x >= 0. && v.y >= 0. && v.x < width as f32 && v.y < height as f32 {
                        data[v.y as usize * width + v.x as usize][ch] = 255;
                    }
                }
            }
        }
    }
    spread_grid(&mut data, width, steps);
    data.reverse();
    spread_grid(&mut data, width, steps);
    data.reverse();
    data
}

fn spread_grid(data: &mut [[u8; 4]], width: usize, steps: [u8; 3]) {
    for row in (width..data.len()).step_by(width) {
        for i in row + 1..row + width - 1 {
            for (c, step) in steps.into_iter().enumerate() {
                let straight = data[i - 1][c].max(data[i - width][c]);
                let corner = data[i - width - 1][c].max(data[i - width + 1][c]);
                let diagonal = step.saturating_add((u16::from(step) * 2 / 5) as u8);
                data[i][c] = data[i][c]
                    .max(straight.saturating_sub(step))
                    .max(corner.saturating_sub(diagonal));
            }
        }
    }
}

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;
uniform mat4 Model;
uniform mat4 Projection;
uniform mat4 light_matrix;
uniform mat4 detail_matrix;
uniform float tide;
#ifdef VALE_LOW
#define shadows 0.0
#else
uniform float shadows;
#endif
varying mediump vec2 uv;
varying lowp vec4 colour;
varying highp vec3 world;
varying mediump vec3 n;
varying mediump float silk;
#ifndef VALE_LOW
varying highp vec4 shade_coord;
varying highp vec4 detail_coord;
#endif
void main() {
    vec4 p=Model*vec4(position,1.0);
    if(normal.w < -6.5 && normal.w > -7.5 && shadows>.5) {
        float loose=clamp((92.-p.y)/36.,0.,1.);
        p.x+=sin(tide*1.65+p.z*.083+p.y*.12)*loose*loose*2.0;
    }
    if(abs(normal.w+26.)<.25) {
        float flex=max(p.y-2.,0.)*.033;
        p.x+=flex*flex*(1.9*sin(tide*1.48+p.z*.052)+.37*sin(tide*2.1+p.x*.42));
    }
    if(abs(normal.w+41.)<.25 && shadows>.5){
        // The top seam is pinned to its real rod. Only the hem catches wind.
        float free_edge=texcoord.y*texcoord.y;
        float twitch=sin(tide*1.7+p.z*.047+p.x*.021+texcoord.x*1.5);
        p.x+=free_edge*twitch*.58;
        p.z+=free_edge*(.7+.66*sin(tide*2.2+texcoord.x));
    }
    if((abs(normal.w+23.)<.25||abs(normal.w+40.)<.25) && shadows>.5) {
        float tip=(1.-texcoord.y)*(1.-texcoord.y);
        float turn=tide*.006981317;
        float broad=.5+.5*sin(p.x*.0061+p.z*.00384-13.*turn);
        float gust=sin(172.*turn-p.x*.023-p.z*.030);
        // Gusts travel across the valley; blade roots never slide.
        p.x+=tip*((.54+1.02*broad)*gust+.30*sin(386.*turn+p.y*.061));
        p.z+=tip*.66*gust;
    }
    world=p.xyz;
    n=(Model*vec4(normal.xyz,0.0)).xyz;
    silk=normal.w;
#ifndef VALE_LOW
    shade_coord=light_matrix*p;
    detail_coord=detail_matrix*p;
#endif
    uv=texcoord;
    colour=color0/255.0;
    gl_Position=Projection*p;
}"#;
const DEPTH: &str = r#"#version 100
precision highp float;
uniform sampler2D Texture;
varying mediump vec2 uv;
varying lowp vec4 colour;
void main(){
    if(texture2D(Texture,uv).a*colour.a<.44)discard;
    float d=gl_FragCoord.z*255.0;
#ifdef WINDGLASS_DEPTH
    gl_FragColor=vec4(0.0,0.0,floor(d)/255.0,fract(d));
#else
    gl_FragColor=vec4(floor(d)/255.0,fract(d),1.0,1.0);
#endif
}
"#;
const SCENE: &str = r#"#version 100
#if defined(GL_OES_standard_derivatives) && !defined(VALE_LOW)
#extension GL_OES_standard_derivatives : enable
#define VALE_THREAD_FRAME
#endif
precision highp float;
uniform sampler2D Texture;
uniform sampler2D SunMap;
uniform sampler2D RoofNormal;
uniform sampler2D StoneNormal;
uniform sampler2D PlasterNormal;
uniform sampler2D MasonryNormal;
uniform sampler2D ContactMap;
uniform sampler2D SkyTex;
uniform vec3 actor0;
uniform vec3 actor1;
uniform vec3 actor2;
uniform vec3 actor3;
uniform vec3 rig_heel_a,rig_heel_b,rig_hip;
uniform float rig_visible;
#ifndef VALE_LOW
uniform vec3 rig_chest,rig_head;
#endif
uniform vec3 eye;
uniform float tide;
uniform float mist;
uniform vec2 shadow_params;
uniform float detail_shadow;
uniform float detail_scale;
uniform float cinema_detail;
uniform float ember_court;
uniform vec4 oath_lamp;
uniform float vault_ward;
uniform float studio;
#ifdef VALE_LOW
#define shadows 0.0
#else
uniform float shadows;
#endif
uniform float shade_debug;
varying mediump vec2 uv;
varying lowp vec4 colour;
varying highp vec3 world;
varying mediump vec3 n;
varying mediump float silk;
#ifndef VALE_LOW
varying highp vec4 shade_coord;
varying highp vec4 detail_coord;
#endif
vec3 sun(){return vec3(-.617,.473,-.629);}
#ifndef VALE_LOW
// Stable cell noise for weathering, never a screen overlay. Use only on
// eligible nearby masonry, wood and dirt; Low keeps the actual texture.
float grit_hash(vec2 p) {
    return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);
}
float grit(vec2 p) {
    vec2 a=floor(p);
    vec2 f=fract(p); f=f*f*(3.-2.*f);
    return mix(mix(grit_hash(a),grit_hash(a+vec2(1.,0.)),f.x),
               mix(grit_hash(a+vec2(0.,1.)),grit_hash(a+vec2(1.)),f.x),f.y);
}
#endif
// xy = ground-space position; z = body scale. A compact contact under the
// boots + a widening soft projection under the upper body. These approximate
// moving actors only; architecture uses real mesh depth in the sun pass.
vec2 footprint(vec3 caster) {
    vec2 delta=world.xz-caster.xy;
    if(caster.z<.01 || dot(delta,delta)>12000.) return vec2(0.);
    delta/=max(.1,caster.z);
    float contact=1.-smoothstep(4.,142.,dot(delta,delta));
#ifdef VALE_LOW
    return vec2(contact,0.);
#else
    vec2 heading=normalize(-sun().xz);
    float d=dot(delta,heading);
    float lateral=dot(delta,vec2(-heading.y,heading.x));
    float radius=5.0+4.1*smoothstep(2.,52.,d);
    float edge=3.+.063*max(d,0.);
    float inside=1.-smoothstep(radius-edge,radius+edge,abs(lateral));
    float reach=smoothstep(-5.,3.,d)*(1.-smoothstep(53.,71.,d));
    return vec2(contact,inside*reach);
#endif
}
#ifdef VALE_LOW
// Three actual joints, a bounded patch of receiving ground, no additional
// sampler or shadow pass. Boots leave a sharper penumbra than the torso.
vec2 low_pose_shadow() {
    vec2 delta=world.xz-(rig_heel_a.xz+rig_heel_b.xz)*.5;
    float floor_y=min(rig_heel_a.y,rig_heel_b.y);
    if(dot(delta,delta)>10000.||abs(world.y-floor_y)>7.)return vec2(0.);
    vec2 project=-sun().xz/.473;
    vec2 left=world.xz-(rig_heel_a.xz+max(0.,rig_heel_a.y-world.y)*project);
    vec2 right=world.xz-(rig_heel_b.xz+max(0.,rig_heel_b.y-world.y)*project);
    float steps=1.-smoothstep(2.2,27.,min(dot(left,left),dot(right,right)));
    vec2 core=world.xz-(rig_hip.xz+max(0.,rig_hip.y-world.y)*project);
    vec2 stretch=normalize(project);
    float along=dot(core,stretch)*.62;
    float side=dot(core,vec2(-stretch.y,stretch.x));
    float torso=1.-smoothstep(12.,244.,along*along+side*side);
    float here=1.-smoothstep(2.,7.,abs(world.y-floor_y));
    return vec2(steps,torso*.55)*here;
}
#else
// Project five points of the real skinning pose onto the receiving surface.
// Softness grows as the caster rises from the ground, like a finite sun disk.
vec2 sun_pin(vec3 joint) {
    return joint.xz-(joint.y-world.y)*sun().xz/.473;
}
float form_segment(vec2 point,vec2 a,vec2 b,float ra,float rb,float softness) {
    vec2 line=b-a;
    float u=clamp(dot(point-a,line)/max(dot(line,line),.01),0.,1.);
    float radius=mix(ra,rb,u);
    float d=length(point-(a+line*u));
    return 1.-smoothstep(max(.08,radius-softness),radius+softness,d);
}
vec2 skinned_footprint() {
    vec2 foot_mid=(rig_heel_a.xz+rig_heel_b.xz)*.5;
    vec2 delta=world.xz-foot_mid;
    float floor_y=min(rig_heel_a.y,rig_heel_b.y);
    if(dot(delta,delta)>11449.||abs(world.y-floor_y)>8.0) return vec2(0.);
    vec2 l=sun_pin(rig_heel_a);
    vec2 r=sun_pin(rig_heel_b);
    vec2 hip=sun_pin(rig_hip);
    vec2 chest=sun_pin(rig_chest);
    vec2 head=sun_pin(rig_head);
    float boot=max(1.-smoothstep(1.3,6.0,length(world.xz-l)),
                   1.-smoothstep(1.3,6.0,length(world.xz-r)));
    float legs=max(form_segment(world.xz,l,hip,2.3,5.1,1.65),
                   form_segment(world.xz,r,hip,2.3,5.1,1.65));
    float body=form_segment(world.xz,hip,chest,5.2,8.4,3.1);
    float neck=form_segment(world.xz,chest,head,4.4,4.1,3.6);
    float upper=1.-smoothstep(1.5,7.8,length(world.xz-head));
    float local=1.-smoothstep(2.2,8.,abs(world.y-floor_y));
    return vec2(boot,max(max(legs,body),max(.82*neck,upper)))*local;
}
#endif
// Photographic shoulder before display conversion. Neutral daylight remains
// neutral; compress by a single exposure factor so warm surfaces don't clip
// to flat orange or yellow sheets when their brightest channel saturates.
vec3 display_day(vec3 c) {
    c=max(c,vec3(0.));
    // Headroom for bright plaster and brushed steel; lift middle exposure
    // without raising black. Apply the shoulder to the whole colour, not
    // individual channels, so a bright red surface does not turn yellow.
    float peak=max(c.x,max(c.y,c.z));
    float lift=1.+.25*smoothstep(.015,.17,peak)*(1.-smoothstep(.44,1.35,peak));
    c*=lift;
    peak*=lift;
    float over=max(0.,peak-.66);
    c*=1.-(over-over/(1.+over*2.75))/max(.001,peak);
    vec3 low=12.92*c;
    vec3 high=1.055*pow(max(c,vec3(0.)),vec3(.416667))-.055;
    return mix(low,high,step(vec3(.0031308),c));
}
#ifndef VALE_LOW
// Stable single-scatter GGX approximation with Schlick masking and Fresnel.
// All lighting stays linear until the common display transform.
vec3 reflection(vec3 N,vec3 V,vec3 base,float rough,float metal,float vis,float ao) {
    vec3 L=sun();
    vec3 H=normalize(L+V);
    float nl=clamp(dot(N,L),0.,1.);
    float nv=clamp(abs(dot(N,V)),.03,1.);
    float nh=clamp(dot(N,H),0.,1.);
    float vh=clamp(dot(V,H),0.,1.);
    float a=rough*rough;
    float a2=a*a;
    float b=nh*nh*(a2-1.)+1.;
    float D=a2/(3.14159*b*b);
    float k=.125*(1.+rough)*(1.+rough);
    float G=.25/(mix(k,1.,nv)*mix(k,1.,nl));
    vec3 F0=mix(vec3(.038),base,metal);
    vec3 fres=F0+(1.-F0)*pow(1.-vh,5.);
    vec3 kick=vec3(1.42,1.36,1.25)*min(1.45,nl*vis*D*G)*fres;
    vec3 R=reflect(-V,N);
    float sky=smoothstep(-.28,.43,R.y);
    vec3 env=mix(vec3(.102,.090,.077),vec3(.34,.38,.425),sky);
    vec3 envF=F0+(max(vec3(1.-rough),F0)-F0)*pow(1.-nv,5.);
    return kick+env*envF*ao*(1.-.88*a);
}
#endif
#ifndef VALE_LOW
// Local reflection proxy for the wet courtyard. A ray crossing a
// shopfront sees its dark plinth, warm timber or tiled eaves, not blue sky.
// Soft silhouettes keep the reflection broad enough for uneven cobbles.
vec3 frontage(vec3 ray, float plane, vec3 bounds, vec3 env) {
    float t=(plane-world.x)/max(abs(ray.x),.002)*sign(ray.x);
    vec2 hit=world.zy+t*ray.zy;
    float edge=max(abs(hit.x-bounds.x)-bounds.y,hit.y-bounds.z);
    float wall=(1.-smoothstep(-1.8,1.8,edge))*step(.05,t);
    float bands=smoothstep(-.67,.88,sin(hit.x*.43));
    vec3 wood=mix(vec3(.025,.019,.014),vec3(.23,.146,.076),bands);
    wood=mix(wood,vec3(.026,.041,.038),smoothstep(bounds.z-13.,bounds.z-7.,hit.y));
    return mix(env,wood,wall);
}
vec3 quay_sky(vec3 ray) {
    float open=smoothstep(.06,.52,ray.y);
    vec3 env=mix(vec3(.066,.079,.091),vec3(.67,.79,.94),open);
    // Eastern tea guild and shrine, western store and customs hall.
    env=frontage(ray,1216.,vec3(947.,32.5,76.),env);
    env=frontage(ray,1220.,vec3(1080.,27.,65.),env);
    env=frontage(ray,1100.,vec3(994.,34.,60.),env);
    return frontage(ray,1147.5,vec3(1114.,20.,53.),env);
}
// Shallow puddles under the shrine see a broad reflection of the actual
// red pillars, dark roof and warm paper lamps. Here the wall normal is Z.
vec3 hall_env(vec3 ray) {
    float angle=smoothstep(.04,.53,ray.y);
    vec3 sky=mix(vec3(.15,.17,.19),vec3(.39,.465,.56),angle);
    float t=(world.z-606.)/max(.01,-ray.z);
    vec2 hit=world.xy+ray.xy*t;
    float offset=abs(hit.x-480.);
    float body=(1.-smoothstep(87.,104.,offset))*(1.-smoothstep(91.,115.,hit.y));
    float store=(1.-smoothstep(45.,68.,abs(hit.x-290.)))*(1.-smoothstep(70.,91.,hit.y));
    float beam=smoothstep(.26,.79,cos(offset*.21));
    vec3 red=mix(vec3(.037,.028,.021),vec3(.28,.105,.039),beam);
    red=mix(red,vec3(.016,.032,.043),smoothstep(55.,67.,hit.y));
    vec2 toward=vec2(offset-53.,hit.y-47.);
    red+=vec3(.93,.34,.079)/(1.+dot(toward,toward)*.019);
    return mix(sky,red,max(body,store)*step(.02,t));
}
float visible(vec2 q,vec2 origin,float z,float bias,vec2 receiver_slope,bool focus) {
    vec4 encoded=texture2D(SunMap,q);
    vec2 d=focus?encoded.ba:encoded.rg;
    vec2 centre=(floor(q*shadow_params.x)+.5)/shadow_params.x;
    float adjusted=z+clamp(dot(centre-origin,receiver_slope),-.012,.012);
    return step(adjusted-bias,d.x+d.y/255.0);
}
float sunlight_visibility(vec3 p, vec3 geo, bool focus) {
    vec3 side=normalize(cross(-sun(),vec3(0.,1.,0.)));
    vec3 up=cross(side,-sun());
    float cosine=dot(geo,sun());
    float denom=(cosine<0.?-1.:1.)*max(abs(cosine),.22);
    vec2 slope=vec2(dot(geo,side),dot(geo,up))*(focus?detail_scale:shadow_params.y)/denom;
    // Correct against the receiver plane rather than a constant large lift.
    float bias=focus?(.00057+.00048*(1.-abs(cosine))):(.00068+.00060*(1.-abs(cosine)));
    vec2 grid=p.xy*shadow_params.x;
    vec2 mid=floor(grid)+.5;
    vec2 rel=grid-mid;
    float light=0.;
    for(int i=-1;i<=1;i++){
        for(int j=-1;j<=1;j++){
            vec2 tap=vec2(float(i),float(j));
            vec2 weight=clamp(vec2(1.5)-abs(tap-rel),0.,1.);
            light+=weight.x*weight.y*visible((mid+tap)/shadow_params.x,p.xy,p.z,bias,slope,focus);
        }
    }
    return light*.25;
}
#endif
float firelight(vec2 centre,vec3 normal){
    vec3 ray=vec3(centre.x,29.,centre.y)-world;
    float d=dot(ray,ray);
    if(d>22600.)return 0.;
    float reach=1.-smoothstep(280.,22600.,d);
    float face=max(.17,dot(normal,ray*inversesqrt(max(d,.3))));
    float flicker=.92+.055*sin(tide*5.4+centre.y*.252)+.045*sin(tide*8.3+centre.x*.149);
    return reach*reach*(.36+.64*face)*flicker;
}
// Static paired lanterns. Clipping to the local courtyard beforehand
// avoids per-fragment point-light work in every other outdoor region.
float vault_light(vec3 worldPos, vec3 dir, vec3 source, float radius2){
    vec3 ray=source-worldPos;
    float d=dot(ray,ray);
    float window=1.-smoothstep(140.,radius2,d);
    return window*window*(.32+.68*max(0.,dot(dir,ray*inversesqrt(max(1.,d)))));
}

vec4 grade_scene(vec3 light, bool day, float range, float alpha) {
    float value=dot(light,vec3(.2126,.7152,.0722));
    // Leave black detail and saturated silk intact; compress the brightest
    // channels together. Interior light retains the warm lamp / cool fill split.
    float toe=smoothstep(.045,.37,value);
    float broad=smoothstep(.12,.39,value)*(1.-smoothstep(.63,.95,value));
    vec3 hue=mix(light,vec3(value),day?(.036+.062*broad):.065);
    vec3 result=hue*(day ? (.91+.095*toe+.021*broad) : (.91+.13*toe));
    float fog=smoothstep(610.,1980.,range)*mist;
    result=mix(result,ember_court>.5?vec3(.33,.19,.24):vec3(.64,.72,.77),fog);
    return vec4(result,alpha);
}
// VALE_DAY_SKY

// A shallow optical bed under a single reflective surface. Wave normals now
// reflect the same moving sky as the horizon, not repeating painted bands.
// The bed receives shoreline sediment and depth absorption; it does not fake
// a reflection of buildings or trees this pass cannot actually see.
vec3 river_surface(float range, float direct) {
    vec2 p=world.xz;
    float d=min(p.x-832.,958.-p.x);
    float depth=smoothstep(2.,41.,d);
    float t=tide;
    float a=p.y*.121+p.x*.086-t*1.90+.58*sin(p.x*.049+p.y*.026);
    float b=p.x*.197-p.y*.133+t*1.36+.54*sin(p.y*.039);
    vec2 long_wave=vec2(.044*cos(a)-.029*cos(b),.056*cos(a)+.029*cos(b));
    float near_ripple=1.-smoothstep(170.,510.,range);
    float c=p.x*.61+p.y*.28-t*3.26+1.16*sin(a*.57);
    float e=p.x*.32-p.y*.67+t*4.2+.94*sin(b*.56);
    vec2 ripple=near_ripple*vec2(.011*cos(c)+.013*cos(e),.013*cos(c)-.013*cos(e));
#ifndef VALE_LOW
    // Weak curl driven by the bank rather than stationary blue-on-blue bands.
    float turn=grit(p*.057+vec2(.0,-t*.055))-.5;
    ripple+=vec2(turn,-turn)*(.044*near_ripple);
#endif
    vec2 wave=long_wave+ripple;
    vec3 N=normalize(vec3(wave.x,1.,wave.y));
    vec3 V=normalize(eye-world);
    vec3 R=reflect(-V,N);
    vec3 sky=day_sky(normalize(vec3(R.x,max(.025,R.y),R.z)),t/900.).rgb;
    float nv=clamp(dot(N,V),0.,1.);
    // Wide, dimmed grazing reflection. At high viewing angles the
    // absorption/turbidity wins instead of covering the river in blue paint.
    float fresnel=.025+.81*pow(1.-nv,4.85);
    float trans=exp(-2.10*depth/max(.32,nv));
    float mineral=.55+.25*sin(p.y*.136+p.x*.061)+.20*sin(p.x*.141-p.y*.057);
    vec3 gravel=mix(vec3(.235,.222,.164),vec3(.405,.369,.258),mineral);
    vec3 body=vec3(.085,.156,.144);
    vec3 bed=mix(body,gravel,trans*.81)*(0.66+.34*direct);
    float half_sun=max(0.,dot(N,normalize(sun()+V)));
    float gleam=.46*pow(half_sun,117.)+.050*pow(half_sun,21.);
    // Existing wharf contact remains a shadow, not a pretend flat mirror hull.
    vec2 oa=vec2((p.x-903.)/13.5,(p.y-1118.)/43.5);
    vec2 ob=vec2((p.x-902.)/10.8,(p.y-899.)/34.8);
    float dock=1.-smoothstep(.72,1.40,min(dot(oa,oa),dot(ob,ob)));
    float quay=smoothstep(943.,956.,p.x)*smoothstep(900.,913.,p.y)
        *(1.-smoothstep(1149.,1165.,p.y));
    float covered=.28*dock+.23*quay;
    vec3 colour=mix(bed,sky*(.58+.26*direct),fresnel)*(1.-covered);
    colour+=direct*(1.-covered)*vec3(.67,.57,.42)*gleam;
    float lapping=1.-smoothstep(.40,2.3,abs(d-2.7+.9*sin(a)));
    float fragments=smoothstep(.48,.91,.57*sin(p.y*.343+t*.88)+.43*sin(p.y*.097-b*.55));
    colour+=vec3(.21,.24,.19)*lapping*fragments*near_ripple*.32;
    return colour;
}

void main(){
    vec3 geo=length(n)>.12?normalize(n):vec3(0.0,.92,.39);
    bool ridge=silk<-.5 && silk>-2.5;
    bool flowing=abs(silk+39.)<.35;
    vec4 tex;
    if(flowing) {
        tex=vec4(1.);
    } else if((ridge||abs(silk+34.)<.25) && shadows>.5){
        // A single planar UV degenerates on a steep folded slope and reads
        // as long repeating bands. Blend the three world projections only
        // for Enhanced scenery, without a texture atlas or extra geometry.
        vec3 w=abs(geo);
        w*=w;
        w*=w;
        w/=max(w.x+w.y+w.z,.001);
        float scale=ridge?164.:77.;
        tex=texture2D(Texture,world.zy/scale)*w.x
           +texture2D(Texture,world.xz/scale)*w.y
           +texture2D(Texture,world.xy/scale)*w.z;
    }else{
#ifdef VALE_LOW
        tex=texture2D(Texture,uv);
#else
        // Keep distant road joints and roof tiles in their mip footprint.
        // Oversharpening these repeated textures reads as an outline in motion.
        float bias=abs(silk+35.)<.35?.03:((abs(silk+9.)<.3||abs(silk+8.)<.3)?.11:0.);
        tex=texture2D(Texture,uv,bias);
#endif
    }
#if defined(VALE_THREAD_FRAME)
    if(cinema_detail>.5) {
        // Three axis-aligned texture taps recover detail across a long
        // projected footprint, particularly receding streets and tiled
        // eaves. Fade back to isotropic sampling on front-facing boards,
        // hero surfaces, foliage, and far scenery.
        vec2 u0=dFdx(uv),u1=dFdy(uv);
        float a=dot(u0,u0),b=dot(u1,u1);
        float ratio=max(a,b)/max(1.e-10,min(a,b));
        bool grain_surface=abs(silk+8.)<.45 || abs(silk+10.)<.45 ||
            abs(silk+12.)<.45 || abs(silk+28.)<.35 || abs(silk+35.)<.35;
        if (grain_surface && ratio>2.1 && length(eye-world)<730.) {
            vec2 along=(a>b?u0:u1)*.52;
            along=clamp(along,vec2(-.036),vec2(.036));
            vec3 mid=texture2D(Texture,uv,.0).rgb;
            vec3 l=texture2D(Texture,uv-along,-.10).rgb;
            vec3 r=texture2D(Texture,uv+along,-.10).rgb;
            float mix_tex=smoothstep(2.1,10.,ratio)*(1.-smoothstep(435.,730.,length(eye-world)));
            tex.rgb=mix(tex.rgb,mid*.46+(l+r)*.27,mix_tex);
        }
    }
#endif
    if(ridge){
        // Tame repeating detail at scenic distance, preserve the mesh’s
        // own light/vegetation gradients, and leave playfield fog untouched.
        float grain=dot(tex.rgb,vec3(.2126,.7152,.0722));
        tex.rgb=mix(vec3(.55,.60,.57),tex.rgb,silk<-1.5?.31:.74);
        tex.rgb+=vec3(.058,.048,.037)*(grain-.5);
#ifndef VALE_LOW
        // A shallow dip across the valley bends the exposed bedding.
        // Vertical joints interrupt it; sheltered ledges retain moss.
        // This is world space: no screen-locked stripes or camera drift.
        vec2 uvw=world.xz*.0091;
        float warp=grit(uvw+world.y*.0033);
        float seam=world.y+.17*world.x+.066*world.z+warp*38.;
        vec2 crosscut=vec2(.024*world.x-.031*world.z,world.y*.0079);
        float split=grit(crosscut+vec2(warp*.86,0.));
        float stone=grit(vec2((world.z+world.x)*.0096,seam*.048));
        float crumbs=grit(vec2(crosscut.x*1.71,seam*.109));
        float edge=smoothstep(.42,.62,stone+.14*(crumbs-.5));
        float crack=smoothstep(.64,.87,split+.13*(crumbs-.5));
        float alpine=smoothstep(86.,232.,world.y);
        float damp=smoothstep(.27,.74,geo.y)*smoothstep(.46,.75,warp+.26*split);
        vec3 bank=mix(vec3(.64,.78,.57),vec3(.97,.96,.89),edge);
        tex.rgb*=mix(vec3(1.),bank,damp*(1.-alpine));
        tex.rgb*=.75+.22*edge+.27*crumbs-.33*crack;
#endif
    }
    // Only opaque player panels opt into packed relief. Other actors,
    // foliage, brows and lashes still use the original alpha coverage.
    bool steel=abs(silk+75.)<.35;
    bool tailored=(silk < -55.5 && silk > -59.5)||steel;
    bool cornea=abs(silk+60.)<.35;
    bool complexion=abs(silk+61.)<.35;
    vec2 fibre_slope=(tex.gb-vec2(128./255.))*2.;
    float fibre_rough=clamp((tex.a*255.-128.)/127.,.30,.97);
    if(tailored)tex.rgb=vec3(tex.r);
    if(tailored||complexion)tex.a=1.;
    vec4 s=tex*colour;
    bool day=abs(ember_court)<.5;
    if(abs(silk+21.)<.25 || (day && length(n)<.12)){
        if(s.a<.012)discard;
        gl_FragColor=s;return;
    }
    if(abs(silk+66.)<.3){
        // Stained paper: bright in the centre, darker near its alloy seams.
        float dy=abs(world.y-52.2);
        float heart=1.-smoothstep(1.3,5.7,dy);
        vec3 paper=mix(vec3(.54,.385,.24),vec3(.89,.744,.53),heart);
        gl_FragColor=vec4(paper,s.a);
        return;
    }
    if(abs(silk+62.)<.35) {
        float wick=world.y-oath_lamp.y+.13*sin(tide*3.3+world.z);
        float core=1.-smoothstep(.08,3.8,abs(wick));
        vec3 paper=s.rgb*mix(vec3(.68,.40,.24),vec3(1.03,1.32,1.55),core*oath_lamp.w);
        gl_FragColor=vec4(paper*(.93+.053*sin(world.y*10.)),1.);
        return;
    }
    if(abs(silk+63.)<.25){
        // Unbleached lantern paper, cooler at the seam and warm around
        // the wick. A real nearby point light affects surrounding faces.
        float core=1.-smoothstep(.08,2.35,abs(world.y-30.05));
        float seam=.94+.046*sin(world.y*17.9);
        vec3 paper=mix(vec3(.51,.344,.205),vec3(.89,.715,.47),core);
        gl_FragColor=vec4(paper*seam,1.);
        return;
    }
    if(abs(silk+65.)<.25){
        // Two springs share a shallow rocky catchment. The normals influence
        // reflection, not transparency, so there is no extra pass or target.
        vec2 q=world.xz-vec2(1812.7,931.5);
        vec2 d1=q-vec2(4.,6.); vec2 d2=q-vec2(5.,-8.);
        float r1=length(d1), r2=length(d2);
        float w1=sin(r1*2.1-tide*6.4)/(1.+r1*.19);
        float w2=sin(r2*2.8-tide*7.3)/(1.+r2*.24);
        vec2 wave=w1*d1/(r1+.05)+w2*d2/(r2+.05);
        vec3 n=normalize(vec3(wave.x*.087,1.,wave.y*.087));
        vec3 v=normalize(eye-world);
        float f=.025+.86*pow(1.-clamp(dot(n,v),0.,1.),4.);
        vec3 ray=reflect(-v,n);
        vec3 sky=mix(vec3(.55,.58,.58),vec3(.32,.48,.59),clamp(ray.y*1.6,0.,1.));
        float edge=smoothstep(.42,.99,length(q/vec2(9.2,22.)));
        vec3 bed=mix(vec3(.074,.19,.20),vec3(.255,.297,.231),edge);
        float shine=pow(max(0.,dot(n,normalize(sun()+v))),85.);
        gl_FragColor=grade_scene(mix(bed,sky,f)+vec3(.39,.36,.29)*shine,day,length(eye-world),1.);
        return;
    }
    if(abs(silk+64.)<.25){
        // Spring water clings to the rock. Long, uneven streamlets move
        // downhill without introducing a new transparent draw pass.
        float run=world.y*.34+tide*6.8+.72*sin(world.z*2.7);
        float pillar=.50+.50*sin(world.z*1.08+.42*sin(run*.49));
        float stream=.5+.5*sin(run+world.z*1.92);
        float foam=smoothstep(.44,.94,pillar)*(.40+.60*stream);
        float plunge=(1.-smoothstep(0.,10.,world.y))*(.48+.52*stream);
        float edge=1.-abs(dot(geo,normalize(eye-world)));
        vec3 liquid=s.rgb*vec3(.76,.89,.92)+vec3(.17,.20,.185)*foam
            +vec3(.19,.22,.20)*plunge+vec3(.12,.15,.17)*edge*edge;
        gl_FragColor=grade_scene(liquid,day,length(eye-world),1.);
        return;
    }
    if(abs(silk+40.)<.35 && s.a<.39)discard;
    if(s.a<.10)discard;
    // Four paper lanterns hang beside the tea guild and shrine doors.
    // Tilt the light towards the wick; keep the woven fibre and reed ribs.
    if(abs(silk+36.)<.25){
        float y=world.y-(world.z<655.?47.:(world.z<1015.?46.:40.));
        float flame=1.-smoothstep(.2,6.4,abs(y));
        float weave=.91+.07*sin(world.y*9.3);
        vec3 shade=day?mix(vec3(.56,.254,.108),vec3(.92,.63,.313),flame):
            mix(vec3(.64,.15,.044),vec3(1.09,.57,.18),flame);
        float foil=.74+.26*abs(dot(geo,normalize(eye-world)));
        gl_FragColor=vec4(shade*weave*foil*(.85+.29*tex.r),1.);
        return;
    }
    if(abs(silk+41.)<.35) {
        // A double-woven linen: a plum flower inside the seal and three
        // rivulets near the hem. Nonuniform triangles carry the folds.
        vec2 glyph=vec2(uv.x,(uv.y-.31)*6.85);
        float r=length(glyph);
        float outline=1.-smoothstep(.028,.059,abs(r-.61));
        float petal=cos(5.*atan(glyph.y,glyph.x+.0001));
        float flower=1.-smoothstep(.29,.35,r-petal*.123);
        float border=smoothstep(.86,.91,abs(uv.x));
        float stripe=1.-smoothstep(.012,.023,abs(abs(uv.x)-.76));
        float flow=uv.y+.037*sin(uv.x*4.8);
        float waves=1.-smoothstep(.011,.021,min(abs(flow-.83),abs(flow-.888)));
        float stitch=1.-smoothstep(.004,.011,min(abs(uv.y-.043),abs(uv.y-.96)));
        float pale=max(max(waves,stitch),max(max(outline,flower),stripe));
        vec3 dye=mix(vec3(.106,.283,.315),vec3(.54,.163,.087),border);
        s.rgb=mix(dye,vec3(.97,.786,.447),pale);
#ifndef VALE_LOW
        float weave=sin(world.y*6.3)*.043+grit(uv*vec2(36.,125.))*.083;
        s.rgb*=.96+weave;
#endif
    }
    if(abs(silk+40.)<.35){
        // A woody frond reads as a dark branch in the same cutout;
        // pale translucent blossoms pick up light on both sides of it.
        float bloom=smoothstep(.38,.89,tex.r);
        s.rgb*=mix(.77,1.11,bloom);
    }
    if(abs(silk+22.)<.35) {
        // Stream lines follow the free-fall parameter of a real curved
        // chute. Opaque cores, torn travelling filaments and translucent
        // edges reveal different parts of the escarpment in motion.
        float t=uv.y-tide*.52;
        float lane=world.x*.43+world.z*.023;
        float run=sin(lane*1.93+sin(t*8.1)+t*2.8);
        float streak=.49+.27*run+.19*sin(lane*4.8-t*12.);
        float edge=abs(uv.x)+.12*run;
        float breakup=.095*uv.y;
#ifndef VALE_LOW
        vec2 current=vec2(lane*2.75,t*13.);
        float curl=grit(current+vec2(.56*run,0.));
        float drops=grit(current*vec2(2.3,2.9)+8.);
        streak+=.61*(curl-.5)+.29*(drops-.5);
        breakup+=.40*uv.y*uv.y*(1.-drops);
        edge+=(curl-.52)*.72;
#endif
        float f=clamp(streak,0.,1.);
        float ragged=1.-smoothstep(.69,1.01,edge);
        float alpha=ragged*(.68+.38*f-breakup);
        if(alpha<.071)discard;
        vec3 water=mix(vec3(.125,.237,.266),vec3(.79,.86,.86),f);
        float spray=smoothstep(.77,.99,uv.y);
        water=mix(water,vec3(.85,.91,.89),spray*.42);
        gl_FragColor=vec4(water,clamp(alpha,.0,1.));return;
    }
    if(abs(silk+37.)<.35||abs(silk+38.)<.35){
        bool foam=abs(silk+37.)<.35;
        float r=length(uv);
        float variation=.5+.21*sin(uv.x*6.+tide*3.7+uv.y*4.);
#ifndef VALE_LOW
        variation=grit(vec2(world.x*.4,world.y*.31+world.z*.21-tide*.95));
#endif
        float arc=sin(r*25.-tide*7.+variation*3.9);
        float density=1.-smoothstep(.26,1.,r+variation*.18);
        float alpha=density*(.17+variation*.4+.23*arc);
        vec3 color=foam?mix(vec3(.19,.32,.29),vec3(.84,.87,.82),alpha):vec3(.81,.85,.83);
        if(foam)alpha=density*.92;
        if(alpha<.035)discard;
        gl_FragColor=vec4(color,alpha);return;
    }
    vec3 norm=geo;
    float detail=0.;
    bool is_roof=abs(silk+10.)<.45;
    bool quay=abs(silk+35.)<.35;
    bool flagstone=abs(silk+74.)<.35;
    bool is_paving=abs(silk+8.)<.45||quay||flagstone;
    bool is_plaster=abs(silk+11.)<.45;
    bool is_masonry=abs(silk+12.)<.45;
    bool timber=abs(silk+28.)<.35;
    bool brass=abs(silk+27.)<.35||abs(silk+58.)<.35;
    bool iron=abs(silk+29.)<.35||steel;
    bool ceramic=abs(silk+30.)<.35;
    bool cloth=abs(silk+56.)<.35||abs(silk+41.)<.35 || abs(silk+31.)<.35 || abs(silk+5.)<.35 || abs(silk+7.)<.35 || silk>1.;
    bool leather=abs(silk+32.)<.35||abs(silk+57.)<.35;
    bool coat=abs(silk+76.)<.35;
    bool hair=abs(silk+33.)<.35||abs(silk+59.)<.35;
    bool cliff=abs(silk+34.)<.35;
    float range=length(eye-world);
    vec3 V=normalize(eye-world);
    // Imported double-sided facade faces occasionally have reversed winding.
    // Only adjust vertical material faces, never terrain or combat markers.
    if(day && (timber||is_plaster||is_masonry||cloth||brass||iron||ceramic)
        && abs(geo.y)<.52 && dot(geo,V)<0.) {
        geo=-geo;
        norm=geo;
    }
    if(shadows>.5&&(is_roof||is_paving||is_plaster||is_masonry)) {
        detail=(1.-smoothstep(155.,540.,range))*
            (is_roof?.57:(is_masonry?.66:(is_plaster?.43:.54)));
        vec3 map_n=is_roof?texture2D(RoofNormal,uv).rgb:
            (is_paving?texture2D(StoneNormal,uv).rgb:
              (is_plaster?texture2D(PlasterNormal,uv).rgb:texture2D(MasonryNormal,uv).rgb));
        map_n=map_n*2.-1.;
        // Match the mesh builder's dominant-axis UV projection.
        bool cap=abs(geo.y)>.55*max(abs(geo.x),abs(geo.z));
        vec3 axis=abs(geo.x)>=abs(geo.z)&&!cap?vec3(0.,0.,1.):vec3(1.,0.,0.);
        vec3 tangent=normalize(axis-geo*dot(geo,axis));
        vec3 bitangent=normalize(cross(tangent,geo));
        if(day){
            if(dot(bitangent,cap?vec3(0.,0.,1.):vec3(0.,-1.,0.))<0.)bitangent=-bitangent;
            detail*=quay?1.07:is_paving?.96:(is_plaster?.76:1.01);
        }else if(geo.y<.55&&abs(geo.x)>.55)bitangent=-bitangent;
        norm=normalize(geo+detail*(tangent*map_n.x+bitangent*map_n.y));
    }
#ifndef VALE_LOW
    if((tailored||complexion)&&range<193.){
        // Bind relief to the deforming cloth's actual UV directions.
        // Mirrored seams keep their determinant sign. On older GL without
        // derivatives, orient the coarse slope along the vertical grain.
        vec3 axis=abs(geo.y)<.94?vec3(0.,1.,0.):vec3(0.,0.,1.);
        vec3 T=normalize(cross(axis,geo));
        vec3 B=cross(geo,T);
#ifdef VALE_THREAD_FRAME
        vec3 dp=dFdx(world);
        vec3 dq=dFdy(world);
        vec2 a=dFdx(uv);
        vec2 b=dFdy(uv);
        float side=sign(a.x*b.y-b.x*a.y);
        vec3 du=(dp*b.y-dq*a.y)*side;
        vec3 dv=(dq*a.x-dp*b.x)*side;
        du-=geo*dot(geo,du);
        dv-=geo*dot(geo,dv);
        if(dot(du,du)>.000000000001&&dot(dv,dv)>.000000000001){
            T=normalize(du);B=normalize(dv);
        }
#endif
        float weight=1.-smoothstep(57.,245.,range);
        vec2 slope=fibre_slope;
        if(complexion){
            weight=1.-smoothstep(18.,66.,range);
            // The photo retains RGB; pore variation is in the unused
            // opaque channel of each school-specific skin patch.
            if(range<66.) {
                // The alpha lane is *roughness*, not height. Its broad
                // zones were embossing lips and brows on close-up faces.
                // Keep restrained, fine diffuse-gradient relief instead.
                vec3 luma=vec3(.31,.55,.14);
                float h=dot(texture2D(Texture,uv+vec2(1./1536.,0.)).rgb,luma);
                float v=dot(texture2D(Texture,uv+vec2(0.,1./2048.)).rgb,luma);
                float center=dot(tex.rgb,luma);
                slope=clamp(vec2(h-center,v-center)*.67,vec2(-.070),vec2(.070));
            }
        }
        norm=normalize(geo+(T*slope.x+B*slope.y)*weight*(complexion?.61:.89));
    }
#endif
#ifndef VALE_LOW
    if(day && range<455. && (cliff||timber)) {
        float near_grain=1.-smoothstep(185.,455.,range);
        // Sandstone bedding runs across the depth rather than being an
        // embossing filter. Wood follows the long grain of the upright.
        vec3 strike=cliff?normalize(vec3(.36,-.12,.93)):vec3(.78,.0,.63);
        vec3 grain_axis=strike-geo*dot(geo,strike);
        float bedding=dot(world,cliff?vec3(.026,.17,.035):vec3(.51,.027,.39));
        float warp=sin(dot(world,cliff?vec3(.017,.042,-.031):vec3(.052,.053,.024)));
        float rib=sin(bedding+warp*1.37);
        float secondary=sin(bedding*2.41+1.34*warp);
        float height=(.59*rib+.41*secondary)*near_grain;
        norm=normalize(norm+(cliff?.28:.115)*grain_axis*height);
    }
#endif
    float light= max(.0,dot(norm,sun()));
    float direct=1.0;
#ifndef VALE_LOW
    vec3 p=shade_coord.xyz/shade_coord.w*.5+.5;
    // Blend only in a narrow boundary region. Each ordinary pixel reads
    // one projection; Low comprises none of this code.
    if(ember_court>-.5&&!ridge&&shadows>.5&&p.x>.002&&p.x<.998&&p.y>.002&&p.y<.998&&p.z>0.0&&p.z<1.0){
        vec3 q=detail_coord.xyz/detail_coord.w*.5+.5;
        vec3 edge=min(q,1.-q);
        float detail=detail_shadow*smoothstep(.02,.11,min(edge.x,min(edge.y,edge.z)));
        if(detail>.998) {
            direct=sunlight_visibility(q,geo,true);
        } else {
            direct=sunlight_visibility(p,geo,false);
            if(detail>.003)direct=mix(direct,sunlight_visibility(q,geo,true),detail);
        }
    }
#endif
    if(shade_debug>.5){gl_FragColor=vec4(vec3(direct),1.);return;}
#ifndef VALE_LOW
    if(day && ember_court<.5 && !ridge && range<960.){
        // Broad, soft weather shade on the existing direct light. It
        // uses no extra texture samples and never replaces cast shadows.
        float turn=tide*.006981317;
        vec2 drift=world.xz*vec2(.0061,.0048);
        float band=.64*sin(drift.x+drift.y*.80-13.*turn)
                  +.36*sin(drift.y*1.55-drift.x*.42-9.*turn);
        float cover=smoothstep(.08,.83,band)*(1.-smoothstep(670.,960.,range));
        direct*=1.-.18*cover;
    }
#endif
    if(flowing) {
        gl_FragColor=grade_scene(river_surface(range,direct),day,range,s.a);
        return;
    }
    if(silk>48.){
        float L=dot(s.rgb,vec3(.2126,.7152,.0722));
        vec3 dye=silk>96.?vec3(1.88,1.04,.73):vec3(1.13,1.34,2.01);
        s.rgb=mix(s.rgb,dye*L,.86);
    }
    if(silk>1.&&shadows>.5&&length(eye-world)<350.){
        float use_detail=1.-smoothstep(104.,320.,length(eye-world));
        float twill=.92+.08*sin((uv.x+uv.y*.68)*290.);
        float embroidery=(1.-smoothstep(.38,.70,abs(mod(silk,48.)-21.5)))*
            (.65+.35*cos(uv.x*310.+uv.y*103.));
        s.rgb=mix(s.rgb,s.rgb*twill,use_detail);
        s.rgb=mix(s.rgb,vec3(.58,.43,.24),embroidery*.74*use_detail);
    }
    if(silk<-8.5 && silk>-9.5){
        vec2 p=world.xz;
        float scrub=.5+.5*sin(p.x*.017+sin(p.y*.014)*1.9)*cos(p.y*.021-p.x*.004);
        float terrain=.5+.5*sin(p.x*.039+p.y*.021+sin(p.y*.044)*1.4);
        float wet=clamp(scrub*.73+terrain*.27,0.,1.);
        s.rgb*=mix(vec3(.91,.86,.76),vec3(.67,.86,.65),day?mix(.36,wet,.55):wet);
#ifndef VALE_LOW
        // Rotate the same ground scan at a second, physical grass-blade
        // scale. Scrub spreads in damp hollows; ridges keep a dry fringe.
        if(day && range<700.){
            float grain=grit(p*.055+vec2(2.8,0.));
            float hollow=grit(p*.013+grain*.42);
            vec2 finer=mat2(.74,.67,-.67,.74)*p/43.;
            vec3 blades=texture2D(Texture,finer,-.65).rgb;
            float drainage=grit(p*vec2(.009,.024)+vec2(-12.3,7.4));
            float seam=smoothstep(.24,.77,mix(hollow,drainage,.34)+.42*(grain-.5));
            vec3 stem=mix(vec3(.81,.95,.76),vec3(1.01,.88,.65),seam);
            vec3 under=mix(s.rgb,blades*colour.rgb*stem,.29);
            float slope=.83+.16*grain+.18*hollow;
            s.rgb=mix(s.rgb,under*slope,1.-smoothstep(380.,700.,range));
        }
#endif
        if(ember_court>.5){
            float moss=dot(s.rgb,vec3(.2126,.7152,.0722));
            s.rgb=mix(s.rgb,vec3(moss*.79,moss*.76,moss*.83),.67);
        }
    }
    if(silk<-7.5 && silk>-8.5){
        vec2 p=world.xz;
        float broad=.5+.5*sin(p.x*.049+sin(p.y*.031)*2.2);
        float wear=.5+.5*sin((p.y-695.)*.19+sin(p.x*.026)*.38);
        vec3 earthen=s.rgb*vec3(.92,.89,.79);
        s.rgb=mix(s.rgb,earthen,(.16+.49*broad)*(.68+.32*wear));
    }
    if((abs(silk+5.)<.5 || abs(silk+7.)<.5) && shadows>.5){
        vec2 t=world.xz*vec2(.91,.87)+vec2(world.y*.12,world.y*.70);
        float weave=.92+.06*sin(t.x)*sin(t.y);
        s.rgb*=weave+.07;
    }
    // Mended cotton on the produce stall, visible from the shrine road.
    if(abs(silk+5.)<.25 && abs(world.x-370.)<31. && abs(world.z-780.)<19. && world.y>40.){
        vec2 st=world.xz-vec2(370.,780.);
        float edge=29.5-abs(st.x);
        float selvedge=1.-smoothstep(.065,.21,abs(edge-2.1));
        float stitch=1.-smoothstep(.11,.22,abs(edge-7.5));
        float stitch2=1.-smoothstep(.21,.41,abs(edge-9.));
        float seam=abs(fract((st.x+29.5)*.15254)-.5);
        s.rgb*=.97+.042*sin(st.y*5.8)-.16*smoothstep(.41,.495,seam);
        s.rgb=mix(s.rgb,vec3(.71,.53,.275),max(stitch,stitch2));
        s.rgb=mix(s.rgb,vec3(.22,.23,.17),selvedge);
#ifndef VALE_LOW
        float stain=grit(st*.23)+.43*grit(st*1.4);
        s.rgb*=.73+.29*stain+.09*grit(st*7.3);
#endif
    }
    bool skin=abs(silk+14.)<.45||complexion;
    // Multiscale mineral and timber variation. The broad layer is anchored
    // to the material in the world, not to screen pixels, and does not make
    // skin or UI look artificially sharp. A dark joint stays dry and matte.
    float grain_value=dot(tex.rgb,vec3(.2126,.7152,.0722));
    float grout=1.-smoothstep(.22,.56,grain_value);
    float near_surface=1.-smoothstep(180.,505.,range);
    if(is_paving||is_roof||is_masonry||cliff||timber) {
        float broad=.5+.5*sin(world.x*.031+world.z*.041+world.y*.024+
            1.24*sin(world.z*.017-world.x*.011));
        float cap=smoothstep(.18,.88,geo.y);
        vec3 deposits=timber?vec3(.84,.77,.70):vec3(.78,.86,.93);
        float weather=(.10+.20*broad)*grout*(.51+.49*cap)*near_surface;
        s.rgb*=mix(vec3(1.),deposits,weather);
        if(!timber) {
            s.rgb*=1.-near_surface*grout*grout*(is_roof?.16:.20);
            // Pale chips and polished-stone grains catch the light near
            // an edge. Uses the existing scan, no new texture/batch.
            float edge=smoothstep(.40,.81,grain_value)*cap*near_surface;
            s.rgb=mix(s.rgb,s.rgb*vec3(1.05,1.105,1.15),edge);
        }
    }
    // Masonry darkens at grade and under runoff. Vertical streaks and
    // chipped grain belong to the wall, so they move with perspective and
    // do not lower saturation or contrast in the scene as a whole.
    if(is_plaster || is_masonry || timber) {
        float grade=1.-smoothstep(1.,21.,world.y);
        float base_dirt=grade*(is_plaster?.28:(is_masonry?.16:.19));
        s.rgb*=mix(vec3(1.),vec3(.61,.58,.52),base_dirt);
#ifndef VALE_LOW
        if(range<510.){
            vec2 seam=vec2(world.x*.105+world.z*.071,world.y*.037);
            float runoff=grit(seam)+.35*grit(seam*vec2(2.3,1.6)+7.2);
            float fine=grit(uv*91.7+vec2(2.4,7.3))-.5;
            float exposure=(1.-smoothstep(270.,510.,range));
            float wash=smoothstep(.53,1.1,runoff)*(.15+.85*grade);
            float dust=(is_plaster?.36:is_masonry?.20:.23)*wash;
            s.rgb*=1.+exposure*(fine*.10-dust*vec3(.86,1.04,1.22));
        }
#endif
    }
    if(day && (is_roof || is_masonry || timber)) {
        // Darker recesses hold more of the deposited colour. Limiting the
        // response to the photo's grain keeps the broader dyes and plaster.
        float surface_grain=dot(tex.rgb,vec3(.2126,.7152,.0722));
        float crevice=1.-smoothstep(.21,.58,surface_grain);
        float face=clamp(.5+.5*dot(geo,vec3(.36,.38,.845)),0.,1.);
        vec3 residue=is_roof?vec3(.82,.90,.93):
            is_masonry?vec3(.83,.87,.79):vec3(.90,.82,.71);
        float shelter=crevice*(.34+.33*(1.-face));
        s.rgb*=mix(vec3(1.),residue,shelter);
#ifndef VALE_LOW
        if(is_masonry && range<445.) {
            // Face-bound mineral dampness wanders over several stones.
            // Heights and accumulated grain distinguish dark drainage from
            // pale calcite; distant walls retain the existing texture only.
            float rain=grit(world.xz*.039+vec2(.005*world.y,.011*world.y));
            float down=1.-smoothstep(8.,62.,world.y);
            float wet=smoothstep(.45,.75,rain+.155*down)*(.25+.75*crevice);
            float calcite=smoothstep(.55,.84,surface_grain)*
                (1.-smoothstep(.49,.78,rain));
            vec3 patina=mix(vec3(1.),vec3(.75,.86,.79),wet*.64);
            patina+=vec3(.088,.055,.022)*calcite;
            s.rgb*=mix(vec3(1.),patina,1.-smoothstep(205.,445.,range));
        }
#endif
    }
    if(cliff) {
        float ledge=pow(clamp(geo.y,0.,1.),2.);
        float bands=.5+.5*sin(world.y*.13+world.x*.044+world.z*.025+
            sin(world.x*.028-world.z*.018)*1.3);
        s.rgb*=.89+.16*bands;
#ifndef VALE_LOW
        if(range<1050.) {
            float moss=smoothstep(.46,.74,grit(world.xz*.044+vec2(.021*world.y,3.)));
            s.rgb*=mix(vec3(.96,.97,.98),vec3(.72,.81,.64),ledge*moss*.57);
        }
#endif
    }
    if(flagstone){
        // Sand goes matte in joints; chipped edges and the face carry
        // different tones. The warm variation is world-aligned and does
        // not swim when the player or orbit camera moves.
#ifdef VALE_LOW
        float fines=.5+.5*sin(dot(world.xz,vec2(.22,.13)));
        float stain=.5+.5*cos(dot(world.xz,vec2(.042,.062)));
#else
        float fines=grit(world.xz*.16);
        float stain=grit(world.xz*vec2(.042,.062)+vec2(2.5,8.1));
#endif
        float deposit=smoothstep(.33,.76,.64*stain+.36*fines);
        float ledge=smoothstep(.55,.97,geo.y);
        s.rgb*=mix(vec3(.62,.67,.69),mix(vec3(.93,.96,1.),vec3(1.04,.94,.80),deposit),ledge);
    }
    if(skin) {
        // The photographed complexion supplies color; avoid a uniform
        // burnt-orange tint or a reflected beauty light on the face.
        s.rgb*=vec3(.995,.994,.979);
    }
    vec3 albedo=pow(max(s.rgb,vec3(.001)),vec3(2.2));
    if(studio>.5){
        // Three broad fixed-world sources. Orbiting the real head changes
        // the view but does not drag a camera-attached light across the skin.
        vec3 key=normalize(vec3(-.55,.79,.61));
        vec3 fill=normalize(vec3(.81,.24,.42));
        vec3 edge=normalize(vec3(.29,.46,-.85));
        float nl=dot(norm,key);
        float nk=max(0.,nl);
        float nf=max(0.,dot(norm,fill));
        float nr=max(0.,dot(norm,edge));
        float upper=clamp(.5+.5*norm.y,0.,1.);
        vec3 cascade=vec3(nk);
        if(skin) cascade=mix(cascade,clamp((nl+vec3(.31,.18,.105))/
            vec3(1.31,1.18,1.105),0.,1.),vec3(.63,.57,.48));
        vec3 irradiance=mix(vec3(.112,.118,.130),vec3(.23,.265,.303),upper)
            +cascade*vec3(1.25,1.19,1.10)
            +nf*vec3(.17,.23,.31)+nr*vec3(.25,.285,.32);
        vec3 H=normalize(key+V+vec3(.001));
        float nH=max(0.,dot(norm,H));
        float fres=pow(1.-clamp(abs(dot(norm,V)),0.,1.),5.);
        float gloss=skin?.026:(cornea?.36:(hair?.037:((iron||brass)?.17:.032)));
        float exponent=skin?37.:(cornea?85.:(hair?23.:(iron||brass?50.:24.)));
        vec3 spec=vec3(.94,.92,.88)*gloss*pow(nH,exponent)*nk;
        if(iron||brass) spec*=mix(vec3(.77,.87,.99),albedo*2.5,.45);
        if(cornea) spec+=vec3(.20,.24,.29)*pow(max(0.,dot(norm,normalize(fill+V))),118.);
        if(hair) spec+=vec3(.16,.18,.205)*fres*nr*.24;
        gl_FragColor=vec4(display_day(albedo*irradiance+spec),s.a);return;
    }
    float hemisphere=.5+.5*geo.y;
    vec3 ambient=mix(vec3(.42,.40,.37),vec3(.60,.64,.70),hemisphere);
    vec3 sunlit=vec3(1.00,.88,.71)*(.09+light*.91)*direct;
    if(skin) ambient=mix(ambient,vec3(.58,.54,.52),.24);
    vec3 highlights=vec3(0.);
    if(day && !ridge){
        // An open zenith and broad bright horizon are separate from soil
        // bounce. Shaded walls facing the sky no longer have the same flat
        // fill as those facing the opposite side of the ridge.
        float sky=.5+.5*geo.y;
        float skyward=clamp(.5+.5*dot(geo,vec3(-.72,.39,-.56)),0.,1.);
        float ao=1.;
        if(world.y<8.2 && geo.y>.68) {
            vec2 occ=world.y<2.7?footprint(actor0):vec2(0.);
#ifdef VALE_LOW
            if(rig_visible>.5) occ=low_pose_shadow();
#else
            if(rig_visible>.5) occ=skinned_footprint();
            if(world.y<2.7) occ=max(occ,max(footprint(actor1),max(footprint(actor2),footprint(actor3))));
#endif
            ao*=1.-.55*occ.x;
            direct*=1.-.88*max(occ.x,occ.y);
        }
#ifdef VALE_LOW
        if(world.y<14. && range<460. && all(greaterThanEqual(world.xz,vec2(0.)))
            && all(lessThan(world.xz,vec2(2048.,1408.)))){
            vec3 field=texture2D(ContactMap,world.xz/vec2(2048.,1408.)).rgb;
            float near_floor=(.53*field.r*field.r+.24*field.g+.20*field.b);
            float cover=near_floor*(1.-smoothstep(2.,14.,world.y))*(1.-smoothstep(310.,460.,range));
            ao*=1.-.83*cover;
            direct*=1.-.69*cover;
        }
#else
        if(shadows>.5 && world.y<31. && range<700.){
            vec3 field=texture2D(ContactMap,world.xz/vec2(2048.,1408.)).rgb;
            float nearby=field.r*(1.-smoothstep(.8,7.5,world.y));
            float walls=field.g*(1.-smoothstep(2.,15.,world.y));
            float cover=field.b*(1.-smoothstep(1.,31.,world.y));
            float crevice=.50*nearby*nearby+.28*walls+.20*cover;
            ao*=1.-min(.80,crevice)*(1.-smoothstep(480.,700.,range));
        }
#endif
        // Skylight and an ochre bounce from the dirt are separate lobes.
        // Sun-facing facets receive a concentrated warm key. Occluded faces
        // retain a cooler, dimmer fill rather than a uniform grey multiplier.
        // Cool overcast bounce stays separate from the direct sun. In the
        // green lowlands a third lobe is reflected by moss and grass, never
        // added to the combat layers or painted into diffuse textures.
        float upland=smoothstep(62.,285.,world.y);
        float hardscape=1.-smoothstep(72.,263.,abs(world.x-671.));
        vec3 earth=mix(vec3(.222,.239,.181),vec3(.295,.254,.208),max(hardscape,upland));
        vec3 vault=mix(vec3(.291,.336,.390),vec3(.524,.585,.655),skyward);
        // Shaded surfaces still receive sky but exclude ground bounce where
        // a roof/overhang made the existing shadow map go dark.
        earth*=mix(.76,1.0,direct);
        // Glazed stone corners retain sky-blue and warm ground bounce, but
        // the ambient field is never allowed to fill real contact shadows.
        ambient=mix(earth,vault,sky)*ao;
        float bounce=max(0.,dot(geo,vec3(.54,.35,.765)));
        ambient+=vec3(.089,.073,.049)*bounce*ao*(1.-.26*max(0.,geo.y));
        float incidence=max(0.,dot(norm,sun()));
        if(skin){
            // Broader diffuse response for the thin skin, and weaker
            // front fill than fabric. No camera-facing light source.
            float facing=dot(norm,sun());
            incidence=max(0.,(facing+.185)/1.185)*.80;
            // Thin skin softly rolls light around form in red before blue.
            // Keep this below the direct diffuse lobe (no glow or rim line).
            float penumbra=smoothstep(-.36,.32,facing)*(1.-smoothstep(.08,.69,facing));
            ambient+=(vec3(.056,.045,.039)+vec3(.052,.016,.008)*penumbra*direct)*ao;
        }else if(cloth||hair){
            incidence=max(0.,(dot(norm,sun())+.11)/1.11);
            ambient+=vec3(.050,.048,.043)*ao;
        }
        if(abs(silk+23.)<.4||abs(silk+40.)<.35){
            // Veins hold the key on the light-facing side; thin leaves
            // transmit a smaller warm lobe without a screen-space halo.
            float leaf=dot(norm,sun());
            float transmit=max(0.,-leaf);
            incidence=max(incidence,.27*abs(leaf));
            float tip=.54+.46*sin(world.x*.095+world.z*.061+world.y*.18);
            float crown=smoothstep(9.,48.,world.y)*(.66+.34*tip);
            albedo*=mix(vec3(.80,.86,.82),vec3(.97,.98,.90),crown);
            ambient+=vec3(.080,.068,.035)*transmit*direct*(.57+.43*crown);
        }
        sunlit=vec3(1.63,1.42,1.20)*incidence*direct*mix(.43,1.,ao);
        if(coat) {
            // Guard hairs scatter softly back toward the light; the dye
            // already carries the darker saddle. Use the posed normal and
            // existing fibre sample, not a second texture or fake outline.
            float scatter=max(0.,-dot(norm,sun()));
            float grazing=1.-clamp(abs(dot(norm,V)),0.,1.);
            float fur=clamp(grain_value,.5,1.);
            ambient+=vec3(.074,.071,.066)*fur*scatter*ao;
            highlights+=albedo*(.10+scatter*.14)*fur*grazing*grazing
                *ao*(.23+.77*direct);
        }
        // Real lantern positions, including on Low. Squared falloff stops the
        // warm pools at the entry instead of washing the street or UI in orange.
        bool shrine_light=world.x>397.&&world.x<563.&&world.z>574.&&world.z<648.;
        bool lookout_light=world.x>1721.&&world.x<1780.&&world.z>782.&&world.z<890.;
        if(world.y<60.&&(shrine_light||lookout_light)) {
            vec3 source=lookout_light?vec3(1751.55,30.05,world.z<835.5?807.:864.):
                vec3(world.x<480.?427.:533.,47.,609.);
            vec3 toward=source-world;
            float d=dot(toward,toward);
            float Ndot=max(0.,dot(geo,toward*inversesqrt(max(1.,d))));
            float radius=lookout_light?880.:1120.;
            float reach=1.-smoothstep(180.,radius,d);
            sunlit+=vec3(1.,.46,.16)*(.20+.80*Ndot)*reach*reach*(290./(d+86.));
        }
#ifdef VALE_LOW
        // Half-vector instead of texture normal maps on Low. A small
        // polished lobe separates oiled leather and metal from woven cloth.
        // Everything shares the same directional light and contact shadow.
        if(range<375.&&(brass||iron||ceramic||leather||cloth||hair||is_paving||is_roof)) {
            float nv=clamp(abs(dot(norm,V)),0.,1.);
            float rim=1.-nv;
            float form=max(0.,dot(norm,normalize(sun()+V+vec3(.0001))));
            float hard=brass||iron?.52:(ceramic?.32:(leather?.15:.095));
            float polish=(.25+.75*smoothstep(.22,.67,grain_value))*(1.-grout*.58);
            vec3 glint=brass?vec3(1.,.70,.35):(iron?vec3(.72,.83,.96):vec3(.81,.89,.97));
            if(cloth||hair) {
                highlights+=mix(glint,s.rgb,.77)*rim*rim*ao*(hair?.034:.014);
            }else{
                float broad=pow(form,brass||iron?29.:16.);
                highlights+=glint*hard*polish*(.54*broad*direct*incidence+.11*rim*rim*ao);
            }
            highlights*=1.-smoothstep(228.,375.,range);
        }
#endif
#ifndef VALE_LOW
        if(range<630. && (is_paving||is_masonry||is_roof||is_plaster||timber||
            brass||iron||ceramic||cloth||skin||leather||hair)){
            float grain=dot(tex.rgb,vec3(.2126,.7152,.0722));
            float rough=.85;
            if(is_paving) rough=clamp(.98-grain*.21,.77,.97);
            if(timber) rough=.93-.12*grain;
            // Porous fired tile, not a glazed metal sheet. Keep individual
            // lip highlights while allowing baked roof colour to dominate.
            if(is_roof) rough=.84-.14*grain;
            if(iron) rough=.80-.24*grain;
            if(brass) {
                // Bright, rubbed ridges approach alloy while patinated
                // grooves stay satin and keep their pigment.
                float polished=smoothstep(.24,.68,grain);
                rough=mix(.77,.44,polished);
            }
            if(ceramic) rough=.78-.19*grain;
            if(skin) rough=.74-.10*grain;
            if(leather) rough=.80-.20*grain;
            if(hair) rough=.68;
            if(tailored||complexion) rough=steel?clamp(fibre_rough,.48,.71):max(fibre_rough,complexion?.68:.73);
            float metal=brass?mix(.47,.76,smoothstep(.27,.66,grain)):(iron?.57:0.);
            highlights=reflection(norm,V,albedo,rough,metal,direct,ao);
            albedo*=1.-metal*.44;
            if(cloth || hair) {
                // Cloth fuzz and fibre scattering at grazing angles.
                float rim=1.-clamp(abs(dot(norm,V)),0.,1.);
                vec3 sheen=mix(vec3(.40,.43,.48),s.rgb,.64);
                // Packed slope preserves the direction of the fold. Broad
                // cloth sheen is stronger on the matte ridge than the crease.
                float fibre=tailored?mix(.58,1.27,1.-fibre_rough):.88;
                // Thin warp and broad fill give silk folds a directional
                // highlight. Scattering dies on rough linen and never
                // traces a fake camera-facing outline around the character.
                vec3 H=normalize(sun()+V+vec3(.0001));
                vec3 warp_dir=normalize(vec3(.001,1.,.001)-norm*norm.y+vec3(.0001));
                float warp_glint=pow(1.-abs(dot(H,warp_dir)),5.);
                highlights+=sheen*rim*rim*ao*fibre*(.010+.023*direct);
                if(tailored && cloth && !hair){
                    float satin=1.-smoothstep(.42,.80,fibre_rough);
                    float wrap=.16+.84*clamp(dot(norm,H),0.,1.);
                    highlights+=mix(albedo,vec3(.32,.36,.40),.32)
                        *satin*warp_glint*wrap*incidence*direct*.33;
                }
            }
            if(hair) highlights*=.38;
            if(is_roof) highlights*=.47;
            if(is_paving||is_masonry){
                float joints=mix(.82,1.06,smoothstep(.12,.60,grain));
                albedo*=mix(1.,joints,clamp(detail,0.,1.));
            }
            if(is_paving && world.y<.64 && world.x>233.&&world.x<729.
                &&world.z>603.&&world.z<801.&&range<490.) {
                // A broken, shallow film sits in depressions between stones:
                // high traffic in the center and the gate remains drier.
                float margin=min(min(world.x-233.,729.-world.x),min(world.z-603.,801.-world.z));
                vec2 st=world.xz*vec2(.031,.065);
                float rain=.66*grit(st)+.34*grit(st*3.74+8.);
                float grout=1.-smoothstep(.21,.43,grain);
                float wear=1.-smoothstep(0.,21.,abs(world.z-697.));
                // The worn center should read as stone, not varnished
                // concrete. Keep the film in actual depressions at the sides.
                float wet=smoothstep(.50,.79,rain+grout*.19-.15*wear);
                float fade=(1.-smoothstep(325.,490.,range))*smoothstep(.1,15.,margin);
                vec3 film=normalize(mix(norm,geo,.77+.18*wet));
                float grazing=1.-clamp(dot(film,V),0.,1.);
                float fresnel=.065+.65*pow(grazing,4.);
                vec3 env=hall_env(reflect(-V,film));
                albedo*=1.-fade*(wet*.24+grout*.11);
                highlights+=env*fresnel*wet*fade*ao*.68;
            }
            if(quay && range<420.) {
                // Runoff pools in the photographed seams and low patches.
                // A thin top film catches the street and sky; damp stone
                // underneath remains rough. No extra texture or render pass.
                vec2 st=world.xz*vec2(.043,.028);
                float field=.73*grit(st)+.27*grit(st*3.73+8.);
                float seam=1.-smoothstep(.20,.48,grain);
                float wet=smoothstep(.44,.73,field+seam*.24);
                float pool=smoothstep(.59,.81,field+seam*.23);
                float fade=1.-smoothstep(250.,420.,range);
                vec3 film=normalize(mix(norm,geo,.54+.39*pool));
                float grazing=1.-clamp(dot(film,V),0.,1.);
                float fresnel=.052+.78*pow(grazing,5.);
                vec3 env=quay_sky(reflect(-V,film));
                float gloss=(.07+.24*wet+.45*pool)*fade;
                albedo*=1.-fade*(wet*.30+seam*.18+pool*.18);
                highlights+=env*fresnel*gloss*ao;
            }
            // Inverse-square spill reaches the jambs, sill and limewash
            // only; it is tied to actual fixtures, not the camera or hero.
            if(world.x>1204.&&world.x<1237.&&world.z>900.&&world.z<1122.
                &&world.y<67.&&(is_plaster||timber||is_masonry||is_roof)){
                bool guild=world.z<1015.;
                vec3 centre=guild?vec3(1212.33,46.,947.):vec3(1216.33,40.,1080.);
                centre.z+=sign(world.z-centre.z)*(guild?24.7:20.52);
                vec3 lamp=centre-world;
                float d=dot(lamp,lamp);
                float spot=(.25+.75*max(dot(norm,lamp*inversesqrt(max(d,1.))),0.));
                sunlit+=vec3(1.,.425,.123)*(158./(d+38.))*spot*(1.-smoothstep(200.,590.,d));
            }
            highlights*=1.-smoothstep(410.,630.,range);
        }
#endif
    }
    if(ember_court<-.5) {
        // Symmetric nearest sconces. Their contribution is bounded even for
        // a fragment on the lamp itself, with no added texture reads on Low.
        vec3 room=vec3(abs(world.x-420.),world.y,world.z);
        vec3 gate=room-vec3(46.,60.,314.);
        vec3 wing=room-vec3(143.,43.,411.);
        vec3 inner=room-vec3(39.,56.,225.);
        float pool=1./(1.+dot(gate,gate)*.0011);
        float outside=1./(1.+dot(wing,wing)*.00105);
        float farlamp=1./(1.+dot(inner,inner)*.0018);
        float spill=clamp((155.-world.y)/65.,0.,1.);
        float dark=smoothstep(205.,320.,world.z);
        float open=1.-smoothstep(92.,164.,room.x);
        float rim=1.-abs(dot(geo,normalize(eye-world)));
        float moon=max(0.,dot(norm,normalize(vec3(-.36,.77,-.39))));
        float halos=0.;
        // Camera-ray plane intersections create shallow amber veils only
        // behind the two sconces. Neither veil is a screen overlay.
        vec2 ray=vec2(abs(world.x-eye.x),world.y-eye.y)/max(eye.z-world.z,1.);
        vec2 dg=ray*(eye.z-314.)-vec2(46.,60.-eye.y);
        vec2 dw=ray*(eye.z-411.)-vec2(143.,43.-eye.y);
        if(world.z<319.)halos+=.34/(1.+dot(dg,dg)*.012);
        if(world.z<418.)halos+=.37/(1.+dot(dw,dw)*.011);
        halos*=halos;
        ambient=vec3(.063,.10,.17)*(.21+.79*dark)*spill;
        sunlit=vec3(.12,.26,.48)*(.35+moon)*(.07+.62*dark);
        float pools=pool*pool*5.+outside*outside*5.5+farlamp*farlamp*2.7;
        sunlit+=vec3(1.,.37,.085)*pools*spill;
        if(world.y<1.2) {
            // Grazing reflected lamplight and a cold strip across the
            // fighting floor. Fall gradually to dark at the camera edge.
            float fade=1.-smoothstep(391.,511.,room.z);
            float band=smoothstep(300.,366.,room.z)*fade;
            ambient*=.52+.23*fade;
            sunlit=vec3(.044,.103,.19)*(.16+band)*open;
            vec2 pool_a=(room.xz-vec2(46.,320.))*vec2(.038,.019);
            vec2 pool_b=(room.xz-vec2(143.,420.))*vec2(.032,.017);
            float a=1./(1.+dot(pool_a,pool_a));
            float b=1./(1.+dot(pool_b,pool_b));
            sunlit+=vec3(1.,.43,.12)*(.86*a*a+1.3*b*b);
            float seam=clamp(dot(tex.rgb,vec3(.34))-.13,0.,1.);
            albedo*=.87+seam*.41;
        }else if(room.x<121.&&room.z>326.&&room.z<515.){
            // Hero cloth, faces and the guardian share the same edge key.
            ambient+=vec3(.21,.24,.34);
            sunlit+=vec3(.82,.74,.57)*max(0.,dot(norm,normalize(vec3(.48,.53,.8))));
            sunlit+=vec3(.72,.94,1.3)*rim*rim;
            if(skin)ambient+=vec3(.17,.11,.08);
        }
        albedo+=vec3(1.0,.43,.085)*halos;
        sunlit+=vec3(.97,.36,.075)*halos*3.;
        if(world.z<257.&&world.x>365.&&world.x<475.) {
            float steps=smoothstep(213.,260.,world.z);
            albedo*=.18+.49*steps;
        }
    }
    if(ember_court>.5){
        // A warm low key and a cool upper fill, with actual falloff from the
        // four fire bowls. The default daylight world retains its palette.
        ambient=mix(vec3(.19,.19,.207),vec3(.33,.36,.404),hemisphere);
        float rim=.12+.39*pow(max(dot(norm,normalize(vec3(-.37,.24,-.9))),0.),1.35);
        sunlit=vec3(.93,.55,.31)*rim*(.50+.50*direct);
        float moon_face=max(0.,dot(norm,normalize(vec3(.29,.50,.80))));
        sunlit+=vec3(.15,.20,.28)*moon_face*.67;
        if(iron||brass) {
            // Broad open-sky fill separates blackened plates from the
            // furnace wall without coloring them blue or making them glow.
            sunlit+=vec3(.142,.170,.207)*moon_face;
        }
        float bowls;
#ifdef VALE_LOW
        float x=world.x<1455.?1330.:1580.;
        bowls=firelight(vec2(x,362.),norm)+firelight(vec2(x,444.),norm);
#else
        bowls=firelight(vec2(1330.,362.),norm)+firelight(vec2(1330.,444.),norm)
             +firelight(vec2(1580.,362.),norm)+firelight(vec2(1580.,444.),norm);
#endif
        sunlit+=vec3(1.0,.59,.31)*bowls*1.22;
        if(abs(silk+16.)<.4){
            float damp=.58+.16*sin(world.x*.095+world.z*.072);
            albedo=mix(albedo,vec3(.13,.17,.24)*damp,.28);
            float angle=max(0.,dot(geo,normalize(eye-world)));
            sunlit+=vec3(.10,.14,.23)*pow(1.-angle,4.);
        }
        if(abs(silk+17.)<.4){
            float strength=.82+.12*sin(world.x*.25-world.z*.13+tide*2.7);
            gl_FragColor=vec4(vec3(1.,.31,.059)*strength,s.a);
            return;
        }
    }
#ifndef VALE_LOW
    // Four modest practical lights on both faces of Jade Gate only. The
    // mask sends energy toward adjacent masonry, never through the wall.
    if(day && abs(world.x-756.)>21.7 && abs(world.x-756.)<75.
           && abs(abs(world.z-695.)-66.)<25. && abs(world.y-53.)<28.){
        vec3 lamp=vec3(756.+33.5*sign(world.x-756.),53.,
                      695.+66.*sign(world.z-695.));
        vec3 ray=lamp-world;
        float d2=dot(ray,ray);
        float face=.21+.79*max(0.,dot(norm,ray*inversesqrt(max(1.,d2))));
        float mask=1.-smoothstep(100.,700.,d2);
        sunlit+=vec3(1.26,.51,.13)*face*mask*mask;
    }
#endif
    if(day&&oath_lamp.w>.001 && abs(world.x-oath_lamp.x)<53. && abs(world.z-oath_lamp.z)<53.){
        vec3 ray=oath_lamp.xyz-world;
        float dd=dot(ray,ray);
        float window=1.-smoothstep(380.,2750.,dd);
        float reflectance=max(0.,dot(norm,ray*inversesqrt(max(1.,dd))));
        sunlit+=vec3(1.47,.64,.22)*window*window*(.27+.73*reflectance)*oath_lamp.w;
    }
    if(day&&world.x>143.&&world.x<408.&&world.z>64.&&world.z<450.&&world.y<72.){
        if(world.z>328.){
            float gate=vault_light(world,norm,vec3(236.,38.,386.5),5200.)
                      +vault_light(world,norm,vec3(308.,38.,386.5),5200.);
            sunlit+=vec3(1.36,.60,.23)*gate*.64;
        }
        if(vault_ward>.001){
            float ward=0.;
            if(world.z>211.&&world.z<345.){
                ward=vault_light(world,norm,vec3(218.,37.,279.5),5200.)
                    +vault_light(world,norm,vec3(326.,37.,279.5),5200.)
                    +vault_light(world,norm,vec3(272.,16.,315.),2900.)*.70;
            }else if(world.z<184.){
                ward=vault_light(world,norm,vec3(226.,34.,105.),6600.)
                    +vault_light(world,norm,vec3(318.,34.,105.),6600.);
            }
            sunlit+=vec3(1.80,.75,.22)*ward*vault_ward;
        }
    }
    // The court furnace has a static orange key at the recessed gate.
    // It lights nearby dressed stone in the campaign as well as the duel;
    // the markup does not need a dynamic light pass or cast flicker.
    if(world.x>1320.&&world.x<1600.&&world.z>242.&&world.z<380.&&world.y<122.&&ember_court>-.5){
        vec3 to_forge=vec3(1460.,47.,278.)-world;
        float dd=dot(to_forge,to_forge);
        float fall=1.-smoothstep(200.,12500.,dd);
        float form=.35+.65*max(0.,dot(norm,to_forge*inversesqrt(max(dd,1.))));
        sunlit+=vec3(2.28,.83,.277)*fall*fall*form*(day?.42:1.0);
    }
    // A little pool of light from Reedbank's open kiln door. Keep the
    // expensive arithmetic off other scenes and off most terrain.
    if(world.x>485.&&world.x<575.&&world.z>846.&&world.z<936.){
        vec3 ray=vec3(530.,9.,891.)-world;
        float d=dot(ray,ray);
        float heat=1.-smoothstep(18.,1900.,d);
        float flicker=.95+.05*sin(tide*7.64);
        float face=.3+.7*max(.0,dot(norm,ray*inversesqrt(max(d,.25))));
        sunlit+=vec3(2.6,.74,.11)*heat*heat*face*flicker;
        if(abs(silk+6.)<.25){
            float swirl=sin(tide*5.4+world.x*2.+sin(tide*3.5-world.y*.53));
            albedo+=vec3(.71,.215,.017)*(.65+.32*swirl);
        }
    }
    if(cliff && world.z<100. && world.x>847. && world.x<1440.){
        // Top-lit spray from the falls bounces from nearby rock. A soft
        // fill reveals stratification on the underside of the overhang.
        float fall=min(abs(world.x-1044.),abs(world.x-1188.));
        float damp=1.-smoothstep(9.,71.,fall);
        float bounce=.16+.84*max(0.,dot(norm,normalize(vec3(-.42,.58,.63))));
        ambient+=vec3(.38,.44,.49)*(.68+.48*damp)*bounce;
        albedo*=1.17;
    }
    if(abs(silk+40.)<.35){
        ambient+=vec3(.33,.32,.30);
        sunlit*=.78;
    }
    if(!day&&!ridge) {
        // Torch warmth fades into the joints rather than tinting all stone.
        // Preserve luminous telegraphs, cloth, and creatures as distinct layers.
        if(is_masonry||is_paving||cliff){
            albedo*=1.-.28*grout*grout;
            ambient*=.83+.17*smoothstep(.05,.9,geo.y);
        }
        if(iron||brass||leather){
            float angle=max(0.,dot(norm,normalize(V+vec3(-.47,.74,-.21))));
            vec3 spec=brass?vec3(.77,.45,.19):vec3(.32,.42,.61);
            highlights+=spec*(brass||iron?.21:.08)*pow(angle,18.)
                *(1.-smoothstep(88.,390.,range))*smoothstep(.205,.68,grain_value);
        }
    }
    if(cornea && range<92.) {
        // Camera-relative corneal sky reflection. Limited to the globe
        // itself, so a lowered lid naturally occludes the moving light.
        float sky=clamp(dot(reflect(-V,geo),normalize(vec3(-.51,.58,.64))),0.,1.);
        float cap=pow(sky,42.);
        float rim=pow(1.-clamp(dot(geo,V),0.,1.),3.);
        highlights+=vec3(.75,.79,.81)*(.17*cap+.005*rim)
            *(1.-smoothstep(25.,92.,range))*(day?1.:.43);
    }
    vec3 lit=albedo*(ambient+sunlit)+highlights;
    if(!day && detail>.04){
        vec3 toward=normalize(eye-world);
        vec3 halfv=normalize(sun()+toward);
        float shine=pow(max(dot(norm,halfv),0.),is_roof?42.:24.);
        float fresnel=.022+.08*pow(1.-max(dot(norm,toward),0.),4.);
        lit+=vec3(1.,.85,.68)*shine*fresnel*detail*direct;
    }
    vec3 result;
    if(day&&!ridge) {
        result=display_day(lit);
    } else {
        result=pow(max(lit,vec3(0.0)),vec3(.4545));
        vec3 roll=max(vec3(0.),result-vec3(.86));
        result=result-roll+roll/(1.+roll*1.6);
    }
    if(ridge){
        // Push the atmospheric depth cue onto the actual distant peaks,
        // never over the path, the player or the heads-up display.
        float highland=smoothstep(840.,2090.,range);
        float valley_air=1.-smoothstep(24.,322.,world.y);
        vec3 air=mix(vec3(.470,.554,.629),vec3(.573,.631,.663),valley_air);
        result=mix(result,air,highland*(.15+.13*valley_air));
        // Blue-grey slate in distant ridges, without adding fog over the playfield.
        float weight=silk<-1.5?.43:.17;
        float relief=clamp(dot(result,vec3(.2126,.7152,.0722)),0.,1.);
        vec3 slate=mix(vec3(.224,.327,.367),vec3(.71,.76,.76),relief);
        result=mix(result,ember_court>.5?slate*vec3(.49,.48,.67):slate,weight);
        // Only the outer divide catches pale distance light. The nearer
        // passes, vegetation and actors retain full gameplay contrast.
        if(day && silk<-1.5){
            float depth=smoothstep(115.,420.,world.y);
            vec3 light_air=mix(vec3(.472,.568,.638),vec3(.639,.706,.748),depth);
            result=mix(result,light_air,(.17+.10*depth)*highland);
        }
    }
    if(abs(silk+27.)<.25 && !day) {
        // Hand-rubbed warm brass on the scales. The horizon reflection
        // travels over the metal as the player orbits; no extra texture.
        vec3 gaze=normalize(eye-world);
        vec3 r=reflect(-gaze,norm);
        float lightband=smoothstep(-.34,.35,r.y);
        float gloss=pow(max(dot(r,normalize(vec3(.4,.69,.50))),0.),18.);
        float edge=1.-abs(dot(norm,gaze));
        float streak=.97+.03*sin(world.y*7.4+world.x*.24);
        result*=mix(vec3(.67,.61,.53),vec3(1.08,1.01,.94),lightband)*streak;
        result+=vec3(.78,.71,.58)*(.15*gloss+.055*edge*edge);
    }
    if(silk< -5.5 && silk> -6.5) {
        result=max(result,s.rgb*vec3(.92,.83,.72));
    }
    if(colour.r>.82&&colour.g<.60&&colour.b<.30&&world.y>14.0&&world.y<38.0){
        result=mix(result,s.rgb,.22);
    }
    if(silk < -23.5 && silk > -25.5){
        if(silk > -24.5){
            // Cut channels keep a sliver of reflected daylight between stalks.
            float wave=sin(world.z*1.5+sin(world.x*.56)+tide*1.53);
            result=mix(vec3(.12,.177,.16),vec3(.34,.415,.43),.4+.10*wave+.21*sin(world.x*.34+wave*.45));
        }else{
            // Bands in the freshly cut clay follow the horizontal loam seam.
            float band=world.y*3.3+sin(world.x*.71+world.z*.97);
            float layer=.91+.076*sin(band)+.04*sin(6.4*band);
            result*=layer*(.75+.30*smoothstep(.9,5.,world.y));
        }
    }
    gl_FragColor=grade_scene(result,day,range,s.a);
}
"#;
const SKY_VS: &str = r#"#version 100
attribute vec3 position;
uniform mat4 Model;
uniform mat4 Projection;
uniform mat4 inverse_view;
uniform vec3 eye;
varying highp vec3 direction;
void main(){
    gl_Position=Projection*Model*vec4(position,1.);
    vec4 far=inverse_view*vec4(gl_Position.xy/gl_Position.w,1.,1.);
    direction=far.xyz-eye*far.w;
}
"#;
const DAY_SKY: &str = r#"
vec2 sky_uv(vec3 ray,float wind) {
    float angle=acos(clamp(ray.y,-1.,1.));
    float latitude=angle/3.1415926-.132*sin(min(angle,1.5707963)*2.);
    float longit=atan(ray.x,ray.z)/6.2831853+.217;
    return vec2(fract(longit-wind),clamp(latitude+.011*sin(wind*6.2831853),.018,.482));
}
vec4 day_sky(vec3 ray,float wind) {
    float elev=max(ray.y,0.);
    float noon=clamp(dot(ray,vec3(-.617,.473,-.629)),0.,1.);
    // Pale mineral horizon underneath a slate-blue zenith. Low and
    // Enhanced water call this same sky function for their reflected light.
    vec3 horizon=mix(vec3(.625,.709,.758),vec3(.889,.827,.695),noon*noon);
    vec3 spare=mix(horizon,vec3(.291,.428,.565),sqrt(clamp(elev*1.7,0.,1.)));
    vec3 photo=texture2D(SkyTex,sky_uv(ray,wind)).rgb;
    float value=dot(photo,vec3(.2126,.7152,.0722));
    float w=smoothstep(-.004,.178,elev)*smoothstep(.010,.085,value);
    vec3 cloud=mix(spare,mix(photo,vec3(value),.12)*vec3(1.032,1.031,1.038),.83);
    vec3 colour=mix(spare,cloud,w*.92);
    float veil=pow(noon,7.)*smoothstep(.015,.32,elev);
    float rim=smoothstep(.40,.68,value)*(1.-smoothstep(.77,.96,value))*w;
    colour+=vec3(.20,.124,.057)*(noon*noon*.29+veil*.71)*(1.-.63*w);
    colour+=vec3(1.,.65,.36)*min(.28,veil*.26)*rim;
    return vec4(colour,w*smoothstep(.58,.84,value));
}
"#;

const SKY_FS: &str = r#"#version 100
precision highp float;
varying highp vec3 direction;
uniform float ember_court;
uniform float economy;
uniform float wind_turn;
uniform sampler2D SkyTex;
// VALE_DAY_SKY
void main(){
    vec3 ray=normalize(direction);
    float elev=max(ray.y,0.);
    if(ember_court>.5){
        float haze=exp(-elev*6.0)*smoothstep(-.15,.1,ray.y);
        float back=pow(max(dot(ray,normalize(vec3(-.40,.085,-.92))),0.),7.);
        float luma=dot(texture2D(SkyTex,sky_uv(ray,0.)).rgb,vec3(.2126,.7152,.0722));
        float cloud=smoothstep(.19,.71,luma);
        vec3 upper=mix(vec3(.095,.062,.13),vec3(.17,.10,.20),cloud);
        vec3 low=mix(vec3(.34,.095,.16),vec3(.55,.20,.25),cloud*.65);
        vec3 ember=mix(upper,low,haze);
        ember+=vec3(.63,.18,.046)*back*haze*(.40+.60*cloud);
        gl_FragColor=vec4(min(ember,vec3(1.)),1.);
        return;
    }
    vec4 light=day_sky(ray,wind_turn);
    float noon=clamp(dot(ray,vec3(-.617,.473,-.629)),0.,1.);
    float disc=smoothstep(.99994,.999987,noon)*(1.-light.a);
    gl_FragColor=vec4(min(mix(light.rgb,vec3(1.,.967,.869),disc*.94),vec3(1.)),1.);
}
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_daybreak_clouds_fit_the_small_texture_budget() {
        let jpeg = include_bytes!("../../../assets/cloud-layers-low.jpg");
        assert!(jpeg.len() < 24 * 1024);
        let atl = image::load_from_memory_with_format(jpeg, image::ImageFormat::Jpeg).unwrap();
        assert_eq!((atl.width(), atl.height()), (384, 192));
        assert!(
            atl.to_rgb8().pixels().any(|p| p[0] > 220),
            "decoded cloud atlas is not blank"
        );
    }

    #[test]
    fn four_unit_contact_pixels_are_bounded_and_follow_real_mesh_slices() {
        let v = |p| Vertex {
            position: p,
            uv: Vec2::ZERO,
            color: [220, 220, 220, 255],
            normal: Vec3::X.extend(0.),
        };
        let mesh = Mesh {
            vertices: [vec3(32., 1., 40.), vec3(32., 37., 40.), vec3(32., 37., 56.)]
                .map(v)
                .to_vec(),
            indices: vec![0, 1, 2],
            texture: None,
        };
        let data = contact_pixels(&[mesh], 32, 24, 4., [152, 87, 52]);
        assert_eq!(data.len(), 32 * 24);
        assert_eq!(data[10 * 32 + 8], [255; 4]);
        assert!(data[11 * 32 + 9][2] > 0);
        assert_eq!(data[21 * 32 + 19], [0, 0, 0, 255]);
    }

    #[test]
    fn contact_field_softens_both_directions_with_independent_cut_radii() {
        let mut map = vec![[0, 0, 0, 255]; CONTACT_W * 32];
        let center = CONTACT_W * 16 + 32;
        map[center] = [255; 4];
        spread_grid(&mut map, CONTACT_W, [88, 47, 25]);
        map.reverse();
        spread_grid(&mut map, CONTACT_W, [88, 47, 25]);
        map.reverse();
        for delta in [1, CONTACT_W, CONTACT_W + 1] {
            assert_eq!(map[center + delta], map[center - delta]);
        }
        assert_eq!(map[center + 1], [167, 208, 230, 255]);
        assert_eq!(map[center + 3][0], 0);
        assert_eq!(map[center + 6][1], 0);
        assert!(map[center + 9][2] > 0);
        assert_eq!(map[center + 11], [0, 0, 0, 255]);
    }
}

#[cfg(test)]
mod focused_shadow_tests {
    use super::*;
    #[test]
    fn local_shadow_cache_moves_between_districts_without_chasing_camera_jitter() {
        let at = vec2(465., 636.);
        let clock = near_shadow_center(at, None, 1.).unwrap();
        assert_eq!(clock, vec2(480., 672.));
        let old = Some((clock, 1.));
        assert_eq!(near_shadow_center(at + vec2(18., -4.), old, 4.), None);
        assert_eq!(near_shadow_center(vec2(960., 690.), old, 2.), None);
        assert_eq!(
            near_shadow_center(vec2(960., 690.), old, 3.),
            Some(vec2(960., 672.))
        );
        assert_eq!(near_shadow_center(vec2(f32::NAN, 0.), old, 9.), None);
    }
}
