//! Deep notes for speakers that cannot play them. The ear hears a note that is not there if its
//! harmonics are, so they are made from it one by one, each as strong as wanted.

use crate::crest::Crest;
use crate::shelf::{Edge, Shelf};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{glide, span, to_db};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub amount: f32,
    pub freq: f32,
    pub color: f32,
    pub keep: f32,
    pub sub: f32,
    pub steady: f32,
}

/// Strengths of the second to the fifth harmonic; together they are as strong as the note.
pub fn weights(color: f32) -> [f32; 4] {
    let w = [1.0 - 0.45 * color, 0.45 + 0.35 * color, 0.12 + 0.60 * color, 0.03 + 0.55 * color];
    let all = w.iter().map(|x| x * x).sum::<f32>().sqrt();
    w.map(|x| x / all)
}

pub struct Bass {
    rate: f32,
    set: Settings,
    low: [Svf; 2],
    low_tune: [Tune; 2],
    clean: [Svf; 3],
    clean_tune: [Tune; 3],
    deep: [Svf; 2],
    deep_tune: [Tune; 2],
    shelf: [Shelf; 2],
    edge: Edge,
    weights: [f32; 4],
    crest: Crest,
    peak: f32,
    speed: [f32; 2],
    last: f32,
    falling: bool,
    sign: f32,
    amount: [f32; 3],
    /// How strong the harmonics and the octave below are.
    pub level: [f32; 2],
}

impl Bass {
    pub fn new(rate: f32) -> Self {
        let t = Tune::q(100.0, 0.7, rate);
        let mut b = Self {
            rate,
            set: Settings { amount: 0.0, freq: 0.0, color: 0.0, keep: 1.0, sub: 0.0, steady: 0.0 },
            low: Default::default(),
            low_tune: [t; 2],
            clean: Default::default(),
            clean_tune: [t; 3],
            deep: Default::default(),
            deep_tune: [t; 2],
            shelf: Default::default(),
            edge: Edge::new(100.0, rate),
            weights: [0.5; 4],
            crest: Crest::default(),
            peak: 0.0,
            speed: [glide(0.001, rate), glide(0.12, rate)],
            last: 0.0,
            falling: false,
            sign: 1.0,
            amount: [0.0, 0.0, 1.0],
            level: [0.0; 2],
        };
        b.set(&Settings { amount: 0.0, freq: 90.0, color: 0.4, keep: 1.0, sub: 0.0, steady: 0.0 });
        b
    }

    pub fn set(&mut self, s: &Settings) {
        if *s == self.set {
            return;
        }
        if s.freq != self.set.freq {
            let f = s.freq;
            // Two filters of second order that make one of fourth.
            let four = |f: f32| [Tune::q(f, 0.541_196, self.rate), Tune::q(f, 1.306_563, self.rate)];
            self.low_tune = four(f * 1.15);
            let high = four(f * 0.95);
            self.clean_tune = [high[0], high[1], Tune::q(f * 9.0, 0.6, self.rate)];
            self.deep_tune = four(f * 0.8);
            self.edge = Edge::new(f, self.rate);
        }
        self.weights = weights(s.color);
        self.set = *s;
    }

    /// What has to be added.
    #[inline]
    pub fn tick(&mut self, x: [f32; 2]) -> [f32; 2] {
        let s = &self.set;
        for (now, want) in self.amount.iter_mut().zip([s.amount, s.sub, s.keep]) {
            *now += (want - *now) * 0.002;
            if (want - *now).abs() < 1e-5 {
                *now = want;
            }
        }
        let [amount, sub, keep] = self.amount;
        let mut out = [0f32; 2];
        if keep < 1.0 {
            for c in 0..2 {
                out[c] = self.shelf[c].lows(x[c], &self.edge, keep) - x[c];
            }
        }
        if amount <= 0.0 && sub <= 0.0 {
            self.level = [0.0; 2];
            return out;
        }
        let low = self.low[0].tick(0.5 * (x[0] + x[1]), &self.low_tune[0]).low;
        let low = self.low[1].tick(low, &self.low_tune[1]).low;
        let a = low.abs();
        // Between two waves of the deepest note it stands still.
        let most = self.crest.tick(a, 1, (0.025 * self.rate) as u32);
        self.peak += (most - self.peak) * if most > self.peak { self.speed[0] } else { self.speed[1] };
        let u = (low / self.peak.max(1e-5)).clamp(-1.15, 1.15);
        // Quiet notes are lifted, so that all of them can be heard.
        let level = to_db(self.peak.max(1e-6));
        let strong = self.peak * wright_dsp::db((-14.0 - level) * 0.7 * s.steady) * span(level, -72.0, -58.0, 0.0, 1.0);
        let mut new = 0.0;
        if amount > 0.0 {
            let q = u * u;
            let w = &self.weights;
            // Every one of these turns a sine into exactly one harmonic.
            let sum = w[0] * (2.0 * q - 1.0)
                + w[1] * u * (4.0 * q - 3.0)
                + w[2] * (8.0 * q * (q - 1.0) + 1.0)
                + w[3] * u * ((16.0 * q - 20.0) * q + 5.0);
            let y = self.clean[0].tick(sum * strong, &self.clean_tune[0]).high;
            let y = self.clean[1].tick(y, &self.clean_tune[1]).high;
            let y = self.clean[2].tick(y, &self.clean_tune[2]).low * amount * amount * 2.0;
            self.level[0] = self.level[0].max(y.abs()) * 0.9999;
            new += y;
        }
        if sub > 0.0 {
            // Half the angle of a sine: a root that changes its sign whenever it touches zero.
            let up = u > self.last;
            if up && self.falling && u < -0.3 {
                self.sign = -self.sign;
            }
            self.falling = !up;
            self.last = u;
            let y = self.sign * (0.5 * (1.0 + u.clamp(-1.0, 1.0))).sqrt() * strong;
            let y = self.deep[0].tick(y, &self.deep_tune[0]).low;
            let y = self.deep[1].tick(y, &self.deep_tune[1]).low * sub * sub * 2.0;
            self.level[1] = self.level[1].max(y.abs()) * 0.9999;
            new += y;
        }
        out[0] += new;
        out[1] += new;
        out
    }

    pub fn settle(&mut self) {
        self.low.iter_mut().chain(&mut self.clean).chain(&mut self.deep).for_each(Svf::settle);
        self.shelf.iter_mut().for_each(Shelf::settle);
    }
}
