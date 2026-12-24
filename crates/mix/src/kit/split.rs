//! Cuts a sound into bands that add up to the whole again, in two ways: at once with some
//! turning of the phase, or later and with the phase untouched.

use super::design::{Cell, Tune};
use std::f64::consts::PI;
use std::sync::Arc;
use wright_core::SLICE;
use wright_dsp::realfft::num_complex::Complex32;
use wright_dsp::realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

/// Most bands.
pub const MOST: usize = 6;

pub type Slice = [[f64; 2]; SLICE];

/// Pairs of a Butterworth low-pass whose square is the crossover: 1 / Q. Steps: 12, 24 and 48
/// dB per octave.
const PAIRS: [&[f64]; 3] = [&[2.0], &[std::f64::consts::SQRT_2], &[1.847_759_065, 0.765_366_865]];

/// One crossover: everything below, and everything together with its phase turned the same way.
#[derive(Clone, Copy, Default)]
struct Cross {
    low: [Cell; 4],
    all: [Cell; 2],
}

fn tunes(slope: usize, f: f32, rate: f32) -> ([Tune; 4], [Tune; 2]) {
    let g = (PI * (f as f64 / rate as f64).min(0.49)).tan();
    let one = |k: f64, c: [f64; 3]| {
        let t = 1.0 / (1.0 + g * (g + k));
        Tune { x: [t, g * t, g * g * t, c[0], c[1], c[2]] }
    };
    let (mut low, mut all) = ([Tune::PASS; 4], [Tune::PASS; 2]);
    match slope {
        0 => {
            low[0] = one(2.0, [0.0, 0.0, 1.0]);
            all[0] = one(2.0, [-1.0, 2.0, 2.0]);
        }
        _ => {
            for (i, k) in PAIRS[slope.min(2)].iter().enumerate() {
                low[2 * i] = one(*k, [0.0, 0.0, 1.0]);
                low[2 * i + 1] = low[2 * i];
                all[i] = one(*k, [1.0, -2.0 * k, 0.0]);
            }
        }
    }
    (low, all)
}

fn counts(slope: usize) -> (usize, usize) {
    [(1, 1), (2, 1), (4, 2)][slope.min(2)]
}

/// Bands without delay. The sum has the loudness of the original at every frequency.
pub struct Tree {
    rate: f32,
    cross: [Cross; MOST - 1],
    /// For every lower band: the same turns that the higher ones get later.
    turns: [[[Cell; 2]; MOST - 1]; MOST - 1],
    set: [f32; MOST - 1],
    slope: usize,
    count: usize,
}

impl Tree {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            cross: [Cross::default(); MOST - 1],
            turns: [[[Cell::default(); 2]; MOST - 1]; MOST - 1],
            set: [f32::NAN; MOST - 1],
            slope: 9,
            count: 0,
        }
    }

    /// `at` holds the crossovers from low to high; there is one band more.
    pub fn set(&mut self, at: &[f32], slope: usize) {
        let fresh = slope != self.slope || at.len() + 1 != self.count;
        if fresh {
            self.slope = slope;
            self.count = at.len() + 1;
            self.cross = [Cross::default(); MOST - 1];
            self.turns = [[[Cell::default(); 2]; MOST - 1]; MOST - 1];
        }
        for (i, f) in at.iter().enumerate() {
            if fresh || (*f - self.set[i]).abs() > 1e-3 * *f || self.set[i].is_nan() {
                self.set[i] = *f;
                let (low, all) = tunes(slope, *f, self.rate);
                let put = |c: &mut Cell, t: Tune| if fresh { c.jump(t) } else { c.set(t) };
                for (c, t) in self.cross[i].low.iter_mut().zip(low) {
                    put(c, t);
                }
                for (c, t) in self.cross[i].all.iter_mut().zip(all) {
                    put(c, t);
                }
                for lower in &mut self.turns {
                    for (c, t) in lower[i].iter_mut().zip(all) {
                        put(c, t);
                    }
                }
            }
        }
    }

    pub fn run(&mut self, x: &[[f64; 2]], out: &mut [Slice; MOST]) {
        let n = x.len();
        let (lows, alls) = counts(self.slope);
        let mut rest = [[0f64; 2]; SLICE];
        rest[..n].copy_from_slice(x);
        for i in 0..self.count.max(1) - 1 {
            let mut low = rest;
            for c in &mut self.cross[i].low[..lows] {
                c.run(&mut low[..n]);
            }
            for c in &mut self.cross[i].all[..alls] {
                c.run(&mut rest[..n]);
            }
            for (r, l) in rest[..n].iter_mut().zip(&low) {
                *r = [r[0] - l[0], r[1] - l[1]];
            }
            for (k, lower) in out.iter_mut().enumerate().take(i) {
                for c in &mut self.turns[k][i][..alls] {
                    c.run(&mut lower[..n]);
                }
            }
            out[i] = low;
        }
        out[self.count.max(1) - 1] = rest;
    }
}

#[derive(Clone)]
struct Spectra {
    re: Vec<f32>,
    im: Vec<f32>,
}

/// The low-passes of a [`Comb`], as spectra of short pieces.
pub struct Teeth {
    lows: Vec<Spectra>,
    parts: usize,
    block: usize,
    pub len: usize,
}

impl Teeth {
    pub fn new(rate: f32, len: usize, block: usize, at: &[f32], slope: usize) -> Self {
        let size = 2 * len;
        let (back, forth) = (RealFftPlanner::<f64>::new().plan_fft_inverse(size), RealFftPlanner::<f32>::new().plan_fft_forward(2 * block));
        let order = [2, 4, 8][slope.min(2)];
        let parts = len.div_ceil(block);
        let lows = at
            .iter()
            .map(|f| {
                let mut s = back.make_input_vec();
                for (k, s) in s.iter_mut().enumerate() {
                    // The square of a Butterworth filter, around the middle of the piece.
                    let h = 1.0 / (1.0 + (k as f64 * rate as f64 / size as f64 / *f as f64).powi(order));
                    s.re = [1.0, 0.0, -1.0, 0.0][k % 4] * h / size as f64;
                    s.im = [0.0, -1.0, 0.0, 1.0][k % 4] * h / size as f64;
                }
                s[0].im = 0.0;
                s[len].im = 0.0;
                let mut time = back.make_output_vec();
                let _ = back.process(&mut s, &mut time);
                let mut all = Spectra { re: vec![0.0; parts * (block + 1)], im: vec![0.0; parts * (block + 1)] };
                let (mut piece, mut bins) = (forth.make_input_vec(), forth.make_output_vec());
                for p in 0..parts {
                    piece.fill(0.0);
                    for i in 0..block.min(len - p * block) {
                        let j = p * block + i;
                        let edge = ((j as f64 / len as f64).min(1.0 - j as f64 / len as f64) * 4.0).min(1.0);
                        piece[i] = (time[j] * (0.5 - 0.5 * (PI * edge).cos()) / (2 * block) as f64) as f32;
                    }
                    let _ = forth.process(&mut piece, &mut bins);
                    for (k, b) in bins.iter().enumerate() {
                        all.re[p * (block + 1) + k] = b.re;
                        all.im[p * (block + 1) + k] = b.im;
                    }
                }
                all
            })
            .collect();
        Self { lows, parts, block, len }
    }
}

/// Bands with a straight phase, `block + len / 2` samples late. They add up to exactly the
/// delayed original.
pub struct Comb {
    block: usize,
    fft: Arc<dyn RealToComplex<f32>>,
    ifft: Arc<dyn ComplexToReal<f32>>,
    input: [Vec<f32>; 2],
    past: [Spectra; 2],
    parts: usize,
    newest: usize,
    fill: usize,
    /// What the low-passes give, for each crossover and side.
    lows: [[Vec<f32>; 2]; MOST - 1],
    old: Vec<f32>,
    late: Vec<[f64; 2]>,
    at: usize,
    time: Vec<f32>,
    bins: Vec<Complex32>,
    scratch: Vec<Complex32>,
    now: Option<Box<Teeth>>,
    next: Option<Box<Teeth>>,
    waste: Option<Box<Teeth>>,
}

impl Comb {
    pub fn new(block: usize, longest: usize) -> Self {
        let mut plan = RealFftPlanner::<f32>::new();
        let (fft, ifft) = (plan.plan_fft_forward(2 * block), plan.plan_fft_inverse(2 * block));
        let parts = longest.div_ceil(block);
        let empty = Spectra { re: vec![0.0; parts * (block + 1)], im: vec![0.0; parts * (block + 1)] };
        Self {
            block,
            input: std::array::from_fn(|_| vec![0.0; 2 * block]),
            past: [empty.clone(), empty],
            parts,
            newest: 0,
            fill: 0,
            lows: std::array::from_fn(|_| std::array::from_fn(|_| vec![0.0; block])),
            old: vec![0.0; block],
            late: vec![[0.0; 2]; block + longest / 2],
            at: 0,
            time: vec![0.0; 2 * block],
            bins: vec![Complex32::default(); block + 1],
            scratch: vec![Complex32::default(); fft.get_scratch_len().max(ifft.get_scratch_len())],
            fft,
            ifft,
            now: None,
            next: None,
            waste: None,
        }
    }

    pub fn swap(&mut self, new: Box<Teeth>) -> Option<Box<Teeth>> {
        if new.block != self.block || new.parts > self.parts {
            return Some(new);
        }
        match self.next.replace(new) {
            Some(old) => Some(old),
            None => self.waste.take(),
        }
    }

    pub fn ready(&self) -> bool {
        self.now.is_some() || self.next.is_some()
    }

    pub fn latency(block: usize, len: usize) -> usize {
        block + len / 2
    }

    pub fn clear(&mut self) {
        self.input.iter_mut().for_each(|x| x.fill(0.0));
        for p in &mut self.past {
            p.re.fill(0.0);
            p.im.fill(0.0);
        }
        self.lows.iter_mut().flatten().for_each(|x| x.fill(0.0));
        self.late.fill([0.0; 2]);
    }

    /// `count` bands. Without a filter everything is in the first one.
    pub fn run(&mut self, x: &[[f64; 2]], out: &mut [Slice; MOST], count: usize) {
        let len = self.now.as_ref().or(self.next.as_ref()).map_or(0, |t| t.len);
        let delay = (self.block + len / 2).min(self.late.len());
        for (k, x) in x.iter().enumerate() {
            if self.at >= delay {
                self.at = 0;
            }
            let whole = std::mem::replace(&mut self.late[self.at], *x);
            self.at += 1;
            let mut below = [0f64; 2];
            for b in 0..count {
                let up: [f64; 2] = if b + 1 == count { whole } else { std::array::from_fn(|c| self.lows[b][c][self.fill] as f64) };
                out[b][k] = [up[0] - below[0], up[1] - below[1]];
                below = up;
            }
            for c in 0..2 {
                self.input[c][self.block + self.fill] = x[c] as f32;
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
        let new = self.next.take();
        let old = self.now.take();
        for i in 0..MOST - 1 {
            for c in 0..2 {
                let has_old = old.as_ref().is_some_and(|t| self.apply(t, i, c));
                if has_old {
                    self.lows[i][c].copy_from_slice(&self.time[self.block..]);
                }
                if let Some(t) = &new {
                    if has_old {
                        self.old.copy_from_slice(&self.lows[i][c]);
                    }
                    if self.apply(t, i, c) {
                        let n = self.block as f32;
                        for (k, (o, x)) in self.lows[i][c].iter_mut().zip(&self.time[self.block..]).enumerate() {
                            let t = if has_old { (k as f32 + 0.5) / n } else { 1.0 };
                            *o = if has_old { self.old[k] + (x - self.old[k]) * t } else { *x };
                        }
                    }
                }
            }
        }
        self.now = match new {
            Some(t) => {
                self.waste = old;
                Some(t)
            }
            None => old,
        };
    }

    /// Leaves the result in the second half of `time`.
    fn apply(&mut self, t: &Teeth, i: usize, c: usize) -> bool {
        let Some(h) = t.lows.get(i) else {
            return false;
        };
        let bins = self.block + 1;
        self.bins.fill(Complex32::default());
        for p in 0..t.parts {
            let slot = (self.newest + p) % self.parts * bins;
            let (xr, xi) = (&self.past[c].re[slot..slot + bins], &self.past[c].im[slot..slot + bins]);
            let (hr, hi) = (&h.re[p * bins..(p + 1) * bins], &h.im[p * bins..(p + 1) * bins]);
            for (k, b) in self.bins[..bins].iter_mut().enumerate() {
                b.re += xr[k] * hr[k] - xi[k] * hi[k];
                b.im += xr[k] * hi[k] + xi[k] * hr[k];
            }
        }
        self.bins[0].im = 0.0;
        self.bins[self.block].im = 0.0;
        let _ = self.ifft.process_with_scratch(&mut self.bins, &mut self.time, &mut self.scratch);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::spectrum::response_at;

    fn sum(out: &[Slice; MOST], count: usize, k: usize) -> f64 {
        out[..count].iter().map(|b| b[k][0]).sum()
    }

    #[test]
    fn bands_add_up_to_the_whole() {
        let rate = 48_000.0;
        for slope in 0..3 {
            for at in [&[200.0f32, 2000.0][..], &[60.0, 200.0, 700.0, 2500.0, 8000.0][..]] {
                let count = at.len() + 1;
                let mut tree = Tree::new(rate);
                tree.set(at, slope);
                let mut comb = Comb::new(512, 4096);
                assert!(comb.swap(Box::new(Teeth::new(rate, 4096, 512, at, slope))).is_none());
                let mut out = [[[0.0; 2]; SLICE]; MOST];
                let (mut a, mut b) = (Vec::new(), Vec::new());
                let mut low = Vec::new();
                for t in 0..1024 {
                    let mut x = [[0.0; 2]; SLICE];
                    // The filter arrives at the first turn, so the peak comes after it.
                    let hit = if t == 32 { 1.0 } else { 0.0 };
                    x[0] = [hit, hit];
                    tree.run(&x, &mut out);
                    a.extend((0..SLICE).map(|k| sum(&out, count, k) as f32));
                    comb.run(&x, &mut out, count);
                    b.extend((0..SLICE).map(|k| sum(&out, count, k) as f32));
                    low.extend((0..SLICE).map(|k| out[0][k][0] as f32));
                }
                for f in [30.0, 60.0, 200.0, 450.0, 2000.0, 9000.0, 19_000.0] {
                    let g = 20.0 * response_at(&a[1024..], f, rate as f64).log10();
                    assert!(g.abs() < 0.01, "slope {slope}, {f} Hz: {g} dB");
                }
                let peak = 1024 + Comb::latency(512, 4096);
                assert!((b[peak] - 1.0).abs() < 1e-5, "{}", b[peak]);
                assert!(b.iter().enumerate().all(|(k, x)| k == peak || x.abs() < 1e-5));
                // Half the voltage at a crossover, where two bands meet with the same phase.
                let g = 20.0 * response_at(&low, at[0] as f64, rate as f64).log10();
                assert!((g + 6.02).abs() < 0.1, "slope {slope}, {} Hz: {g} dB", at[0]);
            }
        }
    }
}
