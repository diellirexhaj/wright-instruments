//! Opens up the highs: what is quiet there is lifted more than what is loud, so that a sound gets
//! brighter without getting sharper.

use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{db, glide, mix, span, to_db};

/// Places of both bands in Hz, and the most they are lifted in dB if nothing opens the quiet.
const PLACES: [f32; 2] = [4200.0, 11_000.0];
pub const STATIC: f32 = 12.0;

/// A highpass of first order that keeps its shape up to the highest octave.
#[derive(Clone, Copy, Debug, Default)]
struct Top {
    kept: f32,
}

impl Top {
    #[inline]
    fn high(&mut self, x: f32, k: f32) -> f32 {
        let v = (x - self.kept) * k;
        let low = v + self.kept;
        self.kept = low + v;
        x - low
    }
}

pub struct Air {
    rate: f32,
    bell: [Svf; 2],
    bell_tune: Tune,
    top: [Top; 2],
    top_k: f32,
    tuned: f32,
    /// Power of both bands and of everything, quick and slow.
    now: [f32; 3],
    usual: [f32; 2],
    heard: f32,
    amount: [f32; 2],
    quiet: f32,
    calm: f32,
    /// How many dB each band is lifted right now.
    pub lift: [f32; 2],
    gain: [f32; 2],
    count: u32,
}

impl Air {
    pub fn new(rate: f32) -> Self {
        let mut a = Self {
            rate,
            bell: Default::default(),
            bell_tune: Tune::q(PLACES[0], 0.7, rate),
            top: Default::default(),
            top_k: 0.5,
            tuned: f32::NAN,
            now: [0.0; 3],
            usual: [-60.0; 2],
            heard: 0.0,
            amount: [0.0; 2],
            quiet: 0.0,
            calm: 0.0,
            lift: [0.0; 2],
            gain: [0.0; 2],
            count: 0,
        };
        a.set(0.0, 0.0, 0.0, 0.0, 0.0);
        a
    }

    pub fn set(&mut self, mid: f32, high: f32, quiet: f32, semis: f32, calm: f32) {
        self.amount = [mid, high];
        self.quiet = quiet;
        self.calm = calm;
        if semis != self.tuned {
            self.tuned = semis;
            let r = 2f32.powf(semis / 12.0);
            self.bell_tune = Tune::q((PLACES[0] * r).min(self.rate * 0.4), 0.7, self.rate);
            let g = (std::f32::consts::PI * (PLACES[1] * r).min(self.rate * 0.42) / self.rate).tan();
            self.top_k = g / (1.0 + g);
        }
    }

    /// What has to be added.
    #[inline]
    pub fn tick(&mut self, x: [f32; 2]) -> [f32; 2] {
        // Both filters keep running, so that turning a knob up makes no click.
        let mid: [f32; 2] = std::array::from_fn(|c| self.bell[c].tick(x[c], &self.bell_tune).band);
        let high: [f32; 2] = std::array::from_fn(|c| self.top[c].high(x[c], self.top_k));
        for (p, y) in self.now.iter_mut().zip([mid, high, x]) {
            let power = 0.5 * (y[0] * y[0] + y[1] * y[1]);
            *p += (power - *p) * if power > *p { 0.012 } else { 0.0008 };
        }
        self.count += 1;
        if self.count >= 16 {
            self.count = 0;
            self.think();
        }
        let speed = 0.004;
        let mut out = [0f32; 2];
        for (b, y) in [mid, high].into_iter().enumerate() {
            let want = if self.lift[b] > 0.001 { db(self.lift[b]) - 1.0 } else { 0.0 };
            self.gain[b] += (want - self.gain[b]) * speed;
            if self.gain[b].abs() < 1e-6 {
                self.gain[b] = 0.0;
            }
            out[0] += y[0] * self.gain[b];
            out[1] += y[1] * self.gain[b];
        }
        out
    }

    fn think(&mut self) {
        let step = self.rate / 16.0;
        let all = 0.5 * to_db(self.now[2].max(1e-12));
        for b in 0..2 {
            let level = 0.5 * to_db(self.now[b].max(1e-12));
            if level > -84.0 {
                self.heard += 0.5 / step;
                self.usual[b] += (level - self.usual[b]) * glide(self.heard.min(2.0), step);
            }
            // Quieter than usual here: open it. Louder than usual: leave it.
            let opened = span(self.usual[b] - level, -8.0, 14.0, 0.0, 1.8);
            // An s has nearly all of its power up here.
            let sharp = span(level - all, -11.0, -5.0, 0.0, 1.0) * self.calm;
            let there = span(level, -96.0, -80.0, 0.0, 1.0);
            self.lift[b] = self.amount[b] * STATIC * mix(1.0, opened, self.quiet) * (1.0 - sharp) * mix(1.0, there, self.quiet);
        }
    }

    pub fn settle(&mut self) {
        self.bell.iter_mut().for_each(Svf::settle);
        self.top.iter_mut().filter(|t| t.kept.abs() < 1e-20).for_each(|t| t.kept = 0.0);
    }
}
