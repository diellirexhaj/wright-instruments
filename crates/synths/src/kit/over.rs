//! Back from the double rate to the rate of the host.

/// Half-band filter: flat to 20 kHz, more than 80 dB down from 28 kHz on (at 48 kHz).
const SIDE: usize = 16;
const TAPS: usize = 4 * SIDE - 1;
pub const MOST: usize = 64;

#[derive(Clone)]
pub struct Half {
    c: [f32; SIDE],
    past: [f32; TAPS - 1 + 2 * MOST],
}

fn bessel(x: f64) -> f64 {
    (1..24)
        .fold((1.0, 1.0), |(sum, t), k| {
            let t = t * (x / (2.0 * k as f64)).powi(2);
            (sum + t, t)
        })
        .0
}

impl Default for Half {
    fn default() -> Self {
        let beta = 8.0;
        let mut c: [f32; SIDE] = std::array::from_fn(|k| {
            let d = (2 * k + 1) as f64;
            let w = bessel(beta * (1.0 - (d / (2 * SIDE) as f64).powi(2)).sqrt()) / bessel(beta);
            let sign = if k % 2 == 0 { 1.0 } else { -1.0 };
            (sign / (std::f64::consts::PI * d) * w) as f32
        });
        let sum: f32 = c.iter().sum();
        c.iter_mut().for_each(|x| *x *= 0.25 / sum);
        Self { c, past: [0.0; TAPS - 1 + 2 * MOST] }
    }
}

impl Half {
    /// `fast` has twice as many samples as `slow`, at most 128.
    pub fn down(&mut self, fast: &[f32], slow: &mut [f32]) {
        let n = fast.len();
        self.past[TAPS - 1..TAPS - 1 + n].copy_from_slice(fast);
        for (k, y) in slow.iter_mut().enumerate() {
            let w = &self.past[2 * k + 1..2 * k + 1 + TAPS];
            let mid = 2 * SIDE - 1;
            let mut sum = 0.5 * w[mid];
            for (j, c) in self.c.iter().enumerate() {
                sum += c * (w[mid - 2 * j - 1] + w[mid + 2 * j + 1]);
            }
            *y = sum;
        }
        self.past.copy_within(n..n + TAPS - 1, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::spectrum::tone_level;

    #[test]
    fn it_keeps_what_one_hears_and_drops_the_rest() {
        let gain = |f: f64| {
            let mut h = Half::default();
            let x: Vec<f32> = (0..32_768).map(|k| (std::f64::consts::TAU * f * k as f64 / 96_000.0).sin() as f32).collect();
            let mut y = vec![0f32; 16_384];
            for (a, b) in x.chunks(64).zip(y.chunks_mut(32)) {
                h.down(a, b);
            }
            let y: Vec<f64> = y[200..].iter().map(|x| *x as f64).collect();
            tone_level(&y, if f > 24_000.0 { 48_000.0 - f } else { f }, 48_000.0)
        };
        for f in [100.0, 5000.0, 15_000.0, 19_500.0] {
            assert!(gain(f).abs() < 0.1, "{f}: {}", gain(f));
        }
        for f in [29_000.0, 35_000.0, 44_000.0] {
            assert!(gain(f) < -75.0, "{f}: {}", gain(f));
        }
    }
}
