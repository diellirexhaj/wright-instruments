//! Satwright: a furnace for sound. Up to six bands, each with its own way to bend the wave, its
//! own dynamics, feedback and tone; two filters, calculated bodies and a drawn rhythm of heat.

mod bodies;
mod face;
mod sounds;
pub mod styles;
#[cfg(test)]
mod tests;

use crate::eq::{Band, HIGH_CUT, KINDS, LOW_CUT};
use crate::fast::{Fast, Lanes, MOST};
use crate::kit::{Code, Convert, Match, Pad, balance, fuse};
use crate::long::Long;
use crate::shape::{Bender, Shape};
use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use styles::{NAMES, OWN, STYLES};
use wright_core::common::{BEATS, SYNC};
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::analyse::{Analyser, BANDS as SHOWN};
use wright_dsp::dynamics::Bands;
use wright_dsp::store::{Bin, Later};
use wright_dsp::{Pole, Rng, corner, db, glide, mix, to_db};

pub const SIDES: &[&str] = &["Both", "Middle", "Sides", "Left", "Right"];
pub const QUALITY: &[&str] = &["1x", "2x", "4x", "8x", "16x"];
pub const WHERE: &[&str] = &["Before", "After"];

params! { P {
    "All" {
        IN = Def::db("in", "Input", -24.0, 24.0, 0.0),
        COUNT = Def::whole("count", "Bands", 1.0, 6.0, 1.0),
        CUT1 = Def::hz("cut1", "Border 1", 30.0, 16_000.0, 110.0),
        CUT2 = Def::hz("cut2", "Border 2", 30.0, 16_000.0, 350.0),
        CUT3 = Def::hz("cut3", "Border 3", 30.0, 16_000.0, 1200.0),
        CUT4 = Def::hz("cut4", "Border 4", 30.0, 16_000.0, 3500.0),
        CUT5 = Def::hz("cut5", "Border 5", 30.0, 16_000.0, 8000.0),
        HEAT = Def::db("heat", "Heat", -24.0, 24.0, 0.0),
        MATCH = Def::switch("match", "Keep loudness", true),
        QUALITY_ = Def::pick("quality", "Clock", QUALITY, 2),
        MIX = Def::pct("mix", "Mix", 1.0),
        OUT = Def::db("out", "Output", -24.0, 24.0, 0.0)
    }
    "Band 1" {
        ON1 = Def::switch("b1_on", "Band 1", true),
        STYLE1 = Def::pick("b1_style", "Style 1", NAMES, 1),
        DRIVE1 = Def::db("b1_drive", "Drive 1", 0.0, 48.0, 6.0),
        BIAS1 = Def::both("b1_bias", "Bias 1", 0.0),
        DYN1 = Def::both("b1_dyn", "Dynamics 1", 0.0),
        BACK1 = Def::pct("b1_back", "Feedback 1", 0.0),
        PITCH1 = Def::hz("b1_pitch", "Feedback pitch 1", 40.0, 8000.0, 220.0),
        TONE1 = Def::both("b1_tone", "Tone 1", 0.0),
        MIX1 = Def::pct("b1_mix", "Mix 1", 1.0),
        LEVEL1 = Def::db("b1_level", "Level 1", -24.0, 12.0, 0.0),
        SIDE1 = Def::pick("b1_side", "Where 1", SIDES, 0),
        SOLO1 = Def::switch("b1_solo", "Listen 1", false).personal()
    }
    "Band 2" {
        ON2 = Def::switch("b2_on", "Band 2", true),
        STYLE2 = Def::pick("b2_style", "Style 2", NAMES, 1),
        DRIVE2 = Def::db("b2_drive", "Drive 2", 0.0, 48.0, 6.0),
        BIAS2 = Def::both("b2_bias", "Bias 2", 0.0),
        DYN2 = Def::both("b2_dyn", "Dynamics 2", 0.0),
        BACK2 = Def::pct("b2_back", "Feedback 2", 0.0),
        PITCH2 = Def::hz("b2_pitch", "Feedback pitch 2", 40.0, 8000.0, 220.0),
        TONE2 = Def::both("b2_tone", "Tone 2", 0.0),
        MIX2 = Def::pct("b2_mix", "Mix 2", 1.0),
        LEVEL2 = Def::db("b2_level", "Level 2", -24.0, 12.0, 0.0),
        SIDE2 = Def::pick("b2_side", "Where 2", SIDES, 0),
        SOLO2 = Def::switch("b2_solo", "Listen 2", false).personal()
    }
    "Band 3" {
        ON3 = Def::switch("b3_on", "Band 3", true),
        STYLE3 = Def::pick("b3_style", "Style 3", NAMES, 1),
        DRIVE3 = Def::db("b3_drive", "Drive 3", 0.0, 48.0, 6.0),
        BIAS3 = Def::both("b3_bias", "Bias 3", 0.0),
        DYN3 = Def::both("b3_dyn", "Dynamics 3", 0.0),
        BACK3 = Def::pct("b3_back", "Feedback 3", 0.0),
        PITCH3 = Def::hz("b3_pitch", "Feedback pitch 3", 40.0, 8000.0, 220.0),
        TONE3 = Def::both("b3_tone", "Tone 3", 0.0),
        MIX3 = Def::pct("b3_mix", "Mix 3", 1.0),
        LEVEL3 = Def::db("b3_level", "Level 3", -24.0, 12.0, 0.0),
        SIDE3 = Def::pick("b3_side", "Where 3", SIDES, 0),
        SOLO3 = Def::switch("b3_solo", "Listen 3", false).personal()
    }
    "Band 4" {
        ON4 = Def::switch("b4_on", "Band 4", true),
        STYLE4 = Def::pick("b4_style", "Style 4", NAMES, 1),
        DRIVE4 = Def::db("b4_drive", "Drive 4", 0.0, 48.0, 6.0),
        BIAS4 = Def::both("b4_bias", "Bias 4", 0.0),
        DYN4 = Def::both("b4_dyn", "Dynamics 4", 0.0),
        BACK4 = Def::pct("b4_back", "Feedback 4", 0.0),
        PITCH4 = Def::hz("b4_pitch", "Feedback pitch 4", 40.0, 8000.0, 220.0),
        TONE4 = Def::both("b4_tone", "Tone 4", 0.0),
        MIX4 = Def::pct("b4_mix", "Mix 4", 1.0),
        LEVEL4 = Def::db("b4_level", "Level 4", -24.0, 12.0, 0.0),
        SIDE4 = Def::pick("b4_side", "Where 4", SIDES, 0),
        SOLO4 = Def::switch("b4_solo", "Listen 4", false).personal()
    }
    "Band 5" {
        ON5 = Def::switch("b5_on", "Band 5", true),
        STYLE5 = Def::pick("b5_style", "Style 5", NAMES, 1),
        DRIVE5 = Def::db("b5_drive", "Drive 5", 0.0, 48.0, 6.0),
        BIAS5 = Def::both("b5_bias", "Bias 5", 0.0),
        DYN5 = Def::both("b5_dyn", "Dynamics 5", 0.0),
        BACK5 = Def::pct("b5_back", "Feedback 5", 0.0),
        PITCH5 = Def::hz("b5_pitch", "Feedback pitch 5", 40.0, 8000.0, 220.0),
        TONE5 = Def::both("b5_tone", "Tone 5", 0.0),
        MIX5 = Def::pct("b5_mix", "Mix 5", 1.0),
        LEVEL5 = Def::db("b5_level", "Level 5", -24.0, 12.0, 0.0),
        SIDE5 = Def::pick("b5_side", "Where 5", SIDES, 0),
        SOLO5 = Def::switch("b5_solo", "Listen 5", false).personal()
    }
    "Band 6" {
        ON6 = Def::switch("b6_on", "Band 6", true),
        STYLE6 = Def::pick("b6_style", "Style 6", NAMES, 1),
        DRIVE6 = Def::db("b6_drive", "Drive 6", 0.0, 48.0, 6.0),
        BIAS6 = Def::both("b6_bias", "Bias 6", 0.0),
        DYN6 = Def::both("b6_dyn", "Dynamics 6", 0.0),
        BACK6 = Def::pct("b6_back", "Feedback 6", 0.0),
        PITCH6 = Def::hz("b6_pitch", "Feedback pitch 6", 40.0, 8000.0, 220.0),
        TONE6 = Def::both("b6_tone", "Tone 6", 0.0),
        MIX6 = Def::pct("b6_mix", "Mix 6", 1.0),
        LEVEL6 = Def::db("b6_level", "Level 6", -24.0, 12.0, 0.0),
        SIDE6 = Def::pick("b6_side", "Where 6", SIDES, 0),
        SOLO6 = Def::switch("b6_solo", "Listen 6", false).personal()
    }
    "Filters" {
        F1_KIND = Def::pick("f1_kind", "Filter 1", KINDS, 0),
        F1_FREQ = Def::hz("f1_freq", "Filter 1 pitch", 20.0, 20_000.0, 200.0),
        F1_GAIN = Def::db("f1_gain", "Filter 1 gain", -24.0, 24.0, 6.0),
        F1_Q = Def::num("f1_q", "Filter 1 width", 0.3, 12.0, 0.9, Unit::None).curved(wright_core::Curve::Log),
        F1_AT = Def::pick("f1_at", "Filter 1 comes", WHERE, 0),
        F2_KIND = Def::pick("f2_kind", "Filter 2", KINDS, 0),
        F2_FREQ = Def::hz("f2_freq", "Filter 2 pitch", 20.0, 20_000.0, 6000.0),
        F2_GAIN = Def::db("f2_gain", "Filter 2 gain", -24.0, 24.0, -6.0),
        F2_Q = Def::num("f2_q", "Filter 2 width", 0.3, 12.0, 0.9, Unit::None).curved(wright_core::Curve::Log),
        F2_AT = Def::pick("f2_at", "Filter 2 comes", WHERE, 1)
    }
    "Body" {
        BODY = Def::pick("body", "Body", bodies::NAMES, 0),
        BODY_SIZE = Def::num("body_size", "Body size", 0.5, 2.0, 1.0, Unit::Percent).curved(wright_core::Curve::Log),
        BODY_MIX = Def::pct("body_mix", "Body mix", 1.0)
    }
    "Rhythm" {
        PULSE = Def::both("pulse", "Rhythm of heat", 0.0),
        PULSE_SYNC = Def::pick("pulse_sync", "One step", SYNC, 10),
        PULSE_TIME = Def::secs("pulse_time", "Step free", 0.03, 2.0, 0.125),
        PULSE_GLIDE = Def::pct("pulse_glide", "Step glide", 0.25)
    }
} }

pub const BANDS: usize = 6;
/// Values that each band has.
pub const FIELDS: usize = 12;
/// Steps of the drawn rhythm.
pub const STEPS: usize = 16;
pub const PULSES: &str = "rhythm";
/// Points of a drawn curve, from -1 to 1; the table holds one curve for each band.
pub const POINTS: usize = 33;
pub const CURVES: &str = "curves";

/// The value of a band that stands at the place of `first`, one of the values of band 1.
#[inline]
pub fn of(first: P, band: usize) -> usize {
    first as usize + band * FIELDS
}

/// The curve one finds before drawing: a rise, a ledge, and another rise, which is unlike the
/// other styles and shows what drawing can do.
fn first_point(k: usize) -> f32 {
    let x = (k % POINTS) as f32 / (POINTS - 1) as f32 * 2.0 - 1.0;
    let far = x.abs();
    let y = if far < 0.25 {
        2.0 * far
    } else if far < 0.55 {
        0.5 + 0.1 * (far - 0.25)
    } else {
        0.53 + 0.42 * ((far - 0.55) / 0.45).sqrt()
    };
    x.signum() * y
}

pub fn first_curves() -> Vec<f32> {
    (0..BANDS * POINTS).map(first_point).collect()
}

pub fn first_steps() -> Vec<f32> {
    vec![0.0; STEPS]
}

/// A drawn curve between its points. It stays at its ends beyond them.
pub fn drawn(points: &[f32], x: f64) -> f64 {
    let p = ((x + 1.0) * 0.5 * (POINTS - 1) as f64).clamp(0.0, (POINTS - 1) as f64 - 1e-9);
    let k = p as usize;
    let t = p - k as f64;
    let (a, b) = (points[k] as f64, points[k + 1] as f64);
    a + (b - a) * t
}

/// Name and look of the engine.
pub const SPEC: Spec = Spec {
    name: "Satwright",
    id: "satwright",
    tagline: "A furnace for sound: six bands, forty-four ways to melt them",
    family: Family::Effect,
    size: (1100.0, 640.0),
    theme: Theme::new(0x0d0a09, 0x191210, 0xf6dcc0, 0xff6a1a)
        .second(0xffc24a)
        .dim(0x9a7a66)
        .line(0x3a2820)
        .glass(0x070404)
        .knob(Knob::Lamps, 0x241a17)
        .surface(Surface::Flat)
        .faces(Face::Sans, Face::Sans)
        .round(5.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Sat::new(rate)),
    heavy: Some(|order, _, rate| Box::new(bodies::build(order, rate)) as Box<dyn Any + Send>),
    face: face::draw,
    ..Spec::BASE
};

/// The longest way back in the loop of a band, in samples at the fast clock.
const FAR: usize = 4096 * MOST / 2;

/// One band.
struct Pot {
    /// This style is heard. Its curve is there, unless `swap` is 0.
    style: usize,
    swap: f32,
    eq: [Band; 4],
    tone: Band,
    env: f32,
    dynamics: f32,
    pre: f32,
    warm: Warm,
    shape: Later<Arc<Shape>>,
    /// The curve that the player has drawn.
    own: Later<Shape>,
    own_new: bool,
    /// What came out before, while some of it goes back in.
    ring: Later<Vec<[f32; 2]>>,
    calm: [Pole; 2],
    clock: Convert,
    contact: (f32, f32),
    even: Match,
    pad: Pad,
    level: f32,
    mix: f32,
    rng: Rng,
}

/// What a band remembers at the fast clock.
#[derive(Default)]
struct Warm {
    /// How far the loudness has pushed the bias, and the slow memory of the iron.
    sag: [f32; 2],
    iron: [f32; 2],
    bend: [Bender; 2],
    ring_at: usize,
    ring_low: [f32; 2],
}

impl Pot {
    fn new(k: usize, late: usize) -> Self {
        Self {
            style: usize::MAX,
            swap: 1.0,
            eq: Default::default(),
            tone: Band::default(),
            env: 0.0,
            dynamics: 0.0,
            pre: 1.0,
            warm: Warm::default(),
            shape: styles::shape(),
            own: Later::new(|_| Shape::new(|x| x.clamp(-1.0, 1.0))),
            own_new: true,
            ring: Later::new(|size| vec![[0.0; 2]; size]),
            calm: Default::default(),
            clock: Convert::default(),
            contact: (1.0, 1.0),
            even: Match::default(),
            pad: Pad::new(late),
            level: 1.0,
            mix: 1.0,
            rng: Rng::new(11 + k as u32),
        }
    }
}

/// The curve of a style, if it is there.
fn curve<'a>(style: usize, shape: &'a Later<Arc<Shape>>, own: &'a Later<Shape>) -> Option<&'a Shape> {
    if style == OWN { own.peek() } else { shape.peek().filter(|_| shape.size() == style + 1).map(|s| &**s) }
}

/// What the fast part of a band needs.
#[derive(Clone, Copy, Default)]
struct Melt {
    style: usize,
    bias: f32,
    sag: f32,
    memory: f32,
    back: f32,
    wait: usize,
    low: f32,
    quick: f32,
    slow: f32,
    iron: f32,
    /// Runs without the mean of two samples, because the clock is not raised.
    plain: bool,
    idle: bool,
}

struct Sat {
    rate: f32,
    split: Vec<[Bands; 2]>,
    count: usize,
    swap: f32,
    cuts: [f32; BANDS - 1],
    pots: Vec<Pot>,
    fast: [Fast; 3],
    dry: Pad,
    filters: [Band; 2],
    body: Option<Box<[Long; 2]>>,
    body_old: Option<Box<[Long; 2]>>,
    body_fade: f32,
    old_bodies: Bin<[Long; 2]>,
    changed: u32,
    curves: [f32; BANDS * POINTS],
    steps: [f32; STEPS],
    place: f32,
    pulse: f32,
    seen: [Later<Analyser>; 2],
    out: (f32, f32),
}

impl Sat {
    fn new(rate: f32) -> Self {
        let fast: [Fast; 3] = std::array::from_fn(|_| Fast::new());
        let late = fast[0].late();
        let first = [110.0, 350.0, 1200.0, 3500.0, 8000.0];
        let mut curves = [0f32; BANDS * POINTS];
        curves.copy_from_slice(&first_curves());
        Self {
            rate,
            split: (1..=BANDS).map(|n| [Bands::new(&first[..n - 1], rate), Bands::new(&first[..n - 1], rate)]).collect(),
            count: 0,
            swap: 1.0,
            cuts: first,
            pots: (0..BANDS).map(|k| Pot::new(k, late)).collect(),
            fast,
            dry: Pad::new(late),
            filters: Default::default(),
            body: None,
            body_old: None,
            body_fade: 1.0,
            old_bodies: Bin::new(),
            changed: u32::MAX,
            curves,
            steps: [0.0; STEPS],
            place: 0.0,
            pulse: 0.0,
            seen: [0, 1].map(|_| Later::new(move |_| Analyser::new(rate))),
            out: (1.0, 0.0),
        }
    }

    fn read_tables(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed == self.changed {
            return;
        }
        let mut curves = [0f32; BANDS * POINTS];
        for (k, c) in curves.iter_mut().enumerate() {
            *c = first_point(k);
        }
        let mut steps = [0f32; STEPS];
        if ctx.shared.copy(CURVES, &mut curves) && ctx.shared.copy(PULSES, &mut steps) {
            self.changed = changed;
            self.steps = steps;
            for (k, pot) in self.pots.iter_mut().enumerate() {
                let r = k * POINTS..(k + 1) * POINTS;
                if curves[r.clone()] != self.curves[r] {
                    pot.own_new = true;
                }
            }
            self.curves = curves;
        }
    }

    /// Middle and sides instead of left and right, or back.
    fn turn(a: &mut [f32], b: &mut [f32], g: f32) {
        for (x, y) in a.iter_mut().zip(b.iter_mut()) {
            (*x, *y) = (g * (*x + *y), g * (*x - *y));
        }
    }
}

impl Melt {
    #[inline(always)]
    fn tick(&self, shape: &Shape, ring: &[[f32; 2]], pot: &mut Warm, ear: usize, x: f32) -> f32 {
        let mut u = x;
        if self.back > 0.0 {
            let mask = ring.len() - 1;
            let old = ring[pot.ring_at.wrapping_sub(self.wait) & mask][ear];
            pot.ring_low[ear] += (old - pot.ring_low[ear]) * self.low;
            u += self.back * pot.ring_low[ear];
        }
        if self.sag > 0.0 {
            let far = u.abs().min(3.0);
            pot.sag[ear] += (far - pot.sag[ear]) * if far > pot.sag[ear] { self.quick } else { self.slow };
            u += self.sag * pot.sag[ear];
        }
        u += self.bias - self.memory * pot.iron[ear];
        let y = if self.plain { shape.at(u as f64) } else { pot.bend[ear].tick(shape, u as f64) } as f32;
        pot.iron[ear] += (y - pot.iron[ear]) * self.iron;
        y
    }
}

impl Engine for Sat {
    fn latency(&self) -> usize {
        self.dry.late
    }

    fn event(&mut self, e: Event, _v: &Values, _ctx: &mut Ctx) {
        if e == Event::Panic {
            for pot in &mut self.pots {
                if let Some(ring) = pot.ring.get() {
                    ring.fill([0.0; 2]);
                }
                pot.warm.sag = [0.0; 2];
                pot.warm.iron = [0.0; 2];
            }
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.seen.iter_mut().for_each(|s| s.show(ctx.watched()));
        let n = io.l.len();
        let rate = self.rate;
        let now = n as f32 / rate;
        let per = rate / n as f32;
        self.read_tables(ctx);
        ctx.order([v[P::BODY], (v[P::BODY_SIZE] * 24.0).round() / 24.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);

        let mut dry = [[0f32; SLICE]; 2];
        dry[0][..n].copy_from_slice(io.l);
        dry[1][..n].copy_from_slice(io.r);
        {
            let [a, b] = &mut dry;
            self.dry.run(&mut a[..n], &mut b[..n]);
        }
        let gain = db(v[P::IN]);
        io.l.iter_mut().chain(io.r.iter_mut()).for_each(|x| *x *= gain);
        for (l, r) in io.l.iter().zip(io.r.iter()) {
            if let Some(a) = self.seen[0].get()
                && a.push(0.5 * (l + r))
            {
                for (k, b) in a.bands.iter().enumerate() {
                    ctx.probe(100 + k, *b);
                }
            }
        }

        // The rhythm of the heat.
        let beats = BEATS[v.pick(P::PULSE_SYNC).min(12)];
        let long = if beats > 0.0 { beats * 60.0 / ctx.tempo.max(20.0) } else { v[P::PULSE_TIME] };
        self.place = if beats > 0.0 && ctx.playing {
            (ctx.beat / beats as f64).rem_euclid(STEPS as f64) as f32
        } else {
            (self.place + now / long.max(0.01)) % STEPS as f32
        };
        let step = self.steps[self.place as usize % STEPS] * v[P::PULSE];
        self.pulse += (step - self.pulse) * glide((v[P::PULSE_GLIDE] * long * 0.5).max(0.002), per);
        let heat = v[P::HEAT] + 24.0 * self.pulse;

        // Another number of bands comes in while it is quiet for a moment.
        let fade = self.swap;
        let count = (v[P::COUNT].round() as usize).clamp(1, BANDS);
        let first = self.count == 0;
        if first {
            self.count = count;
        } else if count != self.count {
            self.swap = (self.swap - now / 0.008).max(0.0);
            if self.swap == 0.0 {
                self.count = count;
            }
        } else {
            self.swap = (self.swap + now / 0.008).min(1.0);
        }
        let count = self.count;
        // Borders stay in order, however they are turned.
        let mut last = 30.0f32;
        for (k, c) in self.cuts.iter_mut().enumerate().take(count - 1) {
            let goal = v.nth(P::CUT1, k).max(last * 1.15).min(rate * 0.42);
            *c += (goal - *c) * glide(0.02, per);
            last = goal;
        }

        for (k, f) in self.filters.iter_mut().enumerate() {
            let p = |first: P| v.0[first as usize + 5 * k];
            f.tune(p(P::F1_KIND) as usize, p(P::F1_FREQ).min(rate * 0.45), p(P::F1_GAIN), p(P::F1_Q), rate);
            if p(P::F1_AT) < 0.5 {
                f.run(io.l, io.r);
            }
        }

        let mut parts = [[[0f32; SLICE]; 2]; BANDS];
        if count == 1 {
            parts[0][0][..n].copy_from_slice(io.l);
            parts[0][1][..n].copy_from_slice(io.r);
        } else {
            for (ear, x) in [&*io.l, &*io.r].into_iter().enumerate() {
                let split = &mut self.split[count - 1][ear];
                split.tune(&self.cuts[..count - 1], rate);
                let mut out = [0f32; BANDS];
                for (i, x) in x.iter().enumerate() {
                    split.tick(*x, &mut out[..count]);
                    for (part, y) in parts.iter_mut().zip(out) {
                        part[ear][i] = y;
                    }
                }
            }
        }
        // As fast as asked, but never beyond what the pitch of the host already gives.
        let clock = v.pick(P::QUALITY_).min(4);
        let clock = clock.saturating_sub(if rate > 120_000.0 {
            2
        } else if rate > 60_000.0 {
            1
        } else {
            0
        });
        let high = rate * (1 << clock) as f32;
        let alone = (0..count).any(|k| v.0[of(P::SOLO1, k)] > 0.5);
        let mut sum = [[0f32; SLICE]; 2];
        let mut late = [[[0f32; SLICE]; 2]; BANDS];
        let mut melts = [Melt::default(); BANDS];
        let mut before = [0f32; BANDS];
        let mut guess = [1f32; BANDS];

        for k in 0..count {
            let p = |first: P| v.0[of(first, k)];
            let pot = &mut self.pots[k];
            let [a, b] = &mut parts[k];
            let (a, b) = (&mut a[..n], &mut b[..n]);
            let on = p(P::ON1) > 0.5;
            let side = p(P::SIDE1) as usize;
            if side == 1 || side == 2 {
                Self::turn(a, b, 0.5);
            }
            let energy = a.iter().chain(b.iter()).map(|x| x * x).sum::<f32>() / n as f32;
            let peak = a.iter().chain(b.iter()).fold(0f32, |m, x| m.max(x.abs()));
            pot.env += (peak - pot.env) * if peak > pot.env { glide(0.003, per) } else { glide(0.09, per) };
            ctx.probe(k, pot.env);
            late[k][0][..n].copy_from_slice(a);
            late[k][1][..n].copy_from_slice(b);
            {
                let [c, d] = &mut late[k];
                pot.pad.run(&mut c[..n], &mut d[..n]);
            }
            let wanted = (p(P::STYLE1) as usize).min(STYLES.len() - 1);
            let new = pot.style != wanted;
            if new {
                pot.swap = if pot.style == usize::MAX { 1.0 } else { (pot.swap - now / 0.006).max(0.0) };
                if pot.style == usize::MAX || pot.swap == 0.0 {
                    pot.style = wanted;
                    pot.own_new = true;
                }
            }
            // The curve of a new style may need a moment; until then the band stays silent.
            let there = if pot.style == OWN {
                pot.shape.rest();
                pot.own.need(1).is_some()
            } else {
                pot.own.rest();
                pot.shape.need(pot.style + 1);
                pot.shape.size() == pot.style + 1
            };
            if !there {
                pot.swap = 0.0;
            } else if !new {
                pot.swap = (pot.swap + now / 0.006).min(1.0);
            }
            if pot.own_new && there {
                pot.own_new = false;
                if pot.style == OWN
                    && let Some(own) = pot.own.get()
                {
                    let points = &self.curves[k * POINTS..(k + 1) * POINTS];
                    own.redraw(|x| drawn(points, x));
                }
                if let Some(shape) = curve(pot.style, &pot.shape, &pot.own) {
                    pot.warm.bend.iter_mut().for_each(|b| b.settle(shape));
                }
            }
            let s = &STYLES[pot.style];
            melts[k].idle = !on;
            if !on {
                pot.dynamics = 0.0;
                continue;
            }

            // Dynamics before the heat: everything towards one level, or quiet things away.
            let level = to_db(pot.env.max(1e-6));
            let dyn_ = p(P::DYN1);
            let goal = if dyn_ > 0.0 {
                (dyn_ * 0.85 * (-20.0 - level)).clamp(-24.0, 24.0) * ((level + 72.0) / 18.0).clamp(0.0, 1.0)
            } else {
                (-dyn_ * 1.6 * (level + 20.0)).clamp(-70.0, 0.0)
            };
            pot.dynamics += (goal - pot.dynamics) * if goal < pot.dynamics { glide(0.004, per) } else { glide(0.03, per) };
            ctx.probe(12 + k, pot.dynamics);
            if s.low > 0.0 {
                pot.eq[0].tune(LOW_CUT, s.low, 0.0, 0.7, rate);
                pot.eq[0].run(a, b);
            }
            if s.before.1 != 0.0 {
                pot.eq[1].tune(1, s.before.0, s.before.1, s.before.2, rate);
                pot.eq[1].run(a, b);
            }
            if s.clock > 0.0 {
                pot.clock.run(s.clock, Code::None, 0.0, a, b, rate);
            }
            if s.loose > 0.0 {
                // A contact that opens and closes when it wants, more often while it is loud.
                if pot.rng.unit() < now * 14.0 * s.loose {
                    pot.contact.1 = if pot.rng.unit() < 0.45 * s.loose.sqrt() { 0.02 + 0.3 * pot.rng.unit() } else { 1.0 };
                }
                let from = pot.contact.0;
                pot.contact.0 += (pot.contact.1 - from) * glide(0.0006, per);
                for i in 0..n {
                    let g = mix(from, pot.contact.0, i as f32 / n as f32);
                    a[i] *= g;
                    b[i] *= g;
                }
            }
            let drive = p(P::DRIVE1) + heat;
            let from = pot.pre;
            pot.pre = db(s.push + drive + pot.dynamics);
            for i in 0..n {
                let g = mix(from, pot.pre, i as f32 / n as f32);
                a[i] *= g;
                b[i] *= g;
            }
            // Without the match a band gets louder by a part of its drive.
            guess[k] = db(-s.push - 0.55 * drive.max(0.0) - drive.min(0.0));
            before[k] = energy;
            let alive = (pot.env * 300.0).min(1.0);
            let wait = ((high / p(P::PITCH1)) as usize).clamp(1, FAR - 2);
            if p(P::BACK1) > 0.004 {
                let at = pot.warm.ring_at;
                pot.ring.need_room((wait + 2).next_power_of_two().max(256), |old, new| {
                    let (a, b) = (old.len() - 1, new.len() - 1);
                    (1..=a.min(b) + 1).for_each(|k| new[at.wrapping_sub(k) & b] = old[at.wrapping_sub(k) & a]);
                });
            } else {
                pot.ring.rest();
            }
            melts[k] = Melt {
                style: pot.style,
                bias: 0.8 * p(P::BIAS1),
                sag: 0.45 * s.sag,
                memory: 0.55 * s.memory,
                back: if p(P::BACK1) > 0.004 { 1.15 * p(P::BACK1) * alive } else { 0.0 },
                wait,
                low: corner(9000.0f32.min(rate * 0.4), high),
                quick: glide(0.002, high),
                slow: glide(0.07, high),
                iron: corner(170.0, high),
                plain: clock == 0,
                idle: false,
            };
        }

        // Two bands at once at the fast clock.
        for (pair, fast) in self.fast.iter_mut().enumerate().take(count.div_ceil(2)) {
            let (x, y) = (2 * pair, (2 * pair + 1).min(BANDS - 1));
            let mut lanes: [Lanes; SLICE] = [[0.0; 4]; SLICE];
            for (i, lane) in lanes[..n].iter_mut().enumerate() {
                *lane = [parts[x][0][i], parts[x][1][i], parts[y][0][i], parts[y][1][i]];
            }
            let (head, tail) = self.pots.split_at_mut(y);
            let (px, py) = (&mut head[x], &mut tail[0]);
            let (mx, my) = (melts[x], if y < count { melts[y] } else { Melt { idle: true, ..Melt::default() } });
            fast.process(&mut lanes[..n], clock, |top| {
                for (half, (mut m, pot)) in [(mx, &mut *px), (my, &mut *py)].into_iter().enumerate() {
                    if m.idle {
                        continue;
                    }
                    let Pot { shape, own, ring, warm, .. } = pot;
                    let Some(shape) = curve(m.style, shape, own) else { continue };
                    let ring: &mut [[f32; 2]] = match ring.get() {
                        Some(ring) => &mut ring[..],
                        None => {
                            m.back = 0.0;
                            &mut []
                        }
                    };
                    m.wait = m.wait.min(ring.len().saturating_sub(1));
                    for lane in top.iter_mut() {
                        let y = [m.tick(shape, ring, warm, 0, lane[2 * half]), m.tick(shape, ring, warm, 1, lane[2 * half + 1])];
                        lane[2 * half] = y[0];
                        lane[2 * half + 1] = y[1];
                        if m.back > 0.0 {
                            ring[warm.ring_at & (ring.len() - 1)] = y;
                            warm.ring_at = warm.ring_at.wrapping_add(1);
                        }
                    }
                }
            });
            for (i, lane) in lanes[..n].iter().enumerate() {
                (parts[x][0][i], parts[x][1][i]) = (lane[0], lane[1]);
                if y != x && y < count {
                    (parts[y][0][i], parts[y][1][i]) = (lane[2], lane[3]);
                }
            }
        }

        for k in 0..count {
            let p = |first: P| v.0[of(first, k)];
            let pot = &mut self.pots[k];
            let [a, b] = &mut parts[k];
            let (a, b) = (&mut a[..n], &mut b[..n]);
            let on = !melts[k].idle;
            let side = p(P::SIDE1) as usize;
            let mut amount = 0.0;
            let mut turn = (1.0, 1.0);
            if on {
                let s = &STYLES[pot.style];
                let c = corner(12.0, rate);
                for (x, calm) in [&mut *a, &mut *b].into_iter().zip(&mut pot.calm) {
                    x.iter_mut().for_each(|x| *x = calm.high(*x, c));
                }
                if s.after.1 != 0.0 {
                    pot.eq[2].tune(1, s.after.0, s.after.1, s.after.2, rate);
                    pot.eq[2].run(a, b);
                }
                if s.high > 0.0 {
                    pot.eq[3].tune(HIGH_CUT, s.high.min(rate * 0.45), 0.0, 0.7, rate);
                    pot.eq[3].run(a, b);
                }
                let tone = p(P::TONE1);
                if tone.abs() > 0.01 {
                    pot.tone.tune(3, 900.0, 20.0 * tone, 0.5, rate);
                    pot.tone.run(a, b);
                    let g = db(-7.0 * tone);
                    a.iter_mut().chain(b.iter_mut()).for_each(|x| *x *= g);
                }
                let after = a.iter().chain(b.iter()).map(|x| x * x).sum::<f32>() / n as f32;
                turn = if v.on(P::MATCH) { pot.even.step(before[k], after, guess[k], n, rate) } else { (guess[k], guess[k]) };
                amount = p(P::MIX1) * pot.swap;
            }
            let heard = if alone { p(P::SOLO1) > 0.5 } else { true };
            let level = if heard { db(p(P::LEVEL1)) } else { 0.0 };
            if first {
                (pot.level, pot.mix) = (level, amount);
            }
            let (l0, m0) = (pot.level, pot.mix);
            pot.level += (level - l0) * glide(0.004, per);
            pot.mix += (amount - m0) * glide(0.003, per);
            // Which of the two channels takes part.
            let part = match side {
                1 | 3 => [1.0, 0.0],
                2 | 4 => [0.0, 1.0],
                _ => [1.0, 1.0],
            };
            let mut top = 0f32;
            for i in 0..n {
                let t = i as f32 / n as f32;
                let (g, m, lev) = (mix(turn.0, turn.1, t), mix(m0, pot.mix, t), mix(l0, pot.level, t));
                a[i] = mix(late[k][0][i], a[i] * g, m * part[0]) * lev;
                b[i] = mix(late[k][1][i], b[i] * g, m * part[1]) * lev;
                top = top.max(a[i].abs()).max(b[i].abs());
            }
            ctx.probe(6 + k, top);
            if side == 1 || side == 2 {
                Self::turn(a, b, 1.0);
            }
            for i in 0..n {
                sum[0][i] += a[i];
                sum[1][i] += b[i];
            }
        }
        io.l.copy_from_slice(&sum[0][..n]);
        io.r.copy_from_slice(&sum[1][..n]);

        for (k, f) in self.filters.iter_mut().enumerate() {
            if v.0[P::F1_AT as usize + 5 * k] > 0.5 {
                f.run(io.l, io.r);
            }
        }
        let body = v[P::BODY_MIX];
        if self.body_fade >= 1.0 {
            self.old_bodies.throw(&mut self.body_old);
        }
        if self.body.is_some() || self.body_old.is_some() {
            let from = self.body_fade;
            self.body_fade = (from + now / 0.03).min(1.0);
            let mut wet = [[0f32; SLICE]; 2];
            for (which, share) in [(&mut self.body, (from, self.body_fade)), (&mut self.body_old, (1.0 - from, 1.0 - self.body_fade))] {
                let mut part = [[0f32; SLICE]; 2];
                part[0][..n].copy_from_slice(io.l);
                part[1][..n].copy_from_slice(io.r);
                if let Some(ears) = which
                    && share != (0.0, 0.0)
                {
                    for (ear, x) in ears.iter_mut().zip(&mut part) {
                        ear.process(&mut x[..n]);
                    }
                }
                for (w, x) in wet.iter_mut().zip(&part) {
                    for i in 0..n {
                        w[i] += x[i] * mix(share.0, share.1, i as f32 / n as f32);
                    }
                }
            }
            for i in 0..n {
                io.l[i] = mix(io.l[i], wet[0][i], body);
                io.r[i] = mix(io.r[i], wet[1][i], body);
            }
        }

        let (straight, wet) = balance(v[P::MIX]);
        let from = self.out;
        self.out = (db(v[P::OUT]) * wet, db(v[P::OUT]) * straight);
        let mut top = 0f32;
        for i in 0..n {
            let t = i as f32 / n as f32;
            let (g, h) = (mix(from.0, self.out.0, t) * mix(fade, self.swap, t), mix(from.1, self.out.1, t));
            io.l[i] = io.l[i] * g + dry[0][i] * h;
            io.r[i] = io.r[i] * g + dry[1][i] * h;
            (io.l[i], io.r[i]) = (fuse(io.l[i]), fuse(io.r[i]));
            top = top.max(io.l[i].abs()).max(io.r[i].abs());
            if let Some(a) = self.seen[1].get()
                && a.push(0.5 * (io.l[i] + io.r[i]))
            {
                for (k, b) in a.bands.iter().enumerate() {
                    ctx.probe(100 + SHOWN + k, *b);
                }
            }
        }
        ctx.probe(18, self.place);
        ctx.probe(19, self.pulse);
        ctx.probe(20, top);
        for (k, c) in self.cuts.iter().enumerate() {
            ctx.probe(21 + k, *c);
        }
    }

    fn receive(&mut self, mut new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        // The box goes back with the oldest body in it: nothing is asked for or freed here.
        if let Some(ready) = new.downcast_mut::<bodies::Ready>() {
            std::mem::swap(&mut self.body, &mut self.body_old);
            std::mem::swap(&mut self.body, &mut ready.ears);
            self.body_fade = 0.0;
        }
        Some(new)
    }
}
