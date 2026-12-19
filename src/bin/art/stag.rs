//! Storm Antler. An original elk guardian authored directly in game units.
//! The loft profiles, cast shoulder, wool collar and coat are built once.
//! No mesh decoding, texture files or transient allocations on the draw path.
use lantern_vale::world::{Point, Telegraph};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

#[path = "stag/hide.rs"]
mod hide;
const GROUND: usize = 0;
const SPINE: usize = 1;
const MANE: usize = 2;
const HEAD: usize = 3;
const TAIL: usize = 4;
const EAR: usize = 5;
const LEG: usize = 7;
const COUNT: usize = LEG + 4 * 4;
const SOOT: u32 = 0x28201c;
const MUSK: u32 = 0x4f3930;
const SABLE: u32 = 0x82583c;
const OCHRE: u32 = 0xb1865b;
const IVORY: u32 = 0xdac6a8;
const BRONZE: u32 = 0x966536;
const RIM: u32 = 0xd5b17a;
const BONE: u32 = 0xc4ae8c;
const PATINA: u32 = 0x466258;
const STORM: u32 = 0xd6c7a3;
const LIGHT: u32 = 0xe7eee7;
fn rgba(c: u32) -> [u8; 4] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}
fn mix(a: u32, b: u32, k: f32) -> u32 {
    let c = rgba(a);
    let d = rgba(b);
    let t = k.clamp(0., 1.);
    let f = |j: usize| (c[j] as f32 + (d[j] as f32 - c[j] as f32) * t) as u32;
    f(0) << 16 | f(1) << 8 | f(2)
}
fn ease(k: f32) -> f32 {
    let t = k.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
// A small bind-space grain map: anisotropic fine guard hairs over two
// octaves of lower-frequency mottling. Mips suppress crawling at distance.
fn grain(low: bool) -> Texture2D {
    let n = if low { 128 } else { 256 };
    let mut data = Vec::with_capacity(n * n * 4);
    let noise = |x: f32, y: f32| {
        let hash =
            |i: u32, j: u32| super::hash(i.wrapping_mul(127).wrapping_add(j.wrapping_mul(95477)));
        let i = x as u32;
        let j = y as u32;
        let tx = ease(x.fract());
        let ty = ease(y.fract());
        let row = |j| hash(i, j) * (1. - tx) + hash(i + 1, j) * tx;
        row(j) * (1. - ty) + row(j + 1) * ty
    };
    for y in 0..n {
        for x in 0..n {
            let u = x as f32 * 256. / n as f32;
            let v = y as f32 * 256. / n as f32;
            let cloud = noise(u * 0.12, v * 0.12);
            let flow = v + 2.1 * (u * 0.071 + v * 0.024).sin() + 2.3 * cloud;
            let guard = noise(u * 0.15, 3.7 + 0.92 * flow + u * 0.44);
            let fibre = noise(u * 0.098, 5.2 + flow * 0.46 + u * 0.11);
            let mottle = noise(u * 0.04, v * 0.048);

            let salt = super::hash((y * n + x) as u32);
            let val =
                (122. + 21. * cloud + 87. * guard + 31. * salt + 26. * fibre + 21. * mottle) as u8;
            data.extend([val, val, val, 255]);
        }
    }
    let texture = Texture2D::from_rgba8(n as u16, n as u16, &data);
    super::mipmap(&texture, false);
    texture
}
struct Bind {
    p: Vec3,
    n: Vec3,
    bone: usize,
    glow: u32,
    root: f32,
    shadow: Option<u8>,
}
struct Batch {
    mesh: Mesh,
    bind: Vec<Bind>,
}
impl Batch {
    fn vertex(&mut self, p: Vec3, n: Vec3, bone: usize, c: u32) {
        let uv = vec2(0.5 + p.z / 105. + p.x / 157., (p.y + 10. + p.x * 0.3) / 96.);
        let glow = if c == LIGHT || c == STORM { c } else { 0 };
        // Blend the scapula and haunch into the barrel. A rigid thigh
        // pivot otherwise visibly hinges out of the torso at full stride.
        let root = if bone >= LEG && (bone - LEG).is_multiple_of(4) {
            ease((p.y - if bone >= LEG + 8 { 19.1 } else { 20.4 }) / 9.2)
        } else {
            0.
        };
        self.bind.push(Bind {
            p,
            n,
            bone,
            glow,
            root,
            shadow: None,
        });
        self.mesh.vertices.push(Vertex {
            position: p,
            normal: n.extend(0.),
            color: if bone == GROUND {
                [23, 18, 21, 74]
            } else {
                rgba(c)
            },
            uv,
        });
    }
}
struct Sculpt {
    low: bool,
    batches: Vec<Batch>,
}
#[derive(Clone, Copy)]
struct Ring(Vec3, f32, f32, usize, u32);
fn r(y: f32, z: f32, w: f32, h: f32, j: usize, c: u32) -> Ring {
    Ring(vec3(0., y, z), w, h, j, c)
}
fn flat(_: usize, _: f32, c: u32) -> u32 {
    c
}
impl Sculpt {
    fn space(&mut self, n: usize) -> &mut Batch {
        if self
            .batches
            .last()
            .is_none_or(|b| b.mesh.indices.len() + 3 * n > 3600)
        {
            self.batches.push(Batch {
                mesh: Mesh {
                    vertices: vec![],
                    indices: vec![],
                    texture: None,
                },
                bind: vec![],
            });
        }
        self.batches.last_mut().unwrap()
    }
    fn facet<const N: usize>(&mut self, j: usize, p: [Vec3; N], c: u32) {
        let b = self.space(N - 2);
        let start = b.bind.len() as u16;
        let mut n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        // Fine locks are two-sided. Retain their slope, but blend the
        // lighting toward the growth direction of the underlying coat.
        if j == MANE {
            let center = p.iter().copied().sum::<Vec3>() / N as f32;
            let radial = vec3(center.x * 0.94, 0.75, center.z - 12.3).normalize_or(Vec3::Z);
            if n.dot(radial) < 0. {
                n = -n;
            }
            n = n.lerp(radial, 0.71).normalize_or(radial);
        }
        for q in p {
            b.vertex(q, n, j, c)
        }
        for i in 1..N as u16 - 1 {
            b.mesh.indices.extend([start, start + i, start + i + 1])
        }
    }
    // Transport the frame along each horn, including backward sweeps. A
    // fixed world axis would twist and flatten the horizontal brow tines.
    fn loft(&mut self, rings: &[Ring], sides: usize, dye: impl Fn(usize, f32, u32) -> u32) {
        let b = self.space((rings.len() - 1) * 2 * sides);
        let first = b.bind.len();
        let cast = rings.iter().all(|r| matches!(r.4, BRONZE | PATINA | RIM));
        let mut side = Vec3::X;
        for (i, &Ring(p, rx, ry, j, c)) in rings.iter().enumerate() {
            let t =
                (rings[(i + 1).min(rings.len() - 1)].0 - rings[i.saturating_sub(1)].0).normalize();
            let up = t.cross(side).normalize_or(Vec3::Y);
            side = up.cross(t).normalize_or(Vec3::Z);
            for k in 0..sides {
                let a = k as f32 * TAU / sides as f32;
                let (s, h) = a.sin_cos();
                let point = p + side * (rx * s) + up * (ry * h);
                b.vertex(
                    point,
                    (side * (ry * s) + up * (rx * h)).normalize_or_zero(),
                    j,
                    dye(i, a, c),
                );
                if i != 0 {
                    let off = first + (i - 1) * sides;
                    let x = off + k;
                    let y = off + (k + 1) % sides;
                    b.mesh
                        .indices
                        .extend([x, x + sides, y, y, x + sides, y + sides].map(|v| v as u16));
                }
            }
        }
        // Use surface derivatives so the tapered muzzle, hocks and tips of
        // the antlers are shaded according to their true slope.
        for i in 0..rings.len() {
            for k in 0..sides {
                let slot = |i: usize, k: usize| first + i * sides + k;
                let v = slot(i, k);
                let f = b.bind[slot((i + 1).min(rings.len() - 1), k)].p
                    - b.bind[slot(i.saturating_sub(1), k)].p;
                let s =
                    b.bind[slot(i, (k + 1) % sides)].p - b.bind[slot(i, (k + sides - 1) % sides)].p;
                b.bind[v].n = f.cross(s).normalize_or(b.bind[v].n);
                if cast {
                    b.mesh.vertices[v].normal.w = -27.;
                }
            }
        }
    }
    fn twig<const N: usize>(&mut self, j: usize, line: [(Vec3, f32, u32); N], n: usize) {
        self.loft(&line.map(|(p, w, c)| Ring(p, w, w, j, c)), n, flat);
    }
    fn create(low: bool) -> Self {
        let mut m = Self {
            low,
            batches: vec![],
        };
        let n = if low { 10 } else { 18 };
        let small = if low { 6 } else { 10 };
        for k in 0..n {
            let edge = |i: usize| {
                let a = i as f32 * TAU / n as f32;
                vec3(a.cos() * 13.4, 0.14, a.sin() * 24.)
            };
            m.facet(GROUND, [vec3(0., 0.14, 0.), edge(k + 1), edge(k)], 0);
            let b = m.batches.last_mut().unwrap();
            for (index, v) in b.mesh.vertices.iter_mut().rev().take(3).enumerate() {
                v.color[3] = if index == 2 { 118 } else { 0 };
            }
        }
        // High narrow withers and white rump patch, rising flank tuck, deep chest.
        m.loft(
            &[
                r(25., -17., 0.1, 0.1, SPINE, IVORY),
                r(25., -15.8, 4.9, 4.7, SPINE, IVORY),
                r(25., -13.2, 6.5, 7.4, SPINE, OCHRE),
                r(24.5, -10., 7.1, 8.6, SPINE, OCHRE),
                r(24.7, -6., 6.12, 7.54, SPINE, OCHRE),
                r(24.3, -2., 6.6, 7.9, SPINE, OCHRE),
                r(24., 2., 7.46, 9.09, SPINE, OCHRE),
                r(24.2, 6., 7.75, 10.44, SPINE, SABLE),
                r(24.6, 10., 7.32, 10.49, SPINE, MUSK),
                r(25., 13., 5.53, 9.05, SPINE, MUSK),
                r(25., 15., 2., 5.1, SPINE, SOOT),
                r(25., 15.9, 0.1, 0.2, SPINE, SOOT),
            ],
            n,
            |i, a, c| {
                let back = mix(
                    c,
                    MUSK,
                    (a.cos() - 0.48) * 1.61 + 0.09 * (a * 4. + i as f32).sin(),
                );
                mix(back, IVORY, (-a.cos() - 0.52) * 1.74)
            },
        );
        m.loft(
            &[
                r(24., 8., 5.6, 6.2, SPINE, MUSK),
                r(27., 9.9, 7.1, 8.1, SPINE, SOOT),
                r(30., 11.8, 6.2, 7.9, MANE, MUSK),
                r(34., 13., 5.91, 7.58, MANE, MUSK),
                r(38., 14.8, 4.61, 6.37, MANE, SABLE),
                r(41.6, 16.8, 3.87, 4.91, HEAD, OCHRE),
                r(42., 18.4, 2.4, 2.6, HEAD, MUSK),
            ],
            n,
            |_, a, c| mix(c, SOOT, (-a.cos() - 0.34) * 1.31),
        );
        // A short white scut, not the long swishing tail of a horse.
        m.loft(
            &[
                r(29., -14., 1.6, 1.4, TAIL, MUSK),
                r(27., -17.2, 2., 1.5, TAIL, OCHRE),
                r(24., -18.2, 1.6, 1.3, TAIL, IVORY),
                r(21.4, -17.8, 0.05, 0.05, TAIL, IVORY),
            ],
            small,
            flat,
        );
        m.loft(
            &[
                r(42., 14., 1.3, 1.8, HEAD, MUSK),
                r(42., 16., 3.5, 4., HEAD, SABLE),
                r(42., 18., 4.65, 4.7, HEAD, OCHRE),
                r(41.7, 20., 4.9, 4.9, HEAD, SABLE),
                r(41.1, 22., 4.4, 4.6, HEAD, OCHRE),
                r(40.1, 24., 3.25, 3.81, HEAD, OCHRE),
                r(38.8, 26., 2.92, 3.11, HEAD, OCHRE),
                r(37.4, 28.1, 2.71, 2.29, HEAD, SABLE),
                r(37.15, 29.6, 2.13, 1.69, HEAD, IVORY),
                r(37.1, 30.1, 0.1, 0.1, HEAD, SOOT),
            ],
            n,
            |index, a, c| {
                let lateral = a.sin().abs();
                let stripe = ease((0.44 - (a.cos() + 0.26).abs()) / 0.38) * lateral;
                let cheek = if (3..=6).contains(&index) {
                    stripe * 0.36
                } else {
                    0.
                };
                mix(mix(c, BONE, cheek), IVORY, (-a.cos() - 0.29) * 2.)
            },
        );
        m.loft(
            &[
                r(38., 27.9, 2.6, 1.5, HEAD, MUSK),
                r(37.96, 29.1, 2.59, 1.48, HEAD, SOOT),
                r(37.9, 30.35, 1.88, 1.15, HEAD, SOOT),
                r(37.73, 30.57, 0.001, 0.001, HEAD, SOOT),
            ],
            small,
            flat,
        );
        for i in 0..2 {
            m.crown(i);
            m.face(i);
            m.ruff(i);
            m.sinew(i);
        }
        for k in 0..4 {
            m.limb(k, small);
            let sole = rest(k)[3];
            let segments = if low { 7 } else { 12 };
            for i in 0..segments {
                let edge = |j: usize| {
                    let a = j as f32 * TAU / segments as f32;
                    vec3(a.sin() * 3.24, 0., a.cos() * 4.8)
                };
                let center = vec3(sole.x, 0.172, sole.z + 0.81);
                m.facet(GROUND, [center, center + edge(i), center + edge(i + 1)], 0);
                let b = m.batches.last_mut().unwrap();
                for (j, v) in b.bind.iter_mut().rev().take(3).enumerate() {
                    v.shadow = Some(k as u8);
                    v.root = if j == 2 { 1. } else { 0. };
                }
            }
        }
        m
    }
    fn limb(&mut self, k: usize, n: usize) {
        let [base, joint, heel, sole] = rest(k);
        let bone = LEG + k * 4;
        let hind = k >= 2;
        let swell = if hind { 1.15 } else { 1. };
        let axis = if hind { 1. } else { -1. };
        let along = |v: f32| Vec3::Z * (axis * v);
        self.loft(
            &[
                Ring(base + Vec3::Y * 3.8, 1.2, 1.9, bone, SABLE),
                Ring(
                    base,
                    3.62 * swell,
                    4.72 * swell,
                    bone,
                    if hind { OCHRE } else { MUSK },
                ),
                Ring(
                    base.lerp(joint, 0.47) + along(-0.54),
                    3.1 * swell,
                    4.63 * swell,
                    bone,
                    if hind { OCHRE } else { SABLE },
                ),
                Ring(
                    base.lerp(joint, 0.8),
                    2.45 * swell,
                    3.5 * swell,
                    bone,
                    SABLE,
                ),
                Ring(joint, 2.24, 2.67, bone + 1, SABLE),
                Ring(joint.lerp(heel, 0.33), 1.71, 2.02, bone + 1, MUSK),
                Ring(joint.lerp(heel, 0.71), 1.29, 1.59, bone + 1, SOOT),
                Ring(heel, 1.5, 1.64, bone + 2, MUSK),
                Ring(heel.lerp(sole, 0.61), 1.09, 1.26, bone + 2, SOOT),
                Ring(sole + vec3(0., 1.36, -0.34), 1.38, 1.6, bone + 3, SOOT),
                Ring(sole, 0.84, 1.3, bone + 3, SOOT),
            ],
            n + 2,
            flat,
        );
        for side in [-1., 1.] {
            let p = |x: f32, y, z| sole + vec3(side * x, y, z);
            self.loft(
                &[
                    Ring(p(0.53, 1.33, 0.76), 0.65, 1.4, bone + 3, MUSK),
                    Ring(p(0.69, 0.68, 0.76), 0.86, 1.77, bone + 3, SOOT),
                    Ring(p(0.84, -0.31, 0.76), 0.77, 2.13, bone + 3, 0x171819),
                    Ring(p(0.84, -0.47, 0.76), 0.62, 1.94, bone + 3, SOOT),
                ],
                n,
                flat,
            );
        }
    }
}
fn rest(k: usize) -> [Vec3; 4] {
    let s = if k.is_multiple_of(2) { -1. } else { 1. };
    if k < 2 {
        [
            vec3(s * 4.84, 26.6, 10.4),
            vec3(s * 5.1, 17., 3.98),
            vec3(s * 5., 6.6, 10.75),
            vec3(s * 5.06, 0.58, 11.66 + s * 1.78),
        ]
    } else {
        [
            vec3(s * 4.21, 25.03, -11.1),
            vec3(s * 4.7, 16.8, -5.7),
            vec3(s * 4.51, 9.1, -15.2),
            vec3(s * 4.44, 0.58, -13.02 - s * 1.37),
        ]
    }
}
fn about(p: Vec3, q: Quat) -> Mat4 {
    Mat4::from_rotation_translation(q, p - q * p)
}
fn link(a: Vec3, b: Vec3, from: Vec3, to: Vec3) -> Mat4 {
    let q = Quat::from_rotation_arc((b - a).normalize(), (to - from).normalize());
    Mat4::from_rotation_translation(q, from - q * a)
}
const STEP: f32 = 39.;
const HOLD: f32 = 0.56;
// The foot moves opposite the body at exactly the traveled speed
// through support. The swing curve matches that tangent at *both*
// boundaries; a toe continues back a fraction before the hock folds.
fn hoofpath(k: usize, stride: f32, c: Cue) -> (f32, f32, f32) {
    let walk = [0., 0.5, 0.24, 0.74][k];
    let trot = [0., 0.5, 0.50, 1.][k];
    let gallop = [0., 0.145, 0.52, 0.666][k];
    let phase = walk + (trot - walk) * c.trot;
    let t = (stride + phase + (gallop - phase) * c.gallop).rem_euclid(1.);
    let hold = HOLD - 0.123 * c.trot - 0.154 * c.gallop;
    let reach = c.step();
    let sweep = reach * (hold * 0.5 - t);
    if t <= hold {
        return (sweep, 0., 0.);
    }
    let f = (t - hold) / (1. - hold);
    let lift = (PI * f).sin().powi(2);
    let clear = (if k < 2 { 5.41 } else { 4.83 }) + c.trot * 0.96 + c.gallop * 1.88;
    let curl = (0.71 + 0.56 * c.gallop) * lift * (1. - f);
    (sweep + reach * ease(f), clear * lift, curl)
}
#[derive(Default, Copy, Clone)]
struct Cue {
    // Both patterns lead into the same grounded recovery, but a charge
    // drops its crown, whereas the ring lifts both front hooves.
    coil: f32,
    rear: f32,
    slam: f32,
    recoil: f32,
    flare: f32,
    thrust: f32,
    scrape: f32,
    trot: f32,
    gallop: f32,
    brake: f32,
    opening: f32,
    impact: f32,
}
impl Cue {
    fn step(self) -> f32 {
        STEP + 7.2 * self.trot + 23.8 * self.gallop
    }
    fn wind(charge: bool, t: f32) -> Self {
        let mut v = Self {
            flare: ease((t - 0.07) / 0.79),
            ..Self::default()
        };
        if charge {
            v.coil = ease(t / 0.63);
            v.thrust = ease((t - 0.88) / 0.12);
            // Scrape the near foot through loose gravel, set it hard,
            // hold the sight line, then spring on the last server ticks.
            let paw =
                |phase: f32, width: f32| (PI * ((t - phase) / width).clamp(0., 1.)).sin().powi(2);
            v.scrape = paw(0.13, 0.32) + 0.68 * paw(0.49, 0.24);
        } else {
            v.slam = ease((t - 0.83) / 0.17);
            v.rear = ease((t - 0.14) / 0.55) * (1. - v.slam);
            v.coil = 0.39 * ease(t / 0.17) * (1. - ease((t - 0.17) / 0.19));
        }
        v
    }
    fn aftermath(self, charge: bool, broken: bool, age: f32) -> Self {
        let hold = 1. - ease((age - 0.07) / if broken { 0.82 } else { 0.62 });
        let drop = 1. - ease(age / 0.15);
        let surge = if broken {
            0.
        } else {
            1. - ease((age - 0.23) / 0.32)
        };
        let end = Self::wind(charge, 1.);
        let target = if broken { Self::default() } else { end };
        Self {
            coil: self.coil * drop + target.coil * (1. - drop) * surge,
            thrust: self.thrust * drop + target.thrust * (1. - drop) * surge,
            rear: self.rear * drop,
            slam: self.slam * drop + target.slam * (1. - drop) * hold,
            recoil: if broken { ease(age / 0.11) * hold } else { 0. },
            flare: self.flare * (1. - ease(age / 0.31)),
            scrape: self.scrape * drop,
            brake: if charge && !broken {
                ease((age - 0.215) / 0.098) * (1. - ease((age - 0.321) / 0.22))
            } else {
                0.
            },
            impact: if !charge && !broken {
                (age * 28.).sin() * (-age * 8.7).exp()
            } else {
                0.
            },
            ..Self::default()
        }
    }
}
type Skeleton = [Mat4; COUNT];
fn rig(time: f32, stride: f32, moving: f32, c: Cue, hurt: f32) -> Skeleton {
    let mut m = [Mat4::IDENTITY; COUNT];
    let tilt = Quat::from_rotation_x;
    let bank = Quat::from_rotation_z;
    let yaw = Quat::from_rotation_y;
    let walk = moving * (1. - c.rear) * (1. - c.opening);
    let bound = walk * c.gallop;
    let pinned = c.opening;
    let heave = 0.5 + 0.5 * (time * 6.13).sin();
    let step = TAU * stride;
    let breath = (time * 1.66).sin();
    let calm = 1. - (c.flare + c.rear + c.slam + c.coil + c.recoil + hurt + pinned).min(1.);
    let look = (time * 0.75).sin().powi(5) * calm;
    // Mid-support bears weight. Suspension is most pronounced in the
    // extended gallop; the hocks fold under before the next touchdown.
    let gait_dip = (0.74 + 1.14 * c.trot) * walk * (0.52 - 0.48 * (2. * step + 0.25).cos());
    let brace = pinned * (1. - 0.37 * c.recoil);
    let shift = vec3(
        0.53 * walk * step.cos() + 1.3 * c.recoil - 1.08 * brace,
        0.23 * breath - gait_dip - 2.63 * c.coil - 3.8 * c.slam - 1.71 * c.recoil - 0.76 * hurt
            + 1.26 * bound * (2. * step + 1.12).cos()
            - 1.64 * c.brake
            - (2.58 + 0.69 * heave) * brace
            - 1.24 * c.impact,
        -2.65 * c.coil + 5.12 * c.thrust - 2.21 * c.recoil - 0.85 * hurt + 1.85 * c.brake
            - 1.69 * brace,
    );
    m[SPINE] = Mat4::from_translation(shift)
        * about(
            vec3(0., 25., -11.),
            tilt(
                -0.42 * c.rear
                    + 0.069 * c.coil
                    + 0.098 * c.slam
                    + 0.061 * brace
                    + 0.071 * c.brake
                    + 0.025 * c.impact
                    + 0.063 * bound * step.sin(),
            ),
        )
        * about(
            vec3(0., 25., 0.),
            bank(0.028 * step.sin() * walk - 0.09 * c.recoil) * yaw(0.045 * step.cos() * walk),
        );
    m[MANE] = m[SPINE]
        * about(
            vec3(0., 26.9, 10.),
            tilt(
                0.031 * breath
                    + 0.061 * (step * 2.).sin() * walk
                    + 0.57 * c.coil
                    + 0.43 * brace
                    + 0.082 * c.impact
                    - 0.14 * c.brake
                    + 0.097 * walk * c.trot
                    - 0.11 * c.rear
                    + 0.28 * c.slam
                    + 0.21 * c.recoil
                    - 0.097 * hurt,
            ) * yaw(0.13 * look - 0.17 * c.recoil),
        );
    m[HEAD] = m[MANE]
        * about(
            vec3(0., 41.8, 17.),
            tilt(
                0.043 * breath + 0.44 * c.coil + (0.31 + heave * 0.067) * brace + 0.11 * c.impact
                    - 0.14 * c.brake
                    + 0.12 * c.rear
                    + 0.25 * c.slam
                    - 0.2 * c.thrust
                    + 0.21 * c.recoil
                    - 0.12 * hurt,
            ) * yaw(0.23 * look + 0.04 * walk * step.cos() + 0.21 * c.recoil)
                * bank(-0.06 * look + 0.12 * hurt + 0.19 * c.recoil - 0.19 * brace),
        );
    m[TAIL] = m[SPINE]
        * about(
            vec3(0., 28., -15.),
            bank((time * 2.6).sin() * 0.28)
                * tilt(0.3 * walk + 0.45 * c.coil + 0.31 * bound - 0.21 * brace),
        );
    for i in 0..2 {
        let side = if i == 0 { -1. } else { 1. };
        let flick = (time * 2.71 + side * 0.83).cos().max(0.).powi(23);
        m[EAR + i] = m[HEAD]
            * about(
                vec3(side * 3.2, 43.1, 17.3),
                yaw(side * (0.33 * flick + 0.66 * c.coil + 0.15 * look + 0.38 * brace))
                    * bank(side * (0.18 * flick - 0.22 * c.rear - 0.39 * brace)),
            );
    }
    // Four-beat walking order: off hind, off front, near hind, near front.
    // The canonical stride is advanced by travel, not the animation clock.
    // Articulated elbows and backward-bending hocks keep the planted feet fixed.
    for k in 0..4 {
        let [base, joint, heel, sole] = rest(k);
        let hind = k >= 2;
        let (forward, lift, roll) = hoofpath(k, stride, c);
        let gathering = if hind { 0. } else { c.rear };
        let scrape = if k == 0 { c.scrape } else { 0. };
        // Spread the loading feet under braking. Leave the hind pair
        // seated on the original ground through rears and heavy impacts.
        let side = sole.x.signum();
        let brace_step = if hind {
            0.
        } else {
            brace * ease(1. - c.recoil) + c.brake
        };
        let paw = sole
            + vec3(0., lift, forward) * walk
            + vec3(
                0.84 * side * brace_step,
                16.6 * gathering + 3.9 * scrape,
                3.9 * gathering - 4.2 * scrape + (2.21 + 0.49 * side) * brace_step,
            );
        let curl = tilt(roll * walk + 0.76 * gathering + 0.31 * scrape);
        let ankle = paw + curl * (heel - sole);
        let shoulder = m[SPINE].transform_point3(base);
        let direction = (ankle - shoulder).normalize_or(-Vec3::Y);
        let upper = base.distance(joint);
        let lower = joint.distance(heel);
        let d = ankle
            .distance(shoulder)
            .clamp((upper - lower).abs() + 0.01, upper + lower - 0.01);
        let along = (upper * upper - lower * lower + d * d) / (2. * d);
        let bend = direction.cross(Vec3::X).normalize_or(Vec3::Z) * if hind { 1. } else { -1. };
        let knee =
            shoulder + direction * along + bend * (upper * upper - along * along).max(0.).sqrt();
        let j = LEG + k * 4;
        m[j] = link(base, joint, shoulder, knee);
        m[j + 1] = link(joint, heel, knee, ankle);
        m[j + 2] = link(heel, sole, ankle, paw);
        m[j + 3] = Mat4::from_translation(paw - sole) * about(sole, curl);
    }
    m
}
#[derive(Default)]
struct Track {
    last: Option<(Point, f64)>,
    yaw: f32,
    stride: f32,
    moving: f32,
    moved_at: f64,
    pace: f32,
    trot: f32,
    gallop: f32,
    open: f32,
    warning: Option<(bool, u8, f64, Cue)>,
    release: Option<(bool, bool, f64, Cue)>,
}
impl Track {
    fn sample(
        &mut self,
        now: f64,
        at: Point,
        facing: Point,
        warning: Option<Telegraph>,
        hit: u8,
        engaged: bool,
        opening_ticks: u8,
    ) -> Cue {
        let (old, then) = self.last.unwrap_or((at, now));
        let delta = at.distance(old);
        let reset = self.last.is_none() || now - then > 0.5 || delta > 85.;
        if reset {
            *self = Self {
                yaw: if engaged {
                    facing.x.atan2(facing.z)
                } else {
                    1.44
                },
                ..Self::default()
            };
        }
        self.last = Some((at, now));
        let dt = ((now - then) as f32).clamp(0.001, 0.12);
        let travel = if reset { 0. } else { delta };
        let speed = travel / dt;
        let mut heading = self.yaw;
        let mut reverse = false;
        if travel > 0.006 {
            let dir = vec2(at.x - old.x, at.z - old.z).normalize();
            reverse = engaged && speed < 135. && dir.dot(vec2(facing.x, facing.z)) < -0.7;
            heading = if reverse {
                (-dir.x).atan2(-dir.y)
            } else {
                dir.x.atan2(dir.y)
            };
        }
        let mut cue = Cue::default();
        if let Some(w) = warning {
            let charge = w.direction.is_some();
            if let Some(dir) = w.direction {
                heading = dir.x.atan2(dir.z)
            }
            // Interpolate only within a single authoritative tick. Packet loss
            // cannot trigger the attack or make a cancelled tell show a full blast.
            let first = self
                .warning
                .filter(|(was, left, _, _)| *was == charge && *left == w.ticks)
                .map_or(now, |(_, _, stamp, _)| stamp);
            let partial = (((now - first) as f32) / lantern_vale::world::TICK).clamp(0., 0.98);
            let t = 1. - (w.ticks as f32 - partial) / w.initial.max(1) as f32;
            cue = Cue::wind(charge, t);
            self.warning = Some((charge, w.ticks, first, cue));
            self.release = None;
        } else if engaged {
            if let Some((charge, left, _, prev)) = self.warning.take() {
                self.release = Some((
                    charge,
                    opening_ticks > 0 || (left > 3 && hit > 0),
                    now,
                    prev,
                ));
            }
            if let Some((charge, broken, stamp, prev)) = self.release {
                let age = (now - stamp) as f32;
                cue = prev.aftermath(charge, broken, age);
                if charge && !broken && age < 0.27 {
                    heading = self.yaw;
                    reverse = false;
                }
                if age > 1.1 {
                    self.release = None;
                }
            }
        } else {
            self.warning = None;
            self.release = None;
        }
        let diff = heading - self.yaw;
        let turn = if warning.is_some() { 20. } else { 8. };
        self.yaw += diff.sin().atan2(diff.cos()) * (dt * turn).min(1.);
        let signed = if reverse { -travel } else { travel };
        // Recover a measured pace without treating repeated snapshots
        // as alternating full-speed and stationary frames. Do not let
        // one correction turn an ordinary walk into a gallop.
        let recent = now - self.moved_at < 0.067 && self.moved_at > 0.;
        let pace = if speed > 1. || !recent {
            speed.min(310.)
        } else {
            self.pace
        };
        self.pace += (pace - self.pace) * (1. - (-14. * dt).exp());
        let run = matches!(self.release,Some((true,false,stamp,_)) if now-stamp<0.308);
        let rush = if run && self.pace > 54. {
            ease((self.pace - 54.) / 90.)
        } else {
            0.
        };
        let trot = ease((self.pace - 31.) / 44.).max(rush);
        self.trot += (trot - self.trot) * (1. - (-19. * dt).exp());
        self.gallop += (rush - self.gallop) * (1. - (-30. * dt).exp());
        let vulnerable = if engaged && warning.is_none() {
            ease(opening_ticks as f32 / 6.)
        } else {
            0.
        };
        self.open += (vulnerable - self.open) * (1. - (-15. * dt).exp());
        cue.trot = self.trot;
        cue.gallop = self.gallop;
        cue.opening = self.open;
        self.stride = (self.stride + signed / cue.step()).rem_euclid(1.);
        // Smooth between packets: an unchanged frame is not a stop if the
        // previous movement snapshot arrived less than a server frame ago.
        if speed > 5. {
            self.moved_at = now;
        }
        let target = if warning.is_none()
            && now - self.moved_at < lantern_vale::world::TICK as f64
            && self.moved_at > 0.
        {
            1.
        } else {
            (speed / 10.).clamp(0., 1.)
        };
        let rate = if target > self.moving {
            26.
        } else if warning.is_some() || cue.opening > 0.01 || cue.brake > 0.01 {
            15.
        } else {
            5.
        };
        self.moving += (target - self.moving) * (dt * rate).min(1.);
        cue
    }
}
pub struct Stag {
    batches: Vec<Batch>,
    track: Track,
}
impl Stag {
    pub fn new(low: bool) -> Self {
        let map = grain(low);
        let mut batches = Sculpt::create(low).batches;
        for b in &mut batches {
            b.mesh.texture = Some(map.clone());
        }
        Self {
            batches,
            track: Track::default(),
        }
    }
    pub fn draw(
        &mut self,
        at: Point,
        facing: Point,
        warning: Option<Telegraph>,
        hit: u8,
        engaged: bool,
        opening_ticks: u8,
    ) {
        let now = get_time();
        let c = self
            .track
            .sample(now, at, facing, warning, hit, engaged, opening_ticks);
        let m = rig(
            (now % 3600.) as f32,
            self.track.stride,
            self.track.moving,
            c,
            (hit as f32 / 8.).min(1.),
        );
        let root = Mat4::from_rotation_translation(
            Quat::from_rotation_y(self.track.yaw),
            super::pos(at, 0.9),
        );
        let bones = m.map(|bone| root * bone);
        let light = 0.44 * c.flare;
        let contacts: [Vec3; 4] = std::array::from_fn(|k| {
            let p = rest(k)[3];
            m[LEG + 4 * k + 3].transform_point3(p) - p
        });
        for batch in &mut self.batches {
            for (v, b) in batch.mesh.vertices.iter_mut().zip(&batch.bind) {
                if let Some(k) = b.shadow {
                    let offset = contacts[k as usize];
                    v.position = root.transform_point3(b.p + vec3(offset.x, 0., offset.z));
                    v.color[3] = (167. * b.root * (1. - ease(offset.y / 3.7))) as u8;
                    continue;
                }
                let transform = bones[b.bone];
                v.position = transform.transform_point3(b.p);
                let mut norm = transform.transform_vector3(b.n);
                if b.root > 0. {
                    v.position = v.position.lerp(bones[SPINE].transform_point3(b.p), b.root);
                    norm = norm
                        .lerp(bones[SPINE].transform_vector3(b.n), b.root)
                        .normalize_or(b.n);
                }
                if b.glow != 0 {
                    v.color = rgba(mix(
                        b.glow,
                        if b.glow == LIGHT { LIGHT } else { 0xffdfa2 },
                        c.flare,
                    ));
                    let k = if b.glow == LIGHT { 1. } else { light };
                    norm = norm.lerp(vec3(-0.617, 0.473, -0.629), k);
                }
                v.normal = norm.extend(v.normal.w);
            }
            draw_mesh(&batch.mesh)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::AttackKind;
    #[test]
    fn elk_geometry_stays_bounded_in_both_tiers() {
        for low in [true, false] {
            let m = Sculpt::create(low);
            let tris = m
                .batches
                .iter()
                .map(|b| b.mesh.indices.len() / 3)
                .sum::<usize>();
            println!(
                "Storm Antler Low={low}: {tris} triangles, {} batches, {COUNT} transforms",
                m.batches.len()
            );
            assert!(tris <= if low { 3600 } else { 6000 });
            assert!(m.batches.len() <= if low { 3 } else { 5 });
            for b in &m.batches {
                assert_eq!(b.bind.len(), b.mesh.vertices.len());
                assert!(b.mesh.indices.len() <= 3600);
                assert!(b.mesh.indices.iter().all(|&i| (i as usize) < b.bind.len()));
                assert!(b.bind.iter().all(|v| v.n.is_finite() && v.bone < COUNT));
                for j in 0..=48 {
                    let t = j as f32 / 48.;
                    for (walk, c) in [
                        (1., Cue::default()),
                        (0., Cue::wind(true, t)),
                        (0., Cue::wind(false, t)),
                    ] {
                        let bones = rig(t * 6., t, walk, c, 0.);
                        for v in &b.bind {
                            let p = bones[v.bone].transform_point3(v.p);
                            assert!(
                                p.is_finite() && p.length() < 94. && p.y >= -0.01,
                                "bone {} at {t}: {p}",
                                v.bone
                            );
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn elk_steps_hold_ground_and_ring_stomps_on_cue() {
        for k in 0..4 {
            let sole = rest(k)[3];
            let j = LEG + 4 * k + 3;
            for n in 0..=24 {
                let phase = n as f32 * HOLD / 24.;
                let stride = phase - [0., 0.5, 0.24, 0.74][k];
                let foot = rig(1., stride, 1., Cue::default(), 0.)[j].transform_point3(sole);
                assert!((foot.y - sole.y).abs() < 0.001);
                assert!((foot.z - sole.z - (HOLD * 0.5 - phase) * STEP).abs() < 0.001);
            }
            let y = |cue| rig(1., 0., 0., cue, 0.)[j].transform_point3(sole).y;
            if k < 2 {
                assert!(y(Cue::wind(false, 0.78)) > 15.)
            } else {
                assert!((y(Cue::wind(false, 0.78)) - sole.y).abs() < 0.001)
            }
            for final_cue in [Cue::wind(false, 1.), Cue::wind(true, 1.)] {
                assert!((y(final_cue) - sole.y).abs() < 0.001)
            }
        }
    }
    #[test]
    fn charge_faces_authoritative_lane_and_interruption_has_no_lunge() {
        let mut state = Track::default();
        let at = Point::new(1100., 170.);
        let facing = Point::new(-1., 0.);
        for step in 0..14 {
            let w = Telegraph {
                at,
                kind: AttackKind::WildCharge,
                direction: Some(Point::new(0., 1.)),
                ticks: 24 - step,
                initial: 24,
                radius: 146.,
            };
            state.sample(step as f64 * 0.05, at, facing, Some(w), 0, true, 0);
        }
        assert!(state.yaw.sin().abs() < 0.001);
        state.sample(0.7, at, facing, None, 8, true, 0);
        let recoil = state.sample(0.88, at, facing, None, 5, true, 0);
        assert!(recoil.recoil > 0.8 && recoil.thrust == 0.);
        let done = state.sample(1.9, at, facing, None, 0, true, 0);
        assert!(done.recoil == 0. && done.flare == 0.);
    }

    #[test]
    fn trot_and_rush_keep_planted_feet_and_match_swing_velocity() {
        for gallop in [0., 1.] {
            let c = Cue {
                trot: 1.,
                gallop,
                ..Cue::default()
            };
            let hold = HOLD - 0.123 - 0.154 * gallop;
            for k in 0..4 {
                let mut supported = 0;
                let mut highest: f32 = 0.;
                for j in 0..500 {
                    let phase = j as f32 / 500.;
                    let (z, y, _) = hoofpath(k, phase, c);
                    let (dz, dy, _) = hoofpath(k, phase + 0.0001, c);
                    if y < 0.000001 && dy < 0.000001 {
                        assert!(((dz - z) + 0.0001 * c.step()).abs() < 0.00008);
                        supported += 1;
                    }
                    highest = highest.max(y);
                    let sole = rest(k)[3];
                    let step = rig(0.45, phase, 1., c, 0.)[LEG + k * 4 + 3].transform_point3(sole);
                    assert!((step.y - sole.y - y).abs() < 0.001);
                }
                assert!((supported as f32 / 500. - hold).abs() < 0.005 && highest > 5.6);
            }
        }
    }

    #[test]
    fn a_last_tick_opening_cancels_the_surge_and_lowers_the_rack() {
        let mut track = Track::default();
        let at = Point::new(1080., 171.);
        let facing = Point::new(0., 1.);
        let charge = Telegraph {
            at,
            kind: AttackKind::WildCharge,
            direction: Some(facing),
            ticks: 1,
            initial: 20,
            radius: 146.,
        };
        track.sample(0., at, facing, Some(charge), 0, true, 0);
        let mut open = Cue::default();
        for tick in 1..=20 {
            open = track.sample(tick as f64 * 0.05, at, facing, None, 0, true, 31 - tick);
            assert!(open.gallop == 0. && open.brake == 0.);
        }
        let muzzle = vec3(0., 37.9, 30.35);
        let pose = |c| rig(0.38, 0., 0., c, 0.)[HEAD].transform_point3(muzzle).y;
        assert!(open.opening > 0.99 && pose(open) < pose(Cue::default()) - 11.);
        for tick in 21..=42 {
            open = track.sample(
                tick as f64 * 0.05,
                at,
                facing,
                None,
                0,
                true,
                31u8.saturating_sub(tick),
            );
        }
        assert!(open.opening < 0.001);
    }

    #[test]
    fn follow_through_brakes_once_and_a_stomp_does_not_launch_a_rush() {
        let run = Cue::wind(true, 1.);
        let slam = Cue::wind(false, 1.);
        assert!(run.aftermath(true, false, 0.31).brake > 0.96);
        assert_eq!(run.aftermath(true, false, 0.65).brake, 0.);
        assert_eq!(run.aftermath(true, true, 0.31).brake, 0.);
        assert!(slam.aftermath(false, false, 0.056).impact > 0.5);
        assert_eq!(slam.aftermath(false, false, 0.31).brake, 0.);
        for low in [true, false] {
            let m = Sculpt::create(low);
            for batch in &m.batches {
                for tri in batch.mesh.indices.chunks_exact(3) {
                    let surface = batch.mesh.vertices[tri[0] as usize].normal.w;
                    assert!(
                        tri.iter()
                            .all(|&i| batch.mesh.vertices[i as usize].normal.w == surface)
                    );
                }
            }
        }
    }
}
