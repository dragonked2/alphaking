//! Trade-specific poses for the settlement. Small meshes share a single atlas
//! and a seven-joint torso rig. Porters add six leg joints and a planted gait.
#[path = "resident.rs"]
mod resident;
use super::{Kind, Pose};
use lantern_vale::world::Effect;
use macroquad::prelude::*;

const ASSET: &[u8] = include_bytes!("../../../assets/villagers.vnp");
const LIN: usize = 0;
const WEN: usize = 1;
const PORTER: usize = 2;
const MEI: usize = 3;
const HIPS: usize = 0;
const SPINE: usize = 1;
const HEAD: usize = 2;
const LEFT_ARM: usize = 3;
const LEFT_ELBOW: usize = 4;
const RIGHT_ARM: usize = 5;
const RIGHT_ELBOW: usize = 6;
const LOAD: usize = 7;
const PALM: usize = 8;
type Pivots = [Vec3; 16];
type Palette = [Mat4; 14];

#[derive(Clone, Copy)]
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
    layer: u8,
}
impl Bind {
    fn read(bytes: &mut Bytes<'_>) -> Self {
        let mut point = bytes.point();
        let normal =
            Vec3::from_array(bytes.take::<3>().map(|x| x as f32 / 127. - 1.)).normalize_or_zero();
        let uv = vec2(bytes.word() as f32, bytes.word() as f32) / 65535.;
        let [joints, weight, tag] = bytes.take();
        // Seat the official's cap down over the hairline and behind
        // the brow. Both rings and the trim are in the head layer.
        if tag >> 4 == 3 && joints / 16 == HEAD as u8 {
            point.y -= 0.72;
            point.z -= 0.34;
            point.x *= 1.065;
        }
        Self {
            point,
            normal,
            uv,
            a: joints / 16,
            b: joints % 16,
            weight: weight as f32 / 255.,
            material: tag & 15,
            layer: tag >> 4,
        }
    }
    fn adult_shape(mut self, head: Vec3, role: usize) -> Self {
        // Rest-sculpt the oversized items around their original head pivot.
        // Move the normals with their inverse scaling; different silhouettes
        // still attach to the same head hinge and never move hands or feet.
        if usize::from(self.a) == HEAD {
            let hat = role == PORTER && self.layer == 1;
            let scale = if hat {
                vec3(0.87, 0.84, 0.90)
            } else if role == LIN {
                vec3(0.93, 0.97, 0.97)
            } else {
                vec3(0.92, 0.97, 0.96)
            };
            self.point = head + (self.point - head) * scale;
            self.normal = (self.normal / scale).normalize_or_zero();
        }
        self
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
    layer: u8,
}
struct Actor {
    pivots: Pivots,
    batches: Vec<Batch>,
}
impl Actor {
    fn read(bytes: &mut Bytes<'_>, low: bool, role: usize) -> Self {
        let pivots = std::array::from_fn(|_| bytes.point());
        let bind = (0..bytes.word())
            .map(|_| Bind::read(bytes).adult_shape(pivots[HEAD], role))
            .collect::<Vec<_>>();
        let mut batches = Vec::new();
        for tier in [false, true] {
            let count = bytes.word() as usize;
            if tier != low {
                bytes.0 = &bytes.0[count * 2..];
                continue;
            }
            let mut idx = Vec::with_capacity(count);
            for _ in 0..count / 3 {
                let tri: [usize; 3] = std::array::from_fn(|_| bytes.word() as usize);
                // The stationary women wear opaque, floor-length skirts.
                // Spend the covered lower-leg budget on visible layers.
                let covered = matches!(role, WEN | MEI)
                    && tri.iter().all(|&i| {
                        let b = bind[i];
                        b.a as usize == HIPS && b.material == 0 && b.point.y < 20.
                    });
                let replaced = if role == MEI {
                    // Only the shared rig and the original hand-pinned
                    // parcel are imported. No second hat/hair or jewelry.
                    tri.iter().any(|&i| {
                        let b = &bind[i];
                        (b.layer != 0 && b.layer != 2)
                            || (b.a as usize == HEAD && b.material >= 4)
                            || (b.a as usize == SPINE && matches!(b.material, 6 | 10))
                    })
                } else {
                    role == WEN && tri.iter().any(|&i| bind[i].layer == 2)
                };
                if !covered && !replaced
                    && (role != LIN || tri.iter().all(|&i| resident::keep(&bind[i]))) {
                    idx.extend(tri);
                }
            }
            let mut remap = vec![u16::MAX; bind.len()];
            let mut start = 0;
            while start < idx.len() {
                let layer = bind[idx[start]].layer;
                remap.fill(u16::MAX);
                let mut local = Vec::new();
                let mut vertices = Vec::new();
                let mut indices = Vec::new();
                // A whole group is skipped for a hidden prop, rather than
                // skinning invisible vertices. Stay under Macroquad's limit.
                while start < idx.len() && indices.len() < 3600 && bind[idx[start]].layer == layer {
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
                            normal: v.normal.extend(match v.material {
                                0 => -14.,
                                2 | 4 | 5 => -33.,
                                3 => -32.,
                                6 => -27.,
                                7..=11 => -31.,
                                _ => 0.,
                            }),
                        });
                    }
                    indices.push(remap[i]);
                }
                batches.push(Batch {
                    bind: local,
                    layer,
                    mesh: Mesh {
                        vertices,
                        indices,
                        texture: None,
                    },
                });
            }
        }
        let mut actor = Self { pivots, batches };
        resident::dress(&mut actor, role, low);
        actor
    }
}

pub(super) struct Village([Actor; 4]);
impl Village {
    fn decode(low: bool) -> Self {
        let mut stream = Bytes(ASSET);
        assert_eq!(&stream.take::<4>(), b"VNP1");
        let lin = Actor::read(&mut stream, low, LIN);
        let mut mei_stream = stream;
        let wen = Actor::read(&mut stream, low, WEN);
        let porter = Actor::read(&mut stream, low, PORTER);
        let mei = Actor::read(&mut mei_stream, low, MEI);
        assert!(stream.0.is_empty());
        Self([lin, wen, porter, mei])
    }
    pub(super) fn load(low: bool) -> Self {
        let mut village = Self::decode(low);
        let mut image = Image::from_file_with_format(
            include_bytes!("../../../assets/villagers.jpg"),
            Some(ImageFormat::Jpeg),
        )
        .unwrap();
        let mask = Image::from_file_with_format(
            include_bytes!("../../../assets/villagers-mask.png"),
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
        resident::tone(&mut image);
        let atlas = super::courier::texture(image, low);
        for actor in &mut village.0 {
            for b in &mut actor.batches {
                b.mesh.texture = Some(atlas.clone());
            }
        }
        village
    }
    pub(super) fn draw(&mut self, kind: Kind, pose: &Pose, time: f32) {
        let (model, layer) = appearance(&kind);
        let actor = &mut self.0[model];
        let moving = matches!(kind, Kind::Worker) && pose.locomotion.is_some();
        let zone = if moving { 0 } else { pose.at.x as i32 };
        let t = if moving {
            time
        } else {
            time + pose.at.x * 0.037 + pose.at.z * 0.013
        };
        let mut transforms = if matches!(kind, Kind::Elder) {
            resident::greet(&actor.pivots, t, pose.effect, pose.action_subtick)
        } else {
            let exchange = if matches!(kind, Kind::VaultTender) {
                pose.effect
                    .filter(|(fx, _)| *fx == Effect::Exchange)
                    .map_or(0., |(_, ticks)| {
                        let phase = (26. - ticks as f32 + pose.action_subtick) / 26.;
                        (phase.clamp(0., 1.) * std::f32::consts::PI).sin().powf(1.7)
                    })
            } else {
                0.
            };
            responsive_gestures(&kind, &actor.pivots, t, exchange)
        };
        if moving {
            let gait = pose.locomotion.unwrap_or_default();
            walk(
                &mut transforms,
                &actor.pivots,
                gait.cycle,
                pose.scale,
                (gait.blend * 1.8).clamp(0., 1.),
            );
        }
        let dyes = colours(&kind, zone);
        let roll = if model == LIN {
            resident::spread(&transforms)
        } else {
            0.
        };
        for batch in &mut actor.batches {
            if batch.layer != 0 && batch.layer != layer {
                continue;
            }
            for (b, v) in batch.bind.iter().zip(&mut batch.mesh.vertices) {
                let (p, n) = b.deform(&transforms);
                v.position = p;
                if model == LIN && b.a as usize == LOAD && b.b != b.a {
                    v.uv = resident::chart_uv(b, roll);
                }
                v.normal = n.extend(v.normal.w);
                if let Some(&dye) = dyes.get(b.material as usize) {
                    v.color = dye;
                }
            }
            draw_mesh(&batch.mesh);
        }
        if matches!(kind, Kind::Clerk) {
            clerk_ribbon(transforms[SPINE], t, |a, b, c, tint| {
                super::draw_triangle_3d(a, b, c, tint)
            });
        }
    }
}

// The public office knot identifies the clerk, not a company or player.
// Bind the bronze loop to the sash and let only the split tails lag.
fn clerk_ribbon(spine: Mat4, t: f32, mut emit: impl FnMut(Vec3, Vec3, Vec3, Color)) {
    let brass = Color::new(0.47, 0.35, 0.23, 1.);
    let edge = Color::new(0.68, 0.55, 0.38, 1.);
    let ink = Color::new(0.09, 0.15, 0.21, 1.);
    let silk = Color::new(0.47, 0.165, 0.11, 1.);
    let sway = (t * 1.92).sin() * 0.32;
    let pt = |x: f32, y: f32, z: f32| spine.transform_point3(vec3(1.81 + x, 23.47 + y, 4.47 + z));
    let mut panel = |a, b, c, d, col| {
        emit(a, b, c, col);
        emit(a, c, d, col)
    };
    for s in [-1., 1.] {
        let offset = if s > 0. { 0.62 } else { 0. };
        let a = pt(0., 0., 0.);
        let b = pt(s * 1.07, 0., 0.);
        let c = pt(s * 1.45 + sway, -4.62 + offset, 0.61);
        let d = pt(s * 0.29 + sway, -4.96 + offset, 0.74);
        let tip = pt(s * 1.56 + sway, -5.97 + offset, 1.1);
        let inner = pt(s * 0.39 + sway, -6.31 + offset, 1.13);
        panel(a, b, c, d, silk);
        panel(c, d, inner, tip, ink);
        panel(
            c,
            d,
            d + Vec3::Y * 0.27 + Vec3::Z * 0.04,
            c + Vec3::Y * 0.27 + Vec3::Z * 0.04,
            edge,
        );
    }
    for (size, depth, col) in [
        (1.54, 0.21, ink),
        (1.23, 0.29, brass),
        (0.79, 0.34, ink),
        (0.36, 0.4, edge),
    ] {
        panel(
            pt(-size, 0., depth),
            pt(0., size, depth),
            pt(size, 0., depth),
            pt(0., -size, depth),
            col,
        );
    }
    let left = pt(-3.75, 5.1, -0.81);
    let right = pt(0.16, 0.71, 0.08);
    let over = vec3(0.44, 0.21, 0.);
    panel(left - over, left + over, right + over, right - over, ink);
    panel(
        left + over,
        left + over * 1.32,
        right + over * 1.32,
        right + over,
        brass,
    );
}
fn appearance(kind: &Kind) -> (usize, u8) {
    match kind {
        Kind::Elder => (LIN, 0),
        Kind::Merchant => (WEN, 1),
        Kind::Postmaster => (MEI, 2),
        Kind::Keeper | Kind::VaultTender | Kind::Steward | Kind::Clerk => (WEN, 3),
        Kind::Worker => (PORTER, 1),
        Kind::Innkeeper => (PORTER, 2),
        _ => unreachable!(),
    }
}
fn colours(kind: &Kind, zone: i32) -> [[u8; 4]; 14] {
    let [tunic, skirt, trim, sash, outer, goods] = match kind {
        Kind::Elder => [0x364452, 0x2b333a, 0x988260, 0x6c443a, 0xc2b79e, 0x5f7265],
        Kind::Merchant => [0x8c4839, 0x554036, 0xaa926c, 0x473736, 0xb7a073, 0x527c6a],
        Kind::Postmaster => [0x723d37, 0x293a48, 0xa38462, 0x393039, 0xaca076, 0x927e5a],
        Kind::Clerk => [0x4c5b60, 0x30373c, 0xa3957b, 0x313738, 0x6c4334, 0x748580],
        Kind::Steward => [0x514249, 0x39343a, 0xa39377, 0x352d32, 0x6a4a3a, 0x6b788a],
        Kind::VaultTender => [0x554651, 0x343b41, 0xb1a17c, 0x3f292c, 0x453238, 0x95805f],
        Kind::Keeper => [0x4c5e69, 0x374149, 0xa7ac9f, 0x30323b, 0x664239, 0x76858c],
        Kind::Innkeeper => [0x715542, 0x383836, 0x906350, 0x604333, 0xb5a888, 0x828b6e],
        Kind::Worker => {
            let shirt = [0x4c5a67, 0x635f49, 0x765844][(zone / 10).rem_euclid(3) as usize];
            [shirt, 0x343738, 0x95846b, 0x4c392e, 0xa4936d, 0x7e8655]
        }
        _ => unreachable!(),
    };
    let hair = if matches!(kind, Kind::Elder) {
        0xcac6b9
    } else {
        0x817871
    };
    let skin = if matches!(kind, Kind::Worker | Kind::Innkeeper) {
        0xebd1b7
    } else {
        0xf2e5d5
    };
    [
        skin, 0xd5cdc0, 0x8a7e73, 0x756b63, hair, 0xd6cdc0, 0xb7976b, tunic, skirt, trim, sash,
        outer, goods, 0x67442b,
    ]
    .map(|v: u32| [(v >> 16) as u8, (v >> 8) as u8, v as u8, 255])
}

fn hinge(at: Vec3, q: Quat) -> Mat4 {
    Mat4::from_rotation_translation(q, at - q * at)
}
#[cfg(test)]
fn gestures(kind: &Kind, p: &Pivots, t: f32) -> Palette {
    responsive_gestures(kind, p, t, 0.)
}

fn responsive_gestures(kind: &Kind, p: &Pivots, t: f32, exchange: f32) -> Palette {
    if matches!(kind, Kind::Elder) {
        return resident::greet(p, t, None, 0.);
    }
    if matches!(kind, Kind::Merchant | Kind::Postmaster) {
        return resident::trade(p, t, matches!(kind, Kind::Merchant));
    }
    let breath = (t * 1.81).sin();
    let look = (t * 0.73).sin() * (t * 0.37).cos();
    // Long pauses between small, smooth actions at the quay.
    let (speed, lean, raise, bend, reach, left_arm, left_elbow, tilt) = match kind {
        Kind::Innkeeper => (1.36, 0.06, 0.18, 0.64, 0.39, 0.06, 0.25, 0.0),
        Kind::Worker => (1.71, 0.073, 0.04, 0.01, -0.28, -0.06, 0.06, 0.0),
        Kind::Keeper => (0.85, 0.02, 0.1, 0.24, 0.23, 0.0, 0.12, 0.32),
        Kind::VaultTender => (0.92, 0.05, 0.13, 0.44, 0.16, 0.02, 0.18, 0.22),
        Kind::Clerk => (0.83, 0.029, 0.12, 0.47, 0.16, 0.16, 0.47, 0.35),
        Kind::Steward => (1.03, 0.04, 0.03, 0.68, 0.32, 0.03, 0.08, 0.53),
        _ => unreachable!(),
    };
    let cycle = t * speed;
    let lift = (cycle.cos() * 0.5 + 0.5).powi(3);
    let answer = ((cycle + 1.83).cos() * 0.5 + 0.5).powi(4);
    let showing = match kind {
        Kind::Worker => 0.36,
        Kind::Clerk => 0.52,
        Kind::Innkeeper => 0.41,
        _ => 0.21,
    } * lift;
    let x = Quat::from_rotation_x;
    let y = Quat::from_rotation_y;
    let z = Quat::from_rotation_z;
    let mut m = [Mat4::IDENTITY; 14];
    m[SPINE] = hinge(
        p[HIPS],
        y(look * 0.092)
            * z(0.021 * breath)
            * x(lean + 0.011 * breath + 0.043 * answer + 0.14 * exchange),
    );
    m[HEAD] = m[SPINE]
        * hinge(
            p[HEAD] - Vec3::Y * 1.7,
            y(look * 0.32)
                * x(-lean * 0.68 + 0.11 * lift + 0.025 * breath + 0.12 * exchange)
                * z(-0.044 * answer),
        );
    m[LEFT_ARM] = m[SPINE]
        * hinge(
            p[LEFT_ARM],
            x(-left_arm - 0.07 * answer) * z(0.08 + 0.1 * answer),
        );
    m[LEFT_ELBOW] = m[LEFT_ARM]
        * hinge(
            p[LEFT_ELBOW],
            y(-0.29 - 0.23 * answer) * x(-left_elbow - 0.37 * answer),
        );
    m[RIGHT_ARM] = m[SPINE]
        * hinge(
            p[RIGHT_ARM],
            x(-raise - 0.32 * showing - 0.43 * exchange) * z(-0.08 - 0.04 * lift - 0.14 * exchange),
        );
    m[RIGHT_ELBOW] = m[RIGHT_ARM]
        * hinge(
            p[RIGHT_ELBOW],
            y(reach + 0.106 * lift + 0.22 * exchange) * x(-bend - 0.68 * showing - 0.54 * exchange),
        );
    let palm = m[RIGHT_ELBOW].transform_point3(p[PALM]);
    m[LOAD] = Mat4::from_rotation_translation(
        y(0.1 * look) * z(tilt + 0.063 * cycle.sin()),
        palm + vec3(0.39, 0.0, 0.16),
    );
    m
}

// Two-link IK in the direction of travel. The stance foot moves backward
// exactly as far as the actor travels, then clears the floor on its return.
fn walk(m: &mut Palette, p: &Pivots, phase: f32, scale: f32, blend: f32) {
    if blend <= 0. {
        return;
    }
    let stride = super::super::motion::STRIDE_DISTANCE * 0.25 / scale;
    let cycle = (phase * 4.).fract();
    let swing = (cycle * std::f32::consts::TAU).cos();
    let lift = (0.25 + 1.54 * swing * swing) * blend;
    let body = Mat4::from_translation(Vec3::NEG_Y * lift);
    for v in &mut m[..8] {
        *v = body * *v;
    }
    let turn = hinge(
        m[LEFT_ARM].transform_point3(p[LEFT_ARM]),
        Quat::from_rotation_x(swing * 0.28 * blend),
    );
    m[LEFT_ARM] = turn * m[LEFT_ARM];
    m[LEFT_ELBOW] = turn * m[LEFT_ELBOW];
    let forward = |v: Vec3| v.z.atan2(-v.y);
    for leg in 0..2 {
        let offset = (cycle + 0.5 * leg as f32).fract();
        let t = ((offset - 0.5) * 2.).max(0.);
        let (dz, dy) = if offset <= 0.5 {
            ((0.25 - offset) * stride, 0.)
        } else {
            (
                (t * t * (3. - 2. * t) - 0.5) * stride * 0.5,
                2.31 * (std::f32::consts::PI * t).sin().powi(2),
            )
        };
        let i = 10 + leg * 3;
        let j = 8 + leg * 3;
        let (hip, knee, heel) = (p[i], p[i + 1], p[i + 2]);
        let dest = heel + vec3(0., dy, dz) * blend;
        let delta = dest - hip + Vec3::Y * lift;
        let a = (hip - knee).yz().length();
        let b = (knee - heel).yz().length();
        let d = delta.yz().length().clamp((a - b).abs() + 0.01, a + b);
        let angle = |r: f32, s: f32| {
            ((r * r + d * d - s * s) / (2. * r * d))
                .clamp(-1., 1.)
                .acos()
        };
        let upper = forward(knee - hip) - forward(delta) - angle(a, b);
        let lower = forward(heel - knee) - forward(delta) + angle(b, a);
        m[j] = body * hinge(hip, Quat::from_rotation_x(upper));
        m[j + 1] = m[j] * hinge(knee, Quat::from_rotation_x(lower - upper));
        m[j + 2] = Mat4::from_translation(dest - heel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn standing_adult_proportions_keep_feet_and_the_head_hinge() {
        let head = vec3(0., 35., 1.);
        let mut sample = Bind {
            point: head,
            normal: Vec3::Z,
            uv: Vec2::ZERO,
            a: HEAD as u8,
            b: 0,
            weight: 0.,
            material: 0,
            layer: 0,
        };
        assert_eq!(sample.adult_shape(head, WEN).point, head);
        sample.point = head + Vec3::X * 5.;
        assert!(sample.adult_shape(head, WEN).point.x < sample.point.x);
        sample.a = 9;
        sample.point = vec3(4., 0., 0.);
        assert_eq!(sample.adult_shape(head, PORTER).point, sample.point);
    }

    #[test]
    fn villagers_decode_and_stay_within_budget() {
        for low in [true, false] {
            let v = Village::decode(low);
            for kind in [
                Kind::Elder,
                Kind::Merchant,
                Kind::Worker,
                Kind::Keeper,
                Kind::Steward,
                Kind::Clerk,
                Kind::Postmaster,
                Kind::Innkeeper,
            ] {
                let (i, layer) = appearance(&kind);
                let actor = &v.0[i];
                let mut tris = 0;
                let mut pose = gestures(&kind, &actor.pivots, 3.8);
                if matches!(kind, Kind::Worker) {
                    walk(&mut pose, &actor.pivots, 0.62, 0.96, 1.);
                }
                for b in &actor.batches {
                    if b.layer != 0 && b.layer != layer {
                        continue;
                    }
                    assert!(b.mesh.indices.len() <= 3600);
                    assert_eq!(b.mesh.indices.len() % 3, 0);
                    tris += b.mesh.indices.len() / 3;
                    for face in b.mesh.indices.chunks_exact(3) {
                        let tag = b.mesh.vertices[face[0] as usize].normal.w;
                        assert!(
                            face.iter()
                                .all(|&i| b.mesh.vertices[i as usize].normal.w == tag)
                        );
                    }
                    for p in &b.bind {
                        assert_eq!(p.layer, b.layer);
                        let (point, n) = p.deform(&pose);
                        assert!(point.is_finite() && n.is_finite() && point.length() < 56.);
                    }
                }
                if matches!(kind, Kind::Clerk) {
                    clerk_ribbon(pose[SPINE], 3.8, |a, b, c, _| {
                        tris += 1;
                        assert!([a, b, c].iter().all(|p| p.is_finite() && p.length() < 42.));
                    });
                }
                if matches!(i, LIN | WEN | MEI) {
                    eprintln!("resident {i} layer={layer} low={low} triangles={tris}");
                }
                assert!(
                    tris > 2500 && tris <= if low { 4600 } else { 10300 },
                    "{tris}"
                );
            }
        }
    }
    #[test]
    fn villagers_porter_contacts_are_planted_and_loop() {
        let v = Village::decode(false);
        let p = &v.0[PORTER].pivots;
        for i in 0..=100 {
            let mut m = gestures(&Kind::Worker, p, 1.3);
            let phase = i as f32 / 100.;
            walk(&mut m, p, phase * 0.25, 0.96, 1.);
            for leg in 0..2 {
                let heel = p[12 + 3 * leg];
                let foot = m[10 + leg * 3].transform_point3(heel);
                let ankle = m[9 + leg * 3].transform_point3(heel);
                let t = (phase + 0.5 * leg as f32).fract();
                assert!((foot - ankle).length() < 0.025, "{t}: {foot} vs {ankle}");
                if t <= 0.5 {
                    assert!((foot.y - heel.y).abs() < 0.001);
                    assert!((foot.z - heel.z + 31. / 0.96 * (t - 0.25)).abs() < 0.001);
                }
            }
        }
    }
}
