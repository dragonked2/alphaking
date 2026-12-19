//! Yue, the Reedbank potter. Host time and position drive all four phases;
//! hands and the clay share one world-space contact through both transfers.
use lantern_vale::{
    works::{self, PotterPhase, WorksView},
    world::{Point, TICK},
};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};
const ASSET: &[u8] = include_bytes!("../../../assets/potter.vpt");
type Pivots = [Vec3; 18];
type Palette = [Mat4; 16];
const FLOOR: f32 = 0.9;
const TRAY: Vec3 = vec3(536., 19.4, 896.);
const WHEEL: Vec3 = vec3(472., 20.5, 912.);
struct Bytes<'a>(&'a [u8]);
impl Bytes<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (a, b) = self.0.split_at(N);
        self.0 = b;
        a.try_into().unwrap()
    }
    fn word(&mut self) -> u16 {
        u16::from_le_bytes(self.take())
    }
    fn point(&mut self) -> Vec3 {
        Vec3::from_array(std::array::from_fn(|_| {
            i16::from_le_bytes(self.take()) as f32 / 256.
        }))
    }
}

#[derive(Clone, Copy)]
struct Bind {
    point: Vec3,
    normal: Vec3,
    uv: Vec2,
    a: u8,
    b: u8,
    weight: f32,
    material: u8,
}
impl Bind {
    fn read(bytes: &mut Bytes<'_>) -> Self {
        let point = bytes.point();
        let normal =
            Vec3::from_array(bytes.take::<3>().map(|x| x as f32 / 127. - 1.)).normalize_or_zero();
        let uv = vec2(bytes.word() as f32, bytes.word() as f32) / 65535.;
        let [joints, weight, tag] = bytes.take();
        Self {
            point,
            normal,
            uv,
            a: joints / 16,
            b: joints % 16,
            weight: weight as f32 / 255.,
            material: tag & 15,
        }
    }
    fn deform(&self, transforms: &Palette) -> (Vec3, Vec3) {
        let a = transforms[self.a as usize];
        let p = a.transform_point3(self.point);
        let n = a.transform_vector3(self.normal);
        if self.weight == 0. {
            return (p, n);
        }
        let b = transforms[self.b as usize];
        (
            p.lerp(b.transform_point3(self.point), self.weight),
            n.lerp(b.transform_vector3(self.normal), self.weight),
        )
    }
}

struct Batch {
    bind: Vec<Bind>,
    mesh: Mesh,
}
struct Actor {
    pivots: Pivots,
    batches: Vec<Batch>,
}
impl Actor {
    fn read(bytes: &mut Bytes<'_>, low: bool) -> Self {
        let pivots = std::array::from_fn(|_| bytes.point());
        let bind = (0..bytes.word())
            .map(|_| Bind::read(bytes))
            .collect::<Vec<_>>();
        let mut batches = Vec::new();
        for tier in [false, true] {
            let count = bytes.word() as usize;
            if tier != low {
                bytes.0 = &bytes.0[count * 2..];
                continue;
            }
            let idx = (0..count)
                .map(|_| bytes.word() as usize)
                .collect::<Vec<_>>();
            let mut remap = vec![u16::MAX; bind.len()];
            let mut start = 0;
            while start < idx.len() {
                remap.fill(u16::MAX);
                let mut local = Vec::new();
                let mut vertices = Vec::new();
                let mut indices = Vec::new();
                while start < idx.len() && indices.len() < 3600 {
                    let i = idx[start];
                    start += 1;
                    if remap[i] == u16::MAX {
                        let v = bind[i];
                        remap[i] = local.len() as u16;
                        local.push(v);
                        vertices.push(Vertex {
                            position: v.point,
                            uv: v.uv,
                            color: [255; 4],
                            normal: v.normal.extend(if v.material == 0 { -14. } else { 0. }),
                        });
                    }
                    indices.push(remap[i]);
                }
                batches.push(Batch {
                    bind: local,
                    mesh: Mesh {
                        vertices,
                        indices,
                        texture: None,
                    },
                });
            }
        }
        Self { pivots, batches }
    }
}

impl Actor {
    fn decode(low: bool) -> Self {
        let mut bytes = Bytes(ASSET);
        assert_eq!(&bytes.take::<4>(), b"VPT1");
        let actor = Self::read(&mut bytes, low);
        assert!(bytes.0.is_empty());
        actor
    }
}
fn texture(image: Image, low: bool) -> Texture2D {
    let tx = if low {
        let w = image.width as usize;
        let h = image.height as usize;
        let mut small = Vec::with_capacity(w * h);
        for y in (0..h).step_by(2) {
            for x in (0..w).step_by(2) {
                let i = (y * w + x) * 4;
                for c in 0..4 {
                    small.push(
                        ((image.bytes[i + c] as u16
                            + image.bytes[i + 4 + c] as u16
                            + image.bytes[i + w * 4 + c] as u16
                            + image.bytes[i + w * 4 + 4 + c] as u16)
                            / 4) as u8,
                    );
                }
            }
        }
        Texture2D::from_rgba8((w / 2) as u16, (h / 2) as u16, &small)
    } else {
        Texture2D::from_image(&image)
    };
    super::mipmap(&tx, false);
    tx
}

pub struct Potter {
    actor: Actor,
    storage: Mesh,
    clay: Mesh,
    low: bool,
}
impl Potter {
    pub fn new(low: bool) -> Self {
        let mut actor = Actor::decode(low);
        let mut image = Image::from_file_with_format(
            include_bytes!("../../../assets/potter.jpg"),
            Some(ImageFormat::Jpeg),
        )
        .unwrap();
        let mask = Image::from_file_with_format(
            include_bytes!("../../../assets/potter-mask.png"),
            Some(ImageFormat::Png),
        )
        .unwrap();
        assert_eq!(mask.bytes.len(), image.bytes.len());
        for (p, m) in image
            .bytes
            .chunks_exact_mut(4)
            .zip(mask.bytes.chunks_exact(4))
        {
            p[3] = m[0];
        }

        let atlas = texture(image, low);
        let palette = [
            0xffecd7, 0xeee5d8, 0x978474, 0x514135, 0x99897f, 0x90b0b1, 0x323646, 0xe9d6a1,
            0x2e546a, 0xe6bd70, 0xd39a53, 0x57af91, 0xe3d2a1, 0x754934, 0xffffff,
        ]
        .map(|v: u32| [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255]);
        for b in &mut actor.batches {
            b.mesh.texture = Some(atlas.clone());
            for (bind, v) in b.bind.iter().zip(&mut b.mesh.vertices) {
                v.color = palette[bind.material as usize];
            }
        }
        Self {
            actor,
            storage: fixtures(low),
            clay: blank(),
            low,
        }
    }
    pub fn draw(&mut self, works: &WorksView, tracker: Point) {
        if tracker.distance(works::BENCH) > if self.low { 285. } else { 420. } {
            return;
        }
        let frame = Frame::sample(works);
        let transforms = frame.pose(&self.actor.pivots);
        for b in &mut self.actor.batches {
            for (bind, v) in b.bind.iter().zip(&mut b.mesh.vertices) {
                let (p, n) = bind.deform(&transforms);
                v.position = p;
                v.normal = n.extend(v.normal.w);
            }
            draw_mesh(&b.mesh);
        }
        draw_mesh(&self.storage);
        frame.props(&mut self.clay, self.low);
        draw_mesh(&self.clay);
    }
}

fn ease(a: f32, b: f32, x: f32) -> f32 {
    let u = ((x - a) / (b - a)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}
fn pivot(p: Vec3, q: Quat, at: Vec3) -> Mat4 {
    Mat4::from_rotation_translation(q, at - q * p)
}

// A two-link solve. Clamp targets to reach; elbows and knees each have
// their own pole direction so neither flips through a straight extension.
fn bend(
    pose: &mut Palette,
    p: &Pivots,
    first: usize,
    end: usize,
    start: Vec3,
    goal: Vec3,
    pole: Vec3,
) -> Vec3 {
    let a = p[first + 1] - p[first];
    let b = p[end] - p[first + 1];
    let dir = (goal - start).normalize();
    let reach = (goal - start).length().clamp(
        (a.length() - b.length()).abs() + 0.01,
        a.length() + b.length() - 0.001,
    );
    let along = (a.length_squared() - b.length_squared() + reach * reach) / (2. * reach);
    let side = (pole - dir * dir.dot(pole)).normalize_or_zero();
    let mid = start + dir * along + side * (a.length_squared() - along * along).max(0.).sqrt();
    let contact = start + dir * reach;
    pose[first] = pivot(
        p[first],
        Quat::from_rotation_arc(a.normalize(), (mid - start).normalize()),
        start,
    );
    pose[first + 1] = pivot(
        p[first + 1],
        Quat::from_rotation_arc(b.normalize(), (contact - mid).normalize()),
        mid,
    );
    contact
}

struct Frame {
    root: Mat4,
    time: f32,
    stride: f32,
    walking: f32,
    working: f32,
    carry: f32,
    check: f32,
    rest: f32,
    wipe: f32,
    pot: Vec3,
    shape: f32,
}
impl Frame {
    fn sample(view: &WorksView) -> Self {
        let t = f32::from(view.cycle_tick % works::CYCLE_TICKS) * TICK;
        let path = works::POTTER_BENCH.distance(works::POTTER_TURN)
            + works::POTTER_TURN.distance(works::KILN);
        let walk = matches!(
            view.potter_phase(),
            PotterPhase::ToKiln | PotterPhase::Returning
        );
        let travel = if walk {
            1. - f32::from(view.phase_ticks_left()) / 100.
        } else {
            0.
        };
        let stride = travel * path / 24.8;
        let walking = ease(0., 0.08, travel) * ease(1., 0.92, travel);
        let working = ease(0.42, 1.65, t) * ease(23.5, 21.8, t);
        let carry = ease(21.8, 23.5, t) * ease(32.85, 32.0, t);
        let check = ease(32.85, 34.6, t)
            * ease(53., 50., t)
            * (1. - 0.86 * ease(38., 40., t) * ease(44., 42., t));
        let rest = ease(50., 53., t) * ease(65., 63., t);
        let wipe = ease(53., 54.3, t) * ease(56.8, 55.5, t);
        // Begin turning *after* the pot clears the wheel, then keep the
        // vessel level while rounding the corner in the workshop aisle.
        let yaw = 1.76 * ease(23.6, 25.1, t) - 0.387 * ease(26.7, 27.6, t)
            + 1.447 * ease(29.8, 31., t)
            + 0.73 * ease(32.6, 34.6, t)
            + 0.96 * ease(63.9, 65.1, t)
            + 0.39 * ease(67.4, 68.3, t)
            + (TAU - 4.9) * ease(69.8, 70.75, if t < 2. { t + 70. } else { t })
            - if t < 2. { TAU - 4.9 } else { 0. };
        let at = super::pos(view.potter_at(), FLOOR);
        let root = Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), at);
        let held = root.transform_point3(vec3(
            0.,
            22.5 + walking * 0.23 * (2. * TAU * stride).cos(),
            7.5,
        ));
        let pot = WHEEL
            .lerp(held, ease(21.8, 23.5, t))
            .lerp(TRAY, ease(30.3, 32., t));
        let shape = ease(0., 20., t);
        Self {
            root,
            time: t,
            stride,
            walking,
            working,
            carry,
            check,
            rest,
            wipe,
            pot,
            shape,
        }
    }
    fn pose(&self, p: &Pivots) -> Palette {
        let mut pose = [Mat4::IDENTITY; 16];
        let Self {
            root,
            time: t,
            stride,
            walking: walk,
            working: work,
            carry,
            check,
            rest,
            wipe,
            pot,
            shape,
        } = *self;
        let phase = stride * TAU;
        let breathe = (t * 1.85).sin();
        let turn = (t * 0.87).sin();
        let shift = vec3(
            0.42 * walk * phase.sin() - 0.56 * rest + 0.25 * turn * work,
            -0.21 - 1.34 * work - 0.52 * check + 0.09 * breathe
                - walk * (0.84 + 0.28 * (phase * 2.).cos()),
            -0.58 * work,
        );
        let place = ease(30.3, 32., t) * ease(33.3, 32., t);
        let lean =
            0.045 + work * (0.29 + 0.037 * breathe) + 0.125 * check + 0.048 * carry + 0.19 * place;
        pose[0] = Mat4::from_translation(shift);
        pose[1] = pivot(
            p[1],
            Quat::from_rotation_y(0.062 * walk * phase.cos() + 0.07 * check * turn)
                * Quat::from_rotation_x(lean),
            p[1] + shift,
        );
        pose[2] = pivot(
            p[2],
            Quat::from_rotation_y(0.07 * turn - 0.22 * rest + 0.12 * check * breathe)
                * Quat::from_rotation_x(
                    0.08 + work * 0.58 + 0.22 * carry + 0.17 * check + 0.06 * breathe - 0.15 * wipe,
                ),
            pose[1].transform_point3(p[2]),
        );
        let belt = vec3(0., 22.5, 0.73);
        pose[15] = pivot(
            belt,
            Quat::from_rotation_x(-0.12 * work - 0.24 * walk * phase.cos().abs()),
            pose[1].transform_point3(belt),
        );
        let vessel = root.inverse().transform_point3(pot);
        for (j, s) in [1., -1.].into_iter().enumerate() {
            let hip = 9 + j * 3;
            let ankle = hip + 2;
            let u = (stride + 0.5 * j as f32).fract();
            let swing = ((u - 0.5) * 2.).max(0.);
            let lift = walk * (swing * PI).sin();
            let travel = if u < 0.5 {
                0.25 - u
            } else {
                0.5 * ease(0., 1., swing) - 0.25
            };
            let goal = p[ankle]
                + vec3(
                    0.31 * s,
                    2.16 * lift,
                    24.8 * walk * travel + 0.79 * s * (1. - walk),
                );
            let foot = bend(
                &mut pose,
                p,
                hip,
                ankle,
                p[hip] + shift,
                goal,
                vec3(0.11 * s, 0., 1.),
            );
            pose[ankle] = pivot(
                p[ankle],
                Quat::from_rotation_x(lift * 0.23 * (swing * PI).cos()),
                foot,
            );

            let shoulder = 3 + j * 2;
            let wrist = 7 + j;
            let arm = pose[1].transform_point3(p[shoulder]);
            let swing = -s * (phase + 0.21).cos() * walk;
            let relaxed = vec3(6.3 * s, 20.48 + 0.28 * breathe, 2.92 + 3.2 * swing);
            let sweep = 0.5 + 0.5 * (t * 2.19 + s * 0.31).sin();
            let forming = vessel
                + vec3(
                    s * (3.34 - 0.50 * shape * sweep),
                    1.32 + shape * (0.54 + 2.46 * sweep),
                    -1.41,
                );
            let holding = vessel + vec3(s * 3.1, 1.98, -1.5);
            let inspect = if j == 0 {
                vec3(3.31, 26.3 + 0.51 * breathe, 8.46 + turn)
            } else {
                vec3(-4.5, 23.14, 5.)
            };
            let resting = if j == 0 {
                vec3(5.02, 23.01, 1.59)
            } else {
                vec3(-5.58, 20.7, 3.1)
            };
            let mut target = relaxed.lerp(inspect, check).lerp(resting, rest);
            if j == 1 {
                target = target.lerp(vec3(-0.69 + turn * 1.7, 35.18, 5.31), wipe);
            }
            // Work to carry is a single blend, not a release and re-grab.
            target = target * (1. - work - carry) + forming * work + holding * carry;
            let hand = bend(
                &mut pose,
                p,
                shoulder,
                wrist,
                arm,
                target,
                vec3(s * 0.66, -0.96, -0.43),
            );
            let natural = (p[15 + j] - p[wrist]).normalize();
            let mut fingers = natural
                .lerp(vec3(-0.38 * s, -0.29, 0.82), work + carry)
                .lerp(vec3(-0.37 * s, -0.44, 0.8), check);
            if j == 1 {
                fingers = fingers.lerp(vec3(0.96, -0.08, -0.03), wipe);
            }
            pose[wrist] = pivot(
                p[wrist],
                Quat::from_rotation_arc(natural, fingers.normalize()),
                hand,
            );
        }
        pose.map(|m| root * m)
    }
}

fn blank() -> Mesh {
    Mesh {
        texture: None,
        vertices: Vec::with_capacity(660),
        indices: Vec::with_capacity(3400),
    }
}
const WOOD: u32 = 0x775039;
const OAK: u32 = 0xa8784c;
const IRON: u32 = 0x393636;
const SLIP: u32 = 0xc57850;
const CREAM: u32 = 0xebc891;

// Each pair of rows is (height, radius). Differentiate the profile for
// normals, including the inside of the jug; no double-sided flat discs.
fn turn(mesh: &mut Mesh, p: Vec3, yaw: f32, n: usize, rows: &[(f32, f32, u32)]) {
    let start = mesh.vertices.len() as u16;
    for (row, &(h, r, col)) in rows.iter().enumerate() {
        let a = rows[row.saturating_sub(1)];
        let b = rows[(row + 1).min(rows.len() - 1)];
        for i in 0..n {
            let angle = yaw + TAU * i as f32 / n as f32;
            let (x, z) = angle.sin_cos();
            let light = 0.948 + 0.052 * (3. * angle - 3. * yaw + 1.).sin();
            let c = |shift: u32| (((col >> shift) & 255) as f32 * light) as u8;
            mesh.vertices.push(Vertex {
                position: p + vec3(r * x, h, r * z),
                normal: vec3(x * (b.0 - a.0), a.1 - b.1, z * (b.0 - a.0))
                    .normalize_or_zero()
                    .extend(0.),
                uv: Vec2::ZERO,
                color: [c(16), c(8), c(0), 255],
            });
            if row > 0 {
                let base = start + ((row - 1) * n) as u16;
                let (l, r) = (base + i as u16, base + ((i + 1) % n) as u16);
                let d = n as u16;
                mesh.indices
                    .extend_from_slice(&[l, r, l + d, l + d, r, r + d]);
            }
        }
    }
}
fn fixtures(low: bool) -> Mesh {
    let mut m = blank();
    let n = if low { 8 } else { 12 };
    turn(
        &mut m,
        WHEEL,
        0.,
        n,
        &[
            (-19.6, 4.28, WOOD),
            (-18.5, 4.28, OAK),
            (-17.8, 2.2, WOOD),
            (-7., 1.85, WOOD),
            (-6.6, 4.52, WOOD),
            (-5.8, 5.15, OAK),
            (-5.6, 5.22, IRON),
            (-3.51, 5.22, WOOD),
            (-3.5, 0., WOOD),
        ],
    );
    turn(
        &mut m,
        TRAY,
        0.15,
        if low { 8 } else { 12 },
        &[
            (-18.5, 3.81, WOOD),
            (-17., 3.75, OAK),
            (-16.7, 2.32, WOOD),
            (-8.7, 2.35, WOOD),
            (-8.3, 4.36, IRON),
            (-7.2, 4.46, IRON),
            (-6.8, 4.21, SLIP),
            (-1.35, 4.21, SLIP),
            (-1.1, 4.37, IRON),
            (0., 4.38, IRON),
            (0., 3.4, OAK),
            (-0.9, 3.4, WOOD),
            (-7., 3.35, IRON),
            (-7., 0., IRON),
        ],
    );
    for (x, z, s, glaze) in [
        (499., 908.9, 1., 0x649b91),
        (504., 909.58, 0.82, 0x446a7c),
        (500.8, 913.24, 0.69, 0xb97e5a),
    ] {
        let at = vec3(x, 19., z);
        turn(
            &mut m,
            at,
            0.,
            n,
            &[
                (0., 1.4 * s, WOOD),
                (0.7 * s, 1.6 * s, glaze),
                (3.2 * s, 2.33 * s, glaze),
                (4.04 * s, 2.19 * s, CREAM),
                (4.21 * s, 2.12 * s, glaze),
                (5.26 * s, 1.18 * s, glaze),
                (6.3 * s, 1.36 * s, CREAM),
                (6.34 * s, 1.05 * s, glaze),
                (5.1 * s, 0.81 * s, IRON),
                (4.45 * s, 0., IRON),
            ],
        );
    }
    contact(&mut m, WHEEL - Vec3::Y * 19.31, 7.23, 7.23, n);
    contact(&mut m, TRAY - Vec3::Y * 18.21, 6.79, 6.79, n);
    m
}
fn contact(m: &mut Mesh, at: Vec3, x: f32, z: f32, n: usize) {
    let base = m.vertices.len() as u16;
    for i in 0..=n {
        let (s, c) = (TAU * i as f32 / n as f32).sin_cos();
        let center = i == n;
        m.vertices.push(Vertex {
            position: if center {
                at
            } else {
                at + vec3(s * x, 0., c * z)
            },
            normal: Vec3::Y.extend(0.),
            uv: Vec2::ZERO,
            color: [16, 14, 22, if center { 118 } else { 0 }],
        });
        if !center {
            m.indices.extend_from_slice(&[
                base + i as u16,
                base + ((i + 1) % n) as u16,
                base + n as u16,
            ]);
        }
    }
}
impl Frame {
    fn props(&self, m: &mut Mesh, low: bool) {
        m.vertices.clear();
        m.indices.clear();
        let t = self.time;
        let n = if low { 10 } else { 20 };
        let spin = 5.8 * t.min(20.)
            + 5.8 * (t - 20.).clamp(0., 2.) * (1. - (t - 20.).clamp(0., 2.) * 0.25);
        turn(
            m,
            WHEEL,
            spin,
            n,
            &[
                (-4.9, 0.92, IRON),
                (-2.1, 0.93, IRON),
                (-1.8, 4.52, WOOD),
                (-1.38, 4.85, OAK),
                (-0.72, 4.92, IRON),
                (-0.54, 4.92, OAK),
                (-0.07, 4.75, SLIP),
                (0., 2.98, CREAM),
                (0., 0., SLIP),
            ],
        );
        turn(
            m,
            WHEEL,
            spin,
            n,
            &[
                (-17.6, 0.89, WOOD),
                (-17.6, 5.55, WOOD),
                (-16.6, 5.72, IRON),
                (-15.56, 5.71, WOOD),
                (-15.4, 0., OAK),
            ],
        );
        for i in 0..3 {
            let a = spin + TAU * i as f32 / 3.;
            let peg = WHEEL + vec3(3.98 * a.sin(), -15.58, 3.98 * a.cos());
            turn(
                m,
                peg,
                a,
                5,
                &[(0., 0.56, WOOD), (0.62, 0.59, IRON), (0.82, 0., OAK)],
            );
        }
        let floor = self.root.transform_point3(Vec3::ZERO) + vec3(0., 0.29, 0.);
        contact(m, floor, 8.4, 5.84, n);
        let q = self.shape;
        let h = 2.5 + 3.8 * q;
        let r = 2.43 - 1.04 * q;
        // The sagger platform seats the jug, then lowers it into the
        // firing cup. It rises empty once the new batch starts.
        let fade = ease(50., 46., t);
        let descend = (1. - fade) * ease(62., 58., t);
        turn(
            m,
            TRAY - Vec3::Y * descend * 6.68,
            0.,
            if low { 8 } else { 12 },
            &[(-0.35, 3.11, IRON), (0., 3.11, OAK), (0., 0., WOOD)],
        );
        if fade > 0. {
            turn(
                m,
                self.pot - (1. - fade) * Vec3::Y * 6.68,
                spin,
                n,
                &[
                    (0., 1.67, WOOD),
                    (0.39, 1.92, SLIP),
                    (0.36 * h, 2.54, SLIP),
                    (0.54 * h, 2.73, SLIP),
                    (0.69 * h, 2.58, SLIP),
                    (0.88 * h, r * 0.9, SLIP),
                    (0.95 * h, r, 0xde9367),
                    (h, r * 1.02, 0xf5ba8c),
                    (h + 0.04, r - 0.26, SLIP),
                    (0.64 * h, r - 0.43, 0x7a402b),
                    (0.31 * h, 0., 0x502a22),
                ],
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_tiers_keep_weighted_costume_and_bounded_batches() {
        for (low, body, cap) in [(true, 3993, 5500), (false, 9145, 11600)] {
            let actor = Actor::decode(low);
            let triangles: usize = actor.batches.iter().map(|b| b.mesh.indices.len() / 3).sum();
            assert_eq!(triangles, body);
            let decor = fixtures(low);
            let mut props = blank();
            Frame::sample(&WorksView::default()).props(&mut props, low);
            let total = triangles + (decor.indices.len() + props.indices.len()) / 3;
            eprintln!("low={low}: Yue {triangles}, total {total}");
            assert!(total <= cap);
            for mesh in actor
                .batches
                .iter()
                .map(|b| &b.mesh)
                .chain([&decor, &props])
            {
                assert!(mesh.indices.len() <= 3600);
                assert!(
                    mesh.indices
                        .iter()
                        .all(|i| (*i as usize) < mesh.vertices.len())
                );
                assert!(
                    mesh.vertices
                        .iter()
                        .all(|v| v.position.is_finite() && v.normal.is_finite())
                );
            }
        }
    }
    #[test]
    fn every_schedule_tick_has_a_stable_pose_and_two_handed_transfer() {
        let p = Actor::decode(true).pivots;
        let mut prev = None;
        for cycle_tick in 0..=works::CYCLE_TICKS {
            let view = WorksView {
                cycle_tick: cycle_tick % works::CYCLE_TICKS,
                ..Default::default()
            };
            let frame = Frame::sample(&view);
            let pose = frame.pose(&p);
            assert!(pose.iter().all(|m| m.is_finite()));
            let origin = frame.root.transform_point3(Vec3::ZERO);
            assert_eq!(origin, super::super::pos(view.potter_at(), FLOOR));
            let head = pose[2].transform_point3(p[2]);
            if let Some(last) = prev {
                assert!(head.distance(last) < 2.0, "teleport on tick {cycle_tick}");
            }
            prev = Some(head);
            if (470..=640).contains(&cycle_tick) {
                for (wrist, s) in [(7, 1.), (8, -1.)] {
                    let goal = frame.pot + frame.root.transform_vector3(vec3(s * 3.1, 1.98, -1.5));
                    let err = pose[wrist].transform_point3(p[wrist]).distance(goal);
                    assert!(err < 0.16, "hand {wrist} misses by {err} at {cycle_tick}");
                }
            }
            for ankle in [11, 14] {
                let y = pose[ankle].transform_point3(p[ankle]).y;
                let lift = y - (FLOOR + p[ankle].y);
                assert!((-0.01..2.2).contains(&lift));
                if frame.walking == 0. {
                    assert!(lift.abs() < 0.02);
                }
            }
        }
    }
}
