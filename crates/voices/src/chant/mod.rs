//! Chantwright: one syllable for every key, sung or shouted, cut, repeated and slid; alone, as a
//! gang or as a stadium.

mod crowd;
pub mod cuts;
pub mod face;
mod folds;
mod people;
pub mod score;
mod sounds;
pub mod speech;
#[cfg(test)]
mod tests;

use crate::hall::{Hall, Walls};
use crate::lanes::{WIDE, sine};
use crowd::Crowd;
use cuts::{Cuts, KINDS, LONG, LOUD, PITCH, RATES, ROLL, RUNS, SIZES, STEPS, STUTTERS, WORD};
use folds::{FOLDS, Lane, Work};
use people::{Mouth, SOURCES, Style, Told};
use score::{Say, Score, open_at};
use speech::{TABLE, take};
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::{Pole, Rng, corner, db, glide, mix, pan};

pub const KEYS_: &[&str] = &["Keys are notes", "Keys are words", "Words left, notes right"];
pub const NEXT: &[&str] = &["Next one", "Same one", "By chance", "By touch"];
pub const HELD_: &[&str] = &["Vowel stays", "Runs through"];
pub const HANDS: &[&str] = &["Chords", "One voice", "One voice, joined"];
pub const HARMONIES: &[&str] =
    &["None", "Fifth", "Octave", "Major", "Minor", "Suspended", "Minor seventh", "Major seventh", "Fourths", "Sixths below"];
const CHORDS: [&[f32]; 10] = [
    &[0.0],
    &[0.0, 7.0],
    &[0.0, 12.0],
    &[0.0, 4.0, 7.0],
    &[0.0, 3.0, 7.0],
    &[0.0, 5.0, 7.0],
    &[0.0, 3.0, 7.0, 10.0],
    &[0.0, 4.0, 7.0, 11.0],
    &[0.0, 5.0, 10.0],
    &[0.0, -3.0, -8.0],
];

params! { P {
    "Words" {
        KEYS = Def::pick("keys", "Keyboard", KEYS_, 0),
        NEXT_ = Def::pick("next", "Which word", NEXT, 0),
        AGAIN = Def::secs("again", "Starts over", 0.0, 10.0, 2.0),
        HOME = Def::whole("home", "Home key", 24.0, 96.0, 57.0),
        HELD = Def::pick("held", "While a key is held", HELD_, 0),
        LENGTH = Def::secs("length", "Word length", 0.03, 2.0, 0.22),
        SPEED = Def::num("speed", "Mouth speed", 0.25, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        INSIDE = Def::pct("inside", "Starts inside", 0.0),
        SPEAK = Def::num("speak", "Consonants", 0.0, 2.0, 1.0, Unit::Percent),
        BACK = Def::switch("back", "Backwards", false)
    }
    "Voice" {
        GENDER = Def::both("gender", "Man to woman", 0.4),
        SIZE = Def::semi("size", "Formants", -12.0, 12.0, 0.0),
        FOLLOW = Def::pct("follow", "Formants by key", 0.0),
        SOURCE = Def::pick("source", "Made of", SOURCES, 0),
        EFFORT = Def::pct("effort", "Sung to shouted", 0.2),
        BREATH = Def::pct("breath", "Breath", 0.12),
        RASP = Def::pct("rasp", "Rasp", 0.0),
        GROWL = Def::pct("growl", "Growl", 0.0),
        BRIGHT = Def::both("bright", "Brightness", 0.0),
        HUMAN = Def::num("human", "Human", 0.0, 2.0, 0.7, Unit::Percent)
    }
    "Mouth" {
        OWN = Def::pct("own", "This mouth", 0.0),
        TONGUE = Def::pct("tongue", "Tongue", 0.30),
        JAW = Def::pct("jaw", "Jaw", 0.95),
        LIPS = Def::pct("lips", "Round lips", 0.0)
    }
    "Pitch" {
        HANDS_ = Def::pick("hands", "Playing", HANDS, 0),
        SLIDE = Def::secs("slide", "Key slide", 0.0, 1.0, 0.0),
        FROM = Def::semi("from", "Comes from", -24.0, 24.0, -0.8),
        FROM_T = Def::secs("from_t", "Coming takes", 0.01, 1.0, 0.07),
        ENDS = Def::semi("ends", "Ends at", -24.0, 24.0, 0.0),
        ENDS_T = Def::secs("ends_t", "Ending takes", 0.01, 2.0, 0.2),
        TUNED = Def::pct("tuned", "Pitch corrected", 0.0),
        VIBRATO = Def::num("vibrato", "Vibrato", 0.0, 2.0, 0.2, Unit::Semitones),
        VIB_RATE = Def::hz("vib_rate", "Vibrato speed", 2.0, 12.0, 5.6),
        VIB_DELAY = Def::secs("vib_delay", "Vibrato waits", 0.0, 2.0, 0.35)
    }
    "People" {
        PEOPLE = Def::whole("people", "People", 1.0, 200.0, 1.0).curved(Curve::Log),
        MIXED = Def::pct("mixed", "Men and women", 0.0),
        UNLIKE = Def::pct("unlike", "Unlike voices", 0.5),
        LATE = Def::pct("late", "Not together", 0.3),
        APART = Def::pct("apart", "Not in tune", 0.3),
        SPREAD = Def::pct("spread", "Spread", 0.8),
        DOUBLE = Def::pct("double", "Doubling", 0.0),
        LOW = Def::pct("low", "Octave below", 0.0),
        HIGH = Def::pct("high", "Octave above", 0.0),
        HARMONY = Def::pick("harmony", "Harmony", HARMONIES, 0),
        ONCE = Def::pct("once", "Clap with the word", 0.0),
        CLAPS = Def::pct("claps", "Applause", 0.0),
        ROAR = Def::pct("roar", "Crowd behind", 0.0)
    }
    "Cutter" {
        RUN = Def::pick("run", "Pattern", RUNS, 0),
        CUT = Def::pick("cut", "What it does", KINDS, 0),
        RATE = Def::pick("rate", "Step", RATES, 4),
        COUNT = Def::whole("count", "Steps", 1.0, STEPS as f32, 16.0),
        SWING = Def::pct("swing", "Swing", 0.0),
        GATE = Def::num("gate", "Cut length", 0.05, 1.0, 0.8, Unit::Percent),
        EDGES = Def::secs("edges", "Soft edges", 0.001, 0.06, 0.004),
        STUTTER = Def::pick("stutter", "Stutter", STUTTERS, 0),
        TIMES = Def::whole("times", "Repeats", 1.0, 16.0, 3.0),
        EACH = Def::semi("each", "Each one higher", -4.0, 4.0, 0.0),
        FADE = Def::both("fade", "Each one softer", 0.0)
    }
    "Sound" {
        ATTACK = Def::secs("attack", "Attack", 0.0, 2.0, 0.004),
        DECAY = Def::secs("decay", "Fall", 0.02, 4.0, 0.6),
        SUSTAIN = Def::pct("sustain", "Held level", 1.0),
        RELEASE = Def::secs("release", "Release", 0.005, 4.0, 0.12),
        TOUCH = Def::pct("touch", "Loudness by touch", 0.6),
        DISTANCE = Def::pct("distance", "Distance", 0.0),
        ROOM = Def::pct("room", "Room", 0.12),
        ROOM_SIZE = Def::pct("room_size", "Size of the room", 0.35),
        LEVEL = Def::db("level", "Level", -24.0, 18.0, 0.0)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Chantwright",
    id: "chantwright",
    tagline: "Vocal chops, shouts and crowds from calculated mouths",
    size: (1200.0, 700.0),
    theme: Theme::new(0x16181f, 0x22252e, 0xf4efe6, 0xff3d7f)
        .second(0x28d7e0)
        .glass(0x0d0e13)
        .dim(0x9b9caa)
        .line(0x3a3d49)
        .knob(Knob::Plastic, 0x34384a)
        .faces(Face::Sans, Face::Poster)
        .round(5.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Chant::new(rate)),
    face: face::draw,
    ..Spec::BASE
};

/// How many controls the plugin has of its own.
pub const N: usize = DEFS.len();

/// All mouths together, and the most that one note gets.
pub const MOUTHS: usize = 40;
const EACH_NOTE: usize = 24;
const NOTES: usize = 10;

/// What the window reads.
pub mod show {
    pub const LEVEL: usize = 0;
    pub const F: usize = 1;
    pub const VOICE: usize = 4;
    pub const WORD: usize = 5;
    pub const STEP: usize = 6;
    pub const PLACE: usize = 7;
    pub const SOUND: usize = 8;
    pub const AT: usize = 9;
    pub const PITCH: usize = 10;
    pub const MOUTHS: usize = 16;
    pub const TRACE: usize = 64;
    pub const LONG: usize = 160;
}

#[derive(Clone, Default)]
struct Word {
    score: Score,
    pitch: f32,
    size: f32,
    loud: f32,
    number: usize,
    /// Seconds that are left out at the start.
    first: f32,
}

#[derive(Clone)]
struct Note {
    on: bool,
    down: bool,
    kept: bool,
    key: u8,
    ch: u8,
    vel: f32,
    from: f32,
    slide: f32,
    words: [Word; 2],
    which: usize,
    since: f32,
    open: bool,
    gate: f32,
    shut: f32,
    /// Seconds between repeats, how many are left, seconds to the next one, and what they add.
    again: (f32, u32, f32),
    long: f32,
    each: f32,
    softer: f32,
    waits: bool,
    gain: f32,
    /// What its people were gathered for.
    made: [f32; 7],
}

impl Default for Note {
    fn default() -> Self {
        Self {
            on: false,
            down: false,
            kept: false,
            key: 60,
            ch: 0,
            vel: 0.7,
            from: 60.0,
            slide: 60.0,
            words: Default::default(),
            which: 0,
            since: 0.0,
            open: false,
            gate: 0.0,
            shut: f32::INFINITY,
            again: (0.0, 0, 0.0),
            long: f32::INFINITY,
            each: 0.0,
            softer: 1.0,
            waits: false,
            gain: 0.0,
            made: [f32::NAN; 7],
        }
    }
}

/// How a word is said once: by the key, by a step, or by a repeat.
#[derive(Clone, Copy)]
struct Call {
    word: Option<usize>,
    loud: f32,
    pitch: f32,
    size: f32,
    inside: f32,
}

const PLAIN: Call = Call { word: None, loud: 1.0, pitch: 0.0, size: 0.0, inside: 0.0 };

struct Chant {
    rate: f32,
    mouths: Vec<Mouth>,
    lanes: Vec<Lane>,
    work: Box<Work>,
    notes: Vec<Note>,
    crowd: Crowd,
    hall: Hall,
    far: [Pole; 2],
    rng: Rng,
    table: [f32; TABLE],
    cuts: Cuts,
    seen: u32,
    next: usize,
    now: usize,
    /// A word that was clicked in the window: number of the click, and what the next key says.
    asked: f32,
    wish: Option<usize>,
    /// Keys in the order they were pressed, for one voice.
    stack: [u8; 16],
    pressed: usize,
    last_key: f32,
    since: f32,
    sustain: bool,
    bend: [f32; 16],
    silence: f32,
    trace: (f32, usize, f32),
}

impl Chant {
    fn new(rate: f32) -> Self {
        folds::waves();
        let mut table = [0.0; TABLE];
        table.copy_from_slice(&speech::read(sounds::TEXT));
        Self {
            rate,
            mouths: (0..MOUTHS).map(|k| Mouth::new(k as u32 + 1)).collect(),
            lanes: (0..MOUTHS / WIDE).map(|k| Lane::new(k as u32 + 1)).collect(),
            work: Box::default(),
            notes: vec![Note::default(); NOTES],
            crowd: Crowd::default(),
            hall: Hall::new(rate),
            far: [Pole::default(); 2],
            rng: Rng::new(5),
            table,
            cuts: Cuts::default(),
            seen: 0,
            next: 0,
            now: 0,
            asked: -1.0,
            wish: None,
            stack: [255; 16],
            pressed: 0,
            last_key: 60.0,
            since: 9.0,
            sustain: false,
            bend: [0.0; 16],
            silence: 9.0,
            trace: (0.0, 0, 0.0),
        }
    }

    fn style(v: &Values) -> Style {
        let many = v[P::PEOPLE] > 1.5;
        let apart = v[P::APART];
        Style {
            unlike: if many || v[P::DOUBLE] > 0.0 || v.pick(P::HARMONY) > 0 { v[P::UNLIKE] } else { 0.0 },
            size: v[P::SIZE],
            source: v.pick(P::SOURCE),
            effort: v[P::EFFORT],
            breath: v[P::BREATH],
            bright: v[P::BRIGHT],
            human: v[P::HUMAN],
            mouth: open_at((v[P::TONGUE], v[P::JAW], v[P::LIPS])),
            own: v[P::OWN],
            speed: v[P::SPEED],
            held: v.pick(P::HELD) == 0,
            from: (v[P::FROM], v[P::FROM_T]),
            ends: (v[P::ENDS], v[P::ENDS_T]),
            tuned: v[P::TUNED],
            vibrato: (v[P::VIBRATO], v[P::VIB_RATE], v[P::VIB_DELAY]),
            env: [v[P::ATTACK], v[P::DECAY], v[P::SUSTAIN], v[P::RELEASE]],
            touch: v[P::TOUCH],
            scatter: if many { apart * apart * (0.7 + 3.4 * v[P::EFFORT]) } else { 0.0 },
            cut: v.pick(P::RUN) > 0,
        }
    }

    fn count(&self) -> usize {
        (self.table[0] as usize).min(speech::SYLLABLES)
    }

    /// The number of the word that comes now.
    fn choose(&mut self, key: u8, vel: f32, v: &Values) -> usize {
        let n = self.count().max(1);
        if v.pick(P::KEYS) == 1 {
            return (key as i32 - 36).rem_euclid(n as i32) as usize;
        }
        match v.pick(P::NEXT_) {
            0 => {
                self.now = self.next % n;
                self.next = (self.now + 1) % n;
            }
            1 => self.now = self.next % n,
            2 => {
                // By chance, but never the same twice.
                let step = 1 + self.rng.bits() as usize % (n - 1).max(1);
                self.now = if n > 1 { (self.now + step) % n } else { 0 };
            }
            _ => self.now = ((vel * n as f32) as usize).min(n - 1),
        }
        self.now
    }

    /// Lets note `i` say a word.
    fn say(&mut self, i: usize, call: Call, v: &Values, ctx: &Ctx) {
        let word = match call.word {
            Some(w) => w % self.count().max(1),
            None => self.choose(self.notes[i].key, self.notes[i].vel, v),
        };
        self.now = word;
        let syllable = if self.count() == 0 { [0; 8] } else { take(&self.table, word) };
        let st = Self::style(v);
        let say = Say {
            speak: v[P::SPEAK],
            vowel: if st.held && !st.cut { 0.17 } else { v[P::LENGTH] },
            own: (v[P::TONGUE], v[P::JAW], v[P::LIPS]),
        };
        let note = &mut self.notes[i];
        note.which ^= 1;
        let w = &mut note.words[note.which];
        w.score.write(&syllable, &say);
        (w.pitch, w.size, w.loud, w.number) = (call.pitch, call.size, call.loud, word);
        w.first = (v[P::INSIDE] * 0.85 + call.inside).min(0.95) * w.score.end;
        note.open = true;
        note.shut = f32::INFINITY;
        note.long = f32::INFINITY;
        note.waits = false;
        (note.each, note.softer) = (0.0, 1.0);
        note.again = match v.pick(P::STUTTER) {
            0 => (0.0, 0, 0.0),
            k => {
                let every = cuts::BEATS[k] * 60.0 / ctx.tempo.max(20.0);
                (every, v[P::TIMES] as u32, every)
            }
        };
        self.restart(i);
        if v[P::ONCE] > 0.0 {
            let level = v[P::ONCE] * mix(0.85, self.notes[i].vel, v[P::TOUCH]) * call.loud;
            // A chord is still one crowd.
            if self.since > 0.03 || call.word.is_some() {
                self.crowd.clap(v[P::PEOPLE], level, v[P::LATE], v[P::SPREAD], self.rate);
            }
        }
        self.silence = 0.0;
    }

    /// Everybody of note `i` begins its word, each at their own moment.
    fn restart(&mut self, i: usize) {
        let which = self.notes[i].which;
        for m in &mut self.mouths {
            if m.busy && m.note == i {
                if m.late <= 0.0007 {
                    m.begin(which);
                } else {
                    m.wait = m.late;
                }
            }
        }
    }

    /// Somebody who is silent, or can be spared: first those who fade away, then one from the note
    /// with the most mouths.
    fn free(&self) -> usize {
        if let Some(q) = self.mouths.iter().position(|m| !m.busy) {
            return q;
        }
        let gone = |m: &Mouth| m.note >= NOTES || !self.notes[m.note].down;
        if let Some((q, _)) = self.mouths.iter().enumerate().filter(|(_, m)| gone(m)).min_by(|a, b| a.1.level.total_cmp(&b.1.level)) {
            return q;
        }
        let mut many = [0u8; NOTES + 1];
        for m in &self.mouths {
            many[m.note.min(NOTES)] += 1;
        }
        let most = (0..NOTES).max_by_key(|i| many[*i]).unwrap_or(0);
        self.mouths.iter().rposition(|m| m.note == most).unwrap_or(0)
    }

    /// Puts people behind note `i`.
    fn gather(&mut self, i: usize, v: &Values) {
        for m in &mut self.mouths {
            if m.busy && m.note == i {
                m.note = NOTES;
            }
        }
        let key = self.notes[i].key as f32;
        let others = self.notes.iter().enumerate().filter(|(j, n)| *j != i && n.on && n.down).count();
        let chord = CHORDS[v.pick(P::HARMONY).min(CHORDS.len() - 1)];
        let people = v[P::PEOPLE];
        let alone = people < 1.5;
        let throats = people.min(EACH_NOTE as f32);
        let many = if alone { 1 } else { ((throats / (1 + others) as f32).ceil() as usize).max(2).div_ceil(chord.len()).max(1) };
        let (low, high, double) = (v[P::LOW], v[P::HIGH], v[P::DOUBLE]);
        let doubles = if double > 0.01 && many < 5 { 3 } else { 1 };
        let mut power = 0.0;
        let total = many * chord.len();
        let mut number = 0;
        let mut put = |me: &mut Self, apart: f32, share: f32, at: f32, late: f32, off: f32| {
            let q = me.free();
            let (lane, slot) = (q / WIDE, q % WIDE);
            if !me.mouths[q].busy {
                me.lanes[lane].forget(slot);
            }
            let m = &mut me.mouths[q];
            if !m.busy {
                m.silence();
            }
            m.busy = true;
            m.note = i;
            m.t = 0.0;
            // Half of a mixed group are women, whatever the knob in the window says.
            let mixed = if number % 2 == 0 { -0.75 } else { 0.8 };
            m.sex = (mix(v[P::GENDER], mixed, v[P::MIXED] * (!alone) as u8 as f32) + 0.12 * v[P::UNLIKE] * m.own[0]).clamp(-1.0, 1.0);
            // Men and women sing the same tune where it lies well for them.
            let octave = if v[P::MIXED] > 0.3 && !alone { ((54.0 + 9.0 * m.sex - key) / 12.0).round() * 12.0 } else { 0.0 };
            m.apart = apart + octave.clamp(-12.0, 12.0) + off;
            m.share = share;
            m.at = pan((at * v[P::SPREAD]).clamp(-1.0, 1.0));
            m.late = late;
            for f in 0..FOLDS {
                let wide = if f == 0 { 0.0 } else { 0.10 + (0.8 + 2.2 * v[P::EFFORT]) * v[P::APART] };
                me.lanes[lane].beside[f][slot] = (m.rng.bell() * wide / 12.0).exp2();
            }
            power += share * share;
            number += 1;
        };
        for (c, tone) in chord.iter().enumerate() {
            for k in 0..many {
                let turn = ((c * many + k) as f32 * 0.618_034 + 0.31).fract();
                let place = if alone {
                    if chord.len() > 1 { [0.0, -0.5, 0.5, 0.25][c.min(3)] } else { 0.0 }
                } else {
                    2.0 * ((c * many + k) as f32 + 0.5) / total as f32 - 1.0
                };
                let late = if alone { 0.0 } else { (0.5 + 0.5 * self.rng.bell()).clamp(0.0, 1.0) * v[P::LATE].powi(2) * 0.30 };
                let octave = if alone {
                    0.0
                } else if turn < 0.5 * low {
                    -12.0
                } else if turn > 1.0 - 0.5 * high {
                    12.0
                } else {
                    0.0
                };
                for d in 0..doubles {
                    // The second and the third take are never exactly like the first.
                    let side = [0.0, -0.95, 0.95][d];
                    let (share, late, off) = if d == 0 {
                        (1.0, late, 0.0)
                    } else {
                        (0.8 * double, late + 0.009 + 0.021 * self.rng.unit(), 0.06 * side + 0.05 * self.rng.both())
                    };
                    put(self, tone + octave, share, if d == 0 { place } else { side }, late, off);
                }
            }
            if alone && low > 0.02 {
                put(self, tone - 12.0, low, 0.12, 0.004, 0.0);
            }
            if alone && high > 0.02 {
                put(self, tone + 12.0, high, -0.12, 0.004, 0.0);
            }
        }
        self.notes[i].gain = (1.0 + 0.04 * power.max(1.0).log2()) / power.max(0.5).sqrt();
    }

    fn press(&mut self, key: u8, ch: u8, vel: f32, v: &Values, ctx: &Ctx) {
        if ctx.shared.changed.load(std::sync::atomic::Ordering::Relaxed) != self.seen {
            self.read(ctx);
        }
        let wish = self.wish.take();
        if let Some(w) = wish {
            self.next = w;
        }
        let split = v.pick(P::KEYS) == 2 && key < 60 && wish.is_none();
        if split {
            self.next = (key as i32 - 36).rem_euclid(self.count().max(1) as i32) as usize;
            return;
        }
        if wish.is_none() && v[P::AGAIN] > 0.0 && self.since > v[P::AGAIN] && v.pick(P::NEXT_) == 0 && v.pick(P::KEYS) == 0 {
            self.next = 0;
        }
        let playing = self.notes.iter().any(|n| n.on && n.down);
        let hands = v.pick(P::HANDS_);
        if hands > 0 {
            if self.pressed < self.stack.len() {
                self.stack[self.pressed] = key;
                self.pressed += 1;
            }
            if let Some(i) = self.notes.iter().position(|n| n.on && n.down) {
                let n = &mut self.notes[i];
                n.from = n.slide;
                (n.key, n.vel, n.since) = (key, vel, 0.0);
                self.last_key = key as f32;
                if hands == 1 && v.pick(P::RUN) == 0 {
                    self.say(i, PLAIN, v, ctx);
                }
                return;
            }
        }
        // The same key again takes the same place, otherwise a free one, or the oldest.
        let i = (0..NOTES)
            .find(|i| self.notes[*i].on && self.notes[*i].key == key && self.notes[*i].ch == ch)
            .or_else(|| (0..NOTES).find(|i| !self.notes[*i].on))
            .or_else(|| (0..NOTES).filter(|i| !self.notes[*i].down).max_by(|a, b| self.notes[*a].since.total_cmp(&self.notes[*b].since)))
            .or_else(|| (0..NOTES).max_by(|a, b| self.notes[*a].since.total_cmp(&self.notes[*b].since)))
            .unwrap_or(0);
        let from = if v[P::SLIDE] > 0.0 { self.last_key } else { key as f32 };
        self.last_key = key as f32;
        // The same people can say it again.
        let made = [P::PEOPLE, P::HARMONY, P::DOUBLE, P::LOW, P::HIGH, P::MIXED, P::GENDER].map(|p| v[p]);
        let same = self.notes[i].on && self.notes[i].key == key && self.notes[i].made == made;
        self.notes[i].made = made;
        let n = &mut self.notes[i];
        (n.on, n.down, n.kept, n.key, n.ch, n.vel, n.from, n.slide, n.since) = (true, true, false, key, ch, vel, from, from, 0.0);
        if !same || !self.mouths.iter().any(|m| m.busy && m.note == i) {
            self.notes[i].gate = 0.0;
            if self.count() > 0 {
                self.gather(i, v);
            }
        }
        match v.pick(P::RUN) {
            0 => {
                self.notes[i].gate = 1.0;
                let word = wish.or((self.since < 0.03 && v.pick(P::KEYS) == 0).then_some(self.now));
                // Notes that begin together say the same word.
                self.say(i, Call { word, ..PLAIN }, v, ctx);
            }
            run => {
                self.notes[i].open = false;
                self.notes[i].waits = true;
                let step = self.cuts.join(run == 2, playing, v, ctx);
                if let Some(step) = step {
                    self.step(step, Some(i), v, ctx);
                }
            }
        }
        self.since = 0.0;
        self.silence = 0.0;
    }

    fn lift(&mut self, key: u8, ch: u8, v: &Values, ctx: &Ctx) {
        if v.pick(P::HANDS_) > 0 {
            let old = self.pressed;
            let mut n = 0;
            for k in 0..old {
                if self.stack[k] != key {
                    self.stack[n] = self.stack[k];
                    n += 1;
                }
            }
            self.pressed = n;
            if n > 0 && n < old {
                let back = self.stack[n - 1];
                if let Some(i) = self.notes.iter().position(|n| n.on && n.down && n.key == key) {
                    let n = &mut self.notes[i];
                    (n.from, n.key, n.since) = (n.slide, back, 0.0);
                    self.last_key = back as f32;
                    if v.pick(P::HANDS_) == 1 && v.pick(P::RUN) == 0 {
                        self.say(i, PLAIN, v, ctx);
                    }
                }
                return;
            }
        }
        for n in &mut self.notes {
            if n.on && n.down && n.key == key && n.ch == ch {
                if self.sustain {
                    n.kept = true;
                } else {
                    n.down = false;
                }
            }
        }
    }

    fn read(&mut self, ctx: &Ctx) {
        let seen = ctx.shared.changed.load(std::sync::atomic::Ordering::Relaxed);
        if ctx.shared.copy("words", &mut self.table) && self.cuts.read(&ctx.shared) {
            self.seen = seen;
        }
        let mut ask = [0.0; 2];
        if ctx.shared.copy("ask", &mut ask) && ask[0] != self.asked {
            if self.asked >= 0.0 {
                self.wish = Some(ask[1] as usize);
            }
            self.asked = ask[0];
        }
    }

    /// What step `k` of the pattern does, to one note or to all.
    fn step(&mut self, k: usize, only: Option<usize>, v: &Values, ctx: &Ctx) {
        let long = cuts::BEATS_OF[v.pick(P::RATE).min(RATES.len() - 1)] * 60.0 / ctx.tempo.max(20.0);
        let kind = v.pick(P::CUT);
        let lane = |l: usize| self.cuts.table[l][k % STEPS];
        let (loud, pitch, word, length, roll, size) = (lane(LOUD), lane(PITCH), lane(WORD), lane(LONG), lane(ROLL), lane(SIZES));
        let roll = roll.round().max(1.0);
        // Everybody says the same word.
        let mut said = None;
        for i in 0..NOTES {
            if !(self.notes[i].on && self.notes[i].down) || only.is_some_and(|o| o != i) {
                continue;
            }
            if loud <= 0.001 {
                self.notes[i].open = false;
                continue;
            }
            let fresh = self.notes[i].waits;
            if kind != 1 || fresh {
                let word = if word >= 0.5 { Some(word as usize - 1) } else { said };
                let inside = if kind == 2 { (k * 5 % 8) as f32 * 0.11 } else { 0.0 };
                self.say(i, Call { word, loud, pitch, size, inside }, v, ctx);
                said = Some(self.now);
            } else {
                let which = self.notes[i].which;
                let w = &mut self.notes[i].words[which];
                (w.loud, w.pitch, w.size) = (loud, pitch, size);
            }
            let n = &mut self.notes[i];
            n.open = true;
            let part = length * v[P::GATE];
            let each = long / roll;
            n.long = if part > 0.985 { f32::INFINITY } else { each * part };
            n.shut = n.long;
            if roll > 1.5 {
                (n.each, n.softer) = (0.0, 1.0);
                n.again = (each, roll as u32 - 1, each);
            }
        }
    }

    /// Gates, repeats and slides move on by `dt` seconds.
    fn pass(&mut self, dt: f32, v: &Values) {
        let edge = glide(0.33 * v[P::EDGES], 1.0 / dt);
        let gates = v.pick(P::RUN) > 0;
        let says = v.pick(P::CUT) != 1 || !gates;
        for i in 0..NOTES {
            let n = &mut self.notes[i];
            if !n.on {
                continue;
            }
            n.since += dt;
            if !n.down && v.pick(P::HELD) == 0 {
                n.again.1 = 0;
            }
            let x = (n.since / v[P::SLIDE].max(0.001)).min(1.0);
            n.slide = mix(n.from, n.key as f32, if v[P::SLIDE] <= 0.0 { 1.0 } else { x * x * (3.0 - 2.0 * x) });
            n.shut -= dt;
            if n.shut <= 0.0 {
                n.open = false;
            }
            let mut again = false;
            if n.again.1 > 0 && n.again.0 > 0.0 && !n.waits {
                n.again.2 -= dt;
                if n.again.2 <= 0.0 {
                    n.again.1 -= 1;
                    n.again.2 += n.again.0;
                    n.each += v[P::EACH];
                    n.softer *= 1.0 - 0.5 * v[P::FADE];
                    n.open = true;
                    n.shut = n.long;
                    again = true;
                }
            }
            let wanted = (n.open || !gates) as u8 as f32;
            n.gate += (wanted - n.gate) * edge;
            if n.gate < 1e-4 {
                n.gate = 0.0;
            }
            if again && says {
                self.restart(i);
            }
        }
    }

    fn show(&mut self, ctx: &Ctx, lead: Option<usize>, level: f32, dt: f32) {
        ctx.probe(show::LEVEL, level);
        ctx.probe(show::STEP, self.cuts.shown());
        ctx.probe(show::WORD, self.now as f32);
        if let Some(q) = lead {
            let m = &self.mouths[q];
            let f = m.shown;
            for k in 0..3 {
                ctx.probe(show::F + k, f.f[k]);
            }
            ctx.probe(show::VOICE, f.voice.max(f.hiss));
            ctx.probe(show::PLACE, m.place);
            ctx.probe(show::PITCH, self.notes.get(m.note).map_or(0.0, |n| n.slide));
        }
        // The loudness of the last seconds, for the wave on the wall.
        self.trace.0 = self.trace.0.max(level);
        self.trace.2 += dt;
        if self.trace.2 > 0.014 {
            ctx.probe(show::TRACE + self.trace.1, self.trace.0);
            self.trace = (0.0, (self.trace.1 + 1) % show::LONG, 0.0);
            ctx.probe(show::AT, self.trace.1 as f32);
        }
    }
}

impl Engine for Chant {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key, ch, vel } => self.press(key, ch, vel.clamp(0.01, 1.0), v, ctx),
            Event::Off { key, ch, .. } => self.lift(key, ch, v, ctx),
            Event::Cc { cc: 64, value, .. } => {
                self.sustain = value > 0.5;
                if !self.sustain {
                    for n in &mut self.notes {
                        if n.kept {
                            (n.kept, n.down) = (false, false);
                        }
                    }
                }
            }
            Event::Bend { ch, semis } => self.bend[ch as usize & 15] = semis,
            Event::Panic => {
                self.mouths.iter_mut().for_each(Mouth::silence);
                self.lanes.iter_mut().for_each(Lane::clear);
                self.notes.iter_mut().for_each(|n| (n.on, n.down, n.kept) = (false, false, false));
                self.crowd.clear();
                self.hall.clear();
                self.sustain = false;
                self.pressed = 0;
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_lines)]
    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let dt = n as f32 / self.rate;
        self.since += dt;
        if ctx.shared.changed.load(std::sync::atomic::Ordering::Relaxed) != self.seen {
            self.read(ctx);
        }
        if self.silence > 1.0 {
            ctx.probe(show::LEVEL, 0.0);
            ctx.probe(show::SOUND, 0.0);
            self.cuts.rest();
            ctx.probe(show::STEP, -1.0);
            return;
        }
        let run = v.pick(P::RUN);
        let down = self.notes.iter().any(|n| n.on && n.down);
        if run > 0 && down {
            if let Some(k) = self.cuts.pass(run == 2, n, v, ctx) {
                self.step(k, None, v, ctx);
            }
        } else {
            self.cuts.rest();
        }
        self.pass(dt, v);

        let st = Self::style(v);
        // Many keys share the crowd: nobody hears more than about a hundred voices.
        let singing = self.mouths.iter().filter(|m| m.busy).count().max(1);
        let folds = ((v[P::PEOPLE] / EACH_NOTE as f32).ceil() as usize).min((100 / singing).max(2)).clamp(1, FOLDS);
        let apart = 1.0 / (folds as f32).sqrt();
        let mut told = [None; NOTES];
        let home = v[P::HOME];
        for (i, note) in self.notes.iter().enumerate().filter(|(_, n)| n.on) {
            let bend = self.bend[0] + if note.ch > 0 { self.bend[note.ch as usize & 15] } else { 0.0 };
            let one = v.pick(P::KEYS) == 1;
            let key = if one { home + (note.slide - note.key as f32) } else { note.slide };
            let follow = if one { 0.0 } else { (key - home) * v[P::FOLLOW] };
            told[i] = Some((key + bend, follow, note.gain * note.gate * note.softer * apart));
        }
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let mut alive = [false; NOTES];
        let mut busy = false;
        let mut lead = (0.0, None);
        for (j, lane) in self.lanes.iter_mut().enumerate() {
            let eight = &mut self.mouths[j * WIDE..(j + 1) * WIDE];
            if !eight.iter().any(|m| m.busy) {
                for s in 0..WIDE {
                    ctx.probe(show::MOUTHS + j * WIDE + s, 0.0);
                }
                continue;
            }
            busy = true;
            let w = &mut *self.work;
            w.hisses = false;
            (w.folds, w.rasp, w.growl) = (folds, v[P::RASP], v[P::GROWL]);
            let mut over = [false; WIDE];
            for (s, m) in eight.iter_mut().enumerate() {
                if !m.busy {
                    w.rest(s);
                    continue;
                }
                let Some((key, follow, level)) = told.get(m.note).copied().flatten() else {
                    // Its note is gone, and it leaves within this slice.
                    w.rest(s);
                    over[s] = true;
                    continue;
                };
                let note = &self.notes[m.note];
                alive[m.note] = true;
                if m.wait > 0.0 {
                    m.wait -= dt;
                    if m.wait <= 0.0 {
                        m.begin(note.which);
                    }
                }
                let word = &note.words[m.which & 1];
                let t = Told {
                    key: key + word.pitch + note.each,
                    vel: note.vel,
                    down: note.down,
                    level: level * word.loud,
                    size: word.size + follow,
                    follow: (follow / 12.0).exp2(),
                    first: word.first,
                    back: v.on(P::BACK),
                    shake: if st.scatter > 0.0 { 1.0 } else { 0.35 },
                    stays: note.again.1 > 0,
                };
                let tuning = &ctx.tuning;
                if m.wait > 0.0 && m.level <= 0.0 {
                    // Not yet: it has not said anything before either.
                    w.rest(s);
                    continue;
                }
                over[s] = !m.sing(w, s, n, &word.score, &t, &st, |k| tuning.at(k), self.rate);
            }
            let top = lane.run(w, self.rate, &mut l[..n], &mut r[..n]);
            for (s, m) in eight.iter_mut().enumerate() {
                if m.busy && w.on[s] {
                    m.level = m.level * 0.9 + 0.1 * top[s] * (w.gain[0][s] + w.gain[1][s]) + 1e-9;
                    if m.level > lead.0 {
                        lead = (m.level, Some(j * WIDE + s));
                    }
                }
                ctx.probe(show::MOUTHS + j * WIDE + s, if m.busy { m.loudness() + 0.001 + 2.0 * (m.sex > 0.0) as u8 as f32 } else { 0.0 });
                if over[s] {
                    m.silence();
                    lane.forget(s);
                }
            }
        }
        for (note, alive) in self.notes.iter_mut().zip(alive) {
            if note.on && !alive && (!note.down || v.pick(P::HELD) == 1 && run == 0 && note.again.1 == 0) {
                note.on = false;
            }
        }
        let loudest = self.notes.iter().filter(|n| n.on && n.down).map(|n| n.vel * n.gate).fold(0f32, f32::max);
        let set = crowd::Set { people: v[P::PEOPLE], claps: v[P::CLAPS], roar: v[P::ROAR], spread: v[P::SPREAD] };
        let hold = if loudest > 0.0 { mix(0.85, loudest, v[P::TOUCH]) } else { 0.0 };
        self.crowd.run(&mut l[..n], &mut r[..n], hold, v[P::ONCE], &set, self.rate);
        busy |= !self.crowd.is_quiet() || down;

        // The air between the mouths and the ear, then the walls.
        let far = v[P::DISTANCE];
        if far > 0.0 {
            let k = corner(18_000.0 * (-2.0 * far).exp2(), self.rate);
            self.far[0].lows(&mut l[..n], k);
            self.far[1].lows(&mut r[..n], k);
        }
        let (room, size) = (v[P::ROOM], v[P::ROOM_SIZE]);
        let walls = Walls {
            size: 0.18 + 1.35 * size,
            decay: 0.35 + 4.4 * size * size,
            predelay: 0.002 + 0.030 * size,
            damp: 6500.0 - 2500.0 * far,
            low: 160.0,
            early: 0.65 - 0.25 * far,
        };
        let out = db(v[P::LEVEL]);
        self.hall.add(&mut l[..n], &mut r[..n], out * 1.1 / (1.0 + 1.5 * far), out * room * (0.65 + 0.55 * far), &walls);
        let mut top = 0f32;
        for i in 0..n {
            io.l[i] = l[i];
            io.r[i] = r[i];
            top = top.max(l[i].abs()).max(r[i].abs());
        }
        self.silence = if busy || top > 1e-5 { 0.0 } else { self.silence + dt };
        ctx.probe(show::SOUND, if busy { 1.0 } else { 0.0 });
        self.show(ctx, lead.1, top, dt);
    }
}

/// How far the wall lamp swings; only for the window.
pub fn breeze(t: f64) -> f32 {
    sine((t * 0.11) as f32) * 0.6 + sine((t * 0.17) as f32 + 0.3) * 0.4
}
