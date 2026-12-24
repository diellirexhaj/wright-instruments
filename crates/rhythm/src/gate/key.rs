//! What opens the gate: the level of the key signal, and an ear for drums.

use crate::time::Ear;
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::to_db;

/// The highest value of the last samples, found without looking through all of them.
pub struct Highest {
    ring: Vec<(u64, f32)>,
    first: usize,
    n: usize,
    time: u64,
    pub len: u64,
}

impl Highest {
    pub fn new(len: usize) -> Self {
        Self { ring: vec![(0, 0.0); len + 2], first: 0, n: 0, time: 0, len: len as u64 }
    }

    #[inline]
    pub fn tick(&mut self, x: f32) -> f32 {
        let size = self.ring.len();
        self.time += 1;
        // Whatever is smaller and older than the new one can never be the highest again.
        while self.n > 0 && self.ring[(self.first + self.n - 1) % size].1 <= x {
            self.n -= 1;
        }
        self.ring[(self.first + self.n) % size] = (self.time, x);
        self.n += 1;
        while self.ring[self.first].0 + self.len <= self.time {
            self.first = (self.first + 1) % size;
            self.n -= 1;
        }
        self.ring[self.first].1
    }
}

/// Seconds that are listened to before a stroke is judged. The sound itself waits longer.
pub const LISTEN: f32 = 0.006;

/// A stroke that was heard: how bright (0 dark, 1 bright) and how loud (0 is -60 dB, 1 is 0 dB).
#[derive(Clone, Copy, Debug, Default)]
pub struct Hit {
    pub bright: f32,
    pub loud: f32,
}

/// Edges of the four bands: body, wood, snares, air.
const EDGES: [f64; 3] = [350.0, 1500.0, 5500.0];

/// Tells drums apart by where their energy lies in the first six milliseconds.
#[derive(Clone, Debug)]
pub struct Drums {
    ear: Ear,
    /// Steep low-passes: everything below each edge.
    below: [[Biquad; 2]; 3],
    left: u32,
    sums: [f64; 4],
    top: f32,
}

impl Drums {
    pub fn new(rate: f32) -> Self {
        let steep = |f: f64| [0.541_2, 1.306_6].map(|q| Biquad::new(Coeffs::lowpass(f, q, rate as f64)));
        Self { ear: Ear::default(), below: EDGES.map(steep), left: 0, sums: [0.0; 4], top: 0.0 }
    }

    #[inline]
    pub fn tick(&mut self, x: f32, rate: f32) -> Option<Hit> {
        let mut parts = [x as f64; 4];
        for (part, f) in parts.iter_mut().zip(&mut self.below) {
            let once = f[0].tick(x as f64);
            *part = f[1].tick(once);
        }
        if self.ear.tick(x, 0.001_5, 0.045, rate).is_some() {
            self.left = (LISTEN * rate) as u32;
            self.sums = [0.0; 4];
            self.top = 0.0;
        }
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        for (s, x) in self.sums.iter_mut().zip(parts) {
            *s += x * x;
        }
        self.top = self.top.max(x.abs());
        if self.left > 0 {
            return None;
        }
        // What lies between two edges is the difference of what lies below them.
        let mut last = 0.0;
        let bands = self.sums.map(|s| {
            let part = (s - last).max(0.0).sqrt();
            last = last.max(s);
            part as f32
        });
        let all: f32 = bands.iter().sum::<f32>() + 1e-9;
        let bright = (bands[1] / 3.0 + bands[2] * 2.0 / 3.0 + bands[3]) / all;
        Some(Hit { bright: bright.clamp(0.0, 1.0), loud: (to_db(self.top) / 60.0 + 1.0).clamp(0.0, 1.0) })
    }
}

/// Drums for tests and for the picture before anything was heard.
pub fn drum(kind: usize, t: f32, noise: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    if t < 0.0 {
        return 0.0;
    }
    match kind {
        // Kick, snare, hat.
        0 => (tau * (52.0 * t + 6.0 * (1.0 - (-t * 38.0).exp()))).sin() * (-t * 9.0).exp() * 0.8,
        1 => ((tau * 190.0 * t).sin() * (-t * 22.0).exp() * 0.5 + noise * (-t * 16.0).exp() * 0.5) * 0.8,
        _ => noise * (-t * 60.0).exp() * 0.3,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::{Pole, Rng, corner};

    #[test]
    fn the_highest_value_is_found() {
        let mut h = Highest::new(50);
        let mut r = Rng::new(5);
        let x: Vec<f32> = (0..3000).map(|_| r.unit()).collect();
        for i in 0..x.len() {
            let want = x[i.saturating_sub(49)..=i].iter().fold(0f32, |a, x| a.max(*x));
            assert_eq!(h.tick(x[i]), want, "{i}");
        }
    }

    #[test]
    fn drums_lie_apart() {
        let rate = 48_000.0;
        let mut d = Drums::new(rate);
        let mut r = Rng::new(8);
        let mut pole = Pole::default();
        let mut found: [Vec<f32>; 3] = Default::default();
        for i in 0..(9.0 * rate) as usize {
            let k = i / 12_000;
            let t = (i % 12_000) as f32 / rate;
            let kind = k % 3;
            let white = r.both();
            // A hat has no lows.
            let x = drum(kind, t, if kind == 2 { pole.high(white, corner(7000.0, rate)) } else { white });
            if let Some(hit) = d.tick(x, rate) {
                found[kind].push(hit.bright);
            }
        }
        let range = |v: &[f32]| (v.iter().fold(1f32, |a, x| a.min(*x)), v.iter().fold(0f32, |a, x| a.max(*x)));
        let [kick, snare, hat] = [range(&found[0]), range(&found[1]), range(&found[2])];
        assert!(found.iter().all(|f| f.len() == 12), "{:?}", found.iter().map(Vec::len).collect::<Vec<_>>());
        assert!(kick.1 < 0.3 && snare.0 > kick.1 + 0.08 && snare.1 < hat.0 - 0.08, "kick {kick:?}, snare {snare:?}, hat {hat:?}");
    }
}
