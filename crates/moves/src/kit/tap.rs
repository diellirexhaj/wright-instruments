//! Small drums for rolls: a falling tone, a band of noise and a click, each with its own decay.

use super::left;
use wright_dsp::osc::sine;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, soft};

pub const NAMES: &[&str] = &["Snare", "Claps", "Tom", "Kick", "Hi-hat", "Rim", "Timpani", "Blip", "Anvil", "Big drum"];

/// A drum in numbers.
struct Law {
    /// Hz, second tone as a ratio, fall in octaves, its time, decay and level of the tone.
    tone: [f32; 6],
    /// Level, Hz, quality, decay; 0 low-pass, 1 band-pass, 2 high-pass.
    noise: [f32; 5],
    /// How many short bursts come before the tail, as when several people clap.
    bursts: u32,
    click: f32,
}

const LAWS: [Law; 10] = [
    Law { tone: [186.0, 1.78, 0.55, 0.018, 0.16, 0.50], noise: [0.62, 2100.0, 0.55, 0.21, 2.0], bursts: 0, click: 0.35 },
    Law { tone: [0.0, 1.0, 0.0, 0.01, 0.01, 0.0], noise: [1.35, 1250.0, 1.5, 0.20, 1.0], bursts: 3, click: 0.0 },
    Law { tone: [118.0, 1.50, 0.60, 0.060, 0.42, 0.85], noise: [0.12, 900.0, 0.7, 0.05, 1.0], bursts: 0, click: 0.25 },
    Law { tone: [52.0, 1.0, 1.75, 0.034, 0.30, 0.95], noise: [0.10, 2500.0, 0.7, 0.02, 1.0], bursts: 0, click: 0.40 },
    Law { tone: [0.0, 1.0, 0.0, 0.01, 0.01, 0.0], noise: [0.70, 7800.0, 0.7, 0.08, 2.0], bursts: 0, click: 0.10 },
    Law { tone: [1680.0, 1.36, 0.0, 0.01, 0.05, 0.60], noise: [0.18, 3200.0, 1.0, 0.03, 1.0], bursts: 0, click: 0.40 },
    Law { tone: [98.0, 1.50, 0.12, 0.050, 0.95, 0.85], noise: [0.14, 420.0, 0.8, 0.06, 1.0], bursts: 0, click: 0.10 },
    Law { tone: [523.0, 2.0, 0.0, 0.01, 0.09, 0.62], noise: [0.0, 1000.0, 1.0, 0.01, 1.0], bursts: 0, click: 0.15 },
    Law { tone: [1130.0, 1.47, 0.0, 0.01, 0.55, 0.42], noise: [0.22, 5200.0, 0.8, 0.05, 1.0], bursts: 0, click: 0.40 },
    Law { tone: [64.0, 1.59, 0.45, 0.070, 0.80, 0.95], noise: [0.30, 520.0, 0.7, 0.07, 0.0], bursts: 0, click: 0.20 },
];

#[derive(Clone, Copy, Default)]
pub struct Tap {
    kind: usize,
    /// Samples until it begins.
    wait: usize,
    level: f32,
    pitch: f32,
    phase: [f32; 2],
    fall: f32,
    tone: f32,
    hiss: f32,
    click: f32,
    burst: u32,
    until: f32,
    keep: [f32; 4],
    filter: [Svf; 2],
    pan: f32,
    pub on: bool,
}

impl Tap {
    /// `ring` 0 to 1 is how long it sounds, 0.5 as it is.
    pub fn strike(&mut self, kind: usize, wait: usize, level: f32, semis: f32, ring: f32, pan: f32, rate: f32) {
        let law = &LAWS[kind.min(LAWS.len() - 1)];
        let longer = (4.0 * (ring - 0.5)).exp2();
        *self = Self {
            kind: kind.min(LAWS.len() - 1),
            wait,
            level,
            pitch: (semis / 12.0).exp2(),
            fall: 1.0,
            tone: 1.0,
            hiss: 1.0,
            click: 1.0,
            burst: law.bursts,
            until: 0.011 * rate,
            keep: [
                (-1.0 / (law.tone[3] * rate)).exp(),
                left(law.tone[4] * longer, rate),
                if law.bursts > 0 { left(0.018, rate) } else { left(law.noise[3] * longer, rate) },
                (-1.0 / (0.0006 * rate)).exp(),
            ],
            pan,
            on: true,
            ..Self::default()
        };
    }

    pub fn render(&mut self, rng: &mut Rng, ring: f32, rate: f32, l: &mut [f32], r: &mut [f32]) {
        if !self.on {
            return;
        }
        let law = &LAWS[self.kind];
        let longer = (4.0 * (ring - 0.5)).exp2();
        let up = self.pitch.clamp(0.2, 5.0);
        let tune = Tune::q((law.noise[1] * up.sqrt()).min(rate * 0.4), law.noise[2], rate);
        let (a, b) = wright_dsp::pan(self.pan);
        let whole = (rate / 48_000.0).sqrt();
        let base = law.tone[0] * up / rate;
        for (x, y) in l.iter_mut().zip(r.iter_mut()) {
            if self.wait > 0 {
                self.wait -= 1;
                continue;
            }
            let f = base * (1.0 + (law.tone[2].exp2() - 1.0) * self.fall);
            self.phase[0] += f;
            self.phase[1] += f * law.tone[1];
            self.phase.iter_mut().for_each(|p| *p -= p.floor());
            self.fall *= self.keep[0];
            self.tone *= self.keep[1];
            self.hiss *= self.keep[2];
            self.click *= self.keep[3];
            if self.burst > 0 {
                self.until -= 1.0;
                if self.until <= 0.0 {
                    self.burst -= 1;
                    self.until = 0.010 * rate;
                    self.hiss = 1.0;
                    if self.burst == 0 {
                        self.keep[2] = left(law.noise[3] * longer, rate);
                    }
                }
            }
            let tone = (sine(self.phase[0]) + 0.45 * sine(self.phase[1])) * self.tone * law.tone[5];
            let o = self.filter[0].tick(rng.both() * whole, &tune);
            let hiss = match law.noise[4] as usize {
                0 => o.low,
                1 => o.band,
                _ => o.high,
            } * law.noise[0]
                * self.hiss;
            let click = self.click * law.click;
            let out = soft(tone + hiss + click) * self.level;
            *x += out * a;
            *y += out * b;
        }
        if self.wait == 0 && self.tone * (law.tone[5] > 0.0) as u8 as f32 + self.hiss < 3e-4 && self.burst == 0 {
            self.on = false;
        }
    }
}
