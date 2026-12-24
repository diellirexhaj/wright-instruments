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
use op::{Env, Hiss, NOISE, PitchEnv, Scaling, Tables, sine};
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
    tables: Tables,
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
    gain: [f32; OPS],
    m: [[f32; OPS]; OPS],
    filter: Filter,
    fresh: bool,
    /// Which operators one hears.
    heard: u8,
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

/// Turns of an operator in a second.
pub fn speed(x: &[f32], k: usize, hz: f32) -> f32 {
    let o = |o: O| x[op_at(k) + o as usize];
    let fine = o(O::FINE);
    let f = if o(O::FIXED) > 0.5 {
        10f32.powf((o(O::COARSE) as i32 & 3) as f32 + fine / 100.0)
    } else {
        hz * if o(O::COARSE) < 0.5 { 0.5 } else { o(O::COARSE) } * (1.0 + fine / 100.0)
    };
    // The operators drift apart evenly when all of them are detuned.
    let far = 14.0 * x[P::SPREAD as usize] * [0.0, 1.0, -0.7, 0.45, -1.0, 0.75, -0.4, 0.2][k];
    f * ((o(O::DETUNE) + far) / 1200.0).exp2()
}

/// The order in which the operators can be worked out one after the other, or nothing when
/// they run in a circle.
fn order(m: &[[f32; OPS]; OPS], was: &[[f32; OPS]; OPS], on: u8) -> Option<[usize; OPS]> {
    // Bit j of `needs[k]` says that j bends k.
    let mut needs = [0u8; OPS];
    for (j, (a, b)) in m.iter().zip(was).enumerate() {
        for k in 0..OPS {
            if j != k && (a[k] > 0.0 || b[k] > 0.0) && on >> j & 1 == 1 {
                needs[k] |= 1 << j;
            }
        }
    }
    let mut out = [0; OPS];
    let mut done = 0u8;
    for place in &mut out {
        let next = (0..OPS).rev().find(|k| done >> k & 1 == 0 && needs[*k] & !done == 0)?;
        *place = next;
        done |= 1 << next;
    }
    Some(out)
}

impl Voice for One {
    type Data = Data;
    const PLACE: Option<[usize; 2]> = Some([P::MX as usize, P::MY as usize]);

    fn data(_: f32) -> Data {
        Data { tables: Tables::new(), corners: morph::Corners::new() }
    }

    fn new(rate: f32, _: usize) -> Self {
        Self {
            env: Default::default(),
            pitch: PitchEnv::default(),
            copies: Default::default(),
            gain: [0.0; OPS],
            m: [[0.0; OPS]; OPS],
            filter: Filter::new(2.0 * rate),
            fresh: false,
            heard: 0,
        }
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
            self.gain = [0.0; OPS];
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
        let len = m.len;
        let step = 1.0 / len as f32;
        let wave = b.from[LFO1];
        let (key, vel) = (b.note.key as f32, b.note.vel);
        let bend = self.pitch.step(
            &std::array::from_fn(|j| x[P::PITCH_R1 as usize + j]),
            &std::array::from_fn(|j| x[P::PITCH_L1 as usize + j]),
            m.dt,
        );
        let hz = b.hz * (bend + wave * p(P::VIBRATO).powi(2)).exp2();
        let shake = p(P::TREMOLO) * (0.5 + 0.5 * wave) * 8.0;
        let (mut d, mut goal, mut on) = ([0f32; OPS], [0f32; OPS], 0u8);
        self.heard = 0;
        for k in 0..OPS {
            let at = self.env[k].step(&env_set(x, k, key, vel), m.dt);
            if o(k, O::ON) < 0.5 {
                continue;
            }
            let at = at - shake * o(k, O::TREMOLO);
            goal[k] = if at < 0.2 { 0.0 } else { (at - 14.0).exp2() };
            d[k] = speed(x, k, hz) / m.fast;
            // Whatever is far above hearing only makes dirt.
            if d[k] > 0.46 {
                goal[k] = 0.0;
            }
            on |= 1 << k;
            self.heard |= ((o(k, O::OUT) > 0.0) as u8) << k;
        }
        let was = if self.fresh { [0.0; OPS] } else { self.gain };
        self.gain = goal;
        let links: [[f32; OPS]; OPS] =
            std::array::from_fn(|j| std::array::from_fn(|k| if on >> j & on >> k & 1 == 1 { x[M + j * OPS + k].powi(2) } else { 0.0 }));
        let links_was = if self.fresh { links } else { self.m };
        self.m = links;
        self.fresh = false;
        let copies = (p(P::COPY) as usize).clamp(1, COPIES);
        let softer = (copies as f32).powf(-0.5);
        let ordered = order(&links, &links_was, on);
        let (mut sl, mut sr) = ([0f32; MOST], [0f32; MOST]);
        for (c, q) in self.copies[..copies].iter_mut().enumerate() {
            let u = if copies == 1 { 0.0 } else { 2.0 * c as f32 / (copies - 1) as f32 - 1.0 };
            let detune = (u * p(P::DETUNE).powi(2) * 40.0 / 1200.0).exp2();
            let side = u * p(P::WIDTH);
            let mut y = [[0f32; MOST]; OPS];
            if let Some(ordered) = ordered {
                for k in ordered {
                    if on >> k & 1 == 0 || (was[k] == 0.0 && goal[k] == 0.0) {
                        // Silent operators go on turning, so that they come back in step.
                        q.phase[k] = frac(q.phase[k] + d[k] * detune * len as f32);
                        q.back[k] = [0.0; 2];
                        continue;
                    }
                    let mut push = [0f32; MOST];
                    for j in 0..OPS {
                        let (a, b) = (links_was[j][k], links[j][k]);
                        if j != k && (a > 0.0 || b > 0.0) {
                            let s = (b - a) * step;
                            for (i, (z, y)) in push[..len].iter_mut().zip(&y[j][..len]).enumerate() {
                                *z += y * (a + s * i as f32);
                            }
                        }
                    }
                    let dk = d[k] * detune;
                    let (p0, g0, gs) = (q.phase[k], was[k], (goal[k] - was[k]) * step);
                    let kind = (o(k, O::WAVE) as usize).min(op::WAVES.len() - 1);
                    let fed = links[k][k] * 0.25;
                    let out = &mut y[k];
                    if kind == NOISE {
                        for (i, z) in out[..len].iter_mut().enumerate() {
                            *z = q.hiss[k].next(dk * (1.0 + push[i].abs()), rng) * (g0 + gs * i as f32);
                        }
                    } else if fed > 0.0 {
                        let [mut a, mut b] = q.back[k];
                        for (i, z) in out[..len].iter_mut().enumerate() {
                            let t = p0 + dk * i as f32 + push[i] + fed * (a + b);
                            let v = if kind == 0 { sine(t) } else { m.data.tables.at(kind, t) } * (g0 + gs * i as f32);
                            (a, b) = (b, v);
                            *z = v;
                        }
                        q.back[k] = [a, b];
                    } else if kind == 0 {
                        for (i, (z, u)) in out[..len].iter_mut().zip(&push[..len]).enumerate() {
                            let i = i as f32;
                            *z = sine(p0 + dk * i + u) * (g0 + gs * i);
                        }
                    } else {
                        for (i, (z, u)) in out[..len].iter_mut().zip(&push[..len]).enumerate() {
                            *z = m.data.tables.at(kind, p0 + dk * i as f32 + u) * (g0 + gs * i as f32);
                        }
                    }
                    q.phase[k] = frac(p0 + dk * len as f32);
                }
            } else {
                // In a circle everything waits one sample for the rest.
                for i in 0..len {
                    let t = i as f32;
                    for k in (0..OPS).rev() {
                        if on >> k & 1 == 0 {
                            continue;
                        }
                        let mut push = 0.0;
                        for j in 0..OPS {
                            if links[j][k] > 0.0 {
                                push += links[j][k]
                                    * if j > k {
                                        q.back[j][1]
                                    } else {
                                        0.25 * if j == k { 1.0 } else { 2.0 } * (q.back[j][0] + q.back[j][1])
                                    };
                            }
                        }
                        let at = q.phase[k] + d[k] * detune * t + push;
                        let kind = (o(k, O::WAVE) as usize).min(op::WAVES.len() - 1);
                        let v = match kind {
                            0 => sine(at),
                            NOISE => q.hiss[k].next(d[k], rng),
                            _ => m.data.tables.at(kind, at),
                        } * (was[k] + (goal[k] - was[k]) * t * step);
                        q.back[k] = [q.back[k][1], v];
                        y[k][i] = v;
                    }
                }
                for k in 0..OPS {
                    q.phase[k] = frac(q.phase[k] + d[k] * detune * len as f32);
                }
            }
            for k in 0..OPS {
                let loud = o(k, O::OUT);
                if loud > 0.0 && on >> k & 1 == 1 {
                    let (gl, gr) = pan((side + o(k, O::PAN)).clamp(-1.0, 1.0));
                    let (gl, gr) = (gl * loud * softer, gr * loud * softer);
                    for i in 0..len {
                        sl[i] += y[k][i] * gl;
                        sr[i] += y[k][i] * gr;
                    }
                }
            }
        }
        if p(P::FILTER) > 0.5 {
            let octaves = p(P::BY_KEY) * (b.pitch - 60.0) / 12.0 + 8.0 * p(P::BY_ENV) * b.from[ENV1];
            let set = filter::Set {
                kind: p(P::KIND) as usize,
                hz: p(P::HZ) * octaves.exp2(),
                res: p(P::RES),
                drive: p(P::DRIVE),
                more: p(P::MORE),
            };
            // The filter expects about half of the loudness.
            sl[..len].iter_mut().chain(&mut sr[..len]).for_each(|y| *y *= 0.35);
            self.filter.run(&mut sl[..len], &mut sr[..len], &set, m.fast);
            sl[..len].iter_mut().chain(&mut sr[..len]).for_each(|y| *y *= 2.857);
        }
        let mut most = 0f32;
        for i in 0..len {
            l[i] += sl[i];
            r[i] += sr[i];
            most = most.max(sl[i].abs());
        }
        b.loud += ((0.5 * most).min(1.5) - b.loud) * 0.1;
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
            ctx.probe(show::OWN + k, if any { ((self.gain[k].max(1e-5).log2() + 12.0) / 13.0).clamp(0.0, 1.0) } else { 0.0 });
        }
        let octaves = b.x[P::BY_KEY as usize] * (b.pitch - 60.0) / 12.0 + 8.0 * b.x[P::BY_ENV as usize] * b.from[ENV1];
        ctx.probe(show::OWN + OPS + 1, b.x[P::MX as usize]);
        ctx.probe(show::OWN + OPS + 2, b.x[P::MY as usize]);
        ctx.probe(show::OWN + OPS, if any { b.x[P::HZ as usize] * octaves.exp2() } else { 0.0 });
    }
}
