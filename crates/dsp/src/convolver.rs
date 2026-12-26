//! Zero-latency convolution: the first partition runs directly in the time domain, the rest
//! as uniformly partitioned overlap-save FFT blocks that are ready one block ahead.

use crate::store::{Pool, back, forth};
use realfft::num_complex::Complex;
use realfft::{ComplexToReal, RealToComplex};
use std::hash::{DefaultHasher, Hasher};
use std::sync::Arc;

const BLOCK: usize = 128;

#[inline]
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut lanes = [0f32; 8];
    for (x, y) in a.as_chunks::<8>().0.iter().zip(b.as_chunks::<8>().0) {
        for i in 0..8 {
            lanes[i] += x[i] * y[i];
        }
    }
    lanes.iter().sum()
}

/// Tells responses apart: two that have the same mark are the same.
pub type Mark = (usize, u64, u64);

pub fn mark(ir: &[f32]) -> Mark {
    let sum = |start: u64| {
        let mut h = DefaultHasher::new();
        h.write_u64(start);
        ir.iter().for_each(|x| h.write_u32(x.to_bits()));
        h.finish()
    };
    (ir.len(), sum(1), sum(2))
}

/// Several responses to the same signal, which is transformed only once.
pub struct Convolvers<const N: usize> {
    /// First `BLOCK` taps, reversed.
    head: [[f32; BLOCK]; N],
    /// Last two blocks of input; the current block starts at `BLOCK`.
    input: [f32; 2 * BLOCK],
    fill: usize,

    fft: Arc<dyn RealToComplex<f32>>,
    ifft: Arc<dyn ComplexToReal<f32>>,
    /// Spectra of the taps after the head, `BLOCK + 1` bins per partition. Everybody with the same
    /// response reads the same ones.
    taps: [Arc<Vec<Complex<f32>>>; N],
    /// Spectra of past input blocks in a ring with the same layout.
    past: Vec<Complex<f32>>,
    newest: usize,

    /// Tail contribution to the block that is being played now.
    tail: [[f32; BLOCK]; N],
    time: Vec<f32>,
    sum: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
}

pub type Convolver = Convolvers<1>;

const BINS: usize = BLOCK + 1;

fn spectra(rest: &[f32], fft: &dyn RealToComplex<f32>) -> Vec<Complex<f32>> {
    let mut taps = vec![Complex::default(); rest.len().div_ceil(BLOCK) * BINS];
    let mut scratch = fft.make_scratch_vec();
    let mut time = vec![0f32; 2 * BLOCK];
    let norm = 1.0 / (2 * BLOCK) as f32;
    for (part, spectrum) in rest.chunks(BLOCK).zip(taps.chunks_mut(BINS)) {
        time.fill(0.0);
        for (t, x) in time.iter_mut().zip(part) {
            *t = x * norm;
        }
        fft.process_with_scratch(&mut time, spectrum, &mut scratch).expect("buffer sizes come from the plan");
    }
    taps
}

impl Convolver {
    pub fn new(ir: &[f32]) -> Self {
        Self::of([ir])
    }

    pub fn process(&mut self, buf: &mut [f64]) {
        for x in buf {
            [*x] = self.tick(*x as f32);
        }
    }
}

impl Convolvers<2> {
    /// Takes the signal from `l` and puts the two answers in its place and into `r`.
    pub fn spread(&mut self, l: &mut [f64], r: &mut [f64]) {
        for (l, r) in l.iter_mut().zip(r) {
            [*l, *r] = self.tick(*l as f32);
        }
    }
}

impl<const N: usize> Convolvers<N> {
    pub fn of(irs: [&[f32]; N]) -> Self {
        static ALL: Pool<Mark, Vec<Complex<f32>>> = Pool::new();
        let (fft, ifft) = (forth(2 * BLOCK), back(2 * BLOCK));
        let head = irs.map(|ir| {
            let mut head = [0f32; BLOCK];
            for (i, x) in ir.iter().take(BLOCK).enumerate() {
                head[BLOCK - 1 - i] = *x;
            }
            head
        });
        let taps = irs.map(|ir| {
            let rest = ir.get(BLOCK..).unwrap_or(&[]);
            ALL.get(mark(rest), || spectra(rest, &*fft))
        });
        Self {
            head,
            input: [0.0; 2 * BLOCK],
            fill: 0,
            past: vec![Complex::default(); taps.iter().map(|t| t.len()).max().unwrap_or(0)],
            taps,
            newest: 0,
            tail: [[0.0; BLOCK]; N],
            time: vec![0.0; 2 * BLOCK],
            sum: vec![Complex::default(); BINS],
            scratch: vec![Complex::default(); fft.get_scratch_len().max(ifft.get_scratch_len())],
            fft,
            ifft,
        }
    }

    #[inline]
    fn tick(&mut self, x: f32) -> [f64; N] {
        self.input[BLOCK + self.fill] = x;
        let window = &self.input[self.fill + 1..self.fill + 1 + BLOCK];
        let out = std::array::from_fn(|k| (dot(window, &self.head[k]) + self.tail[k][self.fill]) as f64);
        self.fill += 1;
        if self.fill == BLOCK {
            self.fill = 0;
            self.next_block();
        }
        out
    }

    fn next_block(&mut self) {
        let partitions = self.past.len() / BINS;
        if partitions > 0 {
            self.newest = (self.newest + partitions - 1) % partitions;
            self.time.copy_from_slice(&self.input);
            // A silent stretch decays into denormals that would slow the whole tail down.
            for x in &mut self.time {
                if x.abs() < 1e-20 {
                    *x = 0.0;
                }
            }
            let slot = &mut self.past[self.newest * BINS..(self.newest + 1) * BINS];
            self.fft.process_with_scratch(&mut self.time, slot, &mut self.scratch).expect("buffer sizes come from the plan");
            for (taps, tail) in self.taps.iter().zip(&mut self.tail) {
                self.sum.fill(Complex::default());
                for (p, h) in taps.chunks_exact(BINS).enumerate() {
                    let from = (self.newest + p) % partitions;
                    let x = &self.past[from * BINS..(from + 1) * BINS];
                    for ((s, x), h) in self.sum.iter_mut().zip(x).zip(h) {
                        *s += x * h;
                    }
                }
                self.sum[0].im = 0.0;
                self.sum[BLOCK].im = 0.0;
                self.ifft.process_with_scratch(&mut self.sum, &mut self.time, &mut self.scratch).expect("buffer sizes come from the plan");
                tail.copy_from_slice(&self.time[BLOCK..]);
            }
        }
        self.input.copy_within(BLOCK.., 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn direct(ir: &[f32], x: &[f64]) -> Vec<f64> {
        (0..x.len()).map(|n| ir.iter().enumerate().take(n + 1).map(|(k, h)| *h as f64 * x[n - k]).sum()).collect()
    }

    #[test]
    fn matches_direct_convolution_for_any_block_size_and_length() {
        let noise = |n: usize, seed: u32| {
            let mut s = seed;
            (0..n)
                .map(|_| {
                    s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    s as f64 / u32::MAX as f64 - 0.5
                })
                .collect::<Vec<f64>>()
        };
        let x = noise(1500, 1);
        for ir_len in [0, 1, 127, 128, 129, 700] {
            let ir: Vec<f32> = noise(ir_len, 9).iter().map(|v| *v as f32).collect();
            let expected = direct(&ir, &x);
            for block in [1, 13, 128, 500] {
                let mut conv = Convolver::new(&ir);
                let mut out = x.clone();
                out.chunks_mut(block).for_each(|b| conv.process(b));
                for (n, (a, b)) in out.iter().zip(&expected).enumerate() {
                    assert!((a - b).abs() < 1e-4, "ir {ir_len}, block {block}, sample {n}");
                }
            }
        }
    }

    #[test]
    fn two_responses_to_one_signal_are_the_same_as_two_convolvers() {
        let ir = |n: usize, f: f32| (0..n).map(|k| (k as f32 * f).sin() * (-0.004 * k as f32).exp()).collect::<Vec<_>>();
        let (a, b) = (ir(900, 0.3), ir(500, 0.11));
        let x: Vec<f64> = (0..3000).map(|k| ((k * k) as f64 * 0.001).sin()).collect();
        let (mut one, mut two, mut both) = (Convolver::new(&a), Convolver::new(&b), Convolvers::of([&a[..], &b[..]]));
        // The one with the same response reads the same table.
        assert!(Arc::ptr_eq(&one.taps[0], &both.taps[0]));
        let (mut l, mut r, mut u, mut v) = (x.clone(), x.clone(), x.clone(), x);
        one.process(&mut l);
        two.process(&mut r);
        both.spread(&mut u, &mut v);
        assert_eq!(l, u);
        assert_eq!(r, v);
    }
}
