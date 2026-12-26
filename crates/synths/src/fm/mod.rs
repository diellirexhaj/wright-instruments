//! Opwright: eight operators that bend each other in any way one likes, with the rules and numbers
//! of the famous machine of 1983, so that its sounds can be read and understood.

pub mod bank;
mod face;
pub mod morph;
pub mod op;
mod sounds;

use crate::kit::arp::arp_defs;
use crate::kit::chain::chain_defs;
use crate::kit::env::env_defs;
use crate::kit::filter::{self, Filter};
use crate::kit::hands::MODES;
use crate::kit::lfo::lfo_defs;
use crate::kit::matrix::connections;
use crate::kit::over::MOST;
use crate::kit::synth::{Basics, Layout, Moment, Synth, Voice, show, sources, src};
use crate::kit::{frac, join, rows, start, total};
use op::{Env, Hiss, NOISE, PitchEnv, Scaling, Tables, Way, sine};
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Def, Shared, Spec, params};
use wright_dsp::{Rng, pan};

pub const OPS: usize = 8;
const COPIES: usize = 4;

params! { P {
    "Quick" {
        BRIGHT = Def::both("bright", "Brightness", 0.0),
        FASTER = Def::both("faster", "Attack", 0.0),
        LONGER = Def::both("longer", "Decay", 0.0),
        FADING = Def::both("fading", "Release", 0.0),
        SPREAD = Def::pct("spread", "Detune all", 0.0),
        FEEL = Def::pct("feel", "Touch", 0.5)
    }
    "Pitch and beating" {
        PITCH_R1 = Def::whole("pr1", "Rate 1", 0.0, 99.0, 99.0),
        PITCH_R2 = Def::whole("pr2", "Rate 2", 0.0, 99.0, 99.0),
        PITCH_R3 = Def::whole("pr3", "Rate 3", 0.0, 99.0, 99.0),
        PITCH_R4 = Def::whole("pr4", "Rate 4", 0.0, 99.0, 99.0),
        PITCH_L1 = Def::whole("pl1", "Level 1", 0.0, 99.0, 50.0),
        PITCH_L2 = Def::whole("pl2", "Level 2", 0.0, 99.0, 50.0),
        PITCH_L3 = Def::whole("pl3", "Level 3", 0.0, 99.0, 50.0),
        PITCH_L4 = Def::whole("pl4", "Level 4", 0.0, 99.0, 50.0),
        VIBRATO = Def::pct("vibrato", "Vibrato", 0.0),
        TREMOLO = Def::pct("tremolo", "Tremolo", 0.0)
    }
    "Filter" {
        FILTER = Def::switch("filter", "Filter", false),
        KIND = Def::pick("kind", "Kind", filter::KINDS, 9),
        HZ = Def::hz("hz", "Corner", 16.0, 20_000.0, 3000.0),
        RES = Def::pct("res", "Resonance", 0.1),
        DRIVE = Def::pct("push_in", "Drive", 0.0),
        MORE = Def::pct("more", "Third knob", 0.5),
        BY_ENV = Def::both("by_env", "Envelope", 0.0),
        BY_KEY = Def::pct("by_key", "Key", 0.3)
    }
    "Voices" {
        MODE = Def::pick("mode", "Playing", MODES, 0),
        COUNT = Def::whole("count", "Voices", 1.0, 24.0, 16.0),
        COPY = Def::whole("copy", "Copies", 1.0, 4.0, 1.0),
        DETUNE = Def::pct("detune", "Detune", 0.3),
        WIDTH = Def::pct("apart", "Width", 0.7),
        GLIDE = Def::secs("glide", "Glide", 0.0, 4.0, 0.0),
        GLIDE_ALL = Def::switch("glide_all", "Always glide", true),
        RESTART = Def::switch("restart", "Waves restart", true),
        GRIT = Def::pct("grit", "Old converter", 0.0),
        FINE = Def::pick("fine", "Worked out", &["Twice", "Four times", "Once"], 0),
        TUNE = Def::semi("tune", "Tune", -24.0, 24.0, 0.0),
        LEVEL = Def::db("level", "Level", -30.0, 24.0, 0.0)
    }
    "Morph" {
        MORPH = Def::switch("morph", "Morph", false),
        MX = Def::pct("morph_x", "Across", 0.0),
        MY = Def::pct("morph_y", "Down", 0.0)
    }
} }

rows! { $ O op_defs {
    ON = switch("_on", "On", false),
    WAVE = pick("_wave", "Wave", crate::fm::op::WAVES, 0),
    FIXED = switch("_fixed", "Fixed", false),
    COARSE = whole("_coarse", "Ratio", 0.0, 31.0, 1.0),
    FINE = num("_fine", "Fine", 0.0, 99.0, 0.0, wright_core::Unit::None),
    DETUNE = cents("_detune", "Detune", -50.0, 50.0, 0.0),
    LEVEL = num("_level", "Level", 0.0, 99.0, 80.0, wright_core::Unit::None),
    OUT = pct("_out", "Output", 0.0),
    PAN = both("_pan", "Pan", 0.0),
    TOUCH = num("_touch", "Touch", 0.0, 7.0, 2.0, wright_core::Unit::None),
    TREMOLO = pct("_trem", "Tremolo", 0.0),
    R1 = whole("_r1", "Rate 1", 0.0, 99.0, 95.0),
    R2 = whole("_r2", "Rate 2", 0.0, 99.0, 50.0),
    R3 = whole("_r3", "Rate 3", 0.0, 99.0, 35.0),
    R4 = whole("_r4", "Rate 4", 0.0, 99.0, 60.0),
    L1 = whole("_l1", "Level 1", 0.0, 99.0, 99.0),
    L2 = whole("_l2", "Level 2", 0.0, 99.0, 95.0),
    L3 = whole("_l3", "Level 3", 0.0, 99.0, 90.0),
    L4 = whole("_l4", "Level 4", 0.0, 99.0, 0.0),
    QUICK = whole("_quick", "Quicker up", 0.0, 7.0, 0.0),
    BREAK = whole("_break", "Middle key", 21.0, 120.0, 60.0),
    LEFT = whole("_left", "Left", 0.0, 99.0, 0.0),
    RIGHT = whole("_right", "Right", 0.0, 99.0, 0.0),
    LEFT_CURVE = pick("_left_curve", "Left side", crate::fm::op::CURVES, 0),
    RIGHT_CURVE = pick("_right_curve", "Right side", crate::fm::op::CURVES, 0),
} }
crate::kit::sound::places!(O);

const OP_1: [Def; O::N] = {
    let mut d = op_defs!("o1", "Operator 1");
    d[O::ON as usize] = Def::switch("o1_on", "On", true).on_page("Operator 1");
    d[O::OUT as usize] = Def::pct("o1_out", "Output", 1.0).on_page("Operator 1");
    d
};

/// How much an operator bends another one.
macro_rules! bends {
    ($($a:literal)*) => { [ $( [
        bends!(@ $a "1"), bends!(@ $a "2"), bends!(@ $a "3"), bends!(@ $a "4"), bends!(@ $a "5"), bends!(@ $a "6"), bends!(@ $a "7"), bends!(@ $a "8")
    ] ),* ] };
    (@ $a:literal $b:literal) => { Def::pct(concat!("m", $a, $b), concat!($a, " bends ", $b), 0.0).on_page("Operators") };
}
const BENDS: [[Def; OPS]; OPS] = bends!("1" "2" "3" "4" "5" "6" "7" "8");

pub const SOURCES: &[&str] = sources!["Envelope 1", "Envelope 2", "Envelope 3", "LFO 1", "LFO 2", "LFO 3"];
pub const ENV1: usize = src::OWN;
pub const LFO1: usize = src::OWN + 3;
pub const SLOTS: usize = 20;
pub const PLACES: usize = 4;
const LINKS: [[Def; 5]; SLOTS] = connections!(SOURCES; 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 19 20);

const GROUPS: &[&[Def]] = &[
    DEFS,
    &OP_1,
    &op_defs!("o2", "Operator 2"),
    &op_defs!("o3", "Operator 3"),
    &op_defs!("o4", "Operator 4"),
    &op_defs!("o5", "Operator 5"),
    &op_defs!("o6", "Operator 6"),
    &op_defs!("o7", "Operator 7"),
    &op_defs!("o8", "Operator 8"),
    BENDS.as_flattened(),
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
const OP: usize = start(GROUPS, 1);
/// First of the 64 connections between operators.
pub const M: usize = start(GROUPS, 9);
pub const ENV: usize = start(GROUPS, 10);
pub const LFO: usize = start(GROUPS, 13);
pub const ARP: usize = start(GROUPS, 16);
pub const CHAIN: usize = start(GROUPS, 17);
pub const MATRIX: usize = start(GROUPS, 21);
pub const WAVE_TABLES: [&str; 3] = ["lfo 1", "lfo 2", "lfo 3"];

pub const fn op_at(k: usize) -> usize {
    OP + k * O::N
}
pub const fn lfo_at(k: usize) -> usize {
    LFO + k * crate::kit::lfo::L::N
}
pub const fn env_at(k: usize) -> usize {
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
    touch: P::FEEL as usize,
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
    most: 24,
    over: |x, rate| match x[P::FINE as usize] as usize {
        2 => 1,
        1 if rate < 64_000.0 => 4,
        _ => {
            if rate < 120_000.0 {
                2
            } else {
                1
            }
        }
    },
    order: |_| [0.0; 12],
    gain: 0.10,
};

pub const SPEC: Spec = Spec {
    name: "Opwright",
    id: "opwright",
    tagline: "FM with eight operators, any connection, and the old banks with 32 sounds",
    size: (1240.0, 720.0),
    theme: Theme::new(0x191512, 0x231e1a, 0xe9f3ee, 0x2fd0b5)
        .second(0xff5f8f)
        .glass(0x9fc9a8)
        .dim(0x9c958c)
        .line(0x3b342e)
        .knob(Knob::Dot, 0x3a332d)
        .surface(Surface::Flat)
        .faces(Face::Sans, Face::Round)
        .round(5.0),
    defs: ALL,
    presets: sounds::all,
    engine: |rate, _| Box::new(Synth::<One>::new(&LAYOUT, rate)),
    face: face::draw,
    ..Spec::BASE
};

pub struct Data {
    tables: Arc<Tables>,
    corners: morph::Corners,
}

#[derive(Clone, Copy, Default)]
struct Copy1 {
    phase: [f32; OPS],
    /// The last two values of each operator, for feedback.
    back: [[f32; 2]; OPS],
    hiss: [Hiss; OPS],
}

struct One {
    env: [Env; OPS],
    pitch: PitchEnv,
    copies: [Copy1; COPIES],
    ready: Ready,
    now: Now,
    filter: Filter,
    fresh: bool,
    /// Which operators one hears.
    heard: u8,
    /// Its operators are worked out together with those of the other voices.
    waits: bool,
    hissed: Box<[Hissed; COPIES]>,
}

/// The operators with everything that joins them.
const KNOBS: usize = M + OPS * OPS - OP;

/// What follows from the knobs alone. Most of them stand still most of the time, so it is only
/// worked out again for the operators whose knobs have moved.
struct Ready {
    knobs: [f32; KNOBS],
    whole: [f32; 11],
    ways: [Way; OPS],
    turns: [Turns; OPS],
    /// Loudness on both sides, for each copy.
    sides: [[[f32; 2]; OPS]; COPIES],
    kinds: [u8; OPS],
    copies: usize,
    detune: [f32; COPIES],
    links: [[f32; OPS]; OPS],
    on: u8,
}

/// Whether two lists are the same, without a branch for each number.
fn same(a: &[f32], b: &[f32]) -> bool {
    a.iter().zip(b).fold(0, |s, (a, b)| s | (a.to_bits() ^ b.to_bits())) == 0
}

impl Ready {
    fn new() -> Self {
        Self {
            knobs: [f32::NAN; KNOBS],
            whole: [f32::NAN; 11],
            ways: Default::default(),
            turns: Default::default(),
            sides: [[[0.0; 2]; OPS]; COPIES],
            kinds: [0; OPS],
            copies: 1,
            detune: [1.0; COPIES],
            links: [[0.0; OPS]; OPS],
            on: 0,
        }
    }

    fn update(&mut self, x: &[f32], key: f32, vel: f32) {
        let p = |p: P| x[p as usize];
        let whole = [
            key,
            vel,
            p(P::BRIGHT),
            p(P::FASTER),
            p(P::LONGER),
            p(P::FADING),
            p(P::FEEL),
            p(P::SPREAD),
            p(P::COPY),
            p(P::DETUNE),
            p(P::WIDTH),
        ];
        let all = !same(&whole, &self.whole);
        let knobs = &x[OP..OP + KNOBS];
        if !all && same(knobs, &self.knobs) {
            return;
        }
        self.whole = whole;
        self.copies = (p(P::COPY) as usize).clamp(1, COPIES);
        let copies = self.copies;
        let softer = (copies as f32).powf(-0.5);
        let place = |c: usize| if copies == 1 { 0.0 } else { 2.0 * c as f32 / (copies - 1) as f32 - 1.0 };
        for (c, d) in self.detune.iter_mut().enumerate().filter(|_| all) {
            *d = (place(c) * p(P::DETUNE).powi(2) * 40.0 / 1200.0).exp2();
        }
        self.on = 0;
        for k in 0..OPS {
            let o = |o: O| x[op_at(k) + o as usize];
            self.on |= ((o(O::ON) >= 0.5) as u8) << k;
            let own = k * O::N..(k + 1) * O::N;
            if !all && same(&knobs[own.clone()], &self.knobs[own]) {
                continue;
            }
            self.ways[k] = env_set(x, k, key, vel).way();
            self.turns[k] = Turns::read(x, k);
            self.kinds[k] = (o(O::WAVE) as usize).min(op::WAVES.len() - 1) as u8;
            for (c, sides) in self.sides[..copies].iter_mut().enumerate() {
                let (gl, gr) = pan((place(c) * p(P::WIDTH) + o(O::PAN)).clamp(-1.0, 1.0));
                sides[k] = [gl * o(O::OUT) * softer, gr * o(O::OUT) * softer];
            }
        }
        for (j, links) in self.links.iter_mut().enumerate() {
            for (k, link) in links.iter_mut().enumerate() {
                *link = if self.on >> j & self.on >> k & 1 == 1 { x[M + j * OPS + k].powi(2) } else { 0.0 };
            }
        }
        self.knobs.copy_from_slice(knobs);
    }
}

/// Everything about the operators of a voice in this slice.
#[derive(Clone, Copy)]
struct Now {
    d: [f32; OPS],
    was: [f32; OPS],
    goal: [f32; OPS],
    links_was: [[f32; OPS]; OPS],
    links: [[f32; OPS]; OPS],
    /// Which others bend each one, as bits.
    needs: [u8; OPS],
    order: Option<[usize; OPS]>,
    /// Operators that are on and not silent.
    live: u8,
}

/// Turns the settings of an operator into its envelope. `move` is the shift of its level.
fn env_set(x: &[f32], k: usize, key: f32, vel: f32) -> op::Set {
    let o = |o: O| x[op_at(k) + o as usize];
    let p = |p: P| x[p as usize];
    let s = Scaling {
        at: o(O::BREAK),
        left: o(O::LEFT),
        right: o(O::RIGHT),
        left_curve: o(O::LEFT_CURVE) as usize,
        right_curve: o(O::RIGHT_CURVE) as usize,
    };
    let brighter = if o(O::OUT) > 0.0 { 0.0 } else { 28.0 * p(P::BRIGHT) };
    let level = (op::level(o(O::LEVEL) + brighter) + op::scaling(&s, key)).clamp(0.0, 127.0);
    // Down here an operator is really off.
    let out = if o(O::LEVEL) + brighter <= 0.0 { 0.0 } else { (level * 32.0 + op::touch(vel, o(O::TOUCH) * 2.0 * p(P::FEEL))).max(0.0) };
    let at = |j: usize| x[op_at(k) + O::R1 as usize + j];
    let (a, d, r) = (30.0 * p(P::FASTER), 40.0 * p(P::LONGER), 40.0 * p(P::FADING));
    let quick = (((key / 3.0).floor() - 7.0).clamp(0.0, 31.0) * o(O::QUICK) / 8.0).floor();
    op::Set {
        rates: [at(0) + a, at(1) - d, at(2) - d, at(3) - r],
        levels: std::array::from_fn(|j| x[op_at(k) + O::L1 as usize + j]),
        quick,
        out,
    }
}

/// How quickly an operator turns.
#[derive(Clone, Copy, Debug, Default)]
struct Turns {
    /// Its own frequency if it does not follow the keys, 0 if it does.
    fixed: f32,
    coarse: f32,
    fine: f32,
    detune: f32,
}

impl Turns {
    fn read(x: &[f32], k: usize) -> Self {
        let o = |o: O| x[op_at(k) + o as usize];
        let fine = o(O::FINE);
        // The operators drift apart evenly when all of them are detuned.
        let far = 14.0 * x[P::SPREAD as usize] * [0.0, 1.0, -0.7, 0.45, -1.0, 0.75, -0.4, 0.2][k];
        Self {
            fixed: if o(O::FIXED) > 0.5 { 10f32.powf((o(O::COARSE) as i32 & 3) as f32 + fine / 100.0) } else { 0.0 },
            coarse: if o(O::COARSE) < 0.5 { 0.5 } else { o(O::COARSE) },
            fine: 1.0 + fine / 100.0,
            detune: ((o(O::DETUNE) + far) / 1200.0).exp2(),
        }
    }

    /// Turns in a second for a note of `hz`.
    fn at(&self, hz: f32) -> f32 {
        if self.fixed > 0.0 { self.fixed * self.detune } else { hz * self.coarse * self.fine * self.detune }
    }
}

/// Which operators bend each one: bit j of number k says that j bends k.
fn needs(m: &[[f32; OPS]; OPS], was: &[[f32; OPS]; OPS], on: u8) -> [u8; OPS] {
    let mut needs = [0u8; OPS];
    for (j, (a, b)) in m.iter().zip(was).enumerate() {
        for k in 0..OPS {
            if j != k && (a[k] > 0.0 || b[k] > 0.0) && on >> j & 1 == 1 {
                needs[k] |= 1 << j;
            }
        }
    }
    needs
}

/// The order in which the operators can be worked out one after the other, or nothing when
/// they run in a circle.
fn order(needs: &[u8; OPS]) -> Option<[usize; OPS]> {
    let mut out = [0; OPS];
    let mut done = 0u8;
    for place in &mut out {
        let next = (0..OPS).rev().find(|k| done >> k & 1 == 0 && needs[*k] & !done == 0)?;
        *place = next;
        done |= 1 << next;
    }
    Some(out)
}

/// The place of a sample in its slice.
const COUNT: [f32; MOST] = {
    let mut c = [0.0; MOST];
    let mut i = 0;
    while i < MOST {
        c[i] = i as f32;
        i += 1;
    }
    c
};

/// One copy of a voice, and which sum its sound goes into.
struct Part<'a> {
    now: &'a Now,
    ready: &'a Ready,
    c: usize,
    q: &'a mut Copy1,
    to: usize,
}

/// Operators that hear themselves, side by side. Each sample has to wait for the one before, so
/// eight of them take hardly longer than one.
#[inline(always)]
fn fed_back<const W: usize>(
    len: usize,
    places: &[[f32; W]; MOST],
    gains: &[[f32; W]; MOST],
    fed: &[f32; W],
    back: &mut [[f32; W]; 2],
    out: &mut [[f32; W]; MOST],
    wave: impl Fn(usize, f32) -> f32,
) {
    let [mut a, mut b] = *back;
    for i in 0..len {
        let (t, g) = (&places[i], &gains[i]);
        let mut v = [0f32; W];
        for j in 0..W {
            v[j] = wave(j, t[j] + fed[j] * (a[j] + b[j])) * g[j];
        }
        (a, b) = (b, v);
        out[i] = v;
    }
    *back = [a, b];
}

/// Works out the operators of up to `W` copies. They go through their operators in step, so that
/// those with feedback come at the same time.
#[inline(never)]
fn together<const W: usize>(
    parts: &mut [Option<Part>; W],
    tables: &Tables,
    mut rng: Option<&mut Rng>,
    len: usize,
    out: &mut [[[f32; MOST]; 2]],
) {
    let step = 1.0 / len as f32;
    let mut y = [[[0f32; MOST]; OPS]; W];
    for place in 0..OPS {
        // Those that hear themselves wait until all have come this far.
        let (mut wait, mut sines) = ([usize::MAX; W], true);
        let (mut places, mut gains, mut outs) = ([[0f32; W]; MOST], [[0f32; W]; MOST], [[0f32; W]; MOST]);
        let (mut fed, mut back, mut kinds) = ([0f32; W], [[0f32; W]; 2], [0usize; W]);
        for (w, (part, y)) in parts.iter_mut().zip(&mut y).enumerate() {
            let Some(Part { now, ready, c, q, .. }) = part else { continue };
            let Some(order) = &now.order else { continue };
            let k = order[place];
            let dk = now.d[k] * ready.detune[*c];
            if now.live >> k & 1 == 0 {
                // Silent operators go on turning, so that they come back in step.
                q.phase[k] = frac(q.phase[k] + dk * len as f32);
                q.back[k] = [0.0; 2];
                continue;
            }
            let mut at = [0f32; MOST];
            let mut push = [0f32; MOST];
            let mut from = now.needs[k] & now.live;
            while from != 0 {
                let j = from.trailing_zeros() as usize;
                from &= from - 1;
                let (a, b) = (now.links_was[j][k], now.links[j][k]);
                if a == b {
                    push[..len].iter_mut().zip(&y[j]).for_each(|(z, y)| *z += y * a);
                } else {
                    let s = (b - a) * step;
                    push[..len].iter_mut().zip(&y[j]).zip(&COUNT).for_each(|((z, y), i)| *z += y * (a + s * i));
                }
            }
            let (p0, g0, gs) = (q.phase[k], now.was[k], (now.goal[k] - now.was[k]) * step);
            q.phase[k] = frac(p0 + dk * len as f32);
            let kind = ready.kinds[k] as usize;
            if kind == NOISE {
                if let Some(rng) = &mut rng {
                    for (i, (z, u)) in y[k][..len].iter_mut().zip(&push).enumerate() {
                        *z = q.hiss[k].next(dk * (1.0 + u.abs()), rng) * (g0 + gs * i as f32);
                    }
                }
                continue;
            }
            for ((t, u), i) in at[..len].iter_mut().zip(&push).zip(&COUNT) {
                *t = p0 + dk * i + u;
            }
            let own = now.links[k][k] * 0.25;
            if own > 0.0 {
                for i in 0..len {
                    (places[i][w], gains[i][w]) = (at[i], g0 + gs * COUNT[i]);
                }
                [back[0][w], back[1][w]] = q.back[k];
                (wait[w], fed[w], kinds[w]) = (k, own, kind);
                sines &= kind == 0;
                continue;
            }
            let y = &mut y[k][..len];
            if kind == 0 {
                y.iter_mut().zip(&at).for_each(|(y, t)| *y = sine(*t));
            } else {
                tables.read(kind, &at[..len], y);
            }
            y.iter_mut().zip(&COUNT).for_each(|(y, i)| *y *= g0 + gs * i);
        }
        if wait == [usize::MAX; W] {
            continue;
        }
        if sines {
            fed_back(len, &places, &gains, &fed, &mut back, &mut outs, |_, t| sine(t));
        } else {
            fed_back(len, &places, &gains, &fed, &mut back, &mut outs, |j, t| if kinds[j] == 0 { sine(t) } else { tables.at(kinds[j], t) });
        }
        for (w, part) in parts.iter_mut().enumerate() {
            if let (k @ 0..OPS, Some(part)) = (wait[w], part) {
                y[w][k][..len].iter_mut().zip(&outs).for_each(|(y, o)| *y = o[w]);
                part.q.back[k] = [back[0][w], back[1][w]];
            }
        }
    }
    for (part, y) in parts.iter().zip(&y) {
        if let Some(part) = part {
            sum(part.ready, part.c, part.now.live, y, len, &mut out[part.to]);
        }
    }
}

/// Adds the operators that one hears.
fn sum(ready: &Ready, c: usize, live: u8, y: &[[f32; MOST]; OPS], len: usize, out: &mut [[f32; MOST]; 2]) {
    for k in 0..OPS {
        let [gl, gr] = ready.sides[c][k];
        if live >> k & 1 == 1 && ready.knobs[k * O::N + O::OUT as usize] > 0.0 {
            let [l, r] = &mut *out;
            for ((l, r), y) in l[..len].iter_mut().zip(&mut r[..len]).zip(&y[k]) {
                *l += y * gl;
                *r += y * gr;
            }
        }
    }
}

/// The noise of one copy, for operators in a circle.
type Hissed = [[f32; MOST]; OPS];

/// Works out up to `W` copies whose operators stand in a circle: everything waits one sample for
/// the rest, so the only things that can go side by side are the copies.
#[inline(never)]
fn circles<const W: usize>(parts: &mut [Option<(Part, &Hissed)>; W], tables: &Tables, len: usize, out: &mut [[[f32; MOST]; 2]]) {
    let step = 1.0 / len as f32;
    let (mut any, mut sines) = (0u8, u8::MAX);
    let mut links = [[[0f32; W]; OPS]; OPS];
    let mut back = [[[0f32; W]; OPS]; 2];
    let (mut on, mut phase, mut turn, mut was, mut slope) =
        ([[0f32; W]; OPS], [[0f32; W]; OPS], [[0f32; W]; OPS], [[0f32; W]; OPS], [[0f32; W]; OPS]);
    for (w, part) in parts.iter().enumerate() {
        let Some((Part { now, ready, c, q, .. }, _)) = part else { continue };
        any |= ready.on;
        for k in 0..OPS {
            (back[0][k][w], back[1][k][w]) = (q.back[k][0], q.back[k][1]);
            if ready.on >> k & 1 == 0 {
                continue;
            }
            on[k][w] = 1.0;
            sines &= !(((ready.kinds[k] != 0) as u8) << k);
            (phase[k][w], turn[k][w]) = (q.phase[k], now.d[k] * ready.detune[*c]);
            (was[k][w], slope[k][w]) = (now.was[k], now.goal[k] - now.was[k]);
            for j in 0..OPS {
                // Operators that come later in a sample are read as they were, the others as a mean.
                let share = if j > k { 1.0 } else { 0.25 * if j == k { 1.0 } else { 2.0 } };
                links[k][j][w] = now.links[j][k] * share;
            }
        }
    }
    let mut from = [0u8; OPS];
    for (from, links) in from.iter_mut().zip(&links) {
        *from = links.iter().enumerate().fold(0, |m, (j, l)| m | ((l.iter().any(|l| *l > 0.0) as u8) << j));
    }
    let mut y = [[[0f32; W]; MOST]; OPS];
    for i in 0..len {
        let t = i as f32;
        for k in (0..OPS).rev() {
            if any >> k & 1 == 0 {
                continue;
            }
            let mut push = [0f32; W];
            let mut rest = from[k];
            while rest != 0 {
                let j = rest.trailing_zeros() as usize;
                rest &= rest - 1;
                let (link, a, b) = (&links[k][j], &back[0][j], &back[1][j]);
                if j > k {
                    for w in 0..W {
                        push[w] += link[w] * b[w];
                    }
                } else {
                    for w in 0..W {
                        push[w] += link[w] * (a[w] + b[w]);
                    }
                }
            }
            let mut v = [0f32; W];
            for w in 0..W {
                v[w] = phase[k][w] + turn[k][w] * t + push[w];
            }
            if sines >> k & 1 == 1 {
                for v in &mut v {
                    *v = sine(*v);
                }
            } else {
                for (w, v) in v.iter_mut().enumerate() {
                    let Some((part, hiss)) = &parts[w] else { continue };
                    *v = match part.ready.kinds[k] as usize {
                        0 => sine(*v),
                        NOISE => hiss[k][i],
                        kind => tables.at(kind, *v),
                    };
                }
            }
            let [a, b] = &mut back;
            let (a, b) = (&mut a[k], &mut b[k]);
            for w in 0..W {
                let x = v[w] * (was[k][w] + slope[k][w] * t * step);
                // An operator that is off keeps what it had.
                let on = on[k][w] > 0.0;
                (a[w], b[w]) = (if on { b[w] } else { a[w] }, if on { x } else { b[w] });
                y[k][i][w] = x;
            }
        }
    }
    for (w, part) in parts.iter_mut().enumerate() {
        let Some((part, _)) = part else { continue };
        let mut alone = [[0f32; MOST]; OPS];
        for k in 0..OPS {
            part.q.back[k] = [back[0][k][w], back[1][k][w]];
            part.q.phase[k] = frac(part.q.phase[k] + part.now.d[k] * part.ready.detune[part.c] * len as f32);
            if part.ready.on >> k & 1 == 1 {
                alone[k][..len].iter_mut().zip(&y[k]).for_each(|(z, y)| *z = y[w]);
            }
        }
        sum(part.ready, part.c, part.ready.on, &alone, len, &mut out[part.to]);
    }
}

impl One {
    /// Noise asks for chance, which has to come in the same order every time.
    fn hiss_first(&mut self, rng: &mut Rng, len: usize) {
        let ready = &self.ready;
        if !(0..OPS).any(|k| ready.on >> k & 1 == 1 && ready.kinds[k] as usize == NOISE) {
            return;
        }
        for (q, hissed) in self.copies[..ready.copies].iter_mut().zip(self.hissed.iter_mut()) {
            for i in 0..len {
                for k in (0..OPS).rev() {
                    if ready.on >> k & 1 == 1 && ready.kinds[k] as usize == NOISE {
                        hissed[k][i] = q.hiss[k].next(self.now.d[k], rng);
                    }
                }
            }
        }
    }

    fn filter_set(b: &Basics) -> filter::Set {
        let p = |p: P| b.x[p as usize];
        let octaves = p(P::BY_KEY) * (b.pitch - 60.0) / 12.0 + 8.0 * p(P::BY_ENV) * b.from[ENV1];
        filter::Set { kind: p(P::KIND) as usize, hz: p(P::HZ) * octaves.exp2(), res: p(P::RES), drive: p(P::DRIVE), more: p(P::MORE) }
    }
}

/// The filters of some voices and the way out. Each comes with the sum of its operators.
fn close<'a>(
    voices: impl Iterator<Item = (&'a mut Basics, &'a mut One, &'a mut [[f32; MOST]; 2])>,
    m: &Moment<Data>,
    l: &mut [f32],
    r: &mut [f32],
) {
    let mut all = [const { None }; LAYOUT.most];
    all.iter_mut().zip(voices).for_each(|(all, v)| *all = Some(v));
    let len = m.len;
    // The filter expects about half of the loudness.
    let louder = |sum: &mut [[f32; MOST]; 2], by: f32| sum.iter_mut().for_each(|y| y[..len].iter_mut().for_each(|y| *y *= by));
    let on = |b: &Basics| b.x[P::FILTER as usize] > 0.5;
    let jobs = all.iter_mut().flatten().filter(|v| on(v.0)).map(|(b, v, sum)| {
        louder(sum, 0.35);
        let [sl, sr] = &mut **sum;
        filter::Job { filter: &mut v.filter, l: &mut sl[..len], r: &mut sr[..len], set: One::filter_set(b) }
    });
    filter::run_all(jobs, m.fast);
    for (b, _, sum) in all.into_iter().flatten() {
        if on(b) {
            louder(sum, 2.857);
        }
        let [sl, sr] = &*sum;
        l.iter_mut().zip(sl).for_each(|(l, y)| *l += y);
        r.iter_mut().zip(sr).for_each(|(r, y)| *r += y);
        let most = sl[..len].iter().fold(0f32, |m, y| m.max(y.abs()));
        b.loud += ((0.5 * most).min(1.5) - b.loud) * 0.1;
    }
}

impl Voice for One {
    type Data = Data;
    const PLACE: Option<[usize; 2]> = Some([P::MX as usize, P::MY as usize]);

    fn data(_: f32) -> Data {
        Data { tables: Tables::shared(), corners: morph::Corners::new() }
    }

    fn new(rate: f32, _: usize) -> Self {
        Self {
            env: Default::default(),
            pitch: PitchEnv::default(),
            copies: Default::default(),
            ready: Ready::new(),
            now: Now {
                d: [0.0; OPS],
                was: [0.0; OPS],
                goal: [0.0; OPS],
                links_was: [[0.0; OPS]; OPS],
                links: [[0.0; OPS]; OPS],
                needs: [0; OPS],
                order: order(&[0; OPS]),
                live: 0,
            },
            filter: Filter::new(2.0 * rate),
            fresh: false,
            heard: 0,
            waits: false,
            hissed: Box::new([[[0.0; MOST]; OPS]; COPIES]),
        }
    }

    fn ready(&mut self, x: &[f32]) {
        self.filter.ready(if x[P::FILTER as usize] > 0.5 { x[P::KIND as usize] as usize } else { 0 });
    }

    fn begin(&mut self, b: &Basics, _: &Data, fresh: bool, rng: &mut Rng) {
        let fresh = fresh || self.env.iter().all(|e| e.at < 3.0);
        for (k, e) in self.env.iter_mut().enumerate() {
            e.on(&env_set(&b.x, k, b.note.key as f32, b.note.vel), fresh);
        }
        self.pitch.on(&std::array::from_fn(|j| b.x[P::PITCH_L1 as usize + j]));
        if fresh {
            let restart = b.x[P::RESTART as usize] > 0.5;
            for (c, q) in self.copies.iter_mut().enumerate() {
                *q = Copy1::default();
                // Copies must not start in step, or they would only be one loud voice.
                q.phase.iter_mut().for_each(|p| *p = if restart { 0.0 } else { rng.unit() } + 0.31 * c as f32);
            }
            self.now.goal = [0.0; OPS];
            self.filter.clear();
            self.fresh = true;
        }
    }

    fn end(&mut self) {
        self.env.iter_mut().for_each(Env::off);
        self.pitch.off();
    }

    fn alive(&self) -> Option<bool> {
        Some(self.env.iter().enumerate().any(|(k, e)| if self.heard == 0 { e.stage < 3 } else { self.heard >> k & 1 == 1 && e.sounds() }))
    }

    fn play(&mut self, b: &mut Basics, m: &Moment<Data>, rng: &mut Rng, l: &mut [f32], r: &mut [f32]) {
        let x = &b.x;
        let p = |p: P| x[p as usize];
        let o = |k: usize, o: O| x[op_at(k) + o as usize];
        let wave = b.from[LFO1];
        let bend = self.pitch.step(
            &std::array::from_fn(|j| x[P::PITCH_R1 as usize + j]),
            &std::array::from_fn(|j| x[P::PITCH_L1 as usize + j]),
            m.dt,
        );
        let hz = b.hz * (bend + wave * p(P::VIBRATO).powi(2)).exp2();
        let shake = p(P::TREMOLO) * (0.5 + 0.5 * wave) * 8.0;
        let ready = &mut self.ready;
        ready.update(x, b.note.key as f32, b.note.vel);
        let now = &mut self.now;
        let on = ready.on;
        now.was = std::mem::replace(&mut now.goal, [0.0; OPS]);
        (now.live, self.heard) = (0, 0);
        let mut noise = false;
        for k in 0..OPS {
            let at = self.env[k].step(&ready.ways[k], m.dt);
            now.d[k] = 0.0;
            if on >> k & 1 == 0 {
                now.was[k] = 0.0;
                continue;
            }
            let at = at - shake * o(k, O::TREMOLO);
            now.d[k] = ready.turns[k].at(hz) / m.fast;
            // Whatever is far above hearing only makes dirt.
            now.goal[k] = if at < 0.2 || now.d[k] > 0.46 { 0.0 } else { (at - 14.0).exp2() };
            self.heard |= ((o(k, O::OUT) > 0.0) as u8) << k;
            if now.was[k] != 0.0 || now.goal[k] != 0.0 {
                now.live |= 1 << k;
                noise |= ready.kinds[k] as usize == NOISE;
            }
        }
        now.links_was = if self.fresh { ready.links } else { now.links };
        now.links = ready.links;
        self.fresh = false;
        let bends = needs(&now.links, &now.links_was, on);
        if bends != now.needs {
            (now.needs, now.order) = (bends, order(&bends));
        }
        let circle = now.order.is_none();
        self.waits = circle || !noise;
        if circle {
            self.hiss_first(rng, m.len);
        }
        if self.waits {
            return;
        }
        // How often noise asks for chance depends here on the other operators, so such a voice is
        // worked out at once.
        let mut out = [[0f32; MOST]; 2];
        for (c, q) in self.copies[..self.ready.copies].iter_mut().enumerate() {
            let part = Part { now: &self.now, ready: &self.ready, c, q, to: 0 };
            together(&mut [Some(part)], &m.data.tables, Some(rng), m.len, std::slice::from_mut(&mut out));
        }
        close(std::iter::once((b, self, &mut out)), m, l, r);
    }

    fn finish(voices: &mut [(Basics, Self)], m: &Moment<Data>, l: &mut [f32], r: &mut [f32]) {
        let mut out = [[[0f32; MOST]; 2]; LAYOUT.most];
        let tables = &m.data.tables;
        let waiting = voices.iter_mut().filter(|v| v.1.waits).enumerate();
        let mut parts = waiting.filter(|(_, v)| v.1.now.order.is_some()).flat_map(|(to, (_, v))| {
            let (now, ready) = (&v.now, &v.ready);
            v.copies[..ready.copies].iter_mut().enumerate().map(move |(c, q)| Part { now, ready, c, q, to })
        });
        loop {
            let mut eight: [Option<Part>; 8] = std::array::from_fn(|_| parts.next());
            if eight[4].is_some() {
                together(&mut eight, tables, None, m.len, &mut out);
                continue;
            }
            let [a, b, c, d, ..] = eight;
            if a.is_some() {
                together(&mut [a, b, c, d], tables, None, m.len, &mut out);
            }
            break;
        }
        let waiting = voices.iter_mut().filter(|v| v.1.waits).enumerate();
        let mut parts = waiting.filter(|(_, v)| v.1.now.order.is_none()).flat_map(|(to, (_, v))| {
            let (now, ready) = (&v.now, &v.ready);
            let copies = v.copies[..ready.copies].iter_mut().zip(v.hissed.iter()).enumerate();
            copies.map(move |(c, (q, hissed))| (Part { now, ready, c, q, to }, hissed))
        });
        loop {
            let mut eight: [Option<(Part, &Hissed)>; 8] = std::array::from_fn(|_| parts.next());
            if eight[4].is_some() {
                circles(&mut eight, tables, m.len, &mut out);
                continue;
            }
            let [a, b, c, d, ..] = eight;
            if a.is_some() {
                circles(&mut [a, b, c, d], tables, m.len, &mut out);
            }
            break;
        }
        let waiting = voices.iter_mut().filter_map(|(b, v)| std::mem::take(&mut v.waits).then_some((b, v)));
        close(waiting.zip(&mut out).map(|((b, v), out)| (b, v, out)), m, l, r);
    }

    fn after(_: &mut Data, l: &mut [f32], r: &mut [f32], x: &[f32], _: &Ctx) {
        let grit = x[P::GRIT as usize];
        if grit > 0.0 {
            // Twelve bits and less, and three more for the size: quiet sounds get rough late.
            let steps = (12.0 - 7.0 * grit).exp2();
            for y in l.iter_mut().chain(r) {
                let size = (y.abs() * 0.25).max(0.004).log2().ceil().max(-7.0).exp2() * 4.0;
                let rough = (*y / size * steps).round() / steps * size;
                *y += (rough - *y) * (grit * 4.0).min(1.0);
            }
        }
    }

    fn read(d: &mut Data, shared: &Shared) -> bool {
        d.corners.read(shared)
    }

    fn blend(d: &Data, place: [f32; 2], x: &mut [f32]) {
        if x[P::MORPH as usize] > 0.5 {
            d.corners.blend(place, x);
        }
    }

    fn show(&self, b: &Basics, _: &Data, ctx: &Ctx, any: bool) {
        for k in 0..OPS {
            ctx.probe(show::OWN + k, if any { ((self.now.goal[k].max(1e-5).log2() + 12.0) / 13.0).clamp(0.0, 1.0) } else { 0.0 });
        }
        let octaves = b.x[P::BY_KEY as usize] * (b.pitch - 60.0) / 12.0 + 8.0 * b.x[P::BY_ENV as usize] * b.from[ENV1];
        ctx.probe(show::OWN + OPS + 1, b.x[P::MX as usize]);
        ctx.probe(show::OWN + OPS + 2, b.x[P::MY as usize]);
        ctx.probe(show::OWN + OPS, if any { b.x[P::HZ as usize] * octaves.exp2() } else { 0.0 });
    }
}
