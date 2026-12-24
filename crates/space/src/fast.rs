//! A faster clock for four channels at once, 1 to 16 times, with the same delay at every setting.
//! The filters are pairs of all-pass chains as in `wright_dsp::oversample`, which has one fixed
//! factor for each rate.

use std::f64::consts::PI;
use wright_core::SLICE;

/// Four channels side by side, for the vector unit.
pub type Lanes = [f32; 4];
pub const MOST: usize = 16;
const STAGES: usize = 4;

/// Coefficients of an elliptic half-band low-pass made of `n` all-passes, after Valenzuela and
/// Constantinides (1983). `transition` is the distance from the edge of the pass band to a
/// quarter of the higher rate, as a share of that rate.
fn half_band(n: usize, transition: f64) -> Vec<f32> {
    let k = ((1.0 - 2.0 * transition) * PI / 4.0).tan().powi(2);
    let root = (1.0 - k * k).powf(0.25);
    let e = 0.5 * (1.0 - root) / (1.0 + root);
    let q = e * (1.0 + 2.0 * e.powi(4) + 15.0 * e.powi(8) + 150.0 * e.powi(12));
    let order = (2 * n + 1) as f64;
    let sign = |j: i32| if j % 2 == 0 { 1.0 } else { -1.0 };
    (0..n)
        .map(|i| {
            let angle = (i + 1) as f64 * PI / order;
            let above: f64 = (0..12).map(|j| sign(j) * q.powi(j * (j + 1)) * ((2 * j + 1) as f64 * angle).sin()).sum();
            let below: f64 = (1..12).map(|j| sign(j) * q.powi(j * j) * ((2 * j) as f64 * angle).cos()).sum();
            let w = (above * q.powf(0.25) / (0.5 + below)).powi(2);
            let x = ((1.0 - w * k) * (1.0 - w / k)).sqrt() / (1.0 + w);
            ((1.0 - x) / (1.0 + x)) as f32
        })
        .collect()
}

/// One of the two chains of a stage.
#[derive(Clone, Debug)]
struct Chain {
    c: [f32; 4],
    n: usize,
    past: [Lanes; 5],
}

impl Chain {
    fn new(all: &[f32], first: usize) -> Self {
        let mut c = [0.0; 4];
        let mut n = 0;
        for x in all.iter().skip(first).step_by(2) {
            c[n] = *x;
            n += 1;
        }
        Self { c, n, past: [[0.0; 4]; 5] }
    }

    #[inline(always)]
    fn step(&mut self, mut x: Lanes) -> Lanes {
        for i in 0..self.n {
            let (c, before, after) = (self.c[i], self.past[i], self.past[i + 1]);
            let mut y = [0f32; 4];
            for k in 0..4 {
                y[k] = before[k] + c * (x[k] - after[k]);
            }
            self.past[i] = x;
            x = y;
        }
        self.past[self.n] = x;
        x
    }

    fn settle(&mut self) {
        for x in self.past.iter_mut().flatten() {
            if x.abs() < 1e-15 {
                *x = 0.0;
            }
        }
    }
}

#[derive(Clone, Debug)]
struct Stage {
    up: [Chain; 2],
    down: [Chain; 2],
}

impl Stage {
    fn new(n: usize, transition: f64) -> Self {
        let c = half_band(n, transition);
        let pair = [Chain::new(&c, 0), Chain::new(&c, 1)];
        Self { up: pair.clone(), down: pair }
    }

    fn raise(&mut self, slow: &[Lanes], fast: &mut [Lanes]) {
        for (x, out) in slow.iter().zip(fast.as_chunks_mut::<2>().0) {
            *out = [self.up[0].step(*x), self.up[1].step(*x)];
        }
        self.up.iter_mut().for_each(Chain::settle);
    }

    fn lower(&mut self, fast: &[Lanes], slow: &mut [Lanes]) {
        for (pair, out) in fast.as_chunks::<2>().0.iter().zip(slow) {
            let (a, b) = (self.down[0].step(pair[1]), self.down[1].step(pair[0]));
            for k in 0..4 {
                out[k] = 0.5 * (a[k] + b[k]);
            }
        }
        self.down.iter_mut().for_each(Chain::settle);
    }
}

pub struct Fast {
    stages: [Stage; STAGES],
    /// Room for the sound at 2, 4, 8 and 16 times the rate.
    room: [Vec<Lanes>; STAGES],
    /// Waits at the highest rate, so that every factor is equally late.
    pad: Vec<Lanes>,
    pad_at: usize,
    /// Delay of the filters for each number of stages, in samples.
    own: [f64; STAGES + 1],
    late: usize,
    count: usize,
}

impl Fast {
    pub fn new() -> Self {
        let stage = |k: usize| if k == 0 { Stage::new(8, 0.035) } else { Stage::new(4, [0.0, 0.13, 0.18, 0.20][k]) };
        let mut s = Self {
            stages: std::array::from_fn(stage),
            room: std::array::from_fn(|k| vec![[0.0; 4]; SLICE * (2 << k)]),
            pad: vec![[0.0; 4]; 1024],
            pad_at: 0,
            own: [0.0; STAGES + 1],
            late: 0,
            count: 0,
        };
        // A ramp comes out as a ramp that is late: that is the delay for low notes.
        for count in 1..=STAGES {
            let mut late = 0.0;
            for i in 0..40 {
                let mut x: Vec<Lanes> = (0..SLICE).map(|k| [(i * SLICE + k) as f32 * 1e-3; 4]).collect();
                s.around(&mut x, count, 0, &mut |_| {});
                late = (i * SLICE + SLICE - 1) as f64 - x[SLICE - 1][0] as f64 * 1e3;
            }
            s.own[count] = late;
            s.clear();
        }
        s.late = s.own.iter().fold(0f64, |a, x| a.max(*x)).ceil() as usize;
        s
    }

    pub fn late(&self) -> usize {
        self.late
    }

    pub fn clear(&mut self) {
        for s in &mut self.stages {
            for c in s.up.iter_mut().chain(&mut s.down) {
                c.past = [[0.0; 4]; 5];
            }
        }
        self.pad.fill([0.0; 4]);
    }

    /// Runs `f` at `2^count` times the rate.
    pub fn process(&mut self, x: &mut [Lanes], count: usize, mut f: impl FnMut(&mut [Lanes])) {
        let count = count.min(STAGES);
        if count != self.count {
            self.count = count;
            self.clear();
        }
        let wait = ((self.late as f64 - self.own[count]) * (1 << count) as f64).round() as usize;
        self.around(x, count, wait, &mut f);
    }

    fn around(&mut self, x: &mut [Lanes], count: usize, wait: usize, f: &mut impl FnMut(&mut [Lanes])) {
        let n = x.len();
        for k in 0..count {
            let long = n << (k + 1);
            let (low, high) = self.room.split_at_mut(k);
            let slow: &[Lanes] = if k == 0 { x } else { &low[k - 1][..long / 2] };
            self.stages[k].raise(slow, &mut high[0][..long]);
        }
        {
            let top: &mut [Lanes] = if count == 0 { x } else { &mut self.room[count - 1][..n << count] };
            f(top);
            if wait > 0 {
                let mask = self.pad.len() - 1;
                for v in top {
                    self.pad[self.pad_at] = *v;
                    *v = self.pad[self.pad_at.wrapping_sub(wait) & mask];
                    self.pad_at = (self.pad_at + 1) & mask;
                }
            }
        }
        for k in (0..count).rev() {
            let long = n << (k + 1);
            let (low, high) = self.room.split_at_mut(k);
            if k == 0 {
                self.stages[0].lower(&high[0][..long], x);
            } else {
                self.stages[k].lower(&high[0][..long], &mut low[k - 1][..long / 2]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_factor_keeps_level_and_delay() {
        for count in 0..=STAGES {
            let mut fast = Fast::new();
            let late = fast.late();
            for freq in [100.0f64, 1000.0, 9000.0, 19_000.0] {
                fast.clear();
                let wave = |i: f64| (std::f64::consts::TAU * freq * i / 48_000.0).sin();
                let mut out = Vec::new();
                for k in 0..200 {
                    let mut x: Vec<Lanes> = (0..32).map(|i| [wave((k * 32 + i) as f64) as f32; 4]).collect();
                    fast.process(&mut x, count, |_| {});
                    out.extend(x.iter().map(|v| v[2] as f64));
                }
                let level = wright_dsp::spectrum::tone_level(&out[1600..], freq, 48_000.0)
                    - wright_dsp::spectrum::tone_level(&(1600..6400).map(|i| wave(i as f64)).collect::<Vec<_>>(), freq, 48_000.0);
                assert!(level.abs() < 0.15, "factor {}, {freq} Hz: {level} dB", 1 << count);
                if freq < 2000.0 {
                    let miss = (1600..6400).map(|i| (out[i] - wave(i as f64 - late as f64)).abs()).fold(0.0, f64::max);
                    assert!(miss < 0.07, "factor {}, {freq} Hz: off by {miss}", 1 << count);
                }
            }
        }
    }

    #[test]
    fn what_is_above_the_band_does_not_come_back() {
        for count in 1..=STAGES {
            let mut fast = Fast::new();
            let mut out = Vec::new();
            let mut at = 0usize;
            let factor = 1 << count;
            for _ in 0..200 {
                let mut x = vec![[0f32; 4]; 32];
                fast.process(&mut x, count, |top| {
                    for v in top {
                        // 29 kHz at the high rate would fold to 19 kHz.
                        *v = [(std::f64::consts::TAU * 29_000.0 * at as f64 / (48_000.0 * factor as f64)).sin() as f32; 4];
                        at += 1;
                    }
                });
                out.extend(x.iter().map(|v| v[0] as f64));
            }
            let level = wright_dsp::spectrum::tone_level(&out[1600..], 19_000.0, 48_000.0);
            assert!(level < -75.0, "factor {factor}: {level} dB");
        }
    }
}
