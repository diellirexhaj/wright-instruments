//! Vocal folds and throats, eight singers at a time so that sixty cost little.

use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;
use wright_dsp::osc::sine;

pub const WIDE: usize = 8;
/// Formants, the open nose, and what is above the formants that make vowels.
pub const POLES: usize = 9;
pub const SLICE: usize = wright_core::SLICE;

/// Folds from tense to loose, then waves that no throat makes.
pub const SHAPES: usize = 6;
pub const SAW: usize = 6;
pub const HOLLOW: usize = 7;
const ALL: usize = 8;
const LONG: usize = 2048;
const LEVELS: usize = 10;

/// Open part of a round at the shape `k`.
pub fn open_part(k: f32) -> f32 {
    0.36 + 0.50 * k / (SHAPES - 1) as f32
}

/// One round of every source, with fewer partials for every octave: `[shape][level][LONG + 1]`.
pub fn waves() -> &'static [f32] {
    static WAVES: OnceLock<Vec<f32>> = OnceLock::new();
    WAVES.get_or_init(|| {
        let sin: Vec<f32> = (0..LONG).map(|i| (TAU * i as f32 / LONG as f32).sin()).collect();
        let mut out = vec![0.0; ALL * LEVELS * (LONG + 1)];
        for shape in 0..ALL {
            // Flow of air that opens slowly and is cut off (Rosenberg, Klatt): its slope is what
            // is heard outside.
            let open = open_part(shape as f32);
            let raw: Vec<f32> = (0..LONG)
                .map(|i| {
                    let t = i as f32 / LONG as f32;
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
            let mut sum = vec![0.0f32; LONG];
            let mut level = 0;
            for k in 1..=(1usize << (LEVELS - 1)) {
                let (mut a, mut b) = (0.0, 0.0);
                for (i, x) in raw.iter().enumerate() {
                    let p = i * k % LONG;
                    a += x * sin[p];
                    b += x * sin[(p + LONG / 4) % LONG];
                }
                let (a, b) = (a * 2.0 / LONG as f32, b * 2.0 / LONG as f32);
                for (i, s) in sum.iter_mut().enumerate() {
                    let p = i * k % LONG;
                    *s += a * sin[p] + b * sin[(p + LONG / 4) % LONG];
                }
                if k == 1 << level {
                    let at = (shape * LEVELS + level) * (LONG + 1);
                    out[at..at + LONG].copy_from_slice(&sum);
                    out[at + LONG] = sum[0];
                    level += 1;
                }
            }
        }
        out
    })
}

/// The table for a shape and a step of phase per sample.
pub fn table(shape: usize, step: f32) -> &'static [f32] {
    let partials = (0.46 / step.max(1e-5)).max(1.0);
    let level = (partials.log2() as usize).min(LEVELS - 1);
    let at = (shape.min(ALL - 1) * LEVELS + level) * (LONG + 1);
    &waves()[at..at + LONG + 1]
}

#[inline]
pub fn read(t: &[f32], phase: f32) -> f32 {
    let x = phase * LONG as f32;
    let i = (x as usize).min(LONG - 1);
    let q = x - i as f32;
    t[i] + (t[i + 1] - t[i]) * q
}

/// Numbers of a resonance whose gain at 0 Hz is one.
#[inline]
pub fn pole(hz: f32, wide: f32, rate: f32) -> [f32; 3] {
    let r = (-PI * wide / rate).exp();
    let c = -r * r;
    let b = 2.0 * r * sine((hz / rate).min(0.49) + 0.25);
    [1.0 - b - c, b, c]
}

/// What eight throats do during one slice.
#[derive(Clone)]
pub struct Work {
    /// Source, hiss.
    pub x: [[f32; WIDE]; SLICE],
    pub hiss: [[f32; WIDE]; SLICE],
    pub poles: [[[f32; WIDE]; 3]; POLES],
    /// The frequency the closed mouth swallows.
    pub zero: [[f32; WIDE]; 3],
    pub hiss_g: [f32; WIDE],
    pub hiss_k: [f32; WIDE],
    pub hisses: bool,
    pub gain: [[f32; WIDE]; 2],
}

impl Default for Work {
    fn default() -> Self {
        Self {
            x: [[0.0; WIDE]; SLICE],
            hiss: [[0.0; WIDE]; SLICE],
            poles: [[[0.0; WIDE]; 3]; POLES],
            zero: [[0.0; WIDE]; 3],
            hiss_g: [0.1; WIDE],
            hiss_k: [1.0; WIDE],
            hisses: false,
            gain: [[0.0; WIDE]; 2],
        }
    }
}

#[derive(Clone, Default)]
pub struct Lane {
    y1: [[f32; WIDE]; POLES],
    y2: [[f32; WIDE]; POLES],
    x1: [f32; WIDE],
    x2: [f32; WIDE],
    s1: [f32; WIDE],
    s2: [f32; WIDE],
    gain: [[f32; WIDE]; 2],
}

impl Lane {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Forgets one singer.
    pub fn forget(&mut self, s: usize) {
        for p in 0..POLES {
            self.y1[p][s] = 0.0;
            self.y2[p][s] = 0.0;
        }
        for a in [&mut self.x1, &mut self.x2, &mut self.s1, &mut self.s2] {
            a[s] = 0.0;
        }
    }

    /// Adds all eight to both sides, and tells how loud each of them was.
    pub fn run(&mut self, w: &Work, l: &mut [f32], r: &mut [f32]) -> [f32; WIDE] {
        let n = l.len();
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
                if x.abs() < 1e-18 {
                    *x = 0.0;
                }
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
        let c = pole(700.0, 80.0, rate);
        let gain = |hz: f32| {
            let w = TAU * hz / rate;
            let re = 1.0 - c[1] * w.cos() - c[2] * (2.0 * w).cos();
            let im = c[1] * w.sin() + c[2] * (2.0 * w).sin();
            c[0] / (re * re + im * im).sqrt()
        };
        assert!((gain(0.01) - 1.0).abs() < 0.01);
        assert!(gain(700.0) > 1.15 * gain(655.0) && gain(700.0) > 1.15 * gain(745.0));
        assert!((gain(700.0) - 700.0 / 80.0).abs() < 1.0, "{}", gain(700.0));
    }

    #[test]
    fn loose_folds_have_less_treble() {
        let power = |shape: usize, k: usize| {
            let t = table(shape, 1.0 / 1200.0);
            let (mut a, mut b) = (0.0, 0.0);
            for (i, x) in t[..LONG].iter().enumerate() {
                let (s, c) = (TAU * (i * k % LONG) as f32 / LONG as f32).sin_cos();
                a += x * s;
                b += x * c;
            }
            (a * a + b * b).sqrt()
        };
        let slope = |shape: usize| 20.0 * (power(shape, 20) / power(shape, 1)).log10();
        assert!(slope(0) > slope(5) + 3.0, "{} {}", slope(0), slope(5));
    }
}
