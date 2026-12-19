//! Three bind-space sculpts share a skeleton, motion data and UV layout.
//! Work happens once at load, not in the animation loop. Coefficients are
//! expressed in local mesh units (24 per metre); the head faces +Z.
#[path = "identity_heron_face.rs"]
mod heron_face;
#[path = "identity_heron_hair.rs"]
mod heron_hair;
use super::{SCALE, School};
use macroquad::prelude::*;

fn ramp(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn lobe(t: f32, center: f32, radius: f32) -> f32 {
    ramp(1. - (t - center).abs() / radius)
}
#[derive(Clone, Copy)]
pub(super) struct Rest {
    pub position: Vec3,
    pub normal: Vec3,
}
impl Rest {
    pub fn sculpt(position: Vec3, normal: Vec3, fabric: u8, school: School) -> Self {
        let p = position * SCALE;
        // Keep fingers, boots, blade grips and leg contacts exact.
        if matches!(fabric, 4 | 10 | 11) || (fabric == 0 && p.y < 28.) {
            return Self { position, normal };
        }
        let warp = |q: Vec3| {
            if fabric <= 5 && p.y > 34. {
                face(q, fabric, school)
            } else {
                coat(q, school, fabric)
            }
        };
        // Transform shading normals with the cofactor matrix of the sculpt,
        // so the new planes of the nose, brows and cheek catch the sun.
        let out = warp(p);
        let x = warp(p + Vec3::X * 0.006) - out;
        let y = warp(p + Vec3::Y * 0.006) - out;
        let z = warp(p + Vec3::Z * 0.006) - out;
        let n = y.cross(z) * normal.x + z.cross(x) * normal.y + x.cross(y) * normal.z;
        Self {
            position: out / SCALE,
            normal: n.normalize_or(normal),
        }
    }
}
fn coat(mut p: Vec3, school: School, fabric: u8) -> Vec3 {
    let (chest, waist, hem, flank, cuff) = match school {
        School::JadeBlade => (1.021, 0.943, 0.925, 0.04, 0.05),
        School::MistFan => (0.918, 0.865, 1.15, 0.28, 0.24),
        School::StoneStaff => (1.126, 1.121, 1.068, -0.22, -0.018),
    };
    let x = p.x.abs();
    let collar = ramp((35.7 - p.y) * 0.57);
    let trunk = ramp((8.9 - x) * 0.39);
    let upper = ramp((p.y - 25.) * 0.22);
    let flare = ramp((21. - p.y) / 12.);
    let scale = waist + (chest - waist) * upper + (hem - waist) * flare;
    let edge = ramp((16. - p.y) / 8.);
    let sleeve = (1. - trunk) * ramp((29. - p.y) * 0.21);
    let weight = collar * (trunk + (1. - trunk) * upper);
    let weight = if fabric >= 12 && p.y > 26. {
        weight * ramp((p.x.abs() - 3.9) / 2.) * 0.66
    } else {
        weight
    };
    if fabric == 14 || fabric == 16 {
        let outward = vec3(p.x * 0.72, 0., p.z).normalize_or(Vec3::ZERO);
        let tension = p.y * 3.07 + 0.97 * x + 0.47 * p.z + (p.x * 1.4).sin() * 0.32;
        let ridge = 0.054 * tension.sin() + 0.021 * (tension * 1.71 + 2.73).sin();
        p += outward * ridge;
    }
    p.x *= 1. + (scale - 1.) * weight;
    p.z *= 1. + (scale - 1.) * weight * 0.86;
    p.y -= edge * (1.7 * flank + flank * (p.x * 0.85).sin());
    // The flowing oversleeve and the narrow travelling cuff end on the
    // same wrist. Change the drape, not the motion socket.
    p.y -= sleeve * cuff * 1.18;
    p.z += (p.z - 3.24) * cuff * sleeve;
    p
}

// Skin positions, corneas and the lid/brow overlays share the same orbital
// field. At the seams this is a bind-space deformation, not a second face
// drawn over the original. Widths are measured on the packed courier mesh.
fn anatomy_delta(p: Vec3, fabric: u8, school: School) -> Vec3 {
    let x = p.x.abs();
    let y = p.y;
    let z = p.z;
    let side = p.x.signum();
    let lower = ramp((y - 34.10) / 0.96);
    let anterior = ramp((z - 2.48) / 0.81);
    let orbital = lobe(x, 0.72, 0.64) * lobe(y, 37.95, 0.65) * ramp((z - 2.48) / 0.63);
    let mandible = lobe(x, 1.22, 1.15) * lobe(y, 35.83, 1.25) * lower;
    let malar = lobe(x, 1.30, 0.67) * lobe(y, 37.25, 0.83) * ramp((z - 1.87) / 0.89);
    let (jaw, cheek, submalar, rostrum, nasal_wing, profile, orbital_raise, deviation) =
        match school {
            School::JadeBlade => (-0.04, 0.171, 0.063, 0.141, 0.043, 0.080, 0.016, -0.040),
            School::MistFan => (-0.12, 0.134, 0.025, -0.092, -0.033, -0.053, 0.046, 0.019),
            School::StoneStaff => (0.10, 0.080, 0.063, 0.185, 0.071, 0.115, -0.048, 0.046),
        };
    let mut d = vec3(0., orbital_raise * orbital, -0.035 * orbital);
    if fabric != 0 {
        return if (1..=3).contains(&fabric) {
            d
        } else {
            Vec3::ZERO
        };
    }
    // The zygomatic crest turns under the cheek. Taper its support into
    // the outer skull to avoid a raised, sticker-like ridge in three-quarter view.
    let hollow = lobe(x, 1.25, 0.58) * lobe(y, 36.46, 0.61) * ramp((z - 2.12) / 0.87);
    d.z += cheek * malar - submalar * hollow;
    d.x += side * (jaw * mandible + 0.041 * malar - 0.028 * hollow);

    // The tip and each alar wing are separate volumes. A small deviation
    // pulls the bridge off perfect symmetry; it dies out at the philtrum
    // and doesn't touch either eyeball.
    let bridge = lobe(x, 0., 0.40) * lobe(y, 37.57, 0.80) * anterior;
    let tip = lobe(x, 0.045, 0.40) * lobe(y, 36.98, 0.47) * anterior;
    let wing = lobe(x, 0.28, 0.25) * lobe(y, 36.88, 0.28) * anterior;
    let columella = lobe(x, 0., 0.17) * lobe(y, 36.78, 0.20) * anterior;
    d.x += side * nasal_wing * wing + deviation * (bridge + 0.64 * tip);
    d.z += rostrum * (0.72 * bridge + tip) + (0.048 + nasal_wing * 0.20) * wing;
    d.y -= (0.023 + profile * 0.14) * columella;

    // Lip support, labiomental fold, and lower chin roll. The mouth slit
    // itself doesn't gain depth or widen, and the rear neck stays fixed.
    let chin = lobe(x, 0.22, 0.73) * lobe(y, 35.44, 0.57) * anterior * lower;
    let chin_fold = lobe(x, 0., 0.55) * lobe(y, 35.93, 0.18) * anterior;
    let cupid = lobe(x, 0.15, 0.19) * lobe(y, 36.34, 0.10) * anterior;
    d.z += profile * chin - 0.035 * chin_fold + 0.032 * cupid;

    // Reuse the imported ear loops, but give each the distinct outer
    // helix, inner fork and concha of cartilage rather than a flat flap.
    // All of this fades before the sideburn seam and behind the jaw.
    let cartilage = ear_relief(x, y, z, school);
    d += vec3(side * cartilage.x, cartilage.y, cartilage.z);
    d
}

// Local coordinates describe measured points on the existing VHR helix:
// y increases up the ear; z increases toward the cheek.
fn ear_relief(x: f32, y: f32, z: f32, school: School) -> Vec3 {
    let a = (y - 37.73) / 0.74;
    let b = (z - 0.865 + 0.15 * a) / 0.60;
    let radius = (a * a + b * b).sqrt();
    let scope = ramp((x - 1.57) / 0.37) * ramp((1.25 - radius) * 3.1);
    let rim = lobe(radius, 0.79, 0.31) * ramp((a + 1.13) * 3.8);
    let bowl = lobe(a, 0.03, 0.64) * lobe(b, 0.02, 0.63);
    let fork = lobe(b, -0.21 + 0.32 * a, 0.25) * lobe(a, 0.31, 0.63);
    let tragus = lobe(a, -0.22, 0.29) * lobe(b, 0.57, 0.31);
    let lobe_support = lobe(a, -0.78, 0.32) * lobe(b, 0.19, 0.36);
    let (rim_h, lobe_h) = match school {
        School::JadeBlade => (0.155, 0.073),
        School::MistFan => (0.126, 0.044),
        School::StoneStaff => (0.182, 0.098),
    };
    vec3(
        rim_h * rim - 0.119 * bowl + 0.058 * fork + 0.098 * tragus + lobe_h * lobe_support,
        0.036 * fork - 0.079 * lobe_support,
        -0.062 * rim + 0.041 * tragus,
    ) * scope
}

fn face(mut p: Vec3, fabric: u8, school: School) -> Vec3 {
    if school == School::MistFan {
        return heron_face::sculpt(p, fabric);
    }
    let source = p;
    let x = p.x.abs();
    let side = p.x.signum();
    let y = p.y;
    let z = p.z;
    let mask = ramp((y - 34.) * 0.82);
    let front = ramp((z - 1.10) * 0.63);
    let cheek = lobe(y, 37.29, 0.85) * lobe(x, 1.04, 1.06) * front;
    let jaw = lobe(y, 35.87, 1.65) * mask;
    let chin = lobe(y, 35.39, 0.75) * front;
    let bridge = lobe(x, 0., 0.50) * lobe(y, 37.44, 1.02) * front;
    let brow = lobe(y, 38.25, 0.44) * lobe(x, 0.72, 0.88) * front;
    let nose = lobe(y, 36.94, 0.44) * lobe(x, 0., 0.58) * front;
    let sockets = lobe(y, 37.90, 0.43) * lobe(x, 0.73, 0.78) * front;
    let corner = lobe(y, 36.22, 0.37) * lobe(x, 0.53, 0.51) * front;
    let (width, mandible, jut, ridge, tip, lip, tilt, height, eye_span, arch) = match school {
        School::JadeBlade => (
            0.990, -0.095, 0.113, 0.121, 0.052, 0.020, 0.051, 0.014, 0.037, 0.038,
        ),
        School::MistFan => (
            0.949, -0.121, -0.012, 0.080, -0.028, 0.051, 0.084, 0.020, 0.068, 0.041,
        ),
        School::StoneStaff => (
            1.055, 0.063, 0.149, 0.161, 0.083, -0.021, -0.040, -0.016, -0.008, 0.119,
        ),
    };
    p.x *= 1. + mask * (width - 1.) + mandible * jaw;
    p.x += side * (0.023 * cheek + eye_span * sockets);
    p.z += 0.048 * cheek + ridge * bridge + tip * nose + jut * chin + arch * brow;
    p.y += sockets * (tilt * (x - 0.59) + height * ((y - 37.925) * 5.).clamp(-1., 1.));
    // Sculpt the lower lid as a roll instead of a painted horizontal
    // line. Skin, cornea and lash roots share the same inward bank.
    if fabric != 5 {
        let lid_t = lobe(x, 0.73, 0.64) * ramp((z - 2.88) / 0.42);
        let ridge_y = 37.754 + 0.177 * (x - 0.79).powi(2) - 0.061 * (x - 0.79);
        let roll = lobe(y, ridge_y, 0.19) * lid_t;
        let hood = lobe(y, 38.075 + 0.11 * (x - 0.68).powi(2), 0.19) * lid_t;
        p.y += 0.034 * roll - 0.018 * hood;
        p.z += 0.077 * roll - 0.053 * hood;
    }
    p.y += lip * corner;
    p.y -= jut * chin * 0.8;
    if fabric == 0 {
        // Close the two separate imported lip loops around their actual
        // bind-space rims (lower y=36.16, upper y=36.29), not the fuller
        // outer lip folds. An inward roll on each lip leaves a soft seam.
        let rim = mouth_line(x, p.x, school);
        let seal = lobe(y, 36.224, 0.215) * ramp((0.83 - x) / 0.29) * ramp((z - 3.19) / 0.21);
        p.y -= (y - rim) * 0.97 * seal.sqrt();
        let upper = lobe(y, 36.322, 0.20) * lobe(x, 0., 0.68) * front;
        let lower = lobe(y, 36.025, 0.20) * lobe(x, 0., 0.57) * front;
        p.z -= 0.118 * upper + 0.062 * lower;
        let support = lobe(y, 35.49, 0.70) * lobe(x, 0.32, 0.82) * front;
        let strength = match school {
            School::JadeBlade => 0.145,
            School::MistFan => 0.048,
            School::StoneStaff => 0.177,
        };
        p.z += support * strength;
        p.x += side * support * (strength - 0.063);
        let smile = lobe(x, 0.52, 0.41) * lobe(y, 36.24, 0.38) * front;
        if school == School::MistFan {
            p.y += 0.040 * smile;
        }
    }
    if fabric == 0 {
        // Each face has its own buccal contour: a square shaper on
        // the smith, a high cheekbone on the scholar, a tapered courier.
        let (malar, cradle) = match school {
            School::JadeBlade => (0.088, 0.085),
            School::MistFan => (0.151, 0.102),
            School::StoneStaff => (0.064, 0.048),
        };
        let ramus = lobe(x, 1.36, 0.49) * lobe(y, 35.92, 0.69) * front;
        p.x += side * ramus * cradle;
        p.z += malar * cheek - 0.083 * lobe(x, 0.38, 0.25) * lobe(y, 36.70, 0.39) * front;
        // Break the planar cheek into malar ridge, a gentle depression
        // below, and a narrower chin. Hide skin behind the parted hair.
        p.z += 0.062 * cheek - 0.084 * lobe(y, 36.63, 0.57) * lobe(x, 1.21, 0.54) * front;
        // A shallow plane from the lower orbit toward the cheek, ending
        // away from the lash and cornea seam. Keep bone width, reduce the
        // inflated smooth volume immediately underneath the eye.
        let lower_orbit = lobe(y, 37.31, 0.38) * lobe(x, 0.98, 0.79) * front;
        p.z -= (if school == School::MistFan {
            0.135
        } else {
            0.091
        }) * lower_orbit;
        let temple = lobe(y, 38.04, 0.58) * lobe(x, 1.67, 0.34);
        p.x -= side * 0.061 * temple;
        p.x *= 1. - 0.037 * jaw * lobe(y, 35.59, 0.95);
        let scalp = ramp((y - 38.92) * 1.36);
        p.x *= 1. - 0.053 * scalp;
        p.z -= (p.z - 0.9) * 0.046 * scalp;
        p.y -= 0.09 * scalp;
    }
    if fabric == 3 {
        // Keep the lash roots at the lid edge but shorten the projecting
        // ends, especially the lower fringe. Blink uses these rest points.
        let rim = 37.915 + (x - 0.74) * 0.078;
        let gap = p.y - rim;
        let span = if gap > 0. { 0.111 } else { 0.082 };
        let tip = (gap.abs() - span).max(0.);
        p.y -= gap.signum()
            * tip
            * if school == School::MistFan {
                0.43
            } else {
                0.64
            };
        p.z -= tip * 0.16;
    }
    if fabric == 2 {
        p.y += 0.008 * lobe(x, 0.72, 0.36) - 0.015 * lobe(x, 1.1, 0.22);
        p.y += match school {
            School::MistFan => 0.042 + 0.039 * (x - 0.44),
            School::JadeBlade => 0.037 - 0.034 * (x - 0.53),
            School::StoneStaff => -0.043 + 0.047 * (x - 0.48),
        };
        // Soften the central peaks; taper into short lateral hairs.
        p.y -= 0.064 * lobe(x, 0.83, 0.57) + 0.021 * lobe(x, 0.36, 0.28);
        // The source brows meet in a steep V. Unwind the medial third
        // and ease the angular peak into a continuous, low orbital arch.
        let focus = match school {
            School::StoneStaff => 0.72,
            School::MistFan => 0.97,
            School::JadeBlade => 0.88,
        };
        p.y += focus * (0.054 * ramp((0.86 - x) / 0.65) - 0.034 * lobe(x, 0.94, 0.48))
            + 0.014 * side * lobe(x, 0.77, 0.56);
        p.z += 0.036;
    }
    if fabric == 5 && z < -1.28 {
        let k = ramp((-1.28 - z) * 1.7);
        match school {
            School::MistFan => {
                p.z += (-1.28 - z) * 0.52;
                p.y += (39.19 - y) * 0.34 * k;
            }
            School::JadeBlade => {
                p.y += 1.21 * k;
                p.z -= 0.21 * k;
            }
            School::StoneStaff => {
                p.y -= 0.83 * k;
                p.x *= 1. - 0.14 * k;
            }
        }
    }
    let shape = mature_head(p + anatomy_delta(source, fabric, school), source, fabric);
    if school == School::JadeBlade {
        scout_profile(shape, source, fabric)
    } else {
        shape
    }
}

// Older field Scout: flatter buccal plane, lower set and less pointed
// mandible, stronger nasal profile. Everything at lip/lid depth is
// continuous across the source UV boundaries; the sockets don't move.
fn scout_profile(mut p: Vec3, source: Vec3, fabric: u8) -> Vec3 {
    let x = source.x.abs();
    let y = source.y;
    let z = source.z;
    if fabric == 0 {
        let ramus = lobe(x, 1.36, 0.57) * lobe(y, 35.88, 0.87) * ramp((z - 0.65) / 1.40);
        let chin = lobe(x, 0.06, 0.85) * lobe(y, 35.15, 0.69) * ramp((z - 1.46) * 0.62);
        let cheek = lobe(x, 1.19, 0.63) * lobe(y, 36.62, 0.56) * ramp((z - 1.65) * 0.67);
        let nasal = lobe(x, 0.115, 0.34) * lobe(y, 37.05, 0.68) * ramp((z - 2.7) * 1.3);
        let tip = lobe(x, 0.01, 0.28) * lobe(y, 36.99, 0.38) * ramp((z - 2.80) * 1.0);
        p.x += source.x.signum() * 0.264 * ramus - 0.09 * nasal;
        p.y -= 0.205 * chin + 0.052 * tip;
        p.z += 0.148 * chin + 0.251 * nasal - 0.139 * cheek;
    }
    p
}

// Compress the high cranial vault without scaling the head in its
// entirety. The orbital plane is unchanged, including glasses-free
// cornea and lash geometry. Jaw-to-neck support is added only to skin.
fn mature_head(mut p: Vec3, source: Vec3, fabric: u8) -> Vec3 {
    if matches!(fabric, 0 | 5) {
        let vault = ramp((source.y - 38.60) / 1.95);
        p.y -= 0.40 * vault;
        p.x *= 1. - 0.051 * vault;
        p.z -= 0.105 * vault * ramp((source.z - 0.55) / 2.23);
    }
    if fabric == 0 {
        let jaw_support = lobe(source.y, 35.18, 0.91)
            * ramp((source.x.abs() - 0.62) / 0.87)
            * lobe(source.z, 1.32, 1.42);
        p.x *= 1. + 0.061 * jaw_support;
        p.z -= 0.077 * jaw_support;
    }
    p
}

// The outer corners taper between the naturally unequal upper and
// lower folds. A very small unilateral offset avoids a printed smile.
fn mouth_line(x: f32, dx: f32, school: School) -> f32 {
    let rest = match school {
        School::JadeBlade => (-0.005, 0.047, -0.017),
        School::MistFan => (0.009, 0.062, 0.014),
        School::StoneStaff => (-0.013, 0.028, 0.006),
    };
    36.22 + rest.0 + rest.1 * (x / 0.77).clamp(0., 1.).powi(2) + dx * rest.2
}

// The existing courier atlas occupies the left 1024 columns. Three
// 512-square skin patches at native source resolution share the right
// column. See tools/bake_faces.mjs for pinned CC0 inputs and the recipe.
fn face_texel(uv: Vec2) -> Vec2 {
    uv * vec2(2048., 4096.) - vec2(1536., 800.)
}
pub(super) fn on_face(uv: Vec2) -> bool {
    let p = face_texel(uv);
    p.min_element() > 4. && p.max_element() < 508.
}
pub(super) fn map_uv(uv: Vec2, portrait: bool) -> Vec2 {
    if portrait {
        (face_texel(uv) + vec2(1024., 0.)) / vec2(1536., 2048.)
    } else {
        uv * vec2(2. / 3., 1.)
    }
}
/// The original photographed complexion already has illumination
/// baked in. Neutralise its wide beard/nostril shadow before the game
/// lights it again. Use the aligned clean source only to estimate a
/// target luminance, keeping each original texel's pore detail and hue.
fn portrait_albedo(asset: &[u8], x: usize, y: usize, school: usize) -> [u8; 4] {
    let u = x as f32;
    let v = (y as f32 - 258.).abs();
    let spot = |cx, cy, rx, ry| lobe(u, cx, rx) * lobe(v, cy, ry);
    let idx = (school * 512 * 512 + y * 512 + x) * 4;
    let src = &asset[idx..idx + 4];
    let l = |s: &[u8]| (s[0] as f32 + 2. * s[1] as f32 + s[2] as f32) * 0.25;
    let base = l(src);
    let other = (y * 512 + x) * 4;
    let clean = &asset[other..other + 4];
    let lower = spot(359., 28., 106., 96.) + 0.72 * spot(303., 29., 56., 64.);
    let lips = spot(323., 0., 31., 61.);
    let brow = spot(188., 71., 47., 59.);
    let beard = if school == 2 {
        ((0.83 * lower).clamp(0., 1.) * (l(clean) - base).max(0.) * 0.69)
            + 19.5 * spot(372., 2., 74., 68.)
    } else {
        lower.clamp(0., 1.) * (0.12 * (148. - base).max(0.))
    };
    let light = beard * (1. - 0.74 * lips) + brow * (155. - base).max(0.) * 0.21;
    let light = if school == 2 {
        // Keep the older complexion distinct even under the chin. Use
        // green as the diffuse anchor instead of lifting a red cast.
        light.min((clean[1] as f32 - src[1] as f32 - 9.).max(0.))
    } else {
        light
    };
    let hem = spot(330., 0., 51., 68.) * (1. - 1.6 * lips).max(0.);
    let mix = if school == 1 { 0.16 } else { 0.11 };
    let mut out = [0, 0, 0, src[3]];
    for c in 0..3 {
        let sat = (src[c] as f32 - base) * (1. - mix * hem);
        let albedo = base + sat + light;
        let value = if school == 1 {
            // The original photographed eye openings live on the skin UV,
            // underneath the actual moving lids. Recover only those narrow
            // iris/white bands from adjacent skin, not the broad eye socket.
            let iris = spot(183., 67., 14., 28.) + 0.56 * spot(181., 40., 11., 20.);
            let iris = (iris * 0.54).clamp(0., 0.64);
            let above = 4 * (512 * (512 + y) + x.saturating_sub(19));
            let below = 4 * (512 * (512 + y) + (x + 19).min(511));
            let diffuse = 0.42 * f32::from(asset[above + c]) + 0.58 * f32::from(asset[below + c]);
            let eye_clean = albedo + (diffuse - albedo) * iris;
            // Suppress a baked mid-lip gloss/teeth shine. Geometry now
            // closes the lip contact and lighting alone controls its sheen.
            let mouth = spot(318., 0., 12., 42.) * ramp((base - 112.) / 51.);
            eye_clean + ([116., 76., 71.][c] - eye_clean) * (0.34 * mouth)
        } else {
            albedo
        };
        out[c] = value.round().clamp(0., 255.) as u8;
    }
    out
}

pub(super) fn skin_atlas(body: Image) -> Image {
    let patches = Image::from_file_with_format(
        include_bytes!("../../../assets/courier-faces.jpg"),
        Some(ImageFormat::Jpeg),
    )
    .unwrap();
    assert_eq!((body.width, body.height), (1024, 2048));
    assert_eq!((patches.width, patches.height), (512, 1536));
    let mut atlas = Image::gen_image_color(1536, 2048, WHITE);
    for (dst, src) in atlas
        .bytes
        .chunks_exact_mut(1536 * 4)
        .zip(body.bytes.chunks_exact(1024 * 4))
    {
        dst[..1024 * 4].copy_from_slice(src);
    }
    // The source brow and eyelash masks are thresholded to one bit.
    // Restore local fibre colour instead of leaving solid black bands.
    for y in 1544..1790 {
        for x in 390..891 {
            let off = 4 * (1536 * y + x);
            let pigment = if x < 638 { 1.76 } else { 1.13 };
            let strand = ((x as f32 * 1.192 + y as f32 * 0.92).sin() + 1.) * 0.5;
            for (c, p) in [64., 52., 44.].into_iter().enumerate() {
                let original = atlas.bytes[off + c] as f32;
                atlas.bytes[off + c] =
                    (p * pigment * (0.86 + 0.62 * strand) + original * 0.48) as u8;
            }
        }
    }
    // Keep mask coverage unchanged. The original transparent pixels
    // contain a white matte: bleed dark pigment into that gutter before
    // hardware filtering mixes it with brows, lashes and loose hair.
    for row in atlas.bytes.chunks_exact_mut(1536 * 4) {
        for px in row[..1024 * 4].chunks_exact_mut(4) {
            if px[3] < 16 {
                px[..3].copy_from_slice(&[51, 38, 31]);
            }
        }
    }
    // Match the surrounding lower-resolution skin near the scalp and
    // ears. Keep a four-texel gutter even on the reduced geometry tier.
    for i in 0..patches.bytes.len() / 4 {
        let x = i % 512;
        let y = (i / 512) % 512;
        let src = portrait_albedo(&patches.bytes, x, y, i / (512 * 512));
        let at = 4 * ((i / 512) * 1536 + 1024 + x);
        let base = 4 * ((400 + y / 2) * 1024 + 768 + x / 2);
        let boundary = (x.min(511 - x).min(y.min(511 - y))) as f32;
        let blend = ramp((boundary - 32.) / 74.);
        let gloss = super::relief::portrait(x, y, &src, blend);
        // Move the broad skin lobe toward satin without flattening local
        // pore relief or touching the bound alpha coverage at the UV seam.
        atlas.bytes[at + 3] = gloss.saturating_add((blend * 5.).round() as u8);
        for c in 0..3 {
            let a = body.bytes[base + c] as f32;
            atlas.bytes[at + c] = (a + (src[c] as f32 - a) * blend) as u8;
        }
    }
    atlas
}

pub(super) fn complexion(p: Vec3, school: School) -> Vec3 {
    let x = p.x.abs();
    let front = ramp((p.z - 1.9) / 1.34);
    let y = p.y;
    let eye = lobe(y, 37.97, 0.46) * lobe(x, 0.71, 0.61) * front;
    let cheek = lobe(y, 37.21, 0.76) * lobe(x, 1.03, 0.72) * front;
    let lip = lobe(y, 36.20, 0.23) * lobe(x, 0., 0.74) * front;
    let seam = lobe(y, 36.17, 0.072) * ramp((0.67 - x) / 0.18) * ramp((p.z - 3.10) / 0.21);
    let temples = lobe(x, 1.44, 0.62) * lobe(y, 38.71, 1.35);
    let lower = ramp((36.6 - y) / 1.24) * ramp((y - 34.8) * 2.3);
    let stubble = lower * ramp((x + 0.3) / 0.7) * ramp((p.z - 1.) * 0.93);
    if school == School::MistFan {
        return heron_face::pigment(p, eye, cheek, front);
    }
    let tint = match school {
        School::JadeBlade => vec3(1., 0.985, 0.961) * (1. - 0.082 * stubble),
        School::MistFan => {
            vec3(1., 1., 1.) - vec3(0., 0.041, 0.021) * cheek - vec3(0.04, 0.069, 0.055) * lip
        }
        School::StoneStaff => vec3(0.984, 0.993, 0.998) * (1. - 0.086 * stubble),
    };
    // Occlusion follows the orbital rim and nostril rather than
    // tinting a rectangular patch around both eyes.
    let orbital = lobe(y, 37.70 + 0.23 * (x - 0.77).powi(2), 0.132) * lobe(x, 0.79, 0.53) * front;
    let lid = lobe(y, 38.075 - 0.49 * (x - 0.76).powi(2), 0.089) * lobe(x, 0.79, 0.53) * front;
    let nostril = lobe(y, 36.82 + 0.16 * x, 0.101) * lobe(x, 0.219, 0.123) * front;
    let chin_shadow = lobe(y, 35.875, 0.146) * lobe(x, 0., 0.519) * front;
    let grooved = lobe(y, 36.5, 0.25) * lobe(x, 0.0, 0.155) * front;
    let fold = lobe(x, 0.47 + (36.81 - y) * 0.51, 0.16) * lobe(y, 36.47, 0.52) * front;
    let rim = lobe(x, 1.46, 0.47) * lobe(y, 36.45, 1.25) * front;
    let concha = lobe(x, 1.92, 0.41) * lobe(y, 37.66, 0.43) * lobe(p.z, 0.86, 0.45);
    let rim_warmth = lobe(x, 1.97, 0.27) * lobe(y, 38.14, 0.61) * lobe(p.z, 0.61, 0.53);
    let cartilage_tone =
        Vec3::ONE - vec3(0.032, 0.094, 0.116) * concha - vec3(0., 0.036, 0.050) * rim_warmth;
    tint * cartilage_tone
        * (1.
            - 0.076 * eye
            - 0.17 * temples
            - 0.30 * seam
            - 0.049 * orbital
            - 0.085 * lid
            - 0.183 * nostril
            - 0.072 * chin_shadow
            - 0.073 * grooved
            - 0.065 * fold
            - 0.12 * rim)
}

// A planar projection over each cornea keeps the pupil circular on the
// reduced LOD. The two eyes share one small runtime material.
pub(super) fn cornea(p: Vec3) -> Vec2 {
    let c = vec2(p.x.signum() * 0.735, 37.934);
    (p.truncate() - c) / 0.85 + Vec2::splat(0.5)
}
pub(super) fn iris() -> Image {
    let mut map = Image::gen_image_color(128, 128, WHITE);
    for y in 0..128 {
        for x in 0..128 {
            let p = vec2(x as f32 - 63.5, y as f32 - 63.5) / 22.8;
            let r = p.length();
            let a = p.y.atan2(p.x);
            let inner = vec3(0.391, 0.286, 0.219);
            let fiber = 0.032 * (a * 41. + r * 3.9).sin()
                + 0.025 * (a * 73. - r * 5.).cos()
                + 0.046 * (a * 19. + r * 1.6).sin();
            let mut c = inner * (0.93 + p.y * 0.12 + fiber) - Vec3::splat(r * 0.155);
            c = c.lerp(vec3(0.048, 0.036, 0.033), ramp((0.46 - r) * 14.));
            c = c.lerp(vec3(0.097, 0.073, 0.062), ramp((r - 0.76) * 5.));
            let corner = ramp((p.x.abs() - 1.34) * 1.1);
            let white = vec3(0.693, 0.661 - 0.079 * corner, 0.644 - 0.069 * corner)
                * (1. - 0.23 * ramp((r - 1.) * 0.65));
            c = c.lerp(white, ramp((r - 0.968) * 10.));
            c *= 1. - 0.25 * ramp((p.y + 0.16) * 1.29);
            // Do not paint a second catchlight into the texture.
            // The camera-relative corneal reflection belongs to lighting.
            map.set_pixel(x, y, Color::new(c.x, c.y, c.z, 1.));
        }
    }
    map
}

// Cross-sections along an authored cubic, with stable transported axes.
// Built once per preset. Loose ends move slightly relative to the root,
// anchored at the head socket so a recoil never leaves accessories behind.
pub(super) struct Locks {
    mesh: Mesh,
    rest: Vec<(Vec3, Vec3, f32)>,
    low: bool,
}
const EBONY: Vec3 = vec3(0.105, 0.085, 0.082);
const ASH: Vec3 = vec3(0.177, 0.147, 0.13);
const HAIR: f32 = -33.;
const SILK: f32 = -31.;
impl Locks {
    pub fn new(school: School, low: bool) -> Self {
        let mut ret = Self {
            mesh: Mesh {
                vertices: Vec::new(),
                indices: Vec::new(),
                texture: None,
            },
            rest: vec![],
            low,
        };
        match school {
            School::JadeBlade => ret.jade(),
            School::MistFan => ret.heron_bob(),
            School::StoneStaff => ret.stone(),
        }
        ret.flyaways(school);
        debug_assert!(ret.mesh.indices.len() < 3600);
        ret
    }
    fn lock(&mut self, path: [Vec3; 4], radius: f32, color: Vec3) {
        self.cord(path, radius, 0.009, color, HAIR, 0.);
    }
    fn cord(
        &mut self,
        [a, b, c, d]: [Vec3; 4],
        start: f32,
        end: f32,
        color: Vec3,
        tag: f32,
        give: f32,
    ) {
        let (steps, sides) = if self.low {
            if start < 0.22 || tag != HAIR {
                (3, 4)
            } else {
                (4, 4)
            }
        } else if start < 0.22 || tag != HAIR {
            (6, 4)
        } else {
            (7, 6)
        };
        let mut frame = (b - a).normalize_or(Vec3::Y).any_orthonormal_vector();
        let base = self.mesh.vertices.len() as u16;
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let ab = a.lerp(b, t);
            let bc = b.lerp(c, t);
            let cd = c.lerp(d, t);
            let left = ab.lerp(bc, t);
            let right = bc.lerp(cd, t);
            let tangent = (right - left).normalize_or(Vec3::Y);
            let binormal = tangent.cross(frame).normalize_or(Vec3::Z);
            frame = binormal.cross(tangent).normalize_or(Vec3::X);
            let center = left.lerp(right, t);
            let root = if tag == HAIR && a.y < 38.4 && give == 0. {
                0.13 + 0.87 * ramp(t * 3.8)
            } else {
                1.
            };
            let r = (start + (end - start) * t.powf(1.62)) * root;
            for j in 0..sides {
                let (sin, cos) = (std::f32::consts::TAU * j as f32 / sides as f32).sin_cos();
                let n = (frame * cos + binormal * sin).normalize_or(Vec3::Z);
                let tuft = if tag == HAIR {
                    1. + 0.073 * (7.0 * t + 2.3 * j as f32).sin()
                } else {
                    1.
                };
                let p = center + tuft * r * (frame * cos + binormal * sin * 0.75);
                let sheen = if tag == HAIR {
                    [0.82, 1.22, 0.95, 1.12, 0.80, 1.03][j as usize]
                } else {
                    1.
                };
                let col =
                    color * (sheen * (0.87 + 0.12 * t)) * if tag == HAIR { 1.97 } else { 0.77 };
                let uv = if tag == HAIR {
                    vec2(0.02 + 0.95 * (j % 2) as f32, 0.03 + 0.91 * t)
                } else {
                    vec2(0.5, 0.992)
                };
                let mut v = Vertex::new2(p, uv, Color::new(col.x, col.y, col.z, 1.));
                v.normal = n.extend(tag);
                self.mesh.vertices.push(v);
                self.rest.push((p, n, give * t * t));
                if i != 0 {
                    let l = base + (i - 1) * sides + j;
                    let k = base + (i - 1) * sides + (j + 1) % sides;
                    self.mesh.indices.extend_from_slice(&[
                        l,
                        k,
                        k + sides,
                        l,
                        k + sides,
                        l + sides,
                    ]);
                }
            }
        }
    }
    // Fine longitudinal sheets beside each primary lock. They share the
    // transported head frame and fibre material and require no extra draw.
    fn flyaways(&mut self, school: School) {
        if self.low || school != School::StoneStaff {
            return; // Mist has integrated hair ends; Jade wears a fitted cap.
        }
        for side in [-1.0, 1.0] {
            let point = |x: f32, y, z| vec3(side * x, y, z);
            for strand in 0..4 {
                let t = strand as f32 * 0.25;
                self.wisp(
                    [
                        point(0.11 + 0.4 * t, 35.81, 3.38),
                        point(0.14 + 0.47 * t, 35.57, 3.77),
                        point(0.13 + 0.43 * t, 35.1, 3.82),
                        point(0.02 + 0.17 * t, 34.73 + t * 0.38, 3.85),
                    ],
                    0.046,
                    ASH * (0.69 + 0.59 * t),
                );
            }
        }
    }
    fn wisp(&mut self, [a, b, c, d]: [Vec3; 4], width: f32, dye: Vec3) {
        let steps = if self.low { 4 } else { 6 };
        let base = self.mesh.vertices.len() as u16;
        for j in 0..=steps {
            let t = j as f32 / steps as f32;
            let center = b.lerp(c, t);
            let left = a.lerp(b, t).lerp(center, t);
            let right = center.lerp(c.lerp(d, t), t);
            let tangent = (right - left).normalize_or(Vec3::Y);
            let n = vec3(d.x * 0.17, 0., 1.).normalize();
            let side = tangent.cross(n).normalize_or(Vec3::X);
            for sign in [-1., 1.] {
                let p = left.lerp(right, t) + side * (width * (1. - t * 0.96) * sign);
                let mut vertex = Vertex::new2(
                    p,
                    vec2(0.5 + 0.091 * sign, 0.06 + 0.86 * t),
                    Color::new(dye.x, dye.y, dye.z, 1.),
                );
                vertex.normal = n.extend(HAIR);
                self.mesh.vertices.push(vertex);
                self.rest.push((p, n, 0.));
            }
            if j > 0 {
                let k = base + 2 * (j - 1);
                self.mesh
                    .indices
                    .extend_from_slice(&[k, k + 1, k + 2, k + 1, k + 3, k + 2]);
            }
        }
    }
    fn jade(&mut self) {
        // Low sideburn wedges emerge from the cloth and stop beside the
        // ear. A split headwrap tie lives behind the silhouette.
        for side in [-1., 1.] {
            let p = |x: f32, y, z| vec3(x * side, y, z);
            self.lock(
                [
                    p(1.83, 39.02, 1.83),
                    p(2.16, 38.71, 1.91),
                    p(2.09, 38.08, 1.94),
                    p(1.96, 37.03 + side * 0.09, 1.93),
                ],
                0.248,
                EBONY,
            );
            self.lock(
                [
                    p(1.97, 38.80, 1.20),
                    p(2.16, 38.17, 1.15),
                    p(2.07, 37.82, 0.82),
                    p(1.93, 37.88, 0.47),
                ],
                0.142,
                EBONY * 1.12,
            );
        }
    }
    fn stone(&mut self) {
        // Folded linen scholar's cap, open across temples. A raised
        // central ridge spans from the brow to the crown gathering.
        let dome = |u: f32, v: f32| {
            let a = (u - 0.50) * std::f32::consts::TAU;
            let fullness = (a * 2.).cos().powi(2) * 0.12;
            let crown = 1. - 0.975 * v.powf(3.5);
            let brim = 0.43 * a.cos() + 0.13 * (a * 3.).cos();
            let p = vec3(
                (2.52 + fullness) * crown * a.sin(),
                38.93 + brim * (1. - v) + 3.29 * v,
                0.57 - 0.38 * v + (3.11 + fullness) * crown * a.cos(),
            );
            let n = vec3(a.sin(), 0.1 + v * 1.46, a.cos()).normalize();
            (p, n)
        };
        let segments = if self.low { 12 } else { 16 };
        let first = self.mesh.vertices.len() as u16;
        for row in 0..=4 {
            for i in 0..=segments {
                let u = i as f32 / segments as f32;
                let v = row as f32 / 4.;
                let (p, n) = dome(u, v);
                let col = if row == 0 {
                    vec3(0.47, 0.34, 0.24)
                } else {
                    vec3(0.25, 0.21, 0.31) * (1. + 0.13 * (u * 38.).cos())
                };
                let mut vert =
                    Vertex::new2(p, vec2(0.5, 0.99), Color::new(col.x, col.y, col.z, 1.));
                vert.normal = n.extend(SILK);
                self.mesh.vertices.push(vert);
                self.rest.push((p, n, 0.));
                if row > 0 && i > 0 {
                    let c = first + row * (segments + 1) + i;
                    let d = c - segments - 1;
                    self.mesh.indices.extend([d - 1, c - 1, d, d, c - 1, c]);
                }
            }
        }

        // Temple grey, short whiskers, split beard and swept brows. Moustache
        // tips taper independently and follow the head, not the torso.
        for side in [-1.0f32, 1.] {
            let p = |x: f32, y, z| vec3(x * side, y, z);
            self.lock(
                [
                    p(1.72, 39.07, 1.67),
                    p(2.07, 38.79, 1.87),
                    p(2.02, 37.77, 1.92),
                    p(1.95, 36.78, 1.92),
                ],
                0.30,
                ASH,
            );
            self.lock(
                [
                    p(1.79, 38.85, 1.94),
                    p(1.92, 38.20, 2.01),
                    p(1.94, 38.04, 1.98),
                    p(1.92, 37.52, 2.14),
                ],
                0.105,
                vec3(0.44, 0.41, 0.39),
            );
            // Keep a broken lower edge rather than a single solid point.
            // The base is the short stubble in this school's own skin tile.
            let count = if self.low { 6 } else { 12 };
            for strand in 0..count {
                let t = (strand as f32 + 0.09) / count as f32;
                let variation = (strand as f32 * 11.49 + side).cos();
                let x = t * 0.97;
                let width = if self.low { 0.155 } else { 0.105 };
                let ash = vec3(0.39, 0.36, 0.34) * (1.03 + 0.28 * variation + 0.19 * t);
                self.wisp(
                    [
                        p(x, 35.95 + 0.16 * t + 0.086 * variation, 3.31 - 0.28 * t),
                        p(x, 35.51 + 0.27 * t, 3.75 - 0.3 * t),
                        p(x * 0.94, 34.41 + 0.42 * t, 3.84 - 0.33 * t),
                        p(
                            x * 0.74 + 0.082 * variation,
                            33.00 + t * 1.10 + 0.161 * variation,
                            3.65 - 0.35 * t,
                        ),
                    ],
                    width,
                    ash,
                );
            }
            let count = if self.low { 4 } else { 9 };
            for strand in 0..count {
                let t = strand as f32 / count as f32;
                let x = 0.048 + 0.26 * t;
                self.wisp(
                    [
                        p(x, 36.57 - t * 0.095, 3.606 + 0.037 * (t * 11.).sin()),
                        p(0.061 + t * 0.32, 36.35 + t * 0.13, 3.79 - t * 0.146),
                        p(0.52 + t * 0.31, 36.26, 3.49 - t * 0.11),
                        p(0.66 + 0.22 * t, 36.01 - 0.14 * t, 3.39 - t * 0.16),
                    ],
                    if self.low { 0.076 } else { 0.044 },
                    ASH * (1.93 - 0.48 * t + 0.19 * (t * 32.).sin()),
                );
            }
        }
    }
    pub fn texture(&mut self, strands: &Texture2D) {
        self.mesh.texture = Some(strands.clone());
    }
    pub fn draw(&mut self, head: Mat4, time: f32, stride: f32) {
        let sway = vec3(
            0.22 * (time * 2.1).sin() + 0.58 * stride * (time * 7.1).sin(),
            0.39 * stride,
            -0.38 * stride,
        );
        for (v, (p, n, loose)) in self.mesh.vertices.iter_mut().zip(&self.rest) {
            v.position = head.transform_point3((*p + sway * *loose) / SCALE) * SCALE;
            v.normal = head.transform_vector3(*n).extend(v.normal.w);
        }
        draw_mesh(&self.mesh);
    }
}

// Repeating ridges run along the growth direction. Leave the last rows
// white so silk cords can share this one draw and one small material.
pub(super) fn fibers() -> Image {
    let mut map = Image::gen_image_color(128, 128, WHITE);
    for y in 0..122 {
        for x in 0..128 {
            let v = y as f32 / 128.;
            let u = x as f32 / 128. + 0.029 * (v * 7.1).sin();
            let groove = (u * 99.).sin() * 0.19
                + (u * 215. + v * 2.1).sin() * 0.10
                + (u * 31. + v * 1.7).cos() * 0.09;
            let c = (0.72 + groove + 0.13 * (v * 10.1 + u * 4.).sin()).clamp(0.32, 1.);
            map.set_pixel(x, y, Color::new(c, c, c, 1.));
        }
    }
    map
}

// Each avatar already supplies its own idle phase. Close fast and open
// more slowly, leaving a long interval for the normal pose.
pub(super) fn gaze(time: f32, engaged: bool) -> Vec2 {
    // Hold, make a short saccade, settle. Exertion centers the gaze.
    let t = time.rem_euclid(6.93);
    let glance = |a: f32, b: f32| ramp((t - a) * 10.) * ramp((b - t) * 9.);
    let offset =
        vec2(0.043, 0.009) * glance(1.26, 2.78) + vec2(-0.036, -0.018) * glance(4.37, 5.22);
    offset * if engaged { 0.1 } else { 1. }
}
pub(super) fn blink(time: f32) -> f32 {
    let age = (time - 2.71).rem_euclid(4.17);
    ramp(age / 0.057) * ramp((0.164 - age) / 0.10)
}
pub(super) fn lid_offset(p: Vec3, fabric: u8) -> Vec3 {
    let x = p.x.abs();
    let line = 37.865 + 0.07 * (x - 0.69);
    let near = ramp((0.57 - (x - 0.74).abs()) / 0.20)
        * ramp((p.z - 2.70) / 0.27)
        * ramp((0.43 - (p.y - 37.91).abs()) / 0.21);
    let offset = match fabric {
        // Recess the cornea as the lids close to prevent a white
        // highlight poking through a low-detail lid at sharp angles.
        1 => vec3(0., (line - p.y) * 0.81, -0.167),
        0 => vec3(0., (line - p.y) * 0.989, 0.039) * near,
        3 => vec3(0., (line - p.y) * 0.923, 0.048) * near,
        _ => Vec3::ZERO,
    };
    offset / SCALE
}

// Evaluate once in bind space; each eyelid uses the matching deformed
// eye opening as its start, including the lower lid's actual contact rim.
pub(super) fn heron_lid_offset(p: Vec3, fabric: u8) -> Vec3 {
    let close = lid_offset(p, fabric);
    if close == Vec3::ZERO {
        return close;
    }
    let end = p + close * SCALE;
    (heron_face::sculpt(end, fabric) - heron_face::sculpt(p, fabric)) / SCALE
}

pub(super) fn heron_iris_offset(uv: Vec2) -> Vec2 {
    (uv - Vec2::splat(0.5)) * 0.94 + Vec2::splat(0.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scout_reshapes_the_jaw_and_nose_without_moving_contact_rims() {
        for fabric in 0..=5 {
            for p in [vec3(0.73, 37.95, 3.25), vec3(0., 36.21, 3.42)] {
                assert_eq!(scout_profile(p, p, fabric), p);
            }
        }
        let jaw = vec3(1.36, 35.88, 2.15);
        let nose = vec3(0.12, 37.05, 3.83);
        assert!(scout_profile(jaw, jaw, 0).x - jaw.x > 0.25);
        assert!(scout_profile(nose, nose, 0).z - nose.z > 0.2);
    }

    #[test]
    fn mature_cranium_leaves_lids_and_lip_contacts_still() {
        for p in [vec3(0.73, 37.95, 3.28), vec3(0., 36.21, 3.4)] {
            for fabric in 0..=5 {
                assert_eq!(mature_head(p, p, fabric), p);
            }
        }
        let vault = vec3(1.48, 40.78, 1.21);
        let skin = mature_head(vault, vault, 0);
        assert_eq!(skin, mature_head(vault, vault, 5));
        assert!(vault.y - skin.y > 0.37 && skin.x < vault.x);
        let eyes = iris();
        assert!(
            eyes.bytes
                .chunks_exact(4)
                .all(|p| p[0] <= 177 && p[3] == 255)
        );
    }

    #[test]
    fn sculpt_keeps_orbital_overlays_coherent_and_profiles_distinct() {
        let eye = vec3(0.73, 37.95, 3.28);
        let nose = vec3(0.08, 37.01, 3.78);
        let chin = vec3(0.25, 35.42, 3.3);
        for school in School::ALL {
            let overlay = anatomy_delta(eye, 1, school);
            let skin = anatomy_delta(eye, 0, school);
            assert!(skin.distance(overlay) < 0.028);
            assert_eq!(anatomy_delta(eye, 5, school), Vec3::ZERO);
            for fabric in 0..=5 {
                for d in [-1., 0., 1.] {
                    for z in 0..22 {
                        for y in 0..31 {
                            for x in 0..10 {
                                let p = vec3(
                                    d * x as f32 * 0.23,
                                    34. + y as f32 * 0.22,
                                    z as f32 * 0.25 - 1.5,
                                );
                                let v = anatomy_delta(p, fabric, school);
                                assert!(v.is_finite() && v.length() < 0.33);
                                let q = anatomy_delta(p + Vec3::Y * 0.01, fabric, school);
                                assert!(q.distance(v) < 0.025);
                            }
                        }
                    }
                }
            }
        }
        let z = |p, school| anatomy_delta(p, 0, school).z;
        assert!(z(nose, School::StoneStaff) - z(nose, School::MistFan) > 0.19);
        assert!(z(chin, School::StoneStaff) - z(chin, School::MistFan) > 0.10);
    }
    #[test]
    fn imported_open_mouth_rims_close_without_moving_nose_or_contacts() {
        let low = vec3(0., 36.162, 3.466);
        let high = vec3(0., 36.285, 3.382);
        for school in School::ALL {
            let a = face(low, 0, school);
            let b = face(high, 0, school);
            assert!(
                (0.0..0.056).contains(&(b.y - a.y)),
                "{school:?}: {a:?} {b:?}"
            );
            assert!(a.z > 3.18 && b.z > 3.18);
            let hand = vec3(0.42, 0.8, 0.14);
            let rest = Rest::sculpt(hand, Vec3::Y, 0, school);
            assert_eq!(rest.position, hand);
            assert_eq!(rest.normal, Vec3::Y);
        }
    }

    #[test]
    fn local_delighting_preserves_forehead_texels_and_facial_hair_tone() {
        let patches = Image::from_file_with_format(
            include_bytes!("../../../assets/courier-faces.jpg"),
            Some(ImageFormat::Jpeg),
        )
        .unwrap();
        let texel = |x, y, school| {
            let i = ((school * 512 + y) * 512 + x) * 4;
            let raw: [u8; 4] = patches.bytes[i..i + 4].try_into().unwrap();
            (raw, portrait_albedo(&patches.bytes, x, y, school))
        };
        for school in 0..3 {
            let (raw, adj) = texel(32, 258, school);
            assert_eq!(raw, adj);
        }
        let (raw, adj) = texel(372, 258, 2);
        let (young, _) = texel(372, 258, 0);
        assert!(adj[1] > raw[1] + 10);
        assert!(adj[1] < young[1], "do not bleach the older skin tone");
        assert_eq!(raw[3], adj[3]);
    }

    #[test]
    fn ear_cartilage_has_a_recessed_bowl_and_preserves_the_temple_seam() {
        for school in School::ALL {
            let rim = ear_relief(1.98, 38.28, 0.76, school);
            let bowl = ear_relief(1.98, 37.75, 0.88, school);
            assert!(
                rim.x > 0.05 && bowl.x < -0.025,
                "{school:?}: {rim:?}, {bowl:?}"
            );
            assert_eq!(ear_relief(1.49, 37.75, 0.88, school), Vec3::ZERO);
            assert_eq!(ear_relief(1.98, 38.8, 0.86, school), Vec3::ZERO);
        }
    }

    #[test]
    fn identity_materials_and_hair_stay_bounded() {
        for low in [false, true] {
            for school in School::ALL {
                let hair = Locks::new(school, low);
                assert!(hair.mesh.indices.len() <= if low { 1400 } else { 3600 });
                assert_eq!(hair.mesh.vertices.len(), hair.rest.len());
                assert!(
                    hair.mesh
                        .indices
                        .iter()
                        .all(|i| (*i as usize) < hair.rest.len())
                );
                for (p, n, give) in &hair.rest {
                    assert!(p.is_finite() && p.length() < 45.);
                    assert!(n.is_normalized());
                    assert!((0.0..=1.0).contains(give));
                }
            }
        }
        assert_eq!(iris().bytes.len(), 128 * 128 * 4);
        assert_eq!(fibers().bytes.len(), 128 * 128 * 4);
    }
    #[test]
    fn focal_changes_settle_and_dampen_when_engaged() {
        assert_eq!(gaze(0., false), gaze(6.93, false));
        assert!(gaze(1.5, false).x > 0.03);
        assert!(gaze(4.5, false).x < -0.03);
        for i in -700..700 {
            let age = i as f32 * 0.01;
            assert!(gaze(age, false).length() < 0.046);
            assert!(gaze(age, true).length() < 0.005);
            assert!(gaze(age, false).distance(gaze(age + 0.01, false)) < 0.007);
        }
    }
    #[test]
    fn lids_close_without_moving_the_hairline() {
        assert_eq!(blink(0.62), 0.);
        assert!(blink(2.77) > 0.99);
        assert_eq!(blink(2.9), 0.);
        let p = vec3(0.74, 38.01, 3.35);
        let o = lid_offset(p, 0);
        assert!(((p + o * SCALE).y - 37.865).abs() < 0.01);
        assert_eq!(lid_offset(p, 5), Vec3::ZERO);
        assert_eq!(lid_offset(vec3(0., 36.2, 3.55), 0), Vec3::ZERO);
    }
}
