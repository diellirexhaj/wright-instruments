//! Loudspeaker boxes in front of microphones, worked out from the size of the cones, the box and
//! the place of the microphone, and turned into impulse responses.

use std::f64::consts::PI;
use wright_dsp::spectrum::{minimum_phase_ir, response_at};
use wright_dsp::{Rng, db_to_gain};

/// A loudspeaker: the places where its curve bends, in Hz and dB.
type Curve = &'static [(f64, f64)];

pub struct Box {
    pub name: &'static str,
    cone: Curve,
    /// Radius of a cone in metres.
    radius: f64,
    /// Places of the other cones, seen from the one with the microphone.
    others: &'static [(f64, f64)],
    /// Bass corner of the box and its sharpness.
    low: (f64, f64),
    open: bool,
    /// Has a horn for the treble.
    horn: bool,
}

const TWELVE: Curve = &[
    (60.0, -4.0),
    (100.0, 0.0),
    (250.0, 0.0),
    (450.0, -3.0),
    (800.0, 0.0),
    (1300.0, 0.5),
    (1700.0, 2.0),
    (2300.0, 7.0),
    (3000.0, 5.5),
    (3600.0, 6.5),
    (4500.0, 3.0),
    (5200.0, -4.0),
    (6500.0, -14.0),
    (8000.0, -21.0),
    (12_000.0, -30.0),
];
const HARD_TWELVE: Curve = &[
    (60.0, -3.0),
    (100.0, 0.0),
    (300.0, 1.0),
    (500.0, 1.0),
    (900.0, 0.0),
    (1500.0, 1.5),
    (2200.0, 5.0),
    (3000.0, 6.0),
    (4000.0, 4.0),
    (5000.0, -2.0),
    (6000.0, -13.0),
    (8000.0, -22.0),
    (12_000.0, -28.0),
];
const EIGHT: Curve = &[
    (100.0, -3.0),
    (180.0, 0.0),
    (400.0, -1.0),
    (700.0, 1.0),
    (1200.0, 4.0),
    (2000.0, 6.0),
    (3000.0, 8.0),
    (4500.0, 6.0),
    (6000.0, 0.0),
    (8000.0, -9.0),
    (12_000.0, -20.0),
];
const BASS_TEN: Curve = &[
    (40.0, -2.0),
    (80.0, 0.0),
    (200.0, 0.5),
    (400.0, -2.0),
    (800.0, -1.0),
    (1200.0, 1.0),
    (1800.0, 4.0),
    (2600.0, 5.5),
    (3400.0, 3.0),
    (4200.0, -4.0),
    (5500.0, -13.0),
    (8000.0, -22.0),
    (12_000.0, -30.0),
];
const BASS_TWELVE: Curve = &[
    (40.0, -1.0),
    (80.0, 0.0),
    (250.0, 0.0),
    (500.0, -2.5),
    (900.0, -1.0),
    (1500.0, 2.0),
    (2200.0, 4.0),
    (3000.0, 1.0),
    (3800.0, -5.0),
    (5000.0, -14.0),
    (8000.0, -24.0),
    (12_000.0, -32.0),
];
const BASS_FIFTEEN: Curve = &[
    (35.0, -1.0),
    (70.0, 0.5),
    (200.0, 0.5),
    (400.0, -2.0),
    (800.0, -2.0),
    (1300.0, 1.5),
    (1900.0, 2.5),
    (2600.0, -3.0),
    (3500.0, -11.0),
    (5000.0, -19.0),
    (8000.0, -28.0),
    (12_000.0, -36.0),
];
const BASS_EIGHTEEN: Curve = &[
    (30.0, 0.0),
    (60.0, 1.0),
    (180.0, 0.5),
    (400.0, -2.0),
    (700.0, -1.0),
    (1100.0, 1.0),
    (1600.0, -1.0),
    (2200.0, -8.0),
    (3500.0, -18.0),
    (8000.0, -34.0),
    (12_000.0, -40.0),
];
const MODERN_TEN: Curve = &[
    (40.0, -1.0),
    (80.0, 0.0),
    (250.0, 0.0),
    (600.0, -1.0),
    (1200.0, 0.0),
    (2000.0, 2.0),
    (3000.0, 3.0),
    (4200.0, 1.0),
    (5500.0, -7.0),
    (8000.0, -18.0),
    (12_000.0, -26.0),
];

const QUAD: &[(f64, f64)] = &[(0.29, 0.0), (0.0, 0.29), (0.29, 0.29)];
const EIGHT_OF_THEM: &[(f64, f64)] = &[(0.29, 0.0), (0.0, 0.28), (0.29, 0.28), (0.0, -0.28), (0.29, -0.28), (0.0, 0.56), (0.29, 0.56)];

pub const GUITAR: &[Box] = &[
    Box { name: "Combo, one 12", cone: TWELVE, radius: 0.13, others: &[], low: (85.0, 0.7), open: true, horn: false },
    Box { name: "Combo, two 12", cone: TWELVE, radius: 0.13, others: &[(0.31, 0.0)], low: (80.0, 0.8), open: true, horn: false },
    Box {
        name: "Stack, four 12",
        cone: HARD_TWELVE,
        radius: 0.13,
        others: &[(0.33, 0.0), (0.0, 0.33), (0.33, 0.33)],
        low: (92.0, 1.0),
        open: false,
        horn: false,
    },
    Box { name: "Small, one 8", cone: EIGHT, radius: 0.08, others: &[], low: (135.0, 0.9), open: true, horn: false },
];

pub const BASS: &[Box] = &[
    Box { name: "Eight 10", cone: BASS_TEN, radius: 0.105, others: EIGHT_OF_THEM, low: (58.0, 0.8), open: false, horn: false },
    Box { name: "Four 10", cone: BASS_TEN, radius: 0.105, others: QUAD, low: (54.0, 0.8), open: false, horn: false },
    Box { name: "Four 10 and horn", cone: MODERN_TEN, radius: 0.105, others: QUAD, low: (45.0, 0.75), open: false, horn: true },
    Box { name: "Two 10 and horn", cone: MODERN_TEN, radius: 0.105, others: &[(0.0, 0.28)], low: (50.0, 0.75), open: false, horn: true },
    Box { name: "Two 12", cone: BASS_TWELVE, radius: 0.13, others: &[(0.0, 0.33)], low: (46.0, 0.75), open: false, horn: false },
    Box { name: "One 15", cone: BASS_FIFTEEN, radius: 0.165, others: &[], low: (42.0, 0.8), open: false, horn: false },
    Box { name: "One 18", cone: BASS_EIGHTEEN, radius: 0.20, others: &[], low: (34.0, 0.8), open: false, horn: false },
    Box {
        name: "Four 12",
        cone: HARD_TWELVE,
        radius: 0.13,
        others: &[(0.33, 0.0), (0.0, 0.33), (0.33, 0.33)],
        low: (80.0, 1.0),
        open: false,
        horn: false,
    },
];

/// Microphones: name, curve against 1 kHz, and share of the pressure gradient, which adds bass
/// close to the cone.
pub const MICS: &[(&str, Curve, f64)] = &[
    (
        "Dynamic",
        &[
            (50.0, -9.0),
            (100.0, -4.0),
            (200.0, 0.0),
            (1000.0, 0.0),
            (3000.0, 2.0),
            (5500.0, 6.0),
            (7000.0, 3.0),
            (10_000.0, 2.0),
            (15_000.0, -8.0),
        ],
        0.3,
    ),
    (
        "Large dynamic",
        &[
            (40.0, -1.0),
            (70.0, 3.0),
            (120.0, 1.5),
            (300.0, -3.0),
            (600.0, -3.5),
            (1000.0, 0.0),
            (2500.0, 4.0),
            (5000.0, 7.0),
            (8000.0, 2.0),
            (15_000.0, -9.0),
        ],
        0.4,
    ),
    (
        "Wide dynamic",
        &[(40.0, -2.0), (100.0, 0.0), (500.0, 0.0), (1000.0, 0.0), (2500.0, 1.5), (4500.0, 4.0), (8000.0, 1.0), (15_000.0, -6.0)],
        0.2,
    ),
    ("Ribbon", &[(40.0, -1.0), (1000.0, 0.0), (3000.0, -0.5), (5000.0, -1.5), (8000.0, -3.5), (10_000.0, -5.0), (15_000.0, -12.0)], 1.0),
    ("Condenser", &[(40.0, -1.0), (100.0, 0.0), (2000.0, 0.0), (5000.0, 1.0), (9000.0, 3.0), (12_000.0, 2.5), (16_000.0, 0.0)], 0.5),
    ("Measuring", &[(20.0, 0.0), (20_000.0, 0.0)], 0.0),
];

/// Where the microphone stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub mic: usize,
    /// 0 is in front of the centre of the cone, 1 at its edge.
    pub off: f64,
    /// 0 touches the cloth, 1 is a metre away.
    pub far: f64,
    /// Level of the horn, 0 to 1.
    pub horn: f64,
}

fn curve(c: Curve, f: f64) -> f64 {
    let k = c.partition_point(|p| p.0 < f);
    if k == 0 {
        return c[0].1 - if c[0].0 > 30.0 { 0.0 } else { 0.0 };
    }
    let Some(&(b, y)) = c.get(k) else {
        return c[c.len() - 1].1 - 12.0 * (f / c[c.len() - 1].0).log2();
    };
    let (a, x) = c[k - 1];
    let t = (f / a).ln() / (b / a).ln();
    // Smooth bends, because a cone has no corners.
    let t = t * t * (3.0 - 2.0 * t);
    x + (y - x) * t
}

fn magnitude(b: &Box, s: &Spot, f: f64) -> f64 {
    let k = 2.0 * PI * f / 343.0;
    let off = s.off.clamp(0.0, 1.0) * b.radius * 0.95;
    let far = 0.02 + s.far.clamp(0.0, 1.0).powi(2) * 0.98;
    // Above some 2 kHz only the middle of the cone still moves in one piece.
    let r = 0.025 + (b.radius - 0.025) / (1.0 + (f / 2500.0).powi(2)).sqrt();
    let (mut re, mut im, mut loose, mut own) = (0.0, 0.0, 0.0, 0.0);
    let (mut fr, mut fi) = (0.0, 0.0);
    for ring in 0..4 {
        let q = r * ((ring as f64 + 0.5) / 4.0).sqrt();
        let deep = 0.05 * (1.0 - q / b.radius);
        let (sin, cos) = (k * deep).sin_cos();
        fr += 8.0 * cos;
        fi -= 8.0 * sin;
        for spoke in 0..8 {
            let (sin, cos) = (2.0 * PI * (spoke as f64 + 0.5) / 8.0).sin_cos();
            for (n, (ox, oy)) in std::iter::once(&(0.0, 0.0)).chain(b.others).enumerate() {
                let d = ((q * cos + off + ox).powi(2) + (q * sin + oy).powi(2) + (far + deep + 0.015).powi(2)).sqrt();
                let (s, c) = (k * d).sin_cos();
                re += c / d;
                im -= s / d;
                loose += 1.0 / (d * d);
                own += if n == 0 { 1.0 / d } else { 0.0 };
            }
        }
    }
    if b.open {
        // The back of the cone comes round the side with the opposite sign.
        let d = far + 0.55;
        let level = 32.0 * (1.0 + b.others.len() as f64) / (1.0 + (f / 700.0).powi(2)).sqrt() / d;
        let (s, c) = (k * d).sin_cos();
        re -= level * c;
        im += level * s;
    }
    let near = (0.9 * (re * re + im * im) + 3.2 * loose).sqrt() / own;
    let flat = ((0.9 * (fr * fr + fi * fi) + 0.1 * 1024.0) / 1024.0).sqrt();
    let x = f / b.low.0;
    let box_low = x * x / ((1.0 - x * x).powi(2) + (x / b.low.1).powi(2)).sqrt();
    let (_, mic, gradient) = MICS[s.mic.min(MICS.len() - 1)];
    let edge = (far + 0.04).hypot(b.radius);
    let close = (1.0 + (gradient * 343.0 / (2.0 * PI * edge) / f).powi(2)).sqrt()
        / (1.0 + (gradient * 343.0 / (2.0 * PI * edge) / 200.0).powi(2)).sqrt();
    let mut y = db_to_gain(curve(b.cone, f) + curve(mic, f)) * box_low * near / flat * close;
    if b.horn && s.horn > 0.0 {
        let up = (f / 3800.0).powi(3) / (1.0 + (f / 3800.0).powi(6)).sqrt();
        let end = 1.0 / (1.0 + (f / 15_000.0).powi(6)).sqrt();
        y += 1.1 * s.horn * up * end * db_to_gain(curve(mic, f));
    }
    y
}

/// The response of a box with one microphone. Its level is even between 100 Hz and 3 kHz.
pub fn response(b: &Box, s: &Spot, rate: f32) -> Vec<f32> {
    // The curve is smooth, so it is worked out at some places and drawn between them.
    let points: Vec<f64> = (0..=176).map(|k| magnitude(b, s, 20.0 * 2f64.powf(k as f64 / 17.0))).collect();
    // Small bumps from the paper of the cone, different for every box.
    let mut rng = Rng::new(b.name.bytes().map(|c| c as u32).sum::<u32>() + 3);
    let bumps: Vec<f64> =
        points.iter().enumerate().map(|(k, _)| if k > 85 { rng.bell() as f64 * 1.6 } else { rng.bell() as f64 * 0.4 }).collect();
    let at = |f: f64| {
        let p = (17.0 * (f.max(5.0) / 20.0).log2()).clamp(0.0, 175.9);
        let (i, t) = (p as usize, p.fract());
        let y = points[i] * (1.0 - t) + points[i + 1] * t;
        let low = if f < 20.0 { (f / 20.0).powi(2) } else { 1.0 };
        y * low * db_to_gain(bumps[i] * (1.0 - t) + bumps[i + 1] * t)
    };
    let mut ir = minimum_phase_ir(rate as f64, (0.045 * rate) as usize, at);
    level(&mut ir, rate);
    ir
}

/// The curve in dB from 20 Hz to 20 kHz at `n` places, for a picture.
pub fn curve_of(b: &Box, s: &Spot, n: usize) -> Vec<f32> {
    let y: Vec<f64> = (0..n).map(|k| magnitude(b, s, 20.0 * 1000f64.powf(k as f64 / (n - 1) as f64)).max(1e-6)).collect();
    let mean = (y.iter().skip(n / 4).take(n / 2).map(|x| x * x).sum::<f64>() / (n / 2) as f64).sqrt();
    y.iter().map(|x| (20.0 * (x / mean).log10()) as f32).collect()
}

/// Brings a response to a mean gain of one between 100 Hz and 3 kHz.
pub fn level(ir: &mut [f32], rate: f32) {
    let power: f64 = (0..30).map(|k| response_at(ir, 100.0 * 30f64.powf(k as f64 / 29.0), rate as f64).powi(2)).sum::<f64>() / 30.0;
    let g = 1.0 / power.sqrt().max(1e-9);
    ir.iter_mut().for_each(|x| *x *= g as f32);
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::gain_to_db;

    #[test]
    fn boxes_behave_like_loudspeakers() {
        let rate = 48_000.0;
        let at = |ir: &[f32], f: f64| gain_to_db(response_at(ir, f, rate as f64));
        for b in GUITAR.iter().chain(BASS) {
            let mid = response(b, &Spot { mic: 0, off: 0.0, far: 0.15, horn: 0.0 }, rate);
            let edge = response(b, &Spot { mic: 0, off: 1.0, far: 0.15, horn: 0.0 }, rate);
            println!(
                "{:<18} 40 Hz {:>6.1}  100 Hz {:>5.1}  1 kHz {:>5.1}  3 kHz {:>5.1}  8 kHz {:>6.1}",
                b.name,
                at(&mid, 40.0),
                at(&mid, 100.0),
                at(&mid, 1000.0),
                at(&mid, 3000.0),
                at(&mid, 8000.0)
            );
            // Nothing above the voice of a cone, and off the centre it gets darker.
            assert!(at(&mid, 9000.0) < at(&mid, 1000.0) - 8.0, "{}", b.name);
            let tilt = |ir: &[f32]| at(ir, 3000.0) - at(ir, 300.0);
            assert!(tilt(&edge) < tilt(&mid) - 1.0, "{}: {} {}", b.name, tilt(&edge), tilt(&mid));
        }
    }
}
