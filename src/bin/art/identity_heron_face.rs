//! Bind-space sculpt for the Heron Archer. The brow, socket, cornea and
//! skin share one coordinate field; the cloth fit and original UV islands
//! remain independent. Sculpting runs at asset load, not per frame.
use super::{School, ear_relief, lobe, mature_head, ramp};
use macroquad::prelude::*;

pub(super) fn sculpt(p: Vec3, fabric: u8) -> Vec3 {
    let x = p.x.abs();
    let y = p.y;
    let z = p.z;
    let side = p.x.signum();
    let forward = ramp((z - 2.42) / 0.72);
    let mut q = mature_head(p, p, fabric);

    if fabric <= 3 {
        // Flatten the imported round opening into a gentle almond. Inner
        // and outer canthi retain their coordinates; the cornea and
        // lid roots follow the same cage. Not an eyeliner stripe.
        let lid_weight = lobe(x, 0.70, 0.68) * lobe(y, 37.92, 0.71) * forward;
        let axis = 37.905 + 0.070 * (x - 0.63);
        let aperture = y - axis;
        q.y -= aperture * lid_weight * if aperture > 0. { 0.28 } else { 0.18 };
        q.y += lid_weight * 0.014 * side;
        q.z -= 0.041 * lid_weight;
        if fabric == 3 {
            // Tuck the broad lower lash ribbon into its own fold and
            // turn the upper fringe close to the lid, never over the iris.
            let lower = ramp((axis - y + 0.021) / 0.12);
            q.z -= 0.042 * lower * lid_weight;
            q.y += 0.026 * lower * lid_weight;
        }
    }

    if fabric == 2 {
        let arch = lobe(x, 0.88, 0.62);
        let medial = lobe(x, 0.35, 0.38);
        q.y = 38.17 + (q.y - 38.17) * 0.86 + 0.051 * arch + 0.063 * medial - 0.027 * side * arch;
        q.z -= 0.026 * arch;
        return q;
    }
    if fabric != 0 {
        return q;
    }

    // High malar plane, a shallow buccal hollow, and a shorter, narrower
    // jaw that eases into the neck instead of forming a pointed V.
    let side_face = ramp((z - 0.32) / 1.75);
    let cheek = lobe(x, 1.03, 0.74) * lobe(y, 37.20, 0.81) * side_face;
    let hollow = lobe(x, 1.12, 0.65) * lobe(y, 36.42, 0.64) * side_face;
    let jaw = lobe(x, 1.29, 0.92) * lobe(y, 35.87, 1.34) * side_face;
    let chin = lobe(x, 0.06, 0.72) * lobe(y, 35.21, 0.69) * forward;
    q.x += side * (0.025 * cheek - 0.041 * hollow - 0.178 * jaw);
    q.y += 0.050 * cheek + 0.118 * chin;
    q.z += 0.074 * cheek - 0.079 * hollow - 0.060 * chin;

    // The thin tear rim rolls out from skin, and the fold above sits
    // slightly behind it. Keeping both smooth means sunlight finds each
    // shape with no second billboard/decal over moving eyelids.
    let span = lobe(x, 0.74, 0.55) * forward;
    let tear_line = 37.760 + 0.176 * (x - 0.76).powi(2) + 0.034 * (x - 0.6);
    let upper_line = 38.054 - 0.199 * (x - 0.72).powi(2);
    let low_roll = lobe(y, tear_line, 0.153) * span;
    let hood = lobe(y, upper_line, 0.166) * span;
    let crease = lobe(y, upper_line + 0.078, 0.131) * span;
    let under = lobe(y, tear_line - 0.21, 0.21) * span;
    q.z += 0.024 * low_roll + 0.037 * hood - 0.027 * crease - 0.043 * under;
    q.y += 0.016 * low_roll;
    let brow_cushion = lobe(y, 38.28, 0.36) * lobe(x, 0.83, 0.66) * forward;
    q.z += 0.038 * brow_cushion;

    let nose_tip = lobe(x, 0.02, 0.47) * lobe(y, 37.04, 0.40) * forward;
    let bridge = lobe(x, 0.02, 0.38) * lobe(y, 37.60, 0.62) * forward;
    let wing = lobe(x, 0.27, 0.22) * lobe(y, 36.84, 0.30) * forward;
    let columella = lobe(x, 0., 0.16) * lobe(y, 36.76, 0.22) * forward;
    q.z -= 0.111 * nose_tip + 0.040 * wing;
    q.z += 0.026 * bridge;
    q.y += 0.042 * nose_tip - 0.017 * columella;
    q.x -= side * 0.032 * wing;

    // Keep closed-mouth geometry closed on both LODs. The lower lip is
    // gently convex; the thin upper rim and larger corners don't project
    // like two separate tubes when the character is in profile.
    let center = 36.219 + 0.039 * (x / 0.77).clamp(0., 1.).powi(2) + 0.013 * p.x;
    let seal = lobe(y, 36.224, 0.224) * ramp((0.78 - x) / 0.25) * ramp((z - 3.16) / 0.22);
    q.y -= (q.y - center) * 0.962 * seal.sqrt();
    let upper_lip = lobe(y, 36.327, 0.22) * lobe(x, 0., 0.72) * forward;
    let low_lip = lobe(y, 36.055, 0.19) * lobe(x, 0.08, 0.66) * forward;
    let philtrum = lobe(y, 36.48, 0.16) * lobe(x, 0.14, 0.12) * forward;
    let corners = lobe(y, 36.24, 0.29) * lobe(x, 0.60, 0.24) * forward;
    q.z -= 0.105 * upper_lip + 0.041 * low_lip + 0.047 * corners;
    q.z += 0.033 * philtrum;

    let ear = ear_relief(x, y, z, School::MistFan);
    q + vec3(ear.x * side, ear.y, ear.z)
}

pub(super) fn pigment(p: Vec3, eye: f32, cheek: f32, front: f32) -> Vec3 {
    let x = p.x.abs();
    let y = p.y;
    let lip = lobe(y, 36.195, 0.234) * lobe(x, 0., 0.71) * front;
    let crease = lobe(y, 36.218 + 0.039 * (x / 0.77).powi(2), 0.090)
        * ramp((0.61 - x) / 0.22)
        * ramp((p.z - 3.13) / 0.22);
    let tear = lobe(y, 37.757 + 0.176 * (x - 0.76).powi(2), 0.106) * lobe(x, 0.73, 0.59) * front;
    let upper_fold =
        lobe(y, 38.11 - 0.18 * (x - 0.73).powi(2), 0.094) * lobe(x, 0.76, 0.55) * front;
    let tear_well = lobe(x, 0.235, 0.179) * lobe(y, 37.84, 0.126) * front;
    let nostril = lobe(y, 36.83 + 0.153 * x, 0.11) * lobe(x, 0.218, 0.125) * front;
    let lower = lobe(y, 35.86, 0.171) * lobe(x, 0., 0.55) * front;
    Vec3::ONE
        - vec3(0.020, 0.046, 0.047) * cheek
        - vec3(0.029, 0.068, 0.075) * lip
        - vec3(0.156, 0.236, 0.233) * crease
        - vec3(0.029, 0.045, 0.061) * eye
        - vec3(0.018, 0.043, 0.054) * tear_well
        - vec3(0.014, 0.035, 0.045) * tear
        - vec3(0.037, 0.071, 0.08) * upper_fold
        - Vec3::splat(0.138 * nostril + 0.055 * lower)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn archer_bind_mesh_has_a_distinct_jaw_and_closed_contact_lips() {
        let jaw = vec3(1.29, 35.86, 2.40);
        let z = 3.51;
        let lower = sculpt(vec3(0., 36.16, z), 0);
        let upper = sculpt(vec3(0., 36.29, z), 0);
        assert!(sculpt(jaw, 0).x < 1.145);
        assert!((upper.y - lower.y).abs() < 0.045);
        assert!(upper.z - lower.z < 0.02);
    }

    #[test]
    fn orbit_and_cornea_agree_without_removing_the_tear_rim() {
        let opening = vec3(0.74, 38.01, 3.32);
        let skin = sculpt(opening, 0);
        let eye = sculpt(opening, 1);
        assert!(skin.distance(eye) < 0.045);
        assert!(eye.y < opening.y);
        let lower_rim = vec3(0.75, 37.76, 3.29);
        assert!(sculpt(lower_rim, 0).z > sculpt(lower_rim, 1).z + 0.010);
    }
}
