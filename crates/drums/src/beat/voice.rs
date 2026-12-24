//! The twenty ways in which a pad can make its sound. All of them are drawn from oscillators,
//! noise and filters at the moment of the hit.

use wright_dsp::osc::{pulse, saw, sine, triangle};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, mix, soft};

pub struct Model {
    pub name: &'static str,
    /// What the four free knobs do in this model.
    pub knobs: [&'static str; 4],
    /// Frequency with the tuning in the middle.
    pub base: f32,
    /// Shortest and longest time until it has fallen by 60 dB.
    pub time: (f32, f32),
    /// Brings all models to about the same loudness.
    pub loud: f32,
    /// Whether a melody can be heard on it.
    pub pitched: bool,
}

const fn m(name: &'static str, knobs: [&'static str; 4], base: f32, time: (f32, f32), loud: f32, pitched: bool) -> Model {
    Model { name, knobs, base, time, loud, pitched }
}

pub const MODELS: [Model; 20] = [
    m("Deep kick", ["Click", "Warmth", "Dust", "Drop"], 49.0, (0.15, 6.0), 0.95, true),
    m("Hard kick", ["Click", "Edge", "Dust", "Drop"], 55.0, (0.10, 1.6), 0.68, true),
    m("Digital kick", ["Punch", "Index", "Grit", "Drop"], 51.9, (0.10, 1.8), 0.75, true),
    m("Round snare", ["Snap", "Air", "Wires", "Drop"], 174.6, (0.06, 1.0), 0.80, false),
    m("Hard snare", ["Snap", "Air", "Wires", "Drop"], 185.0, (0.06, 1.2), 0.80, false),
    m("Clap", ["Hands", "Tone", "Room", "Spread"], 1100.0, (0.05, 1.6), 1.10, false),
    m("Rim", ["Knock", "Wood", "Dust", "Drop"], 455.0, (0.02, 0.5), 0.80, false),
    m("Tom", ["Knock", "Skin", "Breath", "Drop"], 110.0, (0.10, 3.0), 0.85, true),
    m("Hat", ["Tick", "Height", "Air", "Spread"], 205.3, (0.02, 2.5), 1.04, false),
    m("Digital hat", ["Tick", "Height", "Air", "Spread"], 2093.0, (0.02, 2.5), 0.56, false),
    m("Cymbal", ["Strike", "Height", "Air", "Spread"], 205.3, (0.30, 7.0), 1.20, false),
    m("Cowbell", ["Strike", "Tone", "Dust", "Interval"], 540.0, (0.05, 1.5), 0.68, true),
    m("Shaker", ["Swing", "Tone", "Grain", "Back"], 5200.0, (0.03, 0.8), 0.80, false),
    m("Two sines", ["Index", "Ratio", "Feedback", "Drop"], 130.8, (0.05, 5.0), 0.72, true),
    m("Zap", ["Curve", "Shape", "Dust", "Height"], 65.4, (0.05, 2.0), 0.65, true),
    m("Bar", ["Hardness", "Material", "Breath", "Stretch"], 261.6, (0.05, 6.0), 0.91, true),
    m("Noise", ["Rise", "Height", "Peak", "Sweep"], 1500.0, (0.04, 8.0), 1.35, false),
    m("Chip", ["Steps", "Width", "Hiss", "Drop"], 130.8, (0.04, 2.0), 0.54, true),
    m("Bass", ["Bite", "Filter", "Peak", "Under"], 65.4, (0.08, 4.0), 1.05, true),
    m("Mouth", ["Breath", "Vowel", "Rasp", "Turn"], 110.0, (0.08, 1.5), 1.80, true),
];
pub const NAMES: &[&str] = &{
    let mut out = [""; 20];
    let mut i = 0;
    while i < 20 {
        out[i] = MODELS[i].name;
        i += 1;
    }
    out
};
pub const DEEP: f32 = 0.0;
pub const HARD: f32 = 1.0;
pub const DIGITAL: f32 = 2.0;
pub const ROUND: f32 = 3.0;
pub const SNARE: f32 = 4.0;
pub const CLAP: f32 = 5.0;
pub const RIM: f32 = 6.0;
pub const TOM: f32 = 7.0;
pub const HAT: f32 = 8.0;
pub const GLASS: f32 = 9.0;
pub const CYMBAL: f32 = 10.0;
pub const COWBELL: f32 = 11.0;
pub const SHAKER: f32 = 12.0;
pub const FM: f32 = 13.0;
pub const ZAP: f32 = 14.0;
pub const BAR: f32 = 15.0;
pub const NOISE: f32 = 16.0;
pub const CHIP: f32 = 17.0;
pub const BASS: f32 = 18.0;
pub const MOUTH: f32 = 19.0;

/// Pitches of six squares that sound like struck metal together.
const METAL: [f32; 6] = [1.0, 1.4827, 1.8003, 2.5460, 2.6303, 3.8967];
/// Partials of struck things: wood, steel, glass, bell. Pitch and strength.
const BARS: [[(f32, f32); 6]; 4] = [
    [(1.0, 1.0), (3.93, 0.32), (9.2, 0.13), (16.3, 0.05), (24.0, 0.02), (33.0, 0.01)],
    [(1.0, 1.0), (2.756, 0.62), (5.404, 0.42), (8.933, 0.28), (13.34, 0.16), (18.6, 0.10)],
    [(1.0, 1.0), (2.32, 0.55), (4.25, 0.48), (6.63, 0.33), (9.38, 0.20), (12.5, 0.12)],
    [(0.5, 0.45), (1.0, 0.8), (1.19, 0.75), (1.5, 0.45), (2.0, 0.75), (2.66, 0.45)],
];
const VOWELS: [[f32; 3]; 5] =
    [[800.0, 1150.0, 2900.0], [400.0, 1700.0, 2600.0], [300.0, 2250.0, 3000.0], [450.0, 800.0, 2830.0], [325.0, 700.0, 2530.0]];

/// One hit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Set {
    pub model: usize,
    /// Semitones.
    pub tune: f32,
    pub decay: f32,
    pub punch: f32,
    pub colour: f32,
    pub noise: f32,
    pub bend: f32,
    pub fade: f32,
    pub vel: f32,
}

#[derive(Clone, Copy, Default)]
struct Tone {
    at: f32,
    step: f32,
    env: f32,
    keep: f32,
}

impl Tone {
    #[inline]
    fn tick(&mut self) -> f32 {
        self.at += self.step;
        self.at -= self.at.floor();
        self.env *= self.keep;
        sine(self.at) * self.env
    }
}

/// Factor for each sample that falls by 60 dB in `t60` seconds.
#[inline]
fn fall(t60: f32, rate: f32) -> f32 {
    (-6.907_755 / (t60.max(0.0005) * rate)).exp()
}

#[derive(Clone)]
pub struct Voice {
    rate: f32,
    rng: Rng,
    s: Set,
    f0: f32,
    t60: f32,
    /// Seconds since the hit.
    age: f32,
    wait: usize,
    ph: [f32; 6],
    e: [f32; 4],
    k: [f32; 4],
    tones: [Tone; 6],
    f: [Svf; 4],
    t: [Tune; 3],
    pole: [Pole; 3],
    held: f32,
    bits: u32,
    last: f32,
    pub alive: bool,
    out: f32,
    out_keep: f32,
}

impl Voice {
    pub fn new(rate: f32, seed: u32) -> Self {
        let t = Tune::q(1000.0, 0.7, rate);
        Self {
            rate,
            rng: Rng::new(seed),
            s: Set::default(),
            f0: 100.0,
            t60: 0.1,
            age: 0.0,
            wait: 0,
            ph: [0.0; 6],
            e: [0.0; 4],
            k: [0.0; 4],
            tones: [Tone::default(); 6],
            f: Default::default(),
            t: [t; 3],
            pole: Default::default(),
            held: 0.0,
            bits: 0x5a5a,
            last: 0.0,
            alive: false,
            out: 1.0,
            out_keep: 1.0,
        }
    }

    /// Fades out within a few milliseconds: the next hit of the same pad, or a choke.
    pub fn stop(&mut self, seconds: f32) {
        self.out_keep = fall(seconds, self.rate);
    }

    pub fn start(&mut self, s: &Set, wait: usize) {
        let rate = self.rate;
        let m = &MODELS[s.model.min(MODELS.len() - 1)];
        let s = Set { punch: (s.punch * (0.55 + 0.45 * s.vel)).min(1.0), colour: (s.colour * (0.85 + 0.15 * s.vel)).clamp(0.0, 1.0), ..*s };
        self.s = s;
        self.f0 = m.base * (s.tune / 12.0).exp2();
        self.t60 = m.time.0 * (m.time.1 / m.time.0).powf(s.decay.clamp(0.0, 1.0));
        let t60 = self.t60;
        self.age = 0.0;
        self.wait = wait;
        self.ph = [0.0; 6];
        self.f = Default::default();
        self.pole = Default::default();
        self.tones = [Tone::default(); 6];
        self.held = 0.0;
        self.last = 0.0;
        self.alive = true;
        self.out = 1.0;
        self.out_keep = 1.0;
        self.e = [1.0; 4];
        let times = |a: f32, b: f32, c: f32, d: f32| [fall(a, rate), fall(b, rate), fall(c, rate), fall(d, rate)];
        let q = |f: f32, q: f32| Tune::q(f, q, rate);
        let tone = |f: f32, level: f32, t60: f32| Tone {
            at: 0.0,
            step: if f < rate * 0.45 { f / rate } else { 0.0 },
            env: if f < rate * 0.45 { level } else { 0.0 },
            keep: fall(t60, rate),
        };
        let (f0, c, n, b, p) = (self.f0, s.colour, s.noise, s.bend, s.punch);
        self.k = match s.model {
            0 => times(t60, 0.045 + 0.05 * b, 0.004, 0.03 + 0.10 * n),
            1 => times(t60, 0.16, 0.030, 0.010),
            2 => times(t60, 0.10 + 0.10 * b, t60 * 0.5, 0.012),
            3 => {
                self.t[0] = q(700.0 + 5200.0 * c * c, 0.7);
                self.tones[0] = tone(f0, 0.62, 0.10 + 0.35 * t60.min(0.5));
                self.tones[1] = tone(f0 * 1.833, 0.42, 0.07 + 0.22 * t60.min(0.5));
                times(t60, 0.05, 0.012, 0.1)
            }
            4 => {
                self.t[0] = q(3200.0 * 4.4f32.powf(c), 0.7);
                self.t[1] = q(900.0 + 900.0 * c, 0.75);
                times(t60, 0.055, 0.010, 0.09 + 0.2 * t60.min(0.6))
            }
            5 => {
                self.t[0] = q(f0 * 0.75 * 3.0f32.powf(c), 1.7);
                self.t[1] = q(f0 * 1.9 * 2.2f32.powf(c), 0.9);
                self.t[2] = q(f0 * 0.5, 0.7);
                times(t60, 0.05, 0.02, 0.02)
            }
            6 => {
                self.tones[0] = tone(f0, 0.9 * (0.35 + 0.65 * c), t60);
                self.tones[1] = tone(f0 * 3.66, 0.75 * (1.0 - 0.7 * c), t60 * 0.55);
                self.tones[2] = tone(f0 * 2.21, 0.45, t60 * 0.7);
                times(t60, 0.02, 0.004, 0.008)
            }
            7 => {
                self.t[0] = q(f0 * 9.0, 0.6);
                times(t60, 0.09 + 0.10 * b, t60 * 0.45, t60 * 0.35 + 0.02)
            }
            8 => {
                self.t[0] = q(4600.0 * 2.0f32.powf(c), 1.1);
                self.t[1] = q(5200.0 * 2.0f32.powf(c), 0.75);
                times(t60, 0.018, 0.012, 0.1)
            }
            9 => {
                self.t[0] = q(3800.0 * 2.6f32.powf(c), 0.75);
                times(t60, 0.018, t60 * 0.5, 0.1)
            }
            10 => {
                self.t[0] = q(3300.0 * 1.6f32.powf(c), 1.2);
                self.t[1] = q(6000.0 * 1.6f32.powf(c), 0.7);
                times(t60, t60 * 0.45, 0.05, t60 * 0.8)
            }
            11 => {
                self.t[0] = q(f0 * (1.6 + 3.2 * c), 1.0);
                times(t60, 0.035, 0.006, 0.02)
            }
            12 => {
                self.t[0] = q(f0 * 0.6 * 3.4f32.powf(c), 0.9);
                self.t[1] = q(f0 * 0.45, 0.7);
                times(t60, 0.02, 0.02, 0.02)
            }
            13 => times(t60, 0.08, t60 * 0.35 + 0.02, 0.01),
            14 => times(t60, (0.05 + 0.6 * t60) * (1.3 - p), 0.01, t60 * 0.3),
            15 => {
                let at = c * 3.0;
                let (i, x) = ((at as usize).min(2), at - (at as usize).min(2) as f32);
                for k in 0..6 {
                    let (a, z) = (BARS[i][k], BARS[i + 1][k]);
                    let ratio = a.0 * (z.0 / a.0).powf(x);
                    let ratio = ratio.powf(0.8 + 0.4 * b);
                    // Hard mallets reach the high partials.
                    let reach = (-(ratio - 1.0).max(0.0) * (0.55 - 0.5 * p)).exp();
                    self.tones[k] = tone(f0 * ratio, mix(a.1, z.1, x) * reach * 0.6, t60 / (1.0 + 0.45 * (ratio - 1.0).max(0.0)));
                }
                self.t[0] = q(f0 * 5.0, 0.6);
                times(t60, 0.02, 0.003 + 0.01 * (1.0 - p), 0.05)
            }
            16 => times(t60, 0.3, 0.1, 0.1),
            17 => times(t60, 0.06 + 0.1 * t60, 0.01, 0.1),
            18 => times(t60, (0.05 + 0.5 * t60) * (1.2 - 0.7 * p), 0.004, 0.1),
            _ => times(t60, 0.05, 0.02, 0.03),
        };
    }

    /// Adds nothing: fills `out`. Returns whether anything sounds.
    // The shaker sets its own envelope, so that the shared one is thrown away there.
    #[allow(unused_assignments)]
    pub fn process(&mut self, out: &mut [f32]) -> bool {
        if !self.alive {
            return false;
        }
        let from = self.wait.min(out.len());
        self.wait -= from;
        out[..from].fill(0.0);
        let out = &mut out[from..];
        if out.is_empty() {
            return true;
        }
        let rate = self.rate;
        let s = self.s;
        let (p, c, n, b) = (s.punch, s.colour, s.noise, s.bend);
        let dt = 1.0 / rate;
        let f0 = self.f0;
        let [mut e0, mut e1, mut e2, mut e3] = self.e;
        let [k0, k1, k2, k3] = self.k;
        macro_rules! run {
            (|$t:ident| $body:expr) => {
                for x in out.iter_mut() {
                    let $t = self.age;
                    self.age += dt;
                    e0 *= k0;
                    e1 *= k1;
                    e2 *= k2;
                    e3 *= k3;
                    *x = $body;
                }
            };
        }
        /// Moves a phase on.
        #[inline]
        fn step(ph: &mut f32, d: f32) -> f32 {
            *ph += d;
            *ph -= ph.floor();
            *ph
        }
        match s.model {
            0 => {
                let lp = corner(1800.0, rate);
                let push = 1.0 + 9.0 * c * c;
                let calm = 1.0 / soft(push).max(0.4) * 0.92;
                run!(|_t| {
                    let f = f0 * (1.0 + (0.25 + 5.0 * b) * e1);
                    let body = sine(step(&mut self.ph[0], f * dt)) * e0;
                    let click = self.pole[0].low(e2 * 1.5 * p + self.rng.both() * n * 0.8 * e3, lp);
                    soft((body + click) * push) * calm
                });
            }
            1 => {
                let lp = corner(6500.0, rate);
                let hold = 0.018 + 0.02 * s.decay;
                run!(|t| {
                    if t < hold {
                        e0 = 1.0;
                    }
                    let f = f0 * (1.0 + (0.6 + 3.2 * b) * e1 + (3.0 + 13.0 * b) * e2);
                    let ph = step(&mut self.ph[0], f * dt);
                    let round = sine(ph);
                    let edge = soft(round * (1.0 + 5.0 * c)) * 1.05 + 0.12 * c * sine(ph * 3.0);
                    let click = self.pole[0].low((self.rng.both() * (0.5 * p + 0.5 * n) + 0.9 * p) * e3, lp);
                    mix(round, edge, c) * e0 + click * 0.75
                });
            }
            2 => {
                let ratio = 1.0 + (c * 4.0).round() * 0.5;
                run!(|_t| {
                    let f = f0 * (1.0 + (0.5 + 11.0 * b) * e1 * e1);
                    let ph = step(&mut self.ph[0], f * dt);
                    let m = step(&mut self.ph[1], f * ratio * dt);
                    let wild = self.rng.both() * n * n * 0.35 * e2;
                    let y = sine(ph + (0.04 + 0.55 * c) * e2 * sine(m) + wild);
                    soft(y * (1.0 + 7.0 * p * p) * e0.sqrt()) * e0.sqrt() + e3 * 0.5 * p
                });
            }
            3 => {
                run!(|_t| {
                    let bend = 1.0 + 1.2 * b * e1;
                    let mut body = 0.0;
                    for k in 0..2 {
                        let o = &mut self.tones[k];
                        o.at += o.step * (bend - 1.0);
                        body += o.tick();
                    }
                    let hiss = self.f[0].tick(self.rng.both(), &self.t[0]).high;
                    let hiss = self.pole[0].low(hiss, 0.75);
                    soft(body * (1.35 - 0.7 * n) + hiss * (1.1 * n * e0 + 0.9 * p * e2) + 0.35 * p * e2)
                });
            }
            4 => {
                run!(|_t| {
                    let f = f0 * (1.0 + (0.35 + 1.6 * b) * e1);
                    let a = triangle(step(&mut self.ph[0], f * dt) + 0.25 - (self.ph[0] + 0.25).floor());
                    let z = triangle(step(&mut self.ph[1], f * 1.51 * dt) + 0.25 - (self.ph[1] + 0.25).floor());
                    let white = self.rng.both();
                    let low = self.f[0].tick(white, &self.t[0]).low;
                    let tail = self.f[1].tick(low, &self.t[1]).high;
                    let body = (a * 0.62 + z * 0.38) * e3;
                    soft(body * (1.35 - 0.75 * n) + (low * 0.55 * e3 + tail * 1.0 * e0) * n * 1.25 + white * p * e2 * 0.9)
                });
            }
            5 => {
                let hands = 2 + (p * 4.0).round() as usize;
                let gap = 0.006 + 0.012 * b;
                let burst = fall(gap * 1.6, rate);
                let start = gap * hands as f32;
                run!(|t| {
                    // Each hand is a little saw of loudness, then the room answers.
                    let hand = (t / gap) as usize;
                    if hand < hands {
                        if self.held as usize != hand + 1 {
                            self.held = (hand + 1) as f32;
                            self.last = 0.75 + 0.25 * self.rng.unit();
                        }
                    } else if self.held < 90.0 {
                        self.held = 99.0;
                        self.last = 1.0;
                    }
                    if t < start {
                        e0 = 1.0;
                    }
                    self.last *= if self.held < 90.0 { burst } else { fall(0.055, rate) };
                    let white = self.rng.both();
                    let band = self.f[0].tick(white, &self.t[0]).band * 1.5 + self.f[1].tick(white, &self.t[1]).band * (0.25 + 0.5 * c);
                    let x = self.f[2].tick(band, &self.t[2]).high;
                    soft(x * (self.last + (0.10 + 0.55 * n) * if t < start { t / start } else { e0 }) * 1.5)
                });
            }
            6 => {
                run!(|_t| {
                    let mut y = 0.0;
                    let bend = 0.8 * b * e1;
                    for o in &mut self.tones[..3] {
                        o.at += o.step * bend;
                        y += o.tick();
                    }
                    let knock = (e2 * 1.2 + self.rng.both() * e3 * n * 0.9) * (0.25 + 0.75 * p);
                    soft((y + knock) * (1.0 + 2.5 * p))
                });
            }
            7 => {
                let lp = corner(f0 * 14.0, rate);
                run!(|_t| {
                    let f = f0 * (1.0 + (0.12 + 1.6 * b) * e1);
                    let y = sine(step(&mut self.ph[0], f * dt)) * e0
                        + (0.12 + 0.5 * c) * sine(step(&mut self.ph[1], f * 1.594 * dt)) * e2
                        + 0.35 * c * sine(step(&mut self.ph[2], f * 2.136 * dt)) * e2 * e2;
                    let air = self.f[0].tick(self.rng.both(), &self.t[0]);
                    let knock = self.pole[0].low((self.rng.both() * 0.8 + 0.8) * e1 * e1 * e1, lp);
                    soft(y * 0.95 + (air.band * 0.8 + air.low * 0.5) * n * 0.8 * e3 + knock * p * 1.1)
                });
            }
            8 | 10 => {
                let spread = 0.55 + 0.9 * b;
                let d: [f32; 6] = std::array::from_fn(|k| (f0 * METAL[k].powf(spread) * dt).min(0.45));
                let cymbal = s.model == 10;
                run!(|t| {
                    let mut metal = 0.0;
                    for k in 0..6 {
                        metal += pulse(step(&mut self.ph[k], d[k]), d[k], 0.5);
                    }
                    let x = metal * 0.22 * (1.0 - 0.75 * n) + self.rng.both() * n * 0.55;
                    let band = self.f[0].tick(x, &self.t[0]);
                    let top = self.f[1].tick(x, &self.t[1]).high;
                    if cymbal {
                        // The high part swells before it falls, the low one falls at once.
                        let swell = 1.0 - (1.0 - p) * (-t * 60.0).exp();
                        band.band * 0.9 * (e1 * 0.7 + 0.3 * e0)
                            + self.f[2].tick(top, &self.t[1]).high * e0 * swell * 1.5
                            + band.high * e2 * 0.8 * p
                    } else {
                        let high = self.f[2].tick(top + band.band * 0.35, &self.t[1]).high;
                        high * (e0 * 1.3 + 1.4 * p * e1)
                    }
                });
            }
            9 => {
                let d = [f0 * dt, f0 * (1.0 + 0.8944 * b.max(0.05)) * dt, f0 * (1.0 + 2.41 * b.max(0.05)) * dt];
                run!(|_t| {
                    let z = sine(step(&mut self.ph[2], d[2]));
                    let y = sine(step(&mut self.ph[1], d[1]) + 0.55 * z);
                    let x = sine(step(&mut self.ph[0], d[0]) + (0.35 + 0.5 * e2) * y);
                    let x = mix(x, self.rng.both() * 0.9, 0.85 * n);
                    let o = self.f[0].tick(x, &self.t[0]).high;
                    self.f[1].tick(o, &self.t[0]).high * (e0 + 1.1 * p * e1)
                });
            }
            11 => {
                let d = [f0 * dt, f0 * (1.25 + 0.46 * b) * dt];
                run!(|_t| {
                    let x = pulse(step(&mut self.ph[0], d[0]), d[0], 0.5)
                        + pulse(step(&mut self.ph[1], d[1]), d[1], 0.5) * 0.9
                        + self.rng.both() * n * 1.2 * e3;
                    let o = self.f[0].tick(x, &self.t[0]);
                    (o.band * 0.75 + o.low * 0.12) * (e0 * 0.75 + (0.35 + 1.2 * p) * e1)
                });
            }
            12 => {
                let up = 0.004 + 0.05 * p;
                let back = up * 1.4 + 0.05 + 0.08 * b;
                let grain = 1.0 - 0.93 * n;
                run!(|t| {
                    let shape = |t: f32| {
                        if t < 0.0 {
                            0.0
                        } else if t < up {
                            (t / up).powi(2)
                        } else {
                            (-(t - up) * 6.9 / self.t60).exp()
                        }
                    };
                    let env = shape(t) + 0.6 * b.min(0.7) / 0.7 * shape(t - back);
                    e0 = env.max(if t < back + up { 0.01 } else { 0.0 });
                    // Beads: few and loud, or so many that they are noise.
                    let bead = if self.rng.unit() < grain * grain { self.rng.both() * (1.0 / grain).min(5.0) } else { 0.0 };
                    let o = self.f[0].tick(bead, &self.t[0]);
                    self.f[1].tick(o.band * 1.1 + o.high * 0.25, &self.t[1]).high * env
                });
            }
            13 => {
                // Whole and half ratios sound in tune, the ones between like metal.
                const RATIOS: [f32; 9] = [0.5, 1.0, 1.41, 2.0, 2.76, 3.0, 3.53, 5.0, 7.07];
                let ratio = RATIOS[(c * 8.0).round() as usize % 9];
                let index = 0.02 + 1.1 * p * p;
                run!(|_t| {
                    let f = f0 * (1.0 + 3.0 * b * e1);
                    let m = sine(step(&mut self.ph[1], f * ratio * dt) + self.held * n * 0.28);
                    self.held = 0.5 * (self.held + m);
                    sine(step(&mut self.ph[0], f * dt) + index * e2 * m) * e0
                });
            }
            14 => {
                let far = 1.0 + 60.0 * b * b + 2.0 * b;
                run!(|_t| {
                    let f = (f0 * (1.0 + far * e1)).min(rate * 0.4);
                    let ph = step(&mut self.ph[0], f * dt);
                    let y = mix(sine(ph), pulse(ph, f * dt, 0.5) * 0.7, c);
                    (y + self.rng.both() * n * 0.6 * e3) * e0
                });
            }
            15 => {
                run!(|_t| {
                    let mut y = 0.0;
                    for o in &mut self.tones {
                        y += o.tick();
                    }
                    let air = self.f[0].tick(self.rng.both(), &self.t[0]).band;
                    y + self.rng.both() * e2 * p * 0.35 + air * n * (e3 * 0.8 + e0 * 0.10)
                });
            }
            16 => {
                let up = 0.001 + 1.5 * p * p * self.t60;
                let q = 0.05 + 0.9 * n;
                let way = (b - 0.5) * 9.0;
                let hz = f0 * 0.25 * 16.0f32.powf(c);
                run!(|t| {
                    let rise = (t / up).min(1.0);
                    if rise < 1.0 {
                        e0 = 1.0;
                    }
                    if (self.age * rate) as u32 % 8 == 0 || t == 0.0 {
                        let run = 1.0 - (-t / (0.25 * self.t60 + up)).exp();
                        self.t[0] = Tune::new((hz * (way * run).exp2()).clamp(40.0, rate * 0.42), q, rate);
                    }
                    let o = self.f[0].tick(self.rng.both(), &self.t[0]);
                    let y = mix(o.low, o.band * (1.0 + 3.0 * n), 0.4 + 0.6 * n);
                    y * rise * rise * e0
                });
            }
            17 => {
                let width = 0.5 - 0.42 * c;
                let steps = 1.0 + (p * 3.0).round();
                run!(|t| {
                    // A quick broken chord, as old game machines did it.
                    let which = ((t / 0.022) as usize) % steps as usize;
                    let up = [1.0, 1.5, 2.0, 1.2][which];
                    let f = f0 * up * (1.0 + 4.0 * b * e1);
                    let ph = step(&mut self.ph[0], f * dt);
                    let tone = pulse(ph, f * dt, width);
                    let clock = self.ph[1] + f * 16.0 * dt;
                    if clock >= 1.0 {
                        let bit = (self.bits ^ (self.bits >> 1)) & 1;
                        self.bits = (self.bits >> 1) | (bit << 14);
                        self.last = if self.bits & 1 == 1 { 1.0 } else { -1.0 };
                    }
                    self.ph[1] = clock.fract();
                    // The loudness moves in sixteen steps.
                    let level = (e0 * 15.0).ceil() / 15.0 * if e0 < 0.004 { 0.0 } else { 1.0 };
                    mix(tone, self.last, n) * level
                });
            }
            18 => {
                let open = 70.0 * 60.0f32.powf(c);
                run!(|t| {
                    let d = f0 * dt;
                    let ph = step(&mut self.ph[0], d);
                    let under = sine(step(&mut self.ph[1], d * 0.5));
                    let x = saw(ph, d) * 0.8;
                    if (self.age * rate) as u32 % 8 == 0 || t == 0.0 {
                        self.t[0] = Tune::new((open * (1.0 + (1.0 + 24.0 * p) * e1)).min(rate * 0.4), 0.15 + 0.78 * n, rate);
                        self.t[1] = Tune::q((open * (1.0 + (1.0 + 24.0 * p) * e1)).min(rate * 0.4), 0.7, rate);
                    }
                    let o = self.f[0].tick(x, &self.t[0]).low;
                    let o = self.f[1].tick(soft(o * 1.3), &self.t[1]).low;
                    let up = (t * 700.0).min(1.0);
                    soft((o * 1.1 + under * b * 0.9) * e0) * up
                });
            }
            _ => {
                run!(|t| {
                    let f = f0 * (1.0 + 0.25 * e1) * (1.0 + 0.06 * sine(t * 5.5) * (t * 3.0).min(1.0));
                    let d = f * dt;
                    let ph = step(&mut self.ph[0], d);
                    // Vocal folds: a saw that gets duller, rougher with rasp.
                    let folds = saw(ph, d) * (1.0 - n * 0.6 * if sine(self.ph[1]) > 0.0 { 1.0 } else { 0.0 });
                    step(&mut self.ph[1], d * 0.5);
                    let x = folds + self.rng.both() * (0.05 + 0.5 * n * n) + self.rng.both() * p * 1.6 * e3;
                    if (self.age * rate) as u32 % 16 == 0 || t == 0.0 {
                        let run = (t / (0.35 * self.t60)).min(1.0);
                        let at = (c * 4.0 + (b - 0.5) * 6.0 * run).clamp(0.0, 4.0);
                        let (i, y) = ((at as usize).min(3), at - (at as usize).min(3) as f32);
                        for k in 0..3 {
                            self.t[k] = Tune::q(VOWELS[i][k] * (VOWELS[i + 1][k] / VOWELS[i][k]).powf(y), [6.0, 9.0, 11.0][k], rate);
                        }
                    }
                    let y = self.f[0].tick(x, &self.t[0]).band
                        + self.f[1].tick(x, &self.t[1]).band * 0.7
                        + self.f[2].tick(x, &self.t[2]).band * 0.35;
                    y * e0 * (t * 250.0).min(1.0) * 1.6
                });
            }
        }
        // Tones that carry a model by themselves have their own envelopes.
        let ringing = self.tones.iter().fold(0f32, |m, t| m.max(t.env));
        self.e = [e0, e1, e2, e3];
        self.f.iter_mut().for_each(Svf::settle);
        let level = MODELS[s.model].loud;
        if s.fade > 0.003 {
            let up = 0.8 * s.fade * s.fade * self.t60.min(1.5) + 0.001;
            let n = out.len();
            for (i, x) in out.iter_mut().enumerate() {
                let t = self.age - (n - i) as f32 * dt;
                *x *= (t / up).clamp(0.0, 1.0);
            }
        }
        if self.out_keep < 1.0 {
            for x in out.iter_mut() {
                self.out *= self.out_keep;
                *x *= self.out;
            }
        }
        out.iter_mut().for_each(|x| *x *= level);
        self.alive = (e0 > 1e-4 || ringing > 1e-4) && self.out > 1e-4;
        true
    }
}
