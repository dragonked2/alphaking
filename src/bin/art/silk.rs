//! Silk Gate: independent presentation for the cooperative encounter.
//! The server owns the four stations and all combat, while this room only
//! interpolates already-confirmed movement. No public terrain is drawn here.
use super::{
    Builder, hash,
    humans::{Kind, Pose, Roster},
    lighting::Lighting,
    motion::WalkMotion,
    pos, shade, tiled,
};
use lantern_vale::{
    expedition::{SilkPhase, SilkPlace, SilkView},
    world::{Effect, Point, School, View},
};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const NIGHT: Color = Color::new(0.043, 0.072, 0.103, 1.);
const OAK: Color = Color::new(0.96, 0.78, 0.65, 1.);
const BASALT: Color = Color::new(0.66, 0.73, 0.78, 1.);
const EDGE: Color = Color::new(0.93, 0.95, 0.89, 1.);
const IRON: Color = Color::new(0.23, 0.25, 0.26, 1.);
const BRONZE: Color = Color::new(0.76, 0.56, 0.30, 1.);
const CORD: Color = Color::new(0.48, 0.37, 0.25, 1.);
const LIGHT: Color = Color::new(1., 0.65, 0.27, 1.);
const RUST: Color = Color::new(0.58, 0.17, 0.085, 1.);
const ACTIVE: Color = Color::new(0.41, 0.91, 0.78, 1.);
const CENTER: f32 = 420.;
const DEFENDER: Point = Point::new(CENTER, 350.);
const SEALS: [Point; 2] = [Point::new(336., 409.), Point::new(504., 409.)];

struct Stonework {
    stone: Builder,
    brick: Builder,
    timber: Builder,
    detail: Builder,
}
impl Stonework {
    fn meshes(self) -> Vec<Mesh> {
        [self.stone, self.brick, self.timber, self.detail]
            .into_iter()
            .flat_map(Builder::finish)
            .collect()
    }
    fn new() -> Self {
        Self {
            stone: Builder::textured(tiled(include_bytes!("../../../assets/courtyard.jpg")), 107.)
                .relief(-8.),
            brick: Builder::textured(
                tiled(include_bytes!("../../../assets/gate-masonry.jpg")),
                58.,
            )
            .relief(-12.),
            timber: Builder::textured(
                tiled(include_bytes!("../../../assets/shrine-timber.jpg")),
                53.,
            ),
            detail: Builder::new(),
        }
    }
}
fn span(b: &mut Builder, p: Vec3, d: Vec3, r: f32, c: Color) {
    let v = (d - p).normalize_or_zero();
    let s = v
        .cross(if v.z.abs() > 0.9 { Vec3::Y } else { Vec3::Z })
        .normalize_or_zero()
        * r;
    let t = v.cross(s);
    let edges = [s + t, s - t, -s - t, -s + t, s + t];
    for (i, w) in edges.windows(2).enumerate() {
        b.poly(
            &[p + w[0], d + w[0], d + w[1], p + w[1]],
            shade(c, [0.82, 0.7, 1., 0.94][i]),
        );
    }
}
// Indexed masonry shoulders interlock with the winch gallery, with one
// short joint on every other course. No occupied station has a raised edge.
fn floor(a: &mut Stonework, low: bool) {
    a.stone
        .rect(157., 163., -0.22, 526., 462., shade(BASALT, 0.38));
    let pitch = if low { 28. } else { 20. };
    for row in 0..if low { 12 } else { 17 } {
        for i in 0..if low { 12 } else { 16 } {
            let x = 185. + i as f32 * pitch * 1.48 + if row % 2 == 0 { pitch * 0.74 } else { 0. };
            let z = 270. + row as f32 * pitch;
            let key = i + row * 33;
            let y = 0.10 + hash(key + 118) * 0.16;
            let u = Vec3::X * (pitch * 0.74 - 0.32);
            let v = Vec3::Z * (pitch * 0.5 - 0.27);
            let p = vec3(x, y, z);
            let chip = 0.41 + hash(400 + key).powi(5) * 3.3;
            let light = 0.87 + hash(key + 184) * 0.15;
            a.stone.poly(
                &[
                    p - u - v,
                    p - u + v,
                    p + u + v - Vec3::X * chip,
                    p + u + v - Vec3::Z * chip,
                    p + u - v,
                ],
                shade(BASALT, light),
            );
        }
    }
    for side in [-1., 1.] {
        for dx in [126., 139.] {
            a.brick
                .rect(CENTER + side * dx - 5., 289., 0.38, 10., 285., EDGE);
        }
        // Recessed tram rails carry the former hauling sleds.
        for j in 0..if low { 8 } else { 16 } {
            let q = vec3(
                CENTER + side * 132.,
                0.46,
                300. + j as f32 * if low { 34. } else { 17. },
            );
            a.detail
                .rect(q.x - 1., q.z, 0.48, 2., if low { 32. } else { 15. }, BRONZE);
        }
        let x = CENTER + side * 181.;
        a.brick.block(
            vec3(x, 47., 398.),
            vec3(24., 94., 264.),
            shade(BASALT, 0.68),
        );
        for y in [8., 67., 93.] {
            a.brick.block(vec3(x, y, 398.), vec3(32., 5., 264.), EDGE);
        }
        for z in [302., 360., 418., 476.] {
            a.timber
                .block(vec3(x - side * 18., 60., z), vec3(12., 120., 13.), OAK);
            a.brick
                .block(vec3(x - side * 18., 11., z), vec3(17., 22., 18.), EDGE);
            for y in [23., 77., 90.] {
                a.detail.block(
                    vec3(x - side * 18., y, z),
                    vec3(14., 2., 15.),
                    shade(BRONZE, 0.7),
                );
            }
        }
        for i in 0..13 {
            let q = vec3(x - side * 17., 84., 289. + i as f32 * 18.);
            a.timber.block(q, vec3(39., 4., 6.), shade(OAK, 0.71));
            if i % 2 == 1 {
                a.detail
                    .block(q + vec3(-side * 20., 0., 0.), vec3(3., 5., 6.), BRONZE);
            }
        }
    }
}

fn pulley(b: &mut Builder, p: Vec3, r: f32, low: bool) {
    let n = if low { 13 } else { 22 };
    let at = |t: f32, r: f32, z: f32| p + vec3(t.cos() * r, t.sin() * r, z);
    for i in 0..n {
        let f = i as f32 * TAU / n as f32;
        let u = (i + 1) as f32 * TAU / n as f32;
        for (a, d, z, c) in [
            (0.73, 1., 3., BRONZE),
            (0.83, 0.93, 3.1, IRON),
            (0., 0.24, 4., BRONZE),
        ] {
            b.poly(
                &[
                    at(f, r * a, z),
                    at(f, r * d, z),
                    at(u, r * d, z),
                    at(u, r * a, z),
                ],
                c,
            );
        }
        b.poly(
            &[at(f, r, 3.), at(f, r, -3.), at(u, r, -3.), at(u, r, 3.)],
            CORD,
        );
    }
    for j in 0..4 {
        let u = j as f32 * PI / 4.;
        span(
            b,
            at(u, r * 0.77, 0.),
            at(u, -r * 0.77, 0.),
            1.3,
            shade(BRONZE, 0.79),
        );
    }
}
fn lamp(b: &mut Builder, p: Vec3, low: bool) {
    let n = if low { 6 } else { 10 };
    for j in 0..n {
        let at = |i: u32, r: f32, h: f32| {
            let t = i as f32 * TAU / n as f32;
            p + vec3(t.cos() * r, h, t.sin() * r)
        };
        for (h0, h1, r0, r1, c) in [
            (-10., -7., 3., 6., BRONZE),
            (-7., 7., 6., 6., LIGHT),
            (7., 11., 7., 3., BRONZE),
        ] {
            b.poly_marked(
                &[
                    at(j, r0, h0),
                    at(j + 1, r0, h0),
                    at(j + 1, r1, h1),
                    at(j, r1, h1),
                ],
                shade(c, 0.92 + 0.08 * hash(j + 101)),
                if h0 < 0. && h1 > 0. { -6. } else { 0. },
            );
        }
        if j % 2 == 0 {
            span(b, at(j, 6., -8.), at(j, 6., 8.), 0.32, IRON);
        }
    }
    b.block(p + Vec3::Y * 16., vec3(1., 12., 1.), CORD);
    b.block(p - Vec3::Y * 12., vec3(2., 7., 2.), RUST);
    b.block(p, vec3(12.8, 1., 12.8), shade(BRONZE, 0.64));
}
fn back(a: &mut Stonework, low: bool) {
    // Three visible planes behind the portcullis: pilasters, recessed
    // wooden screen, and the brass-lit causeway seen once the gate rises.
    a.brick.block(
        vec3(CENTER, 63., 198.),
        vec3(166., 134., 15.),
        shade(BASALT, 0.32),
    );
    for side in [-1., 1.] {
        let q = |x: f32, y: f32, z: f32| vec3(CENTER + side * x, y, z);
        a.brick
            .block(q(123., 67., 261.), vec3(125., 143., 38.), BASALT);
        a.brick
            .block(q(63., 54., 232.), vec3(13., 108., 69.), shade(BASALT, 0.52));
        for x in [22., 42., 55.] {
            a.timber
                .block(q(x, 53., 214.), vec3(5., 110., 5.), shade(OAK, 0.65));
            a.detail.block(q(x, 47., 216.), vec3(6., 3., 4.), BRONZE);
        }
        for k in 0..6 {
            let z = 212. + k as f32 * 8.;
            a.brick.block(
                q(30., 2. + (5 - k) as f32 * 2., z),
                vec3(61., 4. + (5 - k) as f32 * 4., 8.),
                BASALT,
            );
        }
        for x in [68., 146.] {
            let p = q(x, 0., 287.);
            a.timber.block(p + Vec3::Y * 62., vec3(16., 124., 17.), OAK);
            for (y, w, h) in [(7., 25., 14.), (16., 22., 5.), (121., 27., 9.)] {
                a.brick.block(p + Vec3::Y * y, vec3(w, h, w), EDGE);
            }
            for y in [23., 85., 107.] {
                a.detail
                    .block(p + Vec3::Y * y, vec3(17., 3., 18.), shade(BRONZE, 0.78));
            }
            for s in [-1., 1.] {
                span(
                    &mut a.timber,
                    p + vec3(0., 78., 3.),
                    p + vec3(s * 24., 108., 3.),
                    3.,
                    OAK,
                );
            }
        }
        for row in 0..if low { 6 } else { 10 } {
            let h = if low { 12. } else { 7.3 };
            let count = if row % 2 == 0 { 4 } else { 3 };
            for i in 0..count {
                let w = 63. / count as f32;
                a.brick.block(
                    q(77. + w * (i as f32 + 0.5), 3. + row as f32 * h, 280.8),
                    vec3(w - 0.41, h - 0.4, 2.1 + hash(i + row * 8)),
                    shade(BASALT, 0.73 + 0.23 * hash(i + row * 19)),
                );
            }
        }
        // Two ropes leave opposite edges of each pulley. The suspended
        // counterweights move down by exactly the amount the screen rises.
        let p = q(93., 100., 300.);
        pulley(&mut a.detail, p, 14., low);
        for dx in [79., 107.] {
            a.detail.block(q(dx, 54., 300.), vec3(1.8, 92., 1.8), CORD);
        }
        span(
            &mut a.timber,
            q(46., 81., 279.),
            q(46., 81., 319.),
            2.1,
            OAK,
        );
        lamp(&mut a.detail, q(46., 60., 314.), low);
        span(
            &mut a.timber,
            q(142., 64., 411.),
            q(170., 64., 411.),
            2.6,
            OAK,
        );
        lamp(&mut a.detail, q(143., 43., 411.), low);
        lamp(&mut a.detail, q(39., 56., 225.), low);
        // Wind-worn hanging strips. Torn ends are cut to different lengths.
        for j in 0..5 {
            let x = 120. + j as f32 * 3.4;
            let d = 43. + hash(j + 92) * 10.;
            let at = |t: f32| {
                q(
                    x + 1.6 * (t * 5.).sin(),
                    89. - d * t,
                    291. + 2. * (j as f32 * 1.4 + t * 4.).sin(),
                )
            };
            for i in 0..4 {
                let p = at(i as f32 / 4.);
                let v = at((i + 1) as f32 / 4.);
                let w = Vec3::X * 1.75;
                a.detail.poly_marked(
                    &[p - w, p + w, v + w, v - w],
                    if j == 2 {
                        BRONZE
                    } else {
                        shade(RUST, 0.82 + 0.24 * hash(j + 70))
                    },
                    -7.,
                );
            }
        }
    }
    a.brick.block(
        vec3(CENTER, 142., 260.),
        vec3(384., 75., 52.),
        shade(BASALT, 0.59),
    );
    for (y, w, d) in [(95., 364., 14.), (112., 378., 24.), (122., 401., 37.)] {
        a.timber.block(vec3(CENTER, y, 287.), vec3(w, 9., d), OAK);
        a.detail.block(
            vec3(CENTER, y - 4., 287. + d * 0.5),
            vec3(w, 1., 1.3),
            BRONZE,
        );
    }
    for j in -10..=10 {
        let p = vec3(CENTER + j as f32 * 18., 129., 290.);
        a.timber.block(p, vec3(6., 6., 49.), shade(OAK, 0.83));
        a.detail.block(p + Vec3::Z * 25., vec3(5., 5., 1.8), BRONZE);
    }
    a.detail.block(
        vec3(CENTER, 103., 301.),
        vec3(64., 17., 3.),
        shade(IRON, 0.7),
    );
    for h in [96., 110.] {
        a.detail
            .block(vec3(CENTER, h, 303.), vec3(65., 1., 1.), BRONZE);
    }
    // Gate motif repeats the paired engraved single and double staff marks.
    for sign in [-1., 1.] {
        let mid = vec3(CENTER + sign * 9., 103., 304.);
        for k in 0..if sign < 0. { 1 } else { 2 } {
            let p = mid + Vec3::X * (k as f32 * 3. - 0.5);
            span(
                &mut a.detail,
                p + vec3(1., 4., 0.),
                p - vec3(1., 4., 0.),
                0.71,
                BRONZE,
            );
        }
    }
}

fn plate(b: &mut Builder, at: Point, right: bool, on: bool, low: bool) {
    let p = pos(at, 0.);
    let n = if low { 24 } else { 40 };
    let lamp = if on { ACTIVE } else { BRONZE };
    for j in 0..n {
        let vertex = |k: u32, r: f32, y: f32| {
            let t = k as f32 * TAU / n as f32;
            p + vec3(t.sin() * r, y, t.cos() * r)
        };
        for (a, d, y, c, glow) in [
            (0., 26., 0.47, shade(IRON, 0.83), false),
            (24., 26., 0.52, shade(BRONZE, 0.73), false),
            (20., 22.6, 0.59, lamp, on),
            (17., 17.7, 0.6, BRONZE, false),
        ] {
            if a == 20. && j % 4 == 0 {
                continue;
            }
            let q = [
                vertex(j, a, y),
                vertex(j, d, y),
                vertex(j + 1, d, y),
                vertex(j + 1, a, y),
            ];
            b.poly_marked(
                if a == 0. { &q[..3] } else { &q },
                shade(c, 0.88 + hash(j + 421) * 0.16),
                if glow { -6. } else { 0. },
            );
        }
    }
    for k in 0..if right { 2 } else { 1 } {
        let q = p + vec3(if right { k as f32 * 8. - 4. } else { 0. }, 0.77, 0.);
        let u = vec3(2.5, 0., 0.);
        let v = vec3(2.8, 0., -12.);
        b.poly_marked(
            &[q - u - v, q - u + v, q + u + v, q + u - v],
            if on { ACTIVE } else { LIGHT },
            -6.,
        );
    }
    // Recessed brass pressure pipes curve towards the inner door.
    let sign = if right { 1. } else { -1. };
    let tone = if on {
        shade(ACTIVE, 0.86)
    } else {
        shade(BRONZE, 0.72)
    };
    for offset in [-2., 2.] {
        let a = vec3(p.x + offset, 0.51, p.z - 26.);
        let c = vec3(a.x, 0.51, 341.);
        let d = vec3(CENTER + sign * 56. + offset, 0.51, 312.);
        let e = vec3(d.x, 0.51, 285.);
        let u = Vec3::X * 0.72;
        for (start, end) in [(a, c), (c, d), (d, e)] {
            b.poly_marked(
                &[start - u, start + u, end + u, end - u],
                tone,
                if on { -6. } else { 0. },
            );
        }
    }
}
fn screen(wood: &mut Builder, trim: &mut Builder) {
    for i in -7..=7 {
        let x = CENTER + i as f32 * 8.;
        wood.block(
            vec3(x, 47., 271.),
            vec3(7.76, 94., 6.),
            shade(OAK, 0.65 + hash((i + 91) as u32) * 0.26),
        );
        for y in [15., 52., 86.] {
            trim.block(vec3(x, y, 278.), vec3(1.9, 1.9, 1.8), BRONZE);
        }
    }
    for y in [4., 15., 52., 86.] {
        trim.block(vec3(CENTER, y, 275.), vec3(122., 4., 3.), IRON);
    }
    for side in [-1., 1.] {
        let p = vec3(CENTER + side * 11., 36., 277.);
        trim.block(p, vec3(14., 23., 2.), shade(IRON, 0.61));
        for end in [-1., 1.] {
            trim.block(p + vec3(0., 10.3 * end, 1.2), vec3(14., 1.7, 0.86), BRONZE);
            trim.block(p + vec3(0., 6.8 * end, 2.7), vec3(4.2, 3., 2.6), BRONZE);
        }
        for k in 0..12 {
            let q = |j: u32| {
                let a = j as f32 * TAU / 12.;
                p + vec3(a.cos() * 5., a.sin() * 7., 4.8)
            };
            span(trim, q(k), q(k + 1), 1.18, BRONZE);
        }
    }
}
fn weights(b: &mut Builder) {
    for s in [-1., 1.] {
        let p = vec3(CENTER + s * 107., 82., 300.);
        b.block(p, vec3(11., 17., 10.), IRON);
        for y in [-7., 0., 7.] {
            b.block(p + Vec3::Y * y, vec3(12., 2., 11.), BRONZE);
        }
    }
}

fn wave(at: Point, remaining: f32, c: Color, low: bool) {
    let segments = if low { 16 } else { 28 };
    for i in 0..segments {
        let arc = |k: u32, r: f32| {
            let u = TAU * k as f32 / segments as f32;
            pos(at, 1.42) + vec3(u.cos() * r, 0., u.sin() * r)
        };
        let inner = 10. + 9. * remaining;
        let outer = inner + 2.1;
        let vertices = [
            arc(i, inner),
            arc(i, outer),
            arc(i + 1, outer),
            arc(i + 1, inner),
        ]
        .map(|p| {
            let mut v = Vertex::new2(p, Vec2::ZERO, c);
            v.normal = Vec3::Y.extend(-6.);
            v
        });
        // The same immediate triangle path used by Macroquad's mesh calls.
        unsafe {
            let ctx = get_internal_gl();
            ctx.quad_gl.texture(None);
            ctx.quad_gl.draw_mode(DrawMode::Triangles);
            ctx.quad_gl.geometry(&vertices, &[0, 1, 2, 0, 2, 3]);
        }
    }
}

fn shifted(meshes: &[Mesh], rise: f32) {
    // The transform belongs only to the following static mesh batches.
    unsafe {
        get_internal_gl()
            .quad_gl
            .push_model_matrix(Mat4::from_translation(Vec3::Y * rise));
    }
    for mesh in meshes {
        draw_mesh(mesh);
    }
    unsafe {
        get_internal_gl().quad_gl.pop_model_matrix();
    }
}

#[derive(Clone, Copy, Default)]
struct Animated {
    id: u64,
    previous_hp: u16,
    p: Point,
    walk: WalkMotion,
    hit: f32,
}
pub struct Stage {
    low: bool,
    scaled: Option<RenderTarget>,
    room: Vec<Mesh>,
    plates: [[Vec<Mesh>; 2]; 2],
    screen: Vec<Mesh>,
    counter: Vec<Mesh>,
    guard: super::silk_guard::Defender,
    actors: [Animated; 4],
    rise: f32,
    previous: f64,
}
fn station(place: SilkPlace, rank: usize, count: usize) -> Point {
    let offset = rank as f32 - (count as f32 - 1.) * 0.5;
    match place {
        SilkPlace::Entrance => Point::new(CENTER + offset * 31., 443. - offset.abs() * 5.),
        SilkPlace::Gate => {
            let s = if rank % 2 == 0 { -1. } else { 1. };
            Point::new(
                CENTER + s * (24. + (rank / 2) as f32 * 22.),
                375. - (rank / 2) as f32 * 21.,
            )
        }
        SilkPlace::LeftSeal | SilkPlace::RightSeal => {
            let p = SEALS[usize::from(place == SilkPlace::RightSeal)];
            Point::new(p.x + offset * 17., p.z + offset * 5.)
        }
    }
}
fn label(camera: &Camera3D, at: Point, y: f32, caption: &str, c: Color) {
    use macroquad::camera::Camera;
    let p = camera.matrix() * pos(at, y).extend(1.);
    if p.w <= 0. {
        return;
    }
    let u = p.x / p.w * 0.5 + 0.5;
    let v = 0.5 - p.y / p.w * 0.5;
    if !(0.04..0.96).contains(&u) || !(0.21..0.80).contains(&v) {
        return;
    }
    crate::label(vec2(u * screen_width(), v * screen_height()), caption, c);
}
impl Stage {
    pub fn new(economy: bool) -> Self {
        let mut room = Stonework::new();
        floor(&mut room, economy);
        back(&mut room, economy);
        let mut wood = Builder::textured(room.timber.texture.clone().expect("gate timber"), 53.);
        let mut detail = Builder::new();
        screen(&mut wood, &mut detail);
        let screen = wood.finish().into_iter().chain(detail.finish()).collect();
        let mut counter = Builder::new();
        weights(&mut counter);
        let plates = std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let mut b = Builder::new();
                plate(&mut b, SEALS[i], i == 1, j == 1, economy);
                b.finish()
            })
        });
        Self {
            low: economy,
            scaled: None,
            room: room.meshes(),
            plates,
            screen,
            counter: counter.finish(),
            guard: super::silk_guard::Defender::new(economy),
            actors: Default::default(),
            rise: 0.,
            previous: 0.,
        }
    }
    pub fn draw(
        &mut self,
        view: &View,
        run: &SilkView,
        humans: &mut Roster,
        lighting: &Option<Lighting>,
    ) {
        let time = get_time();
        let dt = get_frame_time().clamp(0.001, 0.08);
        let defenders = matches!(run.phase, SilkPhase::Defender);
        let raised = defenders || matches!(run.phase, SilkPhase::Victory);
        let target = if raised { 1.0 } else { 0. };
        if time - self.previous > 0.7 {
            self.actors = Default::default();
            self.rise = target;
        }
        self.previous = time;
        self.rise += (target - self.rise).clamp(-dt * 1.4, dt * 1.4);
        let t = self.rise * self.rise * (3. - 2. * self.rise);
        let active = |place| run.members.iter().any(|m| m.place == place && m.hp > 0);
        let states = [active(SilkPlace::LeftSeal), active(SilkPlace::RightSeal)];
        let aspect = screen_width() / screen_height().max(1.);
        let pullback = (1.45 / aspect).clamp(1., 2.6);
        let size = self
            .low
            .then(|| crate::low_scene_size(screen_width() as u32, screen_height() as u32))
            .flatten();
        if let Some((w, h)) = size {
            if !self
                .scaled
                .as_ref()
                .is_some_and(|s| s.texture.width() as u32 == w && s.texture.height() as u32 == h)
            {
                let target = render_target_ex(
                    w,
                    h,
                    RenderTargetParams {
                        sample_count: 1,
                        depth: true,
                    },
                );
                target.texture.set_filter(FilterMode::Linear);
                self.scaled = Some(target);
            }
        } else {
            self.scaled = None;
        }
        let camera = Camera3D {
            render_target: self.scaled.clone(),
            position: vec3(
                CENTER,
                22. + (115. - t * 12.) * pullback,
                392. + (235. - t * 16.) * pullback,
            ),
            target: vec3(CENTER, 20., 392. - t * 12.),
            up: Vec3::Y,
            fovy: 42_f32.to_radians(),
            z_near: 4.,
            z_far: 1700.,
            aspect: Some(aspect),
            ..Default::default()
        };
        set_camera(&camera);
        clear_background(NIGHT);
        if let Some(light) = lighting {
            light.silk_scene(camera.position, self.low);
        }
        for m in &self.room {
            draw_mesh(m);
        }
        for (i, b) in states.iter().enumerate() {
            for m in &self.plates[i][usize::from(*b || raised)] {
                draw_mesh(m);
            }
        }
        shifted(&self.screen, t * 81.);
        shifted(&self.counter, -t * 66.);
        if defenders && run.defender_hp > 0 {
            let facing = run
                .warning
                .and_then(|w| w.target)
                .and_then(|id| self.actors.iter().find(|m| m.id == id))
                .map(|m| Point::new(m.p.x - CENTER, (m.p.z - DEFENDER.z).max(4.)))
                .unwrap_or(Point::new(0., 1.));
            self.guard.draw(DEFENDER, facing, run);
        }
        let party = view.party.as_ref();
        for (i, m) in run.members.iter().take(4).enumerate() {
            let rank = run.members[..i]
                .iter()
                .filter(|v| v.place == m.place)
                .count();
            let count = run.members.iter().filter(|v| v.place == m.place).count();
            let mut aim = station(m.place, rank, count);
            let k = if aim.x > CENTER { 1. } else { -1. };
            if m.dodge_ticks > 0 {
                aim.x += k * 15.;
                aim.z += 17.;
            }
            let a = &mut self.actors[i];
            if a.id != m.id || a.id == 0 {
                *a = Animated {
                    id: m.id,
                    p: aim,
                    previous_hp: m.hp,
                    ..Default::default()
                };
            }
            if m.hp < a.previous_hp {
                a.hit = 0.38;
            }
            a.previous_hp = m.hp;
            let delta = vec2(aim.x - a.p.x, aim.z - a.p.z);
            let step = delta.clamp_length_max(dt * if m.dodge_ticks > 0 { 250. } else { 158. });
            let old = a.p;
            a.p = Point::new(old.x + step.x, old.z + step.y);
            a.walk.update(old, a.p, dt);
            if m.hp == 0 {
                continue;
            }
            // The incoming wave affects *each* living participant, even when
            // waiting on a seal. Never imply that distance prevents damage.
            if let Some(warning) = run.warning.filter(|w| w.targets(m.id)) {
                let remaining = warning.ticks as f32 / warning.initial.max(1) as f32;
                let color = if m.parry_ticks > 0 || m.dodge_ticks > 0 {
                    ACTIVE
                } else if warning.target.is_some() {
                    Color::new(1., 0.36, 0.60, 0.86)
                } else {
                    Color::new(1., 0.26 + remaining * 0.37, 0.10, 0.84)
                };
                wave(a.p, remaining, color, self.low);
            }
            let heading = if delta.length() > 3. {
                delta.normalize()
            } else {
                vec2(CENTER - a.p.x, 350. - a.p.z).normalize_or_zero()
            };
            let effect = if a.hit > 0. {
                a.hit -= dt;
                Some((Effect::Hurt, (a.hit * 20.) as u8))
            } else if m.dodge_ticks > 0 {
                Some((Effect::Dash, m.dodge_ticks.min(8)))
            } else if m.parry_ticks > 0 {
                Some((Effect::Parry, m.parry_ticks.min(8)))
            } else if m.attack_cooldown > 0 {
                Some((Effect::Strike, m.attack_cooldown.min(8)))
            } else {
                None
            };
            let school = party
                .and_then(|p| p.schools.iter().find(|(id, _)| *id == m.id))
                .map(|(_, s)| *s)
                .or_else(|| view.heroes.iter().find(|h| h.id == m.id).map(|h| h.school))
                .unwrap_or(School::JadeBlade);
            humans.draw(
                Kind::Wayfarer(school, 1),
                Pose {
                    at: a.p,
                    facing: Point::new(heading.x, heading.y),
                    scale: 1.,
                    phase: i as f32 * 0.71,
                    action_subtick: 0.,
                    locomotion: Some(a.walk),
                    effect,
                },
            );
        }
        gl_use_default_material();
        set_default_camera();
        if let Some(surface) = &self.scaled {
            draw_texture_ex(
                &surface.texture,
                0.,
                0.,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(screen_width(), screen_height())),
                    flip_y: true,
                    ..Default::default()
                },
            );
        }
        if run.phase == SilkPhase::Seals {
            for (i, on) in states.iter().enumerate() {
                let cap = match (i, *on) {
                    (0, true) => "I   Held",
                    (0, false) => "A   Left seal",
                    (_, true) => "II   Held",
                    _ => "D   Right seal",
                };
                label(
                    &camera,
                    SEALS[i],
                    47.,
                    cap,
                    if *on { ACTIVE } else { super::GOLD },
                );
            }
        } else if defenders
            && run
                .members
                .iter()
                .any(|m| m.id == view.own && m.place != SilkPlace::Gate)
        {
            label(&camera, DEFENDER, 64., "E   Approach gate", super::GOLD);
        }
        for (i, m) in run.members.iter().take(4).enumerate() {
            let p = self.actors[i].p;
            if m.id == view.own {
                let text = if m.hp > 0 { "You" } else { "Down" };
                if run.phase == SilkPhase::Seals && m.place != SilkPlace::Entrance {
                    label(&camera, Point::new(p.x, p.z + 25.), 2., text, ACTIVE);
                    continue;
                }
                label(&camera, p, 44., text, ACTIVE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn station_slots_are_distinct_and_in_the_fighting_floor() {
        for place in [
            SilkPlace::Entrance,
            SilkPlace::Gate,
            SilkPlace::LeftSeal,
            SilkPlace::RightSeal,
        ] {
            for size in 1..=4 {
                for i in 0..size {
                    let p = station(place, i, size);
                    assert!(p.x >= 302. && p.x <= 538. && p.z >= 334. && p.z <= 458.);
                    assert!(p.distance(DEFENDER) > 25.);
                    for j in 0..i {
                        assert!(p.distance(station(place, j, size)) > 16.);
                    }
                }
            }
        }
    }
    #[test]
    fn scenery_batch_budget_and_clear_station_lane() {
        for low in [true, false] {
            let mut room = Stonework {
                stone: Builder::new(),
                brick: Builder::new(),
                timber: Builder::new(),
                detail: Builder::new(),
            };
            floor(&mut room, low);
            back(&mut room, low);
            let mut gates = Builder::new();
            let mut metal = Builder::new();
            screen(&mut gates, &mut metal);
            weights(&mut metal);
            for (i, at) in SEALS.iter().enumerate() {
                plate(&mut metal, *at, i == 1, true, low);
            }
            let mut n = 0;
            for m in room
                .meshes()
                .into_iter()
                .chain(gates.finish())
                .chain(metal.finish())
            {
                assert!(m.indices.len() < 3800);
                n += m.indices.len() / 3;
                for v in m.vertices {
                    let p = v.position;
                    assert!(p.is_finite() && v.normal.is_finite() && v.uv.is_finite());
                    if (289. ..551.).contains(&p.x) && (326. ..486.).contains(&p.z) {
                        assert!(p.y < 0.9 || p.y > 57., "solid in fighting lane: {p:?}");
                    }
                }
            }
            eprintln!("Silk Gate low={low}: {n} static triangles");
            assert!(n < if low { 6400 } else { 9400 });
        }
    }
}
