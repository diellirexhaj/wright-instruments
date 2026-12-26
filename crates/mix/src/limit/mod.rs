//! Limitwright: the last step of a master. A limiter that also holds the peaks between the
//! samples, a clipper before it, loudness against a target, and noise that hides the last bit.

mod face;
mod sounds;

use crate::kit::bs1770::{Meter, TruePeak};
use crate::kit::lag::{Lag, remember, remembered};
use crate::kit::limiter::{Limiter, MANNERS, Set};
use crate::kit::over::{Detour, Over};
use std::any::Any;
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Io, ORDER, SLICE, Shared, Spec, Values};
use wright_dsp::store::Later;
use wright_dsp::{Rng, db, glide, to_db};

pub const STYLES: &[&str] = &["Clear", "Punch", "Open", "Even", "Loud", "Dense", "Glue", "Safe"];

/// Name, loudness in LUFS, and highest true peak.
pub const TARGETS: [(&str, f32, f32); 9] = [
    ("Streaming", -14.0, -1.0),
    ("Streaming, soft", -16.0, -1.0),
    ("Streaming, loud", -11.0, -1.0),
    ("Broadcast Europe", -23.0, -1.0),
    ("Broadcast America", -24.0, -2.0),
    ("Podcast", -16.0, -1.5),
    ("Club", -8.0, -0.3),
    ("Disc", -9.0, -0.3),
    ("Film", -27.0, -2.0),
];

mod global {
    use super::STYLES;
    use wright_core::{Def, params};
    params! { P {
        "Limiter" {
            GAIN = Def::db("gain", "Gain", 0.0, 36.0, 0.0),
            CEILING = Def::db("ceiling", "Ceiling", -24.0, 0.0, -1.0),
            STYLE = Def::pick("style", "Style", STYLES, 0),
            BETWEEN = Def::switch("true_peak", "True peaks", true),
            LOOK = Def::secs("look", "Look ahead", 0.000_1, 0.005, 0.0015),
            ATTACK = Def::secs("attack", "Attack", 0.001, 1.0, 0.060),
            RELEASE = Def::secs("release", "Release", 0.005, 3.0, 0.250),
            LINK_FAST = Def::pct("link_fast", "Link, peaks", 0.75),
            LINK_SLOW = Def::pct("link_slow", "Link, slow part", 1.0)
        }
        "Before" {
            CENTRE = Def::switch("centre", "Centre the wave", false),
            CLIP = Def::switch("clip", "Clipper", false),
            CLIP_AT = Def::db("clip_at", "Clips above", 0.0, 12.0, 3.0),
            CLIP_SOFT = Def::pct("clip_soft", "Soft corner", 0.3),
            OVER = Def::pick("oversampling", "Inner rate", &["1x", "2x", "4x", "8x", "16x", "32x"], 2),
            KEY = Def::pick("key", "Listens to", &["This sound", "Second input"], 0)
        }
        "After" {
            BITS = Def::pick("bits", "Bits", &["All", "24", "20", "18", "16", "12", "8"], 0),
            SHAPE = Def::pick("shape", "Noise", &["Even", "Gentle", "Strong", "Strongest"], 0)
        }
        "Listening" {
            UNITY = Def::switch("unity", "As loud as before", false).personal(),
            DELTA = Def::switch("delta", "Only what is taken", false).personal(),
            TARGET = Def::pick("target", "Target", &["Streaming", "Streaming, soft", "Streaming, loud", "Broadcast Europe", "Broadcast America", "Podcast", "Club", "Disc", "Film"], 0).personal(),
            SCALE = Def::pick("scale", "Scale", &["Full scale", "K-12", "K-14", "K-20", "Loudness"], 0).personal(),
            SPEED = Def::pick("speed", "Time", &["5 s", "10 s", "20 s", "60 s"], 1).personal()
        }
    } }
}
pub use global::P;

pub const DEFS: &[Def] = &global::DEFS;

pub mod cell {
    pub const COLUMNS: usize = 440;
    pub const LESS: usize = 0;
    pub const OUT: usize = COLUMNS;
    pub const LOUD: usize = 2 * COLUMNS;
    pub const HEAD: usize = 3 * COLUMNS;
    pub const NOW_L: usize = HEAD + 1;
    pub const NOW_R: usize = HEAD + 2;
    pub const PEAK_L: usize = HEAD + 3;
    pub const PEAK_R: usize = HEAD + 4;
    pub const RMS: usize = HEAD + 5;
    pub const MOMENT: usize = HEAD + 6;
    pub const SHORT: usize = HEAD + 7;
    pub const WHOLE: usize = HEAD + 8;
    pub const RANGE: usize = HEAD + 9;
    pub const TOP: usize = HEAD + 10;
    pub const MOST_LESS: usize = HEAD + 11;
    pub const TIME: usize = HEAD + 12;
    pub const MOST_SHORT: usize = HEAD + 13;
    pub const NEED: usize = HEAD + 14;
    pub const TOLD: usize = HEAD + 15;
    pub const RATE: usize = HEAD + 16;
    pub const CLIPPED: usize = HEAD + 17;
    pub const SIDE_ON: usize = HEAD + 18;
    /// From the window: starts the measurement again when it changes.
    pub const AGAIN: usize = HEAD + 19;
}

pub const SPEC: Spec = Spec {
    name: "Limitwright",
    id: "limitwright",
    tagline: "Mastering limiter for true peaks, with a clipper, loudness targets and noise shaping",
    family: wright_core::Family::Effect,
    side: true,
    size: (1080.0, 580.0),
    theme: Theme::new(0x050506, 0x0c0c0e, 0xece7dc, 0xffa51f)
        .second(0xffd98a)
        .dim(0x77726a)
        .line(0x26241f)
        .glass(0x000000)
        .knob(Knob::Glass, 0x1a1a1d)
        .faces(Face::Light, Face::Light)
        .round(2.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Limit::new(rate, shared)),
    heavy: Some(|order, shared, _| {
        remember(shared, &[order[0]]);
        Box::new(())
    }),
    face: face::draw,
    ..Spec::BASE
};

/// The default inner rate, counted from there so that an untouched plugin remembers nothing.
const USUAL: usize = 2;

/// The clipper: straight up to a corner, then round, then flat. `soft` from 0 to 1.
#[inline]
pub fn clip(x: f32, top: f32, soft: f32) -> f32 {
    let u = x.abs() / top;
    let w = 0.02 + 0.6 * soft;
    let y = if u <= 1.0 - w {
        u
    } else if u >= 1.0 + w {
        1.0
    } else {
        u - (u - 1.0 + w).powi(2) / (4.0 * w)
    };
    (y * top).copysign(x)
}

/// Rounds to a number of bits, with noise that hides the steps and a filter that pushes it to
/// where the ear hears least.
struct Rounding {
    rng: Rng,
    past: [[f32; 9]; 2],
}

/// Weights of the last errors. Published filters for 44.1 kHz; higher rates have so much room
/// above the ear that a simple slope does the same.
const FILTERS: [[f32; 9]; 5] = [
    [0.0; 9],
    [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [2.033, -2.165, 1.959, -1.590, 0.6149, 0.0, 0.0, 0.0, 0.0],
    [2.412, -3.370, 3.937, -4.174, 3.353, -2.205, 1.281, -0.569, 0.0847],
    [2.0, -1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
];

impl Rounding {
    #[inline]
    fn tick(&mut self, x: f32, c: usize, step: f32, filter: &[f32; 9]) -> f32 {
        let e = &mut self.past[c];
        let v = x - e.iter().zip(filter).map(|(e, k)| e * k).sum::<f32>();
        let noise = (self.rng.unit() - self.rng.unit()) * step;
        let y = ((v + noise) / step).round() * step;
        e.copy_within(0..8, 1);
        e[0] = (y - v).clamp(-4.0 * step, 4.0 * step);
        y
    }
}

pub struct Limit {
    rate: f32,
    lag: Lag,
    log2: usize,
    /// For the inner rate (size - 1).
    overs: Later<[Over; 2]>,
    detour: Detour,
    limiter: Limiter,
    rounding: Rounding,
    gain: f32,
    centre: [f32; 2],
    /// What came in, for listening to the difference.
    past: Vec<[f32; 2]>,
    at: usize,
    meter: Meter,
    peaks: [TruePeak; 2],
    top: f32,
    most: f32,
    again: f32,
    shown: [f32; 5],
    column: [f32; 2],
    filled: usize,
    head: usize,
}

impl Limit {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let [moved] = remembered::<1>(shared);
        let log2 = (USUAL as f32 + moved).clamp(0.0, 5.0) as usize;
        let longest = Limiter::latency(rate) + Over::latency(5).max(Over::latency(2)) + 64;
        shared.probe[cell::RATE].set(rate);
        for c in &shared.probe[cell::OUT..cell::HEAD] {
            c.set(-90.0);
        }
        for c in &shared.probe[cell::MOMENT..=cell::WHOLE] {
            c.set(-70.0);
        }
        shared.probe[cell::TOP].set(-90.0);
        shared.probe[cell::MOST_SHORT].set(-70.0);
        Self {
            rate,
            lag: Lag::new(Limiter::latency(rate) + Over::latency(log2)),
            log2,
            overs: Later::new(|k| std::array::from_fn(|_| Over::new(k - 1))),
            limiter: Limiter::new(rate),
            detour: Detour::default(),
            rounding: Rounding { rng: Rng::new(77), past: [[0.0; 9]; 2] },
            gain: f32::NAN,
            centre: [0.0; 2],
            past: vec![[0.0; 2]; longest],
            at: 0,
            meter: Meter::new(rate),
            peaks: [TruePeak::default(); 2],
            top: 0.0,
            most: 0.0,
            again: 0.0,
            shown: [0.0; 5],
            column: [0.0, 0.0],
            filled: 0,
            head: 0,
        }
    }
}

impl Engine for Limit {
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let slice = rate / n as f32;
        let over = v.pick(P::OVER).min(crate::kit::over::MOST);
        let mut order = [0.0; ORDER];
        order[0] = over as f32 - USUAL as f32;
        ctx.order(order);
        // The old one works on until the new one is there.
        self.overs.need(over + 1);
        let over = self.overs.size().max(1) - 1;
        if over != self.log2 {
            self.log2 = over;
            self.detour.restart();
        }
        let to = db(v[P::GAIN]);
        if self.gain.is_nan() {
            self.gain = to;
        }
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        let block = glide(1.0 / (std::f32::consts::TAU * 5.0), rate);
        let centre = v.on(P::CENTRE);
        for k in 0..n {
            self.gain += (to - self.gain) * 0.002;
            let mut x = [io.l[k] * self.gain, io.r[k] * self.gain];
            if centre {
                for (x, c) in x.iter_mut().zip(&mut self.centre) {
                    *c += (*x - *c) * block;
                    *x -= *c;
                }
            }
            (a[k], b[k]) = (x[0], x[1]);
        }

        // ---- clipper ----
        let ceiling = v[P::CEILING];
        let dry = (a, b);
        let mut clipped = 0f32;
        let work = v.on(P::CLIP).then(|| {
            let (top, soft) = (db(ceiling + v[P::CLIP_AT]), v[P::CLIP_SOFT]);
            let clipped = &mut clipped;
            move |a: &mut [f32], b: &mut [f32]| {
                for x in a.iter_mut().chain(b) {
                    let y = clip(*x, top, soft);
                    *clipped = clipped.max(x.abs() - y.abs());
                    *x = y;
                }
            }
        });
        if let Some(overs) = self.overs.get() {
            self.detour.run(overs, over, &mut a[..n], &mut b[..n], work);
        }

        // ---- limiter ----
        let mut buf = [[0f64; 2]; SLICE];
        let mut key = [[0f64; 2]; SLICE];
        for k in 0..n {
            buf[k] = [a[k] as f64, b[k] as f64];
            if let Some((l, r)) = io.side {
                key[k] = [(l[k] * self.gain) as f64, (r[k] * self.gain) as f64];
            }
        }
        let set = Set {
            manner: MANNERS[v.pick(P::STYLE).min(7)],
            ceiling,
            between: v.on(P::BETWEEN),
            ahead: v[P::LOOK],
            attack: v[P::ATTACK],
            release: v[P::RELEASE],
            link_fast: v[P::LINK_FAST],
            link_slow: v[P::LINK_SLOW],
        };
        let external = v.pick(P::KEY) == 1 && io.side.is_some();
        let least = self.limiter.run(&mut buf[..n], external.then_some(&key[..n]), &set);
        let need = Limiter::latency(rate) + Over::latency(over);
        self.lag.need(need);

        // ---- what one hears ----
        let (unity, delta) = (v.on(P::UNITY), v.on(P::DELTA));
        let bits = [0, 24, 20, 18, 16, 12, 8][v.pick(P::BITS).min(6)];
        let shape = match v.pick(P::SHAPE).min(3) {
            k if k > 1 && rate > 60_000.0 => 4,
            k => k,
        };
        let step = 2f32.powi(1 - bits);
        let size = self.past.len();
        let mut peak = [0f32; 2];
        let mut power = 0f32;
        let mut news = false;
        for k in 0..n {
            self.past[self.at] = [dry.0[k], dry.1[k]];
            let before = self.past[(self.at + size - need) % size];
            self.at = (self.at + 1) % size;
            let mut out = [buf[k][0] as f32, buf[k][1] as f32];
            for c in 0..2 {
                peak[c] = peak[c].max(self.peaks[c].push(out[c]));
                power += out[c] * out[c];
            }
            news |= self.meter.push(out[0] as f64, out[1] as f64);
            for c in 0..2 {
                if delta {
                    out[c] = before[c] - out[c];
                }
                if unity {
                    out[c] /= self.gain.max(1.0);
                } else if bits > 0 && !delta {
                    out[c] = self.rounding.tick(out[c], c, step, &FILTERS[shape]);
                }
            }
            buf[k] = [out[0].clamp(-60.0, 60.0) as f64, out[1].clamp(-60.0, 60.0) as f64];
        }
        self.lag.run(&mut buf[..n]);
        for k in 0..n {
            (io.l[k], io.r[k]) = (buf[k][0] as f32, buf[k][1] as f32);
        }

        // ---- the instruments ----
        let p = &ctx.shared.probe;
        let again = p[cell::AGAIN].get();
        if again != self.again {
            self.again = again;
            self.meter.reset();
            (self.top, self.most) = (0.0, 0.0);
        }
        let loudest = peak[0].max(peak[1]);
        self.top = self.top.max(loudest);
        let work = least[0].min(least[1]);
        self.most = self.most.min(work);
        let fall = glide(0.35, slice);
        for (s, x) in self.shown.iter_mut().zip([-least[0], -least[1]]) {
            *s = if x > *s { x } else { *s + (x - *s) * glide(0.12, slice) };
        }
        for c in 0..2 {
            let x = peak[c];
            let s = &mut self.shown[2 + c];
            *s = if x > *s { x } else { *s + (x - *s) * fall };
        }
        self.shown[4] += (power / (2 * n) as f32 - self.shown[4]) * glide(0.3, slice);
        self.column = [self.column[0].min(work), self.column[1].max(loudest)];
        self.filled += n;
        if self.filled as f32 >= [5.0, 10.0, 20.0, 60.0][v.pick(P::SPEED).min(3)] * rate / cell::COLUMNS as f32 {
            p[cell::LESS + self.head].set(-self.column[0]);
            p[cell::OUT + self.head].set(to_db(self.column[1].max(1e-5)));
            p[cell::LOUD + self.head].set(self.meter.short().max(self.meter.momentary() - 3.0));
            self.head = (self.head + 1) % cell::COLUMNS;
            p[cell::HEAD].set(self.head as f32);
            self.column = [0.0, 0.0];
            self.filled = 0;
        }
        for (i, x) in [
            (cell::NOW_L, self.shown[0]),
            (cell::NOW_R, self.shown[1]),
            (cell::PEAK_L, to_db(self.shown[2].max(1e-5))),
            (cell::PEAK_R, to_db(self.shown[3].max(1e-5))),
            (cell::RMS, 0.5 * to_db(self.shown[4].max(1e-10))),
            (cell::TOP, to_db(self.top.max(1e-5))),
            (cell::MOST_LESS, -self.most),
            (cell::NEED, self.lag.latency() as f32),
            (cell::TOLD, self.lag.told() as f32),
            (cell::CLIPPED, clipped),
            (cell::SIDE_ON, io.side.is_some() as u8 as f32),
        ] {
            p[i].set(x);
        }
        if news {
            let m = &self.meter;
            for (i, x) in [
                (cell::MOMENT, m.momentary()),
                (cell::SHORT, m.short()),
                (cell::WHOLE, m.integrated()),
                (cell::RANGE, m.range()),
                (cell::TIME, m.seconds),
                (cell::MOST_SHORT, m.most_short),
            ] {
                p[i].set(x);
            }
        }
    }

    fn latency(&self) -> usize {
        self.lag.latency()
    }

    fn receive(&mut self, _new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        None
    }
}
