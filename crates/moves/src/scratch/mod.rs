//! Scratchwright: a turntable that is played by keys. A key is a finished scratch in time with the
//! song, or the record itself. The hand moves the record, the record moves the needle, and the
//! fader cuts: pitch, loudness and treble all follow from how fast the groove passes.

mod face;
mod hands;
mod sounds;
mod vinyl;

use crate::kit::time;
use hands::{CUTS, DRAWN, DROP, Go, NAMES, POINTS, SCRATCHES};
use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use vinyl::Vinyl;
use wright_core::face::{Face, Knob, Surface, Theme};
use wright_core::{Ctx, Def, Engine, Event, Io, ORDER, SLICE, Shared, Spec, Unit, Values, params, shape};
use wright_dsp::osc::sine;
use wright_dsp::{Pole, Rng, corner, db, mix, soft};

pub const KEYS: &[&str] = &["One scratch", "Every key another", "The record itself", "A routine"];
pub const ROUNDS: &[&str] = &["As it is best", "1/32", "1/16", "1/8 T", "1/8", "1/4", "1/2", "1/1", "2 bars"];
const BEATS: [f32; 9] = [0.0, 0.125, 0.25, 1.0 / 3.0, 0.5, 1.0, 2.0, 4.0, 8.0];
pub const TIMES: &[&str] = &["While it is held", "Once", "Twice", "Four times"];
pub const DECKS: &[&str] = &["One record", "One for each key"];
pub const ENDS: &[&str] = &["Fader closes", "Record runs on", "Motor off", "Spins back"];
pub const WHEELS: &[&str] = &["Closes the fader", "Moves the record", "Nothing"];
pub const BENDS: &[&str] = &["Moves the record", "Bends the pitch", "Nothing"];

params! { P {
    "Record" {
        RECORD = Def::pick("record", "Record", vinyl::RECORDS, 0),
        CUE = Def::pct("cue", "Cue", 0.0),
        TUNE = Def::semi("tune", "Tuning", -24.0, 24.0, 0.0),
        PITCH = Def::both("pitch", "Pitch fader", 0.0),
        AROUND = Def::switch("around", "Goes around", false),
        BACKWARDS = Def::switch("backwards", "Backwards", false)
    }
    "Hands" {
        KEY_MODE = Def::pick("keys", "Keys play", KEYS, 0),
        SCRATCH = Def::pick("scratch", "Scratch", NAMES, 0),
        ROUND = Def::pick("round", "One round", ROUNDS, 0),
        REPEAT = Def::pick("times", "How often", TIMES, 0),
        SNAP = Def::switch("snap", "In time", true),
        DECK = Def::pick("decks", "Keys together", DECKS, 0),
        REACH = Def::secs("reach", "Reach", 0.03, 1.2, 0.24),
        QUICK = Def::num("quick", "Speed", 1.0, 4.0, 1.0, Unit::None),
        TIGHT = Def::pct("tight", "Tightness", 0.85),
        TURNS = Def::pct("turns", "Soft turns", 0.35),
        SLIP = Def::pct("slip", "Slip", 0.15),
        HAND = Def::both("hand", "Hand", 0.0)
    }
    "Fader" {
        CUTTING = Def::switch("cutting", "Fader cuts", true),
        FADER = Def::pct("fader", "Fader", 1.0),
        SHARP = Def::pct("sharp", "Sharpness", 0.85),
        BLEED = Def::pct("bleed", "Leaks", 0.0)
    }
    "Motor" {
        START = Def::secs("start", "Spins up in", 0.01, 4.0, 0.01),
        STOP = Def::secs("stop", "Stops in", 0.05, 6.0, 0.8),
        END = Def::pick("end", "After the key", ENDS, 0),
        WOW = Def::pct("wow", "Wow", 0.1)
    }
    "Needle" {
        TONE = Def::both("tone", "Tone", 0.0),
        WEAR = Def::pct("wear", "Wear", 0.1),
        DIRT = Def::pct("dirt", "Overload", 0.1),
        NOISE = Def::db("noise", "Crackle", -60.0, 6.0, -34.0),
        THUMP = Def::pct("thump", "Thump", 0.5)
    }
    "Play" {
        WHEEL = Def::pick("wheel", "Wheel", WHEELS, 0),
        BEND = Def::pick("bender", "Pitch bend", BENDS, 0),
        TOUCH = Def::pct("touch", "Touch", 0.3),
        LEVEL = Def::db("level", "Level", -36.0, 18.0, 0.0)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Scratchwright",
    id: "scratchwright",
    tagline: "A turntable on the keys: finished scratches in time with the song",
    size: (1200.0, 700.0),
    theme: Theme::new(0xd9d6cf, 0xf1eee8, 0x1d1b1a, 0xff4a1c)
        .second(0x2b59ff)
        .dim(0x6d6862)
        .line(0xbdb8ae)
        .glass(0x171615)
        .knob(Knob::Studio, 0x232120)
        .surface(Surface::Sheen)
        .faces(Face::Sans, Face::Poster)
        .round(6.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Deck::new(rate)),
    heavy: Some(heavy),
    face: face::draw,
    ..Spec::BASE
};

fn heavy(what: &[f32; ORDER], shared: &Shared, _: f32) -> Box<dyn Any + Send> {
    Box::new(Some(vinyl::record(what[0].max(0.0) as usize, shared)))
}

/// What the sound and the window tell each other.
pub mod cell {
    /// Place of the needle in seconds of the record, and its speed.
    pub const PLACE: usize = 0;
    pub const SPEED: usize = 1;
    pub const GATE: usize = 2;
    pub const LOUD: usize = 3;
    /// Scratch that is played, -1 is the record itself, -2 the hand of the mouse.
    pub const SCRATCH: usize = 4;
    pub const ROUND: usize = 5;
    pub const ACTIVE: usize = 6;
    pub const LONG: usize = 7;
    pub const STEP: usize = 8;
    /// Counts needles that were dropped.
    pub const DROPS: usize = 9;
    /// From the window: the mouse holds the record, and how far it has taken it in seconds.
    pub const HELD: usize = 32;
    pub const TAKEN: usize = 33;
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Off,
    Scratch,
    Straight,
    Hand,
    /// The motor is off: speed at its beginning.
    Brake(f32),
    /// Runs until the end of the record.
    RunOut,
}

#[derive(Clone, Copy)]
struct Voice {
    mode: Mode,
    key: u8,
    held: bool,
    number: u32,
    vel: f32,
    scratch: usize,
    /// The round that is played now, in beats, and how many are left.
    from: f64,
    to: f64,
    left: u32,
    /// How the hand is off this time: reach and time.
    miss: (f32, f32),
    tune: f32,
    /// Where the hand wants the record, where it is after the slip, and one step before that.
    target: f64,
    /// The place that the last slice went to.
    aim: f64,
    soft: [f64; 2],
    last: f64,
    speed: f32,
    age: f32,
    gate: f32,
    fade: f32,
    fading: f32,
    /// What was heard before a jump, fading.
    hold: f32,
    out: f32,
    fresh: bool,
    zero: f64,
}

const OFF: Voice = Voice {
    mode: Mode::Off,
    key: 0,
    held: false,
    number: 0,
    vel: 1.0,
    scratch: 0,
    from: 0.0,
    to: 1.0,
    left: 0,
    miss: (1.0, 0.0),
    tune: 1.0,
    target: 0.0,
    aim: 0.0,
    soft: [0.0; 2],
    last: 0.0,
    speed: 0.0,
    age: 0.0,
    gate: 0.0,
    fade: 1.0,
    fading: 0.0,
    hold: 0.0,
    out: 0.0,
    fresh: true,
    zero: 0.0,
};

const VOICES: usize = 9;
/// The one of the mouse, of the wheel and of the bender.
const FREE: usize = 8;

struct Deck {
    rate: f32,
    record: Option<Arc<Vinyl>>,
    voices: [Voice; VOICES],
    count: u32,
    newest: usize,
    hand: [f32; POINTS],
    cuts: [f32; CUTS],
    routine: [f32; 8],
    step: usize,
    seen: u32,
    wheel: f32,
    wheel_now: f32,
    bend: f32,
    bend_now: f32,
    /// Seconds since the hand on the wheels did something.
    still: f32,
    held: bool,
    expected: f64,
    turn: f32,
    flutter: f32,
    rng: Rng,
    low: Pole,
    worn: [Pole; 2],
    dc: Pole,
    hiss: Pole,
    click: f32,
    thump: (f32, f32),
    drops: f32,
}

pub const FIRST_ROUTINE: [f32; 8] = [0.0, 0.0, 4.0, 8.0, 7.0, 11.0, 6.0, 13.0];

impl Deck {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            record: None,
            voices: [OFF; VOICES],
            count: 0,
            newest: 0,
            hand: hands::first_hand(),
            cuts: hands::first_fader(),
            routine: FIRST_ROUTINE,
            step: 0,
            seen: u32::MAX,
            wheel: 0.0,
            wheel_now: 0.0,
            bend: 0.0,
            bend_now: 0.0,
            still: 9.0,
            held: false,
            expected: 0.0,
            turn: 0.0,
            flutter: 0.0,
            rng: Rng::new(5),
            low: Pole::default(),
            worn: Default::default(),
            dc: Pole::default(),
            hiss: Pole::default(),
            click: 0.0,
            thump: (0.0, 0.0),
            drops: 0.0,
        }
    }

    fn cue(&self, v: &Values) -> f64 {
        (v[P::CUE] * self.record.as_ref().map_or(1.0, |r| r.seconds()) * 0.98) as f64
    }

    fn follow(&mut self, ctx: &Ctx) {
        let by = ctx.beat - self.expected;
        if by.abs() > 0.05 {
            for x in &mut self.voices {
                x.from += by;
                x.to += by;
            }
        }
        self.expected = ctx.beat;
    }

    /// Puts a voice at the beginning of a round of its scratch.
    fn begin(&mut self, slot: usize, v: &Values, ctx: &Ctx, first: bool) {
        let scratch = self.voices[slot].scratch;
        let beats = match v.pick(P::ROUND) {
            0 => SCRATCHES[scratch].beats,
            k => BEATS[k.min(8)],
        } as f64;
        let loose = 1.0 - v[P::TIGHT];
        let miss = (1.0 + 0.35 * loose * self.rng.both(), 0.05 * loose * self.rng.both());
        let x = &mut self.voices[slot];
        x.miss = miss;
        if first {
            // The first round is stretched, and from then on every round begins on the grid.
            let line = if v.on(P::SNAP) && ctx.playing { beats.min(4.0) } else { 0.0 };
            let now = ctx.beat;
            let near = (now / line.max(1e-9)).round() * line;
            if line > 0.0 && (now - near).abs() < 0.03 {
                (x.from, x.to) = (now, near + beats);
            } else {
                (x.from, x.to) = (now, time::plan(now, beats, line).land);
            }
        } else {
            (x.from, x.to) = (x.to, x.to + beats);
        }
    }

    fn drop_needle(&mut self) {
        self.thump = (1.0, 0.0);
        self.drops = (self.drops + 1.0) % 1024.0;
    }
}

impl Engine for Deck {
    fn event(&mut self, event: Event, v: &Values, ctx: &mut Ctx) {
        self.follow(ctx);
        match event {
            Event::On { key, vel, .. } => {
                let mode = v.pick(P::KEY_MODE);
                let scratch = match mode {
                    0 => Some(v.pick(P::SCRATCH)),
                    1 => (36..36 + NAMES.len()).contains(&(key as usize)).then(|| key as usize - 36),
                    3 => {
                        self.step = 0;
                        Some(self.routine[0] as usize)
                    }
                    _ => None,
                };
                let one = v.pick(P::DECK) == 0;
                if one {
                    self.voices.iter_mut().filter(|x| x.mode != Mode::Off).for_each(|x| x.fading = quick(self.rate, 0.003));
                }
                let slot = (0..FREE)
                    .find(|k| self.voices[*k].mode == Mode::Off)
                    .or_else(|| (0..FREE).min_by_key(|k| (self.voices[*k].fading == 0.0, self.voices[*k].number)))
                    .unwrap_or(0);
                self.count = self.count.wrapping_add(1);
                self.newest = slot;
                let root = if mode == 1 { 72.0 } else { 60.0 };
                let tuned = mode != 1 || scratch.is_none();
                let hold = self.voices[slot].out + self.voices[slot].hold;
                let cue = self.cue(v);
                self.voices[slot] = Voice {
                    mode: if scratch.is_some() { Mode::Scratch } else { Mode::Straight },
                    key,
                    held: true,
                    number: self.count,
                    vel,
                    scratch: scratch.unwrap_or(0).min(DRAWN),
                    left: [u32::MAX, 1, 2, 4][v.pick(P::REPEAT)],
                    tune: if tuned { ((key as f32 - root) / 12.0).exp2() } else { 1.0 },
                    target: cue,
                    soft: [cue; 2],
                    last: cue,
                    zero: cue,
                    hold: if hold.abs() < 2.0 { hold } else { 0.0 },
                    ..OFF
                };
                if scratch.is_some() {
                    self.begin(slot, v, ctx, true);
                    if self.voices[slot].scratch == DROP {
                        self.drop_needle();
                    }
                }
            }
            Event::Off { key, .. } => {
                let end = v.pick(P::END);
                let rate = self.rate;
                for x in self.voices[..FREE].iter_mut().filter(|x| x.mode != Mode::Off && x.held && x.key == key) {
                    x.held = false;
                    // What was asked for a number of times is played to its end.
                    if x.mode == Mode::Scratch && (x.left < 5 || SCRATCHES[x.scratch].once) {
                        continue;
                    }
                    match end {
                        0 => x.fading = quick(rate, 0.012),
                        1 => (x.mode, x.age) = (Mode::RunOut, 0.0),
                        2 => (x.mode, x.age) = (Mode::Brake(x.speed.clamp(-3.0, 3.0)), 0.0),
                        _ => (x.mode, x.age) = (Mode::Brake(-5.0), 0.0),
                    }
                }
            }
            Event::Bend { semis, .. } => {
                self.bend = (semis / 2.0).clamp(-1.0, 1.0);
                self.still = 0.0;
            }
            Event::Cc { cc: 1, value, .. } => {
                self.wheel = value;
                self.still = 0.0;
            }
            Event::Panic => self.voices.iter_mut().for_each(|x| x.fading = quick(self.rate, 0.003)),
            _ => {}
        }
    }

    fn receive(&mut self, mut new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        if let Some(r) = new.downcast_mut::<Option<Arc<Vinyl>>>() {
            std::mem::swap(&mut self.record, r);
            for x in &mut self.voices {
                x.hold += x.out;
                x.fresh = true;
            }
        }
        Some(new)
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let mut what = [0.0; ORDER];
        what[0] = v[P::RECORD];
        ctx.order(what);
        self.follow(ctx);
        let (n, rate) = (io.l.len(), self.rate);
        let dt = n as f32 / rate;
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen {
            let (mut a, mut b, mut c) = (hands::first_hand(), hands::first_fader(), FIRST_ROUTINE);
            if ctx.shared.copy("hand", &mut a) && ctx.shared.copy("fader", &mut b) && ctx.shared.copy("routine", &mut c) {
                (self.hand, self.cuts, self.seen) = (a, b, changed);
                self.routine = c.map(|x| x.clamp(0.0, DRAWN as f32));
            }
        }
        // The hands that belong to no key.
        self.wheel_now += (self.wheel - self.wheel_now) * 0.10;
        self.bend_now += (self.bend - self.bend_now) * 0.10;
        self.still += dt;
        let held = ctx.shared.probe[cell::HELD].get() > 0.5;
        let taken = ctx.shared.probe[cell::TAKEN].get();
        let (by_wheel, by_bend) = (v.pick(P::WHEEL) == 1, v.pick(P::BEND) == 0);
        let push = v[P::HAND] * 0.6 + if by_wheel { self.wheel_now * 0.6 } else { 0.0 } + if by_bend { self.bend_now * 0.3 } else { 0.0 };
        let moved = self.still < 0.6 && (by_wheel || by_bend);
        if (held && !self.held) || (moved && self.voices.iter().all(|x| x.mode == Mode::Off)) {
            let old = self.voices[self.newest];
            let at = if old.mode == Mode::Off { self.cue(v) } else { old.last };
            if held {
                self.voices[..FREE].iter_mut().for_each(|x| x.fading = quick(rate, 0.004));
            }
            self.voices[FREE] = Voice {
                mode: Mode::Hand,
                vel: 1.0,
                target: at,
                soft: [at; 2],
                last: at,
                zero: at - if held { taken } else { push } as f64,
                ..OFF
            };
            self.count = self.count.wrapping_add(1);
            self.voices[FREE].number = self.count;
        }
        let hand = &mut self.voices[FREE];
        if hand.mode == Mode::Hand && !held && (self.held || !moved) && hand.fading == 0.0 {
            hand.fading = quick(rate, 0.05);
        }
        self.held = held;

        self.turn = (self.turn + dt * 0.5556).fract();
        self.flutter += (self.rng.both() - self.flutter) * 0.05;
        let wow = v[P::WOW] * v[P::WOW] * (0.10 * sine(self.turn) + 0.05 * self.flutter);
        let slow = 0.0007 * (45.0 * v[P::SLIP]).max(0.6);
        let slip = 1.0 - (-1.0 / (slow * rate)).exp();
        let sharp = 1.0 - (-1.0 / ((0.00035 + 0.022 * (1.0 - v[P::SHARP]).powi(2)) * rate)).exp();
        let fader = {
            let x = v[P::FADER] * if v.pick(P::WHEEL) == 0 { 1.0 - self.wheel_now } else { 1.0 };
            // A sharp fader is open as soon as it moves.
            (x * mix(1.0, 9.0, v[P::SHARP])).clamp(0.0, 1.0)
        };
        let bend = if v.pick(P::BEND) == 1 { (self.bend_now / 6.0).exp2() } else { 1.0 };
        let motor = (1.0 + 0.5 * v[P::PITCH]) * (v[P::TUNE] / 12.0).exp2() * bend;
        let mut sum = [0f32; SLICE];
        let mut passing = 0f32;
        let per = ctx.beats_per_sample();
        let end = ctx.beat + per * n as f64;
        let forward = if v.on(P::BACKWARDS) { -1.0 } else { 1.0f64 };
        let record = self.record.clone();
        for slot in 0..VOICES {
            if self.voices[slot].mode == Mode::Off {
                continue;
            }
            let Some(record) = &record else {
                break;
            };
            let mut open = true;
            let mut around = v.on(P::AROUND);
            let mut jumped = false;
            if self.voices[slot].mode == Mode::Scratch {
                if end >= self.voices[slot].to {
                    // The next round, or something else.
                    let x = &mut self.voices[slot];
                    x.left = x.left.saturating_sub((x.left < 5) as u32);
                    let s = &SCRATCHES[x.scratch];
                    if s.once || x.left == 0 {
                        let runs = matches!(s.hand.last(), Some((_, Go::Speed(_, b, _))) if *b > 0.5);
                        if s.once && runs && x.held {
                            x.mode = Mode::Straight;
                            x.age = 60.0;
                        } else if x.fading == 0.0 {
                            x.fading = quick(rate, 0.006);
                            x.to = f64::MAX;
                        }
                    } else {
                        if v.pick(P::KEY_MODE) == 3 {
                            self.step = (self.step + 1) % 8;
                            self.voices[slot].scratch = self.routine[self.step] as usize;
                        }
                        self.begin(slot, v, ctx, false);
                        if self.voices[slot].scratch == DROP {
                            self.drop_needle();
                        }
                    }
                }
            }
            let x = &mut self.voices[slot];
            match x.mode {
                Mode::Scratch if x.to < f64::MAX => {
                    let long = (x.to - x.from).max(1e-6);
                    let u = ((end - x.from) / long).clamp(0.0, 1.0) as f32;
                    let u = (u + x.miss.1 * sine(u)).clamp(0.0, 1.0);
                    let reach = v[P::REACH] * x.miss.0 * x.tune * motor;
                    let seconds = (long * 60.0 / ctx.tempo as f64) as f32;
                    let own = v[P::QUICK];
                    let at = hands::place(x.scratch, u, own, v[P::TURNS], seconds * x.tune * motor, reach, &self.hand);
                    let at = x.zero + forward * (at * reach) as f64;
                    // Farther than any hand gets in so short a time: the needle was lifted.
                    jumped = (at - x.target).abs() > 0.03;
                    x.target = at;
                    open = !v.on(P::CUTTING) || hands::is_open(x.scratch, u, &self.cuts);
                    around |= SCRATCHES[x.scratch].hand.iter().any(|h| matches!(h.1, Go::Speed(..)));
                    if slot == self.newest {
                        ctx.probe(cell::ROUND, u);
                    }
                }
                Mode::Straight | Mode::RunOut => {
                    x.age += dt;
                    let up = (x.age / v[P::START].max(0.011)).min(1.0);
                    let up = if v[P::START] < 0.012 || x.mode == Mode::RunOut { 1.0 } else { up };
                    x.target += forward * (up * x.tune * motor * dt) as f64;
                    if x.mode == Mode::RunOut && around && x.age > 8.0 && x.fading == 0.0 {
                        x.fading = quick(rate, 0.05);
                    }
                }
                Mode::Brake(speed) => {
                    x.age += dt;
                    let t = x.age / v[P::STOP];
                    x.target += (speed * (1.0 - t).max(0.0).powf(1.2) * dt) as f64;
                    around |= speed < 0.0;
                    if t >= 1.0 && x.fading == 0.0 {
                        x.fading = quick(rate, 0.01);
                    }
                }
                Mode::Hand => x.target = x.zero + if held { taken } else { push } as f64,
                _ => {}
            }
            let place =
                x.target + if x.mode == Mode::Hand { 0.0 } else { push as f64 } + (wow * sine(self.turn * 0.31 + 0.2)) as f64 * 0.12;
            if jumped || x.fresh {
                x.hold += if x.fresh { 0.0 } else { x.out };
                x.aim = place;
                x.soft = [place; 2];
                x.last = place;
                x.fresh = false;
            }
            if !around
                && matches!(x.mode, Mode::Straight | Mode::RunOut)
                && !(-0.01..=record.seconds() as f64 + 0.01).contains(&x.last)
                && x.fading == 0.0
            {
                x.fading = quick(rate, 0.01);
            }
            let loud = mix(1.0, x.vel.powf(1.3) * 1.25, v[P::TOUCH]);
            let want = if open { 1.0 } else { v[P::BLEED] * 0.5 } * fader;
            // The hand is there at the end of the slice; until then it goes straight.
            let step = (place - x.aim) / n as f64;
            let mut to = x.aim;
            // How fast the needle was at the end of the last slice chooses the copy of the record.
            let fast = x.speed.abs() * vinyl::RATE / rate;
            let still = slip as f64;
            let hold = (-1.0 / (0.0015 * rate)).exp();
            let mut speed = x.speed;
            for s in &mut sum[..n] {
                to += step;
                x.soft[0] += (to - x.soft[0]) * still;
                x.soft[1] += (x.soft[0] - x.soft[1]) * still;
                let at = x.soft[1];
                let now = ((at - x.last) * rate as f64) as f32;
                x.last = at;
                speed += (now - speed) * 0.12;
                x.gate += (want - x.gate) * sharp;
                // The needle feels speed: a slow record is a quiet one.
                let force = speed.abs().min(2.2).sqrt();
                x.out = record.read(at, fast, around) * force * x.gate;
                x.hold *= hold;
                if x.fading > 0.0 {
                    x.fade *= x.fading;
                }
                *s += (x.out + x.hold) * x.fade * loud;
            }
            x.speed = speed;
            x.aim = place;
            passing += speed.abs().min(2.0) * x.gate * x.fade;
            if x.fade < 1e-3 {
                x.mode = Mode::Off;
                x.out = 0.0;
            }
            if slot == self.newest || (slot == FREE && held) {
                ctx.probe(cell::PLACE, x.last as f32);
                ctx.probe(cell::SPEED, if x.mode == Mode::Off { 0.0 } else { speed });
                ctx.probe(cell::GATE, x.gate);
                ctx.probe(
                    cell::SCRATCH,
                    match x.mode {
                        Mode::Scratch => x.scratch as f32,
                        Mode::Hand => -2.0,
                        _ => -1.0,
                    },
                );
            }
        }
        self.expected = end;
        let busy = self.voices.iter().any(|x| x.mode != Mode::Off);
        ctx.probe(cell::ACTIVE, busy as u8 as f32);
        ctx.probe(cell::STEP, self.step as f32);
        ctx.probe(cell::DROPS, self.drops);
        ctx.probe(cell::LONG, record.as_ref().map_or(1.0, |r| r.seconds()));
        if !busy && self.thump.0 < 1e-4 {
            ctx.probe(cell::LOUD, 0.0);
            ctx.probe(cell::SPEED, 0.0);
            return;
        }

        // What the needle adds, and what it is made of.
        let noise = if v[P::NOISE] <= -59.5 { 0.0 } else { db(v[P::NOISE]) } * passing.min(2.0);
        let wear = v[P::WEAR];
        let often = passing.min(2.0) * (3.0 + 60.0 * wear * wear) / rate;
        let (split, top) = (corner(650.0, rate), corner(mix(17_000.0, 3200.0, wear.sqrt()).min(rate * 0.45), rate));
        let (gl, gh) = (db(-5.0 * v[P::TONE]), db(6.0 * v[P::TONE]));
        let (dirt, level) = (v[P::DIRT], db(v[P::LEVEL]) * 0.62);
        let (dc, brush) = (corner(24.0, rate), corner(5000.0, rate));
        let fall = (-1.0 / (0.00025 * rate)).exp();
        let sink = (-1.0 / (0.045 * rate)).exp();
        let mut most = 0f32;
        for k in 0..n {
            let mut y = sum[k];
            if noise > 0.0 {
                let r = self.rng.both();
                self.click *= fall;
                if self.rng.unit() < often {
                    self.click = self.rng.both() * (1.0 + 5.0 * self.rng.unit().powi(4));
                }
                y += noise * (0.35 * self.hiss.low(r, brush) + 0.9 * self.click);
            }
            if self.thump.0 > 1e-4 {
                self.thump.0 *= sink;
                self.thump.1 += (46.0 + 60.0 * self.thump.0) / rate;
                y += v[P::THUMP] * self.thump.0 * (0.9 * sine(self.thump.1) + 0.25 * self.rng.both() * self.thump.0.powi(6));
            }
            let y = if dirt > 0.005 { shape(1, y * (1.0 + dirt), dirt) } else { y };
            let low = self.low.low(y, split);
            let y = low * gl + (y - low) * gh;
            let y = self.worn[0].low(y, top);
            let y = self.worn[1].low(y, top);
            let y = soft(self.dc.high(y, dc) * level);
            most = most.max(y.abs());
            io.l[k] += y;
            io.r[k] += y;
        }
        ctx.probe(cell::LOUD, most);
    }
}

/// The part that is left after each sample if something goes away in so many seconds.
fn quick(rate: f32, seconds: f32) -> f32 {
    (-4.0 / (seconds * rate)).exp()
}

#[cfg(test)]
pub use vinyl::slim;

/// Where the fader of a scratch is closed, for the tests.
#[cfg(test)]
pub fn cuts_of(scratch: usize) -> Vec<(f32, f32)> {
    SCRATCHES[scratch].shut.to_vec()
}
