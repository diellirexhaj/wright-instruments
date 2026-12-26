//! The valley that the sound rolls into: eight paths of different length that cross each other.
//! Small on purpose, all paths together take less than 200 kB.

use wright_dsp::osc::sine;
use wright_dsp::{Pole, corner};

const N: usize = 8;
const MS: [f32; N] = [41.3, 49.7, 58.1, 67.9, 78.7, 89.3, 101.9, 113.3];
const SMEAR: [[f32; 4]; 2] = [[3.1, 5.3, 8.9, 13.7], [3.7, 4.9, 9.7, 12.1]];
/// Largest valley as a share of the lengths above.
const MOST: f32 = 1.25;

struct Path {
    from: usize,
    len: usize,
    at: usize,
}

impl Path {
    #[inline]
    fn read(&self, data: &[f32], back: f32) -> f32 {
        let n = back as usize;
        let f = back - n as f32;
        let get = |n: usize| {
            let k = self.at + self.len - n;
            data[self.from + if k >= self.len { k - self.len } else { k }]
        };
        let (a, b) = (get(n), get(n + 1));
        a + (b - a) * f
    }

    #[inline]
    fn push(&mut self, data: &mut [f32], x: f32) {
        data[self.from + self.at] = if x.abs() < 1e-18 { 0.0 } else { x };
        self.at += 1;
        if self.at == self.len {
            self.at = 0;
        }
    }
}

pub struct Valley {
    data: Vec<f32>,
    paths: Vec<Path>,
    smear: Vec<Path>,
    damp: [Pole; N],
    low: [Pole; N],
    phase: f32,
    size: f32,
    rate: f32,
}

impl Valley {
    pub fn new(rate: f32) -> Self {
        let mut from = 0;
        let mut path = |ms: f32| {
            let len = (ms * rate / 1000.0) as usize + 8;
            from += len;
            Path { from: from - len, len, at: 0 }
        };
        let paths = MS.iter().map(|ms| path(ms * MOST + 1.0)).collect();
        let smear = SMEAR.iter().flatten().map(|ms| path(*ms)).collect();
        Self { data: vec![0.0; from], paths, smear, damp: Default::default(), low: Default::default(), phase: 0.0, size: 0.8, rate }
    }

    pub fn bytes(&self) -> usize {
        4 * self.data.len()
    }

    /// Replaces the sound by its echo. `size` 0 to 1, `time` in seconds, `light` 0 to 1.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], size: f32, time: f32, light: f32) {
        let goal = 0.25 + (MOST - 0.25) * size;
        let damp = corner(1200.0 * (12.0f32).powf(light), self.rate);
        let low = corner(90.0, self.rate);
        let ms = self.rate / 1000.0;
        let mut keep = [0f32; N];
        for (g, ms) in keep.iter_mut().zip(MS) {
            *g = (-6.9078 * ms * self.size / 1000.0 / time.max(0.05)).exp();
        }
        // The longer it rings, the more of it piles up.
        let feed = 0.42 * (1.0 - (-6.9078 * 0.075 * self.size / time.max(0.05)).exp()).sqrt() + 0.10;
        let Self { data, paths, smear, damp: damps, low: lows, phase, size: now, .. } = self;
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            *now += (goal - *now) * 0.0001;
            *phase += 0.23 / self.rate;
            *phase -= phase.floor();
            let mut x = [*l, *r];
            for (side, x) in x.iter_mut().enumerate() {
                for p in &mut smear[side * 4..side * 4 + 4] {
                    let old = p.read(data, (p.len - 2) as f32);
                    let v = *x - 0.62 * old;
                    p.push(data, v);
                    *x = old + 0.62 * v;
                }
            }
            let mut y = [0f32; N];
            let mut sum = 0.0;
            for (k, p) in paths.iter().enumerate() {
                let sway = 0.35 * ms * (1.0 + sine(*phase + k as f32 * 0.125));
                y[k] = p.read(data, MS[k] * ms * *now + sway);
                sum += y[k];
            }
            let cross = sum * (2.0 / N as f32);
            for k in 0..N {
                let back = damps[k].low((y[k] - cross) * keep[k], damp);
                let back = lows[k].high(back, low);
                let input = x[k & 1] * if k & 2 == 0 { feed } else { -feed };
                paths[k].push(data, back + input);
            }
            *l = y[0] - y[2] + y[4] - y[6] + 0.4 * (y[1] - y[5]);
            *r = y[1] - y[3] + y[5] - y[7] + 0.4 * (y[2] - y[6]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_dies_away_in_the_time_that_is_set() {
        for rate in [44_100.0f32, 96_000.0] {
            for time in [1.0f32, 4.0] {
                let mut v = Valley::new(rate);
                let mut out = Vec::new();
                for k in 0..(rate * 3.0 / 32.0) as usize {
                    let (mut l, mut r) = ([0f32; 32], [0f32; 32]);
                    // A short tone: the highs may well die sooner.
                    if k < 16 {
                        for j in 0..32 {
                            let x = sine((((k * 32 + j) as f32) * 500.0 / rate).fract())
                                * (std::f32::consts::PI * (k * 32 + j) as f32 / 512.0).sin();
                            (l[j], r[j]) = (x, x);
                        }
                    }
                    v.run(&mut l, &mut r, 0.6, time, 1.0);
                    out.extend(l);
                }
                let level = |t: f32| {
                    let (a, n) = ((t * rate) as usize, (0.2 * rate) as usize);
                    wright_dsp::to_db((out[a..a + n].iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt())
                };
                let lost = (level(0.2) - level(0.7)) * 2.0;
                assert!((lost / (60.0 / time) - 1.0).abs() < 0.35, "{rate} {time}: {lost} dB in a second");
            }
        }
    }
}
