//! Harmonywright: up to eight more singers from one voice, in the key, at fixed distances or on
//! the keys that are played, each with a throat, a place and faults of its own.

mod face;
mod sounds;

use crate::kit::ceiling;
use crate::pitch::{Cycles, Ear, Sinc, Singer, Sung, Tape, ratio};
use crate::scales::{SCALES, climb};
use crate::voicewright::tune::{Goals, Set, Tuner};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, NOTES, SLICE, Shared, Spec, Values, params};
use wright_dsp::osc::sine;
use wright_dsp::store::Later;
use wright_dsp::{Pole, Rng, db, glide, hz, mix, pan, to_db};

params! { P {
    "Notes" {
        SOURCE = Def::pick("source", "Voices sing", &["In the scale", "Fixed distances", "Played keys", "Keys near the lead"], 0),
        KEY = Def::pick("key", "Key", NOTES, 0),
        SCALE = Def::pick("scale", "Scale", SCALES, 1),
        SCENE = Def::pick("scene", "Chord", &["1", "2", "3", "4", "5", "6"], 0),
        LOW_KEYS = Def::switch("low_keys", "C1 to F1 choose the chord", true),
        LATCH = Def::switch("latch", "Keys stay", false),
        GLIDE = Def::secs("glide", "Glide", 0.0, 0.6, 0.03),
        IN_TUNE = Def::pct("in_tune", "In tune", 1.0),
        FOLLOW = Def::pct("follow", "Follow the lead", 0.6),
        BEND = Def::whole("bend_range", "Bend", 0.0, 24.0, 2.0)
    }
    "Lead" {
        LEAD = Def::db("lead", "Lead", -60.0, 6.0, 0.0),
        LEAD_PAN = Def::both("lead_pan", "Lead side", 0.0),
        LEAD_TUNE = Def::pct("lead_tune", "Tune the lead", 0.0),
        DOUBLE = Def::pct("double", "Double", 0.0),
        DOUBLE_WIDE = Def::pct("double_wide", "Double width", 0.8)
    }
    "People" {
        CHOIR = Def::pick("choir", "Singers per voice", &["1", "2", "3", "4"], 0),
        WIDE = Def::pct("wide", "Spread", 0.4),
        LOOSE = Def::pct("loose", "Loose pitch", 0.35),
        TIMING = Def::pct("timing", "Loose timing", 0.35),
        SIZES = Def::pct("sizes", "Different throats", 0.4),
        SCOOP = Def::pct("scoop", "Scoops", 0.2),
        VIB_RATE = Def::hz("vib_rate", "Vibrato speed", 2.0, 9.0, 5.3),
        VIB_DELAY = Def::secs("vib_delay", "Vibrato after", 0.0, 1.5, 0.25)
    }
    "Tone" {
        CROWD = Def::db("crowd", "All voices", -40.0, 6.0, 0.0),
        THROATS = Def::semi("throats", "All throats", -8.0, 8.0, 0.0),
        HISS = Def::pct("hiss", "S and breath", 0.35),
        DARK = Def::pct("dark", "Softer", 0.15),
        EVEN = Def::switch("even", "Keep the loudness", true),
        FREEZE = Def::switch("freeze", "Freeze", false),
        MOVE = Def::pct("move", "Frozen movement", 0.4),
        DELAY = Def::pick("path", "Delay", &["Studio", "Live"], 0).personal()
    }
    "Voice 1" {
        ON_1 = Def::switch("on_1", "On", true),
        LEVEL_1 = Def::db("level_1", "Level", -40.0, 6.0, -5.0),
        PAN_1 = Def::both("pan_1", "Side", -0.45),
        THROAT_1 = Def::semi("throat_1", "Throat", -8.0, 8.0, 0.0),
        LATE_1 = Def::secs("late_1", "Late", 0.0, 0.25, 0.008),
        CENTS_1 = Def::cents("cents_1", "Detune", -50.0, 50.0, 0.0),
        VIB_1 = Def::cents("vib_1", "Vibrato", 0.0, 120.0, 0.0)
    }
    "Voice 2" {
        ON_2 = Def::switch("on_2", "On", true),
        LEVEL_2 = Def::db("level_2", "Level", -40.0, 6.0, -5.0),
        PAN_2 = Def::both("pan_2", "Side", 0.45),
        THROAT_2 = Def::semi("throat_2", "Throat", -8.0, 8.0, 0.0),
        LATE_2 = Def::secs("late_2", "Late", 0.0, 0.25, 0.013),
        CENTS_2 = Def::cents("cents_2", "Detune", -50.0, 50.0, 0.0),
        VIB_2 = Def::cents("vib_2", "Vibrato", 0.0, 120.0, 0.0)
    }
    "Voice 3" {
        ON_3 = Def::switch("on_3", "On", false),
        LEVEL_3 = Def::db("level_3", "Level", -40.0, 6.0, -5.0),
        PAN_3 = Def::both("pan_3", "Side", -0.75),
        THROAT_3 = Def::semi("throat_3", "Throat", -8.0, 8.0, 0.0),
        LATE_3 = Def::secs("late_3", "Late", 0.0, 0.25, 0.018),
        CENTS_3 = Def::cents("cents_3", "Detune", -50.0, 50.0, 0.0),
        VIB_3 = Def::cents("vib_3", "Vibrato", 0.0, 120.0, 0.0)
    }
    "Voice 4" {
        ON_4 = Def::switch("on_4", "On", false),
        LEVEL_4 = Def::db("level_4", "Level", -40.0, 6.0, -5.0),
        PAN_4 = Def::both("pan_4", "Side", 0.75),
        THROAT_4 = Def::semi("throat_4", "Throat", -8.0, 8.0, 0.0),
        LATE_4 = Def::secs("late_4", "Late", 0.0, 0.25, 0.011),
        CENTS_4 = Def::cents("cents_4", "Detune", -50.0, 50.0, 0.0),
        VIB_4 = Def::cents("vib_4", "Vibrato", 0.0, 120.0, 0.0)
    }
    "Voice 5" {
        ON_5 = Def::switch("on_5", "On", false),
        LEVEL_5 = Def::db("level_5", "Level", -40.0, 6.0, -5.0),
        PAN_5 = Def::both("pan_5", "Side", -0.2),
        THROAT_5 = Def::semi("throat_5", "Throat", -8.0, 8.0, 0.0),
        LATE_5 = Def::secs("late_5", "Late", 0.0, 0.25, 0.021),
        CENTS_5 = Def::cents("cents_5", "Detune", -50.0, 50.0, 0.0),
        VIB_5 = Def::cents("vib_5", "Vibrato", 0.0, 120.0, 0.0)
    }
    "Voice 6" {
        ON_6 = Def::switch("on_6", "On", false),
        LEVEL_6 = Def::db("level_6", "Level", -40.0, 6.0, -5.0),
        PAN_6 = Def::both("pan_6", "Side", 0.2),
        THROAT_6 = Def::semi("throat_6", "Throat", -8.0, 8.0, 0.0),
        LATE_6 = Def::secs("late_6", "Late", 0.0, 0.25, 0.016),
        CENTS_6 = Def::cents("cents_6", "Detune", -50.0, 50.0, 0.0),
        VIB_6 = Def::cents("vib_6", "Vibrato", 0.0, 120.0, 0.0)
    }
    "Voice 7" {
        ON_7 = Def::switch("on_7", "On", false),
        LEVEL_7 = Def::db("level_7", "Level", -40.0, 6.0, -5.0),
        PAN_7 = Def::both("pan_7", "Side", -1.0),
        THROAT_7 = Def::semi("throat_7", "Throat", -8.0, 8.0, 0.0),
        LATE_7 = Def::secs("late_7", "Late", 0.0, 0.25, 0.025),
        CENTS_7 = Def::cents("cents_7", "Detune", -50.0, 50.0, 0.0),
        VIB_7 = Def::cents("vib_7", "Vibrato", 0.0, 120.0, 0.0)
    }
    "Voice 8" {
        ON_8 = Def::switch("on_8", "On", false),
        LEVEL_8 = Def::db("level_8", "Level", -40.0, 6.0, -5.0),
        PAN_8 = Def::both("pan_8", "Side", 1.0),
        THROAT_8 = Def::semi("throat_8", "Throat", -8.0, 8.0, 0.0),
        LATE_8 = Def::secs("late_8", "Late", 0.0, 0.25, 0.02),
        CENTS_8 = Def::cents("cents_8", "Detune", -50.0, 50.0, 0.0),
        VIB_8 = Def::cents("vib_8", "Vibrato", 0.0, 120.0, 0.0)
    }
} }

pub const VOICES: usize = 8;
const CREW: usize = 4;
/// Six chords of eight distances each: steps of the scale or semitones.
pub const STEPS: &str = "steps";
pub const PATH: &str = "my path";

pub const SPEC: Spec = Spec {
    name: "Harmonywright",
    id: "harmonywright",
    tagline: "Eight more singers from one voice, in key, on your chords, or frozen in the air",
    family: Family::Effect,
    size: (1120.0, 680.0),
    theme: Theme::new(0xf4eee1, 0xfbf7ee, 0x2b2a33, 0xc8553d)
        .second(0x2f6f8f)
        .glass(0xfffcf4)
        .dim(0x7c7568)
        .line(0xd9cfbb)
        .knob(Knob::Sketch, 0xfbf7ee)
        .surface(Surface::Paper)
        .faces(Face::Serif, Face::Serif)
        .round(10.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Choir::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// Places in the probes for the window.
pub mod seen {
    pub const HEAD: usize = 0;
    pub const LEAD: usize = 1;
    pub const KEY: usize = 2;
    pub const SCENE: usize = 3;
    pub const DELAY: usize = 4;
    pub const FROZEN: usize = 5;
    /// Eight notes and eight levels.
    pub const NOTE: usize = 8;
    pub const LEVEL: usize = 16;
    /// Columns of nine: the lead and the eight voices.
    pub const STREAM: usize = 32;
    pub const COLUMNS: usize = 220;
}

pub fn start_steps() -> Vec<f32> {
    let mut t = vec![0.0; 6 * VOICES];
    let all: [[f32; VOICES]; 6] = [
        [2.0, 4.0, -3.0, 7.0, -7.0, 9.0, -5.0, 11.0],
        [2.0, -3.0, 4.0, 7.0, -7.0, 5.0, -5.0, 9.0],
        [-2.0, -4.0, 2.0, -7.0, 7.0, 4.0, -9.0, 9.0],
        [3.0, 5.0, -2.0, 7.0, -7.0, 10.0, -4.0, 12.0],
        [7.0, -7.0, 4.0, -3.0, 2.0, 14.0, -14.0, 9.0],
        [1.0, 4.0, -3.0, 6.0, -7.0, 8.0, 3.0, 11.0],
    ];
    for (row, from) in t.chunks_exact_mut(VOICES).zip(all) {
        row.copy_from_slice(&from);
    }
    t
}

/// What the lead did at one moment.
#[derive(Clone, Copy, Default)]
struct Lead {
    /// The key that is meant, and the note that is sung around it. 0 if nothing is sung.
    key: i32,
    middle: f32,
    sung: f32,
}

/// One person of the crowd, with habits.
struct Person {
    singer: Singer,
    rng: Rng,
    /// Fixed for this person: pitch, time, throat, speed of vibrato, place.
    habit: [f32; 5],
    wander: [f32; 4],
    goal: [f32; 4],
    wander_in: f32,
    note: f32,
    target: f32,
    scoop: f32,
    age: f32,
    phase: f32,
    gain: f32,
}

impl Person {
    fn new(rate: f32, seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        let habit = std::array::from_fn(|_| rng.both());
        let phase = rng.unit();
        Self {
            singer: Singer::new(rate),
            rng,
            habit,
            wander: [0.0; 4],
            goal: [0.0; 4],
            wander_in: 0.0,
            note: 0.0,
            target: 0.0,
            scoop: 0.0,
            age: 0.0,
            phase,
            gain: 0.0,
        }
    }
}

/// The note for one of the eight voices, without the lead's own movement.
fn note_for(v: &Values, source: usize, voice: usize, lead: &Lead, steps: &[f32], keys: &[u8], bend: f32) -> Option<f32> {
    if lead.key <= 0 {
        return None;
    }
    let step = steps[voice];
    let loose = (1.0 - v[P::IN_TUNE]) * (lead.middle - lead.key as f32);
    let bend = bend * v[P::BEND];
    match source {
        0 => Some(climb(v.pick(P::SCALE), v.pick(P::KEY), lead.key, step.round() as i32) as f32 + loose),
        1 => Some(mix(lead.middle, lead.key as f32, v[P::IN_TUNE]) + step),
        2 => keys.get(voice).map(|k| *k as f32 + bend + loose),
        _ => {
            // Everybody gets a key; further rounds are an octave lower, then higher.
            let class = *keys.get(voice % keys.len().max(1))? as f32;
            let near = class + 12.0 * ((lead.middle - class) / 12.0).round();
            Some(near + [0.0, -12.0, 12.0, -24.0, 24.0, 0.0, 0.0, 0.0][(voice / keys.len()).min(7)] + bend + loose)
        }
    }
}

struct Choir {
    rate: f32,
    delay: i64,
    live: bool,
    ear: Ear,
    /// Left, right, and the middle that everybody else sings from.
    tapes: [Tape; 3],
    sinc: Arc<Sinc>,
    cycles: Cycles,
    tuner: Tuner,
    goals: Goals,
    leader: Singer,
    /// How much of the lead goes through the singer.
    tuned: f32,
    people: Vec<Person>,
    leads: Vec<Lead>,
    /// A moment that was kept, for freezing: the sound, its marks, and which stretch is usable.
    still: Later<Tape>,
    /// The moment has not been kept yet, because there was no tape for it.
    keep: bool,
    still_marks: Cycles,
    still_part: (f64, f64),
    still_lead: Lead,
    frozen: bool,
    walk: f64,
    last_voiced: i64,
    keys: Vec<u8>,
    latched: Vec<u8>,
    /// Until the first key was ever played the chords come from the scale, so that nobody hears
    /// nothing.
    played: bool,
    bend: f32,
    scene: Option<usize>,
    scene_was: usize,
    steps: [f32; 6 * VOICES],
    seen: u32,
    dark: [Pole; 2],
    even: f32,
    column: usize,
    column_in: f32,
    shown: [f32; 2 * VOICES],
}

const LEADS: usize = 1024;
/// The lead is written down every so many samples.
const FINE: i64 = 32;

impl Choir {
    fn new(rate: f32, shared: &Arc<Shared>) -> Self {
        let live = shared.array(PATH).and_then(|t| t.first().copied()).unwrap_or(0.0) > 0.5;
        let long = (rate * 0.42) as usize;
        let mut steps = [0.0; 6 * VOICES];
        steps.copy_from_slice(&start_steps());
        Self {
            rate,
            delay: (rate * 0.029) as i64,
            live,
            ear: Ear::new(rate, 55.0, 1400.0),
            tapes: [Tape::new(long), Tape::new(long), Tape::new(long)],
            sinc: Sinc::shared(),
            cycles: Cycles::new(rate),
            tuner: Tuner::default(),
            goals: Goals::default(),
            leader: Singer::new(rate),
            tuned: 0.0,
            people: (0..VOICES * CREW + 2).map(|k| Person::new(rate, 100 + 37 * k as u32)).collect(),
            leads: vec![Lead::default(); LEADS],
            still: Later::new(move |_| Tape::new(long)),
            keep: false,
            still_marks: Cycles::new(rate),
            still_part: (0.0, 0.0),
            still_lead: Lead::default(),
            frozen: false,
            walk: 0.0,
            last_voiced: 0,
            keys: Vec::with_capacity(128),
            latched: Vec::with_capacity(128),
            played: false,
            bend: 0.0,
            scene: None,
            scene_was: 0,
            steps,
            seen: u32::MAX,
            dark: Default::default(),
            even: 1.0,
            column: 0,
            column_in: 0.0,
            shown: [0.0; 2 * VOICES],
        }
    }

    /// What the lead did `back` samples before the moment `at`.
    fn lead(&self, at: i64) -> Lead {
        self.leads[(at.div_euclid(FINE) as usize) & (LEADS - 1)]
    }

    fn keep_still(&mut self, now: i64) {
        let Some(still) = self.still.need(1) else { return };
        self.keep = false;
        still.take(&self.tapes[2]);
        self.still_marks = self.cycles.clone();
        // The stretch of singing around the last moment that had a pitch.
        let to = (self.last_voiced.min(now - (self.rate * 0.02) as i64)) as f64;
        let mut from = to;
        let rest = (self.rate * 0.35) as f64;
        while from > to - rest && self.still_marks.nearest(from - self.rate as f64 * 0.008).period > 0.0 {
            from -= self.rate as f64 * 0.008;
        }
        self.still_part = (from, to);
        self.still_lead = self.lead(to as i64);
        self.walk = 0.0;
    }
}

impl Engine for Choir {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key, .. } => {
                if v.on(P::LOW_KEYS) && (24..30).contains(&key) {
                    self.scene = Some(key as usize - 24);
                    return;
                }
                self.played = true;
                if self.keys.is_empty() {
                    self.latched.clear();
                }
                self.keys.retain(|k| *k != key);
                self.latched.retain(|k| *k != key);
                // From low to high, so that the first voice is always the lowest.
                for list in [&mut self.keys, &mut self.latched] {
                    if list.len() < 120 {
                        let at = list.partition_point(|k| *k < key);
                        list.insert(at, key);
                    }
                }
                ctx.shared.set_held(key, true);
            }
            Event::Off { key, .. } => {
                self.keys.retain(|k| *k != key);
                ctx.shared.set_held(key, false);
            }
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Panic | Event::Cc { cc: 120 | 123, .. } => {
                for k in self.keys.drain(..) {
                    ctx.shared.set_held(k, false);
                }
                self.latched.clear();
                self.bend = 0.0;
            }
            _ => {}
        }
    }

    fn latency(&self) -> usize {
        if self.live { 0 } else { self.delay as usize }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let seconds = n as f32 / self.rate;
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen && ctx.shared.copy(STEPS, &mut self.steps) {
            self.seen = changed;
        }
        let live = v.pick(P::DELAY) == 1;
        for i in 0..n {
            let (a, b) = (io.l[i], io.r[i]);
            self.tapes[0].push(a);
            self.tapes[1].push(b);
            self.tapes[2].push(0.5 * (a + b));
            self.ear.push(0.5 * (a + b));
        }
        let now = self.tapes[0].now;
        let first = now - self.delay - n as i64 + 1;
        let ahead = first + (0.005 * self.rate) as i64;
        let frame = self.ear.when(ahead);
        let sung = self.ear.note(frame.period);
        self.goals.from_scale(v.pick(P::SCALE), v.pick(P::KEY), &[0; 12]);
        let set = Set {
            amount: 1.0,
            speed: 0.02,
            glide: 0.0,
            human: 0.0,
            flex: 0.0,
            slack: 0.0,
            own: 1.0,
            steady: true,
            hard: false,
            transpose: 0.0,
            in_key: false,
            shape: 0,
            rate: 5.0,
            depth: 0.0,
            delay: 0.0,
            rise: 0.0,
            wander: 0.0,
        };
        let moved = self.tuner.step((sung > 0.0).then_some(sung), &self.goals, None, 0.0, &set, seconds);
        let lead =
            if sung > 0.0 { Lead { key: self.tuner.key.unwrap_or(0) as i32, middle: self.tuner.around(), sung } } else { Lead::default() };
        if sung > 0.0 {
            self.last_voiced = ahead;
        }
        for at in (first.div_euclid(FINE)..=ahead.div_euclid(FINE) + 1).map(|k| (k as usize) & (LEADS - 1)) {
            self.leads[at] = lead;
        }
        self.cycles.follow(&self.ear, first + n as i64 + (frame.period.max(self.rate * 0.005) * 2.2) as i64);

        let picked = v.pick(P::SCENE);
        if picked != self.scene_was {
            self.scene_was = picked;
            self.scene = None;
        }
        let scene = self.scene.unwrap_or(picked).min(5);
        if v.on(P::FREEZE) != self.frozen {
            self.frozen = !self.frozen;
            self.keep = self.frozen;
        }
        if self.keep {
            self.keep_still(now);
        } else if !self.frozen {
            self.still.rest();
        }
        if self.frozen {
            self.walk += seconds as f64 * 0.31;
        }

        // The lead: untouched, or through its own singer when it is tuned.
        let tune = v[P::LEAD_TUNE];
        let was = self.tuned;
        self.tuned += ((tune > 0.0) as u8 as f32 - self.tuned).clamp(-seconds / 0.02, seconds / 0.02);
        let dry_at = if live { now - n as i64 + 1 } else { first };
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        for i in 0..n {
            let keep = 1.0 - mix(was, self.tuned, i as f32 / n as f32);
            l[i] = self.tapes[0].at(dry_at + i as i64) * keep;
            r[i] = self.tapes[1].at(dry_at + i as i64) * keep;
        }
        if was > 0.0 || self.tuned > 0.0 {
            let period = if sung > 0.0 { self.rate / hz(sung + moved.shift * tune) } else { 0.0 };
            let how = Sung { period, ..Sung::default() };
            self.leader.run(
                [&self.tapes[0], &self.tapes[1]],
                &self.sinc,
                &self.cycles,
                first,
                &how,
                (was, self.tuned),
                [&mut l[..n], &mut r[..n]],
            );
        }
        let lead_gain = db(v[P::LEAD]) * (v[P::LEAD] > -59.5) as u8 as f32;
        let (pl, pr) = pan(v[P::LEAD_PAN]);

        // Everybody else.
        let (mut cl, mut cr) = ([0f32; SLICE], [0f32; SLICE]);
        let crew = v.pick(P::CHOIR) + 1;
        let crowd = db(v[P::CROWD]);
        let share = 1.0 / (crew as f32).sqrt();
        let mut loud = lead_gain * lead_gain;
        let source = if self.played { v.pick(P::SOURCE) } else { v.pick(P::SOURCE) % 2 };
        let ease = |time: f32| glide(time, 1.0 / seconds);
        let keys: &[u8] = if v.on(P::LATCH) { &self.latched } else { &self.keys };
        for (k, person) in self.people.iter_mut().enumerate() {
            let (voice, member) = (k / CREW, k % CREW);
            let double = voice == VOICES;
            let (on, level, side, throat, late, cents, vib);
            if double {
                on = v[P::DOUBLE] > 0.0;
                level = v[P::DOUBLE] * 0.8;
                side = if member == 0 { -v[P::DOUBLE_WIDE] } else { v[P::DOUBLE_WIDE] };
                (throat, late, cents, vib) = (0.0, 0.014 + 0.011 * member as f32, if member == 0 { -5.0 } else { 6.0 }, 0.0);
            } else {
                let at = voice * 7;
                on = v.nth(P::ON_1, at) > 0.5 && member < crew;
                level = db(v.nth(P::LEVEL_1, at)) * crowd * share;
                side = (v.nth(P::PAN_1, at) + if crew > 1 { person.habit[4] * v[P::WIDE] } else { 0.0 }).clamp(-1.0, 1.0);
                (throat, late, cents, vib) =
                    (v.nth(P::THROAT_1, at) + v[P::THROATS], v.nth(P::LATE_1, at), v.nth(P::CENTS_1, at), v.nth(P::VIB_1, at));
            }
            if !on && person.gain < 1e-4 {
                person.gain = 0.0;
                continue;
            }
            // Slow drift, a new goal several times a second.
            person.wander_in -= seconds;
            if person.wander_in <= 0.0 {
                person.wander_in = 0.12 + 0.2 * person.rng.unit();
                for g in &mut person.goal {
                    *g = person.rng.bell();
                }
            }
            for (w, g) in person.wander.iter_mut().zip(&person.goal) {
                *w += (g - *w) * ease(0.13);
            }
            let (loose, timing) = (v[P::LOOSE], v[P::TIMING]);
            let back = (late + timing * (0.012 * (1.0 + person.habit[1]) + 0.006 * person.wander[1])).clamp(0.0, 0.33) * self.rate;
            let then = if self.frozen && !self.keep {
                self.still_lead
            } else {
                self.leads[((ahead - back as i64).div_euclid(FINE) as usize) & (LEADS - 1)]
            };
            let target = if double {
                (then.key > 0).then(|| mix(then.middle, then.key as f32, tune))
            } else {
                note_for(v, source, voice, &then, &self.steps[scene * VOICES..], keys, self.bend)
            };
            let mut period = 0.0;
            if let Some(t) = target {
                let fresh = person.target == 0.0;
                if fresh || (t - person.target).abs() > 0.6 {
                    person.age = 0.0;
                    person.scoop = -v[P::SCOOP] * (0.4 + 0.9 * person.rng.unit());
                }
                person.target = t;
                if fresh {
                    person.note = t;
                }
                person.note += (t - person.note) * ease(v[P::GLIDE] * (0.4 + 0.12 * person.habit[0]));
                person.scoop -= person.scoop * ease(0.055);
                person.age += seconds;
                person.phase += v[P::VIB_RATE] * (1.0 + 0.09 * person.habit[3] + 0.05 * person.wander[2]) * seconds;
                person.phase -= person.phase.floor();
                let grown = ((person.age - v[P::VIB_DELAY]) / 0.4).clamp(0.0, 1.0);
                let own = vib / 100.0 * grown * (1.0 + 0.3 * loose * person.wander[3]) * sine(person.phase);
                let follow = if double { 1.0 - 0.5 * tune } else { v[P::FOLLOW] };
                let note = person.note
                    + person.scoop
                    + cents / 100.0
                    + own
                    + loose * (0.05 * person.habit[0] + 0.09 * person.wander[0])
                    + follow * (then.sung - then.middle).clamp(-2.0, 2.0);
                period = self.rate / hz(note.clamp(12.0, 110.0));
                self.shown[voice.min(VOICES - 1)] = if double {
                    self.shown[VOICES - 1]
                } else if member == 0 {
                    note
                } else {
                    self.shown[voice]
                };
            } else {
                person.target = 0.0;
                if !double && member == 0 {
                    self.shown[voice] = 0.0;
                }
            }
            // Voices that have no note do not even breathe. Many people make one s together.
            let active = on && (double || source < 2 || target.is_some() || voice < keys.len());
            let voiced = target.is_some();
            let goal = if !active {
                0.0
            } else if voiced {
                level * (1.0 + 0.15 * loose * person.wander[3])
            } else {
                level * v[P::HISS]
            };
            let before = person.gain;
            person.gain += (goal - person.gain) * ease(if goal > person.gain { 0.008 } else { 0.03 });
            if !double && member == 0 {
                self.shown[VOICES + voice] = if voiced { person.gain } else { 0.0 };
            }
            if active {
                loud += level * level;
            }
            let how = Sung {
                period,
                throat: ratio(throat + v[P::SIZES] * if crew > 1 || double { person.habit[2] * 1.1 } else { person.habit[2] * 0.5 }),
                loose: 0.0,
                back: back as f64,
                place: if self.frozen && !self.keep {
                    self.still_part.0
                        + (self.still_part.1 - self.still_part.0)
                            * (1.0
                                - v[P::MOVE] as f64
                                    * (0.5 - 0.5 * sine((self.walk + person.habit[1] as f64 * 0.2 + 0.25).fract() as f32) as f64))
                } else {
                    f64::NAN
                },
            };
            let mut one = [0f32; SLICE];
            let (tape, marks) = match self.still.peek() {
                Some(still) if self.frozen && !self.keep => (still, &self.still_marks),
                _ => (&self.tapes[2], &self.cycles),
            };
            person.singer.run([tape], &self.sinc, marks, first, &how, (before, person.gain), [&mut one[..n]]);
            let (a, b) = pan(side);
            for i in 0..n {
                cl[i] += one[i] * a;
                cr[i] += one[i] * b;
            }
        }
        let even = if v.on(P::EVEN) { 1.0 / loud.max(0.25).sqrt() } else { 1.0 };
        let k = glide(1.0 / (std::f32::consts::TAU * 14_000.0 * (0.11f32).powf(v[P::DARK])), self.rate);
        let dark = v[P::DARK];
        for i in 0..n {
            self.even += (even - self.even) * glide(0.08, self.rate);
            let (a, b) = (self.dark[0].low(cl[i], k), self.dark[1].low(cr[i], k));
            let open = (1.0 - dark * 4.0).max(0.0);
            io.l[i] = ceiling((l[i] * lead_gain * pl + mix(a, cl[i], open)) * self.even, 0.85, 0.99);
            io.r[i] = ceiling((r[i] * lead_gain * pr + mix(b, cr[i], open)) * self.even, 0.85, 0.99);
        }

        self.column_in -= seconds;
        if self.column_in <= 0.0 {
            self.column_in += 0.025;
            let at = seen::STREAM + 9 * self.column;
            ctx.probe(at, lead.sung);
            for k in 0..VOICES {
                ctx.probe(at + 1 + k, if self.shown[VOICES + k] > 0.003 { self.shown[k] } else { 0.0 });
                ctx.probe(seen::NOTE + k, self.shown[k]);
                ctx.probe(seen::LEVEL + k, ((to_db(self.shown[VOICES + k]) + 50.0) / 50.0).clamp(0.0, 1.0));
            }
            self.column = (self.column + 1) % seen::COLUMNS;
            ctx.probe(seen::HEAD, self.column as f32);
            ctx.probe(seen::LEAD, lead.sung);
            ctx.probe(seen::KEY, lead.key as f32);
            ctx.probe(seen::SCENE, scene as f32);
            ctx.probe(seen::DELAY, if self.live { 0.0 } else { self.delay as f32 / self.rate });
            ctx.probe(seen::FROZEN, self.frozen as u8 as f32);
        }
    }
}

#[cfg(test)]
mod tests;
