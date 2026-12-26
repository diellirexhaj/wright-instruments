//! Bendwright: a treadle that bends whole chords, with harmonies, steps, shards that fly
//! backwards, and bells made of metal.

mod chords;
mod face;
mod sounds;

use crate::pitch::{Ear, Sinc, Splicer, Tape, ratio};
use crate::scales::{SCALES, climb, closest};
use chords::{Chords, VOICES, Voice};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, NOTES, SLICE, Spec, Unit, Values, params};
use wright_dsp::delay::Line;
use wright_dsp::osc::sine;
use wright_dsp::space::{Room, Space};
use wright_dsp::store::Reach;
use wright_dsp::{Pole, corner, db, glide, hz, mix, pan, soft};

params! { P {
    "Pedal" {
        METHOD = Def::pick("method", "Made for", &["Chords", "One note", "Old pedal"], 0),
        TIGHT = Def::pct("tight", "Tightness", 0.3),
        PEDAL = Def::pct("pedal", "Pedal", 0.0),
        HEEL = Def::semi("heel", "Heel", -36.0, 36.0, 0.0),
        TOE = Def::semi("toe", "Toe", -36.0, 36.0, 12.0),
        HAND = Def::pick("hand", "Moved by", &["Mouse", "Wheel, pedal", "Pitch wheel", "Played keys"], 0),
        STEPPED = Def::pick("stepped", "Goes", &["Smoothly", "In semitones", "In the scale"], 0),
        RISE = Def::secs("rise", "Up takes", 0.0, 3.0, 0.015),
        FALL = Def::secs("fall", "Down takes", 0.0, 3.0, 0.015),
        MOTION = Def::pick("motion", "Motion", &["Foot", "Pick", "Ramp", "Swing", "Steps"], 0),
        TIME = Def::secs("time", "One way takes", 0.02, 6.0, 0.5),
        SHAPE = Def::both("shape", "Bend of the way", 0.0),
        BEAT = Def::pick("beat", "Beat", &["1/8", "1/4", "1/2", "1 bar", "2 bars", "4 bars"], 2),
        SENSE = Def::pct("sense", "Feels picks", 0.5)
    }
    "Voices" {
        HARMONY = Def::pick("harmony", "More voices", &["None", "Detuned", "Fixed distances", "In the scale"], 0),
        DIST_1 = Def::whole("dist_1", "Second voice", -24.0, 24.0, 4.0),
        LEVEL_1 = Def::db("level_1", "Its level", -40.0, 6.0, -4.0),
        DIST_2 = Def::whole("dist_2", "Third voice", -24.0, 24.0, 7.0),
        LEVEL_2 = Def::db("level_2", "Its level", -40.0, 6.0, -40.0),
        CENTS = Def::cents("cents", "Detune", 0.0, 60.0, 9.0),
        SPREAD = Def::pct("spread", "Spread", 0.6),
        FOLLOW = Def::switch("follow", "They follow the pedal", true),
        KEY = Def::pick("key", "Key", NOTES, 9),
        SCALE = Def::pick("scale", "Scale", SCALES, 2)
    }
    "Steps" {
        COUNT = Def::whole("count", "Steps", 1.0, 16.0, 8.0),
        PACE = Def::pick("pace", "Step", &["1/4", "1/8", "1/8 triplets", "1/16", "1/16 triplets", "1/32"], 3),
        SLIDE = Def::pct("slide", "Slide", 0.0),
        CHOP = Def::pct("chop", "Chop", 0.0)
    }
    "Throat" {
        KEEP = Def::pct("keep", "Keep the body", 0.0),
        THROAT = Def::semi("throat", "Body", -12.0, 12.0, 0.0)
    }
    "Shards" {
        SHARDS = Def::pct("shards", "Shards", 0.0),
        SPLICE = Def::secs("splice", "Length", 0.03, 1.6, 0.32),
        SYNC = Def::pick("sync", "Length", &["Free", "1/16", "1/8", "1/8 dotted", "1/4", "1/2"], 0),
        SHARD_PITCH = Def::semi("shard_pitch", "Pitch", -24.0, 24.0, 12.0),
        BACK = Def::switch("back", "Backwards", true),
        REPEAT = Def::pct("repeat", "Repeats", 0.45)
    }
    "Metal" {
        SLIP = Def::num("slip", "Slip", -1200.0, 1200.0, 0.0, Unit::Hz),
        RING = Def::pct("ring", "Ring", 0.0),
        RING_HZ = Def::hz("ring_hz", "Bell", 20.0, 4000.0, 440.0),
        TRACK = Def::switch("track", "Bell follows the note", false)
    }
    "Amp" {
        DRIVE = Def::pct("drive", "Drive", 0.0),
        DARK = Def::pct("dark", "Darker", 0.0),
        ROOM = Def::pct("room", "Room", 0.0),
        DRY = Def::db("dry", "Dry", -60.0, 6.0, -60.0),
        WET = Def::db("wet", "Bent", -60.0, 6.0, 0.0),
        HOLD = Def::switch("hold", "Hold", false)
    }
} }

/// Sixteen steps in semitones.
pub const STEPS: &str = "steps";

pub const SPEC: Spec = Spec {
    name: "Bendwright",
    id: "bendwright",
    tagline: "Bends chords, dives, climbs in steps, sings along in key and throws shards backwards",
    family: Family::Effect,
    size: (1060.0, 640.0),
    theme: Theme::new(0x1b1312, 0xb3161c, 0xfff3dc, 0xffc93c)
        .second(0x3a0a0d)
        .glass(0x1a0607)
        .dim(0xf0b9a0)
        .line(0x5e0b0f)
        .knob(Knob::Chicken, 0x17110f)
        .surface(Surface::Tolex)
        .faces(Face::Sans, Face::Poster)
        .round(8.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Bend::new(rate)),
    face: face::draw,
    ..Spec::BASE
};

/// Places in the probes for the window.
pub mod seen {
    pub const PEDAL: usize = 0;
    pub const SHIFT: usize = 1;
    pub const NOTE: usize = 2;
    pub const STEP: usize = 3;
    pub const PICK: usize = 4;
    pub const OUT: usize = 5;
    pub const SECOND: usize = 6;
    pub const THIRD: usize = 7;
    /// Loudness over the frequencies, 48 places.
    pub const BANDS: usize = 16;
    /// Place of the newest of the pairs that follow: the note that is played, and how far it is
    /// bent.
    pub const HEAD: usize = 8;
    pub const WAY: usize = 100;
    pub const LONG: usize = 146;
}

pub fn start_steps() -> Vec<f32> {
    vec![0.0, 3.0, 7.0, 12.0, 7.0, 3.0, 12.0, 15.0, 0.0, 3.0, 7.0, 12.0, 7.0, 3.0, 12.0, 15.0]
}

/// Two copies of a sound, a quarter of a swing apart at every frequency.
#[derive(Clone, Copy, Default)]
struct Quarter {
    a: [[f32; 4]; 4],
    b: [[f32; 4]; 4],
    late: f32,
}

impl Quarter {
    const A: [f32; 4] = [0.692_387_8, 0.936_065_43, 0.988_229_5, 0.998_748_84];
    const B: [f32; 4] = [0.402_192_12, 0.856_171_1, 0.972_290_95, 0.995_288_5];

    fn row(all: &mut [[f32; 4]; 4], c: &[f32; 4], x: f32) -> f32 {
        let mut x = x;
        for (s, c) in all.iter_mut().zip(c) {
            // x one and two samples ago, y one and two samples ago.
            let y = c * c * (x + s[3]) - s[1];
            *s = [x, s[0], y, s[2]];
            x = if y.abs() < 1e-15 { 0.0 } else { y };
        }
        x
    }

    #[inline]
    fn tick(&mut self, x: f32) -> (f32, f32) {
        let a = Self::row(&mut self.a, &Self::A, x);
        let b = Self::row(&mut self.b, &Self::B, x);
        (std::mem::replace(&mut self.late, a), b)
    }
}

/// The first pedals: two heads that run over a short piece of tape and take turns.
struct Heads {
    tape: Reach<[Line; 2]>,
    turn: [f32; VOICES],
}

impl Heads {
    fn run(&mut self, input: [&[f32]; 2], long: f32, voices: &[Voice; VOICES], out: &mut [[&mut [f32]; 2]; VOICES]) {
        let Some(tape) = self.tape.need(long as usize + 8) else { return };
        for i in 0..input[0].len() {
            tape[0].push(input[0][i]);
            tape[1].push(input[1][i]);
            for ((v, turn), out) in voices.iter().zip(&mut self.turn).zip(out.iter_mut()) {
                *turn += (1.0 - v.ratio) / long;
                *turn -= turn.floor();
                if v.level <= 0.0 {
                    continue;
                }
                for k in 0..2 {
                    let t = (*turn + 0.5 * k as f32).fract();
                    let w = (0.5 - 0.5 * sine(t + 0.25)) * v.level;
                    out[0][i] += tape[0].read(2.0 + t * long) * w;
                    out[1][i] += tape[1].read(2.0 + t * long) * w;
                }
            }
        }
    }
}

/// Pieces of the last moments, played forwards or backwards at another speed and thrown in again.
struct Shards {
    tape: Reach<[Line; 2]>,
    at: f32,
    long: f32,
    last: [f32; 2],
    soft: [Pole; 2],
}

struct Bend {
    rate: f32,
    chords: Chords,
    ear: Ear,
    tapes: [Tape; 2],
    calm: Tape,
    sinc: Arc<Sinc>,
    splicers: [Splicer; VOICES],
    levels: [f32; VOICES],
    heads: Heads,
    shards: Shards,
    quarters: [Quarter; 2],
    slip: f32,
    bell: f32,
    bell_hz: f32,
    steps: [f32; 16],
    seen: u32,
    wheel: f32,
    bend: f32,
    key: f32,
    keys: Vec<u8>,
    /// Where the shift is now, in semitones.
    shift: f32,
    fast: f32,
    slow: f32,
    rest: f32,
    way: f32,
    lit: f32,
    chop: f32,
    note: f32,
    dists: [f32; 2],
    method: usize,
    fade: f32,
    dark: [[Pole; 2]; 2],
    room: Space,
    roomy: f32,
    out: f32,
    next: usize,
    head: usize,
    head_in: f32,
}

impl Bend {
    fn new(rate: f32) -> Self {
        let long = (rate * 0.12) as usize;
        Self {
            rate,
            chords: Chords::new(rate),
            ear: Ear::fast(rate, 55.0, 1400.0),
            tapes: std::array::from_fn(|_| Tape::new(long)),
            calm: Tape::new(long),
            sinc: Sinc::shared(),
            splicers: std::array::from_fn(|_| Splicer::new(rate)),
            levels: [0.0; VOICES],
            heads: Heads { tape: Reach::new((rate * 0.1) as usize), turn: [0.0; VOICES] },
            shards: Shards {
                tape: Reach::new((rate * 10.0) as usize),
                at: 0.0,
                long: 0.3 * rate,
                last: [0.0; 2],
                soft: Default::default(),
            },
            quarters: Default::default(),
            slip: 0.0,
            bell: 0.0,
            bell_hz: 440.0,
            steps: std::array::from_fn(|k| start_steps()[k]),
            seen: u32::MAX,
            wheel: -1.0,
            bend: 0.0,
            key: 0.0,
            keys: Vec::with_capacity(128),
            shift: 0.0,
            fast: 0.0,
            slow: 0.0,
            rest: 0.0,
            way: 1.0,
            lit: 0.0,
            chop: 1.0,
            note: 0.0,
            dists: [0.0; 2],
            method: usize::MAX,
            fade: 0.0,
            dark: Default::default(),
            room: Space::new(rate),
            roomy: 0.0,
            out: 0.0,
            next: 0,
            head: 0,
            head_in: 0.0,
        }
    }

    /// Where the treadle stands, from 0 at the heel to 1 at the toe, and what the steps add.
    fn foot(&mut self, v: &Values, ctx: &Ctx, seconds: f32) -> (f32, f32) {
        let by_hand = match v.pick(P::HAND) {
            1 if self.wheel >= 0.0 => self.wheel,
            _ => v[P::PEDAL],
        };
        let bent = |x: f32| {
            // Slow at first or fast at first.
            let k = 4f32.powf(v[P::SHAPE]);
            x.clamp(0.0, 1.0).powf(k)
        };
        let beats = [0.5, 1.0, 2.0, 4.0, 8.0, 16.0][v.pick(P::BEAT).min(5)];
        let turn = (ctx.beat / beats).rem_euclid(1.0) as f32;
        self.way = (self.way + seconds / v[P::TIME].max(0.005)).min(1.0);
        match v.pick(P::MOTION) {
            1 => (bent(self.way), 0.0),
            2 => (bent(turn), 0.0),
            3 => (bent(1.0 - (2.0 * turn - 1.0).abs()), 0.0),
            4 => {
                let pace = [1.0, 2.0, 3.0, 4.0, 6.0, 8.0][v.pick(P::PACE).min(5)];
                let place = (ctx.beat * pace).max(0.0);
                let k = place as usize % (v[P::COUNT] as usize).clamp(1, 16);
                ctx.probe(seen::STEP, k as f32);
                let open = if place.fract() as f32 > 1.0 - v[P::CHOP] * 0.9 { 0.0 } else { 1.0 };
                self.chop += (open - self.chop) * glide(0.002, 1.0 / seconds);
                (by_hand, self.steps[k])
            }
            _ => (by_hand, 0.0),
        }
    }
}

impl Engine for Bend {
    fn event(&mut self, e: Event, _v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key, .. } => {
                self.keys.retain(|k| *k != key);
                if self.keys.len() < 120 {
                    self.keys.push(key);
                }
                self.key = key as f32 - 60.0;
                ctx.shared.set_held(key, true);
            }
            Event::Off { key, .. } => {
                self.keys.retain(|k| *k != key);
                // Back to the key that is still down; the last one stays.
                if let Some(k) = self.keys.last() {
                    self.key = *k as f32 - 60.0;
                }
                ctx.shared.set_held(key, false);
            }
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Cc { cc: 1 | 4 | 11, value, .. } => self.wheel = value,
            Event::Panic | Event::Cc { cc: 120 | 123, .. } => {
                for k in self.keys.drain(..) {
                    ctx.shared.set_held(k, false);
                }
                self.bend = 0.0;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let seconds = n as f32 / self.rate;
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen && ctx.shared.copy(STEPS, &mut self.steps) {
            self.seen = changed;
        }
        let (mut xl, mut xr) = ([0f32; SLICE], [0f32; SLICE]);
        xl[..n].copy_from_slice(io.l);
        xr[..n].copy_from_slice(io.r);

        // A pick is where the sound suddenly gets louder.
        let (up, down, crawl) = (glide(0.0015, self.rate), glide(0.03, self.rate), glide(0.05, self.rate));
        let edge = 6.0 * 0.22f32.powf(v[P::SENSE]);
        for i in 0..n {
            let m = 0.5 * (xl[i] + xr[i]);
            self.ear.push(m);
            self.tapes[0].push(xl[i]);
            self.tapes[1].push(xr[i]);
            self.calm.push(m);
            let p = m * m;
            self.fast += (p - self.fast) * if p > self.fast { up } else { down };
            self.slow += (self.fast - self.slow) * crawl;
            self.rest -= 1.0 / self.rate;
            if self.rest < 0.0 && self.fast > 3e-6 && self.fast > self.slow * (1.0 + edge) {
                self.rest = 0.07;
                self.way = 0.0;
                self.lit = 1.0;
            }
        }
        self.lit *= 1.0 - (seconds * 9.0).min(1.0);
        let frame = self.ear.frame();
        let sung = self.ear.note(frame.period);

        // How far everything is bent.
        let (place, step) = self.foot(v, ctx, seconds);
        let (heel, toe) = (v[P::HEEL], v[P::TOE]);
        let mut goal = match v.pick(P::HAND) {
            2 if v.pick(P::MOTION) != 1 && v.pick(P::MOTION) != 2 && v.pick(P::MOTION) != 3 => {
                if self.bend >= 0.0 {
                    toe * self.bend
                } else {
                    heel * -self.bend
                }
            }
            3 if matches!(v.pick(P::MOTION), 0 | 4) => self.key,
            _ => mix(heel, toe, place),
        } + step;
        if sung > 0.0 {
            self.note = sung;
        }
        let near = closest(v.pick(P::SCALE), v.pick(P::KEY), self.note.round() as i32);
        match v.pick(P::STEPPED) {
            1 => goal = goal.round(),
            2 if self.note > 0.0 => goal = (closest(v.pick(P::SCALE), v.pick(P::KEY), (near as f32 + goal).round() as i32) - near) as f32,
            _ => {}
        }
        // Steps have a glide of their own, and a pick starts again at the heel.
        let time = if v.pick(P::MOTION) == 4 {
            v[P::SLIDE] * v[P::SLIDE] * 0.25
        } else if goal > self.shift {
            v[P::RISE]
        } else {
            v[P::FALL]
        } * 0.4;
        self.shift = if v.pick(P::MOTION) == 1 && self.way < seconds * 2.0 / v[P::TIME].max(0.005) {
            goal
        } else {
            self.shift + (goal - self.shift) * glide(time, 1.0 / seconds)
        };
        if (self.shift - goal).abs() < 0.002 {
            self.shift = goal;
        }

        // Up to three voices.
        let extra = v.pick(P::HARMONY);
        let mut far = [0.0; 2];
        for (k, (d, was)) in far.iter_mut().zip(&mut self.dists).enumerate() {
            let set = if k == 0 { v[P::DIST_1] } else { v[P::DIST_2] };
            let goal = match extra {
                1 => v[P::CENTS] / 100.0 * if k == 0 { 1.0 } else { -1.0 },
                3 if self.note > 0.0 => (climb(v.pick(P::SCALE), v.pick(P::KEY), near, set as i32) - near) as f32,
                _ => set,
            };
            // A new harmony slides in quickly, it does not jump.
            *was += (goal - *was) * glide(0.008, 1.0 / seconds);
            *d = *was;
        }
        let loud = |x: f32| if x <= -39.5 { 0.0 } else { db(x) };
        let mut levels = match extra {
            0 => [1.0, 0.0, 0.0],
            1 => [0.0, 0.75, 0.75],
            _ => [1.0, loud(v[P::LEVEL_1]), loud(v[P::LEVEL_2])],
        };
        let whole = levels.iter().map(|x| x * x).sum::<f32>().max(1.0).sqrt();
        for x in &mut levels {
            *x /= whole;
        }
        let follow = if v.on(P::FOLLOW) || extra == 1 { self.shift } else { 0.0 };
        let throat = ratio(v[P::THROAT]);
        let voices: [Voice; VOICES] = std::array::from_fn(|k| Voice {
            ratio: ratio(if k == 0 { self.shift } else { follow + far[k - 1] }),
            level: levels[k],
            keep: v[P::KEEP],
            throat,
        });

        let method = v.pick(P::METHOD);
        let same = method == self.method;
        if !same && self.fade <= 0.0 {
            self.method = method;
        }
        let was = self.fade;
        self.fade = (self.fade + if same { seconds / 0.012 } else { -seconds / 0.006 }).clamp(0.0, 1.0);

        if self.method != 2 {
            self.heads.tape.rest();
        }
        let mut parts = [[[0f32; SLICE]; 2]; VOICES];
        {
            let mut out = parts.each_mut().map(|p| p.each_mut().map(|c| &mut c[..n]));
            match self.method {
                1 => {
                    for (k, (s, o)) in self.splicers.iter_mut().zip(out.iter_mut()).enumerate() {
                        let before = self.levels[k];
                        self.levels[k] += (voices[k].level - before) * glide(0.006, 1.0 / seconds);
                        if before > 1e-4 || voices[k].level > 0.0 {
                            let [a, b] = o;
                            s.run(
                                [&self.tapes[0], &self.tapes[1]],
                                &self.calm,
                                &self.sinc,
                                12.0,
                                voices[k].ratio,
                                frame.period,
                                (before, self.levels[k]),
                                [&mut a[..], &mut b[..]],
                            );
                        }
                    }
                }
                2 => self.heads.run([&xl[..n], &xr[..n]], self.rate * mix(0.075, 0.018, v[P::TIGHT]), &voices, &mut out),
                _ => {
                    self.chords.set(v[P::TIGHT]);
                    self.chords.hold(v.on(P::HOLD));
                    self.chords.run([&xl[..n], &xr[..n]], &voices, &mut out);
                }
            }
        }
        let spread = v[P::SPREAD];
        let places = match extra {
            0 => [pan(0.0); 3],
            1 => [pan(0.0), pan(-spread), pan(spread)],
            _ => [pan(0.0), pan(-spread * 0.8), pan(spread * 0.8)],
        };
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        for (p, g) in parts.iter().zip(&places) {
            for i in 0..n {
                l[i] += p[0][i] * g.0;
                r[i] += p[1][i] * g.1;
            }
        }
        let chop = if v.pick(P::MOTION) == 4 { self.chop } else { 1.0 };
        for i in 0..n {
            let g = mix(was, self.fade, i as f32 / n as f32) * chop;
            l[i] *= g;
            r[i] *= g;
        }

        // Metal: every partial slips by the same number of swings, or rings with a bell.
        let (slip, ring) = (v[P::SLIP], v[P::RING]);
        if slip != 0.0 || ring > 0.0 {
            let bell = if v.on(P::TRACK) && self.note > 0.0 { hz(self.note + self.shift) * v[P::RING_HZ] / 440.0 } else { v[P::RING_HZ] };
            self.bell_hz += (bell - self.bell_hz) * glide(0.01, 1.0 / seconds);
            for i in 0..n {
                self.slip += slip / self.rate;
                self.slip -= self.slip.floor();
                self.bell += self.bell_hz / self.rate;
                self.bell -= self.bell.floor();
                let (s, c) = (sine(self.slip), sine(self.slip + 0.25));
                let b = sine(self.bell) * std::f32::consts::SQRT_2;
                for (x, q) in [&mut l[i], &mut r[i]].into_iter().zip(&mut self.quarters) {
                    let (re, im) = q.tick(*x);
                    let y = if slip != 0.0 { re * c + im * s } else { *x };
                    *x = mix(y, y * b, ring);
                }
            }
        }

        // Shards.
        let amount = v[P::SHARDS];
        let quarter = 60.0 / ctx.tempo.max(20.0);
        let long = match v.pick(P::SYNC) {
            0 => v[P::SPLICE],
            k => quarter * [0.25, 0.25, 0.5, 0.75, 1.0, 2.0][k.min(5)],
        } * self.rate;
        let speed = ratio(v[P::SHARD_PITCH]);
        // What the longest tape holds.
        let most = ((self.rate * 10.0) as usize + 8).next_power_of_two() as f32 - 13.0;
        if amount > 0.0 {
            let next = long.min(most / (1.0 + speed) * 0.6).max(64.0);
            self.shards.tape.need((self.shards.long.max(next) * (1.0 + speed)) as usize + 1000);
        } else {
            self.shards.tape.rest();
        }
        let dull = corner(9000.0, self.rate);
        for i in 0..n {
            let s = &mut self.shards;
            let mut tape = s.tape.get();
            s.at += 1.0 / s.long;
            if s.at >= 1.0 {
                s.at -= 1.0;
                // A new length begins with a new piece.
                s.long = long.min(most / (1.0 + speed) * 0.6).max(64.0);
            }
            let mut wet = [0f32; 2];
            // While nobody can hear it, the tape only runs on with silence.
            let heads = if amount > 0.0 && tape.is_some() { 2 } else { 0 };
            for k in 0..heads {
                let t = (s.at + 0.5 * k as f32).fract();
                let w = 0.5 - 0.5 * sine(t + 0.25);
                let gone = t * s.long;
                let behind =
                    if v.on(P::BACK) { 8.0 + gone * (1.0 + speed) } else { 8.0 + (speed - 1.0).max(0.0) * s.long + gone * (1.0 - speed) };
                // One piece more on the left, the next more on the right.
                let side = if k == 0 { (1.0, 0.55) } else { (0.55, 1.0) };
                if let Some(tape) = &tape {
                    wet[0] += tape[0].curve(behind.clamp(4.0, most)) * w * side.0;
                    wet[1] += tape[1].curve(behind.clamp(4.0, most)) * w * side.1;
                }
            }
            let back = v[P::REPEAT] * 0.95;
            for (c, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let y = s.soft[c].low(s.last[c], dull);
                if let Some(tape) = &mut tape {
                    tape[c].push(if amount > 0.0 { soft((*x + y * back) * 0.5) * 2.0 } else { 0.0 });
                }
                s.last[c] = wet[c] * 1.15;
                *x = *x * (1.0 - 0.5 * amount) + wet[c] * amount * 1.15;
            }
        }

        // The amplifier.
        let drive = v[P::DRIVE];
        if drive > 0.0 {
            let push = 1.0 + 30.0 * drive * drive;
            let back = push.powf(-0.66);
            for x in l[..n].iter_mut().chain(&mut r[..n]) {
                let y = soft(*x * push + 0.08) - 0.079_8;
                *x = mix(*x, y * back * 1.1, (drive * 5.0).min(1.0));
            }
        }
        let k = corner(16_000.0 * 0.045f32.powf(v[P::DARK]), self.rate);
        let dark = v[P::DARK];
        if dark > 0.0 {
            for i in 0..n {
                for (c, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                    let y = self.dark[c][0].low(*x, k);
                    *x = mix(*x, self.dark[c][1].low(y, k), (dark * 6.0).min(1.0));
                }
            }
        }
        let room = v[P::ROOM];
        if room > 0.0 {
            self.roomy = 7.0;
        }
        if self.roomy > 0.0 {
            self.roomy -= seconds;
            let shape = Room { size: 0.9, decay: 2.6, damp: 5000.0, ..Room::default() };
            let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
            for i in 0..n {
                (a[i], b[i]) = (l[i] * room, r[i] * room);
            }
            self.room.process(&mut a[..n], &mut b[..n], &shape);
            for i in 0..n {
                l[i] += a[i];
                r[i] += b[i];
            }
        } else {
            self.room.rest();
        }
        let off = |x: f32| if x <= -59.5 { 0.0 } else { db(x) };
        let (dry, wet) = (off(v[P::DRY]), off(v[P::WET]));
        let mut top = 0f32;
        for i in 0..n {
            io.l[i] = xl[i] * dry + soft(l[i] * wet * 0.5) * 2.0;
            io.r[i] = xr[i] * dry + soft(r[i] * wet * 0.5) * 2.0;
            top = top.max(io.l[i].abs());
        }
        self.out = top.max(self.out * (1.0 - (seconds * 6.0).min(1.0)));

        ctx.probe(
            seen::PEDAL,
            if toe != heel && v.pick(P::MOTION) != 4 && v.pick(P::HAND) < 2 {
                ((self.shift - heel) / (toe - heel)).clamp(0.0, 1.0)
            } else {
                place
            },
        );
        ctx.probe(seen::SHIFT, self.shift);
        ctx.probe(seen::NOTE, sung);
        ctx.probe(seen::PICK, self.lit);
        ctx.probe(seen::OUT, self.out);
        ctx.probe(seen::SECOND, if levels[1] > 0.0 { follow + far[0] } else { 99.0 });
        ctx.probe(seen::THIRD, if levels[2] > 0.0 { follow + far[1] } else { 99.0 });
        self.head_in -= seconds;
        if self.head_in <= 0.0 {
            self.head_in += 0.025;
            self.head = (self.head + 1) % seen::LONG;
            ctx.probe(seen::HEAD, self.head as f32);
            ctx.probe(seen::WAY + 2 * self.head, sung);
            ctx.probe(seen::WAY + 2 * self.head + 1, self.shift);
        }
        self.next = (self.next + 1) % 48;
        ctx.probe(seen::BANDS + self.next, if self.method == 0 { self.chords.seen(self.next as f32 / 47.0) } else { 0.0 });
    }
}

#[cfg(test)]
mod tests;
