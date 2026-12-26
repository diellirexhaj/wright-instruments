//! Convolution with responses of many seconds. The first moments run in small pieces and without
//! delay, the rest in large ones whose work is spread evenly over time.

use std::hash::Hasher;
use std::sync::Arc;
use wright_dsp::realfft::num_complex::Complex32;
use wright_dsp::realfft::{ComplexToReal, RealToComplex};
use wright_dsp::store::{Pool, back, forth};

const HEAD: usize = 128;
/// Size of the pieces. Pieces of a stage begin at twice their size (at once for the first), so
/// that there is a whole piece of time to calculate them.
const STAGES: [usize; 3] = [128, 1024, 8192];
/// What a stage leaves out at its end, as a share of its energy: 90 dB below.
const TAIL: f32 = 1e-9;

/// The pieces of one size of a response, without those at the end that nobody can hear. Whole
/// numbers take half the memory, and with a scale for every piece what they leave out lies 90 dB
/// below it.
struct Spectra {
    b: usize,
    parts: usize,
    taps: Vec<[i16; 2]>,
    scale: Vec<f32>,
}

impl Spectra {
    fn new(b: usize, ir: &[f32]) -> Self {
        let limit = ir.iter().map(|x| x * x).sum::<f32>() * TAIL;
        let mut rest = 0.0;
        let last = ir.chunks(b).rposition(|part| {
            rest += part.iter().map(|x| x * x).sum::<f32>();
            rest > limit
        });
        let (fft, parts) = (forth(2 * b), last.map_or(0, |last| last + 1));
        let mut spectrum = fft.make_output_vec();
        let mut scratch = fft.make_scratch_vec();
        let mut time = vec![0f32; 2 * b];
        let norm = 1.0 / (2 * b) as f32;
        let (mut taps, mut scale) = (Vec::with_capacity(parts * (b + 1)), Vec::with_capacity(parts));
        for part in ir.chunks(b).take(parts) {
            time.fill(0.0);
            for (t, x) in time.iter_mut().zip(part) {
                *t = x * norm;
            }
            let _ = fft.process_with_scratch(&mut time, &mut spectrum, &mut scratch);
            let g = spectrum.iter().fold(1e-30f32, |m, c| m.max(c.re.abs()).max(c.im.abs())) / i16::MAX as f32;
            taps.extend(spectrum.iter().map(|c| [c.re / g, c.im / g].map(|x| x.round() as i16)));
            scale.push(g);
        }
        Self { b, parts, taps, scale }
    }
}

/// A response, ready to be used. All plugins in the same room read the same one.
struct Response {
    head: [f32; HEAD],
    stages: Vec<Spectra>,
}

impl Response {
    fn new(ir: &[f32]) -> Self {
        let mut head = [0f32; HEAD];
        for (i, x) in ir.iter().take(HEAD).enumerate() {
            head[HEAD - 1 - i] = *x;
        }
        let mut stages = Vec::new();
        for (k, b) in STAGES.into_iter().enumerate() {
            let from = if k == 0 { b } else { 2 * b };
            let to = STAGES.get(k + 1).map_or(ir.len(), |n| 2 * n);
            if ir.len() > from {
                stages.push(Spectra::new(b, &ir[from..to.min(ir.len())]));
            }
        }
        Self { head, stages }
    }

    fn get(ir: &[f32]) -> Arc<Self> {
        static ALL: Pool<(usize, u64), Response> = Pool::new();
        let mut hash = std::hash::DefaultHasher::new();
        ir.iter().for_each(|x| hash.write_u32(x.to_bits()));
        ALL.get((ir.len(), hash.finish()), || Self::new(ir))
    }
}

struct Stage {
    b: usize,
    fft: Arc<dyn RealToComplex<f32>>,
    ifft: Arc<dyn ComplexToReal<f32>>,
    parts: usize,
    /// The spectra of the last pieces of input.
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
    fn new(s: &Spectra) -> Self {
        let b = s.b;
        let (fft, ifft) = (forth(2 * b), back(2 * b));
        Self {
            b,
            parts: s.parts,
            past: vec![Complex32::default(); s.taps.len()],
            newest: 0,
            input: vec![0.0; 2 * b],
            fill: 0,
            time: vec![0.0; 2 * b],
            sum: vec![Complex32::default(); b + 1],
            scratch: vec![Complex32::default(); fft.get_scratch_len().max(ifft.get_scratch_len())],
            out: vec![0.0; b],
            next: vec![0.0; b],
            done: 0,
            fft,
            ifft,
        }
    }

    fn forward(&mut self) {
        for (t, x) in self.time.iter_mut().zip(&self.input) {
            *t = if x.abs() < 1e-20 { 0.0 } else { *x };
        }
        if self.parts > 0 {
            self.newest = (self.newest + self.parts - 1) % self.parts;
            let bins = self.b + 1;
            let _ = self.fft.process_with_scratch(&mut self.time, &mut self.past[self.newest * bins..][..bins], &mut self.scratch);
        }
        self.input.copy_within(self.b.., 0);
        self.sum.fill(Complex32::default());
        self.done = 0;
    }

    fn add_until(&mut self, goal: usize, all: &Spectra) {
        let bins = self.b + 1;
        while self.done < goal.min(self.parts) {
            let x = &self.past[(self.newest + self.done) % self.parts * bins..][..bins];
            let h = &all.taps[self.done * bins..][..bins];
            let g = all.scale[self.done];
            for ((s, x), h) in self.sum.iter_mut().zip(x).zip(h) {
                let (re, im) = (h[0] as f32 * g, h[1] as f32 * g);
                s.re += x.re * re - x.im * im;
                s.im += x.re * im + x.im * re;
            }
            self.done += 1;
        }
    }

    fn back(&mut self, all: &Spectra) {
        self.add_until(self.parts, all);
        self.sum[0].im = 0.0;
        self.sum[self.b].im = 0.0;
        let _ = self.ifft.process_with_scratch(&mut self.sum, &mut self.time, &mut self.scratch);
        self.next.copy_from_slice(&self.time[self.b..]);
    }
}

pub struct Long {
    response: Arc<Response>,
    input: [f32; 2 * HEAD],
    fill: usize,
    stages: Vec<Stage>,
}

impl Long {
    /// Not for the sound thread.
    pub fn new(ir: &[f32]) -> Self {
        let response = Response::get(ir);
        Self { input: [0.0; 2 * HEAD], fill: 0, stages: response.stages.iter().map(Stage::new).collect(), response }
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
                for (a, b) in window.as_chunks::<8>().0.iter().zip(self.response.head.as_chunks::<8>().0) {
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
                for (k, (s, all)) in self.stages.iter_mut().zip(&self.response.stages).enumerate() {
                    let steps = s.b / HEAD;
                    if k == 0 {
                        s.fill = 0;
                        s.forward();
                        s.back(all);
                        std::mem::swap(&mut s.out, &mut s.next);
                    } else if s.fill == s.b {
                        // `next` was finished in the last step of the piece before.
                        s.fill = 0;
                        std::mem::swap(&mut s.out, &mut s.next);
                        s.forward();
                    } else {
                        let step = s.fill / HEAD;
                        if step + 1 < steps {
                            s.add_until((s.parts * step).div_ceil(steps - 2), all);
                        } else {
                            s.back(all);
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
    fn what_nobody_can_hear_is_left_out() {
        // After a second it is 100 dB down; the rest of the three is empty for all ears.
        let mut rng = Rng::new(5);
        let ir: Vec<f32> = (0..160_000).map(|k| 0.1 * rng.both() * (-12.0 * k as f32 / 48_000.0).exp()).collect();
        let mut long = Long::new(&ir);
        assert!(Arc::ptr_eq(&long.response, &Long::new(&ir).response));
        let kept = long.response.stages.iter().map(|s| s.taps.len()).sum::<usize>();
        assert!(kept < ir.len() * 6 / 10, "{kept} of {}", ir.len());
        let x: Vec<f32> = (0..192_000).map(|k| if k < 96_000 { (k as f32 * 0.7).sin() + 0.3 * rng.both() } else { 0.0 }).collect();
        let mut y = x.clone();
        y.chunks_mut(32).for_each(|c| long.process(c));
        let (mut wrong, mut sum) = (0f64, 0f64);
        for i in (0..x.len()).step_by(701) {
            let from = (i + 1).saturating_sub(ir.len());
            let wanted: f64 = (from..=i).map(|k| x[k] as f64 * ir[i - k] as f64).sum();
            wrong += (y[i] as f64 - wanted).powi(2);
            sum += wanted.powi(2);
        }
        let level = 10.0 * (wrong / sum).log10();
        assert!(level < -83.0, "{level:.1} dB");
    }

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
