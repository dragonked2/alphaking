//! One bounded transparent batch of combat marks. The server owns every
//! effect and its duration. This pass only animates the ink between ticks;
//! enemy telegraphs are painted separately, after us, with the depth intact.
#[path = "combat_brush.rs"]
mod combat_brush;
#[path = "reed_exchange.rs"]
mod reed_exchange;
use super::pos;
use combat_brush::Wake;
use lantern_vale::gear::Gear;
use lantern_vale::world::{
    AttackKind, CastTrace, Effect, Foe, Hero, MAX_PLAYERS, Point, RaiderRole, School, TICK,
};
use macroquad::prelude::*;
use reed_exchange::Cadence;
use std::{
    cell::OnceCell,
    f32::consts::{PI, TAU},
};

const IVORY: Color = Color::new(0.94, 0.87, 0.76, 1.);
const JADE: Color = Color::new(0.32, 0.66, 0.52, 1.);
const MIST: Color = Color::new(0.45, 0.62, 0.70, 1.);
const PEARL: Color = Color::new(0.68, 0.65, 0.76, 1.);
const BRONZE: Color = Color::new(0.79, 0.60, 0.39, 1.);
const DUST: Color = Color::new(0.65, 0.54, 0.42, 1.);
const SHAFT: Color = Color::new(0.53, 0.42, 0.31, 1.);
const GUIDE_MARKS: usize = 24;
// Guide marks consume reserved impact slots, not extra renderer capacity.
const QUADS: usize = 600;
const IMPACTS: usize = 72 + GUIDE_MARKS;
const LOCAL: usize = 160;

fn radial(theta: f32) -> Vec3 {
    vec3(theta.sin(), 0., theta.cos())
}
fn alpha(color: Color, value: f32) -> Color {
    Color::new(color.r, color.g, color.b, value.clamp(0., 1.))
}
fn arch(t: f32) -> f32 {
    4. * t * (1. - t)
}

// Premultiplied core, a subdued coloured skirt and the slender reflected
// thread beside the spine. A single profile needs no extra texture, scene
// colour sample, framebuffer copy or full-screen blur.
fn ink_material() -> Option<Material> {
    use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Comparison, Equation};
    let params = MaterialParams {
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
    };
    load_material(
        ShaderSource::Glsl {
            vertex: r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
uniform mat4 Model;
uniform mat4 Projection;
varying lowp vec4 pigment;
varying mediump float edge;
varying lowp float earth;
void main(){
    gl_Position=Projection*Model*vec4(position,1.);
    pigment=color0/255.;
    edge=texcoord.x;
    earth=texcoord.y;
}
"#,
            fragment: r#"#version 100
precision mediump float;
varying lowp vec4 pigment;
varying mediump float edge;
varying lowp float earth;
void main(){
    float d=abs(edge);
    if(earth>.5){
        float dust=pigment.a*(1.-d*d);
        gl_FragColor=vec4(pigment.rgb*dust,dust);
        return;
    }
    float ribbon=clamp(d,0.,1.);
    float spine=1.-smoothstep(.003,.126,ribbon);
    float bevel=1.-smoothstep(.02,.058,abs(ribbon-.325));
    float body=(1.-ribbon)*(1.-ribbon);
    // Let the bright metallic lip read through contrast, not additive
    // light. Broad colored skirts now composite as an air-pressure film.
    float a=pigment.a*(.028+.36*body+.51*spine+.08*bevel);
    vec3 steel=mix(vec3(.87,.905,.92),vec3(.93,.895,.82),clamp(pigment.r-pigment.b+.45,.0,1.));
    vec3 c=mix(pigment.rgb,steel,.34*spine+.10*bevel);
    gl_FragColor=vec4(c*a,a);
}
"#,
        },
        params,
    )
    .map_err(|e| eprintln!("Using plain combat trails: {e:?}"))
    .ok()
}

struct Cursor {
    wake: Wake,
    contact: [Option<(Vec3, f32)>; 2],
    id: u64,
    effect: Effect,
    ticks: u8,
    fraction: f32,
    active: bool,
}

#[derive(Clone, Copy)]
struct Fall {
    at: Point,
    yaw: f32,
    elapsed: f32,
    drawn: bool,
}

fn ease(t: f32) -> f32 {
    let p = t.clamp(0., 1.);
    p * p * (3. - 2. * p)
}

pub struct FightFx {
    mesh: Mesh,
    material: OnceCell<Option<Material>>,
    clocks: Vec<Cursor>,
    falls: [Option<Fall>; 16],
    cadences: [Option<Cadence>; 16],
    bodies: u8,
    limit: usize,
    focus: Option<u64>,
    remote_budget: usize,
    pub quiet: bool,
}

impl FightFx {
    pub fn new() -> Self {
        Self {
            mesh: Mesh {
                vertices: Vec::with_capacity(4 * QUADS),
                indices: Vec::with_capacity(6 * QUADS),
                texture: None,
            },
            material: OnceCell::new(),
            clocks: Vec::with_capacity(MAX_PLAYERS),
            falls: [None; 16],
            cadences: [None; 16],
            bodies: 0,
            limit: IMPACTS,
            focus: None,
            remote_budget: LOCAL,
            quiet: false,
        }
    }
    pub fn begin(&mut self, dt: f32, focus: Option<u64>, players: usize) {
        self.mesh.vertices.clear();
        self.mesh.indices.clear();
        self.focus = focus;
        self.bodies = 0;
        for slot in &mut self.falls {
            if let Some(fall) = slot {
                if fall.drawn {
                    fall.elapsed += dt.max(0.);
                    fall.drawn = false;
                } else {
                    *slot = None;
                }
            }
        }
        for slot in &mut self.cadences {
            if let Some(c) = slot {
                if c.seen {
                    c.sub = (c.sub + dt.max(0.) / TICK).min(0.92);
                    c.seen = false;
                } else {
                    *slot = None;
                }
            }
        }
        self.limit = IMPACTS;
        self.remote_budget =
            (QUADS - IMPACTS - LOCAL) / players.saturating_sub(usize::from(focus.is_some())).max(1);
        self.clocks.retain(|c| c.active);
        for c in &mut self.clocks {
            c.active = false;
            c.fraction = (c.fraction + dt.max(0.) / TICK).min(0.96);
        }
    }
    /// Local intent markers, batched together with the existing ground ink.
    /// No path decoration outside the active route or through opaque geometry.
    pub fn guide(
        &mut self,
        destination: Option<Point>,
        next_leg: Option<(Point, Point)>,
        focus: Option<(Point, bool, bool)>,
        time: f32,
        low: bool,
    ) {
        // Separate reserved slots keep the old combat budget intact.
        let old_limit = self.limit;
        self.limit = (self.mesh.indices.len() / 6 + GUIDE_MARKS).min(old_limit);
        if let Some(at) = destination {
            let breathe = if self.quiet {
                0.
            } else {
                0.5 + 0.5 * (time * (TAU * 57. / 90.)).sin()
            };
            let p = pos(at, 2.45);
            let radius = 7.6 + 0.85 * breathe;
            let corners = [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z];
            for i in 0..4 {
                let a = corners[i];
                let b = corners[(i + 1) % 4];
                self.quad(
                    [
                        p + a * radius,
                        p + b * radius,
                        p + b * (radius - 1.65),
                        p + a * (radius - 1.65),
                    ],
                    IVORY,
                    [0.88, 0.88, 0.44, 0.44],
                    [0., 0., 0.70, 0.70],
                );
            }
        }
        if let Some((at, to)) = next_leg {
            let forward = vec3(to.x - at.x, 0., to.z - at.z).normalize_or_zero();
            if forward != Vec3::ZERO {
                let side = forward.cross(Vec3::Y);
                let p = pos(at, 2.40);
                for side in [-side, side] {
                    self.quad(
                        [
                            p + side * 4.7 - forward * 3.,
                            p + forward * 3.9,
                            p + forward * 1.55,
                            p + side * 3.85 - forward * 4.,
                        ],
                        JADE,
                        [0.44, 0.86, 0.66, 0.35],
                        [0., 0., 0., 0.72],
                    );
                }
            }
        }
        if let Some((at, boss, automatic)) = focus {
            let p = pos(at, 2.5);
            let radius = if boss { 16.4 } else { 11.2 };
            let width = if boss { 2.0 } else { 1.65 };
            let pigment = if automatic { JADE } else { IVORY };
            let count = if low { 2 } else { 4 };
            for corner in 0..4 {
                let yaw = corner as f32 * PI * 0.5;
                for i in 0..count {
                    let u = i as f32 / count as f32;
                    let v = (i + 1) as f32 / count as f32;
                    let a = radial(yaw + (u - 0.5) * 0.89);
                    let b = radial(yaw + (v - 0.5) * 0.89);
                    let fade = |t: f32| 0.40 + 0.51 * arch(t);
                    self.quad(
                        [
                            p + a * radius,
                            p + b * radius,
                            p + b * (radius - width),
                            p + a * (radius - width),
                        ],
                        pigment,
                        [fade(u), fade(v), 0.38 * fade(v), 0.38 * fade(u)],
                        [0., 0., 0.72, 0.72],
                    );
                }
            }
        }
        self.limit = old_limit;
    }

    fn phase(&mut self, h: &Hero, fx: Effect) -> f32 {
        let mut fraction = 0.;
        if let Some(c) = self.clocks.iter_mut().find(|c| c.id == h.id) {
            if c.effect != fx || h.effect_ticks > c.ticks {
                c.wake = Wake::default();
                c.contact = [None; 2];
            }
            if c.effect != fx || c.ticks != h.effect_ticks {
                c.effect = fx;
                c.ticks = h.effect_ticks;
                c.fraction = 0.;
            }
            c.active = true;
            fraction = c.fraction;
        } else if self.clocks.len() < MAX_PLAYERS {
            self.clocks.push(Cursor {
                id: h.id,
                wake: Wake::default(),
                contact: [None; 2],
                effect: fx,
                ticks: h.effect_ticks,
                active: true,
                fraction: 0.,
            });
        }
        let life = if fx == Effect::SecondArt { 12. } else { 8. };
        (1. - (h.effect_ticks as f32 - fraction) / life).clamp(0., 1.)
    }
    /// True iff the caller must rebind the scene material. On an unsupported
    /// shader backend the same strokes retain vertex alpha and the existing
    /// unlit scene marker; the fallback does not switch pipelines.
    pub fn draw(&self) -> bool {
        // Compile on the first world frame rather than delaying a first hit.
        let material = self.material.get_or_init(ink_material);
        if self.mesh.indices.is_empty() {
            return false;
        }
        if let Some(mat) = material {
            gl_use_material(mat);
        }
        draw_mesh(&self.mesh);
        material.is_some()
    }
    fn quad(&mut self, positions: [Vec3; 4], pigment: Color, opacity: [f32; 4], edge: [f32; 4]) {
        if self.mesh.indices.len() >= self.limit.min(QUADS) * 6 {
            return;
        }
        let start = self.mesh.vertices.len() as u16;
        for i in 0..4 {
            self.mesh.vertices.push(Vertex {
                position: positions[i],
                uv: vec2(edge[i], 0.),
                color: alpha(pigment, opacity[i]).into(),
                normal: vec4(0., 1., 0., -21.),
            });
        }
        self.mesh
            .indices
            .extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    }

    /// Two joined half-strips. Both the width and the ink taper off at the
    /// tips; centreline alpha remains available under the fallback shader.
    fn brush(
        &mut self,
        n: usize,
        color: Color,
        opacity: f32,
        sample: impl Fn(f32) -> (Vec3, Vec3),
    ) {
        if self.mesh.indices.len() + 12 * n > self.limit.min(QUADS) * 6 {
            return;
        }
        if n == 1 {
            // Both tapered ends have zero width and alpha. Using just
            // those ends collapsed every short rune to two invisible
            // lines. Split at its actual crest in the same two quads.
            let start = sample(0.).0;
            let (mid, width) = sample(0.5);
            let end = sample(1.).0;
            for sign in [-1., 1.] {
                self.quad(
                    [mid, start, mid + width * sign, end],
                    color,
                    [opacity, 0., 0., 0.],
                    [0., 0., sign, 0.],
                );
            }
            return;
        }
        let mut prev = (sample(0.).0, Vec3::ZERO);
        let mut a = 0.;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let (p, w) = sample(t);
            let next = (p, w * arch(t).sqrt());
            let b = opacity * (arch(t) * 2.4).min(1.);
            let (q, v) = prev;
            self.quad(
                [q, q - v, p - next.1, p],
                color,
                [a, 0., 0., b],
                [0., -1., -1., 0.],
            );
            self.quad(
                [q, p, p + next.1, q + v],
                color,
                [a, b, 0., 0.],
                [0., 0., 1., 1.],
            );
            prev = next;
            a = b;
        }
    }
    fn sweep(
        &mut self,
        base: Vec3,
        yaw: f32,
        span: f32,
        radius: f32,
        rise: f32,
        width: f32,
        color: Color,
        opacity: f32,
        n: usize,
    ) {
        self.brush(n, color, opacity, |t| {
            let axis = radial(yaw + (t - 0.5) * span);
            let p = base + axis * (radius + width * (t - 0.5) * 0.45) + Vec3::Y * rise * (t - 0.5);
            (p, (axis * 0.80 + Vec3::Y * 0.57) * width)
        })
    }
    fn sparks(&mut self, at: Vec3, yaw: f32, t: f32, n: usize, color: Color, energy: f32) {
        if self.quiet {
            return;
        }
        for i in 0..n {
            let dir = radial(yaw + i as f32 * 2.399964);
            let out = vec3(dir.z, 0., -dir.x);
            let speed = 10. + (i * 7 % 13) as f32;
            let up = 7. + (i * 3 % 11) as f32;
            let tip = at + dir * (6. + speed * t) + Vec3::Y * (up * t - 13. * t * t);
            let streak = (dir * speed + Vec3::Y * (up - 26. * t)) * (0.20 + 0.18 * (1. - t));
            let side = (out + Vec3::Y) * (0.65 + 0.28 * (i % 3) as f32);
            let p = tip - streak * 0.26;
            self.quad(
                [tip - streak, p - side, tip, p + side],
                color,
                [0., energy * 0.7, energy, energy * 0.65],
                [1., 0.3, 0., 0.4],
            );
        }
    }
    /// Compact radial flecks, just above the surface. Both ends of these
    /// strokes fall to ground; the bright phase is tied to the landing.
    fn ground_chips(
        &mut self,
        centre: Vec3,
        yaw: f32,
        age: f32,
        low: bool,
        strength: f32,
        tint: Color,
    ) {
        if self.quiet {
            return;
        }
        let intensity = arch(age) * strength;
        for i in 0..if low { 5 } else { 10 } {
            let dir = radial(yaw + i as f32 * 2.399964);
            let side = vec3(-dir.z, 0., dir.x);
            let radius = 4. + (13. + (i * 7 % 11) as f32) * age;
            let rise = 2. + (i % 4) as f32;
            let top = centre + dir * radius + Vec3::Y * (arch(age) * rise);
            let a = top - dir * 4. - Vec3::Y * 1.8;
            let b = top + dir * 3. - Vec3::Y;
            self.quad(
                [a, top - side, b, top + side],
                if i % 3 == 0 { tint } else { DUST },
                [0., intensity, 0., intensity * 0.74],
                [1., 0., 1., 0.],
            );
        }
    }

    pub fn reset(&mut self) {
        self.clocks.clear();
        self.cadences.fill(None);
        self.falls.fill(None);
        self.mesh.vertices.clear();
        self.mesh.indices.clear();
    }

    /// Start only from a real, recent lethal hit. Once the body is gone,
    /// even a stalled packet with hit=1 cannot keep replaying the fall.
    fn departure(&mut self, e: &Foe, tracker: Point) -> Option<(f32, f32, f32)> {
        let slot = self.falls.get_mut(e.id)?;
        if e.hp != 0 || e.last_hit == 0 || (!e.boss && e.raider_role().is_none()) {
            *slot = None;
            return None;
        }
        if slot.is_some_and(|f| f.at != e.at) {
            *slot = None;
        }
        if slot.is_none() && e.hit == 0 {
            return None;
        }
        let fall = slot.get_or_insert_with(|| Fall {
            at: e.at,
            yaw: (tracker.x - e.at.x).atan2(tracker.z - e.at.z),
            elapsed: 5_u8.saturating_sub(e.hit) as f32 * TICK,
            drawn: true,
        });
        fall.drawn = true;
        let duration = if self.quiet {
            0.38
        } else if e.boss {
            1.12
        } else {
            0.77
        };
        let t = fall.elapsed / duration;
        if t >= 1. {
            if e.hit == 0 {
                *slot = None;
            }
            return None;
        }
        let phase = if self.quiet { 0.71 } else { t };
        let fade = 1.
            - ease(
                (t - if self.quiet { 0.32 } else { 0.72 }) / if self.quiet { 0.68 } else { 0.28 },
            );
        Some((fall.yaw, phase, fade))
    }

    pub fn fallen(
        &mut self,
        e: &Foe,
        tracker: Point,
        roster: &mut super::humans::Roster,
        low: bool,
    ) {
        let Some((yaw, phase, opacity)) = self.departure(e, tracker) else {
            return;
        };
        // A whole Mist Fan pack can fall on the same tick. Bound the
        // geometry, but keep the readable final contact for every one.
        self.defeat(e, low);
        if (self.bodies >= if low { 3 } else { 6 }) && !e.boss {
            return;
        }
        self.bodies += 1;
        roster.fallen(e, yaw, phase, opacity);
        if !self.quiet && (0.36..0.82).contains(&phase) {
            let dust = (phase - 0.36) / 0.46;
            self.grit(
                pos(e.at, 2.0),
                e.id as f32,
                dust,
                low,
                e.boss,
                0.9 * opacity,
            );
        }
    }

    /// Unlit grains use the same batch but not the bright centreline of
    /// a skill stroke. Dust stays below the shin and clears the telegraph.
    fn grit(&mut self, at: Vec3, seed: f32, t: f32, low: bool, heavy: bool, strength: f32) {
        let amount = if low { 5 } else { 9 };
        for i in 0..amount {
            if self.mesh.indices.len() >= self.limit.min(QUADS) * 6 {
                break;
            }
            let dir = radial(seed + i as f32 * 2.399964);
            let side = vec3(dir.z, 0., -dir.x);
            let size = if heavy { 1.38 } else { 1. };
            let r = (4. + (10. + (i % 5) as f32 * 2.3) * (1. - (1. - t).powi(2))) * size;
            let rise = (2. + (i % 4) as f32 * 0.72) * arch(t);
            let p = at + dir * r + Vec3::Y * rise;
            let w = side * (2.3 + 1.7 * t) * size;
            let h = Vec3::Y * (1.32 + 1.7 * t) + dir * 2.1;
            let power = strength * arch(t);
            self.quad(
                [p - w, p - h, p + w, p + h],
                if i % 2 == 0 {
                    Color::new(0.42, 0.31, 0.21, 1.)
                } else {
                    Color::new(0.69, 0.55, 0.38, 1.)
                },
                [0., power * 0.79, 0., power * 0.47],
                [1., 0., -1., 0.],
            );
            let start = self.mesh.vertices.len() - 4;
            for v in &mut self.mesh.vertices[start..] {
                v.uv.y = 1.;
            }
        }
    }

    /// The vault's separate rig handles its fall; only the live final
    /// hit shares our bounded contact batch, not our generic body queue.
    pub fn vault_defeat(&mut self, e: &Foe, low: bool) {
        if e.vault && e.hit > 0 {
            self.defeat(e, low);
        }
    }

    fn defeat(&mut self, e: &Foe, low: bool) {
        if e.hp != 0
            || e.hit == 0
            || e.last_hit == 0
            || (!e.vault && !e.boss && e.raider_role().is_none())
        {
            return;
        }
        self.limit = IMPACTS;
        let t = (1. - e.hit as f32 / 5.).clamp(0., 1.);
        let force = (1. - t).powi(2) * if self.quiet { 0.42 } else { 0.93 };
        let centre = pos(e.at, if e.boss { 33. } else { 23. });
        let dir = radial(e.id as f32 * 2.4 + 0.59);
        let along = dir * (if e.boss { 18. } else { 12. }) - Vec3::Y * 6.5;
        self.brush(4, IVORY, force, |u| {
            (centre + along * (u * 2. - 1.), Vec3::Y * 2.9)
        });
        self.sparks(centre, e.id as f32, t, if low { 3 } else { 6 }, DUST, force);
    }

    pub fn hit(&mut self, at: Point, tall: bool, ticks: u8, damage: u16, low: bool) {
        if ticks == 0 || damage == 0 || self.mesh.indices.len() >= IMPACTS * 6 {
            return;
        }
        self.limit = IMPACTS;
        let t = (1. - ticks as f32 / 5.).clamp(0., 1.);
        let power = (1. - t).powi(2) * if self.quiet { 0.54 } else { 1. };
        let y = if tall { 31. } else { 21. };
        let centre = pos(at, y);
        let heavy = damage >= 50;
        let dust = Color::new(0.72, 0.60, 0.46, 1.);
        let steel = Color::new(0.86, 0.82, 0.74, 1.);
        let tint = if heavy { steel } else { dust };
        // One short tangent instead of a bright X over the victim. Its
        // neutral orientation doesn't invent an attack normal the server
        // doesn't provide; the growing break is dust, not another hit.
        let radius = if heavy { 12.5 } else { 8.7 };
        let dir = radial(0.47);
        let line = (dir + Vec3::Y * 0.37) * radius;
        self.brush(4, tint, power * 0.71, |u| {
            (
                centre + line * (u * 2. - 1.),
                (Vec3::Y + dir * 0.25) * (if heavy { 2.6 } else { 1.8 }),
            )
        });
        self.sparks(
            centre,
            0.59,
            t * 0.77,
            match (low, heavy) {
                (true, false) => 2,
                (true, true) => 3,
                (false, false) => 3,
                (false, true) => 5,
            },
            dust,
            (1. - t) * if heavy { 0.62 } else { 0.52 },
        );
    }
    fn vow(&mut self, base: Vec3, yaw: f32, remaining: u8, small: bool, intensity: f32) {
        // The sustained ward is a set of anchored, faceted personal seals.
        // They rise from their own copper pins, leave the caster and the
        // arena floor clear, and vanish when the actual vow is consumed.
        let life = (remaining as f32 / 20.).min(1.);
        let rise = if self.quiet {
            1.
        } else {
            ease((1. - life) / 0.24)
        };
        let ink = intensity * (0.48 + 0.52 * life);
        let sparse = self.limit.saturating_sub(self.mesh.indices.len() / 6) < 40;
        let count = if sparse {
            3
        } else if small {
            4
        } else {
            6
        };
        for i in 0..count {
            let angle = yaw + (i as f32 + 0.5) * TAU / count as f32;
            let out = radial(angle);
            let side = vec3(out.z, 0., -out.x);
            let pin = base + out * 16.5 + Vec3::Y * 1.7;
            let seal = pin + out * (2.4 + rise * 1.6) + Vec3::Y * (6.8 + 13.5 * rise);
            let top = seal + Vec3::Y * (2.2 + 4.9 * rise);
            let bottom = seal - Vec3::Y * 5.6;
            for sign in [-1., 1.] {
                let wing = side * sign;
                let rim = seal + wing * (4.2 + 1.9 * rise);
                // Transparent silvered plate, not a glow obscuring a hit.
                self.quad(
                    [top, rim, bottom, seal],
                    PEARL,
                    [ink * 0.48, ink * 0.27, ink * 0.48, ink * 0.12],
                    [0.18, 0.87, 0.21, 0.42],
                );
                self.brush(1, IVORY, ink * 0.87, |u| {
                    let first = u <= 0.5;
                    let p = if first {
                        top.lerp(rim, 2. * u)
                    } else {
                        rim.lerp(bottom, 2. * u - 1.)
                    };
                    (p, wing * 0.90 + out * 0.67)
                });
                if !sparse {
                    self.brush(1, BRONZE, ink * 0.60, |u| {
                        (
                            pin + wing * (u * 5.) + out * (1.6 * arch(u)),
                            out * 0.65 + Vec3::Y * 0.73,
                        )
                    });
                }
            }
            if !sparse {
                self.brush(2, BRONZE, ink * 0.83, |u| {
                    (
                        pin.lerp(bottom, u) + out * (0.86 * arch(u)),
                        side * (0.7 + 0.6 * arch(u)) + out * 0.28,
                    )
                });
                for sign in [-1., 1.] {
                    self.brush(1, PEARL, ink * 0.87, |u| {
                        (
                            seal + Vec3::Y * (3.9 - 7.7 * u) + side * (sign * arch(u) * 2.7),
                            side * sign * 0.64 + out * 0.78,
                        )
                    });
                }
            }
        }
    }

    /// Release a short contact scratch where a confirmed Warrior combo
    /// actually caught on the animated blade. The mark stops following the
    /// actor after that sample. A miss or an unsampled strike has no flakes.
    fn blade_contact(
        &mut self,
        h: &Hero,
        [hold, tip]: [Vec3; 2],
        release: f32,
        age: f32,
        power: f32,
        small: bool,
    ) {
        if h.school != School::JadeBlade || h.combo == 0 || self.quiet {
            return;
        }
        let Some(clock) = self.clocks.iter_mut().find(|c| c.id == h.id) else {
            return;
        };
        if clock.contact[0].is_none() && (release - 0.035..=release + 0.100).contains(&age) {
            clock.contact[0] = Some((hold.lerp(tip, 0.84), age));
            clock.contact[1] = Some(((tip - hold).normalize_or(Vec3::Y), age));
        }
        let Some((base, born)) = clock.contact[0] else {
            return;
        };
        let Some((axis, _)) = clock.contact[1] else {
            return;
        };
        let t = ((age - born) / 0.24).clamp(0., 1.);
        if t <= 0. || t >= 1. {
            return;
        }
        let across = axis.cross(Vec3::Y).normalize_or(Vec3::X);
        let fade = power * arch(t);
        for j in 0..if small { 2 } else { 4 } {
            let sign = if j % 2 == 0 { 1. } else { -1. };
            let rise = Vec3::Y * (2.5 * t - 5.3 * t * t);
            let p = base + axis * (2.4 + 4.0 * t) + across * (sign * (1.2 + j as f32 * t)) + rise;
            let ink = if j == 0 { IVORY } else { DUST };
            self.quad(
                [
                    p - axis * (3.1 + 0.9 * t),
                    p - across * 0.49,
                    p + axis * 0.92,
                    p + across * 0.57 + Vec3::Y * 0.44,
                ],
                ink,
                [0., fade * 0.58, fade * 0.86, fade * 0.36],
                [1., 0.24, 0., -0.18],
            );
        }
    }

    /// At point-blank range Reed Flash does not displace the character.
    /// Keep its original axis even after the actor turns. On a moving Flash
    /// the server trace wins; hand sockets only shape the short contact glint.
    fn flash_axis(&mut self, h: &Hero, d: Vec3, facing: Vec3) -> Vec3 {
        if d != Vec3::ZERO {
            return d;
        }
        let Some(clock) = self.clocks.iter_mut().find(|c| c.id == h.id) else {
            return facing;
        };
        clock.contact[0].get_or_insert((facing, 0.)).0
    }

    /// Only throw grit from an observed load-bearing sole. Capture once
    /// in world space so a turn, camera move or continued pursuit won't
    /// drag the scuff along. Never draw a guessed path through a wall.
    fn sole_contact(
        &mut self,
        h: &Hero,
        fx: Effect,
        age: f32,
        boots: Option<[Vec3; 2]>,
        low: bool,
        strength: f32,
    ) {
        let Some(cursor) = self.clocks.iter_mut().find(|c| c.id == h.id) else {
            return;
        };
        let Some(boots) = boots.filter(|_| !self.quiet) else {
            cursor.contact = [None; 2];
            return;
        };
        for (i, boot) in boots.into_iter().enumerate() {
            let active = match (fx, i) {
                (Effect::Dash, 0) => (0.09..0.36).contains(&age),
                (Effect::Dash, 1) => (0.36..0.65).contains(&age),
                (Effect::Hurt, 1) => (0.2..0.42).contains(&age),
                _ => false,
            };
            let deck = if (834.0..956.0).contains(&boot.x) {
                6.4
            } else {
                0.9
            };
            if active && boot.is_finite() && (boot.y - deck).abs() < 0.17 {
                cursor.contact[i].get_or_insert((boot, age));
            }
        }
        let contacts = cursor.contact;
        for (i, mark) in contacts.into_iter().enumerate() {
            let Some((p, start)) = mark else { continue };
            let phase = (age - start) / 0.34;
            if (0.0..1.).contains(&phase) {
                self.grit(
                    p + Vec3::Y * 1.25,
                    2.37 * i as f32,
                    phase,
                    low,
                    false,
                    strength * 0.69,
                );
            }
        }
    }

    // The planted shoe and the paper pivot have very different releases.
    // Sample once, while the active contact beat is visible. A running
    // caster cannot drag the expanding Bell across the ground afterwards.
    fn release_point(
        &mut self,
        h: &Hero,
        phase: f32,
        sockets: Option<[Vec3; 2]>,
        fallback: Vec3,
    ) -> Vec3 {
        if self.quiet {
            return fallback;
        }
        let Some(clock) = self
            .clocks
            .iter_mut()
            .find(|c| c.id == h.id && c.effect == Effect::Art)
        else {
            return fallback;
        };
        if let Some((p, _)) = clock.contact[0] {
            return p;
        }
        let Some([a, b]) = sockets.filter(|p| p.iter().all(|v| v.is_finite())) else {
            return fallback;
        };
        let point = match h.school {
            School::JadeBlade
                if (0.215..=0.35).contains(&phase) && (20.0..=25.0).contains(&a.distance(b)) =>
            {
                a.lerp(b, 0.86)
            }
            School::MistFan
                if (0.20..=0.36).contains(&phase) && (17.0..=24.0).contains(&a.distance(b)) =>
            {
                (a + b) * 0.5
            }
            School::StoneStaff
                if (0.215..=0.51).contains(&phase) && (a.y - (fallback.y - 3.1)).abs() < 0.64 =>
            {
                vec3(a.x, fallback.y, a.z)
            }
            _ => return fallback,
        };
        if point.distance_squared(fallback) > 28. * 28. {
            return fallback;
        }
        clock.contact[0] = Some((point, phase));
        point
    }

    /// A real three-dimensional arrow profile, assembled from short
    /// tapered facets, not a glowing cone. The entire shaft must fit
    /// between the visible shot endpoints; no geometry is run past cover.
    fn fletched_bolt(&mut self, tail: Vec3, point: Vec3, width: f32, opacity: f32, feather: Color) {
        let delta = point - tail;
        let len = delta.length();
        if !len.is_finite() || len < 0.04 || opacity <= 0.001 {
            return;
        }
        let side = vec3(delta.z, 0., -delta.x).normalize_or(Vec3::X);
        let up = Vec3::Y;
        let section = |t| tail.lerp(point, t);
        let neck = section(0.76);
        let shoulder = section(0.78);
        let tang = section(0.65);
        let spine = Color::new(0.76, 0.79, 0.80, 1.);
        let facet = Color::new(0.46, 0.51, 0.53, 1.);
        // The rod's raised facet and braided nock are distinct from the
        // subdued ribbons of air. At range the bright split remains legible.
        for radial in [side, up] {
            let rod = radial * (0.66 * width);
            self.quad(
                [tail - rod, neck - rod * 0.52, neck + rod * 0.52, tail + rod],
                SHAFT,
                [
                    opacity * 0.57,
                    opacity * 0.85,
                    opacity * 0.85,
                    opacity * 0.57,
                ],
                [-0.25, -0.15, 0.15, 0.25],
            );
            let v = radial * (width * 2.17);
            self.quad(
                [point, shoulder + v, tang, shoulder - v],
                spine,
                [opacity, opacity * 0.90, opacity * 0.37, opacity * 0.78],
                [0., 0.14, 0.7, -0.14],
            );
        }
        self.quad(
            [
                shoulder,
                shoulder + side * (width * 2.14),
                tang,
                neck - up * (width * 0.74),
            ],
            facet,
            [
                opacity * 0.64,
                opacity * 0.9,
                opacity * 0.42,
                opacity * 0.54,
            ],
            [0.04, 0.26, 0.62, -0.08],
        );
        for sign in [-1., 1.] {
            let vane = side * sign + up * (sign * 0.46);
            self.quad(
                [
                    tail,
                    tail + vane * (width * 1.38),
                    section(0.21) + vane * (width * 1.97),
                    section(0.36),
                ],
                feather,
                [
                    opacity * 0.52,
                    opacity * 0.45,
                    opacity * 0.72,
                    opacity * 0.54,
                ],
                [0.3, -0.2, 0.15, 0.4],
            );
        }
    }

    /// J is a lean hunting shaft, K is a heavier blue-gray broadhead.
    /// Neither swells across the screen or draws an unconfirmed shot.
    fn arrow(&mut self, trace: CastTrace, age: f32, power: f32, skill: bool, pale: bool) {
        let start = pos(trace.origin, 29.);
        let end = pos(trace.end, 26.);
        let delta = end - start;
        let length = delta.length();
        if !length.is_finite() || length <= 2. {
            return;
        }
        let dir = delta / length;
        let side = vec3(dir.z, 0., -dir.x).normalize_or(Vec3::X);
        let tint = if pale { PEARL } else { MIST };
        const RELEASE: f32 = super::motion::ARCHER_RELEASE;
        const ARRIVAL: f32 = RELEASE + 0.27;
        if !self.quiet && age <= RELEASE {
            return;
        }
        let flight = if self.quiet {
            ARRIVAL
        } else {
            age.clamp(0., 1.)
        };
        let head_t = ((flight - RELEASE) / (ARRIVAL - RELEASE)).clamp(0., 1.);
        let shaft_len = (if skill { 19.0_f32 } else { 14.0 }).min(length * head_t);
        let head = start.lerp(end, head_t);
        let tail = start.lerp(
            end,
            (head_t - (shaft_len + if skill { 19. } else { 10. }) / length).max(0.),
        );
        let strength = (if skill { 0.96 } else { 0.8 }) * power;
        let wake = if self.quiet {
            0.66
        } else {
            0.46 - 0.18 * ease((flight - ARRIVAL) / 0.25)
        };
        self.brush(4, tint, strength * wake, |u| {
            (
                tail.lerp(head, u),
                (side * 0.57 + Vec3::Y) * (1.0 + 0.7 * u),
            )
        });
        if !self.quiet {
            let flight_ink = strength * (1. - ease((flight - ARRIVAL) / 0.17));
            let width = if skill { 1.48 } else { 1.01 };
            self.fletched_bolt(
                head - dir * shaft_len,
                head,
                width,
                flight_ink,
                if skill { PEARL } else { DUST },
            );
            // A short split only on arrival of a resolved arrow. Keep all
            // dust-side marks behind that endpoint and away from the floor UI.
            let contact = ((flight - ARRIVAL) / 0.23).clamp(0., 1.);
            if contact > 0. && contact < 1. {
                let ink = strength * arch(contact) * if skill { 0.73 } else { 0.51 };
                for sign in if skill {
                    &[-1., 0., 1.][..]
                } else {
                    &[-1., 1.][..]
                } {
                    self.brush(2, if *sign == 0. { IVORY } else { tint }, ink, |u| {
                        let back = ((2. + 5. * contact) * u).min(length);
                        let p = end - dir * back
                            + side * (*sign * (1. + 3.15 * contact) * u)
                            + Vec3::Y * (u * 3.3 * contact);
                        (p, (Vec3::Y + side * *sign * 0.35) * 0.86)
                    });
                }
            }
        }
    }

    /// Archer H follows the real clipped pierce line, not the older fan
    /// silhouette. Its wrapped shaft and forked tail stay behind the point.
    fn retreating_arrow(
        &mut self,
        trace: CastTrace,
        t: f32,
        power: f32,
        small: bool,
        sparse: bool,
    ) {
        let start = pos(trace.origin, 22.);
        let end = pos(trace.end, 22.);
        let length = start.distance(end);
        if length < 0.01 || !length.is_finite() {
            return;
        }
        let axis = (end - start) / length;
        let side = vec3(axis.z, 0., -axis.x);
        let height = Vec3::Y;
        let pale = Color::new(0.76, 0.90, 1., 1.);
        let sample = |u: f32| start.lerp(end, u.clamp(0., 1.)) + height * (3.8 * arch(u));
        let n = if sparse {
            4
        } else if small {
            7
        } else {
            11
        };
        // A fine nocked line is present from the confirmed cast; the
        // projectile itself waits for the named retreating-arrow pose.
        self.brush(n, MIST, power * if self.quiet { 0.70 } else { 0.22 }, |u| {
            (sample(u), height * 1.31 + side * 1.15)
        });
        // Retreating Arrow's authored pose opens its drawing hand at 0.19.
        let release = 0.19;
        let flight = if self.quiet {
            1.
        } else {
            ((t - release) / 0.26).clamp(0., 1.)
        };
        if flight <= 0. {
            return;
        }
        let head = sample(flight);
        let span = (0.12 + (24. / length).min(0.31)).min(flight);
        let root = (flight - span).max(0.);
        self.brush(n, MIST, power * 0.88, |u| {
            let ab = root + (flight - root) * u;
            (
                sample(ab),
                (side * 0.93 + height * 0.85) * (2.1 + 2.35 * arch(u)),
            )
        });
        if !self.quiet {
            let tail = sample((flight - (23.0 / length).min(flight)).max(0.));
            self.fletched_bolt(tail, head, 1.50, power * 0.94, PEARL);
        } else {
            // The still, dim strip is an accessibility cue, not a flying arrow.
            self.brush(3, pale, power * 0.57, |u| {
                (sample(root + span * u), height * 1.32 + side * 0.77)
            });
        }
        if !sparse && !self.quiet {
            for sign in [-1., 1.] {
                let quill = side * sign;
                self.brush(
                    if small { 3 } else { 4 },
                    if sign < 0. { MIST } else { PEARL },
                    power * 0.76,
                    |u| {
                        let ab = root + span * u * 0.68;
                        (
                            sample(ab) + quill * (6.4 * (1. - u) + 1.),
                            quill * 1.39 + height * 1.58,
                        )
                    },
                );
            }
        }
        if self.quiet || !sparse && flight >= 1. {
            // Split latch at the clipped endpoint, opening back towards
            // the shooter. Never draw a fake impact beyond cover.
            let fall = if self.quiet {
                0.45
            } else {
                ((t - release - 0.26) / 0.34).clamp(0., 1.)
            };
            for turn in [-1., 1.] {
                self.brush(
                    if small { 2 } else { 3 },
                    pale,
                    power * (0.42 + 0.58 * arch(fall)),
                    |u| {
                        let y = 2. + u * (3. + 6. * fall);
                        let back = u * (0.04 + fall * 0.15);
                        (
                            sample(1. - back) + height * y + side * turn * u * (2.4 + 6.6 * fall),
                            (height + side * turn * 0.62) * 1.35,
                        )
                    },
                );
            }
        }
    }

    pub fn player(&mut self, h: &Hero, at: Point, low: bool, sockets: Option<[Vec3; 2]>) {
        let remote = self.focus.is_some_and(|id| id != h.id);
        let budget = if remote {
            self.remote_budget.min(LOCAL)
        } else {
            LOCAL
        };
        self.limit = self.mesh.indices.len() / 6 + budget;
        let sparse = budget < 72;
        let small = low || self.quiet || budget < LOCAL;
        let strength = if self.quiet {
            0.60
        } else if remote {
            0.74
        } else {
            1.
        };
        let yaw = h.facing.x.atan2(h.facing.z);
        let dir = radial(yaw);
        let side = vec3(dir.z, 0., -dir.x);
        let n = if sparse {
            6
        } else if small {
            10
        } else {
            20
        };
        if h.vow_ticks > 0 {
            self.vow(
                pos(
                    at,
                    if (834.0..956.0).contains(&at.x) {
                        9.5
                    } else {
                        4.
                    },
                ),
                yaw,
                h.vow_ticks,
                small,
                strength,
            );
        }
        let Some(fx) = h.effect.filter(|_| h.effect_ticks > 0) else {
            return;
        };
        let age = self.phase(h, fx);
        let t = if self.quiet { 0.32 } else { age };
        let travel = 1. - (1. - t) * (1. - t);
        let power = (1. - age * age) * strength;
        let chest = pos(at, 25.);
        let sockets = sockets.filter(|p| {
            p.iter().all(|v| v.is_finite()) && (0.001..48.).contains(&p[0].distance(p[1]))
        });
        if h.school == School::MistFan
            && matches!(fx, Effect::Strike | Effect::Art)
            && let Some(trace) = h.arrow_trace
        {
            self.arrow(trace, age, power, fx == Effect::Art, h.combo >= 3);
            return;
        }
        let tracked = self.socket_pass(h, fx, age, sockets, small, sparse, power);
        match fx {
            Effect::Strike => {
                let accent = match h.gear {
                    Gear::RedJade => Color::new(1., 0.39, 0.18, 1.),
                    Gear::RiverPearl => MIST,
                    Gear::Ironbark => BRONZE,
                    Gear::SilkSigil => IVORY,
                    Gear::Traveler => match h.school {
                        School::JadeBlade => JADE,
                        School::MistFan => MIST,
                        School::StoneStaff => BRONZE,
                    },
                };
                // Never lay an estimated swing across a real sampled one.
                // The live reflection travels toward the leading cap through
                // contact; a miss only has the subdued original wake.
                if let Some(pair) = sockets.filter(|_| !self.quiet && !sparse) {
                    let close = if h.combo == 3 {
                        0.335
                    } else if h.combo == 2 {
                        0.30
                    } else {
                        0.225
                    };
                    let sweep = ease(t / (close + 0.095));
                    let leading = if h.school == School::StoneStaff && h.combo == 2 {
                        1. - sweep
                    } else {
                        sweep
                    };
                    let emphasis = if h.combo == 0 {
                        0.10
                    } else if tracked {
                        0.92
                    } else {
                        0.66
                    };
                    self.glint(
                        h.school,
                        pair,
                        dir,
                        leading,
                        accent,
                        power * emphasis * (1. - ease((t - close) / 0.32)),
                    );
                    self.blade_contact(h, pair, close, age, power, small);
                    return;
                }
                // Hold the fallback mark still in Quiet; otherwise use it
                // only for actors whose equipment has not been sampled.
                let force = power
                    * match h.combo {
                        0 => 0.36,
                        3 => 1.,
                        _ => 0.85,
                    };
                // Cross the first arc by the second visible server key.
                // Finishers load a fraction longer than opening strokes.
                let swing = ((t - 0.055) / if h.combo == 3 { 0.54 } else { 0.445 }).clamp(0., 1.);
                let finish = 0.17 + 0.83 * swing;
                let start = (finish - 0.70).max(0.);
                let path = |u: f32| start + (finish - start) * u;
                let backhand = h.combo == 2;
                match h.school {
                    School::JadeBlade => {
                        // Draw an edge with a separate, finer inner glint.
                        // The finisher drops through vertical, not a third
                        // side cut. Both strips shorten on recovery.
                        let arc = |p: f32| {
                            if h.combo == 3 {
                                let a = 1.15 - 1.84 * p;
                                let out = dir * a.cos() + Vec3::Y * a.sin();
                                (chest + out * 32. + side * (p - 0.5) * 8., out)
                            } else {
                                let p = if backhand { 1. - p } else { p };
                                let out = radial(yaw - 1.09 + 2.48 * p);
                                (
                                    chest + out * (30. + 10. * arch(p)) + Vec3::Y * (15. - 28. * p),
                                    out,
                                )
                            }
                        };
                        self.brush(n, accent, force, |u| {
                            let (p, out) = arc(path(u));
                            (p, out * 5.1 + (side + Vec3::Y) * 1.6)
                        });
                        if !sparse && h.combo != 0 {
                            self.brush(n / 2, IVORY, force * 0.67, |u| {
                                let (p, out) = arc(path(u) * 0.9);
                                (p - out * 6., out * 1.7)
                            });
                        }
                        if h.combo == 3 && !sparse {
                            self.ground_chips(pos(at, 3.) + dir * 27., yaw, t, small, force, JADE);
                        }
                    }
                    School::MistFan => {
                        // A missing shot trace cannot imply damage downrange.
                        // Keep a compact bow flex, with no projected target.
                        let catch = chest + dir * 16. + side * (if backhand { -6. } else { 6. });
                        self.brush(n.min(8), MIST, force * 0.64, |u| {
                            let bend = arch(u);
                            (
                                catch + Vec3::Y * ((u - 0.5) * 15.) - dir * (4.1 * bend),
                                (Vec3::Y + side * 0.7) * (1.1 + bend * 0.8),
                            )
                        });
                    }
                    School::StoneStaff => {
                        // The two ends describe opposing paths about a shared
                        // hub. The third beat compresses the shaft at the deck.
                        if h.combo == 3 {
                            self.brush(n, accent, force, |u| {
                                let p = path(u);
                                let angle = 0.93 - 1.75 * p;
                                let out = dir * angle.cos() + Vec3::Y * angle.sin();
                                (chest + out * 25. + side * (p * 17. - 9.), out * 4.1)
                            });
                            if !sparse {
                                self.ground_chips(
                                    pos(at, 3.) + dir * 18.,
                                    yaw,
                                    t,
                                    small,
                                    force,
                                    BRONZE,
                                );
                            }
                        } else {
                            for sign in [1., -1.] {
                                if sign < 0. && (sparse || h.combo == 0) {
                                    continue;
                                }
                                self.brush(n, if sign > 0. { accent } else { IVORY }, force, |u| {
                                    let p = if backhand { 1. - path(u) } else { path(u) };
                                    let out = radial(yaw - 0.96 + 1.85 * p) * sign;
                                    let hub = chest + dir * 10. + side * (p - 0.5) * 12.;
                                    let lift = Vec3::Y * (8. - 16. * p) * sign;
                                    (hub + out * 22. + lift, (out + Vec3::Y * 0.45) * 3.4)
                                });
                            }
                        }
                    }
                }
            }
            Effect::Art => self.primary(h, at, dir, t, power, sockets, small, sparse, n),
            Effect::SecondArt => {
                let Some(trace) = h.second_art_trace else {
                    return;
                };
                let source = pos(trace.origin, 7.);
                let end = pos(trace.end, 7.);
                let d = (end - source).normalize_or_zero();
                match h.school {
                    School::JadeBlade => {
                        // Real displacement, with a short scuff at the heel
                        // and a narrow satin point. No pair of oversized
                        // energy wings beyond the authoritative landing.
                        let forward = self.flash_axis(h, d, dir);
                        let wing = vec3(forward.z, 0., -forward.x);
                        let press = ease(t / 0.165) * (1. - ease((t - 0.31) / 0.30));
                        let recoil = ease((t - 0.25) / 0.46);
                        if source != end {
                            let from = ease((t - 0.15) / 0.85) * 0.91;
                            self.brush(
                                if sparse { 3 } else { n.min(12) },
                                IVORY,
                                power * 0.81,
                                |u| {
                                    let on_path = source.lerp(end, from + (1. - from) * u);
                                    (
                                        on_path + Vec3::Y * (1.8 + u * 7.0 + 1.2 * arch(u)),
                                        wing * (1.72 + 2.2 * arch(u)) + Vec3::Y * (0.84 + 1.2 * u),
                                    )
                                },
                            );
                            if !sparse && !self.quiet {
                                for sign in [-1., 1.] {
                                    self.brush(5, DUST, power * 0.47, |u| {
                                        let f = from + (1. - from) * u;
                                        let p = source.lerp(end, f)
                                            + wing
                                                * (sign * (2.0 + (1. - u) * (3.6 + 3.1 * recoil)))
                                            + Vec3::Y * (0.6 + u * 1.8);
                                        (p, wing * sign * 1.91 + Vec3::Y * 0.68)
                                    });
                                }
                            }
                        }
                        let near = end + Vec3::Y * (17. + 1.7 * press);
                        let physical = sockets.filter(|[hold, tip]| {
                            !self.quiet
                                && !sparse
                                && (0.10..0.51).contains(&age)
                                && (20.4..24.8).contains(&hold.distance(*tip))
                                && (*tip - *hold).dot(forward) > 13.
                                && tip.distance(near + forward * 28.) < 17.
                        });
                        if let Some(pair) = physical {
                            self.glint(h.school, pair, forward, 0.33 + press * 0.47, IVORY, power);
                        } else {
                            let tip = near + forward * (25. + 7.1 * press);
                            self.brush(n.min(6), IVORY, power * (0.51 + 0.49 * press), |u| {
                                let point = tip - forward * ((1. - u) * (17. + 3.6 * press))
                                    + wing * (arch(u) * press * 0.82);
                                (point, Vec3::Y * 1.55 + wing * (1.03 + arch(u)))
                            });
                        }
                        if !sparse && !self.quiet && (0.19..0.72).contains(&t) {
                            let floor = end
                                - Vec3::Y
                                    * if (834.0..956.0).contains(&end.x) {
                                        0.
                                    } else {
                                        4.8
                                    };
                            let scatter = ((t - 0.19) / 0.53).clamp(0., 1.);
                            self.ground_chips(
                                floor - forward * 1.7,
                                forward.x.atan2(forward.z),
                                scatter,
                                small,
                                power * arch(scatter) * 0.63,
                                DUST,
                            );
                        }
                    }
                    School::MistFan => self.retreating_arrow(trace, t, power, small, sparse),
                    School::StoneStaff => {
                        // The defensive crest is tied to vow_ticks, not
                        // the longer art trail. A hit, cancel or expiry
                        // erases it immediately. No imitation area attack.
                        if h.vow_ticks > 0 && !sparse {
                            let base = pos(
                                at,
                                if (834.0..956.0).contains(&at.x) {
                                    6.4
                                } else {
                                    0.9
                                },
                            );
                            let line = base - side * 5. + dir * 11.8;
                            let planted = if self.quiet {
                                None
                            } else {
                                sockets.filter(|[lo, hi]| {
                                    lo.distance(line) < 3. && (hi.y - lo.y) > 40.
                                })
                            };
                            let anchor = planted.map_or(line, |[shoe, _]| shoe);
                            let lock = ease((t - 0.18) / 0.105) * (1. - ease((t - 0.69) / 0.23));
                            for turn in [-1., 1.] {
                                self.brush(
                                    if small { 4 } else { 7 },
                                    IVORY,
                                    power * (0.16 + 0.71 * lock),
                                    |u| {
                                        let a = turn * (0.54 + u * 1.48);
                                        let curl = side * a.sin() + dir * a.cos();
                                        let p = anchor
                                            + curl * (1.8 + u * 5.5)
                                            + Vec3::Y * (2. + u * (7. + lock * 12.));
                                        (p, curl * 1.83 + Vec3::Y * 1.36)
                                    },
                                );
                            }
                        }
                    }
                }
            }
            Effect::Parry | Effect::Guard => {
                self.response(h, fx, chest, dir, t, power, small, sparse, sockets);
            }
            Effect::Dash => self.sole_contact(h, fx, age, sockets, small, strength),
            Effect::Heal => self.sweep(
                pos(at, 12. + travel * 12.),
                yaw + travel,
                4.7,
                14.,
                14.,
                3.4,
                JADE,
                power,
                n,
            ),
            Effect::Hurt => {
                self.sole_contact(h, fx, age, sockets, small, strength * 0.76);
                self.sparks(
                    chest,
                    yaw,
                    t,
                    if small { 3 } else { 6 },
                    DUST,
                    power * (1. - t),
                );
            }
            Effect::Exchange => (),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{CastTrace, World};

    #[test]
    fn reversal_draws_about_the_authoritative_trace_not_the_retreating_hero() {
        let mut world = World::new();
        let id = world.join("Test", School::MistFan).unwrap();
        let mut h = world.view(id).heroes.remove(0);
        h.effect = Some(Effect::SecondArt);
        h.effect_ticks = 10;
        h.second_art_trace = Some(CastTrace {
            origin: Point::new(150., 300.),
            end: Point::new(312., 300.),
        });
        let mut fx = FightFx::new();
        fx.player(&h, Point::new(90., 300.), false, None);
        assert!(!fx.mesh.vertices.is_empty());
        assert!(
            fx.mesh
                .vertices
                .iter()
                .all(|v| v.position.is_finite() && (150. ..=312.).contains(&v.position.x))
        );
        assert!(fx.mesh.vertices.iter().any(|v| v.position.x == 312.));
    }

    #[test]
    fn confirmed_hit_stays_a_local_contact_not_a_second_warning() {
        let at = Point::new(1130., 715.);
        let centre = pos(at, 31.);
        for low in [true, false] {
            let mut world = FightFx::new();
            world.begin(0., None, 0);
            world.hit(at, true, 5, 63, low);
            let loud = world.mesh.vertices.len();
            assert!(loud > 0 && world.mesh.indices.len() <= 85);
            assert!(
                world
                    .mesh
                    .vertices
                    .iter()
                    .all(|v| { v.position.distance(centre) < 18. && v.color[3] <= 183 })
            );
            world.quiet = true;
            world.begin(0., None, 0);
            world.hit(at, true, 5, 63, low);
            assert!(world.mesh.vertices.len() < loud);
            assert!(world.mesh.vertices.iter().all(|v| v.color[3] <= 99));
            world.begin(0., None, 0);
            world.hit(at, true, 5, 0, low);
            assert!(world.mesh.indices.is_empty());
        }
    }

    #[test]
    fn simultaneous_art_pools_stay_inside_renderer_batch_limits() {
        let mut world = World::new();
        let id = world.join("Test", School::StoneStaff).unwrap();
        let mut h = world.view(id).heroes.remove(0);
        h.vow_ticks = 10;
        let mut fx = FightFx::new();
        for _ in 0..75 {
            fx.player(&h, h.at, false, None);
            fx.hit(h.at, true, 4, 56, false);
        }
        assert!(fx.mesh.indices.len() <= 3600);
        assert!(
            fx.mesh
                .indices
                .iter()
                .all(|i| (*i as usize) < fx.mesh.vertices.len())
        );
        fx.begin(0., None, 0);
        assert!(fx.mesh.vertices.is_empty() && fx.mesh.indices.is_empty());
    }

    fn actor(school: School, effect: Effect, ticks: u8) -> Hero {
        let mut world = World::new();
        let id = world.join("Practice", school).unwrap();
        let mut h = world.view(id).heroes.remove(0);
        h.effect = Some(effect);
        h.effect_ticks = ticks;
        h
    }
    #[test]
    fn interpolation_is_bounded_by_the_server_tick_and_never_replays() {
        let mut fx = FightFx::new();
        let mut h = actor(School::JadeBlade, Effect::Art, 8);
        let sample = |fx: &mut FightFx, h: &Hero, dt: f32| {
            fx.begin(dt, Some(h.id), 1);
            fx.phase(h, Effect::Art)
        };
        assert_eq!(sample(&mut fx, &h, TICK), 0.);
        let mid = sample(&mut fx, &h, TICK * 0.5);
        assert!((0.05..0.07).contains(&mid));
        let late = sample(&mut fx, &h, TICK * 99.);
        assert!(late > mid && late < 1. / 8.);
        h.effect_ticks = 7;
        assert_eq!(sample(&mut fx, &h, TICK), 1. / 8.);
        h.effect_ticks = 0;
        fx.begin(TICK, Some(h.id), 1);
        fx.player(&h, h.at, false, None);
        assert!(fx.mesh.indices.is_empty());
        fx.begin(TICK, Some(h.id), 1);
        assert!(fx.clocks.is_empty());
    }
    #[test]
    fn primary_materials_follow_high_cut_local_nock_and_deck_fault() {
        for low in [true, false] {
            let at = Point::new(300., 450.);
            let centre = pos(at, 0.);
            let mut by_school = [(0_f32, 0_f32, 0_f32); 3];
            for (i, school) in School::ALL.into_iter().enumerate() {
                let mut h = actor(school, Effect::Art, 4);
                h.facing = Point::new(0., 1.);
                let mut fx = FightFx::new();
                fx.begin(TICK, Some(h.id), 1);
                fx.player(&h, at, low, None);
                let mut high = f32::NEG_INFINITY;
                let mut far = f32::NEG_INFINITY;
                let mut near = f32::INFINITY;
                for v in &fx.mesh.vertices {
                    let p = v.position - centre;
                    high = high.max(p.y);
                    far = far.max(p.z);
                    near = near.min(p.z);
                }
                by_school[i] = (high, far, near);
                assert!(!fx.mesh.indices.is_empty());
                assert!(fx.mesh.indices.len() < LOCAL * 6);
            }
            let [
                (jade_y, jade_far, _),
                (mist_y, mist_far, _),
                (stone_y, _, stone_near),
            ] = by_school;
            assert!(jade_y > 28. && mist_y > 25.);
            assert!(mist_far < 32. && jade_far > mist_far + 17.);
            assert!(stone_y < 17. && stone_near < -16.);
        }
    }

    #[test]
    fn quiet_mode_holds_each_primary_shape_without_sparks_but_fades_it() {
        for school in School::ALL {
            let mut h = actor(school, Effect::Art, 8);
            let mut fx = FightFx::new();
            fx.quiet = true;
            fx.begin(TICK, Some(h.id), 1);
            fx.player(&h, h.at, false, None);
            let full: Vec<_> = fx.mesh.vertices.iter().map(|v| v.position).collect();
            let strength =
                |fx: &FightFx| fx.mesh.vertices.iter().map(|v| v.color[3]).max().unwrap();
            let peak = strength(&fx);
            h.effect_ticks = 2;
            fx.begin(TICK, Some(h.id), 1);
            fx.player(&h, h.at, false, None);
            assert!(fx.mesh.vertices.iter().map(|v| v.position).eq(full));
            assert!(strength(&fx) < peak && peak <= 154);
            let count = fx.mesh.vertices.len();
            fx.sparks(Vec3::ZERO, 0., 0.5, 9, JADE, 1.);
            assert_eq!(count, fx.mesh.vertices.len());
        }
    }
    #[test]
    fn full_party_keeps_late_local_cast_whole_and_enemy_marks_bounded() {
        let mut fx = FightFx::new();
        let mut hero = actor(School::MistFan, Effect::SecondArt, 10);
        hero.second_art_trace = Some(CastTrace {
            origin: hero.at,
            end: Point::new(hero.at.x, hero.at.z - 180.),
        });
        let owner = MAX_PLAYERS as u64;
        fx.begin(TICK, Some(owner), MAX_PLAYERS);
        fx.guide(
            Some(hero.at),
            Some((hero.at, Point::new(hero.at.x, hero.at.z - 20.))),
            Some((hero.at, true, false)),
            0.,
            false,
        );
        for _ in 0..16 {
            fx.hit(hero.at, true, 4, 80, false);
        }
        assert!(fx.mesh.indices.len() <= IMPACTS * 6);
        for id in 1..owner {
            hero.id = id;
            let before = fx.mesh.indices.len();
            fx.player(&hero, hero.at, false, None);
            assert!(fx.mesh.indices.len() > before);
        }
        hero.id = owner;
        let before = fx.mesh.indices.len();
        fx.player(&hero, hero.at, false, None);
        let mut reference = FightFx::new();
        reference.begin(TICK, Some(owner), 1);
        reference.player(&hero, hero.at, false, None);
        assert_eq!(fx.mesh.indices.len() - before, reference.mesh.indices.len());
        assert!(fx.mesh.indices.len() <= QUADS * 6);
        assert!(fx.clocks.len() <= MAX_PLAYERS);
    }
    #[test]
    fn silk_strands_do_not_cross_the_clipped_lane_after_retreat() {
        let mut h = actor(School::MistFan, Effect::SecondArt, 12);
        let mut fx = FightFx::new();
        let origin = Point::new(23., 11.);
        let end = Point::new(91., 62.);
        let axis = vec3(0.8, 0., 0.6);
        h.second_art_trace = Some(CastTrace { origin, end });
        for low in [true, false] {
            for ticks in 1..=12 {
                h.effect_ticks = ticks;
                fx.begin(TICK, Some(h.id), 1);
                fx.player(&h, h.at, low, None);
                assert!(!fx.mesh.indices.is_empty());
                for v in &fx.mesh.vertices {
                    let d = v.position - pos(origin, 0.);
                    assert!((-0.001..=85.001).contains(&d.dot(axis)));
                    assert!(d.cross(axis).y.abs() <= 24.001);
                }
            }
        }
    }
    #[test]
    fn school_strokes_have_distinct_paths_and_keep_both_quiet_and_live_geometry_finite() {
        for low in [true, false] {
            for combo in 0..=3 {
                let mut paths = Vec::new();
                for school in School::ALL {
                    let mut h = actor(school, Effect::Strike, 8);
                    h.combo = combo;
                    let mut fx = FightFx::new();
                    let mut held = Vec::new();
                    for quiet in [false, true] {
                        fx.quiet = quiet;
                        for ticks in (1..=8).rev() {
                            h.effect_ticks = ticks;
                            fx.begin(TICK, Some(h.id), 1);
                            fx.player(&h, h.at, low, None);
                            assert!(!fx.mesh.indices.is_empty());
                            assert!(fx.mesh.indices.len() <= LOCAL * 6);
                            let path: Vec<_> =
                                fx.mesh.vertices.iter().map(|v| v.position).collect();
                            assert!(path.iter().all(|p| p.is_finite()));
                            if quiet {
                                if held.is_empty() {
                                    held = path;
                                } else {
                                    assert_eq!(path, held);
                                }
                            } else if ticks == 5 {
                                assert!(!paths.contains(&path));
                                paths.push(path);
                            }
                        }
                    }
                }
                assert_eq!(paths.len(), School::ALL.len());
            }
        }
    }

    #[test]
    fn raider_overlays_are_optional_but_real_releases_and_deaths_share_the_existing_pool() {
        let mut world = World::new();
        let id = world.join("Lan", School::JadeBlade).unwrap();
        assert!(world.start_reed_patrol_preview(id));
        let mut fx = FightFx::new();
        let mut covered = [false; 3];
        for _ in 0..30 {
            world.step();
            for mut e in world.view(id).foes.into_iter().take(3) {
                if e.telegraph.is_none() {
                    continue;
                }
                covered[e.id] = true;
                fx.begin(TICK, Some(id), 1);
                let at = pos(e.at, 23.);
                let sockets = Some(super::super::humans::ReedSockets {
                    grip: at,
                    tip: at + Vec3::Z * 20.,
                    chest: at + Vec3::Y * 5.,
                    across: Vec3::X,
                });
                fx.quiet = true;
                fx.raider_phase(&e, e.at, Vec2::Y);
                fx.foe(&e, e.at, true, sockets);
                assert!(
                    fx.mesh.vertices.is_empty(),
                    "quiet keeps the independent footprint only"
                );
                fx.quiet = false;
                fx.foe(&e, e.at, true, sockets);
                assert!(!fx.mesh.indices.is_empty());
                assert!(fx.mesh.vertices.iter().all(|v| v.position.is_finite()));
                fx.begin(TICK, Some(id), 1);
                e.hit = 5;
                e.last_hit = 16;
                fx.defeat(&e, false);
                assert!(fx.mesh.indices.is_empty(), "not yet defeated");
                e.hp = 0;
                e.telegraph = None;
                for _ in 0..10 {
                    fx.defeat(&e, false);
                }
                assert!(!fx.mesh.indices.is_empty() && fx.mesh.indices.len() <= IMPACTS * 6);
                fx.begin(TICK, Some(id), 1);
                e.hit = 0;
                fx.defeat(&e, true);
                assert!(fx.mesh.indices.is_empty(), "spent killing hit");
            }
        }
        assert_eq!(covered, [true; 3]);
    }
    #[test]
    fn confirmed_defeats_hold_facing_past_hit_decay_without_stale_replay() {
        let mut world = World::new();
        let id = world.join("Lan", School::MistFan).unwrap();
        let view = world.view(id);
        for mut foe in view
            .foes
            .iter()
            .filter(|e| e.boss || e.raider_role().is_some())
            .cloned()
        {
            let mut fx = FightFx::new();
            let a = Point::new(foe.at.x, foe.at.z + 40.);
            let b = Point::new(foe.at.x - 40., foe.at.z);
            foe.hp = 0;
            assert!(fx.departure(&foe, a).is_none());
            foe.last_hit = 12;
            assert!(fx.departure(&foe, a).is_none());
            foe.hit = 5;
            let first = fx.departure(&foe, a).unwrap();
            foe.hit = 0;
            fx.begin(0.29, Some(id), 1);
            let impact = fx.departure(&foe, b).unwrap();
            assert_eq!(first.0, impact.0);
            assert!(impact.1 > first.1);
            assert!(impact.2 > 0.);
            foe.hit = 1;
            for _ in 0..3 {
                fx.begin(1.2, Some(id), 1);
                assert!(fx.departure(&foe, b).is_none());
            }
            fx.reset();
            foe.hit = 0;
            assert!(fx.departure(&foe, b).is_none());
            foe.hit = 5;
            fx.quiet = true;
            let held = fx.departure(&foe, a).unwrap();
            fx.begin(0.24, Some(id), 1);
            let dim = fx.departure(&foe, b).unwrap();
            assert_eq!(held.1, dim.1);
            assert!(dim.2 < held.2);
        }
    }

    #[test]
    fn raider_cadence_never_advances_over_a_tick_or_survives_reset() {
        let mut world = World::new();
        let id = world.join("Lan", School::MistFan).unwrap();
        assert!(world.start_reed_patrol_preview(id));
        let mut fx = FightFx::new();
        for _ in 0..15 {
            world.step();
        }
        let v = world.view(id);
        let foe = v.foes.iter().find(|e| e.telegraph.is_some()).unwrap();
        fx.begin(0., Some(id), 1);
        fx.raider_phase(foe, foe.at, Vec2::Y);
        assert_eq!(fx.cadences[foe.id].unwrap().sub, 0.);
        fx.begin(TICK * 10., Some(id), 1);
        fx.raider_phase(foe, foe.at, Vec2::Y);
        let elapsed = fx.cadences[foe.id].unwrap().sub;
        assert!(elapsed > 0. && elapsed < 1.);
        fx.reset();
        assert!(fx.cadences[foe.id].is_none());
        assert!(fx.mesh.indices.is_empty());
    }
    #[test]
    fn live_sockets_attach_to_current_model_and_never_bridge_reentry() {
        for school in School::ALL {
            let mut h = actor(school, Effect::Strike, 8);
            h.combo = 1;
            let mut fx = FightFx::new();
            let sample = |fx: &mut FightFx, h: &Hero, x: f32| {
                let pair = [vec3(x, 28., 2.), vec3(x + 3., 31., 20.)];
                fx.begin(TICK, Some(h.id), 1);
                fx.player(h, h.at, true, Some(pair));
                fx.mesh.vertices.iter().any(|v| v.position == pair[1])
            };
            assert!(!sample(&mut fx, &h, 25.));
            h.effect_ticks = 7;
            assert!(sample(&mut fx, &h, 32.));
            h.effect_ticks = 6;
            assert!(!sample(&mut fx, &h, 630.));
            h.effect_ticks = 5;
            assert!(sample(&mut fx, &h, 636.));
            h.effect_ticks = 8;
            h.combo = 2;
            assert!(!sample(&mut fx, &h, 637.));
            fx.begin(TICK, Some(h.id), 1); // culled
            h.effect_ticks = 7;
            assert!(!sample(&mut fx, &h, 643.));
            fx.quiet = true;
            h.effect_ticks = 6;
            assert!(!sample(&mut fx, &h, 649.));
        }
    }

    #[test]
    fn short_rune_has_opaque_area_inside_the_original_two_quads() {
        let mut fx = FightFx::new();
        fx.brush(1, BRONZE, 0.8, |t| (Vec3::Z * (t * 6.), Vec3::X));
        assert_eq!(fx.mesh.indices.len(), 12);
        for tri in fx.mesh.indices.chunks_exact(3) {
            let [a, b, c] = [0, 1, 2].map(|i| &fx.mesh.vertices[tri[i] as usize]);
            assert!(
                (b.position - a.position)
                    .cross(c.position - a.position)
                    .length()
                    > 0.1
            );
            assert!(a.color[3].max(b.color[3]).max(c.color[3]) > 0);
        }
    }

    #[test]
    fn deflection_flashes_stay_at_the_first_observed_equipment_contact() {
        for school in School::ALL {
            let mut h = actor(school, Effect::Parry, 8);
            let mut fx = FightFx::new();
            let a = pos(h.at, 28.);
            let b = a + Vec3::X * 15.;
            for offset in [0., 10.] {
                fx.begin(TICK, Some(h.id), 1);
                fx.player(
                    &h,
                    h.at,
                    true,
                    Some([a + Vec3::Z * offset, b + Vec3::Z * offset]),
                );
                let contact = fx.clocks[0].contact[0].unwrap().0;
                assert!((contact.z - a.z).abs() < 0.001);
                assert!(fx.mesh.vertices.iter().any(|v| v.color[3] > 0));
                h.effect_ticks -= 1;
            }
        }
    }

    #[test]
    fn guarded_reduced_and_confirmed_responses_are_not_interchangeable() {
        for low in [true, false] {
            let mut silhouettes = Vec::new();
            for school in School::ALL {
                let mut h = actor(school, Effect::Guard, 7);
                let mut fx = FightFx::new();
                for (kind, ticks) in [(Effect::Guard, 6), (Effect::Guard, 0), (Effect::Parry, 0)] {
                    h.effect = Some(kind);
                    h.guard_ticks = ticks;
                    h.effect_ticks = 7;
                    fx.quiet = true;
                    fx.begin(TICK, Some(h.id), 1);
                    fx.player(&h, h.at, low, None);
                    let points: Vec<_> = fx.mesh.vertices.iter().map(|v| v.position).collect();
                    assert!(!points.is_empty() && points.iter().all(|p| p.is_finite()));
                    assert!(!silhouettes.contains(&points));
                    h.effect_ticks = 3;
                    fx.begin(TICK, Some(h.id), 1);
                    fx.player(&h, h.at, low, None);
                    assert!(
                        fx.mesh
                            .vertices
                            .iter()
                            .map(|v| v.position)
                            .eq(points.iter().copied())
                    );
                    silhouettes.push(points);
                }
                h.effect = Some(Effect::Guard);
                h.guard_ticks = 0;
                h.effect_ticks = 1;
                fx.begin(TICK, Some(h.id), 1);
                fx.player(&h, h.at, low, None);
                assert!(
                    fx.mesh.indices.is_empty(),
                    "unspent expiration looks like a block"
                );
            }
        }
    }

    #[test]
    fn all_school_beats_fit_a_fully_populated_wake_without_truncating() {
        for school in School::ALL {
            for (effect, combo, duration) in [
                (Effect::Strike, 1, 8),
                (Effect::Strike, 2, 8),
                (Effect::Strike, 3, 8),
                (Effect::Art, 0, 8),
                (Effect::SecondArt, 0, 12),
                (Effect::Parry, 0, 8),
            ] {
                let mut h = actor(school, effect, duration);
                h.combo = combo;
                h.second_art_trace = Some(CastTrace {
                    origin: h.at,
                    end: Point::new(h.at.x + 70., h.at.z + 20.),
                });
                if school == School::StoneStaff && effect == Effect::SecondArt {
                    h.vow_ticks = 19;
                }
                for low in [true, false] {
                    let mut fx = FightFx::new();
                    for i in 0..duration * 6 {
                        h.effect_ticks = duration - i / 6;
                        fx.begin(TICK / 6., Some(h.id), 1);
                        let offset = vec3(i as f32, 0., 0.);
                        fx.player(
                            &h,
                            h.at,
                            low,
                            Some([offset + Vec3::Y * 23., offset + Vec3::Z * 24.]),
                        );
                        assert!(!fx.mesh.indices.is_empty());
                        assert!(
                            fx.mesh.indices.len() < LOCAL * 6,
                            "{school:?} {effect:?} {i}"
                        );
                        assert!(fx.mesh.vertices.iter().all(|v| v.position.is_finite()));
                    }
                }
            }
        }
    }

    #[test]
    fn jade_lunge_anchors_to_real_trace_after_turning_back() {
        let mut h = actor(School::JadeBlade, Effect::SecondArt, 9);
        h.second_art_trace = Some(CastTrace {
            origin: Point::new(10., 20.),
            end: Point::new(95., 20.),
        });
        let mut fx = FightFx::new();
        h.facing = Point::new(1., 0.);
        fx.begin(0., Some(h.id), 1);
        fx.player(&h, Point::new(95., 20.), true, None);
        let points: Vec<_> = fx.mesh.vertices.iter().map(|v| v.position).collect();
        h.facing = Point::new(-1., 0.);
        fx.begin(0., Some(h.id), 1);
        fx.player(&h, Point::new(83., 38.), true, None);
        assert!(fx.mesh.vertices.iter().map(|v| v.position).eq(points));
    }
    #[test]
    fn grounded_sole_marks_cannot_float_follow_or_survive_the_next_action() {
        let mut h = actor(School::MistFan, Effect::Dash, 7);
        let mut fx = FightFx::new();
        let sole = vec3(1120., 0.92, 170.);
        let sample = |fx: &mut FightFx, h: &Hero, p: Vec3| {
            fx.begin(TICK, Some(h.id), 1);
            fx.player(h, h.at, true, Some([p, p + Vec3::Y * 6.]));
        };
        sample(&mut fx, &h, sole + Vec3::Y);
        assert!(fx.clocks[0].contact.iter().all(|v| v.is_none()));
        h.effect_ticks = 6;
        sample(&mut fx, &h, sole);
        h.effect_ticks = 5;
        sample(&mut fx, &h, sole + Vec3::Z * 48.);
        assert_eq!(fx.clocks[0].contact[0].unwrap().0, sole);
        assert!(!fx.mesh.indices.is_empty());
        assert!(
            fx.mesh
                .vertices
                .iter()
                .all(|v| v.position.distance(sole) < 33. && v.uv.y == 1.)
        );
        fx.quiet = true;
        sample(&mut fx, &h, sole);
        assert!(fx.mesh.indices.is_empty());
        assert!(fx.clocks[0].contact.iter().all(|v| v.is_none()));
        fx.quiet = false;
        h.effect_ticks = 7;
        sample(&mut fx, &h, sole);
        h.effect = Some(Effect::Strike);
        h.effect_ticks = 8;
        sample(&mut fx, &h, sole);
        assert!(fx.clocks[0].contact.iter().all(|v| v.is_none()));
    }

    #[test]
    fn only_a_confirmed_vault_fatal_hit_gets_the_dedicated_accent() {
        let mut world = World::new();
        let id = world.join("Seal", School::JadeBlade).unwrap();
        let mut foe = world.view(id).foes.remove(0);
        let mut fx = FightFx::new();
        foe.vault = true;
        foe.hp = 0;
        foe.last_hit = 90;
        foe.hit = 0;
        fx.vault_defeat(&foe, true);
        assert!(fx.mesh.indices.is_empty());
        foe.hit = 5;
        foe.hp = 1;
        fx.vault_defeat(&foe, true);
        assert!(fx.mesh.indices.is_empty());
        foe.hp = 0;
        fx.vault_defeat(&foe, true);
        assert!(!fx.mesh.indices.is_empty());
        assert!(fx.falls.iter().all(|v| v.is_none()));
    }
    #[test]
    fn primary_release_starts_at_live_open_ribs_or_the_planted_shoe_then_stays_put() {
        for school in [School::MistFan, School::StoneStaff] {
            let mut fx = FightFx::new();
            let h = actor(school, Effect::Art, 6);
            fx.begin(TICK, Some(h.id), 1);
            fx.phase(&h, Effect::Art);
            let fan = school == School::MistFan;
            let release = vec3(30., if fan { 29. } else { 4. }, 40.);
            let fallback = release + Vec3::X * 6.;
            let pair = if fan {
                [release - Vec3::X * 10., release + Vec3::X * 10.]
            } else {
                [release - Vec3::Y * 3.08, release + Vec3::Y * 41.]
            };
            assert_eq!(fx.release_point(&h, 0.12, Some(pair), fallback), fallback);
            assert_eq!(
                fx.release_point(&h, 0.25, Some([pair[1]; 2]), fallback),
                fallback
            );
            assert_eq!(fx.release_point(&h, 0.25, Some(pair), fallback), release);
            assert_eq!(fx.release_point(&h, 0.38, None, fallback), release);
            fx.reset();
            assert_eq!(fx.release_point(&h, 0.32, None, fallback), fallback);
            fx.quiet = true;
            fx.phase(&h, Effect::Art);
            assert_eq!(fx.release_point(&h, 0.25, Some(pair), fallback), fallback);
        }
    }
    #[test]
    fn bow_trace_waits_for_release_and_only_flares_at_arrival() {
        let trace = CastTrace {
            origin: Point::new(120., 300.),
            end: Point::new(240., 300.),
        };
        let sample = |age: f32, quiet: bool| {
            let mut fx = FightFx::new();
            fx.quiet = quiet;
            fx.arrow(trace, age, 1., true, false);
            fx.mesh
                .vertices
                .iter()
                .map(|v| v.position)
                .collect::<Vec<_>>()
        };
        let release = super::super::motion::ARCHER_RELEASE;
        assert!(sample(release, false).is_empty());
        let outbound = sample(release + 0.15, false);
        let tip = outbound.iter().map(|p| p.x).fold(0_f32, f32::max);
        assert!((174.0..210.).contains(&tip));
        let impact = sample(release + 0.33, false);
        assert!(impact.len() > outbound.len());
        assert!(impact.iter().any(|p| (p.x - 240.).abs() < 0.01));
        assert_eq!(sample(0.08, true), sample(0.58, true));
    }

    #[test]
    fn retreating_arrow_has_one_narrow_bolt_and_a_still_quiet_cue() {
        let trace = CastTrace {
            origin: Point::new(1110., 688.),
            end: Point::new(1238., 784.),
        };
        let origin = pos(trace.origin, 22.);
        let end = pos(trace.end, 22.);
        let delta = end - origin;
        let dir = delta.normalize();
        let sample = |t, quiet, small| {
            let mut fx = FightFx::new();
            fx.quiet = quiet;
            fx.begin(TICK, Some(1), 1);
            fx.limit = LOCAL;
            fx.retreating_arrow(trace, t, 0.6, small, false);
            assert!(fx.mesh.indices.len() <= LOCAL * 6);
            let points = fx
                .mesh
                .vertices
                .into_iter()
                .map(|v| v.position)
                .collect::<Vec<_>>();
            assert!(points.iter().all(|p| {
                let r = *p - origin;
                p.is_finite()
                    && (-0.001..=delta.length() + 0.001).contains(&r.dot(dir))
                    && r.cross(dir).y.abs() < 12.
            }));
            points
        };
        for small in [true, false] {
            let nocked = sample(0.16, false, small);
            let flight = sample(0.32, false, small);
            let clipped = sample(0.62, false, small);
            assert!(flight.len() > nocked.len());
            assert!(clipped.iter().any(|p| (*p - end).length() < 0.001));
            assert_eq!(sample(0.01, true, small), sample(0.99, true, small));
        }
    }

    #[test]
    fn physical_bolt_stays_between_contact_and_nock_in_both_dimensions() {
        let mut fx = FightFx::new();
        fx.limit = LOCAL;
        let tail = vec3(12., 18., 20.);
        let point = vec3(27., 19., 32.);
        let axis = vec3(15., 0., 12.).normalize();
        fx.fletched_bolt(tail, point, 1.5, 0.84, PEARL);
        assert!(fx.mesh.indices.len() <= 48 && fx.mesh.indices.len() >= 30);
        assert!(fx.mesh.vertices.iter().any(|v| v.position == point));
        assert!(
            fx.mesh
                .vertices
                .iter()
                .any(|v| v.color == <[u8; 4]>::from(alpha(SHAFT, 0.84 * 0.85)))
        );
        let end = (point - tail).dot(axis);
        assert!(fx.mesh.vertices.iter().all(|v| {
            let d = v.position - tail;
            d.is_finite()
                && (-0.001..=end + 0.001).contains(&d.dot(axis))
                && d.cross(axis).y.abs() < 4.
        }));
        let used = fx.mesh.indices.len();
        fx.fletched_bolt(point, point, 1.5, 0.84, PEARL);
        assert_eq!(fx.mesh.indices.len(), used);
    }

    #[test]
    fn blade_scratches_detach_at_confirmed_contact_not_from_a_miss() {
        let mut h = actor(School::JadeBlade, Effect::Strike, 8);
        let pair = [pos(h.at, 28.), pos(h.at, 28.) + Vec3::Z * 23.];
        let mut fx = FightFx::new();
        fx.begin(0., Some(h.id), 1);
        fx.phase(&h, Effect::Strike);
        fx.limit = LOCAL;
        fx.blade_contact(&h, pair, 0.225, 0.225, 1., false);
        assert!(fx.mesh.indices.is_empty());
        assert!(fx.clocks[0].contact[0].is_none());
        h.combo = 1;
        fx.blade_contact(&h, pair, 0.225, 0.225, 1., false);
        let pinned = fx.clocks[0].contact[0].unwrap().0;
        fx.blade_contact(&h, pair.map(|p| p + Vec3::X * 50.), 0.225, 0.34, 1., false);
        assert!(!fx.mesh.indices.is_empty());
        assert!(
            fx.mesh
                .vertices
                .iter()
                .all(|v| v.position.distance(pinned) < 12.)
        );
        fx.quiet = true;
        fx.mesh.indices.clear();
        fx.blade_contact(&h, pair, 0.225, 0.36, 1., false);
        assert!(fx.mesh.indices.is_empty());
    }

    #[test]
    fn active_magic_ward_seals_are_world_space_and_cancel_with_the_ward() {
        let mut h = actor(School::StoneStaff, Effect::SecondArt, 8);
        let at = Point::new(385., 735.);
        h.vow_ticks = 19;
        let mut fx = FightFx::new();
        fx.quiet = true;
        fx.begin(0., Some(h.id), 1);
        fx.player(&h, at, false, None);
        let first = fx
            .mesh
            .vertices
            .iter()
            .map(|v| v.position)
            .collect::<Vec<_>>();
        assert!(fx.mesh.vertices.iter().any(|v| v.color[2] > v.color[0]));
        assert!(fx.mesh.vertices.iter().all(|v| {
            let d = v.position - pos(at, 0.);
            d.x.hypot(d.z) > 5. && v.color[3] <= 154
        }));
        h.vow_ticks = 9;
        fx.begin(TICK, Some(h.id), 1);
        fx.player(&h, at, false, None);
        assert!(fx.mesh.vertices.iter().map(|v| v.position).eq(first));
        h.vow_ticks = 0;
        fx.begin(TICK, Some(h.id), 1);
        fx.player(&h, at, false, None);
        assert!(fx.mesh.indices.is_empty());
    }

    #[test]
    fn archer_arrow_is_pinned_to_the_resolved_target_even_after_movement() {
        let mut h = actor(School::MistFan, Effect::Art, 4);
        let origin = Point::new(1110., 688.);
        let end = Point::new(1250., 688.);
        h.arrow_trace = Some(CastTrace { origin, end });
        let mut fx = FightFx::new();
        let sample = |fx: &mut FightFx, h: &Hero, at: Point| {
            fx.begin(TICK, Some(h.id), 1);
            fx.player(h, at, true, None);
            fx.mesh
                .vertices
                .iter()
                .map(|v| v.position)
                .collect::<Vec<_>>()
        };
        let shot = sample(&mut fx, &h, origin);
        h.facing = Point::new(0., -1.);
        fx.reset();
        assert_eq!(sample(&mut fx, &h, Point::new(1120., 765.)), shot);
        assert!(!shot.is_empty());
        assert!(shot.iter().all(|p| (origin.x..=end.x).contains(&p.x)
            && (p.z - origin.z).abs() < 7.
            && p.is_finite()));
    }

    #[test]
    fn primary_builds_at_the_socket_then_keeps_world_space_after_turning() {
        for school in School::ALL {
            for low in [true, false] {
                let mut h = actor(school, Effect::Art, 8);
                h.facing = Point::new(0., 1.);
                let base = Point::new(300., 450.);
                let p = pos(base, 0.);
                let pair = match school {
                    School::JadeBlade => [p + vec3(-4., 26., 19.), p + vec3(-4., 26., 42.)],
                    School::MistFan => [p + vec3(-2., 16., 21.), p + vec3(-2., 38., 21.)],
                    School::StoneStaff => [p + vec3(-3., 0.94, 8.), p + vec3(-3., 45.04, 8.)],
                };
                let mut fx = FightFx::new();
                fx.begin(TICK, Some(h.id), 1);
                fx.player(&h, base, low, Some(pair));
                assert!(fx.clocks[0].contact.iter().all(Option::is_none));
                assert!(!fx.mesh.indices.is_empty());
                h.effect_ticks = 6;
                fx.begin(TICK, Some(h.id), 1);
                fx.player(&h, base, low, Some(pair));
                let expected = match school {
                    School::JadeBlade => pair[0].lerp(pair[1], 0.86),
                    School::MistFan => (pair[0] + pair[1]) * 0.5,
                    School::StoneStaff => p + vec3(-3., 4., 8.),
                };
                assert!(fx.clocks[0].contact[0].unwrap().0.distance(expected) < 0.001);
                // Once cast, looking back while moving away does not tow the wave.
                h.effect_ticks = 4;
                let mut project = |h: &Hero, at: Point| {
                    fx.begin(0., Some(h.id), 1);
                    fx.player(h, at, low, None);
                    fx.mesh
                        .vertices
                        .iter()
                        .map(|v| v.position)
                        .collect::<Vec<_>>()
                };
                let initial = project(&h, base);
                h.facing = Point::new(0., -1.);
                assert_eq!(project(&h, Point::new(329., 405.)), initial);
                assert!(!initial.is_empty());
            }
        }
    }

    #[test]
    fn live_j_reflection_stays_with_equipment_without_a_second_estimated_swing() {
        for school in School::ALL {
            for combo in 0..=3 {
                let mut h = actor(school, Effect::Strike, 7);
                h.combo = combo;
                let a = pos(h.at, 24.) - Vec3::X * 8.;
                let b = a + Vec3::Y * 18.;
                let mut fx = FightFx::new();
                fx.begin(TICK, Some(h.id), 1);
                fx.player(&h, h.at, true, Some([a, b]));
                assert!(fx.mesh.vertices.iter().all(|v| {
                    let d = v.position - a;
                    (d - Vec3::Y * d.y.clamp(0., 18.)).length() < 10.
                }));
                assert!(fx.mesh.vertices.iter().any(|v| v.color[3] > 0));
            }
        }
    }

    #[test]
    fn point_blank_flash_keeps_its_first_axis_and_forgets_it_at_reset() {
        let mut h = actor(School::JadeBlade, Effect::SecondArt, 10);
        h.second_art_trace = Some(CastTrace {
            origin: h.at,
            end: h.at,
        });
        let mut fx = FightFx::new();
        let at = Point::new(0., 0.);
        let sample = |fx: &mut FightFx, h: &Hero| {
            fx.begin(0., Some(h.id), 1);
            fx.player(h, at, true, None);
            fx.mesh
                .vertices
                .iter()
                .map(|v| v.position)
                .collect::<Vec<_>>()
        };
        h.facing = Point::new(1., 0.);
        let p = sample(&mut fx, &h);
        assert!(!p.is_empty());
        h.facing = Point::new(0., -1.);
        assert_eq!(sample(&mut fx, &h), p);
        fx.reset();
        assert_ne!(sample(&mut fx, &h), p);
    }

    #[test]
    fn vow_ridges_do_not_outlive_the_real_ward_or_hide_the_centre() {
        let mut h = actor(School::StoneStaff, Effect::SecondArt, 8);
        h.second_art_trace = Some(CastTrace {
            origin: h.at,
            end: h.at,
        });
        for count in [1, MAX_PLAYERS] {
            for low in [true, false] {
                let mut fx = FightFx::new();
                h.vow_ticks = 15;
                let at = Point::new(0., 0.);
                fx.begin(TICK, (count > 1).then_some(h.id + 1), count);
                fx.player(&h, at, low, None);
                assert!(!fx.mesh.vertices.is_empty());
                assert!(fx.mesh.indices.len() / 6 < fx.remote_budget.min(LOCAL));
                assert!(
                    fx.mesh
                        .vertices
                        .iter()
                        .all(|v| v.position.x.hypot(v.position.z) > 5.)
                );
                h.vow_ticks = 0;
                fx.begin(TICK, (count > 1).then_some(h.id + 1), count);
                fx.player(&h, at, low, None);
                assert!(fx.mesh.vertices.is_empty());
            }
        }
    }
}

#[cfg(test)]
mod guide_tests {
    use super::*;

    #[test]
    fn local_guide_respects_geometry_cap_and_quiet_settings() {
        let p = Point::new(330., 690.);
        let to = Point::new(350., 690.);
        let mut fx = FightFx::new();
        fx.quiet = true;
        for low in [true, false] {
            fx.begin(0.016, None, 0);
            fx.guide(Some(p), Some((p, to)), Some((to, false, true)), 1., low);
            assert_eq!(fx.mesh.indices.len() / 6, if low { 14 } else { 22 });
            assert_eq!(fx.limit, IMPACTS);
            assert!(fx.mesh.vertices.iter().all(|v| v.position.is_finite()));
            let pose: Vec<_> = fx.mesh.vertices.iter().map(|v| v.position).collect();
            fx.begin(0.016, None, 0);
            fx.guide(Some(p), Some((p, to)), Some((to, false, true)), 21., low);
            assert_eq!(
                pose,
                fx.mesh
                    .vertices
                    .iter()
                    .map(|v| v.position)
                    .collect::<Vec<_>>()
            );
        }
    }
}
