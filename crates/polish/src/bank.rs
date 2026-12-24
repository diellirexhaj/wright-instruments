//! Splits a stereo sound into bands whose sum is exactly the sound. Four moving averages in a
//! row make a lowpass that is almost a bell curve: straight phase, never negative, so that no
//! ringing comes before a hit. Without delay, simple one-pole filters do the same more softly.

use wright_dsp::{Pole, corner};

/// How far the sound is delayed, in samples at 48 kHz.
const DELAY: usize = 512;
const STAGES: usize = 4;
/// The most bands, and the lowest frequency where two of them may meet.
pub const MOST: usize = 5;
pub const LOWEST: f32 = 60.0;

/// A moving average around the sample that came `delay` ago.
#[derive(Clone, Debug)]
struct Mean {
    past: Vec<f64>,
    at: usize,
    delay: usize,
    /// Whole samples to both sides that are inside.
    wide: usize,
    sum: f64,
}

impl Mean {
    fn new(delay: usize) -> Self {
        Self { past: vec![0.0; (2 * delay + 4).next_power_of_two()], at: 0, delay, wide: 0, sum: 0.0 }
    }

    #[inline]
    fn ago(&self, n: usize) -> f64 {
        self.past[(self.at + self.past.len() - n) & (self.past.len() - 1)]
    }

    /// `half` is the half width in samples; what is left over counts partly.
    #[inline]
    fn tick(&mut self, x: f64, half: f64) -> f64 {
        self.at = (self.at + 1) & (self.past.len() - 1);
        self.past[self.at] = x;
        // Everything moves on by one sample.
        self.sum += self.ago(self.delay - self.wide) - self.ago(self.delay + self.wide + 1);
        // The width follows by one sample at a time.
        let want = half as usize;
        if want > self.wide {
            self.wide += 1;
            self.sum += self.ago(self.delay - self.wide) + self.ago(self.delay + self.wide);
        } else if want < self.wide {
            self.sum -= self.ago(self.delay - self.wide) + self.ago(self.delay + self.wide);
            self.wide -= 1;
        }
        let rest = if want == self.wide { half - want as f64 } else { 0.0 };
        let edge = self.ago(self.delay - self.wide - 1) + self.ago(self.delay + self.wide + 1);
        (self.sum + rest * edge) / (2.0 * (self.wide as f64 + rest) + 1.0)
    }
}

pub struct Bank {
    rate: f32,
    live: bool,
    stage: usize,
    means: Vec<[[Mean; STAGES]; 2]>,
    poles: [[Pole; 2]; MOST - 1],
    half: [f64; MOST - 1],
    now: [f64; MOST - 1],
    k: [f32; MOST - 1],
    late: [Vec<f32>; 2],
    at: usize,
}

impl Bank {
    pub fn new(rate: f32, live: bool) -> Self {
        let stage = crate::spectral::size_for(rate, DELAY) / STAGES;
        let means = if live {
            Vec::new()
        } else {
            (0..MOST - 1).map(|_| std::array::from_fn(|_| std::array::from_fn(|_| Mean::new(stage)))).collect()
        };
        let delay = if live { 0 } else { stage * STAGES };
        Self {
            rate,
            live,
            stage,
            means,
            poles: Default::default(),
            half: [0.0; MOST - 1],
            now: [0.0; MOST - 1],
            k: [0.1; MOST - 1],
            late: std::array::from_fn(|_| vec![0.0; delay + 1]),
            at: 0,
        }
    }

    pub fn latency(&self) -> usize {
        self.late[0].len() - 1
    }

    /// Where the bands meet, in rising order.
    pub fn tune(&mut self, cuts: &[f32]) {
        for (i, f) in cuts.iter().take(MOST - 1).enumerate() {
            let f = f.max(LOWEST).min(self.rate * 0.4);
            // Four averages of this length let half of the amplitude through at `f`.
            let len = 0.3188 * self.rate as f64 / f as f64;
            self.half[i] = ((len - 1.0) * 0.5).clamp(0.0, self.stage as f64 - 2.0);
            self.k[i] = corner(f, self.rate);
        }
    }

    /// `cuts + 1` bands of the sound [`Self::latency`] samples ago; the rest is silent.
    #[inline]
    pub fn tick(&mut self, x: [f32; 2], cuts: usize) -> [[f32; 2]; MOST] {
        let mut out = [[0f32; 2]; MOST];
        if self.live {
            for c in 0..2 {
                let mut rest = x[c];
                for i in 0..cuts {
                    let low = self.poles[i][c].low(rest, self.k[i]);
                    out[i][c] = low;
                    rest -= low;
                }
                out[cuts][c] = rest;
            }
            return out;
        }
        for i in 0..cuts {
            // A frequency that is turned arrives within some hundredths of a second.
            self.now[i] += (self.half[i] - self.now[i]).clamp(-0.05, 0.05);
        }
        let n = self.late[0].len();
        for c in 0..2 {
            self.late[c][self.at] = x[c];
            let whole = self.late[c][(self.at + 1) % n];
            let mut below = 0f32;
            for i in 0..cuts {
                let mut y = x[c] as f64;
                for mean in &mut self.means[i][c] {
                    y = mean.tick(y, self.now[i]);
                }
                out[i][c] = y as f32 - below;
                below = y as f32;
            }
            out[cuts][c] = whole - below;
        }
        self.at = (self.at + 1) % n;
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::{Rng, to_db};

    #[test]
    fn the_bands_add_up_to_the_sound() {
        for live in [false, true] {
            let mut b = Bank::new(48_000.0, live);
            let mut rng = Rng::new(3);
            let x: Vec<[f32; 2]> = (0..60_000).map(|_| [rng.both(), rng.both()]).collect();
            let mut most = 0f32;
            for (i, v) in x.iter().enumerate() {
                // While the frequencies move, too.
                let t = i as f32 / 60_000.0;
                b.tune(&[80.0 + 300.0 * t, 900.0 - 200.0 * t, 5000.0 + 3000.0 * t]);
                let y = b.tick(*v, 3);
                if i > 2000 {
                    let sum: f32 = y.iter().map(|q| q[0]).sum();
                    most = most.max((sum - x[i - b.latency()][0]).abs());
                }
            }
            assert!(to_db(most) < -110.0, "{:.1} dB", to_db(most));
        }
    }

    #[test]
    fn the_bands_meet_at_half_and_fall_off() {
        let level = |f: f32| {
            let mut b = Bank::new(48_000.0, false);
            b.tune(&[200.0]);
            let mut most = 0f32;
            for i in 0..40_000 {
                let x = (std::f32::consts::TAU * f * i as f32 / 48_000.0).sin();
                let y = b.tick([x, x], 1)[0][0];
                if i > 30_000 {
                    most = most.max(y.abs());
                }
            }
            to_db(most)
        };
        assert!((level(200.0) + 6.0).abs() < 0.2, "{}", level(200.0));
        // The first side lobe of four averages in a row is 4 times 13.3 dB down.
        assert!(
            level(100.0) > -1.7 && level(400.0) < -25.0 && level(1000.0) < -53.0,
            "{} {} {}",
            level(100.0),
            level(400.0),
            level(1000.0)
        );
    }
}
