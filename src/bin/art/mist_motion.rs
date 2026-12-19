//! Archer weight shifts, bow presentation, draw and release.
use super::score::{Grip, Key, interpolate};
use super::{Effect, Form, smooth_range};
use macroquad::prelude::*;

type Beat = Key<17>;

// Pelvis, upper body and hip angles, two wrists, oriented fan and aperture.
// Opening is keyed separately from roll, *not* a switch on input.
const fn f(
    at: f32,
    [x, y, z]: [f32; 3],
    [p, h, b, hip]: [f32; 4],
    [rx, ry, rz]: [f32; 3],
    [lx, ly, lz]: [f32; 3],
    [yaw, lift, roll, spread]: [f32; 4],
) -> Beat {
    Key {
        at,
        channels: [
            x, y, z, p, h, b, hip, rx, ry, rz, lx, ly, lz, yaw, lift, roll, spread,
        ],
    }
}

const VEIL: Beat = f(
    0.,
    [1.4, -1.2, 0.],
    [-3., 27., -7., 12.],
    [3., 35., 10.],
    [11., 25., 1.],
    [32., 56., 22., 0.82],
);
const COIL: Beat = f(
    0.,
    [-1.4, -2.8, -0.6],
    [8., -18., 10., -10.],
    [-10., 24., 4.],
    [5., 36., 8.],
    [-45., -17., -54., 0.21],
);
const FOLD: Beat = f(
    1.,
    [0., 0., 0.],
    [0., 0., 0., 0.],
    [-7., 21., 3.],
    [7., 22., 3.],
    [-72., -52., -26., 0.],
);

// I. Lift a folded leaf from the near hip. The palm checks its ascent.
#[rustfmt::skip]
const LIFT:&[Beat]=&[
    f(0.,[-1.,-2.,0.],[8.,-17.,7.,-9.],[-12.,24.,6.],[8.,34.,8.],[-57.,-18.,-58.,0.09]),
    f(0.10,[-1.7,-3.,0.4],[13.,-7.,12.,1.],[-14.,25.,8.],[7.,36.,8.],[-48.,0.,-52.,0.19]),
    f(0.22,[-0.2,-2.3,2.4],[10.,23.,5.,16.],[-4.,29.,16.],[13.,29.,2.],[-7.,18.,-11.,0.99]),
    f(0.31,[0.5,-1.8,2.1],[7.,29.,1.,19.],[-2.,32.,16.],[14.,26.,-1.],[0.,29.,-1.,1.]),
    f(0.52,[2.1,-0.6,1.],[-4.,45.,-11.,22.],[6.,38.,10.],[10.,24.,-5.],[59.,47.,58.,0.89]),
    f(0.73,[2.,-0.4,0.3],[-5.,37.,-11.,14.],[6.,38.,8.],[11.,24.,-2.],[50.,62.,42.,0.47]),
    Beat{at:1.,..VEIL},
];

// II. Send the silk back across the brow, then let its far edge fall.
#[rustfmt::skip]
const SPILL:&[Beat]=&[
    VEIL,
    f(0.14,[1.8,-0.9,-0.7],[-6.,29.,-10.,7.],[5.,38.,8.],[13.,26.,2.],[43.,65.,36.,0.6]),
    f(0.33,[0.1,-0.5,-0.4],[-4.,-4.,3.,-11.],[-5.,41.,6.],[13.,30.,5.],[-8.,77.,-14.,0.94]),
    f(0.5,[-2.,-1.6,0.6],[8.,-27.,12.,-17.],[-16.,32.,3.],[6.,33.,10.],[-81.,24.,-67.,1.]),
    f(0.7,[-2.3,-3.4,-0.4],[13.,-21.,14.,-11.],[-13.,22.,6.],[4.,38.,7.],[-66.,-31.,-80.,0.62]),
    Beat{at:1.,..COIL},
];

// III. Fold, draw the wrist behind the other sleeve, snap open in front.
#[rustfmt::skip]
const BURST:&[Beat]=&[
    COIL,
    f(0.105,[-1.9,-4.,-1.],[13.,-6.,12.,3.],[-7.,29.,7.],[4.,36.,9.],[-22.,32.,-40.,0.03]),
    f(0.205,[-0.3,-2.9,1.7],[11.,16.,7.,16.],[-4.,32.,14.],[13.,31.,0.],[-4.,45.,-2.,0.30]),
    f(0.315,[1.2,-3.6,3.8],[19.,40.,-9.,23.],[1.,28.,19.],[10.,27.,-8.],[10.,10.,78.,1.]),
    f(0.41,[1.9,-4.1,3.6],[20.,45.,-10.,25.],[2.,27.,18.],[9.,25.,-8.],[13.,5.,88.,0.97]),
    f(0.64,[1.8,-3.1,1.8],[12.,32.,-9.,12.],[1.,25.,14.],[13.,27.,1.],[15.,-20.,71.,0.83]),
    f(0.79,[0.8,-1.5,0.1],[4.,14.,-4.,3.],[-3.,24.,9.],[9.,31.,6.],[-10.,-32.,22.,0.36]),
    FOLD,
];

#[rustfmt::skip]
const MISS:&[Beat]=&[
    f(0.,[-0.5,-1.,0.],[4.,-11.,3.,-6.],[-10.,25.,6.],[9.,32.,6.],[-50.,-17.,-48.,0.11]),
    f(0.23,[-1.3,-1.6,1.],[8.,2.,6.,2.],[-12.,28.,9.],[9.,33.,7.],[-39.,14.,-31.,0.52]),
    f(0.48,[0.4,-1.,1.],[4.,26.,2.,13.],[-2.,34.,11.],[12.,26.,-1.],[9.,39.,21.,0.78]),
    f(0.72,[0.7,-0.7,-0.3],[1.,17.,-3.,7.],[-5.,29.,8.],[8.,25.,5.],[3.,5.,23.,0.19]),
    FOLD,
];

// The art sends out a fan of independent wind lanes. Open from a tight
// vertical gather to the widest frontal reveal at middle height.
#[rustfmt::skip]
const CURRENT:&[Beat]=&[
    f(0.,[-1.2,-1.,-0.4],[-7.,-14.,8.,-10.],[-12.,39.,5.],[9.,35.,7.],[-57.,56.,-53.,0.08]),
    f(0.102,[-2.5,-2.1,0.4],[6.,-17.,17.,-6.],[-15.,32.,9.],[12.,32.,5.],[-54.,19.,-65.,0.41]),
    f(0.238,[0.3,-4.,3.2],[16.,28.,2.,19.],[-2.,27.,18.],[14.,34.,-5.],[0.,11.,-75.,1.]),
    f(0.32,[1.,-4.3,3.3],[17.,36.,-4.,22.],[0.,26.,18.],[13.,33.,-7.],[7.,7.,-72.,1.]),
    f(0.53,[2.4,-1.4,1.2],[2.,52.,-15.,19.],[9.,35.,9.],[9.,28.,-8.],[62.,33.,-25.,0.79]),
    f(0.69,[1.4,-1.,-0.6],[-6.,38.,-10.,11.],[4.,40.,7.],[10.,29.,2.],[34.,55.,17.,0.34]),
    f(0.81,[0.,-1.4,0.],[3.,19.,-4.,5.],[-2.,33.,8.],[8.,32.,5.],[-11.,29.,-21.,0.12]),
    FOLD,
];

// Silk Reversal already moved the hero. Reach back into the lane, then
// catch the retreat on the rear heel without moving the actor a second time.
#[rustfmt::skip]
const REVERSE:&[Beat]=&[
    // A feathered open, a sharp return on the high outside shoulder,
    // a low closed catch and an outward bow. Keep the crown and hat
    // clear of the ribs while the casting hand crosses the brow.
    f(0.,   [-0.5,-1.6,1.1],[6.,14.,9.,8.],[-8.,34.,10.],[10.,28.,7.],[-29.,30.,49.,0.26]),
    f(0.09, [0.6,-3.,2.8],[16.,34.,-5.,18.],[-1.,30.,18.],[12.,30.,-6.],[1.,8.,82.,1.]),
    f(0.18, [1.7,-3.8,1.4],[9.,40.,-12.,14.],[2.,29.,17.],[11.,26.,-6.],[11.,6.,91.,0.98]),
    f(0.29, [2.1,-4.8,-2.2],[-14.,19.,-16.,-8.],[-5.,32.,14.],[15.,27.,4.],[-10.,26.,42.,0.82]),
    f(0.42, [0.6,-3.4,-3.6],[-19.,-9.,-4.,-17.],[-14.,36.,7.],[10.,32.,10.],[-56.,41.,-13.,0.63]),
    f(0.55, [-1.8,-2.4,-1.7],[-6.,-31.,13.,-21.],[-16.,32.,-1.],[3.,36.,13.],[-98.,19.,-71.,0.24]),
    f(0.67, [-2.5,-3.3,-0.4],[10.,-29.,15.,-7.],[-13.,22.,1.],[5.,35.,10.],[-88.,-23.,-68.,0.06]),
    f(0.79, [-1.5,-2.6,0.5],[12.,-8.,8.,3.],[-11.,22.,9.],[11.,30.,8.],[-47.,-36.,-18.,0.41]),
    f(0.89, [-0.4,-1.2,0.1],[6.,5.,2.,5.],[-8.,23.,8.],[9.,26.,5.],[-36.,-39.,-11.,0.18]),
    FOLD,
];

#[rustfmt::skip]
const SCREEN:&[Beat]=&[
    f(0.,[-0.7,-1.,0.],[3.,13.,5.,9.],[-6.,26.,8.],[6.,32.,7.],[-5.,49.,-13.,0.28]),
    f(0.19,[-1.5,-2.7,-0.7],[6.,24.,8.,11.],[-1.,28.,13.],[8.,30.,8.],[0.,73.,-17.,1.]),
    f(0.43,[-1.9,-3.6,-1.7],[4.,18.,9.,6.],[-2.,26.,11.],[6.,29.,8.],[-8.,66.,-24.,0.96]),
    f(0.73,[-1.2,-2.6,-0.6],[5.,26.,6.,10.],[0.,28.,13.],[7.,30.,8.],[2.,71.,-19.,1.]),
    f(0.86,[-0.7,-1.8,0.],[4.,13.,3.,4.],[-3.,28.,8.],[8.,29.,6.],[-19.,49.,-32.,0.54]),
    FOLD,
];

#[rustfmt::skip]
const PEEL:&[Beat]=&[
    f(0.,[-1.4,-3.,-1.],[6.,20.,7.,8.],[-1.,28.,12.],[7.,30.,8.],[0.,72.,-18.,1.]),
    f(0.18,[0.8,-2.8,-1.6],[-4.,31.,-8.,8.],[4.,32.,9.],[11.,28.,2.],[31.,61.,-7.,0.67]),
    f(0.35,[0.3,-1.1,0.],[-2.,9.,-3.,-9.],[-3.,37.,10.],[13.,28.,2.],[-6.,53.,-22.,0.45]),
    f(0.56,[-1.9,-1.9,1.2],[8.,-20.,12.,-14.],[-15.,32.,7.],[8.,35.,8.],[-73.,21.,-77.,1.]),
    f(0.74,[-1.5,-2.1,0.4],[9.,-16.,9.,-6.],[-13.,27.,5.],[7.,34.,7.],[-66.,-5.,-69.,0.83]),
    FOLD,
];

pub(super) fn sample(effect: Effect, combo: u8, phase: f32) -> Option<Form> {
    let (keys, release) = match effect {
        Effect::Strike => (
            match combo {
                1 => LIFT,
                2 => SPILL,
                3 => BURST,
                _ => MISS,
            },
            0.74,
        ),
        Effect::Art => (CURRENT, 0.76),
        Effect::SecondArt => (REVERSE, 0.73),
        Effect::Guard => (SCREEN, 0.82),
        Effect::Parry => (PEEL, 0.74),
        _ => return None,
    };
    let [
        x,
        y,
        z,
        p,
        h,
        b,
        hip,
        rx,
        ry,
        rz,
        lx,
        ly,
        lz,
        yaw,
        lift,
        roll,
        open,
    ] = interpolate(keys, phase);
    // Recurve presented by the right palm, drawn by the left thumb.
    // Each form retains its original weight shifts; release has an
    // independent short follow-through instead of snapping back to idle.
    let aimed = matches!(effect, Effect::Strike | Effect::Art | Effect::SecondArt);
    let fire = if effect == Effect::SecondArt {
        0.19
    } else {
        super::super::super::super::motion::ARCHER_RELEASE
    };
    let draw = if aimed {
        smooth_range(0.012, fire - 0.04, phase) * (1. - smooth_range(fire, fire + 0.080, phase))
    } else {
        // The off hand protects the face; it never tugs the string.
        0.
    };
    let present = if aimed {
        smooth_range(0., 0.19, phase) * (1. - smooth_range(0.63, 0.98, phase))
    } else {
        smooth_range(0.018, 0.21, phase) * (1. - smooth_range(0.76, 1., phase))
    };
    // The original keyed handoff poses are identical on both sides
    // of an active chain. Re-map their channels, not the combo number,
    // so the ready bow still matches on the exact boundary sample.
    let ready = vec3(
        -10.93 - 0.20 * rx,
        23.7 + 0.42 * (ry - 26.),
        4.7 + 0.29 * (rz - 7.),
    );
    // Angle the bow around the outgoing line, NOT around the upright
    // hand socket. Low, high and cross-body shots now separate even in
    // silhouette. Draw timing is common so the visible missile still
    // leaves the fingers at the same point on the server's timeline.
    let (aim_lift, cant, spread, check): (f32, f32, f32, f32) = match (effect, combo) {
        (Effect::Strike, 1) => (0., 0.03, 0., 0.46),
        (Effect::Strike, 2) => (2.1, -0.45, 0.85, 0.77),
        (Effect::Strike, 3) => (-2.82, 0.61, -1.36, 1.),
        (Effect::Art, _) => (1.24, 0.31, -0.67, 0.91),
        (Effect::SecondArt, _) => (-1.2, -0.22, 0.17, 0.56),
        // Turn the limb across the shoulder rather than playing a
        // draw with an invisible projectile. On a deflection it turns
        // back out as the shoulders release.
        (Effect::Guard, _) => (0., -0.84, 0., 0.),
        (Effect::Parry, _) => (0., -0.84 + 1.38 * smooth_range(0.10, 0.59, phase), 0., 0.),
        _ => (0., 0., 0., 0.),
    };
    // Bow shoulder follows the release a fraction later than the
    // drawing fingers. Neither motion leaks into the chained ready key.
    let follow = smooth_range(fire, fire + 0.113, phase)
        * (1. - smooth_range(fire + 0.142, 0.692, phase))
        * check;
    let target = vec3(
        -7.8 - 0.42 * (b / 9.).clamp(-1., 1.) + spread - 1.8 * follow,
        29.65 + 1.16 * open + aim_lift - 1.6 * follow,
        17.6 + 0.85 * follow,
    );
    let release_pull = if aimed {
        smooth_range(0.012, fire - 0.04, phase) * (1. - smooth_range(fire + 0.09, 0.63, phase))
            + 0.18
                * smooth_range(fire, fire + 0.085, phase)
                * (1. - smooth_range(fire + 0.09, 0.62, phase))
    } else {
        0.
    };
    let notch = vec3(
        -4.5 + 0.76 * spread + 4.8 * follow,
        31.1 + aim_lift * 0.59 + 1.5 * follow,
        10.7 - 7.8 * release_pull - 1.85 * follow,
    );
    let stock = Quat::from_rotation_z(cant + 0.18 * follow)
        * Quat::from_rotation_y((-90. + 0.11 * yaw).to_radians())
        * Quat::from_rotation_z((4. + 0.059 * roll).to_radians())
        * Quat::from_rotation_x((9. + 0.059 * lift).to_radians());
    let rest = Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2) * Quat::from_rotation_z(0.12);
    let plane = rest.slerp(stock, present);
    let (casting, free) = if aimed {
        (
            ready.lerp(target, present),
            vec3(lx, ly, lz).lerp(notch, present),
        )
    } else {
        let peel = if effect == Effect::Parry {
            smooth_range(0.15, 0.53, phase)
        } else {
            0.
        };
        let high = vec3(-3.7 - 7.4 * peel, 28.9 + 2.7 * open, 13.1 - 2.8 * peel);
        let guard = vec3(4.6 + 4.2 * peel, 32. + 1.5 * open, 7.4 - 3.6 * peel);
        (
            ready.lerp(high, present),
            vec3(lx, ly, lz).lerp(guard, present),
        )
    };
    let mut grip = Grip::fan(plane, draw);
    if !(effect == Effect::Strike && matches!(combo, 1 | 2)) {
        grip.stow = smooth_range(0.69, 1., phase);
    }
    Some(Form {
        strike: if effect == Effect::Strike { combo } else { 0 },
        centre: vec3(x, y, z),
        turn: vec3(p.to_radians(), h.to_radians(), b.to_radians()),
        pelvis: vec3(-0.007 * y, hip.to_radians(), -0.049 * x),
        casting,
        free,
        axis: (plane * Vec3::Y).normalize_or(Vec3::Z),
        reach: 1. - smooth_range(release, 1., phase),
        gesture: None,
        grip: Some(grip),
    })
}

#[cfg(test)]
pub(super) const TRACKS: [&[Beat]; 8] = [LIFT, SPILL, BURST, MISS, CURRENT, REVERSE, SCREEN, PEEL];
