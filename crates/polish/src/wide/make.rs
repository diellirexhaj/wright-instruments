//! Makes sides out of a middle that has none. What it returns is meant for the difference of left
//! and right only: one side gets it, the other gets it upside down.

use super::turn::later;
use wright_dsp::delay::{Line, Smear};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, mix};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub amount: f32,
    pub kind: usize,
    pub size: f32,
    pub motion: f32,
    pub low: f32,
    pub high: f32,
    pub room: f32,
    pub room_size: f32,
}

const TAPS: usize = 28;
const WALLS: usize = 14;
/// Longest delay in seconds.
const FAR: f32 = 0.13;

pub struct Maker {
    rate: f32,
    line: Line,
    set: Settings,
    /// Place from 0 to 1 and weight of every pulse.
    pulses: [(f32, f32); TAPS],
    taps: [(usize, f32); TAPS],
    walls: [(f32, f32); WALLS],
    wall_taps: [(usize, f32); WALLS],
    smear: [Smear; 4],
    filters: [Svf; 2],
    tunes: [Tune; 2],
    dark: Pole,
    dark_low: Pole,
    phase: f32,
    /// Delay of the second kind, on its way to where it should be.
    apart: f32,
    grain: f32,
    /// Which kind sounds; a new one fades in.
    kind: usize,
    fade: f32,
}

impl Maker {
    pub fn new(rate: f32) -> Self {
        let mut rng = Rng::new(0x5eed);
        // One pulse in every part of the time, up or down by chance: noise with few points.
        let pulses = std::array::from_fn(|k| {
            let t = (k as f32 + 0.15 + 0.7 * rng.unit()) / TAPS as f32;
            (t, if rng.unit() < 0.5 { -1.0 } else { 1.0 } * (-2.2 * t).exp())
        });
        let walls = std::array::from_fn(|k| {
            let t = ((k as f32 + 0.2 + 0.6 * rng.unit()) / WALLS as f32).powf(1.3);
            (t, if rng.unit() < 0.5 { -1.0 } else { 1.0 } * (-1.6 * t).exp())
        });
        let far = |ms: f32| Smear::new((ms * 0.001 * rate).round());
        Self {
            rate,
            line: Line::new((FAR * rate) as usize + 8),
            set: Settings { amount: 0.0, kind: 0, size: -1.0, motion: 0.0, low: 0.0, high: 0.0, room: 0.0, room_size: -1.0 },
            pulses,
            taps: [(0, 0.0); TAPS],
            walls,
            wall_taps: [(0, 0.0); WALLS],
            smear: [far(1.31), far(2.17), far(3.73), far(5.91)],
            filters: Default::default(),
            tunes: [Tune::q(100.0, 0.707, rate); 2],
            dark: Pole::default(),
            dark_low: Pole::default(),
            phase: 0.0,
            apart: 0.02 * rate,
            grain: 0.0,
            kind: 0,
            fade: 1.0,
        }
    }

    pub fn set(&mut self, s: &Settings) {
        if *s == self.set {
            return;
        }
        if s.size != self.set.size {
            let long = self.rate * mix(0.006, 0.045, s.size);
            let whole: f32 = self.pulses.iter().map(|p| p.1 * p.1).sum::<f32>().sqrt();
            for (t, p) in self.taps.iter_mut().zip(&self.pulses) {
                *t = (1 + (p.0 * long) as usize, p.1 / whole);
            }
        }
        if s.room_size != self.set.room_size {
            let (first, long) = (self.rate * mix(0.004, 0.018, s.room_size), self.rate * mix(0.018, 0.11, s.room_size));
            let whole: f32 = self.walls.iter().map(|p| p.1 * p.1).sum::<f32>().sqrt();
            for (t, p) in self.wall_taps.iter_mut().zip(&self.walls) {
                *t = ((first + p.0 * long) as usize, p.1 / whole);
            }
        }
        self.tunes = [Tune::q(s.low, 0.707, self.rate), Tune::q(s.high.min(self.rate * 0.45), 0.707, self.rate)];
        if s.kind != self.set.kind {
            self.fade = 0.0;
        }
        self.kind = s.kind;
        self.set = *s;
    }

    #[inline]
    pub fn tick(&mut self, m: f32) -> f32 {
        let s = &self.set;
        self.line.push(m);
        if s.amount <= 0.0 && s.room <= 0.0 {
            return 0.0;
        }
        self.phase = (self.phase + 0.37 / self.rate).fract();
        let swing = (std::f32::consts::TAU * self.phase).sin() * s.motion;
        let ms = 0.001 * self.rate;
        let mut out = 0.0;
        if s.amount > 0.0 {
            let y = match self.kind {
                0 => {
                    let mut y = 0.0;
                    for (k, (at, w)) in self.taps.iter().enumerate() {
                        // With motion every other pulse breathes.
                        let g = if k & 1 == 0 { 1.0 + 0.8 * swing } else { 1.0 - 0.8 * swing };
                        y += self.line.at(*at) * w * g;
                    }
                    y
                }
                1 => {
                    // It rests on whole samples, where nothing of the highs is lost.
                    let want = ((1.0 + 27.0 * s.size) * ms).round();
                    self.apart += (want - self.apart) * 0.0015;
                    if (want - self.apart).abs() < 0.002 {
                        self.apart = want;
                    }
                    later(&self.line, self.apart + 1.2 * ms * swing)
                }
                2 => {
                    // Two copies, one a little higher and one a little lower.
                    let cents = mix(4.0, 28.0, s.size) * (1.0 + 0.5 * swing);
                    let step = 2f32.powf(cents / 1200.0) - 1.0;
                    let long = 24.0 * ms;
                    self.grain = (self.grain + step / long).fract();
                    let mut y = 0.0;
                    for k in 0..2 {
                        let t = (self.grain + 0.5 * k as f32).fract();
                        // Two windows whose powers add up to one.
                        let w = (std::f32::consts::PI * t).sin();
                        y += w * (self.line.curve(2.0 + 5.0 * ms + (1.0 - t) * long) - self.line.curve(2.0 + 9.0 * ms + t * long));
                    }
                    y * std::f32::consts::FRAC_1_SQRT_2
                }
                _ => {
                    let g = mix(0.35, 0.72, s.size);
                    let mut y = self.line.at((0.7 * ms) as usize);
                    for (k, a) in self.smear.iter_mut().enumerate() {
                        y = a.tick(y, if k & 1 == 0 { g } else { -g }, swing * 0.2 * ms);
                    }
                    y
                }
            };
            if self.fade < 1.0 {
                self.fade = (self.fade + 1.0 / (0.02 * self.rate)).min(1.0);
            }
            let mut y = y * s.amount * self.fade;
            if s.low > 21.0 {
                y = self.filters[0].tick(y, &self.tunes[0]).high;
            }
            if s.high < 19_900.0 {
                y = self.filters[1].tick(y, &self.tunes[1]).low;
            }
            out += y;
        }
        if s.room > 0.0 {
            let y: f32 = self.wall_taps.iter().map(|(at, w)| self.line.at(*at) * w).sum();
            // Walls swallow the highs, and deep notes have no direction.
            let y = self.dark.low(y, corner(mix(9000.0, 3500.0, s.room_size), self.rate));
            out += self.dark_low.high(y, corner(160.0, self.rate)) * s.room;
        }
        out
    }
}
