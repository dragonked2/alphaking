//! Stone Staff is scored as two closed palm centres on one continuous
//! line. The lower ferrule travels 19.9 units below the right grip. A
//! planted beat holds that point while the body and upper palm keep moving.
use super::score::{Grip, Key, interpolate};
use super::{Effect, Form, smooth_range};
use macroquad::prelude::*;

type Beat = Key<15>;
const PLANT: f32 = -super::super::super::weapons::STAFF_ENDS.0 + 0.04;

const fn b(
    at: f32,
    [x, y, z]: [f32; 3],
    [p, h, r, hip]: [f32; 4],
    [rx, ry, rz]: [f32; 3],
    [lx, ly, lz]: [f32; 3],
    [a, c]: [f32; 2],
) -> Beat {
    Key {
        at,
        channels: [x, y, z, p, h, r, hip, rx, ry, rz, lx, ly, lz, a, c],
    }
}

const FAR: Beat = b(
    0.,
    [1.6, -2.9, 1.],
    [14., 29., -6., 14.],
    [-1., 28., 14.],
    [9., 24., 7.],
    [19., -18.],
);
const NEAR: Beat = b(
    0.,
    [-1.5, -2.1, 0.],
    [5., -17., 7., -12.],
    [-9., 30., 7.],
    [1., 35., 13.],
    [9., -24.],
);
const REST: Beat = b(
    1.,
    [0., -0.6, 0.],
    [4., 7., 2., 3.],
    [-6., 22., 6.],
    [-3., 32., 5.],
    [10., -12.],
);

// I / II. One end describes a low arc while the other comes up to catch
// it. The low shoulder changes sides before the grip crosses the centre.
#[rustfmt::skip]
const PUSH:&[Beat]=&[
    b(0.,[-1.6,-2.6,0.],[11.,-24.,8.,-14.],[-10.,24.,5.],[1.,29.,13.],[23.,-16.]),
    b(0.09,[-2.2,-3.7,0.5],[16.,-18.,14.,0.],[-11.,23.,4.],[-2.,30.,13.],[19.,-32.]),
    b(0.227,[-0.8,-4.7,3.1],[22.,-6.,4.,8.],[-4.,25.,8.],[-1.,27.,18.],[31.,-22.]),
    b(0.31,[0.2,-5.1,3.3],[23.,7.,-1.,16.],[-3.,24.,9.],[1.,26.,18.],[35.,-22.]),
    b(0.47,[1.7,-4.3,2.2],[19.,33.,-6.,21.],[-1.,26.,17.],[10.,29.,10.],[30.,-24.]),
    b(0.61,[2.7,-3.4,1.3],[15.,46.,-12.,25.],[3.,32.,16.],[10.,22.,3.],[18.,-15.]),
    b(0.81,[2.1,-2.7,0.9],[11.,34.,-9.,16.],[0.,30.,14.],[10.,24.,5.],[19.,-17.]),
    Beat{at:1.,..FAR},
];

#[rustfmt::skip]
const PULL:&[Beat]=&[
    FAR,
    b(0.15,[2.,-3.9,0.7],[18.,33.,-9.,9.],[0.,27.,16.],[10.,22.,5.],[23.,-15.]),
    // Lead with the lower ferrule, matching the existing return glint.
    // Keep the free palm above the ribs and outside the face.
    b(0.245,[0.8,-4.5,2.9],[21.,26.,-3.,1.],[-1.,26.,19.],[3.,29.,9.],[34.,-18.]),
    b(0.304,[-0.3,-4.9,3.5],[23.,16.,3.,-8.],[-2.,25.,19.],[0.,28.,8.],[39.,-22.]),
    b(0.415,[-1.2,-4.1,2.2],[18.,-8.,7.,-17.],[-9.,24.,15.],[4.,29.,12.],[33.,-26.]),
    b(0.54,[-2.3,-3.2,1.],[13.,-31.,11.,-25.],[-12.,25.,3.],[-4.,33.,16.],[16.,-19.]),
    b(0.76,[-2.1,-2.,-0.1],[4.,-26.,10.,-15.],[-11.,30.,4.],[-2.,36.,14.],[9.,-22.]),
    Beat{at:1.,..NEAR},
];

#[rustfmt::skip]
const DROP:&[Beat]=&[
    NEAR,
    b(0.10,[-0.8,-1.3,0.],[-4.,-6.,6.,3.],[-8.,38.,8.],[3.,41.,10.],[14.,-19.]),
    // The top hand drives the decorated head FORWARD, not over the
    // player's back. Fold the upper body after the strike and lift out
    // across the opposite shoulder to return to the wandering grip.
    b(0.18,[-0.3,-2.4,1.9],[9.,2.,3.,10.],[-9.,34.,9.],[1.,39.,16.],[22.,-15.]),
    b(0.257,[0.5,-4.4,3.8],[18.,7.,-1.,16.],[-5.,30.,9.],[-1.,29.,20.],[31.,-17.]),
    b(0.335,[1.4,-6.1,4.5],[28.,16.,-7.,22.],[-3.,26.,9.],[-1.,21.,20.],[34.,-20.]),
    b(0.432,[1.9,-6.8,4.1],[31.,23.,-10.,24.],[-3.,25.,9.],[0.,17.,18.],[37.,-19.]),
    b(0.551,[1.6,-6.,3.3],[24.,34.,-10.,19.],[-3.,22.,14.],[7.,16.,14.],[34.,-21.]),
    b(0.66,[1.1,-5.,2.1],[20.,28.,-6.,14.],[-3.,22.,15.],[7.,19.,11.],[28.,-26.]),
    b(0.82,[0.,-3.2,0.9],[12.,15.,2.,7.],[-5.,24.,10.],[4.,29.,10.],[21.,-16.]),
    REST,
];

#[rustfmt::skip]
const MISS:&[Beat]=&[
    b(0.,[-1.,-1.5,0.4],[8.,-11.,6.,-8.],[-9.,25.,7.],[2.,30.,12.],[18.,-14.]),
    b(0.23,[-0.9,-2.2,0.9],[13.,-1.,6.,3.],[-8.,24.,9.],[3.,30.,14.],[22.,-17.]),
    b(0.47,[1.5,-2.7,1.2],[16.,32.,-5.,15.],[-1.,29.,14.],[9.,24.,8.],[28.,-13.]),
    b(0.71,[1.,-1.9,0.5],[8.,21.,-4.,10.],[-3.,27.,10.],[6.,26.,9.],[22.,-14.]),
    REST,
];

// Drive down once, stop the shoe on the ground, then let the spine sink
// behind it. Only the high palm slides on the prolonged contact.
#[rustfmt::skip]
const BELL:&[Beat]=&[
    b(0.,[-1.3,-1.1,0.],[-7.,26.,8.,14.],[-5.,31.,8.],[-1.,40.,9.],[16.,-13.]),
    b(0.075,[-0.8,-1.5,0.6],[2.,23.,5.,12.],[-4.,30.,9.],[-2.,40.,9.],[16.,-15.]),
    b(0.215,[-0.1,-4.1,1.3],[14.,12.,0.,6.],[-2.,PLANT,9.],[-2.,33.,9.],[11.,-14.]),
    b(0.35,[0.9,-6.45,2.8],[24.,21.,-7.,13.],[-2.,PLANT,9.],[-2.,28.,9.],[4.,-17.]),
    b(0.47,[1.1,-5.9,2.4],[19.,19.,-8.,10.],[-2.,PLANT,9.],[-2.,28.5,9.],[5.,-17.]),
    b(0.65,[0.2,-3.8,1.1],[11.,13.,-1.,5.],[-2.,PLANT,9.],[-2.,31.5,9.],[9.,-18.]),
    b(0.81,[-0.6,-2.7,0.9],[11.,11.,3.,4.],[-4.,22.,8.],[-1.,33.,8.],[11.,-13.]),
    REST,
];

// Mountain Vow is a sustained two-hand brace. Distinguish it from the
// Bell's vertical impact: turn a level bar upright and lean across it.
#[rustfmt::skip]
const VOW:&[Beat]=&[
    // Turn a crossbar away from the ribs. The low palm finds the shoe,
    // both hands remain closed as the shoulders sink, then the top hand
    // climbs the post. Body motion must not slide its ground contact.
    b(0.,  [1.6,-1.5,-0.7],[-4.,23.,-11.,13.],[-3.,28.,10.],[9.,24.,10.],[26.,-24.]),
    b(0.10,[0.8,-2.4,0.1],[5.,19.,-6.,6.],[-6.,32.,12.],[7.,35.,11.],[21.,-26.]),
    b(0.19,[-0.6,-3.5,0.6],[14.,4.,5.,-6.],[-7.,24.,11.],[1.,36.,12.],[14.,-19.]),
    b(0.27,[-1.7,-4.1,0.4],[16.,-7.,12.,-13.],[-5.,PLANT,11.8],[-5.,32.,11.8],[8.,-12.]),
    b(0.39,[-2.5,-6.2,-0.5],[22.,-16.,18.,-16.],[-5.,PLANT,11.8],[-5.,28.,11.8],[3.,-7.]),
    b(0.53,[-2.,-5.8,-0.3],[18.,-12.,13.,-10.],[-5.,PLANT,11.8],[-5.,29.,11.8],[6.,-11.]),
    b(0.71,[-1.2,-3.4,0.8],[7.,1.,4.,-3.],[-5.,PLANT,11.8],[-5.,34.,11.8],[12.,-16.]),
    b(0.82,[-0.6,-2.9,0.7],[10.,12.,1.,7.],[-5.,22.,9.],[0.,34.,10.],[15.,-19.]),
    b(0.91,[0.,-2.1,0.3],[9.,17.,-3.,9.],[-6.,24.,8.],[2.,32.,7.],[15.,-17.]),
    REST,
];

#[rustfmt::skip]
const BARRIER:&[Beat]=&[
    b(0.,[0.,-1.9,0.4],[9.,10.,1.,6.],[-6.,26.,8.],[5.,31.,9.],[23.,-15.]),
    // A high crossbar gathers into the chest; elbows yield together.
    b(0.165,[-0.3,-3.8,1.1],[16.,9.,6.,6.],[-6.,31.,13.],[6.,36.,12.],[27.,-23.]),
    b(0.36,[-1.3,-5.8,-2.5],[9.,-7.,8.,-10.],[-8.,27.,8.],[5.,32.,9.],[22.,-29.]),
    b(0.57,[-0.8,-4.6,-1.2],[12.,2.,6.,2.],[-7.,29.,10.],[6.,33.,11.],[26.,-24.]),
    b(0.715,[-0.4,-3.7,-0.2],[13.,7.,4.,4.],[-6.,31.,12.],[6.,34.,11.],[27.,-22.]),
    b(0.85,[0.,-2.6,0.],[9.,11.,2.,6.],[-6.,27.,9.],[5.,32.,9.],[23.,-15.]),
    REST,
];

#[rustfmt::skip]
const THROW:&[Beat]=&[
    b(0.,[-0.6,-3.9,-0.3],[12.,5.,4.,3.],[-6.,31.,11.],[6.,34.,11.],[25.,-23.]),
    b(0.146,[-2.1,-5.7,-2.3],[12.,-23.,12.,-17.],[-10.,27.,6.],[0.,33.,14.],[18.,-19.]),
    b(0.284,[-1.2,-4.4,0.2],[16.,1.,8.,14.],[-8.,31.,13.],[4.,36.,14.],[23.,-27.]),
    b(0.47,[2.1,-2.4,2.4],[6.,47.,-11.,24.],[0.,36.,14.],[10.,27.,4.],[20.,-13.]),
    b(0.73,[1.,-2.7,0.9],[11.,27.,-6.,13.],[-2.,29.,12.],[8.,26.,7.],[24.,-16.]),
    REST,
];

pub(super) fn sample(effect: Effect, combo: u8, phase: f32) -> Option<Form> {
    let (keys, release) = match effect {
        Effect::Strike => (
            match combo {
                1 => PUSH,
                2 => PULL,
                3 => DROP,
                _ => MISS,
            },
            0.74,
        ),
        Effect::Art => (BELL, 0.76),
        Effect::SecondArt => (VOW, 0.84),
        Effect::Guard => (BARRIER, 0.82),
        Effect::Parry => (THROW, 0.75),
        _ => return None,
    };
    let [x, y, z, p, h, b, hip, rx, ry, rz, lx, ly, lz, r, l] = interpolate(keys, phase);
    let casting = vec3(rx, ry, rz);
    let free = vec3(lx, ly, lz);
    let axis = (free - casting).normalize_or(Vec3::Y);
    Some(Form {
        strike: if effect == Effect::Strike { combo } else { 0 },
        centre: vec3(x, y, z),
        turn: vec3(p.to_radians(), h.to_radians(), b.to_radians()),
        pelvis: vec3(-0.012 * y, hip.to_radians(), -0.041 * x),
        casting,
        free,
        axis,
        reach: 1. - smooth_range(release, 1., phase),
        gesture: None,
        grip: Some(Grip::staff(axis, vec2(r, l))),
    })
}

#[cfg(test)]
pub(super) const TRACKS: [&[Beat]; 8] = [PUSH, PULL, DROP, MISS, BELL, VOW, BARRIER, THROW];
