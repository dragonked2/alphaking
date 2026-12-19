//! Windglass's wind vanes, lamp and Sentinel warnings are world geometry.
//! No fullscreen passes or local attack clocks. All three batches use the
//! existing scene material, including the Low and unlit fallback paths.
use super::{hash, mipmap, pos, shade};
use lantern_vale::{
    expedition::{BEACON, Expedition, SENTINEL},
    world::{AttackKind, Point, Telegraph, View},
};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

const DEEP: Color = Color::new(0.036, 0.09, 0.17, 1.);
const LAGOON: Color = Color::new(0.065, 0.57, 0.79, 1.);
const ICE: Color = Color::new(0.40, 0.94, 0.98, 1.);
const OPAL: Color = Color::new(0.925, 0.995, 1., 1.);
const IRIS: Color = Color::new(0.49, 0.32, 0.89, 1.);
const LILAC: Color = Color::new(0.84, 0.67, 1., 1.);
const BRONZE: Color = Color::new(0.72, 0.50, 0.27, 1.);
const SAFFRON: Color = Color::new(0.99, 0.80, 0.38, 1.);
const WEATHERED: Color = Color::new(0.26, 0.45, 0.44, 1.);
const INLAY: f32 = -21.;
const SILK: f32 = -31.;
const BRASS: f32 = -27.;

fn fade(ink: Color, a: f32) -> Color {
    Color::new(ink.r, ink.g, ink.b, a.clamp(0., 1.))
}
fn axis(a: f32) -> Vec3 {
    vec3(a.sin(), 0., a.cos())
}

struct Sheet(Mesh);
impl Sheet {
    fn new() -> Self {
        Self(Mesh {
            vertices: Vec::new(),
            indices: Vec::new(),
            texture: None,
        })
    }
    fn clear(&mut self) {
        self.0.vertices.clear();
        self.0.indices.clear();
    }
    fn submit(&self) {
        if !self.0.indices.is_empty() {
            draw_mesh(&self.0);
        }
    }
    fn node(&mut self, position: Vec3, color: Color, normal: Vec4, uv: Vec2) -> u16 {
        let id = self.0.vertices.len() as u16;
        self.0.vertices.push(Vertex {
            position,
            color: color.into(),
            normal,
            uv,
        });
        id
    }
    fn link(&mut self, a: u16, b: u16, c: u16, d: u16) {
        self.0.indices.extend([a, b, c, a, c, d]);
    }
    fn face(&mut self, points: [Vec3; 4], colors: [Color; 4], tag: f32) {
        let normal = (points[1] - points[0])
            .cross(points[3] - points[0])
            .normalize_or(Vec3::Y)
            .extend(tag);
        let i = self.0.vertices.len() as u16;
        for (p, c) in points.into_iter().zip(colors) {
            self.node(p, c, normal, Vec2::ZERO);
        }
        self.link(i, i + 1, i + 2, i + 3);
    }
    fn ink(&mut self, points: [Vec3; 4], colors: [Color; 4]) {
        self.face(points, colors, INLAY);
    }
}

pub struct Windglass {
    cloth: Sheet,
    setting: Sheet,
    seal: Sheet,
}
impl Windglass {
    pub fn new() -> Self {
        Self {
            cloth: Sheet::new(),
            setting: Sheet::new(),
            seal: Sheet::new(),
        }
    }
    pub fn draw(&mut self, view: Option<&View>, tracker: Point, eye: Vec3, low: bool, quiet: bool) {
        if tracker.distance(SENTINEL) > 540. {
            return;
        }
        let time = if quiet { 1.75 } else { get_time() as f32 };
        if self.cloth.0.texture.is_none() {
            let tx = Texture2D::from_image(&weave());
            mipmap(&tx, false);
            self.cloth.0.texture = Some(tx);
        }
        self.cloth.clear();
        self.setting.clear();
        for (i, (p, w, h)) in VANES.into_iter().enumerate() {
            self.cloth.vane(p, w, h, i, low, time);
        }
        self.cloth.submit();
        let stage = view
            .and_then(|v| v.heroes.iter().find(|h| h.id == v.own))
            .map_or(Expedition::Dormant, |h| h.expedition);
        self.setting.beacon(stage, eye, low, time);
        if !quiet {
            self.setting.leaves(time, low);
        }
        self.setting.submit();
    }
    /// False keeps the shared warnings (including the wild stag's lane).
    pub fn warning(&mut self, mark: Telegraph, low: bool, quiet: bool) -> bool {
        if !self.seal.inscribe(mark, low, quiet) {
            return false;
        }
        self.seal.submit();
        true
    }
}
// Cross-bars on the north gallery and on the armillary's flanking towers.
const VANES: [(Vec3, f32, f32); 4] = [
    (vec3(1398.5, 68., 929.), 18.8, 27.8),
    (vec3(1621.5, 68., 929.), 18.8, 27.8),
    (vec3(1403., 113., 1180.), 26.8, 44.8),
    (vec3(1617., 113., 1180.), 26.8, 44.8),
];

// An old indigo twill with a split sun, two opposed sail-feathers and a
// measured meridian. Baked once on first approach, not sampled from time.
fn weave() -> Image {
    let mut tex = Image::gen_image_color(128, 256, WHITE);
    for y in 0..256 {
        for x in 0..128 {
            let u = (x as f32 + 0.5) / 128.;
            let v = (y as f32 + 0.5) / 256.;
            let dx = (u - 0.5).abs();
            let dy = (v - 0.41) * 1.57;
            let radius = dx.hypot(dy);
            let angle = dy.atan2(dx);
            let ground = Color::new(0.087, 0.235, 0.306, 1.);
            let band = Color::new(0.123, 0.362, 0.421, 1.);
            let gilt = Color::new(0.896, 0.68, 0.318, 1.);
            let silk = Color::new(0.946, 0.869, 0.668, 1.);
            let phase = (v * 27.0).fract() - 0.5;
            let seam = (0.418..0.454).contains(&dx);
            let turn = dx + (v - 0.73).abs() * 1.31;
            let tooth = (angle * 8.).cos().max(0.);
            let crest = radius < 0.185
                || (radius - 0.221).abs() < 0.012
                || (radius > 0.232 && radius < 0.243 + 0.105 * tooth.powi(4));
            let feather = (dy + 0.43 - dx * dx * 1.50).abs() < 0.025 + dx * 0.018 && dx < 0.372;
            let spine = dx < 0.009 && v > 0.06 && v < 0.91;
            let mut ink = if dx > 0.476 {
                DEEP
            } else if seam || (0.366..0.375).contains(&dx) {
                if seam && phase.abs() < 0.13 {
                    silk
                } else {
                    gilt
                }
            } else if dx > 0.36 {
                band
            } else if radius < 0.134 && ((u - 0.483) * 1.18).hypot(dy + 0.043) < 0.106 {
                band
            } else if crest || feather || spine || (0.213..0.239).contains(&turn) {
                if radius < 0.189 || feather {
                    silk
                } else {
                    gilt
                }
            } else if (dy - 0.43 + dx * dx * 1.50).abs() < 0.054 || v > 0.86 {
                band
            } else {
                ground
            };
            if v < 0.018 || (0.043..0.061).contains(&v) || (0.905..0.928).contains(&v) {
                ink = gilt;
            }
            // A heavier selvage, faint crossing weft and irregular sun wear.
            let grain = hash(y * 132 + x);
            let mottled = hash((y / 11) * 23 + x / 8);
            let twill = if (x + y * 2) % 5 == 0 { 0.84 } else { 1. };
            let worn = if grain < 0.12 * v { 0.71 } else { 1. };
            let tint = (0.83 + 0.15 * mottled + 0.24 * grain) * twill * worn;
            tex.set_pixel(x, y, shade(ink, tint));
        }
    }
    tex
}
impl Sheet {
    fn vane(&mut self, anchor: Vec3, w: f32, h: f32, i: usize, low: bool, t: f32) {
        let seed = i as f32 * 1.914;
        let gust = 0.5 + 0.5 * (1.48 * t + seed).sin();
        let drape = |x: f32, v: f32| {
            let u = x * 2. - 1.;
            let loose = v * v;
            let phase = seed + 1.96 * t - v * 6.4;
            let fold = (u * 5.2 + phase * 0.47).sin() * (0.072 + 0.042 * gust) * v;
            let cut = (1. - u.abs()).powi(4) * 0.20 + 0.13 * u.abs().powi(4);
            let pull = loose * (0.08 * gust + cut + 0.016 * (u * 14. + seed).sin().abs());
            let drift = loose * (0.13 + 0.15 * gust + 0.082 * phase.sin());
            let z = loose * (0.12 * phase.sin() - 0.15) + fold;
            anchor
                + vec3(
                    w * (u * 0.5 * (1. - 0.11 * v) + drift),
                    -h * (v - pull),
                    z * h,
                )
        };
        let (cols, rows) = if low { (6u16, 7u16) } else { (10, 14) };
        let start = self.0.vertices.len() as u16;
        for y in 0..=rows {
            for x in 0..=cols {
                let u = x as f32 / cols as f32;
                let v = y as f32 / rows as f32;
                let du = drape(u + 0.02, v) - drape(u - 0.02, v);
                let dv = drape(u, v + 0.02) - drape(u, v - 0.02);
                let n = du.cross(dv).normalize_or(Vec3::NEG_Z);
                let touch = 0.95 + 0.04 * (v * 12. + u * 3.6).cos() - 0.21 * (1. - v).powi(12);
                self.node(drape(u, v), shade(WHITE, touch), n.extend(SILK), vec2(u, v));
                if x < cols && y < rows {
                    let a = start + y * (cols + 1) + x;
                    self.link(a, a + 1, a + cols + 2, a + cols + 1);
                }
            }
        }
    }
    fn leaves(&mut self, t: f32, low: bool) {
        // Two broken streams curl along the arcades. The centre remains
        // unoccupied for the actor and all combat warning silhouettes.
        let count = if low { 10 } else { 26 };
        for i in 0..count {
            let sign = if i % 2 == 0 { 1. } else { -1. };
            let seed = hash(i * 971 + 251);
            let path = (seed + t * (0.051 + 0.014 * hash(i * 35 + 17))).fract();
            let a = 5.6 * seed + TAU * path;
            let p = pos(SENTINEL, 0.)
                + vec3(
                    sign * (75. + 18. * (a * 2.).sin() + seed * 15.),
                    3.4 + (1. - path).powi(2) * 49. + 3. * (a * 3.).cos(),
                    -100. + 291. * path,
                );
            let spin = a * 4. + t * (0.5 + seed);
            let f = (axis(spin) + Vec3::Y * 0.56 * (a * 2.1).sin()) * (0.9 + seed * 1.55);
            let b =
                (Vec3::Y * (spin * 1.5).sin() + axis(spin + PI / 2.) * (spin * 1.5).cos()) * 0.74;
            let amount = (path * PI).sin().min(0.39) * 2.32;
            let c = if i % 3 == 0 { WEATHERED } else { BRONZE };
            let ink = fade(c, amount);
            let rim = fade(SAFFRON, amount);
            let ridge = p + Vec3::Y * 0.28;
            self.ink([p - b, p - f, ridge, p + f], [ink, ink, rim, rim]);
            self.ink([p + b, p - f, ridge, p + f], [ink, ink, rim, rim]);
        }
    }
}
impl Sheet {
    fn beacon(&mut self, stage: Expedition, eye: Vec3, low: bool, time: f32) {
        // A flush bronze iris on the existing stone. It remains walkable
        // and below every tell. Only the local expedition may kindle it.
        let origin = pos(BEACON, 1.01);
        let lit = matches!(stage, Expedition::Claim | Expedition::Complete);
        let ready = stage == Expedition::Attune;
        let phase = if lit || ready {
            0.5 + 0.5 * (time * 2.4).sin()
        } else {
            0.
        };
        let n = if low { 16 } else { 32 };
        let hub = if lit {
            ICE
        } else if ready {
            SAFFRON
        } else {
            WEATHERED
        };
        for j in 0..n {
            let a = j as f32 * TAU / n as f32;
            let b = (j + 1) as f32 * TAU / n as f32;
            let p = |u: f32, d: f32, h: f32| origin + axis(u) * d + Vec3::Y * h;
            let surface = shade(BRONZE, 0.81 + 0.32 * hash(318 + j));
            for (r0, r1, y0, y1, c) in [
                (0.03, 5.28, 0.05, 0.21, DEEP),
                (5.28, 6.61, 0.21, 0.29, surface),
                (6.61, 7.36, 0.29, 0.02, WEATHERED),
            ] {
                self.face(
                    [p(a, r0, y0), p(a, r1, y1), p(b, r1, y1), p(b, r0, y0)],
                    [c; 4],
                    BRASS,
                );
            }
            let radiance = if lit {
                0.80
            } else if ready {
                0.38 + 0.34 * phase
            } else {
                0.14
            };
            self.ink(
                [
                    p(a, 3.9, 0.23),
                    p(b, 3.9, 0.23),
                    p(b, 5., 0.23),
                    p(a, 5., 0.23),
                ],
                [fade(hub, radiance); 4],
            );
        }
        for j in 0..8 {
            let a = j as f32 * TAU / 8.;
            let q = |u: f32, r: f32| origin + axis(a + u) * r + Vec3::Y * 0.12;
            self.face(
                [q(0., 7.1), q(-0.13, 9.6), q(0., 13.6), q(0.13, 9.6)],
                [BRONZE, WEATHERED, BRONZE, BRONZE],
                BRASS,
            );
            self.ink(
                [q(0., 7.6), q(0.09, 9.6), q(0., 11.4), q(-0.09, 9.6)].map(|p| p + Vec3::Y * 0.04),
                [hub; 4],
            );
        }
        if !lit && !ready {
            return;
        }
        let toward = (eye - origin).normalize_or(Vec3::Z);
        let side = Vec3::Y.cross(toward).normalize_or(Vec3::X);
        let up = toward.cross(side);
        let base = origin + Vec3::Y * 0.31;
        // From a small amber wick to a tall, twin-edged blue fire. Six
        // connected strips per tongue keep the inside bright at any angle.
        let glow = if lit { LAGOON } else { SAFFRON };
        let height = if lit {
            20. + phase * 1.25
        } else {
            5.6 + 1.1 * phase
        };
        let width = if lit { 4.4 } else { 2.2 };
        let layers = if low { 3 } else { 5 };
        for i in 0..layers {
            let phase = i as f32 * 2.4;
            let bias = if i == 0 { 0. } else { phase.sin() };
            let h = height * (1. - 0.38 * bias.abs());
            let w = width * (1. - 0.42 * bias.abs());
            let point = |v: f32, x: f32| {
                let gust = (time * 3.6 + phase - v * 6.5).sin() * v * 0.43;
                let neck =
                    (0.62 * (PI * v).sin().max(0.).sqrt() + 0.42 * (1. - v)) * (1. - 0.41 * v);
                base + toward * (0.055 * i as f32)
                    + Vec3::Y * (v * h)
                    + side * (w * (x * neck + bias * (0.44 + 0.74 * v) + gust + 0.86 * v * v))
            };
            for j in 0..6 {
                let u = j as f32 / 6.;
                let v = (j + 1) as f32 / 6.;
                let core = if i == 0 { OPAL } else { hub };
                let c = fade(core, (1. - u) * (1. - 0.21 * bias.abs()));
                let d = fade(core, (1. - v) * (1. - 0.21 * bias.abs()));
                for side in [-1., 1.] {
                    self.ink(
                        [point(u, 0.), point(v, 0.), point(v, side), point(u, side)],
                        [c, d, fade(glow, 0.015), fade(glow, 0.05)],
                    );
                }
            }
        }
        let c = base + Vec3::Y * height * 0.32 + toward * 0.42;
        let radial = |a: f32| c + (side * a.cos() + up * a.sin()) * (width * 2.83);
        // Bounded local falloff, no additive render target or screen veil.
        for j in 0..n {
            let a = j as f32 * TAU / n as f32;
            let b = (j + 1) as f32 * TAU / n as f32;
            self.ink(
                [c, radial(a), radial(b), c],
                [
                    fade(hub, 0.22),
                    fade(glow, 0.),
                    fade(glow, 0.),
                    fade(hub, 0.22),
                ],
            );
        }
    }
}
impl Sheet {
    fn inscribe(&mut self, mark: Telegraph, low: bool, quiet: bool) -> bool {
        self.clear();
        if !matches!(
            mark.kind,
            AttackKind::WindglassGust | AttackKind::GlassPulse
        ) {
            return false;
        }
        if mark.ticks == 0 {
            return true;
        }
        let progress = (1. - mark.ticks as f32 / mark.initial.max(1) as f32).clamp(0., 1.);
        let origin = pos(mark.at, 1.54);
        if let Some((dir, half)) = mark.wind_lane() {
            let along = vec3(dir.x, 0., dir.z);
            // Marks sent by the simulation are unit vectors. Project in
            // the same basis as contains(), even after round-trip packing.
            let basis = along / along.length_squared().max(f32::EPSILON);
            self.lane(origin, basis, vec2(mark.radius, half), progress, low, quiet);
        } else {
            // Same radius fallback as Telegraph::contains for no direction.
            self.pulse(origin, mark.radius, progress, low, quiet);
        }
        true
    }

    fn lane(&mut self, origin: Vec3, along: Vec3, size: Vec2, t: f32, low: bool, quiet: bool) {
        let (length, half) = (size.x, size.y);
        let across = vec3(-along.z, 0., along.x);
        let p = |d: f32, x: f32, y: f32| origin + along * d + across * x + Vec3::Y * y;
        let rush = t * t * t;
        let field = fade(LAGOON, 0.24 + 0.21 * t);
        // The square corners and long rails sit inside the exact 0..length
        // by ±half rectangle. No animated strip can narrow the danger area.
        let plate = |d: f32, h: f32| {
            [
                p(d, -h, 0.),
                p(length - d, -h, 0.),
                p(length - d, h, 0.),
                p(d, h, 0.),
            ]
        };
        let mut prev = plate(0., half);
        for (width, outer, inner) in [
            (0.86, DEEP, fade(DEEP, 0.88)),
            (1.75, OPAL, ICE),
            (3.25, ICE, fade(LAGOON, 0.97)),
            (4.06, fade(DEEP, 0.77), fade(DEEP, 0.52)),
            (6.94, fade(ICE, 0.48 + 0.37 * rush), field),
        ] {
            let next = plate(width, half - width);
            for i in 0..4 {
                let j = (i + 1) % 4;
                self.ink(
                    [prev[i], prev[j], next[j], next[i]],
                    [outer, outer, inner, inner],
                );
            }
            prev = next;
        }
        self.ink(prev, [field; 4]);
        // Twin wakes echo the silk vanes. Advect small caustics *inside*
        // existing boundaries and leave the full field and rim visible.
        for side in [-1., 1.] {
            let n = if low { 18 } else { 40 };
            let wave = |u: f32, w: f32| {
                let phase = if quiet { 0. } else { t * 3.4 };
                let bend = (u * 10.2 - phase).sin() * 2.55 + (u * 19.6 + phase).sin() * 1.48;
                let width = (u * PI).sin() * w;
                p(
                    5.5 + (length - 11.) * u,
                    side * (half * 0.44 + bend + width),
                    0.19,
                )
            };
            for j in 0..n {
                let u = j as f32 / n as f32;
                let v = (j + 1) as f32 / n as f32;
                let flare = if quiet {
                    0.
                } else {
                    (u * 18. - t * 12.).cos().max(0.).powi(5)
                };
                let a = fade(ICE, 0.43 + 0.43 * flare);
                let b = fade(ICE, 0.015);
                self.ink(
                    [wave(u, 0.), wave(v, 0.), wave(v, -3.6), wave(u, -3.6)],
                    [a, a, b, b],
                );
                self.ink(
                    [wave(u, 0.), wave(v, 0.), wave(v, 0.51), wave(u, 0.51)],
                    [fade(OPAL, 0.55 + 0.4 * flare); 4],
                );
            }
            // Side-facing vane pairs: the escape is across, never along.
            for i in 0..6 {
                let d = length * (0.075 + 0.17 * i as f32);
                let e = |delta: f32, indent: f32| p(d + delta, (half - indent) * side, 0.34);
                let lit = if quiet {
                    0.72
                } else {
                    0.33 + 0.61 * (t * 7.2 - i as f32).clamp(0., 1.)
                };
                let tip = e(0., 2.6);
                let neck = e(0., 5.2);
                for dir in [-1., 1.] {
                    self.ink(
                        [tip, e(5.7 * dir, 8.8), e(2.7 * dir, 7.9), neck],
                        [OPAL, fade(ICE, 0.15), fade(ICE, lit), fade(OPAL, lit)],
                    );
                }
                if !low {
                    for dir in [-1., 1.] {
                        self.ink(
                            [
                                e(5.9 * dir, 1.5),
                                e(7.8 * dir, 3.),
                                e(6.5 * dir, 3.),
                                e(4.4 * dir, 1.5),
                            ],
                            [fade(DEEP, 0.85); 4],
                        );
                    }
                }
            }
        }
    }

    fn pulse(&mut self, origin: Vec3, r: f32, t: f32, low: bool, quiet: bool) {
        let n: u16 = if low { 40 } else { 64 };
        let normal = Vec3::Y.extend(INLAY);
        let center = self.node(origin, fade(IRIS, 0.22 + 0.18 * t), normal, Vec2::ZERO);
        let edge = fade(IRIS, 0.31 + 0.23 * t);
        // A single closed enamel lip, not a shrinking safe zone. Alternate
        // eight-and-four facets echo the dial and its longer cardinal teeth.
        for i in 0..n {
            let angle = i as f32 * TAU / n as f32;
            let ray = axis(angle);
            let glint = if quiet {
                0.
            } else {
                (angle * 4. - t * 5.7).cos().max(0.).powi(8)
            };
            let enamel = fade(LILAC, 0.53 + 0.26 * t + 0.21 * glint);
            let j = 1 + i * 8;
            let k = 1 + ((i + 1) % n) * 8;
            for (distance, ink) in [
                (14., edge),
                (7.3, fade(LILAC, 0.43 + 0.30 * t)),
                (5.55, fade(DEEP, 0.75)),
                (4.1, enamel),
                (2.36, IRIS),
                (1.47, OPAL),
                (0.72, LILAC),
                (0., DEEP),
            ] {
                self.node(origin + ray * (r - distance), ink, normal, Vec2::ZERO);
            }
            self.0.indices.extend([center, j, k]);
            for a in 0..7 {
                self.link(j + a, j + a + 1, k + a + 1, k + a);
            }
        }
        for i in 0..16 {
            let angle = i as f32 * TAU / 16.;
            let radial = axis(angle);
            let side = vec3(radial.z, 0., -radial.x);
            let inset = if i % 4 == 0 {
                21.
            } else if i % 2 == 0 {
                15.0
            } else {
                10.4
            };
            let q = |d: f32, x: f32| origin + radial * (r - d) + side * x + Vec3::Y * 0.29;
            let shine = fade(OPAL, 0.61 + 0.37 * t);
            let foot = fade(LILAC, 0.11 + 0.18 * t);
            for s in [-1., 1.] {
                self.ink(
                    [q(1.6, 0.), q(7.2, 3.1 * s), q(inset, 0.), q(6.8, 0.)],
                    [OPAL, fade(LILAC, 0.69), foot, shine],
                );
            }
            if !low && i % 2 == 0 {
                let power = if quiet { 0.62 } else { 0.34 + 0.59 * t };
                for side in [-1., 1.] {
                    let point = |u: f32, w: f32| {
                        let v = angle + side * PI * 0.125 * u;
                        let d = r - 14. - (1. - u).powi(2) * 22. - w;
                        origin + axis(v) * d + Vec3::Y * 0.18
                    };
                    for j in 0..5 {
                        let a = j as f32 / 5.;
                        let b = (j + 1) as f32 / 5.;
                        self.ink(
                            [point(a, 0.), point(b, 0.), point(b, 2.1), point(a, 2.1)],
                            [
                                fade(LILAC, power * b),
                                fade(OPAL, power * b),
                                fade(IRIS, 0.04),
                                fade(IRIS, 0.04),
                            ],
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounded(sheet: &Sheet) {
        let m = &sheet.0;
        assert!(!m.indices.is_empty() && m.indices.len() <= 3600);
        assert!(m.indices.iter().all(|i| usize::from(*i) < m.vertices.len()));
        assert!(
            m.vertices
                .iter()
                .all(|v| v.position.is_finite() && v.normal.is_finite() && v.uv.is_finite())
        );
    }

    #[test]
    fn the_full_sentinel_perimeter_is_present_from_first_tick_to_last() {
        let mut s = Sheet::new();
        let mut mark = Telegraph {
            at: SENTINEL,
            kind: AttackKind::WindglassGust,
            ticks: 23,
            initial: 23,
            direction: Some(Point::new(0.6, -0.8)),
            radius: 163.,
        };
        for low in [true, false] {
            for quiet in [true, false] {
                for ticks in [23, 8, 1] {
                    mark.kind = AttackKind::WindglassGust;
                    mark.ticks = ticks;
                    mark.radius = 163.;
                    assert!(s.inscribe(mark, low, quiet));
                    bounded(&s);
                    let (dir, half) = mark.wind_lane().unwrap();
                    let along = vec3(dir.x, 0., dir.z);
                    let across = vec3(-dir.z, 0., dir.x);
                    let rel = |p: Vec3| p - pos(mark.at, 1.54);
                    for d in [0., mark.radius] {
                        for x in [-half, half] {
                            let corner = along * d + across * x;
                            assert!(
                                s.0.vertices.iter().any(|v| v.color[3] > 190
                                    && rel(v.position).distance(corner) < 0.001)
                            );
                        }
                    }
                    assert!(
                        s.0.vertices
                            .iter()
                            .all(|v| mark.contains(Point::new(v.position.x, v.position.z)))
                    );
                    mark.kind = AttackKind::GlassPulse;
                    mark.radius = 64.;
                    assert!(s.inscribe(mark, low, quiet));
                    bounded(&s);
                    let mut rim = 0;
                    for v in &s.0.vertices {
                        let delta =
                            Point::new(v.position.x, v.position.z).distance(mark.at) - mark.radius;
                        assert!(delta < 0.001);
                        if delta.abs() < 0.001 && v.color[3] > 190 {
                            rim += 1
                        }
                    }
                    assert!(rim >= 40);
                }
            }
        }
        mark.ticks = 0;
        assert!(s.inscribe(mark, false, false) && s.0.indices.is_empty());
        mark.kind = AttackKind::WildCharge;
        assert!(!s.inscribe(mark, false, false));
    }

    #[test]
    fn tapestry_pins_stay_on_their_bars_and_the_lamp_follows_progress() {
        let mut s = Sheet::new();
        for low in [true, false] {
            for t in [0., 1.5, 60.91] {
                s.clear();
                for (i, (p, w, h)) in VANES.into_iter().enumerate() {
                    let first = s.0.vertices.len();
                    s.vane(p, w, h, i, low, t);
                    for v in &s.0.vertices[first..] {
                        assert!(v.position.y <= p.y && v.position.y >= p.y - h);
                        if v.uv.y == 0. {
                            assert!((v.position.z - p.z).abs() < 0.001);
                        }
                    }
                }
                bounded(&s);
                for stage in [
                    Expedition::Dormant,
                    Expedition::Hunt,
                    Expedition::Attune,
                    Expedition::Claim,
                    Expedition::Complete,
                ] {
                    s.clear();
                    s.beacon(stage, pos(SENTINEL, 43.), low, t);
                    bounded(&s);
                    let height = s.0.vertices.iter().fold(0.0f32, |h, v| h.max(v.position.y));
                    match stage {
                        Expedition::Dormant | Expedition::Hunt => assert!(height < 1.5),
                        Expedition::Attune => assert!((5.0..12.).contains(&height)),
                        _ => assert!(height > 20.),
                    }
                    s.leaves(t, low);
                    bounded(&s);
                }
            }
        }
    }
}
