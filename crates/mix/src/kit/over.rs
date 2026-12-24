//! Runs a part of the sound at a higher sample rate, without moving its phase: steps of two with
//! half-band filters whose delays add up to whole samples.

use std::f64::consts::PI;
use wright_core::SLICE;

/// Most that is offered: 32 times.
pub const MOST: usize = 5;

/// Half the number of taps that are not zero, for the first step and the ones after it.
const REACH: [usize; MOST] = [36, 8, 5, 4, 4];

fn bessel(x: f64) -> f64 {
    let (mut sum, mut term) = (1.0, 1.0);
    for k in 1..40 {
        term *= (x / (2.0 * k as f64)).powi(2);
        sum += term;
    }
    sum
}

/// Every second tap of a half-band filter with a Kaiser window of about 100 dB; the taps between
/// are zero, except for the middle, which is one half.
fn taps(m: usize) -> Vec<f32> {
    let beta = 9.6;
    let raw: Vec<f64> = (0..2 * m)
        .map(|k| {
            let t = 2.0 * k as f64 - (2 * m - 1) as f64;
            let w = bessel(beta * (1.0 - (t / (2 * m) as f64).powi(2)).max(0.0).sqrt()) / bessel(beta);
            (PI * t / 2.0).sin() / (PI * t) * w
        })
        .collect();
    let sum: f64 = raw.iter().sum();
    raw.iter().map(|x| (x / sum) as f32).collect()
}

/// One step up and the way back down.
struct Half {
    /// Sum is one: for the way up they give the samples between.
    taps: Vec<f32>,
    up: Vec<f32>,
    even: Vec<f32>,
    odd: Vec<f32>,
}

#[inline]
fn dot(a: &[f32], b: &[f32]) -> f32 {
    let mut four = [0f32; 8];
    let (ca, cb) = (a.chunks_exact(8), b.chunks_exact(8));
    let rest: f32 = ca.remainder().iter().zip(cb.remainder()).map(|(x, y)| x * y).sum();
    for (x, y) in ca.zip(cb) {
        for k in 0..8 {
            four[k] += x[k] * y[k];
        }
    }
    four.iter().sum::<f32>() + rest
}

impl Half {
    /// `block` is the longest piece at the lower rate.
    fn new(m: usize, block: usize) -> Self {
        let past = 2 * m - 1;
        Self { taps: taps(m), up: vec![0.0; past + block], even: vec![0.0; past + block], odd: vec![0.0; m + block] }
    }

    fn clear(&mut self) {
        for x in [&mut self.up, &mut self.even, &mut self.odd] {
            x.fill(0.0);
        }
    }

    /// `n` samples from the start of `buf` become `2 n`.
    fn rise(&mut self, buf: &mut [f32], n: usize) {
        let m = self.taps.len() / 2;
        let past = 2 * m - 1;
        self.up[past..past + n].copy_from_slice(&buf[..n]);
        for k in 0..n {
            // The taps are symmetric, so the order does not matter.
            buf[2 * k] = dot(&self.up[k..k + 2 * m], &self.taps);
            buf[2 * k + 1] = self.up[past + k - (m - 1)];
        }
        self.up.copy_within(n..n + past, 0);
    }

    /// `2 n` samples become `n`.
    fn fall(&mut self, buf: &mut [f32], n: usize) {
        let m = self.taps.len() / 2;
        let past = 2 * m - 1;
        for k in 0..n {
            self.even[past + k] = buf[2 * k];
            self.odd[m + k] = buf[2 * k + 1];
        }
        for k in 0..n {
            buf[k] = 0.5 * (dot(&self.even[k..k + 2 * m], &self.taps) + self.odd[k]);
        }
        self.even.copy_within(n..n + past, 0);
        self.odd.copy_within(n..n + m, 0);
    }
}

/// One channel, up and down.
pub struct Over {
    steps: Vec<Half>,
    buf: Vec<f32>,
    /// Makes the whole delay a round number of samples at the lower rate.
    pad: Vec<f32>,
    at: usize,
}

/// Delay of all steps together, in samples at the high rate.
fn fast_delay(log2: usize) -> usize {
    (0..log2).map(|i| (4 * REACH[i] - 2) << (log2 - 1 - i)).sum()
}

fn padding(log2: usize) -> usize {
    let f = 1 << log2;
    (f - fast_delay(log2) % f) % f
}

impl Over {
    /// `log2`: 0 to [`MOST`].
    pub fn new(log2: usize) -> Self {
        let log2 = log2.min(MOST);
        Self {
            steps: (0..log2).map(|i| Half::new(REACH[i], SLICE << i)).collect(),
            buf: vec![0.0; SLICE << log2],
            pad: vec![0.0; padding(log2)],
            at: 0,
        }
    }

    pub fn latency(log2: usize) -> usize {
        (fast_delay(log2) + padding(log2)) >> log2
    }

    pub fn clear(&mut self) {
        self.steps.iter_mut().for_each(Half::clear);
        self.pad.fill(0.0);
    }

    /// At most one slice. The result lies in a buffer until it is fetched with [`Self::down`].
    pub fn up(&mut self, x: &[f32]) -> &mut [f32] {
        let mut n = x.len();
        self.buf[..n].copy_from_slice(x);
        for s in &mut self.steps {
            s.rise(&mut self.buf, n);
            n *= 2;
        }
        &mut self.buf[..n]
    }

    pub fn fast(&mut self, slow: usize) -> &mut [f32] {
        &mut self.buf[..slow << self.steps.len()]
    }

    pub fn down(&mut self, to: &mut [f32]) {
        let mut n = to.len() << self.steps.len();
        if !self.pad.is_empty() {
            for x in &mut self.buf[..n] {
                std::mem::swap(x, &mut self.pad[self.at]);
                self.at = (self.at + 1) % self.pad.len();
            }
        }
        for s in self.steps.iter_mut().rev() {
            n /= 2;
            s.fall(&mut self.buf, n);
        }
        to.copy_from_slice(&self.buf[..n]);
    }
}

/// Two channels with a way around: as long as there is nothing to do at the inner rate, the sound
/// is only delayed, which costs next to nothing.
pub struct Detour {
    past: Vec<[f32; 2]>,
    at: usize,
    warm: usize,
}

impl Default for Detour {
    fn default() -> Self {
        Self { past: vec![[0.0; 2]; (0..=MOST).map(Over::latency).max().unwrap_or(0) + SLICE + 1], at: 0, warm: 0 }
    }
}

impl Detour {
    /// Call it when the inner rate changes.
    pub fn restart(&mut self) {
        self.warm = 0;
    }

    /// `work` gets both channels at the inner rate, if there is any.
    pub fn run(
        &mut self,
        over: &mut [Over; 2],
        log2: usize,
        a: &mut [f32],
        b: &mut [f32],
        work: Option<impl FnOnce(&mut [f32], &mut [f32])>,
    ) {
        let n = a.len();
        let (from, size, late) = (self.at, self.past.len(), Over::latency(log2));
        for k in 0..n {
            self.past[(from + k) % size] = [a[k], b[k]];
        }
        self.at = (from + n) % size;
        if let Some(work) = work {
            let [oa, ob] = over;
            if self.warm == 0 {
                oa.clear();
                ob.clear();
            }
            self.warm = (self.warm + n).min(1 << 20);
            work(oa.up(a), ob.up(b));
            oa.down(a);
            ob.down(b);
        } else {
            self.warm = 0;
        }
        // Just turned on, it has not heard enough yet.
        if self.warm < 2 * late + n {
            for k in 0..n {
                [a[k], b[k]] = self.past[(from + k + size - late) % size];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn up_and_down_is_a_whole_delay_and_flat() {
        for log2 in 0..=MOST {
            let mut o = Over::new(log2);
            let mut ir = vec![0f32; 1024];
            ir[0] = 1.0;
            for c in ir.chunks_mut(SLICE) {
                o.up(c);
                let mut out = [0f32; SLICE];
                o.down(&mut out[..c.len()]);
                c.copy_from_slice(&out[..c.len()]);
            }
            let peak = (0..1024).max_by(|a, b| ir[*a].abs().total_cmp(&ir[*b].abs())).unwrap_or(0);
            assert_eq!(peak, Over::latency(log2), "{}x", 1 << log2);
            for f in [20.0, 1000.0, 10_000.0, 18_000.0, 20_000.0] {
                let g = 20.0 * wright_dsp::spectrum::response_at(&ir, f, 44_100.0).log10();
                assert!(g.abs() < 0.02, "{}x at {f} Hz: {g:.3} dB", 1 << log2);
            }
        }
    }

    #[test]
    fn overtones_above_the_band_do_not_come_back() {
        // A cube of a sine at 9 kHz has an overtone at 27 kHz, which would fold to 17.1 kHz.
        let rate = 44_100.0f32;
        for log2 in 1..=MOST {
            let mut o = Over::new(log2);
            let mut out = Vec::new();
            for k in 0..256 {
                let x: Vec<f32> =
                    (0..SLICE).map(|i| (std::f32::consts::TAU * 9000.0 * (k * SLICE + i) as f32 / rate).sin() * 0.9).collect();
                o.up(&x).iter_mut().for_each(|x| *x = *x * *x * *x);
                let mut y = [0f32; SLICE];
                o.down(&mut y);
                out.extend(y.iter().map(|x| *x as f64));
            }
            let l = wright_dsp::spectrum::tone_level(&out[1000..], 17_100.0, rate as f64);
            assert!(l < -95.0, "{}x: {l:.1} dB", 1 << log2);
        }
    }
}
