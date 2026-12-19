//! School regalia, in the same local coordinate frame as the skinned hands.
//! One reusable vertex/index buffer for all three silhouettes, no separate
//! material switch or extra mesh per inlay, including on Low.
use super::Gear;
use macroquad::prelude::*;

const WOOD: Color = Color::new(0.43, 0.21, 0.11, 1.);
const CREAM: Color = Color::new(0.88, 0.82, 0.65, 1.);
const SAGE: Color = Color::new(0.24, 0.52, 0.48, 1.);
const INK: Color = Color::new(0.10, 0.20, 0.26, 1.);
const IRON: Color = Color::new(0.27, 0.30, 0.32, 1.);
const COPPER: Color = Color::new(0.75, 0.49, 0.23, 1.);
const GOLD: Color = Color::new(0.93, 0.74, 0.40, 1.);
const WRAP: Color = Color::new(0.22, 0.14, 0.105, 1.);
const GREEN: Color = Color::new(0.105, 0.32, 0.26, 1.);
const VERMILION: Color = Color::new(0.64, 0.14, 0.075, 1.);
pub(super) const STAFF_ENDS: (f32, f32) = (-19.9, 24.2);
fn blend(a: Color, b: Color, t: f32) -> Color {
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        1.,
    )
}
fn transverse(forward: Vec3, candidate: Vec3) -> Vec3 {
    let reference = if forward.y.abs() > 0.85 {
        Vec3::X
    } else {
        Vec3::Y
    };
    (candidate - forward * candidate.dot(forward))
        .normalize_or(forward.cross(reference).normalize())
}

/// Idle breath changes the grip height, not the wood length.
pub(super) fn resting_staff_axis(root_y: f32, axis: Vec3) -> Vec3 {
    let axis = axis.normalize_or(Vec3::Y);
    let low = -(root_y - 0.08).max(0.) / STAFF_ENDS.1;
    let high = (root_y - 0.08).max(0.) / -STAFF_ENDS.0;
    let y = axis.y.clamp(low, high);
    let planar = vec3(axis.x, 0., axis.z).normalize_or(Vec3::X);
    planar * (1. - y * y).max(0.).sqrt() + Vec3::Y * y
}

pub(super) struct Regalia {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
    low: bool,
    gear: Gear,
}

// The rolled hand, rather than the world vertical, carries both faces.
// Profiles run from low to high along z. Fixed angular samples avoid
// evaluating trigonometry for every band of a fitting.
#[derive(Clone, Copy)]
struct Frame {
    origin: Vec3,
    x: Vec3,
    y: Vec3,
    z: Vec3,
    sweep: f32,
}
impl Frame {
    fn new(origin: Vec3, direction: Vec3, across: Vec3) -> Self {
        let z = direction.normalize_or(Vec3::Z);
        let x = transverse(z, across);
        Self {
            origin,
            x,
            y: z.cross(x),
            z,
            sweep: 0.,
        }
    }
    fn at(self, z: f32, x: f32, y: f32) -> Vec3 {
        let tip = (z.max(0.) / 23.).clamp(0., 1.);
        self.origin + self.z * z + self.x * (x + self.sweep * tip * tip) + self.y * y
    }
}

impl Regalia {
    pub(super) fn new(low: bool) -> Self {
        Self {
            vertices: Vec::with_capacity(if low { 1400 } else { 2400 }),
            indices: Vec::with_capacity(if low { 2100 } else { 3600 }),
            low,
            gear: Gear::Traveler,
        }
    }
    /// A real equipment choice, never a cosmetic response to bag contents.
    /// Set this for every actor, including a rival with the starter loadout.
    pub(super) fn equip(&mut self, gear: Gear) {
        debug_assert!(self.vertices.is_empty());
        self.gear = gear;
    }
    fn accent(&self, base: Color) -> Color {
        match self.gear {
            Gear::Traveler => base,
            Gear::Ironbark => Color::new(0.34, 0.23, 0.13, 1.),
            Gear::RiverPearl => Color::new(0.63, 0.86, 0.86, 1.),
            Gear::RedJade => Color::new(0.68, 0.095, 0.048, 1.),
            Gear::SilkSigil => Color::new(0.85, 0.48, 0.16, 1.),
        }
    }
    /// Strapped to the back of the moving waist. Every upgrade has its
    /// own form in addition to the existing weapon dye. Nothing touches
    /// the grip basis, weapon sockets, reach, or simulation.
    pub(super) fn fitted_gear(&mut self, torso: Mat4) {
        let transform = |x, y, z| torso.transform_point3(vec3(x, y, z) / 24.) * 24.;
        let x0 = match self.gear {
            Gear::Traveler => return,
            Gear::Ironbark => 4.25,
            Gear::SilkSigil => 1.05,
            _ => -3.82,
        };
        let p = |x: f32, y: f32, z: f32| transform(x0 + x, 23.0 + y, -4.32 + z);
        let flap = |l, r, b, t, z| [p(l, b, z), p(r, b, z), p(r, t, z), p(l, t, z)];
        let band = |r: f32, y: f32| p(r, y, 0.71 - r.abs() * 0.10);
        self.patch(
            [
                band(-1.08, 1.89),
                band(1.08, 1.89),
                p(0.93, 0.43, -0.06),
                p(-0.93, 0.43, -0.06),
            ],
            WRAP,
            -32.,
        );
        match self.gear {
            Gear::RedJade => {
                // Ribbed cinnabar stone over a slim leather keeper.
                let edge = [
                    (0., 1.37),
                    (0.76, 0.82),
                    (0.71, -1.8),
                    (0., -2.49),
                    (-0.71, -1.8),
                    (-0.76, 0.82),
                ];
                for i in 0..edge.len() {
                    let (x, y) = edge[i];
                    let (nx, ny) = edge[(i + 1) % edge.len()];
                    let rim = p(x, y, -0.19);
                    let next = p(nx, ny, -0.19);
                    self.patch(
                        [
                            rim,
                            next,
                            p(nx * 0.74, ny * 0.87, -0.49),
                            p(x * 0.74, y * 0.87, -0.49),
                        ],
                        COPPER,
                        -27.,
                    );
                    self.patch(
                        [
                            p(0., -0.26, -0.58),
                            p(nx * 0.74, ny * 0.87, -0.49),
                            p(x * 0.74, y * 0.87, -0.49),
                        ],
                        blend(VERMILION, Color::new(0.37, 0.10, 0.065, 1.), i as f32 / 8.),
                        -30.,
                    );
                }
                if !self.low {
                    self.patch(flap(-0.09, 0.09, -1.69, 0.57, -0.582), GOLD, -27.);
                }
            }
            Gear::RiverPearl => {
                // Two straps support a turquoise-cord loop with freshwater
                // beads. The octahedral highlight moves with the torso.
                for i in 0..5 {
                    let x = i as f32 * 0.57 - 1.15;
                    let y = -1.97 + 0.38 * x * x;
                    let nx = x + 0.57;
                    self.patch(
                        [
                            p(x, y - 0.13, -0.29),
                            p(nx, -1.97 + 0.38 * nx * nx - 0.13, -0.31),
                            p(nx, -1.97 + 0.38 * nx * nx + 0.13, -0.31),
                            p(x, y + 0.13, -0.29),
                        ],
                        SAGE,
                        -31.,
                    );
                    let dye = if i == 2 {
                        Color::new(0.71, 0.88, 0.85, 1.)
                    } else {
                        CREAM
                    };
                    let r = if i == 2 { 0.48 } else { 0.32 };
                    let rim = [
                        p(x - r, y, -0.43),
                        p(x, y - r, -0.43),
                        p(x + r, y, -0.43),
                        p(x, y + r, -0.43),
                    ];
                    for j in 0..4 {
                        self.patch(
                            [rim[j], rim[(j + 1) % 4], p(x, y, -0.43 - r * 0.68)],
                            blend(dye, SAGE, (j as f32) * 0.105),
                            -30.,
                        );
                    }
                }
                for k in [-1_f32, 1.] {
                    self.patch(
                        [
                            p(k * 0.61, 0.89, -0.12),
                            p(k * 1.16, -1.69, -0.27),
                            p(k * 0.90, -1.76, -0.27),
                            p(k * 0.40, 0.88, -0.12),
                        ],
                        GREEN,
                        -31.,
                    );
                }
            }
            Gear::Ironbark => {
                // A backed bark-lamella hip guard over rawhide.
                self.patch(
                    [
                        p(-1.8, 1.24, -0.09),
                        p(1.49, 1.11, -0.09),
                        p(1.11, -2.9, -0.1),
                        p(-1.63, -2.73, -0.09),
                    ],
                    WRAP,
                    -32.,
                );
                for i in 0..3 {
                    let t = 1.12 - i as f32 * 1.19;
                    let z = -0.26 - i as f32 * 0.078;
                    let r = 1.32 - i as f32 * 0.13;
                    self.patch(
                        [
                            p(-r, t, z),
                            p(r, t, z),
                            p(r - 0.15, t - 1.11, z - 0.20),
                            p(-r + 0.09, t - 1.11, z - 0.20),
                        ],
                        WOOD,
                        -28.,
                    );
                    self.patch(
                        [
                            p(-r + 0.12, t - 0.86, z - 0.18),
                            p(r - 0.09, t - 0.86, z - 0.18),
                            p(r - 0.15, t - 1.06, z - 0.215),
                            p(-r + 0.18, t - 1.06, z - 0.215),
                        ],
                        COPPER,
                        -27.,
                    );
                    for side in [-1., 1.] {
                        self.patch(
                            flap(
                                side * r * 0.58 - 0.13,
                                side * r * 0.58 + 0.13,
                                t - 0.56,
                                t - 0.28,
                                z - 0.143,
                            ),
                            GOLD,
                            -27.,
                        );
                    }
                }
            }
            Gear::SilkSigil => {
                // A double-fold gold-thread silk seal with a square stamp.
                self.patch(
                    [
                        p(-1.15, 1.4, -0.05),
                        p(1.15, 1.4, -0.05),
                        p(0.80, -2.54, -0.38),
                        p(-0.82, -2.27, -0.29),
                    ],
                    VERMILION,
                    -31.,
                );
                self.patch(
                    [
                        p(-0.79, 0.55, -0.38),
                        p(0.84, 0.48, -0.39),
                        p(0.65, -1.01, -0.40),
                        p(-0.71, -1.05, -0.40),
                    ],
                    COPPER,
                    -27.,
                );
                self.patch(flap(-0.36, 0.36, -0.62, 0.16, -0.45), GOLD, -27.);
                self.patch(flap(-0.17, 0.17, -0.40, -0.02, -0.48), INK, -28.);
                if !self.low {
                    for i in -2_i32..=2 {
                        let x = i as f32 * 0.29;
                        self.patch(
                            [
                                p(x, -1.75, -0.38),
                                p(x + 0.11, -1.74, -0.38),
                                p(x + 0.08, -2.75, -0.44),
                            ],
                            GOLD,
                            -31.,
                        );
                    }
                }
            }
            Gear::Traveler => {}
        }
    }
    pub(super) fn draw(&mut self) {
        debug_assert!(self.vertices.len() < 2600 && self.indices.len() < 3900);
        unsafe {
            let gl = &mut get_internal_gl().quad_gl;
            gl.texture(None);
            gl.draw_mode(DrawMode::Triangles);
            gl.geometry(&self.vertices, &self.indices);
        }
        self.vertices.clear();
        self.indices.clear();
    }
    fn patch<const N: usize>(&mut self, p: [Vec3; N], color: Color, material: f32) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        let i = self.vertices.len() as u16;
        self.vertices.extend(p.map(|v| {
            let mut vertex = Vertex::new2(v, vec2(v.x, v.y) * 0.065, color);
            vertex.normal = n.extend(material);
            vertex
        }));
        self.indices.extend_from_slice(&[i, i + 1, i + 2]);
        if N == 4 {
            self.indices.extend_from_slice(&[i, i + 2, i + 3]);
        }
    }

    // A section specifies its height, x and y radii and the surface
    // *approaching* that height. A turned ferrule and one flattened
    // scabbard therefore share a path without any overlapping cylinders.
    fn profile(&mut self, frame: Frame, sections: &[(f32, f32, f32, Color, f32)], caps: bool) {
        const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
        let circle = [
            (1., 0.),
            (D, D),
            (0., 1.),
            (-D, D),
            (-1., 0.),
            (-D, -D),
            (0., -1.),
            (D, -D),
        ];
        for i in 0..8 {
            let sample = |j: usize, (z, rx, ry, _, _): (f32, f32, f32, Color, f32)| {
                let (x, y) = circle[j % 8];
                frame.at(z, x * rx, y * ry)
            };
            let mut a = sample(i, sections[0]);
            let mut b = sample(i + 1, sections[0]);
            if caps {
                self.patch(
                    [frame.at(sections[0].0, 0., 0.), b, a],
                    sections[0].3,
                    sections[0].4,
                );
            }
            for &s in &sections[1..] {
                let c = sample(i + 1, s);
                let d = sample(i, s);
                let tint = if s.4 == -28. {
                    blend(s.3, INK, 0.055 * (i % 3) as f32)
                } else {
                    s.3
                };
                self.patch([a, b, c, d], tint, s.4);
                a = d;
                b = c;
            }
            if caps {
                let s = *sections.last().unwrap();
                self.patch([frame.at(s.0, 0., 0.), a, b], s.3, s.4);
            }
        }
    }

    // Bound silk stays gravity-biased even when the wrist rolls. No new
    // clock or free-running particles; the split tails respond to pose.
    fn silk(&mut self, at: Vec3, pull: Vec3, dye: Color, across: Vec3) {
        let axis = (Vec3::NEG_Y + pull).normalize_or(Vec3::NEG_Y);
        let dir = Frame::new(at, axis, across);
        self.profile(
            dir,
            &[
                (0., 0.11, 0.11, WRAP, -32.),
                (1.22, 0.12, 0.12, WRAP, -32.),
                (1.56, 0.43, 0.43, GOLD, -27.),
                (2.04, 0.31, 0.31, dye, -31.),
                (2.19, 0.38, 0.38, COPPER, -27.),
            ],
            false,
        );
        for i in 0..if self.low { 2 } else { 3 } {
            let s = if i == 0 { -1. } else { 1. };
            let v = if i == 2 { dir.y } else { dir.x };
            let t = at + axis * 2.19 + v * s * 0.11;
            let b = t + axis * 1.57 + v * s * 0.26;
            let end = b + Vec3::NEG_Y * (1.86 + 0.47 * i as f32) + pull * 0.88 + v * s * 0.19;
            self.patch(
                [t - v * 0.25, t + v * 0.25, b + v * 0.34, b - v * 0.34],
                dye,
                -31.,
            );
            self.patch(
                [b - v * 0.34, b + v * 0.34, end + v * 0.12, end - v * 0.29],
                blend(dye, WRAP, i as f32 * 0.22),
                -31.,
            );
        }
    }

    pub(super) fn jade(
        &mut self,
        home: Vec3,
        sheath: Vec3,
        base: Vec3,
        direction: Vec3,
        roll: Vec3,
        drawn: bool,
    ) {
        // The empty case stays suspended from the hip during the cut.
        let mut case = Frame::new(home, sheath, Vec3::X);
        case.sweep = 1.63;
        self.profile(
            case,
            &[
                (0.52, 1.05, 0.59, COPPER, -27.),
                (0.81, 1.19, 0.66, GOLD, -27.),
                (1.73, 1.11, 0.62, COPPER, -27.),
                (1.89, 1.04, 0.55, INK, -28.),
                (5.04, 1.12, 0.51, self.accent(GREEN), -28.),
                (5.32, 1.20, 0.56, COPPER, -27.),
                (5.59, 1.12, 0.51, GOLD, -27.),
                (18.92, 1.32, 0.47, self.accent(INK), -28.),
                (19.38, 1.39, 0.53, COPPER, -27.),
                (19.64, 1.31, 0.45, GOLD, -27.),
                (21.89, 0.95, 0.44, self.accent(GREEN), -28.),
                (22.63, 0.67, 0.44, COPPER, -27.),
                (23., 0.42, 0.33, GOLD, -27.),
            ],
            true,
        );
        let frame = Frame::new(base, direction, roll);
        let p = |z, x, y| frame.at(z, x, y);
        if drawn {
            // Slightly swept single-edged dao: a stiffer back, raised
            // ridge, and outward flare toward the chopping belly. Only
            // this art bends. The established hand and tip sockets stay.
            let dark = Color::new(0.24, 0.33, 0.35, 1.);
            let steel = Color::new(0.64, 0.71, 0.73, 1.);
            let satin = Color::new(0.44, 0.54, 0.59, 1.);
            let edge = Color::new(0.91, 0.91, 0.83, 1.);
            let section: [(f32, f32, f32, f32, f32); 5] = [
                (0.62, 0., 0.83, 0.73, 0.26),
                (7.65, 0.15, 0.87, 0.94, 0.23),
                (15.6, 0.55, 0.94, 1.25, 0.19),
                (19.4, 1.03, 0.83, 1.39, 0.13),
                (21.75, 1.41, 0.46, 0.89, 0.07),
            ];
            for sign in [-1.0_f32, 1.] {
                let row = |(z, c, back, front, rise)| {
                    [
                        p(z, c - back, 0.77 * sign * rise),
                        p(z, c - back * 0.62, sign * rise),
                        p(z, c + front * 0.54, 0.54 * sign * rise),
                        p(z, c + front * 0.78, 0.38 * sign * rise),
                        p(z, c + front, 0.),
                    ]
                };
                for s in section.windows(2) {
                    let a = row(s[0]);
                    let b = row(s[1]);
                    for (k, dye) in [dark, steel, satin, edge].into_iter().enumerate() {
                        let (m, n) = if sign > 0. { (k, k + 1) } else { (k + 1, k) };
                        self.patch([a[m], a[n], b[n], b[m]], dye, -29.);
                    }
                }
                let q = row(section[4]);
                for (k, dye) in [dark, steel, satin, edge].into_iter().enumerate() {
                    let (m, n) = if sign > 0. { (k, k + 1) } else { (k + 1, k) };
                    self.patch([q[m], q[n], p(23., 1.64, 0.)], dye, -29.);
                }
            }
        }
        self.profile(
            frame,
            &[
                (-4.48, 0.52, 0.42, COPPER, -27.),
                (-4.19, 0.88, 0.59, GOLD, -27.),
                (-3.77, 0.81, 0.58, self.accent(GREEN), -30.),
                (-3.51, 0.49, 0.47, COPPER, -27.),
                (-0.76, 0.51, 0.48, WRAP, -32.),
                (-0.56, 0.56, 0.55, GOLD, -27.),
                (-0.12, 0.72, 0.57, INK, -28.),
                (0.57, 0.93, 0.48, COPPER, -27.),
            ],
            true,
        );
        // Two upswept bronze clouds, inset celadon lozenges on both faces.
        for s in [-1., 1.] {
            let curve = |f: f32| {
                [
                    p(-0.37, 0., f * 0.59),
                    p(-0.22, s * 1.38, f * 0.44),
                    p(0.49, s * 2.45, f * 0.22),
                    p(1.07, s * 2.28, f * 0.21),
                    p(0.62, s * 1.21, f * 0.41),
                    p(0.68, 0., f * 0.59),
                ]
            };
            let a = curve(-1.);
            let b = curve(1.);
            for face in [a, b] {
                self.patch([face[0], face[1], face[4], face[5]], COPPER, -27.);
                self.patch([face[1], face[2], face[3], face[4]], GOLD, -27.);
            }
            for i in 0..5 {
                self.patch([a[i], a[i + 1], b[i + 1], b[i]], COPPER, -27.);
            }
            self.patch(
                [
                    p(0.04, -0.76, s * 0.62),
                    p(0.56, 0., s * 0.68),
                    p(0.04, 0.76, s * 0.62),
                    p(-0.34, 0., s * 0.71),
                ],
                GREEN,
                -30.,
            );
        }
        self.silk(
            p(-4.44, 0., 0.),
            vec3(0.33 + direction.x * 0.36, 0., -0.28 - direction.z * 0.31),
            VERMILION,
            frame.x,
        );
    }

    /// Horn laminate on a recurved wood core: the tips bend back
    /// under draw; both string halves terminate at one actual nock.
    pub(super) fn horn_bow(
        &mut self,
        grip: Vec3,
        upright: Vec3,
        row: Vec3,
        draw: f32,
        string_hand: Vec3,
    ) -> [Vec3; 2] {
        let axis = upright.normalize_or(Vec3::Y);
        let forward = transverse(axis, row);
        let right = axis.cross(forward);
        let tension = draw.clamp(0., 1.);
        let nock_rest = grip - forward * 3.82;
        let nock_held = grip + (string_hand - grip).clamp_length_max(23.);
        let nock = nock_rest.lerp(nock_held, tension);
        let horn = self.accent(Color::new(0.88, 0.74, 0.48, 1.));
        let wood = Color::new(0.42, 0.181, 0.078, 1.);
        let lacquer = Color::new(0.29, 0.082, 0.066, 1.);
        let tube = |a: Vec3, b: Vec3, wa: f32, wb: f32, da: f32, db: f32| {
            let flat = (b - a)
                .normalize_or(axis)
                .cross(right)
                .normalize_or(forward);
            let cut = |p, w, d| {
                [
                    p + right * w + flat * d,
                    p - right * w + flat * d,
                    p - right * w - flat * d,
                    p + right * w - flat * d,
                ]
            };
            (cut(a, wa, da), cut(b, wb, db))
        };
        let rails = [
            (0., 0., 0.40, 0.53, WRAP),
            (2.1, 0.12, 0.64, 0.52, WRAP),
            (2.45, 0.14, 0.72, 0.52, COPPER),
            (4.9, -0.16, 0.87, 0.37, lacquer),
            (8.6, -1.25, 0.69, 0.32, lacquer),
            (12.4, -3.01, 0.47, 0.27, wood),
            (15.4, -4.04, 0.38, 0.26, horn),
            (17.1, -3.20, 0.19, 0.18, horn),
            (17.9, -2.35, 0.105, 0.11, COPPER),
        ];
        let ends = [-1., 1.].map(|sgn| {
            let cut = |h: f32, f: f32| {
                grip + axis * (sgn * h) + forward * (f - 2.85 * tension * (h / 18.).powi(2))
            };
            for i in 0..rails.len() - 1 {
                let (h, f, w, d, dye) = rails[i];
                let (j, g, v, e, _) = rails[i + 1];
                let (a, b) = tube(cut(h, f), cut(j, g), w, v, d, e);
                for k in 0..4 {
                    let l = (k + 1) % 4;
                    self.patch(
                        [a[k], a[l], b[l], b[k]],
                        if k == 2 && i > 2 && i < 7 {
                            horn
                        } else if i == 7 {
                            GOLD
                        } else {
                            dye
                        },
                        if i == 0 {
                            -32.
                        } else if matches!(i, 1 | 7) {
                            -27.
                        } else {
                            -28.
                        },
                    );
                }
            }
            // Bind the laminate with actual wound collar geometry just
            // outside the handle. It bends with the exact same bow as
            // the horn/tendon core instead of sliding over the limb.
            for &fraction in if self.low {
                &[0.23_f32, 0.64][..]
            } else {
                &[0.13, 0.38, 0.64, 0.80][..]
            } {
                let h = 2.45 + (4.9 - 2.45) * fraction;
                let pair = |side: f32| {
                    let k = h + side * 0.092;
                    let f = ((k - 2.45) / (4.9 - 2.45)).clamp(0., 1.);
                    (
                        cut(k, 0.14 + (-0.16 - 0.14) * f),
                        0.72 + (0.87 - 0.72) * f,
                        0.52 + (0.37 - 0.52) * f,
                    )
                };
                let (a, aw, ad) = pair(-1.);
                let (b, bw, bd) = pair(1.);
                let (p, q) = tube(a, b, aw + 0.041, bw + 0.041, ad + 0.041, bd + 0.041);
                for i in 0..4 {
                    let j = (i + 1) % 4;
                    self.patch(
                        [p[i], p[j], q[j], q[i]],
                        if fraction > 0.55 { GOLD } else { CREAM },
                        if fraction > 0.55 { -27. } else { -31. },
                    );
                }
            }
            let end = cut(17.9, -2.35);
            let (a, b) = tube(end, nock, 0.065, 0.055, 0.062, 0.054);
            for k in 0..4 {
                let l = (k + 1) % 4;
                self.patch([a[k], a[l], b[l], b[k]], CREAM, -31.);
            }
            end
        });
        if tension > 0.56 {
            let fire = (grip - nock).normalize_or(forward);
            let tip = grip + fire * 6.4;
            let (a, b) = tube(nock, tip, 0.074, 0.066, 0.074, 0.066);
            for k in 0..4 {
                let l = (k + 1) % 4;
                self.patch([a[k], a[l], b[l], b[k]], WOOD, -28.);
            }
            self.patch(
                [
                    tip - fire * 1.46 - right * 0.37,
                    tip,
                    tip - fire * 1.46 + right * 0.37,
                ],
                IRON,
                -29.,
            );
            let fletch = nock + fire * 3.0;
            for fin in [right, axis, -right] {
                self.patch(
                    [fletch + fin * 0.32, nock + fin * 0.56, nock, fletch],
                    self.accent(SAGE),
                    -31.,
                );
            }
        }
        ends
    }

    pub(super) fn quiver(&mut self, spine: Mat4) {
        let p = |x, y, z| spine.transform_point3(vec3(x, y, z) / 24.) * 24.;
        let root = p(6.08, 22.27, -5.35);
        let top = p(7.12, 32.62, -5.81);
        let frame = Frame::new(root, top - root, Vec3::X);
        let body = (top - root).length();
        self.profile(
            frame,
            &[
                (0., 0.81, 1., WRAP, -32.),
                (0.46, 1.27, 1.49, COPPER, -27.),
                (1.19, 1.15, 1.42, WOOD, -28.),
                (body - 0.62, 1.31, 1.44, WRAP, -32.),
                (body - 0.24, 1.49, 1.59, CREAM, -28.),
                (body, 1.49, 1.59, COPPER, -27.),
            ],
            true,
        );
        for (x, z, h) in [(-0.72, -0.56, 3.9), (0.37, -0.65, 5.45), (0.44, 0.48, 3.15)] {
            let f = Frame::new(frame.at(body, x, z), frame.z, frame.x);
            self.profile(
                f,
                &[
                    (0., 0.095, 0.095, WOOD, -28.),
                    (h, 0.077, 0.077, WOOD, -28.),
                ],
                false,
            );
            for dir in [f.x, f.y, -f.x] {
                self.patch(
                    [
                        f.at(h - 1.6, 0., 0.),
                        f.at(h - 1.20, 0., 0.) + dir * 0.48,
                        f.at(h - 0.31, 0., 0.) + dir * 0.43,
                        f.at(h, 0., 0.),
                    ],
                    SAGE,
                    -31.,
                );
            }
        }
    }

    pub(super) fn hardwood_staff(&mut self, grip: Vec3, axis: Vec3) {
        // Keep the windows from flipping by half a turn as the
        // horizontal grip passes the actor's local X direction.
        let parallel = Quat::from_rotation_arc(Vec3::Y, axis.normalize_or(Vec3::Y)) * Vec3::X;
        let pole = Frame::new(grip, axis, parallel);
        let (lo, hi) = STAFF_ENDS;
        // The iron shoe rests on the exact contact plane. The high end
        // widens into a stepped bronze bell with eight stone windows.
        self.profile(
            pole,
            &[
                (lo, 0.64, 0.64, IRON, -29.),
                (lo + 0.42, 1.02, 1.02, IRON, -29.),
                (lo + 0.65, 1.03, 1.03, GOLD, -27.),
                (lo + 2.24, 0.90, 0.90, IRON, -29.),
                (lo + 2.65, 0.96, 0.96, COPPER, -27.),
                (lo + 3.1, 0.69, 0.69, GOLD, -27.),
                (-7., 0.74, 0.74, WOOD, -28.),
                (-6.73, 0.82, 0.82, COPPER, -27.),
                (-3.5, 0.79, 0.79, self.accent(VERMILION), -31.),
                (-3.1, 0.84, 0.84, GOLD, -27.),
                (3.16, 0.84, 0.84, WRAP, -32.),
                (3.5, 0.78, 0.78, COPPER, -27.),
                (6.17, 0.75, 0.75, WOOD, -28.),
                (6.46, 0.83, 0.83, GOLD, -27.),
                (13.6, 0.83, 0.83, WRAP, -32.),
                (13.97, 0.76, 0.76, COPPER, -27.),
                (17.22, 0.72, 0.72, WOOD, -28.),
                (17.66, 0.90, 0.90, GOLD, -27.),
                (18.82, 0.92, 0.92, self.accent(VERMILION), -31.),
                (19.1, 0.94, 0.94, IRON, -29.),
                (19.58, 0.81, 0.81, COPPER, -27.),
                (19.86, 0.36, 0.41, GOLD, -27.),
            ],
            true,
        );
        let halo = |a: f32, outer: bool, side: f32| {
            let (s, c) = a.sin_cos();
            let rim = if outer { 1. } else { 0.747 };
            let tooth = (a * 6.).cos() * 0.13;
            let height = (20.53 + (3.55 + tooth) * rim * c).min(hi);
            pole.at(
                height,
                (3.65 + tooth) * rim * s,
                side * (0.46 + if outer { 0.12 } else { 0. }),
            )
        };
        let n = if self.low { 12 } else { 18 };
        for i in 0..n {
            let a = i as f32 * std::f32::consts::TAU / n as f32;
            let b = (i + 1) as f32 * std::f32::consts::TAU / n as f32;
            let color = if i % 3 == 0 { GOLD } else { COPPER };
            for d in [-1., 1.] {
                self.patch(
                    [
                        halo(a, false, d),
                        halo(b, false, d),
                        halo(b, true, d),
                        halo(a, true, d),
                    ],
                    color,
                    -27.,
                );
                self.patch(
                    [
                        halo(a, d > 0., -1.),
                        halo(b, d > 0., -1.),
                        halo(b, d > 0., 1.),
                        halo(a, d > 0., 1.),
                    ],
                    if d > 0. { COPPER } else { GOLD },
                    -27.,
                );
            }
        }
        // The central mineral is trapped by four small prongs: the
        // rest of the halo remains genuinely open in profile.
        let gem = self.accent(Color::new(0.22, 0.65, 0.61, 1.));
        let crystal = [
            pole.at(20.30, 0., 1.25),
            pole.at(20.30, 1.31, 0.),
            pole.at(20.30, 0., -1.25),
            pole.at(20.30, -1.31, 0.),
        ];
        for i in 0..4 {
            let a = crystal[i];
            let b = crystal[(i + 1) % 4];
            self.patch(
                [pole.at(22.54, 0., 0.), a, b],
                blend(gem, CREAM, 0.06 + 0.08 * i as f32),
                -30.,
            );
            self.patch(
                [pole.at(18.37, 0., 0.), b, a],
                blend(gem, INK, 0.10 + 0.12 * i as f32),
                -30.,
            );
            let direction = (a - pole.at(20.30, 0., 0.)).normalize_or(pole.x);
            let edge = pole.z.cross(direction).normalize_or(pole.y) * 0.154;
            let root = pole.at(18.74, 0., 0.) + direction * 0.46;
            let point = a + direction * 0.07;
            self.patch(
                [
                    root - edge,
                    root + edge,
                    point + edge * 0.56,
                    point - edge * 0.56,
                ],
                COPPER,
                -27.,
            );
        }
        for i in 0..8 {
            let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            // Oblique hand-sewn braid at the live grips, not the old
            // disconnected decoration at the unused end of the pole.
            let q = |z: f32, t: f32| pole.at(z, c * 0.858 - s * t, s * 0.858 + c * t);
            if !self.low || i % 2 == 0 {
                for z in [-2.7, 7.09] {
                    let count = if self.low { 2 } else { 6 };
                    for j in 0..count {
                        let h = z + j as f32 * 5.7 / count as f32;
                        self.patch(
                            [
                                q(h, -0.32),
                                q(h + 0.30, 0.32),
                                q(h + 0.47, 0.32),
                                q(h + 0.17, -0.32),
                            ],
                            blend(WRAP, WOOD, 0.66),
                            -32.,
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
    #[test]
    fn contact_weapon_basis_handles_vertical_and_parallel_inputs() {
        for axis in [Vec3::X, Vec3::Y, Vec3::Z, vec3(0.25, 0.65, 0.7).normalize()] {
            for guide in [Vec3::ZERO, axis, Vec3::X] {
                let wing = transverse(axis, guide);
                assert!(wing.is_finite() && (wing.length() - 1.).abs() < 0.001);
                assert!(axis.dot(wing).abs() < 0.001);
            }
        }
        assert!((STAFF_ENDS.1 - STAFF_ENDS.0 - 44.1).abs() < 0.001);
    }
    #[test]
    fn physical_staff_ends_do_not_sink_during_idle_breathing() {
        for grip in [12.5, 18.5, 19.2, 20.4, 23.] {
            for dir in [vec3(-0.185, 0.977, -0.10), vec3(0., -1., 0.)] {
                let axis = resting_staff_axis(grip, dir);
                assert!((axis.length() - 1.).abs() < 0.001);
                assert!(grip + axis.y * STAFF_ENDS.0 > 0.07);
                assert!(grip + axis.y * STAFF_ENDS.1 > 0.07);
            }
        }
    }
    #[test]
    fn all_fittings_stay_in_bounded_reusable_buffers_and_equipping_changes_only_dye() {
        for low in [true, false] {
            let mut r = Regalia::new(low);
            let cap = (r.vertices.capacity(), r.indices.capacity());
            for shape in 0..5 {
                let mut colors = Vec::new();
                let mut baseline = None;
                for gear in Gear::ALL {
                    r.equip(gear);
                    match shape {
                        0 | 1 => r.jade(
                            Vec3::X * 4.,
                            Vec3::NEG_Y,
                            Vec3::ZERO,
                            Vec3::Z,
                            Vec3::X,
                            shape == 1,
                        ),
                        2 | 3 => {
                            let [l, h] = r.horn_bow(
                                Vec3::ZERO,
                                Vec3::Y,
                                Vec3::X,
                                if shape == 3 { 1. } else { 0. },
                                -Vec3::X * 16.,
                            );
                            assert!(l.is_finite() && h.is_finite());
                            assert!((l.distance(h) - 35.8).abs() < 0.001);
                            assert!((l.x < -4.) == (shape == 3));
                        }
                        _ => {
                            r.hardwood_staff(Vec3::ZERO, Vec3::Y);
                            assert!(
                                r.vertices
                                    .iter()
                                    .all(|v| (STAFF_ENDS.0..=STAFF_ENDS.1).contains(&v.position.y))
                            );
                        }
                    }
                    let geom = r.vertices.iter().map(|v| v.position).collect::<Vec<_>>();
                    assert_eq!(baseline.get_or_insert_with(|| geom.clone()), &geom);
                    let palette = r.vertices.iter().map(|v| v.color).collect::<Vec<_>>();
                    assert!(!colors.contains(&palette));
                    colors.push(palette);
                    assert_eq!(cap, (r.vertices.capacity(), r.indices.capacity()));
                    assert!(r.indices.len() % 3 == 0 && !r.indices.is_empty());
                    for tri in r.indices.chunks_exact(3) {
                        let [a, b, c] = [0, 1, 2].map(|j| r.vertices[tri[j] as usize]);
                        assert!(a.normal.truncate().is_normalized());
                        assert_eq!(a.normal, b.normal);
                        assert_eq!(b.normal, c.normal);
                        assert!(
                            a.position.is_finite()
                                && b.position.is_finite()
                                && c.position.is_finite()
                        );
                    }
                    r.vertices.clear();
                    r.indices.clear();
                }
            }
        }
    }

    #[test]
    fn equipped_waist_pieces_are_distinct_and_do_not_expand_weapon_buffers() {
        for low in [true, false] {
            let mut r = Regalia::new(low);
            let initial = (r.vertices.capacity(), r.indices.capacity());
            let mut shapes = Vec::new();
            for gear in Gear::ALL {
                r.equip(gear);
                r.hardwood_staff(Vec3::ZERO, Vec3::Y);
                let start = r.vertices.len();
                r.fitted_gear(Mat4::IDENTITY);
                let piece = r.vertices[start..]
                    .iter()
                    .map(|v| v.position)
                    .collect::<Vec<_>>();
                assert_eq!(piece.is_empty(), gear == Gear::Traveler);
                assert!(
                    piece
                        .iter()
                        .all(|p| (17.0..=27.0).contains(&p.y) && (-5.5..-3.3).contains(&p.z))
                );
                assert!(!shapes.contains(&piece));
                shapes.push(piece);
                assert_eq!(initial, (r.vertices.capacity(), r.indices.capacity()));
                r.vertices.clear();
                r.indices.clear();
            }
        }
    }

    #[test]
    fn dao_belly_and_staff_halo_fit_the_authored_measurements() {
        for low in [true, false] {
            let mut r = Regalia::new(low);
            r.jade(
                Vec3::X * 4.,
                Vec3::NEG_Y,
                Vec3::ZERO,
                Vec3::Z,
                Vec3::X,
                true,
            );
            let steel = r
                .vertices
                .iter()
                .filter(|v| v.normal.w == -29. && v.position.z > 0.);
            let widest = steel.map(|v| v.position.x).fold(0., f32::max);
            assert!(widest > 2.35 && widest < 2.5, "actual dao belly {widest}");
            assert!(
                r.vertices
                    .iter()
                    .any(|v| v.position.z == 23. && v.position.x > 1.5)
            );
            r.vertices.clear();
            r.indices.clear();
            r.hardwood_staff(Vec3::ZERO, Vec3::Y);
            assert!(r.vertices.iter().all(|v| v.position.y <= STAFF_ENDS.1));
            let mid = r
                .vertices
                .iter()
                .filter(|v| (19.1..=22.0).contains(&v.position.y));
            assert!(mid.clone().any(|v| v.position.x.abs() >= 3.5), "crown ring");
            assert!(
                mid.clone().any(|v| v.position.x.abs() <= 1.32),
                "mineral core"
            );
            assert!(
                !mid.clone()
                    .any(|v| (1.62..2.13).contains(&v.position.x.abs())),
                "keep daylight around the gem"
            );
        }
    }

    #[test]
    fn exposed_faces_bank_with_the_palm_but_not_the_empty_case() {
        let blade = |roll| {
            let mut r = Regalia::new(true);
            r.jade(Vec3::X * 4., Vec3::NEG_Y, Vec3::ZERO, Vec3::Z, roll, true);
            r
        };
        let flat = blade(Vec3::X);
        let banked = blade(Vec3::Y);
        let quarter = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let mut checked = 0;
        for (a, b) in flat.vertices.iter().zip(&banked.vertices) {
            if a.position.z > 5. {
                assert!(b.position.distance(quarter * a.position) < 0.001);
                checked += 1;
            } else if a.position.y < -9. {
                assert_eq!(a.position, b.position);
            }
        }
        assert!(checked > 20);
    }
}
