//! Analogwright: a synthesizer of the seventies, worked out part by part. No two of its voices are
//! quite the same.

mod face;
pub mod osc;
mod sounds;

use crate::kit::arp::arp_defs;
use crate::kit::chain::chain_defs;
use crate::kit::circuit::{Cascade, Diode, Ring2, Scream, Transistors};
use crate::kit::env::env_defs;
use crate::kit::hands::MODES;
use crate::kit::lfo::lfo_defs;
use crate::kit::matrix::connections;
use crate::kit::synth::{Basics, Layout, Moment, Synth, Voice, show, sources, src};
use crate::kit::{join, over_len, rows, start, total};
use osc::{Osc, WAVES, shape, two};
use wright_core::face::*;
use wright_core::{Ctx, Def, Shared, Spec, params};
use wright_dsp::{Pole, Rng, corner, pan, soft};

/// Copies of a voice that can sound at once for one key.
const STACK: usize = 8;
/// Voices with trimmers of their own.
pub const TRIMS: usize = 16;
pub const VOICES: usize = 16;

params! { P {
    "Oscillators" {
        MODEL = Def::pick("model", "Built with", &["Transistors", "Chips", "Clock", "Loose parts"], 0),
        BEND1 = Def::pct("bend1", "2 bends 1", 0.0),
        BEND2 = Def::pct("bend2", "3 bends 2", 0.0),
        RING = Def::pct("ring", "1 times 2", 0.0),
        NOISE = Def::pct("noise", "Noise", 0.0),
        NOISE_KIND = Def::pick("noise_kind", "Noise is", &["White", "Pink", "Rough"], 0),
        BACK = Def::pct("back", "Feedback", 0.0)
    }
    "High-pass" {
        HIGH_KIND = Def::pick("high_kind", "High-pass", &["Off", "6 dB", "12 dB", "Bass lift"], 0),
        HIGH = Def::hz("high", "High-pass", 16.0, 6000.0, 60.0)
    }
    "Filter" {
        KIND = Def::pick("kind", "Circuit", KINDS, 0),
        HZ = Def::hz("hz", "Corner", 16.0, 20_000.0, 1200.0),
        RES = Def::pct("res", "Resonance", 0.15),
        DRIVE = Def::pct("push_in", "Drive", 0.2),
        BY_ENV = Def::both("by_env", "Envelope", 0.3),
        BY_KEY = Def::pct("by_key", "Key", 0.4),
        BY_OSC = Def::pct("by_osc", "Osc 3", 0.0),
        COLOUR = Def::pct("colour", "Colour", 0.3)
    }
    "Voices" {
        MODE = Def::pick("mode", "Playing", MODES, 0),
        COUNT = Def::whole("count", "Voices", 1.0, 16.0, 8.0),
        COPIES = Def::whole("copies", "Copies", 1.0, 8.0, 1.0),
        DETUNE = Def::pct("detune", "Detune", 0.25),
        WIDTH = Def::pct("apart", "Width", 0.6),
        GLIDE = Def::secs("glide", "Glide", 0.0, 4.0, 0.0),
        GLIDE_ALL = Def::switch("glide_all", "Always glide", true),
        TOUCH = Def::pct("touch", "Touch", 0.5),
        PUSH = Def::pct("push", "Push", 0.15),
        TUNE = Def::semi("tune", "Tune", -24.0, 24.0, 0.0),
        LEVEL = Def::db("level", "Level", -30.0, 24.0, 0.0)
    }
    "Tolerances" {
        AGE = Def::pct("age", "Age", 0.3),
        OFF_TUNE = Def::pct("off_tune", "Pitch", 0.5),
        OFF_HZ = Def::pct("off_hz", "Corner", 0.5),
        OFF_TIME = Def::pct("off_time", "Times", 0.5),
        OFF_WIDTH = Def::pct("off_width", "Pulse width", 0.5),
        WANDER = Def::pct("wander", "Wander", 0.4),
        SPREAD = Def::pct("spread", "Spread", 0.3),
        FINE = Def::pick("fine", "Worked out", &["Twice", "Four times"], 0)
    }
} }

pub const KINDS: &[&str] = &[
    "Ladder 24",
    "Ladder 18",
    "Ladder 12",
    "Ladder band",
    "Cascade 24",
    "Cascade 12",
    "Cascade band",
    "Cascade high",
    "Diode ladder",
    "Silver box",
    "Scream low",
    "Scream high",
    "Scream both",
    "Ring low",
    "Ring band",
    "Ring high",
    "Ring notch",
    "Ring sweep",
];

rows! { $ O osc_defs {
    OCTAVE = whole("_octave", "Octave", -3.0, 3.0, 0.0),
    WAVE = pick("_wave", "Wave", WAVES, 2),
    WIDTH = num("_width", "Width", 0.04, 0.96, 0.5, wright_core::Unit::Percent),
    SEMI = whole("_semi", "Semi", -12.0, 12.0, 0.0),
    FINE = cents("_fine", "Fine", -60.0, 60.0, 0.0),
    LEVEL = pct("_level", "Level", 0.0),
    SYNC = switch("_sync", "Sync", false),
    KEYS = switch("_keys", "Keys", true),
} }
crate::kit::sound::places!(O);

const OSC_1: [Def; O::N] = {
    let mut d = osc_defs!("o1", "Oscillator 1");
    d[O::LEVEL as usize] = Def::pct("o1_level", "Level", 0.8).on_page("Oscillator 1");
    d
};

pub const SOURCES: &[&str] = sources!["Envelope 1", "Envelope 2", "Envelope 3", "LFO 1", "LFO 2", "LFO 3", "Oscillator 3"];
pub const ENV1: usize = src::OWN;
pub const LFO1: usize = src::OWN + 3;
const OSC3: usize = src::OWN + 6;
pub const SLOTS: usize = 20;
pub const PLACES: usize = 4;
const LINKS: [[Def; 5]; SLOTS] = connections!(SOURCES; 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20);

const GROUPS: &[&[Def]] = &[
    DEFS,
    &OSC_1,
    &osc_defs!("o2", "Oscillator 2"),
    &osc_defs!("o3", "Oscillator 3"),
    &env_defs!("e1", "Envelope 1"),
    &env_defs!("e2", "Envelope 2"),
    &env_defs!("e3", "Envelope 3"),
    &lfo_defs!("l1", "Own LFO 1"),
    &lfo_defs!("l2", "Own LFO 2"),
    &lfo_defs!("l3", "Own LFO 3"),
    &arp_defs!("arp", "Arpeggiator"),
    &chain_defs!("c1", "Place 1"),
    &chain_defs!("c2", "Place 2"),
    &chain_defs!("c3", "Place 3"),
    &chain_defs!("c4", "Place 4"),
    LINKS.as_flattened(),
];
pub const ALL: &[Def] = &join::<{ total(GROUPS) }>(GROUPS);
pub const OSC: usize = start(GROUPS, 1);
pub const ENV: usize = start(GROUPS, 4);
pub const LFO: usize = start(GROUPS, 7);
pub const ARP: usize = start(GROUPS, 10);
pub const CHAIN: usize = start(GROUPS, 11);
pub const MATRIX: usize = start(GROUPS, 15);
pub const WAVE_TABLES: [&str; 3] = ["lfo 1", "lfo 2", "lfo 3"];
/// Trimmers of the voices: pitch, corner and place.
pub const TRIM: [&str; 3] = ["trim pitch", "trim corner", "trim place"];

const fn lfo_at(k: usize) -> usize {
    LFO + k * crate::kit::lfo::L::N
}
const fn env_at(k: usize) -> usize {
    ENV + k * crate::kit::env::E::N
}

static LAYOUT: Layout = Layout {
    defs: ALL,
    links: MATRIX,
    slots: SLOTS,
    mode: P::MODE as usize,
    voices: P::COUNT as usize,
    glide: P::GLIDE as usize,
    glide_all: P::GLIDE_ALL as usize,
    touch: P::TOUCH as usize,
    tune: P::TUNE as usize,
    level: P::LEVEL as usize,
    envs: &[env_at(0), env_at(1), env_at(2)],
    env_from: ENV1,
    lfos: &[lfo_at(0), lfo_at(1), lfo_at(2)],
    lfo_from: LFO1,
    waves: &WAVE_TABLES,
    arp: ARP,
    chain: CHAIN,
    places: PLACES,
    most: VOICES,
    over: |x, rate| match (rate < 64_000.0, x[P::FINE as usize] > 0.5) {
        (true, true) => 4,
        (true, false) => 2,
        (false, fine) => {
            if fine && rate < 120_000.0 {
                2
            } else {
                1
            }
        }
    },
    order: |_| [0.0; 12],
    gain: 0.30,
};

pub const SPEC: Spec = Spec {
    name: "Analogwright",
    id: "analogwright",
    tagline: "Synthesizer of the seventies, circuit by circuit, with voices that differ like real ones",
    size: (1240.0, 720.0),
    theme: Theme::new(0x3a2113, 0x17181a, 0xf1ebdc, 0xff8a2b)
        .second(0x6fd38a)
        .glass(0x0b120d)
        .dim(0xa8a294)
        .line(0x3a3b3d)
        .knob(Knob::Studio, 0x1c1d1f)
        .surface(Surface::Wood)
        .faces(Face::Sans, Face::Poster)
        .round(3.0),
    defs: ALL,
    presets: sounds::all,
    engine: |rate, _| Box::new(Synth::<One>::new(&LAYOUT, rate)),
    face: face::draw,
    ..Spec::BASE
};

/// The trimmers as the player has set them, -1 to 1.
struct Trims([[f32; TRIMS]; 3]);

/// As they leave the factory: nobody is perfect.
pub fn factory(k: usize) -> Vec<f32> {
    let mut rng = Rng::new(41 + 7 * k as u32);
    rng.bits();
    (0..TRIMS)
        .map(|j| {
            if k == 2 {
                [0.15, -0.6, 0.6, -0.25, 0.9, -0.9, 0.4, -0.4][j % 8]
            } else {
                (rng.bell() * 60.0).clamp(-100.0, 100.0).round() / 100.0
            }
        })
        .collect()
}

/// A voice board, of which a key uses one or several.
#[derive(Clone, Copy)]
struct Board {
    osc: [Osc; 3],
    /// What this board differs by: pitch, corner, times, width.
    off: [f32; 4],
    walk: [Pole; 3],
    high: [Pole; 2],
    lift: Pole,
    block: [Pole; 3],
    ladder: Transistors,
    cascade: Cascade,
    diode: Diode,
    ring: Ring2,
    scream: [Scream; 2],
    pink: [f32; 3],
    out: f32,
    g: f32,
    noise: f32,
    w: [f32; 3],
}

struct One {
    boards: [Board; STACK],
    mix: [f32; 6],
    /// The board this note plays on: they take turns.
    index: usize,
    osc3: f32,
}

/// Fixed things of a slice for the filters.
struct Set {
    kind: usize,
    res: f32,
    push: f32,
    pull: f32,
    colour: f32,
    block: f32,
}

/// What happens to a board behind its filter.
#[derive(Clone, Copy, Default)]
struct End {
    gain: [f32; 2],
    step: f32,
    harder: f32,
    less: f32,
    gl: f32,
    gr: f32,
}

impl Board {
    /// Filter, loudness and the last stage for sample `i`.
    #[allow(clippy::too_many_arguments)]
    #[inline(always)]
    fn finish(&mut self, sum: f32, g: f32, set: &Set, e: &End, i: usize, l: &mut [f32], r: &mut [f32]) {
        let y = self.filter(sum, g, set);
        self.out = y;
        let t = (i + 1) as f32 * e.step;
        let y = y * (e.gain[0] + (e.gain[1] - e.gain[0]) * t);
        let y = soft(y * e.harder) * e.less;
        l[i] += y * e.gl;
        r[i] += y * e.gr;
    }

    #[inline(always)]
    fn filter(&mut self, x: f32, g: f32, s: &Set) -> f32 {
        let x = x * s.push;
        let y = match s.kind {
            0..=3 => {
                let k = 4.7 * s.res;
                let [_, a, b, c, d] = self.ladder.tick(x * (1.0 + k * s.colour * 0.8), g, k);
                match s.kind {
                    0 => d,
                    1 => c,
                    2 => b,
                    _ => 2.6 * (a - b),
                }
            }
            4..=7 => {
                let k = 4.9 * s.res;
                let [u, a, b, c, d] = self.cascade.tick(x * (1.0 + k * s.colour * 0.8), g, k);
                match s.kind {
                    4 => d,
                    5 => b,
                    6 => 2.6 * (a - b),
                    _ => u - 4.0 * a + 6.0 * b - 4.0 * c + d,
                }
            }
            8 => self.diode.tick(x, g, 1.12 * s.res, 0.0) * (1.0 + (4.0 + 8.0 * s.colour) * s.res),
            9 => self.diode.tick(x, g, 1.16 * s.res, s.block) * (1.0 + (3.0 + 6.0 * s.colour) * s.res),
            10 => self.scream[0].tick(x, g, 2.15 * s.res, false) * (1.0 + 0.5 * s.colour),
            11 => self.scream[0].tick(x, g, 2.15 * s.res, true) * (1.0 + 0.5 * s.colour),
            12 => {
                // The high-pass sits below the low-pass by up to four octaves.
                let y = self.scream[1].tick(x, g * two(-4.0 + 3.6 * s.colour), 1.7 * s.res, true);
                self.scream[0].tick(y, g, 2.1 * s.res, false)
            }
            _ => {
                let k = 2.0 * (1.0 - s.res) * (1.0 - 0.45 * s.res) + 0.004;
                let [low, band, high] = self.ring.tick(x, g, k);
                match s.kind {
                    13 => low,
                    14 => band * (0.6 + 0.4 * k),
                    15 => high,
                    16 => low + high,
                    // From low over notch to high.
                    _ => {
                        let t = 2.0 * s.colour;
                        low * (2.0 - t).min(1.0) + high * t.min(1.0)
                    }
                }
            }
        };
        y * s.pull
    }
}

impl Voice for One {
    type Data = Trims;

    fn data(_: f32) -> Trims {
        Trims([0, 1, 2].map(|k| std::array::from_fn(|j| factory(k)[j])))
    }

    fn new(_: f32, k: usize) -> Self {
        let mut rng = Rng::new(900 + 37 * k as u32);
        rng.bits();
        let board = |_| Board {
            osc: Default::default(),
            off: std::array::from_fn(|_| 0.8 * rng.bell()),
            walk: Default::default(),
            high: Default::default(),
            lift: Pole::default(),
            block: Default::default(),
            ladder: Transistors::default(),
            cascade: Cascade::default(),
            diode: Diode::default(),
            ring: Ring2::default(),
            scream: Default::default(),
            pink: [0.0; 3],
            out: 0.0,
            g: 0.0,
            noise: 0.0,
            w: [0.5; 3],
        };
        Self { boards: std::array::from_fn(board), mix: [0.0; 6], index: k, osc3: 0.0 }
    }

    fn read(d: &mut Trims, shared: &Shared) -> bool {
        d.0.iter_mut().zip(TRIM).all(|(t, name)| shared.copy(name, t))
    }

    fn begin(&mut self, b: &Basics, _: &Trims, fresh: bool, rng: &mut Rng) {
        if !fresh {
            return;
        }
        let boards = if b.x[P::MODE as usize] > 0.5 { 1 } else { (b.x[P::COUNT as usize] as usize).clamp(1, TRIMS) };
        self.index = b.count.wrapping_sub(1) as usize % boards;
        let clock = b.x[P::MODEL as usize] == 2.0;
        for q in &mut self.boards {
            for o in &mut q.osc {
                o.start(if clock { 0.0 } else { rng.unit() });
            }
            (q.high, q.lift, q.block, q.out, q.g) = (Default::default(), Pole::default(), Default::default(), 0.0, 0.0);
            (q.ladder, q.cascade, q.diode, q.ring, q.scream) = Default::default();
        }
        self.mix = [0.0; 6];
    }

    fn play(&mut self, b: &mut Basics, m: &Moment<Trims>, rng: &mut Rng, l: &mut [f32], r: &mut [f32]) {
        let x = &b.x;
        let p = |p: P| x[p as usize];
        let o = |k: usize, o: O| x[OSC + k * O::N + o as usize];
        let (fast, len) = (m.fast, m.len);
        let step = 1.0 / len as f32;
        let model = p(P::MODEL) as usize;
        let age = p(P::AGE) * [1.0, 0.7, 0.25, 2.0][model];
        let trim = |k: usize| m.data.0[k][self.index % TRIMS];
        let copies = (p(P::COPIES) as usize).clamp(1, STACK);

        // Pitch of the three oscillators in turns for each sample, before the boards differ.
        let hz: [f32; 3] = std::array::from_fn(|k| {
            let tune = 12.0 * o(k, O::OCTAVE) + o(k, O::SEMI) + 0.01 * o(k, O::FINE);
            (if o(k, O::KEYS) > 0.5 { b.hz } else { 130.81 }) * two(tune / 12.0)
        });
        let shapes: [osc::Shape; 3] = std::array::from_fn(|k| shape(o(k, O::WAVE) as usize));
        let sync = [false, o(1, O::SYNC) > 0.5, o(2, O::SYNC) > 0.5];
        let level = |k: usize| o(k, O::LEVEL).powi(2);
        let goal = [level(0), level(1), level(2), p(P::RING).powi(2) * 1.6, p(P::NOISE).powi(2) * 0.9, p(P::BACK).powi(2) * 1.6];
        let was = std::mem::replace(&mut self.mix, goal);
        let (bend1, bend2) = (3.0 * p(P::BEND1).powi(2), 3.0 * p(P::BEND2).powi(2));
        let by_osc = 3.0 * p(P::BY_OSC).powi(2);
        let used3 = goal[2] > 0.0 || was[2] > 0.0 || bend2 > 0.0 || by_osc > 0.0;
        let used2 = goal[1] > 0.0 || was[1] > 0.0 || bend1 > 0.0 || goal[3] > 0.0;

        let drive = p(P::DRIVE);
        let push = 0.42 * two(3.6 * drive);
        let set = Set {
            kind: p(P::KIND) as usize,
            res: p(P::RES).powf(0.8),
            push,
            pull: 1.7 / push.powf(0.62) * 0.62,
            colour: p(P::COLOUR),
            block: corner(150.0, fast),
        };
        let octaves = p(P::BY_KEY) * (b.pitch - 60.0) / 12.0 + 8.0 * p(P::BY_ENV) * b.from[ENV1 + 1];
        let base = p(P::HZ) * two(octaves);
        let (high_kind, high) = (p(P::HIGH_KIND) as usize, corner(p(P::HIGH), fast));
        let lift = corner(110.0, fast);
        let tilt = corner([22.0, 5.0, 12.0, 30.0][model], fast);
        let noise_kind = p(P::NOISE_KIND) as usize;
        let bow = [0.16, 0.0, 0.04, 0.22][model];
        let harder = 1.0 + 3.0 * p(P::PUSH);
        let less = harder.powf(-0.75);
        let even = 1.0 / copies as f32;
        let softer = even.powf(0.5);
        let walk = corner(0.7, 1.0 / m.dt);
        let (ring, back) = (goal[3] + was[3] > 0.0, goal[5] + was[5] > 0.0);
        let mut last3 = 0.0;
        let (mut sums, mut corners) = ([[0f32; over_len]; STACK], [[0f32; over_len]; STACK]);
        let mut ends = [End::default(); STACK];

        for (c, q) in self.boards[..copies].iter_mut().enumerate() {
            let u = if copies == 1 { 0.0 } else { 2.0 * c as f32 / (copies - 1) as f32 - 1.0 };
            let off = |k: usize| q.off[k] * age;
            // Pitch: trimmer, the board itself, the spread of the copies, and a slow walk.
            let common = 0.25 * trim(0) * p(P::AGE) + 0.5 * u * p(P::DETUNE).powi(2);
            let d: [f32; 3] = std::array::from_fn(|k| {
                let walk = q.walk[k].low(rng.both(), walk) * p(P::WANDER) * age * 9.0;
                let own = 0.16 * p(P::OFF_TUNE) * age * q.off[(k + c) % 4];
                let f = hz[k] * two((common + own + walk) / 12.0);
                match model {
                    // The clock counts whole ticks; loose parts lose time when they jump back.
                    2 => {
                        let ticks = (2_000_000.0 / f).round().max(1.0);
                        2_000_000.0 / ticks / fast
                    }
                    3 => f / (1.0 + f * 1.1e-6) / fast,
                    _ => f / fast,
                }
            });
            let w: [f32; 3] = std::array::from_fn(|k| {
                (o(k, O::WIDTH) + 0.05 * off(3) * p(P::OFF_WIDTH) * if k == 1 { -1.0 } else { 1.0 }).clamp(0.03, 0.97)
            });
            let g1 = {
                let f = base * two((0.5 * trim(1) * p(P::AGE) + 0.45 * off(1) * p(P::OFF_HZ)) + 0.12 * u * p(P::DETUNE));
                (std::f32::consts::PI * f.clamp(8.0, fast * 0.42) / fast).tan()
            };
            let g0 = if q.g > 0.0 { q.g } else { g1 };
            q.g = g1;
            // The loudness of each board follows its own capacitor a little.
            let gain = [b.gain, b.goal].map(|g| g * (1.0 + 0.12 * off(2) * p(P::OFF_TIME)) * softer);
            let side = (u * p(P::WIDTH) * if c % 2 == 0 { 1.0 } else { -1.0 } + if copies == 1 { trim(2) * p(P::SPREAD) } else { 0.0 })
                .clamp(-1.0, 1.0);
            let (gl, gr) = pan(side);
            let end = End { gain, step, harder, less, gl, gr };
            let w0 = std::mem::replace(&mut q.w, w);
            for i in 0..len {
                let t = (i + 1) as f32 * step;
                let at = |k: usize| was[k] + (goal[k] - was[k]) * t;
                let wide = |k: usize| w0[k] + (w[k] - w0[k]) * t;
                let d1 = if bend1 > 0.0 { d[0] * two(bend1 * q.osc[1].raw) } else { d[0] };
                let (y1, turn) = q.osc[0].tick(&shapes[0], d1, wide(0), None);
                let y3 = if used3 { q.osc[2].tick(&shapes[2], d[2], wide(2), turn.filter(|_| sync[2])).0 } else { 0.0 };
                let y2 = if used2 {
                    let d2 = if bend2 > 0.0 { d[1] * two(bend2 * q.osc[2].raw) } else { d[1] };
                    q.osc[1].tick(&shapes[1], d2, wide(1), turn.filter(|_| sync[1])).0
                } else {
                    0.0
                };
                // Transistors bend the slopes and lose the lowest part.
                let mut bent = |k: usize, y: f32| q.block[k].high(y - bow * y * y, tilt);
                let (y1, y2, y3) = (bent(0, y1), if used2 { bent(1, y2) } else { 0.0 }, if used3 { bent(2, y3) } else { 0.0 });
                last3 = y3;
                let mut sum = y1 * at(0) + y2 * at(1) + y3 * at(2);
                if ring {
                    sum += y1 * y2 * at(3);
                }
                if back {
                    sum += soft(q.out * 1.5) * at(5);
                }
                if goal[4] > 0.0 {
                    let white = rng.both();
                    let n = match noise_kind {
                        0 => white,
                        1 => {
                            q.pink[0] += (white - q.pink[0]) * 0.002;
                            q.pink[1] += (white - q.pink[1]) * 0.022;
                            q.pink[2] += (white - q.pink[2]) * 0.19;
                            8.0 * q.pink[0] + 2.8 * q.pink[1] + 1.1 * q.pink[2]
                        }
                        _ => {
                            q.noise += d[0] * 6.0;
                            if q.noise >= 1.0 {
                                q.noise -= q.noise.floor();
                                q.pink[0] = white;
                            }
                            q.pink[0]
                        }
                    };
                    sum += n * at(4);
                }
                match high_kind {
                    1 => sum = q.high[0].high(sum, high),
                    2 => {
                        let y = q.high[0].high(sum, high);
                        sum = q.high[1].high(y, high)
                    }
                    3 => sum += 1.1 * q.lift.low(sum, lift),
                    _ => {}
                }
                let mut g = g0 + (g1 - g0) * t;
                if by_osc > 0.0 {
                    g = (g * two(by_osc * y3)).min(3.0);
                }
                if back {
                    q.finish(sum, g, &set, &end, i, l, r);
                } else {
                    (sums[c][i], corners[c][i]) = (sum, g);
                }
            }
            ends[c] = end;
        }
        // Without a way back the oscillators are done now. A filter is a long chain in which every
        // step waits for the one before; two boards side by side take hardly longer than one.
        if !back {
            for (c, two) in self.boards[..copies].chunks_mut(2).enumerate() {
                let c = 2 * c;
                if let [q, z] = two {
                    for i in 0..len {
                        q.finish(sums[c][i], corners[c][i], &set, &ends[c], i, l, r);
                        z.finish(sums[c + 1][i], corners[c + 1][i], &set, &ends[c + 1], i, l, r);
                    }
                } else {
                    for i in 0..len {
                        two[0].finish(sums[c][i], corners[c][i], &set, &ends[c], i, l, r);
                    }
                }
            }
        }
        for q in &mut self.boards[..copies] {
            q.ladder.settle();
            q.cascade.settle();
            q.diode.settle();
            q.ring.settle();
            q.scream.iter_mut().for_each(Scream::settle);
        }
        self.osc3 = last3;
        b.from[OSC3] = last3;
        b.loud += (self.boards[0].out.abs().min(1.5) - b.loud) * 0.1;
    }

    fn show(&self, b: &Basics, _: &Trims, ctx: &Ctx, any: bool) {
        let octaves = b.x[P::BY_KEY as usize] * (b.pitch - 60.0) / 12.0 + 8.0 * b.x[P::BY_ENV as usize] * b.from[ENV1 + 1];
        ctx.probe(show::OWN, if any { b.x[P::HZ as usize] * two(octaves) } else { 0.0 });
        ctx.probe(show::OWN + 1, if any { self.index as f32 } else { -1.0 });
    }
}

/// How loud each frequency comes through a filter, in dB, for the window.
pub fn response(kind: usize, hz: f32, res: f32, colour: f32, list: &[f32]) -> Vec<f32> {
    let fast = 96_000.0;
    let set = Set { kind, res: res.powf(0.8), push: 1.0, pull: 1.0, colour, block: corner(150.0, fast) };
    let mut q = One::new(fast, 0).boards[0];
    let g = (std::f32::consts::PI * hz.clamp(8.0, 40_000.0) / fast).tan();
    let y: Vec<f32> = (0..2048).map(|k| q.filter(if k == 0 { 0.001 } else { 0.0 }, g, &set) * 1000.0).collect();
    list.iter()
        .map(|f| {
            // One turn of a pointer for each sample: the sum is the answer at this frequency.
            let a = std::f32::consts::TAU * f / fast;
            let (c, s) = (a.cos(), a.sin());
            let (mut re, mut im, mut u, mut v) = (0f32, 0f32, 1f32, 0f32);
            for x in &y {
                re += x * u;
                im += x * v;
                (u, v) = (u * c - v * s, u * s + v * c);
            }
            wright_dsp::to_db((re * re + im * im).sqrt().max(1e-6))
        })
        .collect()
}
