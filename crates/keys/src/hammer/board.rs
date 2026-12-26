//! The sound board: a wooden plate with a few hundred resonances of its own, and where the
//! microphones stand.

use std::sync::Arc;
use wright_dsp::Rng;
use wright_dsp::convolver::{Convolver, Mark, mark};
use wright_dsp::realfft::num_complex::Complex;
use wright_dsp::realfft::{ComplexToReal, RealToComplex};
use wright_dsp::spectrum::fade_tail;
use wright_dsp::store::{Pool, back, forth};

pub const VIEWS: &[&str] = &["Player", "Audience", "Close", "Under the lid", "Mono room", "Spaced pair"];

#[derive(Clone, Copy, Debug)]
pub struct Board {
    /// 1 is a concert grand, 0 is none.
    pub size: f32,
    pub bright: f32,
    pub decay: f32,
    pub body: f32,
    pub lid: f32,
    pub view: usize,
    pub distance: f32,
    pub width: f32,
    pub seed: u32,
}

/// Both responses, for the left and the right microphone.
pub fn responses(b: &Board, rate: f32) -> [Vec<f32>; 2] {
    let len = (0.36 * rate) as usize;
    let mut out = [vec![0f32; len], vec![0f32; len]];
    let mut rng = Rng::new(b.seed * 31 + 7);
    // How much the two microphones hear the same.
    let same = match b.view {
        0 => 0.35,
        1 => 0.6,
        2 => 0.15,
        3 => 0.5,
        4 => 1.0,
        _ => -0.1,
    };
    let same = 1.0 - (1.0 - same) * b.width.clamp(0.0, 1.0);
    let apart = (1.0 - same * same).max(0.0).sqrt();
    let rate64 = rate as f64;
    if b.size > 0.0 && b.body > 0.0 {
        let low = 48.0 / b.size.max(0.2).powf(0.7);
        let mut f = low;
        let mut total = 0f32;
        let start: Vec<(f32, f32, f32, f32)> = std::iter::from_fn(|| {
            if f > 9000.0f32.min(rate * 0.42) {
                return None;
            }
            // Resonances lie about evenly at first and get further apart in the treble, where the ribs
            // cut the board into strips.
            let gap = 13.0 / b.size.max(0.2).powf(0.8) * (1.0 + (f / 1300.0).powi(2)).sqrt();
            let here = f;
            f += gap * (0.35 + 1.3 * rng.unit());
            let radiates = (here / (low * 1.9)).powi(2) / (1.0 + (here / (low * 1.9)).powi(2));
            let falls = 1.0 / (1.0 + (here / 1700.0).powf(1.25));
            let tilt = 2f32.powf(b.bright * (here / 800.0).log2() * 0.5);
            let size = radiates * falls * tilt * (gap / 13.0).sqrt();
            let t60 = (2.2 / (0.021 * here) * (0.85 + 0.3 * rng.unit()) * b.decay).clamp(0.02, 1.1);
            // A resonance that rings longer builds up more, so it gets less to begin with.
            let size = size * (1.0 / t60).sqrt();
            let a = rng.bell() * size;
            let c = rng.bell() * size;
            total += size * size * t60 * rate / 27.6 * rate / 48_000.0;
            Some((here, a, same * a + apart * c, t60))
        })
        .collect();
        let scale = b.body * 0.85 / total.max(1e-9).sqrt();
        for (freq, a, c, t60) in start {
            let w = std::f64::consts::TAU * freq as f64 / rate64;
            let loss = (-6.907 / (t60 as f64 * rate64)).exp();
            let (cos, sin) = (w.cos() * loss, w.sin() * loss);
            let (mut x, mut y) = (1f64, 0f64);
            let n = ((t60 * 1.2 * rate) as usize).min(len);
            for i in 0..n {
                (x, y) = (cos * x - sin * y, sin * x + cos * y);
                out[0][i] += y as f32 * a * scale;
                out[1][i] += y as f32 * c * scale;
            }
        }
    }
    // The way from the strings to the microphones, and by way of the lid.
    let metres = [0.7, 2.6, 0.3, 0.5, 3.5, 1.6][b.view.min(5)] * (0.5 + b.distance);
    let ms = rate / 1000.0;
    let skew = if b.view == 4 { 0.0 } else { 0.21 * b.width };
    for (side, ir) in out.iter_mut().enumerate() {
        ir[0] += 1.0;
        let off = if side == 0 { 1.0 - skew } else { 1.0 + skew };
        let mut bounce = |after: f32, gain: f32, dull: f32| {
            let at = (after * ms * off) as usize;
            let n = (dull * rate / 48_000.0).max(1.0) as usize;
            for i in 0..n {
                if let Some(x) = ir.get_mut(at + i) {
                    *x += gain * 2.0 / n as f32 * (1.0 - i as f32 / n as f32);
                }
            }
        };
        bounce(1.35 + 0.8 * metres, 0.34 * b.lid, 5.0);
        bounce(2.7 + 0.6 * metres, -0.17 * b.lid, 9.0);
        bounce(3.1 + 2.1 / (0.4 + metres), 0.13 * metres.min(2.5), 7.0);
        bounce(7.9 + 1.2 * metres, 0.075 * metres.min(3.0), 12.0);
        bounce(12.6 + 1.9 * metres, 0.055 * metres.min(3.0), 16.0);
        fade_tail(ir, len / 5);
    }
    out
}

/// Samples in a large block, and the numbers in its spectrum.
const BLOCK: usize = 1024;
const BINS: usize = BLOCK + 1;

/// Convolution with a long response: the beginning without delay, the rest in large blocks, which
/// need a sixth of the work of small ones all the way.
struct Long {
    head: Convolver,
    fft: Arc<dyn RealToComplex<f32>>,
    ifft: Arc<dyn ComplexToReal<f32>>,
    /// Spectra of the parts of the response and of the blocks that were played, real parts first.
    taps: Arc<Vec<[Vec<f32>; 2]>>,
    past: Vec<[Vec<f32>; 2]>,
    newest: usize,
    /// The block before and the one that is being filled.
    input: Vec<f32>,
    out: Vec<f32>,
    fill: usize,
    time: Vec<f32>,
    bins: Vec<Complex<f32>>,
    sum: [Vec<f32>; 2],
    scratch: Vec<Complex<f32>>,
}

impl Long {
    /// `turn` from 0 to 1 moves the moment in which the large blocks are worked on, so that several
    /// of these do not take their time at once.
    fn new(ir: &[f32], turn: f32) -> Self {
        let (fft, ifft) = (forth(2 * BLOCK), back(2 * BLOCK));
        let mut scratch = vec![Complex::default(); fft.get_scratch_len().max(ifft.get_scratch_len())];
        let (mut time, mut bins) = (vec![0f32; 2 * BLOCK], vec![Complex::default(); BINS]);
        // Pianos with the same board read the same table.
        static ALL: Pool<Mark, Vec<[Vec<f32>; 2]>> = Pool::new();
        let split = |bins: &[Complex<f32>]| [bins.iter().map(|z| z.re).collect(), bins.iter().map(|z| z.im).collect()];
        let rest = ir.get(BLOCK..).unwrap_or(&[]);
        let split_all = || {
            rest.chunks(BLOCK)
                .map(|part| {
                    time.fill(0.0);
                    time.iter_mut().zip(part).for_each(|(t, x)| *t = x / (2 * BLOCK) as f32);
                    fft.process_with_scratch(&mut time, &mut bins, &mut scratch).expect("buffer sizes come from the plan");
                    split(&bins)
                })
                .collect::<Vec<_>>()
        };
        let taps = ALL.get(mark(rest), split_all);
        Self {
            head: Convolver::new(&ir[..ir.len().min(BLOCK)]),
            fft,
            ifft,
            past: vec![[vec![0.0; BINS], vec![0.0; BINS]]; taps.len()],
            taps,
            newest: 0,
            input: vec![0.0; 2 * BLOCK],
            out: vec![0.0; BLOCK],
            fill: (turn * BLOCK as f32) as usize % BLOCK,
            time,
            bins,
            sum: [vec![0.0; BINS], vec![0.0; BINS]],
            scratch,
        }
    }

    fn process(&mut self, x: &mut [f64]) {
        let mut rest = x;
        while !rest.is_empty() {
            // A slice may reach into the next block.
            let n = rest.len().min(BLOCK - self.fill);
            let (now, later) = rest.split_at_mut(n);
            for (z, x) in self.input[BLOCK + self.fill..].iter_mut().zip(&*now) {
                *z = *x as f32;
            }
            self.head.process(now);
            for (x, y) in now.iter_mut().zip(&self.out[self.fill..]) {
                *x += *y as f64;
            }
            self.fill += n;
            if self.fill == BLOCK {
                self.fill = 0;
                self.next_block();
            }
            rest = later;
        }
    }

    fn next_block(&mut self) {
        let count = self.taps.len();
        if count == 0 {
            return;
        }
        self.newest = (self.newest + count - 1) % count;
        for (t, x) in self.time.iter_mut().zip(&self.input) {
            // What fades into denormals would slow everything down.
            *t = if x.abs() < 1e-20 { 0.0 } else { *x };
        }
        self.fft.process_with_scratch(&mut self.time, &mut self.bins, &mut self.scratch).expect("buffer sizes come from the plan");
        let [re, im] = &mut self.past[self.newest];
        for ((re, im), z) in re.iter_mut().zip(im).zip(&self.bins) {
            (*re, *im) = (z.re, z.im);
        }
        let [yr, yi] = &mut self.sum;
        let (yr, yi) = (&mut yr[..BINS], &mut yi[..BINS]);
        yr.fill(0.0);
        yi.fill(0.0);
        for (p, [hr, hi]) in self.taps.iter().enumerate() {
            let [xr, xi] = &self.past[(self.newest + p) % count];
            let (xr, xi, hr, hi) = (&xr[..BINS], &xi[..BINS], &hr[..BINS], &hi[..BINS]);
            for k in 0..BINS {
                yr[k] += xr[k] * hr[k] - xi[k] * hi[k];
                yi[k] += xr[k] * hi[k] + xi[k] * hr[k];
            }
        }
        for ((z, re), im) in self.bins.iter_mut().zip(&*yr).zip(&*yi) {
            *z = Complex::new(*re, *im);
        }
        self.bins[0].im = 0.0;
        self.bins[BLOCK].im = 0.0;
        self.ifft.process_with_scratch(&mut self.bins, &mut self.time, &mut self.scratch).expect("buffer sizes come from the plan");
        self.out.copy_from_slice(&self.time[BLOCK..]);
        self.input.copy_within(BLOCK.., 0);
    }
}

/// What the helper thread builds.
pub struct Wood([Long; 2]);

impl Wood {
    pub fn process(&mut self, l: &mut [f64], r: &mut [f64]) {
        self.0[0].process(l);
        self.0[1].process(r);
    }
}

/// `turn` as in [`Long::new`].
pub fn build(b: &Board, rate: f32, turn: f32) -> Wood {
    let [l, r] = responses(b, rate);
    Wood([Long::new(&l, turn), Long::new(&r, turn + 0.5)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_blocks_sound_like_small_ones() {
        let mut rng = Rng::new(3);
        let ir: Vec<f32> = (0..5300).map(|i| rng.both() * (-i as f32 / 900.0).exp()).collect();
        let (mut large, mut small) = (Long::new(&ir, 0.3), Convolver::new(&ir));
        let (mut off, mut all) = (0f64, 0f64);
        for round in 0..700 {
            let mut a: Vec<f64> = (0..1 + round % 32).map(|_| rng.both() as f64).collect();
            let mut b = a.clone();
            large.process(&mut a);
            small.process(&mut b);
            for (a, b) in a.iter().zip(&b) {
                off += (a - b).powi(2);
                all += b * b;
            }
        }
        assert!(all > 1.0 && off < 1e-11 * all, "{off} of {all}");
    }
}
