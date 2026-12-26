//! Wavewright: three oscillators that read tables of waves, bend them and each other, two filters
//! with many characters, and movement for everything.

mod face;
mod formula;
pub mod osc;
mod sounds;
pub mod table;

use crate::kit::arp::{self, Arp, Notes, arp_defs};
use crate::kit::chain::{Chain, chain_defs};
use crate::kit::env::{self, E, Env, env_defs};
use crate::kit::filter::{self, Filter};
use crate::kit::hands::{Hands, MODES, Start};
use crate::kit::lfo::{self, L, Lfo, lfo_defs};
use crate::kit::matrix::{Matrix, connections};
use crate::kit::over::Half;
use crate::kit::sine;
use crate::kit::{Last, frac, join, over_len as MOST, rows, start, total};
use osc::{Osc, STACKS, WARPS};
use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use table::{NAMES, Table};
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::analyse::Analyser;
use wright_dsp::osc::{pulse, saw, triangle};
use wright_dsp::store::{Later, is_live};
use wright_dsp::{Pole, Rng, corner, db, mix, pan};

params! { P {
    "Voices" {
        VOICES = Def::whole("voices", "Voices", 1.0, 24.0, 12.0),
        VOICE_MODE = Def::pick("voice_mode", "Playing", MODES, 0),
        GLIDE = Def::secs("glide", "Glide", 0.0, 4.0, 0.0),
        GLIDE_ALL = Def::switch("glide_all", "Always glide", true),
        TOUCH = Def::pct("touch", "Touch", 0.6),
        DRIFT = Def::pct("drift", "Drift", 0.08),
        APART = Def::pct("apart", "Apart", 0.0),
        LEVEL = Def::db("level", "Level", -30.0, 24.0, 0.0),
        TUNE = Def::semi("tune", "Tune", -24.0, 24.0, 0.0)
    }
    "Sub" {
        SUB = Def::switch("sub", "On", false),
        SUB_SHAPE = Def::pick("sub_shape", "Shape", &["Sine", "Triangle", "Saw", "Square", "Thin pulse"], 0),
        SUB_OCT = Def::whole("sub_oct", "Octave", -3.0, 1.0, -1.0),
        SUB_LEVEL = Def::pct("sub_level", "Level", 0.6),
        SUB_TO = Def::pick("sub_to", "Goes to", WAYS, 0)
    }
    "Noise" {
        NOISE = Def::switch("noise", "On", false),
        NOISE_KIND = Def::pick("noise_kind", "Kind", NOISES, 0),
        NOISE_COLOUR = Def::pct("noise_colour", "Colour", 0.5),
        NOISE_WIDTH = Def::pct("noise_width", "Width", 0.7),
        NOISE_LEVEL = Def::pct("noise_level", "Level", 0.4),
        NOISE_TO = Def::pick("noise_to", "Goes to", WAYS, 0)
    }
    "Filters" {
        ROW = Def::pct("row", "In a row", 0.0)
    }
    "Macros" {
        MACRO5 = Def::pct("macro5", "Macro 5", 0.0),
        MACRO6 = Def::pct("macro6", "Macro 6", 0.0),
        MACRO7 = Def::pct("macro7", "Macro 7", 0.0),
        MACRO8 = Def::pct("macro8", "Macro 8", 0.0)
    }
} }

/// Most notes at once.
const VOICES: usize = 24;
const WAYS: &[&str] = &["Filter 1", "Filter 2", "Both filters", "Past filters"];
const NOISES: &[&str] = &["White", "Pink", "Brown", "Crackle", "Rain", "Digital", "Wind", "Hum"];

rows! { $ O osc_defs {
    ON = switch("_on", "On", false),
    TABLE = pick("_table", "Table", NAMES, 1),
    PLACE = pct("_place", "Place", 0.0),
    OCTAVE = whole("_octave", "Octave", -4.0, 4.0, 0.0),
    SEMI = whole("_semi", "Semi", -12.0, 12.0, 0.0),
    FINE = cents("_fine", "Fine", -100.0, 100.0, 0.0),
    BEND1 = pick("_bend1", "First bend", WARPS, 0),
    BY1 = pct("_by1", "First amount", 0.0),
    BEND2 = pick("_bend2", "Second bend", WARPS, 0),
    BY2 = pct("_by2", "Second amount", 0.0),
    COPIES = whole("_copies", "Copies", 1.0, 16.0, 1.0),
    DETUNE = pct("_detune", "Detune", 0.4),
    BLEND = pct("_blend", "Blend", 0.8),
    WIDTH = pct("_width", "Width", 0.7),
    STACK = pick("_stack", "Copies are", STACKS, 0),
    SCATTER = pct("_scatter", "Scatter", 0.0),
    PHASE = num("_phase", "Phase", 0.0, 1.0, 0.0, Unit::Percent),
    CHANCE = pct("_chance", "Loose", 1.0),
    LEVEL = pct("_level", "Level", 0.7),
    PAN = both("_pan", "Pan", 0.0),
    KEYS = switch("_keys", "Follows the keys", true),
    TO = pick("_to", "Goes to", WAYS, 0),
} }

rows! { $ F filter_defs {
    ON = switch("_on", "On", false),
    KIND = pick("_kind", "Kind", filter::KINDS, 0),
    HZ = hz("_hz", "Corner", 20.0, 20_000.0, 1200.0),
    RES = pct("_res", "Resonance", 0.2),
    DRIVE = pct("_drive", "Drive", 0.0),
    MORE = pct("_more", "Third knob", 0.0),
    BY_ENV = both("_env", "Env 2", 0.0),
    KEYS = pct("_key", "Key", 0.3),
    MIX = pct("_mix", "Mix", 1.0),
    LEVEL = db("_level", "Level", -24.0, 12.0, 0.0),
} }

crate::kit::sound::places!(O, F);

/// What can move things.
pub const SOURCES: &[&str] = &[
    "Nothing",
    "Envelope 1",
    "Envelope 2",
    "Envelope 3",
    "Envelope 4",
    "LFO 1",
    "LFO 2",
    "LFO 3",
    "LFO 4",
    "LFO 5",
    "LFO 6",
    "LFO 7",
    "LFO 8",
    "Velocity",
    "Key",
    "Mod wheel",
    "Pressure",
    "Slide",
    "Bend",
    "Pedal",
    "Macro 1",
    "Macro 2",
    "Macro 3",
    "Macro 4",
    "Macro 5",
    "Macro 6",
    "Macro 7",
    "Macro 8",
    "Chance",
    "Every other note",
    "Step lane",
    "Voice",
    "Loudness",
    "Oscillator A",
    "Oscillator B",
    "Oscillator C",
];
pub mod src {
    pub const ENV: usize = 1;
    pub const LFO: usize = 5;
    pub const VEL: usize = 13;
    pub const KEY: usize = 14;
    pub const WHEEL: usize = 15;
    pub const PRESS: usize = 16;
    pub const SLIDE: usize = 17;
    pub const BEND: usize = 18;
    pub const PEDAL: usize = 19;
    pub const MACRO: usize = 20;
    pub const CHANCE: usize = 28;
    pub const OTHER: usize = 29;
    pub const LANE: usize = 30;
    pub const VOICE: usize = 31;
    pub const LOUD: usize = 32;
    pub const OSC: usize = 33;
    pub const N: usize = 36;
}

const OSC_A: [Def; O::N] = {
    let mut d = osc_defs!("a", "Oscillator A");
    d[O::ON as usize] = Def::switch("a_on", "On", true).on_page("Oscillator A");
    d
};
const FILTER_1: [Def; F::N] = {
    let mut d = filter_defs!("f1", "Filter 1");
    d[F::ON as usize] = Def::switch("f1_on", "On", true).on_page("Filter 1");
    d
};
const LINKS: [[Def; 5]; SLOTS] =
    connections!(SOURCES; 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20 21 22 23 24 25 26 27 28 29 30 31 32);
pub const SLOTS: usize = 32;
pub const PLACES: usize = 6;
pub const ENVS: usize = 4;
pub const LFOS: usize = 8;

const GROUPS: &[&[Def]] = &[
    DEFS,
    &OSC_A,
    &osc_defs!("b", "Oscillator B"),
    &osc_defs!("c", "Oscillator C"),
    &FILTER_1,
    &filter_defs!("f2", "Filter 2"),
    &env_defs!("e1", "Envelope 1"),
    &env_defs!("e2", "Envelope 2"),
    &env_defs!("e3", "Envelope 3"),
    &env_defs!("e4", "Envelope 4"),
    &lfo_defs!("l1", "Own LFO 1"),
    &lfo_defs!("l2", "Own LFO 2"),
    &lfo_defs!("l3", "Own LFO 3"),
    &lfo_defs!("l4", "Own LFO 4"),
    &lfo_defs!("l5", "Own LFO 5"),
    &lfo_defs!("l6", "Own LFO 6"),
    &lfo_defs!("l7", "Own LFO 7"),
    &lfo_defs!("l8", "Own LFO 8"),
    &arp_defs!("arp", "Arpeggiator"),
    &chain_defs!("c1", "Place 1"),
    &chain_defs!("c2", "Place 2"),
    &chain_defs!("c3", "Place 3"),
    &chain_defs!("c4", "Place 4"),
    &chain_defs!("c5", "Place 5"),
    &chain_defs!("c6", "Place 6"),
    LINKS.as_flattened(),
];
pub const ALL: &[Def] = &join::<{ total(GROUPS) }>(GROUPS);
pub const OSC: usize = start(GROUPS, 1);
pub const FILTER: usize = start(GROUPS, 4);
pub const ENV: usize = start(GROUPS, 6);
pub const LFO: usize = start(GROUPS, 10);
pub const ARP: usize = start(GROUPS, 18);
pub const CHAIN: usize = start(GROUPS, 19);
/// First connection. Only what is before it can be moved.
pub const MATRIX: usize = start(GROUPS, 25);

/// Tables with the drawn slow waves.
pub const WAVES: [&str; LFOS] = ["lfo 1", "lfo 2", "lfo 3", "lfo 4", "lfo 5", "lfo 6", "lfo 7", "lfo 8"];

pub const SPEC: Spec = Spec {
    name: "Wavewright",
    id: "wavewright",
    tagline: "Wavetable synthesizer with three oscillators, two filters and movement for everything",
    size: (1240.0, 732.0),
    theme: Theme::new(0x090b13, 0x111523, 0xdde5ff, 0x35e0d0)
        .second(0xff5fa8)
        .glass(0x05070d)
        .line(0x232a42)
        .knob(Knob::Neon, 0x171c2e)
        .faces(Face::Sans, Face::Light)
        .round(7.0),
    defs: ALL,
    presets: sounds::all,
    engine: |rate, _| Box::new(Wavewright::new(rate)),
    heavy: Some(|order, shared, _| Box::new([0, 1, 2].map(|k| table::get(order[k], k, shared))) as Box<dyn Any + Send>),
    face: face::draw,
    ..Spec::BASE
};

/// Where the numbers for the window begin.
pub mod show {
    pub const PLACE: usize = 0;
    pub const TURN: usize = 3;
    pub const ENV: usize = 11;
    pub const CORNER: usize = 15;
    pub const STEP: usize = 17;
    pub const SCOPE: usize = 64;
    pub const SPECTRUM: usize = 384;
}

struct Voice {
    on: bool,
    key: u8,
    ch: u8,
    vel: f32,
    note: f32,
    goal: f32,
    slide: f32,
    env: [Env; ENVS],
    lfo: [Lfo; LFOS],
    osc: [Osc; 3],
    heard: osc::Others,
    sub: f32,
    noise: [Noise; 2],
    filter: [Filter; 2],
    gain: f32,
    levels: [[f32; 2]; 5],
    drift: [Pole; 3],
    from: [f32; src::N],
    /// The values of this voice, after everything that moves them.
    x: Vec<f32>,
    loud: f32,
    /// What goes to the first filter, to the second and past both.
    buses: [[[f32; MOST]; 2]; 3],
    /// The note with all bends.
    pitch: f32,
    pans: [Last<1, 2>; 3],
    tunes: [Last<1, 1>; 3],
}

#[derive(Clone, Copy, Default)]
struct Noise {
    a: [f32; 4],
    tone: [Pole; 2],
    count: f32,
}

impl Noise {
    /// `t` is the length of a sample in seconds, times 48000 it is 1 at the usual rate.
    #[inline]
    fn tick(&mut self, kind: usize, rng: &mut Rng, hz: f32, rate: f32) -> f32 {
        let w = rng.both();
        let a = &mut self.a;
        match kind {
            0 => 0.7 * w,
            1 => {
                a[0] += (w - a[0]) * 0.0035;
                a[1] += (w - a[1]) * 0.045;
                a[2] += (w - a[2]) * 0.38;
                3.2 * a[0] * 3.0 + 1.6 * a[1] + 0.7 * a[2]
            }
            2 => {
                a[0] += (w - a[0]) * 0.0065;
                12.0 * a[0]
            }
            3 | 4 => {
                let often = if kind == 3 { 14.0 } else { 700.0 };
                if rng.unit() < often / rate {
                    a[0] = w.signum() * (0.4 + 0.6 * rng.unit());
                }
                let y = a[0] - a[1];
                a[1] += y * if kind == 3 { 0.30 } else { 0.09 };
                a[0] *= 1.0 - if kind == 3 { 90.0 } else { 900.0 } / rate;
                2.4 * y + if kind == 3 { 0.012 * w } else { 0.0 }
            }
            5 => {
                self.count += hz * 16.0 / rate;
                if self.count >= 1.0 {
                    self.count = frac(self.count);
                    a[0] = 0.75 * w;
                }
                a[0]
            }
            6 => {
                // A band that wanders like gusts.
                a[2] += (w - a[2]) * 14.0 / rate;
                let f = (0.06 + 3.0 * a[2]).clamp(0.02, 0.35) * 48_000.0 / rate;
                a[0] += f * a[1];
                a[1] += f * (w - a[0] - 0.12 * a[1]);
                0.35 * a[1]
            }
            _ => {
                self.count = frac(self.count + 50.0 / rate);
                let t = self.count;
                0.5 * sine(t) + 0.25 * sine(2.0 * t) + 0.3 * sine(3.0 * t) + 0.12 * sine(7.0 * t) + 0.05 * w
            }
        }
    }
}

impl Voice {
    fn new(rate: f32, seed: u32) -> Self {
        Self {
            on: false,
            key: 60,
            ch: 0,
            vel: 0.0,
            note: 60.0,
            goal: 60.0,
            slide: 0.0,
            env: Default::default(),
            lfo: std::array::from_fn(|k| Lfo::new(seed * 31 + k as u32)),
            osc: [Osc::new(), Osc::new(), Osc::new()],
            heard: [[0.0; MOST]; 5],
            sub: 0.0,
            noise: Default::default(),
            filter: [Filter::new(rate), Filter::new(rate)],
            gain: 0.0,
            levels: [[0.0; 2]; 5],
            drift: Default::default(),
            from: [0.0; src::N],
            x: ALL[..MATRIX].iter().map(Def::default).collect(),
            loud: 0.0,
            buses: [[[0.0; MOST]; 2]; 3],
            pitch: 60.0,
            pans: Default::default(),
            tunes: Default::default(),
        }
    }
}

struct Wavewright {
    rate: f32,
    /// Twice the rate of the host, unless that is high enough.
    over: usize,
    voices: Vec<Voice>,
    hands: Hands,
    tables: [Arc<Table>; 3],
    waves: [lfo::Wave; LFOS],
    seen: u32,
    matrix: Matrix,
    arp: Arp,
    arp_was: bool,
    chain: Chain,
    down: [Half; 2],
    /// Slow waves that run on without notes.
    free: [Lfo; LFOS],
    free_now: [f32; LFOS],
    wheel: f32,
    press: [f32; 16],
    slide: [f32; 16],
    bend: [f32; 16],
    pedal: f32,
    newest: usize,
    count: u32,
    /// Values for what all voices share.
    x: Vec<f32>,
    rng: Rng,
    analyser: Later<Analyser>,
    scope: ([f32; 320], usize, bool, f32),
    /// The voice that gets ready next.
    turn: usize,
}

/// Adds a stereo sound to one or both filters or to what goes past them, with gliding levels.
#[inline]
fn send(way: usize, buses: &mut [[[f32; MOST]; 2]; 3], l: &[f32], r: &[f32], was: [f32; 2], now: [f32; 2]) {
    let step = 1.0 / l.len() as f32;
    let mut into = |k: usize| {
        let [a, b] = &mut buses[k];
        for i in 0..l.len() {
            let t = (i + 1) as f32 * step;
            a[i] += l[i] * (was[0] + (now[0] - was[0]) * t);
            b[i] += r[i] * (was[1] + (now[1] - was[1]) * t);
        }
    };
    match way {
        0 => into(0),
        1 => into(1),
        2 => {
            into(0);
            into(1);
        }
        _ => into(2),
    }
}

/// What all voices need to know in a slice.
struct Moment<'a> {
    rate: f32,
    over: usize,
    n: usize,
    ctx: &'a Ctx,
    beat: f64,
    base: &'a [f32],
    tables: &'a [Arc<Table>; 3],
    waves: &'a [lfo::Wave; LFOS],
    matrix: &'a Matrix,
    free: &'a [f32; LFOS],
    bend: f32,
}

impl Voice {
    /// One slice at the inner rate, up to the filters.
    fn play(&mut self, m: &Moment, rng: &mut Rng) {
        let fast = m.rate * m.over as f32;
        let len = m.n * m.over;
        let dt = m.n as f32 / m.rate;
        for k in 0..ENVS {
            let set = env::Set::read(&self.x, ENV + k * E::N);
            self.from[src::ENV + k] = self.env[k].step(&set, dt);
        }
        for k in 0..LFOS {
            let at = LFO + k * L::N;
            self.from[src::LFO + k] = if self.x[at + L::MODE as usize] < 0.5 {
                m.free[k]
            } else if m.matrix.uses(src::LFO + k) || k < 2 {
                self.lfo[k].step(&lfo::Set::read(&self.x, at), &m.waves[k], dt, m.beat, m.ctx.tempo)
            } else {
                0.0
            };
        }
        self.from[src::LOUD] = self.loud;
        for k in 0..3 {
            self.from[src::OSC + k] = self.heard[k][0];
        }
        self.x.copy_from_slice(m.base);
        m.matrix.apply(&self.from, ALL, &mut self.x);
        let x = &self.x;
        let p = |p: P| x[p as usize];
        if self.slide != 0.0 {
            self.note += self.slide * dt;
            if (self.note - self.goal) * self.slide >= 0.0 {
                self.note = self.goal;
                self.slide = 0.0;
            }
        }
        let note = self.note + m.bend + p(P::TUNE);
        self.pitch = note;
        let hz = m.ctx.tuning.at(note);
        self.buses = [[[0.0; MOST]; 2]; 3];
        let buses = &mut self.buses;
        let (mut a, mut b) = ([0f32; MOST], [0f32; MOST]);

        if p(P::NOISE) > 0.5 {
            let kind = p(P::NOISE_KIND) as usize;
            let colour = p(P::NOISE_COLOUR);
            // Made at the outer rate and held: noise has no overtones that could fold, and the
            // filter behind the voices takes away what holding adds above 20 kHz.
            let slow = m.rate;
            let (low, high) = (
                corner(20_000.0 * 0.008f32.powf((1.0 - 2.0 * colour).max(0.0)), slow),
                corner(20.0 * 300f32.powf((2.0 * colour - 1.0).max(0.0)), slow),
            );
            let wide = p(P::NOISE_WIDTH);
            for j in 0..m.n {
                let [y0, y1] = std::array::from_fn(|c| {
                    let q = &mut self.noise[c];
                    let y = q.tick(kind, rng, hz, slow);
                    let y = q.tone[0].low(y, low);
                    q.tone[1].high(y, high)
                });
                let mid = 0.7 * (y0 + y1);
                let (ya, yb) = (mix(mid, y0, wide), mix(mid, y1, wide));
                for i in j * m.over..(j + 1) * m.over {
                    a[i] = ya;
                    b[i] = yb;
                    self.heard[4][i] = mid;
                }
            }
            let g = p(P::NOISE_LEVEL).powi(2) * 1.1;
            send(p(P::NOISE_TO) as usize, buses, &a[..len], &b[..len], self.levels[4], [g, g]);
            self.levels[4] = [g, g];
        }
        if p(P::SUB) > 0.5 {
            let f = (hz * p(P::SUB_OCT).exp2() / fast).min(0.4);
            let shape = p(P::SUB_SHAPE) as usize;
            for i in 0..len {
                self.sub = frac(self.sub + f);
                let t = self.sub;
                a[i] = match shape {
                    0 => sine(t),
                    1 => triangle(frac(t + 0.25)) * 1.1,
                    2 => 0.7 * saw(t, f),
                    3 => 0.62 * pulse(t, f, 0.5),
                    _ => 0.7 * pulse(t, f, 0.2),
                };
            }
            self.heard[3][..len].copy_from_slice(&a[..len]);
            let g = p(P::SUB_LEVEL).powi(2) * 1.1;
            send(p(P::SUB_TO) as usize, buses, &a[..len], &a[..len], self.levels[3], [g, g]);
            self.levels[3] = [g, g];
        }
        // The last one first, so that A can be bent by B and C, and B by C, without delay.
        for k in [2, 1, 0] {
            let at = OSC + k * O::N;
            let g = |o: O| x[at + o as usize];
            // The table of one that was just switched on comes in a moment.
            if g(O::ON) < 0.5 || m.tables[k].frames == 0 {
                self.levels[k] = [0.0; 2];
                continue;
            }
            let drift = self.drift[k].low(rng.both(), 0.004) * p(P::DRIFT) * 2.2;
            let tune = 12.0 * g(O::OCTAVE) + g(O::SEMI) + 0.01 * g(O::FINE) + drift;
            let set = osc::Set {
                table: &m.tables[k],
                place: g(O::PLACE),
                hz: if g(O::KEYS) > 0.5 { hz } else { 261.626 } * self.tunes[k].get([tune], || [(tune / 12.0).exp2()])[0],
                warps: [(g(O::BEND1) as usize, g(O::BY1)), (g(O::BEND2) as usize, g(O::BY2))],
                voices: g(O::COPIES) as usize,
                detune: g(O::DETUNE),
                blend: g(O::BLEND),
                width: g(O::WIDTH),
                stack: g(O::STACK) as usize,
                scatter: 0.5 * g(O::SCATTER),
            };
            let mut mono = [0f32; MOST];
            self.osc[k].run(&set, fast, &self.heard, &mut a[..len], &mut b[..len], &mut mono[..len]);
            self.heard[k] = mono;
            let [gl, gr] = self.pans[k].get([g(O::PAN)], || pan(g(O::PAN)).into());
            let level = g(O::LEVEL).powi(2);
            let now = [level * gl, level * gr];
            if level > 0.0 || self.levels[k][0] + self.levels[k][1] > 0.0 {
                send(g(O::TO) as usize, buses, &a[..len], &b[..len], self.levels[k], now);
            }
            self.levels[k] = now;
        }
    }

    /// How filter `k` is set, if it is on.
    fn filter_set(&self, k: usize) -> Option<filter::Set> {
        let g = |f: F| self.x[FILTER + k * F::N + f as usize];
        let octaves = g(F::KEYS) * (self.pitch - 60.0) / 12.0 + 8.0 * g(F::BY_ENV) * self.from[src::ENV + 1];
        (g(F::ON) > 0.5).then(|| filter::Set {
            kind: g(F::KIND) as usize,
            hz: g(F::HZ) * octaves.exp2(),
            res: g(F::RES),
            drive: g(F::DRIVE),
            more: g(F::MORE),
        })
    }

    /// Adds what comes out of the filters. Returns whether the voice still sounds.
    fn close(&mut self, l: &mut [f32], r: &mut [f32]) -> bool {
        let p = |p: P| self.x[p as usize];
        let apart = p(P::APART) * if self.from[src::OTHER] > 0.0 { 1.0 } else { -1.0 } * (0.4 + 0.6 * self.from[src::CHANCE].abs());
        let (gl, gr) = pan(apart);
        let touch = mix(1.0, self.vel * self.vel, p(P::TOUCH));
        let gain = self.from[src::ENV] * touch;
        let step = (gain - self.gain) / l.len() as f32;
        let mut top = 0f32;
        let [_, two, out] = &self.buses;
        for (i, (l, r)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
            let g = self.gain + step * (i + 1) as f32;
            let (y, z) = (out[0][i] + two[0][i], out[1][i] + two[1][i]);
            top = if y.abs() > top { y.abs() } else { top };
            *l += y * g * gl;
            *r += z * g * gr;
        }
        self.gain = gain;
        self.loud += (top.min(1.5) - self.loud) * 0.1;
        self.env[0].is_on() || self.gain > 1e-5
    }
}

/// Filter `k` of all voices, side by side.
fn run_filters(voices: &mut [Voice], k: usize, len: usize, fast: f32) {
    let wet = |v: &Voice| v.x[FILTER + k * F::N + F::MIX as usize];
    let mut dry = [[[0f32; MOST]; 2]; VOICES];
    for (v, dry) in voices.iter().filter(|v| v.on).zip(&mut dry) {
        if wet(v) < 1.0 {
            *dry = v.buses[k];
        }
    }
    let jobs = voices.iter_mut().filter(|v| v.on).filter_map(|v| {
        let set = v.filter_set(k)?;
        let [l, r] = &mut v.buses[k];
        Some(filter::Job { filter: &mut v.filter[k], l: &mut l[..len], r: &mut r[..len], set })
    });
    filter::run_all(jobs, fast);
    for (v, dry) in voices.iter_mut().filter(|v| v.on).zip(&dry) {
        if v.x[FILTER + k * F::N + F::ON as usize] <= 0.5 {
            continue;
        }
        let (wet, level) = (wet(v), v.x[FILTER + k * F::N + F::LEVEL as usize]);
        for (bus, dry) in v.buses[k].iter_mut().zip(dry) {
            let bus = &mut bus[..len];
            if wet < 1.0 {
                bus.iter_mut().zip(dry).for_each(|(y, dry)| *y = mix(*dry, *y, wet));
            }
            if level != 0.0 {
                let level = db(level);
                bus.iter_mut().for_each(|y| *y *= level);
            }
        }
    }
}

impl Wavewright {
    fn new(rate: f32) -> Self {
        let over = if rate < 64_000.0 { 2 } else { 1 };
        let saw = table::first();
        Self {
            rate,
            over,
            voices: (0..VOICES as u32).map(|k| Voice::new(rate * over as f32, k + 1)).collect(),
            hands: Hands::new(VOICES),
            tables: [saw.clone(), saw.clone(), saw],
            waves: Default::default(),
            seen: 0,
            matrix: Matrix::default(),
            arp: Arp::default(),
            arp_was: false,
            chain: Chain::new(PLACES, rate),
            down: Default::default(),
            free: std::array::from_fn(|k| Lfo::new(k as u32 + 900)),
            free_now: [0.0; LFOS],
            wheel: 0.0,
            press: [0.0; 16],
            slide: [0.0; 16],
            bend: [0.0; 16],
            pedal: 1.0,
            newest: 0,
            count: 0,
            x: ALL[..MATRIX].iter().map(Def::default).collect(),
            rng: Rng::new(12),
            analyser: Later::new(move |_| Analyser::new(rate)),
            scope: ([0.0; 320], 0, false, 0.0),
            turn: 0,
        }
    }

    fn begin(&mut self, s: Start, v: &Values) {
        let glide = v[P::GLIDE];
        let voice = &mut self.voices[s.voice];
        let was = voice.on;
        let from = if s.tied { voice.note } else { s.before };
        voice.goal = s.key as f32;
        if glide > 0.001 && from.is_finite() && (s.tied || v.on(P::GLIDE_ALL)) {
            voice.note = from;
            voice.slide = (voice.goal - from) / glide;
        } else {
            voice.note = voice.goal;
            voice.slide = 0.0;
        }
        voice.key = s.key;
        voice.ch = s.ch;
        voice.on = true;
        self.newest = s.voice;
        if s.tied {
            return;
        }
        self.count += 1;
        voice.vel = s.vel;
        voice.from[src::VEL] = s.vel;
        voice.from[src::CHANCE] = self.rng.both();
        voice.from[src::OTHER] = if self.count % 2 == 0 { 1.0 } else { -1.0 };
        voice.from[src::VOICE] = s.voice as f32 / 11.5 - 1.0;
        voice.env.iter_mut().for_each(Env::on);
        voice.lfo.iter_mut().for_each(Lfo::start);
        if !was {
            voice.x.copy_from_slice(&v.0[..MATRIX]);
            for (k, o) in voice.osc.iter_mut().enumerate() {
                let g = |o: O| v[OSC + k * O::N + o as usize];
                o.start(g(O::PHASE), g(O::CHANCE), &mut self.rng);
            }
            voice.sub = 0.0;
            voice.filter.iter_mut().for_each(Filter::clear);
            voice.levels = [[0.0; 2]; 5];
            voice.heard = [[0.0; MOST]; 5];
            voice.gain = 0.0;
        }
    }

    fn end(&mut self, mut which: u64) {
        while which != 0 {
            let i = which.trailing_zeros() as usize;
            self.voices[i].env.iter_mut().for_each(Env::off);
            which &= which - 1;
        }
    }

    /// A note from the keys or from the arpeggiator.
    fn note(&mut self, e: Event, v: &Values) {
        let mode = v.pick(P::VOICE_MODE);
        match e {
            Event::On { key, ch, vel } => {
                let s = self.hands.on(key, ch, vel, mode, v[P::VOICES] as usize);
                self.begin(s, v);
            }
            Event::Off { key, ch, .. } => {
                let (done, back) = self.hands.off(key, ch, mode);
                self.end(done);
                if let Some(s) = back {
                    self.begin(s, v);
                }
            }
            _ => {}
        }
    }

    fn slice(&mut self, l: &mut [f32], r: &mut [f32], v: &Values, ctx: &Ctx, beat: f64) {
        let n = l.len();
        let len = n * self.over;
        let own = v.0.len() - ALL.len();
        debug_assert!(own > 0);
        let macros = ALL.len() + wright_core::common::C::MACRO1 as usize;
        let dt = n as f32 / self.rate;
        let mut shared = [0f32; src::N];
        shared[src::WHEEL] = self.wheel;
        shared[src::PEDAL] = self.pedal;
        shared[src::LANE] = self.arp.lane;
        for k in 0..4 {
            shared[src::MACRO + k] = v[macros + k];
            shared[src::MACRO + 4 + k] = v.nth(P::MACRO5, k);
        }
        for k in 0..LFOS {
            let set = lfo::Set::read(&self.x, LFO + k * L::N);
            if set.mode == 0 {
                self.free_now[k] = self.free[k].step(&set, &self.waves[k], dt, beat, ctx.tempo);
            }
        }
        let (mut a, mut b) = ([0f32; MOST], [0f32; MOST]);
        let mut any = false;
        for voice in &mut self.voices {
            if !voice.on {
                continue;
            }
            any = true;
            let ch = voice.ch as usize & 15;
            for k in src::WHEEL..src::CHANCE {
                voice.from[k] = shared[k];
            }
            voice.from[src::LANE] = shared[src::LANE];
            voice.from[src::KEY] = (voice.key as f32 - 60.0) / 48.0;
            voice.from[src::PRESS] = self.press[ch].max(self.press[0]);
            voice.from[src::SLIDE] = self.slide[ch];
            let bend = self.bend[0] + if ch > 0 { self.bend[ch] } else { 0.0 };
            voice.from[src::BEND] = (bend / 12.0).clamp(-1.0, 1.0);
            let m = Moment {
                rate: self.rate,
                over: self.over,
                n,
                ctx,
                beat,
                base: &v.0[..MATRIX],
                tables: &self.tables,
                waves: &self.waves,
                matrix: &self.matrix,
                free: &self.free_now,
                bend,
            };
            voice.play(&m, &mut self.rng);
        }
        let fast = self.rate * self.over as f32;
        run_filters(&mut self.voices, 0, len, fast);
        for v in self.voices.iter_mut().filter(|v| v.on) {
            let row = v.x[P::ROW as usize];
            let [one, two, out] = &mut v.buses;
            for ((one, two), out) in one.iter().zip(two).zip(out) {
                for ((one, two), out) in one[..len].iter().zip(two).zip(out) {
                    *two += one * row;
                    *out += one * (1.0 - row);
                }
            }
        }
        run_filters(&mut self.voices, 1, len, fast);
        for (i, voice) in self.voices.iter_mut().enumerate().filter(|v| v.1.on) {
            if !voice.close(&mut a[..len], &mut b[..len]) {
                voice.on = false;
                self.hands.slots.done(i);
            }
        }
        if self.over == 2 {
            self.down[0].down(&a[..len], l);
            self.down[1].down(&b[..len], r);
        } else {
            l.copy_from_slice(&a[..len]);
            r.copy_from_slice(&b[..len]);
        }
        // What all voices share moves with the newest note.
        let newest = &self.voices[self.newest];
        self.x.copy_from_slice(&v.0[..MATRIX]);
        self.matrix.apply(&newest.from, ALL, &mut self.x);
        let level = 0.26 * db(self.x[P::LEVEL as usize]);
        l.iter_mut().chain(r.iter_mut()).for_each(|y| *y *= level);
        self.chain.run(l, r, &self.x, CHAIN, ctx.tuning.at(newest.goal), ctx);
        self.show(l, r, any, ctx);
    }

    /// Numbers for the window.
    fn show(&mut self, l: &[f32], r: &[f32], any: bool, ctx: &Ctx) {
        let voice = &self.voices[self.newest];
        for k in 0..3 {
            ctx.probe(show::PLACE + k, if any { voice.x[OSC + k * O::N + O::PLACE as usize] } else { f32::NAN });
        }
        for k in 0..LFOS {
            let free = self.x[LFO + k * L::N + L::MODE as usize] < 0.5;
            ctx.probe(
                show::TURN + k,
                if free {
                    self.free[k].turn
                } else if any {
                    voice.lfo[k].turn
                } else {
                    0.0
                },
            );
        }
        for k in 0..ENVS {
            ctx.probe(show::ENV + k, if any { voice.env[k].value() } else { 0.0 });
        }
        for k in 0..2 {
            let g = |f: F| voice.x[FILTER + k * F::N + f as usize];
            let octaves = g(F::KEYS) * (voice.note - 60.0) / 12.0 + 8.0 * g(F::BY_ENV) * voice.from[src::ENV + 1];
            ctx.probe(show::CORNER + k, if any { g(F::HZ) * octaves.exp2() } else { 0.0 });
        }
        ctx.probe(show::STEP, if self.arp.is_busy() { self.arp.shown as f32 } else { -1.0 });
        self.analyser.show(ctx.watched());
        let (ring, at, open, last) = &mut self.scope;
        for (a, b) in l.iter().zip(r) {
            let y = 0.5 * (a + b);
            if let Some(a) = self.analyser.get()
                && a.push(y)
            {
                for (k, z) in a.bands.iter().enumerate() {
                    ctx.probe(show::SPECTRUM + k, *z);
                }
            }
            // It starts where the wave goes up, so that the picture stands still.
            if !*open && *last <= 0.0 && y > 0.0 {
                *open = true;
                *at = 0;
            }
            *last = y;
            if *open {
                ring[*at] = y;
                *at += 1;
                if *at == ring.len() {
                    for (k, y) in ring.iter().enumerate() {
                        ctx.probe(show::SCOPE + k, *y);
                    }
                    *open = false;
                }
            }
        }
    }
}

impl Engine for Wavewright {
    fn event(&mut self, e: Event, v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::On { .. } | Event::Off { .. } => {
                if v.on(ARP + arp::A::ON as usize) {
                    self.arp.event(e, &arp::Set::read(&v.0, ARP));
                } else {
                    self.note(e, v);
                }
            }
            Event::Cc { cc: 1, value, .. } => self.wheel = value,
            Event::Cc { cc: 11, value, .. } => self.pedal = value,
            Event::Cc { cc: 64, value, .. } => {
                let done = self.hands.sustain(value > 0.5);
                self.end(done);
            }
            Event::Cc { cc: 66, value, .. } => {
                let done = self.hands.sostenuto(value > 0.5);
                self.end(done);
            }
            Event::Pressure { ch, value } => self.press[ch as usize & 15] = value,
            Event::KeyPressure { value, .. } => self.press[0] = value,
            Event::Timbre { ch, value } => self.slide[ch as usize & 15] = value,
            Event::Bend { ch, semis } => self.bend[ch as usize & 15] = semis,
            Event::Panic => {
                for voice in &mut self.voices {
                    voice.on = false;
                    voice.env.iter_mut().for_each(Env::kill);
                }
                self.hands.clear();
                self.arp.clear();
                self.chain.clear();
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen && self.waves.iter_mut().zip(WAVES).all(|(w, name)| w.load(&ctx.shared, name)) && self.arp.load(&ctx.shared)
        {
            self.seen = changed;
        }
        self.matrix.read(v, ALL, MATRIX, SLOTS);
        // Only oscillators that are heard, or could be by a connection, need their table.
        let t = |k: usize| {
            let at = OSC + k * O::N;
            if v[at + O::ON as usize] < 0.5 && !self.matrix.moves(at + O::ON as usize) { table::OFF } else { v[at + O::TABLE as usize] }
        };
        ctx.order([t(0), t(1), t(2), 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        // One silent voice after the other, or all of them before the sound starts.
        for _ in 0..if is_live() { 1 } else { self.voices.len() } {
            self.turn = (self.turn + 1) % self.voices.len();
            let voice = &mut self.voices[self.turn];
            if !voice.on {
                for (k, f) in voice.filter.iter_mut().enumerate() {
                    let g = |f: F| v[FILTER + k * F::N + f as usize];
                    f.ready(if g(F::ON) > 0.5 { g(F::KIND) as usize } else { 0 });
                }
            }
        }
        let n = io.l.len().min(SLICE);
        let set = arp::Set::read(&self.x, ARP);
        let on = v.on(ARP + arp::A::ON as usize);
        if self.arp_was && !on {
            let mut notes = Notes::default();
            self.arp.stop(&mut notes);
            notes.iter().for_each(|e| self.note(e, v));
        }
        self.arp_was = on;
        let per = ctx.beats_per_sample();
        let mut at = 0;
        while at < n {
            let beat = ctx.beat + at as f64 * per;
            let mut m = n - at;
            if on {
                let mut notes = Notes::default();
                m = self.arp.next(&set, beat, per, ctx.playing, m, &mut notes);
                notes.iter().for_each(|e| self.note(e, v));
            }
            self.slice(&mut io.l[at..at + m], &mut io.r[at..at + m], v, ctx, beat);
            at += m;
        }
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        // The box goes back with the old tables in it: this thread must neither ask for memory nor
        // give any back.
        match new.downcast::<[Arc<Table>; 3]>() {
            Ok(mut new) => {
                std::mem::swap(&mut self.tables, &mut *new);
                Some(new)
            }
            Err(new) => Some(new),
        }
    }
}
