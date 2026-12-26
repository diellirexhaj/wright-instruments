//! Vocal folds and throats, eight mouths at a time. A mouth can have several pairs of folds, so
//! that a crowd of two hundred needs only two dozen throats.

use crate::lanes::{Row, WIDE, less, noises, quiet, sine};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;
use wright_dsp::Rng;

pub const SLICE: usize = wright_core::SLICE;
/// Formants, the nose, and what lies above the formants that make vowels.
pub const POLES: usize = 8;
pub const FOLDS: usize = 8;

/// Folds from tense to loose, then waves that no throat makes.
pub const SHAPES: usize = 5;
pub const SAW: usize = 5;
pub const HOLLOW: usize = 6;
const ALL: usize = 7;
const LEVELS: usize = 9;
/// Length of the table with `2^level` partials, and where the first one begins.
const LONG: [usize; LEVELS] = [64, 64, 64, 64, 64, 128, 256, 512, 1024];
const START: [usize; LEVELS] = [0, 65, 130, 195, 260, 325, 454, 711, 1224];
const ROW: usize = 1224 + 1025;

/// Open part of a round at the shape `k`.
pub fn open_part(k: f32) -> f32 {
    0.36 + 0.50 * k / (SHAPES - 1) as f32
}

/// One round of every source, with fewer partials for every octave. All mouths of all windows
/// share these 63 kilobytes.
pub fn waves() -> &'static [f32] {
    static WAVES: OnceLock<Vec<f32>> = OnceLock::new();
    WAVES.get_or_init(|| {
        const N: usize = 2048;
        let sin: Vec<f32> = (0..N).map(|i| (TAU * i as f32 / N as f32).sin()).collect();
        let mut out = vec![0.0; ALL * ROW];
        for shape in 0..ALL {
            // Flow of air that opens slowly and is cut off (Rosenberg, Klatt): its slope is what
            // is heard outside.
            let open = open_part(shape as f32);
            let raw: Vec<f32> = (0..N)
                .map(|i| {
                    let t = i as f32 / N as f32;
                    match shape {
                        SAW => 0.8 * (1.0 - 2.0 * t),
                        HOLLOW => {
                            if t < 0.5 {
                                0.7
                            } else {
                                -0.7
                            }
                        }
                        _ if t < open => (2.0 * open * t - 3.0 * t * t) / (open * open),
                        _ => 0.0,
                    }
                })
                .collect();
            let mut parts = Vec::with_capacity(256);
            for k in 1..=(1usize << (LEVELS - 1)) {
                let (mut a, mut b) = (0.0, 0.0);
                for (i, x) in raw.iter().enumerate() {
                    let p = i * k % N;
                    a += x * sin[p];
                    b += x * sin[(p + N / 4) % N];
                }
                parts.push((a * 2.0 / N as f32, b * 2.0 / N as f32));
            }
            for level in 0..LEVELS {
                let (long, at) = (LONG[level], shape * ROW + START[level]);
                for i in 0..=long {
                    out[at + i] = parts[..1 << level]
                        .iter()
                        .enumerate()
                        .map(|(k, (a, b))| {
                            let p = i % long * (N / long) * (k + 1) % N;
                            a * sin[p] + b * sin[(p + N / 4) % N]
                        })
                        .sum();
                }
            }
        }
        out
    })
}

/// One round of a source, and its beginning once more. The length is one more than a power of two.
pub type Round = &'static [f32];

/// The table of a shape for a step of phase per sample.
#[inline]
pub fn table(shape: usize, step: f32) -> Round {
    // The exponent of a number is the whole part of its logarithm.
    let partials = less(0.46 / step.max(1e-5), 1e6).max(1.0);
    let level = ((partials.to_bits() >> 23) as usize - 127).min(LEVELS - 1);
    let at = shape.min(ALL - 1) * ROW + START[level];
    &waves()[at..at + LONG[level] + 1]
}

#[inline(always)]
fn read(t: Round, phase: f32) -> f32 {
    let n = t.len() - 1;
    let x = phase * n as f32;
    let i = (x as i32 as usize).min(n - 1);
    // One look at the length is enough for both.
    let two = &t[i..i + 2];
    two[0] + (two[1] - two[0]) * (x - i as i32 as f32)
}

/// Numbers of eight resonances whose gain at 0 Hz is one.
#[inline(always)]
pub fn poles(hz: &Row, wide: &Row, rate: f32) -> [Row; 3] {
    let mut out = [[0f32; WIDE]; 3];
    for s in 0..WIDE {
        let x = -PI * wide[s] / rate;
        // A series for the exponential, which is short because `x` is small.
        let r = if x > -0.4 {
            1.0 + x * (1.0 + x * (0.5 + x * (1.0 / 6.0 + x * (1.0 / 24.0 + x * (1.0 / 120.0 + x * (1.0 / 720.0))))))
        } else {
            x.exp()
        };
        let c = -r * r;
        let b = 2.0 * r * sine(less(hz[s] / rate, 0.49) + 0.25);
        (out[0][s], out[1][s], out[2][s]) = (1.0 - b - c, b, c);
    }
    out
}

/// What the folds of one mouth do during a slice.
#[derive(Clone, Copy)]
pub struct Drive {
    pub waves: [Round; 2],
    /// How much of the second wave.
    pub blend: f32,
    pub turn: f32,
    pub open: f32,
    pub cut: f32,
    pub voiced: f32,
    pub air: f32,
    /// Pressure at the start, and how much is added with every sample.
    pub was: f32,
    pub step: f32,
}

/// What eight throats do during one slice.
#[derive(Clone)]
pub struct Work {
    pub drive: [Drive; WIDE],
    pub on: [bool; WIDE],
    x: [Row; SLICE],
    hiss: [Row; SLICE],
    /// Frequency and width of every pole, and of the zero of the nose behind them.
    pub places: [[Row; 2]; POLES + 1],
    poles: [[Row; 3]; POLES],
    /// How much the frequency that the closed mouth swallows weighs, then the numbers of that zero.
    pub dull: Row,
    zero: [Row; 3],
    /// Hiss: frequency, level, and 1 / Q.
    pub hiss_hz: Row,
    pub hiss_level: Row,
    pub hiss_k: Row,
    hiss_g: Row,
    pub hisses: bool,
    pub gain: [Row; 2],
    pub folds: usize,
    pub rasp: f32,
    pub growl: f32,
}

impl Default for Work {
    fn default() -> Self {
        let still =
            Drive { waves: [table(SAW, 0.01); 2], blend: 0.0, turn: 0.0, open: 1.0, cut: 1.0, voiced: 0.0, air: 0.0, was: 0.0, step: 0.0 };
        Self {
            drive: [still; WIDE],
            on: [false; WIDE],
            x: [[0.0; WIDE]; SLICE],
            hiss: [[0.0; WIDE]; SLICE],
            places: [[[0.0; WIDE]; 2]; POLES + 1],
            poles: [[[0.0; WIDE]; 3]; POLES],
            dull: [0.0; WIDE],
            zero: [[0.0; WIDE]; 3],
            hiss_hz: [1000.0; WIDE],
            hiss_level: [0.0; WIDE],
            hiss_k: [1.0; WIDE],
            hiss_g: [0.1; WIDE],
            hisses: false,
            gain: [[0.0; WIDE]; 2],
            folds: 1,
            rasp: 0.0,
            growl: 0.0,
        }
    }
}

impl Work {
    /// Nobody sings in column `s`.
    pub fn rest(&mut self, s: usize) {
        for p in &mut self.places {
            (p[0][s], p[1][s]) = (1000.0, 100.0);
        }
        (self.dull[s], self.hiss_hz[s], self.hiss_level[s], self.hiss_k[s]) = (0.0, 1000.0, 0.0, 1.0);
        (self.gain[0][s], self.gain[1][s]) = (0.0, 0.0);
        let d = &mut self.drive[s];
        (d.turn, d.voiced, d.air, d.was, d.step) = (0.0, 0.0, 0.0, 0.0, 0.0);
        self.on[s] = false;
    }

    /// Works out the numbers of all resonances from their places.
    fn tune(&mut self, rate: f32) {
        for (p, [hz, wide]) in self.poles.iter_mut().zip(&self.places) {
            *p = poles(hz, wide, rate);
        }
        let [hz, wide] = &self.places[POLES];
        let deep = poles(hz, wide, rate);
        for s in 0..WIDE {
            self.zero[0][s] = self.dull[s] / deep[0][s];
            self.zero[1][s] = -self.dull[s] * deep[1][s] / deep[0][s];
            self.zero[2][s] = -self.dull[s] * deep[2][s] / deep[0][s];
        }
        if self.hisses {
            self.hiss_g = self.hiss_hz.map(|hz| (PI * less(hz / rate, 0.47)).tan());
        }
    }
}

#[derive(Clone)]
pub struct Lane {
    y1: [Row; POLES],
    y2: [Row; POLES],
    x1: Row,
    x2: Row,
    s1: Row,
    s2: Row,
    tilt: Row,
    gain: [Row; 2],
    phase: [Row; FOLDS],
    shiver: [Row; FOLDS],
    amp: [Row; FOLDS],
    odd: [[bool; WIDE]; FOLDS],
    /// Pitch of every pair of folds beside that of its mouth.
    pub beside: [Row; FOLDS],
    rng: [Rng; WIDE],
}

impl Lane {
    pub fn new(seed: u32) -> Self {
        let mut rng: [Rng; WIDE] = std::array::from_fn(|k| Rng::new(seed * 8 + k as u32 + 3));
        Self {
            y1: [[0.0; WIDE]; POLES],
            y2: [[0.0; WIDE]; POLES],
            x1: [0.0; WIDE],
            x2: [0.0; WIDE],
            s1: [0.0; WIDE],
            s2: [0.0; WIDE],
            tilt: [0.0; WIDE],
            gain: [[0.0; WIDE]; 2],
            phase: std::array::from_fn(|_| std::array::from_fn(|k| rng[k].unit())),
            shiver: [[0.0; WIDE]; FOLDS],
            amp: [[1.0; WIDE]; FOLDS],
            odd: [[false; WIDE]; FOLDS],
            beside: [[1.0; WIDE]; FOLDS],
            rng,
        }
    }

    pub fn clear(&mut self) {
        (0..WIDE).for_each(|s| self.forget(s));
        self.gain = [[0.0; WIDE]; 2];
    }

    /// Forgets one mouth.
    pub fn forget(&mut self, s: usize) {
        for p in 0..POLES {
            self.y1[p][s] = 0.0;
            self.y2[p][s] = 0.0;
        }
        for a in [&mut self.x1, &mut self.x2, &mut self.s1, &mut self.s2, &mut self.tilt] {
            a[s] = 0.0;
        }
    }

    /// The air that comes out of the folds.
    fn breathe(&mut self, w: &mut Work, n: usize) {
        macro_rules! rows {
            ($($name:ident),*) => { $(let $name: Row = std::array::from_fn(|s| w.drive[s].$name);)* };
        }
        rows!(blend, turn, open, cut, voiced, air, was, step);
        let (first, second): ([Round; WIDE], [Round; WIDE]) = (w.drive.map(|d| d.waves[0]), w.drive.map(|d| d.waves[1]));
        let blends = blend.iter().any(|q| *q > 0.0);
        let folds = w.folds.clamp(1, FOLDS);
        w.x[..n].fill([0.0; WIDE]);
        let mut gate = [[0f32; WIDE]; SLICE];
        for f in 0..folds {
            let (mut phase, mut shiver, mut amp) = (self.phase[f], self.shiver[f], self.amp[f]);
            let mut turns = [0f32; WIDE];
            for s in 0..WIDE {
                turns[s] = less(turn[s] * self.beside[f][s], 0.45);
            }
            for i in 0..n {
                let mut round = false;
                for s in 0..WIDE {
                    phase[s] += turns[s] * (1.0 + shiver[s]);
                    round |= phase[s] >= 1.0;
                }
                if round {
                    for s in 0..WIDE {
                        if phase[s] >= 1.0 {
                            phase[s] -= 1.0;
                            self.odd[f][s] = !self.odd[f][s];
                            // No two rounds of the folds are alike.
                            shiver[s] = (0.0025 + 0.05 * w.rasp) * self.rng[s].both();
                            let half = if self.odd[f][s] { 1.0 - 0.72 * w.growl } else { 1.0 };
                            amp[s] = half * (1.0 + (0.03 + 0.55 * w.rasp) * self.rng[s].both());
                        }
                    }
                }
                let mut x = [0f32; WIDE];
                for s in 0..WIDE {
                    x[s] = read(first[s], phase[s]);
                }
                if blends {
                    for s in 0..WIDE {
                        x[s] += (read(second[s], phase[s]) - x[s]) * blend[s];
                    }
                }
                for s in 0..WIDE {
                    w.x[i][s] += x[s] * amp[s];
                }
                if f == 0 {
                    for s in 0..WIDE {
                        gate[i][s] = if phase[s] < open[s] { 1.0 } else { 0.35 };
                    }
                }
            }
            (self.phase[f], self.shiver[f], self.amp[f]) = (phase, shiver, amp);
        }
        let mut tilt = self.tilt;
        for i in 0..n {
            let white = noises(&mut self.rng);
            for s in 0..WIDE {
                tilt[s] += (w.x[i][s] * voiced[s] - tilt[s]) * cut[s];
                w.x[i][s] = (tilt[s] + white[s] * air[s] * gate[i][s]) * (was[s] + step[s] * (i + 1) as i32 as f32);
            }
            if w.hisses {
                for s in 0..WIDE {
                    w.hiss[i][s] = white[s] * w.hiss_level[s];
                }
            }
        }
        self.tilt = tilt.map(quiet);
    }

    /// Adds all eight to both sides, and tells how loud each of them was.
    pub fn run(&mut self, w: &mut Work, rate: f32, l: &mut [f32], r: &mut [f32]) -> Row {
        let n = l.len().min(SLICE);
        w.tune(rate);
        self.breathe(w, n);
        let mut top = [0f32; WIDE];
        let per = 1.0 / n as f32;
        let mut step = [[0f32; WIDE]; 2];
        for side in 0..2 {
            for s in 0..WIDE {
                step[side][s] = (w.gain[side][s] - self.gain[side][s]) * per;
            }
        }
        for i in 0..n {
            let mut x = w.x[i];
            for (p, c) in w.poles.iter().enumerate() {
                let (y1, y2) = (&mut self.y1[p], &mut self.y2[p]);
                for s in 0..WIDE {
                    let y = c[0][s] * x[s] + c[1][s] * y1[s] + c[2][s] * y2[s];
                    y2[s] = y1[s];
                    y1[s] = y;
                    x[s] = y;
                }
            }
            let mut out = [0f32; WIDE];
            for s in 0..WIDE {
                out[s] = w.zero[0][s] * x[s] + w.zero[1][s] * self.x1[s] + w.zero[2][s] * self.x2[s];
                self.x2[s] = self.x1[s];
                self.x1[s] = x[s];
            }
            if w.hisses {
                for s in 0..WIDE {
                    let (g, k) = (w.hiss_g[s], w.hiss_k[s]);
                    let v = (w.hiss[i][s] - self.s2[s] - (g + k) * self.s1[s]) / (1.0 + g * (g + k));
                    let band = g * v + self.s1[s];
                    self.s1[s] = g * v + band;
                    let low = g * band + self.s2[s];
                    self.s2[s] = g * band + low;
                    out[s] += band * k;
                }
            }
            let (mut a, mut b) = (0.0, 0.0);
            for s in 0..WIDE {
                self.gain[0][s] += step[0][s];
                self.gain[1][s] += step[1][s];
                a += out[s] * self.gain[0][s];
                b += out[s] * self.gain[1][s];
                top[s] = top[s].max(out[s].abs());
            }
            l[i] += a;
            r[i] += b;
        }
        for a in self.y1.iter_mut().chain(&mut self.y2).chain([&mut self.s1, &mut self.s2, &mut self.x1, &mut self.x2]) {
            for x in a {
                *x = quiet(*x);
            }
        }
        top
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resonance_sits_where_it_should() {
        let rate = 48_000.0;
        let c = poles(&[700.0; WIDE], &[80.0; WIDE], rate).map(|c| c[3]);
        let gain = |hz: f32| {
            let w = TAU * hz / rate;
            let re = 1.0 - c[1] * w.cos() - c[2] * (2.0 * w).cos();
            let im = c[1] * w.sin() + c[2] * (2.0 * w).sin();
            c[0] / (re * re + im * im).sqrt()
        };
        assert!((gain(0.01) - 1.0).abs() < 0.01);
        assert!((gain(700.0) - 700.0 / 80.0).abs() < 1.0, "{}", gain(700.0));
    }

    #[test]
    fn small_tables_hold_the_same_wave_as_large_ones() {
        assert_eq!(waves().len() * 4, 62_972);
        for shape in 0..ALL {
            // With one partial less than half as many, the wave is the same apart from the top.
            for (a, b) in [(1.0 / 300.0, 1.0 / 600.0), (1.0 / 40.0, 1.0 / 80.0)] {
                let (a, b) = (table(shape, a), table(shape, b));
                let far: f32 = (0..100).map(|k| (read(a, k as f32 / 100.0) - read(b, k as f32 / 100.0)).powi(2)).sum::<f32>() / 100.0;
                assert!(far.sqrt() < 0.12, "{shape}: {}", far.sqrt());
            }
        }
    }
}
