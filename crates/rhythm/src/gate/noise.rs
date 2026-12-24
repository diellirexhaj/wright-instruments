//! Takes steady noise away. The spectrum is watched in short pieces, and what looks like noise is
//! turned down by a filter that is made anew many times a second. The filter works on the sound
//! itself, so nothing is delayed for it.

use std::f64::consts::PI;
use std::sync::Arc;
use wright_dsp::realfft::num_complex::Complex32;
use wright_dsp::realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

/// Bins of a noise that was learned.
pub const BINS: usize = 512;
/// Such a table starts with the distance of the bins in Hz.
pub const TABLE: usize = BINS + 1;
/// Points of the pictures, from 20 Hz to 20 kHz.
pub const POINTS: usize = 128;

#[derive(Clone, Copy, Debug, Default)]
pub struct Settings {
    /// Most that is taken away, in dB.
    pub amount: f32,
    /// How much louder than measured the noise is taken to be, in dB.
    pub over: f32,
    /// 0 is quick and exact, 1 slow and soft.
    pub soft: f32,
    /// Finds the noise by itself instead of using the learned one.
    pub follow: bool,
    pub learn: bool,
}

/// Sub-windows of the search for the lowest level.
const PARTS: usize = 8;

pub struct Quiet {
    size: usize,
    hop: usize,
    taps: usize,
    pub spacing: f32,
    window: Vec<f32>,
    past: [Vec<f32>; 2],
    at: usize,
    due: usize,
    forward: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
    piece: Vec<f32>,
    bins: Vec<Complex32>,
    work: Vec<Complex32>,
    pub power: Vec<f32>,
    /// Learned noise as power, and the sum while learning.
    pub known: Vec<f32>,
    pub has: bool,
    sum: Vec<f64>,
    pub frames: u32,
    /// For finding the noise without learning.
    calm: Vec<f32>,
    lowest: Vec<[f32; PARTS]>,
    part: usize,
    part_time: usize,
    seen: usize,
    /// The lowest levels without the ones that stick out.
    ground: Vec<f32>,
    pub noise: Vec<f32>,
    before: Vec<f32>,
    pub gain: Vec<f32>,
    smooth: Vec<f32>,
    /// The filter that is used, the one before, and how far the way between them is.
    filters: [Vec<f32>; 2],
    now: usize,
    fade: f32,
    lines: [Vec<f32>; 2],
    line_at: usize,
}

impl Quiet {
    pub fn new(rate: f32) -> Self {
        let size = if rate < 70_000.0 {
            1024
        } else if rate < 140_000.0 {
            2048
        } else {
            4096
        };
        let taps = 384.min(size * 3 / 8);
        let mut planner = RealFftPlanner::<f32>::new();
        let (forward, back) = (planner.plan_fft_forward(size), planner.plan_fft_inverse(size));
        let n = size / 2 + 1;
        let work = forward.get_scratch_len().max(back.get_scratch_len());
        let mut only = vec![0.0; taps];
        only[0] = 1.0;
        Self {
            size,
            hop: size / 4,
            taps,
            spacing: rate / size as f32,
            window: (0..size).map(|k| (0.5 - 0.5 * (2.0 * PI * (k as f64 + 0.5) / size as f64).cos()) as f32).collect(),
            past: [vec![0.0; size], vec![0.0; size]],
            at: 0,
            due: 0,
            piece: forward.make_input_vec(),
            bins: forward.make_output_vec(),
            forward,
            back,
            work: vec![Complex32::default(); work],
            power: vec![0.0; n],
            known: vec![0.0; n],
            has: false,
            sum: vec![0.0; n],
            frames: 0,
            calm: vec![0.0; n],
            lowest: vec![[f32::MAX; PARTS]; n],
            part: 0,
            part_time: 0,
            seen: 0,
            ground: vec![0.0; n],
            noise: vec![0.0; n],
            before: vec![0.0; n],
            gain: vec![1.0; n],
            smooth: vec![1.0; n],
            filters: [only.clone(), only],
            now: 0,
            fade: 1.0,
            lines: [vec![0.0; 2 * taps], vec![0.0; 2 * taps]],
            line_at: 0,
        }
    }

    pub fn clear(&mut self) {
        for x in self.past.iter_mut().chain(&mut self.lines) {
            x.fill(0.0);
        }
    }

    /// Takes over a learned noise.
    pub fn read(&mut self, table: &[f32]) {
        self.has = table[0] > 0.0;
        for (k, x) in self.known.iter_mut().enumerate() {
            let place = k as f32 * self.spacing / table[0].max(1.0);
            let i = (place as usize).min(BINS - 2);
            let t = (place - i as f32).clamp(0.0, 1.0);
            let level = table[1 + i] + (table[2 + i] - table[1 + i]) * t;
            *x = if self.has { 10f32.powf(level / 10.0) } else { 0.0 };
        }
    }

    /// Level of a bin of what is being learned, in dB.
    pub fn learned(&self, k: usize) -> f32 {
        let x = self.sum.get(k).map_or(0.0, |x| x / self.frames.max(1) as f64);
        (10.0 * (x + 1e-16).log10()) as f32
    }

    /// `x` is the sound as it comes in, `y` the same later: the filter for `y` is made from what
    /// lies around it. Returns whether the spectrum is new.
    #[inline]
    pub fn tick(&mut self, x: [f32; 2], y: &mut [f32; 2], s: &Settings) -> bool {
        for (past, x) in self.past.iter_mut().zip(x) {
            past[self.at] = x;
        }
        self.at = (self.at + 1) % self.size;
        self.due += 1;
        let new = self.due >= self.hop;
        if new {
            self.due = 0;
            self.look(s);
        }
        let n = self.taps;
        self.line_at = if self.line_at == 0 { n - 1 } else { self.line_at - 1 };
        let at = self.line_at;
        let step = 1.0 / self.hop as f32;
        for (line, y) in self.lines.iter_mut().zip(y) {
            // Written twice, so that the newest `taps` samples always lie in one piece.
            line[at] = *y;
            line[at + n] = *y;
            let part = &line[at..at + n];
            let new = dot(&self.filters[self.now], part);
            *y = if self.fade < 1.0 { new + (dot(&self.filters[1 - self.now], part) - new) * (1.0 - self.fade) } else { new };
        }
        self.fade = (self.fade + step).min(1.0);
        new
    }

    fn look(&mut self, s: &Settings) {
        let n = self.size;
        self.power.fill(0.0);
        // A tone of level 1 gives 1 in its bin.
        let norm = 0.5 * (4.0 / n as f32) * (4.0 / n as f32);
        for past in &self.past {
            for (k, (p, w)) in self.piece.iter_mut().zip(&self.window).enumerate() {
                *p = past[(self.at + k) % n] * w;
            }
            let _ = self.forward.process_with_scratch(&mut self.piece, &mut self.bins, &mut self.work);
            for (p, z) in self.power.iter_mut().zip(&self.bins) {
                *p += z.norm_sqr() * norm;
            }
        }
        if s.learn {
            if self.frames == 0 {
                self.sum.fill(0.0);
            }
            self.frames += 1;
            for (sum, p) in self.sum.iter_mut().zip(&self.power) {
                *sum += *p as f64;
            }
        }
        self.search();
        let over = 10f32.powf(s.over / 10.0);
        for (k, x) in self.noise.iter_mut().enumerate() {
            // The lowest level of a noise lies below its middle by about this much.
            *x = over * if s.follow { 2.3 * self.ground[k] } else { self.known[k] };
        }
        let floor = 10f32.powf(-s.amount / 20.0);
        let keep = 0.9 + 0.085 * s.soft;
        for k in 0..self.power.len() {
            let much = if self.noise[k] > 1e-15 { (self.power[k] / self.noise[k]).min(1e6) } else { 1e6 };
            // How far the sound stands out, mostly judged by what was left of it a moment ago.
            let out = keep * self.before[k] + (1.0 - keep) * (much - 1.0).max(0.0);
            let g = out / (1.0 + out);
            self.before[k] = g * g * much;
            self.gain[k] = floor + (1.0 - floor) * g;
        }
        // Single bins that sing on their own are held back by their neighbours.
        let side = 0.12 + 0.2 * s.soft;
        let last = self.gain.len() - 1;
        for k in 0..=last {
            self.smooth[k] = (1.0 - 2.0 * side) * self.gain[k] + side * (self.gain[k.saturating_sub(1)] + self.gain[(k + 1).min(last)]);
        }
        self.make();
    }

    /// Follows the lowest level of the last seconds in each bin.
    fn search(&mut self) {
        self.seen += 1;
        let keep = if self.seen < 8 { 0.5 } else { 0.86 };
        self.part_time += 1;
        // Eight parts of about 0.3 s: longer than most notes and shorter than most sentences.
        let rate = self.spacing * self.size as f32;
        let next = self.part_time * self.hop >= (rate * 0.3) as usize;
        if next {
            self.part_time = 0;
            self.part = (self.part + 1) % PARTS;
        }
        for ((c, p), l) in self.calm.iter_mut().zip(&self.power).zip(&mut self.lowest) {
            *c = keep * *c + (1.0 - keep) * p;
            if next {
                l[self.part] = *c;
            } else if self.seen > 8 {
                l[self.part] = l[self.part].min(*c);
            }
        }
        // A second has to pass before anything can be called steady.
        if (self.seen * self.hop) as f32 <= rate {
            return;
        }
        const REACH: usize = 10;
        let last = self.ground.len() - 1;
        let low = |k: usize| self.lowest[k].iter().fold(f32::MAX, |a, x| a.min(*x));
        // A quarter of the places each time is often enough.
        for k in (self.seen % 4..=last).step_by(4) {
            // Noise is even. A bin far above its neighbours is a note that is held.
            let from = k.saturating_sub(REACH).min(last - 2 * REACH);
            let mut near = [0f32; 2 * REACH + 1];
            for (i, x) in near.iter_mut().enumerate() {
                *x = low(from + i);
            }
            near.sort_unstable_by(f32::total_cmp);
            self.ground[k] = low(k).min(4.0 * near[REACH / 2 + 1]);
        }
    }

    /// Makes the filter for these gains, with as little delay as a filter can have.
    fn make(&mut self) {
        let n = self.size;
        let scale = 1.0 / n as f32;
        for (z, g) in self.bins.iter_mut().zip(&self.smooth) {
            *z = Complex32::new(g.max(1e-5).ln(), 0.0);
        }
        let _ = self.back.process_with_scratch(&mut self.bins, &mut self.piece, &mut self.work);
        for (k, x) in self.piece.iter_mut().enumerate() {
            *x *= scale
                * if k == 0 || k == n / 2 {
                    1.0
                } else if k < n / 2 {
                    2.0
                } else {
                    0.0
                };
        }
        let _ = self.forward.process_with_scratch(&mut self.piece, &mut self.bins, &mut self.work);
        for z in &mut self.bins {
            *z = Complex32::from_polar(z.re.exp(), z.im);
        }
        self.bins[0].im = 0.0;
        self.bins[n / 2].im = 0.0;
        let _ = self.back.process_with_scratch(&mut self.bins, &mut self.piece, &mut self.work);
        self.now = 1 - self.now;
        self.fade = 0.0;
        let tail = self.taps / 4;
        for (k, h) in self.filters[self.now].iter_mut().enumerate() {
            let left = self.taps - k;
            let end = if left < tail { left as f32 / tail as f32 } else { 1.0 };
            *h = self.piece[k] * scale * end;
        }
    }

    /// Value of a spectrum at a place of the picture, in dB.
    pub fn point(&self, of: &[f32], k: usize) -> f32 {
        let f = |k: f32| 20.0 * 1000.0f32.powf(k / (POINTS as f32 - 1.0)) / self.spacing;
        let (a, b) = (f(k as f32 - 0.5), f(k as f32 + 0.5));
        let last = of.len() - 1;
        let x = if b - a < 1.0 {
            let m = f(k as f32).min(last as f32 - 1.0);
            let i = m as usize;
            of[i] + (of[i + 1] - of[i]) * (m - i as f32)
        } else {
            let (a, b) = ((a as usize).min(last), (b as usize).min(last));
            of[a..=b].iter().sum::<f32>() / (b - a + 1) as f32
        };
        10.0 * (x + 1e-16).log10()
    }
}

#[inline]
fn dot(h: &[f32], x: &[f32]) -> f32 {
    // Eight sums at once, which the processor can do in one go.
    let mut s = [0f32; 8];
    for (h, x) in h.chunks_exact(8).zip(x.chunks_exact(8)) {
        for k in 0..8 {
            s[k] += h[k] * x[k];
        }
    }
    s.iter().sum()
}

/// Narrow holes at the frequency of the mains and above it.
#[derive(Clone, Debug, Default)]
pub struct Hum {
    /// Two numbers for each hole, and what each side remembers.
    holes: [(f64, f64); 16],
    s: [[[f64; 2]; 16]; 2],
    n: usize,
    base: f32,
}

impl Hum {
    pub fn set(&mut self, base: f32, n: usize, rate: f32) {
        if base != self.base {
            self.s = Default::default();
        }
        self.base = base;
        self.n = if base > 0.0 { n.min(16) } else { 0 };
        for (k, h) in self.holes.iter_mut().enumerate().take(self.n) {
            let f = base as f64 * (k + 1) as f64;
            // All holes are 3 Hz wide.
            let g = (PI * f / rate as f64).tan();
            *h = (g, 3.0 / f);
        }
    }

    #[inline]
    pub fn tick(&mut self, x: &mut [f32; 2]) {
        for (x, s) in x.iter_mut().zip(&mut self.s) {
            let mut y = *x as f64;
            for ((g, k), s) in self.holes[..self.n].iter().zip(s.iter_mut()) {
                let a = 1.0 / (1.0 + g * (g + k));
                let band = a * (s[0] + g * (y - s[1]));
                let low = s[1] + g * band;
                s[0] = 2.0 * band - s[0];
                s[1] = 2.0 * low - s[1];
                y -= k * band;
            }
            *x = y as f32;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::Rng;

    const RATE: f32 = 48_000.0;

    fn level(x: &[f32]) -> f32 {
        10.0 * (x.iter().map(|x| x * x).sum::<f32>() / x.len() as f32).log10()
    }

    /// Noise alone for two seconds, then noise with a tone.
    fn run(q: &mut Quiet, s: Settings, seconds: f32, tone: f32) -> (Vec<f32>, Vec<f32>) {
        let mut r = Rng::new(3);
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for i in 0..(seconds * RATE) as usize {
            let x = 0.01 * r.both() + tone * (std::f32::consts::TAU * 1000.0 * i as f32 / RATE).sin();
            let mut y = [x; 2];
            q.tick([x; 2], &mut y, &s);
            a.push(x);
            b.push(y[0]);
        }
        (a, b)
    }

    fn learned(q: &mut Quiet) {
        run(q, Settings { learn: true, ..Settings::default() }, 2.0, 0.0);
        let mut table = vec![q.spacing];
        table.extend((0..BINS).map(|k| q.learned(k)));
        q.read(&table);
    }

    #[test]
    fn learned_noise_goes_and_a_tone_stays() {
        let mut q = Quiet::new(RATE);
        learned(&mut q);
        let s = Settings { amount: 20.0, over: 0.0, soft: 0.5, ..Settings::default() };
        let (a, b) = run(&mut q, s, 2.0, 0.0);
        let less = level(&a[48_000..]) - level(&b[48_000..]);
        assert!((16.0..21.0).contains(&less), "{less} dB instead of 20");
        let (a, b) = run(&mut q, s, 2.0, 0.1);
        let less = level(&a[48_000..]) - level(&b[48_000..]);
        assert!(less.abs() < 0.6, "the tone lost {less} dB");
    }

    #[test]
    fn noise_is_found_without_learning() {
        let mut q = Quiet::new(RATE);
        let s = Settings { amount: 24.0, soft: 0.5, follow: true, ..Settings::default() };
        let (a, b) = run(&mut q, s, 6.0, 0.0);
        let less = level(&a[200_000..]) - level(&b[200_000..]);
        assert!(less > 15.0, "{less}");
    }

    #[test]
    fn without_a_profile_nothing_changes() {
        let mut q = Quiet::new(RATE);
        let (a, b) = run(&mut q, Settings { amount: 30.0, ..Settings::default() }, 0.5, 0.2);
        assert!(a.iter().zip(&b).all(|(a, b)| (a - b).abs() < 1e-5));
    }

    #[test]
    fn hum_goes_and_its_neighbours_stay() {
        let pass = |f: f32| {
            let mut h = Hum::default();
            h.set(50.0, 8, RATE);
            let mut top = 0f32;
            for i in 0..192_000 {
                let mut x = [(std::f64::consts::TAU * f as f64 * i as f64 / RATE as f64).sin() as f32; 2];
                h.tick(&mut x);
                if i > 150_000 {
                    top = top.max(x[0].abs());
                }
            }
            top
        };
        for k in 1..=8 {
            assert!(pass(50.0 * k as f32) < 0.01, "{k}: {}", pass(50.0 * k as f32));
        }
        assert!(pass(75.0) > 0.98 && pass(1000.0) > 0.99);
    }
}
