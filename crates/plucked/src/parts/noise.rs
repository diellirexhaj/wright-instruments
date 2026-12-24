//! The small noises around a string: skin on wound strings, a nail on wood, a string on a fret.

use wright_dsp::Rng;
use wright_dsp::svf::{Svf, Tune};

#[derive(Clone, Copy, Default)]
struct One {
    level: f32,
    t: f32,
    len: f32,
    freq: f32,
    hit: bool,
    filter: Svf,
}

pub struct Noises {
    rate: f32,
    all: [One; 5],
    next: usize,
    rng: Rng,
}

impl Noises {
    pub fn new(rate: f32, seed: u32) -> Self {
        Self { rate, all: Default::default(), next: 0, rng: Rng::new(seed) }
    }

    /// `hit` begins at once and dies away, otherwise it swells and fades like a rub.
    pub fn add(&mut self, level: f32, seconds: f32, freq: f32, hit: bool) {
        if level > 1e-4 {
            self.all[self.next] = One { level, t: 0.0, len: (seconds * self.rate).max(8.0), freq, hit, filter: Svf::default() };
            self.next = (self.next + 1) % self.all.len();
        }
    }

    /// Adds them to what the bridge feels and, with `share`, to what the coils hear.
    pub fn process(&mut self, wood: &mut [f32], coil: &mut [f32], share: f32) {
        for m in &mut self.all {
            if m.level <= 0.0 {
                continue;
            }
            let tune = Tune::q(m.freq.min(self.rate * 0.4), if m.hit { 0.9 } else { 2.5 }, self.rate);
            let rise = 2400.0 / self.rate;
            for (w, c) in wood.iter_mut().zip(coil.iter_mut()) {
                let t = m.t / m.len;
                let e = if m.hit { (-5.0 * t).exp() * (m.t * rise).min(1.0) } else { (std::f32::consts::PI * t.min(1.0)).sin() };
                let x = m.filter.tick(self.rng.both(), &tune).band * e * m.level * 2.5;
                *w += x;
                *c += share * x;
                m.t += 1.0;
            }
            if m.t >= m.len {
                m.level = 0.0;
            }
        }
    }
}
