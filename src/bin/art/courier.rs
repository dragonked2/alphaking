//! Weighted player skin, distinct from the old vertex-frame background roster.
//! All binary input is built into the client. See tools/bake_courier.mjs.
#[path = "footwork.rs"]
mod footwork;
#[path = "forms.rs"]
mod forms;
#[path = "garment.rs"]
mod garment;
#[path = "identity.rs"]
mod identity;
#[path = "relief.rs"]
mod relief;
use super::Pose;
use lantern_vale::world::{Effect, School};
use macroquad::prelude::*;

const MODEL: &[u8] = include_bytes!("../../../assets/courier.vhr");
const SCALE: f32 = 24.;
const JOINTS: usize = 66;
const IDLE: usize = 0;
const RUN: usize = 1;
const BLOCK: usize = 3;

struct Data<'a>(&'a [u8]);
impl Data<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (a, b) = self.0.split_at(N);
        self.0 = b;
        a.try_into().unwrap()
    }
    fn byte(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn count(&mut self) -> usize {
        u16::from_le_bytes(self.take()) as usize
    }
    fn fixed(&mut self, scale: f32) -> f32 {
        i16::from_le_bytes(self.take()) as f32 / scale
    }
    fn float(&mut self) -> f32 {
        f32::from_le_bytes(self.take())
    }
    fn vec(&mut self) -> Vec3 {
        vec3(self.float(), self.float(), self.float())
    }
}

struct Joint {
    parent: Option<usize>,
    offset: Vec3,
    inverse: Mat4,
}
struct Key {
    root: Vec3,
    rotation: [Quat; JOINTS],
}
struct Clip {
    duration: f32,
    keys: Vec<Key>,
}
struct Sample<'a> {
    a: &'a Key,
    b: &'a Key,
    t: f32,
}
impl Clip {
    fn at(&self, phase: f32) -> Sample<'_> {
        let f = phase.clamp(0., 1.) * (self.keys.len() - 1) as f32;
        let k = (f as usize).min(self.keys.len() - 2);
        Sample {
            a: &self.keys[k],
            b: &self.keys[k + 1],
            t: f - k as f32,
        }
    }
}
impl Sample<'_> {
    fn root(&self) -> Vec3 {
        self.a.root.lerp(self.b.root, self.t)
    }
    fn rotation(&self, i: usize) -> Quat {
        self.a.rotation[i].lerp(self.b.rotation[i], self.t)
    }
}
struct Rig {
    bones: Vec<Joint>,
    clips: Vec<Clip>,
    points: [u8; 10],
}
struct Skin {
    position: Vec3,
    normal: Vec3,
    uv: Vec2,
    ids: [u8; 4],
    weights: [f32; 4],
    fabric: u8,
    dyes: [[u8; 4]; 3],
    rests: [identity::Rest; 3],
    lid: Vec3,
    heron_lid: Vec3,
}
struct Piece {
    skin: Vec<Skin>,
    mesh: Mesh,
}

pub(super) struct Courier {
    rig: Rig,
    pieces: Vec<Piece>,
    locks: [identity::Locks; 3],
    clothes: [garment::Garment; 3],
}

pub(super) struct Landmarks {
    pub crown: Vec3,
    pub head: Mat4,
    pub hip: Vec3,
    pub belt: Quat,
    pub boots: [(Vec3, f32); 2],
    pub hand: Vec3,
    pub draw_hand: Vec3,
    pub axis: Vec3,
    pub fan_open: f32,
    pub fan_wing: Vec3,
    pub shoulders: [Vec3; 2],
    pub spine: Mat4,
    pub receipt: Option<[Vec3; 2]>,
    pub stow: f32,
}

impl Rig {
    fn read(r: &mut Data<'_>) -> Self {
        assert_eq!(&r.take::<4>(), b"VHR1");
        assert_eq!(r.byte() as usize, JOINTS);
        let count = r.byte();
        assert_eq!(count, 6);
        let points = r.take();
        let bones = (0..JOINTS)
            .map(|i| {
                let parent = (r.byte() as usize).checked_sub(1);
                assert!(parent.map_or(i == 0, |p| p < i));
                Joint {
                    parent,
                    offset: r.vec(),
                    inverse: Mat4::from_cols_array(&std::array::from_fn(|_| r.float())),
                }
            })
            .collect();
        let clips = (0..count)
            .map(|_| {
                let n = r.count();
                let duration = r.float();
                let keys = (0..n)
                    .map(|_| Key {
                        root: r.vec(),
                        rotation: std::array::from_fn(|_| {
                            Quat::from_array(std::array::from_fn(|_| r.fixed(32767.))).normalize()
                        }),
                    })
                    .collect();
                Clip { duration, keys }
            })
            .collect();
        Self {
            bones,
            clips,
            points,
        }
    }

    #[cfg(test)]
    fn palette(
        &self,
        time: f32,
        cycle: f32,
        stride: f32,
        action: Option<(Effect, u8)>,
        school: School,
        combo: u8,
    ) -> ([Mat4; JOINTS], Landmarks) {
        self.animate(
            school,
            time,
            super::WalkMotion {
                run_cycle: cycle,
                blend: stride,
                ..Default::default()
            },
            action,
            0.,
            forms::Form::sample(school, combo, action),
        )
    }

    fn animate(
        &self,
        school: School,
        time: f32,
        gait: super::WalkMotion,
        action: Option<(Effect, u8)>,
        action_subtick: f32,
        form: Option<forms::Form>,
    ) -> ([Mat4; JOINTS], Landmarks) {
        let movement = footwork::Movement::new(gait).under_form(form.map_or(0., |f| f.reach));
        let stride = movement.torso;
        let idle = self.clips[IDLE].at((time / self.clips[IDLE].duration).rem_euclid(1.));
        let run = self.clips[RUN].at(movement.upper_cycle());
        let (clip, phase, blend) = match action {
            Some((effect, ticks)) => {
                let t = ((8u8.saturating_sub(ticks) as f32 + action_subtick.clamp(0., 1.)) / 7.)
                    .min(1.);
                // Ease out to the underlying locomotion even if the player kept moving.
                let weight = (0.4 + t * 4.).min(1.) * ((1.1 - t) * 3.0).clamp(0., 1.);
                match effect {
                    Effect::Guard | Effect::Parry if !form.is_some_and(|f| f.authored_guard()) => {
                        (BLOCK, t, weight)
                    }
                    _ => (IDLE, 0., 0.),
                }
            }
            None => (IDLE, 0., 0.),
        };
        let overlay = self.clips[clip].at(phase);
        let (transfer, ribs) = movement.transfer();
        let root =
            (idle.root().lerp(run.root(), stride) + transfer / SCALE).lerp(overlay.root(), blend);
        let waist = self.bones[self.points[1] as usize].parent.unwrap();
        // Interpolate in local joint space before forward kinematics. A wrist stays
        // attached to its forearm even half-way through a fast change of direction.
        let mut transforms = [Mat4::IDENTITY; JOINTS];
        let head = self.bones[self.points[0] as usize].parent.unwrap();
        let arm = [self.points[4] as usize, self.points[5] as usize];
        let arm_weight = stride * movement.free * (1. - blend);
        let aims = if arm_weight > 0. {
            [
                movement.arm_axes(1., school),
                movement.arm_axes(-1., school),
            ]
        } else {
            [[Vec3::ZERO; 2]; 2]
        };
        let grip = &self.clips[2].keys[0];
        for (i, j) in self.bones.iter().enumerate() {
            let mut rotation = idle.rotation(i).lerp(run.rotation(i), stride);
            if i == 0 {
                rotation = movement.pelvis() * rotation;
            }
            if i == waist {
                rotation = ribs * rotation;
            }
            if i == head {
                rotation = movement.horizon() * rotation;
            }
            // Let the fingers settle into a relaxed half-grip rather than
            // splaying flat on every stride. Forms can still close the grip.
            if arm_weight > 0. && arm.iter().any(|a| i >= a + 3 && i <= a + 22) {
                rotation = rotation.lerp(grip.rotation[i], 0.56 * arm_weight);
            }
            let rotation = rotation.lerp(overlay.rotation(i), blend);
            transforms[i] = if let Some(parent) = j.parent {
                transforms[parent] * Mat4::from_rotation_translation(rotation, j.offset)
            } else {
                Mat4::from_rotation_translation(rotation, root)
            };
            // The +Y axis of each upper arm/forearm runs down its
            // length. Rotate before propagating the chain, preserving
            // both lengths and the wrist socket's local orientation.
            if arm_weight > 0. {
                for (k, first) in arm.into_iter().enumerate() {
                    if i == first || i == first + 1 {
                        let bone = transforms[i];
                        let dir = bone.y_axis.truncate().normalize();
                        let swing = Quat::from_rotation_arc(dir, aims[k][i - first]);
                        let q = Quat::IDENTITY.slerp(swing, 0.87 * arm_weight);
                        transforms[i] = Mat4::from_rotation_translation(
                            q * Quat::from_mat4(&bone),
                            bone.w_axis.truncate(),
                        );
                    }
                }
            }
        }
        forms::plant(
            self,
            &mut transforms,
            movement,
            action,
            action_subtick,
            form.as_ref(),
        );
        // The travelling grip is the base layer, so even an interrupted
        // action can release into the moving hand, not an upright prop.
        let carrying = school == School::StoneStaff && form.is_none_or(|f| f.reach < 1.);
        let carry = if carrying {
            forms::carry_staff(self, &mut transforms, movement)
        } else {
            Vec3::Y
        };
        if let Some(form) = form {
            form.solve(self, &mut transforms);
        }
        let pt = |i: usize| transforms[self.points[i] as usize].w_axis.truncate() * SCALE;
        let (seal, stow) = form.as_ref().map_or((0., 0.), forms::Form::grips);
        let receipt = (seal > 0.).then(|| {
            // The neutral rig's local +Y follows the middle finger.
            let palms = [4, 5].map(|slot| {
                let upper = self.points[slot] as usize;
                let wrist = upper + 2;
                debug_assert_eq!(self.bones[wrist].parent, Some(upper + 1));
                transforms[wrist].transform_point3(vec3(0., 1.76 / SCALE, 0.)) * SCALE
            });
            let middle = (palms[0] + palms[1]) * 0.5;
            palms.map(|p| middle.lerp(p, seal))
        });
        let mut marks = Landmarks {
            crown: pt(0),
            head: Mat4::IDENTITY,
            hip: pt(2),
            belt: Quat::IDENTITY,
            boots: [(pt(8), 0.), (pt(9), 0.)],
            hand: pt(3),
            draw_hand: {
                let wrist = self.points[4] as usize + 2;
                transforms[wrist].transform_point3(vec3(0., 1.58 / SCALE, 0.)) * SCALE
            },
            axis: transforms[self.points[3] as usize]
                .y_axis
                .truncate()
                .normalize_or_zero(),
            shoulders: [pt(4), pt(5)],
            fan_open: 0.,
            fan_wing: Vec3::X,
            spine: Mat4::IDENTITY,
            receipt,
            stow,
        };
        if let Some(form) = form {
            (marks.axis, marks.fan_wing, marks.fan_open) = form.equipment(self, &transforms, carry);
        }
        for (m, j) in transforms.iter_mut().zip(&self.bones) {
            *m *= j.inverse;
        }
        for (leg, boot) in marks.boots.iter_mut().enumerate() {
            *boot = footwork::contact(boot.0, transforms[self.points[8 + leg] as usize]);
        }
        if school == School::JadeBlade {
            marks.belt = Quat::from_mat4(&transforms[self.points[2] as usize]);
        }
        marks.head = transforms[self.bones[self.points[0] as usize].parent.unwrap()];
        marks.spine = transforms[self.points[1] as usize];
        (transforms, marks)
    }
}

impl Skin {
    fn read(r: &mut Data<'_>) -> Self {
        let mut position = Vec3::from_array(std::array::from_fn(|_| r.fixed(16000.)));
        let mut normal = Vec3::from_array(std::array::from_fn(|_| r.fixed(32767.)));
        let uv = vec2(r.count() as f32, r.count() as f32) / 65535.;
        let ids = r.take();
        let weights = r.take::<4>().map(|x| x as f32 / 255.);
        let fabric = r.byte();
        if fabric == 0 {
            // Inset skin under the fitted shoulders. This is a
            // bind-pose correction, not extra geometry at frame time.
            let mut v = position * SCALE;
            let y = ((v.y - 28.) * 0.7).clamp(0., 1.) * ((34.87 - v.y) * 1.57).clamp(0., 1.);
            let x = ((v.x.abs() - 1.65) * 0.52).clamp(0., 1.)
                * ((9.32 - v.x.abs()) * 0.64).clamp(0., 1.);
            let center = vec3(v.x.signum() * 4.55, 32.1, 0.33);
            v = v.lerp(center, 0.42 * x * y);
            position = v / SCALE;
        } else if matches!(fabric, 10 | 11) {
            // Fit the shin wrap into the shoe collar in both triangle
            // tiers. Its lowest ring otherwise lifts away in a bow.
            let mut v = position * SCALE;
            let ankle = vec3(v.x.signum() * (4.58 - 0.095 * v.y), v.y, 0.27);
            let lower = ((7.5 - v.y) * 0.4).clamp(0., 1.);
            v += (v - ankle) * (lower * 0.09);
            v.y -= 0.86 * ((4.3 - v.y) * 0.51).clamp(0., 1.);
            position = v / SCALE;
        } else if fabric == 14 || (fabric == 15 && position.y > 1.11) {
            // Keep the mantle's free edge outside the sleeve as the
            // elbow reaches forward. Preserve the neck and front overlap.
            let along = (position.x.abs() * 6.).clamp(0., 1.);
            let down = ((1.441 - position.y) * 8.).clamp(0., 1.);
            position.x *= 1. + 0.106 * along * down;
            position.z *= 1. + 0.125 * along * down;
        } else if (6..=9).contains(&fabric) {
            let mut v = position * SCALE;
            let near_sleeve =
                ((v.y - 29.5) * 0.68).clamp(0., 1.) * ((v.x.abs() - 1.9) * 0.66).clamp(0., 1.);
            let shoulder = vec3(v.x.signum() * 4.34, 31.52, 0.33);
            v = v.lerp(shoulder, 0.27 * near_sleeve);
            let under_sash = (1. - (v.y - 24.4).abs() / 2.1).clamp(0., 1.);
            if v.x.abs() < 4.91 {
                v.z *= 1. - 0.115 * under_sash;
            }
            if v.y < 21.5 {
                let fall = ((22.5 - v.y) / 9.).clamp(0., 1.);
                let flap = ((11.4 - v.y) / 3.85).clamp(0., 1.);
                v.x *= 1. - 0.137 * flap;
                let fold = (v.x * 1.97 + v.z * 0.59 + v.y * 0.082).sin();
                normal.x -= fall * (v.x * 1.97 + v.z * 0.59 + v.y * 0.082).cos() * 0.205;
                normal = normal.normalize_or_zero();
                v.z += fall * (0.165 * fold - 0.29 * flap) * v.z.signum();
            }
            position = v / SCALE;
        } else if fabric == 16 && position.y > 1.31 {
            // Keep the outer turn of the cowl above the cape as it folds.
            position.x *= 1.027;
            position.z *= 1.046;
            position.y -= 0.002;
        } else if fabric == 5 {
            // Small clearance between the bun's cap and the scalp.
            let center = vec3(0., 38.86, 0.92) / SCALE;
            position += (position - center) * 0.075;
            // Break up the single specular lobe on the coiled hair cards.
            let strand = (uv.x * 552. + uv.y * 79.).sin();
            let tangent = Vec3::Y.cross(normal);
            normal = (normal + 0.109 * strand * tangent).normalize_or_zero();
        }
        Self {
            position,
            normal,
            uv,
            ids,
            weights,
            fabric,
            dyes: [[0; 4]; 3],
            rests: [identity::Rest { position, normal }; 3],
            lid: identity::lid_offset(position * SCALE, fabric),
            heron_lid: identity::heron_lid_offset(position * SCALE, fabric),
        }
    }

    #[cfg(test)]
    fn deform(&self, palette: &[Mat4; JOINTS]) -> (Vec3, Vec3) {
        self.pose(
            palette,
            identity::Rest {
                position: self.position,
                normal: self.normal,
            },
        )
    }
    fn pose(&self, palette: &[Mat4; JOINTS], rest: identity::Rest) -> (Vec3, Vec3) {
        let mut p = Vec3::ZERO;
        let mut n = Vec3::ZERO;
        for (&id, &w) in self.ids.iter().zip(&self.weights) {
            if w > 0. {
                let bone = palette[id as usize];
                p += bone.transform_point3(rest.position) * w;
                n += bone.transform_vector3(rest.normal) * w;
            }
        }
        (p * SCALE, n)
    }
    fn surface(&self) -> f32 {
        // The tags are constant over a triangle, including cuff/hem seams:
        // the shader must not interpolate between unrelated material IDs.
        match self.fabric {
            0 if self.uv.x > 2. / 3. => relief::FACE,
            0 => -14.,
            1 => relief::CORNEA,
            2 | 3 | 5 => -33.,
            4 | 10..=12 => -32.,
            6..=9 | 13 | 14 | 16 => -31.,
            15 => -27.,
            _ => 0.,
        }
    }
    fn dye(&self, school: School) -> [u8; 4] {
        let p = self.position * SCALE;
        let band = |y: f32, width: f32| (1. - (p.y - y).abs() / width).max(0.);
        let (edge, scarf) = match school {
            School::JadeBlade => (vec3(153., 132., 94.), vec3(93., 147., 138.)),
            School::StoneStaff => (vec3(162., 132., 95.), vec3(154., 119., 91.)),
            School::MistFan => (vec3(171., 167., 155.), vec3(130., 147., 170.)),
        };
        // Bake occlusion only where cloth, chin and leather sit close to
        // each other in bind space. There is no camera-dependent skin tint.
        let s = match self.fabric {
            0 => {
                let brow = band(37.94, 0.49) * (1. - (p.x.abs() - 0.73).abs() / 0.76).max(0.);
                let jaw = band(35.11, 1.21) * (1. - p.z * 0.21).clamp(0., 1.);
                let shadow = (0.075 * brow + 0.37 * jaw + 0.16 * band(39.61, 0.85)).min(0.32);
                let warm = band(37.11, 0.74) * (1. - (p.x.abs() - 1.).abs() / 0.77).max(0.);
                vec3(250., 254. - 5. * warm, 254. - 6. * warm)
                    * (1. - shadow)
                    * identity::complexion(p, school)
            }
            1 => vec3(255., 253., 251.),
            2 => vec3(170., 159., 151.) * (0.79 + 0.18 * band(38.24, 0.14)),
            3 => vec3(188., 178., 165.),
            4 => vec3(159., 141., 121.) * (1. - 0.2 * band(0., 0.48)),
            5 => vec3(122., 114., 111.) * (1. - 0.25 * band(37.19, 1.33)),
            6 => {
                let under = band(28.11, 3.4) * 0.21 + band(23.46, 1.35) * 0.21;
                let hem = (1. - (p.y - 7.69) * 0.82).clamp(0., 1.);
                let pleat = (p.x * 1.97 + p.z * 0.59 + p.y * 0.082).sin() * 0.065;
                Vec3::splat(255. * ((1. - under + pleat) * (1. - hem) + 0.55 * hem))
            }
            7 => edge,
            8 => vec3(122., 84., 53.),
            9 => vec3(139., 54., 37.),
            10 => vec3(54., 43., 39.),
            11 => vec3(100., 74., 51.),
            12 => vec3(217., 195., 179.) * (1. - 0.19 * band(23.21, 0.7)),
            13 => vec3(177., 178., 170.),
            14 => {
                // Cowl weight compresses the upper mantle. Directional folds
                // are built in local space and follow the existing joint weights.
                let fold = (p.y * 3.41 + 0.93 * p.x.abs() + 0.34 * p.z).cos();
                let fall = 0.84 - 0.28 * band(34.9, 1.7) - 0.20 * band(27.4, 0.74) + 0.091 * fold;
                vec3(189., 192., 188.).lerp(scarf, 0.68) * fall
            }
            15 => vec3(189., 158., 116.),
            16 => match school {
                School::JadeBlade => vec3(141., 142., 134.),
                School::MistFan => vec3(168., 179., 189.),
                School::StoneStaff => vec3(183., 137., 112.),
            },
            _ => vec3(212., 170., 142.),
        };
        [s.x as u8, s.y as u8, s.z as u8, 255]
    }
}

fn pieces(r: &mut Data<'_>, low: bool, rig: &Rig) -> Vec<Piece> {
    let mut pieces = Vec::new();
    for _ in 0..r.byte() {
        let skin = (0..r.count())
            .map(|_| {
                let mut v = Skin::read(r);
                if v.fabric == 4 {
                    // Keep the leather sole rigid at heel strike and through
                    // roll-off. The toe joints remain available to cloth.
                    let foot = if v.position.x > 0. { 8 } else { 9 };
                    // The taller cuff must bend with the shin instead of
                    // piercing the wraps at the back of the ankle.
                    let mut p = v.position * SCALE;
                    let cuff = ((p.y - 1.68) * 1.29).clamp(0., 1.);
                    let axis = vec3(p.x.signum() * (4.58 - 0.095 * p.y), p.y, 0.248);
                    p = p.lerp(axis, 0.49 * cuff);
                    v.position = p / SCALE;
                    v.ids = [rig.points[foot], rig.points[foot - 2], 0, 0];
                    v.weights = [1. - cuff, cuff, 0., 0.];
                }
                if v.fabric == 1 {
                    v.uv = identity::cornea(v.position * SCALE);
                }
                if v.fabric == 6 {
                    let p = v.position * SCALE;
                    v.uv = vec2(0.5 + p.x / 28., p.y / (4. * 38.));
                } else if (7..=9).contains(&v.fabric) {
                    v.uv.y = 0.75 + v.uv.y * 0.25;
                }
                v.dyes = School::ALL.map(|school| v.dye(school));
                v.rests = School::ALL
                    .map(|school| identity::Rest::sculpt(v.position, v.normal, v.fabric, school));
                garment::fit(&mut v);
                v
            })
            .collect::<Vec<_>>();
        for lod in [false, true] {
            let count = r.count();
            if low != lod {
                r.0 = &r.0[count * 2..];
                continue;
            }
            // Native Macroquad draws must stay below its per-call index ceiling.
            let mut remap = vec![[usize::MAX; 2]; skin.len()];
            for start in (0..count).step_by(3600) {
                remap.fill([usize::MAX; 2]);
                let mut local = Vec::new();
                let mut vertices = Vec::new();
                let mut indices = Vec::new();
                // Keep each face entirely in one UV island. A seam vertex
                // may have one shared-skin and one close-up copy, but both
                // use identical positions and weights for crack-free motion.
                for _ in (start..(start + 3600).min(count)).step_by(3) {
                    let tri = [r.count(), r.count(), r.count()];
                    let portrait = tri
                        .iter()
                        .all(|&i| skin[i].fabric == 0 && identity::on_face(skin[i].uv));
                    for i in tri {
                        let index = &mut remap[i][portrait as usize];
                        if *index == usize::MAX {
                            *index = local.len();
                            let mut v = Skin { ..skin[i] };
                            if matches!(v.fabric, 0 | 2..=5) {
                                v.uv = identity::map_uv(v.uv, portrait);
                            }
                            vertices.push(Vertex {
                                position: v.position,
                                normal: v.normal.extend(v.surface()),
                                uv: v.uv,
                                color: [255; 4],
                            });
                            local.push(v);
                        }
                        indices.push(*index as u16);
                    }
                }
                pieces.push(Piece {
                    skin: local,
                    mesh: Mesh {
                        vertices,
                        indices,
                        texture: None,
                    },
                });
            }
        }
    }
    assert!(r.0.is_empty());
    pieces
}

pub(super) fn texture(image: Image, low: bool) -> Texture2D {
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
    super::super::mipmap(&tx, false);
    tx
}

impl Courier {
    pub(super) fn load(low: bool) -> Self {
        let mut r = Data(MODEL);
        let rig = Rig::read(&mut r);
        let mut pieces = pieces(&mut r, low, &rig);
        // Original robe, gaiters and kit are source references only.
        // Retain the shared body, detailed hands, hair and fitted boots.
        pieces.retain(|part| part.skin[0].fabric < 6);
        let mut body = Image::from_file_with_format(
            include_bytes!("../../../assets/courier.jpg"),
            Some(ImageFormat::Jpeg),
        )
        .unwrap();
        let mask = Image::from_file_with_format(
            include_bytes!("../../../assets/courier-mask.png"),
            Some(ImageFormat::Png),
        )
        .unwrap();
        assert_eq!(body.bytes.len(), mask.bytes.len());
        for (v, m) in body
            .bytes
            .chunks_exact_mut(4)
            .zip(mask.bytes.chunks_exact(4))
        {
            v[3] = m[0];
        }
        let cloth = Image::from_file_with_format(
            include_bytes!("../../../assets/crane-brocade.jpg"),
            Some(ImageFormat::Jpeg),
        )
        .unwrap();
        let skin = texture(identity::skin_atlas(body), low);
        let iris = texture(identity::iris(), low);
        for p in &mut pieces {
            p.mesh.texture = Some(if p.skin[0].fabric == 1 {
                iris.clone()
            } else {
                skin.clone()
            });
        }
        let fibers = texture(identity::fibers(), low);
        let locks = School::ALL.map(|school| {
            let mut locks = identity::Locks::new(school, low);
            locks.texture(&fibers);
            locks
        });
        let weave = texture(relief::weave(&cloth), low);
        let clothes = School::ALL.map(|school| {
            let mut cut = garment::Garment::for_school(&rig, low, school);
            cut.texture(&weave);
            cut
        });
        Self {
            rig,
            pieces,
            locks,
            clothes,
        }
    }

    pub(super) fn draw(&mut self, school: School, combo: u8, pose: &Pose, time: f32) -> Landmarks {
        let gait = pose.locomotion.unwrap_or_default();
        let form = forms::Form::for_pose(school, combo, pose, time);
        let (palette, marks) =
            self.rig
                .animate(school, time, gait, pose.effect, pose.action_subtick, form);
        let dye = match school {
            School::JadeBlade => 0,
            School::MistFan => 1,
            School::StoneStaff => 2,
        };
        let blink = identity::blink(time);
        let gaze = identity::gaze(time, pose.effect.is_some() || gait.blend > 0.4);
        for p in &mut self.pieces {
            if school != School::StoneStaff && p.skin[0].fabric == 5 {
                continue; // The Scout cap and Archer bob replace the imported knot.
            }
            for (v, b) in p.mesh.vertices.iter_mut().zip(&p.skin) {
                let mut rest = b.rests[dye];
                if blink > 0. && b.fabric <= 3 {
                    let offset = if school == School::MistFan {
                        b.heron_lid
                    } else {
                        b.lid
                    };
                    rest.position += offset * blink;
                }
                let (position, normal) = b.pose(&palette, rest);
                v.position = position;
                v.normal = normal.extend(v.normal.w);
                if b.fabric == 1 {
                    v.uv = if school == School::MistFan {
                        identity::heron_iris_offset(b.uv)
                    } else {
                        b.uv
                    } + gaze;
                } else if b.fabric == 0 && b.uv.x > 2. / 3. {
                    v.uv.y = b.uv.y + 0.25 * dye as f32;
                }
                v.color = b.dyes[dye];
            }
            draw_mesh(&p.mesh);
        }
        self.clothes[dye].draw(&palette, gait, time);
        self.locks[dye].draw(marks.head, time, gait.blend);
        marks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn courier_weights_indices_and_lod_budgets_are_valid() {
        for (low, limit) in [(true, 8100), (false, 20000)] {
            let mut r = Data(MODEL);
            let rig = Rig::read(&mut r);
            let parts = pieces(&mut r, low, &rig);
            let n = parts
                .iter()
                .map(|p| p.mesh.indices.len() / 3)
                .sum::<usize>();
            assert!(n > 6000 && n <= limit);
            assert_eq!(rig.bones.len(), JOINTS);
            for part in &parts {
                assert!(part.mesh.indices.len() <= 3600);
                assert_eq!(part.mesh.indices.len() % 3, 0);
                assert!(
                    part.mesh
                        .indices
                        .iter()
                        .all(|&i| (i as usize) < part.skin.len())
                );
                for v in &part.skin {
                    assert!(v.ids.iter().all(|&i| (i as usize) < JOINTS));
                    assert!((v.weights.iter().sum::<f32>() - 1.).abs() < 1e-5);
                }
            }
        }
    }

    #[test]
    fn head_uv_islands_never_bridge_schools_or_lose_the_lips() {
        for low in [true, false] {
            let mut r = Data(MODEL);
            let rig = Rig::read(&mut r);
            let parts = pieces(&mut r, low, &rig);
            let mut facial_triangles = 0;
            for part in parts
                .iter()
                .filter(|p| matches!(p.skin[0].fabric, 0 | 2..=5))
            {
                for triangle in part.mesh.indices.chunks_exact(3) {
                    let face = part.skin[triangle[0] as usize].uv.x > 2. / 3.;
                    for i in triangle {
                        let skin = &part.skin[*i as usize];
                        assert_eq!(skin.uv.x > 2. / 3., face);
                        if face {
                            assert_eq!(skin.fabric, 0);
                            assert!((0.0..0.25).contains(&skin.uv.y));
                        }
                        let p = skin.position * SCALE;
                        if skin.fabric == 0
                            // Only the exposed lip, not the secondary UV seam inside the mouth.
                            && p.z > 3.5
                            && (35.86..36.56).contains(&p.y)
                            && p.x.abs() < 0.56
                        {
                            assert!(face, "mouth mapped to shared base at {p:?}");
                        }
                    }
                    facial_triangles += face as usize;
                }
            }
            assert!(facial_triangles > 100);
        }
    }

    #[test]
    fn schools_have_real_shape_differences_and_shared_contacts() {
        for low in [true, false] {
            let mut r = Data(MODEL);
            let rig = Rig::read(&mut r);
            let body = pieces(&mut r, low, &rig);
            let mut faces = [0; 3];
            let mut clothes = [0; 3];
            for v in body.iter().flat_map(|part| &part.skin) {
                for i in 0..3 {
                    let a = v.rests[i];
                    let b = v.rests[(i + 1) % 3];
                    assert!(a.position.is_finite() && a.normal.is_finite());
                    if v.fabric == 4 || (v.fabric == 0 && v.position.y * SCALE < 28.) {
                        assert_eq!(a.position, v.position);
                    }
                    if a.position.distance(b.position) * SCALE > 0.05 {
                        if v.fabric == 0 && v.position.y * SCALE > 35. {
                            faces[i] += 1;
                        }
                        if v.fabric == 6 {
                            clothes[i] += 1;
                        }
                    }
                }
            }
            assert!(faces.into_iter().all(|n| n > 140));
            assert!(clothes.into_iter().all(|n| n > 300));
        }
    }
    #[test]
    fn animated_sockets_and_skin_stay_finite_across_transitions() {
        let mut r = Data(MODEL);
        let rig = Rig::read(&mut r);
        let body = pieces(&mut r, true, &rig);
        let (_, idle) = rig.palette(0., 0., 0., None, School::JadeBlade, 0);
        let (_, run) = rig.palette(0., 0.28, 1., None, School::JadeBlade, 0);
        let (_, strike) = rig.palette(0., 0., 0., Some((Effect::Strike, 5)), School::JadeBlade, 1);
        assert!((37.0..44.).contains(&idle.crown.y));
        assert!(idle.hand.distance(run.hand) > 2.);
        assert!(idle.hand.distance(strike.hand) > 2.);
        for effect in [
            Effect::Guard,
            Effect::SecondArt,
            Effect::Strike,
            Effect::Hurt,
            Effect::Dash,
            Effect::Parry,
            Effect::Art,
        ] {
            for t in 0..=8 {
                let phase = t as f32 / 8.;
                let (matrices, marks) =
                    rig.palette(phase, phase, phase, Some((effect, t)), School::JadeBlade, 1);
                assert!(marks.axis.is_normalized());
                for part in &body {
                    for v in part.skin.iter().step_by(13) {
                        let (p, n) = v.deform(&matrices);
                        assert!(p.is_finite() && n.is_finite() && p.length() < 60.);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod form_tests {
    use super::*;
    #[test]
    fn second_arts_and_combo_keys_have_independent_shapes_and_planted_feet() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in School::ALL {
            let (base, _) = rig.palette(0., 0., 0., None, school, 0);
            let mut signatures = Vec::new();
            for (effect, ticks, combo) in [
                (Effect::Strike, 8, 1),
                (Effect::Strike, 8, 2),
                (Effect::Strike, 8, 3),
                (Effect::Art, 8, 0),
                (Effect::SecondArt, 12, 0),
            ] {
                let mut key = Vec3::ZERO;
                for t in (1..=ticks).rev() {
                    let (m, points) = rig.palette(0., 0., 0., Some((effect, t)), school, combo);
                    assert!(m.iter().all(|m| m.is_finite()));
                    assert!(points.axis.is_normalized());
                    let mut anchors = 0;
                    for foot in [8, 9] {
                        let i = rig.points[foot] as usize;
                        let origin = rig.bones[i].inverse.inverse().w_axis.truncate();
                        let target = base[i].transform_point3(origin);
                        let current = m[i].transform_point3(origin);
                        let travel = current.distance(target) * SCALE;
                        if travel < 0.04 {
                            assert!(points.boots[foot - 8].1 < 0.03);
                            anchors += 1;
                        }
                        assert!(travel < 8.65, "{school:?} {effect:?} t={t} foot {i}");
                    }
                    // One foot bears the weight while the other steps.
                    // Both are under the hips at initiation, both planted
                    // (one in the new footprint) through mid-action.
                    assert!(anchors >= 1);
                    if t == ticks {
                        assert_eq!(anchors, 2);
                    }
                    if t == ticks * 2 / 3 {
                        assert_eq!(anchors, 1);
                        assert!(points.boots.iter().all(|b| b.1 < 0.03));
                    }
                    if t == ticks {
                        key = points.hand + points.axis * 8.;
                    }
                }
                assert!(signatures.iter().all(|&s| key.distance(s) > 0.55));
                signatures.push(key);
            }
        }
    }
}

#[cfg(test)]
mod exchange_tests {
    use super::*;
    use lantern_vale::{trade::EXCHANGE, world::Point};
    fn at_counter(effect: Option<(Effect, u8)>) -> Pose {
        Pose {
            at: EXCHANGE,
            facing: Point::new(0., -1.),
            scale: 1.,
            action_subtick: 0.,
            locomotion: None,
            effect,
            phase: 0.,
        }
    }
    fn sample(rig: &Rig, school: School, pose: &Pose) -> ([Mat4; JOINTS], Landmarks) {
        let gait = pose.locomotion.unwrap_or_default();
        let form = forms::Form::for_pose(school, 0, pose, 0.64);
        rig.animate(school, 0.64, gait, pose.effect, pose.action_subtick, form)
    }
    #[test]
    fn sealed_paper_tracks_both_hands_and_bow_keeps_feet_planted() {
        let rig = Rig::read(&mut Data(MODEL));
        for school in School::ALL {
            let (standing, browse) = sample(&rig, school, &at_counter(None));
            let mut count = 0;
            let mut previous_hand = browse.hand;
            for ticks in (1..=26).rev() {
                let pose = at_counter(Some((Effect::Exchange, ticks)));
                let (m, marks) = sample(&rig, school, &pose);
                assert!(m.iter().all(|j| j.is_finite()));
                assert!(
                    marks.hand.distance(previous_hand) < 4.8,
                    "wrist jump at tick {ticks}"
                );
                previous_hand = marks.hand;
                for i in [8, 9] {
                    let ankle = rig.points[i] as usize;
                    let origin = rig.bones[ankle].inverse.inverse().w_axis.truncate();
                    let target = standing[ankle].transform_point3(origin);
                    assert!(m[ankle].transform_point3(origin).distance(target) * SCALE < 0.04);
                }
                if let Some([l, r]) = marks.receipt {
                    count += 1;
                    assert!(l.x > r.x && l.distance(r) < 9.);
                    if ticks == 13 {
                        assert!(marks.crown.y + 1.1 < browse.crown.y);
                        assert!(l.z > 10. && r.z > 10.);
                        assert!(marks.hand.distance(r) < 1.2);
                    }
                }
                if [1, 26].contains(&ticks) {
                    assert!(marks.receipt.is_none());
                    assert!(marks.hand.distance(browse.hand) < 0.02);
                }
            }
            assert!((15..=21).contains(&count));
        }
    }
    #[test]
    fn no_paper_on_idle_or_other_effects_and_no_gait_override() {
        let rig = Rig::read(&mut Data(MODEL));
        let school = School::MistFan;
        let (_, browse) = sample(&rig, school, &at_counter(None));
        assert!(browse.receipt.is_none() && browse.stow > 0.99);
        let mut far = at_counter(None);
        far.at = Point::new(0., 0.);
        let (_, idle) = sample(&rig, school, &far);
        assert_eq!(idle.stow, 0.);
        assert!(idle.hand.distance(browse.hand) > 3.);
        for event in [
            Effect::Heal,
            Effect::Strike,
            Effect::Guard,
            Effect::Dash,
            Effect::Art,
            Effect::Hurt,
            Effect::Parry,
            Effect::SecondArt,
        ] {
            let (_, m) = sample(&rig, school, &at_counter(Some((event, 5))));
            assert!(m.receipt.is_none());
        }
        let mut running = at_counter(None);
        running.locomotion = Some(super::super::super::motion::WalkMotion {
            blend: 1.,
            cycle: 0.34,
            run_cycle: 0.42,
            braking: 0.,
            ..Default::default()
        });
        let (run, _) = sample(&rig, school, &running);
        let (original, _) = rig.palette(0.64, 0.42, 1., None, school, 0);
        assert_eq!(run, original);
        for fx in [Effect::Heal, Effect::Exchange] {
            running.effect = Some((fx, 6));
            let (gesturing, _) = sample(&rig, school, &running);
            for slot in [8, 9] {
                let ankle = rig.points[slot] as usize;
                let bind = rig.bones[ankle].inverse.inverse().w_axis.truncate();
                let a = gesturing[ankle].transform_point3(bind);
                let b = run[ankle].transform_point3(bind);
                assert!(a.distance(b) * SCALE < 0.04);
            }
        }
    }
}

#[cfg(test)]
mod contacts_tests {
    use super::super::super::motion::{RUN_DISTANCE, RUN_TOUCHDOWN};
    use super::*;

    #[test]
    fn sole_stays_on_the_street_and_pushes_from_a_stationary_toe() {
        for low in [false, true] {
            let mut reader = Data(MODEL);
            let rig = Rig::read(&mut reader);
            let body = pieces(&mut reader, low, &rig);
            let shoes: Vec<_> = body
                .iter()
                .flat_map(|p| &p.skin)
                .filter(|v| v.fabric == 4)
                .collect();
            assert!(!shoes.is_empty());
            // Sample the entire curve, including its wrap and both legs.
            let mut previous = None;
            let mut planted = [None; 2];
            for i in 0..=144 {
                let t = i as f32 / 144.;
                let (m, marks) = rig.palette(0., t, 1., None, School::JadeBlade, 0);
                if let Some(y) = previous {
                    assert!(f32::abs(marks.hip.y - y) < 0.42, "hip pop at {t}");
                }
                previous = Some(marks.hip.y);
                for (leg, side) in [1., -1.].into_iter().enumerate() {
                    let phase = (t + 0.5 * leg as f32 - RUN_TOUCHDOWN).rem_euclid(1.);
                    let min = shoes
                        .iter()
                        .filter(|v| v.position.x * side > 0.)
                        .map(|v| v.deform(&m).0.y)
                        .fold(f32::INFINITY, f32::min);
                    assert!(min >= -0.025, "sunk sole {min} at {t}");
                    if phase <= 0.24 {
                        assert!(min <= 0.16, "floating sole {min} at {t} (low={low})");
                        if phase >= 0.06 {
                            let anchor = vec3(side * 3.65, 0.267, 4.602);
                            let foot = m[rig.points[8 + leg] as usize];
                            let z =
                                foot.transform_point3(anchor / SCALE).z * SCALE + t * RUN_DISTANCE;
                            let start = planted[leg].get_or_insert(z);
                            assert!(
                                (z - *start).abs() < 0.045,
                                "toe drift {} at {t}",
                                z - *start
                            );
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod wardrobe_tests {
    use super::super::tailoring::Tailor;
    use super::*;
    #[test]
    fn school_details_are_bounded_and_materials_stay_constant_per_face() {
        for low in [true, false] {
            let mut r = Data(MODEL);
            let rig = Rig::read(&mut r);
            let parts = pieces(&mut r, low, &rig);
            for p in &parts {
                for face in p.mesh.indices.chunks_exact(3) {
                    let tag = p.mesh.vertices[face[0] as usize].normal.w;
                    for i in face {
                        assert_eq!(p.mesh.vertices[*i as usize].normal.w, tag);
                    }
                }
            }
            let mut tailor = Tailor::new(low);
            for school in School::ALL {
                let mut count = 0;
                for action in [
                    None,
                    Some((Effect::SecondArt, 11)),
                    Some((Effect::Exchange, 13)),
                    Some((Effect::Parry, 4)),
                ] {
                    for i in 0..=8 {
                        let phase = i as f32 / 8.;
                        let (_, marks) = rig.palette(phase, phase, phase, action, school, 1);
                        count = tailor.check_batch(school, &marks);
                    }
                }
                eprintln!("Tailoring {school:?}, low={low}: {count} triangles");
            }
        }
    }
}
