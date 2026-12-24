//! Noises of old machines and of the world outside, calculated from a few ingredients.

use crate::kit::Drift;
use wright_core::SLICE;
use wright_dsp::osc::sine;
use wright_dsp::{Pole, Rng, corner, db, mix};

#[derive(Clone, Copy, Debug)]
pub enum Part {
    /// Hiss between two corners: low, high, level in dB, swells per second, depth of them in dB.
    Air(f32, f32, f32, f32, f32),
    /// Single pops: how many a second, lowest and highest pitch, ring in ms, level, how much they
    /// differ (0 all alike, 1 mostly tiny with a few loud ones).
    Pops(f32, f32, f32, f32, f32, f32),
    /// Mains or a motor: pitch, how bright (0 a sine, 1 a buzz), level.
    Hum(f32, f32, f32),
    /// Something that turns and knocks: turns a second, pitch, ring in ms, level.
    Wheel(f32, f32, f32, f32),
    /// A whistle that wanders: lowest and highest pitch, new pitches a second, level.
    Whistle(f32, f32, f32, f32),
    /// An insect: pitch, chirps a second, wing beats in each, level.
    Chirp(f32, f32, f32, f32),
}
use Part::*;

pub struct Kind {
    pub name: &'static str,
    parts: &'static [Part],
    /// Evens the kinds out to the same loudness, in dB.
    trim: f32,
}

const fn kind(name: &'static str, trim: f32, parts: &'static [Part]) -> Kind {
    Kind { name, parts, trim }
}

pub const KINDS: &[Kind] = &[
    kind(
        "Vinyl, well kept",
        5.0,
        &[Pops(4.0, 1500.0, 6000.0, 0.35, -8.0, 0.9), Air(30.0, 260.0, -30.0, 0.55, 3.0), Air(700.0, 9000.0, -44.0, 0.55, 3.0)],
    ),
    kind(
        "Vinyl, much played",
        4.0,
        &[
            Pops(38.0, 1200.0, 7000.0, 0.4, -10.0, 0.85),
            Pops(1.8, 300.0, 900.0, 1.5, -6.0, 0.5),
            Air(30.0, 260.0, -28.0, 0.55, 4.0),
            Air(700.0, 9000.0, -36.0, 0.55, 5.0),
        ],
    ),
    kind(
        "Shellac",
        6.0,
        &[Pops(150.0, 900.0, 4500.0, 0.5, -16.0, 0.6), Wheel(1.3, 90.0, 60.0, -18.0), Air(400.0, 5200.0, -22.0, 1.3, 5.0)],
    ),
    kind(
        "End of the groove",
        0.0,
        &[Wheel(0.5556, 420.0, 9.0, -8.0), Pops(9.0, 1500.0, 6000.0, 0.4, -14.0, 0.8), Air(30.0, 400.0, -26.0, 0.55, 5.0)],
    ),
    kind("Studio tape", -3.0, &[Air(500.0, 15_000.0, -18.0, 0.7, 0.6), Hum(50.0, 0.1, -46.0)]),
    kind("Cassette", 0.0, &[Air(1200.0, 9500.0, -18.0, 1.4, 1.6), Hum(100.0, 0.35, -42.0), Air(30.0, 160.0, -34.0, 3.0, 4.0)]),
    kind("Tape with motor", 0.0, &[Air(400.0, 11_000.0, -20.0, 0.8, 1.0), Hum(24.7, 0.5, -26.0), Wheel(3.1, 210.0, 12.0, -30.0)]),
    kind("Video tape", -2.0, &[Air(2500.0, 12_000.0, -18.0, 0.4, 2.5), Hum(59.94, 0.8, -28.0), Pops(3.0, 2500.0, 8000.0, 2.0, -14.0, 0.6)]),
    kind(
        "Medium wave",
        3.0,
        &[Air(200.0, 4200.0, -18.0, 0.35, 9.0), Whistle(700.0, 1500.0, 0.25, -32.0), Pops(6.0, 400.0, 3000.0, 1.2, -10.0, 0.8)],
    ),
    kind(
        "Short wave",
        2.0,
        &[
            Air(300.0, 2800.0, -20.0, 0.6, 14.0),
            Whistle(500.0, 2600.0, 0.5, -24.0),
            Whistle(1500.0, 3200.0, 0.2, -32.0),
            Hum(97.0, 0.7, -36.0),
        ],
    ),
    kind(
        "Between two stations",
        1.0,
        &[Air(150.0, 6000.0, -16.0, 1.3, 6.0), Pops(60.0, 600.0, 5000.0, 0.6, -14.0, 0.5), Whistle(300.0, 900.0, 0.8, -34.0)],
    ),
    kind("Old television", -3.0, &[Air(300.0, 8000.0, -18.0, 0.0, 0.0), Hum(50.0, 0.9, -26.0), Whistle(9400.0, 9410.0, 0.1, -40.0)]),
    kind("Rain", 6.0, &[Pops(700.0, 1500.0, 9000.0, 1.0, -20.0, 0.6), Air(900.0, 10_000.0, -24.0, 0.2, 2.0)]),
    kind(
        "Rain on the window",
        5.0,
        &[Pops(55.0, 450.0, 2600.0, 5.0, -12.0, 0.7), Pops(260.0, 1800.0, 6000.0, 1.2, -26.0, 0.6), Air(150.0, 1500.0, -28.0, 0.25, 4.0)],
    ),
    kind("Wind", 9.0, &[Air(60.0, 480.0, -14.0, 0.35, 16.0), Whistle(420.0, 760.0, 0.6, -34.0), Air(400.0, 2200.0, -28.0, 0.5, 18.0)]),
    kind("Sea", 11.0, &[Air(60.0, 900.0, -16.0, 0.13, 14.0), Air(1200.0, 8000.0, -22.0, 0.16, 18.0)]),
    kind(
        "Fire",
        3.0,
        &[Pops(16.0, 500.0, 3800.0, 2.2, -8.0, 0.9), Pops(60.0, 1500.0, 7000.0, 0.5, -18.0, 0.8), Air(50.0, 420.0, -24.0, 0.8, 8.0)],
    ),
    kind(
        "Night with crickets",
        7.0,
        &[
            Chirp(4300.0, 2.1, 3.0, -20.0),
            Chirp(3850.0, 1.5, 4.0, -26.0),
            Chirp(5100.0, 2.7, 3.0, -32.0),
            Air(200.0, 3000.0, -36.0, 0.2, 4.0),
        ],
    ),
    kind("Film projector", 0.0, &[Wheel(24.0, 1900.0, 3.5, -12.0), Wheel(24.0, 260.0, 12.0, -14.0), Air(200.0, 4500.0, -28.0, 0.0, 0.0)]),
    kind(
        "Film, worn track",
        4.0,
        &[Pops(45.0, 700.0, 4000.0, 0.7, -12.0, 0.75), Hum(96.0, 0.6, -28.0), Air(200.0, 5000.0, -26.0, 0.9, 6.0)],
    ),
    kind("Mains, fifty", -11.0, &[Hum(50.0, 0.45, -10.0)]),
    kind("Mains, sixty", -11.0, &[Hum(60.0, 0.45, -10.0)]),
    kind("Neon tube", -11.0, &[Hum(100.0, 0.95, -14.0), Air(3000.0, 9000.0, -38.0, 0.0, 0.0), Pops(1.2, 1000.0, 5000.0, 1.0, -16.0, 0.7)]),
    kind("Fan", 0.0, &[Air(70.0, 900.0, -14.0, 0.0, 0.0), Hum(78.0, 0.25, -22.0), Air(900.0, 5000.0, -32.0, 0.0, 0.0)]),
    kind(
        "Night train",
        3.0,
        &[
            Wheel(1.15, 95.0, 45.0, -10.0),
            Wheel(2.3, 180.0, 25.0, -16.0),
            Air(40.0, 400.0, -18.0, 0.5, 4.0),
            Air(400.0, 2500.0, -34.0, 0.7, 8.0),
        ],
    ),
    kind("Street, far away", 11.0, &[Air(35.0, 260.0, -12.0, 0.22, 9.0), Air(300.0, 1800.0, -28.0, 0.15, 14.0)]),
    kind("Old computer", 0.0, &[Pops(24.0, 900.0, 1600.0, 9.0, -14.0, 0.3), Hum(120.0, 0.5, -24.0), Air(400.0, 6000.0, -28.0, 0.0, 0.0)]),
    kind(
        "From a satellite",
        -3.0,
        &[Whistle(600.0, 2400.0, 7.0, -18.0), Air(500.0, 5000.0, -28.0, 0.5, 6.0), Pops(8.0, 1800.0, 2400.0, 14.0, -20.0, 0.4)],
    ),
    kind("Bright noise", -10.0, &[Air(20.0, 20_000.0, -14.0, 0.0, 0.0)]),
    kind(
        "Even noise",
        0.0,
        &[Air(20.0, 300.0, -16.0, 0.0, 0.0), Air(300.0, 2400.0, -19.0, 0.0, 0.0), Air(2400.0, 20_000.0, -22.0, 0.0, 0.0)],
    ),
    kind("Deep noise", 6.0, &[Air(20.0, 220.0, -10.0, 0.0, 0.0)]),
];

pub const NAMES: &[&str] = &{
    let mut out = [""; KINDS.len()];
    let mut k = 0;
    while k < KINDS.len() {
        out[k] = KINDS[k].name;
        k += 1;
    }
    out
};

const VOICES: usize = 10;

/// A ringing pop: a sine that dies away, by two multiplications a sample.
#[derive(Clone, Copy, Debug, Default)]
struct Pop {
    a: f32,
    b: f32,
    y: (f32, f32),
    side: (f32, f32),
}

#[derive(Debug)]
struct State {
    low: [[Pole; 2]; 2],
    high: [[Pole; 2]; 2],
    swell: Drift,
    phase: f32,
    phase2: f32,
    pops: [Pop; VOICES],
    next: usize,
    glow: f32,
}

pub struct Noise {
    rate: f32,
    rng: Rng,
    parts: [State; 4],
    kind: usize,
    tone: [Pole; 2],
}

impl Noise {
    pub fn new(rate: f32) -> Self {
        let state = |k: u32| State {
            low: Default::default(),
            high: Default::default(),
            swell: Drift::new(20 + k),
            phase: 0.13 * k as f32,
            phase2: 0.0,
            pops: [Pop::default(); VOICES],
            next: 0,
            glow: 0.0,
        };
        Self { rate, rng: Rng::new(4711), parts: [state(0), state(1), state(2), state(3)], kind: 0, tone: Default::default() }
    }

    /// Adds nothing to what is there: `l` and `r` are filled. `tone` is dark at -1, thin at 1.
    pub fn fill(&mut self, kind: usize, tone: f32, l: &mut [f32], r: &mut [f32]) {
        l.fill(0.0);
        r.fill(0.0);
        let kind = kind.min(KINDS.len() - 1);
        if kind != self.kind {
            self.kind = kind;
            for p in &mut self.parts {
                p.pops = [Pop::default(); VOICES];
            }
        }
        let k = &KINDS[kind];
        for (part, state) in k.parts.iter().zip(&mut self.parts) {
            state.add(*part, k.trim, &mut self.rng, l, r, self.rate);
        }
        if tone.abs() > 0.02 {
            let c = corner(if tone < 0.0 { 16_000.0 * (5.0 * tone).exp2() } else { 60.0 * (5.5 * tone).exp2() }, self.rate);
            for (x, pole) in [l, r].into_iter().zip(&mut self.tone) {
                for v in x {
                    *v = if tone < 0.0 { pole.low(*v, c) } else { pole.high(*v, c) };
                }
            }
        }
    }
}

impl State {
    fn knock(&mut self, pitch: f32, ring_ms: f32, level: f32, side: f32, rate: f32) {
        let w = std::f32::consts::TAU * (pitch / rate).min(0.45);
        let fall = (-1000.0 / (ring_ms.max(0.05) * rate)).exp();
        let p = &mut self.pops[self.next];
        self.next = (self.next + 1) % VOICES;
        // Starts at zero and rises with the sine, so that nothing jumps.
        *p = Pop {
            a: 2.0 * fall * w.cos(),
            b: fall * fall,
            y: (level * w.sin(), 0.0),
            side: ((1.0 - side).min(1.0), (1.0 + side).min(1.0)),
        };
    }

    fn ring(&mut self, l: &mut [f32], r: &mut [f32]) {
        for p in &mut self.pops {
            if p.y.0.abs() + p.y.1.abs() < 1e-7 {
                continue;
            }
            for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                let y = p.y.0;
                p.y = (p.a * y - p.b * p.y.1, y);
                *l += y * p.side.0;
                *r += y * p.side.1;
            }
        }
    }

    fn add(&mut self, part: Part, trim: f32, rng: &mut Rng, l: &mut [f32], r: &mut [f32], rate: f32) {
        let n = l.len().min(SLICE);
        let now = n as f32 / rate;
        match part {
            Air(low, high, level, swells, depth) => {
                let goal = db(level + trim + if depth > 0.0 { depth * 0.5 * (self.swell.step(2.0 * swells * now) - 1.0) } else { 0.0 });
                let from = if self.glow == 0.0 { goal } else { self.glow };
                self.glow = goal;
                let (a, b) = (corner(low.min(rate * 0.45), rate), corner(high.min(rate * 0.45), rate));
                for (ear, x) in [l, r].into_iter().enumerate() {
                    for (i, v) in x.iter_mut().enumerate() {
                        let mut y = rng.both();
                        for k in 0..2 {
                            y = self.low[ear][k].low(y, b);
                        }
                        y = self.high[ear][0].high(y, a);
                        *v += 1.7 * y * mix(from, goal, i as f32 / n as f32);
                    }
                }
            }
            Pops(per, low, high, ms, level, differ) => {
                // Chance for this slice, one after the other for dense kinds.
                let mut left = per * now;
                while left > 0.0 {
                    if rng.unit() < left {
                        let loud = rng.unit().powf(1.0 + 5.0 * differ) + 0.05;
                        let pitch = low * (high / low).powf(rng.unit());
                        let side = 0.8 * rng.both();
                        let sign = if rng.both() > 0.0 { 1.0 } else { -1.0 };
                        self.knock(pitch, ms * (0.6 + 0.8 * rng.unit()), sign * loud * db(level + trim), side, rate);
                    }
                    left -= 1.0;
                }
                self.ring(l, r);
            }
            Hum(pitch, bright, level) => {
                let gain = db(level + trim);
                let step = pitch / rate;
                for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                    self.phase = (self.phase + step).fract();
                    let p = self.phase;
                    // The second partial is the strongest, as with rectified mains.
                    let soft = 0.7 * sine(p)
                        + 0.6 * sine((2.0 * p).fract())
                        + 0.25 * sine((3.0 * p + 0.2).fract())
                        + 0.16 * sine((5.0 * p + 0.4).fract());
                    // Short needles at every half wave.
                    let u = (2.0 * p).fract();
                    let buzz = (1.0 - u) * (1.0 - u) * (1.0 - u) * (1.0 - u) * 5.0 - 1.0;
                    let c = corner(200.0 + 6000.0 * bright * bright, rate);
                    let y = gain * mix(soft, self.low[0][0].low(buzz * (1.0 - 0.3 * soft), c), bright);
                    *l += y;
                    *r += y;
                }
            }
            Wheel(turns, pitch, ms, level) => {
                self.phase += turns * now;
                if self.phase >= 1.0 {
                    self.phase -= 1.0;
                    let g = db(level + trim) * (0.8 + 0.4 * rng.unit());
                    self.knock(pitch * (0.97 + 0.06 * rng.unit()), ms, g, 0.1 * rng.both(), rate);
                    self.knock(pitch * 2.7, ms * 0.4, g * 0.35, -0.1, rate);
                }
                self.ring(l, r);
            }
            Whistle(low, high, per, level) => {
                let s = 0.5 + 0.5 * self.swell.step(per * now);
                let step = low * (high / low).powf(s) / rate;
                let from = if self.phase2 == 0.0 { step } else { self.phase2 };
                self.phase2 = step;
                let gain = db(level + trim);
                for (i, (l, r)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
                    self.phase = (self.phase + mix(from, step, i as f32 / n as f32)).fract();
                    let y = gain * sine(self.phase);
                    *l += y;
                    *r += y;
                }
            }
            Chirp(pitch, per, beats, level) => {
                let gain = db(level + trim);
                let slow = 1.0 + 0.12 * self.swell.step(0.7 * now);
                for (l, r) in l.iter_mut().zip(r.iter_mut()) {
                    self.phase2 = (self.phase2 + per * slow / rate).fract();
                    self.phase = (self.phase + pitch * (1.0 + 0.012 * self.phase2) / rate).fract();
                    // Wings beat about 28 times a second, during the first part of each turn.
                    let long = beats / 28.0 * per;
                    let g = if self.phase2 < long {
                        let u = (self.phase2 / long * beats).fract();
                        (std::f32::consts::PI * u).sin().powi(2)
                    } else {
                        0.0
                    };
                    let y = gain * g * sine(self.phase);
                    *l += y * (1.0 - 0.5 * (pitch - 4300.0) / 1000.0).clamp(0.2, 1.0);
                    *r += y * (1.0 + 0.5 * (pitch - 4300.0) / 1000.0).clamp(0.2, 1.0);
                }
            }
        }
    }
}
