//! Risewright: everything between two parts of a song. A key starts a move: it climbs, lands on
//! the line of the song it was given, and falls. Six layers make the sound: tones, air, a roll of
//! drums, something that rings backwards, what it is like to land, and the low end.

mod face;
mod sounds;
mod voice;

use crate::kit::time::{self, LENGTHS, LINES, RATES};
use crate::kit::{hit, swell, tap};
use std::ops::Index;
use std::sync::OnceLock;
use std::sync::atomic::Ordering::Relaxed;
use voice::Voice;
use wright_core::face::{Face, Knob, Theme};
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::{db, soft};

pub const KEYS: &[&str] = &["Pitch", "Length", "Twelve moves"];
pub const ENDS: &[&str] = &["Always to the end", "Stops with the key", "Lands when let go", "The wheel climbs"];
pub const WAVES: &[&str] = &["Saws", "Pulses", "Sines", "Swarm", "Endless stairs", "Metal", "Voices", "Torn"];
pub const CHORDS: &[&str] = &["One note", "Fifth", "Octaves", "Major", "Minor", "Fourths", "Half tones", "Seventh"];
pub const STEPS: &[&str] = &["Smooth", "Half tones", "Whole tones", "Major", "Minor", "Fifths and octaves"];
pub const WOBBLES: &[&str] = &["Sine", "Triangle", "Rise", "Fall", "Square"];
pub const AIRS: &[&str] = &["White", "Wind", "Steam", "Grit", "Whistle", "Turbine"];
pub const FILTERS: &[&str] = &["Off", "Low-pass", "High-pass", "Band-pass", "Notches"];
pub const GAPS: &[&str] = &["None", "1/32", "1/16", "1/8", "1/4", "1/2"];
pub const GAP: [f64; 6] = [0.0, 0.125, 0.25, 0.5, 1.0, 2.0];
pub const BACKS: &[&str] = &["1/2 beat", "1 beat", "2 beats", "1 bar", "2 bars", "The whole climb"];
pub const CHOPS: &[&str] = &["Off", "1/4", "1/8", "1/8 T", "1/16", "1/16 T", "1/32", "With the roll"];

params! { P {
    "Way" {
        CLIMB = Def::pick("climb", "Climb", LENGTHS, 6),
        LANDS = Def::pick("lands", "Lands on", LINES, 2),
        FALL = Def::pick("fall", "Fall", LENGTHS, 0),
        GAP_LEN = Def::pick("gap", "Silence before", GAPS, 0),
        BOW = Def::both("bow", "Bend of the climb", 0.0),
        FALL_BOW = Def::both("fall_bow", "Bend of the fall", -0.3),
        GROW = Def::db("grow", "Starts lower by", 0.0, 48.0, 22.0),
        KEY_MODE = Def::pick("keys", "Keys choose", KEYS, 0),
        ENDS_LIKE = Def::pick("ends", "It goes", ENDS, 0),
        BAR = Def::whole("bar", "Beats in a bar", 2.0, 7.0, 4.0).personal()
    }
    "Tones" {
        TONE = Def::db("tone", "Tones", -60.0, 6.0, -6.0),
        WAVE = Def::pick("wave", "Wave", WAVES, 0),
        COPIES = Def::whole("copies", "How many", 1.0, 7.0, 7.0),
        SPREAD = Def::cents("spread", "Detune", 0.0, 100.0, 22.0),
        CHORD = Def::pick("chord", "Chord", CHORDS, 0),
        FROM = Def::semi("from", "Pitch at the start", -48.0, 48.0, -24.0),
        TO = Def::semi("to", "Pitch at the top", -48.0, 48.0, 0.0),
        SINK = Def::semi("sink", "Pitch at the end", -60.0, 48.0, -24.0),
        STEP = Def::pick("steps", "Steps", STEPS, 0),
        WOBBLE = Def::semi("wobble", "Siren", 0.0, 12.0, 0.0),
        WOB_KIND = Def::pick("wob_kind", "Siren shape", WOBBLES, 0),
        WOB_FROM = Def::hz("wob_from", "Siren at the start", 0.1, 40.0, 2.0),
        WOB_TO = Def::hz("wob_to", "Siren at the top", 0.1, 40.0, 12.0)
    }
    "Air" {
        AIR = Def::db("air", "Air", -60.0, 6.0, -12.0),
        AIR_KIND = Def::pick("air_kind", "Kind of air", AIRS, 0),
        JET = Def::both("jet", "Jet", 0.0),
        JET_BACK = Def::pct("jet_back", "Jet rings", 0.4)
    }
    "Filter" {
        FILTER = Def::pick("filter", "Filter", FILTERS, 1),
        CUT_FROM = Def::hz("cut_from", "Filter at the start", 40.0, 18_000.0, 400.0),
        CUT_TO = Def::hz("cut_to", "Filter at the top", 40.0, 18_000.0, 12_000.0),
        CUT_END = Def::hz("cut_end", "Filter at the end", 40.0, 18_000.0, 200.0),
        PEAK = Def::pct("peak", "Resonance", 0.25)
    }
    "Roll" {
        ROLL = Def::db("roll", "Roll", -60.0, 6.0, -60.0),
        DRUM = Def::pick("drum", "Drum", tap::NAMES, 0),
        ROLL_FROM = Def::pick("roll_from", "Roll starts with", RATES, 2),
        ROLL_TO = Def::pick("roll_to", "Roll ends with", RATES, 7),
        ROLL_EVEN = Def::switch("roll_even", "Speeds up evenly", false),
        ROLL_TUNE = Def::semi("roll_tune", "Drum tuning", -24.0, 24.0, 0.0),
        ROLL_BEND = Def::semi("roll_bend", "Drum climbs by", -24.0, 24.0, 5.0),
        ROLL_RING = Def::pct("roll_ring", "Drum rings", 0.5)
    }
    "Backwards" {
        BACK = Def::db("back", "Backwards", -60.0, 6.0, -60.0),
        BACK_KIND = Def::pick("back_kind", "What rings", swell::KINDS, 0),
        BACK_LEN = Def::pick("back_len", "Heard for", BACKS, 3),
        BACK_TUNE = Def::semi("back_tune", "Backwards tuning", -24.0, 24.0, 0.0),
        BACK_SLOW = Def::num("back_slow", "Grows slowly", 0.25, 4.0, 1.0, Unit::None).curved(wright_core::Curve::Log)
    }
    "Landing" {
        HIT = Def::db("hit", "Hit", -60.0, 6.0, -60.0),
        HIT_KIND = Def::pick("hit_kind", "Kind of hit", hit::KINDS, 0),
        HIT_TUNE = Def::semi("hit_tune", "Hit tuning", -24.0, 24.0, 0.0),
        HIT_KEY = Def::switch("hit_key", "Hit follows the keys", false),
        HIT_LEN = Def::secs("hit_len", "Hit rings", 0.1, 14.0, 1.8),
        HIT_COLOR = Def::pct("hit_color", "Hit colour", 0.5)
    }
    "Low end" {
        SUB = Def::db("sub", "Low end", -60.0, 6.0, -60.0),
        SUB_HZ = Def::hz("sub_hz", "Sinks to", 24.0, 110.0, 38.0),
        SUB_KEY = Def::switch("sub_key", "In tune with the key", true),
        SUB_FROM = Def::semi("sub_from", "Starts higher by", 0.0, 60.0, 24.0),
        SUB_TIME = Def::secs("sub_time", "Sinks in", 0.02, 8.0, 0.35),
        SUB_LEN = Def::secs("sub_len", "Low end rings", 0.1, 14.0, 2.5),
        SUB_HEAT = Def::pct("sub_heat", "Low end is warm", 0.25)
    }
    "Out" {
        DIRT = Def::pct("dirt", "Dirt on the way", 0.0),
        CHOP = Def::pick("chop", "Gate", CHOPS, 0),
        CHOP_DEPTH = Def::pct("chop_depth", "Gate depth", 0.8),
        WIDE = Def::pct("wide", "Wider on the way", 0.6),
        PAN_FROM = Def::both("pan_from", "Side at the start", 0.0),
        PAN_TO = Def::both("pan_to", "Side at the end", 0.0),
        TOUCH = Def::pct("touch", "Touch", 0.35),
        LEVEL = Def::db("level", "Level", -36.0, 12.0, 0.0)
    }
} }

pub const COUNT: usize = DEFS.len();

/// The controls of one move as numbers: of the panel, or of a sound out of the library.
#[derive(Clone)]
pub struct Move(pub [f32; COUNT]);

impl Index<P> for Move {
    type Output = f32;
    #[inline]
    fn index(&self, p: P) -> &f32 {
        &self.0[p as usize]
    }
}

impl Move {
    pub fn pick(&self, p: P) -> usize {
        self[p] as usize
    }
    pub fn on(&self, p: P) -> bool {
        self[p] > 0.5
    }
    /// Gain of a level that can be off.
    pub fn gain(&self, p: P) -> f32 {
        if self[p] <= -59.5 { 0.0 } else { db(self[p]) }
    }
    fn read(v: &Values) -> Self {
        let mut m = [0.0; COUNT];
        m.copy_from_slice(&v.0[..COUNT]);
        Self(m)
    }
}

/// Every sound as a move, for the keys that have one each. Shared by all instances.
pub fn library() -> &'static [Move] {
    static ALL: OnceLock<Vec<Move>> = OnceLock::new();
    ALL.get_or_init(|| {
        sounds::all()
            .iter()
            .map(|p| {
                let mut m = [0.0; COUNT];
                for (x, d) in m.iter_mut().zip(DEFS) {
                    *x = d.default();
                }
                for (i, x) in p.values.iter().filter(|v| v.0 < COUNT) {
                    m[*i] = *x;
                }
                Move(m)
            })
            .collect()
    })
}

/// What the twelve keys play until somebody chooses.
pub const FIRST_SET: [f32; 12] = sounds::HOUSE;

pub const SPEC: Spec = Spec {
    name: "Risewright",
    id: "risewright",
    tagline: "Risers, falls, sweeps and hits that land exactly on the bar",
    size: (1200.0, 700.0),
    theme: Theme::new(0x1d1433, 0x2b1f49, 0xfff0d9, 0xff8a4c)
        .second(0x4fd6c4)
        .dim(0xb9a3c9)
        .line(0x4a3a6e)
        .glass(0x120c22)
        .knob(Knob::Cream, 0xf4dcb4)
        .faces(Face::Sans, Face::Poster)
        .round(9.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Rise::new(rate)),
    face: face::draw,
    ..Spec::BASE
};

/// What the sound tells the window.
pub mod cell {
    /// 0 nothing, 1 waits, 2 climbs, 3 at the top, 4 falls, 5 rings.
    pub const STAGE: usize = 0;
    pub const CLIMB: usize = 1;
    pub const FALL: usize = 2;
    /// Beats until it lands.
    pub const LEFT: usize = 3;
    pub const LOUD: usize = 4;
    pub const HIT: usize = 5;
    pub const LANDED: usize = 6;
    pub const PITCH: usize = 7;
    pub const KEY: usize = 8;
    pub const TAP: usize = 9;
    /// The move of the library that sounds, or -1.
    pub const LIB: usize = 10;
    pub const LOW: usize = 11;
    /// Beats of the whole climb.
    pub const LONG: usize = 12;
}

/// Moves at once, and two more for those that are fading.
const VOICES: usize = 7;
const AT_ONCE: usize = 5;

struct Rise {
    voices: Vec<Voice>,
    set: [f32; 12],
    seen: u32,
    count: u32,
    newest: usize,
    wheel: f32,
    wheel_now: f32,
    bend: f32,
    /// Where the song should be now, to notice when it jumps.
    expected: f64,
    landed: f32,
}

impl Rise {
    fn new(rate: f32) -> Self {
        library();
        Self {
            voices: (0..VOICES).map(|_| Voice::new(rate)).collect(),
            set: FIRST_SET,
            seen: 0,
            count: 0,
            newest: 0,
            wheel: 0.0,
            wheel_now: 0.0,
            bend: 0.0,
            expected: 0.0,
            landed: 0.0,
        }
    }

    /// Loops and jumps of the song take the moves along.
    fn follow(&mut self, ctx: &Ctx) {
        let by = ctx.beat - self.expected;
        if by.abs() > 1e-4 {
            // Small differences are the host's rounding: there the line counts, not the way.
            if by.abs() > 0.05 {
                self.voices.iter_mut().for_each(|v| v.shift(by));
            }
            self.expected = ctx.beat;
        }
    }
}

/// White keys double the length, black ones add a half to the white key on their left.
pub fn length_of(key: u8, bar: f64) -> f64 {
    let (choice, half) = match key % 12 {
        0 => (2, false),
        1 => (2, true),
        2 => (3, false),
        3 => (3, true),
        4 => (4, false),
        5 => (5, false),
        6 => (5, true),
        7 => (6, false),
        8 => (6, true),
        9 => (7, false),
        10 => (7, true),
        _ => (8, false),
    };
    time::beats(choice, bar) * if half { 1.5 } else { 1.0 }
}

impl Engine for Rise {
    fn event(&mut self, event: Event, v: &Values, ctx: &mut Ctx) {
        self.follow(ctx);
        match event {
            Event::On { key, vel, .. } => {
                let live = Move::read(v);
                let mode = live.pick(P::KEY_MODE);
                let all = library();
                let lib = (mode == 2).then(|| (self.set[key as usize % 12].max(0.0) as usize).min(all.len() - 1));
                let mv = lib.map_or(&live, |k| &all[k]);
                let bar = v[P::BAR] as f64;
                let long = if mode == 1 { length_of(key, bar) } else { time::beats(mv.pick(P::CLIMB), bar) };
                let line = if ctx.playing { time::line(mv.pick(P::LANDS), bar) } else { 0.0 };
                let plan = time::plan(ctx.beat, long, line);
                // One landing has one hit, one roll and one wind, however many keys go there.
                let shared = mode == 0 && self.voices.iter().any(|x| x.goes_to(plan.land) && !x.only_tones);
                if shared && live.gain(P::TONE) == 0.0 {
                    return;
                }
                let note = if mode == 0 { key as f32 } else { (key - key % 12) as f32 };
                if self.voices.iter().filter(|x| x.is_busy()).count() >= AT_ONCE
                    && let Some(oldest) = self.voices.iter_mut().filter(|x| x.is_busy()).min_by_key(|x| x.number)
                {
                    oldest.fade_out();
                }
                let slot = (0..VOICES)
                    .find(|k| self.voices[*k].is_off())
                    .unwrap_or_else(|| (0..VOICES).min_by_key(|k| (self.voices[*k].is_busy(), self.voices[*k].number)).unwrap_or(0));
                self.count = self.count.wrapping_add(1);
                self.newest = slot;
                self.voices[slot].start(key, note, vel, plan, lib, shared, self.count);
            }
            Event::Off { key, .. } => {
                let live = Move::read(v);
                let all = library();
                for x in self.voices.iter_mut().filter(|x| x.is_held(key)) {
                    let mv = x.lib.map_or(&live, |k| &all[k]);
                    x.let_go(mv, ctx);
                }
            }
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Cc { cc: 1, value, .. } => self.wheel = value,
            Event::Panic => self.voices.iter_mut().for_each(Voice::fade_out),
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        self.follow(ctx);
        let n = io.l.len();
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen {
            let mut set = FIRST_SET;
            if ctx.shared.copy("set", &mut set) {
                self.set = set;
                self.seen = changed;
            }
        }
        self.wheel_now += (self.wheel - self.wheel_now) * 0.06;
        if self.voices.iter().any(|x| !x.is_off()) {
            let live = Move::read(v);
            let all = library();
            let bar = v[P::BAR] as f64;
            let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
            for x in self.voices.iter_mut().filter(|x| !x.is_off()) {
                let mv = x.lib.map_or(&live, |k| &all[k]);
                x.render(&mut l[..n], &mut r[..n], mv, ctx, bar, self.wheel_now, self.bend);
                if std::mem::take(&mut x.has_landed) {
                    self.landed = (self.landed + 1.0) % 1024.0;
                }
            }
            let level = db(v[P::LEVEL]);
            for k in 0..n {
                io.l[k] += soft(l[k] * level);
                io.r[k] += soft(r[k] * level);
            }
        }
        self.expected = ctx.beat + ctx.beats_per_sample() * n as f64;
        let x = &self.voices[self.newest];
        ctx.probe(cell::STAGE, x.stage_number());
        ctx.probe(cell::CLIMB, x.p);
        ctx.probe(cell::FALL, x.u);
        ctx.probe(cell::LEFT, x.beats_left as f32);
        ctx.probe(cell::LOUD, self.voices.iter().map(|x| x.loud).fold(0.0, f32::max));
        ctx.probe(cell::HIT, self.voices.iter().map(|x| x.shock).fold(0.0, f32::max));
        ctx.probe(cell::LANDED, self.landed);
        ctx.probe(cell::PITCH, x.semis);
        ctx.probe(cell::KEY, x.key as f32);
        ctx.probe(cell::TAP, self.voices.iter().map(|x| x.tapped).fold(0.0, f32::max));
        ctx.probe(cell::LIB, x.lib.map_or(-1.0, |k| k as f32));
        ctx.probe(cell::LONG, x.climb_beats());
        ctx.probe(cell::LOW, self.voices.iter().map(|x| x.low).fold(0.0, f32::max));
    }
}
