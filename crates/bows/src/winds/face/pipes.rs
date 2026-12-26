//! Winds of the world as turned bodies in the light: canes with knots, cones with bells, bags with
//! drones. A row says where a pipe gets wider and which colour begins there; the rest is one drawing.

use super::super::P::*;
use super::super::kinds::*;
use super::{DEEP, GOLD};
use wright_core::face::light::{Camera, P3, Scene, p3};
use wright_core::face::*;

/// Place along the pipe (0 to 1), half its width there in units of 100 points, and the colour that
/// begins there.
type Turned = &'static [(f32, f32, u32)];

const DARK: u32 = 0x1c100a;
const CANE: u32 = 0xd9b368;
const KNOT: u32 = 0xa97f3c;
const BAMBOO: u32 = 0xb98a45;
const NODE: u32 = 0x7d5524;
const BRASS: u32 = 0xe2b04a;
const BONE: u32 = 0xf4ead0;
const SILVER: u32 = 0xd3dbe0;
const REED: u32 = 0xecd79a;
const RED: u32 = 0xb03a2a;

/// Where the breath goes in.
#[derive(Clone, Copy, PartialEq)]
enum Mouth {
    /// Over the bare rim, or over a cap that hides the reed.
    Rim,
    /// Over a notch in the rim, or into a hole at this place.
    Notch,
    Side(f32),
    /// Through a duct to an edge at this place.
    Duct(f32),
    /// Between two blades of cane, this wide.
    Reed(f32),
}

struct Pipe {
    long: f32,
    body: Turned,
    /// How many, from and to.
    holes: (usize, f32, f32),
    mouth: Mouth,
    /// The end that turns to the eye: below 0 the mouth, above 0 the bell.
    yaw: f32,
    gloss: f32,
}

const NEY_PIPE: Pipe = Pipe {
    long: 5.1,
    body: &[
        (0.0, 0.0, DARK),
        (0.0, 0.085, 0x2b2320),
        (0.0, 0.10, 0x3a2f2a),
        (0.035, 0.17, 0x3a2f2a),
        (0.05, 0.13, BRASS),
        (0.065, 0.125, CANE),
        (0.17, 0.12, KNOT),
        (0.176, 0.128, CANE),
        (0.29, 0.12, KNOT),
        (0.296, 0.128, CANE),
        (0.41, 0.12, KNOT),
        (0.416, 0.128, CANE),
        (0.53, 0.12, KNOT),
        (0.536, 0.128, CANE),
        (0.65, 0.12, KNOT),
        (0.656, 0.128, CANE),
        (0.77, 0.12, KNOT),
        (0.776, 0.128, CANE),
        (0.89, 0.12, KNOT),
        (0.896, 0.128, CANE),
        (0.975, 0.125, BRASS),
        (1.0, 0.13, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (6, 0.45, 0.85),
    mouth: Mouth::Rim,
    yaw: -0.42,
    gloss: 0.35,
};
const KAVAL_PIPE: Pipe = Pipe {
    long: 5.2,
    body: &[
        (0.0, 0.0, DARK),
        (0.0, 0.08, BONE),
        (0.0, 0.10, BONE),
        (0.03, 0.125, 0x7a3b1c),
        (0.29, 0.125, BONE),
        (0.30, 0.16, BONE),
        (0.335, 0.16, BRASS),
        (0.345, 0.125, 0x7a3b1c),
        (0.70, 0.125, BONE),
        (0.71, 0.16, BONE),
        (0.745, 0.16, BRASS),
        (0.755, 0.125, 0x7a3b1c),
        (0.97, 0.125, BONE),
        (1.0, 0.13, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (7, 0.39, 0.67),
    mouth: Mouth::Rim,
    yaw: -0.40,
    gloss: 0.6,
};
const ZURNA_PIPE: Pipe = Pipe {
    long: 4.0,
    body: &[
        (0.0, 0.0, BRASS),
        (0.0, 0.03, BRASS),
        (0.06, 0.035, BONE),
        (0.065, 0.27, BONE),
        (0.08, 0.27, BONE),
        (0.085, 0.045, BRASS),
        (0.13, 0.055, BRASS),
        (0.135, 0.15, 0xc8702c),
        (0.20, 0.155, 0xe0b070),
        (0.215, 0.16, 0xc8702c),
        (0.70, 0.19, 0xe0b070),
        (0.715, 0.195, 0xc8702c),
        (0.82, 0.25, 0xc8702c),
        (0.90, 0.35, 0xc8702c),
        (0.96, 0.49, 0xe0b070),
        (1.0, 0.63, 0x4a2410),
        (1.0, 0.54, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (7, 0.25, 0.66),
    mouth: Mouth::Reed(0.10),
    yaw: 0.50,
    gloss: 0.6,
};
const SHEHNAI_PIPE: Pipe = Pipe {
    long: 4.5,
    body: &[
        (0.0, 0.0, BRASS),
        (0.0, 0.03, BRASS),
        (0.07, 0.04, RED),
        (0.10, 0.06, BRASS),
        (0.12, 0.10, BRASS),
        (0.14, 0.11, 0x4b2216),
        (0.30, 0.125, 0x4b2216),
        (0.55, 0.15, 0x4b2216),
        (0.79, 0.18, BRASS),
        (0.80, 0.20, BRASS),
        (0.84, 0.21, BRASS),
        (0.91, 0.30, BRASS),
        (0.96, 0.43, BRASS),
        (1.0, 0.60, 0x8a5f1a),
        (1.0, 0.55, 0x4a300c),
        (1.0, 0.0, 0x4a300c),
    ],
    holes: (8, 0.22, 0.73),
    mouth: Mouth::Reed(0.09),
    yaw: 0.48,
    gloss: 0.8,
};
const SUONA_PIPE: Pipe = Pipe {
    long: 4.3,
    body: &[
        (0.0, 0.0, BRASS),
        (0.0, 0.03, BRASS),
        (0.05, 0.035, BRASS),
        (0.055, 0.21, BRASS),
        (0.065, 0.21, BRASS),
        (0.07, 0.045, BRASS),
        (0.095, 0.11, BRASS),
        (0.12, 0.045, BRASS),
        (0.145, 0.10, BRASS),
        (0.17, 0.05, BRASS),
        (0.18, 0.11, 0x8c2f1e),
        (0.25, 0.145, 0x5d1a10),
        (0.255, 0.125, 0x8c2f1e),
        (0.33, 0.158, 0x5d1a10),
        (0.335, 0.138, 0x8c2f1e),
        (0.41, 0.172, 0x5d1a10),
        (0.415, 0.150, 0x8c2f1e),
        (0.49, 0.185, 0x5d1a10),
        (0.495, 0.163, 0x8c2f1e),
        (0.57, 0.198, 0x5d1a10),
        (0.575, 0.176, 0x8c2f1e),
        (0.65, 0.21, 0x5d1a10),
        (0.655, 0.19, 0x8c2f1e),
        (0.72, 0.22, BRASS),
        (0.73, 0.27, BRASS),
        (0.80, 0.29, BRASS),
        (0.89, 0.42, BRASS),
        (0.95, 0.54, BRASS),
        (1.0, 0.72, 0x8a5f1a),
        (1.0, 0.67, 0x4a300c),
        (1.0, 0.0, 0x4a300c),
    ],
    holes: (7, 0.215, 0.69),
    mouth: Mouth::Reed(0.08),
    yaw: 0.50,
    gloss: 0.85,
};
const SHAWM_PIPE: Pipe = Pipe {
    long: 5.0,
    body: &[
        (0.0, 0.0, BRASS),
        (0.0, 0.03, BRASS),
        (0.03, 0.035, BONE),
        (0.035, 0.16, 0xd9a860),
        (0.085, 0.10, 0xd9a860),
        (0.09, 0.15, 0xd9a860),
        (0.13, 0.125, 0xd9a860),
        (0.60, 0.16, BRASS),
        (0.61, 0.23, 0xc08a44),
        (0.76, 0.24, BRASS),
        (0.77, 0.18, 0xd9a860),
        (0.86, 0.22, 0xd9a860),
        (0.94, 0.33, 0xd9a860),
        (0.985, 0.47, 0xc08a44),
        (1.0, 0.49, 0x6a4418),
        (1.0, 0.42, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (7, 0.20, 0.56),
    mouth: Mouth::Reed(0.08),
    yaw: 0.42,
    gloss: 0.4,
};
const PIRI_PIPE: Pipe = Pipe {
    long: 3.4,
    body: &[
        (0.0, 0.0, REED),
        (0.0, 0.05, REED),
        (0.06, 0.06, RED),
        (0.08, 0.09, BAMBOO),
        (0.10, 0.145, BAMBOO),
        (0.36, 0.145, NODE),
        (0.37, 0.155, BAMBOO),
        (0.38, 0.145, BAMBOO),
        (0.72, 0.145, NODE),
        (0.73, 0.155, BAMBOO),
        (0.74, 0.145, BAMBOO),
        (1.0, 0.145, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (8, 0.18, 0.90),
    mouth: Mouth::Reed(0.17),
    yaw: 0.36,
    gloss: 0.3,
};
const BANSURI_PIPE: Pipe = Pipe {
    long: 5.3,
    body: &[
        (0.0, 0.0, CANE),
        (0.0, 0.155, CANE),
        (0.03, 0.16, RED),
        (0.055, 0.17, RED),
        (0.056, 0.16, 0xe6c27a),
        (0.22, 0.16, RED),
        (0.245, 0.17, RED),
        (0.246, 0.16, 0xe6c27a),
        (0.36, 0.16, KNOT),
        (0.366, 0.168, 0xe6c27a),
        (0.90, 0.16, RED),
        (0.925, 0.17, RED),
        (0.926, 0.16, 0xe6c27a),
        (0.97, 0.16, RED),
        (0.99, 0.17, RED),
        (1.0, 0.16, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (6, 0.44, 0.84),
    mouth: Mouth::Side(0.14),
    yaw: 0.34,
    gloss: 0.35,
};
const DIZI_PIPE: Pipe = Pipe {
    long: 5.2,
    body: &[
        (0.0, 0.0, BONE),
        (0.0, 0.13, BONE),
        (0.03, 0.135, 0x8a5a2c),
        (0.08, 0.135, 0x241414),
        (0.095, 0.143, 0x8a5a2c),
        (0.15, 0.135, 0x241414),
        (0.165, 0.143, 0x8a5a2c),
        (0.24, 0.135, 0x241414),
        (0.255, 0.143, 0x8a5a2c),
        (0.36, 0.135, 0x241414),
        (0.375, 0.143, 0x8a5a2c),
        (0.44, 0.135, BRASS),
        (0.47, 0.145, 0x8a5a2c),
        (0.55, 0.135, 0x241414),
        (0.565, 0.143, 0x8a5a2c),
        (0.67, 0.135, 0x241414),
        (0.685, 0.143, 0x8a5a2c),
        (0.80, 0.135, 0x241414),
        (0.815, 0.143, 0x8a5a2c),
        (0.90, 0.135, 0x241414),
        (0.915, 0.143, 0x8a5a2c),
        (0.97, 0.135, BONE),
        (1.0, 0.13, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (6, 0.50, 0.85),
    mouth: Mouth::Side(0.20),
    yaw: 0.34,
    gloss: 0.6,
};
const QUENA_PIPE: Pipe = Pipe {
    long: 4.0,
    body: &[
        (0.0, 0.0, DARK),
        (0.0, 0.12, 0xe3bd74),
        (0.0, 0.16, 0xe3bd74),
        (0.13, 0.16, RED),
        (0.15, 0.172, 0x2f7f86),
        (0.17, 0.172, RED),
        (0.19, 0.172, 0xe3bd74),
        (0.191, 0.16, 0xe3bd74),
        (0.86, 0.16, RED),
        (0.88, 0.172, 0x2f7f86),
        (0.90, 0.172, RED),
        (0.92, 0.172, 0xe3bd74),
        (0.921, 0.16, 0xe3bd74),
        (1.0, 0.16, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (6, 0.32, 0.80),
    mouth: Mouth::Notch,
    yaw: -0.46,
    gloss: 0.35,
};
const XIAO_PIPE: Pipe = Pipe {
    long: 5.4,
    body: &[
        (0.0, 0.0, DARK),
        (0.0, 0.09, 0x5e3a30),
        (0.0, 0.125, 0x5e3a30),
        (0.13, 0.125, 0x2c1712),
        (0.137, 0.137, 0x5e3a30),
        (0.144, 0.125, 0x5e3a30),
        (0.32, 0.125, 0x2c1712),
        (0.327, 0.137, 0x5e3a30),
        (0.334, 0.125, 0x5e3a30),
        (0.52, 0.125, 0x2c1712),
        (0.527, 0.137, 0x5e3a30),
        (0.534, 0.125, 0x5e3a30),
        (0.72, 0.125, 0x2c1712),
        (0.727, 0.137, 0x5e3a30),
        (0.734, 0.125, 0x5e3a30),
        (0.90, 0.125, 0x2c1712),
        (0.907, 0.137, 0x5e3a30),
        (0.914, 0.125, 0x5e3a30),
        (1.0, 0.13, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (6, 0.40, 0.80),
    mouth: Mouth::Notch,
    yaw: -0.40,
    gloss: 0.7,
};
const SHAKUHACHI_PIPE: Pipe = Pipe {
    long: 5.0,
    body: &[
        (0.0, 0.0, DARK),
        (0.0, 0.13, 0xd2a254),
        (0.0, 0.175, 0xd2a254),
        (0.16, 0.17, NODE),
        (0.168, 0.20, 0xd2a254),
        (0.18, 0.17, 0xd2a254),
        (0.40, 0.17, NODE),
        (0.408, 0.20, 0xd2a254),
        (0.42, 0.17, 0xd2a254),
        (0.485, 0.17, BONE),
        (0.50, 0.18, 0xd2a254),
        (0.62, 0.17, NODE),
        (0.628, 0.205, 0xd2a254),
        (0.64, 0.175, 0xd2a254),
        (0.80, 0.18, NODE),
        (0.806, 0.22, 0xc08d42),
        (0.82, 0.19, 0xc08d42),
        (0.865, 0.20, NODE),
        (0.871, 0.245, 0xb07c36),
        (0.885, 0.22, 0xb07c36),
        (0.92, 0.23, NODE),
        (0.926, 0.27, 0xa06c2c),
        (0.94, 0.25, 0xa06c2c),
        (0.965, 0.26, NODE),
        (0.97, 0.29, 0x946024),
        (1.0, 0.27, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (4, 0.45, 0.76),
    mouth: Mouth::Notch,
    yaw: -0.40,
    gloss: 0.5,
};
const SULING_PIPE: Pipe = Pipe {
    long: 4.3,
    body: &[
        (0.0, 0.0, CANE),
        (0.0, 0.135, 0xe8cc88),
        (0.03, 0.14, 0x9a6a2c),
        (0.045, 0.17, 0x9a6a2c),
        (0.075, 0.17, 0xe8cc88),
        (0.08, 0.14, 0xe8cc88),
        (0.42, 0.14, KNOT),
        (0.427, 0.15, 0xe8cc88),
        (0.434, 0.14, 0xe8cc88),
        (1.0, 0.14, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (6, 0.40, 0.88),
    mouth: Mouth::Duct(0.10),
    yaw: 0.34,
    gloss: 0.3,
};
const NATIVE_PIPE: Pipe = Pipe {
    long: 5.0,
    body: &[
        (0.0, 0.0, DARK),
        (0.0, 0.05, 0xa8532c),
        (0.02, 0.10, 0xa8532c),
        (0.08, 0.19, 0xa8532c),
        (0.10, 0.20, 0xa8532c),
        (0.40, 0.20, 0x2f7f86),
        (0.415, 0.207, 0xa8532c),
        (0.416, 0.20, 0xa8532c),
        (0.90, 0.20, 0x2f7f86),
        (0.915, 0.207, 0xa8532c),
        (0.916, 0.20, 0xa8532c),
        (1.0, 0.19, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (6, 0.48, 0.82),
    mouth: Mouth::Duct(0.30),
    yaw: 0.34,
    gloss: 0.4,
};
const WHISTLE_PIPE: Pipe = Pipe {
    long: 5.3,
    body: &[
        (0.0, 0.0, 0x20262b),
        (0.0, 0.07, 0x20262b),
        (0.07, 0.15, 0x20262b),
        (0.19, 0.155, SILVER),
        (0.20, 0.13, SILVER),
        (1.0, 0.13, DARK),
        (1.0, 0.0, DARK),
    ],
    holes: (6, 0.46, 0.88),
    mouth: Mouth::Duct(0.13),
    yaw: 0.34,
    gloss: 1.0,
};
const CANE_OF_TWO: Turned = &[
    (0.0, 0.0, REED),
    (0.0, 0.05, REED),
    (0.13, 0.055, RED),
    (0.15, 0.085, CANE),
    (0.17, 0.10, CANE),
    (0.34, 0.10, KNOT),
    (0.347, 0.11, CANE),
    (0.354, 0.10, CANE),
    (0.64, 0.10, KNOT),
    (0.647, 0.11, CANE),
    (0.654, 0.10, CANE),
    (1.0, 0.10, DARK),
    (1.0, 0.0, DARK),
];

fn pipe_of(kind: usize) -> Option<&'static Pipe> {
    Some(match kind {
        SHAKUHACHI => &SHAKUHACHI_PIPE,
        BANSURI => &BANSURI_PIPE,
        NEY => &NEY_PIPE,
        KAVAL => &KAVAL_PIPE,
        ZURNA => &ZURNA_PIPE,
        DIZI => &DIZI_PIPE,
        QUENA => &QUENA_PIPE,
        LOW_WHISTLE => &WHISTLE_PIPE,
        SHEHNAI => &SHEHNAI_PIPE,
        SUONA => &SUONA_PIPE,
        XIAO => &XIAO_PIPE,
        NATIVE => &NATIVE_PIPE,
        SHAWM => &SHAWM_PIPE,
        PIRI => &PIRI_PIPE,
        SULING => &SULING_PIPE,
        _ => return None,
    })
}

/// The three directions of a pipe: to its right, along it, and out of it to the player's fingers.
fn axes(a: P3, b: P3) -> (P3, P3, P3, f32) {
    let along = b - a;
    let d = along.unit();
    let near = p3(0.0, 0.42, 0.91);
    let out = (near - d * near.dot(d)).unit();
    (d.cross(out), d, out, along.length())
}

/// A pipe between two places, `big` times as wide as its row says.
fn turned(s: &mut Scene, a: P3, b: P3, body: &[(f32, f32, u32)], big: f32) {
    let (side, d, out, long) = axes(a, b);
    for w in body.windows(2) {
        let ((t0, r0, c), (t1, r1, _)) = (w[0], w[1]);
        // Short pieces, so that what lies in front is painted last.
        let parts = ((t1 - t0) * long / 0.3).ceil().max(1.0) as usize;
        for k in 0..parts {
            let at = |k: usize| k as f32 / parts as f32;
            let (u, v) = (at(k), at(k + 1));
            let piece =
                [((t0 + (t1 - t0) * u) * long, (r0 + (r1 - r0) * u) * big), ((t0 + (t1 - t0) * v) * long, (r0 + (r1 - r0) * v) * big)];
            s.lathe(a, &piece, 20, rgb(c), |q| side * q.x + d * q.y + out * q.z);
        }
    }
}

fn wide_at(body: &[(f32, f32, u32)], t: f32) -> f32 {
    let k = body.iter().rposition(|p| p.0 <= t).unwrap_or(0).min(body.len() - 2);
    let (p, q) = (body[k], body[k + 1]);
    p.1 + (q.1 - p.1) * ((t - p.0) / (q.0 - p.0).max(1e-4)).clamp(0.0, 1.0)
}

/// A colour between two others, as a number.
fn between_rows(a: u32, b: u32, t: f32) -> u32 {
    let one = |by: u32| {
        let (p, q) = ((a >> by & 255) as f32, (b >> by & 255) as f32);
        ((p + (q - p) * t) as u32) << by
    };
    one(16) | one(8) | one(0)
}

/// A round or long spot that lies on the pipe.
fn spot(pn: &Panel, cam: &Camera, at: P3, side: P3, d: P3, size: (f32, f32), c: Color32) {
    let round = (0..20).map(|k| {
        let (s, c) = (k as f32 / 20.0 * std::f32::consts::TAU).sin_cos();
        cam.see(at + d * (c * size.0) + side * (s * size.1)).0
    });
    draw::polygon(&pn.p, round.collect(), c);
}

/// The holes, closed from the mouth down.
fn holes(pn: &Panel, cam: &Camera, a: P3, b: P3, body: &[(f32, f32, u32)], (n, from, to): (usize, f32, f32), shut: f32) {
    let (side, d, out, long) = axes(a, b);
    for j in 0..n {
        let t = from + (to - from) * j as f32 / (n.max(2) - 1) as f32;
        let r = wide_at(body, t);
        let at = a + d * (t * long) + out * r;
        let size = (r * 0.46).clamp(0.036, 0.062);
        if shut > 0.0 && (j as f32 + 0.5) / (n as f32) < shut {
            let q = cam.see(at).0;
            light::halo(&pn.p, q, 100.0 * size, 13.0, clear(GOLD, 0.8));
            light::ball(&pn.p, q, 100.0 * size + 1.4, rgb(0xe9b48e), 0.35);
        } else {
            spot(pn, cam, at - side * 0.008, side, d, (size + 0.012, size + 0.012), clear(rgb(0xffffff), 0.32));
            spot(pn, cam, at, side, d, (size, size), rgb(DARK));
        }
    }
}

/// Soft shade of a pipe on the water behind it.
fn shade_of(pn: &Panel, cam: &Camera, a: P3, b: P3, body: &[(f32, f32, u32)], big: f32) {
    let (side, d, _, long) = axes(a, b);
    let mut low = Scene::new(Camera { centre: cam.centre + vec2(6.0, 15.0), ..*cam });
    let n = 30;
    let edge = |k: usize| {
        let t = k as f32 / n as f32;
        (a + d * (t * long), wide_at(body, t.min(0.999)) * big)
    };
    for k in 0..n {
        let (p, q) = (edge(k), edge(k + 1));
        for (u, v, from, to) in [(-0.09f32, 0.03f32, 0.0, 0.27), (0.03, -0.03, 0.27, 0.27), (-0.03, 0.09, 0.27, 0.0)] {
            // The middle strip goes from one side to the other, the two others fade outwards.
            let (l, r) = if u < -0.05 {
                (-1.0, -1.0)
            } else if v > 0.05 {
                (1.0, 1.0)
            } else {
                (-1.0, 1.0)
            };
            let at = |e: (P3, f32), s: f32, more: f32| e.0 + side * (s * e.1 + more);
            let (c0, c1) = (clear(DEEP, from), clear(DEEP, to));
            low.plain([at(p, l, u), at(q, l, u), at(q, r, v), at(p, r, v)], [c0, c0, c1, c1]);
        }
    }
    low.show(&pn.p);
}

/// Two blades of cane that open to the lips.
fn blades(s: &mut Scene, a: P3, d: P3, side: P3, wide: f32) {
    let back = |t: f32, u: f32| a - d * t + side * u;
    s.quad([back(0.0, -0.03), back(0.26, -wide), back(0.26, wide), back(0.0, 0.03)], rgb(REED));
    s.quad([back(0.24, -wide), back(0.31, -wide * 0.96), back(0.31, wide * 0.96), back(0.24, wide)], rgb(0xc99f52));
}

/// Draws the instrument if this file knows it.
pub fn show(pn: &mut Panel, kind: usize, field: Rect, shut: f32) -> bool {
    let sway = pn.sway(field);
    let eye = |yaw: f32| Camera::new(field.center() + vec2(0.0, -9.0), 100.0).turn(yaw + 0.10 * sway.x, 0.16 + 0.07 * sway.y).away(11.0);
    match kind {
        MIJWIZ => two_canes(pn, &eye(0.36), shut),
        HULUSI => gourd(pn, &eye(0.30), shut),
        GAIDA | UILLEANN => bag(pn, &eye(0.10), kind, shut),
        CRUMHORN => hook(pn, &eye(0.22), shut),
        _ => {
            let Some(q) = pipe_of(kind) else { return false };
            single(pn, &eye(q.yaw), q, kind, shut);
        }
    }
    true
}

fn single(pn: &Panel, cam: &Camera, q: &Pipe, kind: usize, shut: f32) {
    let (a, b) = (p3(-0.5 * q.long, 0.10, 0.0), p3(0.5 * q.long, -0.10, 0.0));
    let (side, d, out, long) = axes(a, b);
    let on = |t: f32| a + d * (t * long) + out * wide_at(q.body, t);
    shade_of(pn, cam, a, b, q.body, 1.0);
    let mut s = Scene::new(*cam);
    s.gloss = q.gloss;
    turned(&mut s, a, b, q.body, 1.0);
    if let Mouth::Reed(wide) = q.mouth {
        blades(&mut s, a, d, side, wide);
    }
    if kind == NATIVE {
        // The block that leads the air to the edge, tied down with two thongs.
        let r = 0.20;
        let foot = a + d * (0.245 * long) + out * (r - 0.02);
        s.bias = -0.5;
        for (from, to, high, wide, wood) in [(-0.24f32, 0.18f32, 0.07, 0.10, 0x7a4420), (-0.17, 0.11, 0.17, 0.055, 0xf0c884)] {
            let at = |t: f32, h: f32, u: f32| foot + d * t + out * h + side * u;
            let c = |h: f32| [at(from, h, -wide), at(to, h, -wide), at(to, h, wide), at(from, h, wide)];
            let (low, top) = (c(0.0), c(high));
            for k in 0..4 {
                let n = (k + 1) % 4;
                s.quad([low[k], low[n], top[n], top[k]], shade(rgb(wood), -0.12));
            }
            // What lies higher is painted later.
            s.bias -= 0.4;
            s.quad(top, rgb(wood));
            s.bias -= 0.4;
        }
        s.bias = 0.0;
    }
    s.show(&pn.p);
    match q.mouth {
        Mouth::Side(t) => spot(pn, cam, on(t), side, d, (0.095, 0.07), rgb(DARK)),
        Mouth::Duct(t) if kind != NATIVE => {
            spot(pn, cam, on(t), side, d, (0.075, 0.065), rgb(DARK));
            let e = on(t) + d * 0.05;
            spot(pn, cam, e, side, d, (0.035, 0.06), clear(rgb(0xffffff), 0.35));
        }
        Mouth::Duct(t) => spot(pn, cam, on(t), side, d, (0.08, 0.07), rgb(DARK)),
        Mouth::Notch => {
            spot(pn, cam, on(0.0) + d * 0.015, side, d, (0.11, 0.085), rgb(BONE));
            spot(pn, cam, on(0.0), side, d, (0.08, 0.06), rgb(DARK));
        }
        Mouth::Rim | Mouth::Reed(_) => {}
    }
    if kind == DIZI {
        // The paper over its own hole; it shivers while it buzzes.
        let at = on(0.33);
        let buzz = if pn.probe(2) > 0.0003 { 0.25 + 0.25 * (pn.time as f32 * 31.0).sin() } else { 0.0 };
        spot(pn, cam, at, side, d, (0.11, 0.095), rgb(0xe9e4d2));
        spot(pn, cam, at, side, d, (0.055, 0.05), between(rgb(0xc9c2ac), rgb(0xffffff), buzz * 2.0));
        // A tassel at the end.
        let foot = cam.see(b - d * 0.12 - out * 0.05).0;
        for k in 0..9 {
            let u = k as f32 - 4.0;
            let swing = 2.0 * (pn.time as f32 * 1.1).sin() + 0.4 * u;
            let c = if k % 2 == 0 { rgb(0xc8372c) } else { rgb(0x8c1f1a) };
            pn.p.line_segment([foot + vec2(u * 0.3, 20.0), foot + vec2(u * 1.1 + swing, 62.0 - u.abs())], light::Stroke::new(1.6, c));
        }
        pn.p.line_segment([foot, foot + vec2(0.0, 20.0)], light::Stroke::new(1.6, rgb(0xc8372c)));
        light::ball(&pn.p, foot + vec2(0.0, 18.0), 4.6, rgb(0x5fae8c), 0.8);
    }
    holes(pn, cam, a, b, q.body, q.holes, shut);
}

fn two_canes(pn: &Panel, cam: &Camera, shut: f32) {
    let mut s = Scene::new(*cam);
    s.gloss = 0.35;
    let ends = |k: f32| (p3(-2.2, 0.10 + 0.105 * k, -0.06 * k), p3(2.2, -0.08 + 0.105 * k, -0.06 * k));
    for k in [1.0, -1.0] {
        let (a, b) = ends(k);
        shade_of(pn, cam, a, b, CANE_OF_TWO, 1.0);
        turned(&mut s, a, b, CANE_OF_TWO, 1.0);
    }
    // Waxed thread holds them together.
    let (a, b) = (p3(-2.2, 0.10, 0.0), p3(2.2, -0.08, 0.0));
    let (side, d, out, long) = axes(a, b);
    s.bias = -0.3;
    for t in [0.20, 0.42, 0.93] {
        for k in 0..7 {
            let at = a + d * (t * long + 0.024 * k as f32) + out * 0.115;
            s.path(&[at - side * 0.21 - out * 0.09, at - side * 0.12, at + side * 0.12, at + side * 0.21 - out * 0.09], 2.0, rgb(0x5b2c1c));
        }
    }
    s.show(&pn.p);
    for k in [1.0, -1.0] {
        let (a, b) = ends(k);
        holes(pn, cam, a, b, CANE_OF_TWO, (6, 0.48, 0.88), shut);
    }
}

fn gourd(pn: &Panel, cam: &Camera, shut: f32) {
    const TUBE: Turned = &[
        (0.0, 0.10, 0x6e4a28),
        (0.02, 0.13, BRASS),
        (0.05, 0.13, 0x8a5f30),
        (0.055, 0.105, 0x8a5f30),
        (0.55, 0.105, NODE),
        (0.557, 0.115, 0x8a5f30),
        (0.564, 0.105, 0x8a5f30),
        (0.96, 0.105, BONE),
        (1.0, 0.11, DARK),
        (1.0, 0.0, DARK),
    ];
    // Two bellies that run into each other, and a thin neck to blow into.
    let body: [(f32, f32, u32); 41] = std::array::from_fn(|k| {
        let t = k as f32 / 40.0;
        let belly = |at: f32, half: f32, r: f32| r * (1.0 - ((t - at) / half).powi(2)).max(0.0).sqrt();
        let r = (belly(0.38, 0.19, 0.31).powi(4) + belly(0.76, 0.24, 0.53).powi(4) + (0.055f32 + 0.12 * t).powi(4) * (1.0 - t)).powf(0.25);
        (t, r, if t < 0.11 { BONE } else { between_rows(0xdc8f3a, 0xb8661f, t) })
    });
    let (a, b) = (p3(-2.7, 0.10, 0.0), p3(-0.35, 0.02, 0.0));
    let tubes = [
        (p3(-0.6, 0.30, -0.10), p3(1.35, 0.26, -0.10)),
        (p3(-0.6, -0.26, -0.02), p3(1.75, -0.34, -0.02)),
        (p3(-0.55, 0.02, 0.10), p3(2.7, -0.08, 0.10)),
    ];
    let mut s = Scene::new(*cam);
    s.gloss = 0.75;
    shade_of(pn, cam, a, b, &body, 1.0);
    turned(&mut s, a, b, &body, 1.0);
    for (k, (a, b)) in tubes.into_iter().enumerate() {
        let big = if k == 2 { 1.15 } else { 0.85 };
        shade_of(pn, cam, a, b, TUBE, big);
        turned(&mut s, a, b, TUBE, big);
    }
    // The drone sounds from its open end.
    s.show(&pn.p);
    drone_light(pn, cam, tubes[1].1);
    let (a, b) = tubes[2];
    holes(pn, cam, a, b, TUBE, (7, 0.20, 0.88), shut);
}

fn drone_light(pn: &Panel, cam: &Camera, at: P3) {
    if pn.v(DRONES) > 0.0 && pn.probe(2) > 0.0003 {
        light::halo(&pn.p, cam.see(at).0, 7.0, 24.0, clear(rgb(0xffffff), 0.75 * pn.v(DRONES).min(1.0)));
    }
}

fn bag(pn: &Panel, cam: &Camera, kind: usize, shut: f32) {
    const DRONE: Turned = &[
        (0.0, 0.10, 0x3a221a),
        (0.05, 0.075, 0x3a221a),
        (0.28, 0.075, BONE),
        (0.29, 0.12, BONE),
        (0.33, 0.12, 0x3a221a),
        (0.34, 0.065, 0x3a221a),
        (0.62, 0.065, BONE),
        (0.63, 0.11, BONE),
        (0.67, 0.11, 0x3a221a),
        (0.68, 0.06, 0x3a221a),
        (0.90, 0.075, 0x3a221a),
        (0.95, 0.13, BONE),
        (1.0, 0.13, DARK),
        (1.0, 0.0, DARK),
    ];
    const CHANTER: Turned = &[
        (0.0, 0.10, BONE),
        (0.04, 0.13, BONE),
        (0.08, 0.13, 0x3a221a),
        (0.09, 0.085, 0x3a221a),
        (0.90, 0.10, BONE),
        (0.93, 0.13, BONE),
        (1.0, 0.16, DARK),
        (1.0, 0.0, DARK),
    ];
    const METAL: Turned = &[
        (0.0, 0.10, BRASS),
        (0.04, 0.10, 0x241c1c),
        (0.05, 0.075, 0x241c1c),
        (0.45, 0.075, BRASS),
        (0.46, 0.095, BRASS),
        (0.50, 0.095, SILVER),
        (0.51, 0.05, SILVER),
        (0.86, 0.05, BONE),
        (0.88, 0.09, BONE),
        (1.0, 0.10, DARK),
        (1.0, 0.0, DARK),
    ];
    let goat = kind == GAIDA;
    let skin = if goat { 0xe7d3a8 } else { 0x2f6b4c };
    let breath = 1.0 + if pn.probe(2) > 0.0003 { 0.025 * (pn.time as f32 * 1.4).sin() } else { 0.0 };
    // A pear that lies on its side: its neck holds the chanter.
    let pear: [(f32, f32, u32); 33] = std::array::from_fn(|k| {
        let t = k as f32 / 32.0;
        let r = (std::f32::consts::PI * t.powf(0.80)).sin().max(0.0).powf(0.62) * (0.74 - 0.30 * t);
        (t, r * breath, skin)
    });
    let (a, b) = (p3(-1.75, -0.02, 0.0), p3(0.75, -0.30, 0.10));
    // Where the drones leave the bag and end, then the pipe for the breath, then the chanter.
    let (drones, more, chanter): (&[(P3, P3)], &[(P3, P3)], (P3, P3)) = if goat {
        (
            &[(p3(-0.95, 0.35, -0.1), p3(2.35, 1.02, -0.5))],
            &[(p3(-1.15, 0.42, 0.0), p3(-1.95, 1.12, 0.1))],
            (p3(0.62, -0.28, 0.1), p3(2.55, -0.82, 0.35)),
        )
    } else {
        (
            &[
                (p3(-0.1, 0.34, 0.0), p3(1.35, 0.52, 0.0)),
                (p3(-0.1, 0.52, -0.1), p3(1.95, 0.78, -0.1)),
                (p3(-0.1, 0.70, -0.2), p3(2.55, 1.06, -0.2)),
            ],
            &[],
            (p3(0.62, -0.28, 0.1), p3(2.55, -0.72, 0.35)),
        )
    };
    let mut s = Scene::new(*cam);
    s.gloss = if goat { 0.12 } else { 0.35 };
    shade_of(pn, cam, a, b, &pear, 1.0);
    turned(&mut s, a, b, &pear, 1.0);
    if !goat {
        // One stock for the three drones.
        turned(
            &mut s,
            p3(-0.75, 0.22, 0.05),
            p3(-0.02, 0.53, -0.08),
            &[(0.0, 0.2, 0x241c1c), (0.75, 0.24, BRASS), (0.80, 0.29, BRASS), (1.0, 0.29, 0x241c1c), (1.0, 0.0, DARK)],
            1.0,
        );
    }
    s.gloss = 0.7;
    for (a, b) in drones.iter().copied() {
        let row = if goat { DRONE } else { METAL };
        shade_of(pn, cam, a, b, row, 1.0);
        turned(&mut s, a, b, row, 1.0);
    }
    for (a, b) in more.iter().copied() {
        turned(&mut s, a, b, CHANTER, 0.8);
    }
    shade_of(pn, cam, chanter.0, chanter.1, CHANTER, 1.0);
    turned(&mut s, chanter.0, chanter.1, CHANTER, 1.0);
    s.show(&pn.p);
    for (_, b) in drones {
        drone_light(pn, cam, *b);
    }
    holes(pn, cam, chanter.0, chanter.1, CHANTER, (8, 0.16, 0.85), shut);
}

fn hook(pn: &Panel, cam: &Camera, shut: f32) {
    const STEM: Turned = &[
        (0.0, 0.0, DARK),
        (0.0, 0.06, 0x8a4a22),
        (0.03, 0.10, 0x8a4a22),
        (0.05, 0.19, 0x8a4a22),
        (0.24, 0.20, BRASS),
        (0.25, 0.22, BRASS),
        (0.275, 0.22, 0xa85c2a),
        (0.28, 0.125, 0xa85c2a),
        (1.0, 0.125, 0xa85c2a),
    ];
    let (a, b) = (p3(-2.6, 0.18, 0.0), p3(1.45, -0.30, 0.0));
    shade_of(pn, cam, a, b, STEM, 1.0);
    let mut s = Scene::new(*cam);
    s.gloss = 0.5;
    turned(&mut s, a, b, STEM, 1.0);
    // The end bends up like a walking stick and gets wider.
    let (_, d, _, _) = axes(a, b);
    let up = p3(-d.y, d.x, 0.0);
    let n = 24;
    let at = |k: usize| {
        let t = k as f32 / n as f32 * 2.7;
        b + d * (0.62 * t.sin()) + up * (0.62 * (1.0 - t.cos()))
    };
    let wide = |k: usize| 0.125 + 0.11 * (k as f32 / n as f32).powi(2);
    for k in 0..n {
        turned(&mut s, at(k), at(k + 1), &[(-0.25, wide(k), 0xa85c2a), (1.25, wide(k + 1), 0xa85c2a)], 1.0);
    }
    turned(&mut s, at(n - 1), at(n), &[(1.0, wide(n) + 0.02, 0x6a3416), (1.12, wide(n) + 0.02, DARK), (1.12, 0.0, DARK)], 1.0);
    s.show(&pn.p);
    holes(pn, cam, a, b, STEM, (8, 0.36, 0.94), shut);
}
