//! Long symmetric filters for stereo: changes loudness without moving the phase, for the price
//! of a delay. New settings are cross-faded within one block, with the full past of the sound,
//! so that they can move all the time.

use std::f64::consts::PI;
use std::sync::Arc;
use wright_dsp::realfft::num_complex::{Complex32, Complex64};
use wright_dsp::realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

/// Numbers side by side, which the vector unit likes better than pairs.
#[derive(Clone, Default)]
struct Bins {
    re: Vec<f32>,
    im: Vec<f32>,
}

impl Bins {
    fn new(n: usize) -> Self {
        Self { re: vec![0.0; n], im: vec![0.0; n] }
    }
}

/// What comes out left and right for what goes in left and right, as spectra of short pieces.
pub struct Kernel {
    /// `[to][from]`; the ways across exist only if sides are treated differently from the middle.
    ways: [[Option<Bins>; 2]; 2],
    parts: usize,
    block: usize,
    pub len: usize,
}

impl Kernel {
    /// `len` taps with their middle at `len / 2`. `want` gives the response for a frequency, in
    /// the same order as `ways`. `cross` tells whether left and right mix.
    pub fn new(rate: f64, len: usize, block: usize, cross: bool, mut want: impl FnMut(f64) -> [[Complex64; 2]; 2]) -> Self {
        let size = 2 * len;
        let mut plan = RealFftPlanner::<f64>::new();
        let back = plan.plan_fft_inverse(size);
        let mut plan32 = RealFftPlanner::<f32>::new();
        let forth = plan32.plan_fft_forward(2 * block);
        let mut spectra: [[Vec<Complex64>; 2]; 2] = Default::default();
        for k in 0..=len {
            let h = want(k as f64 * rate / size as f64);
            // Half of the length later: a turn that alternates between bins.
            let turn = Complex64::from_polar(1.0 / size as f64, -PI * k as f64 / 2.0);
            for to in 0..2 {
                for from in 0..2 {
                    if to == from || cross {
                        let mut x = h[to][from] * turn;
                        if k == 0 || k == len {
                            x.im = 0.0;
                        }
                        spectra[to][from].push(x);
                    }
                }
            }
        }
        let parts = len.div_ceil(block);
        let mut time = back.make_output_vec();
        let mut piece = forth.make_input_vec();
        let mut bins = forth.make_output_vec();
        let ways = spectra.map(|row| {
            row.map(|mut s| {
                if s.is_empty() || back.process(&mut s, &mut time).is_err() {
                    return None;
                }
                let mut all = Bins::new(parts * (block + 1));
                for (p, chunk) in time[..len].chunks(block).enumerate() {
                    piece.fill(0.0);
                    for (i, (x, y)) in chunk.iter().zip(piece.iter_mut()).enumerate() {
                        // The outer quarters fade out.
                        let t = (p * block + i) as f64 / len as f64;
                        let edge = (t.min(1.0 - t) * 4.0).min(1.0);
                        *y = (x * (0.5 - 0.5 * (PI * edge).cos()) / (2 * block) as f64) as f32;
                    }
                    let _ = forth.process(&mut piece, &mut bins);
                    for (k, b) in bins.iter().enumerate() {
                        all.re[p * (block + 1) + k] = b.re;
                        all.im[p * (block + 1) + k] = b.im;
                    }
                }
                Some(all)
            })
        });
        Self { ways, parts, block, len }
    }

    pub fn block(&self) -> usize {
        self.block
    }
}

pub struct FirBank {
    block: usize,
    fft: Arc<dyn RealToComplex<f32>>,
    ifft: Arc<dyn ComplexToReal<f32>>,
    input: [Vec<f32>; 2],
    past: [Bins; 2],
    parts: usize,
    newest: usize,
    fill: usize,
    output: [Vec<f32>; 2],
    time: Vec<f32>,
    bins: Vec<Complex32>,
    sum: Bins,
    scratch: Vec<Complex32>,
    kernel: Option<Box<Kernel>>,
    next: Option<Box<Kernel>>,
    waste: Option<Box<Kernel>>,
}

impl FirBank {
    pub fn new(block: usize, longest: usize) -> Self {
        let mut plan = RealFftPlanner::<f32>::new();
        let (fft, ifft) = (plan.plan_fft_forward(2 * block), plan.plan_fft_inverse(2 * block));
        let parts = longest.div_ceil(block);
        let bins = block + 1;
        Self {
            block,
            input: std::array::from_fn(|_| vec![0.0; 2 * block]),
            past: std::array::from_fn(|_| Bins::new(parts * bins)),
            parts,
            newest: 0,
            fill: 0,
            output: std::array::from_fn(|_| vec![0.0; block]),
            time: vec![0.0; 2 * block],
            bins: vec![Complex32::default(); bins],
            sum: Bins::new(bins),
            scratch: vec![Complex32::default(); fft.get_scratch_len().max(ifft.get_scratch_len())],
            fft,
            ifft,
            kernel: None,
            next: None,
            waste: None,
        }
    }

    /// Takes a new filter and gives back one that is not needed any more.
    pub fn swap(&mut self, new: Box<Kernel>) -> Option<Box<Kernel>> {
        if new.block != self.block || new.parts > self.parts {
            return Some(new);
        }
        match self.next.replace(new) {
            Some(old) => Some(old),
            None => self.waste.take(),
        }
    }

    pub fn ready(&self) -> bool {
        self.kernel.is_some() || self.next.is_some()
    }

    /// Length of the filter that is running or about to run.
    pub fn len(&self) -> usize {
        self.next.as_ref().or(self.kernel.as_ref()).map_or(0, |k| k.len)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn latency(block: usize, len: usize) -> usize {
        block + len / 2
    }

    /// Forgets the past, after it was not used for a while.
    pub fn clear(&mut self) {
        for x in self.input.iter_mut().chain(&mut self.output) {
            x.fill(0.0);
        }
        for p in &mut self.past {
            p.re.fill(0.0);
            p.im.fill(0.0);
        }
        self.fill = 0;
    }

    #[inline]
    pub fn run(&mut self, buf: &mut [[f64; 2]]) {
        for x in buf {
            let at = self.block + self.fill;
            for c in 0..2 {
                self.input[c][at] = x[c] as f32;
                x[c] = self.output[c][self.fill] as f64;
            }
            self.fill += 1;
            if self.fill == self.block {
                self.fill = 0;
                self.turn();
            }
        }
    }

    fn turn(&mut self) {
        let bins = self.block + 1;
        self.newest = (self.newest + self.parts - 1) % self.parts;
        for c in 0..2 {
            for (t, x) in self.time.iter_mut().zip(&self.input[c]) {
                *t = if x.abs() < 1e-20 { 0.0 } else { *x };
            }
            let _ = self.fft.process_with_scratch(&mut self.time, &mut self.bins, &mut self.scratch);
            let slot = self.newest * bins;
            for (k, b) in self.bins.iter().enumerate() {
                self.past[c].re[slot + k] = b.re;
                self.past[c].im[slot + k] = b.im;
            }
            self.input[c].copy_within(self.block.., 0);
        }
        let old = self.kernel.take();
        match &old {
            Some(k) => self.apply(k, |o, x, _| *o = x),
            None => self.output.iter_mut().for_each(|o| o.fill(0.0)),
        }
        self.kernel = match self.next.take() {
            Some(new) => {
                let n = self.block as f32;
                let fresh = old.is_none();
                self.apply(&new, |o, x, k| *o += (x - *o) * if fresh { 1.0 } else { (k as f32 + 0.5) / n });
                self.waste = old;
                Some(new)
            }
            None => old,
        };
    }

    fn apply(&mut self, k: &Kernel, put: impl Fn(&mut f32, f32, usize)) {
        let bins = self.block + 1;
        for to in 0..2 {
            self.sum.re.fill(0.0);
            self.sum.im.fill(0.0);
            for from in 0..2 {
                let Some(way) = &k.ways[to][from] else {
                    continue;
                };
                for p in 0..k.parts {
                    let slot = (self.newest + p) % self.parts * bins;
                    let (xr, xi) = (&self.past[from].re[slot..slot + bins], &self.past[from].im[slot..slot + bins]);
                    let (hr, hi) = (&way.re[p * bins..(p + 1) * bins], &way.im[p * bins..(p + 1) * bins]);
                    let (sr, si) = (&mut self.sum.re[..bins], &mut self.sum.im[..bins]);
                    for i in 0..bins {
                        sr[i] += xr[i] * hr[i] - xi[i] * hi[i];
                        si[i] += xr[i] * hi[i] + xi[i] * hr[i];
                    }
                }
            }
            for (b, (re, im)) in self.bins.iter_mut().zip(self.sum.re.iter().zip(&self.sum.im)) {
                *b = Complex32::new(*re, *im);
            }
            self.bins[0].im = 0.0;
            self.bins[self.block].im = 0.0;
            let _ = self.ifft.process_with_scratch(&mut self.bins, &mut self.time, &mut self.scratch);
            for (i, (o, x)) in self.output[to].iter_mut().zip(&self.time[self.block..]).enumerate() {
                put(o, *x, i);
            }
        }
    }
}
