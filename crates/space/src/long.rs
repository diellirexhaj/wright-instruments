//! Convolution with responses of many seconds. The first moments run in small pieces and without
//! delay, the rest in large ones whose work is spread evenly over time.

use std::sync::Arc;
use wright_dsp::realfft::num_complex::Complex32;
use wright_dsp::realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

const HEAD: usize = 128;
/// Size of the pieces. Pieces of a stage begin at twice their size (at once for the first), so
/// that there is a whole piece of time to calculate them.
const STAGES: [usize; 3] = [128, 1024, 8192];

struct Stage {
    b: usize,
    fft: Arc<dyn RealToComplex<f32>>,
    ifft: Arc<dyn ComplexToReal<f32>>,
    parts: usize,
    taps: Vec<Complex32>,
    past: Vec<Complex32>,
    newest: usize,
    /// The last two pieces of input; the current one is the second half.
    input: Vec<f32>,
    fill: usize,
    time: Vec<f32>,
    sum: Vec<Complex32>,
    scratch: Vec<Complex32>,
    /// What is played now, and what is being made for afterwards.
    out: Vec<f32>,
    next: Vec<f32>,
    done: usize,
}

impl Stage {
    fn new(b: usize, ir: &[f32], plan: &mut RealFftPlanner<f32>) -> Self {
        let (fft, ifft) = (plan.plan_fft_forward(2 * b), plan.plan_fft_inverse(2 * b));
        let parts = ir.len().div_ceil(b);
        let bins = b + 1;
        let mut taps = vec![Complex32::default(); parts * bins];
        let mut scratch = vec![Complex32::default(); fft.get_scratch_len().max(ifft.get_scratch_len())];
        let mut time = vec![0f32; 2 * b];
        let norm = 1.0 / (2 * b) as f32;
        for (part, spectrum) in ir.chunks(b).zip(taps.chunks_mut(bins)) {
            time.fill(0.0);
            for (t, x) in time.iter_mut().zip(part) {
                *t = x * norm;
            }
            let _ = fft.process_with_scratch(&mut time, spectrum, &mut scratch);
        }
        Self {
            b,
            parts,
            past: vec![Complex32::default(); taps.len()],
            taps,
            newest: 0,
            input: vec![0.0; 2 * b],
            fill: 0,
            time,
            sum: vec![Complex32::default(); bins],
            scratch,
            out: vec![0.0; b],
            next: vec![0.0; b],
            done: 0,
            fft,
            ifft,
        }
    }

    fn forward(&mut self) {
        let bins = self.b + 1;
        self.newest = (self.newest + self.parts - 1) % self.parts;
        for (t, x) in self.time.iter_mut().zip(&self.input) {
            *t = if x.abs() < 1e-20 { 0.0 } else { *x };
        }
        let slot = &mut self.past[self.newest * bins..(self.newest + 1) * bins];
        let _ = self.fft.process_with_scratch(&mut self.time, slot, &mut self.scratch);
        self.input.copy_within(self.b.., 0);
        self.sum.fill(Complex32::default());
        self.done = 0;
    }

    fn add_until(&mut self, goal: usize) {
        let bins = self.b + 1;
        while self.done < goal.min(self.parts) {
            let from = (self.newest + self.done) % self.parts;
            let x = &self.past[from * bins..(from + 1) * bins];
            let h = &self.taps[self.done * bins..(self.done + 1) * bins];
            for ((s, x), h) in self.sum.iter_mut().zip(x).zip(h) {
                s.re += x.re * h.re - x.im * h.im;
                s.im += x.re * h.im + x.im * h.re;
            }
            self.done += 1;
        }
    }

    fn back(&mut self) {
        self.add_until(self.parts);
        self.sum[0].im = 0.0;
        self.sum[self.b].im = 0.0;
        let _ = self.ifft.process_with_scratch(&mut self.sum, &mut self.time, &mut self.scratch);
        self.next.copy_from_slice(&self.time[self.b..]);
    }
}

pub struct Long {
    head: [f32; HEAD],
    input: [f32; 2 * HEAD],
    fill: usize,
    stages: Vec<Stage>,
}

impl Long {
    pub fn new(ir: &[f32]) -> Self {
        let mut head = [0f32; HEAD];
        for (i, x) in ir.iter().take(HEAD).enumerate() {
            head[HEAD - 1 - i] = *x;
        }
        let mut plan = RealFftPlanner::<f32>::new();
        let mut stages = Vec::new();
        for (k, b) in STAGES.into_iter().enumerate() {
            let from = if k == 0 { b } else { 2 * b };
            let to = STAGES.get(k + 1).map_or(ir.len(), |n| 2 * n);
            if ir.len() > from {
                stages.push(Stage::new(b, &ir[from..to.min(ir.len())], &mut plan));
            }
        }
        Self { head, input: [0.0; 2 * HEAD], fill: 0, stages }
    }

    /// Replaces the signal by its answer.
    pub fn process(&mut self, buf: &mut [f32]) {
        let mut at = 0;
        while at < buf.len() {
            let n = (buf.len() - at).min(HEAD - self.fill);
            let x = &mut buf[at..at + n];
            self.input[HEAD + self.fill..HEAD + self.fill + n].copy_from_slice(x);
            for s in &mut self.stages {
                s.input[s.b + s.fill..s.b + s.fill + n].copy_from_slice(x);
            }
            for (i, y) in x.iter_mut().enumerate() {
                let window = &self.input[self.fill + i + 1..self.fill + i + 1 + HEAD];
                let mut lanes = [0f32; 8];
                for (a, b) in window.as_chunks::<8>().0.iter().zip(self.head.as_chunks::<8>().0) {
                    for k in 0..8 {
                        lanes[k] += a[k] * b[k];
                    }
                }
                *y = lanes.iter().sum();
            }
            for s in &mut self.stages {
                for (y, t) in x.iter_mut().zip(&s.out[s.fill..]) {
                    *y += t;
                }
                s.fill += n;
            }
            self.fill += n;
            at += n;
            if self.fill == HEAD {
                self.fill = 0;
                self.input.copy_within(HEAD.., 0);
                for (k, s) in self.stages.iter_mut().enumerate() {
                    let steps = s.b / HEAD;
                    if k == 0 {
                        s.fill = 0;
                        s.forward();
                        s.back();
                        std::mem::swap(&mut s.out, &mut s.next);
                    } else if s.fill == s.b {
                        // `next` was finished in the last step of the piece before.
                        s.fill = 0;
                        std::mem::swap(&mut s.out, &mut s.next);
                        s.forward();
                    } else {
                        let step = s.fill / HEAD;
                        if step + 1 < steps {
                            s.add_until((s.parts * step).div_ceil(steps - 2));
                        } else {
                            s.back();
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::Rng;

    #[test]
    fn it_equals_the_direct_sum() {
        let mut rng = Rng::new(2);
        let ir: Vec<f32> = (0..21_000).map(|_| rng.both()).collect();
        let mut c = Long::new(&ir);
        // A few clicks: the answer is the sum of shifted responses.
        let clicks = [(5usize, 1.0f32), (700, -0.5), (9000, 0.25), (20_111, 1.0)];
        let mut x = vec![0f32; 48_000];
        for (at, g) in clicks {
            x[at] = g;
        }
        let mut at = 0;
        for n in [1usize, 31, 32, 7, 128, 500].into_iter().cycle() {
            let end = (at + n).min(x.len());
            c.process(&mut x[at..end]);
            at = end;
            if at == x.len() {
                break;
            }
        }
        for i in (0usize..48_000).step_by(37) {
            let wanted: f32 = clicks.iter().map(|(at, g)| i.checked_sub(*at).and_then(|k| ir.get(k)).unwrap_or(&0.0) * g).sum();
            assert!((x[i] - wanted).abs() < 2e-4, "{i}: {} and {wanted}", x[i]);
        }
    }
}
