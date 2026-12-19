//! A four-way tailoring atlas, generated once when the roster loads.
//! RGB and alpha are not traditional colour here. SCENE in lighting.rs
//! decodes reflectance, two signed relief slopes and surface roughness.
//! Same 384×2048 texture (192×1024 Low), draw order and UV islands as v34.
use macroquad::prelude::*;
const W: usize = 384;
const H: usize = 512;
pub(super) const CORNEA: f32 = -60.;
pub(super) const FACE: f32 = -61.;
const PACK: f32 = -56.;
const PACKED_IRON: f32 = -75.;

// The loom is shared. Three garment cuts have patterned selvedges in
// separate strips at the foot of the cotton lane; none need a new texture,
// extra triangles or a shader branch. These markers exist only at cut time.
pub(super) const PINES: f32 = -71.;
pub(super) const REEDS: f32 = -72.;
pub(super) const KNOTS: f32 = -73.;
const PLAIN: usize = 248;
const STRIPS: [(usize, usize); 3] = [(PLAIN, 80), (328, 80), (408, 104)];

fn strip(tag: f32) -> Option<usize> {
    match tag {
        PINES => Some(0),
        REEDS => Some(1),
        KNOTS => Some(2),
        _ => None,
    }
}

// A stamped design, parameterised in physical texels so line widths survive
// the 2:1 low-preset reduction. X is periodic; the back seam joins a motif.
// Returns dyed-thread coverage and the satin-stitch ridge above the warp.
fn loom(pattern: usize, x: f32, y: f32) -> (f32, f32) {
    let edge = y.min(1. - y);
    let border = ridge(edge - 0.119, 0.033) + 0.55 * ridge(edge - 0.184, 0.022);
    let border_shadow = ridge(edge - 0.15, 0.034);
    let (art, detail) = match pattern {
        // Four ridgelines, each crowned by a rising sun; lower blue-grey
        // foothills echo the diagonals of the jacket's crossover seam.
        0 => {
            let a = (x * 4. + 0.5).fract() - 0.5;
            let hill = 0.38 + 0.61 * a.abs() - 0.14 * (14. * a).sin().abs();
            let range = ridge(y - hill, 0.069);
            let far = ridge(y - hill - 0.098, 0.037);
            let sun = (a * 1.72).hypot(y - 0.365);
            let disk = ease((0.126 - sun) * 38.);
            let clouds = ridge(y - 0.70 - 0.051 * (a * 31.416).cos(), 0.04);
            let needles = ridge((a * 86. + 16. * y).sin(), 0.8)
                * ease((y - hill) * 17.)
                * ease((0.7 - y) * 14.);
            (
                disk.max(range).max(0.76 * clouds),
                0.71 * far + 0.4 * needles,
            )
        }
        // Overlapping fan shells alternate in two rows. The ribs are
        // drawn from the hinge, not parallel bars painted across the hat.
        1 => {
            let mut shells: f32 = 0.;
            let mut ribs: f32 = 0.;
            for (i, phase) in [0., 0.5].into_iter().enumerate() {
                let a = (x * 8. + phase + 0.5).fract() - 0.5;
                let b = y - 0.637 - i as f32 * 0.30;
                let r = (a * 0.83).hypot(b);
                if i == 0 || r < 0.407 {
                    shells = ridge(r - 0.377, 0.051) + 0.62 * ridge(r - 0.303, 0.027);
                    ribs = ridge((a.atan2(-b) * 6.).sin(), 0.47)
                        * ease((0.286 - r) * 25.)
                        * ease((r - 0.062) * 24.);
                }
            }
            (shells, ribs)
        }
        // Woven mountain knots on a diagonal stole. Each turn tucks
        // under the adjoining cord; alternating red and dark valleys.
        _ => {
            let t = (x * 5. + 0.5).fract() - 0.5;
            let diamond = t.abs() + (y - 0.5).abs() * 1.47;
            let braid = ridge(diamond - 0.463, 0.079) + 0.59 * ridge(diamond - 0.311, 0.046);
            let knot = ease((0.167 - diamond) * 21.);
            (braid.max(knot), ridge(diamond - 0.589, 0.076))
        }
    };
    let field = ease((edge - 0.185) * 19.);
    let main = (field * art).max(border);
    let embroidery = field * detail;
    (
        0.47 * main + 0.22 * embroidery - 0.118 * border_shadow,
        0.16 * main + 0.07 * embroidery - 0.045 * border_shadow,
    )
}

fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
fn ridge(value: f32, width: f32) -> f32 {
    ease(1. - value.abs() / width)
}
fn salt(mut index: u32) -> f32 {
    index = index.wrapping_mul(0x9e3779b1);
    index ^= index >> 16;
    index = index.wrapping_mul(0x85ebca77);
    (index >> 8) as f32 * (1. / 16_777_216.) - 0.5
}
pub(super) fn surface(tag: f32, u: f32, v: f32, divisions: (usize, usize)) -> (Vec2, f32) {
    if let Some(i) = strip(tag) {
        let (top, size) = STRIPS[i];
        let y = (top as f32 + 6. + v * (size - 12) as f32) / (4 * H) as f32;
        return (vec2(0.024 + 0.952 * u, y), PACK);
    }
    let lane = if tag == -31. {
        0
    } else if tag == -32. {
        1
    } else if tag == -27. || tag == -29. {
        2
    } else {
        debug_assert_eq!(tag, -33.);
        3
    };
    // Centre the drop on a full-width piece. Narrow bindings sample a
    // strip near the folded edge, so seam scale matches the garment.
    let thin = divisions.0 < 9 && lane < 2;
    let narrow = divisions.1 <= 5 && lane < 2;
    let sx = if thin {
        (divisions.0 as f32 / 18.).max(0.12)
    } else {
        1.
    };
    let sy = if narrow {
        (divisions.1 as f32 / 11.).max(0.078)
    } else {
        1.
    };
    let x = 0.024 + 0.952 * u * sx;
    let y = 0.022 + if lane == 0 { 0.438 } else { 0.956 } * v * sy;
    (
        vec2(x, (lane as f32 + y) * 0.25),
        if tag == -29. {
            PACKED_IRON
        } else {
            PACK - lane as f32
        },
    )
}
// Keep a conservative alpha floor. A depth-only pass which cannot decode
// the surface still treats all opaque cloth and fittings as opaque.
fn gloss_byte(rough: f32) -> u8 {
    (128. + 127. * rough.clamp(0., 1.)) as u8
}

pub(super) fn weave(source: &Image) -> Image {
    let mut atlas = Image::gen_image_color(W as u16, (4 * H) as u16, WHITE);
    let mut heights = vec![[0u8; 4]; W * H];
    let (sw, sh) = (source.width as usize, source.height as usize);
    for y in 0..H {
        let v = y as f32;
        let row = (y * sh / H) * sw;
        let y_edge = v.min((H - 1 - y) as f32);
        for x in 0..W {
            let u = x as f32;
            let i = y * W + x;
            let x_edge = u.min((W - 1 - x) as f32);
            let nearest = (x_edge - 8.).min(y_edge - 10.);
            let noise = salt(i as u32);
            let pebble = salt((x / 3 + (y / 3) * W) as u32);
            let p = 4 * (row + x * sw / W);
            let sample = &source.bytes[p..p + 3];
            let brocade =
                ((0.28 * sample[0] as f32 + 0.54 * sample[1] as f32 + 0.18 * sample[2] as f32)
                    * 1.94
                    + 95.)
                    .min(255.)
                    / 255.;
            let seam = ridge(nearest - 6., 2.);
            let holes = ridge(nearest - 11., 1.9) * ease(0.43 + 0.78 * (0.74 * (u + v)).cos());
            let seam_shadow = ridge(nearest - 8.4, 2.6);
            let mut put = |lane: usize, g: f32, h: f32, rough: f32| {
                let offset = 4 * (i + lane * W * H);
                atlas.bytes[offset] = (g * 255.) as u8;
                atlas.bytes[offset + 3] = gloss_byte(rough);
                heights[i][lane] = (h * 255.) as u8;
            };
            // Brocade warp, raised twill and wide tension creases. The
            // shade difference across each crease survives mip filtering.
            let arch = (0.013 * v + 0.024 * u).sin();
            let gather = (u * 0.025 + (v * 0.015 + 0.34).sin() * 1.11).cos();
            let warp = v * 0.085
                + 2.81 * arch
                + u * 0.041
                + 1.73 * gather
                + 0.38 * (u * 0.09 - v * 0.011).cos();
            let pull = warp.sin();
            let fold = 0.73 * pull + 0.27 * (warp * 1.82 + 0.79 * gather).sin();
            let pocket = ease((-pull - 0.54) * 2.1) * (0.56 + 0.37 * gather);
            let weave = (1.83 * u + 1.25 * v + 0.33 * arch).sin() * (v * 1.68).cos();
            let stitch = 0.131 * seam + 0.22 * holes - 0.146 * seam_shadow;
            put(
                0,
                0.322 + brocade * 0.641 + 0.052 * fold - 0.085 * pocket
                    + stitch
                    + 0.048 * weave
                    + 0.046 * noise,
                0.35 + 0.19 * brocade + 0.23 * fold + 0.025 * weave + stitch * 0.71 + 0.02 * noise,
                0.94 - 0.19 * brocade + 0.049 * weave + 0.04 * noise,
            );
            if y >= PLAIN {
                let strip = if y < STRIPS[1].0 {
                    0
                } else if y < STRIPS[2].0 {
                    1
                } else {
                    2
                };
                let (start, len) = STRIPS[strip];
                let a = ((u + 0.5) / W as f32 - 0.024).clamp(0., 0.952) / 0.952;
                let b = ((y - start) as f32 - 5.5).clamp(0., (len - 12) as f32) / (len - 12) as f32;
                let (thread, crest) = loom(strip, a, b);
                let nap = 0.034 * weave + 0.041 * noise + 0.057 * fold - 0.057 * pocket;
                put(
                    0,
                    0.29 + 0.27 * brocade + nap + thread,
                    0.47 + 0.08 * fold + 0.021 * weave + crest + 0.015 * noise,
                    0.852 - thread * 0.28 + 0.036 * noise,
                );
            }
            // Waxed hide. Creases and punched stitching remain matte,
            // stretched edges are polished by contact.
            let bend = v * 0.128 + 0.045 * u + 1.1 * (0.028 * u).cos() + 0.31 * arch;
            let crack = ridge(bend.sin() + 0.045 * pebble, 0.188);
            let polish =
                ease((22. - nearest) / 18.) + 0.5 * ridge((u * 0.027 + 0.014 * v).cos(), 0.56);
            let pores = noise * 0.068 + pebble * 0.061;
            put(
                1,
                0.749 + 0.129 * polish + 0.043 * arch - 0.095 * crack + pores + 1.53 * stitch,
                0.52 + 0.11 * bend.sin() - 0.112 * crack + pores + 0.77 * stitch,
                0.69 - 0.143 * polish + 0.132 * crack + 0.11 * noise,
            );
            // Heading and cross-scratches left by hammering a turned ring.
            let hammer = (0.23 * u + 0.21 * arch).sin() * (v * 0.201).cos();
            let scoring = ridge((v * 0.24 + 0.009 * u + 0.2 * arch).cos(), 0.13);
            let nick = ease((noise - 0.44) * 19.);
            put(
                2,
                0.921 + 0.045 * hammer - 0.168 * nick - 0.065 * scoring + 0.084 * noise,
                0.55 + 0.096 * hammer - 0.029 * nick + 0.034 * scoring + noise * 0.022,
                0.415 - 0.076 * hammer + 0.172 * nick + 0.123 * scoring,
            );
            // Strand direction follows the length of the braided panel.
            let flow =
                u + 1.74 * (0.071 * u + v * 0.012).sin() + 0.57 * (u * 0.23 + v * 0.018).cos();
            let strand = (flow * 1.83).cos() * 0.64 + (flow * 0.47).sin() * 0.36;
            put(
                3,
                0.76 + 0.211 * strand + 0.047 * noise,
                0.46 + 0.062 * strand,
                0.61 - 0.107 * strand,
            );
        }
    }
    // Central differences, never sampling an adjacent material band.
    for y in 0..H {
        for x in 0..W {
            let i = y * W + x;
            let prev = i - usize::from(x > 0);
            let next = i + usize::from(x + 1 < W);
            let up = i - W * usize::from(y > 0);
            let down = i + W * usize::from(y + 1 < H);
            for layer in 0..4 {
                let grad = |a: usize, b: usize| {
                    (128. + (heights[a][layer] as f32 - heights[b][layer] as f32) * 0.93) as u8
                };
                let k = 4 * (layer * W * H + i);
                atlas.bytes[k + 1] = grad(prev, next);
                atlas.bytes[k + 2] = grad(up, down);
            }
        }
    }
    atlas
}

// Source face UVs are rotated: x runs from the hairline to the chin.
// Local contrast supplies pore detail; the oilier forehead, bridge and
// cheeks retain their own reflectance. Preserve the matte mouth crease.
pub(super) fn portrait(x: usize, y: usize, src: &[u8], blend: f32) -> u8 {
    let u = x as f32;
    let v = (y as f32 - 258.).abs();
    let spot = |cx: f32, cy: f32, a: f32, b: f32| {
        let dx = (u - cx) / a;
        let dy = (v - cy) / b;
        ease(1. - dx * dx - dy * dy)
    };
    let bridge = spot(216., 0., 69., 31.);
    let cheek = spot(230., 104., 38., 76.);
    let temple = spot(120., 14., 47., 113.);
    let crease = spot(326., 0., 23., 59.);
    let grain = salt((x + 512 * y) as u32);
    let l = (src[0] as f32 + 2. * src[1] as f32 + src[2] as f32) / 1020.;
    let rough = 0.76 - 0.204 * bridge - 0.109 * cheek - 0.143 * temple
        + 0.095 * crease
        + 0.17 * (0.52 - l)
        + 0.085 * grain;
    gloss_byte(0.74 + blend * (rough - 0.74))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pack_preserves_atlas_size_and_opaque_shadow_coverage() {
        let source = Image::from_file_with_format(
            include_bytes!("../../../assets/crane-brocade.jpg"),
            Some(ImageFormat::Jpeg),
        )
        .unwrap();
        let atlas = weave(&source);
        assert_eq!((atlas.width, atlas.height), (384, 2048));
        let mut means = [0.; 4];
        for (i, lane) in atlas.bytes.chunks_exact(W * H * 4).enumerate() {
            let mut count = 0;
            let mut sum = 0u32;
            for texel in lane.chunks_exact(4) {
                assert!(texel[3] >= 128);
                sum += u32::from(texel[3] - 128);
                count += usize::from(texel[1].abs_diff(128) > 3 || texel[2].abs_diff(128) > 3);
            }
            assert!(count > W * H / 8, "lane {i}: relief only at {count} points");
            means[i] = sum as f32 / (127 * W * H) as f32;
        }
        let [cloth, hide, brass, hair] = means;
        assert!(cloth > hide && hide > brass && hair > brass, "{means:?}");
    }

    #[test]
    fn binding_and_full_panels_leave_low_mip_gutters_inside_their_own_lane() {
        for (i, tag) in [-31., -32., -27., -33.].into_iter().enumerate() {
            for dims in [(4, 2), (21, 24)] {
                let (a, ta) = surface(tag, 0., 0., dims);
                let (b, tb) = surface(tag, 1., 1., dims);
                assert_eq!(ta, -56. - i as f32);
                assert_eq!(ta, tb);
                assert!(a.x < b.x && a.y < b.y);
                assert!(a.x * 192. > 4. && (1. - b.x) * 192. > 4.);
                assert!((a.y * 4. - i as f32) * 256. > 4.);
                assert!((1. + i as f32 - b.y * 4.) * 256. > 4.);
            }
        }
    }

    #[test]
    fn school_warps_are_distinct_and_guarded_on_both_presets() {
        let mut last = surface(-31., 1., 1., (26, 18)).0.y;
        let mut seen = Vec::new();
        for tag in [PINES, REEDS, KNOTS] {
            let (top, mat) = surface(tag, 0., 0., (28, 7));
            let (end, _) = surface(tag, 1., 1., (28, 7));
            assert_eq!(mat, PACK);
            assert!((top.y - last) * 1024. >= 5. && end.y > top.y);
            last = end.y;
            let mut sample = Vec::new();
            for row in 0..22 {
                for col in 0..96 {
                    let (thread, relief) =
                        loom(strip(tag).unwrap(), col as f32 / 96., row as f32 / 22.);
                    assert!(thread.is_finite() && relief.is_finite());
                    sample.push(thread > 0.2);
                }
            }
            assert!(sample.iter().filter(|a| **a).count() > 150);
            assert!(!seen.contains(&sample));
            seen.push(sample);
        }
        assert!(last < 0.25);
    }
    #[test]
    fn face_roughness_fades_at_the_patch_seam() {
        let sample = [150, 130, 110];
        assert!(portrait(216, 258, &sample, 1.) < portrait(326, 258, &sample, 1.));
        assert_eq!(
            portrait(216, 258, &sample, 0.),
            portrait(326, 258, &sample, 0.)
        );
    }
}

#[cfg(test)]
#[test]
fn iron_relief_shares_hardware_atlas_without_using_brass_shading() {
    for u in [0., 0.25, 0.7, 1.] {
        for v in [0., 0.5, 1.] {
            let (iron, tag) = surface(-29., u, v, (3, 1));
            let (brass, brass_tag) = surface(-27., u, v, (3, 1));
            assert_eq!(tag, PACKED_IRON);
            assert_ne!(tag, brass_tag);
            assert_eq!(iron, brass);
            assert!((0.50..0.75).contains(&iron.y));
        }
    }
}
