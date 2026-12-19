//! Four deliberately open, matched waygate thresholds. Only the two pier
//! envelopes are solid; foot traffic and sightlines continue through the bay.
use super::{Builder, hash, shade};
use lantern_vale::waygate::GATES;
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

struct Style {
    stone: Color,
    flags: Color,
    rail: Color,
    roof: Color,
    plate: Color,
    script: Color,
    name: &'static str,
}
const fn rgb(r: f32, g: f32, b: f32) -> Color {
    Color::new(r, g, b, 1.)
}

const STYLES: [Style; 4] = [
    // The timber collar and grey tiles continue the Jade Pass market vocabulary.
    Style {
        stone: rgb(0.75, 0.72, 0.60),
        flags: rgb(0.71, 0.70, 0.60),
        rail: rgb(0.65, 0.43, 0.31),
        roof: rgb(0.37, 0.49, 0.49),
        plate: rgb(0.16, 0.22, 0.18),
        script: rgb(0.78, 0.73, 0.54),
        name: "MOONWATER",
    },
    // Salt-worn limestone, blue-grey roof, oxidised brass.
    Style {
        stone: rgb(0.78, 0.79, 0.73),
        flags: rgb(0.78, 0.78, 0.71),
        rail: rgb(0.58, 0.45, 0.34),
        roof: rgb(0.34, 0.43, 0.48),
        plate: rgb(0.16, 0.22, 0.27),
        script: rgb(0.78, 0.78, 0.68),
        name: "JADE PASS",
    },
    // Sandstone radial arch, capped in slate.
    Style {
        stone: rgb(0.79, 0.72, 0.59),
        flags: rgb(0.67, 0.66, 0.58),
        rail: rgb(0.53, 0.40, 0.25),
        roof: rgb(0.37, 0.40, 0.39),
        plate: rgb(0.23, 0.23, 0.21),
        script: rgb(0.78, 0.68, 0.46),
        name: "LANTERN VAULT",
    },
    // Reused stone lintel, blackened iron and a weathered tea-green inlay.
    Style {
        stone: rgb(0.66, 0.69, 0.62),
        flags: rgb(0.57, 0.63, 0.55),
        rail: rgb(0.30, 0.36, 0.33),
        roof: rgb(0.50, 0.54, 0.48),
        plate: rgb(0.18, 0.21, 0.20),
        script: rgb(0.73, 0.74, 0.59),
        name: "WINDGLASS",
    },
];

pub(super) fn clearing(x: f32, z: f32) -> bool {
    ((335. ..516.).contains(&x) && (367. ..451.).contains(&z))
        || GATES.iter().any(|g| {
            (g.at.x - x).abs() < 44. && (g.at.z - z).abs() < 46.
                || (g.arrival.x - x).abs() < 22. && (g.arrival.z - z).abs() < 22.
        })
}

struct Frame {
    center: Vec3,
    across: Vec3,
    normal: Vec3,
}
impl Frame {
    fn gate(i: usize) -> Self {
        let p = GATES[i].at;
        let across = if GATES[i].arrival.x != p.x {
            Vec3::Z
        } else {
            Vec3::X
        };
        Self {
            center: vec3(p.x, 0., p.z),
            across,
            normal: across.cross(Vec3::Y),
        }
    }
    fn p(&self, x: f32, y: f32, z: f32) -> Vec3 {
        self.center + self.across * x + Vec3::Y * y + self.normal * z
    }
    fn block(&self, b: &mut Builder, local: Vec3, size: Vec3, c: Color) {
        b.block(
            self.p(local.x, local.y, local.z),
            if self.across == Vec3::Z {
                vec3(size.z, size.y, size.x)
            } else {
                size
            },
            c,
        );
    }
    fn face(&self, b: &mut Builder, pts: &[(f32, f32, f32)], c: Color) {
        // Most call sites emit a quad or triangle. Stack storage keeps the
        // geometry build path allocation-free until the batched mesh grows.
        debug_assert!(pts.len() <= 8);
        let mut out = [Vec3::ZERO; 8];
        for (i, &(x, y, z)) in pts.iter().enumerate() {
            out[i] = self.p(x, y, z);
        }
        b.poly(&out[..pts.len()], c);
    }
    fn floor(&self, b: &mut Builder, pts: &[Vec2], y: f32, c: Color) {
        let mut out = [Vec3::ZERO; 8];
        for (i, p) in pts.iter().enumerate() {
            out[i] = self.p(p.x, y, p.y);
        }
        b.poly(&out[..pts.len()], c);
    }
}

struct Site<'a> {
    pose: Frame,
    style: &'static Style,
    floor: &'a mut Builder,
    stone: &'a mut Builder,
    wood: &'a mut Builder,
    tile: &'a mut Builder,
    detail: &'a mut Builder,
    low: bool,
    index: usize,
}

impl Site<'_> {
    fn apron(&mut self) {
        let pose = &self.pose;
        let g = GATES[self.index];
        let arrive = vec3(g.arrival.x - g.at.x, 0., g.arrival.z - g.at.z);
        let local = arrive.dot(pose.normal);
        // A thin irregularly cut threshold on the existing road, not a
        // platform the capsule can clip through. The approach fades into
        // individual flush stepping stones where it meets the track.
        let y = 1.02;
        let edge = 30.2;
        let length = 16.5;
        let silhouette = [
            vec2(-edge + 3.5, -length),
            vec2(-edge, -length + 3.),
            vec2(-edge, length - 3.),
            vec2(-edge + 3.5, length),
            vec2(edge - 3.5, length),
            vec2(edge, length - 3.),
            vec2(edge, -length + 3.),
            vec2(edge - 3.5, -length),
        ];
        pose.floor(self.floor, &silhouette, y, shade(self.style.flags, 0.70));
        for r in 0..3 {
            let z0 = -15.5 + 10.5 * r as f32;
            let z1 = z0 + 10.1;
            let cuts: [f32; 6] = if r % 2 == 0 {
                [-28.8, -20.4, -7.1, 7.1, 20.4, 28.8]
            } else {
                [-28.8, -15.0, -4.5, 4.5, 15.0, 28.8]
            };
            for (j, slab) in cuts.windows(2).enumerate() {
                let a = slab[0] + 0.22;
                let b = slab[1] - 0.22;
                let seed = (self.index * 197 + r * 29 + j * 5) as u32;
                let ch = 0.8 + hash(seed + 4) * 0.4;
                pose.floor(
                    self.floor,
                    &[
                        vec2(a + ch, z0),
                        vec2(a, z0 + ch),
                        vec2(a, z1 - ch),
                        vec2(a + ch, z1),
                        vec2(b - ch, z1),
                        vec2(b, z1 - ch),
                        vec2(b, z0 + ch),
                        vec2(b - ch, z0),
                    ],
                    y + 0.14 + hash(seed) * 0.06,
                    shade(self.style.flags, 0.91 + hash(seed + 2) * 0.19),
                );
            }
        }
        for (step, (center, w, depth)) in [(17.5, 14.0, 2.2), (22.5, 12.5, 2.8), (28.2, 11.0, 2.0)]
            .into_iter()
            .enumerate()
        {
            let z = center * local.signum();
            let cut = if step % 2 == 0 { -2.0 } else { 2.0 };
            for (a, b) in [(-w, cut - 0.24), (cut + 0.24, w)] {
                pose.floor(
                    self.floor,
                    &[
                        vec2(a + 0.8, z - depth),
                        vec2(a, z + depth - 0.4),
                        vec2(b - 0.5, z + depth),
                        vec2(b, z - depth + 0.5),
                    ],
                    y + 0.04,
                    shade(self.style.flags, 0.95 - step as f32 * 0.075),
                );
            }
        }
        // A physical inlay, not a glowing circle or an interaction hitbox.
        let z = -1.1;
        for (normal, lateral) in [(5.5, 0.), (0., 5.5), (-5.5, 0.), (0., -5.5)] {
            let p = vec2(lateral, normal);
            let side = vec2(-p.y, p.x);
            pose.floor(
                self.detail,
                &[
                    p + vec2(0., z),
                    p * 0.41 - side * 0.115 + vec2(0., z),
                    p * 0.37 + vec2(0., z),
                    p * 0.41 + side * 0.115 + vec2(0., z),
                ],
                1.26,
                self.style.rail,
            );
        }
    }

    fn plinths(&mut self) {
        let p = &self.pose;
        let s = self.style;
        for side in [-1., 1.] {
            let x = side * 22.;
            for (y, h, w, d, tint) in [
                (1.55, 3.1, 13.6, 13.5, 0.75),
                (4.5, 2.8, 12.2, 12.3, 1.06),
                (7.9, 3.9, 10.8, 10.4, 0.91),
            ] {
                p.block(
                    self.stone,
                    vec3(x, y, 0.),
                    vec3(w, h, d),
                    shade(s.stone, tint),
                );
            }
        }
    }

    fn piers(&mut self, top: f32, timber: bool) {
        let p = &self.pose;
        let s = self.style;
        for (j, side) in [-1., 1.].into_iter().enumerate() {
            let x = side * 22.;
            if timber {
                p.block(
                    self.wood,
                    vec3(x, (top + 9.) * 0.5, 0.),
                    vec3(8.8, top - 9., 9.4),
                    s.rail,
                );
                for (y, h, w) in [(12., 2., 10.6), (top - 2.1, 2.4, 11.7)] {
                    p.block(
                        self.detail,
                        vec3(x, y, 0.),
                        vec3(w, h, w),
                        shade(s.plate, 1.18),
                    );
                }
                if !self.low {
                    for face in [-1., 1.] {
                        p.block(
                            self.wood,
                            vec3(x - 2.9, (top + 9.) * 0.5, face * 4.71),
                            vec3(0.65, top - 11., 0.25),
                            shade(s.rail, 1.22),
                        );
                    }
                }
            } else {
                let rows = if self.index == 3 { 4 } else { 5 };
                for row in 0..rows {
                    let lo = 9.6 + (top - 9.6) * row as f32 / rows as f32;
                    let hi = 9.6 + (top - 9.6) * (row + 1) as f32 / rows as f32;
                    let w = 10.7 - row as f32 * 0.28;
                    let seed = (self.index * 41 + j * 17 + row * 13) as u32;
                    let z = (hash(seed + 9) - 0.5) * 0.67;
                    p.block(
                        self.stone,
                        vec3(x, (lo + hi) * 0.5, z),
                        vec3(w, hi - lo - 0.26, w - 0.3),
                        shade(s.stone, 0.87 + hash(seed) * 0.19),
                    );
                }
            }
            // Recessed plaque/bronze lower socket. Its 11.8 span remains
            // within the 14.4-unit footing rather than changing the collision.
            for side in [-1., 1.] {
                p.block(
                    self.detail,
                    vec3(x, 29., side * 5.5),
                    vec3(5.2, 13.8, 0.95),
                    shade(s.plate, 1.13),
                );
                for yy in [25., 33.] {
                    p.block(
                        self.detail,
                        vec3(x, yy, side * 6.04),
                        vec3(0.8, 0.85, 0.36),
                        s.script,
                    );
                }
            }
        }
    }

    fn canopy(&mut self, y: f32, width: f32, rise: f32, depth: f32) {
        let p = &self.pose;
        let c = self.style.roof;
        let n = if self.low { 7 } else { 16 };
        // A bent two-sided tile skin with visible hips, roof belly, swept
        // eaves and a continuous ridge cap; not a slab painted as a roof.
        let sample = |u: f32, v: f32, side: f32| {
            (
                u * width * (1. - v * 0.13),
                y + rise * v.powf(1.48) + 2.8 * u.abs().powi(5) * (1. - v).powi(2),
                side * depth * (1. - v),
            )
        };
        for side in [-1., 1.] {
            for i in 0..n {
                let a = -1. + i as f32 * 2. / n as f32;
                let b = -1. + (i + 1) as f32 * 2. / n as f32;
                let c = shade(c, 0.92 + hash((i * 11 + self.index) as u32) * 0.13);
                for (v, w) in [(0., 0.47), (0.47, 1.)] {
                    p.face(
                        self.tile,
                        &[
                            sample(a, v, side),
                            sample(b, v, side),
                            sample(b, w, side),
                            sample(a, w, side),
                        ],
                        c,
                    );
                }
                let from = sample(a, 0., side);
                let to = sample(b, 0., side);
                p.face(
                    self.tile,
                    &[
                        from,
                        to,
                        (to.0, to.1 - 1.2, to.2),
                        (from.0, from.1 - 1.2, from.2),
                    ],
                    shade(c, 0.75),
                );
                if !self.low {
                    let a = sample(a, 0.01, side);
                    let b = sample((-1. + i as f32 * 2. / n as f32) + 0.017, 0.01, side);
                    let z = sample(-1. + i as f32 * 2. / n as f32, 0.48, side);
                    let w = sample((-1. + i as f32 * 2. / n as f32) + 0.017, 0.48, side);
                    p.face(
                        self.tile,
                        &[
                            (a.0, a.1 + 0.2, a.2),
                            (b.0, b.1 + 0.2, b.2),
                            (w.0, w.1 + 0.2, w.2),
                            (z.0, z.1 + 0.2, z.2),
                        ],
                        shade(c, 1.25),
                    );
                }
            }
        }
        for side in [-1., 1.] {
            p.face(
                self.tile,
                &[
                    sample(side, 0., -1.),
                    sample(side, 1., -1.),
                    sample(side, 0., 1.),
                ],
                shade(c, 0.74),
            );
        }
        p.block(
            self.tile,
            vec3(0., y + rise + 0.9, 0.),
            vec3(width * 1.79, 2.9, 3.0),
            shade(c, 1.08),
        );
        p.block(
            self.wood,
            vec3(0., y - 0.9, 0.),
            vec3(width * 1.64, 1.9, depth * 1.49),
            self.style.rail,
        );
    }

    fn windglass_arch(&mut self) {
        let p = &self.pose;
        // Wheel cut from radial blocks (not an emissive torus). Each
        // voussoir owns both ends and the internal curved soffit.
        let count = 11;
        for i in 0..count {
            let a = PI * i as f32 / count as f32 + 0.012;
            let b = PI * (i + 1) as f32 / count as f32 - 0.012;
            let mid = i == count / 2;
            let inner = 17.0;
            let outer = if mid { 29.3 } else { 27.1 };
            let dep = if mid { 6.5 } else { 5.25 };
            let v = |t: f32, r: f32, z: f32| (t.cos() * r, 48. + t.sin() * r, z);
            let c = shade(
                self.style.stone,
                if mid {
                    0.79
                } else {
                    0.94 + hash(i as u32 * 41) * 0.12
                },
            );
            for z in [-dep, dep] {
                p.face(
                    self.stone,
                    &[
                        v(a, inner, z),
                        v(b, inner, z),
                        v(b, outer, z),
                        v(a, outer, z),
                    ],
                    c,
                );
            }
            for (r, tint) in [(inner, 0.74), (outer, 1.03)] {
                p.face(
                    self.stone,
                    &[v(a, r, -dep), v(b, r, -dep), v(b, r, dep), v(a, r, dep)],
                    shade(c, tint),
                );
            }
            for t in [a, b] {
                p.face(
                    self.stone,
                    &[
                        v(t, inner, -dep),
                        v(t, inner, dep),
                        v(t, outer, dep),
                        v(t, outer, -dep),
                    ],
                    shade(c, 0.71),
                );
            }
        }
    }

    fn lintel(&mut self) {
        let p = &self.pose;
        let s = self.style;
        let b = if self.index == 0 {
            &mut *self.wood
        } else {
            &mut *self.stone
        };
        p.block(
            b,
            vec3(0., 55.4, 0.),
            vec3(55.1, 8.8, 12.2),
            if self.index == 0 { s.rail } else { s.stone },
        );
        for (y, w, d) in [(51.9, 52.3, 13.3), (60.5, 56.7, 13.7)] {
            p.block(
                b,
                vec3(0., y, 0.),
                vec3(w, 1.7, d),
                shade(if self.index == 0 { s.rail } else { s.stone }, 0.78),
            );
        }
        if self.index == 3 {
            p.block(
                self.stone,
                vec3(0., 63.1, 0.),
                vec3(59.5, 3.5, 15.3),
                s.roof,
            );
            p.block(
                self.stone,
                vec3(0., 65.6, 0.),
                vec3(54.6, 1.8, 13.2),
                shade(s.roof, 0.95),
            );
        }
    }

    fn signage(&mut self) {
        let p = &self.pose;
        let s = self.style;
        let y = if self.index == 2 { 71.4 } else { 55.4 };
        let plate_d = if self.index == 2 { 13.2 } else { 13.7 };
        let width = if self.index == 2 { 34.4 } else { 32.4 };
        p.block(
            self.detail,
            vec3(0., y, 0.),
            vec3(width, 6.3, plate_d),
            s.plate,
        );
        let advance = if self.index == 2 { 2.35 } else { 2.6 };
        let span = s.name.len() as f32 * advance;
        for face in [-1., 1.] {
            let z = (plate_d * 0.5 + 0.20) * face;
            for (idx, letter) in s.name.bytes().enumerate() {
                let x = idx as f32 * advance - span * 0.5 + 0.4;
                for &(a, b) in strokes(letter) {
                    let xy =
                        |v: u8| vec2(x + (v % 3) as f32 * 0.81, (v / 3) as f32 * 0.78 + y - 1.58);
                    let (a, b) = (xy(a), xy(b));
                    let perpendicular = vec2(-(b.y - a.y), b.x - a.x).normalize_or_zero() * 0.157;
                    let v = |at: Vec2| (at.x * face, at.y, z);
                    p.face(
                        self.detail,
                        &[
                            v(a + perpendicular),
                            v(b + perpendicular),
                            v(b - perpendicular),
                            v(a - perpendicular),
                        ],
                        s.script,
                    );
                }
            }
            // Pins are flush to the sign, not decorative floating particles.
            for x in [-width * 0.46, width * 0.46] {
                p.block(self.detail, vec3(x, y, z), vec3(0.64, 0.64, 0.37), s.script);
            }
        }
    }

    fn build(&mut self) {
        self.apron();
        self.plinths();
        self.piers(if self.index == 2 { 48.5 } else { 52. }, self.index == 0);
        if self.index == 2 {
            self.windglass_arch();
        } else {
            self.lintel();
            match self.index {
                0 => self.canopy(62.0, 32.0, 9.0, 13.),
                1 => self.canopy(62.5, 33.0, 6.2, 14.7),
                _ => {}
            }
        }
        self.signage();
        if !self.low {
            // Functional iron hardware on the flanking pier, under its cap.
            // The central bay is intentionally free of chains and ornaments.
            let p = &self.pose;
            for side in [-1., 1.] {
                for face in [-1., 1.] {
                    let x = side * 22.;
                    let z = face * 5.2;
                    let rr = 1.45;
                    for i in 0..8 {
                        let t = TAU * i as f32 / 8.;
                        let w = TAU * (i + 1) as f32 / 8.;
                        let end = |a: f32, r: f32| (x + a.cos() * r, 20. + a.sin() * r, z);
                        p.face(
                            self.detail,
                            &[end(t, rr), end(w, rr), end(w, rr - 0.28), end(t, rr - 0.28)],
                            shade(self.style.plate, 1.24),
                        );
                    }
                }
            }
        }
    }
}

// The sign uses hand drawn uppercase cuts in world geometry rather than
// a flickering 2D text billboard or an extra font atlas texture.
fn strokes(c: u8) -> &'static [(u8, u8)] {
    match c {
        b'A' => &[(0, 13), (13, 2), (3, 5)],
        b'D' => &[(0, 12), (12, 13), (13, 11), (11, 5), (5, 1), (1, 0)],
        b'E' => &[(0, 12), (12, 14), (6, 8), (0, 2)],
        b'G' => &[(14, 12), (12, 0), (0, 2), (2, 8), (8, 7)],
        b'I' => &[(12, 14), (13, 1), (0, 2)],
        b'J' => &[(12, 14), (14, 5), (5, 1), (1, 3)],
        b'L' => &[(12, 0), (0, 2)],
        b'M' => &[(0, 12), (12, 7), (7, 14), (14, 2)],
        b'N' => &[(0, 12), (12, 2), (2, 14)],
        b'O' => &[(1, 3), (3, 9), (9, 13), (13, 11), (11, 5), (5, 1)],
        b'P' => &[(0, 12), (12, 13), (13, 11), (11, 8), (8, 6)],
        b'R' => &[(0, 12), (12, 13), (13, 11), (11, 8), (8, 6), (6, 2)],
        b'S' => &[(14, 12), (12, 6), (6, 8), (8, 2), (2, 0)],
        b'T' => &[(12, 14), (13, 1)],
        b'U' => &[(12, 3), (3, 1), (1, 5), (5, 14)],
        b'V' => &[(12, 1), (1, 14)],
        b'W' => &[(12, 0), (0, 7), (7, 2), (2, 14)],
        _ => &[],
    }
}

pub(super) fn build(
    floor: &mut Builder,
    stone: &mut Builder,
    wood: &mut Builder,
    tile: &mut Builder,
    detail: &mut Builder,
    low: bool,
) {
    // These two gates are set away from the existing civic streets. The
    // flagstone spurs join the walk-up apron to an existing forecourt
    // instead of leaving a freestanding slab dropped on a generic lawn.
    super::street::ribbon(
        floor,
        &[
            (329., 421., 10.),
            (372., 428., 11.),
            (424., 426., 13.),
            (470., 414., 12.),
            (500., 393., 10.),
            (510., 384., 9.),
        ],
        0.54,
        STYLES[3].flags,
        true,
    );
    super::street::ribbon(
        floor,
        &[
            (1526., 1071., 11.),
            (1547., 1078., 12.),
            (1570., 1087., 13.),
            (1589., 1091., 13.),
        ],
        0.62,
        STYLES[2].flags,
        true,
    );
    for (index, style) in STYLES.iter().enumerate() {
        Site {
            pose: Frame::gate(index),
            style,
            floor,
            stone,
            wood,
            tile,
            detail,
            low,
            index,
        }
        .build();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lantern_vale::world::{Point, walkable};

    fn meshes(low: bool) -> Vec<Mesh> {
        let mut p = Builder::new();
        let mut s = Builder::new();
        let mut w = Builder::new();
        let mut t = Builder::new();
        let mut d = Builder::new();
        build(&mut p, &mut s, &mut w, &mut t, &mut d, low);
        [p, s, w, t, d]
            .into_iter()
            .flat_map(Builder::finish)
            .collect()
    }

    #[test]
    fn the_threshold_is_open_at_both_detail_levels() {
        for low in [true, false] {
            let m = meshes(low);
            let triangles = m.iter().map(|m| m.indices.len() / 3).sum::<usize>();
            eprintln!(
                "Waygates {}: {triangles} triangles / {} batches",
                if low { "Low" } else { "Enhanced" },
                m.len()
            );
            assert!(triangles <= if low { 3150 } else { 3750 }, "{triangles}");
            assert!(m.len() <= 8, "{} batches", m.len());
            for mesh in m {
                assert!(
                    mesh.indices
                        .iter()
                        .all(|&i| usize::from(i) < mesh.vertices.len())
                );
                for v in mesh.vertices {
                    assert!(v.position.is_finite() && v.normal.is_finite() && v.uv.is_finite());
                    let p = v.position;
                    // Every piece at human height either belongs to a
                    // physical pier envelope or is flush paving.
                    if p.y > 1.3 && p.y < 49.0 {
                        assert!(!walkable(Point::new(p.x, p.z)), "walkable solid at {p:?}");
                    }
                }
            }
            for i in 0..GATES.len() {
                let f = Frame::gate(i);
                for xx in [-8., 0., 8.] {
                    for zz in [-16., -7., 0., 7., 16.] {
                        let p = f.p(xx, 0., zz);
                        assert!(
                            walkable(Point::new(p.x, p.z)),
                            "gate {i} narrows the clear bay at {p:?}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_letter_on_a_destination_plaque_is_authored() {
        for style in STYLES {
            assert!(
                style
                    .name
                    .bytes()
                    .filter(|c| *c != b' ')
                    .all(|c| !strokes(c).is_empty())
            );
        }
    }
}
