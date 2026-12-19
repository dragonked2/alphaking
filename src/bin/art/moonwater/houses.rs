//! Single-storey port workshops, built at the scale of the people using them.
//! Only the tea guild has a full loft. Small shutters and carved window lattice
//! are faces on the wall, not full boxes behind the wall.
use super::*;

#[derive(Clone, Copy)]
struct Face {
    o: Vec3,
    across: Vec3,
    out: Vec3,
}
impl Face {
    fn at(self, u: f32, h: f32, d: f32) -> Vec3 {
        self.o + self.across * u + Vec3::Y * h + self.out * d
    }
    fn panel(self, b: &mut Builder, u: f32, h: f32, z: f32, w: f32, v: f32, c: Color) {
        let p = self.at(u - w * 0.5, h - v * 0.5, z);
        let a = self.across * w;
        let d = Vec3::Y * v;
        b.poly(&[p, p + a, p + a + d, p + d], c);
        // Timber scan grain runs along V. Bind each narrow plank to
        // the grain of its own longest axis rather than sawing across it.
        if b.surface == -28. {
            let n = b.vertices.len();
            for vtx in &mut b.vertices[n - 4..] {
                let local = vtx.position - self.o;
                let x = local.dot(self.across);
                let y = local.y;
                let uv = if w > v { vec2(y, -x) } else { vec2(x, -y) };
                vtx.uv = (uv + vec2(h * 0.34, u * 0.73)) / 54.;
            }
        }
    }
    fn block(self, b: &mut Builder, u: f32, h: f32, z: f32, w: f32, v: f32, d: f32, c: Color) {
        b.block(
            self.at(u, h, z),
            self.across.abs() * w + Vec3::Y * v + self.out.abs() * d,
            c,
        );
    }
}

impl Port<'_> {
    // A continuous ridge cap with convex ends, broad shallow lower steps and a
    // recessed timber soffit. Hip seams share corners with the two long pitches.
    pub(super) fn roof(&mut self, p: Vec3, w: f32, d: f32, rise: f32, glaze: Color) {
        let count = if self.low { 4 } else { 9 };
        let rows = if self.low { 2 } else { 4 };
        let point = |s: f32, u: f32, t: f32| {
            let wing = (u * 2. - 1.).abs().powi(4);
            p + vec3(
                (u - 0.5) * w * (1. - t * 0.41),
                rise * t.powf(1.72) + wing * (3.8 - 2.1 * t),
                s * 0.5 * d * (1. - t),
            )
        };
        for s in [-1., 1.] {
            for j in 0..count {
                let u = j as f32 / count as f32;
                let v = (j + 1) as f32 / count as f32;
                for k in 0..rows {
                    let a = k as f32 / rows as f32;
                    let b = (k + 1) as f32 / rows as f32;
                    let col = shade(glaze, 0.93 + 0.09 * hash(41 + j * 13 + k));
                    self.tile.poly(
                        &[
                            point(s, u, a),
                            point(s, v, a),
                            point(s, v, b),
                            point(s, u, b),
                        ],
                        col,
                    );
                }
                let l = point(s, u, 0.);
                let r = point(s, v, 0.);
                let under = Vec3::Y * 1.9;
                self.wood.poly(&[l, r, r - under, l - under], TEAK);
                let soffit = -s * Vec3::Z * 7.;
                self.wood.poly(
                    &[l - under, r - under, r + soffit - under, l + soffit - under],
                    shade(TEAK, 0.68),
                );
                let lip = -s * Vec3::Z * 1.7 + Vec3::Y * 0.68;
                self.tile
                    .poly(&[l, r, r + lip, l + lip], shade(glaze, 1.34));
                if !self.low {
                    let apex = point(s, u, 1.);
                    let next = point(s, v, 1.);
                    self.tile.poly(
                        &[apex, next, next + Vec3::Y * 1.6, apex + Vec3::Y * 1.6],
                        glaze,
                    );
                }
            }
            let end = if s < 0. { 0. } else { 1. };
            let hip = |u: f32, t: f32| {
                point(-1., end, t).lerp(point(1., end, t), u)
                    - Vec3::Y * (u * (1. - u) * 14. * (1. - t))
            };
            for j in 0..count {
                let a = j as f32 / count as f32;
                let b = (j + 1) as f32 / count as f32;
                let l = hip(a, 0.);
                let r = hip(b, 0.);
                let o = Vec3::Y * 1.8;
                self.wood.poly(&[l, r, r - o, l - o], TEAK);
                for k in 0..rows {
                    let f = k as f32 / rows as f32;
                    let t = (k + 1) as f32 / rows as f32;
                    if k + 1 == rows {
                        self.tile.poly(&[hip(a, f), hip(b, f), hip(a, t)], glaze)
                    } else {
                        self.tile
                            .poly(&[hip(a, f), hip(b, f), hip(b, t), hip(a, t)], glaze)
                    }
                }
            }
            for dir in [-1., 1.] {
                for i in 0..rows {
                    let a = point(dir, end, i as f32 / rows as f32);
                    let b = point(dir, end, (i + 1) as f32 / rows as f32);
                    let bisection = vec3(s * 0.95, 0., -dir * 0.84);
                    self.tile.poly(
                        &[
                            a - bisection,
                            a + Vec3::Y * 1.4,
                            b + Vec3::Y * 1.4,
                            b - bisection,
                        ],
                        shade(glaze, 1.37),
                    );
                    self.tile.poly(
                        &[
                            a + bisection,
                            a + Vec3::Y * 1.4,
                            b + Vec3::Y * 1.4,
                            b + bisection,
                        ],
                        glaze,
                    );
                }
            }
        }
        self.tile.block(
            p + Vec3::Y * (rise + 1.4),
            vec3(w * 0.61, 3.4, 3.3),
            shade(glaze, 1.08),
        );
        for dir in [-1., 1.] {
            let a = p + vec3(w * dir * 0.275, rise + 1.2, 0.);
            spar(
                self.tile,
                a,
                a + vec3(5.8 * dir, 3.5, 0.),
                2.6,
                shade(glaze, 1.13),
            );
        }
    }

    fn lattice(&mut self, f: Face, u: f32, y: f32, w: f32, h: f32, colour: Color) {
        f.panel(self.detail, u, y, 0.28, w + 3., h + 3., INK);
        // The paper lies behind the grille. Slightly darkened at the
        // head, with side reveals returning to the depth of the sill.
        f.panel(self.lime, u, y, 0.48, w, h, colour);
        let count = self.lime.vertices.len();
        for v in &mut self.lime.vertices[count - 2..] {
            v.color = shade(colour, 0.63).into();
        }
        for side in [-1., 1.] {
            let base = f.at(u + side * w * 0.5, y - h * 0.5, 0.44);
            let top = base + Vec3::Y * h;
            self.wood.poly(
                &[base, top, top + f.out * 1.35, base + f.out * 1.35],
                shade(TEAK, 0.58),
            );
        }
        for s in [-1., 1.] {
            f.panel(
                self.wood,
                u + s * (w * 0.5 + 0.43),
                y,
                1.72,
                1.6,
                h + 2.,
                PINE,
            );
            f.panel(self.wood, u, y + s * h * 0.30, 1.77, w + 1., 1.35, PINE);
        }
        for k in -1..=1 {
            f.panel(self.wood, u + w * 0.245 * k as f32, y, 1.43, 0.65, h, TEAK);
        }
        if !self.low {
            for i in -2..=2 {
                f.panel(self.wood, u, y + i as f32 * h * 0.18, 1.48, w, 0.47, TEAK);
            }
            f.block(
                self.wood,
                u,
                y - h * 0.5 - 1.,
                1.01,
                w + 3.8,
                1.9,
                2.49,
                TEAK,
            );
        }
    }
    fn portal(&mut self, f: Face, wide: f32, h: f32, shrine: bool, court: bool) {
        f.panel(self.detail, 0., 3. + h * 0.5, 0.31, wide + 4., h + 1.4, INK);
        let frames = if shrine { MADDER } else { TEAK };
        for sign in [-1., 1.] {
            let u = sign * (wide * 0.25 + 0.36);
            f.panel(self.wood, u, 3. + h * 0.5, 0.55, wide * 0.5 - 1., h, frames);
            for i in [-0.25, 0., 0.25] {
                f.panel(
                    self.wood,
                    u + wide * 0.5 * i,
                    3. + h * 0.5,
                    0.9,
                    0.57,
                    h,
                    shade(frames, 0.6),
                );
            }
            for y in [6., h * 0.48, h - 0.4] {
                f.panel(
                    self.wood,
                    u,
                    y,
                    1.07,
                    wide * 0.5 - 0.8,
                    1.94,
                    shade(frames, 1.12),
                );
            }
            f.block(
                self.wood,
                (wide * 0.5 + 1.) * sign,
                3. + h * 0.5,
                1.68,
                2.7,
                h + 2.,
                3.4,
                PINE,
            );
            if court {
                self.carved_leaf(f, u, wide * 0.5 - 1., h, frames);
            }
            f.panel(self.detail, sign * 2.5, h * 0.57, 1.24, 3.2, 4.86, INK);
            if !self.low {
                let center = f.at(sign * 2.5, h * 0.57 - 0.74, 1.98);
                let ring = |i: i32, r: f32| {
                    let a = i as f32 * TAU / 8.;
                    center + f.across * a.cos() * r + Vec3::Y * a.sin() * r
                };
                for i in 0..8 {
                    self.detail.poly_marked(
                        &[
                            ring(i, 1.44),
                            ring(i + 1, 1.44),
                            ring(i + 1, 1.08),
                            ring(i, 1.08),
                        ],
                        shade(COPPER, 0.55 + 0.38 * (i as f32 * TAU / 8.).sin()),
                        -27.,
                    );
                }
            }
        }
        if court {
            for sign in [-1., 1.] {
                let u = (wide * 0.5 + 1.) * sign;
                f.block(
                    self.stone,
                    u,
                    6.58,
                    2.04,
                    4.13,
                    6.47,
                    4.19,
                    shade(CHALK, 0.78),
                );
                f.block(self.stone, u, 9.62, 2.04, 4.69, 1.1, 4.63, PEARL);
                f.block(self.wood, u, h - 1.6, 2.08, 4.62, 4.68, 4.44, TEAK);
                for y in [11.3, h - 5.] {
                    f.panel(self.detail, u, y, 3.5, 2.7, 1.5, shade(DEEP, 0.66));
                }
            }
        }
        f.block(self.wood, 0., h + 3.3, 1.46, wide + 7., 2.54, 3.26, PINE);
        f.block(self.stone, 0., 2.1, 3.12, wide + 4., 3.4, 6.4, CHALK);
        f.block(self.stone, 0., 1.2, 5.29, wide + 7.6, 1.9, 6.6, PEARL);
    }

    fn guild_lintel(&mut self, f: Face) {
        // Inlaid tea-guild sign. Its moon and signed waterline repeat the
        // district's sail emblem; the bronze bevel and blue enamel are
        // separate physical faces held by cedar bracket arms.
        let enamel = Color::new(0.14, 0.32, 0.35, 1.);
        let patina = Color::new(0.28, 0.43, 0.39, 1.);
        let aged_gold = shade(COPPER, 0.85);
        let at = |u, y, d| f.at(u, y + 55.6, d);
        let bevel = |w: f32, h: f32, ch: f32, d: f32| {
            [
                at(-w + ch, -h, d), at(w - ch, -h, d),
                at(w, -h + ch, d), at(w, h - ch, d),
                at(w - ch, h, d), at(-w + ch, h, d),
                at(-w, h - ch, d), at(-w, -h + ch, d),
            ]
        };
        let back = bevel(21., 8.8, 2.85, 2.2);
        let lip = bevel(20.6, 8.45, 2.76, 4.72);
        for i in 0..8 {
            let n = (i + 1) % 8;
            self.wood.poly(&[back[i], back[n], lip[n], lip[i]], shade(TEAK, 0.80));
        }
        self.detail.poly(&lip, patina);
        let border = bevel(19.85, 7.75, 2.3, 4.86);
        self.detail.poly(&border, aged_gold);
        self.detail.poly(&bevel(19.2, 7.12, 2., 5.02), enamel);
        // Relief crescent opening to the port. Two displaced elliptical
        // arcs share horns and maintain uniform metal thickness at play distance.
        let radial = |t: f32, inner: bool| {
            let a = -2.30 + 4.6 * t;
            let (x, y) = (a.cos(), a.sin());
            let cut = if inner { -0.10 - a.cos().max(0.) * 1.5 - (PI*t).sin() * 0.63 } else { 0. };
            at(-2.1 - (x * 5.1 + cut), y * 4.6 + 0.8, 5.24)
        };
        let arcs = if self.low { 7 } else { 12 };
        for i in 0..arcs {
            let (a, b) = (i as f32 / arcs as f32, (i+1) as f32 / arcs as f32);
            // Thin the horn tips gently rather than letting faces collapse.
            self.detail.poly(&[radial(a,false), radial(b,false), radial(b,true), radial(a,true)], shade(aged_gold, 1.15));
        }
        for sign in [-1., 1.] {
            let wave = |t: f32, dy: f32| {
                at(sign*(4.8 + 10.9*t), -3.0 + dy + (t*TAU*1.03).sin()*0.78, 5.21)
            };
            for i in 0..4 {
                let a = i as f32 * 0.25;
                let b = a + 0.25;
                self.detail.poly(&[wave(a,-0.23), wave(b,-0.23), wave(b,0.23), wave(a,0.23)], PEARL);
            }
            // Timber corbels terminate under the sign, aligned to the beam.
            let u = sign * 16.6;
            f.block(self.wood, u, 46., 3.4, 2.5, 4.0, 2.5, shade(TEAK,0.72));
            f.panel(self.detail, u, 56.1, 5.26, 1.4, 1.4, shade(COPPER, 1.11));
        }
    }

    fn guild_ridge_caps(&mut self, base: Vec3, width: f32) {
        // Small oxidized fish on the roof ridge: each tapered cast body has
        // exposed cheeks and an upturned tail, not a paper silhouette.
        for dir in [-1., 1.] {
            let origin = base + Vec3::X * (width*0.26*dir);
            let pts = [
                (0.0, 1.0, 1.7), (2.2, 2.3, 2.2),
                (5.2, 3.1, 1.35), (7.25, 5.8, 0.8),
                (8.4, 8.2, 0.42),
            ];
            let patina = Color::new(0.42, 0.53, 0.46, 1.);
            for l in pts.windows(2) {
                let ring = |(u, y, r): (f32, f32, f32), i: u32| {
                    let a = (i as f32 + 0.5) * TAU / 6.;
                    origin + vec3(u*dir, y+a.cos()*r*0.71, a.sin()*r)
                };
                for i in 0..6 {
                    self.tile.poly(&[ring(l[0],i), ring(l[1],i), ring(l[1],i+1), ring(l[0],i+1)], shade(patina, 0.83 + 0.32*hash(i+8)));
                }
            }
            for z in [-1., 1.] {
                let at = |u: f32, y: f32, depth: f32| origin + vec3(u*dir,y,z*depth);
                self.tile.poly(&[at(6.3,6.2,0.6), at(9.8,9.35,0.96), at(8.1,5.1,1.62), at(7.15,5.0,0.7)], shade(patina, 1.09));
                self.detail.poly(&[at(1.45,2.8,1.92), at(2.7,3.1,2.0), at(2.56,2.45,2.14), at(1.48,2.33,2.03)], shade(COPPER, 0.98));
            }
        }
    }

    // Two inset panels per leaf; iron straps, bevels and rivets stand proud.
    fn carved_leaf(&mut self, f: Face, u: f32, w: f32, h: f32, frame: Color) {
        let grain = shade(frame, 1.16);
        let side = w * 0.5;
        let lower = h * 0.48;
        let upper = h * 0.65;
        for (base, cap) in [(7., lower - 1.), (upper, h - 1.45)] {
            let center = 0.5 * (base + cap);
            let height = cap - base;
            let inside = side - 1.46;
            let embossed = base == upper;
            f.panel(self.wood, u, center, 1.28, w, height, grain);
            let at = |x, y, d| f.at(u + x, y, d);
            let p = [
                at(-inside, base + 1.5, 1.49),
                at(inside, base + 1.5, 1.49),
                at(inside, cap - 1.5, 1.49),
                at(-inside, cap - 1.5, 1.49),
            ];
            let q = [
                at(-inside - 0.61, base + 0.8, 1.99),
                at(inside + 0.61, base + 0.8, 1.99),
                at(inside + 0.61, cap - 0.8, 1.99),
                at(-inside - 0.61, cap - 0.8, 1.99),
            ];
            for j in 0..4 {
                let k = (j + 1) % 4;
                self.wood.poly(
                    &[q[j], q[k], p[k], p[j]],
                    if j == 0 { grain } else { shade(frame, 0.68) },
                );
            }
            if embossed {
                self.lime.poly(&p, Color::new(0.97, 0.72, 0.43, 1.));
                let n = self.lime.vertices.len();
                for v in &mut self.lime.vertices[n - 2..] {
                    v.color = Color::new(0.39, 0.23, 0.11, 1.).into();
                }
                for sign in [-1., 1.] {
                    for t in [0.24, 0.72] {
                        f.panel(
                            self.wood,
                            u + sign * t * inside,
                            center,
                            1.84,
                            0.52,
                            height - 2.9,
                            shade(TEAK, 0.63),
                        );
                    }
                    for t in [0.14, 0.32] {
                        f.panel(
                            self.wood,
                            u,
                            center + sign * t * height,
                            1.90,
                            inside * 2.,
                            0.43,
                            TEAK,
                        );
                    }
                }
            } else {
                self.wood.poly(&p, shade(frame, 0.77));
            }
            if !self.low {
                let a = u.signum();
                for hinge in [base + 1.8, cap - 1.8] {
                    let z0 = at(a * (side + 0.31), hinge, 2.12);
                    let z1 = z0 - f.across * a * w * 0.34;
                    let off = Vec3::Y * 0.67;
                    self.detail.poly_marked(
                        &[z0 - off, z1 - off * 0.72, z1 + off * 0.72, z0 + off],
                        shade(DEEP, 0.66),
                        -29.,
                    );
                    let pin = z1 + f.across * a * 1.2 + f.out * 0.04;
                    let dx = f.across * 0.36;
                    self.detail.poly_marked(
                        &[pin - dx, pin + off * 0.57, pin + dx, pin - off * 0.57],
                        shade(COPPER, 0.78),
                        -27.,
                    );
                }
            }
        }
    }

    fn paper_light(&mut self, f: Face, u: f32, h: f32) {
        f.block(self.wood, u, h - 2., 3.65, 1.86, 2.1, 8.45, TEAK);
        f.panel(self.detail, u, h - 6., 5.3, 0.52, 7.7, INK);
        let c = f.at(u, h - 15., 5.17);
        let n = if self.low { 7 } else { 11 };
        let anchor = |i: u32, y: f32, r: f32| {
            let t = i as f32 * TAU / n as f32;
            c + vec3(r * t.cos(), y, r * t.sin())
        };
        let rings = [
            (-5.67, 1.94),
            (-4.25, 2.88),
            (0., 3.19),
            (4.25, 2.88),
            (5.67, 1.94),
        ];
        for i in 0..n {
            for seg in rings.windows(2) {
                let ((a, r), (b, s)) = (seg[0], seg[1]);
                let p = anchor(i, a, r);
                let q = anchor(i, b, s);
                let right = anchor(i + 1, a, r);
                self.lime
                    .poly_marked(&[p, q, anchor(i + 1, b, s), right], MADDER, -36.);
                if !self.low {
                    // Sit clear of the shell rather than flickering on
                    // the same depth plane as the glowing paper.
                    let rib = (p - c - Vec3::Y * a).normalize() * 0.08;
                    let dx = (right - p) * 0.073;
                    self.wood.poly(
                        &[p + rib, p + rib + dx, q + rib + dx, q + rib],
                        shade(TEAK, 0.89),
                    );
                }
            }
        }
        for sign in [-1., 1.] {
            self.wood.block(
                c + Vec3::Y * sign * 5.72,
                vec3(3.36, 0.85, 3.34),
                shade(TEAK, 0.72),
            );
        }
        f.panel(self.detail, u, h - 22.1, 5.17, 0.74, 3.25, MADDER);
    }

    fn awning(&mut self, f: Face, span: f32, height: f32, tint: Color) {
        let n = if self.low { 6 } else { 12 };
        let at = |i: u32, k: u32| {
            let u = i as f32 / n as f32;
            let t = k as f32 / 3.;
            f.at(
                span * (u - 0.5),
                height - t * (5.1 + 1.5 * (u * PI).sin()) - 1.1 * (t * PI).sin(),
                2.7 + t * 4.9,
            )
        };
        for j in 0..n {
            let dye = if j == 0 || j + 1 == n {
                shade(SAND, 1.04)
            } else {
                shade(tint, 0.85 + hash(j + 100) * 0.21)
            };
            for k in 0..3 {
                self.lime.poly_marked(
                    &[at(j, k), at(j, k + 1), at(j + 1, k + 1), at(j + 1, k)],
                    dye,
                    -31.,
                );
                if !self.low {
                    let l = at(j, k) + f.out * 0.12;
                    let r = at(j, k + 1) + f.out * 0.12;
                    self.detail.poly(
                        &[l, r, r + f.across * 0.26, l + f.across * 0.26],
                        shade(dye, 0.58),
                    );
                }
            }
            let a = at(j, 3);
            let b = at(j + 1, 3);
            let q = Vec3::Y * (3. + hash(54 + j));
            self.lime
                .poly_marked(&[a, b, b - q, a - q], shade(dye, 0.94), -31.);
            let h = a - q + f.out * 0.11;
            let r = b - q + f.out * 0.11;
            self.detail
                .poly(&[h, r, r + Vec3::Y * 0.55, h + Vec3::Y * 0.55], SAND);
        }
        for side in [-1., 1.] {
            let u = (span * 0.5 - 0.84) * side;
            spar(
                self.wood,
                f.at(u, height - 12., 1.),
                f.at(u, height - 5.1, 7.6),
                1.74,
                PINE,
            );
            spar(
                self.wood,
                f.at(u, height, 1.),
                f.at(u, height - 5.1, 7.6),
                1.27,
                TEAK,
            );
        }
    }

    fn pennant(&mut self, f: Face, side: f32, tint: Color) {
        f.block(self.wood, 0., 40., 4.01, 1.75, 2.3, 8.18, PINE);
        let u = side * 4.55;
        f.block(self.wood, u, 39.32, 6.29, 12.45, 1.08, 1.24, PINE);
        let at = |s: f32, t: f32| {
            f.at(
                u + s * 5.2 + side * t * 0.6,
                39. - t * 24. + s.abs() * t * t * 1.57,
                6.21 + (s * 2.4 + t * 3.5).sin() * t * 0.83,
            )
        };
        for j in 0..5 {
            for (left, right) in [(-1., -0.84), (-0.84, 0.84), (0.84, 1.)] {
                let a = j as f32 / 5.;
                let b = (j + 1) as f32 / 5.;
                self.lime.poly_marked(
                    &[at(left, a), at(left, b), at(right, b), at(right, a)],
                    if right == 0.84 { tint } else { CHALK },
                    -31.,
                );
            }
        }
        let o = f.at(u, 29., 6.98);
        for j in 0..10 {
            let tip = |k: u32, m: f32| {
                let a = k as f32 * PI / 10.;
                o + Vec3::Y * a.cos() * 3.58 + f.across * (a.sin() * m - 1.92)
            };
            self.detail.poly_marked(
                &[tip(j, 5.3), tip(j + 1, 5.3), tip(j + 1, 2.62), tip(j, 2.62)],
                PEARL,
                -27.,
            );
        }
    }
    fn tea_stand(&mut self, f: Face, width: f32, shade_cloth: Color) {
        // The bamboo shop hatch faces the water. Its stock is loaded in the
        // recessed counter, not stacked on the player's path.
        let w = width - 8.;
        f.panel(self.detail, 0., 28., 0.43, w, 29., INK);
        for i in [-1., 1.] {
            f.block(self.wood, w * 0.5 * i, 27., 1.8, 2., 31., 3.5, PINE);
        }
        for y in [14., 24.] {
            f.block(self.wood, 0., y, 3., w + 2., 2.1, 6.54, PINE);
        }
        f.panel(self.wood, 0., 8.7, 3.18, w, 10., TEAK);
        let n = if self.low { 3 } else { 5 };
        for j in 0..n {
            let x = (j as f32 + 0.5) * w / n as f32 - w * 0.5;
            let dye = [JADE, CHALK, MADDER, NOREN, GOLD][j];
            if self.low {
                f.block(self.detail, x, 18.6, 3.71, 4.51, 7.1, 4.1, dye);
                f.block(self.wood, x, 22.22, 3.71, 4.55, 0.63, 4.26, PINE);
            } else {
                market::jar(
                    self.detail,
                    f.at(x, 15.05, 3.98),
                    2.41,
                    6. + hash(j as u32 + 39) * 1.65,
                    dye,
                    true,
                );
            }
        }
        for j in 0..5 {
            let u = (j as f32 - 2.) * w / 5.;
            f.panel(
                self.detail,
                u,
                29.55,
                1.96,
                w * 0.18,
                9.,
                shade(CHALK, 0.66 + hash(j + 4) * 0.27),
            );
            f.panel(self.detail, u, 30., 2.30, 0.95, 9.1, TEAK);
            f.panel(
                self.detail,
                u,
                27.7,
                2.35,
                w * 0.18 + 0.14,
                1.45,
                shade_cloth,
            );
        }
        self.awning(f, w + 6., 44.9, shade_cloth);
    }
    pub(super) fn house(&mut self, kind: usize, (x, z, w, d): (f32, f32, f32, f32)) {
        let guild = kind == 0;
        let shrine = kind == 3;
        let h = [61., 54., 50., 55., 47.][kind];
        let tile = [BLUE, Color::new(0.55, 0.52, 0.49, 1.), CELADON, JADE, BLUE][kind];
        let p = vec3(x, 0., z);
        let white = shade(PEARL, if shrine { 0.98 } else { 1.04 });
        self.stone
            .block(p + Vec3::Y * 3., vec3(w, 6., d), shade(CAUSEWAY, 0.84));
        self.stone
            .block(p + Vec3::Y * 5.96, vec3(w + 0.83, 1.1, d + 0.83), CHALK);
        self.lime.block(
            p + Vec3::Y * (h * 0.5 + 3.),
            vec3(w - 3., h - 5., d - 3.),
            white,
        );
        self.wood
            .block(p + Vec3::Y * (h - 0.6), vec3(w - 1., 3.4, d - 1.), TEAK);
        for (axis, width, depth) in [(Vec3::X, w, d), (Vec3::Z, d, w)] {
            for side in [-1., 1.] {
                let outward = if axis == Vec3::X {
                    Vec3::Z * side
                } else {
                    Vec3::X * side
                };
                let f = Face {
                    o: p + outward * (depth * 0.5 - 1.5),
                    across: axis,
                    out: outward,
                };
                let street = outward == if x < 1180. { Vec3::X } else { -Vec3::X };
                let river = outward == -Vec3::X;
                let front = outward == -Vec3::Z;
                for k in [-1., 1.] {
                    let u = (width * 0.5 - 2.1) * k;
                    f.block(self.wood, u, 0.5 * h + 2., 1.19, 3.46, h - 4., 2.69, TEAK);
                    if !self.low {
                        f.block(self.wood, u, h - 5.4, 1.89, 4.82, 2.6, 5.6, PINE);
                    }
                }
                f.panel(self.wood, 0., 9.46, 0.39, width - 4., 1.84, TEAK);
                f.block(self.wood, 0., h - 2.83, 1.64, width, 3., 3.6, PINE);
                if (kind == 1 && river) || (kind == 2 && front) {
                    self.tea_stand(f, width.min(72.), if kind == 1 { MADDER } else { NOREN });
                    if kind == 2 {
                        let edge = Face {
                            o: f.at(width * 0.5 - 3., 0., 0.),
                            ..f
                        };
                        self.pennant(edge, -1., MADDER);
                    }
                } else if street || (shrine && front) {
                    self.portal(
                        f,
                        (width * 0.52).min(32.),
                        (h - 6.).min(48.),
                        shrine,
                        street && (guild || shrine),
                    );
                    if street && guild {
                        self.guild_lintel(f);
                    }
                    if width > 57. {
                        for sign in [-1., 1.] {
                            self.lattice(f, (width * 0.5 - 8.5) * sign, 30., 7.6, 19., SAND);
                        }
                    }
                    if shrine && front {
                        self.awning(f, 46., 54., MADDER);
                    }
                } else {
                    let n = (width / 25.).floor().max(1.) as u32;
                    for j in 0..n {
                        let gap = (width - 5.) / n as f32;
                        let u = (j as f32 + 0.5 - n as f32 * 0.5) * gap;
                        self.lattice(
                            f,
                            u,
                            0.52 * h + 3.,
                            gap * 0.66,
                            0.43 * h,
                            if kind == 1 || kind == 4 {
                                SHUTTER
                            } else {
                                SAND
                            },
                        );
                    }
                    if front && guild {
                        self.guild_lintel(f);
                        self.awning(f, width - 11., 53., MADDER);
                        let edge = Face {
                            o: f.at(-width * 0.5 + 4.7, 0., 0.),
                            ..f
                        };
                        self.pennant(edge, 1., NOREN);
                    }
                }
                if street && (guild || shrine) {
                    for side in [-1., 1.] {
                        self.paper_light(f, width * 0.38 * side, h);
                    }
                } else if (street && width > 52.) || (front && kind == 2) {
                    let u = if front { width * 0.33 } else { width * 0.38 };
                    f.block(self.wood, u, h - 2., 3.65, 1.86, 2.1, 8.45, TEAK);
                    f.panel(self.detail, u, h - 6., 5.3, 0.65, 6., INK);
                    market::lantern_body(self.detail, f.at(u, h - 17., 5.2), 3.22, self.low);
                }
            }
        }
        self.roof(
            p + Vec3::Y * (h + 0.9),
            w + if kind == 4 { 6.3 } else { 11.5 },
            d + if kind == 4 { 7.5 } else { 11.4 },
            [11., 17., 14., 19., 11.][kind],
            tile,
        );
        if guild {
            // A deep glazed balcony with rhythmically spaced casements.
            let a = w - 15.;
            let b = d - 12.;
            self.lime.block(p + Vec3::Y * 77., vec3(a, 31., b), CHALK);
            for (dir, across, span, depth) in [(Vec3::Z, Vec3::X, a, b), (Vec3::X, Vec3::Z, b, a)] {
                for sign in [-1., 1.] {
                    let f = Face {
                        o: p + dir * sign * depth * 0.5,
                        across,
                        out: dir * sign,
                    };
                    for i in -1..=1 {
                        self.lattice(
                            f,
                            i as f32 * span * 0.30,
                            81.,
                            span * 0.23,
                            14.,
                            shade(SAND, 0.87),
                        );
                    }
                    f.block(self.wood, 0., 71., 2.1, span + 6., 2., 6.2, TEAK);
                    f.block(self.wood, 0., 91., 2.1, span + 6., 3., 6.2, TEAK);
                    for j in 0..=5 {
                        let u = (j as f32 / 5. - 0.5) * span;
                        f.block(self.wood, u, 81., 1.7, 1.72, 20., 2.1, PINE);
                    }
                }
            }
            self.roof(p + Vec3::Y * 93., w + 4., d + 5., 18., shade(JADE, 1.13));
            self.guild_ridge_caps(p + Vec3::Y * 110., w + 4.);
        }
    }
}
