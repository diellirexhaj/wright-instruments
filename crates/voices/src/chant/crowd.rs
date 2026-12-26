//! Hands that clap, and the crowd in the distance that nobody hears as single voices.

use crate::lanes::{loud, sine};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, glide, pan};

const HANDS: usize = 40;

#[derive(Clone, Copy, Default)]
struct Clap {
    left: f32,
    fall: f32,
    body: Svf,
    tune: Tune,
    at: (f32, f32),
}

/// What the window asks for.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub people: f32,
    /// Applause that goes on, and the murmur behind it.
    pub claps: f32,
    pub roar: f32,
    pub spread: f32,
}

pub struct Crowd {
    claps: [Clap; HANDS],
    turn: usize,
    /// Everybody claps once: how many are left, and how fast they come.
    once: (f32, f32),
    applause: f32,
    roar: f32,
    bands: [[Svf; 3]; 2],
    slow: [f32; 4],
    rng: Rng,
}

impl Default for Crowd {
    fn default() -> Self {
        Self {
            claps: [Clap::default(); HANDS],
            turn: 0,
            once: (0.0, 0.0),
            applause: 0.0,
            roar: 0.0,
            bands: Default::default(),
            slow: [0.0; 4],
            rng: Rng::new(71),
        }
    }
}

impl Crowd {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    pub fn is_quiet(&self) -> bool {
        self.applause < 1e-4 && self.roar < 1e-4 && self.once.0 <= 0.0 && self.claps.iter().all(|c| c.left < 1e-4)
    }

    /// Everybody claps once, not quite together.
    pub fn clap(&mut self, people: f32, level: f32, apart: f32, spread: f32, rate: f32) {
        let n = people.min(48.0);
        let over = 0.004 + 0.075 * apart;
        // The first hand is there at once.
        self.hand(level, spread, rate);
        self.once = (n - 1.0, n / over);
    }

    fn hand(&mut self, level: f32, spread: f32, rate: f32) {
        let r = &mut self.rng;
        let hollow = r.unit();
        let c = &mut self.claps[self.turn];
        self.turn = (self.turn + 1) % HANDS;
        // Flat hands are bright and short, hollow ones deep and round.
        c.tune = Tune::q(750.0 + 1900.0 * (1.0 - hollow) * (0.6 + 0.4 * r.unit()), 0.9 + 1.4 * hollow, rate);
        c.fall = (-1.0 / ((0.0032 + 0.0052 * r.unit()) * rate)).exp();
        let far = r.unit();
        c.left = level * (1.0 - 0.75 * far * far) * 3.2;
        c.at = pan(spread * r.both());
        c.body = Svf::default();
    }

    /// Adds `l.len()` samples. `hold` is how much applause and murmur is wanted now, 0 to 1.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], hold: f32, once: f32, s: &Set, rate: f32) {
        let n = l.len();
        let dt = n as f32 / rate;
        let rise = |now: f32, to: f32, up: f32, down: f32| now + (to - now) * glide(if to > now { up } else { down }, 1.0 / dt);
        self.applause = rise(self.applause, hold * s.claps, 0.08, 0.7);
        self.roar = rise(self.roar, hold * s.roar, 0.28, 0.9);
        let per_second = self.applause * (3.6 * s.people).min(700.0);
        let crowd = (12.0 / (12.0 + 0.6 * s.people)).sqrt();
        let mut due = per_second * dt;
        while self.rng.unit() < due {
            self.hand(0.30 * crowd * (0.35 + 0.65 * s.claps), s.spread, rate);
            due -= 1.0;
        }
        if self.once.0 > 0.0 {
            let mut due = self.once.1 * dt;
            while self.rng.unit() < due {
                self.hand(once * 0.42 * (4.0 / (4.0 + s.people.min(48.0))).sqrt(), s.spread, rate);
                self.once.0 -= 1.0;
                due -= 1.0;
            }
        }
        for c in self.claps.iter_mut().filter(|c| c.left > 1e-4) {
            for i in 0..n {
                let x = c.body.tick(self.rng.both() * c.left, &c.tune).band;
                c.left *= c.fall;
                l[i] += x * c.at.0;
                r[i] += x * c.at.1;
            }
        }
        if self.roar > 1e-4 {
            for (k, x) in self.slow.iter_mut().enumerate() {
                *x = (*x + dt * [0.21, 0.34, 1.7, 2.6][k]).fract();
            }
            let wave = sine(self.slow[0]) + 0.6 * sine(self.slow[1]);
            let tunes = [
                Tune::q(430.0 * (1.0 + 0.10 * wave), 1.1, rate),
                Tune::q(980.0 * (1.0 + 0.09 * sine(self.slow[1] + 0.3)), 1.6, rate),
                Tune::q(2500.0, 1.2, rate),
            ];
            let level = self.roar * 0.55 * loud(1.6 * wave + 1.1 * sine(self.slow[2]) * sine(self.slow[3]));
            for (side, buf) in [&mut *l, &mut *r].into_iter().enumerate() {
                for x in buf {
                    let white = self.rng.both() * level;
                    let b = &mut self.bands[side];
                    *x += b[0].tick(white, &tunes[0]).band
                        + 0.62 * b[1].tick(white, &tunes[1]).band
                        + 0.16 * b[2].tick(white, &tunes[2]).band;
                }
            }
            self.bands.iter_mut().flatten().for_each(Svf::settle);
        }
    }
}
