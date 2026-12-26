//! A tape machine: magnetising with memory, heads, speed and what lies between two tracks.

use crate::eq::{Band, HIGH_CUT};
use std::sync::Arc;
use wright_core::SLICE;
use wright_dsp::oversample::Oversampler;
use wright_dsp::store::Pool;
use wright_dsp::{Rng, corner, db, glide};

pub const SPEEDS: &[&str] = &["3¾", "7½", "15", "30"];
pub const TAPES: &[&str] = &["Early", "Classic", "Modern", "Cassette"];

/// What a kind of tape is made of: how much it can take, how wide its memory is, how soft the
/// corner, its own noise.
struct Coat {
    room: f64,
    memory: f64,
    soft: f64,
    hiss: f32,
}
const COATS: [Coat; 4] = [
    Coat { room: 0.80, memory: 0.42, soft: 0.34, hiss: -57.0 },
    Coat { room: 1.00, memory: 0.36, soft: 0.30, hiss: -62.0 },
    Coat { room: 1.45, memory: 0.34, soft: 0.27, hiss: -66.0 },
    Coat { room: 0.62, memory: 0.46, soft: 0.36, hiss: -53.0 },
];

/// The curve of a magnet without memory and its slope, as a table.
struct Magnet(Vec<(f64, f64)>);
static MAGNET: Pool<(), Magnet> = Pool::new();
const WIDE: f64 = 24.0;
const STEPS: usize = 6144;
impl Magnet {
    fn new() -> Self {
        Self(
            (0..=STEPS + 1)
                .map(|i| {
                    let x = -WIDE + 2.0 * WIDE * i as f64 / STEPS as f64;
                    if x.abs() < 0.01 {
                        return (x / 3.0, 1.0 / 3.0);
                    }
                    let c = 1.0 / x.tanh();
                    (c - 1.0 / x, 1.0 / (x * x) - c * c + 1.0)
                })
                .collect(),
        )
    }

    #[inline]
    fn at(&self, x: f64) -> (f64, f64) {
        let p = (x.clamp(-WIDE, WIDE) + WIDE) * (STEPS as f64 / (2.0 * WIDE));
        let k = (p as usize).min(STEPS);
        let t = p - k as f64;
        let (a, b) = (self.0[k], self.0[k + 1]);
        (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
    }
}

/// After Jiles and Atherton, "Theory of ferromagnetic hysteresis" (1986), in steps of the field
/// instead of steps of time, because the tape does not care how fast it is magnetised.
#[derive(Clone, Copy, Debug, Default)]
struct Track {
    field: f64,
    magnet: f64,
}

struct Steps {
    room: f64,
    soft: f64,
    memory: f64,
    /// Share that follows at once: the bias shakes the magnets loose.
    loose: f64,
}

impl Track {
    #[inline]
    fn slope(table: &Magnet, m: f64, h: f64, up: f64, s: &Steps) -> f64 {
        const PULL: f64 = 0.0016;
        let (l, d) = table.at((h + PULL * m) / s.soft);
        let miss = s.room * l - m;
        let stuck = if miss * up > 0.0 { (1.0 - s.loose) * miss / ((1.0 - s.loose) * up * s.memory - PULL * miss) } else { 0.0 };
        let free = s.loose * s.room / s.soft * d;
        (stuck + free) / (1.0 - PULL * free)
    }

    #[inline]
    fn tick(&mut self, table: &Magnet, h: f64, s: &Steps) -> f64 {
        let d = h - self.field;
        if d != 0.0 {
            let up = d.signum();
            let a = Self::slope(table, self.magnet, self.field, up, s) * d;
            let b = Self::slope(table, self.magnet + a, h, up, s) * d;
            self.magnet = (self.magnet + 0.5 * (a + b)).clamp(-s.room, s.room);
            self.field = h;
        }
        self.magnet
    }
}

pub struct Deck {
    table: Arc<Magnet>,
    fast: [Oversampler; 2],
    track: [Track; 2],
    before: Band,
    after: Band,
    bump: [Band; 2],
    top: [Band; 2],
    calm: [wright_dsp::Pole; 2],
    noise: [wright_dsp::Pole; 2],
    rng: Rng,
    loud: f32,
    /// Level the tape is at, for the needle.
    pub needle: f32,
}

pub struct Setting {
    pub speed: usize,
    pub tape: usize,
    /// Record level in dB.
    pub level: f32,
    /// Too little (-1) to too much (1) bias.
    pub bias: f32,
    pub bump: f32,
    /// Dirt and distance between tape and head, 0 to 1.
    pub dirt: f32,
    pub cross: f32,
    /// Hiss in dB on top of what the tape has, silent at -40.
    pub hiss: f32,
}

impl Deck {
    pub fn new(rate: f32) -> Self {
        let fast = || Oversampler::new(rate as f64, SLICE);
        Self {
            table: MAGNET.get((), Magnet::new),
            fast: [fast(), fast()],
            track: Default::default(),
            before: Band::default(),
            after: Band::default(),
            bump: Default::default(),
            top: Default::default(),
            calm: Default::default(),
            noise: Default::default(),
            rng: Rng::new(8),
            loud: 1.0,
            needle: 0.0,
        }
    }

    pub fn late(&self) -> usize {
        self.fast[0].latency()
    }

    pub fn run(&mut self, s: &Setting, l: &mut [f32], r: &mut [f32], rate: f32) {
        let n = l.len();
        let coat = &COATS[s.tape.min(3)];
        // Slow tape holds less treble: it gets more of it on the way in and saturates there.
        let ips = [3.75f32, 7.5, 15.0, 30.0][s.speed.min(3)];
        let lift = [9.0f32, 7.0, 4.5, 3.0][s.speed.min(3)];
        self.before.tune(3, 5500.0, lift, 0.7, rate);
        self.before.run(l, r);
        let cross = 0.22 * s.cross;
        // How loose the magnets are: the right bias lets the tape follow almost without memory.
        let loose = (0.86 + 0.13 * s.bias.min(0.0) * 3.2 + 0.09 * s.bias.max(0.0)).clamp(0.30, 0.97) as f64;
        let steps = Steps { room: coat.room, soft: coat.soft, memory: coat.memory, loose };
        // Slope of the magnet at rest, so that quiet music keeps its level.
        let slope = loose * coat.room / (3.0 * coat.soft);
        let gain = db(s.level) as f64;
        let mut loud = 0f32;
        for i in 0..n {
            (l[i], r[i]) = (l[i] + cross * r[i], r[i] + cross * l[i]);
        }
        for (ear, x) in [&mut *l, &mut *r].into_iter().enumerate() {
            let mut buf = [0f64; SLICE];
            for (b, v) in buf.iter_mut().zip(x.iter()) {
                *b = *v as f64 * gain * 0.62;
                loud = loud.max(b.abs() as f32);
            }
            let (table, track) = (&self.table, &mut self.track[ear]);
            self.fast[ear].process(&mut buf[..n], |fast| {
                for v in fast {
                    *v = track.tick(table, *v, &steps);
                }
            });
            let back = 1.0 / (slope * gain * 0.62);
            for (v, b) in x.iter_mut().zip(&buf) {
                // The heads hear only changes: nothing below a few hertz.
                *v = self.calm[ear].high((*b * back) as f32, corner(8.0, rate));
            }
        }
        self.needle += (loud - self.needle) * if loud > self.needle { glide(0.01, rate / n as f32) } else { glide(0.18, rate / n as f32) };
        // A tape that is full gives less back; half of that is evened out.
        let goal = db(0.42 * (s.level - 3.0).max(0.0));
        let from = self.loud;
        self.loud += (goal - self.loud) * glide(0.05, rate / n as f32);
        for i in 0..n {
            let g = from + (self.loud - from) * i as f32 / n as f32;
            l[i] *= g;
            r[i] *= g;
        }
        self.after.tune(3, 5500.0, -lift, 0.7, rate);
        self.after.run(l, r);
        // The head is as long as a deep wave: a hill, and a valley above it.
        let hill = [28.0f32, 45.0, 62.0, 105.0][s.speed.min(3)];
        if s.bump > 0.005 {
            self.bump[0].tune(1, hill, [2.6, 3.0, 2.6, 2.0][s.speed.min(3)] * 2.0 * s.bump, 1.0, rate);
            self.bump[0].run(l, r);
            self.bump[1].tune(1, hill * 2.3, -1.6 * s.bump, 1.3, rate);
            self.bump[1].run(l, r);
        }
        // Gap, thickness and distance take the treble; more of it on a slow tape, and with too
        // much bias. Too little bias leaves the treble too strong.
        let far = 1.0 + 5.0 * s.dirt * s.dirt;
        let end = (1750.0 * ips.powf(0.78) * [0.8, 1.0, 1.05, 0.72][s.tape.min(3)] / far * (-0.9 * s.bias.max(0.0)).exp2())
            .clamp(700.0, 0.46 * rate);
        self.top[0].tune(HIGH_CUT, end, 0.0, 0.56, rate);
        self.top[0].run(l, r);
        let tilt = -2.6 * s.bias - 3.0 * s.dirt;
        if tilt.abs() > 0.05 {
            self.top[1].tune(3, 7000.0, tilt, 0.6, rate);
            self.top[1].run(l, r);
        }
        if s.hiss > -39.5 {
            let g = db(coat.hiss + s.hiss + [6.0, 3.0, 0.0, -2.0][s.speed.min(3)]) * 2.2;
            let c = corner(end.min(12_000.0), rate);
            for (x, pole) in [l, r].into_iter().zip(&mut self.noise) {
                for v in x {
                    *v += g * pole.low(self.rng.both(), c);
                }
            }
        }
    }
}
