//! What several keyboards need: doubling the rate for curves that bend, pedals, amps, cabinets
//! and a speaker that turns.

pub mod amp;
pub mod half;
pub mod pedals;
pub mod rotary;

use wright_dsp::{Pole, Rng, corner};

/// Short dull knocks of keys, felts and switches: noise through two poles that fades.
pub struct Thumps {
    all: [Thump; 12],
    next: usize,
    noise: Rng,
    rate: f32,
}

#[derive(Clone, Copy, Default)]
struct Thump {
    level: f32,
    colour: f32,
    fade: f32,
    side: f32,
    a: Pole,
    b: Pole,
}

impl Thumps {
    pub fn new(rate: f32) -> Self {
        Self { all: [Thump::default(); 12], next: 0, noise: Rng::new(17), rate }
    }

    /// `side` from -1 to 1 is the place, `colour` the upper corner in Hz.
    pub fn add(&mut self, level: f32, colour: f32, seconds: f32, side: f32) {
        if level > 1e-5 {
            let t = &mut self.all[self.next];
            *t = Thump { level, colour: corner(colour, self.rate), fade: (-1.0 / (seconds * self.rate)).exp(), side, a: t.a, b: t.b };
            self.next = (self.next + 1) % self.all.len();
        }
    }

    pub fn is_on(&self) -> bool {
        self.all.iter().any(|t| t.level > 1e-6)
    }

    pub fn clear(&mut self) {
        self.all = [Thump::default(); 12];
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        for t in &mut self.all {
            if t.level <= 1e-6 {
                continue;
            }
            let (a, b) = wright_dsp::pan(t.side);
            // Narrow noise is quieter; this keeps dull and bright knocks about equally strong.
            let up = (0.35 / t.colour).sqrt().min(9.0);
            for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                let x = t.b.low(t.a.low(self.noise.both() * t.level, t.colour), t.colour) * up;
                t.level *= t.fade;
                *l += x * a;
                *r += x * b;
            }
        }
    }
}

/// Turns the level of every built-in sound by its measured trim.
pub fn trimmed(mut all: Vec<wright_core::Preset>, level: usize, trims: &[(&str, f32)]) -> Vec<wright_core::Preset> {
    for p in &mut all {
        if let Some((_, db)) = trims.iter().find(|t| t.0 == p.name) {
            p.values.push((level, *db));
        }
    }
    all
}
