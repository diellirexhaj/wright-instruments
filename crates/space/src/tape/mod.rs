//! Tapewright: everything that time, bad motors and cheap machines do to music. Nine parts in an
//! order of your own, and one drawn curve that slowly moves all of them.

mod codec;
mod face;
mod machine;
pub mod noise;
mod sounds;
#[cfg(test)]
mod tests;
mod wear;

use crate::echo::stage::Stage;
use crate::echo::styles::STYLES as ECHOES;
use crate::eq::{Band, HIGH_CUT, LOW_CUT};
use crate::kit::{Code, Convert, Match, Pad, Ring, balance, seconds};
use crate::shape::{self, Bender, Shape};
use codec::{Codec, Pack};
use machine::{Deck, Setting};
use noise::Noise;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wear::{Halt, Unsteady, Wear, Wobble, Worn};
use wright_core::common::SYNC;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::oversample::Oversampler;
use wright_dsp::space::{Room, Space};
use wright_dsp::store::{Later, Pool, Reach};
use wright_dsp::{Pole, corner, db, glide, mix};

pub const CODES: &[&str] = &["Even steps", "Telephone", "With a range", "One bit"];
pub const WHEN: &[&str] = &["Always", "With the music", "Under the music", "While the song runs"];

params! { P {
    "Flux" {
        FLUX = Def::pct("flux", "Flux", 0.5),
        FLUX_TIME = Def::secs("flux_time", "Once in", 0.5, 60.0, 9.0),
        FLUX_SYNC = Def::pick("flux_sync", "Flux in beats", SYNC, 0),
        FLUX_ROUGH = Def::pct("flux_rough", "Unrest", 0.3),
        WEAR = Def::num("wear", "Wear", 0.0, 2.0, 1.0, Unit::Percent)
    }
    "Noise" {
        N_ON = Def::switch("n_on", "Noise", true),
        N_KIND = Def::pick("n_kind", "Kind of noise", noise::NAMES, 0),
        N_LEVEL = Def::db("n_level", "Noise level", -48.0, 6.0, -14.0),
        N_TONE = Def::both("n_tone", "Noise tone", 0.0),
        N_WHEN = Def::pick("n_when", "When", WHEN, 0),
        N_WIDTH = Def::num("n_width", "Noise width", 0.0, 1.5, 1.0, Unit::Percent),
        N_FLUX = Def::pct("n_flux", "Noise flux", 0.4)
    }
    "Wobble" {
        W_ON = Def::switch("w_on", "Wobble", true),
        W_WOW = Def::cents("w_wow", "Wow", 0.0, 120.0, 9.0),
        W_WOW_RATE = Def::hz("w_wow_rate", "Wow Hz", 0.08, 4.0, 0.7),
        W_FLUTTER = Def::cents("w_flutter", "Flutter", 0.0, 80.0, 4.0),
        W_FLUTTER_RATE = Def::hz("w_flutter_rate", "Flutter Hz", 4.0, 24.0, 8.0),
        W_CHANCE = Def::pct("w_chance", "Chance", 0.5),
        W_APART = Def::pct("w_apart", "Left from right", 0.15),
        W_MIX = Def::pct("w_mix", "Wobble mix", 1.0),
        W_FLUX = Def::pct("w_flux", "Wobble flux", 0.4)
    }
    "Distort" {
        D_ON = Def::switch("d_on", "Distort", true),
        D_KIND = Def::pick("d_kind", "Kind of dirt", DIRT_NAMES, 0),
        D_DRIVE = Def::num("d_drive", "Dirt", 0.0, 42.0, 8.0, Unit::Db),
        D_LOW = Def::hz("d_low", "Only above", 20.0, 2000.0, 20.0),
        D_HIGH = Def::hz("d_high", "Only below", 300.0, 20_000.0, 20_000.0),
        D_TONE = Def::both("d_tone", "Dirt tone", 0.0),
        D_MIX = Def::pct("d_mix", "Dirt mix", 0.6),
        D_FLUX = Def::pct("d_flux", "Dirt flux", 0.3)
    }
    "Digital" {
        B_ON = Def::switch("b_on", "Digital", false),
        B_RATE = Def::hz("b_rate", "Clock", 800.0, 48_000.0, 16_000.0),
        B_BITS = Def::num("b_bits", "Bits", 2.0, 16.0, 10.0, Unit::None),
        B_CODE = Def::pick("b_code", "Code", CODES, 0),
        B_SMOOTH = Def::pct("b_smooth", "Smooth", 0.5),
        B_SHAKY = Def::pct("b_shaky", "Shaky clock", 0.0),
        B_MIX = Def::pct("b_mix", "Digital mix", 1.0),
        B_FLUX = Def::pct("b_flux", "Digital flux", 0.2)
    }
    "Machine" {
        T_ON = Def::switch("t_on", "Tape machine", false),
        T_SPEED = Def::pick("t_speed", "Speed", machine::SPEEDS, 1),
        T_TAPE = Def::pick("t_tape", "Tape", machine::TAPES, 1),
        T_LEVEL = Def::db("t_level", "Record level", -12.0, 24.0, 3.0),
        T_BIAS = Def::both("t_bias", "Bias", 0.0),
        T_BUMP = Def::num("t_bump", "Head bump", 0.0, 2.0, 1.0, Unit::Percent),
        T_DIRT = Def::pct("t_dirt", "Dirty heads", 0.1),
        T_CROSS = Def::pct("t_cross", "Crosstalk", 0.15),
        T_HISS = Def::db("t_hiss", "Hiss", -40.0, 18.0, -40.0),
        T_FLUX = Def::pct("t_flux", "Machine flux", 0.2)
    }
    "Magnetic" {
        M_ON = Def::switch("m_on", "Magnetic", true),
        M_LEVEL = Def::pct("m_level", "Ups and downs", 0.25),
        M_HOLES = Def::pct("m_holes", "Holes", 0.2),
        M_LONG = Def::secs("m_long", "Length of holes", 0.01, 1.0, 0.09),
        M_DULL = Def::pct("m_dull", "Lost treble", 0.2),
        M_SKEW = Def::pct("m_skew", "Crooked head", 0.1),
        M_PRINT = Def::pct("m_print", "Print-through", 0.0),
        M_FLUX = Def::pct("m_flux", "Magnetic flux", 0.4)
    }
    "Loss" {
        L_ON = Def::switch("l_on", "Loss", false),
        L_KIND = Def::pick("l_kind", "Packed as", codec::KINDS, 0),
        L_AMOUNT = Def::pct("l_amount", "Thrown away", 0.5),
        L_GAPS = Def::pct("l_gaps", "Lost frames", 0.0),
        L_MIX = Def::pct("l_mix", "Loss mix", 1.0),
        L_FLUX = Def::pct("l_flux", "Loss flux", 0.3)
    }
    "Echo" {
        E_ON = Def::switch("e_on", "Echo", false),
        E_KIND = Def::pick("e_kind", "Echo from", ECHO_NAMES, 0),
        E_TIME = Def::secs("e_time", "Echo time", 0.02, 2.0, 0.36),
        E_SYNC = Def::pick("e_sync", "Echo beat", SYNC, 7),
        E_BACK = Def::num("e_back", "Echo repeats", 0.0, 1.1, 0.35, Unit::Percent),
        E_TONE = Def::both("e_tone", "Echo tone", 0.0),
        E_MIX = Def::pct("e_mix", "Echo mix", 0.25),
        E_FLUX = Def::pct("e_flux", "Echo flux", 0.2)
    }
    "Space" {
        S_ON = Def::switch("s_on", "Space", false),
        S_KIND = Def::pick("s_kind", "Room", ROOM_NAMES, 0),
        S_DECAY = Def::num("s_decay", "Decay", 0.25, 4.0, 1.0, Unit::Percent),
        S_PRE = Def::secs("s_pre", "Before it", 0.0, 0.2, 0.0),
        S_TONE = Def::both("s_tone", "Space tone", 0.0),
        S_MIX = Def::pct("s_mix", "Space mix", 0.25),
        S_FLUX = Def::pct("s_flux", "Space flux", 0.2)
    }
    "Stop" {
        STOP = Def::switch("stop", "Stop the tape", false),
        STOP_TIME = Def::secs("stop_time", "Slows down in", 0.03, 5.0, 0.8),
        START_TIME = Def::secs("start_time", "Starts in", 0.01, 3.0, 0.25),
        STOP_BEND = Def::both("stop_bend", "Early or late", 0.0)
    }
    "Output" {
        IN = Def::db("in_level", "Input", -24.0, 24.0, 0.0),
        LOW = Def::hz("low_cut", "Low cut", 20.0, 2000.0, 20.0),
        HIGH = Def::hz("high_cut", "High cut", 300.0, 20_000.0, 20_000.0),
        SPREAD = Def::num("spread", "Width", 0.0, 2.0, 1.0, Unit::Percent),
        LEVEL = Def::db("out_level", "Output", -24.0, 12.0, 0.0),
        MIX = Def::pct("wet", "Mix", 1.0)
    }
} }

/// The parts in the order of their switches; `order` of a sound says who comes when.
pub const PARTS: usize = 9;
pub const PART_NAMES: [&str; PARTS] = ["Noise", "Wobble", "Distort", "Digital", "Machine", "Magnetic", "Loss", "Echo", "Space"];
pub const SWITCHES: [P; PARTS] = [P::N_ON, P::W_ON, P::D_ON, P::B_ON, P::T_ON, P::M_ON, P::L_ON, P::E_ON, P::S_ON];
const FLUXES: [P; PARTS] = [P::N_FLUX, P::W_FLUX, P::D_FLUX, P::B_FLUX, P::T_FLUX, P::M_FLUX, P::L_FLUX, P::E_FLUX, P::S_FLUX];
pub const ORDER: &str = "order";
pub const CURVE: &str = "flux";
/// Points of the drawn curve.
pub const POINTS: usize = 64;

pub fn first_order() -> Vec<f32> {
    (0..PARTS).map(|k| k as f32).collect()
}

/// Two uneven waves, as a motor on a bad day.
pub fn first_curve() -> Vec<f32> {
    (0..POINTS)
        .map(|k| {
            let t = k as f32 / POINTS as f32 * std::f32::consts::TAU;
            0.55 * t.sin() + 0.3 * (3.0 * t + 1.1).sin()
        })
        .collect()
}

/// The curve between its points; it closes in a circle.
pub fn curve_at(curve: &[f32], place: f32) -> f32 {
    let x = place.fract() * curve.len() as f32;
    let k = x as usize % curve.len();
    let t = x.fract();
    let t = t * t * (3.0 - 2.0 * t);
    mix(curve[k], curve[(k + 1) % curve.len()], t)
}

pub struct Dirt {
    pub name: &'static str,
    pub curve: fn(f64) -> f64,
    /// Push before the curve in dB, low cut before it, high cut after it.
    push: f32,
    low: f32,
    high: f32,
}

pub const DIRT: [Dirt; 16] = [
    Dirt { name: "Warm tube", curve: |x| shape::soft(x, 1.0, 0.6), push: 3.0, low: 0.0, high: 12_000.0 },
    Dirt { name: "Tape", curve: |x| shape::soft(x, 0.9, 0.9), push: 3.0, low: 0.0, high: 9000.0 },
    Dirt {
        name: "Transformer",
        curve: |x| {
            let y = shape::soft(x, 1.1, 0.95);
            y - 0.10 * y * y * y
        },
        push: 4.0,
        low: 0.0,
        high: 15_000.0,
    },
    Dirt { name: "Transistor", curve: |x| shape::corner(x, 1.0, 0.8, 0.35), push: 3.0, low: 40.0, high: 14_000.0 },
    Dirt {
        name: "Diodes",
        curve: |x| if x > 0.0 { (1.0 - (-1.3 * x).exp()) / 1.3 } else { ((2.8 * x).exp() - 1.0) / 2.8 },
        push: 8.0,
        low: 120.0,
        high: 7000.0,
    },
    Dirt { name: "Hard edge", curve: |x| x.clamp(-0.8, 0.8), push: 4.0, low: 20.0, high: 20_000.0 },
    Dirt {
        name: "Fuzz",
        curve: |x| if x > 0.0 { 0.9 * (1.6 * x).tanh() } else { 0.35 * (4.0 * x).tanh() },
        push: 14.0,
        low: 60.0,
        high: 6000.0,
    },
    Dirt { name: "Dying battery", curve: |x| shape::soft(shape::starved(x, 0.14), 0.7, 0.4), push: 10.0, low: 60.0, high: 6500.0 },
    Dirt { name: "Octave up", curve: |x| shape::soft(1.3 * x.abs() - 0.12 * x, 0.9, 0.9), push: 8.0, low: 90.0, high: 7000.0 },
    Dirt { name: "Folded paper", curve: |x| 0.75 * shape::fold(1.1 * x), push: 5.0, low: 30.0, high: 12_000.0 },
    Dirt {
        name: "Torn speaker",
        curve: |x| {
            let y = shape::soft(x, 0.9, 0.45);
            if x > 0.25 { y - 0.17 * (1.0 - (-(x - 0.25) * 9.0).exp()) * (1.0 + 0.8 * (11.0 * x).sin()) } else { y }
        },
        push: 5.0,
        low: 90.0,
        high: 4600.0,
    },
    Dirt { name: "Pocket radio", curve: |x| shape::corner(shape::starved(x, 0.03), 0.55, 0.4, 0.25), push: 10.0, low: 330.0, high: 3300.0 },
    Dirt {
        name: "Overloaded desk",
        curve: |x| {
            let y = shape::corner(x, 1.0, 1.0, 0.6);
            0.85 * y + 0.15 * (3.0 * y).sin()
        },
        push: 6.0,
        low: 25.0,
        high: 16_000.0,
    },
    Dirt { name: "Worn needle", curve: |x| shape::soft(x + 0.35 * x * x.abs().min(2.0), 0.8, 0.6), push: 5.0, low: 50.0, high: 8500.0 },
    Dirt {
        name: "Broken cable",
        curve: |x| if x > 0.0 { shape::soft(x, 0.8, 0.8) } else { 0.12 * shape::soft(x, 0.8, 0.8) },
        push: 5.0,
        low: 150.0,
        high: 9000.0,
    },
    Dirt { name: "Steps", curve: |x| shape::steps(shape::soft(x, 1.0, 1.0), 5.0), push: 0.0, low: 20.0, high: 14_000.0 },
];
pub const DIRT_NAMES: &[&str] = &{
    let mut out = [""; DIRT.len()];
    let mut k = 0;
    while k < DIRT.len() {
        out[k] = DIRT[k].name;
        k += 1;
    }
    out
};
static SHAPES: Pool<usize, Shape> = Pool::new();

const ECHO_NAMES: &[&str] =
    &["Tape, tubes", "Tape, worn out", "Cassette", "Magnetic drum", "Oil can", "Buckets", "First digital", "Telephone"];
/// The same machines as in Echowright.
const ECHO_FROM: [&str; 8] = [
    "Tape loop, tubes",
    "Tape loop, worn out",
    "Cassette",
    "Magnetic drum",
    "Oil can",
    "Bucket brigade",
    "Digital, first years",
    "Telephone",
];

const ROOM_NAMES: &[&str] = &["Living room", "Tiled kitchen", "Dance hall", "Church", "Steel plate", "Cellar", "Under a bridge", "Cloud"];
const fn room(size: f32, decay: f32, damp: f32, low: f32, diffusion: f32, motion: f32, early: f32) -> Room {
    Room { size, decay, predelay: 0.0, damp, low, diffusion, motion, early, width: 1.0, freeze: false }
}
const ROOMS: [Room; 8] = [
    room(0.28, 0.45, 4200.0, 160.0, 0.6, 0.1, 0.7),
    room(0.20, 0.7, 9500.0, 240.0, 0.75, 0.1, 0.6),
    room(0.75, 1.5, 4800.0, 110.0, 0.8, 0.3, 0.35),
    room(1.5, 4.2, 3600.0, 90.0, 0.85, 0.35, 0.2),
    room(0.42, 2.2, 8800.0, 190.0, 1.0, 0.25, 0.0),
    room(0.5, 1.1, 2300.0, 70.0, 0.7, 0.2, 0.45),
    room(1.1, 2.6, 5200.0, 130.0, 0.45, 0.1, 0.6),
    room(2.2, 9.0, 5000.0, 150.0, 1.0, 0.8, 0.0),
];

pub const SPEC: Spec = Spec {
    name: "Tapewright",
    id: "tapewright",
    tagline: "What time does to tape, vinyl, radios and files",
    family: Family::Effect,
    size: (1140.0, 662.0),
    theme: Theme::new(0xa9865a, 0xeadcb8, 0x2b2219, 0xc94f2c)
        .second(0x2f7d78)
        .dim(0x7a6748)
        .line(0x6d5434)
        .glass(0x26201a)
        .knob(Knob::Plastic, 0x2e2a26)
        .surface(Surface::Paper)
        .faces(Face::Typewriter, Face::Poster)
        .round(2.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Tape::new(rate)),
    face: face::draw,
    ..Spec::BASE
};

/// The dirt: only between two pitches, at a high rate.
struct Grit {
    fast: [Oversampler; 2],
    bend: [Bender; 2],
    /// The curve of a kind of dirt; its size is one more than its place in the list.
    shape: Later<Arc<Shape>>,
    kind: usize,
    split: [[Pole; 2]; 2],
    bands: [Band; 3],
    calm: [Pole; 2],
    even: Match,
}

struct Little {
    ring: Reach<[Ring; 2]>,
    stage: Stage,
    time: f32,
    tone: [Pole; 2],
    limit: (f32, f32),
}

struct Tape {
    rate: f32,
    order: [usize; PARTS],
    wanted: [usize; PARTS],
    swap: f32,
    curve: [f32; POINTS],
    changed: u32,
    flux: (f32, f32),
    rough: [crate::kit::Drift; PARTS],
    on: [f32; PARTS],
    noise: Noise,
    noise_gain: f32,
    input: f32,
    wobble: Wobble,
    grit: Grit,
    convert: Convert,
    smooth: [Band; 2],
    deck: Deck,
    worn: Worn,
    codec: Codec,
    echo: Little,
    space: Box<Space>,
    pads: [Pad; 2],
    dry: Pad,
    ends: [Band; 2],
    halt: Halt,
    out: (f32, f32),
}

impl Tape {
    fn new(rate: f32) -> Self {
        let fast = || Oversampler::new(rate as f64, SLICE);
        let grit = Grit {
            fast: [fast(), fast()],
            bend: Default::default(),
            shape: Later::new(|size| SHAPES.get(size - 1, || Shape::new(DIRT[size - 1].curve))),
            kind: usize::MAX,
            split: Default::default(),
            bands: Default::default(),
            calm: Default::default(),
            even: Match::default(),
        };
        let deck = Deck::new(rate);
        let (a, b) = (grit.fast[0].latency(), deck.late());
        let mut curve = [0.0; POINTS];
        curve.copy_from_slice(&first_curve());
        Self {
            rate,
            order: std::array::from_fn(|k| k),
            wanted: std::array::from_fn(|k| k),
            swap: 1.0,
            curve,
            changed: u32::MAX,
            flux: (0.0, 0.0),
            rough: std::array::from_fn(|k| crate::kit::Drift::new(70 + k as u32)),
            on: [-1.0; PARTS],
            noise: Noise::new(rate),
            noise_gain: 0.0,
            input: 0.0,
            wobble: Wobble::new(rate),
            grit,
            convert: Convert::default(),
            smooth: Default::default(),
            deck,
            worn: Worn::new(rate),
            codec: Codec::new(rate),
            echo: Little {
                ring: Reach::new((2.2 * rate) as usize),
                stage: Stage::new(6),
                time: 0.0,
                tone: Default::default(),
                limit: (0.0, 1.0),
            },
            space: Box::new(Space::new(rate)),
            pads: [Pad::new(a), Pad::new(b)],
            dry: Pad::new(a + b),
            ends: Default::default(),
            halt: Halt::new(rate),
            out: (1.0, 0.0),
        }
    }

    fn read_tables(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed == self.changed {
            return;
        }
        let mut order: [f32; PARTS] = std::array::from_fn(|k| k as f32);
        let mut curve = [0f32; POINTS];
        for (k, c) in curve.iter_mut().enumerate() {
            let t = k as f32 / POINTS as f32 * std::f32::consts::TAU;
            *c = 0.55 * t.sin() + 0.3 * (3.0 * t + 1.1).sin();
        }
        if ctx.shared.copy(ORDER, &mut order) && ctx.shared.copy(CURVE, &mut curve) {
            self.changed = changed;
            self.curve = curve;
            // Only an order in which everybody comes once.
            let order = order.map(|x| (x.max(0.0) as usize).min(PARTS - 1));
            if (0..PARTS).all(|k| order.contains(&k)) {
                self.wanted = order;
            }
        }
    }
}

impl Grit {
    fn run(&mut self, v: &Values, more: f32, l: &mut [f32], r: &mut [f32], rate: f32) {
        let n = l.len();
        self.shape.need(v.pick(P::D_KIND).min(DIRT.len() - 1) + 1);
        // Until the curve of a new kind is there, the old one goes on.
        let Some(s) = self.shape.peek() else { return };
        let kind = self.shape.size() - 1;
        let d = &DIRT[kind];
        if kind != self.kind {
            self.kind = kind;
            self.bend.iter_mut().for_each(|b| b.settle(s));
        }
        let (low, high) = (corner(v[P::D_LOW], rate), corner(v[P::D_HIGH], rate));
        let whole = v[P::D_HIGH] > 19_000.0;
        let mut rest = [[0f32; SLICE]; 2];
        for (ear, x) in [&mut *l, &mut *r].into_iter().enumerate() {
            for (v, o) in x.iter_mut().zip(&mut rest[ear]) {
                let below = self.split[ear][0].low(*v, low);
                let up = *v - below;
                let band = if whole { up } else { self.split[ear][1].low(up, high) };
                *o = below + up - band;
                *v = band;
            }
        }
        let energy = |a: &[f32], b: &[f32]| a.iter().chain(b).map(|x| x * x).sum::<f32>() / n as f32;
        let before = energy(l, r);
        if d.low > 0.0 {
            self.bands[0].tune(LOW_CUT, d.low, 0.0, 0.7, rate);
            self.bands[0].run(l, r);
        }
        let gain = db(d.push + v[P::D_DRIVE] * more) as f64;
        for (ear, x) in [&mut *l, &mut *r].into_iter().enumerate() {
            let mut buf = [0f64; SLICE];
            for (b, v) in buf.iter_mut().zip(x.iter()) {
                *b = *v as f64 * gain;
            }
            let bend = &mut self.bend[ear];
            self.fast[ear].process(&mut buf[..n], |fast| {
                for v in fast {
                    *v = bend.tick(s, *v);
                }
            });
            for (v, b) in x.iter_mut().zip(&buf) {
                *v = self.calm[ear].high(*b as f32, corner(12.0, rate));
            }
        }
        self.bands[1].tune(HIGH_CUT, d.high.min(rate * 0.45), 0.0, 0.7, rate);
        self.bands[1].run(l, r);
        let tone = v[P::D_TONE];
        if tone.abs() > 0.01 {
            self.bands[2].tune(3, 1600.0, 14.0 * tone, 0.6, rate);
            self.bands[2].run(l, r);
        }
        let after = energy(l, r);
        let (from, to) = self.even.step(before, after, 1.0 / gain as f32, n, rate);
        for i in 0..n {
            let g = mix(from, to, i as f32 / n as f32);
            l[i] = l[i] * g + rest[0][i];
            r[i] = r[i] * g + rest[1][i];
        }
    }
}

impl Little {
    fn run(&mut self, v: &Values, more: f32, tempo: f32, l: &mut [f32], r: &mut [f32], rate: f32) {
        let n = l.len();
        let goal = (seconds(v[P::E_TIME], v.pick(P::E_SYNC), tempo).min(2.0) * rate).max(SLICE as f32 + 8.0);
        if self.time == 0.0 {
            self.time = goal;
        }
        let from = self.time;
        self.time += ((goal - from) * glide(0.09, rate / n as f32)).clamp(-0.75 * n as f32, 0.75 * n as f32);
        if (goal - self.time).abs() < 0.02 {
            self.time = goal;
        }
        let mut wet = [[0f32; SLICE]; 2];
        // A little more, so that a longer one is there before the head gets that far.
        self.ring.need(goal.max(from) as usize + 1000);
        for (w, ring) in wet.iter_mut().zip(self.ring.peek().into_iter().flatten()) {
            ring.bend(from, self.time, &mut w[..n]);
        }
        let name = ECHO_FROM[v.pick(P::E_KIND).min(ECHO_FROM.len() - 1)];
        let style = ECHOES.iter().find(|s| s.name == name).unwrap_or(&ECHOES[0]);
        let [a, b] = &mut wet;
        let (a, b) = (&mut a[..n], &mut b[..n]);
        self.stage.run(style, 3.0, more, a, b, rate);
        let tone = v[P::E_TONE];
        if tone.abs() > 0.02 {
            let c = corner(if tone < 0.0 { 9000.0 * (4.5 * tone).exp2() } else { 60.0 * (5.0 * tone).exp2() }, rate);
            for (x, pole) in [&mut *a, &mut *b].into_iter().zip(&mut self.tone) {
                for x in x {
                    *x = if tone < 0.0 { pole.low(*x, c) } else { pole.high(*x, c) };
                }
            }
        }
        let back = v[P::E_BACK];
        let peak = a.iter().zip(l.iter()).chain(b.iter().zip(r.iter())).fold(0f32, |m, (y, x)| m.max((x + y * back).abs()));
        self.limit.0 = peak.max(self.limit.0 * (1.0 - glide(0.12, rate / n as f32)));
        let was = self.limit.1;
        self.limit.1 = (1.2 / self.limit.0.max(1e-6)).min(1.0);
        let wet = v[P::E_MIX] * 1.6 * more.min(1.5);
        let mut rings = self.ring.get().map(|r| r.iter_mut());
        for (y, x) in [(a, l), (b, r)] {
            let mut next = [0f32; SLICE];
            for i in 0..n {
                next[i] = (x[i] + y[i] * back) * mix(was, self.limit.1, i as f32 / n as f32);
                x[i] += y[i] * wet;
            }
            if let Some(ring) = rings.as_mut().and_then(Iterator::next) {
                ring.push(&next[..n]);
            }
        }
    }
}

impl Engine for Tape {
    fn latency(&self) -> usize {
        self.dry.late
    }

    fn event(&mut self, e: Event, _v: &Values, _ctx: &mut Ctx) {
        if e == Event::Panic {
            self.echo.ring.clear();
            self.space.clear();
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let now = n as f32 / rate;
        let per = rate / n as f32;
        self.read_tables(ctx);

        // The curve that moves everything.
        let long = seconds(v[P::FLUX_TIME], v.pick(P::FLUX_SYNC), ctx.tempo);
        self.flux.0 = if v.pick(P::FLUX_SYNC) > 0 && ctx.playing {
            (ctx.beat as f32 * 60.0 / ctx.tempo / long).rem_euclid(1.0)
        } else {
            (self.flux.0 + now / long.max(0.05)).fract()
        };
        self.flux.1 = curve_at(&self.curve, self.flux.0);
        let (deep, wear) = (v[P::FLUX], v[P::WEAR]);
        let rough = v[P::FLUX_ROUGH];
        let more: [f32; PARTS] = std::array::from_fn(|k| {
            let own = self.rough[k].step(6.0 * now / long.max(0.5));
            let f = self.flux.1 + rough * own;
            (wear * (1.0 + 2.0 * deep * v[FLUXES[k]] * f)).clamp(0.0, 3.0)
        });

        let level = io.l.iter().chain(io.r.iter()).fold(0f32, |a, x| a.max(x.abs()));
        self.input += (level - self.input) * if level > self.input { glide(0.004, per) } else { glide(0.22, per) };
        let mut dry = [[0f32; SLICE]; 2];
        dry[0][..n].copy_from_slice(io.l);
        dry[1][..n].copy_from_slice(io.r);
        {
            let [a, b] = &mut dry;
            self.dry.run(&mut a[..n], &mut b[..n]);
        }
        let gain = db(v[P::IN]);
        io.l.iter_mut().chain(io.r.iter_mut()).for_each(|x| *x *= gain);

        // A new order comes in while it is quiet for a moment.
        let fade = self.swap;
        if self.order != self.wanted {
            self.swap = (self.swap - now / 0.008).max(0.0);
            if self.swap == 0.0 {
                self.order = self.wanted;
            }
        } else {
            self.swap = (self.swap + now / 0.008).min(1.0);
        }

        for part in self.order {
            let goal = if v.on(SWITCHES[part]) { 1.0 } else { 0.0 };
            if self.on[part] < 0.0 {
                self.on[part] = goal;
            }
            let from = self.on[part];
            self.on[part] += (goal - from).clamp(-now / 0.015, now / 0.015);
            let to = self.on[part];
            let pad = match part {
                2 => Some(0),
                4 => Some(1),
                _ => None,
            };
            if from == 0.0 && to == 0.0 {
                if let Some(k) = pad {
                    self.pads[k].run(io.l, io.r);
                }
                match part {
                    1 => self.wobble.rest(),
                    2 => self.grit.shape.rest(),
                    5 => self.worn.rest(),
                    7 => self.echo.ring.rest(),
                    8 => self.space.rest(),
                    _ => {}
                }
                continue;
            }
            if from == 0.0 {
                // Nothing old comes back when a part is switched on again.
                match part {
                    1 => self.wobble.clear(),
                    5 => self.worn.clear(),
                    6 => self.codec.clear(),
                    7 => self.echo.ring.clear(),
                    8 => self.space.clear(),
                    _ => {}
                }
            }
            let mut old = [[0f32; SLICE]; 2];
            old[0][..n].copy_from_slice(io.l);
            old[1][..n].copy_from_slice(io.r);
            if let Some(k) = pad {
                let [a, b] = &mut old;
                self.pads[k].run(&mut a[..n], &mut b[..n]);
            }
            let k = more[part];
            let share = self.part(part, k, io.l, io.r, v, ctx);
            let (a, b) = (from * share, to * share);
            if a != 1.0 || b != 1.0 {
                for i in 0..n {
                    let t = mix(a, b, i as f32 / n as f32);
                    io.l[i] = mix(old[0][i], io.l[i], t);
                    io.r[i] = mix(old[1][i], io.r[i], t);
                }
            }
        }

        let (l, r) = (&mut *io.l, &mut *io.r);
        if v[P::LOW] > 21.0 {
            self.ends[0].tune(LOW_CUT, v[P::LOW], 0.0, 0.7, rate);
            self.ends[0].run(l, r);
        }
        if v[P::HIGH] < 19_500.0 {
            self.ends[1].tune(HIGH_CUT, v[P::HIGH], 0.0, 0.7, rate);
            self.ends[1].run(l, r);
        }
        let (straight, wet) = balance(v[P::MIX]);
        let wide = v[P::SPREAD];
        let from = self.out;
        self.out = (db(v[P::LEVEL]) * wet, db(v[P::LEVEL]) * straight);
        for i in 0..n {
            let t = i as f32 / n as f32;
            let (m, d) = (0.5 * (l[i] + r[i]), 0.5 * (l[i] - r[i]) * wide);
            let (g, h) = (mix(from.0, self.out.0, t) * mix(fade, self.swap, t), mix(from.1, self.out.1, t));
            l[i] = (m + d) * g + dry[0][i] * h;
            r[i] = (m - d) * g + dry[1][i] * h;
        }
        self.halt.run(v.on(P::STOP), (v[P::STOP_TIME], v[P::START_TIME]), v[P::STOP_BEND], l, r, rate);

        ctx.probe(10, self.flux.0);
        ctx.probe(11, self.flux.1);
        for (k, m) in more.iter().enumerate() {
            ctx.probe(12 + k, *m);
        }
        ctx.probe(21, self.halt.speed());
        ctx.probe(22, self.input);
        ctx.probe(23, ctx.tempo);
    }
}

impl Tape {
    /// Runs one part and says how much of it is heard.
    fn part(&mut self, part: usize, k: f32, l: &mut [f32], r: &mut [f32], v: &Values, ctx: &mut Ctx) -> f32 {
        let n = l.len();
        let rate = self.rate;
        let per = rate / n as f32;
        let pct = |p: P| (v[p] * k).clamp(0.0, 1.0);
        match part {
            0 => {
                let mut x = [[0f32; SLICE]; 2];
                let [a, b] = &mut x;
                self.noise.fill(v.pick(P::N_KIND), v[P::N_TONE], &mut a[..n], &mut b[..n]);
                let follow = (self.input * 5.0).min(1.0);
                let goal = db(v[P::N_LEVEL])
                    * k
                    * match v.pick(P::N_WHEN) {
                        1 => follow,
                        2 => 1.0 - 0.94 * follow,
                        3 => ctx.playing as u8 as f32,
                        _ => 1.0,
                    };
                let from = self.noise_gain;
                self.noise_gain += (goal - from) * glide(0.02, per);
                let wide = v[P::N_WIDTH];
                let mut top = 0f32;
                for i in 0..n {
                    let g = mix(from, self.noise_gain, i as f32 / n as f32);
                    let (m, d) = (0.5 * (x[0][i] + x[1][i]), 0.5 * (x[0][i] - x[1][i]) * wide);
                    l[i] += (m + d) * g;
                    r[i] += (m - d) * g;
                    top = top.max((m * g).abs());
                }
                ctx.probe(30, top);
                1.0
            }
            1 => {
                let u = Unsteady {
                    wow: ((v[P::W_WOW] * k).min(200.0), v[P::W_WOW_RATE]),
                    flutter: ((v[P::W_FLUTTER] * k).min(120.0), v[P::W_FLUTTER_RATE]),
                    chance: v[P::W_CHANCE],
                    apart: v[P::W_APART],
                };
                let off = self.wobble.run(&u, l, r, rate);
                ctx.probe(31, off);
                v[P::W_MIX]
            }
            2 => {
                self.grit.run(v, k, l, r, rate);
                v[P::D_MIX]
            }
            3 => {
                // More wear is a slower clock and fewer bits.
                let clock = (v[P::B_RATE] * (1.0 - k).exp2()).clamp(400.0, rate);
                let bits = (v[P::B_BITS] - 2.5 * (k - 1.0)).clamp(1.6, 16.0);
                let code = [Code::Even(bits), Code::Log(bits), Code::Range(bits), Code::Delta][v.pick(P::B_CODE).min(3)];
                let soft = v[P::B_SMOOTH];
                let edge = (clock * mix(1.6, 0.42, soft.sqrt())).min(0.46 * rate);
                if soft > 0.01 && edge < 0.45 * rate {
                    self.smooth[0].tune(HIGH_CUT, edge, 0.0, 0.8, rate);
                    self.smooth[0].run(l, r);
                }
                self.convert.run(if clock < rate * 0.98 { clock } else { 0.0 }, code, v[P::B_SHAKY], l, r, rate);
                if soft > 0.01 && edge < 0.45 * rate {
                    self.smooth[1].tune(HIGH_CUT, edge, 0.0, 0.8, rate);
                    self.smooth[1].run(l, r);
                }
                v[P::B_MIX]
            }
            4 => {
                let s = Setting {
                    speed: v.pick(P::T_SPEED),
                    tape: v.pick(P::T_TAPE),
                    level: v[P::T_LEVEL] + 6.0 * (k - 1.0),
                    bias: v[P::T_BIAS],
                    bump: v[P::T_BUMP],
                    dirt: pct(P::T_DIRT),
                    cross: pct(P::T_CROSS),
                    hiss: v[P::T_HISS],
                };
                self.deck.run(&s, l, r, rate);
                ctx.probe(34, self.deck.needle);
                1.0
            }
            5 => {
                let w = Wear {
                    level: v[P::M_LEVEL] * k,
                    holes: pct(P::M_HOLES),
                    long: v[P::M_LONG],
                    dull: pct(P::M_DULL),
                    skew: pct(P::M_SKEW),
                    print: pct(P::M_PRINT),
                    prints: v[P::M_PRINT] > 0.0,
                };
                let left = self.worn.run(&w, l, r, rate);
                ctx.probe(35, left);
                1.0
            }
            6 => {
                let p = Pack { kind: v.pick(P::L_KIND), amount: pct(P::L_AMOUNT), gaps: pct(P::L_GAPS), mix: v[P::L_MIX] };
                self.codec.run(&p, l, r);
                ctx.probe(36, self.codec.lost);
                1.0
            }
            7 => {
                self.echo.run(v, k, ctx.tempo, l, r, rate);
                1.0
            }
            _ => {
                let base = &ROOMS[v.pick(P::S_KIND).min(ROOMS.len() - 1)];
                let tone = v[P::S_TONE];
                let room = Room {
                    decay: base.decay * v[P::S_DECAY] * k.max(0.2).sqrt(),
                    predelay: v[P::S_PRE],
                    damp: base.damp * (1.6 * tone).exp2(),
                    low: base.low * (1.2 * tone).exp2(),
                    ..*base
                };
                let mut x = [[0f32; SLICE]; 2];
                x[0][..n].copy_from_slice(l);
                x[1][..n].copy_from_slice(r);
                let [a, b] = &mut x;
                self.space.process(&mut a[..n], &mut b[..n], &room);
                let wet = v[P::S_MIX] * 1.5 * k.min(1.6);
                for i in 0..n {
                    l[i] += x[0][i] * wet;
                    r[i] += x[1][i] * wet;
                }
                1.0
            }
        }
    }
}
