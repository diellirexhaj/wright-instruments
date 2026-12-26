//! Vocodewright: a robot that speaks with your voice. Two kinds of vocoder and a talk box, a
//! synthesizer of its own, and chords that it knows by heart.

mod bank;
mod face;
mod sounds;
mod speech;
mod synth;

use crate::kit::ceiling;
use crate::pitch::Ear;
use crate::scales::{SCALES, closest};
use crate::voicewright::tune::{Goals, Set, Tuner};
use bank::{Bank, MOST, Move, Plan};
use speech::{Speech, Way};
use std::sync::atomic::Ordering::Relaxed;
use synth::{Patch, Synth};
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Family, Io, NOTES as TWELVE, SLICE, Spec, Values, params};
use wright_dsp::delay::Line;
use wright_dsp::osc::sine;
use wright_dsp::space::{Room, Space};
use wright_dsp::store::Reach;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, glide, mix, soft, to_db};

pub const COUNTS: [usize; 9] = [8, 11, 16, 20, 24, 32, 40, 48, 64];

/// Chords by name, in semitones above the root.
pub const CHORDS: &[(&str, &[i32])] = &[
    ("One note", &[0]),
    ("Octaves", &[0, 12]),
    ("Fifth", &[0, 7, 12]),
    ("Major", &[0, 4, 7, 12]),
    ("Minor", &[0, 3, 7, 12]),
    ("Sus 4", &[0, 5, 7, 12]),
    ("Sus 2", &[0, 2, 7, 12]),
    ("Major 7", &[0, 4, 7, 11]),
    ("Minor 7", &[0, 3, 7, 10]),
    ("Seventh", &[0, 4, 7, 10]),
    ("Major 9", &[0, 4, 7, 11, 14]),
    ("Minor 9", &[0, 3, 7, 10, 14]),
    ("Half dim.", &[0, 3, 6, 10]),
    ("Diminished", &[0, 3, 6, 9]),
    ("Augmented", &[0, 4, 8, 12]),
    ("Fourths", &[0, 5, 10, 15]),
    ("Cluster", &[0, 1, 7, 13]),
    ("Learned", &[]),
];
pub const LEARNED: usize = CHORDS.len() - 1;

params! { P {
    "Machine" {
        MODE = Def::pick("mode", "Kind", &["Bands", "Speech", "Talk box"], 0),
        BANDS = Def::pick("bands", "Bands", &["8", "11", "16", "20", "24", "32", "40", "48", "64"], 4),
        TUBES = Def::whole("tubes", "Detail", 8.0, 56.0, 36.0),
        LOW = Def::hz("low", "Lowest band", 50.0, 500.0, 110.0),
        HIGH = Def::hz("high", "Highest band", 2500.0, 16000.0, 9500.0),
        SHIFT = Def::semi("shift", "Throat", -24.0, 24.0, 0.0),
        STRETCH = Def::both("stretch", "Stretch", 0.0),
        SHARP = Def::pct("sharp", "Sharpness", 0.5),
        SWAP = Def::pick("swap", "Bands drive", &["Themselves", "Their neighbours", "Upside down", "Mixed up"], 0),
        ATTACK = Def::secs("attack", "Attack", 0.0005, 0.2, 0.003),
        RELEASE = Def::secs("release", "Release", 0.005, 2.0, 0.035),
        FREEZE = Def::switch("freeze", "Freeze", false),
        CLEAR = Def::pct("clear", "Clear speech", 0.6),
        WIDE = Def::pct("wide", "Band width", 0.3)
    }
    "Voice" {
        GATE = Def::db("gate", "Gate", -80.0, -15.0, -62.0),
        EVEN = Def::pct("even", "Even voice", 0.3),
        HISS = Def::pct("hiss", "S and T", 0.6),
        HISS_FROM = Def::hz("hiss_from", "S from", 2000.0, 9000.0, 4200.0),
        HISS_KIND = Def::pick("hiss_kind", "S comes from", &["The voice", "Noise"], 0),
        VOICE = Def::db("voice", "Own voice", -60.0, 6.0, -60.0),
        LEAK = Def::db("leak", "Synth alone", -60.0, 0.0, -60.0)
    }
    "Synth" {
        SOURCE = Def::pick("source", "Sound to speak", &["Own synth", "Second input", "Both"], 0),
        SAW = Def::pct("saw", "Saw", 0.8),
        PULSE = Def::pct("pulse", "Pulse", 0.0),
        WIDTH = Def::pct("width", "Pulse width", 0.5),
        SUB = Def::pct("sub", "Octave below", 0.2),
        NOISE = Def::pct("noise", "Noise", 0.08),
        UNISON = Def::whole("unison", "Unison", 1.0, 7.0, 3.0),
        DETUNE = Def::cents("detune", "Detune", 0.0, 100.0, 16.0),
        SPREAD = Def::pct("spread", "Spread", 0.5),
        SYN_ATTACK = Def::secs("syn_attack", "Fade in", 0.001, 1.5, 0.005),
        SYN_RELEASE = Def::secs("syn_release", "Fade out", 0.01, 4.0, 0.12),
        GLIDE = Def::secs("glide", "Glide", 0.0, 0.8, 0.0),
        VIBRATO = Def::cents("vibrato", "Vibrato", 0.0, 100.0, 0.0),
        VIB_RATE = Def::hz("vib_rate", "Vibrato speed", 1.0, 9.0, 5.2),
        BEND = Def::whole("bend_range", "Bend range", 0.0, 24.0, 2.0)
    }
    "Notes" {
        NOTES = Def::pick("notes", "Notes from", &["Played keys", "Song chords", "My melody"], 1),
        LINE = Def::pick("line", "Keys play", &["Chords", "One line"], 0),
        ONE_KEY = Def::switch("one_key", "One key plays the chord", false),
        LATCH = Def::switch("latch", "Keys stay", false),
        SLOT = Def::pick("slot", "Chord", &["1", "2", "3", "4", "5", "6", "7", "8"], 0),
        COUNT = Def::whole("count", "Chords in the song", 1.0, 8.0, 4.0),
        WALK = Def::pick("walk", "Next chord after", &["Stay", "1 beat", "2 beats", "1 bar", "2 bars"], 3),
        OCTAVE = Def::whole("octave", "Octave", 1.0, 5.0, 3.0),
        TOGETHER = Def::switch("together", "Chords stay together", true),
        KEY = Def::pick("key", "Key", TWELVE, 0),
        SCALE = Def::pick("scale", "Scale", SCALES, 1),
        RHYTHM = Def::pct("rhythm", "Rhythm", 0.0),
        PACE = Def::pick("pace", "Rhythm in", &["1/4", "1/8", "1/8 triplets", "1/16", "1/32"], 3)
    }
    "Talk box" {
        DRIVE = Def::pct("drive", "Drive", 0.35),
        TUBE = Def::whole("tube", "Tube in cm", 40.0, 240.0, 90.0),
        HORN = Def::pct("horn", "Horn", 0.6)
    }
    "Behind it" {
        RUST = Def::pct("rust", "Rust", 0.0),
        CRUSH = Def::pct("crush", "Old chip", 0.0),
        ENSEMBLE = Def::pct("ensemble", "Ensemble", 0.0),
        ECHO = Def::pct("echo", "Echo", 0.0),
        ECHO_TIME = Def::pick("echo_time", "Echo time", &["1/16", "1/8", "1/8 dotted", "1/4", "1/4 dotted", "1/2"], 2),
        ECHO_BACK = Def::pct("echo_back", "Repeats", 0.4),
        ROOM = Def::pct("room", "Room", 0.0),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.45)
    }
} }

/// Roots of the eight chords, 0 is C.
pub const ROOTS: &str = "roots";
/// Their kinds, places in `CHORDS`.
pub const KINDS: &str = "kinds";
/// How many notes were learned, then their distances from the lowest.
pub const OWN: &str = "own";
/// Loudness over the bands in dB, 16 places.
pub const TONE: &str = "tone";
/// Sixteen steps between 0 and 1.
pub const BEAT: &str = "beat";

pub const SPEC: Spec = Spec {
    name: "Vocodewright",
    id: "vocodewright",
    tagline: "A tin robot that speaks with your voice: bands, speech model and talk box, with chords it knows by heart",
    family: Family::Effect,
    side: true,
    size: (1120.0, 660.0),
    theme: Theme::new(0xe9dcc0, 0x86b5a6, 0x15282a, 0xd8432f)
        .second(0xf0b429)
        .glass(0x0c1a1a)
        .dim(0x35605c)
        .line(0x4f8478)
        .knob(Knob::Plastic, 0xf2e6c9)
        .surface(Surface::Paper)
        .faces(Face::Typewriter, Face::Poster)
        .round(8.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Robot::new(rate)),
    face: face::draw,
    ..Spec::BASE
};

/// Places in the probes for the window.
pub mod seen {
    pub const HEAR: usize = 0;
    pub const SYNTH: usize = 1;
    pub const HISS: usize = 2;
    pub const SLOT: usize = 3;
    pub const STEP: usize = 4;
    pub const SIDE: usize = 5;
    pub const BANDS: usize = 6;
    pub const OUT: usize = 7;
    /// Up to ten notes that sound, 0 if none.
    pub const KEYS: usize = 8;
    /// Loudness of up to 64 bands, 0 to 1.
    pub const LEVEL: usize = 32;
}

pub fn start_roots() -> Vec<f32> {
    vec![9.0, 5.0, 0.0, 7.0, 9.0, 5.0, 2.0, 4.0]
}

pub fn start_kinds() -> Vec<f32> {
    vec![4.0, 3.0, 3.0, 3.0, 8.0, 7.0, 8.0, 9.0]
}

pub fn start_own() -> Vec<f32> {
    vec![4.0, 0.0, 3.0, 7.0, 12.0, 0.0, 0.0, 0.0, 0.0]
}

pub fn start_beat() -> Vec<f32> {
    vec![1.0, 0.0, 0.7, 0.0, 1.0, 0.0, 0.7, 0.4, 1.0, 0.0, 0.7, 0.0, 1.0, 0.5, 0.7, 0.4]
}

/// Tables as the sound sees them.
struct Tables {
    roots: [f32; 8],
    kinds: [f32; 8],
    own: [f32; 9],
    tone: [f32; 16],
    beat: [f32; 16],
}

fn fixed<const N: usize>(from: &[f32]) -> [f32; N] {
    std::array::from_fn(|i| from.get(i).copied().unwrap_or(0.0))
}

struct Robot {
    rate: f32,
    bank: Bank,
    speech: Speech,
    /// Power of the voice and of the answer lately, and what makes both the same, as a logarithm.
    sent: f32,
    came: f32,
    even: f32,
    /// Seconds since the voice and the synth were last heard.
    apart: [f32; 2],
    synth: Synth,
    ear: Ear,
    tuner: Tuner,
    goals: Goals,
    tables: Tables,
    seen: u32,
    keys: Vec<(u8, f32)>,
    latched: Vec<(u8, f32)>,
    /// Until the first key was ever played it sings by heart, so that nobody hears nothing.
    played: bool,
    bend: f32,
    want: [(i32, f32); 10],
    count: usize,
    melody: i32,
    // The voice on its way in.
    loud: f32,
    lift: f32,
    open: f32,
    high: [Svf; 2],
    body: Svf,
    bright: f32,
    dull: f32,
    hiss: f32,
    rng: Rng,
    // Loudspeaker and tube of the talk box.
    cone: [Svf; 2],
    horn: Svf,
    tube: Line,
    tube_end: Pole,
    tube_long: f32,
    /// What is on, and how far it is faded in.
    mode: usize,
    bands: usize,
    fade: f32,
    beat: f32,
    // Behind it.
    chip: [f32; 2],
    chip_in: f32,
    crowd: [Line; 2],
    sway: f32,
    /// As long as it rings.
    echo: Reach<[Line; 2]>,
    echo_long: f32,
    /// For how many samples nothing has gone into the echo or come out of it.
    echo_quiet: f32,
    echo_dull: [Pole; 2],
    room: Space,
    roomy: f32,
    out: f32,
    next: usize,
}

impl Robot {
    fn new(rate: f32) -> Self {
        Self {
            rate,
            bank: Bank::new(rate),
            speech: Speech::new(rate),
            sent: 0.0,
            came: 0.0,
            even: 0.0,
            apart: [1.0; 2],
            synth: Synth::new(rate),
            ear: Ear::fast(rate, 60.0, 1200.0),
            tuner: Tuner::default(),
            goals: Goals::default(),
            tables: Tables {
                roots: fixed(&start_roots()),
                kinds: fixed(&start_kinds()),
                own: fixed(&start_own()),
                tone: [0.0; 16],
                beat: fixed(&start_beat()),
            },
            seen: u32::MAX,
            keys: Vec::with_capacity(128),
            latched: Vec::with_capacity(128),
            played: false,
            bend: 0.0,
            want: [(-1, 0.0); 10],
            count: 0,
            melody: 0,
            loud: 0.0,
            lift: 1.0,
            open: 0.0,
            high: Default::default(),
            body: Svf::default(),
            bright: 0.0,
            dull: 0.0,
            hiss: 0.0,
            rng: Rng::new(99),
            cone: Default::default(),
            horn: Svf::default(),
            tube: Line::new((rate * 0.02) as usize),
            tube_end: Pole(0.0),
            tube_long: 0.005 * rate,
            mode: usize::MAX,
            bands: 0,
            fade: 0.0,
            beat: 1.0,
            chip: [0.0; 2],
            chip_in: 0.0,
            crowd: std::array::from_fn(|_| Line::new((rate * 0.04) as usize)),
            sway: 0.0,
            echo: Reach::new((rate * 2.6) as usize),
            echo_long: 0.3 * rate,
            echo_quiet: f32::MAX,
            echo_dull: Default::default(),
            room: Space::new(rate),
            roomy: 0.0,
            out: 0.0,
            next: 0,
        }
    }

    /// Writes down which keys shall sound now.
    fn choose(&mut self, v: &Values, ctx: &mut Ctx, sung: Option<i32>) {
        let mut want = [(-1, 0.0); 10];
        let mut count = 0;
        let mut add = |key: i32, vel: f32| {
            if (0..128).contains(&key) && count < want.len() && !want[..count].iter().any(|w| w.0 == key) {
                want[count] = (key, vel);
                count += 1;
            }
        };
        let own: [i32; 8] = std::array::from_fn(|i| self.tables.own[i + 1] as i32);
        let learned = (self.tables.own[0] as usize).clamp(1, 8);
        let chord = |kind: f32| -> &[i32] {
            let k = (kind.max(0.0) as usize).min(LEARNED);
            if k == LEARNED { &own[..learned] } else { CHORDS[k].1 }
        };
        let keys = if v.on(P::LATCH) { &self.latched } else { &self.keys };
        let slot = match v.pick(P::WALK) {
            0 => v.pick(P::SLOT),
            k => (ctx.beat.max(0.0) / [1.0, 1.0, 2.0, 4.0, 8.0][k.min(4)]) as usize % (v[P::COUNT] as usize).clamp(1, 8),
        }
        .min(7);
        let how = match v.pick(P::NOTES) {
            0 if !self.played => 1,
            how => how,
        };
        if !keys.is_empty() || how == 0 {
            let line = v.pick(P::LINE) == 1;
            let from = if line { keys.len().saturating_sub(1) } else { 0 };
            for (key, vel) in &keys[from..] {
                if v.on(P::ONE_KEY) {
                    for d in chord(self.tables.kinds[v.pick(P::SLOT).min(7)]) {
                        add(*key as i32 + d, *vel);
                    }
                } else {
                    add(*key as i32, *vel);
                }
            }
        } else if how == 1 {
            let base = 12 * (v[P::OCTAVE] as i32 + 1);
            let root = base + self.tables.roots[slot] as i32;
            for (k, d) in chord(self.tables.kinds[slot]).iter().enumerate() {
                let mut key = root + d;
                if v.on(P::TOGETHER) {
                    // Every chord uses the same place on the keyboard, from G to the next F sharp.
                    let low = base - 5 + if k == 0 { 0 } else { 5 };
                    key = low + (key - low).rem_euclid(12);
                }
                add(key, 0.8);
            }
        } else {
            if let Some(key) = sung {
                self.melody = key;
            }
            if self.melody > 0 {
                let base = self.melody + 12 * (v[P::OCTAVE] as i32 - 3);
                for d in chord(self.tables.kinds[v.pick(P::SLOT).min(7)]) {
                    add(closest(v.pick(P::SCALE), v.pick(P::KEY), base + d), 0.8);
                }
            }
        }
        if want != self.want {
            self.synth.hold(&want[..count], v[P::GLIDE] > 0.0);
            self.want = want;
            for (k, w) in want.iter().enumerate() {
                ctx.probe(seen::KEYS + k, w.0.max(0) as f32);
            }
        }
        self.count = count;
        ctx.probe(seen::SLOT, slot as f32);
    }

    /// Echo, room and everything else that comes after speaking.
    fn behind(&mut self, l: &mut [f32], r: &mut [f32], v: &Values, ctx: &Ctx) {
        let n = l.len();
        let rust = v[P::RUST];
        if rust > 0.0 {
            let push = 1.0 + 14.0 * rust * rust;
            let back = push.powf(-0.62);
            for x in l.iter_mut().chain(r.iter_mut()) {
                *x = mix(*x, soft(*x * push + 0.12 * rust) * back - 0.12 * rust * back, (rust * 4.0).min(1.0));
            }
        }
        let crush = v[P::CRUSH];
        if crush > 0.0 {
            let every = (self.rate / 48_000.0) * (1.0 + 13.0 * crush * crush);
            let steps = 2f32.powf(12.0 - 8.0 * crush);
            for i in 0..n {
                self.chip_in -= 1.0;
                if self.chip_in <= 0.0 {
                    self.chip_in += every;
                    self.chip = [(l[i] * steps).round() / steps, (r[i] * steps).round() / steps];
                }
                l[i] = mix(l[i], self.chip[0], (crush * 5.0).min(1.0));
                r[i] = mix(r[i], self.chip[1], (crush * 5.0).min(1.0));
            }
        }
        let many = v[P::ENSEMBLE];
        self.sway += 0.7 * n as f32 / self.rate;
        self.sway -= self.sway.floor();
        for i in 0..n {
            self.crowd[0].push(l[i]);
            self.crowd[1].push(r[i]);
            if many > 0.0 {
                let ms = self.rate * 0.001;
                let t = self.sway + i as f32 * 0.7 / self.rate;
                let mut wet = [0.0; 2];
                for (c, wet) in wet.iter_mut().enumerate() {
                    for k in 0..3 {
                        let a = t + k as f32 / 3.0 + c as f32 * 0.17;
                        *wet += self.crowd[(c + k) % 2].read(ms * (9.0 + 2.2 * sine(a) + 0.35 * sine(a * 9.0)));
                    }
                }
                l[i] = (l[i] + 0.55 * many * wet[0]) / (1.0 + 0.45 * many);
                r[i] = (r[i] + 0.55 * many * wet[1]) / (1.0 + 0.45 * many);
            }
        }
        let quarter = 60.0 / ctx.tempo.max(20.0) * self.rate;
        let long = quarter * [0.25, 0.5, 0.75, 1.0, 1.5, 2.0][v.pick(P::ECHO_TIME).min(5)];
        // What the longest line holds.
        let long = long.min(((self.rate * 2.6) as usize + 8).next_power_of_two() as f32 - 9.0);
        let (level, back) = (v[P::ECHO], v[P::ECHO_BACK] * 0.92);
        let dull = corner(3200.0, self.rate);
        let far = long.max(self.echo_long);
        if level > 0.0 || self.echo_quiet <= far + n as f32 {
            self.echo.need(far as usize + 8);
        } else {
            self.echo.rest();
        }
        let mut echo = self.echo.get();
        let mut loudest = 0f32;
        for i in 0..n {
            self.echo_long += (long - self.echo_long) * 0.0004;
            let Some(echo) = echo.as_deref_mut() else { continue };
            let (a, b) = (echo[0].read(self.echo_long), echo[1].read(self.echo_long));
            let (a, b) = (self.echo_dull[0].low(a, dull), self.echo_dull[1].low(b, dull));
            // From side to side.
            let x = 0.5 * (l[i] + r[i]) * level + b * back;
            echo[0].push(x);
            echo[1].push(a);
            loudest = loudest.max(x.abs()).max(a.abs());
            l[i] += a;
            r[i] += b * 0.9;
        }
        self.echo_quiet = if loudest > 1e-7 { 0.0 } else { self.echo_quiet + n as f32 };
        let room = v[P::ROOM];
        if room > 0.0 {
            self.roomy = 6.0;
        }
        if self.roomy > 0.0 {
            self.roomy -= n as f32 / self.rate;
            let size = v[P::ROOM_SIZE];
            let shape =
                Room { size: 0.2 + 1.2 * size, decay: 0.3 + 4.0 * size * size, damp: 5200.0, low: 220.0, early: 0.5, ..Room::default() };
            let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
            for i in 0..n {
                (a[i], b[i]) = (l[i] * room, r[i] * room);
            }
            self.room.process(&mut a[..n], &mut b[..n], &shape);
            for i in 0..n {
                l[i] = l[i] * (1.0 - 0.35 * room) + a[i];
                r[i] = r[i] * (1.0 - 0.35 * room) + b[i];
            }
        } else {
            self.room.rest();
        }
    }
}

impl Engine for Robot {
    fn event(&mut self, e: Event, _v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key, vel, .. } => {
                self.played = true;
                if self.keys.is_empty() {
                    self.latched.clear();
                }
                for list in [&mut self.keys, &mut self.latched] {
                    list.retain(|k| k.0 != key);
                    if list.len() < 120 {
                        list.push((key, vel));
                    }
                }
                ctx.shared.set_held(key, true);
            }
            Event::Off { key, .. } => {
                self.keys.retain(|k| k.0 != key);
                ctx.shared.set_held(key, false);
            }
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Panic | Event::Cc { cc: 120 | 123, .. } => {
                for k in self.keys.drain(..) {
                    ctx.shared.set_held(k.0, false);
                }
                self.latched.clear();
                self.synth.silence();
                self.want = [(-1, 0.0); 10];
                self.bend = 0.0;
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let seconds = n as f32 / self.rate;
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen {
            let t = &mut self.tables;
            // `&` and not `&&`: all of them are read.
            if ctx.shared.copy(ROOTS, &mut t.roots)
                & ctx.shared.copy(KINDS, &mut t.kinds)
                & ctx.shared.copy(OWN, &mut t.own)
                & ctx.shared.copy(TONE, &mut t.tone)
                & ctx.shared.copy(BEAT, &mut t.beat)
            {
                self.seen = changed;
            }
        }

        // The voice: how loud, whether it hisses, evenly loud, nothing in the pauses.
        let mut voice = [0f32; SLICE];
        let mut hissing = [0f32; SLICE];
        let (cut, low) = (Tune::q(v[P::HISS_FROM], 0.7, self.rate), Tune::q(900.0, 0.7, self.rate));
        let (up, down) = (glide(0.004, self.rate), glide(0.12, self.rate));
        let quick = glide(0.006, self.rate);
        let gate = db(v[P::GATE]);
        for i in 0..n {
            let x = 0.5 * (io.l[i] + io.r[i]);
            self.ear.push(x);
            let p = x * x;
            self.loud += (p - self.loud) * if p > self.loud { up } else { down };
            let h = self.high[0].tick(x, &cut).high;
            let h = self.high[1].tick(h, &cut).high;
            let b = self.body.tick(x, &low).low;
            self.bright += (h * h - self.bright) * quick;
            self.dull += (b * b - self.dull) * quick;
            let level = self.loud.sqrt();
            let wide = if level > gate {
                1.0
            } else if level < gate * 0.6 {
                0.0
            } else {
                self.open
            };
            self.open += (wide - self.open) * if wide > self.open { quick } else { quick * 0.3 };
            let s = ((self.bright / (self.dull + 1e-9)).ln() * 0.5 + 0.7).clamp(0.0, 1.0) * self.open;
            self.hiss += (s - self.hiss) * quick;
            hissing[i] = h * self.hiss;
            let lift = (0.12 / level.max(0.02)).powf(v[P::EVEN]).min(8.0);
            self.lift += (lift - self.lift) * quick * 0.3;
            voice[i] = x * self.open * self.lift;
        }

        // What shall speak.
        let sung = if v.pick(P::NOTES) == 2 {
            let frame = self.ear.frame();
            let note = self.ear.note(frame.period);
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
            self.tuner.step((note > 0.0).then_some(note), &self.goals, None, 0.0, &set, seconds);
            if note > 0.0 { self.tuner.key.map(|k| k as i32) } else { None }
        } else {
            None
        };
        self.choose(v, ctx, sung);
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        let source = if io.side.is_none() { 0 } else { v.pick(P::SOURCE) };
        if source != 1 {
            let patch = Patch {
                saw: v[P::SAW],
                pulse: v[P::PULSE],
                width: v[P::WIDTH],
                sub: v[P::SUB],
                noise: v[P::NOISE],
                unison: v[P::UNISON] as usize,
                detune: v[P::DETUNE],
                spread: v[P::SPREAD],
                attack: v[P::SYN_ATTACK],
                release: v[P::SYN_RELEASE],
                glide: v[P::GLIDE],
                bend: self.bend * v[P::BEND],
                vibrato: v[P::VIBRATO],
                speed: v[P::VIB_RATE],
            };
            self.synth.run(&patch, &mut a[..n], &mut b[..n]);
        }
        let mut side = 0f32;
        if let Some((sl, sr)) = io.side {
            for i in 0..n {
                side = side.max(sl[i].abs());
                if source != 0 {
                    a[i] += sl[i];
                    b[i] += sr[i];
                }
            }
        }
        let steps = [1.0, 2.0, 3.0, 4.0, 8.0][v.pick(P::PACE).min(4)];
        let step = (ctx.beat.max(0.0) * steps) as usize % 16;
        let beat = 1.0 - v[P::RHYTHM] * (1.0 - self.tables.beat[step].clamp(0.0, 1.0));
        let mut heard = 0f32;
        for i in 0..n {
            self.beat += (beat - self.beat) * quick * 1.5;
            a[i] *= self.beat;
            b[i] *= self.beat;
            heard = heard.max(a[i].abs());
        }
        let alone = db(v[P::LEAK]) * (v[P::LEAK] > -59.5) as u8 as f32;
        let (plain_a, plain_b) = (a, b);
        let noisy = v.pick(P::HISS_KIND) == 1;
        if noisy {
            let g = self.hiss * v[P::HISS] * 0.9 * (heard > 0.0) as u8 as f32;
            for i in 0..n {
                let x = self.rng.both() * g;
                a[i] += x;
                b[i] += x;
            }
        }

        // A change of the machine happens in a very short pause.
        let mode = v.pick(P::MODE);
        let bands = COUNTS[v.pick(P::BANDS).min(8)];
        let same = mode == self.mode && (mode != 0 || bands == self.bands);
        if !same && self.fade <= 0.0 {
            (self.mode, self.bands) = (mode, bands);
        }
        let was = self.fade;
        self.fade = (self.fade + if same { seconds / 0.012 } else { -seconds / 0.006 }).clamp(0.0, 1.0);

        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let freeze = v.on(P::FREEZE);
        let throat = v[P::SHIFT];
        if self.mode == 0 {
            self.bank.set(Plan {
                bands: self.bands,
                low: v[P::LOW],
                high: v[P::HIGH],
                shift: throat,
                stretch: v[P::STRETCH] * 0.6,
                sharp: 0.5 * 4f32.powf(v[P::SHARP]),
                order: v.pick(P::SWAP),
            });
            let mut tone = [1.0; MOST];
            for (i, t) in tone.iter_mut().enumerate().take(self.bands) {
                let at = i as f32 / (self.bands - 1).max(1) as f32 * 15.0;
                let k = (at as usize).min(14);
                let x = mix(self.tables.tone[k], self.tables.tone[k + 1], at - k as f32);
                *t = if x <= -35.5 { 0.0 } else { db(x) };
            }
            let how = Move { attack: v[P::ATTACK], release: v[P::RELEASE], freeze, clear: v[P::CLEAR], wide: v[P::WIDE] };
            self.bank.run(&voice[..n], [&a[..n], &b[..n]], &tone, &how, [&mut l[..n], &mut r[..n]]);
        } else {
            let talk = self.mode == 2;
            if talk {
                let push = 1.0 + 11.0 * v[P::DRIVE] * v[P::DRIVE];
                let wide = v[P::HORN];
                let (c, d, e) = (
                    Tune::q(mix(60.0, 320.0, wide), 0.8, self.rate),
                    Tune::q(mix(14_000.0, 4_200.0, wide), 0.75, self.rate),
                    Tune::q(1450.0, 1.1, self.rate),
                );
                let long = (v[P::TUBE] * 0.02 / 343.0 * self.rate).min(self.tube.longest() - 4.0);
                let end = corner(3000.0, self.rate);
                for i in 0..n {
                    let x = soft(0.5 * (a[i] + b[i]) * push) / push.sqrt();
                    let x = self.cone[0].tick(x, &c).high;
                    let x = self.cone[1].tick(x, &d).low;
                    let x = x + self.horn.tick(x, &e).band * wide * 1.2;
                    self.tube_long += (long - self.tube_long) * 0.002;
                    let back = self.tube_end.low(self.tube.read(self.tube_long), end);
                    let x = x - 0.5 * back;
                    self.tube.push(x);
                    (a[i], b[i]) = (x, x);
                }
            }
            let way = Way {
                tubes: if talk { (v[P::TUBES] as usize).min(26) } else { v[P::TUBES] as usize },
                throat: 2f32.powf(throat / 12.0),
                sharp: 0.955 + 0.045 * (v[P::SHARP] * 1.6).min(1.0),
                attack: v[P::ATTACK].max(if talk { 0.006 } else { 0.0 }),
                release: v[P::RELEASE],
                freeze,
                clear: v[P::CLEAR] * if talk { 0.4 } else { 1.0 },
            };
            self.speech.run(&voice[..n], [&a[..n], &b[..n]], &way, [&mut l[..n], &mut r[..n]]);
        }

        let own = db(v[P::VOICE]) * (v[P::VOICE] > -59.5) as u8 as f32;
        let hiss = if noisy || freeze || heard == 0.0 { 0.0 } else { v[P::HISS] * 1.2 };
        for i in 0..n {
            let g = mix(was, self.fade, i as f32 / n as f32);
            l[i] = l[i] * g + hissing[i] * hiss * self.lift + plain_a[i] * alone;
            r[i] = r[i] * g + hissing[i] * hiss * self.lift + plain_b[i] * alone;
        }
        self.behind(&mut l[..n], &mut r[..n], v, ctx);
        // Every machine, number of bands, tone and rhythm has another loudness. The answer gets that
        // of the voice, so slowly that nobody hears it move. Short pauses count as well.
        let power = |x: &[f32]| x[..n].iter().map(|x| x * x).sum::<f32>() / n as f32;
        self.apart[0] = if self.open > 0.5 { 0.0 } else { self.apart[0] + seconds };
        self.apart[1] = if heard > 1e-3 { 0.0 } else { self.apart[1] + seconds };
        if !freeze && self.apart.iter().all(|t| *t < 0.5) && self.fade >= 1.0 {
            let k = 1.0 - (-seconds / 1.0).exp();
            self.sent += (power(&voice) - self.sent) * k;
            self.came += (0.5 * (power(&l) + power(&r)) - self.came) * k;
            if self.sent > 1e-7 && self.came > 1e-9 {
                let goal = (0.5 * (self.sent / self.came).ln()).clamp(-2.2, 2.0);
                self.even += (goal - self.even) * (1.0 - (-seconds / 0.2).exp());
            }
        }
        let even = self.even.exp();
        let mut top = 0f32;
        for i in 0..n {
            io.l[i] = ceiling(ceiling(l[i] * even, 0.5, 0.95) + io.l[i] * own, 0.85, 0.99);
            io.r[i] = ceiling(ceiling(r[i] * even, 0.5, 0.95) + io.r[i] * own, 0.85, 0.99);
            top = top.max(io.l[i].abs());
        }
        self.out = top.max(self.out * (1.0 - seconds * 6.0));

        ctx.probe(seen::HEAR, ((to_db(self.loud.sqrt() * 1.4) + 54.0) / 54.0).clamp(0.0, 1.0));
        ctx.probe(seen::SYNTH, heard);
        ctx.probe(seen::HISS, self.hiss);
        ctx.probe(seen::STEP, step as f32);
        ctx.probe(seen::SIDE, if io.side.is_some() { 1.0 + (side > 0.0005) as u8 as f32 } else { 0.0 });
        ctx.probe(seen::OUT, self.out);
        let count = if self.mode == 0 { self.bands } else { 48 };
        ctx.probe(seen::BANDS, count as f32);
        // A few places of the picture at a time.
        for _ in 0..2 {
            self.next = (self.next + 1) % count.max(1);
            let x = if self.mode == 0 {
                self.bank.level[self.next]
            } else {
                self.speech.response(100.0 * 90f32.powf(self.next as f32 / 47.0), v[P::TUBES] as usize) * 0.35
            };
            ctx.probe(seen::LEVEL + self.next, ((to_db(x) + 66.0) / 60.0).clamp(0.0, 1.0));
        }
    }
}

#[cfg(test)]
mod tests;
