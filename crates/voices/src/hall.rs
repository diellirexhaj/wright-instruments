//! A room that costs little: it is calculated at about 24 kHz, because nothing above 10 kHz comes
//! back from the walls of a hall, so it needs half the memory and half the work of a full one.
//! When it has faded out it sleeps.

use crate::lanes::sine;
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::{Pole, corner};

const N: usize = 8;
/// Milliseconds at size 1, without common factors.
const LENGTHS: [f32; N] = [37.1, 43.7, 53.9, 61.3, 71.9, 83.1, 97.3, 113.9];
const SMEAR: [f32; 4] = [4.77, 7.31, 11.9, 15.7];
const MOST: f32 = 1.7;
/// First reflections: milliseconds, strength, side.
const EARLY: [(f32, f32, f32); 7] = [
    (8.3, 0.80, -0.8),
    (12.7, 0.68, 0.7),
    (18.1, 0.58, -0.3),
    (25.3, 0.47, 0.9),
    (33.7, 0.38, -0.9),
    (45.1, 0.29, 0.4),
    (59.9, 0.22, -0.1),
];

#[derive(Clone, Copy, Debug)]
pub struct Walls {
    /// 0.2 is a small room, 1 a hall, 1.6 a cathedral.
    pub size: f32,
    /// Seconds until the echo has lost 60 dB.
    pub decay: f32,
    pub predelay: f32,
    /// Where treble starts to fade faster.
    pub damp: f32,
    /// Bass below this fades faster too.
    pub low: f32,
    pub early: f32,
}

struct Ring {
    data: Vec<f32>,
    at: usize,
}

impl Ring {
    fn new(n: usize) -> Self {
        Self { data: vec![0.0; (n + 4).next_power_of_two()], at: 0 }
    }
    #[inline]
    fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & (self.data.len() - 1);
        self.data[self.at] = x;
    }
    #[inline]
    fn back(&self, n: usize) -> f32 {
        let mask = self.data.len() - 1;
        self.data[(self.at + self.data.len() - (n & mask)) & mask]
    }
    #[inline]
    fn read(&self, far: f32) -> f32 {
        let n = far as usize;
        let (a, b) = (self.back(n), self.back(n + 1));
        a + (b - a) * (far - n as f32)
    }
}

pub struct Hall {
    /// So many samples outside are one inside.
    step: usize,
    rate: f32,
    count: usize,
    down: [[Biquad; 2]; 2],
    up: [[Biquad; 2]; 2],
    pre: Ring,
    smear: [[Ring; 2]; 2],
    lines: [Ring; N],
    damp: [Pole; N],
    low: [Pole; N],
    size: f32,
    phase: f32,
    awake: bool,
    still: f32,
}

impl Hall {
    pub fn new(outside: f32) -> Self {
        let step = (outside / 23_000.0).floor().max(1.0) as usize;
        let rate = outside / step as f32;
        let ms = rate / 1000.0;
        let filter = |q: f64| Biquad::new(Coeffs::lowpass(0.42 * rate as f64, q, outside as f64));
        let pair = || [filter(0.5412), filter(1.3066)];
        Self {
            step,
            rate,
            count: 0,
            down: [pair(), pair()],
            up: [pair(), pair()],
            pre: Ring::new((160.0 * ms) as usize),
            smear: [
                [Ring::new((SMEAR[0] * ms) as usize + 2), Ring::new((SMEAR[2] * ms) as usize + 2)],
                [Ring::new((SMEAR[1] * ms) as usize + 2), Ring::new((SMEAR[3] * ms) as usize + 2)],
            ],
            lines: LENGTHS.map(|x| Ring::new((x * ms * MOST) as usize + 24)),
            damp: [Pole::default(); N],
            low: [Pole::default(); N],
            size: 1.0,
            phase: 0.0,
            awake: false,
            still: 0.0,
        }
    }

    pub fn clear(&mut self) {
        for r in self.lines.iter_mut().chain(self.smear.iter_mut().flatten()).chain([&mut self.pre]) {
            r.data.fill(0.0);
        }
        self.damp = [Pole::default(); N];
        self.low = [Pole::default(); N];
        for f in self.down.iter_mut().chain(&mut self.up).flatten() {
            f.reset();
        }
        self.awake = false;
    }

    /// Adds the echo of `l` and `r` to them, `wet` times as loud, and scales what was there by `dry`.
    pub fn add(&mut self, l: &mut [f32], r: &mut [f32], dry: f32, wet: f32, w: &Walls) {
        let heard = l.iter().chain(r.iter()).any(|x| x.abs() > 1e-7);
        if !heard && !self.awake || wet <= 0.0 && !self.awake {
            l.iter_mut().chain(r.iter_mut()).for_each(|x| *x *= dry);
            return;
        }
        self.awake = true;
        let ms = self.rate / 1000.0;
        let decay = w.decay.max(0.1);
        let size_to = w.size.clamp(0.12, MOST - 0.05);
        let (damp, low) = (corner(w.damp.clamp(500.0, 0.45 * self.rate), self.rate), corner(w.low.clamp(10.0, 400.0), self.rate));
        let mut gains = [0f32; N];
        for (g, len) in gains.iter_mut().zip(LENGTHS) {
            *g = (-6.907_755 * len * self.size / 1000.0 / decay).exp() * 0.353_553_4;
        }
        let far = (w.predelay.clamp(0.0, 0.09) * self.rate) as usize;
        let mut top = 0f32;
        for (l, r) in l.iter_mut().zip(r.iter_mut()) {
            let x = [*l, *r];
            let mut now = [0f64; 2];
            let mut inside = [0f32; 2];
            for c in 0..2 {
                inside[c] = self.down[c].iter_mut().fold(x[c] as f64, |y, f| f.tick(y)) as f32;
            }
            self.count += 1;
            if self.count >= self.step {
                self.count = 0;
                let y = self.turn(inside, far, ms, damp, low, &gains, w.early, size_to);
                now = [y[0] as f64 * self.step as f64, y[1] as f64 * self.step as f64];
                top = top.max(y[0].abs()).max(y[1].abs());
            }
            for c in 0..2 {
                now[c] = self.up[c].iter_mut().fold(now[c], |y, f| f.tick(y));
            }
            *l = x[0] * dry + now[0] as f32 * wet;
            *r = x[1] * dry + now[1] as f32 * wet;
        }
        for f in self.down.iter_mut().chain(&mut self.up).flatten() {
            f.settle();
        }
        // The longest way through the room without a sound: then it may sleep.
        self.still = if heard || top > 1e-6 { 0.0 } else { self.still + l.len() as f32 / (self.rate * self.step as f32) };
        if self.still > 0.4 {
            self.still = 0.0;
            self.awake = false;
        }
    }

    /// One sample of the room.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    fn turn(&mut self, x: [f32; 2], far: usize, ms: f32, damp: f32, low: f32, gains: &[f32; N], early: f32, size_to: f32) -> [f32; 2] {
        self.size += (size_to - self.size) * 0.0004;
        self.phase += 0.31 / self.rate;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        self.pre.push(0.5 * (x[0] + x[1]));
        let side = 0.35 * (x[0] - x[1]);
        let into = self.pre.back(far);
        let mut out = [0f32; 2];
        for (t, e, place) in EARLY {
            let y = self.pre.back(far + (t * ms * self.size.max(0.25)) as usize) * e * early;
            out[0] += y * (1.0 - place).min(1.0);
            out[1] += y * (1.0 + place).min(1.0);
        }
        let mut feed = [into + side, into - side];
        for (c, x) in feed.iter_mut().enumerate() {
            for (k, ring) in self.smear[c].iter_mut().enumerate() {
                let old = ring.back((SMEAR[c + 2 * k] * ms) as usize);
                let new = *x + 0.6 * old;
                ring.push(new);
                *x = old - 0.6 * new;
            }
        }
        let mut v = [0f32; N];
        for k in 0..N {
            let wobble = 0.12 * ms * (1.0 + sine(self.phase * (1.0 + k as f32 * 0.5) + k as f32 * 0.137));
            let y = self.lines[k].read(LENGTHS[k] * ms * self.size + wobble);
            let y = self.damp[k].low(y, damp);
            let y = y - 0.3 * self.low[k].low(y, low);
            v[k] = y * gains[k];
        }
        for k in 0..N {
            let sign = if (k / 2) % 2 == 0 { 1.7 } else { -1.7 };
            out[k % 2] += v[k] * sign;
        }
        // Every line reaches every other one, no energy is lost.
        let mut step = 1;
        while step < N {
            let mut a = 0;
            while a < N {
                for k in a..a + step {
                    (v[k], v[k + step]) = (v[k] + v[k + step], v[k] - v[k + step]);
                }
                a += 2 * step;
            }
            step *= 2;
        }
        for k in 0..N {
            self.lines[k].push(v[k] + 0.42 * feed[k % 2]);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_echo_fades_as_long_as_asked_and_then_sleeps() {
        for rate in [44_100.0f32, 96_000.0] {
            for decay in [0.8f32, 2.4] {
                let mut h = Hall::new(rate);
                let w = Walls { size: 1.0, decay, predelay: 0.0, damp: 20_000.0, low: 10.0, early: 0.0 };
                let n = (rate * (2.5 * decay + 1.0)) as usize;
                let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
                (l[0], r[0]) = (1.0, 1.0);
                for (l, r) in l.chunks_mut(32).zip(r.chunks_mut(32)) {
                    h.add(l, r, 0.0, 1.0, &w);
                }
                let energy = |a: f32| -> f32 { l[(a * rate) as usize..((a + 0.12) * rate) as usize].iter().map(|x| x * x).sum() };
                let slope = 10.0 * (energy(0.2) / energy(0.2 + decay * 0.5)).log10() / (decay * 0.5);
                assert!((60.0 / slope / decay - 1.0).abs() < 0.3, "{rate} {decay}: {}", 60.0 / slope);
                assert!(!h.awake, "it never sleeps");
            }
        }
    }
}
