//! Skeletal players and baked background figures. All assets are bundled.
#[path = "courier.rs"]
mod courier;
#[path = "iron.rs"]
mod iron;
#[path = "mob_costume.rs"]
mod mob_costume;
#[path = "sentinel.rs"]
mod sentinel;
#[path = "tailoring.rs"]
mod tailoring;
#[path = "villagers.rs"]
mod villagers;
#[path = "weapons.rs"]
mod weapons;
use super::{GOLD, motion::WalkMotion, pos};
use courier::{Courier, Landmarks};
use lantern_vale::{
    gear::Gear,
    world::{Effect, Point, School},
};
use macroquad::prelude::*;
use mob_costume::Costume;

pub enum Kind {
    Wayfarer(School, u8),
    SparringRival(School),
    IronWarden {
        warning: Option<lantern_vale::world::Telegraph>,
        id: usize,
    },
    Elder,
    Merchant,
    Worker,
    Keeper,
    VaultTender,
    Steward,
    Clerk,
    Postmaster,
    Innkeeper,
    Raider {
        role: Option<lantern_vale::world::RaiderRole>,
        warning: Option<lantern_vale::world::Telegraph>,
        recovery: Option<f32>,
    },
    Sentinel {
        warning: Option<lantern_vale::world::Telegraph>,
        cinder: bool,
    },
}
/// Exact world-space anchors from this frame's raider rig, never a
/// guessed path from the closest player or the server root.
#[derive(Clone, Copy)]
pub struct ReedSockets {
    pub grip: Vec3,
    pub tip: Vec3,
    pub chest: Vec3,
    pub across: Vec3,
}

pub struct Roster {
    reed: Option<ReedSockets>,
    stroke: Option<[Vec3; 2]>,
    shadow_rig: Option<[Vec3; 5]>,
    regalia: weapons::Regalia,
    wayfarer: Courier,
    linen: Vec<Mesh>,
    tailor: tailoring::Tailor,
    iron: iron::Iron,
    village: villagers::Village,
    economy: bool,
    reed_costume: Costume,
    sentinel: sentinel::Sentinel,
}

impl Roster {
    pub fn load(economy: bool) -> Self {
        Self {
            reed: None,
            stroke: None,
            shadow_rig: None,
            economy,
            reed_costume: Costume::load(economy),
            sentinel: sentinel::Sentinel::load(economy),
            regalia: weapons::Regalia::new(economy),
            wayfarer: Courier::load(economy),
            linen: super::post::traveling_linen(),
            tailor: tailoring::Tailor::load(economy),
            iron: iron::Iron::load(economy),
            village: villagers::Village::load(economy),
        }
    }
    pub fn draw(&mut self, kind: Kind, pose: Pose) {
        self.draw_with_gear(Gear::Traveler, kind, pose);
    }

    pub fn reed_sockets(&self) -> Option<ReedSockets> {
        self.reed
    }

    /// World-space held ends, or boot contacts for landing/stagger.
    /// NPCs and sheathed idle figures must never donate sockets.
    pub fn stroke(&self) -> Option<[Vec3; 2]> {
        self.stroke
    }

    /// World-space support points from the same deformation drawn this frame.
    pub fn shadow_rig(&self) -> Option<[Vec3; 5]> {
        self.shadow_rig
    }

    pub fn draw_with_gear(&mut self, gear: Gear, kind: Kind, pose: Pose) {
        self.draw_wearing(gear, false, kind, pose);
    }

    pub fn draw_wearing(&mut self, gear: Gear, ward: bool, kind: Kind, pose: Pose) {
        self.draw_person(gear, ward, false, kind, pose);
    }

    pub fn draw_person(&mut self, gear: Gear, ward: bool, linen: bool, kind: Kind, pose: Pose) {
        self.stroke = None;
        self.reed = None;
        self.shadow_rig = None;
        let angle = pose.facing.x.atan2(pose.facing.z);
        let time = get_time() as f32 + pose.phase;
        // The low-cost contact patch follows the deck, not the river under it.
        // Two feather rings reduce the hard sticker cutout without a second sun map.
        let deck = (834.0..956.0).contains(&pose.at.x);
        let p = pos(pose.at, if deck { 6.45 } else { 1.16 });
        let n = if self.economy { 9 } else { 14 };
        let layers: &[(f32, f32)] = if self.economy {
            &[(1.0, 0.21)]
        } else {
            &[(1.24, 0.10), (0.91, 0.13), (0.60, 0.13)]
        };
        for &(extent, opacity) in layers {
            let c = Color::new(0.049, 0.064, 0.085, opacity);
            let point = |i: usize| {
                let t = i as f32 * std::f32::consts::TAU / n as f32;
                p + vec3(t.cos() * 13.5, 0., t.sin() * 9.5) * pose.scale * extent
                    + vec3(1.8, 0., 2.3) * extent
            };
            for i in 0..n {
                draw_triangle_3d(p, point(i), point(i + 1), c);
            }
        }
        let transform = Mat4::from_scale_rotation_translation(
            Vec3::splat(pose.scale),
            Quat::from_rotation_y(angle),
            pos(
                pose.at,
                if (834.0..956.0).contains(&pose.at.x) {
                    6.4
                } else {
                    0.9
                },
            ),
        );
        // Push/pop around the meshes as a pair; the owned render context is used only on this frame thread.
        unsafe {
            get_internal_gl().quad_gl.push_model_matrix(transform);
        }
        match kind {
            Kind::Wayfarer(..) | Kind::SparringRival(_) => {
                let (school, combo) = match kind {
                    Kind::Wayfarer(school, combo) => (school, combo),
                    Kind::SparringRival(school) => (school, u8::from(pose.effect.is_some())),
                    _ => unreachable!(),
                };
                let points = self.wayfarer.draw(school, combo, &pose, time);
                let attack = matches!(
                    pose.effect,
                    Some((
                        Effect::Strike
                            | Effect::Art
                            | Effect::SecondArt
                            | Effect::Guard
                            | Effect::Parry
                            | Effect::Dash
                            | Effect::Hurt,
                        _
                    ))
                ) || (matches!(kind, Kind::Wayfarer(..))
                    && matches!(combo, 1 | 2)
                    && pose.effect.is_none()
                    && points.stow < 0.999);
                if gear == Gear::SilkSigil {
                    silk_sigil(&points, time, self.economy);
                }
                if school == School::MistFan {
                    self.tailor.draw(school, &points);
                }
                if ward {
                    ward_pendant(&points, time, self.economy);
                }
                let boots = points.boots;
                if matches!(kind, Kind::Wayfarer(..)) {
                    let chest = (points.shoulders[0] + points.shoulders[1]) * 0.5;
                    self.shadow_rig = Some(
                        [
                            boots[0].0,
                            boots[1].0,
                            points.hip,
                            chest,
                            chest.lerp(points.crown, 0.69),
                        ]
                        .map(|local| transform.transform_point3(local)),
                    );
                }
                self.regalia.equip(gear);
                let spine = points.spine;
                let equipment_attack = attack
                    && !(school == School::MistFan
                        && matches!(pose.effect, Some((Effect::Dash | Effect::Hurt, _))));
                let socket = school_geometry(
                    &mut self.regalia,
                    school,
                    points,
                    equipment_attack,
                    self.economy,
                );
                self.regalia.fitted_gear(spine);
                if linen {
                    let unit = Mat4::from_scale(Vec3::splat(24.));
                    let model = unit * spine * unit.inverse();
                    unsafe {
                        get_internal_gl().quad_gl.push_model_matrix(model);
                    }
                    for m in &self.linen {
                        draw_mesh(m);
                    }
                    unsafe {
                        get_internal_gl().quad_gl.pop_model_matrix();
                    }
                }
                self.regalia.draw();
                if attack && matches!(kind, Kind::Wayfarer(..)) && pose.effect.is_some() {
                    let pair = if matches!(pose.effect, Some((Effect::Dash | Effect::Hurt, _))) {
                        // Keep clearance, not the moving pivot's height. A
                        // loading heel and rising toe make different marks.
                        boots.map(|(p, gap)| vec3(p.x, gap, p.z))
                    } else {
                        socket
                    };
                    self.stroke = Some(pair.map(|p| transform.transform_point3(p)));
                }
                unsafe {
                    get_internal_gl().quad_gl.pop_model_matrix();
                }
                if !self.economy {
                    for (sole, clearance) in boots {
                        boot_contact(transform, sole, clearance, p.y + 0.02);
                    }
                }
                return;
            }
            Kind::Elder
            | Kind::Merchant
            | Kind::Worker
            | Kind::Keeper
            | Kind::VaultTender
            | Kind::Steward
            | Kind::Clerk
            | Kind::Postmaster
            | Kind::Innkeeper => {
                self.village.draw(kind, &pose, time);
                unsafe {
                    get_internal_gl().quad_gl.pop_model_matrix();
                }
                return;
            }
            Kind::IronWarden { warning, id } => {
                self.iron.draw(id, warning, &pose, time);
                unsafe {
                    get_internal_gl().quad_gl.pop_model_matrix();
                }
                return;
            }
            Kind::Sentinel { warning, cinder } => {
                self.sentinel.draw(warning, &pose, time, cinder);
                unsafe {
                    get_internal_gl().quad_gl.pop_model_matrix();
                }
                return;
            }
            Kind::Raider {
                role,
                warning,
                recovery,
            } => {
                let local = self.reed_costume.draw(role, warning, recovery, &pose, time);
                self.reed = role.map(|_| ReedSockets {
                    grip: transform.transform_point3(local.grip),
                    tip: transform.transform_point3(local.tip),
                    chest: transform.transform_point3(local.chest),
                    across: transform
                        .transform_vector3(local.across)
                        .normalize_or(Vec3::X),
                });
                unsafe {
                    get_internal_gl().quad_gl.pop_model_matrix();
                }
                return;
            }
        }
    }
}

impl Roster {
    /// A short-lived visual only: no lock, nameplate, collision or reward.
    pub(super) fn fallen(
        &mut self,
        e: &lantern_vale::world::Foe,
        yaw: f32,
        phase: f32,
        opacity: f32,
    ) {
        let size = if e.boss { 1.35 } else { 1. };
        let y = if (834.0..956.0).contains(&e.at.x) {
            6.4
        } else {
            0.9
        };
        let transform = Mat4::from_scale_rotation_translation(
            Vec3::splat(size),
            Quat::from_rotation_y(yaw),
            pos(e.at, y),
        );
        // Reuse the normal actor material and reset per-vertex alpha on
        // every live pose, even for another instance of this same role.
        unsafe {
            get_internal_gl().quad_gl.push_model_matrix(transform);
        }
        if e.boss {
            self.iron.fallen(phase, opacity);
        } else if let Some(role) = e.raider_role() {
            self.reed_costume.fallen(role, phase, opacity);
        }
        unsafe {
            get_internal_gl().quad_gl.pop_model_matrix();
        }
    }
}
pub struct Pose {
    pub at: Point,
    pub facing: Point,
    pub scale: f32,
    pub phase: f32,
    pub locomotion: Option<WalkMotion>,
    /// Viewer elapsed time within the current authoritative action key.
    pub action_subtick: f32,
    pub effect: Option<(Effect, u8)>,
}

// Brass and dark stone, fixed to the moving torso rather than a HUD
// attachment or skin swap. The short cord cannot swing through the robe.
fn ward_pendant(marks: &Landmarks, time: f32, low: bool) {
    let chest = |x, y, z| marks.spine.transform_point3(vec3(x, y, z) / 24.) * 24.;
    let knot_x = (time * 4.8).sin() * 0.10;
    let cord = Color::new(0.34, 0.19, 0.09, 1.);
    let metal = Color::new(0.76, 0.48, 0.25, 1.);
    let cut = Color::new(0.92, 0.70, 0.36, 1.);
    let inlay = Color::new(0.16, 0.33, 0.30, 1.);
    let knot = chest(knot_x, 26.70, 5.31);
    for side in [-1., 1.] {
        let midpoint = chest(side * 1.76, 29.20, 4.65);
        seam(chest(side * 2.26, 31.15, 3.15), midpoint, cord);
        seam(midpoint, knot, cord);
    }
    let contour = [(0., 1.14), (0.92, 0.), (0., -1.21), (-0.92, 0.)];
    for i in 0..contour.len() {
        let (x, y) = contour[i];
        let (q, r) = contour[(i + 1) % contour.len()];
        let p = |x: f32, y: f32, z| chest(x + knot_x, y + 25.52, z);
        let a = p(x, y, 5.28);
        let b = p(q, r, 5.28);
        draw_triangle_3d(p(0., 0., 5.82), a, b, if i % 2 == 0 { metal } else { cut });
        draw_triangle_3d(
            p(0., 0., 5.86),
            p(x * 0.64, y * 0.64, 5.53),
            p(q * 0.64, r * 0.64, 5.53),
            inlay,
        );
        if !low {
            seam(a, b, cut);
        }
    }
}

// Bronze knot sewn to the moving back panel. The streamed bone carries
// the clasp and split school ribbons through casting and recoil.
/// Two brass stamped tiles, threaded to the back of the sash. Bind the focal
/// geometry to the spine instead of the world so it follows every school form.
fn silk_sigil(marks: &Landmarks, time: f32, low: bool) {
    let anchor = |x, y, z| marks.spine.transform_point3(vec3(x, y, z) / 24.) * 24.;
    let brass = Color::new(0.53, 0.34, 0.13, 1.);
    let edge = Color::new(0.90, 0.69, 0.34, 1.);
    let lacquer = Color::new(0.29, 0.105, 0.073, 1.);
    let silk = Color::new(0.56, 0.245, 0.18, 1.);
    let bias = (time * 5.8).sin() * 0.2;
    for (j, side) in [-1., 1.].into_iter().enumerate() {
        let x = -2.9 + side * 1.16;
        let y = 23. - j as f32 * 0.65;
        let pt = |xoff: f32, yoff: f32, zoff: f32| anchor(x + xoff, y + yoff, zoff + 4.92);
        let a = pt(-0.96, 1.0, 0.);
        let b = pt(0.96, 1.0, 0.);
        let c = pt(0.87 + bias, -1.34, 0.52);
        let d = pt(-0.87 + bias, -1.34, 0.52);
        draw_triangle_3d(a, b, c, brass);
        draw_triangle_3d(a, c, d, lacquer);
        seam(a, b, edge);
        seam(b, c, edge);
        seam(a, pt(-0.42, 2.21, -0.34), silk);
        seam(b, pt(0.42, 2.21, -0.34), silk);
        if !low {
            draw_triangle_3d(
                pt(0., 0.53, 0.20),
                pt(-0.44, -0.04, 0.3),
                pt(0.36, -0.04, 0.3),
                edge,
            );
            seam(d, pt(-0.57 + bias, -2.01, 0.61), silk);
            seam(c, pt(0.73 + bias, -2.01, 0.66), silk);
        }
    }
}

// A paper acknowledgement, never an item or a copy of the trade terms.
// Both palms drive the width, roll and lift of this folded, corded packet.
fn folded_receipt([left, right]: [Vec3; 2], low: bool) {
    let across = left - right;
    let span = across.length();
    if span < 0.18 {
        return;
    }
    let mid = (left + right) * 0.5 - Vec3::Z * 0.21;
    let x = across / span;
    let z = x.cross(vec3(0., 0.87, -0.49)).normalize_or(Vec3::Z);
    let y = z.cross(x);
    let p = |u: f32, v: f32, w: f32| mid + (x * u + y * v + z * w) * (span * 0.5);
    let ink = Color::new(0.37, 0.19, 0.12, 1.);
    let red = Color::new(0.63, 0.13, 0.06, 1.);
    let paper = Color::new(0.9, 0.78, 0.55, 1.);
    let edge = Color::new(0.73, 0.50, 0.3, 1.);
    let quad = |a, b, c, d, col| {
        draw_triangle_3d(a, b, c, col);
        draw_triangle_3d(c, d, a, col)
    };
    for s in [-1., 1.] {
        quad(
            p(-1., -0.54, s * 0.095),
            p(1., -0.54, s * 0.095),
            p(1., 0.65, s * 0.095),
            p(-1., 0.65, s * 0.095),
            paper,
        );
        let h = if s < 0. { -0.54 } else { 0.65 };
        quad(
            p(-1., h, -0.095),
            p(1., h, -0.095),
            p(1., h, 0.095),
            p(-1., h, 0.095),
            edge,
        );
        quad(
            p(s, -0.54, -0.095),
            p(s, 0.65, -0.095),
            p(s, 0.65, 0.095),
            p(s, -0.54, 0.095),
            ink,
        );
        quad(
            p(-1.01, 0.077, s * 0.12),
            p(1.01, 0.077, s * 0.12),
            p(1.01, -0.058, s * 0.12),
            p(-1.01, -0.058, s * 0.12),
            red,
        );
        quad(
            p(-0.073, 0.66, s * 0.13),
            p(0.073, 0.66, s * 0.13),
            p(0.073, -0.56, s * 0.13),
            p(-0.073, -0.56, s * 0.13),
            red,
        );
    }
    draw_triangle_3d(
        p(-1., 0.655, 0.122),
        p(1., 0.655, 0.122),
        p(0., -0.06, 0.141),
        edge,
    );
    draw_triangle_3d(
        p(-1., 0.655, 0.145),
        p(1., 0.655, 0.145),
        p(0., 0.008, 0.169),
        paper,
    );
    for (s, c, d) in [(0.25, red, 0.181), (0.13, GOLD, 0.21)] {
        quad(p(-s, 0., d), p(0., s, d), p(s, 0., d), p(0., -s, d), c);
    }
    if !low {
        for side in [-1., 1.] {
            let a = p(0., -0.08, 0.19);
            let b = p(side * 0.23, -0.67, 0.28);
            quad(a, b, b + x * span * 0.026, a + x * span * 0.024, red);
            seam(
                p(-0.92, 0.61, side * 0.166),
                p(0.92, 0.61, side * 0.166),
                ink,
            );
        }
    }
}

fn school_geometry(
    metal: &mut weapons::Regalia,
    school: School,
    marks: Landmarks,
    attack: bool,
    low: bool,
) -> [Vec3; 2] {
    debug_assert!(marks.crown.is_finite());

    if let Some(palms) = marks.receipt {
        folded_receipt(palms, low);
    }
    let back = |p: Vec3| marks.spine.transform_point3(p / 24.) * 24.;
    let colour = |r, g, b| Color::new(r, g, b, 1.);
    match school {
        School::JadeBlade => {
            // The case rides the belt. Its suspension takes less of the
            // pelvic roll than its mouth, instead of behaving like a rigid
            // extension of the leg or remaining fixed in the camera frame.
            let home = marks.hip + marks.belt * vec3(4.55, 1.6, 0.5);
            let sheath =
                Quat::IDENTITY.slerp(marks.belt, 0.61) * vec3(3.05, -14., -15.).normalize();
            let (base, direction) = if attack {
                let stow = marks.stow.clamp(0., 1.);
                let active = marks.axis.normalize_or(Vec3::Z);
                let turn = Quat::from_rotation_arc(active, sheath);
                (
                    (marks.hand + active * 2.).lerp(home, stow),
                    Quat::IDENTITY.slerp(turn, stow) * active,
                )
            } else {
                (home, sheath)
            };
            let tip = base + direction * 23.;
            let drawn = attack && marks.stow < 0.92;
            let roll = if drawn { marks.fan_wing } else { Vec3::X };
            metal.jade(home, sheath, base, direction, roll, drawn);
            [base, tip]
        }
        School::MistFan => {
            let home = back(vec3(-3.81, 23.5, -5.55));
            let ready = if attack {
                1. - marks.stow.clamp(0., 1.)
            } else {
                0.
            };
            let grip = home.lerp(marks.hand, ready);
            // The grip, limbs and bow plane all ride the same spine as
            // the quiver until the right hand takes the load.
            let rack = marks
                .spine
                .transform_vector3(vec3(-0.47, 0.87, 0.15))
                .normalize();
            let limb = rack.lerp(marks.axis, ready).normalize_or(rack);
            let row = marks
                .spine
                .transform_vector3(Vec3::Z)
                .lerp(marks.fan_wing, ready);
            metal.quiver(marks.spine);
            metal.horn_bow(grip, limb, row, ready * marks.fan_open, marks.draw_hand)
        }
        School::StoneStaff => {
            let root = marks.hand.lerp(back(vec3(-1.64, 22.86, -3.82)), marks.stow);
            let axis = if attack {
                marks.axis
            } else {
                marks
                    .axis
                    .lerp(
                        (back(vec3(-10.42, 42.76, -4.26)) - back(vec3(-1.64, 22.86, -3.82)))
                            .normalize(),
                        marks.stow,
                    )
                    .normalize()
            };
            if marks.stow > 0.98 {
                // A short leather keeper passes over the carried bundle.
                let a = back(vec3(-5.76, 30.9, -3.01));
                let b = root + axis * 7.64 - Vec3::Z * 1.16;
                let c = back(vec3(-1.44, 28.2, -2.9));
                for (l, r) in [(a, b), (b, c)] {
                    let w = Vec3::Y * 1.16;
                    draw_triangle_3d(l, r, l + w, colour(0.30, 0.16, 0.106));
                    draw_triangle_3d(r, r + w, l + w, colour(0.41, 0.24, 0.14));
                    seam(l + w, r + w, GOLD);
                }
            }
            let axis = if attack {
                axis
            } else {
                weapons::resting_staff_axis(root.y, axis)
            };
            metal.hardwood_staff(root, axis);
            let axis = axis.normalize_or(Vec3::Y);
            [
                root + axis * weapons::STAFF_ENDS.0,
                root + axis * weapons::STAFF_ENDS.1,
            ]
        }
    }
}

/// Small opacity falloff centered on the animated sole, not on the actor root.
fn boot_contact(transform: Mat4, sole: Vec3, clearance: f32, y: f32) {
    let alpha = 0.27 * (1. - clearance / 3.2).clamp(0., 1.);
    if alpha < 0.012 {
        return;
    }
    const INDICES: [u16; 24] = [
        0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 5, 0, 5, 6, 0, 6, 7, 0, 7, 8, 0, 8, 1,
    ];
    const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
    const RING: [(f32, f32); 9] = [
        (0., 0.),
        (1., 0.),
        (D, D),
        (0., 1.),
        (-D, D),
        (-1., 0.),
        (-D, -D),
        (0., -1.),
        (D, -D),
    ];
    let vertices: [Vertex; 9] = std::array::from_fn(|i| {
        let (x, z) = RING[i];
        let mut ground = transform.transform_point3(sole + vec3(x * 3.25, 0., z * 5.6));
        ground.y = y;
        let shade = Color::new(0.046, 0.053, 0.068, if i == 0 { alpha } else { 0. });
        let mut v = Vertex::new2(ground, Vec2::ZERO, shade);
        v.normal = Vec3::Y.extend(-21.);
        v
    });
    // Both fans are a handful of stack vertices sharing the current triangle pass.
    unsafe {
        let ctx = get_internal_gl();
        ctx.quad_gl.texture(None);
        ctx.quad_gl.draw_mode(DrawMode::Triangles);
        ctx.quad_gl.geometry(&vertices, &INDICES);
    }
}

// The active scene material is a triangle pipeline, including on Low.
// Submit trim as narrow geometry so switching quality cannot scramble
// index triples by interleaving independent line pairs. This keeps the
// same vertex format and lets the rest of the costume share its batch.
fn seam(a: Vec3, b: Vec3, color: Color) {
    let d = (b - a).normalize_or_zero();
    let pole = if d.y.abs() < 0.87 { Vec3::Y } else { Vec3::X };
    let edge = (pole - d * pole.dot(d)).normalize_or_zero() * 0.072;
    draw_triangle_3d(a - edge, b - edge, b + edge, color);
    draw_triangle_3d(a - edge, b + edge, a + edge, color);
}

fn draw_triangle_3d(a: Vec3, b: Vec3, c: Vec3, color: Color) {
    let vertices = [a, b, c].map(|p| Vertex::new2(p, Vec2::ZERO, color));
    emit_triangle(vertices);
}
fn emit_triangle(vertices: [Vertex; 3]) {
    // Macroquad uses this same bounded geometry entry point for draw_mesh.
    unsafe {
        let ctx = get_internal_gl();
        ctx.quad_gl.texture(None);
        ctx.quad_gl.draw_mode(DrawMode::Triangles);
        ctx.quad_gl.geometry(&vertices, &[0, 1, 2]);
    }
}
