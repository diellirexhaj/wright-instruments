//! Filterwright: two filters out of twenty-eight circuits, moved by curves, steps, levels, chance,
//! keys and the hand, all joined with cables.

pub mod cell;
mod face;
mod sounds;

use crate::curve::{self, Curve, TABLE};
use crate::over::{MOST, Over};
use crate::time::{Ear, LENGTHS, Pace, QUARTERS, Run, length, swung};
use cell::{Cell, Coef, HIGHEST, KINDS, LOWEST};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, Shared, Spec, Unit, Values, params};
use wright_dsp::analyse::Analyser;
use wright_dsp::env::{Env, Follower, Shape};
use wright_dsp::store::Later;
use wright_dsp::{Pole, Rng, corner, db, glide, mix, pan, soft, to_db};

pub const STARTS: &[&str] = &["Beat", "Notes", "Strokes", "Side strokes"];
pub const SOURCES: &[&str] =
    &["Nothing", "Curve 1", "Curve 2", "Steps", "Follower", "Random", "Envelope", "Key", "Velocity", "Hand across", "Hand up"];
pub const TARGETS: &[&str] = &[
    "Nothing",
    "A: frequency",
    "A: peak",
    "A: drive",
    "A: level",
    "A: place",
    "B: frequency",
    "B: peak",
    "B: drive",
    "B: level",
    "B: place",
    "Both frequencies",
    "Mix",
];
pub const ROUTES: &[&str] = &["A, then B", "A beside B", "A left, B right", "A middle, B sides", "A without B", "A low, B high"];
pub const CABLES: usize = 12;
pub const STEPS: usize = 32;
/// Octaves that a cable at full amount moves a frequency.
pub const REACH: f32 = 5.0;

params! { P {
    "Filter A" {
        A_ON = Def::switch("a_on", "On", true),
        A_KIND = Def::pick("a_kind", "Circuit", KINDS, 0),
        A_CUT = Def::hz("a_cut", "Frequency", LOWEST, HIGHEST, 1400.0),
        A_RES = Def::pct("a_res", "Peak", 0.3),
        A_DRIVE = Def::pct("a_drive", "Drive", 0.0),
        A_LEVEL = Def::db("a_level", "Level", -48.0, 18.0, 0.0),
        A_PAN = Def::both("a_pan", "Place", 0.0),
        A_SPREAD = Def::num("a_spread", "Spread", -24.0, 24.0, 0.0, Unit::Semitones)
    }
    "Filter B" {
        B_ON = Def::switch("b_on", "On", false),
        B_KIND = Def::pick("b_kind", "Circuit", KINDS, 11),
        B_CUT = Def::hz("b_cut", "Frequency", LOWEST, HIGHEST, 300.0),
        B_RES = Def::pct("b_res", "Peak", 0.3),
        B_DRIVE = Def::pct("b_drive", "Drive", 0.0),
        B_LEVEL = Def::db("b_level", "Level", -48.0, 18.0, 0.0),
        B_PAN = Def::both("b_pan", "Place", 0.0),
        B_SPREAD = Def::num("b_spread", "Spread", -24.0, 24.0, 0.0, Unit::Semitones)
    }
    "Way" {
        ROUTE = Def::pick("route", "Way", ROUTES, 0),
        SPLIT = Def::hz("split", "Border", 60.0, 10_000.0, 700.0),
        LINK = Def::switch("link", "B follows A", false),
        LOOP = Def::both("loop", "Feedback", 0.0),
        MIX = Def::pct("mix", "Mix", 1.0)
    }
    "Curve 1" {
        C1_LEN = Def::pick("c1_len", "Length", LENGTHS, length("1/4")),
        C1_FREE = Def::secs("c1_free", "Free length", 0.005, 30.0, 0.5),
        C1_SHIFT = Def::both("c1_shift", "Shift", 0.0),
        C1_BY = Def::pick("c1_by", "Starts with", STARTS, 0),
        C1_PLAY = Def::pick("c1_play", "Then", &["Goes round", "Plays once", "While a key is held"], 0)
    }
    "Curve 2" {
        C2_LEN = Def::pick("c2_len", "Length", LENGTHS, length("1 bar")),
        C2_FREE = Def::secs("c2_free", "Free length", 0.005, 30.0, 0.5),
        C2_SHIFT = Def::both("c2_shift", "Shift", 0.0),
        C2_BY = Def::pick("c2_by", "Starts with", STARTS, 0),
        C2_PLAY = Def::pick("c2_play", "Then", &["Goes round", "Plays once", "While a key is held"], 0)
    }
    "Steps" {
        ST_LEN = Def::pick("st_len", "Each step", LENGTHS, length("1/16")),
        ST_FREE = Def::secs("st_free", "Free length", 0.01, 4.0, 0.12),
        ST_COUNT = Def::whole("st_count", "Steps", 1.0, 32.0, 16.0),
        ST_GLIDE = Def::pct("st_glide", "Glide", 0.1),
        ST_SWING = Def::num("st_swing", "Swing", 0.5, 0.75, 0.5, Unit::Percent)
    }
    "Follower" {
        F_FROM = Def::pick("f_from", "Level of", &["Own sound", "Side input"], 0),
        F_SENSE = Def::db("f_sense", "From", -72.0, -6.0, -40.0),
        F_UP = Def::secs("f_up", "Attack", 0.0005, 0.5, 0.004),
        F_DOWN = Def::secs("f_down", "Release", 0.005, 3.0, 0.16),
        F_LOW = Def::hz("f_low", "Low cut", 10.0, 4000.0, 10.0)
    }
    "Random" {
        R_LEN = Def::pick("r_len", "Every", LENGTHS, length("1/8")),
        R_FREE = Def::secs("r_free", "Free length", 0.005, 10.0, 0.25),
        R_GLIDE = Def::pct("r_glide", "Glide", 0.0)
    }
    "Envelope" {
        E_BY = Def::pick("e_by", "Starts with", &["Notes", "Strokes", "Side strokes"], 1),
        E_A = Def::secs("e_a", "Attack", 0.0, 5.0, 0.002),
        E_D = Def::secs("e_d", "Decay", 0.0, 8.0, 0.3),
        E_S = Def::pct("e_s", "Sustain", 0.0),
        E_R = Def::secs("e_r", "Release", 0.0, 8.0, 0.25),
        SENSE = Def::db("sense", "Above", -60.0, 0.0, -34.0)
    }
    "Hand" {
        X = Def::both("x", "Across", 0.0),
        Y = Def::both("y", "Up", 0.0)
    }
    "Cable 1" { K1_FROM = Def::pick("k1_from", "From", SOURCES, 0), K1_TO = Def::pick("k1_to", "To", TARGETS, 0), K1_AMOUNT = Def::both("k1_amount", "Amount", 0.0) }
    "Cable 2" { K2_FROM = Def::pick("k2_from", "From", SOURCES, 0), K2_TO = Def::pick("k2_to", "To", TARGETS, 0), K2_AMOUNT = Def::both("k2_amount", "Amount", 0.0) }
    "Cable 3" { K3_FROM = Def::pick("k3_from", "From", SOURCES, 0), K3_TO = Def::pick("k3_to", "To", TARGETS, 0), K3_AMOUNT = Def::both("k3_amount", "Amount", 0.0) }
    "Cable 4" { K4_FROM = Def::pick("k4_from", "From", SOURCES, 0), K4_TO = Def::pick("k4_to", "To", TARGETS, 0), K4_AMOUNT = Def::both("k4_amount", "Amount", 0.0) }
    "Cable 5" { K5_FROM = Def::pick("k5_from", "From", SOURCES, 0), K5_TO = Def::pick("k5_to", "To", TARGETS, 0), K5_AMOUNT = Def::both("k5_amount", "Amount", 0.0) }
    "Cable 6" { K6_FROM = Def::pick("k6_from", "From", SOURCES, 0), K6_TO = Def::pick("k6_to", "To", TARGETS, 0), K6_AMOUNT = Def::both("k6_amount", "Amount", 0.0) }
    "Cable 7" { K7_FROM = Def::pick("k7_from", "From", SOURCES, 0), K7_TO = Def::pick("k7_to", "To", TARGETS, 0), K7_AMOUNT = Def::both("k7_amount", "Amount", 0.0) }
    "Cable 8" { K8_FROM = Def::pick("k8_from", "From", SOURCES, 0), K8_TO = Def::pick("k8_to", "To", TARGETS, 0), K8_AMOUNT = Def::both("k8_amount", "Amount", 0.0) }
    "Cable 9" { K9_FROM = Def::pick("k9_from", "From", SOURCES, 0), K9_TO = Def::pick("k9_to", "To", TARGETS, 0), K9_AMOUNT = Def::both("k9_amount", "Amount", 0.0) }
    "Cable 10" { K10_FROM = Def::pick("k10_from", "From", SOURCES, 0), K10_TO = Def::pick("k10_to", "To", TARGETS, 0), K10_AMOUNT = Def::both("k10_amount", "Amount", 0.0) }
    "Cable 11" { K11_FROM = Def::pick("k11_from", "From", SOURCES, 0), K11_TO = Def::pick("k11_to", "To", TARGETS, 0), K11_AMOUNT = Def::both("k11_amount", "Amount", 0.0) }
    "Cable 12" { K12_FROM = Def::pick("k12_from", "From", SOURCES, 0), K12_TO = Def::pick("k12_to", "To", TARGETS, 0), K12_AMOUNT = Def::both("k12_amount", "Amount", 0.0) }
} }

pub const FILTER: [P; 2] = [P::A_ON, P::B_ON];
pub const CURVES: [P; 2] = [P::C1_LEN, P::C2_LEN];
pub const TABLES: [&str; 2] = ["curve 1", "curve 2"];
/// Where the numbers for the window are.
pub const SHOW_OUT: usize = 0;
pub const SHOW_IN: usize = 128;
pub const SHOW_CUT: usize = 300;
pub const SHOW_SOURCE: usize = 310;
pub const SHOW_PHASE: usize = 330;
pub const SHOW_STEP: usize = 332;
pub const SHOW_HIT: usize = 333;

pub fn at_first(k: usize) -> Vec<curve::Point> {
    curve::ready(if k == 0 { "One pluck" } else { "Sine" })
}

pub fn first_steps() -> Vec<f32> {
    let one = [0.8, -0.6, 0.1, -0.2, 0.5, -0.8, 0.3, -0.4, 0.9, -0.5, 0.0, 0.4, -0.7, 0.6, -0.1, 0.2];
    one.iter().chain(&one).copied().collect()
}

pub const SPEC: Spec = Spec {
    name: "Filterwright",
    id: "filterwright",
    tagline: "Two filters, 28 circuits, and everything that can move them",
    family: Family::Effect,
    side: true,
    size: (1200.0, 690.0),
    theme: Theme::new(0xc4c7c9, 0xd9dbdc, 0x16181b, 0xe2502b)
        .second(0x118a92)
        .dim(0x555b61)
        .line(0x9b9fa3)
        .glass(0x0f1512)
        .knob(Knob::Studio, 0x26282c)
        .surface(Surface::Flat)
        .faces(Face::Sans, Face::Mono)
        .round(3.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Filters::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// So little of a filter cannot be heard, but it runs.
const QUIET: f32 = 1e-5;

/// Samples between two looks at the controls.
const TICK: usize = 8;

/// One of the two filters with both channels.
struct Unit2 {
    cells: [Cell; 2],
    coef: [Coef; 2],
    seen: [[f32; 3]; 2],
    kind: usize,
    /// Fades in and out, so that switching does not click.
    on: f32,
    /// Ticks in which a new circuit already runs but is not heard, so that it has settled.
    warm: u32,
    drive: f32,
    gain: [f32; 2],
}

/// How a filter moves within one tick.
#[derive(Clone, Copy, Default)]
struct Way {
    coef: [Coef; 2],
    on: f32,
    drive: f32,
    gain: [f32; 2],
}

impl Unit2 {
    fn new(rate: f32) -> Self {
        let cell = Cell::new(rate);
        Self {
            cells: [cell.clone(), cell],
            coef: [Coef::new(0, 1000.0, 0.0, rate); 2],
            seen: [[f32::NAN; 3]; 2],
            kind: 0,
            on: 0.0,
            warm: 0,
            drive: 0.0,
            gain: [1.0; 2],
        }
    }

    /// The new goal: frequencies of both channels, peak, drive and the gains.
    fn aim(&mut self, on: bool, kind: usize, freq: [f32; 2], res: f32, drive: f32, gain: [f32; 2], rate: f32, n: f32, jump: bool) -> Way {
        let mut wanted = on as u8 as f32;
        if kind != self.kind {
            if self.on <= 0.0 || jump {
                self.kind = kind;
                self.warm = if jump { 0 } else { 24 };
                self.cells.iter_mut().for_each(Cell::clear);
                self.seen = [[f32::NAN; 3]; 2];
            } else {
                wanted = 0.0;
            }
        }
        if jump {
            self.on = wanted;
            self.drive = drive;
            self.gain = gain;
        }
        if wanted > 0.0 && self.on <= 0.0 && !jump && self.warm == 0 {
            self.warm = 24;
        }
        let fast = self.on <= 0.0;
        let mut way = Way::default();
        for k in 0..2 {
            let now = [freq[k], res, self.kind as f32];
            let was = self.seen[k];
            if now != was {
                let to = Coef::new(self.kind, freq[k], res, rate);
                if was[0].is_nan() || fast {
                    self.coef[k] = to;
                }
                way.coef[k] = self.coef[k].toward(&to, n);
                self.seen[k] = now;
            }
            way.gain[k] = (gain[k] - self.gain[k]) / n;
        }
        // The whole way in or out takes 128 samples of the host.
        way.on = (wanted - self.on).clamp(-0.0625, 0.0625) / n;
        if self.warm > 0 && wanted > 0.0 {
            self.warm -= 1;
            self.on = QUIET;
            way.on = if self.warm == 0 { way.on } else { 0.0 };
        }
        way.drive = (drive - self.drive) / n;
        way
    }

    #[inline(always)]
    fn step(&mut self, w: &Way) {
        self.coef[0].step(&w.coef[0]);
        self.coef[1].step(&w.coef[1]);
        self.on += w.on;
        self.drive += w.drive;
        self.gain[0] += w.gain[0];
        self.gain[1] += w.gain[1];
    }

    /// `side` says which of the two channels this is.
    #[inline(always)]
    fn tick(&mut self, side: usize, x: f32) -> f32 {
        let x = push(x, self.drive);
        self.cells[side].tick(self.kind, x, &self.coef[side]) * self.gain[side]
    }

    /// Ends a tick exactly where it was meant to end.
    fn land(&mut self) {
        if self.on < QUIET * 0.9 {
            self.on = 0.0;
        } else if self.on > 0.9999 {
            self.on = 1.0;
        }
        self.cells.iter_mut().for_each(Cell::settle);
    }
}

/// Bends the wave; `amount` from 0, which changes nothing.
#[inline(always)]
fn push(x: f32, amount: f32) -> f32 {
    if amount < 1e-4 {
        return x;
    }
    let up = 1.0 + amount * amount * 50.0;
    // Music at a usual level stays as loud as it was, quiet music comes up.
    let y = soft(x * up) * 0.25 / soft(0.25 * up);
    mix(x, y, (amount * 12.0).min(1.0))
}

struct Filters {
    rate: f32,
    over: Over,
    units: [Unit2; 2],
    mix: f32,
    feed: f32,
    back: [f32; 2],
    cut: [[f32; 2]; 2],
    split_g: f32,
    split: [[f32; 2]; 2],
    curves: [Curve; 2],
    first: [Vec<f32>; 2],
    steps: [f32; STEPS],
    room: Vec<f32>,
    seen: u32,
    free: f64,
    /// When notes and strokes started something the last time.
    since: [Option<(f64, f64)>; 3],
    keys: [bool; 128],
    key: f32,
    bend: f32,
    vel: f32,
    ears: [Ear; 2],
    follower: Follower,
    listen: Pole,
    env: Env,
    sums: [f32; 13],
    analysers: [Later<Analyser>; 2],
    hit: f32,
    fresh: bool,
}

impl Filters {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        let over = Over::new(rate);
        let fast = rate * over.factor as f32;
        Self {
            rate,
            over,
            units: [Unit2::new(fast), Unit2::new(fast)],
            mix: 1.0,
            feed: 0.0,
            back: [0.0; 2],
            cut: [[0.0; 2]; 2],
            split_g: 0.05,
            split: [[0.0; 2]; 2],
            curves: [Curve::new(&at_first(0)), Curve::new(&at_first(1))],
            first: [curve::write(&at_first(0)), curve::write(&at_first(1))],
            steps: [0.0; STEPS],
            room: vec![0.0; TABLE],
            seen: 0,
            free: 0.0,
            since: [None; 3],
            keys: [false; 128],
            key: 0.0,
            bend: 0.0,
            vel: 0.0,
            ears: [Ear::default(); 2],
            follower: Follower::default(),
            listen: Pole::default(),
            env: Env::default(),
            sums: [0.0; 13],
            analysers: [0, 1].map(|_| Later::new(move |_| Analyser::new(rate))),
            hit: 0.0,
            fresh: true,
        }
    }

    fn learn(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed == self.seen {
            return;
        }
        let one = [0.8, -0.6, 0.1, -0.2, 0.5, -0.8, 0.3, -0.4, 0.9, -0.5, 0.0, 0.4, -0.7, 0.6, -0.1, 0.2];
        let mut steps: [f32; STEPS] = std::array::from_fn(|k| one[k % 16]);
        if !ctx.shared.copy("steps", &mut steps) {
            return;
        }
        self.steps = steps;
        for k in 0..2 {
            self.room[0] = 0.0;
            if !ctx.shared.copy(TABLES[k], &mut self.room) {
                return;
            }
            // A preset without this table means the curve from the start.
            self.curves[k].read(if self.room[0] < 2.0 { &self.first[k] } else { &self.room });
        }
        self.seen = changed;
    }

    fn start(&mut self, by: usize, late: f64, bps: f64) {
        self.since[by] = Some((-late * bps, -late / self.rate as f64));
        self.hit = 1.0;
    }

    /// All sources at one moment, `at` samples after the start of the slice.
    fn sources(&mut self, v: &Values, ctx: &Ctx, at: f64, n: f32) -> [f32; 11] {
        let mut s = [0f32; 11];
        let bps = ctx.beats_per_sample();
        let held = self.keys.iter().any(|k| *k);
        let mut pace = Pace {
            beat: ctx.beat,
            free: self.free,
            since: None,
            bps,
            rate: self.rate as f64,
            start: 0,
            play: 0,
            held,
            unit: 0.25,
            share: 0.5,
        };
        for (k, p) in CURVES.into_iter().enumerate() {
            let run = Run { quarters: QUARTERS[v.pick(p).min(23)], seconds: v.nth(p, 1) as f64, amount: 1.0, shift: v.nth(p, 2) as f64 };
            pace.start = v.nth(p, 3) as usize;
            pace.play = v.nth(p, 4) as usize;
            pace.since = pace.start.checked_sub(1).and_then(|k| self.since[k.min(2)]);
            let x = pace.place(&run, at).0;
            ctx.probe(SHOW_PHASE + k, x);
            s[1 + k] = 2.0 * self.curves[k].at(x) - 1.0;
        }
        let beat = ctx.beat + at * bps;
        let secs = self.free + at / self.rate as f64;
        let place = |len: usize, free: f32, share: f64| {
            let q = QUARTERS[len.min(23)];
            if q > 0.0 { swung(beat, q, share) / q } else { secs / free as f64 }
        };
        // Steps: the way from the last one takes a part of the step.
        let t = place(v.pick(P::ST_LEN), v[P::ST_FREE], v[P::ST_SWING] as f64);
        let count = (v[P::ST_COUNT] as i64).clamp(1, STEPS as i64);
        let whole = t.floor();
        let (i, part) = ((whole as i64).rem_euclid(count), (t - whole) as f32);
        let before = self.steps[((i + count - 1) % count) as usize];
        s[3] = mix(before, self.steps[i as usize], ease(part, v[P::ST_GLIDE]));
        ctx.probe(SHOW_STEP, i as f32);
        s[4] = ((to_db(self.follower.0) - v[P::F_SENSE]) / -v[P::F_SENSE]).clamp(0.0, 1.0);
        let t = place(v.pick(P::R_LEN), v[P::R_FREE], 0.5);
        let whole = t.floor();
        s[5] = mix(chance(whole as i64 - 1), chance(whole as i64), ease((t - whole) as f32, v[P::R_GLIDE]));
        let shape = Shape::new(v[P::E_A], v[P::E_D], v[P::E_S], v[P::E_R]);
        s[6] = self.env.step(&shape, n, self.rate);
        s[7] = self.key + self.bend / 60.0;
        s[8] = self.vel;
        s[9] = v[P::X];
        s[10] = v[P::Y];
        s
    }
}

/// How far a glide has come when it takes `share` of a step.
#[inline]
fn ease(t: f32, share: f32) -> f32 {
    let u = (t / share.max(1e-4)).min(1.0);
    u * u * (3.0 - 2.0 * u)
}

/// The same number every time the song comes to the same place.
#[inline]
fn chance(k: i64) -> f32 {
    let mut r = Rng::new((k as u32).wrapping_mul(0x9E37_79B1) ^ 0x51ab_c3d7);
    r.bits();
    r.bits();
    r.both()
}

impl Engine for Filters {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key, vel, .. } => {
                self.keys[key as usize & 127] = true;
                self.key = (key as f32 - 60.0) / 60.0;
                self.vel = vel;
                self.start(0, 0.0, ctx.beats_per_sample());
                if v.pick(P::E_BY) == 0 {
                    self.env.on();
                }
            }
            Event::Off { key, .. } => {
                self.keys[key as usize & 127] = false;
                if v.pick(P::E_BY) == 0 && !self.keys.iter().any(|k| *k) {
                    self.env.off();
                }
            }
            Event::Bend { semis, .. } => self.bend = semis * 2.0,
            Event::Panic => {
                self.keys = [false; 128];
                self.env.kill();
                self.since = [None; 3];
                self.back = [0.0; 2];
                self.units.iter_mut().flat_map(|u| &mut u.cells).for_each(Cell::clear);
            }
            _ => {}
        }
    }

    fn latency(&self) -> usize {
        self.over.latency()
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.analysers.iter_mut().for_each(|a| a.show(ctx.watched()));
        self.learn(ctx);
        let (rate, bps) = (self.rate, ctx.beats_per_sample());
        let factor = self.over.factor;
        let fast = rate * factor as f32;
        let route = v.pick(P::ROUTE);
        let (up, down) = (glide(v[P::F_UP], rate), glide(v[P::F_DOWN], rate));
        let low = corner(v[P::F_LOW], rate);
        let side_level = v.pick(P::F_FROM) == 1;
        let floor = db(v[P::SENSE]);
        let by = v.pick(P::E_BY);
        let listens =
            [by == 1 || v.pick(P::C1_BY) == 2 || v.pick(P::C2_BY) == 2, by == 2 || v.pick(P::C1_BY) == 3 || v.pick(P::C2_BY) == 3];
        let total = io.l.len();
        let mut at = 0;
        while at < total {
            let n = TICK.min(total - at);
            let nf = n as f32;
            // First everybody listens, then the controls move, then the sound goes through.
            for k in at..at + n {
                let own = 0.5 * (io.l[k] + io.r[k]);
                let side = io.side.map_or(0.0, |s| 0.5 * (s.0[k] + s.1[k]));
                let level = if side_level { side } else { own };
                self.follower.tick(self.listen.high(level, low), up, down);
                for (j, x) in [own, side].into_iter().enumerate() {
                    if listens[j] && self.ears[j].tick(x, floor, 0.07, rate).is_some() {
                        self.start(j + 1, k as f64, bps);
                        if by == j + 1 {
                            self.env.on();
                        }
                    }
                }
            }
            if by > 0 && self.env.is_held() && self.env.value() > 0.999 {
                // Strokes have no end, so the envelope lets go by itself.
                if v[P::E_S] > 0.0 {
                    self.env.off();
                }
            }
            let sources = self.sources(v, ctx, (at + n) as f64, nf);
            let mut sums = [0f32; 13];
            for c in 0..CABLES {
                let base = P::K1_FROM as usize + 3 * c;
                let (from, to) = (v.pick(base), v.pick(base + 1));
                if from > 0 && to > 0 {
                    sums[to.min(12)] += sources[from.min(10)] * v[base + 2];
                }
            }
            // A thousandth of a second takes the edge off steps.
            let soften = if self.fresh { 1.0 } else { glide(0.0007, rate / nf) };
            for (s, x) in self.sums.iter_mut().zip(sums) {
                *s += (x - *s) * soften;
            }
            let s = self.sums;
            let mut ways = [Way::default(); 2];
            let main = (s[1] + s[11]) * REACH;
            for (j, unit) in self.units.iter_mut().enumerate() {
                let base = FILTER[j] as usize;
                let m = 1 + 5 * j;
                let octaves = if j == 1 { s[6] * REACH + if v.on(P::LINK) { main } else { s[11] * REACH } } else { main };
                let f = v[base + 2] * octaves.exp2();
                let spread = (v[base + 7] / 24.0).exp2();
                let freq = [(f / spread).clamp(LOWEST, HIGHEST), (f * spread).clamp(LOWEST, HIGHEST)];
                let level = db(v[base + 5] + 24.0 * s[m + 3]) * if v[base + 5] <= -47.9 { 0.0 } else { 1.0 };
                let (a, b) = pan((v[base + 6] + s[m + 4]).clamp(-1.0, 1.0));
                self.cut[j] = [freq[0], (v[base + 3] + s[m + 1]).clamp(0.0, 1.0)];
                ways[j] = unit.aim(
                    v.on(base),
                    v.pick(base + 1),
                    freq,
                    self.cut[j][1],
                    (v[base + 4] + s[m + 2]).clamp(0.0, 1.0),
                    [a * level, b * level],
                    fast,
                    nf * factor as f32,
                    self.fresh,
                );
            }
            let wet = (v[P::MIX] + s[12]).clamp(0.0, 1.0);
            let feed = v[P::LOOP] * 0.95;
            let steps = nf * factor as f32;
            let (wet_step, feed_step) = ((wet - self.mix) / steps, (feed - self.feed) / steps);
            if self.fresh {
                self.mix = wet;
                self.feed = feed;
            }
            let split = (std::f32::consts::PI * v[P::SPLIT] / fast).tan();
            self.split_g += (split - self.split_g) * if self.fresh { 1.0 } else { 0.2 };
            self.fresh = false;

            for k in at..at + n {
                let x = [io.l[k], io.r[k]];
                if let Some(a) = self.analysers[1].get()
                    && a.push(0.5 * (x[0] + x[1]))
                {
                    for (j, b) in a.bands.iter().enumerate() {
                        ctx.probe(SHOW_IN + j, *b);
                    }
                }
                let mut many = self.over.up(x);
                for x in &mut many[..factor] {
                    self.units[0].step(&ways[0]);
                    self.units[1].step(&ways[1]);
                    self.mix += wet_step;
                    self.feed += feed_step;
                    *x = self.pass(*x, route);
                }
                let y = self.over.down(many);
                if let Some(a) = self.analysers[0].get()
                    && a.push(0.5 * (y[0] + y[1]))
                {
                    for (j, b) in a.bands.iter().enumerate() {
                        ctx.probe(SHOW_OUT + j, *b);
                    }
                }
                io.l[k] = y[0];
                io.r[k] = y[1];
            }
            self.units.iter_mut().for_each(Unit2::land);
            for (k, x) in sources.iter().enumerate() {
                ctx.probe(SHOW_SOURCE + k, *x);
            }
            at += n;
        }
        self.over.settle();
        for (j, c) in self.cut.iter().enumerate() {
            ctx.probe(SHOW_CUT + 2 * j, c[0]);
            ctx.probe(SHOW_CUT + 2 * j + 1, c[1]);
        }
        self.hit *= 1.0 - (total as f32 * 9.0 / rate).min(1.0);
        ctx.probe(SHOW_HIT, self.hit);
        self.free += total as f64 / rate as f64;
        for s in self.since.iter_mut().flatten() {
            s.0 += total as f64 * bps;
            s.1 += total as f64 / rate as f64;
        }
    }
}

const _: () = assert!(MOST >= 4);

impl Filters {
    /// One moment on the fast side.
    #[inline(always)]
    fn pass(&mut self, x: [f32; 2], route: usize) -> [f32; 2] {
        let [a, b] = &mut self.units;
        let (ia, ib) = (a.on, b.on);
        let input = if self.feed.abs() > 1e-5 { [x[0] + self.feed * soft(self.back[0]), x[1] + self.feed * soft(self.back[1])] } else { x };
        let y = match route {
            0 => {
                let mut y = input;
                for unit in [&mut *a, &mut *b] {
                    if unit.on > 0.0 {
                        for (side, y) in y.iter_mut().enumerate() {
                            *y = mix(*y, unit.tick(side, *y), unit.on);
                        }
                    }
                }
                y
            }
            1 | 4 => {
                let mut y = [0f32; 2];
                let sign = if route == 4 { -1.0 } else { 1.0 };
                for (side, y) in y.iter_mut().enumerate() {
                    if ia > 0.0 {
                        *y += a.tick(side, input[side]) * ia;
                    }
                    if ib > 0.0 {
                        *y += b.tick(side, input[side]) * ib * sign;
                    }
                    // With both switched off the sound goes past them.
                    *y = *y * (1.0 - 0.3 * ia * ib) + input[side] * (1.0 - ia) * (1.0 - ib);
                }
                y
            }
            2 => [
                if ia > 0.0 { mix(input[0], a.tick(0, input[0]), ia) } else { input[0] },
                if ib > 0.0 { mix(input[1], b.tick(1, input[1]), ib) } else { input[1] },
            ],
            3 => {
                let (m, s) = (0.5 * (input[0] + input[1]), 0.5 * (input[0] - input[1]));
                let m = if ia > 0.0 { mix(m, a.tick(0, m), ia) } else { m };
                let s = if ib > 0.0 { mix(s, b.tick(1, s), ib) } else { s };
                [m + s, m - s]
            }
            _ => {
                let g = self.split_g;
                let mut y = [0f32; 2];
                for side in 0..2 {
                    let s = &mut self.split[side];
                    let a1 = 1.0 / (1.0 + g * (g + 2.0));
                    let v3 = input[side] - s[1];
                    let v1 = a1 * (s[0] + g * v3);
                    let low = s[1] + g * v1;
                    *s = [2.0 * v1 - s[0], 2.0 * low - s[1]];
                    // Turned round, the upper part joins the lower one without a hole.
                    let high = -(input[side] - 2.0 * v1 - low);
                    let low = if ia > 0.0 { mix(low, a.tick(side, low), ia) } else { low };
                    let high = if ib > 0.0 { mix(high, b.tick(side, high), ib) } else { high };
                    y[side] = low + high;
                }
                y
            }
        };
        self.back = y;
        [mix(x[0], y[0], self.mix), mix(x[1], y[1], self.mix)]
    }
}
