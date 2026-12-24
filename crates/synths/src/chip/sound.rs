//! What the old chips did: waves of a few steps, noise from a shift register, short crude
//! recordings of drums. Every step is rounded at its exact place, so that the edges are those of
//! the chip and not those of the computer.

use crate::analog::osc::Rounder;
use wright_dsp::Rng;

pub const CHIPS: &[&str] = &[
    "Pulse",
    "Triangle in steps",
    "Noise",
    "Wave of 32",
    "Home saw",
    "Home triangle",
    "Home pulse",
    "Home mixed",
    "Home noise",
    "Arcade square",
    "Two operators",
    "Four operators",
    "One bit",
    "Drums",
];

pub mod chip {
    pub const PULSE: usize = 0;
    pub const STAIRS: usize = 1;
    pub const NOISE: usize = 2;
    pub const WAVE: usize = 3;
    pub const SAW: usize = 4;
    pub const TRIANGLE: usize = 5;
    pub const WIDE: usize = 6;
    pub const MIXED: usize = 7;
    pub const HOME_NOISE: usize = 8;
    pub const ARCADE: usize = 9;
    pub const FM2: usize = 10;
    pub const FM4: usize = 11;
    pub const BIT: usize = 12;
    pub const DRUMS: usize = 13;
}

/// Waves of 32 steps with 16 heights, as letters from 0 to f. The first is the player's own.
pub const WAVES: &[(&str, &str)] = &[
    ("Own", "89abcdeffedcba987654321001234567"),
    ("Soft lead", "8acdeeffffeedca87532110000112357"),
    ("Hollow", "fffeedccba98877889abccddeeffffff"),
    ("Bass", "ffffffffeeddccbba987654321000000"),
    ("Saw", "00112233445566778899aabbccddeeff"),
    ("Two hills", "8cefec8404678876028cefec84046788"),
    ("Organ", "8ceffc97689a863002589a8679dffdb7"),
    ("Voice", "8bdefedb8656789987530011246898a9"),
    ("Bell", "8f3c0d5a1e6b295c8f2a6d3b0c7e4919"),
    ("Reed", "ffff0000ffff00ff00ff0f0f00000000"),
    ("Square", "ffffffffffffffff0000000000000000"),
    ("Narrow", "ffff0000000000000000000000000000"),
    ("Glass", "8f8f8e8e8d8d8c8c8080818182828383"),
    ("Growl", "0f1e2d3c4b5a69788796a5b4c3d2e1f0"),
    ("Double", "ffff8888ffff88880000777700007777"),
    ("Spikes", "f0808080c0808080a080808090808080"),
];

/// The names alone, for the parameter.
pub const WAVE_NAMES: &[&str] = &[
    "Own",
    "Soft lead",
    "Hollow",
    "Bass",
    "Saw",
    "Two hills",
    "Organ",
    "Voice",
    "Bell",
    "Reed",
    "Square",
    "Narrow",
    "Glass",
    "Growl",
    "Double",
    "Spikes",
];

/// The four widths that the pulse of the console knows.
pub fn quarter(duty: f32) -> f32 {
    if duty < 0.19 {
        0.125
    } else if duty < 0.38 {
        0.25
    } else if duty < 0.63 {
        0.5
    } else {
        0.75
    }
}

/// Heights from 0 to 15.
pub fn heights(k: usize) -> [f32; 32] {
    let b = WAVES[k.min(WAVES.len() - 1)].1.as_bytes();
    std::array::from_fn(|i| (b[i] as char).to_digit(16).unwrap_or(8) as f32)
}

/// Runs through a list of heights and rounds the steps between them.
#[derive(Clone, Copy, Default)]
pub struct Stairs {
    pub phase: f32,
    now: f32,
    round: Rounder,
}

impl Stairs {
    pub fn start(&mut self, phase: f32) {
        *self = Self { phase, ..Self::default() };
    }

    /// One sample. `d` is the part of a turn in a sample; `sync` says how long ago the turn was
    /// broken off.
    #[inline]
    pub fn tick(&mut self, d: f32, steps: usize, sync: Option<f32>, at: impl Fn(usize) -> f32) -> f32 {
        let n = steps as f32;
        let from = self.phase * n;
        let to = from + (d * n).min(8.0);
        // Every step that lies between the last sample and this one.
        let mut k = from.floor() + 1.0;
        while k <= to {
            let new = at(k as usize % steps);
            self.round.step(new - self.now, ((to - k) / (d * n)).clamp(0.0, 1.0));
            self.now = new;
            k += 1.0;
        }
        self.phase = (to / n).fract();
        if let Some(t) = sync {
            self.phase = d * t;
            let new = at((self.phase * n) as usize % steps);
            self.round.step(new - self.now, t);
            self.now = new;
        }
        self.round.out(self.now)
    }
}

/// A shift register of 15 or 23 bits whose last bits are the sound.
#[derive(Clone, Copy)]
pub struct Shift {
    bits: u32,
    at: f32,
    now: f32,
    round: Rounder,
}

impl Default for Shift {
    fn default() -> Self {
        Self { bits: 0x4001, at: 0.0, now: 0.0, round: Rounder::default() }
    }
}

impl Shift {
    /// `d` is how many times the register moves in a sample.
    #[inline]
    pub fn tick(&mut self, d: f32, short: bool, home: bool) -> f32 {
        let d = d.min(12.0);
        self.at += d;
        while self.at >= 1.0 {
            self.at -= 1.0;
            let new = if home {
                let bit = (self.bits >> 22 ^ self.bits >> 17) & 1;
                self.bits = (self.bits << 1 | bit) & 0x7f_ffff;
                // Eight of the bits, picked as the home computer did.
                let b = [20, 18, 14, 11, 9, 5, 2, 0].iter().fold(0, |a, k| a << 1 | (self.bits >> k & 1));
                b as f32 / 127.5 - 1.0
            } else {
                let bit = (self.bits ^ self.bits >> if short { 6 } else { 1 }) & 1;
                self.bits = self.bits >> 1 | bit << 14;
                if self.bits & 1 == 0 { 0.8 } else { -0.8 }
            };
            self.round.step(new - self.now, (self.at / d).clamp(0.0, 1.0));
            self.now = new;
        }
        self.round.out(self.now)
    }
}

pub const DRUMS: [&str; 12] =
    ["Kick", "Stick", "Snare", "Clap", "Zap", "Low tom", "Closed hat", "Mid tom", "Shaker", "High tom", "Open hat", "Cowbell"];
/// Samples in a second of the drum recordings.
pub const DRUM_RATE: f32 = 16_000.0;

/// The drums, worked out once and as crude as in the memory of an old machine.
pub struct Drums(pub Vec<Vec<i8>>);

impl Drums {
    pub fn new() -> Self {
        let all = (0..DRUMS.len()).map(|k| {
            let mut rng = Rng::new(77 + k as u32);
            rng.bits();
            let seconds = [0.34, 0.06, 0.26, 0.24, 0.30, 0.40, 0.07, 0.34, 0.09, 0.28, 0.42, 0.26][k];
            let n = (seconds * DRUM_RATE) as usize;
            let (mut phase, mut low, mut last) = (0f32, 0f32, 0f32);
            let mut held = 0.0;
            (0..n)
                .map(|i| {
                    let t = i as f32 / DRUM_RATE;
                    let white = rng.both();
                    let mut tone = |f: f32| {
                        phase += f / DRUM_RATE;
                        (std::f32::consts::TAU * phase).sin()
                    };
                    let fall = |s: f32| (-t / s).exp();
                    let bright = white - last;
                    last = white;
                    let y = match k {
                        0 => 1.25 * tone(46.0 + 210.0 * fall(0.022) + 60.0 * fall(0.004)) * fall(0.11) + 0.3 * white * fall(0.004),
                        1 => 0.9 * tone(1750.0).signum() * fall(0.010) + 0.4 * white * fall(0.005),
                        2 => 0.75 * tone(185.0 + 90.0 * fall(0.02)) * fall(0.05) + 0.75 * white * fall(0.075),
                        3 => {
                            // Three quick claps and their room.
                            let near = [0.0, 0.011, 0.023]
                                .iter()
                                .map(|s| if t >= *s { (-(t - s) / 0.006).exp() } else { 0.0 })
                                .fold(0.0, f32::max);
                            low += (white - low) * 0.55;
                            1.25 * (white - low) * (near + 0.6 * if t > 0.023 { (-(t - 0.023) / 0.06).exp() } else { 0.0 })
                        }
                        4 => tone(120.0 + 2600.0 * fall(0.035)).signum() * 0.8 * fall(0.12),
                        5 | 7 | 9 => {
                            let f = [88.0, 128.0, 180.0][(k - 5) / 2];
                            1.1 * tone(f * (1.0 + 0.55 * fall(0.03))) * fall(0.13) + 0.22 * white * fall(0.012)
                        }
                        6 => 0.75 * bright * fall(0.016),
                        8 => {
                            if i % 2 == 0 {
                                held = white;
                            }
                            0.7 * (held - low) * (t / 0.02).min(1.0) * fall(0.03)
                        }
                        10 => 0.75 * bright * fall(0.13),
                        _ => {
                            let a = tone(562.0).signum();
                            let b = (std::f32::consts::TAU * 845.0 * t).sin().signum();
                            0.45 * (a + b) * (0.6 * fall(0.012) + 0.5 * fall(0.09))
                        }
                    };
                    // Six bits, and a soft end so that nothing clicks.
                    let end = ((n - i) as f32 / 160.0).min(1.0);
                    ((y * end).clamp(-1.0, 1.0) * 31.0).round() as i8
                })
                .collect()
        });
        Self(all.collect())
    }
}

/// Plays one of them with hard steps between the samples.
#[derive(Clone, Copy, Default)]
pub struct Hit {
    pub which: usize,
    at: f32,
    now: f32,
    round: Rounder,
}

impl Hit {
    pub fn start(&mut self, which: usize) {
        *self = Self { which, at: 0.0, now: 0.0, round: Rounder::default() };
    }

    #[inline]
    pub fn tick(&mut self, d: f32, drums: &Drums) -> f32 {
        let list = &drums.0[self.which.min(DRUMS.len() - 1)];
        let was = self.at as usize;
        self.at = (self.at + d).min(list.len() as f32 + 4.0);
        let i = self.at as usize;
        if i != was {
            let new = list.get(i).map_or(0.0, |x| *x as f32 / 31.0);
            self.round.step(new - self.now, ((self.at - i as f32) / d).clamp(0.0, 1.0));
            self.now = new;
        }
        self.round.out(self.now)
    }

    pub fn done(&self, drums: &Drums) -> bool {
        self.at as usize >= drums.0[self.which.min(DRUMS.len() - 1)].len()
    }
}
