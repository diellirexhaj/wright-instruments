//! Echowright: echoes from machines of every age. Two pairs of lines feed each other, so that
//! repeats can swing; a third way reads one long line with up to sixteen heads.

mod face;
mod sounds;
pub(crate) mod stage;
pub mod styles;
#[cfg(test)]
mod tests;

use crate::eq::{Band, HIGH_CUT, LOW_CUT};
use crate::kit::{Blur, Drift, Duck, Ring, balance, seconds};
use stage::Stage;
use std::sync::atomic::Ordering::Relaxed;
use styles::{STYLES, Works};
use wright_core::common::SYNC;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Family, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::analyse::{Analyser, BANDS as SHOWN};
use wright_dsp::grain::Shift;
use wright_dsp::osc::sine;
use wright_dsp::store::{Later, Reach};
use wright_dsp::{Pole, Rng, corner, db, glide, mix, to_db};

pub const MODES: &[&str] = &["Single", "Dual", "Ping-pong", "Pattern"];
pub const SHAPES: &[&str] = &["Sine", "Triangle", "Chance"];

params! { P {
    "Time" {
        MODE = Def::pick("mode", "Mode", MODES, 0),
        TIME = Def::secs("time", "Time", 0.001, 5.0, 0.36),
        SYNC1 = Def::pick("sync", "Beat", SYNC, 5),
        TIME2 = Def::secs("time2", "Right time", 0.001, 5.0, 0.24),
        SYNC2 = Def::pick("sync2", "Right beat", SYNC, 8),
        OFFSET = Def::num("offset", "Right later", -0.06, 0.06, 0.0, Unit::Seconds),
        FEEDBACK = Def::num("feedback", "Repeats", 0.0, 1.25, 0.42, Unit::Percent),
        CROSS = Def::pct("cross", "Cross over", 0.0),
        CHANGE = Def::pick("change", "New time", &["Glides", "Fades"], 0)
    }
    "Groove" {
        SWING = Def::both("swing", "Swing", 0.0),
        FEEL = Def::num("feel", "Rush or drag", -0.06, 0.06, 0.0, Unit::Seconds),
        ACCENT = Def::both("accent", "Accent", 0.0),
        PAT_TIME = Def::secs("pat_time", "Pattern length", 0.1, 8.0, 2.0),
        PAT_SYNC = Def::pick("pat_sync", "Pattern beat", SYNC, 3),
        PAT_BACK = Def::pick("pat_back", "Comes back from", &["End", "Heads"], 0)
    }
    "Machine" {
        STYLE = Def::pick("style", "Machine", styles::NAMES, 0),
        DRIVE = Def::pct("drive_in", "Drive", 0.1),
        AGE = Def::num("age", "Wear", 0.0, 2.0, 1.0, Unit::Percent),
        HISS = Def::pct("hiss", "Hiss", 0.0),
        WOW = Def::cents("wow", "Wow", 0.0, 100.0, 0.0),
        WOW_RATE = Def::hz("wow_rate", "Wow speed", 0.1, 4.0, 0.8),
        FLUTTER = Def::cents("flutter", "Flutter", 0.0, 50.0, 0.0)
    }
    "Tone" {
        LOW = Def::hz("low_cut", "Low cut", 20.0, 2000.0, 20.0),
        HIGH = Def::hz("high_cut", "High cut", 200.0, 20_000.0, 20_000.0),
        EDGE = Def::num("edge", "Resonance", 0.5, 8.0, 0.7, Unit::None).curved(Curve::Log),
        FILTER_AT = Def::pick("filter_at", "Filters", &["Every round", "Once"], 0)
    }
    "Motion" {
        MOD = Def::num("mod_ms", "Movement", 0.0, 0.02, 0.0, Unit::Seconds).curved(Curve::Square),
        MOD_RATE = Def::hz("mod_rate", "Speed", 0.02, 12.0, 0.6),
        MOD_SYNC = Def::pick("mod_sync", "Speed in beats", SYNC, 0),
        MOD_SHAPE = Def::pick("mod_shape", "Shape", SHAPES, 0),
        MOD_PHASE = Def::num("mod_phase", "Left to right", 0.0, 180.0, 90.0, Unit::Degrees)
    }
    "Loop" {
        PITCH = Def::semi("pitch", "Pitch", -24.0, 24.0, 0.0),
        DETUNE = Def::cents("detune", "Apart", 0.0, 50.0, 0.0),
        DIFFUSE = Def::pct("diffuse", "Diffusion", 0.0),
        DIFFUSE_SIZE = Def::pct("diffuse_size", "Cloud size", 0.4),
        BACKWARDS = Def::pick("backwards", "Backwards", &["Off", "Every echo", "Every other"], 0),
        DYNAMICS = Def::both("dynamics", "Dynamics", 0.0),
        FREEZE = Def::switch("freeze", "Freeze", false)
    }
    "Output" {
        DUCK = Def::num("duck", "Ducking", 0.0, 30.0, 0.0, Unit::Db),
        DUCK_AT = Def::db("duck_at", "Ducking from", -50.0, 0.0, -30.0),
        DUCK_TIME = Def::secs("duck_time", "Ducking release", 0.03, 2.0, 0.25),
        DUCK_SIDE = Def::switch("duck_side", "Duck from second input", false),
        SPREAD = Def::num("spread", "Width", 0.0, 2.0, 1.0, Unit::Percent),
        LEVEL = Def::db("echo_level", "Echo level", -24.0, 12.0, 0.0),
        MIX = Def::pct("wet", "Mix", 0.3)
    }
} }

pub const TAPS: usize = 16;
/// Place in the pattern, level, pan and tone of each head.
pub const FIELDS: usize = 4;
pub const TABLE: &str = "taps";
/// The longest delay in seconds; backwards needs twice the time.
const LONGEST: f32 = 10.2;

pub const SPEC: Spec = Spec {
    name: "Echowright",
    id: "echowright",
    tagline: "Echoes from tape, oil, buckets, bits and radios",
    family: Family::Effect,
    side: true,
    size: (1100.0, 600.0),
    theme: Theme::new(0x35503f, 0x3f5f4b, 0xf3ead2, 0xe8a33d)
        .second(0xd2553a)
        .dim(0xb3bfa6)
        .line(0x213529)
        .glass(0x17201a)
        .knob(Knob::Chicken, 0xefe3c4)
        .surface(Surface::Flat)
        .faces(Face::Sans, Face::Round)
        .round(5.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Echo::new(rate)),
    face: face::draw,
    ..Spec::BASE
};

/// A place on the tape where it is read. Follows its goal like a head that is moved, or fades
/// from the old place to the new one.
#[derive(Clone, Copy, Debug)]
struct Head {
    now: f32,
    old: f32,
    fade: f32,
    /// For reading backwards: samples since the current piece began.
    turn: f32,
}

/// Where a head reads during one slice.
#[derive(Clone, Copy, Debug)]
struct Plan {
    main: (f32, f32),
    other: (f32, f32),
    /// Part of `other` at the start and at the end.
    share: (f32, f32),
}

impl Head {
    const NEW: Head = Head { now: 0.0, old: 0.0, fade: 1.0, turn: 0.0 };

    fn plan(&mut self, goal: f32, n: usize, rate: f32, fades: bool, back: bool) -> Plan {
        let least = SLICE as f32 + 8.0;
        let goal = goal.max(least);
        if self.now == 0.0 {
            self.now = goal;
        }
        if back {
            let long = goal.min(LONGEST * 0.47 * rate).max(4.0 * least);
            let edge = (0.015 * rate).min(long * 0.2);
            let span = n as f32;
            if self.turn >= long {
                self.turn = 0.0;
            }
            let t = self.turn;
            self.turn += span;
            self.now = goal;
            let at = |t: f32| least + 2.0 * t;
            return Plan {
                main: (at(t), at(t + span)),
                other: (at(t + long), at(t + long + span)),
                share: ((1.0 - t / edge).clamp(0.0, 1.0), (1.0 - (t + span) / edge).clamp(0.0, 1.0)),
            };
        }
        let from = self.now;
        if fades {
            if self.fade >= 1.0 && (goal - self.now).abs() > 0.5 {
                self.old = self.now;
                self.now = goal;
                self.fade = 0.0;
            } else if self.fade >= 1.0 {
                self.now = goal;
            }
        } else {
            // The motor and the reels need a moment.
            let pull = (goal - self.now) * glide(0.09, rate / n as f32);
            let most = 0.75 * n as f32;
            self.now += pull.clamp(-most, most);
            if (goal - self.now).abs() < 0.02 {
                self.now = goal;
            }
        }
        if self.fade < 1.0 {
            let share = 1.0 - self.fade;
            self.fade = (self.fade + n as f32 / (0.03 * rate)).min(1.0);
            return Plan { main: (self.now, self.now), other: (self.old, self.old), share: (share, 1.0 - self.fade) };
        }
        Plan { main: (from, self.now), other: (0.0, 0.0), share: (0.0, 0.0) }
    }
}

impl Plan {
    /// Adds what the head hears. `more` moves the head, `sway` is the unsteady motor.
    fn read(&self, ring: Option<&Ring>, more: f32, sway: (f32, f32), gain: f32, out: &mut [f32]) {
        let Some(ring) = ring else { return };
        let n = out.len();
        let least = n as f32 + 6.0;
        let most = ring.longest() as f32 - 8.0;
        let mut a = [0f32; SLICE];
        let place = |p: (f32, f32)| ((p.0 + more + sway.0).clamp(least, most), (p.1 + more + sway.1).clamp(least, most));
        let (from, to) = place(self.main);
        ring.bend(from, to, &mut a[..n]);
        if self.share.0 > 0.0 {
            let mut b = [0f32; SLICE];
            let (from, to) = place(self.other);
            ring.bend(from, to, &mut b[..n]);
            for i in 0..n {
                a[i] = mix(a[i], b[i], mix(self.share.0, self.share.1, i as f32 / n as f32));
            }
        }
        for (o, x) in out.iter_mut().zip(a) {
            *o += x * gain;
        }
    }
}

struct Pair {
    ring: Reach<[Ring; 2]>,
    heads: [Head; 2],
    stage: Stage,
    shift: Later<[Shift; 2]>,
    shifts: bool,
    blur: [[Blur; 3]; 2],
    blurs: bool,
    filter: [Band; 2],
    level: f32,
    dynamic: f32,
    limit: (f32, f32),
}

/// What the loop does on every round, for this slice.
struct Round<'a> {
    style: &'a styles::Style,
    drive: f32,
    age: f32,
    ratio: [f32; 2],
    smear: f32,
    cloud: f32,
    low: f32,
    high: f32,
    edge: f32,
    dynamics: f32,
    rate: f32,
}

/// Window of the pitch shifter in milliseconds.
const WINDOW: f32 = 58.0;

impl Pair {
    fn new(rate: f32, seed: u32) -> Self {
        let blur = || [0; 3].map(|_| Blur::new((0.12 * rate) as usize));
        Self {
            ring: Reach::new((LONGEST * rate) as usize),
            heads: [Head::NEW; 2],
            stage: Stage::new(seed),
            shift: Later::new(move |_| [Shift::new(rate, WINDOW), Shift::new(rate, WINDOW)]),
            shifts: false,
            blur: [blur(), blur()],
            blurs: false,
            filter: Default::default(),
            level: 0.0,
            dynamic: 1.0,
            limit: (0.0, 1.0),
        }
    }

    fn clear(&mut self) {
        self.ring.clear();
        self.blur.iter_mut().flatten().for_each(Blur::clear);
        self.shift.get().into_iter().flatten().for_each(Shift::clear);
    }

    fn round(&mut self, y: &mut [[f32; SLICE]; 2], n: usize, s: &Round) {
        let per = s.rate / n as f32;
        let shifts = s.ratio.iter().any(|x| (x - 1.0).abs() > 1e-5);
        if shifts {
            for (x, (shift, ratio)) in y.iter_mut().zip(self.shift.get().into_iter().flatten().zip(s.ratio)) {
                for v in &mut x[..n] {
                    *v = shift.tick(*v, ratio);
                }
            }
        } else if self.shifts {
            self.shift.get().into_iter().flatten().for_each(Shift::clear);
        }
        self.shifts = shifts;
        let [a, b] = y;
        let (a, b) = (&mut a[..n], &mut b[..n]);
        self.stage.run(s.style, s.drive, s.age, a, b, s.rate);
        if s.low > 21.0 {
            self.filter[0].tune(LOW_CUT, s.low, 0.0, s.edge, s.rate);
            self.filter[0].run(a, b);
        }
        if s.high < 19_500.0 {
            self.filter[1].tune(HIGH_CUT, s.high, 0.0, s.edge, s.rate);
            self.filter[1].run(a, b);
        }
        if s.edge > 0.72 && (s.low > 21.0 || s.high < 19_500.0) {
            // The peak of a sharp filter would make the loop grow; a little of it is left.
            let g = (0.72 / s.edge).powf(0.9);
            a.iter_mut().chain(b.iter_mut()).for_each(|x| *x *= g);
        }
        if s.smear > 0.01 {
            let fresh = !std::mem::replace(&mut self.blurs, true);
            let g = (0.62 * s.smear).min(0.72);
            for (ear, x) in [&mut *a, &mut *b].into_iter().enumerate() {
                for (k, blur) in self.blur[ear].iter_mut().enumerate() {
                    blur.len.goal = blur_len(s.cloud, ear, k, s.rate);
                    if fresh {
                        blur.clear();
                        blur.len.now = blur.len.goal;
                    }
                    blur.run(x, g, (0.0, 0.0));
                }
            }
        } else {
            self.blurs = false;
        }
        // Dynamics: to the right it lifts quiet echoes, to the left it lets them fall.
        let peak = a.iter().chain(b.iter()).fold(0f32, |m, x| m.max(x.abs()));
        self.level += (peak - self.level) * if peak > self.level { glide(0.004, per) } else { glide(0.12, per) };
        if s.dynamics.abs() > 0.005 || self.dynamic != 1.0 {
            let loud = to_db(self.level).clamp(-80.0, 0.0);
            let goal = if s.dynamics > 0.0 {
                db((-12.0 - loud).clamp(-12.0, 20.0) * 0.55 * s.dynamics)
            } else {
                db((loud + 14.0).clamp(-40.0, 0.0) * -1.5 * s.dynamics)
            };
            let from = self.dynamic;
            self.dynamic += (goal - self.dynamic) * glide(0.02, per);
            if s.dynamics.abs() <= 0.005 && (self.dynamic - 1.0).abs() < 1e-3 {
                self.dynamic = 1.0;
            }
            for i in 0..n {
                let g = mix(from, self.dynamic, i as f32 / n as f32);
                a[i] *= g;
                b[i] *= g;
            }
        }
    }

    /// Writes the next round. A limiter keeps a loop above 100 % at a steady level.
    fn write(&mut self, x: &mut [[f32; SLICE]; 2], n: usize, rate: f32) {
        let peak = x.iter().flat_map(|c| &c[..n]).fold(0f32, |m, v| m.max(v.abs()));
        self.limit.0 = peak.max(self.limit.0 * (1.0 - glide(0.12, rate / n as f32)));
        let from = self.limit.1;
        self.limit.1 = (0.8 / self.limit.0.max(1e-6)).min(1.0);
        let mut rings = self.ring.get().map(|r| r.iter_mut());
        for c in x.iter_mut() {
            if from < 1.0 || self.limit.1 < 1.0 {
                for (i, v) in c[..n].iter_mut().enumerate() {
                    *v *= mix(from, self.limit.1, i as f32 / n as f32);
                }
            }
            if let Some(ring) = rings.as_mut().and_then(Iterator::next) {
                ring.push(&c[..n]);
            }
        }
    }
}

/// Length of a smear in samples.
fn blur_len(cloud: f32, ear: usize, k: usize, rate: f32) -> f32 {
    let ms = (6.0 + 74.0 * cloud * cloud) * [1.0, 0.61, 0.37][k] * if ear == 0 { 1.0 } else { 1.07 };
    (ms * rate / 1000.0).round().max(SLICE as f32 + 8.0)
}

/// Unsteady speed: phases of the slow and the fast part.
struct Motor {
    own: f32,
    wow: f32,
    flutter: f32,
    lfo: f32,
    chance: [Drift; 3],
    last: [f32; 2],
}

struct Echo {
    rate: f32,
    inlet: Reach<[Ring; 2]>,
    pairs: [Pair; 2],
    taps: [Head; TAPS],
    tap_level: [[f32; 2]; TAPS],
    tap_tone: [[Pole; 2]; TAPS],
    table: [f32; TAPS * FIELDS],
    first: [f32; TAPS * FIELDS],
    changed: u32,
    motor: Motor,
    style: usize,
    swap: f32,
    frozen: f32,
    once: [Band; 2],
    noise: Rng,
    noise_tone: [Pole; 2],
    duck: Duck,
    wet: (f32, f32),
    input: f32,
    quiet: usize,
    seen: Later<Analyser>,
    mark: (f32, usize, f32),
}

/// Samples that a speed deviation of `cents` at `freq` moves the head to each side.
fn swing_of(cents: f32, freq: f32, rate: f32) -> f32 {
    ((cents / 1200.0).exp2() - 1.0) / (std::f32::consts::TAU * freq) * rate
}

/// Place of a head after swing: every second sixteenth of a bar comes later.
pub fn swung(place: f32, swing: f32) -> f32 {
    let x = place * 8.0;
    let (whole, part) = (x.floor(), x.fract());
    let middle = 0.5 + 0.25 * swing;
    let part = if part < 0.5 { part * 2.0 * middle } else { middle + (part - 0.5) * 2.0 * (1.0 - middle) };
    (whole + part) / 8.0
}

/// The heads that a new pattern starts with.
pub fn first_taps() -> Vec<f32> {
    let mut t = vec![0.0; TAPS * FIELDS];
    for (k, (at, level, pan)) in
        [(0.1875, 0.9, -0.6), (0.375, 0.7, 0.6), (0.5, 0.8, -0.2), (0.6875, 0.6, 0.8), (0.875, 0.5, -0.8), (1.0, 0.6, 0.0)]
            .into_iter()
            .enumerate()
    {
        t[k * FIELDS..k * FIELDS + 3].copy_from_slice(&[at, level, pan]);
    }
    t
}

impl Echo {
    fn new(rate: f32) -> Self {
        let mut table = [0.0; TAPS * FIELDS];
        table.copy_from_slice(&first_taps());
        Self {
            rate,
            inlet: Reach::new((LONGEST * rate) as usize),
            pairs: [Pair::new(rate, 3), Pair::new(rate, 8)],
            taps: [Head::NEW; TAPS],
            tap_level: [[0.0; 2]; TAPS],
            tap_tone: Default::default(),
            table,
            first: table,
            changed: u32::MAX,
            motor: Motor {
                own: 0.0,
                wow: 0.0,
                flutter: 0.0,
                lfo: 0.0,
                chance: [Drift::new(11), Drift::new(12), Drift::new(13)],
                last: [0.0; 2],
            },
            style: usize::MAX,
            swap: 1.0,
            frozen: 0.0,
            once: Default::default(),
            noise: Rng::new(77),
            noise_tone: Default::default(),
            duck: Duck::default(),
            wet: (0.0, 0.3),
            input: 0.0,
            quiet: usize::MAX / 2,
            seen: Later::new(move |_| Analyser::new(rate)),
            mark: (0.0, 0, 0.0),
        }
    }

    fn clear(&mut self) {
        self.inlet.clear();
        self.pairs.iter_mut().for_each(Pair::clear);
    }

    /// Gives every part the memory that this setting needs, also while nothing comes in, so that it
    /// is there when the music begins. `next` is the style that is about to come.
    fn fit(&mut self, v: &Values, next: usize, tempo: f32) {
        let rate = self.rate;
        let styles = [&STYLES[self.style], &STYLES[next]];
        let mode = v.pick(P::MODE);
        let goal = if mode < 3 {
            let one = seconds(v[P::TIME], v.pick(P::SYNC1), tempo);
            let two = if mode == 1 { seconds(v[P::TIME2], v.pick(P::SYNC2), tempo) } else { one };
            let later = if mode == 1 { 0.0 } else { v[P::OFFSET].abs() };
            one.max(two) * (1.0 + 0.5 * v[P::SWING].abs()) + later
        } else {
            seconds(v[P::PAT_TIME], v.pick(P::PAT_SYNC), tempo)
        };
        let goal = goal.min(LONGEST - 0.1) * rate;
        let used = [2, 2, 1].get(mode).copied().unwrap_or(0);
        let old = |h: &Head| h.now.max(if h.fade < 1.0 { h.old } else { 0.0 });
        let heads = self.pairs[..used].iter().flat_map(|p| &p.heads).chain(self.taps.iter().filter(|_| used == 0));
        let mut far = heads.fold(goal, |m, h| m.max(old(h)));
        if v.pick(P::BACKWARDS) > 0 || styles.iter().any(|s| s.works == Works::Mirror) {
            // Such a head runs away from the present at twice the speed.
            far = far.max(2.0 * (goal.min(0.47 * LONGEST * rate) + 0.015 * rate) + 10.0 * SLICE as f32);
        }
        let age = v[P::AGE];
        let sway = styles
            .iter()
            .fold(0f32, |m, s| m.max(1.4 * swing_of(s.wow * age, s.turn, rate) + swing_of(s.flutter * age + v[P::FLUTTER], 8.7, rate)))
            + swing_of(v[P::WOW], v[P::WOW_RATE], rate)
            + v[P::MOD] * rate;
        // A little more, so that a longer one is there before a head gets that far.
        let far = (far + sway) as usize + 1000;
        self.inlet.need(far + (v[P::FEEL].max(0.0) * rate) as usize);
        let shifts = [-1.0, 1.0].iter().any(|k| (v[P::PITCH] + k * v[P::DETUNE] / 100.0).abs() > 1e-4);
        let smear = styles.iter().fold(0f32, |m, s| m.max(s.smear)) + 1.25 * v[P::DIFFUSE] > 0.01;
        for (k, pair) in self.pairs.iter_mut().enumerate() {
            // With a pattern the second one only works on what the first one holds.
            if k == 0 || used == 2 {
                pair.ring.need(far);
            } else {
                pair.ring.rest()
            }
            let works = k == 0 || used == 2 || used == 0 && (v.pick(P::PAT_BACK) != 1 || v.on(P::FREEZE) || self.frozen > 0.0);
            if works && shifts {
                pair.shift.need(1);
            } else {
                pair.shift.rest()
            }
            for (ear, blurs) in pair.blur.iter_mut().enumerate() {
                for (j, blur) in blurs.iter_mut().enumerate() {
                    if works && smear { blur.keep(blur_len(v[P::DIFFUSE_SIZE], ear, j, rate)) } else { blur.rest() }
                }
            }
        }
    }

    /// Moves the motor on and says how far both heads are off, at the start and at the end.
    fn sway(&mut self, v: &Values, s: &styles::Style, age: f32, tempo: f32, n: usize) -> [(f32, f32); 2] {
        let rate = self.rate;
        let now = n as f32 / rate;
        let m = &mut self.motor;
        let on = |p: &mut f32, f: f32| {
            *p = (*p + f * now).fract();
            sine(*p)
        };
        let speed = v[P::WOW_RATE];
        let mut off = 0.0;
        let chance = m.chance[2].step(s.turn * 0.8 * now);
        off += swing_of(s.wow * age, s.turn, rate) * (0.8 * on(&mut m.own, s.turn) + 0.6 * chance);
        off += swing_of(v[P::WOW], speed, rate) * on(&mut m.wow, speed);
        off += swing_of(s.flutter * age + v[P::FLUTTER], 8.7, rate) * on(&mut m.flutter, 8.7);
        let depth = v[P::MOD] * rate;
        let beats = seconds(0.0, v.pick(P::MOD_SYNC), tempo);
        let f = if beats > 0.0 { 1.0 / beats } else { v[P::MOD_RATE] };
        m.lfo = (m.lfo + f * now).fract();
        let mut new = [off; 2];
        for (ear, x) in new.iter_mut().enumerate() {
            let p = (m.lfo + ear as f32 * v[P::MOD_PHASE] / 360.0).fract();
            let chance = m.chance[ear].step(2.0 * f * now);
            *x += depth
                * match v.pick(P::MOD_SHAPE) {
                    0 => sine(p),
                    1 => 4.0 * (p - 0.5).abs() - 1.0,
                    _ => chance,
                };
        }
        let old = std::mem::replace(&mut m.last, new);
        [(old[0], new[0]), (old[1], new[1])]
    }
}

impl Engine for Echo {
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
        let changed = ctx.shared.changed.load(Relaxed);
        if self.changed != changed {
            // A project without a table of its own has the first heads.
            let mut new = self.first;
            if ctx.shared.copy(TABLE, &mut new) {
                self.table = new;
                self.changed = changed;
            }
        }
        let wanted = v.pick(P::STYLE).min(STYLES.len() - 1);
        if self.style == usize::MAX {
            self.style = wanted;
        } else if wanted != self.style {
            self.swap -= now / 0.006;
            if self.swap <= 0.0 {
                self.swap = 0.0;
                self.style = wanted;
            }
        } else {
            self.swap = (self.swap + now / 0.006).min(1.0);
        }
        let s = &STYLES[self.style];
        let (dry, wet) = balance(v[P::MIX]);
        let level = io.l.iter().chain(io.r.iter()).fold(0f32, |a, x| a.max(x.abs()));
        self.input = level.max(self.input * (1.0 - glide(0.4, per)));
        self.quiet = if level > 1e-6 { 0 } else { self.quiet.saturating_add(n) };
        self.fit(v, wanted, ctx.tempo);
        if self.quiet as f32 > LONGEST * rate && self.wet.0 < 1e-6 {
            for x in io.l.iter_mut().chain(io.r.iter_mut()) {
                *x *= dry;
            }
            return;
        }

        let mode = v.pick(P::MODE);
        let age = v[P::AGE];
        let sway = self.sway(v, s, age, ctx.tempo, n);
        let fades = v.pick(P::CHANGE) == 1;
        let mut back = v.pick(P::BACKWARDS);
        if s.works == Works::Mirror && back == 0 {
            back = 1;
        }
        let pitch = v[P::PITCH] / 12.0;
        let apart = v[P::DETUNE] / 1200.0;
        let ratio = [(pitch - apart).exp2(), (pitch + apart).exp2()];
        let shifts = ratio.iter().any(|x| (x - 1.0).abs() > 1e-5);
        // The shifter needs time of its own, which the line gives up.
        let own = if shifts { 0.0005 * WINDOW * rate + 2.0 } else { 0.0 };
        let filters_in = v.pick(P::FILTER_AT) == 0;
        let (low, high) = (v[P::LOW], v[P::HIGH]);
        let round = Round {
            style: s,
            drive: v[P::DRIVE] * 30.0,
            age,
            ratio,
            smear: s.smear + 1.25 * v[P::DIFFUSE],
            cloud: v[P::DIFFUSE_SIZE],
            low: if filters_in { low } else { 0.0 },
            high: if filters_in { high } else { 20_000.0 },
            edge: v[P::EDGE],
            dynamics: v[P::DYNAMICS],
            rate,
        };

        // Freeze closes the input and lets the loop go round untouched.
        let was = self.frozen;
        let goal = if v.on(P::FREEZE) { 1.0 } else { 0.0 };
        self.frozen += (goal - self.frozen).clamp(-now / 0.02, now / 0.02);
        let ice = |i: usize| mix(was, self.frozen, i as f32 / n as f32);
        let icy = was > 0.0 || self.frozen > 0.0;
        let mut inlet = [[0f32; SLICE]; 2];
        for i in 0..n {
            let g = if icy { 1.0 - ice(i) } else { 1.0 };
            inlet[0][i] = io.l[i] * g;
            inlet[1][i] = io.r[i] * g;
        }

        let feedback = v[P::FEEDBACK];
        let cross = v[P::CROSS];
        let feel = v[P::FEEL] * rate;
        let swing = 0.5 * v[P::SWING];
        let accent = v[P::ACCENT];
        let loud = [db(8.0 * accent.min(0.0)), db(-8.0 * accent.max(0.0))];
        let mut y = [[[0f32; SLICE]; 2]; 2];
        let mut raw = [[[0f32; SLICE]; 2]; 2];
        let mut out = [[0f32; SLICE]; 2];
        let mut span = 0f32;
        if mode < 3 {
            let one = seconds(v[P::TIME], v.pick(P::SYNC1), ctx.tempo) * rate;
            let two = match mode {
                1 => seconds(v[P::TIME2], v.pick(P::SYNC2), ctx.tempo) * rate,
                _ => one,
            };
            let later = if mode == 1 { [0.0; 2] } else { [-v[P::OFFSET].min(0.0) * rate, v[P::OFFSET].max(0.0) * rate] };
            let pong = mode == 2;
            let used = if pong { 1 } else { 2 };
            for (k, y) in y.iter_mut().enumerate().take(used) {
                for ear in 0..2 {
                    let t = if ear == 0 { one } else { two };
                    let odd = if pong { ear } else { k };
                    let t = (t * if odd == 0 { 1.0 + swing } else { 1.0 - swing } + if odd == 0 { later[ear] } else { 0.0 })
                        .min((LONGEST - 0.1) * rate);
                    span += if pong || ear == 0 { t } else { 0.0 };
                    let plan = self.pairs[k].heads[ear].plan(t - own, n, rate, fades, back > 0);
                    // Backwards only for what is new turns every echo round; for the whole loop
                    // each round turns it once more.
                    let straight = Plan { main: (t - own, t - own), other: (0.0, 0.0), share: (0.0, 0.0) };
                    let loop_plan = if back == 1 { straight } else { plan };
                    loop_plan.read(self.pairs[k].ring.peek().map(|r| &r[ear]), 0.0, sway[ear], 1.0, &mut y[ear][..n]);
                    if odd == 0 {
                        if pong {
                            plan.read(self.inlet.peek().map(|r| &r[0]), feel, sway[ear], 0.5, &mut y[ear][..n]);
                            plan.read(self.inlet.peek().map(|r| &r[1]), feel, sway[ear], 0.5, &mut y[ear][..n]);
                        } else {
                            plan.read(self.inlet.peek().map(|r| &r[ear]), feel, sway[ear], 1.0, &mut y[ear][..n]);
                        }
                    }
                    if icy {
                        let whole = Plan { main: (t.round(), t.round()), ..straight };
                        whole.read(self.pairs[k].ring.peek().map(|r| &r[ear]), 0.0, (0.0, 0.0), 1.0, &mut raw[k][ear][..n]);
                        if odd == 0 {
                            for c in 0..2 {
                                if pong || c == ear {
                                    whole.read(
                                        self.inlet.peek().map(|r| &r[c]),
                                        feel.round(),
                                        (0.0, 0.0),
                                        if pong { 0.5 } else { 1.0 },
                                        &mut raw[k][ear][..n],
                                    );
                                }
                            }
                        }
                    }
                }
                self.pairs[k].round(y, n, &round);
            }
            // Every line feeds the other one of its circle.
            for k in 0..used {
                let from = if pong { 0 } else { 1 - k };
                let mut next = [[0f32; SLICE]; 2];
                for ear in 0..2 {
                    let (a, b) = if pong { (1 - ear, 1 - ear) } else { (ear, 1 - ear) };
                    for i in 0..n {
                        let x = mix(y[from][a][i], y[from][b][i], cross) * feedback;
                        next[ear][i] = if icy { mix(x, raw[from][a][i], ice(i)) } else { x };
                    }
                }
                self.pairs[k].write(&mut next, n, rate);
            }
            for ear in 0..2 {
                for i in 0..n {
                    out[ear][i] = if pong { y[0][ear][i] * loud[ear] } else { y[0][ear][i] * loud[0] + y[1][ear][i] * loud[1] };
                }
            }
        } else {
            let whole = (seconds(v[P::PAT_TIME], v.pick(P::PAT_SYNC), ctx.tempo) * rate).min((LONGEST - 0.1) * rate);
            span = whole;
            let mut sum = 0f32;
            for k in 0..TAPS {
                let [at, power, pan, tone] = std::array::from_fn(|j| self.table[FIELDS * k + j]);
                let goal = if power > 0.0 && at > 0.0 { power * power } else { 0.0 };
                sum += goal;
                let was = self.tap_level[k];
                let g = glide(0.01, per);
                let sides = [goal * (1.0 - pan).min(1.0), goal * (1.0 + pan).min(1.0)];
                for (x, goal) in self.tap_level[k].iter_mut().zip(sides) {
                    *x += (goal - *x) * g;
                    if goal == 0.0 && *x < 1e-5 {
                        *x = 0.0;
                    }
                }
                let new = self.tap_level[k];
                if was == [0.0; 2] && new == [0.0; 2] {
                    self.taps[k] = Head::NEW;
                    continue;
                }
                let t = swung(at.clamp(0.0, 1.0), 2.0 * swing) * whole;
                let plan = self.taps[k].plan(t - own, n, rate, fades, back > 0);
                let mut x = [[0f32; SLICE]; 2];
                for ear in 0..2 {
                    plan.read(self.inlet.peek().map(|r| &r[ear]), feel, sway[ear], 1.0, &mut x[ear][..n]);
                    plan.read(self.pairs[0].ring.peek().map(|r| &r[ear]), 0.0, sway[ear], 1.0, &mut x[ear][..n]);
                }
                let c = corner(if tone < 0.0 { 18_000.0 * (4.5 * tone).exp2() } else { 60.0 * (5.5 * tone).exp2() }, rate);
                for i in 0..n {
                    let p = i as f32 / n as f32;
                    let (mut a, mut b) = (x[0][i], x[1][i]);
                    if tone < -0.02 {
                        (a, b) = (self.tap_tone[k][0].low(a, c), self.tap_tone[k][1].low(b, c));
                    } else if tone > 0.02 {
                        (a, b) = (self.tap_tone[k][0].high(a, c), self.tap_tone[k][1].high(b, c));
                    }
                    // A head on one side hears both channels.
                    y[0][0][i] += mix(a, 0.5 * (a + b), -pan.min(0.0)) * mix(was[0], new[0], p);
                    y[0][1][i] += mix(b, 0.5 * (a + b), pan.max(0.0)) * mix(was[1], new[1], p);
                }
            }
            self.pairs[0].round(&mut y[0], n, &round);
            let every = v.pick(P::PAT_BACK) == 1;
            let mut next = [[0f32; SLICE]; 2];
            if !every || icy {
                let end = Plan { main: (whole.round(), whole.round()), other: (0.0, 0.0), share: (0.0, 0.0) };
                for ear in 0..2 {
                    end.read(self.inlet.peek().map(|r| &r[ear]), feel.round(), (0.0, 0.0), 1.0, &mut y[1][ear][..n]);
                    end.read(self.pairs[0].ring.peek().map(|r| &r[ear]), 0.0, (0.0, 0.0), 1.0, &mut y[1][ear][..n]);
                }
                if icy {
                    raw[1] = y[1];
                }
                self.pairs[1].round(&mut y[1], n, &round);
            }
            let part = if every { 1.0 / sum.max(1.0) } else { 1.0 };
            let from = if every { 0 } else { 1 };
            for ear in 0..2 {
                for i in 0..n {
                    let x = mix(y[from][ear][i], y[from][1 - ear][i], cross) * feedback * part;
                    next[ear][i] = if icy { mix(x, raw[1][ear][i], ice(i)) } else { x };
                }
            }
            self.pairs[0].write(&mut next, n, rate);
            out = y[0];
        }
        if let Some(rings) = self.inlet.get() {
            rings.iter_mut().zip(&inlet).for_each(|(ring, x)| ring.push(&x[..n]));
        }

        let [a, b] = &mut out;
        let (a, b) = (&mut a[..n], &mut b[..n]);
        if !filters_in {
            if low > 21.0 {
                self.once[0].tune(LOW_CUT, low, 0.0, v[P::EDGE], rate);
                self.once[0].run(a, b);
            }
            if high < 19_500.0 {
                self.once[1].tune(HIGH_CUT, high, 0.0, v[P::EDGE], rate);
                self.once[1].run(a, b);
            }
        }
        // The machine hisses while it has something to do.
        if v[P::HISS] > 0.0 && s.hiss > -110.0 {
            let g = db(s.hiss + 22.0 * (v[P::HISS] - 0.5)) * ((self.input + self.wet.0) * 60.0).min(1.0);
            let c = corner(if s.high > 0.0 { s.high } else { 12_000.0 }, rate);
            for (x, tone) in [&mut *a, &mut *b].into_iter().zip(&mut self.noise_tone) {
                for x in x.iter_mut() {
                    *x += tone.low(self.noise.both(), c) * g;
                }
            }
        }
        let depth = v[P::DUCK];
        match io.side {
            Some((x, y)) if v.on(P::DUCK_SIDE) => self.duck.step(x, y, depth, v[P::DUCK_AT], v[P::DUCK_TIME], rate),
            _ => self.duck.step(io.l, io.r, depth, v[P::DUCK_AT], v[P::DUCK_TIME], rate),
        };
        // A machine that is pushed gives less back; this evens it out for the ear.
        let push = if s.push > -60.0 { s.push.max(0.0) } else { 0.0 } + round.drive;
        let gain = self.duck.gain() * self.swap * wet * db(v[P::LEVEL] + 0.38 * push);
        let from = self.wet.1;
        self.wet.1 = gain;
        let wide = v[P::SPREAD];
        let mut top = [0f32; 2];
        for i in 0..n {
            let g = mix(from, gain, (i + 1) as f32 / n as f32);
            let (m, d) = (0.5 * (a[i] + b[i]), 0.5 * (a[i] - b[i]) * wide);
            let (x, y) = ((m + d) * g, (m - d) * g);
            top = [top[0].max(x.abs()), top[1].max(y.abs())];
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
        self.wet.0 = top[0].max(top[1]).max(self.wet.0 * (1.0 - glide(0.1, per)));
        ctx.probe(0, self.wet.0);
        ctx.probe(1, top[0]);
        ctx.probe(2, top[1]);
        ctx.probe(3, self.input);
        ctx.probe(4, to_db(self.duck.gain()));
        ctx.probe(5, span / rate);
        ctx.probe(6, self.pairs[0].limit.0);
        ctx.probe(7, sway[0].1 / rate);
        // What is written on the tape now, in 96 steps for one whole round.
        let written =
            inlet.iter().flat_map(|c| &c[..n]).fold(self.pairs[0].limit.0 * if mode == 1 { 0.8 } else { 1.0 }, |m, x| m.max(x.abs()));
        self.mark.2 = self.mark.2.max(written);
        self.mark.0 += 96.0 * n as f32 / span.max(0.05 * rate);
        while self.mark.0 >= 1.0 {
            self.mark.0 -= 1.0;
            self.mark.1 = (self.mark.1 + 1) % 96;
            ctx.probe(400 + self.mark.1, self.mark.2);
            self.mark.2 = 0.0;
        }
        ctx.probe(8, self.mark.1 as f32 + self.mark.0);
        ctx.probe(9, ctx.tempo);
    }
}
