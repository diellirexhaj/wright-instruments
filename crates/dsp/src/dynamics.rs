//! Loudness: compressors, limiters, gates, band splitting and meters.

use crate::filters::{Biquad, Coeffs};
use crate::{db, glide, to_db};

/// How much a compressor turns down, in dB, for a level in dB. The knee is smooth.
#[inline]
pub fn squeeze(level: f32, threshold: f32, ratio: f32, knee: f32) -> f32 {
    let over = level - threshold;
    let slope = 1.0 / ratio.max(1.0) - 1.0;
    if 2.0 * over < -knee {
        0.0
    } else if 2.0 * over.abs() <= knee && knee > 0.0 {
        slope * (over + knee * 0.5).powi(2) / (2.0 * knee)
    } else {
        slope * over
    }
}

/// Smooths a gain in dB: fast down, slow up, with a second slower release for programme material.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ballistics {
    fast: f32,
    slow: f32,
}

impl Ballistics {
    /// `gain` is zero or negative. `auto` from 0 to 1 blends in the slow release.
    #[inline]
    pub fn tick(&mut self, gain: f32, attack: f32, release: f32, auto: f32) -> f32 {
        self.fast += (gain - self.fast) * if gain < self.fast { attack } else { release };
        self.slow += (self.fast - self.slow) * if self.fast < self.slow { attack * 0.08 } else { release * 0.12 };
        self.fast.min(self.fast + (self.slow - self.fast) * auto)
    }
}

/// Looks ahead, so that it can turn down before a peak arrives.
pub struct Limiter {
    delay: [Vec<f32>; 2],
    /// Positions and values of the coming peaks, the largest first.
    peaks: std::collections::VecDeque<(u64, f32)>,
    at: usize,
    time: u64,
    box_sum: f64,
    boxes: Vec<f32>,
    held: f32,
    last: [[f32; 4]; 2],
}

impl Limiter {
    pub fn new(rate: f32, ahead_ms: f32) -> Self {
        let n = ((ahead_ms * rate / 1000.0) as usize).max(4);
        Self {
            delay: [vec![0.0; n], vec![0.0; n]],
            peaks: std::collections::VecDeque::with_capacity(n + 4),
            at: 0,
            time: 0,
            box_sum: n as f64,
            boxes: vec![1.0; n],
            held: 1.0,
            last: [[0.0; 4]; 2],
        }
    }

    pub fn latency(&self) -> usize {
        self.boxes.len()
    }

    /// The peak between this sample and the one before it, estimated with four points.
    #[inline]
    fn true_peak(last: &mut [f32; 4], x: f32) -> f32 {
        last.rotate_left(1);
        last[3] = x;
        let [a, b, c, d] = *last;
        let mid = 0.5625 * (b + c) - 0.0625 * (a + d);
        x.abs().max(mid.abs())
    }

    /// Returns the limited pair and the gain that was needed.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32, ceiling: f32, release: f32) -> (f32, f32, f32) {
        let n = self.boxes.len();
        let peak = Self::true_peak(&mut self.last[0], l).max(Self::true_peak(&mut self.last[1], r));
        self.time += 1;
        while self.peaks.back().is_some_and(|p| p.1 <= peak) {
            self.peaks.pop_back();
        }
        self.peaks.push_back((self.time, peak));
        while self.peaks.front().is_some_and(|p| p.0 + n as u64 <= self.time) {
            self.peaks.pop_front();
        }
        let top = self.peaks.front().map_or(0.0, |p| p.1);
        let wanted = if top > ceiling { ceiling / top } else { 1.0 };
        self.held = if wanted < self.held { wanted } else { self.held + (wanted - self.held) * release };
        self.box_sum += (self.held - self.boxes[self.at]) as f64;
        self.boxes[self.at] = self.held;
        let gain = (self.box_sum / n as f64) as f32;
        let (ol, or) = (self.delay[0][self.at], self.delay[1][self.at]);
        self.delay[0][self.at] = l;
        self.delay[1][self.at] = r;
        self.at += 1;
        if self.at == n {
            self.at = 0;
            self.box_sum = self.boxes.iter().map(|x| *x as f64).sum();
        }
        ((ol * gain).clamp(-ceiling, ceiling), (or * gain).clamp(-ceiling, ceiling), gain)
    }
}

/// Splits a signal in two at a frequency, so that the sum is flat (Linkwitz-Riley, 24 dB).
#[derive(Clone, Debug)]
pub struct Split {
    low: [Biquad; 2],
    high: [Biquad; 2],
    freq: f32,
}

impl Split {
    pub fn new(freq: f32, rate: f32) -> Self {
        let mut s = Self {
            low: [Biquad::new(Coeffs::UNITY), Biquad::new(Coeffs::UNITY)],
            high: [Biquad::new(Coeffs::UNITY), Biquad::new(Coeffs::UNITY)],
            freq: 0.0,
        };
        s.tune(freq, rate);
        s
    }

    pub fn tune(&mut self, freq: f32, rate: f32) {
        if (freq - self.freq).abs() < 0.01 * self.freq.min(freq) * 0.1 {
            return;
        }
        self.freq = freq;
        let f = (freq as f64).clamp(20.0, rate as f64 * 0.45);
        let q = crate::filters::BUTTERWORTH_Q;
        for b in &mut self.low {
            b.c = Coeffs::lowpass(f, q, rate as f64);
        }
        for b in &mut self.high {
            b.c = Coeffs::highpass(f, q, rate as f64);
        }
    }

    #[inline]
    pub fn tick(&mut self, x: f32) -> (f32, f32) {
        let x = x as f64;
        let l = self.low[0].tick(x);
        let h = self.high[0].tick(x);
        (self.low[1].tick(l) as f32, self.high[1].tick(h) as f32)
    }
}

/// Cuts a signal into up to six bands whose sum has a flat spectrum.
#[derive(Clone, Debug)]
pub struct Bands {
    cuts: Vec<Split>,
    /// Lower bands pass the later cuts too, so that all have turned the phase equally.
    align: Vec<Split>,
    n: usize,
}

impl Bands {
    pub fn new(freqs: &[f32], rate: f32) -> Self {
        let n = freqs.len() + 1;
        let cuts = freqs.iter().map(|f| Split::new(*f, rate)).collect();
        let mut align = Vec::new();
        for band in 0..n {
            for k in band + 1..n - 1 {
                align.push(Split::new(freqs[k], rate));
            }
        }
        Self { cuts, align, n }
    }

    pub fn tune(&mut self, freqs: &[f32], rate: f32) {
        for (c, f) in self.cuts.iter_mut().zip(freqs) {
            c.tune(*f, rate);
        }
        let mut i = 0;
        for band in 0..self.n {
            for k in band + 1..self.n - 1 {
                self.align[i].tune(freqs[k], rate);
                i += 1;
            }
        }
    }

    #[inline]
    pub fn tick(&mut self, x: f32, out: &mut [f32]) {
        let mut rest = x;
        let mut i = 0;
        for band in 0..self.n {
            if band == self.n - 1 {
                out[band] = rest;
                break;
            }
            let (low, high) = self.cuts[band].tick(rest);
            rest = high;
            let mut y = low;
            for _ in band + 1..self.n - 1 {
                let (a, b) = self.align[i].tick(y);
                y = a + b;
                i += 1;
            }
            out[band] = y;
        }
    }
}

/// Loudness as broadcasters measure it (ITU-R BS.1770), without gating for the short values.
pub struct Loudness {
    filters: [[Biquad; 2]; 2],
    block: usize,
    fill: usize,
    sum: f64,
    /// Mean squares of the last 100 ms blocks, 30 of them.
    recent: [f64; 30],
    at: usize,
    /// Histogram of 400 ms blocks between -70 and +10 LUFS in steps of 0.1.
    counts: Vec<u32>,
}

impl Loudness {
    pub fn new(rate: f32) -> Self {
        let r = rate as f64;
        let make = || [Biquad::new(Coeffs::high_shelf(1500.0, 4.0, r)), Biquad::new(Coeffs::highpass(38.1, 0.5, r))];
        Self { filters: [make(), make()], block: (rate * 0.1) as usize, fill: 0, sum: 0.0, recent: [0.0; 30], at: 0, counts: vec![0; 800] }
    }

    pub fn reset(&mut self) {
        self.counts.fill(0);
        self.recent = [0.0; 30];
    }

    #[inline]
    pub fn tick(&mut self, l: f32, r: f32) {
        for (f, x) in self.filters.iter_mut().zip([l, r]) {
            let y = f[0].tick(x as f64);
            let y = f[1].tick(y);
            self.sum += y * y;
        }
        self.fill += 1;
        if self.fill == self.block {
            self.recent[self.at] = self.sum / self.block as f64;
            self.at = (self.at + 1) % 30;
            self.fill = 0;
            self.sum = 0.0;
            let m = self.momentary();
            if m > -70.0 {
                self.counts[(((m + 70.0) * 10.0) as usize).min(799)] += 1;
            }
        }
    }

    fn mean(&self, blocks: usize) -> f32 {
        let sum: f64 = (1..=blocks).map(|k| self.recent[(self.at + 30 - k) % 30]).sum();
        (-0.691 + 10.0 * (sum / blocks as f64).max(1e-10).log10()) as f32
    }

    /// The last 400 ms.
    pub fn momentary(&self) -> f32 {
        self.mean(4)
    }

    /// The last 3 seconds.
    pub fn short(&self) -> f32 {
        self.mean(30)
    }

    fn gated(&self, from: usize) -> f32 {
        let (mut sum, mut n) = (0f64, 0u64);
        for (k, c) in self.counts.iter().enumerate().skip(from) {
            sum += *c as f64 * 10f64.powf((k as f64 * 0.1 - 70.0 + 0.05) / 10.0);
            n += *c as u64;
        }
        if n == 0 { -70.0 } else { (10.0 * (sum / n as f64).log10()) as f32 }
    }

    /// Everything since the last reset, quiet parts left out.
    pub fn integrated(&self) -> f32 {
        let gate = self.gated(0) - 10.0;
        self.gated((((gate + 70.0) * 10.0).max(0.0)) as usize)
    }

    /// Distance between quiet and loud passages in LU.
    pub fn range(&self) -> f32 {
        let gate = ((self.gated(0) - 20.0 + 70.0) * 10.0).max(0.0) as usize;
        let total: u32 = self.counts[gate.min(799)..].iter().sum();
        if total < 10 {
            return 0.0;
        }
        let place = |share: f32| {
            let mut left = (total as f32 * share) as i64;
            for (k, c) in self.counts.iter().enumerate().skip(gate) {
                left -= *c as i64;
                if left <= 0 {
                    return k as f32 * 0.1;
                }
            }
            0.0
        };
        place(0.95) - place(0.10)
    }
}

/// A ready stereo compressor for channel strips and effect racks.
#[derive(Clone, Copy, Debug, Default)]
pub struct Comp {
    level: f32,
    gain: Ballistics,
}

impl Comp {
    /// Returns the gain in dB for this pair. Times are seconds.
    #[inline]
    pub fn tick(&mut self, l: f32, r: f32, threshold: f32, ratio: f32, attack: f32, release: f32, rate: f32) -> f32 {
        let x = l.abs().max(r.abs());
        self.level = if x > self.level { x } else { self.level + (x - self.level) * glide(0.004, rate) };
        self.gain.tick(squeeze(to_db(self.level), threshold, ratio, 6.0), glide(attack, rate), glide(release, rate), 0.0)
    }
}

/// Opens above a level, closes below it, and does not flutter in between.
#[derive(Clone, Copy, Debug, Default)]
pub struct Gate {
    level: f32,
    open: bool,
    hold: f32,
    pub gain: f32,
}

impl Gate {
    #[inline]
    pub fn tick(&mut self, key: f32, threshold: f32, floor: f32, attack: f32, hold: f32, release: f32, rate: f32) -> f32 {
        let x = key.abs();
        self.level = if x > self.level { x } else { self.level + (x - self.level) * glide(0.008, rate) };
        if self.level > db(threshold) {
            self.open = true;
            self.hold = hold * rate;
        } else if self.level < db(threshold - 4.0) {
            self.hold -= 1.0;
            if self.hold <= 0.0 {
                self.open = false;
            }
        }
        let target = if self.open { 1.0 } else { db(floor) };
        self.gain += (target - self.gain) * if self.open { glide(attack, rate) } else { glide(release, rate) };
        self.gain
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_limiter_never_passes_its_ceiling() {
        let mut lim = Limiter::new(48_000.0, 1.5);
        let mut rng = crate::Rng::new(3);
        let rel = glide(0.05, 48_000.0);
        for k in 0..96_000 {
            let x = rng.both() * if k % 9000 < 300 { 6.0 } else { 0.4 };
            let (l, r, _) = lim.tick(x, -x, 0.9, rel);
            assert!(l.abs() <= 0.9 && r.abs() <= 0.9);
        }
    }

    #[test]
    fn bands_add_up_to_a_flat_sum() {
        let rate = 48_000.0;
        let mut bands = Bands::new(&[120.0, 800.0, 4000.0], rate);
        let mut ir = vec![0f32; 16_384];
        let mut out = [0.0; 4];
        for (k, y) in ir.iter_mut().enumerate() {
            bands.tick(if k == 0 { 1.0 } else { 0.0 }, &mut out);
            *y = out.iter().sum();
        }
        for f in [40.0, 120.0, 300.0, 800.0, 2000.0, 4000.0, 12_000.0] {
            let g = crate::gain_to_db(crate::spectrum::response_at(&ir, f, rate as f64));
            assert!(g.abs() < 0.3, "{f}: {g}");
        }
    }

    #[test]
    fn a_sine_has_the_loudness_of_the_standard() {
        // 997 Hz at -23 dBFS in both channels is -23 LUFS + 3 for stereo - 3 for the sine.
        let mut m = Loudness::new(48_000.0);
        let a = 10f64.powf(-23.0 / 20.0);
        for k in 0..48_000 * 4 {
            let x = (a * (k as f64 * 997.0 / 48_000.0 * std::f64::consts::TAU).sin()) as f32;
            m.tick(x, x);
        }
        assert!((m.integrated() + 23.0).abs() < 0.4, "{}", m.integrated());
        assert!((m.short() + 23.0).abs() < 0.4, "{}", m.short());
    }
}
