//! Voicewright: puts a voice in tune, from nothing that anybody would notice to the hard steps
//! of a machine, by itself or note by note along the song.

mod face;
pub mod notes;
mod song;
mod sounds;
pub mod track;
pub mod tune;

use crate::pitch::{Cycles, Ear, Sinc, Singer, Splicer, Sung, Tape, ratio};
use crate::scales::{SCALES, key_of};
use notes::{LINE, MOST, Note, SIZE, TABLE};
use std::any::Any;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use track::{FINE, PLACES, Place, Track};
use tune::{Aim, Goals, Set, Tuner};
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, NOTES, SLICE, Shared, Spec, TEMPERAMENT_NAMES, Tuning, Unit, Values, params};
use wright_dsp::{db, glide, hz, mix, to_db};

const OWN: &[&str] = &["As the scale", "On", "Off", "Leave alone"];

params! { P {
    "Scale" {
        KEY = Def::pick("key", "Key", NOTES, 0),
        SCALE = Def::pick("scale", "Scale", SCALES, 0),
        NOTE_C = Def::pick("note_c", "C", OWN, 0),
        NOTE_CS = Def::pick("note_cs", "C#", OWN, 0),
        NOTE_D = Def::pick("note_d", "D", OWN, 0),
        NOTE_DS = Def::pick("note_ds", "D#", OWN, 0),
        NOTE_E = Def::pick("note_e", "E", OWN, 0),
        NOTE_F = Def::pick("note_f", "F", OWN, 0),
        NOTE_FS = Def::pick("note_fs", "F#", OWN, 0),
        NOTE_G = Def::pick("note_g", "G", OWN, 0),
        NOTE_GS = Def::pick("note_gs", "G#", OWN, 0),
        NOTE_A = Def::pick("note_a", "A", OWN, 0),
        NOTE_AS = Def::pick("note_as", "A#", OWN, 0),
        NOTE_B = Def::pick("note_b", "B", OWN, 0),
        CONCERT = Def::num("concert", "Concert A", 380.0, 480.0, 440.0, Unit::Hz),
        TEMPER = Def::pick("temper", "Temperament", TEMPERAMENT_NAMES, 0)
    }
    "Correction" {
        SPEED = Def::secs("speed", "Retune", 0.0, 0.8, 0.035),
        AMOUNT = Def::pct("amount", "Strength", 1.0),
        GLIDE = Def::secs("glide", "Glide", 0.0, 1.0, 0.0),
        HUMAN = Def::pct("human", "Humanise", 0.25),
        FLEX = Def::pct("flex", "Only when close", 0.0),
        SLACK = Def::cents("slack", "Let pass", 0.0, 60.0, 0.0),
        OWN_VIB = Def::num("own_vib", "Own vibrato", 0.0, 2.5, 1.0, Unit::Percent),
        STEADY = Def::switch("steady", "Vibrato never changes the note", true),
        MODE = Def::pick("mode", "Engine", &["Natural", "Classic"], 0),
        TYPE = Def::pick("type", "Voice", &["Any voice", "Soprano", "Alto and tenor", "Baritone and bass", "Instrument"], 0),
        STRICT = Def::pct("strict", "Tracking", 0.5)
    }
    "Vibrato" {
        VIB_SHAPE = Def::pick("vib_shape", "Shape", &["Off", "Sine", "Triangle", "Square", "Rise"], 0),
        VIB_RATE = Def::hz("vib_rate", "Speed", 0.2, 12.0, 5.4),
        VIB_DEPTH = Def::cents("vib_depth", "Pitch", 0.0, 200.0, 35.0),
        VIB_LOUD = Def::pct("vib_loud", "Loudness", 0.15),
        VIB_THROAT = Def::pct("vib_throat", "Throat", 0.0),
        VIB_DELAY = Def::secs("vib_delay", "Begins after", 0.0, 2.0, 0.25),
        VIB_RISE = Def::secs("vib_rise", "Grows for", 0.0, 2.0, 0.35),
        VIB_WANDER = Def::pct("vib_wander", "Irregular", 0.3)
    }
    "Voice" {
        KEEP = Def::switch("keep", "Keep the throat", true),
        THROAT = Def::semi("throat", "Throat", -12.0, 12.0, 0.0),
        TRANSPOSE = Def::whole("transpose_by", "Transpose", -24.0, 24.0, 0.0),
        IN_KEY = Def::switch("in_key", "Stay in the scale", false),
        DETUNE = Def::cents("detune", "Detune", -100.0, 100.0, 0.0),
        BLEND = Def::pct("blend", "Mix", 1.0)
    }
    "Keyboard" {
        KEYS = Def::pick("keys", "Played keys", &["Do nothing", "Are the scale", "Are sung", "In any octave"], 0),
        EMPTY = Def::pick("empty", "Without a key", &["As the scale", "Leave alone", "The last key"], 0),
        BEND = Def::whole("bend_range", "Bend range", 0.0, 24.0, 2.0),
        WHEEL = Def::cents("wheel", "Wheel adds vibrato", 0.0, 200.0, 60.0)
    }
    "Song" {
        DRAWN = Def::switch("drawn", "Use the notes of the song", true),
        OUTSIDE = Def::pick("outside", "Notes nobody changed", &["Correct them", "Leave alone"], 0),
        LISTEN = Def::switch("listen", "Listen while the song plays", true),
        DELAY = Def::pick("path", "Delay", &["Studio", "Live"], 0).personal()
    }
} }

/// Table that remembers which delay the host was told. The parameter itself is not known yet
/// when the host asks.
pub const PATH: &str = "my path";

pub const SPEC: Spec = Spec {
    name: "Voicewright",
    id: "voicewright",
    tagline: "Pitch correction from invisible to robotic, with notes you can move along the song",
    family: Family::Effect,
    size: (1180.0, 660.0),
    theme: Theme::new(0x07080b, 0x14161b, 0xe9edf2, 0x35e0ff)
        .second(0xff4fa3)
        .glass(0x04060a)
        .dim(0x8a929e)
        .line(0x2a2e37)
        .knob(Knob::Metal, 0xb9bfc9)
        .surface(Surface::Brushed)
        .faces(Face::Sans, Face::Light)
        .round(7.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Voice::new(rate, shared)),
    heavy: Some(|order, shared, _| {
        tidy(order, shared);
        Box::new(()) as Box<dyn Any + Send>
    }),
    face: face::draw,
    ..Spec::BASE
};

/// Places in the probes for the window.
pub mod seen {
    pub const SUNG: usize = 0;
    pub const OUT: usize = 1;
    pub const GOAL: usize = 2;
    pub const CLEAR: usize = 3;
    pub const KEY: usize = 4;
    pub const MINOR: usize = 5;
    pub const SURE: usize = 6;
    pub const OFF: usize = 7;
    pub const BEAT: usize = 8;
    pub const PLAYING: usize = 9;
    pub const LEVEL: usize = 10;
    pub const DELAY: usize = 11;
    pub const TEMPO: usize = 12;
    /// Twelve: how long each note was sung.
    pub const SHARE: usize = 16;
}

/// Beside the sound: brings the saved track back, and makes notes of what was heard.
fn tidy(order: &[f32; 12], shared: &Shared) {
    let track = track::of(shared);
    if track.end.load(Relaxed) == 0
        && let Some(t) = shared.array("my track")
    {
        track.read_table(&t);
    }
    // While the song plays, the note that is being sung is not finished yet.
    let to = if order[1] > 0.5 { (order[2] as usize).saturating_sub(40) } else { track.end.load(Relaxed) };
    if order[0] > 0.0 {
        let mut all = notes::load(shared);
        if notes::fill(&track, &mut all, to, order[1] > 0.5) {
            notes::save(shared, &mut all);
        }
        if order[1] < 0.5 {
            let t = track.table();
            if !t.is_empty() && shared.array("my track").as_ref() != Some(&t) {
                shared.set_array("my track", t);
            }
        }
    }
}

struct Voice {
    rate: f32,
    delay: i64,
    ear: Ear,
    tapes: [Tape; 2],
    sinc: Arc<Sinc>,
    cycles: Cycles,
    singer: Singer,
    splicer: Splicer,
    /// 0 while the swings are sung again, 1 while they are spliced.
    old_way: f32,
    tuner: Tuner,
    goals: Goals,
    goals_for: ([f32; 16], u32),
    own_cents: [f32; 12],
    keys: Vec<u8>,
    last_key: Option<u8>,
    bend: f32,
    wheel: f32,
    track: Arc<Track>,
    notes: Vec<f32>,
    line: Vec<f32>,
    seen: u32,
    /// The note of the song that counts now, the one before, and how far the change is.
    now: (i32, i32, f32),
    pass: f32,
    written: usize,
    unsaved: bool,
    order_in: f32,
    order_at: f32,
    live_in: f32,
    /// Seconds each note was sung, and the average distance from equal temperament.
    share: [f32; 12],
    off: (f32, f32, f32),
    key_in: f32,
    sung: f32,
    gain: f32,
    lit: [f32; 4],
}

/// Longest line that somebody can draw, in places.
const DRAWN: usize = 16_384;
const AHEAD: f32 = 0.005;

impl Drop for Voice {
    fn drop(&mut self) {
        track::leave(&self.track);
    }
}

impl Voice {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let live = shared.array(PATH).and_then(|t| t.first().copied()).unwrap_or(0.0) > 0.5;
        let track = track::mine(shared);
        Self {
            rate,
            delay: (rate * if live { 0.003 } else { 0.029 }) as i64,
            ear: Ear::new(rate, 55.0, 1400.0),
            tapes: [Tape::new((rate * 0.2) as usize), Tape::new((rate * 0.2) as usize)],
            sinc: Sinc::shared(),
            cycles: Cycles::new(rate),
            singer: Singer::new(rate),
            splicer: Splicer::new(rate),
            old_way: if live { 1.0 } else { 0.0 },
            tuner: Tuner::default(),
            goals: Goals::default(),
            goals_for: ([f32::NAN; 16], 0),
            own_cents: [0.0; 12],
            keys: Vec::with_capacity(128),
            last_key: None,
            bend: 0.0,
            wheel: 0.0,
            track,
            notes: vec![0.0; 1 + MOST * SIZE],
            line: vec![0.0; 1 + 2 * DRAWN],
            seen: 0,
            now: (-1, -1, 1.0),
            pass: 0.0,
            written: 0,
            unsaved: false,
            order_in: 0.0,
            order_at: 0.0,
            live_in: 0.0,
            share: [0.0; 12],
            off: (0.0, 0.0, 0.0),
            key_in: 0.0,
            sung: 0.0,
            gain: 1.0,
            lit: [0.0; 4],
        }
    }

    fn prepare(&mut self, v: &Values, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen {
            self.notes[0] = 0.0;
            self.line[0] = 0.0;
            self.own_cents = [0.0; 12];
            let all = ctx.shared.copy(TABLE, &mut self.notes)
                && ctx.shared.copy(LINE, &mut self.line)
                && ctx.shared.copy("cents", &mut self.own_cents);
            if all {
                self.seen = changed;
            }
        }
        let mut now = [0f32; 16];
        for (k, x) in now.iter_mut().enumerate() {
            *x = v.nth(P::KEY, k);
        }
        if (now, self.seen) != self.goals_for {
            self.goals_for = (now, self.seen);
            let tuning = Tuning::new(now[14], (now[15] as usize).min(TEMPERAMENT_NAMES.len() - 2), v.pick(P::KEY), &[]);
            self.goals.tune(&tuning, &self.own_cents);
        }
        let own: [usize; 12] = std::array::from_fn(|k| v.nth(P::NOTE_C, k) as usize);
        self.goals.from_scale(v.pick(P::SCALE), v.pick(P::KEY), &own);
        if v.pick(P::KEYS) == 1 && (!self.keys.is_empty() || v.pick(P::EMPTY) > 0) {
            let last = self.last_key.filter(|_| v.pick(P::EMPTY) == 2);
            let keys = &self.keys;
            let on = |k: usize| {
                if keys.is_empty() {
                    last.is_some_and(|l| l as usize % 12 == k % 12)
                } else {
                    keys.iter().any(|h| *h as usize % 12 == k % 12)
                }
            };
            for (k, a) in self.goals.aim.iter_mut().enumerate() {
                *a = if keys.is_empty() && last.is_none() {
                    Aim::Leave
                } else if on(k) {
                    Aim::On
                } else {
                    Aim::Off
                };
            }
        }
    }

    /// The note that the keyboard wants, if it wants one.
    fn forced(&self, v: &Values) -> Option<f32> {
        let how = v.pick(P::KEYS);
        if how < 2 || self.sung <= 0.0 {
            return None;
        }
        let sung = self.sung;
        let place = |k: u8| {
            let p = self.goals.pitch[k as usize & 127];
            if how == 3 { p + 12.0 * ((sung - p) / 12.0).round() } else { p }
        };
        let near = |a: &f32, b: &f32| (a - sung).abs().total_cmp(&(b - sung).abs());
        // The newest key wins if they are sung as they are, the closest one if octaves are free.
        let held = if how == 2 { self.keys.last().map(|k| place(*k)) } else { self.keys.iter().map(|k| place(*k)).min_by(near) };
        held.or_else(|| self.last_key.filter(|_| v.pick(P::EMPTY) == 2).map(place))
    }

    fn note(&self, k: i32) -> Note {
        let at = 1 + k.max(0) as usize * SIZE;
        Note::read(&self.notes[at..at + SIZE])
    }

    /// The note of the song at this place.
    fn find(&self, beat: f64) -> i32 {
        let count = (self.notes[0] as usize).min(MOST);
        let from = |k: usize| self.notes[1 + k * SIZE] as f64 + self.notes[2 + k * SIZE] as f64;
        let (mut a, mut b) = (0, count);
        while a < b {
            let m = (a + b) / 2;
            if from(m) <= beat { a = m + 1 } else { b = m }
        }
        if a == 0 || self.note(a as i32 - 1).to <= beat { -1 } else { a as i32 - 1 }
    }

    /// The line that somebody drew at this place.
    fn drawn(&self, beat: f64) -> Option<f32> {
        let count = (self.line[0] as usize).min(DRAWN);
        if count < 2 {
            return None;
        }
        let place = (beat * FINE) as f32;
        let at = |k: usize| (self.line[1 + 2 * k], self.line[2 + 2 * k]);
        let (mut a, mut b) = (0, count);
        while a < b {
            let m = (a + b) / 2;
            if at(m).0 <= place { a = m + 1 } else { b = m }
        }
        if a == 0 || a >= count {
            return None;
        }
        let (p, q) = (at(a - 1), at(a));
        (q.0 - p.0 <= 8.0).then(|| mix(p.1, q.1, (place - p.0) / (q.0 - p.0)))
    }

    /// What the notes of the song say here: how far to move, throat and gain. `alone` is what
    /// the automatic side would do.
    fn along(&mut self, beat: f64, sung: f32, alone: f32, seconds: f32, per_second: f64) -> (f32, f32, f32) {
        let ahead = self.find(beat + 0.02 * per_second);
        if ahead != self.now.0 {
            self.now = (ahead, self.now.0, 0.0);
        }
        let place = (beat * FINE).max(0.0) as usize;
        let slow = self.track.slow(place, (0.13 * per_second * FINE) as usize).unwrap_or(sung);
        let one = |k: i32, me: &Self| {
            if k < 0 || k >= me.notes[0] as i32 {
                return (alone, 0.0, 1.0);
            }
            let n = me.note(k);
            if !n.mine {
                (alone, 0.0, 1.0)
            } else {
                (if sung > 0.0 { n.shift(sung, slow) } else { 0.0 }, n.throat, if n.mute { 0.0 } else { db(n.gain) })
            }
        };
        let new = one(self.now.0, self);
        let time = if self.now.0 >= 0 { self.note(self.now.0).glide } else { 0.04 };
        self.now.2 = (self.now.2 + seconds / time.max(0.004)).min(1.0);
        if self.now.2 >= 1.0 {
            return new;
        }
        let old = one(self.now.1, self);
        let t = self.now.2 * self.now.2 * (3.0 - 2.0 * self.now.2);
        (mix(old.0, new.0, t), mix(old.1, new.1, t), mix(old.2, new.2, t))
    }

    fn write_down(&mut self, v: &Values, ctx: &Ctx, n: usize) {
        let f = self.ear.frame();
        let sung = Place { note: self.ear.note(f.period), level: ((to_db(f.level) + 60.0) / 60.0).clamp(0.0, 1.0), heard: true };
        if ctx.playing && v.on(P::LISTEN) {
            let beat = ctx.beat + (n as i64 - (self.ear.calm.now - f.at)) as f64 * ctx.beats_per_sample();
            if beat >= 0.0 && beat < PLACES as f64 / FINE {
                let place = (beat * FINE) as usize;
                // Quick songs have more than one moment per place, slow ones less.
                let from = if place > self.written && place - self.written < 12 { self.written + 1 } else { place };
                for k in from..=place {
                    self.track.write(k, sung);
                }
                self.written = place;
                self.unsaved = true;
            }
        }
        if f.period > 0.0 && f.level > 0.003 {
            // The average over one swing of vibrato, if one note was held for so long.
            let (mut sum, mut low, mut high) = (0f32, f32::MAX, f32::MIN);
            const LONG: usize = 45;
            for k in 0..LONG {
                let p = self.ear.note(self.ear.older(k).period);
                (sum, low, high) = (sum + p, low.min(p), high.max(p));
            }
            if low > 0.0 && high - low < 1.6 {
                let note = sum / LONG as f32;
                let seconds = 0.004;
                let angle = note.fract() * std::f32::consts::TAU;
                let old = 1.0 - seconds * 0.05;
                self.off = (self.off.0 * old + angle.cos() * seconds, self.off.1 * old + angle.sin() * seconds, self.off.2 * old + seconds);
                let k = (note - self.away()).round().rem_euclid(12.0) as usize % 12;
                for s in &mut self.share {
                    *s *= 1.0 - seconds / 45.0;
                }
                self.share[k] += seconds;
            }
        }
    }

    /// How far the whole singer is from 440 Hz, in semitones. Nothing, if every note is off in
    /// another direction: then it is the notes that are wrong, and not the piano.
    fn away(&self) -> f32 {
        let (x, y, all) = self.off;
        if all < 1.0 || x.hypot(y) < 0.6 * all { 0.0 } else { y.atan2(x) / std::f32::consts::TAU }
    }

    fn show(&mut self, ctx: &Ctx, n: usize) {
        let seconds = n as f32 / self.rate;
        self.live_in -= seconds;
        if self.live_in <= 0.0 {
            self.live_in += 0.01;
            let level = ((to_db(self.lit[3]) + 60.0) / 60.0).clamp(0.0, 1.0);
            self.track.push_live(Place { note: self.lit[0], level, heard: true }, Place { note: self.lit[1], level, heard: true });
            ctx.probe(seen::SUNG, self.lit[0]);
            ctx.probe(seen::OUT, self.lit[1]);
            ctx.probe(seen::GOAL, self.lit[2]);
            ctx.probe(seen::LEVEL, level);
            ctx.probe(seen::CLEAR, self.ear.frame().clear);
            ctx.probe(seen::BEAT, (ctx.beat - self.delay as f64 * ctx.beats_per_sample()) as f32);
            ctx.probe(seen::PLAYING, ctx.playing as u8 as f32);
            ctx.probe(seen::DELAY, self.delay as f32 / self.rate);
            ctx.probe(seen::TEMPO, ctx.tempo);
        }
        self.key_in -= seconds;
        if self.key_in <= 0.0 {
            self.key_in += 0.4;
            let total: f32 = self.share.iter().sum();
            let (key, minor, sure) = key_of(&self.share);
            ctx.probe(seen::KEY, key as f32);
            ctx.probe(seen::MINOR, minor as u8 as f32);
            ctx.probe(seen::SURE, if total > 1.5 { sure } else { 0.0 });
            ctx.probe(seen::OFF, if total > 1.5 { self.away() } else { 0.0 });
            for (k, s) in self.share.iter().enumerate() {
                ctx.probe(seen::SHARE + k, s / total.max(0.01));
            }
        }
    }
}

impl Engine for Voice {
    fn event(&mut self, e: Event, _v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key, .. } => {
                self.keys.retain(|k| *k != key);
                if self.keys.len() < 120 {
                    self.keys.push(key);
                }
                self.last_key = Some(key);
                ctx.shared.set_held(key, true);
            }
            Event::Off { key, .. } => {
                self.keys.retain(|k| *k != key);
                ctx.shared.set_held(key, false);
            }
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Cc { cc: 1, value, .. } => self.wheel = value,
            Event::Panic | Event::Cc { cc: 120 | 123, .. } => {
                for k in self.keys.drain(..) {
                    ctx.shared.set_held(k, false);
                }
                self.last_key = None;
                self.bend = 0.0;
                self.wheel = 0.0;
            }
            _ => {}
        }
    }

    fn latency(&self) -> usize {
        self.delay as usize
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let seconds = n as f32 / self.rate;
        self.prepare(v, ctx);
        let live = v.pick(P::DELAY) == 1;
        self.ear.quick = live;
        self.ear.strict = v[P::STRICT];
        let (low, high) = [(55.0, 1400.0), (160.0, 1400.0), (85.0, 950.0), (55.0, 520.0), (55.0, 1400.0)][v.pick(P::TYPE).min(4)];
        self.ear.limit(low, high);
        let mut same = true;
        for i in 0..n {
            let (a, b) = (io.l[i], io.r[i]);
            same &= a == b;
            self.tapes[0].push(a);
            self.tapes[1].push(b);
            if self.ear.push(0.5 * (a + b)) {
                self.write_down(v, ctx, i + 1);
            }
        }
        let now = self.tapes[0].now;
        // The first sample that comes out, and the moment that is decided about.
        let first = now - self.delay - n as i64 + 1;
        let old = live || v.pick(P::MODE) == 1;
        let ahead = if live { now } else { first + (AHEAD * self.rate) as i64 };
        let frame = self.ear.when(ahead);
        let sung = self.ear.note(frame.period);
        self.sung = sung;
        let set = Set {
            amount: v[P::AMOUNT],
            speed: v[P::SPEED],
            glide: v[P::GLIDE],
            human: v[P::HUMAN],
            flex: v[P::FLEX],
            slack: v[P::SLACK] / 100.0,
            own: v[P::OWN_VIB],
            steady: v.on(P::STEADY) && v.pick(P::MODE) == 0,
            hard: v.pick(P::MODE) == 1,
            transpose: v[P::TRANSPOSE],
            in_key: v.on(P::IN_KEY),
            shape: if self.wheel > 0.01 { v.pick(P::VIB_SHAPE).max(1) } else { v.pick(P::VIB_SHAPE) },
            rate: v[P::VIB_RATE],
            depth: (if v.pick(P::VIB_SHAPE) > 0 { v[P::VIB_DEPTH] } else { 0.0 } + self.wheel * v[P::WHEEL]) / 100.0,
            delay: v[P::VIB_DELAY],
            rise: v[P::VIB_RISE],
            wander: v[P::VIB_WANDER],
        };
        let forced = self.forced(v);
        let moved = self.tuner.step((sung > 0.0).then_some(sung), &self.goals, forced, self.bend * v[P::BEND], &set, seconds);
        let (mut shift, mut throat, mut gain) = (moved.shift, 0.0, 1.0);
        let per_second = ctx.tempo as f64 / 60.0;
        let beat = ctx.beat - (now - n as i64 + 1 - ahead) as f64 * ctx.beats_per_sample();
        if ctx.playing && v.on(P::DRAWN) {
            let alone = if v.pick(P::OUTSIDE) == 1 { 0.0 } else { shift };
            (shift, throat, gain) = self.along(beat, sung, alone, seconds, per_second);
            if let Some(line) = self.drawn(beat)
                && sung > 0.0
            {
                shift = line - sung;
            }
        }
        shift += v[P::DETUNE] / 100.0;
        throat += v[P::THROAT] + moved.wave * v[P::VIB_THROAT] * 2.0;
        gain *= db(moved.wave * v[P::VIB_LOUD] * 6.0);
        let out_note = if sung > 0.0 { sung + shift.clamp(-48.0, 48.0) } else { 0.0 };
        if ctx.playing && beat >= 0.0 {
            self.track.write_out((beat * FINE) as usize, Place { note: out_note, level: 0.0, heard: true });
        }
        self.lit = [
            sung,
            out_note,
            if let Some(f) = forced { f } else { self.tuner.key.filter(|_| sung > 0.0).map_or(0.0, |k| self.goals.pitch[k]) },
            frame.level,
        ];

        let before = self.gain;
        self.gain += (gain - self.gain) * glide(0.006, self.rate / n as f32);
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let was = self.old_way;
        let goal = old as u8 as f32;
        self.old_way += (goal - self.old_way).clamp(-seconds / 0.02, seconds / 0.02);
        let period = if out_note > 0.0 { self.rate / hz(out_note) } else { 0.0 };
        let loose = if v.on(P::KEEP) { 0.0 } else { 1.0 };
        self.cycles.follow(&self.ear, first + n as i64 + (frame.period.max(self.rate * 0.005) * 1.7) as i64);
        if was < 1.0 || self.old_way < 1.0 {
            let how = Sung { period, throat: ratio(throat), loose, ..Sung::default() };
            let level = ((1.0 - was) * before, (1.0 - self.old_way) * self.gain);
            if same {
                self.singer.run([&self.tapes[0]], &self.sinc, &self.cycles, first, &how, level, [&mut l[..n]]);
            } else {
                self.singer.run([&self.tapes[0], &self.tapes[1]], &self.sinc, &self.cycles, first, &how, level, [&mut l[..n], &mut r[..n]]);
            }
        }
        if was > 0.0 || self.old_way > 0.0 {
            let level = (was * before, self.old_way * self.gain);
            let by = if frame.period > 0.0 { frame.period / period.max(1.0) } else { 1.0 };
            // The place that is read wanders by one swing, so the middle of its way is the delay.
            let least = if live { 18.0 } else { (self.delay as f64 - 0.6 * frame.period as f64).max(18.0) };
            if same {
                self.splicer.run([&self.tapes[0]], &self.ear.calm, &self.sinc, least, by, frame.period, level, [&mut l[..n]]);
            } else {
                self.splicer.run(
                    [&self.tapes[0], &self.tapes[1]],
                    &self.ear.calm,
                    &self.sinc,
                    least,
                    by,
                    frame.period,
                    level,
                    [&mut l[..n], &mut r[..n]],
                );
            }
        }
        if same {
            r[..n].copy_from_slice(&l[..n]);
        }
        let wet = v[P::BLEND];
        for i in 0..n {
            let at = first + i as i64;
            io.l[i] = mix(self.tapes[0].at(at), l[i], wet);
            io.r[i] = mix(self.tapes[1].at(at), r[i], wet);
        }
        // Now and then somebody has to look at what was written down.
        self.order_in -= seconds;
        if self.unsaved && (self.order_in <= 0.0 || !ctx.playing) {
            self.order_in = 2.0;
            self.unsaved = false;
            self.pass += 1.0;
            self.order_at = self.written as f32;
        }
        ctx.order([self.pass, ctx.playing as u8 as f32, self.order_at, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        self.show(ctx, n);
    }
}

/// Changes a few notes, to show in a picture what that looks like.
#[cfg(any(test, feature = "pictures"))]
pub fn example(shared: &Shared) {
    let mut all = notes::load(shared);
    for (k, target, wobble) in [(1usize, 60.0, 0.4), (2, 65.0, 0.0), (5, 64.0, 0.5), (6, 67.0, 1.0)] {
        if let Some(n) = all.get_mut(k) {
            *n = Note { target, wobble, drift: 0.2, mine: true, ..*n };
        }
    }
    if let Some(n) = all.get_mut(8) {
        n.mute = true;
        n.mine = true;
    }
    notes::save(shared, &mut all);
}

#[cfg(test)]
mod tests;
