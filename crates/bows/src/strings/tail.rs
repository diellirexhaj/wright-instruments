//! Convolution for two sides at once with a long response. The first part runs in small blocks
//! without latency, the rest in large ones, which costs a fraction of small blocks all the way.

use std::f32::consts::TAU;
use std::sync::Arc;
use wright_dsp::convolver::{Convolver, Mark, mark};
use wright_dsp::store::Pool;

const BLOCK: usize = 1024;
const SIZE: usize = 2 * BLOCK;
const BINS: usize = BLOCK + 1;

/// A Fourier transform of 2048 points on separate real and imaginary parts.
struct Fourier {
    cos: Vec<f32>,
    sin: Vec<f32>,
    order: Vec<u16>,
}

impl Fourier {
    fn new() -> Self {
        let bits = SIZE.trailing_zeros();
        // Twiddles of every stage behind each other, so that they are read in a row.
        let (mut cos, mut sin) = (Vec::with_capacity(SIZE), Vec::with_capacity(SIZE));
        let mut half = 1;
        while half < SIZE {
            for k in 0..half {
                let a = -TAU * k as f32 / (2 * half) as f32;
                cos.push(a.cos());
                sin.push(a.sin());
            }
            half *= 2;
        }
        Self { cos, sin, order: (0..SIZE).map(|i| (i.reverse_bits() >> (usize::BITS - bits)) as u16).collect() }
    }

    fn run(&self, re: &mut [f32], im: &mut [f32]) {
        for (i, j) in self.order.iter().enumerate() {
            let j = *j as usize;
            if i < j {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let (mut half, mut at) = (1, 0);
        while half < SIZE {
            let (c, s) = (&self.cos[at..at + half], &self.sin[at..at + half]);
            for (re, im) in re.chunks_exact_mut(2 * half).zip(im.chunks_exact_mut(2 * half)) {
                let (ra, rb) = re.split_at_mut(half);
                let (ia, ib) = im.split_at_mut(half);
                for ((((ra, rb), ia), ib), (c, s)) in ra.iter_mut().zip(rb).zip(ia).zip(ib).zip(c.iter().zip(s)) {
                    let (x, y) = (*rb * c - *ib * s, *rb * s + *ib * c);
                    *rb = *ra - x;
                    *ib = *ia - y;
                    *ra += x;
                    *ia += y;
                }
            }
            at += half;
            half *= 2;
        }
    }
}

/// Half a spectrum of both sides: left real, left imaginary, right real, right imaginary.
type Half = [Vec<f32>; 4];

pub struct Pair {
    head: [Convolver; 2],
    fourier: Arc<Fourier>,
    taps: Arc<Vec<Half>>,
    past: Vec<Half>,
    newest: usize,
    /// The block before and the one that is being filled.
    input: [Vec<f32>; 2],
    out: [Vec<f32>; 2],
    fill: usize,
    re: Vec<f32>,
    im: Vec<f32>,
    sum: Half,
}

fn half() -> Half {
    std::array::from_fn(|_| vec![0.0; BINS])
}

impl Pair {
    /// `turn` shifts the moment of the large blocks, so that several pairs do not work in the same
    /// instant.
    pub fn new(ir: &[Vec<f32>; 2], turn: usize) -> Self {
        let short = |k: usize| Convolver::new(&ir[k][..ir[k].len().min(BLOCK)]);
        static ALL: Pool<(), Fourier> = Pool::new();
        let fourier = ALL.get((), Fourier::new);
        let (mut re, mut im) = (vec![0.0; SIZE], vec![0.0; SIZE]);
        // Instruments with the same body read the same table.
        static BODIES: Pool<[Mark; 2], Vec<Half>> = Pool::new();
        let taps = BODIES.get([mark(&ir[0]), mark(&ir[1])], || {
            let mut taps = Vec::new();
            let mut at = BLOCK;
            while at < ir[0].len() {
                re.fill(0.0);
                im.fill(0.0);
                let n = BLOCK.min(ir[0].len() - at);
                for i in 0..n {
                    re[i] = ir[0][at + i] / SIZE as f32;
                    im[i] = ir[1][at + i] / SIZE as f32;
                }
                fourier.run(&mut re, &mut im);
                let mut part = half();
                split(&re, &im, &mut part);
                taps.push(part);
                at += BLOCK;
            }
            taps
        });
        Self {
            head: [short(0), short(1)],
            past: taps.iter().map(|_| half()).collect(),
            taps,
            fourier,
            newest: 0,
            input: [vec![0.0; SIZE], vec![0.0; SIZE]],
            out: [vec![0.0; BLOCK], vec![0.0; BLOCK]],
            fill: (turn * 160) % BLOCK,
            re,
            im,
            sum: half(),
        }
    }

    pub fn process(&mut self, l: &mut [f64], r: &mut [f64]) {
        if self.taps.is_empty() {
            self.head[0].process(l);
            self.head[1].process(r);
            return;
        }
        let mut from = 0;
        while from < l.len() {
            // A slice may reach into the next block.
            let n = (l.len() - from).min(BLOCK - self.fill);
            let (l, r) = (&mut l[from..from + n], &mut r[from..from + n]);
            for i in 0..n {
                self.input[0][BLOCK + self.fill + i] = l[i] as f32;
                self.input[1][BLOCK + self.fill + i] = r[i] as f32;
            }
            self.head[0].process(l);
            self.head[1].process(r);
            for i in 0..n {
                l[i] += self.out[0][self.fill + i] as f64;
                r[i] += self.out[1][self.fill + i] as f64;
            }
            self.fill += n;
            if self.fill == BLOCK {
                self.fill = 0;
                self.next();
            }
            from += n;
        }
    }

    fn next(&mut self) {
        let n = self.taps.len();
        self.newest = (self.newest + n - 1) % n;
        let quiet = |x: &f32| if x.abs() < 1e-20 { 0.0 } else { *x };
        for i in 0..SIZE {
            self.re[i] = quiet(&self.input[0][i]);
            self.im[i] = quiet(&self.input[1][i]);
        }
        self.fourier.run(&mut self.re, &mut self.im);
        split(&self.re, &self.im, &mut self.past[self.newest]);
        self.sum.iter_mut().for_each(|s| s.fill(0.0));
        for (p, h) in self.taps.iter().enumerate() {
            let x = &self.past[(self.newest + p) % n];
            let (a, b) = self.sum.split_at_mut(2);
            for (side, sum) in [a, b].into_iter().enumerate() {
                let (yr, yi) = sum.split_at_mut(1);
                let (xr, xi, hr, hi) = (&x[2 * side][..BINS], &x[2 * side + 1][..BINS], &h[2 * side][..BINS], &h[2 * side + 1][..BINS]);
                let (yr, yi) = (&mut yr[0][..BINS], &mut yi[0][..BINS]);
                for k in 0..BINS {
                    yr[k] += xr[k] * hr[k] - xi[k] * hi[k];
                    yi[k] += xr[k] * hi[k] + xi[k] * hr[k];
                }
            }
        }
        // Both sides go back together: left as the real part, right as the imaginary one. The
        // transform backwards is the one forwards with real and imaginary exchanged.
        let [lr, li, rr, ri] = &self.sum;
        for k in 0..BINS {
            self.re[k] = lr[k] - ri[k];
            self.im[k] = li[k] + rr[k];
            if k > 0 && k < BLOCK {
                self.re[SIZE - k] = lr[k] + ri[k];
                self.im[SIZE - k] = rr[k] - li[k];
            }
        }
        self.fourier.run(&mut self.im, &mut self.re);
        self.out[0].copy_from_slice(&self.re[BLOCK..]);
        self.out[1].copy_from_slice(&self.im[BLOCK..]);
        for x in &mut self.input {
            x.copy_within(BLOCK.., 0);
        }
    }
}

/// Takes the spectra of two real signals out of the one of `left + i right`.
fn split(re: &[f32], im: &[f32], out: &mut Half) {
    for k in 0..BINS {
        let j = (SIZE - k) % SIZE;
        out[0][k] = 0.5 * (re[k] + re[j]);
        out[1][k] = 0.5 * (im[k] - im[j]);
        out[2][k] = 0.5 * (im[k] + im[j]);
        out[3][k] = 0.5 * (re[j] - re[k]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::Rng;

    #[test]
    fn it_does_the_same_as_the_long_way() {
        let mut rng = Rng::new(3);
        let mut noise = |n: usize| -> Vec<f32> { (0..n).map(|_| rng.both()).collect() };
        let ir = [noise(3500), noise(3500)];
        let x = [noise(6016), noise(6016)];
        let mut pair = Pair::new(&ir, 2);
        for at in (0..6000).step_by(24) {
            let mut b: [Vec<f64>; 2] = std::array::from_fn(|s| x[s][at..at + 24].iter().map(|x| *x as f64).collect());
            let [l, r] = &mut b;
            pair.process(l, r);
            for side in 0..2 {
                for i in (0..24).step_by(7) {
                    let t = at + i;
                    let want: f64 = (0..3500.min(t + 1)).map(|k| ir[side][k] as f64 * x[side][t - k] as f64).sum();
                    assert!((want - b[side][i]).abs() < 1e-2, "{side} {t}: {want} {}", b[side][i]);
                }
            }
        }
    }
}
