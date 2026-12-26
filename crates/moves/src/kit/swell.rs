//! Things that ring backwards: every partial grows as fast as it would have faded, and all of
//! them are full at the same moment.

use super::dice;
use wright_core::SLICE;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, hz};

const LANES: usize = 8;
const GROUPS: usize = 12;
type Eight = [f32; LANES];

pub const KINDS: &[&str] = &["Cymbal", "Piano wire", "Bells", "Glass", "Breath", "Gong"];

#[derive(Clone, Copy)]
struct Group {
    cos: Eight,
    sin: Eight,
    x: Eight,
    y: Eight,
    a: Eight,
    b: Eight,
    /// Seconds for 60 dB; neighbours fade about equally.
    long: f32,
    gain: f32,
}

const REST: Group = Group {
    cos: [0.0; LANES],
    sin: [0.0; LANES],
    x: [0.0; LANES],
    y: [0.0; LANES],
    a: [0.0; LANES],
    b: [0.0; LANES],
    long: 1.0,
    gain: 0.0,
};

/// Noise bands beside the partials: level, frequency, seconds for 60 dB, quality.
type Hiss = [[f32; 4]; 2];

pub struct Swell {
    groups: [Group; GROUPS],
    used: usize,
    hiss: Hiss,
    hiss_gain: [f32; 2],
    filters: [[Svf; 2]; 2],
    rng: Rng,
    rate: f32,
}

impl Swell {
    pub fn new(rate: f32) -> Self {
        Self {
            groups: [REST; GROUPS],
            used: 0,
            hiss: [[0.0, 1000.0, 1.0, 1.0]; 2],
            hiss_gain: [0.0; 2],
            filters: Default::default(),
            rng: Rng::new(3),
            rate,
        }
    }

    /// Chooses what grows. `note` moves everything, 60 is as it is.
    pub fn aim(&mut self, kind: usize, note: f32, seed: u32) {
        let up = hz(note) / hz(60.0);
        let (count, hiss): (usize, Hiss) = match kind {
            0 => (96, [[0.30, 9000.0, 2.2, 0.6], [0.16, 4200.0, 3.2, 0.7]]),
            1 => (48, [[0.0; 4], [0.0; 4]]),
            2 => (32, [[0.0; 4], [0.0; 4]]),
            3 => (56, [[0.10, 7000.0, 1.2, 1.2], [0.0; 4]]),
            // An open mouth that draws in air.
            4 => (0, [[1.5, 520.0, 3.4, 5.0], [0.9, 1480.0, 2.4, 6.0]]),
            _ => (96, [[0.05, 3000.0, 1.8, 0.7], [0.0; 4]]),
        };
        self.hiss = hiss;
        self.hiss.iter_mut().for_each(|h| h[1] = (h[1].max(30.0) * up.sqrt()).min(14_000.0));
        self.hiss_gain = [0.0; 2];
        self.used = count.div_ceil(LANES);
        for i in 0..count {
            let d = |k: u32| dice(seed.wrapping_mul(97) + k, i as u32);
            let t = i as f32 / count as f32;
            let (f, long, loud) = match kind {
                0 => {
                    let f = 320.0 + 10_500.0 * (t + d(0) / count as f32).powf(1.25);
                    (f, 5.5 / (1.0 + f / 3400.0), (f / 900.0).min(1.0).powf(0.7) * (0.4 + 1.1 * d(1)))
                }
                1 => {
                    let k = (i + 1) as f32;
                    (65.4 * k * (1.0 + 0.00042 * k * k).sqrt(), 9.0 / (1.0 + 0.16 * k), 3.2 / k.powf(0.85))
                }
                2 => {
                    const BELL: [f32; 8] = [0.5, 1.0, 1.183, 1.506, 2.0, 2.514, 3.011, 4.166];
                    const NOTES: [f32; 4] = [1.0, 1.4983, 2.0, 2.9966];
                    let k = i % 8;
                    let f = 261.6 * BELL[k] * NOTES[i / 8] * (1.0 + 0.002 * (d(0) - 0.5));
                    (f, 7.0 / (1.0 + 0.35 * k as f32), 2.6 / (1.0 + 0.4 * k as f32) / (1.0 + 0.25 * (i / 8) as f32))
                }
                3 => {
                    let f = 1900.0 + 8200.0 * (t + d(0) / count as f32).powf(1.4);
                    (f, 2.6 * (0.6 + 0.8 * t), 0.5 + 1.0 * d(1))
                }
                _ => {
                    let f = 62.0 + 3600.0 * (t + d(0) / count as f32).powf(1.9);
                    (f, 10.0 / (1.0 + f / 420.0) + 0.7, (0.5 + 1.0 * d(1)) * (90.0 / f).powf(0.12))
                }
            };
            let f = f * up;
            let g = &mut self.groups[i / LANES];
            let k = i % LANES;
            let fine = f < self.rate * 0.46 && f < 19_000.0;
            let w = std::f64::consts::TAU * (f / self.rate) as f64;
            g.cos[k] = w.cos() as f32;
            g.sin[k] = w.sin() as f32;
            // All start at a phase of their own, or the end would be one sharp click.
            let start = std::f32::consts::TAU * d(2);
            g.x[k] = start.cos();
            g.y[k] = start.sin();
            let loud = if fine { loud * 0.55 / (count as f32).sqrt() } else { 0.0 };
            let turn = (d(3) - 0.5) * if kind == 1 { 0.9 } else { 1.4 };
            g.a[k] = loud * (0.785 + turn).cos() * 1.414;
            g.b[k] = loud * (0.785 + turn).sin() * 1.414 * if d(4) > 0.75 && kind != 1 { -1.0 } else { 1.0 };
            if k == 0 {
                g.long = long;
                g.gain = 0.0;
            }
        }
    }

    /// `until` is how many seconds are left before everything is full, at the end of this piece.
    /// `slower` stretches how it grows.
    pub fn render(&mut self, until: f32, slower: f32, level: f32, l: &mut [f32], r: &mut [f32]) {
        let n = l.len().min(r.len()).min(SLICE);
        if n == 0 {
            return;
        }
        let grown = |long: f32| level * (-6.907_755 * until.max(0.0) / (long * slower).max(0.02)).exp();
        let one = 1.0 / n as f32;
        for g in &mut self.groups[..self.used] {
            let to = grown(g.long);
            let step = (to - g.gain) * one;
            if to < 1e-6 && g.gain < 1e-6 {
                g.gain = to;
                continue;
            }
            let (mut x, mut y) = (g.x, g.y);
            for t in 0..n {
                g.gain += step;
                let (mut a, mut b) = (0.0, 0.0);
                for k in 0..LANES {
                    let nx = g.cos[k] * x[k] - g.sin[k] * y[k];
                    y[k] = g.sin[k] * x[k] + g.cos[k] * y[k];
                    x[k] = nx;
                    a += y[k] * g.a[k];
                    b += y[k] * g.b[k];
                }
                l[t] += a * g.gain;
                r[t] += b * g.gain;
            }
            // Rounding would let them drift over many bars.
            for k in 0..LANES {
                let fix = 1.5 - 0.5 * (x[k] * x[k] + y[k] * y[k]);
                x[k] *= fix;
                y[k] *= fix;
            }
            g.gain = to;
            g.x = x;
            g.y = y;
        }
        let whole = (self.rate / 48_000.0).sqrt();
        for (h, hiss) in self.hiss.iter().enumerate() {
            if hiss[0] <= 0.0 {
                continue;
            }
            let to = grown(hiss[2]) * hiss[0] * whole;
            let step = (to - self.hiss_gain[h]) * one;
            let tune = Tune::q(hiss[1], hiss[3], self.rate);
            for t in 0..n {
                self.hiss_gain[h] += step;
                let g = self.hiss_gain[h] * 1.6;
                l[t] += self.filters[h][0].tick(self.rng.both(), &tune).band * g;
                r[t] += self.filters[h][1].tick(self.rng.both(), &tune).band * g;
            }
            self.filters[h].iter_mut().for_each(Svf::settle);
        }
    }
}
