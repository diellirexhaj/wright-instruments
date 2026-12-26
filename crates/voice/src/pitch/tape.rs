//! The last moments of a sound, readable at any place between two samples.

use std::f32::consts::PI;
use std::sync::Arc;
use wright_dsp::store::Pool;

/// Samples that one reading looks at.
pub const TAPS: usize = 16;
const PHASES: usize = 64;
/// The top of the band that each table lets through. Reading faster than the sound was
/// recorded pushes its top beyond what the rate can hold, so that has to go first.
const TOPS: [f32; 7] = [1.0, 0.84, 0.71, 0.59, 0.5, 0.35, 0.25];

/// Weights for reading between samples.
pub struct Sinc {
    tables: Vec<[[f32; TAPS]; PHASES + 1]>,
}

impl Default for Sinc {
    fn default() -> Self {
        let one = |top: f32| {
            let mut t = [[0f32; TAPS]; PHASES + 1];
            for (k, row) in t.iter_mut().enumerate() {
                let f = k as f32 / PHASES as f32;
                let mut sum = 0.0;
                for (j, w) in row.iter_mut().enumerate() {
                    let x = j as f32 - (TAPS / 2 - 1) as f32 - f;
                    let c = 0.94 * top;
                    let s = if x.abs() < 1e-6 { c } else { (PI * c * x).sin() / (PI * x) };
                    let e = (x / (TAPS / 2) as f32).clamp(-1.0, 1.0);
                    *w = s * (0.42 + 0.5 * (PI * e).cos() + 0.08 * (2.0 * PI * e).cos());
                    sum += *w;
                }
                for w in row {
                    *w /= sum;
                }
            }
            t
        };
        Self { tables: TOPS.iter().map(|t| one(*t)).collect() }
    }
}

impl Sinc {
    /// The weights for everybody who reads.
    pub fn shared() -> Arc<Self> {
        static ALL: Pool<(), Sinc> = Pool::new();
        ALL.get((), Sinc::default)
    }

    /// The table for reading at this speed.
    pub fn choose(speed: f32) -> usize {
        let top = 1.0 / speed.max(1e-3);
        TOPS.iter().position(|t| *t <= top + 0.03).unwrap_or(TOPS.len() - 1)
    }
}

/// The number before the first sample. Every tape counts from here, however long it is: a mark
/// that was found on one tape has to be the same moment on another.
const BEGIN: i64 = 1 << 24;

/// A ring that is written twice, so that every stretch of it lies in one piece.
pub struct Tape {
    data: Vec<f32>,
    size: usize,
    /// Number of the newest sample.
    pub now: i64,
}

impl Tape {
    pub fn new(samples: usize) -> Self {
        let size = (samples + 64).next_power_of_two();
        Self { data: vec![0.0; size * 2], size, now: BEGIN }
    }

    pub fn clear(&mut self) {
        self.data.fill(0.0);
    }

    /// Becomes a copy of another tape of the same length.
    pub fn take(&mut self, other: &Tape) {
        if self.size == other.size {
            self.data.copy_from_slice(&other.data);
            self.now = other.now;
        }
    }

    #[inline]
    pub fn push(&mut self, x: f32) {
        self.now += 1;
        let i = self.now as usize & (self.size - 1);
        let x = if x.abs() < 1e-18 || !x.is_finite() { 0.0 } else { x };
        self.data[i] = x;
        self.data[i + self.size] = x;
    }

    /// `n` samples from number `from` on. Whoever asks for the future or for what is long gone
    /// gets other samples, but never a crash.
    #[inline]
    pub fn slice(&self, from: i64, n: usize) -> &[f32] {
        let i = from as usize & (self.size - 1);
        let end = (i + n).min(self.data.len());
        &self.data[i..end]
    }

    #[inline]
    pub fn at(&self, i: i64) -> f32 {
        self.data[i as usize & (self.size - 1)]
    }

    #[inline]
    pub fn read(&self, at: f64, sinc: &Sinc, table: usize) -> f32 {
        let i = at as i64;
        self.between(i, (at - i as f64) as f32, sinc, table)
    }

    /// The sound `part` of a sample after sample number `i`.
    #[inline]
    pub fn between(&self, i: i64, part: f32, sinc: &Sinc, table: usize) -> f32 {
        let f = part * PHASES as f32;
        let p = (f as usize).min(PHASES - 1);
        let t = f - p as f32;
        let (a, b) = (&sinc.tables[table][p], &sinc.tables[table][p + 1]);
        let from = (i - (TAPS / 2 - 1) as i64) as usize & (self.size - 1);
        let x = &self.data[from..from + TAPS];
        // Four sums side by side, as the compiler may not change the order of one by itself.
        let mut y = [0f32; 4];
        for ((x, a), b) in x.chunks_exact(4).zip(a.chunks_exact(4)).zip(b.chunks_exact(4)) {
            for j in 0..4 {
                y[j] += x[j] * (a[j] + (b[j] - a[j]) * t);
            }
        }
        (y[0] + y[1]) + (y[2] + y[3])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reads_between_samples() {
        let (mut t, s) = (Tape::new(1000), Sinc::default());
        for k in 0..3000 {
            t.push((k as f64 * 0.7).sin() as f32);
        }
        // Sample number k of the loop is number BEGIN + 1 + k of the tape.
        let first = t.now - 2999;
        for k in 0..200 {
            let at = 2500.0 + k as f64 * 1.013;
            let got = t.read(first as f64 + at, &s, 0);
            assert!((got - (at * 0.7).sin() as f32).abs() < 2e-3, "{k}: {got}");
        }
    }

    #[test]
    fn tapes_of_any_length_count_alike() {
        let (mut a, mut b) = (Tape::new(100), Tape::new(9000));
        for k in 0..20_000 {
            a.push(k as f32);
            b.push(k as f32);
        }
        assert!(a.now == b.now && a.at(a.now - 50) == b.at(a.now - 50));
    }
}
