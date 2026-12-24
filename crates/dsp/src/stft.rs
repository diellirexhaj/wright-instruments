//! Work on the spectrum of a running signal: cut into overlapping windows, change, put together.

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::sync::Arc;

pub type Bins = Vec<Complex32>;

pub struct Stft {
    size: usize,
    hop: usize,
    fill: usize,
    window: Vec<f32>,
    gain: f32,
    input: Vec<Vec<f32>>,
    output: Vec<Vec<f32>>,
    pub bins: Vec<Bins>,
    fft: Arc<dyn RealToComplex<f32>>,
    ifft: Arc<dyn ComplexToReal<f32>>,
    time: Vec<f32>,
    scratch: Vec<Complex32>,
}

impl Stft {
    /// `inputs` signals are analysed, the first `outputs` of them come back. `size` is a power of
    /// two, a new window starts every `size / overlap` samples.
    pub fn new(size: usize, overlap: usize, inputs: usize, outputs: usize) -> Self {
        let mut plan = RealFftPlanner::new();
        let (fft, ifft) = (plan.plan_fft_forward(size), plan.plan_fft_inverse(size));
        let window: Vec<f32> = (0..size).map(|i| (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / size as f32).cos()).sqrt()).collect();
        Self {
            size,
            hop: size / overlap,
            fill: 0,
            window,
            gain: 2.0 / (overlap * size) as f32,
            input: vec![vec![0.0; size]; inputs],
            output: vec![vec![0.0; size]; outputs],
            bins: vec![vec![Complex32::default(); size / 2 + 1]; inputs],
            time: vec![0.0; size],
            scratch: vec![Complex32::default(); fft.get_scratch_len().max(ifft.get_scratch_len())],
            fft,
            ifft,
        }
    }

    /// Delay in samples.
    pub fn latency(&self) -> usize {
        self.size
    }

    pub fn hop(&self) -> usize {
        self.hop
    }

    /// Takes one sample of every input, writes one of every output. `change` is called with the
    /// spectra whenever a window is full.
    #[inline]
    pub fn tick(&mut self, input: &[f32], output: &mut [f32], mut change: impl FnMut(&mut [Bins])) {
        let slot = self.size - self.hop + self.fill;
        for (ring, x) in self.input.iter_mut().zip(input) {
            ring[slot] = *x;
        }
        for (ring, y) in self.output.iter().zip(output.iter_mut()) {
            *y = ring[self.fill];
        }
        self.fill += 1;
        if self.fill < self.hop {
            return;
        }
        self.fill = 0;
        for (ring, bins) in self.input.iter_mut().zip(&mut self.bins) {
            for ((t, x), w) in self.time.iter_mut().zip(ring.iter()).zip(&self.window) {
                *t = x * w;
            }
            let _ = self.fft.process_with_scratch(&mut self.time, bins, &mut self.scratch);
            ring.copy_within(self.hop.., 0);
        }
        change(&mut self.bins);
        for (ring, bins) in self.output.iter_mut().zip(&mut self.bins) {
            bins[0].im = 0.0;
            bins[self.size / 2].im = 0.0;
            let _ = self.ifft.process_with_scratch(bins, &mut self.time, &mut self.scratch);
            ring.copy_within(self.hop.., 0);
            let end = self.size - self.hop;
            ring[end..].fill(0.0);
            for ((o, t), w) in ring.iter_mut().zip(&self.time).zip(&self.window) {
                *o += t * w * self.gain;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_changed_means_only_delayed() {
        for overlap in [4, 8] {
            let mut s = Stft::new(512, overlap, 1, 1);
            let x: Vec<f32> = (0..4000).map(|k| (k as f32 * 0.1).sin() * 0.7 + (k as f32 * 1.3).cos() * 0.2).collect();
            let mut y = vec![0f32; 4000];
            for k in 0..4000 {
                let mut out = [0.0];
                s.tick(&[x[k]], &mut out, |_| {});
                y[k] = out[0];
            }
            for k in 1100..4000 {
                assert!((y[k] - x[k - s.latency()]).abs() < 1e-4, "{overlap} {k}: {} {}", y[k], x[k - 512]);
            }
        }
    }
}
