//! Loudness and true peak as the standards ITU-R BS.1770 and EBU R 128 (Tech 3341, 3342) say.

use std::collections::VecDeque;
use wright_dsp::filters::{Biquad, Coeffs};

/// The two filters of the standard for any sample rate. At 48 kHz they give its table.
pub fn filters(rate: f64) -> [Coeffs; 2] {
    let head = {
        let (f, gain, q) = (1681.974450955533, 3.999843853973347, 0.7071752369554196);
        let k = (std::f64::consts::PI * f / rate).tan();
        let vh = 10f64.powf(gain / 20.0);
        let vb = vh.powf(0.4996667741545416);
        let a0 = 1.0 + k / q + k * k;
        Coeffs {
            b0: (vh + vb * k / q + k * k) / a0,
            b1: 2.0 * (k * k - vh) / a0,
            b2: (vh - vb * k / q + k * k) / a0,
            a1: 2.0 * (k * k - 1.0) / a0,
            a2: (1.0 - k / q + k * k) / a0,
        }
    };
    let low = {
        let (f, q) = (38.13547087602444, 0.5003270373238773);
        let k = (std::f64::consts::PI * f / rate).tan();
        let a0 = 1.0 + k / q + k * k;
        Coeffs { b0: 1.0, b1: -2.0, b2: 1.0, a1: 2.0 * (k * k - 1.0) / a0, a2: (1.0 - k / q + k * k) / a0 }
    };
    [head, low]
}

/// How much power at a frequency counts.
pub fn weight(f: f64) -> f64 {
    filters(48_000.0).iter().map(|c| c.magnitude(f.min(23_000.0), 48_000.0).powi(2)).product()
}

pub fn lufs(power: f64) -> f32 {
    (-0.691 + 10.0 * power.max(1e-12).log10()) as f32
}

fn power(lufs: f64) -> f64 {
    10f64.powf((lufs + 0.691) / 10.0)
}

/// Counts of loudness values in steps of 0.1 LU, with the exact sum of their powers.
#[derive(Clone)]
struct Counts {
    n: Vec<u32>,
    sum: Vec<f64>,
}

const STEPS: usize = 900;

impl Counts {
    fn new() -> Self {
        Self { n: vec![0; STEPS], sum: vec![0.0; STEPS] }
    }

    fn slot(l: f64) -> usize {
        ((l + 70.0) * 10.0).clamp(0.0, STEPS as f64 - 1.0) as usize
    }

    fn add(&mut self, p: f64) {
        let l = lufs(p) as f64;
        if l > -70.0 {
            let k = Self::slot(l);
            self.n[k] += 1;
            self.sum[k] += p;
        }
    }

    /// Mean of everything above a gate that lies `below` under the mean of all.
    fn gated(&self, below: f64) -> Option<(f64, usize)> {
        let mean = |from: usize| {
            let n: u64 = self.n[from..].iter().map(|x| *x as u64).sum();
            (n > 0).then(|| self.sum[from..].iter().sum::<f64>() / n as f64)
        };
        let gate = lufs(mean(0)?) as f64 - below;
        let from = if gate <= -70.0 { 0 } else { Self::slot(gate) };
        Some((mean(from)?, from))
    }

    fn clear(&mut self) {
        self.n.fill(0);
        self.sum.fill(0.0);
    }
}

pub struct Meter {
    f: [[Biquad; 2]; 2],
    block: usize,
    fill: usize,
    sum: f64,
    /// Powers of the last 100 ms pieces, 30 of them.
    recent: VecDeque<f64>,
    whole: Counts,
    range: Counts,
    pub most_momentary: f32,
    pub most_short: f32,
    pub seconds: f32,
}

impl Meter {
    pub fn new(rate: f32) -> Self {
        let make = || filters(rate as f64).map(Biquad::new);
        Self {
            f: [make(), make()],
            block: (rate as f64 * 0.1).round() as usize,
            fill: 0,
            sum: 0.0,
            recent: VecDeque::with_capacity(32),
            whole: Counts::new(),
            range: Counts::new(),
            most_momentary: -70.0,
            most_short: -70.0,
            seconds: 0.0,
        }
    }

    pub fn reset(&mut self) {
        self.whole.clear();
        self.range.clear();
        self.recent.clear();
        (self.most_momentary, self.most_short, self.seconds) = (-70.0, -70.0, 0.0);
    }

    /// Takes one pair. True when the values are new, ten times in a second.
    #[inline]
    pub fn push(&mut self, l: f64, r: f64) -> bool {
        for (f, x) in self.f.iter_mut().zip([l, r]) {
            let y = f[0].tick(x);
            let y = f[1].tick(y);
            self.sum += y * y;
        }
        self.fill += 1;
        if self.fill < self.block {
            return false;
        }
        for f in self.f.iter_mut().flatten() {
            f.settle();
        }
        if self.recent.len() == 30 {
            self.recent.pop_front();
        }
        self.recent.push_back(self.sum / self.block as f64);
        (self.fill, self.sum) = (0, 0.0);
        self.seconds += 0.1;
        // Pieces of 400 ms every 100 ms, and of 3 s for the range.
        if self.recent.len() >= 4 {
            self.whole.add(self.mean(4));
            self.most_momentary = self.most_momentary.max(self.momentary());
        }
        if self.recent.len() == 30 {
            self.range.add(self.mean(30));
            self.most_short = self.most_short.max(self.short());
        }
        true
    }

    fn mean(&self, n: usize) -> f64 {
        self.recent.iter().rev().take(n).sum::<f64>() / n as f64
    }

    pub fn momentary(&self) -> f32 {
        lufs(self.mean(4)).max(-70.0)
    }

    pub fn short(&self) -> f32 {
        lufs(self.mean(30)).max(-70.0)
    }

    pub fn integrated(&self) -> f32 {
        self.whole.gated(10.0).map_or(-70.0, |(p, _)| lufs(p))
    }

    /// Distance between the quiet and the loud passages.
    pub fn range(&self) -> f32 {
        let Some((_, from)) = self.range.gated(20.0) else {
            return 0.0;
        };
        let n: u64 = self.range.n[from..].iter().map(|x| *x as u64).sum();
        if n < 2 {
            return 0.0;
        }
        let place = |share: f64| {
            let mut left = ((n - 1) as f64 * share).round() as i64;
            for (k, c) in self.range.n.iter().enumerate().skip(from) {
                left -= *c as i64;
                if left < 0 {
                    // The middle of the values in this step.
                    return lufs(self.range.sum[k] / (*c).max(1) as f64);
                }
            }
            0.0
        };
        place(0.95) - place(0.10)
    }
}

/// Loudness as a mean power, for a quick look from outside.
pub fn target(l: f32) -> f64 {
    power(l as f64)
}

/// The filter of annex 2 of the standard: four phases of twelve taps.
pub const PHASES: [[f32; 12]; 4] = [
    [
        0.0017089843750,
        0.0109863281250,
        -0.0196533203125,
        0.0332031250000,
        -0.0594482421875,
        0.1373291015625,
        0.9721679687500,
        -0.1022949218750,
        0.0476074218750,
        -0.0266113281250,
        0.0148925781250,
        -0.0083007812500,
    ],
    [
        -0.0291748046875,
        0.0292968750000,
        -0.0517578125000,
        0.0891113281250,
        -0.1665039062500,
        0.4650878906250,
        0.7797851562500,
        -0.2003173828125,
        0.1015625000000,
        -0.0582275390625,
        0.0330810546875,
        -0.0189208984375,
    ],
    [
        -0.0189208984375,
        0.0330810546875,
        -0.0582275390625,
        0.1015625000000,
        -0.2003173828125,
        0.7797851562500,
        0.4650878906250,
        -0.1665039062500,
        0.0891113281250,
        -0.0517578125000,
        0.0292968750000,
        -0.0291748046875,
    ],
    [
        -0.0083007812500,
        0.0148925781250,
        -0.0266113281250,
        0.0476074218750,
        -0.1022949218750,
        0.9721679687500,
        0.1373291015625,
        -0.0594482421875,
        0.0332031250000,
        -0.0196533203125,
        0.0109863281250,
        0.0017089843750,
    ],
];

/// True peak of one channel.
#[derive(Clone, Copy)]
pub struct TruePeak {
    past: [f32; 24],
    at: usize,
}

impl Default for TruePeak {
    fn default() -> Self {
        Self { past: [0.0; 24], at: 0 }
    }
}

impl TruePeak {
    /// Samples between the input and the peak that belongs to it.
    pub const DELAY: usize = 6;

    /// The loudest of the two samples on both sides of the place that [`Self::push`] is about.
    #[inline]
    pub fn middle(&self) -> f32 {
        self.past[self.at + 5].abs().max(self.past[self.at + 6].abs())
    }

    #[inline]
    pub fn push(&mut self, x: f32) -> f32 {
        // The past is kept twice, so that it always lies in one piece.
        self.at = if self.at == 0 { 11 } else { self.at - 1 };
        self.past[self.at] = x;
        self.past[self.at + 12] = x;
        let p: &[f32; 12] = self.past[self.at..self.at + 12].try_into().unwrap_or(&[0.0; 12]);
        let mut sums = [0f32; 4];
        for (sum, taps) in sums.iter_mut().zip(&PHASES) {
            let mut four = [0f32; 4];
            for k in 0..3 {
                for j in 0..4 {
                    four[j] += p[4 * k + j] * taps[4 * k + j];
                }
            }
            *sum = four.iter().sum();
        }
        sums.iter().fold(0f32, |m, s| m.max(s.abs()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_filters_are_those_of_the_standard() {
        let [a, b] = filters(48_000.0);
        for (x, y) in [
            (a.b0, 1.53512485958697),
            (a.b1, -2.69169618940638),
            (a.b2, 1.19839281085285),
            (a.a1, -1.69065929318241),
            (a.a2, 0.73248077421585),
            (b.b0, 1.0),
            (b.b1, -2.0),
            (b.b2, 1.0),
            (b.a1, -1.99004745483398),
            (b.a2, 0.99007225036621),
        ] {
            assert!((x - y).abs() < 1e-7, "{x} {y}");
        }
    }

    fn tone(m: &mut Meter, rate: f64, db: f64, seconds: f64) {
        let a = 10f64.powf(db / 20.0);
        for k in 0..(seconds * rate) as usize {
            let x = a * (k as f64 * 1000.0 / rate * std::f64::consts::TAU).sin();
            m.push(x, x);
        }
    }

    /// The first test signals of EBU Tech 3341 and 3342.
    #[test]
    fn known_signals_have_known_loudness() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            let mut m = Meter::new(rate as f32);
            tone(&mut m, rate, -23.0, 20.0);
            for (what, l) in [("momentary", m.momentary()), ("short", m.short()), ("integrated", m.integrated())] {
                assert!((l + 23.0).abs() < 0.1, "{rate} {what}: {l}");
            }
            let mut m = Meter::new(rate as f32);
            tone(&mut m, rate, -33.0, 20.0);
            assert!((m.integrated() + 33.0).abs() < 0.1);
            // Signal 3: the quiet ends fall below the gate.
            let mut m = Meter::new(rate as f32);
            for (l, s) in [(-36.0, 10.0), (-23.0, 60.0), (-36.0, 10.0)] {
                tone(&mut m, rate, l, s);
            }
            assert!((m.integrated() + 23.0).abs() < 0.1, "{rate}: {}", m.integrated());
            // Signal 4: silence at the ends too.
            let mut m = Meter::new(rate as f32);
            for (l, s) in [(-72.0, 10.0), (-36.0, 10.0), (-23.0, 60.0), (-36.0, 10.0), (-72.0, 10.0)] {
                tone(&mut m, rate, l, s);
            }
            assert!((m.integrated() + 23.0).abs() < 0.1, "{rate}: {}", m.integrated());
            // Signal 5.
            let mut m = Meter::new(rate as f32);
            for (l, s) in [(-26.0, 20.0), (-20.0, 20.1), (-26.0, 20.0)] {
                tone(&mut m, rate, l, s);
            }
            assert!((m.integrated() + 23.0).abs() < 0.1, "{rate}: {}", m.integrated());
        }
    }

    #[test]
    fn known_signals_have_a_known_range() {
        for (levels, want) in [
            (vec![-20.0, -30.0], 10.0),
            (vec![-20.0, -15.0], 5.0),
            (vec![-40.0, -20.0], 20.0),
            (vec![-50.0, -35.0, -20.0, -35.0, -50.0], 15.0),
        ] {
            let mut m = Meter::new(48_000.0);
            for l in levels {
                tone(&mut m, 48_000.0, l, 20.0);
            }
            assert!((m.range() - want).abs() < 1.0, "{} instead of {want}", m.range());
        }
    }

    #[test]
    fn peaks_between_the_samples_are_found() {
        // A quarter of the sample rate, 45 degrees off: samples at 0.707, peaks at 1.
        let mut t = TruePeak::default();
        let mut most = 0f32;
        for k in 0..400 {
            let y = t.push((std::f32::consts::FRAC_PI_2 * k as f32 + std::f32::consts::FRAC_PI_4).sin() * 0.5);
            if k > 50 {
                most = most.max(y);
            }
        }
        let db = 20.0 * most.log10() + 6.02;
        assert!((-0.4..0.2).contains(&db), "{db}");
    }
}
