//! Finds the pitch of a single voice or string, by comparing the signal with itself.
//!
//! McLeod's normalised difference: robust against missing fundamentals, and the height of the
//! peak says how sure it is.

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::sync::Arc;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reading {
    /// 0 if there is no clear pitch.
    pub freq: f32,
    /// 0 for noise, 1 for a perfectly periodic sound.
    pub clarity: f32,
    pub level: f32,
}

pub struct Tracker {
    rate: f32,
    size: usize,
    hop: usize,
    ring: Vec<f32>,
    at: usize,
    due: usize,
    lags: (usize, usize),
    fft: Arc<dyn RealToComplex<f32>>,
    ifft: Arc<dyn ComplexToReal<f32>>,
    time: Vec<f32>,
    frame: Vec<f32>,
    freq: Vec<Complex32>,
    scratch: Vec<Complex32>,
    score: Vec<f32>,
    pub reading: Reading,
}

impl Tracker {
    /// Looks for notes between `lowest` and `highest` Hz, `per_second` times a second.
    pub fn new(rate: f32, lowest: f32, highest: f32, per_second: f32) -> Self {
        let longest = (rate / lowest).ceil() as usize + 4;
        let size = (longest * 2).next_multiple_of(64);
        let n = (size * 2).next_power_of_two();
        let mut plan = RealFftPlanner::new();
        let (fft, ifft) = (plan.plan_fft_forward(n), plan.plan_fft_inverse(n));
        let scratch = vec![Complex32::default(); fft.get_scratch_len().max(ifft.get_scratch_len())];
        let hop = (rate / per_second) as usize;
        Self {
            rate,
            size,
            hop: hop.max(16),
            ring: vec![0.0; size],
            at: 0,
            due: hop,
            lags: (((rate / highest) as usize).max(4), longest),
            time: vec![0.0; n],
            frame: vec![0.0; size],
            freq: vec![Complex32::default(); n / 2 + 1],
            score: vec![0.0; longest + 2],
            scratch,
            fft,
            ifft,
            reading: Reading::default(),
        }
    }

    /// Takes one sample. Returns true when there is a new reading.
    #[inline]
    pub fn push(&mut self, x: f32) -> bool {
        self.ring[self.at] = x;
        self.at = (self.at + 1) % self.size;
        self.due -= 1;
        if self.due == 0 {
            self.due = self.hop;
            self.measure();
            return true;
        }
        false
    }

    fn measure(&mut self) {
        let (a, b) = self.ring.split_at(self.at);
        self.frame[..b.len()].copy_from_slice(b);
        self.frame[b.len()..].copy_from_slice(a);
        let energy: f32 = self.frame.iter().map(|x| x * x).sum();
        self.reading.level = (energy / self.size as f32).sqrt();
        if self.reading.level < 1e-4 {
            self.reading = Reading { level: self.reading.level, ..Reading::default() };
            return;
        }
        self.time[..self.size].copy_from_slice(&self.frame);
        self.time[self.size..].fill(0.0);
        let _ = self.fft.process_with_scratch(&mut self.time, &mut self.freq, &mut self.scratch);
        for c in &mut self.freq {
            *c = Complex32::new(c.norm_sqr(), 0.0);
        }
        let _ = self.ifft.process_with_scratch(&mut self.freq, &mut self.time, &mut self.scratch);
        let norm = 1.0 / self.time.len() as f32;
        let mut both = 2.0 * energy;
        let top = self.lags.1;
        for lag in 0..=top {
            if lag > 0 {
                let (x, y) = (self.frame[lag - 1], self.frame[self.size - lag]);
                both -= x * x + y * y;
            }
            self.score[lag] = 2.0 * self.time[lag] * norm / both.max(1e-9);
        }
        // Past the first fall below zero, every hill is a candidate.
        let mut lag = 1;
        while lag < top && self.score[lag] > 0.0 {
            lag += 1;
        }
        let mut best = 0f32;
        for k in lag.max(self.lags.0)..top {
            best = best.max(self.score[k]);
        }
        let mut found = 0;
        for k in lag.max(self.lags.0).max(1)..top {
            let s = self.score[k];
            if s >= 0.88 * best && s >= self.score[k - 1] && s >= self.score[k + 1] {
                found = k;
                break;
            }
        }
        if found == 0 || best < 0.3 {
            self.reading = Reading { clarity: best.max(0.0), freq: 0.0, ..self.reading };
            return;
        }
        let (a, b, c) = (self.score[found - 1], self.score[found], self.score[found + 1]);
        let bend = a - 2.0 * b + c;
        let shift = if bend < 0.0 { 0.5 * (a - c) / bend } else { 0.0 };
        self.reading.freq = self.rate / (found as f32 + shift.clamp(-0.5, 0.5));
        self.reading.clarity = b.min(1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_hears_notes_within_a_cent_or_two() {
        let rate = 48_000.0;
        for f in [82.41f32, 110.0, 246.94, 440.0, 987.77] {
            let mut t = Tracker::new(rate, 60.0, 1200.0, 100.0);
            for k in 0..9600 {
                let p = f * k as f32 / rate;
                // Weak fundamental, strong overtones: the usual trap.
                let x: f32 = (1..8)
                    .map(|h| (std::f32::consts::TAU * (p * h as f32).fract()).sin() * if h == 1 { 0.1 } else { 0.5 / h as f32 })
                    .sum();
                t.push(x);
            }
            let cents = 1200.0 * (t.reading.freq / f).log2();
            assert!(cents.abs() < 2.5, "{f}: {} is {cents} cents off", t.reading.freq);
            assert!(t.reading.clarity > 0.95);
        }
    }
}
