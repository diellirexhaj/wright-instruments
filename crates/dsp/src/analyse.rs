//! A spectrum for displays, with evenly spaced octaves.

use realfft::num_complex::Complex32;
use realfft::{RealFftPlanner, RealToComplex};
use std::sync::Arc;

pub const BANDS: usize = 128;
const SIZE: usize = 4096;

/// Middle of a band in Hz: 20 Hz to 20 kHz.
pub fn band_hz(k: usize) -> f32 {
    20.0 * 1000f32.powf(k as f32 / (BANDS - 1) as f32)
}

pub struct Analyser {
    ring: Vec<f32>,
    at: usize,
    since: usize,
    every: usize,
    window: Vec<f32>,
    fft: Arc<dyn RealToComplex<f32>>,
    input: Vec<f32>,
    bins: Vec<Complex32>,
    scratch: Vec<Complex32>,
    rate: f32,
    /// Level of each band from 0 (-90 dB) to 1 (0 dB). Falls slowly.
    pub bands: [f32; BANDS],
}

impl Analyser {
    pub fn new(rate: f32) -> Self {
        let fft = RealFftPlanner::<f32>::new().plan_fft_forward(SIZE);
        Self {
            ring: vec![0.0; SIZE],
            at: 0,
            since: 0,
            every: (rate / 40.0) as usize,
            input: fft.make_input_vec(),
            bins: fft.make_output_vec(),
            scratch: fft.make_scratch_vec(),
            rate,
            bands: [0.0; BANDS],
            window: (0..SIZE).map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / SIZE as f32).cos()).collect(),
            fft,
        }
    }

    /// Takes one sample. Returns true when `bands` is new, about forty times in a second.
    #[inline]
    pub fn push(&mut self, x: f32) -> bool {
        self.ring[self.at] = x;
        self.at = (self.at + 1) % SIZE;
        self.since += 1;
        if self.since < self.every {
            return false;
        }
        self.since = 0;
        self.measure();
        true
    }

    fn measure(&mut self) {
        for (i, x) in self.input.iter_mut().enumerate() {
            *x = self.ring[(self.at + i) % SIZE] * self.window[i];
        }
        if self.fft.process_with_scratch(&mut self.input, &mut self.bins, &mut self.scratch).is_err() {
            return;
        }
        let per_bin = SIZE as f32 / self.rate;
        for (k, band) in self.bands.iter_mut().enumerate() {
            let f = band_hz(k) * per_bin;
            let (a, b) = (f * 0.973, f * 1.028);
            let level = if b - a < 1.0 {
                let i = (f as usize).min(SIZE / 2 - 1);
                let t = f - i as f32;
                self.bins[i].norm() * (1.0 - t) + self.bins[i + 1].norm() * t
            } else {
                self.bins[(a as usize).min(SIZE / 2)..=(b as usize).min(SIZE / 2)].iter().fold(0f32, |m, c| m.max(c.norm()))
            };
            let now = ((super::to_db(level * 4.0 / SIZE as f32) + 90.0) / 90.0).clamp(0.0, 1.0);
            *band = if now > *band { now } else { *band * 0.86 + now * 0.14 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sine_shows_where_it_is() {
        let mut a = Analyser::new(48_000.0);
        for i in 0..24_000 {
            a.push((std::f32::consts::TAU * 1000.0 * i as f32 / 48_000.0).sin());
        }
        let top = (0..BANDS).max_by(|x, y| a.bands[*x].total_cmp(&a.bands[*y])).unwrap();
        assert!((band_hz(top) / 1000.0 - 1.0).abs() < 0.06, "{}", band_hz(top));
        assert!(a.bands[top] > 0.97, "{}", a.bands[top]);
    }
}
