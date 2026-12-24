//! Subwright: long kicks and basses that stay in tune. A pure low layer, a middle that small
//! speakers can play, and a top for the attack, with glides and a duck that follows the host.

mod face;
mod sounds;

use crate::beat::voice::{self, MODELS, Voice as Top};
use crate::parts::bus::Bus;
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::clip::{KneeClip, SoftClip};
use wright_dsp::dynamics::Split;
use wright_dsp::osc::{pulse, saw, sine, triangle};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, corner, db, glide, hz, mix, pan, soft};

pub const ROOTS: &[&str] = &["Off", "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
pub const SCALES: &[&str] =
    &["Minor", "Major", "Harmonic minor", "Dorian", "Phrygian", "Minor five", "Major five", "Blues", "Only the root"];
const STEPS: [&[i32]; 9] = [
    &[0, 2, 3, 5, 7, 8, 10],
    &[0, 2, 4, 5, 7, 9, 11],
    &[0, 2, 3, 5, 7, 8, 11],
    &[0, 2, 3, 5, 7, 9, 10],
    &[0, 1, 3, 5, 7, 8, 10],
    &[0, 3, 5, 7, 10],
    &[0, 2, 4, 7, 9],
    &[0, 3, 5, 6, 7, 10],
    &[0],
];
pub const MIDDLES: &[&str] = &["Saw", "Square", "Many saws", "Fifth", "Two sines", "Folded", "Growl", "Pipes"];
pub const DRIVES: &[&str] = &["Soft", "Tape", "Tube", "Hard", "Fold", "Fuzz", "Rectify", "Crush"];
pub const BEATS: &[&str] = &["1/8", "1/4", "1/2", "1 bar"];
const BEAT: [f64; 4] = [0.5, 1.0, 2.0, 4.0];

params! { P {
    "Playing" {
        MODE = Def::pick("mode", "Notes", &["One note", "Chords"], 0),
        SLIDE = Def::pick("slide", "Slide", &["Never", "Tied notes", "Always"], 1),
        GLIDE = Def::secs("glide", "Slide time", 0.005, 1.5, 0.09),
        BOW = Def::both("bow", "Slide curve", 0.0),
        LENGTH = Def::pick("length", "Length", &["As held", "Full length"], 1),
        OCTAVE = Def::whole("oct", "Octave", -3.0, 3.0, -1.0),
        ROOT = Def::pick("tonic", "Key", ROOTS, 0),
        SCALE = Def::pick("scale", "Scale", SCALES, 0),
        LOW = Def::switch("low", "Stay low", false),
        TOUCH = Def::pct("touch", "Touch", 0.4)
    }
    "Sub" {
        SUB = Def::db("sub", "Level", -48.0, 6.0, 0.0),
        SHAPE = Def::pct("shape", "Shape", 0.0),
        LEAN = Def::pct("lean", "Lean", 0.0),
        START = Def::num("start", "Start", 0.0, 360.0, 0.0, Unit::Degrees),
        FINE = Def::cents("fine", "Fine tuning", -50.0, 50.0, 0.0),
        DROP = Def::semi("drop", "Drop", 0.0, 60.0, 24.0),
        DROP_TIME = Def::secs("drop_time", "Drop time", 0.004, 1.0, 0.045),
        DROP_BOW = Def::pct("drop_bow", "Drop curve", 0.4)
    }
    "Envelope" {
        ATTACK = Def::secs("attack", "Attack", 0.0005, 2.0, 0.001),
        HOLD = Def::secs("hold", "Hold", 0.0005, 2.0, 0.02),
        DECAY = Def::secs("decay", "Decay", 0.05, 20.0, 2.2),
        SUSTAIN = Def::pct("sustain", "Sustain", 0.0),
        RELEASE = Def::secs("release", "Release", 0.005, 5.0, 0.06)
    }
    "Middle" {
        MID_KIND = Def::pick("mid_kind", "Kind", MIDDLES, 0),
        MID = Def::db("mid", "Level", -48.0, 6.0, -48.0),
        MID_TUNE = Def::semi("mid_tune", "Tuning", -12.0, 36.0, 12.0),
        MID_COLOR = Def::pct("mid_color", "Colour", 0.4),
        MID_WIDE = Def::pct("mid_wide", "Width", 0.4),
        MID_CUT = Def::hz("mid_cut", "Cutoff", 60.0, 16_000.0, 900.0),
        MID_PEAK = Def::pct("mid_peak", "Resonance", 0.2),
        MID_ENV = Def::both("mid_env", "Sweep", 0.3),
        MID_DECAY = Def::secs("mid_decay", "Decay", 0.03, 10.0, 0.9)
    }
    "Top" {
        TOP_KIND = Def::pick("top_kind", "Kind", voice::NAMES, 6),
        TOP = Def::db("top", "Level", -48.0, 6.0, -48.0),
        TOP_TUNE = Def::semi("top_tune", "Tuning", -24.0, 24.0, 0.0),
        TOP_DECAY = Def::pct("top_decay", "Decay", 0.2),
        TOP_PUNCH = Def::pct("top_punch", "Punch", 0.5),
        TOP_COLOR = Def::pct("top_color", "Colour", 0.4),
        TOP_NOISE = Def::pct("top_noise", "Noise", 0.3),
        TOP_BEND = Def::pct("top_bend", "Bend", 0.3),
        TOP_KEY = Def::switch("top_key", "Follows the note", false)
    }
    "Small speakers" {
        HARM = Def::pct("harm", "Overtones", 0.15),
        HARM_COLOR = Def::pct("harm_color", "Even or odd", 0.35),
        HARM_HIGH = Def::pct("harm_high", "Height", 0.3)
    }
    "Dirt" {
        DIRT_KIND = Def::pick("dirt_kind", "Kind", DRIVES, 0),
        DIRT = Def::pct("dirt", "Dirt", 0.0),
        DIRT_TONE = Def::hz("dirt_tone", "Tone", 200.0, 18_000.0, 9000.0),
        CLEAN = Def::hz("clean", "Clean below", 20.0, 400.0, 20.0),
        DIRT_MIX = Def::pct("dirt_mix", "Mix", 1.0)
    }
    "Filter" {
        FILTER = Def::pick("filter", "Filter", &["Off", "Low", "High", "Notch"], 0),
        CUT = Def::hz("cut", "Cutoff", 30.0, 18_000.0, 800.0),
        PEAK = Def::pct("peak", "Resonance", 0.15),
        SWEEP = Def::both("sweep", "Sweep", 0.0),
        SWEEP_TIME = Def::secs("sweep_time", "Sweep time", 0.01, 5.0, 0.3)
    }
    "Duck" {
        DUCK = Def::pct("duck", "Duck", 0.0),
        DUCK_FROM = Def::pick("duck_from", "Duck on", &["The beat", "Keys below C1"], 0),
        DUCK_RATE = Def::pick("duck_rate", "Every", BEATS, 1),
        DUCK_LEN = Def::num("duck_len", "Time", 0.02, 1.0, 0.25, Unit::Seconds).curved(Curve::Log),
        DUCK_BOW = Def::pct("duck_bow", "Curve", 0.5)
    }
    "Out" {
        PRESS = Def::pct("press", "Press together", 0.1),
        LEVEL = Def::db("level", "Output", -24.0, 24.0, 0.0)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Subwright",
    id: "subwright",
    tagline: "Long kicks and basses that stay in tune, felt on big speakers and heard on small ones",
    size: (1120.0, 660.0),
    theme: Theme::new(0x0a0a0d, 0x131318, 0xf2f3ec, 0xd4ff3a)
        .second(0x8b5cff)
        .dim(0x85868f)
        .line(0x2b2b35)
        .glass(0x050507)
        .knob(Knob::Lamps, 0x1b1b22)
        .faces(Face::Sans, Face::Poster)
        .round(14.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Sub::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

#[derive(Clone, Copy, PartialEq)]
enum Stage {
    Attack,
    Hold,
    Decay,
    Release,
}

struct Note {
    alive: bool,
    held: bool,
    key: u8,
    vel: f32,
    /// Notes in semitones, where it is and where it goes; and how far a slide has come.
    now: f32,
    from: f32,
    to: f32,
    way: f32,
    drop: f32,
    drop_age: f32,
    ph: [f32; 6],
    stage: Stage,
    env: f32,
    wait: f32,
    mid: f32,
    sweep: f32,
    filters: [[Svf; 2]; 2],
    top: Top,
    out: f32,
    out_keep: f32,
}

struct Sub {
    rate: f32,
    notes: Vec<Note>,
    turn: usize,
    /// Keys that are down, the newest last, for playing one at a time.
    stack: [u8; 16],
    down: usize,
    last: Option<f32>,
    bend: f32,
    split: [Split; 2],
    split_at: f32,
    soft: [SoftClip; 2],
    knee: [KneeClip; 2],
    tone: [Pole; 2],
    dc: [Pole; 2],
    hold: [(f32, f32); 2],
    level: f32,
    harm: [Pole; 4],
    filter: [Svf; 2],
    sweep: f32,
    duck: f32,
    duck_smooth: f32,
    beat: f64,
    bus: Bus,
}

/// The nearest note of a scale. In the middle it goes down.
pub fn in_key(note: i32, root: usize, scale: usize) -> i32 {
    if root == 0 {
        return note;
    }
    let steps = STEPS[scale.min(STEPS.len() - 1)];
    let fits = |n: i32| steps.contains(&(n - root as i32 + 1).rem_euclid(12));
    (0..7).flat_map(|d| [note - d, note + d]).find(|n| fits(*n)).unwrap_or(note)
}

impl Sub {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        let note = |k: u32| Note {
            alive: false,
            held: false,
            key: 0,
            vel: 0.0,
            now: 36.0,
            from: 36.0,
            to: 36.0,
            way: 1.0,
            drop: 0.0,
            drop_age: 0.0,
            ph: [0.0; 6],
            stage: Stage::Attack,
            env: 0.0,
            wait: 0.0,
            mid: 0.0,
            sweep: 0.0,
            filters: Default::default(),
            top: Top::new(rate, 90 + k),
            out: 1.0,
            out_keep: 1.0,
        };
        Self {
            rate,
            notes: (0..8).map(note).collect(),
            turn: 0,
            stack: [0; 16],
            down: 0,
            last: None,
            bend: 0.0,
            split: [Split::new(100.0, rate), Split::new(100.0, rate)],
            split_at: 0.0,
            soft: Default::default(),
            knee: Default::default(),
            tone: Default::default(),
            dc: Default::default(),
            hold: [(0.0, 0.0); 2],
            level: 0.0,
            harm: Default::default(),
            filter: Default::default(),
            sweep: 0.0,
            duck: 0.0,
            duck_smooth: 0.0,
            beat: 0.0,
            bus: Bus::default(),
        }
    }

    /// The pitch that a key gets, in semitones with a fraction for other tunings.
    fn pitch(key: u8, v: &Values, ctx: &Ctx) -> f32 {
        let mut k = in_key(key as i32 + 12 * v[P::OCTAVE] as i32, v.pick(P::ROOT), v.pick(P::SCALE));
        if v.on(P::LOW) {
            // Between E and D sharp: 41 to 78 Hz, where a sub is felt.
            while k > 39 {
                k -= 12;
            }
            while k < 28 {
                k += 12;
            }
        }
        let k = k.clamp(0, 127);
        69.0 + 12.0 * (ctx.tuning.hz[k as usize] / 440.0).log2()
    }

    fn start(&mut self, key: u8, vel: f32, v: &Values, ctx: &Ctx) {
        let to = Self::pitch(key, v, ctx);
        let mono = v.pick(P::MODE) == 0;
        let slide = v.pick(P::SLIDE);
        let i = if mono {
            // The note before fades out in a moment, so that nothing clicks.
            for n in &mut self.notes {
                n.out_keep = (-6.9 / (0.007 * self.rate)).exp();
                n.held = false;
            }
            self.turn = (self.turn + 1) % 3;
            self.turn
        } else {
            let free = self.notes.iter().position(|n| !n.alive);
            free.unwrap_or_else(|| {
                (0..8)
                    .min_by(|a, b| {
                        (self.notes[*a].env + self.notes[*a].held as u8 as f32)
                            .total_cmp(&(self.notes[*b].env + self.notes[*b].held as u8 as f32))
                    })
                    .unwrap_or(0)
            })
        };
        let from = if slide == 2 { self.last.unwrap_or(to) } else { to };
        let top = voice::Set {
            model: v.pick(P::TOP_KIND).min(MODELS.len() - 1),
            tune: v[P::TOP_TUNE] + if v.on(P::TOP_KEY) { to - 36.0 } else { 0.0 },
            decay: v[P::TOP_DECAY],
            punch: v[P::TOP_PUNCH],
            colour: v[P::TOP_COLOR],
            noise: v[P::TOP_NOISE],
            bend: v[P::TOP_BEND],
            fade: 0.0,
            vel,
        };
        let n = &mut self.notes[i];
        *n = Note {
            alive: true,
            held: true,
            key,
            vel,
            now: from,
            from,
            to,
            way: if from == to { 1.0 } else { 0.0 },
            drop: 1.0,
            drop_age: 0.0,
            ph: [v[P::START] / 360.0, 0.13, 0.37, 0.61, 0.83, 0.29],
            stage: Stage::Attack,
            env: 0.0,
            wait: 0.0,
            mid: 1.0,
            sweep: 1.0,
            filters: Default::default(),
            top: n.top.clone(),
            out: 1.0,
            out_keep: 1.0,
        };
        if v[P::TOP] > -47.5 {
            n.top.start(&top, 0);
        } else {
            n.top.stop(0.001);
        }
        self.sweep = 1.0;
        self.last = Some(to);
    }

    /// The note that sounds slides to another pitch without a new attack.
    fn slide(&mut self, key: u8, v: &Values, ctx: &Ctx) {
        let to = Self::pitch(key, v, ctx);
        let n = &mut self.notes[self.turn];
        n.from = n.now;
        n.to = to;
        n.way = 0.0;
        n.key = key;
        n.held = true;
        self.last = Some(to);
    }

    fn forget(&mut self, key: u8) {
        if let Some(i) = self.stack[..self.down].iter().position(|k| *k == key) {
            self.stack.copy_within(i + 1..self.down, i);
            self.down -= 1;
        }
    }
}

impl Engine for Sub {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        let mono = v.pick(P::MODE) == 0;
        match e {
            Event::On { key, .. } if key < 24 && v.pick(P::DUCK_FROM) == 1 => self.duck = 1.0,
            Event::On { key, vel, .. } => {
                self.forget(key);
                if self.down == self.stack.len() {
                    self.stack.copy_within(1.., 0);
                    self.down -= 1;
                }
                let tied = self.down > 0 && self.notes[self.turn].alive;
                self.stack[self.down] = key;
                self.down += 1;
                if mono && tied && v.pick(P::SLIDE) == 1 {
                    self.slide(key, v, ctx);
                } else {
                    self.start(key, vel, v, ctx);
                }
            }
            Event::Off { key, .. } => {
                self.forget(key);
                if mono {
                    if self.down > 0 && self.notes[self.turn].key == key && v.pick(P::SLIDE) > 0 {
                        // Back to the key that is still down.
                        self.slide(self.stack[self.down - 1], v, ctx);
                    } else if self.down == 0 {
                        self.notes[self.turn].held = false;
                    }
                } else {
                    self.notes.iter_mut().filter(|n| n.key == key).for_each(|n| n.held = false);
                }
            }
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Panic => {
                self.notes.iter_mut().for_each(|n| {
                    n.alive = false;
                    n.top.stop(0.001);
                });
                self.down = 0;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        let dt = 1.0 / rate;
        let (mut low, mut l, mut r) = ([0f32; SLICE], [0f32; SLICE], [0f32; SLICE]);
        let sub = if v[P::SUB] < -47.5 { 0.0 } else { db(v[P::SUB]) };
        let mid = if v[P::MID] < -47.5 { 0.0 } else { db(v[P::MID]) * 0.55 };
        let top = db(v[P::TOP]);
        let (shape, lean) = (v[P::SHAPE], v[P::LEAN]);
        let push = 1.0 + 7.0 * shape * shape + shape;
        let calm = 1.0 / soft(push).max(0.2) * (1.0 - 0.22 * shape);
        let full = v.pick(P::LENGTH) == 1;
        let (attack, hold) = (1.0 / (v[P::ATTACK] * rate), v[P::HOLD]);
        let decay = (-6.907_755 / (v[P::DECAY] * rate)).exp();
        let release = (-6.907_755 / (v[P::RELEASE].max(0.004) * rate)).exp();
        let sustain = v[P::SUSTAIN] * v[P::SUSTAIN];
        let mid_keep = (-6.907_755 / (v[P::MID_DECAY] * rate)).exp();
        let drop_time = v[P::DROP_TIME];
        let drop_bow = 1.0 + 3.0 * v[P::DROP_BOW];
        let slide = 1.0 / (v[P::GLIDE] * rate);
        let bow = (2.0 * v[P::BOW]).exp2();
        let kind = v.pick(P::MID_KIND);
        let (color, wide) = (v[P::MID_COLOR], v[P::MID_WIDE]);
        let touch = v[P::TOUCH];
        let (el, er) = pan(-0.8 * wide);
        let mut loudest = (0.0, usize::MAX);
        let mut any = false;
        for (i, note) in self.notes.iter_mut().enumerate() {
            if !note.alive && !note.top.alive {
                continue;
            }
            any = true;
            let force = mix(1.0, note.vel.powf(1.4), touch);
            let mut buf = [0f32; SLICE];
            if note.alive {
                // The cutoff of the middle moves slowly enough for one step in a slice.
                let open = (v[P::MID_CUT] * (v[P::MID_ENV] * 6.0 * note.sweep * (0.6 + 0.4 * note.vel)).exp2()).clamp(40.0, rate * 0.42);
                let tunes = [Tune::new(open, v[P::MID_PEAK] * 0.92, rate), Tune::q(open, 0.7, rate)];
                for t in 0..n {
                    match note.stage {
                        Stage::Attack => {
                            note.env += attack;
                            if note.env >= 1.0 {
                                note.env = 1.0;
                                note.stage = Stage::Hold;
                                note.wait = 0.0;
                            }
                        }
                        Stage::Hold => {
                            note.wait += dt;
                            if note.wait >= hold {
                                note.stage = Stage::Decay;
                            }
                        }
                        Stage::Decay => note.env = sustain + (note.env - sustain) * decay,
                        Stage::Release => note.env *= release,
                    }
                    if !note.held && !full && note.stage != Stage::Release {
                        note.stage = Stage::Release;
                    }
                    // With a sustain, a full length would never end.
                    if !note.held && full && sustain > 0.0 && note.stage == Stage::Decay && note.env < sustain * 1.05 {
                        note.stage = Stage::Release;
                    }
                    note.out *= note.out_keep;
                    if note.way < 1.0 {
                        note.way = (note.way + slide).min(1.0);
                        note.now = note.from + (note.to - note.from) * note.way.powf(bow);
                    } else {
                        note.now = note.to;
                    }
                    note.drop_age += dt;
                    let fall = (-note.drop_age * 3.0 / drop_time).exp();
                    note.drop = fall.powf(1.0 / drop_bow) * fall;
                    let f = hz(note.now + self.bend + v[P::FINE] / 100.0 + v[P::DROP] * note.drop).min(rate * 0.2);
                    let d = f * dt;
                    note.ph[0] += d;
                    note.ph[0] -= note.ph[0].floor();
                    let ph = note.ph[0];
                    let env = note.env * note.out * force;
                    let mut x = sine(ph);
                    if shape > 0.002 {
                        x = soft(x * push) * calm;
                    }
                    if lean > 0.002 {
                        x += lean * (0.45 * sine(2.0 * ph + 0.25) + 0.2 * sine(3.0 * ph));
                    }
                    low[t] += x * env * sub;
                    note.mid *= mid_keep;
                    if mid > 0.0 && note.mid > 1e-4 {
                        let m = hz(note.now + self.bend + v[P::MID_TUNE] + v[P::DROP] * note.drop * 0.5).min(rate * 0.24) * dt;
                        let mut step = |k: usize, d: f32| {
                            note.ph[k] += d;
                            note.ph[k] -= note.ph[k].floor();
                            note.ph[k]
                        };
                        let (a, b) = match kind {
                            0 => {
                                let x = saw(step(1, m), m);
                                let y = saw(step(2, m * 1.004), m * 1.004);
                                (mix(x, y, 0.5 * color), mix(x, -y, 0.5 * color))
                            }
                            1 => {
                                let x = pulse(step(1, m), m, 0.5 - 0.4 * color);
                                (x, x)
                            }
                            2 => {
                                let s = 0.002 + 0.022 * color;
                                let x = saw(step(1, m * (1.0 - s)), m) + 0.6 * saw(step(3, m * (1.0 + 0.4 * s)), m);
                                let y = saw(step(2, m * (1.0 + s)), m) + 0.6 * saw(step(4, m * (1.0 - 0.55 * s)), m);
                                (x * 0.7, y * 0.7)
                            }
                            3 => {
                                let x = saw(step(1, m), m) * 0.6;
                                let y = saw(step(2, m * 1.4983), m * 1.4983) * 0.6 * (0.3 + color);
                                (x + y, x + y * 0.8)
                            }
                            4 => {
                                let y = sine(step(2, m * (1.0 + (color * 5.0).round())));
                                let x = sine(step(1, m) + 0.35 * y * (0.25 + 0.75 * note.mid));
                                (x, x)
                            }
                            5 => {
                                let x = sine((0.25 + 1.4 * color * (0.3 + 0.7 * note.mid)) * triangle(step(1, m)));
                                (x, x)
                            }
                            6 => {
                                let x = saw(step(1, m), m) * (0.6 + 0.4 * sine(step(2, m * 0.5)));
                                (x, x)
                            }
                            _ => {
                                let p = step(1, m);
                                let x = 0.6 * sine(p)
                                    + 0.45 * sine(2.0 * p) * color
                                    + 0.35 * sine(3.0 * p)
                                    + 0.3 * sine(4.0 * p) * color
                                    + 0.2 * sine(6.0 * p);
                                (x, x)
                            }
                        };
                        let g = env * mid * note.mid;
                        for (c, (x, out)) in [(a, &mut l[t]), (b, &mut r[t])].into_iter().enumerate() {
                            let f = &mut note.filters[c];
                            let o = f[0].tick(x, &tunes[0]);
                            // Growl keeps two bands like a mouth, all others are low-passed twice.
                            let y = if kind == 6 {
                                o.band * 1.6
                                    + 0.35 * o.low
                                    + f[1].tick(x, &Tune::q((open * (1.7 + 1.6 * color)).min(rate * 0.4), 6.0, rate)).band
                            } else {
                                f[1].tick(soft(o.low), &tunes[1]).low
                            };
                            *out += y * g;
                        }
                    }
                    buf[t] = 0.0;
                }
                note.sweep *= (-3.0 * n as f32 / (v[P::MID_DECAY].min(1.5) * 0.5 * rate)).exp();
                note.filters.iter_mut().flatten().for_each(Svf::settle);
                if note.env * note.out * force > loudest.0 {
                    loudest = (note.env * note.out * force, i);
                }
                if (note.env < 1e-4 && note.stage != Stage::Attack) || note.out < 1e-4 {
                    note.alive = false;
                }
            }
            if note.top.alive && note.top.process(&mut buf[..n]) {
                for t in 0..n {
                    l[t] += buf[t] * top * force;
                    r[t] += buf[t] * top * force;
                }
            }
        }
        // Wider without touching the low part.
        for t in 0..n {
            let (a, b) = (l[t], r[t]);
            l[t] = 0.5 * (a * el + b * er);
            r[t] = 0.5 * (b * el + a * er);
        }

        // Overtones that a small speaker can play: the ear hears the missing low note in them.
        let harm = v[P::HARM];
        if harm > 0.003 && any {
            let (odd, high) = (v[P::HARM_COLOR], v[P::HARM_HIGH]);
            let (up, down) = (glide(0.002, rate), glide(0.05, rate));
            let k = corner(75.0, rate);
            for t in 0..n {
                let m = low[t].abs();
                self.level += (m - self.level) * if m > self.level { up } else { down };
                let x = (low[t] / (self.level * 1.15 + 1e-4)).clamp(-1.0, 1.0);
                let (x2, x3) = (2.0 * x * x - 1.0, 4.0 * x * x * x - 3.0 * x);
                let (x4, x5) = (2.0 * x2 * x2 - 1.0, 2.0 * x2 * x3 - x);
                let y = (1.0 - odd) * (x2 + (0.25 + 0.75 * high) * x4) + odd * (x3 + (0.25 + 0.75 * high) * x5);
                let y = self.harm[1].high(y * self.level, k);
                let y = self.harm[0].high(y, k);
                let y = y * harm * 0.8;
                l[t] += y;
                r[t] += y;
            }
        }

        // Dirt on everything above the clean part.
        let dirt = v[P::DIRT];
        let clean = v[P::CLEAN];
        if clean != self.split_at {
            self.split_at = clean;
            self.split.iter_mut().for_each(|s| s.tune(clean, rate));
        }
        let drive = 1.0 + 40.0 * dirt * dirt;
        let ease = drive.powf(-0.5);
        let blend = v[P::DIRT_MIX];
        let kind = v.pick(P::DIRT_KIND);
        let tone = corner(v[P::DIRT_TONE], rate);
        let dc = corner(12.0, rate);
        for t in 0..n {
            l[t] += low[t];
            r[t] += low[t];
        }
        if dirt > 0.003 {
            for (c, buf) in [&mut l, &mut r].into_iter().enumerate() {
                for x in &mut buf[..n] {
                    let (under, over) = if clean > 21.0 { self.split[c].tick(*x) } else { (0.0, *x) };
                    let u = over * drive;
                    let y = match kind {
                        0 => self.soft[c].tick(u as f64, 1.0, 1.0) as f32 * ease,
                        1 => soft(u * 0.7) * 1.1 * ease,
                        2 => self.soft[c].tick(u as f64, 1.0, 0.55) as f32 * 1.15 * ease,
                        3 => self.knee[c].tick(u as f64, 0.8, 0.8, 0.05) as f32 * ease,
                        4 => sine(over * (0.25 + 1.8 * dirt)) * (1.0 - 0.35 * dirt),
                        5 => self.knee[c].tick((u * 4.0 + 0.15) as f64, 0.6, 0.75, 0.3) as f32 * ease * 1.1,
                        6 => {
                            let w = mix(over, over.abs() * 1.4 - 0.3 * self.level, dirt);
                            self.soft[c].tick((w * (1.0 + 6.0 * dirt)) as f64, 1.0, 1.0) as f32 * (1.0 + 6.0 * dirt).powf(-0.5)
                        }
                        _ => {
                            let h = &mut self.hold[c];
                            h.1 += 1.0;
                            let every = rate / 48_000.0 * (1.0 + 40.0 * dirt * dirt);
                            if h.1 >= every {
                                h.1 -= every;
                                let grid = 2f32.powf(8.0 - 5.5 * dirt);
                                h.0 = (over * grid).round() / grid;
                            }
                            h.0
                        }
                    };
                    let y = self.tone[c].low(y, tone);
                    let y = self.dc[c].high(y, dc);
                    *x = under + mix(over, y, blend);
                }
            }
        }

        let filter = v.pick(P::FILTER);
        self.sweep *= (-3.0 * n as f32 / (v[P::SWEEP_TIME] * rate)).exp();
        if filter > 0 {
            let cut = (v[P::CUT] * (v[P::SWEEP] * 6.0 * self.sweep).exp2()).clamp(25.0, rate * 0.42);
            let tune = Tune::new(cut, v[P::PEAK] * 0.95, rate);
            for (c, buf) in [&mut l, &mut r].into_iter().enumerate() {
                for x in &mut buf[..n] {
                    let o = self.filter[c].tick(*x, &tune);
                    *x = match filter {
                        1 => o.low,
                        2 => o.high,
                        _ => o.low + o.high,
                    };
                }
                self.filter[c].settle();
            }
        }

        // The duck: pushed down on every beat, or by a key that makes no sound itself.
        let amount = v[P::DUCK];
        let mut held_down = 0.0;
        if amount > 0.003 {
            let every = BEAT[v.pick(P::DUCK_RATE).min(3)];
            let per = ctx.beats_per_sample();
            let long = v[P::DUCK_LEN] * rate;
            let bow = 0.4 + 2.6 * v[P::DUCK_BOW];
            let smooth = glide(0.0015, rate);
            for t in 0..n {
                if v.pick(P::DUCK_FROM) == 0 {
                    let beat = ctx.beat + t as f64 * per;
                    if ctx.playing && (beat / every).floor() != (self.beat / every).floor() {
                        self.duck = 1.0;
                    }
                    self.beat = beat;
                }
                self.duck = (self.duck - 1.0 / long).max(0.0);
                self.duck_smooth += (self.duck.powf(bow) - self.duck_smooth) * smooth;
                let g = 1.0 - amount * self.duck_smooth;
                l[t] *= g;
                r[t] *= g;
            }
            held_down = amount * self.duck_smooth;
        }

        for t in 0..n {
            io.l[t] = l[t] * 0.5;
            io.r[t] = r[t] * 0.5;
        }
        self.bus.process(io.l, io.r, v[P::PRESS], 0.0, v[P::LEVEL], rate);

        // One round of the wave for the ring in the window.
        if let Some(note) = self.notes.get(loudest.1) {
            let f = hz(note.now + self.bend + v[P::DROP] * note.drop);
            for t in 0..n {
                let back = (n - 1 - t) as f32 * f * dt;
                let ph = (note.ph[0] - back).rem_euclid(1.0);
                ctx.probe(100 + (ph * 256.0) as usize % 256, io.l[t]);
            }
            ctx.probe(1, f);
            ctx.probe(3, note.drop);
            ctx.probe(5, note.mid * note.env);
            ctx.probe(6, note.to);
        }
        ctx.probe(0, loudest.0);
        ctx.probe(4, held_down);
    }
}
