mod banks;
mod bondring;
mod cold_kiln;
pub mod company_board;
mod crossing;
mod highland;
pub use crossing::{crossing_crew, reed_crossing};
pub mod embers;
pub mod exchange;
pub mod fight_fx;
pub mod fox;
pub mod humans;
mod iron_court;
mod jade;
pub mod lighting;
pub use jade::building_height;
mod market;
mod moonwater;
pub use moonwater::QUAY_CLEARANCE;
pub mod motion;
mod oath_garden;
pub mod oath_lamp;
mod observatory;
mod post;
pub mod shrine_wind;
pub use post::courier_flock;
pub mod potter;
mod props;
mod reed_patrol;
pub use reed_patrol::REED_CLEARANCE;
mod floodmarks;
mod ridges;
pub mod silk;
pub mod silk_guard;
pub mod stag;
mod street;
mod trees;
mod vault;
pub mod vaultkeeper;
mod waygates;
pub mod windglass_fx;
pub mod works;
use lantern_vale::world::{BUILDINGS, Point, School};
use macroquad::prelude::*;

pub const GOLD: Color = Color::new(0.98, 0.76, 0.39, 1.);
pub const MINT: Color = Color::new(0.62, 0.89, 0.75, 1.);
pub const TEXT: Color = Color::new(0.91, 0.94, 0.89, 1.);
pub const SKY: Color = Color::new(0.60, 0.65, 0.67, 1.);
const WOOD: Color = Color::new(0.31, 0.15, 0.10, 1.);
const WATER: Color = Color::new(0.21, 0.36, 0.38, 1.);

pub fn tint(s: School) -> Color {
    match s {
        School::JadeBlade => Color::new(0.26, 0.82, 0.65, 1.),
        School::MistFan => Color::new(0.63, 0.59, 0.95, 1.),
        School::StoneStaff => Color::new(0.96, 0.61, 0.26, 1.),
    }
}
fn shade(c: Color, v: f32) -> Color {
    Color::new((c.r * v).min(1.), (c.g * v).min(1.), (c.b * v).min(1.), c.a)
}
pub fn pos(p: Point, y: f32) -> Vec3 {
    vec3(p.x, y, p.z)
}
fn hash(n: u32) -> f32 {
    let x = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
    ((x ^ (x >> 17)).wrapping_mul(2_246_822_519) >> 8) as f32 / 16_777_215.
}

struct Builder {
    meshes: Vec<Mesh>,
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
    texture: Option<Texture2D>,
    tiling: f32,
    surface: f32,
}
impl Builder {
    fn new() -> Self {
        Self {
            meshes: vec![],
            vertices: vec![],
            indices: vec![],
            texture: None,
            tiling: 72.,
            surface: 0.,
        }
    }
    fn textured(texture: Texture2D, tiling: f32) -> Self {
        Self {
            texture: Some(texture),
            tiling,
            ..Self::new()
        }
    }
    fn relief(mut self, surface: f32) -> Self {
        self.surface = surface;
        self
    }
    fn finish(mut self) -> Vec<Mesh> {
        self.flush();
        self.meshes
    }
    fn flush(&mut self) {
        if !self.indices.is_empty() {
            self.meshes.push(Mesh {
                vertices: std::mem::take(&mut self.vertices),
                indices: std::mem::take(&mut self.indices),
                texture: self.texture.clone(),
            });
        }
    }
    fn poly(&mut self, p: &[Vec3], c: Color) {
        self.poly_marked(p, c, self.surface);
    }
    fn poly_marked(&mut self, p: &[Vec3], c: Color, appearance: f32) {
        if self.indices.len() > 3700 {
            self.flush();
        }
        let start = self.vertices.len() as u16;
        self.vertices.extend(p.iter().copied().map(|v| {
            let axis = (p[1] - p[0]).cross(p[2] - p[0]).abs();
            let uv = if axis.y > axis.x.max(axis.z) * 0.55 {
                vec2(v.x, v.z)
            } else if axis.z > axis.x {
                vec2(v.x, -v.y)
            } else {
                vec2(v.z, -v.y)
            } / self.tiling;
            let signed = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
            let normal = if signed.y < -0.27 { -signed } else { signed };
            Vertex {
                position: v,
                uv,
                color: c.into(),
                normal: normal.extend(appearance),
            }
        }));
        for i in 1..p.len() - 1 {
            self.indices
                .extend([start, start + i as u16, start + i as u16 + 1]);
        }
    }
    fn card(&mut self, p: [Vec3; 4], c: Color) {
        if self.indices.len() > 3700 {
            self.flush();
        }
        let i = self.vertices.len() as u16;
        self.vertices.extend(
            p.into_iter()
                .zip([vec2(0., 1.), vec2(0., 0.), vec2(1., 0.), vec2(1., 1.)])
                .map(|(v, uv)| Vertex {
                    position: v,
                    uv,
                    color: c.into(),
                    // Only the pine sprigs use these cards. v=1 is the fixed
                    // branch attachment, v=0 is the free needle tip.
                    normal: vec4(0., 0.76, 0.55, -23.),
                }),
        );
        self.indices.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    fn rect(&mut self, x: f32, z: f32, y: f32, w: f32, d: f32, c: Color) {
        self.poly(
            &[
                vec3(x, y, z),
                vec3(x, y, z + d),
                vec3(x + w, y, z + d),
                vec3(x + w, y, z),
            ],
            c,
        );
    }
    fn block(&mut self, center: Vec3, size: Vec3, c: Color) {
        let l = center - size * 0.5;
        let h = center + size * 0.5;
        let v = [
            vec3(l.x, l.y, l.z),
            vec3(h.x, l.y, l.z),
            vec3(h.x, l.y, h.z),
            vec3(l.x, l.y, h.z),
            vec3(l.x, h.y, l.z),
            vec3(h.x, h.y, l.z),
            vec3(h.x, h.y, h.z),
            vec3(l.x, h.y, h.z),
        ];
        for (ids, s) in [
            ([0, 4, 5, 1], 0.78),
            ([1, 5, 6, 2], 0.68),
            ([2, 6, 7, 3], 1.),
            ([3, 7, 4, 0], 0.85),
            ([4, 7, 6, 5], 1.18),
        ] {
            self.poly(&ids.map(|i| v[i]), shade(c, s));
        }
    }
    fn cone(&mut self, x: f32, z: f32, y: f32, r: f32, h: f32, c: Color) {
        let top = vec3(x + r * 0.17, y + h, z - r * 0.12);
        for i in 0..7 {
            let a = i as f32 * std::f32::consts::TAU / 7.;
            let b = (i + 1) as f32 * std::f32::consts::TAU / 7.;
            self.poly(
                &[
                    vec3(x + a.cos() * r, y, z + a.sin() * r),
                    top,
                    vec3(x + b.cos() * r, y, z + b.sin() * r),
                ],
                shade(c, 0.76 + 0.31 * (a * 0.5).sin().abs()),
            );
        }
    }
    fn roof(&mut self, x: f32, z: f32, y: f32, w: f32, d: f32, rise: f32, c: Color) {
        let corners = [
            vec2(-w / 2., -d / 2.),
            vec2(w / 2., -d / 2.),
            vec2(w / 2., d / 2.),
            vec2(-w / 2., d / 2.),
        ];
        let k = w * 0.33;
        let ridge = [vec2(-k, 0.), vec2(k, 0.), vec2(k, 0.), vec2(-k, 0.)];
        let shape = |side: usize, u: f32, t: f32| {
            let n = (side + 1) % 4;
            let mut q = corners[side]
                .lerp(corners[n], u)
                .lerp(ridge[side].lerp(ridge[n], u), t);
            let flare = (u * 2. - 1.).abs().powi(4) * (1. - t).powi(2);
            q.x *= 1. + flare * 0.063;
            q.y *= 1. + flare * 0.078;
            vec3(
                x + q.x,
                y + 4. + rise * t.powf(1.58) + flare * 10.5,
                z + q.y,
            )
        };
        for (side, light) in [0.77, 0.77, 1.15, 0.93].into_iter().enumerate() {
            for i in 0..8 {
                let a = i as f32 / 8.;
                let b = (i + 1) as f32 / 8.;
                for j in 0..4 {
                    let near = j as f32 / 4.;
                    let far = (j + 1) as f32 / 4.;
                    self.poly(
                        &[
                            shape(side, a, near),
                            shape(side, a, far),
                            shape(side, b, far),
                            shape(side, b, near),
                        ],
                        shade(c, light),
                    );
                }
            }
        }
        // Continuous rolled eaves and slim hip caps make the roof read by silhouette.
        let lip = shade(c, 0.82);
        let cap = shade(c, 1.21);
        for side in 0..4 {
            for i in 0..12 {
                let a = shape(side, i as f32 / 12., 0.);
                let b = shape(side, (i + 1) as f32 / 12., 0.);
                let inward = (vec3(x, a.y, z) - a).normalize_or_zero() * 2.3;
                self.poly(&[a, b, b - Vec3::Y * 3.2, a - Vec3::Y * 3.2], lip);
                self.poly(
                    &[a, b, b + inward + Vec3::Y * 1.3, a + inward + Vec3::Y * 1.3],
                    cap,
                );
            }
            for k in 0..7 {
                let a = shape(side, 0., k as f32 / 7.);
                let b = shape(side, 0., (k + 1) as f32 / 7.);
                let tangent = (b - a).cross(Vec3::Y).normalize_or_zero() * 1.8;
                self.poly(
                    &[
                        a - tangent,
                        b - tangent,
                        b + Vec3::Y * 2.7,
                        a + Vec3::Y * 2.7,
                    ],
                    cap,
                );
                self.poly(
                    &[
                        a + tangent,
                        a + Vec3::Y * 2.7,
                        b + Vec3::Y * 2.7,
                        b + tangent,
                    ],
                    shade(cap, 0.84),
                );
            }
        }
        self.block(
            vec3(x, y + rise + 5., z),
            vec3(w * 0.69, 4., 4.),
            shade(c, 1.31),
        );
    }
}

pub fn landscape(economy: bool, bond_trial: bool) -> Vec<Mesh> {
    let mut b = Builder::new();
    let grass = tiled(include_bytes!("../../../assets/grass.jpg"));
    let mut soil = Builder::textured(grass.clone(), 119.).relief(-9.);
    let mut stone =
        Builder::textured(tiled(include_bytes!("../../../assets/courtyard.jpg")), 93.).relief(-8.);
    let mut tile =
        Builder::textured(tiled(include_bytes!("../../../assets/roof.jpg")), 93.).relief(-10.);
    // Preserve the real 1K sandstone scans on Enhanced. Low keeps the
    // corresponding previous 512² versions, with the same UV mapping.
    let plaster_surface = tiled(if economy {
        include_bytes!("../../../assets/shrine-plaster.jpg")
    } else {
        include_bytes!("../../../assets/shrine-plaster-1k.jpg")
    });
    let mut plaster = Builder::textured(plaster_surface, 96.).relief(-11.);
    let mut timber = Builder::textured(
        tiled(include_bytes!("../../../assets/shrine-timber.jpg")),
        96.,
    )
    .relief(-28.);
    let mut masonry = Builder::textured(
        tiled(if economy {
            include_bytes!("../../../assets/gate-masonry.jpg")
        } else {
            include_bytes!("../../../assets/gate-masonry-1k.jpg")
        }),
        76.,
    )
    .relief(-12.);
    let rock = tiled(include_bytes!("../../../assets/rock.jpg"));
    let mut cliffs = Builder::textured(rock.clone(), 154.);
    // Four deep skirts seal the sliver between the playable plane and ridges.
    // Their inside edges share the ground-grid boundary, with no coplanar overlap.
    for (x, z, w, d) in [
        (-800., -850., 3630., 790.),
        (-800., 1260., 3630., 790.),
        (-800., -60., 740., 1320.),
        (1860., -60., 970., 1320.),
    ] {
        soil.rect(x, z, 0., w, d, Color::new(0.68, 0.78, 0.66, 1.));
    }
    // Sparse high-quality understorey gathers outside paths and doors. Grouped
    // sheets of simple triangles avoid any extra mesh/draw per tuft.
    if !economy {
        for i in 0..288u32 {
            let (z, x) = (
                475. + hash(i * 7 + 149) * 664.,
                105. + hash(i * 7 + 101) * 1640.,
            );
            if (810.0..987.0).contains(&x)
                || (628.0..767.0).contains(&z)
                || iron_court::clearing(x, z)
                || observatory::clearing(x, z)
                || waygates::clearing(x, z)
                || cold_kiln::clearing(x, z)
                || floodmarks::clearing(x, z)
                || moonwater::clearing(x, z)
                || ((965. ..=1365.).contains(&x) && z < 822.)
                || vault::clearing(x, z)
                || works::clearing(x, z)
                || BUILDINGS.iter().any(|&(bx, bz, w, d)| {
                    (x - bx).abs() < w * 0.5 + 33. && (z - bz).abs() < d * 0.5 + 35.
                })
            {
                continue;
            }
            for l in 0..4 {
                let a = hash(i * 17 + l + 27) * std::f32::consts::TAU;
                let side = vec3(a.sin(), 0., a.cos());
                let root = vec3(x, 0.24, z) + side * (hash(i * 2 + l + 66) - 0.5) * 11.;
                let h = 2.4 + hash(i * 5 + l + 146) * 4.1;
                let moss = Color::new(
                    0.23 + hash(i + 26) * 0.12,
                    0.31 + hash(i + 56) * 0.12,
                    0.15,
                    1.,
                );
                b.poly(
                    &[
                        root - side * 0.62,
                        root + side * 0.74,
                        root + side * h * 0.33 + Vec3::Y * h,
                    ],
                    moss,
                );
            }
        }
    }
    let mut meadow = highland::foliage();
    banks::dress(&mut b, &mut cliffs, &mut meadow, economy);
    street::lay(&mut stone, &mut masonry, economy);
    crossing::build(&mut timber, &mut masonry, &mut b, economy);
    let mut lime = Builder::textured(jade::limewash(economy), 53.).relief(-11.);
    jade::build(
        &mut lime,
        &mut stone,
        &mut tile,
        &mut masonry,
        &mut timber,
        &mut b,
        economy,
    );
    iron_court::dress(
        &mut stone,
        &mut masonry,
        &mut timber,
        &mut tile,
        &mut lime,
        &mut b,
        &mut cliffs,
        economy,
        bond_trial,
    );
    let mut blossom = oath_garden::blossom();
    oath_garden::dress(&mut masonry, &mut timber, &mut blossom, &mut b, economy);
    banks::riparian(&mut timber, &mut blossom, &mut cliffs, economy);
    trade_gate(&mut b, &mut masonry, economy);
    market::dress(&mut b, &mut timber, &mut masonry, economy);
    company_board::build(&mut masonry, &mut tile, &mut timber, &mut b, economy);
    exchange::build(&mut stone, &mut masonry, &mut timber, &mut b, economy);
    observatory::dress(&mut stone, &mut plaster, &mut cliffs, &mut b, economy);
    vault::dress(&mut stone, &mut masonry, &mut b, economy);
    moonwater::dress(
        &mut stone,
        &mut lime,
        &mut tile,
        &mut masonry,
        &mut timber,
        &mut b,
        economy,
    );

    reed_patrol::dress(
        &mut stone,
        &mut masonry,
        &mut tile,
        &mut timber,
        &mut b,
        &mut meadow,
        economy,
    );
    // The first three posts used to stand inside the patrol and interrupt
    // sight lines to the Lancer. Keep only the wayside pair to the east.
    for j in 3..5 {
        moonwater::waylight(
            &mut b,
            &mut timber,
            &mut masonry,
            1030. + j as f32 * 110.,
            738.,
            economy,
        );
    }
    highland::dress(
        &mut stone,
        &mut masonry,
        &mut cliffs,
        &mut timber,
        &mut b,
        &mut meadow,
        economy,
    );
    cold_kiln::dress(&mut masonry, &mut timber, &mut b, economy);
    works::build(
        &mut stone,
        &mut masonry,
        &mut timber,
        &mut lime,
        &mut b,
        &mut meadow,
        economy,
    );
    floodmarks::build(&mut stone, &mut timber, &mut b, economy);
    waygates::build(
        &mut stone,
        &mut masonry,
        &mut timber,
        &mut tile,
        &mut b,
        economy,
    );
    let mut out = ridges::ground(grass, economy);
    out.extend(soil.finish());
    out.extend(stone.finish());
    out.extend(tile.finish());
    out.extend(cliffs.finish());
    out.extend(ridges::meshes(rock, economy));
    out.extend(masonry.finish());
    out.extend(plaster.finish());
    out.extend(lime.finish());
    out.extend(timber.finish());
    out.extend(b.finish());
    out.extend(meadow.finish());
    out.extend(blossom.finish());
    out.extend(trees::meshes(economy));
    out.extend(props::river_rocks(economy));
    out
}
fn tiled(bytes: &[u8]) -> Texture2D {
    let tex = Texture2D::from_file_with_format(bytes, Some(ImageFormat::Jpeg));
    mipmap(&tex, true);
    tex
}
fn mipmap(tex: &Texture2D, tiled: bool) {
    // Only handle textures allocated by this live rendering context.
    unsafe {
        use macroquad::miniquad::{FilterMode as MiniFilter, MipmapFilterMode, TextureWrap};
        let ctx = get_internal_gl();
        let id = tex.raw_miniquad_id();
        ctx.quad_context.texture_generate_mipmaps(id);
        ctx.quad_context
            .texture_set_filter(id, MiniFilter::Linear, MipmapFilterMode::Linear);
        if tiled {
            ctx.quad_context
                .texture_set_wrap(id, TextureWrap::Repeat, TextureWrap::Repeat);
        }
    }
}
fn trade_gate(dec: &mut Builder, stone: &mut Builder, low: bool) {
    use lantern_vale::world::{GATE_HALF_DOOR, GATE_HALF_SPAN, GATE_X, GATE_Z};
    let (x, z) = (GATE_X, GATE_Z);
    let brick = Color::new(0.99, 0.87, 0.70, 1.);
    let trim = Color::new(0.76, 0.68, 0.55, 1.);
    // Sun-facing apron and simple baked cast shadow. No runtime shadow map needed.
    dec.poly(
        &[
            vec3(x - 26., 0.9, z - 143.),
            vec3(x + 83., 0.9, z - 114.),
            vec3(x + 90., 0.9, z + 166.),
            vec3(x - 25., 0.9, z + 142.),
        ],
        Color::new(0.07, 0.11, 0.09, 0.17),
    );
    for side in [-1., 1.] {
        let inner = GATE_HALF_DOOR;
        let span = GATE_HALF_SPAN - inner;
        stone.block(
            vec3(x, 38., z + side * (inner + span / 2.)),
            vec3(44., 75., span),
            brick,
        );
        stone.block(
            vec3(x, 5., z + side * (inner + span / 2.)),
            vec3(52., 10., span + 6.),
            trim,
        );
        stone.block(
            vec3(x, 44., z + side * (GATE_HALF_SPAN - 10.)),
            vec3(59., 88., 28.),
            shade(brick, 0.92),
        );
        stone.block(
            vec3(x, 76., z + side * (inner + span / 2.)),
            vec3(49., 4., span),
            trim,
        );
        for j in 0..7 {
            stone.block(
                vec3(x, 79.5, z + side * (inner + 8. + j as f32 * 14.)),
                vec3(34., 7., 8.),
                shade(brick, 1.04),
            );
        }
        for j in 0..4 {
            stone.block(
                vec3(
                    x + side * 0.2,
                    92.,
                    z + side * (GATE_HALF_SPAN - 20. + j as f32 * 7.),
                ),
                vec3(63., 11., 4.5),
                trim,
            );
        }
        // Open gate leaves are held back against the interior walls.
        let zz = z + side * (GATE_HALF_DOOR - 3.);
        dec.block(
            vec3(x + 5., 20., zz),
            vec3(36., 40., 3.5),
            shade(WOOD, 0.84),
        );
        for j in 0..6 {
            dec.block(
                vec3(x - 10. + j as f32 * 6., 20., zz - side * 2.3),
                vec3(5.3, 39., 1.),
                shade(WOOD, 1. + hash(j + 3) * 0.32),
            );
        }
        for y in [9., 27.] {
            dec.block(
                vec3(x + 5., y, zz - side * 2.8),
                vec3(34., 3., 1.),
                Color::new(0.20, 0.18, 0.14, 1.),
            );
        }
    }
    jade::gate_wings(stone, x, z, low);
    jade::gate_reveal(dec, stone, x, z);
    jade::gate_lanterns(dec, x, z, low);
    stone.block(vec3(x, 84., z), vec3(54., 5., 104.), trim);
}
pub fn project(camera: &Camera3D, v: Vec3) -> Option<Vec2> {
    use macroquad::camera::Camera;
    let p = camera.matrix() * v.extend(1.);
    if p.w <= 0. {
        return None;
    }
    let a = p.truncate() / p.w;
    if a.x.abs() > 1.14 || a.y.abs() > 1.14 || a.z.abs() > 1. {
        return None;
    }
    if !label_visible(camera.position, v) {
        return None;
    }
    Some(vec2(
        (a.x + 1.) * screen_width() / 2.,
        (1. - a.y) * screen_height() / 2.,
    ))
}

fn label_visible(eye: Vec3, point: Vec3) -> bool {
    let blocks = |x: f32, z: f32, w: f32, d: f32, ht: f32| {
        let lo = vec3(x - w * 0.5, 0., z - d * 0.5).to_array();
        let hi = vec3(x + w * 0.5, ht, z + d * 0.5).to_array();
        let ray = (point - eye).to_array();
        let origin = eye.to_array();
        let mut near = 0.021_f32;
        let mut far = 0.975_f32;
        for i in 0..3 {
            if ray[i].abs() < 0.0001 {
                if origin[i] < lo[i] || origin[i] > hi[i] {
                    return false;
                }
            } else {
                let a = (lo[i] - origin[i]) / ray[i];
                let b = (hi[i] - origin[i]) / ray[i];
                near = near.max(a.min(b));
                far = far.min(a.max(b));
                if near > far {
                    return false;
                }
            }
        }
        near <= far
    };
    if BUILDINGS
        .into_iter()
        .enumerate()
        .any(|(i, (x, z, w, d))| blocks(x, z, w, d, building_height(i)))
    {
        return false;
    }
    if lantern_vale::city::BUILDINGS
        .into_iter()
        .enumerate()
        .any(|(i, (x, z, w, d))| blocks(x, z, w, d, [121., 82., 72., 82., 66.][i]))
    {
        return false;
    }
    let gate_z = lantern_vale::world::GATE_Z;
    let half = lantern_vale::world::GATE_HALF_DOOR;
    let span = lantern_vale::world::GATE_HALF_SPAN;
    let gate_x = lantern_vale::world::GATE_X;
    ![-1., 1.].into_iter().any(|side| {
        blocks(
            gate_x,
            gate_z + side * (span + half) * 0.5,
            56.,
            span - half,
            89.,
        )
    })
}

#[cfg(test)]
mod label_tests {
    use super::*;

    #[test]
    fn walls_hide_nameplates_but_the_open_gate_remains_visible() {
        assert!(!label_visible(vec3(690., 39., 755.), vec3(813., 48., 755.)));
        assert!(label_visible(vec3(690., 39., 695.), vec3(813., 48., 695.)));
        assert!(label_visible(
            vec3(690., 155., 755.),
            vec3(813., 154., 755.)
        ));
        assert!(!label_visible(vec3(480., 60., 635.), vec3(480., 45., 474.)));
    }
}

pub mod warden_fx;

/// World-space attack countdown. The server owns its centre, radius and impact tick.
pub fn combat_ring(mark: lantern_vale::world::Telegraph, low: bool) {
    draw_mesh(&combat_footprint(mark, low));
}

fn combat_footprint(mark: lantern_vale::world::Telegraph, low: bool) -> Mesh {
    use lantern_vale::world::AttackKind;
    let ratio = (1. - mark.ticks as f32 / mark.initial.max(1) as f32).clamp(0., 1.);
    let reed = mark.kind == AttackKind::RaiderSwing;
    // Chalk, ochre and iron pigments instead of candy-colored full
    // surfaces. Keep continuous edges opaque enough for long-camera and
    // low-vision readings; shape remains independent of color.
    let (r, g, b) = match mark.kind {
        AttackKind::RaiderSwing if mark.wind_lane().is_some() => (0.88, 0.78, 0.59),
        AttackKind::RaiderSwing => (0.83, 0.60, 0.43),
        AttackKind::CrescentSweep => (0.89, 0.72, 0.53),
        AttackKind::IronQuake => (0.87, 0.54, 0.43),
        AttackKind::WindglassGust => (0.62, 0.81, 0.84),
        AttackKind::GlassPulse => (0.72, 0.65, 0.86),
        AttackKind::VaultCross => (0.87, 0.54, 0.43),
        AttackKind::VaultSweep => (0.90, 0.76, 0.55),
        AttackKind::WildCharge => (0.71, 0.84, 0.71),
        AttackKind::WildRing => (0.89, 0.71, 0.53),
        AttackKind::KilnPulse => (0.89, 0.70, 0.47),
        AttackKind::KilnLane => (0.89, 0.58, 0.42),
    };
    let danger = Color::new(r, g, b, 0.87 + 0.10 * ratio);
    let earth = Color::new(0.18 + r * 0.32, 0.14 + g * 0.30, 0.12 + b * 0.30, 1.);
    let cross = mark.cross_lane();
    if let Some((axis, width)) = cross.or_else(|| mark.sweep_lane()) {
        // The bars are split into coplanar, non-overlapping rectangles, so
        // Low's depth buffer cannot punch holes in the warning as it fills.
        let origin = pos(mark.at, 2.93);
        let along = vec3(axis.x, 0., axis.z);
        let across = vec3(-axis.z, 0., axis.x);
        let radius = mark.radius;
        let fill = Color::new(earth.r, earth.g, earth.b, 0.09 + ratio * 0.05);
        let active = Color::new(earth.r, earth.g, earth.b, 0.15 + ratio * 0.10);
        let edge: f32 = if ratio > 0.79 { 2.45 } else { 1.55 };
        let mut vertices = Vec::with_capacity(112);
        let mut indices = Vec::with_capacity(168);
        let mut rectangle = |l: f32, r: f32, b: f32, t: f32, rotated: bool, color| {
            if r <= l || t <= b {
                return;
            }
            let begin = vertices.len() as u16;
            let p = |u: f32, v: f32| {
                origin
                    + if rotated {
                        along * v + across * u
                    } else {
                        along * u + across * v
                    }
            };
            let mut points = [p(l, b), p(l, t), p(r, t), p(r, b)];
            if rotated {
                points.reverse();
            }
            vertices.extend(points.map(|v| Vertex::new2(v, Vec2::ZERO, color)));
            indices.extend([begin, begin + 1, begin + 2, begin, begin + 2, begin + 3]);
        };
        if cross.is_some() {
            rectangle(-width, width, -width, width, false, active);
        }
        let start = if cross.is_some() { width } else { 0. };
        for axis in 0..if cross.is_some() { 2 } else { 1 } {
            for side in [-1_f32, 1.] {
                let tip = radius - edge;
                let front = (start + (radius - start) * ratio).clamp(start, tip);
                let mut paint = |lo: f32, hi: f32, l: f32, r: f32, color| {
                    let (left, right) = if side < 0. { (-hi, -lo) } else { (lo, hi) };
                    rectangle(left, right, l, r, axis > 0, color);
                };
                paint(start, tip, -width, -width + edge, danger);
                paint(start, tip, width - edge, width, danger);
                paint(tip, radius, -width, width, danger);
                paint(start, front, -width + edge, width - edge, active);
                paint(front, tip, -width + edge, width - edge, fill);
            }
        }
        return Mesh {
            vertices,
            indices,
            texture: None,
        };
    }
    if let Some((axis, width)) = mark.wind_lane() {
        // The outline uses the exact same origin, end and width as contains().
        let origin = pos(mark.at, 2.85);
        let along = vec3(axis.x, 0., axis.z);
        let across = vec3(-axis.z, 0., axis.x);
        let ray = |a: f32, b: f32| origin + along * a + across * b;
        let length = mark.radius;
        let edge: f32 = if reed {
            1.04 + ratio * 0.49
        } else if ratio > 0.77 {
            2.28
        } else {
            1.33
        };
        let fill = Color::new(
            earth.r,
            earth.g,
            earth.b,
            if reed {
                0.06 + 0.06 * ratio
            } else {
                0.09 + ratio * 0.07
            },
        );
        let progress = Color::new(
            earth.r,
            earth.g,
            earth.b,
            if reed {
                0.07 + 0.08 * ratio
            } else {
                0.09 + ratio * 0.10
            },
        );
        let mut vertices = Vec::with_capacity(60);
        let mut indices = Vec::with_capacity(60);
        let mut triangle = |a: Vec3, b: Vec3, c: Vec3, color| {
            let start = vertices.len() as u16;
            vertices.extend([a, b, c].map(|p| Vertex::new2(p, Vec2::ZERO, color)));
            indices.extend([start, start + 1, start + 2]);
        };
        let mut band = |a, b, c, d, color| {
            triangle(ray(a, c), ray(a, d), ray(b, c), color);
            triangle(ray(a, d), ray(b, d), ray(b, c), color);
        };
        // Partition the surface instead of writing several translucent
        // planes at the same depth. The near/far caps own their corners;
        // the side rails and the two interior spans never overlap them.
        let near = edge.min(length * 0.5);
        let far = length - near;
        let front = (length * ratio).clamp(near, far);
        let composed = Color::new(
            earth.r,
            earth.g,
            earth.b,
            1. - (1. - fill.a) * (1. - progress.a),
        );
        for (a, b, c, d, color) in [
            (0., near, -width, width, danger),
            (far, length, -width, width, danger),
            (near, far, -width, -width + edge, danger),
            (near, far, width - edge, width, danger),
            (near, front, -width + edge, width - edge, composed),
            (front, far, -width + edge, width - edge, fill),
        ] {
            if b > a && d > c {
                band(a, b, c, d, color);
            }
        }
        for j in 1..if low { 3 } else { 5 } {
            let at = length * (j as f32 * 0.19);
            let color = Color::new(danger.r, danger.g, danger.b, 0.33 + ratio * 0.44);
            let paint = |a: f32, b| ray(a.clamp(0., length), b) + Vec3::Y * 0.28;
            for side in [-1., 1.] {
                triangle(
                    paint(at - 4., side * width * 0.54),
                    paint(at + 5., 0.),
                    paint(at + 1., 0.),
                    color,
                );
            }
        }
        return Mesh {
            vertices,
            indices,
            texture: None,
        };
    }
    if let Some(inner) = mark.ring_inner() {
        // A true annulus, not an expanding disc pretending that the safe
        // pocket hurts. Both bright edges are the simulation's own radii.
        let n = if low { 30 } else { 56 };
        let origin = pos(mark.at, 2.81);
        let at = |a: f32, r: f32| origin + vec3(a.sin() * r, 0., a.cos() * r);
        let fill = Color::new(earth.r, earth.g, earth.b, 0.06 + 0.08 * ratio);
        let progress = Color::new(earth.r, earth.g, earth.b, 0.08 + 0.11 * ratio);
        let mut vertices = Vec::with_capacity(n * 16);
        let mut indices = Vec::with_capacity(n * 24);
        for j in 0..n {
            let a = j as f32 / n as f32 * std::f32::consts::TAU;
            let b = (j + 1) as f32 / n as f32 * std::f32::consts::TAU;
            let mut strip = |r0, r1, c| {
                let s = vertices.len() as u16;
                vertices.extend(
                    [at(a, r0), at(a, r1), at(b, r1), at(b, r0)]
                        .map(|p| Vertex::new2(p, Vec2::ZERO, c)),
                );
                indices.extend([s, s + 1, s + 2, s, s + 2, s + 3]);
            };
            let width: f32 = if ratio > 0.78 { 2.8 } else { 1.8 };
            let rim = width.min((mark.radius - inner) * 0.5);
            let inside = inner + rim;
            let outside = mark.radius - rim;
            let front = (inner + (mark.radius - inner) * ratio).clamp(inside, outside);
            let composed = Color::new(
                earth.r,
                earth.g,
                earth.b,
                1. - (1. - fill.a) * (1. - progress.a),
            );
            for (from, to, color) in [
                (inner, inside, danger),
                (inside, front, composed),
                (front, outside, fill),
                (outside, mark.radius, danger),
            ] {
                if to > from {
                    strip(from, to, color);
                }
            }
        }
        return Mesh {
            vertices,
            indices,
            texture: None,
        };
    }
    let n = if low { 24 } else { 44 };
    let centre = pos(mark.at, 2.8);
    let at = |a: f32, r: f32| centre + vec3(a.cos() * r, 0., a.sin() * r);
    let edge = if reed {
        1.10 + 0.66 * ratio
    } else if ratio > 0.76 {
        2.32
    } else {
        1.35
    };
    // Keep the real boundary solid but let the flagstone and contact shadows
    // read through the countdown. An opaque filled disc swallows footwork.
    let fill = Color::new(earth.r, earth.g, earth.b, 0.065 + ratio * 0.085);
    let mut vertices = Vec::with_capacity(n * 11);
    let mut indices = Vec::with_capacity(n * 15);
    let mut triangle = |a: Vec3, b: Vec3, c: Vec3, color: Color| {
        let start = vertices.len() as u16;
        vertices.extend([a, b, c].map(|p| Vertex::new2(p, Vec2::ZERO, color)));
        indices.extend([start, start + 1, start + 2]);
    };
    for i in 0..n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        let b = (i + 1) as f32 / n as f32 * std::f32::consts::TAU;
        let r = mark.radius;
        let r0 = r - edge;
        triangle(at(a, r0), at(a, r), at(b, r), danger);
        triangle(at(a, r0), at(b, r), at(b, r0), danger);
        let p = r0 * ratio;
        triangle(centre, at(a, p), at(b, p), fill);
        if !low && i % 5 == 0 {
            let notch = 2.7 + ratio * 1.2;
            triangle(
                at(a, r - 7.),
                at(a - 0.025, r - notch),
                at(a + 0.025, r - notch),
                danger,
            );
        }
    }
    Mesh {
        vertices,
        indices,
        texture: None,
    }
}

#[cfg(test)]
mod warning_geometry_tests {
    use super::*;
    use lantern_vale::world::{AttackKind, Point, Telegraph};

    #[test]
    fn restrained_alerts_keep_all_harm_footprints_in_low_and_enhanced() {
        let centre = Point::new(1110., 720.);
        for (kind, direction, radius) in [
            (AttackKind::RaiderSwing, None, 36.),
            (AttackKind::RaiderSwing, Some(Point::new(0.6, 0.8)), 48.),
            (AttackKind::RaiderSwing, Some(Point::new(0.6, 0.8)), 5.),
            (AttackKind::VaultCross, Some(Point::new(0.6, 0.8)), 104.),
            (AttackKind::VaultSweep, Some(Point::new(0.6, 0.8)), 108.),
            (AttackKind::WildRing, None, 126.),
            (AttackKind::GlassPulse, None, 64.),
        ] {
            for low in [true, false] {
                for ticks in [23, 12, 1] {
                    let mark = Telegraph {
                        at: centre,
                        kind,
                        radius,
                        ticks,
                        initial: 23,
                        direction,
                    };
                    let mesh = combat_footprint(mark, low);
                    assert!(!mesh.indices.is_empty() && mesh.indices.len() <= 3600);
                    assert!(
                        mesh.indices
                            .iter()
                            .all(|&i| usize::from(i) < mesh.vertices.len())
                    );
                    for v in &mesh.vertices {
                        let pos = v.position;
                        assert!(pos.is_finite());
                        let dx = pos.x - centre.x;
                        let dz = pos.z - centre.z;
                        let delta = Point::new(pos.x, pos.z);
                        if let Some((axis, width)) = mark.wind_lane() {
                            let length = dx * axis.x + dz * axis.z;
                            let wide = (dx * axis.z - dz * axis.x).abs();
                            assert!((-0.001..=radius + 0.001).contains(&length));
                            assert!(wide <= width + 0.001);
                        } else if let Some((axis, width)) =
                            mark.sweep_lane().or_else(|| mark.cross_lane())
                        {
                            let x = (dx * axis.x + dz * axis.z).abs();
                            let z = (dx * axis.z - dz * axis.x).abs();
                            let along = x <= radius + 0.001 && z <= width + 0.001;
                            let across = z <= radius + 0.001 && x <= width + 0.001;
                            assert!(along || (mark.cross_lane().is_some() && across));
                        } else {
                            let distance = delta.distance(centre);
                            assert!(distance <= radius + 0.001);
                            if let Some(inner) = mark.ring_inner() {
                                assert!(distance >= inner - 0.001);
                            }
                        }
                    }
                    assert!(mesh.vertices.iter().any(|v| v.color[3] >= 219));
                    assert!(mesh.vertices.iter().any(|v| v.color[3] <= 70));
                }
            }
        }
    }
}
