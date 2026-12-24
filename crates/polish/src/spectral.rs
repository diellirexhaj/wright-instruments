//! A filter with any response, drawn anew many times a second from what the sound contains.
//! Three ways to do it: in the spectrum with linear phase, or with a short filter of minimum
//! phase, with or without looking ahead.

use realfft::num_complex::Complex32;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use std::f32::consts::TAU;
use std::sync::Arc;
use wright_core::Shared;
use wright_dsp::realfft;

/// How the changes reach the sound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    /// Linear phase, a whole window late.
    Linear,
    /// Minimum phase, half a window late, so that it still sees peaks before they arrive.
    Ahead,
    /// Minimum phase and no delay at all.
    Live,
}

pub const WAYS: [(&str, &str); 3] =
    [("Linear", "Linear phase, looks ahead"), ("Natural", "Minimum phase, looks ahead"), ("Live", "Minimum phase, no delay")];

/// The delay has to be known before the sound starts, so this choice is a table that is read
/// once, when the host switches the plugin on.
pub const WAY_TABLE: &str = "way";

impl Way {
    pub fn read(shared: &Shared, usual: Way) -> Way {
        match shared.array(WAY_TABLE).and_then(|t| t.first().copied()) {
            Some(x) => [Way::Linear, Way::Ahead, Way::Live][(x as usize).min(2)],
            None => usual,
        }
    }
}

/// Window length for a rate, `at48` samples at 44.1 and 48 kHz.
pub fn size_for(rate: f32, at48: usize) -> usize {
    at48 * ((rate / 48_000.0).round().max(1.0) as usize).next_power_of_two()
}

pub struct Shaper {
    pub size: usize,
    pub way: Way,
    delay: usize,
    at: usize,
    since: usize,
    ring: [Vec<f32>; 4],
    sum: [Vec<f32>; 2],
    window: Vec<f32>,
    /// Turns a squared bin into the squared height of the sine that made it.
    scale: f32,
    /// Over how many bins the window spreads the power of one sine.
    pub spread: f32,
    fft: Arc<dyn RealToComplex<f32>>,
    ifft: Arc<dyn ComplexToReal<f32>>,
    time: Vec<f32>,
    scratch: Vec<Complex32>,
    bins: [Vec<Complex32>; 4],
    work: Vec<Complex32>,
    /// Power of every bin: both channels, then the second input. A sine of full level is 1.
    pub power: [Vec<f32>; 4],
    /// What `change` wants every bin to be multiplied with.
    pub gain: [Vec<f32>; 2],
    taps: usize,
    /// Two filters for each channel, the old and the new one, turned around in time.
    fir: [[Vec<f32>; 2]; 2],
    past: [Vec<f32>; 2],
    past_at: usize,
    fade: f32,
    step: f32,
    was_ms: bool,
}

/// What one sample needs to know.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    /// Samples between two looks at the spectrum; a power of two.
    pub hop: usize,
    /// Work on middle and side instead of left and right.
    pub ms: bool,
    /// Whether the second input is looked at.
    pub side: bool,
}

#[inline]
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    // Eight sums side by side, which the compiler turns into vector code.
    let mut s = [0f32; 8];
    for (x, y) in a.as_chunks::<8>().0.iter().zip(b.as_chunks::<8>().0) {
        for k in 0..8 {
            s[k] += x[k] * y[k];
        }
    }
    s.iter().sum()
}

impl Shaper {
    /// `at48` is the window at 48 kHz, a power of two.
    pub fn new(rate: f32, at48: usize, way: Way) -> Self {
        let size = size_for(rate, at48);
        let mut plan = RealFftPlanner::new();
        let (fft, ifft) = (plan.plan_fft_forward(size), plan.plan_fft_inverse(size));
        let window: Vec<f32> = (0..size)
            .map(|i| {
                let t = i as f32 / size as f32;
                match way {
                    Way::Linear => (0.5 - 0.5 * (TAU * t).cos()).sqrt(),
                    Way::Ahead => 0.5 - 0.5 * (TAU * t).cos(),
                    // Leans towards the newest samples, so that it answers sooner.
                    Way::Live => {
                        let q = if t < 0.8 { t / 1.6 } else { 0.5 + (t - 0.8) / 0.4 };
                        0.5 - 0.5 * (TAU * q).cos()
                    }
                }
            })
            .collect();
        let sum: f32 = window.iter().sum();
        let half = size / 2 + 1;
        let taps = (size / 2).min(1024).next_multiple_of(8);
        let delay = match way {
            Way::Linear => size,
            Way::Ahead => size / 2,
            Way::Live => 0,
        };
        let flat = || {
            let mut h = vec![0.0; taps];
            h[taps - 1] = 1.0;
            h
        };
        Self {
            size,
            way,
            delay,
            at: 0,
            since: 0,
            ring: std::array::from_fn(|_| vec![0.0; size]),
            sum: std::array::from_fn(|_| vec![0.0; size]),
            scale: (2.0 / sum).powi(2),
            spread: size as f32 * window.iter().map(|w| w * w).sum::<f32>() / (sum * sum),
            time: vec![0.0; size],
            scratch: vec![Complex32::default(); fft.get_scratch_len().max(ifft.get_scratch_len())],
            bins: std::array::from_fn(|_| vec![Complex32::default(); half]),
            work: vec![Complex32::default(); half],
            power: std::array::from_fn(|_| vec![0.0; half]),
            gain: std::array::from_fn(|_| vec![1.0; half]),
            taps,
            fir: std::array::from_fn(|_| [flat(), flat()]),
            past: std::array::from_fn(|_| vec![0.0; taps * 2]),
            past_at: 0,
            fade: 1.0,
            step: 0.0,
            was_ms: false,
            window,
            fft,
            ifft,
        }
    }

    pub fn latency(&self) -> usize {
        self.delay
    }

    /// How much of the power of a tone the window can put so many bins or more away from it.
    pub fn skirt(&self, far: usize) -> Vec<f32> {
        let power = |bins: f32| {
            let (mut re, mut im) = (0f64, 0f64);
            for (i, w) in self.window.iter().enumerate() {
                let (s, c) = (std::f64::consts::TAU * bins as f64 * i as f64 / self.size as f64).sin_cos();
                re += *w as f64 * c;
                im += *w as f64 * s;
            }
            (re * re + im * im) as f32
        };
        // The tone may lie anywhere between two bins.
        let at: Vec<f32> = (0..(far + 1) * 4 + 3).map(|k| power(k as f32 * 0.25)).collect();
        let mut out: Vec<f32> =
            (0..=far).map(|d| (0..=2usize).map(|s| at[(4 * d).abs_diff(s)].max(0.0) / at[s]).fold(0f32, f32::max)).collect();
        for d in (0..far).rev() {
            out[d] = out[d].max(out[d + 1]);
        }
        out
    }

    /// Takes left, right and the second input. Gives the changed pair and the untouched one, both
    /// equally late. `change` sees the power of every bin and sets the gains.
    #[inline]
    pub fn tick(&mut self, input: [f32; 4], f: Frame, change: impl FnOnce(&[Vec<f32>; 4], &mut [Vec<f32>; 2])) -> ([f32; 2], [f32; 2]) {
        let n = self.size;
        let mut dry = [input[0], input[1]];
        if self.delay == n {
            dry = [self.ring[0][self.at], self.ring[1][self.at]];
        } else if self.delay > 0 {
            let from = (self.at + n - self.delay) % n;
            dry = [self.ring[0][from], self.ring[1][from]];
        }
        for (ring, x) in self.ring.iter_mut().zip(input) {
            ring[self.at] = x;
        }
        let wet = if self.way == Way::Linear {
            std::array::from_fn(|c| std::mem::take(&mut self.sum[c][self.at]))
        } else {
            self.filter(dry, f.ms)
        };
        self.at = (self.at + 1) % n;
        self.since += 1;
        if self.since >= f.hop {
            self.since = 0;
            self.look(f);
            change(&self.power, &mut self.gain);
            if self.way == Way::Linear { self.resynth(f) } else { self.redraw(f) }
        }
        (wet, dry)
    }

    fn look(&mut self, f: Frame) {
        let n = self.size;
        for c in 0..if f.side { 4 } else { 2 } {
            let (new, old) = self.ring[c].split_at(self.at);
            for ((t, x), w) in self.time.iter_mut().zip(old.iter().chain(new)).zip(&self.window) {
                *t = x * w;
            }
            let _ = self.fft.process_with_scratch(&mut self.time, &mut self.bins[c], &mut self.scratch);
        }
        if f.ms {
            for pair in [0, 2] {
                let (a, b) = self.bins.split_at_mut(pair + 1);
                for (x, y) in a[pair].iter_mut().zip(&mut b[0]) {
                    (*x, *y) = ((*x + *y) * 0.5, (*x - *y) * 0.5);
                }
                if !f.side {
                    break;
                }
            }
        }
        for c in 0..if f.side { 4 } else { 2 } {
            for (p, b) in self.power[c].iter_mut().zip(&self.bins[c]) {
                *p = b.norm_sqr() * self.scale;
            }
        }
        debug_assert_eq!(self.power[0].len(), n / 2 + 1);
    }

    fn resynth(&mut self, f: Frame) {
        let n = self.size;
        for c in 0..2 {
            for (b, g) in self.bins[c].iter_mut().zip(&self.gain[c]) {
                *b *= *g;
            }
        }
        if f.ms {
            let (a, b) = self.bins.split_at_mut(1);
            for (x, y) in a[0].iter_mut().zip(&mut b[0]) {
                (*x, *y) = (*x + *y, *x - *y);
            }
        }
        let norm = 2.0 * f.hop as f32 / (n as f32 * n as f32);
        for c in 0..2 {
            self.bins[c][0].im = 0.0;
            self.bins[c][n / 2].im = 0.0;
            let _ = self.ifft.process_with_scratch(&mut self.bins[c], &mut self.time, &mut self.scratch);
            let (late, soon) = self.sum[c].split_at_mut(self.at);
            for ((o, t), w) in soon.iter_mut().chain(late).zip(&self.time).zip(&self.window) {
                *o += t * w * norm;
            }
        }
    }

    /// Turns the wanted gains into two short filters of minimum phase.
    fn redraw(&mut self, f: Frame) {
        let n = self.size;
        for c in 0..2 {
            for (w, g) in self.work.iter_mut().zip(&self.gain[c]) {
                *w = Complex32::new(g.max(1e-5).ln(), 0.0);
            }
            let _ = self.ifft.process_with_scratch(&mut self.work, &mut self.time, &mut self.scratch);
            // Folding the cepstrum moves everything to positive times.
            let scale = 1.0 / n as f32;
            self.time[0] *= scale;
            self.time[n / 2] *= scale;
            for t in &mut self.time[1..n / 2] {
                *t *= 2.0 * scale;
            }
            self.time[n / 2 + 1..].fill(0.0);
            let _ = self.fft.process_with_scratch(&mut self.time, &mut self.work, &mut self.scratch);
            for w in &mut self.work {
                *w = w.exp();
            }
            self.work[0].im = 0.0;
            self.work[n / 2].im = 0.0;
            let _ = self.ifft.process_with_scratch(&mut self.work, &mut self.time, &mut self.scratch);
            self.fir[c].swap(0, 1);
            let (taps, tail) = (self.taps, self.taps / 4);
            for (k, h) in self.fir[c][1].iter_mut().rev().enumerate() {
                let end = ((taps - k) as f32 / tail as f32).min(1.0);
                *h = self.time[k] * scale * end * end * (3.0 - 2.0 * end);
            }
        }
        self.fade = 0.0;
        self.step = 1.0 / f.hop as f32;
    }

    #[inline]
    fn filter(&mut self, x: [f32; 2], ms: bool) -> [f32; 2] {
        if ms != self.was_ms {
            // The filters only remember their input, so that it can be turned into the other pair.
            self.was_ms = ms;
            let (a, b) = self.past.split_at_mut(1);
            for (l, r) in a[0].iter_mut().zip(&mut b[0]) {
                (*l, *r) = if ms { ((*l + *r) * 0.5, (*l - *r) * 0.5) } else { (*l + *r, *l - *r) };
            }
        }
        let x = if ms { [(x[0] + x[1]) * 0.5, (x[0] - x[1]) * 0.5] } else { x };
        let t = self.taps;
        for c in 0..2 {
            self.past[c][self.past_at] = x[c];
            self.past[c][self.past_at + t] = x[c];
        }
        self.past_at = (self.past_at + 1) % t;
        let from = self.past_at;
        self.fade = (self.fade + self.step).min(1.0);
        let y: [f32; 2] = std::array::from_fn(|c| {
            let past = &self.past[c][from..from + t];
            let new = dot(&self.fir[c][1], past);
            if self.fade < 1.0 { new * self.fade + dot(&self.fir[c][0], past) * (1.0 - self.fade) } else { new }
        });
        if ms { [y[0] + y[1], y[0] - y[1]] } else { y }
    }
}

/// Neighbours of every bin within a distance that grows with the frequency: for means and
/// maxima over parts of an octave.
#[derive(Clone, Debug, Default)]
pub struct Reach {
    low: Vec<u32>,
    high: Vec<u32>,
}

impl Reach {
    /// With room for all bins, so that [`Self::set`] never asks for memory.
    pub fn room(bins: usize) -> Self {
        Self { low: vec![0; bins], high: vec![0; bins] }
    }

    /// `octaves` tells for each bin how far to look to both sides. It is at least one bin.
    pub fn set(&mut self, bins: usize, mut octaves: impl FnMut(usize) -> f32) {
        self.low.resize(bins, 0);
        self.high.resize(bins, 0);
        let (mut a, mut b) = (0u32, 0u32);
        for k in 0..bins {
            let w = octaves(k).exp2();
            let x = k as f32;
            // Never backwards, or the running maximum would lose its way.
            a = a.max((x / w).min(x - 1.0).round().max(0.0) as u32);
            b = b.max(((x * w).max(x + 1.0).round() as u32).min(bins as u32 - 1));
            self.low[k] = a.min(k as u32);
            self.high[k] = b;
        }
    }

    /// Mean of the neighbours. `sums` is room to work in, one longer than `x`.
    pub fn mean(&self, x: &[f32], sums: &mut [f64], out: &mut [f32]) {
        let mut s = 0f64;
        sums[0] = 0.0;
        for (to, v) in sums[1..].iter_mut().zip(x) {
            s += *v as f64;
            *to = s;
        }
        for (k, o) in out.iter_mut().enumerate() {
            let (a, b) = (self.low[k] as usize, self.high[k] as usize + 1);
            *o = ((sums[b] - sums[a]) / (b - a) as f64) as f32;
        }
    }

    /// Largest of the neighbours. `line` is room to work in, as long as `x`.
    pub fn max(&self, x: &[f32], line: &mut [u32], out: &mut [f32]) {
        let (mut head, mut tail, mut next) = (0, 0, 0usize);
        for (k, o) in out.iter_mut().enumerate() {
            while next <= self.high[k] as usize {
                while tail > head && x[line[tail - 1] as usize] <= x[next] {
                    tail -= 1;
                }
                line[tail] = next as u32;
                tail += 1;
                next += 1;
            }
            while line[head] < self.low[k] {
                head += 1;
            }
            *o = x[line[head] as usize];
        }
    }
}

/// Places on the screen, evenly spread over the octaves from 20 Hz to 20 kHz.
pub fn place_hz(k: usize, all: usize) -> f32 {
    20.0 * 1000f32.powf(k as f32 / (all - 1) as f32)
}

/// Which bins belong to each place on the screen.
pub struct Places {
    /// First and last bin, and for the low end, where one bin covers many places, the way from
    /// the first to the next one.
    at: Vec<(usize, usize, f32)>,
}

impl Places {
    pub fn new(count: usize, size: usize, rate: f32) -> Self {
        let (last, per_hz) = (size / 2, size as f32 / rate);
        let at = (0..count).map(|k| {
            let f = place_hz(k, count) * per_hz;
            let (a, b) = (f / 1.02, f * 1.02);
            if b - a < 1.0 {
                let i = (f as usize).min(last - 1);
                (i, i, (f - i as f32).min(1.0))
            } else {
                ((a as usize).min(last), (b as usize).min(last), 0.0)
            }
        });
        Self { at: at.collect() }
    }
}

/// Writes a curve over all bins to the window. Between two places the largest value counts, and
/// no place falls by more than `fall`.
pub fn show(shared: &Shared, offset: usize, places: &Places, x: &[f32], fall: f32) {
    for (probe, (a, b, t)) in shared.probe[offset..].iter().zip(&places.at) {
        let now =
            if a == b { x[*a] + (x[(*a + 1).min(x.len() - 1)] - x[*a]) * t } else { x[*a..=*b].iter().fold(f32::MIN, |m, v| m.max(*v)) };
        probe.set(now.max(probe.get() - fall));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::Rng;

    fn run(way: Way, hop: usize, ms: bool, gain: impl Fn(f32) -> f32) -> (Vec<f32>, usize) {
        let mut s = Shaper::new(48_000.0, 2048, way);
        let per_bin = 48_000.0 / 2048.0;
        let mut set = false;
        let out = (0..40_000)
            .map(|i| {
                let x = if i == 20_000 { 1.0 } else { 0.0 };
                let (wet, dry) = s.tick([x, x, 0.0, 0.0], Frame { hop, ms, side: false }, |_, g| {
                    if !set {
                        for c in g.iter_mut() {
                            c.iter_mut().enumerate().for_each(|(k, g)| *g = gain(k as f32 * per_bin));
                        }
                        set = true;
                    }
                });
                assert!(i == 20_000 + s.latency() || dry[0] == 0.0, "{way:?}: the dry sound comes at {i}");
                wet[0]
            })
            .collect();
        (out, s.latency())
    }

    #[test]
    fn with_open_gains_only_the_delay_is_left() {
        for way in [Way::Linear, Way::Ahead, Way::Live] {
            for (hop, ms) in [(512, false), (256, true), (128, false)] {
                let mut s = Shaper::new(48_000.0, 2048, way);
                let mut rng = Rng::new(3);
                for i in 0..12_000 {
                    let x = [rng.both(), rng.both(), 0.0, 0.0];
                    let (wet, dry) = s.tick(x, Frame { hop, ms, side: false }, |_, _| {});
                    if i > 6000 {
                        assert!((wet[0] - dry[0]).abs() < 2e-5 && (wet[1] - dry[1]).abs() < 2e-5, "{way:?} {hop} {i}: {wet:?} {dry:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_filter_has_the_response_that_was_asked_for() {
        let want = |f: f32| 10f32.powf(-(24.0 / (1.0 + ((f / 3000.0).log2() * 9.0).powi(2))) / 20.0);
        for way in [Way::Linear, Way::Ahead, Way::Live] {
            let (out, late) = run(way, 256, false, want);
            let ir = &out[20_000 + late - if way == Way::Linear { 1024 } else { 0 }..][..2048];
            for f in [200.0, 1000.0, 2500.0, 3000.0, 3400.0, 6000.0, 15_000.0] {
                let got = 20.0 * wright_dsp::spectrum::response_at(ir, f as f64, 48_000.0).log10() as f32;
                let w = 20.0 * want(f).log10();
                assert!((got - w).abs() < 0.7, "{way:?} {f}: {got} instead of {w}");
            }
        }
    }

    #[test]
    fn means_and_maxima_are_those_of_the_neighbours() {
        let mut rng = Rng::new(5);
        let x: Vec<f32> = (0..500).map(|_| rng.both()).collect();
        let mut r = Reach::default();
        r.set(500, |k| 0.05 + 0.3 * k as f32 / 500.0);
        let (mut sums, mut line, mut mean, mut max) = (vec![0.0; 501], vec![0; 500], vec![0.0; 500], vec![0.0; 500]);
        r.mean(&x, &mut sums, &mut mean);
        r.max(&x, &mut line, &mut max);
        for k in 0..500 {
            let part = &x[r.low[k] as usize..=r.high[k] as usize];
            assert!(part.len() > 1);
            assert!((mean[k] - part.iter().sum::<f32>() / part.len() as f32).abs() < 1e-4);
            assert_eq!(max[k], part.iter().fold(-9.0f32, |m, v| m.max(*v)));
        }
    }
}
