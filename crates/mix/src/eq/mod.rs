//! Eqwright: an equaliser with 24 bands that are set on the curve itself. Without any delay its
//! filters follow the analogue curves up to the top of the band; on wish it also keeps the
//! analogue phase, or leaves the phase alone.

mod face;
pub mod fit;
mod sounds;

use crate::kit::design::{Cell, Chain, Grid, Shape, Tune, chain, digital};
use crate::kit::fir::{FirBank, Kernel};
use crate::kit::lag::{Lag, remember, remembered};
use crate::kit::scope::{DOTS, FLOOR, Scope, dot_hz};
use std::any::Any;
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Io, ORDER, SLICE, Shared, Spec, Unit, Values};
use wright_dsp::dynamics::squeeze;
use wright_dsp::realfft::num_complex::{Complex32, Complex64};
use wright_dsp::stft::{Bins, Stft};
use wright_dsp::store::Later;
use wright_dsp::{db, glide, to_db};

mod global {
    use wright_core::{Def, Unit, params};
    params! { P {
        "Output" {
            PHASE = Def::pick("phase", "Phase", &["No delay", "Analogue", "Linear"], 0),
            DETAIL = Def::pick("detail", "Detail in the bass", &["Low", "Medium", "High", "Very high", "Maximum"], 1),
            CHARACTER = Def::pick("character", "Character", &["Clean", "Gentle", "Warm"], 0),
            SCALE = Def::num("scale", "All gains", 0.0, 2.0, 1.0, Unit::Percent),
            AUTO_GAIN = Def::switch("auto_gain", "Keep the loudness", false),
            Q_FOLLOWS = Def::switch("q_follows", "Q follows the gain", false),
            INVERT = Def::switch("invert", "Turn the phase over", false),
            BALANCE = Def::both("balance", "Balance", 0.0)
        }
        "Display" {
            SHOW_IN = Def::switch("show_in", "Before", true).personal(),
            SHOW_OUT = Def::switch("show_out", "After", true).personal(),
            SHOW_SIDE = Def::switch("show_side", "Second input", false).personal(),
            COLLIDE = Def::switch("collide", "Collisions", false).personal(),
            RANGE = Def::pick("range", "Range", &["3 dB", "6 dB", "12 dB", "30 dB"], 2).personal(),
            SPEED = Def::pick("speed", "Speed", &["Slow", "Medium", "Fast"], 1).personal(),
            TILT = Def::pick("tilt", "Tilt", &["0", "3 dB/oct", "4.5 dB/oct", "6 dB/oct"], 2).personal(),
            KEYS = Def::switch("keys", "Piano keys", true).personal()
        }
    } }
}
pub use global::P;

/// Parameters of each band.
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum B {
    ON,
    SHAPE,
    FREQ,
    GAIN,
    Q,
    SLOPE,
    PLACE,
    DYN,
    AUTO,
    THRESHOLD,
    RATIO,
    ATTACK,
    RELEASE,
    SIDE,
    SPECTRAL,
}

pub const BANDS: usize = 24;
pub const PER: usize = 15;
const FIRST: usize = global::DEFS.len();

pub const fn at(band: usize, b: B) -> usize {
    FIRST + band * PER + b as usize
}

pub const SHAPES: &[&str] =
    &["Bell", "Low shelf", "Low cut", "High shelf", "High cut", "Notch", "Band pass", "Tilt shelf", "Flat tilt", "All pass"];
const SLOPES: &[&str] = &[
    "6 dB/oct",
    "12 dB/oct",
    "18 dB/oct",
    "24 dB/oct",
    "30 dB/oct",
    "36 dB/oct",
    "42 dB/oct",
    "48 dB/oct",
    "54 dB/oct",
    "60 dB/oct",
    "66 dB/oct",
    "72 dB/oct",
    "78 dB/oct",
    "84 dB/oct",
    "90 dB/oct",
    "96 dB/oct",
    "Wall",
];
pub const PLACES: &[&str] = &["Stereo", "Left", "Right", "Middle", "Sides"];

macro_rules! bands {
    ($($n:literal)*) => { [$( [
        Def::switch(concat!("b", $n, "_on"), "On", false).on_page(concat!("Band ", $n)),
        Def::pick(concat!("b", $n, "_shape"), "Shape", SHAPES, 0).on_page(concat!("Band ", $n)),
        Def::hz(concat!("b", $n, "_freq"), "Frequency", 10.0, 30_000.0, 1000.0).on_page(concat!("Band ", $n)),
        Def::db(concat!("b", $n, "_gain"), "Gain", -30.0, 30.0, 0.0).on_page(concat!("Band ", $n)),
        Def::hz(concat!("b", $n, "_q"), "Q", 0.025, 40.0, 1.0).on_page(concat!("Band ", $n)),
        Def::pick(concat!("b", $n, "_slope"), "Slope", SLOPES, 1).on_page(concat!("Band ", $n)),
        Def::pick(concat!("b", $n, "_place"), "Place", PLACES, 0).on_page(concat!("Band ", $n)),
        Def::db(concat!("b", $n, "_dyn"), "Movement", -30.0, 30.0, 0.0).on_page(concat!("Band ", $n)),
        Def::switch(concat!("b", $n, "_auto"), "Threshold by itself", true).on_page(concat!("Band ", $n)),
        Def::db(concat!("b", $n, "_thresh"), "Threshold", -80.0, 0.0, -30.0).on_page(concat!("Band ", $n)),
        Def::num(concat!("b", $n, "_ratio"), "Ratio", 1.0, 100.0, 3.0, Unit::Ratio).curved(wright_core::Curve::Log).on_page(concat!("Band ", $n)),
        Def::secs(concat!("b", $n, "_attack"), "Attack", 0.0005, 0.5, 0.010).on_page(concat!("Band ", $n)),
        Def::secs(concat!("b", $n, "_release"), "Release", 0.005, 3.0, 0.150).on_page(concat!("Band ", $n)),
        Def::switch(concat!("b", $n, "_side"), "Second input", false).on_page(concat!("Band ", $n)),
        Def::switch(concat!("b", $n, "_spec"), "Each partial", false).on_page(concat!("Band ", $n)),
    ] ),*] };
}

const ROWS: [[Def; PER]; BANDS] = bands!(1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24);

const fn join() -> [Def; FIRST + BANDS * PER] {
    let mut all = [global::DEFS[0]; FIRST + BANDS * PER];
    let mut i = 0;
    while i < all.len() {
        all[i] = if i < FIRST { global::DEFS[i] } else { ROWS[(i - FIRST) / PER][(i - FIRST) % PER] };
        i += 1;
    }
    all
}

pub const DEFS: &[Def] = &join();

/// What the sound and the window tell each other through `Shared::probe`.
pub mod cell {
    use super::{BANDS, DOTS};
    pub const IN: usize = 0;
    pub const OUT: usize = IN + DOTS;
    pub const SIDE: usize = OUT + DOTS;
    pub const MOVED: usize = SIDE + DOTS;
    /// How far each band has moved, in dB, and how loud it hears its part.
    pub const DYN: usize = MOVED + DOTS;
    pub const HEARD: usize = DYN + BANDS;
    pub const BAR: usize = HEARD + BANDS;
    /// The bands as the helper thread needs them.
    pub const PLAN: usize = BAR + BANDS;
    pub const MEAN: usize = PLAN + BANDS * 7;
    pub const MEAN_SIDE: usize = MEAN + DOTS;
    /// From the window: the band that is listened to (from 1), and whether to learn.
    pub const SOLO: usize = MEAN_SIDE + DOTS;
    pub const LEARN: usize = SOLO + 1;
    pub const COUNT: usize = SOLO + 2;
    pub const NEED: usize = SOLO + 3;
    pub const TOLD: usize = SOLO + 4;
    pub const AUTO: usize = SOLO + 5;
    pub const RATE: usize = SOLO + 6;
    pub const SIDE_ON: usize = SOLO + 7;
}

pub const SPEC: Spec = Spec {
    name: "Eqwright",
    id: "eqwright",
    tagline: "Equaliser with 24 bands, dynamics for each and three kinds of phase",
    family: wright_core::Family::Effect,
    side: true,
    size: (1180.0, 660.0),
    theme: Theme::new(0x0a0d13, 0x141923, 0xe4ebf5, 0x5fd0ff)
        .second(0xff9d5c)
        .dim(0x8492a6)
        .line(0x263041)
        .glass(0x070a0f)
        .knob(Knob::Arc, 0x1f2733)
        .faces(Face::Sans, Face::Light)
        .round(5.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Eq::new(rate, shared)),
    heavy: Some(heavy),
    face: face::draw,
    ..Spec::BASE
};

/// Block and longest length of the filters for the two kinds of phase that need one.
const SHORT: usize = 64;
const LONG: usize = 512;

/// Length of the linear filter: more detail costs more delay.
fn long_len(detail: usize, rate: f32) -> usize {
    (4096usize << detail.min(4)) * times(rate)
}

fn times(rate: f32) -> usize {
    ((rate / 50_000.0).ceil() as usize).next_power_of_two()
}

fn delay_of(phase: usize, detail: usize, spectral: bool, rate: f32) -> usize {
    let filter = match phase {
        1 => FirBank::latency(SHORT, 512 * times(rate)),
        2 => FirBank::latency(LONG, long_len(detail, rate)),
        _ => 0,
    };
    filter + if spectral { 2048 * times(rate) } else { 0 }
}

/// What a band does to the sound, without movement.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plan {
    pub on: bool,
    pub shape: Shape,
    pub freq: f32,
    pub gain: f32,
    pub q: f32,
    pub slope: usize,
    pub place: usize,
}

impl Plan {
    /// `v` gives the value of a parameter.
    pub fn read(band: usize, v: impl Fn(usize) -> f32) -> Plan {
        let get = |b: B| v(at(band, b));
        let gain = get(B::GAIN) * v(P::SCALE as usize);
        let q = get(B::Q) * if v(P::Q_FOLLOWS as usize) > 0.5 { 1.0 + gain.abs() / 18.0 } else { 1.0 };
        Plan {
            on: get(B::ON) > 0.5,
            shape: Shape::of(get(B::SHAPE) as usize),
            freq: get(B::FREQ),
            gain,
            q: q.min(60.0),
            slope: get(B::SLOPE) as usize + 1,
            place: get(B::PLACE) as usize,
        }
    }

    pub fn chain(&self, more: f32) -> Chain {
        chain(self.shape, self.freq as f64, (self.gain + more) as f64, self.q as f64, self.slope)
    }

    fn write(&self) -> [f32; 7] {
        [self.on as u8 as f32, self.shape as usize as f32, self.freq, self.gain, self.q, self.slope as f32, self.place as f32]
    }

    fn from(x: [f32; 7]) -> Plan {
        Plan {
            on: x[0] > 0.5,
            shape: Shape::of(x[1] as usize),
            freq: x[2].max(1.0),
            gain: x[3],
            q: x[4],
            slope: x[5] as usize,
            place: x[6] as usize,
        }
    }
}

/// Both channels in, both out: what a filter for one place does.
fn spread(place: usize, h: Complex64) -> [[Complex64; 2]; 2] {
    let (one, none) = (Complex64::new(1.0, 0.0), Complex64::default());
    let (mean, half) = ((h + 1.0) * 0.5, (h - 1.0) * 0.5);
    match place {
        0 => [[h, none], [none, h]],
        1 => [[h, none], [none, one]],
        2 => [[one, none], [none, h]],
        3 => [[mean, half], [half, mean]],
        _ => [[mean, -half], [-half, mean]],
    }
}

fn join_ways(a: [[Complex64; 2]; 2], b: [[Complex64; 2]; 2]) -> [[Complex64; 2]; 2] {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][0] * b[0][j] + a[i][1] * b[1][j]))
}

/// Builds the long filters beside the sound.
fn heavy(order: &[f32; ORDER], shared: &Shared, rate: f32) -> Box<dyn Any + Send> {
    let (phase, detail, spectral) = (order[1] as usize, order[2] as usize, order[3] > 0.5);
    remember(
        shared,
        &if phase == 0 && !spectral {
            [0.0; 3]
        } else {
            [phase as f32, if phase == 2 { detail as f32 } else { 0.0 }, spectral as u8 as f32]
        },
    );
    if phase == 0 {
        return Box::new(());
    }
    let moving = order[4] as u32;
    let plans: Vec<(usize, Plan)> = (0..BANDS)
        .map(|k| (k, Plan::from(std::array::from_fn(|i| shared.probe[cell::PLAN + k * 7 + i].get()))))
        .filter(|(_, p)| p.on)
        .collect();
    let cross = plans.iter().any(|(_, p)| p.place > 2);
    let r = rate as f64;
    let one = Complex64::new(1.0, 0.0);
    let start = [[one, Complex64::default()], [Complex64::default(), one]];
    let top = 0.4999 * r;
    if phase == 2 {
        let chains: Vec<(usize, Chain)> =
            plans.iter().filter(|(_, p)| p.shape != Shape::AllPass).map(|(_, p)| (p.place, p.chain(0.0))).collect();
        let k = Kernel::new(r, long_len(detail, rate), LONG, cross, |f| {
            let f = f.clamp(0.05, top);
            chains.iter().fold(start, |sum, (place, c)| join_ways(spread(*place, Complex64::new(c.power(f).sqrt(), 0.0)), sum))
        });
        return Box::new(k);
    }
    // What is missing between the running filters and the analogue ones: only near the top, so a
    // short filter is enough.
    let _ = moving;
    let ready: Vec<(usize, Chain, [Tune; 8], usize)> = plans
        .iter()
        .map(|(_, p)| {
            let c = p.chain(0.0);
            let mut t = [Tune::PASS; 8];
            let n = digital(&c, &Grid::new(p.freq as f64, p.q as f64, r), true, &mut t);
            (p.place, c, t, n)
        })
        .collect();
    let k = Kernel::new(r, 512 * times(rate), SHORT, cross, |f| {
        let near = f.clamp(20.0, top);
        // The last bit before half the sample rate has to come back to a real number.
        let fade = (((r * 0.5 - f) / (r * 0.05)) as f32).clamp(0.0, 1.0) as f64;
        let h = |c: &Chain, t: &[Tune]| {
            let made: Complex64 = t.iter().map(|t| t.response(near, r)).product();
            let ratio = c.response(near) / if made.norm() < 1e-6 { one } else { made };
            let size = ratio.norm().clamp(0.25, 4.0);
            Complex64::from_polar(size.powf(fade), ratio.arg() * fade)
        };
        ready.iter().fold(start, |sum, (place, c, t, n)| join_ways(spread(*place, h(c, &t[..*n])), sum))
    });
    Box::new(k)
}

/// One running band.
struct Band {
    plan: Plan,
    /// Movement that the filters have been built for.
    built: f32,
    alone: bool,
    grid: Grid,
    cells: [Cell; 8],
    used: usize,
    rough: bool,
    ear: Cell,
    ear_for: (f32, f32, usize),
    power: [f32; 2],
    usual: f32,
    moved: f32,
}

/// What a band of the spectral kind remembers.
#[derive(Clone)]
struct Fine {
    /// How much of the band's movement applies to each bin.
    weights: Vec<f32>,
    weights_for: [f32; 5],
    held: Vec<f32>,
}

/// The part of the sound that a band is about.
fn ear(shape: Shape, f: f32, q: f32, rate: f32) -> Tune {
    let (shape, q) = match shape {
        Shape::LowShelf => (Shape::HighCut, 0.707),
        Shape::HighShelf | Shape::TiltShelf => (Shape::LowCut, 0.707),
        // What a cut takes away.
        Shape::LowCut => (Shape::HighCut, 0.707),
        Shape::HighCut => (Shape::LowCut, 0.707),
        Shape::FlatTilt => (Shape::LowCut, 0.5),
        _ => (Shape::BandPass, q.max(0.1)),
    };
    let mut t = [Tune::PASS; 8];
    let c = chain(shape, f as f64, 0.0, q as f64, 2);
    digital(&c, &Grid::new(f as f64, q as f64, rate as f64), false, &mut t);
    t[0]
}

/// Runs a filter on the part of the sound where the band works.
#[inline]
fn run_at(place: usize, cells: &mut [Cell], buf: &mut [[f64; 2]]) {
    if place == 0 {
        for c in cells {
            c.run(buf);
        }
        return;
    }
    let mut one = [[0f64; 1]; SLICE];
    let n = buf.len().min(SLICE);
    let mut was = [0f64; SLICE];
    for k in 0..n {
        let [l, r] = buf[k];
        was[k] = match place {
            1 => l,
            2 => r,
            3 => 0.5 * (l + r),
            _ => 0.5 * (l - r),
        };
        one[k][0] = was[k];
    }
    for c in cells {
        c.run(&mut one[..n]);
    }
    for k in 0..n {
        let d = one[k][0] - was[k];
        match place {
            1 => buf[k][0] += d,
            2 => buf[k][1] += d,
            3 => buf[k] = [buf[k][0] + d, buf[k][1] + d],
            _ => buf[k] = [buf[k][0] + d, buf[k][1] - d],
        }
    }
}

pub struct Eq {
    rate: f32,
    bands: Vec<Band>,
    lag: Lag,
    short: FirBank,
    long: FirBank,
    /// The kind of phase that is running; a new one waits for its filter.
    phase: usize,
    stft: Later<Stft>,
    /// One for each band up to the last spectral one.
    fine: Later<Vec<Fine>>,
    spectral: bool,
    counter: f32,
    dirty: bool,
    since: usize,
    auto: f32,
    auto_now: f32,
    auto_dirty: bool,
    warm: [[f64; 2]; 2],
    before: Later<Scope>,
    after: Later<Scope>,
    /// Only while something is connected to the side input.
    other: Later<Scope>,
    solo: Cell,
    solo_for: (usize, f32, f32, usize),
    learning: bool,
    polish: usize,
    invert: f32,
}

const PRE_POINTS: usize = 40;

impl Eq {
    pub fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let [phase, detail, spectral] = remembered::<3>(shared);
        let lag = Lag::new(delay_of(phase as usize, detail as usize, spectral > 0.5, rate));
        let size = 2048 * times(rate);
        shared.probe[cell::RATE].set(rate);
        for c in shared.probe[cell::IN..cell::MOVED].iter().chain(&shared.probe[cell::MEAN..cell::SOLO]) {
            c.set(FLOOR);
        }
        shared.probe[cell::COUNT].set(0.0);
        let plan = Plan { on: false, shape: Shape::Bell, freq: 1000.0, gain: 0.0, q: 1.0, slope: 2, place: 0 };
        Self {
            rate,
            lag,
            short: FirBank::new(SHORT, 512 * times(rate)),
            long: FirBank::new(LONG, long_len(4, rate)),
            phase: 0,
            bands: (0..BANDS)
                .map(|_| Band {
                    plan,
                    built: 0.0,
                    alone: false,
                    grid: Grid::new(1000.0, 1.0, rate as f64),
                    cells: [Cell::default(); 8],
                    used: 0,
                    rough: false,
                    ear: Cell::default(),
                    ear_for: (0.0, 0.0, 99),
                    power: [0.0; 2],
                    usual: -40.0,
                    moved: 0.0,
                })
                .collect(),
            stft: Later::new(|size| Stft::new(size, 4, 4, 2)),
            fine: Later::new(move |bands| {
                let one = Fine { weights: vec![0.0; size / 2 + 1], weights_for: [f32::NAN; 5], held: vec![0.0; size / 2 + 1] };
                vec![one; bands]
            }),
            spectral: false,
            counter: 0.0,
            dirty: true,
            since: 1000,
            auto: 0.0,
            auto_now: 0.0,
            auto_dirty: true,
            warm: [[0.0; 2]; 2],
            before: Later::new(move |_| Scope::new(rate, 0)),
            after: Later::new(move |_| Scope::new(rate, 1)),
            other: Later::new(move |_| Scope::new(rate, 2)),
            solo: Cell::default(),
            solo_for: (0, 0.0, 0.0, 0),
            learning: false,
            polish: 0,
            invert: 1.0,
        }
    }

    /// Reads the bands and builds what has changed. `alone` bands only do their movement,
    /// because the long filter does the rest.
    fn prepare(&mut self, v: &Values, ctx: &Ctx) {
        let linear = self.phase == 2;
        for k in 0..BANDS {
            let plan = Plan::read(k, |i| v[i]);
            let band = &mut self.bands[k];
            let alone = linear;
            if plan != band.plan || alone != band.alone {
                if !plan.on && !band.plan.on {
                    band.plan = plan;
                    continue;
                }
                if plan.place != band.plan.place || alone != band.alone {
                    band.cells.iter_mut().for_each(Cell::clear);
                }
                if plan.freq != band.plan.freq || plan.q != band.plan.q {
                    band.grid = Grid::new(plan.freq as f64, plan.q as f64, self.rate as f64);
                }
                let came = plan.on && !band.plan.on;
                (band.plan, band.alone) = (plan, alone);
                if came {
                    (band.moved, band.power) = (0.0, [0.0; 2]);
                    band.cells = [Cell::default(); 8];
                }
                band.build(false);
                band.rough = true;
                self.dirty = true;
                self.auto_dirty = true;
                for (i, x) in plan.write().into_iter().enumerate() {
                    ctx.probe(cell::PLAN + k * 7 + i, x);
                }
            }
        }
        // One band in each slice gets its last polish once it stands still.
        self.polish = (self.polish + 1) % BANDS;
        for j in 0..BANDS {
            let k = (self.polish + j) % BANDS;
            let b = &mut self.bands[k];
            if b.rough && b.plan.on && b.plan == Plan::read(k, |i| v[i]) && b.moved == 0.0 {
                b.build(true);
                b.rough = false;
                break;
            }
        }
        if self.auto_dirty && v.on(P::AUTO_GAIN) {
            self.auto_dirty = false;
            self.auto = -self.louder();
        }
    }

    /// By how much the bands make music louder: every octave a little weaker than the one below,
    /// weighted as the standard for loudness does.
    fn louder(&self) -> f32 {
        let (mut with, mut without) = (0.0, 0.0);
        for k in 0..PRE_POINTS {
            let f = 40.0 * 400f64.powf(k as f64 / (PRE_POINTS - 1) as f64);
            let w = crate::kit::bs1770::weight(f) * (100.0 / f).min(1.0).powf(0.5);
            let g: f64 = self
                .bands
                .iter()
                .filter(|b| b.plan.on)
                .map(|b| {
                    let p = b.plan.chain(0.0).power(f);
                    if b.plan.place == 0 { p } else { 0.5 + 0.5 * p }
                })
                .product();
            with += w * g;
            without += w;
        }
        (10.0 * (with / without).max(1e-6).log10()).clamp(-30.0, 30.0) as f32
    }
}

impl Band {
    fn build(&mut self, fine: bool) {
        let mut t = [Tune::PASS; 8];
        let n = if !self.plan.on {
            0
        } else if self.alone {
            let mut p = self.plan;
            p.gain = 0.0;
            if self.moved == 0.0 { 0 } else { digital(&p.chain(self.moved), &self.grid, false, &mut t) }
        } else {
            digital(&self.plan.chain(self.moved), &self.grid, fine, &mut t)
        };
        for (c, t) in self.cells.iter_mut().zip(t) {
            c.set(t);
        }
        self.built = self.moved;
        // Sections that are not needed any more fade to nothing within this slice.
        self.used = self.used.max(n);
    }

    /// Follows the loudness of the band's part and moves its gain.
    fn listen(&mut self, key: &[[f64; 2]], k: usize, v: &Values, rate: f32) {
        let get = |b: B| v[at(k, b)];
        let range = get(B::DYN);
        let spectral = v.on(at(k, B::SPECTRAL));
        if !self.plan.on || range == 0.0 || !self.plan.shape.has_gain() || spectral {
            if self.moved != 0.0 {
                self.moved = 0.0;
                self.build(false);
                self.rough = true;
            }
            return;
        }
        let p = self.plan;
        if self.ear_for != (p.freq, p.q, p.shape as usize) {
            self.ear_for = (p.freq, p.q, p.shape as usize);
            self.ear.set(ear(p.shape, p.freq, p.q, rate));
        }
        let n = key.len();
        let mut buf = [[0f64; 2]; SLICE];
        for (b, x) in buf.iter_mut().zip(key) {
            *b = match p.place {
                0 => *x,
                1 => [x[0], 0.0],
                2 => [0.0, x[1]],
                3 => [0.5 * (x[0] + x[1]), 0.0],
                _ => [0.5 * (x[0] - x[1]), 0.0],
            };
        }
        self.ear.run(&mut buf[..n]);
        // Long enough that a steady tone gives a steady level.
        let quick = glide((1.5 / p.freq).clamp(0.002, 0.05), rate);
        for b in &buf[..n] {
            for c in 0..2 {
                self.power[c] += ((b[c] * b[c]) as f32 - self.power[c]) * quick;
            }
        }
        let level = 0.5 * to_db((2.0 * self.power[0].max(self.power[1])).max(1e-14)).max(-140.0) * 1.0;
        let slice = rate / n as f32;
        if level > -65.0 {
            self.usual += (level - self.usual) * glide(if level > self.usual { 0.6 } else { 2.5 }, slice);
        }
        let threshold = if v.on(at(k, B::AUTO)) { self.usual - 1.0 } else { get(B::THRESHOLD) };
        let wanted = (-squeeze(level, threshold, get(B::RATIO), 6.0)).min(range.abs()) * range.signum();
        let speed = if wanted.abs() > self.moved.abs() { get(B::ATTACK) } else { get(B::RELEASE) };
        self.moved += (wanted - self.moved) * glide(speed, slice);
        if self.moved.abs() < 0.004 && wanted == 0.0 {
            self.moved = 0.0;
        }
        if (self.moved - self.built).abs() > 0.02 || (self.moved == 0.0 && self.built != 0.0) {
            self.build(false);
            self.rough = true;
        }
    }

    fn run(&mut self, buf: &mut [[f64; 2]]) {
        if self.used == 0 {
            return;
        }
        run_at(self.plan.place, &mut self.cells[..self.used], buf);
        if !self.plan.on || (self.alone && self.moved == 0.0) {
            self.used = 0;
            self.cells.iter_mut().for_each(Cell::clear);
        }
    }
}

/// Turns single partials down (or up) that stand out within a band.
fn partials(bands: &[Band], fine: &mut [Fine], bins: &mut [Bins], v: &Values, rate: f32, hop: usize, ctx: &Ctx) {
    let (own, side) = bins.split_at_mut(2);
    let [left, right] = own else { return };
    let count = left.len();
    let size = (count - 1) * 2;
    let scale = 2.0 / (std::f32::consts::FRAC_2_PI * size as f32);
    let per_bin = rate / size as f32;
    let mut show = [0f32; DOTS];
    for (k, (band, fine)) in bands.iter().zip(fine).enumerate() {
        let get = |b: B| v[at(k, b)];
        let range = get(B::DYN);
        let p = band.plan;
        if !p.on || range == 0.0 || !p.shape.has_gain() || !v.on(at(k, B::SPECTRAL)) {
            continue;
        }
        let now = [p.shape as usize as f32, p.freq, p.q, p.slope as f32, 0.0];
        if now != fine.weights_for {
            fine.weights_for = now;
            let mut one = p;
            one.gain = 0.0;
            let c = one.chain(6.0);
            for (i, w) in fine.weights.iter_mut().enumerate() {
                let g = 10.0 * c.power((i.max(1) as f32 * per_bin) as f64).log10() / 6.0;
                *w = (g as f32).clamp(0.0, 1.0);
            }
        }
        let external = v.on(at(k, B::SIDE));
        let (threshold, auto, ratio) = (get(B::THRESHOLD), v.on(at(k, B::AUTO)), get(B::RATIO));
        let step = rate / hop as f32;
        let (up, down) = (glide(get(B::ATTACK), step), glide(get(B::RELEASE), step));
        let level = |i: usize, l: &Bins, r: &Bins| {
            let (a, b) = if external { (side[0][i], side[1][i]) } else { (l[i], r[i]) };
            match p.place {
                0 => a.norm_sqr().max(b.norm_sqr()),
                1 => a.norm_sqr(),
                2 => b.norm_sqr(),
                3 => (a + b).norm_sqr() * 0.25,
                _ => (a - b).norm_sqr() * 0.25,
            }
        };
        let to_level = |p: f32| 4.342_945 * (p * scale * scale).max(1e-14).ln();
        // A running mean over about two thirds of an octave says what is usual around a partial.
        let (mut sum, mut lo, mut hi) = (0f32, 0usize, 0usize);
        for i in 0..count {
            let w = fine.weights[i];
            let (a, b) = ((i as f32 * 0.8) as usize, ((i as f32 * 1.25) as usize + 2).min(count));
            while hi < b {
                sum += level(hi, left, right);
                hi += 1;
            }
            while lo < a {
                sum -= level(lo, left, right);
                lo += 1;
            }
            let wanted = if w < 0.01 {
                0.0
            } else {
                // The window spreads a partial over some bins, which all have to follow its peak.
                let here = to_level((i.saturating_sub(2)..(i + 3).min(count)).map(|j| level(j, left, right)).fold(0.0, f32::max));
                let line = if auto { to_level((sum / (hi - lo).max(1) as f32).max(0.0)) + 5.5 } else { threshold };
                (-squeeze(here, line, ratio, 4.0)).min(range.abs()) * w
            };
            let h = &mut fine.held[i];
            *h += (wanted - *h) * if wanted > *h { up } else { down };
        }
        let sign = range.signum();
        for i in 0..count {
            let h = &fine.held;
            let g = sign * 0.25 * (h[i.saturating_sub(1)] + 2.0 * h[i] + h[(i + 1).min(count - 1)]);
            if g == 0.0 {
                continue;
            }
            let g = db(g);
            let (l, r) = (left[i], right[i]);
            (left[i], right[i]) = match p.place {
                0 => (l * g, r * g),
                1 => (l * g, r),
                2 => (l, r * g),
                place => {
                    let (m, s) = ((l + r) * 0.5, (l - r) * 0.5);
                    let (m, s): (Complex32, Complex32) = if place == 3 { (m * g, s) } else { (m, s * g) };
                    (m + s, m - s)
                }
            };
        }
        for (j, x) in show.iter_mut().enumerate() {
            let i = ((dot_hz(j as f32) / per_bin) as usize).min(count - 1);
            *x += sign * fine.held[i];
        }
    }
    for (j, x) in show.iter().enumerate() {
        ctx.probe(cell::MOVED + j, *x);
    }
}

impl Engine for Eq {
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let mut buf = [[0f64; 2]; SLICE];
        let mut side = [[0f64; 2]; SLICE];
        for k in 0..n {
            buf[k] = [io.l[k] as f64, io.r[k] as f64];
            if let Some((l, r)) = io.side {
                side[k] = [l[k] as f64, r[k] as f64];
            }
        }
        let (buf, side) = (&mut buf[..n], &side[..n]);

        // The kind of phase changes when its filter is there.
        let (phase, detail) = (v.pick(P::PHASE), v.pick(P::DETAIL));
        if phase == 1 || self.phase == 1 {
            self.short.need(512 * times(rate));
        } else {
            self.short.rest();
        }
        if phase == 2 || self.phase == 2 {
            self.long.need(if phase == 2 { long_len(detail, rate) } else { 1 });
        } else {
            self.long.rest();
        }
        let ready = match phase {
            1 => self.short.ready(),
            2 => self.long.ready() && self.long.len() == long_len(detail, rate),
            _ => true,
        };
        if ready && phase != self.phase {
            self.phase = phase;
            if phase == 1 {
                self.short.clear()
            } else if phase == 2 {
                self.long.clear()
            }
        }
        self.prepare(v, ctx);
        let last = (0..BANDS).rev().find(|k| v.on(at(*k, B::ON)) && v.on(at(*k, B::SPECTRAL)) && v[at(*k, B::DYN)] != 0.0);
        let spectral = last.is_some();
        if let Some(k) = last {
            self.stft.need(2048 * times(rate));
            self.fine.need_room(k + 1, |old, new| {
                for (old, new) in old.iter().zip(new) {
                    new.weights.copy_from_slice(&old.weights);
                    new.held.copy_from_slice(&old.held);
                    new.weights_for = old.weights_for;
                }
            });
        } else {
            self.stft.rest();
            self.fine.rest();
        }
        self.since += 1;
        let was = ctx.ordered();
        let changed = [phase as f32, detail as f32, spectral as u8 as f32] != [was[1], was[2], was[3]];
        if changed || (self.dirty && phase > 0 && self.since > 14) {
            self.counter = (self.counter + 1.0) % 1e6;
            self.dirty = false;
            self.since = 0;
            let mut order = [0.0; ORDER];
            order[..4].copy_from_slice(&[self.counter, phase as f32, detail as f32, spectral as u8 as f32]);
            ctx.order(order);
        }

        // Displays, and learning for the match.
        let probes = &ctx.shared.probe;
        let learn = probes[cell::LEARN].get() > 0.5;
        self.before.show(ctx.watched() || learn);
        self.after.show(ctx.watched());
        self.other.show(io.side.is_some() && (ctx.watched() || learn));
        if learn && !self.learning {
            for s in [&mut self.before, &mut self.other].into_iter().filter_map(Later::get) {
                s.forget();
            }
        }
        self.learning = learn;
        if let Some(b) = self.before.get() {
            b.adding = learn;
        }
        if let Some(o) = self.other.get() {
            o.adding = learn && io.side.is_some();
        }
        let fall = [0.5, 1.2, 3.0][v.pick(P::SPEED).min(2)];
        let publish = |s: &mut Scope, x: &[[f64; 2]], to: usize, mean: usize| {
            s.fall = fall;
            for x in x {
                if s.push(x[0] as f32, x[1] as f32) {
                    for (k, l) in s.level.iter().enumerate() {
                        probes[to + k].set(*l);
                    }
                    if s.adding {
                        for k in 0..DOTS {
                            probes[mean + k].set(s.mean(k));
                        }
                        probes[cell::COUNT].set(s.count as f32 / 30.0);
                    }
                }
            }
        };
        if let Some(b) = self.before.get() {
            publish(b, buf, cell::IN, cell::MEAN);
        }
        if io.side.is_some()
            && let Some(o) = self.other.get()
        {
            publish(o, side, cell::SIDE, cell::MEAN_SIDE);
        }
        probes[cell::SIDE_ON].set(io.side.is_some() as u8 as f32);

        // What the moving bands listen to.
        let mut key = [[0f64; 2]; SLICE];
        key[..n].copy_from_slice(buf);
        for k in 0..BANDS {
            let external = v.on(at(k, B::SIDE));
            self.bands[k].listen(if external { side } else { &key[..n] }, k, v, rate);
            if self.bands[k].plan.on {
                ctx.probe(cell::DYN + k, self.bands[k].moved);
                ctx.probe(cell::HEARD + k, 0.5 * to_db((2.0 * self.bands[k].power[0].max(self.bands[k].power[1])).max(1e-14)));
                ctx.probe(cell::BAR + k, self.bands[k].usual - 1.0);
            }
        }

        let mut late = 0;
        if spectral && let (Some(stft), Some(fine)) = (self.stft.get(), self.fine.get()) {
            late = stft.latency();
            let hop = stft.hop();
            let bands = &self.bands;
            for (x, s) in buf.iter_mut().zip(side) {
                let mut out = [0f32; 2];
                stft.tick(&[x[0] as f32, x[1] as f32, s[0] as f32, s[1] as f32], &mut out, |bins| {
                    partials(bands, fine, bins, v, rate, hop, ctx)
                });
                *x = [out[0] as f64, out[1] as f64];
            }
        } else if self.spectral && !spectral {
            for j in 0..DOTS {
                ctx.probe(cell::MOVED + j, 0.0);
            }
        }
        self.spectral = spectral;

        for b in &mut self.bands {
            b.run(buf);
        }
        match self.phase {
            1 => self.short.run(buf),
            2 => self.long.run(buf),
            _ => {}
        }

        // Overtones of the lower half only, so that none of them can fold back.
        let character = v.pick(P::CHARACTER);
        if character > 0 {
            let (k, size) = if character == 1 {
                (glide(1.0 / (std::f32::consts::TAU * 500.0), rate) as f64, 0.10)
            } else {
                (glide(1.0 / (std::f32::consts::TAU * 3500.0), rate) as f64, 0.16)
            };
            for x in buf.iter_mut() {
                for c in 0..2 {
                    let [low, mean] = &mut self.warm[c];
                    *low += (x[c] - *low) * k;
                    let s = *low / (1.0 + 0.35 * low.abs());
                    let square = s * s;
                    *mean += (square - *mean) * 0.0004;
                    x[c] += if character == 1 { -size * s * square } else { size * (0.45 * (square - *mean) - s * square) };
                }
            }
        }

        let solo = probes[cell::SOLO].get() as usize;
        if (1..=BANDS).contains(&solo) {
            let p = self.bands[solo - 1].plan;
            let what = (solo, p.freq, p.q, p.shape as usize);
            if what != self.solo_for {
                self.solo_for = what;
                self.solo.set(ear(p.shape, p.freq, p.q, rate));
            }
            run_at(p.place, std::slice::from_mut(&mut self.solo), buf);
            // For one place the rest is taken away too.
            for x in buf.iter_mut() {
                *x = match p.place {
                    1 => [x[0], 0.0],
                    2 => [0.0, x[1]],
                    3 => [0.5 * (x[0] + x[1]); 2],
                    4 => [0.5 * (x[0] - x[1]), 0.5 * (x[1] - x[0])],
                    _ => *x,
                };
            }
        }

        let auto = if v.on(P::AUTO_GAIN) { self.auto } else { 0.0 };
        let sign = if v.on(P::INVERT) { -1.0 } else { 1.0 };
        let (g0, i0) = (db(self.auto_now) * self.invert, self.invert);
        self.auto_now += (auto - self.auto_now) * glide(0.03, rate / n as f32);
        self.invert += (sign - i0).clamp(-0.2, 0.2);
        let g1 = db(self.auto_now) * self.invert;
        let b = v[P::BALANCE];
        let sides = [(1.0 - b).min(1.0) as f64, (1.0 + b).min(1.0) as f64];
        for (k, x) in buf.iter_mut().enumerate() {
            let g = (g0 + (g1 - g0) * (k + 1) as f32 / n as f32) as f64;
            // No music needs more than this, and a mistake must not hurt anybody.
            *x = [(x[0] * g * sides[0]).clamp(-50.0, 50.0), (x[1] * g * sides[1]).clamp(-50.0, 50.0)];
        }
        let filter = match self.phase {
            1 => FirBank::latency(SHORT, self.short.len()),
            2 => FirBank::latency(LONG, self.long.len()),
            _ => 0,
        };
        self.lag.need(filter + late);
        self.lag.run(buf);
        if let Some(a) = self.after.get() {
            publish(a, buf, cell::OUT, 0);
        }
        ctx.probe(cell::AUTO, self.auto_now);
        ctx.probe(cell::NEED, self.lag.latency() as f32);
        ctx.probe(cell::TOLD, self.lag.told() as f32);
        for (k, x) in buf.iter().enumerate() {
            io.l[k] = x[0] as f32;
            io.r[k] = x[1] as f32;
        }
    }

    fn latency(&self) -> usize {
        self.lag.latency()
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        match new.downcast::<Kernel>() {
            Ok(k) if k.block() == SHORT => self.short.swap(k).map(|k| k as Box<dyn Any + Send>),
            Ok(k) => self.long.swap(k).map(|k| k as Box<dyn Any + Send>),
            Err(other) => Some(other),
        }
    }
}
