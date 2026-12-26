//! Hallwright: spaces of every kind. Most are sixteen lines that feed each other, with single
//! reflections from a calculated room before them; others are bursts, springs, or whole
//! responses.

mod face;
pub mod first;
pub mod kinds;
pub mod places;
mod plan;
mod sounds;
pub mod tank;
#[cfg(test)]
mod tests;

use crate::eq::{self, Band};
use crate::kit::{Blur, Duck, Ring, balance, seconds};
use crate::long::Long;
use first::{Burst, Early, Shape, Springs};
use kinds::{ERA_NAMES, ERAS, How, KINDS, Kind};
use places::{PLACES, Ready};
use std::any::Any;
use tank::{BANDS, CENTRES, Lanes, Motion, N, Setting, Tank};
use wright_core::common::SYNC;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Family, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::analyse::{Analyser, BANDS as SHOWN};
use wright_dsp::clip::SoftClip;
use wright_dsp::grain::Shift;
use wright_dsp::store::{Bin, Later, Reach};
use wright_dsp::{Pole, corner, db, glide, mix, span};

pub const PLACE_OF_BAND: &[&str] = &["Both", "Middle", "Sides"];

params! { P {
    "Space" {
        ALGO = Def::pick("algorithm", "Algorithm", kinds::NAMES, 6),
        SIZE = Def::num("size", "Size", 0.25, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        DECAY = Def::secs("decay", "Decay", 0.1, 60.0, 2.2),
        PRE = Def::secs("pre", "Pre-delay", 0.0, 1.0, 0.012),
        PRE_SYNC = Def::pick("pre_sync", "Pre-delay beat", SYNC, 0),
        PRE_BACK = Def::num("pre_back", "Repeats", 0.0, 0.95, 0.0, Unit::Percent),
        DISTANCE = Def::pct("distance", "Distance", 0.4),
        EARLY = Def::num("early", "Early", 0.0, 2.0, 1.0, Unit::Percent),
        LATE = Def::num("late", "Late", 0.0, 2.0, 1.0, Unit::Percent),
        SEND = Def::pct("send", "Early into late", 0.25),
        BUILD = Def::num("build", "Build-up", 0.0, 4.0, 1.0, Unit::Percent),
        DENSITY = Def::pct("density", "Density", 0.85),
        CROSS = Def::pct("cross", "Left meets right", 0.7),
        MOTION = Def::pct("motion", "Motion", 0.35),
        SPEED = Def::hz("speed", "Motion speed", 0.03, 6.0, 0.5),
        PLACE = Def::pick("place", "Place", places::NAMES, 3),
        TIMES = Def::num("times", "Decay of the place", 0.25, 4.0, 1.0, Unit::Percent).curved(Curve::Log)
    }
    "Decay curve" {
        D1_FREQ = Def::hz("d1_freq", "1 frequency", 20.0, 20_000.0, 60.0),
        D1_TIME = Def::num("d1_time", "1 decay", 0.25, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        D1_WIDE = Def::num("d1_wide", "1 width", 0.3, 3.0, 1.0, Unit::None),
        D2_FREQ = Def::hz("d2_freq", "2 frequency", 20.0, 20_000.0, 180.0),
        D2_TIME = Def::num("d2_time", "2 decay", 0.25, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        D2_WIDE = Def::num("d2_wide", "2 width", 0.3, 3.0, 1.0, Unit::None),
        D3_FREQ = Def::hz("d3_freq", "3 frequency", 20.0, 20_000.0, 500.0),
        D3_TIME = Def::num("d3_time", "3 decay", 0.25, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        D3_WIDE = Def::num("d3_wide", "3 width", 0.3, 3.0, 1.0, Unit::None),
        D4_FREQ = Def::hz("d4_freq", "4 frequency", 20.0, 20_000.0, 1500.0),
        D4_TIME = Def::num("d4_time", "4 decay", 0.25, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        D4_WIDE = Def::num("d4_wide", "4 width", 0.3, 3.0, 1.0, Unit::None),
        D5_FREQ = Def::hz("d5_freq", "5 frequency", 20.0, 20_000.0, 4500.0),
        D5_TIME = Def::num("d5_time", "5 decay", 0.25, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        D5_WIDE = Def::num("d5_wide", "5 width", 0.3, 3.0, 1.0, Unit::None),
        D6_FREQ = Def::hz("d6_freq", "6 frequency", 20.0, 20_000.0, 11_000.0),
        D6_TIME = Def::num("d6_time", "6 decay", 0.25, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        D6_WIDE = Def::num("d6_wide", "6 width", 0.3, 3.0, 1.0, Unit::None)
    }
    "Before" {
        B1_KIND = Def::pick("b1_kind", "1 kind", eq::KINDS, 4), B1_FREQ = Def::hz("b1_freq", "1 frequency", 20.0, 20_000.0, 60.0), B1_GAIN = Def::db("b1_gain", "1 gain", -24.0, 24.0, 0.0), B1_Q = Def::num("b1_q", "1 Q", 0.1, 12.0, 0.7, Unit::None).curved(Curve::Log),
        B2_KIND = Def::pick("b2_kind", "2 kind", eq::KINDS, 1), B2_FREQ = Def::hz("b2_freq", "2 frequency", 20.0, 20_000.0, 900.0), B2_GAIN = Def::db("b2_gain", "2 gain", -24.0, 24.0, 0.0), B2_Q = Def::num("b2_q", "2 Q", 0.1, 12.0, 0.7, Unit::None).curved(Curve::Log),
        B3_KIND = Def::pick("b3_kind", "3 kind", eq::KINDS, 0), B3_FREQ = Def::hz("b3_freq", "3 frequency", 20.0, 20_000.0, 14_000.0), B3_GAIN = Def::db("b3_gain", "3 gain", -24.0, 24.0, 0.0), B3_Q = Def::num("b3_q", "3 Q", 0.1, 12.0, 0.7, Unit::None).curved(Curve::Log)
    }
    "After" {
        A1_KIND = Def::pick("a1_kind", "1 kind", eq::KINDS, 0), A1_FREQ = Def::hz("a1_freq", "1 frequency", 20.0, 20_000.0, 80.0), A1_GAIN = Def::db("a1_gain", "1 gain", -24.0, 24.0, 0.0), A1_Q = Def::num("a1_q", "1 Q", 0.1, 12.0, 0.7, Unit::None).curved(Curve::Log), A1_ON = Def::pick("a1_on", "1 on", PLACE_OF_BAND, 0),
        A2_KIND = Def::pick("a2_kind", "2 kind", eq::KINDS, 1), A2_FREQ = Def::hz("a2_freq", "2 frequency", 20.0, 20_000.0, 250.0), A2_GAIN = Def::db("a2_gain", "2 gain", -24.0, 24.0, 0.0), A2_Q = Def::num("a2_q", "2 Q", 0.1, 12.0, 0.7, Unit::None).curved(Curve::Log), A2_ON = Def::pick("a2_on", "2 on", PLACE_OF_BAND, 0),
        A3_KIND = Def::pick("a3_kind", "3 kind", eq::KINDS, 1), A3_FREQ = Def::hz("a3_freq", "3 frequency", 20.0, 20_000.0, 800.0), A3_GAIN = Def::db("a3_gain", "3 gain", -24.0, 24.0, 0.0), A3_Q = Def::num("a3_q", "3 Q", 0.1, 12.0, 0.7, Unit::None).curved(Curve::Log), A3_ON = Def::pick("a3_on", "3 on", PLACE_OF_BAND, 0),
        A4_KIND = Def::pick("a4_kind", "4 kind", eq::KINDS, 1), A4_FREQ = Def::hz("a4_freq", "4 frequency", 20.0, 20_000.0, 2500.0), A4_GAIN = Def::db("a4_gain", "4 gain", -24.0, 24.0, 0.0), A4_Q = Def::num("a4_q", "4 Q", 0.1, 12.0, 0.7, Unit::None).curved(Curve::Log), A4_ON = Def::pick("a4_on", "4 on", PLACE_OF_BAND, 0),
        A5_KIND = Def::pick("a5_kind", "5 kind", eq::KINDS, 3), A5_FREQ = Def::hz("a5_freq", "5 frequency", 20.0, 20_000.0, 7000.0), A5_GAIN = Def::db("a5_gain", "5 gain", -24.0, 24.0, 0.0), A5_Q = Def::num("a5_q", "5 Q", 0.1, 12.0, 0.7, Unit::None).curved(Curve::Log), A5_ON = Def::pick("a5_on", "5 on", PLACE_OF_BAND, 0),
        A6_KIND = Def::pick("a6_kind", "6 kind", eq::KINDS, 0), A6_FREQ = Def::hz("a6_freq", "6 frequency", 20.0, 20_000.0, 16_000.0), A6_GAIN = Def::db("a6_gain", "6 gain", -24.0, 24.0, 0.0), A6_Q = Def::num("a6_q", "6 Q", 0.1, 12.0, 0.7, Unit::None).curved(Curve::Log), A6_ON = Def::pick("a6_on", "6 on", PLACE_OF_BAND, 0)
    }
    "Pitch" {
        SHIMMER = Def::pct("shimmer", "Pitched part", 0.0),
        VOICE1 = Def::semi("voice1", "First voice", -24.0, 24.0, 12.0),
        VOICE2 = Def::semi("voice2", "Second voice", -24.0, 24.0, 7.0),
        BLEND = Def::pct("blend", "Second voice level", 0.0),
        CLIMB = Def::pct("climb", "Climbs on", 0.4),
        SHIM_TONE = Def::hz("shim_tone", "Pitched treble", 500.0, 18_000.0, 6500.0)
    }
    "Character" {
        ERA = Def::pick("era", "Era", ERA_NAMES, 0),
        THICK = Def::pct("thick", "Thickness", 0.0)
    }
    "Dynamics" {
        FREEZE = Def::switch("freeze", "Freeze", false),
        DUCK = Def::num("duck", "Ducking", 0.0, 30.0, 0.0, Unit::Db),
        DUCK_AT = Def::db("duck_at", "Ducking from", -50.0, 0.0, -30.0),
        DUCK_TIME = Def::secs("duck_time", "Ducking release", 0.03, 2.0, 0.25),
        DUCK_SIDE = Def::switch("duck_side", "Duck from second input", false),
        GATE = Def::switch("gate", "Gate", false),
        GATE_AT = Def::db("gate_at", "Gate opens at", -60.0, 0.0, -28.0),
        GATE_TIME = Def::secs("gate_time", "Gate stays open", 0.02, 2.0, 0.22),
        GATE_SYNC = Def::pick("gate_sync", "Gate beat", SYNC, 0),
        GATE_FALL = Def::secs("gate_fall", "Gate falls", 0.005, 1.0, 0.03)
    }
    "Output" {
        SPREAD = Def::num("spread", "Width", 0.0, 2.0, 1.0, Unit::Percent),
        MIX = Def::pct("wet", "Mix", 0.3)
    }
} }

pub const D_BANDS: usize = 6;
pub const B_BANDS: usize = 3;
pub const A_BANDS: usize = 6;

pub const SPEC: Spec = Spec {
    name: "Hallwright",
    id: "hallwright",
    tagline: "Rooms, halls, plates, springs and spaces that cannot be built",
    family: Family::Effect,
    side: true,
    size: (1120.0, 640.0),
    theme: Theme::new(0xe9e2d2, 0xf3eee1, 0x2b3038, 0xb5452c)
        .second(0x2d6a8c)
        .dim(0x6d6a62)
        .line(0xb9b09c)
        .glass(0xf8f4e9)
        .knob(Knob::Sketch, 0xfaf6ec)
        .surface(Surface::Paper)
        .faces(Face::Sans, Face::Serif)
        .round(2.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Hall::new(rate)),
    heavy: Some(|order, shared, rate| Box::new(places::build(order, shared, rate)) as Box<dyn Any + Send>),
    face: face::draw,
    ..Spec::BASE
};

/// The drawn curve: how much longer or shorter than the knob says it rings at a frequency. The
/// first band holds everything below it, the last one everything above.
pub fn curve(bands: &[[f32; 3]; D_BANDS], freq: f32) -> f32 {
    let mut octaves = 0.0;
    for (k, [f, time, wide]) in bands.iter().enumerate() {
        let x = (freq / f).log2();
        let inside = (k == 0 && x < 0.0) || (k == D_BANDS - 1 && x > 0.0);
        octaves += time.log2() * if inside { 1.0 } else { (-0.5 * (x / (0.55 * wide)).powi(2)).exp() };
    }
    octaves.clamp(-3.0, 2.5).exp2()
}

/// Predelay lines are this long, in seconds.
const PRE: f32 = 8.2;

/// An old converter: narrow, coarse, with a scale that follows the loudness.
#[derive(Default)]
struct Old {
    filter: [Band; 2],
    held: [f32; 2],
    phase: f32,
}

impl Old {
    fn run(&mut self, l: &mut [f32], r: &mut [f32], band: f32, bits: f32, rate: f32) {
        if band <= 0.0 || band > rate * 0.45 {
            return;
        }
        self.filter[0].tune(5, band, 0.0, 0.62, rate);
        self.filter[0].run(l, r);
        if bits <= 0.0 {
            return;
        }
        let step = (band * 2.3 / rate).min(1.0);
        let fine = (-(bits - 1.0)).exp2();
        for (x, y) in l.iter_mut().zip(r.iter_mut()) {
            self.phase += step;
            if self.phase >= 1.0 {
                self.phase -= 1.0;
                for (h, v) in self.held.iter_mut().zip([*x, *y]) {
                    let range = [1.0f32, 0.25, 0.0625, 0.015_625].into_iter().rfind(|s| v.abs() < *s).unwrap_or(1.0);
                    let q = fine * range;
                    *h = (v / q).round() * q;
                }
            }
            [*x, *y] = self.held;
        }
    }
}

struct Hall {
    rate: f32,
    kind: usize,
    /// Fades the wet part away while the algorithm changes.
    swap: f32,
    /// The tank has to take its lengths at once.
    fresh: bool,
    before: [Band; B_BANDS],
    after: [Band; A_BANDS],
    old: Old,
    clean: [Band; 2],
    /// What comes in, for the pre-delay and the first reflections, and the same smeared.
    pre: Reach<[Ring; 2]>,
    soft: Reach<[Ring; 2]>,
    pre_len: f32,
    smear: [Vec<Blur>; 2],
    spread: Vec<[[f32; 2]; 2]>,
    tank: Tank,
    lens: [f32; N],
    blurs: [f32; N],
    lens_for: (usize, f32),
    early: Early,
    burst: Burst,
    springs: Later<Springs>,
    /// The response that is heard, and the one before as long as it fades out.
    places: [Option<Box<[Long; 2]>>; 2],
    old_places: Bin<[Long; 2]>,
    place_fade: f32,
    picture: Option<[f32; 96]>,
    voices: Later<[[Shift; 2]; 2]>,
    shim: [Pole; 2],
    shim_low: [Pole; 2],
    again: [[f32; SLICE]; 2],
    clip: [SoftClip; 2],
    calm: [Pole; 2],
    squash: f32,
    duck: Duck,
    gate: (f32, f32),
    wet: (f32, f32),
    frozen: f32,
    input: f32,
    /// Loudness of what comes in, and how hard it pushes the old sound out of an endless space.
    flow: f32,
    push: f32,
    quiet: usize,
    seen: Later<Analyser>,
    history: usize,
    history_at: f32,
    history_top: f32,
}

impl Hall {
    fn new(rate: f32) -> Self {
        let blur = || (0..8).map(|_| Blur::new((0.2 * rate) as usize)).collect::<Vec<_>>();
        Self {
            rate,
            kind: usize::MAX,
            swap: 0.0,
            fresh: true,
            before: Default::default(),
            after: Default::default(),
            old: Old::default(),
            clean: Default::default(),
            pre: Reach::new(((PRE * rate) as usize + 128).next_power_of_two() - 128),
            soft: Reach::new((3.2 * rate) as usize),
            pre_len: 0.0,
            smear: [blur(), blur()],
            spread: vec![[[0.0; 2]; 2]; 32],
            tank: Tank::new(rate),
            lens: [1000.0; N],
            blurs: [100.0; N],
            lens_for: (usize::MAX, 0.0),
            early: Early::new(rate),
            burst: Burst::new(rate),
            springs: Later::new(move |_| Springs::new(rate)),
            places: [None, None],
            old_places: Bin::new(),
            place_fade: 1.0,
            picture: None,
            voices: Later::new(move |_| [0; 2].map(|_| [Shift::new(rate, 92.0), Shift::new(rate, 71.0)])),
            shim: Default::default(),
            shim_low: Default::default(),
            again: [[0.0; SLICE]; 2],
            clip: Default::default(),
            calm: Default::default(),
            squash: 0.0,
            duck: Duck::default(),
            gate: (0.0, 0.0),
            wet: (0.0, 0.3),
            frozen: 0.0,
            input: 0.0,
            flow: 0.0,
            push: 0.0,
            quiet: usize::MAX / 2,
            seen: Later::new(move |_| Analyser::new(rate)),
            history: 0,
            history_at: 0.0,
            history_top: 0.0,
        }
    }

    fn clear(&mut self) {
        self.pre.clear();
        self.soft.clear();
        self.smear.iter_mut().flatten().for_each(Blur::clear);
        self.spread.fill([[0.0; 2]; 2]);
        self.tank.clear();
        self.early.clear();
        self.burst.clear();
        if let Some(s) = self.springs.get() {
            s.clear();
        }
        self.voices.get().into_iter().flatten().flatten().for_each(Shift::clear);
        self.again = [[0.0; SLICE]; 2];
    }

    fn bands(v: &Values) -> [[f32; 3]; D_BANDS] {
        std::array::from_fn(|k| std::array::from_fn(|j| v.nth(P::D1_FREQ, 3 * k + j)))
    }

    /// Lengths for a kind and a size. The search for primes runs only when they change.
    fn measure(&mut self, kind: usize, size: f32) {
        if self.lens_for.0 == kind && (size / self.lens_for.1 - 1.0).abs() < 0.004 {
            return;
        }
        self.lens_for = (kind, size);
        let k = &KINDS[kind];
        let most = tank::LONGEST * 950.0;
        self.lens = tank::lengths((k.lines.0 * size).max(1.4), (k.lines.1 * size).min(most), self.rate, 11);
        let s = size.powf(0.6);
        self.blurs = tank::lengths((k.blurs.0 * s).max(1.0), (k.blurs.1 * s).min(58.0), self.rate, 23);
    }

    /// Length of a smear in samples. Each one is shorter than the last, a little different on both
    /// sides.
    fn smear_len(&self, k: &Kind, size: f32, ear: usize, j: usize) -> f32 {
        let s = size.clamp(0.25, 2.0).powf(0.5);
        let ms = k.smear.1 * s * 0.71f32.powi(j as i32) * if ear == 0 { 1.0 } else { 1.0 + 0.063 * if j % 2 == 0 { 1.0 } else { -1.0 } };
        (ms.max(0.95) * self.rate / 1000.0).round().max(SLICE as f32 + 8.0).min(0.19 * self.rate)
    }

    fn smear(&mut self, a: &mut [f32], b: &mut [f32], k: &Kind, size: f32, density: f32) {
        let g = k.smear.2 * density;
        if g < 0.02 {
            return;
        }
        for (ear, x) in [a, b].into_iter().enumerate() {
            for j in 0..k.smear.0.min(self.smear[ear].len()) {
                let len = self.smear_len(k, size, ear, j);
                let blur = &mut self.smear[ear][j];
                blur.len.goal = len;
                if self.fresh {
                    blur.len.now = blur.len.goal;
                }
                blur.run(x, g, (0.0, 0.0));
            }
        }
    }

    /// Gives every part the memory that this setting needs, also while nothing comes in, so that it
    /// is there when the music begins. `next` is the algorithm that is about to come.
    fn fit(&mut self, v: &Values, next: usize, tempo: f32) {
        let (rate, size) = (self.rate, v[P::SIZE]);
        let k = &KINDS[self.kind];
        let mut far = (seconds(v[P::PRE], v.pick(P::PRE_SYNC), tempo).min(8.0) * rate).max(self.pre_len);
        if k.early > 0.0 && v[P::EARLY] > 0.0 {
            // No image is further away than four and a quarter times the longest side.
            let s = shape_of(k, coarse(size, 24.0), 0.0);
            far += (4.3 * s.wide.max(s.high).max(s.deep) / first::SOUND + 0.003) * rate;
        }
        self.pre.need(far as usize + 600);
        let soft = match k.how {
            How::Tank => k.build * v[P::BUILD] * size.clamp(0.4, 2.0) * 0.001,
            How::Burst(_) => burst_of(v[P::DECAY], size),
            _ => -1.0,
        };
        if soft < 0.0 {
            self.soft.rest();
        } else {
            self.soft.need((soft.min(3.0) * rate) as usize + 4 * SLICE);
        }
        if [k, &KINDS[next]].iter().any(|k| k.how == How::Springs) {
            self.springs.need(1);
        } else {
            self.springs.rest();
        }
        if v[P::SHIMMER] > 0.001 {
            self.voices.need(1);
        } else {
            self.voices.rest();
        }
        if !matches!(k.how, How::Place | How::Own) {
            self.place_fade = 1.0;
        }
        if self.place_fade >= 1.0 {
            self.old_places.throw(&mut self.places[1]);
        }
        let used = if k.smear.2 * v[P::DENSITY] * 1.12 < 0.02 { 0 } else { k.smear.0 };
        for ear in 0..2 {
            for j in 0..self.smear[ear].len() {
                if j < used {
                    let len = self.smear_len(k, size, ear, j);
                    self.smear[ear][j].keep(len);
                } else {
                    self.smear[ear][j].rest();
                }
            }
        }
    }

    /// A chain that lets low tones arrive later than high ones.
    fn draw_apart(&mut self, a: &mut [f32], b: &mut [f32], count: usize) {
        let d = 4.0 * self.rate / 48_000.0;
        let c = (1.0 - d) / (1.0 + d);
        for s in &mut self.spread[..count] {
            for (x, y) in a.iter_mut().zip(b.iter_mut()) {
                let v = [*x, *y];
                for ear in 0..2 {
                    let out = c * (v[ear] - s[1][ear]) + s[0][ear];
                    s[0][ear] = v[ear];
                    s[1][ear] = out;
                }
                [*x, *y] = s[1];
            }
        }
    }
}

/// The room of an algorithm at a size.
pub fn shape_of(kind: &Kind, size: f32, distance: f32) -> Shape {
    Shape { wide: kind.room[0] * size, high: kind.room[1] * size.powf(0.8), deep: kind.room[2] * size, walls: kind.walls, distance }
}

/// Seconds of a burst.
fn burst_of(decay: f32, size: f32) -> f32 {
    (decay * size.powf(0.3)).clamp(0.04, 3.0)
}

/// Rounds in the logarithm, so that slow work is not asked for again with every little move.
fn coarse(x: f32, per_octave: f32) -> f32 {
    ((x.max(1e-3).log2() * per_octave).round() / per_octave).exp2()
}

impl Engine for Hall {
    fn event(&mut self, e: Event, _v: &Values, _ctx: &mut Ctx) {
        if e == Event::Panic {
            self.clear();
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.seen.show(ctx.watched());
        let n = io.l.len();
        let rate = self.rate;
        let now = n as f32 / rate;
        let per = rate / n as f32;
        let wanted = v.pick(P::ALGO).min(KINDS.len() - 1);
        if wanted != self.kind {
            let first = self.kind == usize::MAX;
            self.swap -= if first { 1.0 } else { now / 0.012 };
            if self.swap <= 0.0 {
                self.swap = if first { 1.0 } else { 0.0 };
                self.fresh = true;
                self.kind = wanted;
                self.clear();
                self.lens_for.0 = usize::MAX;
            }
        } else {
            self.swap = (self.swap + now / 0.004).min(1.0);
        }
        let k = &KINDS[self.kind];
        let (size, decay) = (v[P::SIZE], v[P::DECAY]);
        let freeze = v.on(P::FREEZE);
        let era = &ERAS[v.pick(P::ERA).min(ERAS.len() - 1)];
        let bands = Self::bands(v);
        let drawn: [f32; BANDS] = CENTRES.map(|f| curve(&bands, f));

        // The helper calculates whole responses.
        let what = match k.how {
            How::Place => 1.0 + v[P::PLACE],
            How::Own => -1.0,
            _ => 0.0,
        };
        let mut order = [0f32; 12];
        if what != 0.0 {
            order[0] = what;
            order[1] = coarse(size, 12.0);
            for (o, x) in order[3..].iter_mut().zip(drawn) {
                *o = coarse(x * v[P::TIMES], 6.0);
            }
        }
        ctx.order(order);

        let level = io.l.iter().chain(io.r.iter()).fold(0f32, |a, x| a.max(x.abs()));
        self.input = level.max(self.input * (1.0 - glide(0.25, per)));
        if level > 1e-6 {
            self.quiet = 0;
        } else {
            self.quiet = self.quiet.saturating_add(n);
        }
        let rest = decay.max(0.5) * 2.2 * v[P::TIMES].max(1.0) + PRE + 1.0;
        let holds = freeze || KINDS[self.kind].sight == kinds::Sight::Endless;
        let asleep = !holds && self.quiet as f32 > rest * rate && self.wet.0 < 1e-6;
        let (dry, wet) = balance(v[P::MIX]);
        self.fit(v, wanted, ctx.tempo);
        self.measure(self.kind, size);
        let motion = v[P::MOTION];
        let sway = motion * motion * 2.4 * k.depth * era.motion * rate / 1000.0 * size.clamp(0.2, 1.0);
        let blur_gain = k.blurs.2 * v[P::DENSITY].min(0.95) * 1.1;
        if asleep {
            self.tank.keep(&self.lens, (blur_gain > 0.0).then_some(&self.blurs), sway);
            // A response that arrives in silence is heard whole from the first moment.
            self.place_fade = 1.0;
            for x in io.l.iter_mut().chain(io.r.iter_mut()) {
                *x *= dry;
            }
            return;
        }

        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        a[..n].copy_from_slice(io.l);
        b[..n].copy_from_slice(io.r);
        let (a, b) = (&mut a[..n], &mut b[..n]);

        // Into the space: equaliser, old converters, pre-delay.
        let goal = if freeze { 1.0 } else { 0.0 };
        let held = self.frozen;
        self.frozen += (goal - self.frozen).clamp(-now / 0.03, now / 0.03);
        if held > 0.0 || self.frozen > 0.0 {
            for i in 0..n {
                let g = 1.0 - mix(held, self.frozen, i as f32 / n as f32);
                a[i] *= g;
                b[i] *= g;
            }
        }
        for (j, band) in self.before.iter_mut().enumerate() {
            band.tune(
                v.nth(P::B1_KIND, 4 * j) as usize,
                v.nth(P::B1_KIND, 4 * j + 1),
                v.nth(P::B1_KIND, 4 * j + 2),
                v.nth(P::B1_KIND, 4 * j + 3),
                rate,
            );
            band.run(a, b);
        }
        let old_band = [k.band, era.band].into_iter().filter(|x| *x > 0.0).fold(f32::MAX, f32::min);
        let old_band = if old_band == f32::MAX { 0.0 } else { old_band };
        let bits = [k.bits, era.bits].into_iter().filter(|x| *x > 0.0).fold(32.0, f32::min);
        self.old.run(a, b, old_band, if bits < 32.0 { bits } else { 0.0 }, rate);
        let pre = seconds(v[P::PRE], v.pick(P::PRE_SYNC), ctx.tempo).min(8.0) * rate;
        // Lengths jump with the tempo and glide with the knob.
        self.pre_len = if (pre - self.pre_len).abs() > 0.02 * rate { pre } else { self.pre_len + (pre - self.pre_len) * glide(0.05, per) };
        if self.fresh {
            self.pre_len = pre;
        }
        let pre = if (pre - self.pre_len).abs() < 0.5 { pre } else { self.pre_len };
        let whole = pre.round() as usize;
        let back = v[P::PRE_BACK];
        if back > 0.0 && whole > SLICE {
            for (x, ring) in [&mut *a, &mut *b].into_iter().zip(self.pre.peek().into_iter().flatten()) {
                let mut e = [0f32; SLICE];
                ring.read(whole, &mut e[..n]);
                for (x, e) in x.iter_mut().zip(e) {
                    *x += e * back;
                }
            }
        }
        match self.pre.get() {
            Some(pre) => {
                for (ring, x) in pre.iter_mut().zip([&mut *a, &mut *b]) {
                    ring.push(x);
                    ring.read_after(whole, x);
                }
            }
            None => {
                a.fill(0.0);
                b.fill(0.0);
            }
        }

        // Decay in every band.
        let endless = k.sight == kinds::Sight::Endless;
        let mut loss: [f32; BANDS] = std::array::from_fn(|j| 60.0 / (decay * k.tilt[j] * drawn[j]).clamp(0.03, 300.0));
        if endless {
            // New sound pushes the old one out, as far as it is louder than it.
            let new = a.iter().chain(b.iter()).map(|x| x * x).sum::<f32>() / (2 * n) as f32;
            self.flow += (new - self.flow) * (3.0 * now).min(1.0);
            let playing = new > 0.02 * self.flow && self.flow > 1e-8;
            let push = if playing { (1.6 * self.tank.energy() / self.flow - 0.5).clamp(0.0, 1.0) } else { 0.0 };
            self.push += (push - self.push) * (12.0 * now).min(1.0);
            // Coarse steps, because every new value means new filters.
            let push = (self.push * 24.0).round() / 24.0;
            loss = loss.map(|x| 0.12 + x * 3.0 * push);
        }
        let middle = loss[3..6].iter().sum::<f32>() / 3.0;

        // Pitched voices, from what comes in and from what is already there.
        let shimmer = v[P::SHIMMER];
        if shimmer > 0.001
            && let Some(voices) = self.voices.get()
        {
            let climb = v[P::CLIMB];
            let ratio = [(v[P::VOICE1] / 12.0).exp2(), (v[P::VOICE2] / 12.0).exp2()];
            let second = v[P::BLEND];
            let top = corner(v[P::SHIM_TONE], rate);
            let low = corner(90.0, rate);
            for ear in 0..2 {
                let x: &mut [f32] = if ear == 0 { &mut *a } else { &mut *b };
                for i in 0..n {
                    let source = x[i] * (1.0 - climb) + self.again[ear][i] * climb;
                    let mut y = voices[ear][0].tick(source, ratio[0] * if ear == 0 { 1.0012 } else { 0.9988 });
                    if second > 0.001 {
                        y = y * (1.0 - 0.5 * second)
                            + second * voices[ear][1].tick(source, ratio[1] * if ear == 0 { 0.9991 } else { 1.0009 });
                    }
                    let y = self.shim_low[ear].high(self.shim[ear].low(y, top), low);
                    x[i] = x[i] * (1.0 - 0.55 * shimmer) + wright_dsp::soft(y * shimmer * 1.1);
                }
            }
        }

        let density = v[P::DENSITY] * 1.12;
        let (mut early, mut late) = ([[0f32; SLICE]; 2], [[0f32; SLICE]; 2]);
        let far = v[P::DISTANCE];
        let mut smeared = [[0f32; SLICE]; 2];
        smeared[0][..n].copy_from_slice(a);
        smeared[1][..n].copy_from_slice(b);
        {
            let [p, q] = &mut smeared;
            self.smear(&mut p[..n], &mut q[..n], k, size, density);
            if k.spread > 0 {
                self.draw_apart(&mut p[..n], &mut q[..n], k.spread);
            }
        }
        if k.early > 0.0 && v[P::EARLY] > 0.0 {
            let shape = shape_of(k, coarse(size, 24.0), (far * 40.0).round() / 40.0);
            let [p, q] = &mut early;
            if let Some(pre) = self.pre.peek() {
                self.early.run(pre, whole, shape, mix(1.1, 0.6, far), &mut p[..n], &mut q[..n]);
            }
        }
        let into = v[P::SEND] * k.early.min(1.0) * 0.6;
        for ear in 0..2 {
            for i in 0..n {
                smeared[ear][i] += into * early[ear][i];
            }
            if let Some(soft) = self.soft.get() {
                soft[ear].push(&smeared[ear][..n]);
            }
        }

        // The tank. The other kinds use it only to hold a frozen sound.
        let main = k.how == How::Tank;
        let set = Setting {
            lens: self.lens,
            blurs: self.blurs,
            blur_gain,
            mixing: k.mixing,
            cross: v[P::CROSS],
            loss: if main { loss } else { [60.0 / 0.7; BANDS] },
            depth: sway,
            speed: v[P::SPEED] * k.speed,
            motion: if main { k.motion } else { Motion::Drift },
            freeze,
            grain: if bits < 32.0 { (-(bits + 2.0)).exp2() } else { 0.0 },
            stepped: era.stepped || k.bits == 11.0,
        };
        if std::mem::take(&mut self.fresh) {
            self.tank.jump(&set);
        }
        let mean = set.lens.iter().sum::<f32>() / N as f32 / rate;
        let long = (60.0 / middle / 1.5).clamp(0.05, 40.0).powf(0.35);
        let keep = 1.0 - 10f32.powf(-(if endless { 60.0 / decay } else { middle }) * mean / 10.0);
        let feed = (0.55 * keep * long).sqrt();
        let mut lanes: Lanes = [[0.0; SLICE]; N];
        match k.how {
            How::Tank => {
                let build = k.build * v[P::BUILD] * size.clamp(0.4, 2.0) * 0.001 * rate;
                for (j, lane) in lanes.iter_mut().enumerate() {
                    let t = (j % 8) as f32 / 7.0;
                    let sign = if j.count_ones() % 2 == 0 { 1.0 } else { -1.0 };
                    let mut part = [0f32; SLICE];
                    if let Some(soft) = self.soft.peek() {
                        soft[j / 8].read_after(((build * t) as usize).min((3.0 * rate) as usize), &mut part[..n]);
                    }
                    for i in 0..n {
                        lane[i] = part[i] * feed * sign;
                    }
                }
            }
            How::Burst(course) => {
                let extra: [f32; BANDS] = std::array::from_fn(|j| {
                    60.0 / decay.min(3.0) * (1.0 / drawn[j] - 1.0) + 9.0 * (CENTRES[j] / 9000.0).min(1.0) / decay.min(3.0)
                });
                let [p, q] = &mut late;
                if let Some(soft) = self.soft.peek() {
                    self.burst.run(soft, 0, burst_of(decay, size), course, &extra, &mut p[..n], &mut q[..n]);
                }
                late.iter_mut().flatten().for_each(|x| *x *= 0.72);
            }
            How::Springs => {
                for ear in 0..2 {
                    let x: &[f32] = if ear == 0 { &*a } else { &*b };
                    let y: &[f32] = if ear == 0 { &*b } else { &*a };
                    for i in 0..n {
                        late[ear][i] = mix(x[i], 0.5 * (x[i] + y[i]), v[P::CROSS]) * 1.05 * (keep.sqrt() * long).clamp(0.25, 1.0);
                    }
                }
                let [p, q] = &mut late;
                match self.springs.get() {
                    Some(springs) => springs.run(&mut p[..n], &mut q[..n], size, v[P::DENSITY], &loss, motion),
                    None => late = [[0.0; SLICE]; 2],
                }
            }
            How::Place | How::Own => {
                let c = 0.5 * v[P::CROSS];
                for i in 0..n {
                    late[0][i] = mix(a[i], b[i], c);
                    late[1][i] = mix(b[i], a[i], c);
                }
                let mut before = late;
                let fade = self.place_fade;
                self.place_fade = (fade + now / 0.06).min(1.0);
                for ear in 0..2 {
                    match &mut self.places[0] {
                        Some(p) => p[ear].process(&mut late[ear][..n]),
                        None => late[ear].fill(0.0),
                    }
                    if fade < 1.0 {
                        match &mut self.places[1] {
                            Some(p) => p[ear].process(&mut before[ear][..n]),
                            None => before[ear].fill(0.0),
                        }
                        for i in 0..n {
                            late[ear][i] = mix(before[ear][i], late[ear][i], mix(fade, self.place_fade, i as f32 / n as f32));
                        }
                    }
                }
                if let Some(p) = self.picture.take() {
                    for (j, x) in p.into_iter().enumerate() {
                        ctx.probe(500 + j, x);
                    }
                }
            }
        }
        if !main {
            let hold = (0.9f32 * (1.0 - 10f32.powf(-(60.0 / 0.7) * mean / 10.0))).sqrt();
            for (j, lane) in lanes.iter_mut().enumerate() {
                let sign = if j.count_ones() % 2 == 0 { 1.0 } else { -1.0 };
                for i in 0..n {
                    lane[i] = late[j / 8][i] * hold * sign * (1.0 - self.frozen);
                }
            }
        }
        let mut out: Lanes = [[0.0; SLICE]; N];
        self.tank.run(&lanes, &mut out, n, &set);
        let mut round = [[0f32; SLICE]; 2];
        for (j, lane) in out.iter().enumerate() {
            let sign = if (j / 2).count_ones() % 2 == 0 { 0.353_553 } else { -0.353_553 };
            for i in 0..n {
                round[j / 8][i] += lane[i] * sign;
            }
        }
        if main {
            for ear in 0..2 {
                for i in 0..n {
                    late[ear][i] = round[ear][i] + k.direct * 0.5 * smeared[ear][i];
                }
            }
        } else if self.frozen > 0.0 {
            for ear in 0..2 {
                for i in 0..n {
                    late[ear][i] = mix(late[ear][i], round[ear][i], self.frozen);
                }
            }
        }
        // What climbs on is weaker than what the space loses, so it cannot grow for ever.
        let again = 0.85 / (0.55 * long).sqrt().max(0.5);
        for ear in 0..2 {
            for i in 0..n {
                self.again[ear][i] = wright_dsp::soft(late[ear][i] * again);
            }
        }

        // Together again.
        let (ge, gl) = (v[P::EARLY] * k.early * mix(0.85, 0.35, far), v[P::LATE] * mix(0.8, 1.12, far));
        for i in 0..n {
            a[i] = (early[0][i] * ge + late[0][i] * gl) * k.level;
            b[i] = (early[1][i] * ge + late[1][i] * gl) * k.level;
        }

        // Thickness: tubes and a gentle squeeze that lifts the tail.
        let thick = v[P::THICK].max(era.warm);
        if thick > 0.001 {
            let peak = a.iter().chain(b.iter()).fold(0f32, |m, x| m.max(x.abs()));
            self.squash += (peak - self.squash) * if peak > self.squash { glide(0.01, per) } else { glide(0.35, per) };
            let lift = db(thick * span(wright_dsp::to_db(self.squash), -42.0, -6.0, 9.0, -1.0));
            let drive = 1.0 + 7.0 * thick * thick;
            for (ear, x) in [&mut *a, &mut *b].into_iter().enumerate() {
                for s in x.iter_mut() {
                    let y = self.clip[ear].tick((*s * lift * drive) as f64, 1.3, 0.9) as f32 / drive.powf(0.6);
                    *s = self.calm[ear].high(y, 0.0008);
                }
            }
        }
        for (j, band) in self.after.iter_mut().enumerate() {
            let at = 5 * j;
            band.tune(
                v.nth(P::A1_KIND, at) as usize,
                v.nth(P::A1_KIND, at + 1),
                v.nth(P::A1_KIND, at + 2),
                v.nth(P::A1_KIND, at + 3),
                rate,
            );
            match v.nth(P::A1_KIND, at + 4) as usize {
                0 => band.run(a, b),
                on => {
                    for (x, y) in a.iter_mut().zip(b.iter_mut()) {
                        [*x, *y] = [0.5 * (*x + *y), 0.5 * (*x - *y)];
                    }
                    let mut idle = [0f32; SLICE];
                    if on == 1 {
                        band.run(a, &mut idle[..n]);
                    } else {
                        band.run(&mut idle[..n], b);
                    }
                    for (x, y) in a.iter_mut().zip(b.iter_mut()) {
                        [*x, *y] = [*x + *y, *x - *y];
                    }
                }
            }
        }
        if old_band > 0.0 && old_band < rate * 0.45 {
            self.clean[0].tune(5, old_band * 1.1, 0.0, 0.7, rate);
            self.clean[0].run(a, b);
        }
        if era.low > 0.0 {
            self.clean[1].tune(4, era.low, 0.0, 0.6, rate);
            self.clean[1].run(a, b);
        }

        // Gate and ducking follow the dry sound.
        let mut gain = 1.0;
        if v.on(P::GATE) {
            let open = seconds(v[P::GATE_TIME], v.pick(P::GATE_SYNC), ctx.tempo);
            if level > db(v[P::GATE_AT]) {
                self.gate.0 = open;
            } else {
                self.gate.0 -= now;
            }
            let goal = if self.gate.0 > 0.0 { 1.0 } else { 0.0 };
            self.gate.1 += (goal - self.gate.1) * if goal > self.gate.1 { glide(0.001, per) } else { glide(v[P::GATE_FALL] * 0.35, per) };
            gain = self.gate.1;
        } else {
            self.gate = (0.0, 1.0);
        }
        let depth = v[P::DUCK];
        match io.side {
            Some((x, y)) if v.on(P::DUCK_SIDE) => self.duck.step(x, y, depth, v[P::DUCK_AT], v[P::DUCK_TIME], rate),
            _ => self.duck.step(io.l, io.r, depth, v[P::DUCK_AT], v[P::DUCK_TIME], rate),
        };
        gain *= self.duck.gain() * self.swap * wet;
        let from = self.wet.1;
        self.wet.1 = gain;
        let wide = v[P::SPREAD];
        let mut top = 0f32;
        for i in 0..n {
            let g = mix(from, gain, (i + 1) as f32 / n as f32);
            let (m, s) = (0.5 * (a[i] + b[i]), 0.5 * (a[i] - b[i]) * wide);
            let (x, y) = ((m + s) * g, (m - s) * g);
            top = top.max(x.abs()).max(y.abs());
            if let Some(a) = self.seen.get()
                && a.push(m)
            {
                for (j, band) in a.bands.iter().enumerate() {
                    ctx.probe(SHOWN + j, *band);
                }
            }
            io.l[i] = io.l[i] * dry + x;
            io.r[i] = io.r[i] * dry + y;
        }
        self.wet.0 = top.max(self.wet.0 * (1.0 - glide(0.1, per)));
        ctx.probe(0, self.wet.0);
        ctx.probe(1, self.gate.1);
        ctx.probe(2, wright_dsp::to_db(self.duck.gain()));
        ctx.probe(3, self.input);
        ctx.probe(4, self.tank.energy().sqrt());
        // Loudness of the last three seconds for the window.
        self.history_top = self.history_top.max(top);
        self.history_at += now;
        if self.history_at > 0.05 {
            self.history_at = 0.0;
            self.history = (self.history + 1) % 64;
            ctx.probe(400 + self.history, self.history_top);
            ctx.probe(5, self.history as f32);
            self.history_top = 0.0;
        }
    }

    fn receive(&mut self, mut new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        // The box goes back with the oldest response in it: nothing is asked for or freed here.
        if let Some(ready) = new.downcast_mut::<Ready>() {
            self.picture = Some(ready.picture);
            self.places.swap(0, 1);
            std::mem::swap(&mut self.places[0], &mut ready.ears);
            self.place_fade = 0.0;
        }
        Some(new)
    }
}

/// Metres and litres for the window: the size of the room that is drawn.
pub fn metres(kind: usize, place: usize, size: f32) -> [f32; 3] {
    let k = &KINDS[kind];
    if k.how == How::Place {
        PLACES[place].room.map(|x| x * size)
    } else {
        [k.room[0] * size, k.room[1] * size.powf(0.8), k.room[2] * size]
    }
}
