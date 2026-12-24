//! Bodies: the few low resonances of every instrument come from measurements, as published for the
//! violin family; above them the modes lie so close that only their statistics count. The first
//! echoes of the stage are part of the same response.

use std::f32::consts::{PI, TAU};
use wright_dsp::Rng;
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::spectrum::fade_tail;

/// A resonance: frequency in Hz, sharpness, strength.
type Peak = (f32, f32, f32);

#[derive(Clone, Copy, Debug)]
pub struct Shell {
    /// The low modes one by one: air, then the strong bending modes of the plates.
    pub low: &'static [Peak],
    /// Sharpness of the many modes above.
    pub q: f32,
    /// Usual distance between them in Hz.
    pub gap: f32,
    /// Level of the plain between the low modes and the hill, and the hill of the bridge: place,
    /// width in octaves, strength.
    pub plain: f32,
    pub hill: (f32, f32, f32),
    /// Where the treble starts to fall and how steeply, in dB per octave.
    pub edge: (f32, f32),
}

pub const VIOLIN: Shell = Shell {
    low: &[(276.0, 17.0, 1.0), (404.0, 38.0, 0.45), (447.0, 36.0, 1.25), (542.0, 34.0, 1.45), (693.0, 32.0, 0.6), (805.0, 34.0, 0.75)],
    q: 42.0,
    gap: 42.0,
    plain: 0.42,
    hill: (2500.0, 0.62, 0.72),
    edge: (3600.0, 13.0),
};
pub const VIOLA: Shell = Shell {
    low: &[(224.0, 16.0, 1.0), (322.0, 34.0, 0.4), (362.0, 34.0, 1.2), (438.0, 32.0, 1.35), (560.0, 30.0, 0.7), (655.0, 30.0, 0.7)],
    q: 38.0,
    gap: 34.0,
    plain: 0.46,
    hill: (1750.0, 0.7, 0.55),
    edge: (2700.0, 13.0),
};
pub const CELLO: Shell = Shell {
    low: &[
        (98.0, 15.0, 1.0),
        (147.0, 26.0, 0.45),
        (176.0, 28.0, 1.25),
        (203.0, 28.0, 1.2),
        (279.0, 26.0, 0.7),
        (340.0, 26.0, 0.65),
        (430.0, 26.0, 0.6),
    ],
    q: 34.0,
    gap: 17.0,
    plain: 0.44,
    hill: (1900.0, 0.95, 0.42),
    edge: (2700.0, 14.0),
};
pub const BASS: Shell = Shell {
    low: &[(61.0, 14.0, 1.0), (99.0, 20.0, 1.15), (118.0, 22.0, 0.9), (159.0, 22.0, 0.8), (208.0, 22.0, 0.7), (265.0, 22.0, 0.65)],
    q: 28.0,
    gap: 11.0,
    plain: 0.46,
    hill: (780.0, 0.9, 0.34),
    edge: (1300.0, 11.0),
};
pub const FIDDLE: Shell = Shell {
    low: &[(288.0, 15.0, 0.9), (416.0, 34.0, 0.5), (469.0, 34.0, 1.2), (566.0, 32.0, 1.3), (742.0, 30.0, 0.8), (880.0, 30.0, 0.9)],
    q: 40.0,
    gap: 46.0,
    plain: 0.55,
    hill: (2900.0, 0.7, 0.85),
    edge: (4600.0, 12.0),
};
pub const HARDANGER: Shell = Shell {
    low: &[(296.0, 16.0, 0.9), (428.0, 40.0, 0.6), (492.0, 40.0, 1.2), (601.0, 38.0, 1.2), (781.0, 36.0, 0.9)],
    q: 52.0,
    gap: 52.0,
    plain: 0.5,
    hill: (3200.0, 0.75, 1.0),
    edge: (5200.0, 12.0),
};
pub const KEYED: Shell = Shell {
    low: &[(212.0, 14.0, 0.8), (341.0, 28.0, 1.0), (418.0, 30.0, 1.2), (520.0, 30.0, 0.8), (690.0, 28.0, 0.9)],
    q: 46.0,
    gap: 40.0,
    plain: 0.6,
    hill: (2300.0, 0.9, 0.7),
    edge: (4300.0, 12.0),
};
pub const TREBLE_VIOL: Shell = Shell {
    low: &[(243.0, 14.0, 0.9), (338.0, 28.0, 0.8), (402.0, 28.0, 1.15), (497.0, 28.0, 1.0), (640.0, 26.0, 0.8)],
    q: 34.0,
    gap: 40.0,
    plain: 0.5,
    hill: (1900.0, 0.8, 0.35),
    edge: (2900.0, 13.0),
};
pub const BASS_VIOL: Shell = Shell {
    low: &[(108.0, 14.0, 0.95), (168.0, 24.0, 0.8), (201.0, 26.0, 1.15), (242.0, 26.0, 1.0), (318.0, 24.0, 0.8), (405.0, 24.0, 0.7)],
    q: 32.0,
    gap: 20.0,
    plain: 0.5,
    hill: (1500.0, 1.0, 0.36),
    edge: (2500.0, 13.0),
};
/// Skins have few and broad modes, which gives the sound a voice of its own.
pub const ERHU: Shell = Shell {
    low: &[(405.0, 9.0, 0.7), (712.0, 11.0, 1.1), (1010.0, 13.0, 1.2), (1480.0, 14.0, 0.75), (2090.0, 15.0, 0.95), (2720.0, 16.0, 0.8)],
    q: 18.0,
    gap: 260.0,
    plain: 0.30,
    hill: (2400.0, 0.7, 0.4),
    edge: (3900.0, 14.0),
};
pub const SARANGI: Shell = Shell {
    low: &[(236.0, 9.0, 0.7), (418.0, 11.0, 1.1), (633.0, 12.0, 1.0), (905.0, 13.0, 0.9), (1340.0, 14.0, 0.9), (1910.0, 15.0, 0.6)],
    q: 20.0,
    gap: 150.0,
    plain: 0.38,
    hill: (1700.0, 0.9, 0.35),
    edge: (3100.0, 13.0),
};
pub const OCTOBASS: Shell = Shell {
    low: &[(33.0, 12.0, 1.0), (52.0, 16.0, 1.1), (66.0, 18.0, 0.9), (88.0, 18.0, 0.9), (121.0, 18.0, 0.7), (160.0, 18.0, 0.7)],
    q: 24.0,
    gap: 8.0,
    plain: 0.5,
    hill: (480.0, 1.0, 0.35),
    edge: (850.0, 10.0),
};

/// What the knobs do to a shell, and where it stands.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    /// 1 is the usual size, 1.2 a fifth larger.
    pub size: f32,
    pub ring: f32,
    /// Strength of the air in the f-holes, of the bridge hill, and a tilt, all -1 to 1.
    pub air: f32,
    pub hill: f32,
    pub bright: f32,
    /// 0 none, 1 mute, 2 practice mute.
    pub mute: usize,
    pub seed: u32,
}

/// Seat on the stage, in metres from the microphones: to the right, and away from them.
#[derive(Clone, Copy, Debug)]
pub struct Seat {
    pub x: f32,
    pub y: f32,
    /// Size of the stage, 0 to 1, and how much of its echo is heard.
    pub stage: f32,
    pub echo: f32,
    pub width: f32,
}

/// Force on the bridge to sound at two places, `len` samples each.
pub fn responses(s: &Shell, k: &Shape, rate: f32, len: usize) -> [Vec<f32>; 2] {
    let mut out = [vec![0f32; len], vec![0f32; len]];
    let mut rng = Rng::new(k.seed * 131 + 11);
    let scale = 1.0 / k.size;
    let tilt = |f: f32| 2f32.powf(k.bright * 0.55 * (f / 900.0).log2().clamp(-2.0, 3.0));
    // A weight on the bridge moves its hill down and shuts the treble out.
    let (mute_at, mute_slope, drop): (f32, f32, f32) =
        [(1e9, 0.0, 1.0), (1500.0 * scale, 1.25, 0.62), (700.0 * scale, 1.7, 0.42)][k.mute.min(2)];
    let muffle = |f: f32| if f > mute_at { (mute_at / f).powf(mute_slope) } else { 1.0 };
    let mut add = |f: f32, q: f32, a: [f32; 2]| {
        if f > rate * 0.45 {
            return;
        }
        let alpha = PI * f / q;
        let loss = (-alpha / rate).exp();
        let (sin, cos) = (TAU * f / rate).sin_cos();
        let (cos, sin) = (cos * loss, sin * loss);
        // Slightly different phases, as every mode has its own way to the ear.
        let turn = 0.6 * ((f * 0.37).sin());
        let (mut x, mut y) = (turn.cos(), turn.sin());
        let n = ((7.6 / alpha * rate) as usize).min(len);
        for i in 0..n {
            out[0][i] += x * a[0];
            out[1][i] += x * a[1];
            (x, y) = (cos * x - sin * y, sin * x + cos * y);
        }
    };
    let mut sign = 1.0;
    for (i, (f, q, g)) in s.low.iter().enumerate() {
        let f = f * scale * (1.0 + 0.012 * rng.bell());
        let q = q * k.ring;
        let g = g * if i == 0 { 2f32.powf(k.air * 1.2) } else { 1.0 } * (1.0 + 0.12 * rng.bell()) * tilt(f) * muffle(f) * drop.sqrt();
        let a = TAU * f * g / (q * rate) * sign;
        add(f, q, [a, a * (1.0 + 0.10 * rng.bell())]);
        if i % 2 == 1 {
            sign = -sign;
        }
    }
    let last = s.low.last().map_or(300.0, |p| p.0);
    let mut f = last * 1.12;
    while f < 13_000.0 {
        let gap = s.gap * (1.0 + (f / 7000.0).powi(2));
        let here = f * scale;
        f += gap * (0.3 + 1.4 * rng.unit());
        let hill = s.hill.2 * 2f32.powf(k.hill * 1.3) * (-0.5 * ((here / (s.hill.0 * scale)).log2() / s.hill.1).powi(2)).exp();
        let falls = if here > s.edge.0 * scale { (s.edge.0 * scale / here).powf(s.edge.1 / 6.02) } else { 1.0 };
        let level = (s.plain * falls.powf(0.8) + hill * falls) * tilt(here) * muffle(here) * drop;
        // Wood swallows more in the treble.
        let q = (s.q * k.ring / (1.0 + here / 9000.0)).max(4.0);
        let alpha = PI * here / q;
        let sigma = 2.0 * level / rate * (2.0 * alpha * gap * scale).sqrt() * 1.6;
        // Up to about two wavelengths across the body it sounds the same everywhere, above that
        // every direction gets its own share.
        let same = 1.0 / (1.0 + (here / (s.hill.0 * scale * 0.55)).powi(2));
        let a = rng.bell() * sigma * 2.0;
        let b = rng.bell() * sigma * 2.0;
        let side = same.sqrt() * a + (1.0 - same).sqrt() * b;
        add(here, q, [a, side]);
    }
    let floor = s.low[0].0 * scale * 0.72;
    for side in &mut out {
        let mut high = Biquad::new(Coeffs::highpass(floor as f64, 0.8, rate as f64));
        for x in side.iter_mut() {
            *x = high.tick(*x as f64) as f32;
        }
        fade_tail(side, len / 4);
    }
    out
}

/// Adds the way from the seat to the microphones and the first echoes from floor, walls and
/// ceiling.
pub fn staged(body: [Vec<f32>; 2], seat: &Seat, rate: f32) -> [Vec<f32>; 2] {
    if seat.echo <= 0.0 {
        return body;
    }
    let (wide, deep, high) = (7.0 + 14.0 * seat.stage, 6.0 + 16.0 * seat.stage, 4.0 + 8.0 * seat.stage);
    let len = body[0].len();
    let source = [seat.x.clamp(-wide * 0.45, wide * 0.45), seat.y.min(deep * 0.9), 1.1];
    let mut out = [body[0].clone(), body[1].clone()];
    for (side, out) in out.iter_mut().enumerate() {
        let mic = [(side as f32 - 0.5) * 0.4 * (0.2 + seat.width), 0.0, 1.9];
        let far = |s: [f32; 3]| ((s[0] - mic[0]).powi(2) + (s[1] - mic[1]).powi(2) + (s[2] - mic[2]).powi(2)).sqrt();
        let direct = far(source).max(0.4);
        let images = [
            ([source[0], source[1], -source[2]], 0.72, 2.0),
            ([-wide - source[0], source[1], source[2]], 0.62, 3.0),
            ([wide - source[0], source[1], source[2]], 0.62, 3.0),
            ([source[0], 2.0 * deep - source[1], source[2]], 0.6, 4.0),
            ([source[0], source[1], 2.0 * high - source[2]], 0.55, 4.0),
            ([-wide - source[0], 2.0 * deep - source[1], source[2]], 0.42, 6.0),
            ([wide - source[0], 2.0 * deep - source[1], source[2]], 0.42, 6.0),
            ([-wide - source[0], source[1], 2.0 * high - source[2]], 0.38, 7.0),
            ([wide - source[0], source[1], 2.0 * high - source[2]], 0.38, 7.0),
        ];
        for (image, keep, dull) in images {
            let d = far(image);
            let at = ((d - direct) / 343.0 * rate).max(1.0) as usize;
            let g = seat.echo * keep * direct / d;
            // Walls of wood and plaster return less treble.
            let mut low = 0.0;
            let k = 1.0 / (1.0 + dull * rate / 48_000.0);
            for i in at..len {
                low += (body[side][i - at] - low) * k;
                out[i] += low * g * 1.25;
            }
        }
    }
    out
}

/// Loudness of a response for a string whose partials fall by 6 dB per octave, so that all bodies
/// come out equally loud.
pub fn weight(ir: &[Vec<f32>; 2], from: f32, to: f32, rate: f32) -> f32 {
    let mut sum = 0.0;
    let mut count = 0.0;
    let mut note = from;
    while note < to {
        let mut power = 0f32;
        for n in 1..=16 {
            let f = note * n as f32;
            if f > 9000.0f32.min(rate * 0.45) {
                break;
            }
            for side in ir {
                let g = wright_dsp::spectrum::response_at(side, f as f64, rate as f64) as f32 / n as f32;
                power += 0.5 * g * g;
            }
        }
        sum += power.max(1e-12).ln();
        count += 1.0;
        note *= 1.19;
    }
    (0.5 * sum / f32::max(count, 1.0)).exp()
}
