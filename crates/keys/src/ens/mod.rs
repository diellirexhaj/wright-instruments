//! Ensemblewright: a string machine. Twelve oscillators are divided down to every key, the
//! sections filter them, and three bucket brigades that run at changing speeds turn the flat
//! sound into an orchestra of sorts. A small polyphonic synthesizer lies under it.

mod brigade;
mod face;
pub mod sounds;
#[cfg(test)]
mod tests;
mod trims;

use crate::parts::pedals::{Phaser, STAGES};
use brigade::{Brigades, Setting};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::face::*;
use wright_core::{Ctx, Def, Engine, Event, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::env::{Env, Shape};
use wright_dsp::osc::{blep, saw, sine, triangle};
use wright_dsp::svf::{Ladder, Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, mix, soft, span};

pub const ENSEMBLES: &[&str] = &["Off", "One point", "Wide", "Two lines", "Slow only", "Worn out"];
pub const VOWELS: [&str; 5] = ["oo", "oh", "ah", "eh", "ee"];
pub const KEYINGS: &[&str] = &["Every key", "All together"];
pub const WAVES: &[&str] = &["Saw", "Pulse", "Triangle", "Saw and sub"];
pub const PLAYS: &[&str] = &["Chords", "Up", "Down", "Up and down", "By chance", "As played"];
pub const RATES: &[&str] = &["1/2", "1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32"];
const PER_BEAT: [f64; 7] = [0.5, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0];
/// The steps of the pulse, one table with a level for each.
pub const STEPS: &str = "steps";
pub const STEP_COUNT: usize = 16;
pub const FIRST_STEPS: [f32; STEP_COUNT] = [1.0, 0.0, 0.7, 0.0, 1.0, 0.4, 0.7, 0.0, 1.0, 0.0, 0.7, 0.3, 1.0, 0.0, 0.8, 0.5];

params! { P {
    "Sections" {
        ON_BASS = Def::switch("on_bass", "Contrabass", false), ON_CELLO = Def::switch("on_cello", "Cello", false), ON_VIOLA = Def::switch("on_viola", "Viola", true), ON_VIOLIN = Def::switch("on_violin", "Violin", true),
        ON_TRUMPET = Def::switch("on_trumpet", "Trumpet", false), ON_HORN = Def::switch("on_horn", "Horn", false), ON_CHOIR = Def::switch("on_choir", "Choir", false), ON_ORGAN = Def::switch("on_organ", "Organ", false), ON_CLAV = Def::switch("on_clav", "Clavichord", false),
        V_BASS = Def::pct("v_bass", "Contrabass", 0.7), V_CELLO = Def::pct("v_cello", "Cello", 0.7), V_VIOLA = Def::pct("v_viola", "Viola", 0.7), V_VIOLIN = Def::pct("v_violin", "Violin", 0.7),
        V_TRUMPET = Def::pct("v_trumpet", "Trumpet", 0.7), V_HORN = Def::pct("v_horn", "Horn", 0.7), V_CHOIR = Def::pct("v_choir", "Choir", 0.7), V_ORGAN = Def::pct("v_organ", "Organ", 0.7), V_CLAV = Def::pct("v_clav", "Clavichord", 0.7),
        LOW_BELOW = Def::whole("low_below", "Low strings below", 36.0, 96.0, 96.0),
        ONE_LOW = Def::switch("one_low", "Only the lowest", false),
        VOWEL = Def::num("vowel", "Vowel", 0.0, 4.0, 2.0, Unit::None),
        CLAV_TIME = Def::secs("clav_time", "Clavichord rings", 0.1, 3.0, 0.7)
    }
    "Keying" {
        KEYING = Def::pick("keying", "Keys open", KEYINGS, 0),
        ATTACK = Def::secs("attack", "Crescendo", 0.003, 6.0, 0.12),
        RELEASE = Def::secs("release", "Sustain", 0.02, 10.0, 0.8),
        TOUCH = Def::pct("touch", "Touch", 0.0),
        STAIRS = Def::pct("stairs", "Raw divider", 0.35),
        MASTER = Def::switch("master", "Tuned by a divider chip", true),
        DRIFT = Def::pct("drift", "Drift", 0.2),
        VIB_DEEP = Def::cents("vib_deep", "Vibrato", 0.0, 60.0, 0.0),
        VIB_SPEED = Def::hz("vib_speed", "Vibrato speed", 1.0, 10.0, 5.8),
        VIB_WAIT = Def::secs("vib_wait", "Vibrato waits", 0.0, 3.0, 0.5)
    }
    "Tone" {
        BRIGHT = Def::both("bright", "Bright", 0.0),
        THIN = Def::hz("thin", "Low cut", 20.0, 1200.0, 60.0),
        CUT = Def::hz("cut", "Filter", 60.0, 18_000.0, 18_000.0),
        RES = Def::pct("res", "Resonance", 0.1),
        CUT_ENV = Def::both("cut_env", "Filter follows", 0.0),
        BRASS = Def::pct("brass", "Brass opens", 0.5),
        R_ON = Def::switch("r_on", "Resonator", false),
        R1_HZ = Def::hz("r1_hz", "Low", 60.0, 800.0, 240.0), R1_Q = Def::pct("r1_q", "Low Q", 0.35), R1_V = Def::db("r1_v", "Low gain", -18.0, 18.0, 6.0),
        R2_HZ = Def::hz("r2_hz", "Middle", 250.0, 3500.0, 900.0), R2_Q = Def::pct("r2_q", "Middle Q", 0.35), R2_V = Def::db("r2_v", "Middle gain", -18.0, 18.0, 6.0),
        R3_HZ = Def::hz("r3_hz", "High", 1000.0, 12_000.0, 3000.0), R3_Q = Def::pct("r3_q", "High Q", 0.35), R3_V = Def::db("r3_v", "High gain", -18.0, 18.0, 6.0),
        R_DRY = Def::pct("r_dry", "Straight", 0.35)
    }
    "Ensemble" {
        ENS = Def::pick("ens", "Ensemble", ENSEMBLES, 2),
        ENS_SLOW = Def::pct("ens_slow", "Slow depth", 0.6),
        ENS_FAST = Def::pct("ens_fast", "Fast depth", 0.4),
        SLOW_HZ = Def::hz("slow_hz", "Slow speed", 0.05, 3.0, 0.6),
        FAST_HZ = Def::hz("fast_hz", "Fast speed", 2.0, 12.0, 6.0),
        ENS_MIX = Def::pct("ens_mix", "Wet", 1.0),
        ENS_AGE = Def::pct("ens_age", "Chips", 0.3),
        E_BRASS = Def::switch("e_brass", "Brass and organ too", true),
        E_SYNTH = Def::switch("e_synth", "Synthesizer too", true),
        PHASE = Def::switch("phase", "Phaser", false),
        PHASE_KIND = Def::pick("phase_kind", "Stages", STAGES, 0),
        PHASE_SPEED = Def::hz("phase_speed", "Phaser speed", 0.03, 8.0, 0.25),
        PHASE_DEPTH = Def::pct("phase_depth", "Phaser depth", 0.7),
        PHASE_BACK = Def::pct("phase_back", "Phaser colour", 0.35)
    }
    "Synthesizer" {
        S_LEVEL = Def::pct("s_level", "Synth", 0.0),
        S_WAVE = Def::pick("s_wave", "Wave", WAVES, 0),
        S_OCTAVE = Def::whole("s_octave", "Synth octave", -2.0, 2.0, 0.0),
        S_WIDTH = Def::pct("s_width", "Pulse width", 0.5),
        S_DETUNE = Def::cents("s_detune", "Detune", 0.0, 40.0, 8.0),
        S_SPREAD = Def::pct("s_spread", "Spread", 0.5),
        S_CUT = Def::hz("s_cut", "Cutoff", 40.0, 16_000.0, 1200.0),
        S_RES = Def::pct("s_res", "Peak", 0.2),
        S_ENV = Def::both("s_env", "Envelope", 0.4),
        S_KEY = Def::pct("s_key", "Key follow", 0.4),
        SA = Def::secs("sa", "Attack", 0.001, 8.0, 0.01),
        SD = Def::secs("sd", "Decay", 0.01, 12.0, 0.8),
        SS = Def::pct("ss", "Hold", 0.6),
        SR = Def::secs("sr", "Release", 0.01, 12.0, 0.6),
        S_TOUCH = Def::pct("s_touch", "Synth touch", 0.5)
    }
    "Movement" {
        PLAY = Def::pick("play", "Synth plays", PLAYS, 0),
        RATE = Def::pick("rate", "Steps", RATES, 4),
        SPAN = Def::whole("span", "Octaves", 1.0, 4.0, 2.0),
        GATE = Def::pct("gate", "Length", 0.6),
        HOLD = Def::switch("hold", "Hold", false),
        PULSE = Def::pct("pulse", "Strings pulse", 0.0),
        PULSE_RATE = Def::pick("pulse_rate", "Pulse steps", RATES, 4),
        PULSE_SOFT = Def::pct("pulse_soft", "Pulse edges", 0.3),
        LEVEL = Def::db("level", "Level", -24.0, 24.0, 0.0)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Ensemblewright",
    id: "ensemblewright",
    tagline: "A string machine with real dividers, three bucket brigades and a synthesizer below them",
    size: (1180.0, 700.0),
    theme: Theme::new(0xd9ceb4, 0xf1e8d3, 0x33261d, 0xd4531c)
        .second(0x1f7f7c)
        .glass(0x1d1a1c)
        .knob(Knob::Plastic, 0x3a2c24)
        .surface(Surface::Flat)
        .faces(Face::Round, Face::Round)
        .round(10.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Machine::new(rate, shared)),
    face: face::draw,
    ..Spec::BASE
};

/// Probes: the delays of the three lines from 0 to 1, how loud it is in front of them, the step
/// of the pulse, the note of the arpeggio, and the levels of the nine sections.
pub const LINES: usize = 0;
pub const INPUT: usize = 3;
pub const STEP_NOW: usize = 4;
pub const ARP_NOW: usize = 5;
pub const SECTION: usize = 8;

/// Dividers of the chip that made the top octave from one clock: C to B.
pub const CHIP: [f32; 12] = [478.0, 451.0, 426.0, 402.0, 379.0, 358.0, 338.0, 319.0, 301.0, 284.0, 268.0, 253.0];

/// Cents by which the chip misses the tempered scale, against its A.
pub fn chip_cents(class: usize) -> f32 {
    let wanted = (class as f32 - 9.0) * 100.0;
    1200.0 * (CHIP[9] / CHIP[class]).log2() - wanted
}

const NOTES: usize = 140;
const VOICES: usize = 14;

#[derive(Clone, Copy, Default)]
struct Key {
    down: bool,
    /// Held by the pedal.
    kept: bool,
    vel: f32,
    env: f32,
    clav: f32,
    /// The clavichord as it is heard: it follows `clav` within two milliseconds, without a click.
    pluck: f32,
    live: bool,
}

#[derive(Clone, Copy)]
struct Voice {
    key: u8,
    ch: u8,
    vel: f32,
    age: u32,
    phase: [f32; 3],
    env: Env,
    ladder: Ladder,
    side: f32,
    cut: f32,
}

struct Machine {
    rate: f32,
    /// Phases of the twelve lowest notes. All other notes are these, doubled again and again.
    master: [f64; 12],
    drift: [f32; 12],
    drift_to: [f32; 12],
    drift_wait: f32,
    keys: [Key; 128],
    live: Vec<u8>,
    pedal: bool,
    /// The envelope that all keys share when they are keyed together, and the filter's.
    together: f32,
    follow: f32,
    down: usize,
    since: f32,
    waves: Box<[[f32; SLICE]; NOTES]>,
    made: Box<[u32; NOTES]>,
    round: u32,
    vib: f32,
    bend: [f32; 16],
    press: f32,
    tones: [Pole; 12],
    bands: [Svf; 12],
    choir: [Svf; 4],
    main: [Ladder; 1],
    cut: f32,
    resonator: [Svf; 3],
    brigades: Brigades,
    phaser: Phaser,
    voices: [Voice; VOICES],
    clock: u32,
    // The arpeggio.
    order: Vec<(u8, u8, f32)>,
    latched: bool,
    at: f64,
    step: i64,
    playing: Option<(u8, u8)>,
    left: f32,
    index: usize,
    steps: [f32; STEP_COUNT],
    seen: u32,
    pulse: f32,
    pulse_at: f64,
    rng: Rng,
    dc: [Pole; 3],
}

/// Formants of the five vowels: Hz and decibels.
const FORMANTS: [[(f32, f32); 4]; 5] = [
    [(320.0, 0.0), (800.0, -10.0), (2450.0, -26.0), (3400.0, -34.0)],
    [(430.0, 0.0), (860.0, -6.0), (2500.0, -24.0), (3500.0, -32.0)],
    [(760.0, 0.0), (1200.0, -4.0), (2700.0, -18.0), (3700.0, -26.0)],
    [(480.0, 0.0), (1850.0, -9.0), (2600.0, -15.0), (3700.0, -26.0)],
    [(300.0, 0.0), (2250.0, -14.0), (3000.0, -16.0), (3800.0, -24.0)],
];

impl Machine {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        let voice =
            Voice { key: 0, ch: 0, vel: 0.0, age: 0, phase: [0.0; 3], env: Env::default(), ladder: Ladder::default(), side: 0.0, cut: 0.0 };
        let mut rng = Rng::new(1975);
        Self {
            rate,
            master: std::array::from_fn(|_| rng.unit() as f64),
            drift: [0.0; 12],
            drift_to: [0.0; 12],
            drift_wait: 0.0,
            keys: [Key::default(); 128],
            live: Vec::with_capacity(128),
            pedal: false,
            together: 0.0,
            follow: 0.0,
            down: 0,
            since: 0.0,
            waves: Box::new([[0.0; SLICE]; NOTES]),
            made: Box::new([0; NOTES]),
            round: 0,
            vib: 0.0,
            bend: [0.0; 16],
            press: 0.0,
            tones: Default::default(),
            bands: Default::default(),
            choir: Default::default(),
            main: Default::default(),
            cut: 18_000.0,
            resonator: Default::default(),
            brigades: Brigades::new(rate),
            phaser: Phaser::default(),
            voices: [voice; VOICES],
            clock: 0,
            order: Vec::with_capacity(64),
            latched: false,
            at: 0.0,
            step: -1,
            playing: None,
            left: 0.0,
            index: 0,
            steps: FIRST_STEPS,
            seen: u32::MAX,
            pulse: 1.0,
            pulse_at: 0.0,
            rng,
            dc: Default::default(),
        }
    }

    fn strike(&mut self, key: u8, vel: f32, v: &Values) {
        let together = v.pick(P::KEYING) == 1;
        if self.down == 0 {
            self.since = 0.0;
            if together {
                // The last chord may still ring; a new one takes its place.
                for k in &self.live {
                    self.keys[*k as usize].env = 0.0;
                    self.keys[*k as usize].live = false;
                }
                self.live.clear();
            }
        }
        let k = &mut self.keys[key as usize];
        if !k.down {
            self.down += 1;
        }
        (k.down, k.kept, k.vel, k.clav) = (true, false, vel, 1.0);
        if !k.live {
            k.live = true;
            k.env = 0.0;
            self.live.push(key);
        }
    }

    fn lift(&mut self, key: u8) {
        let k = &mut self.keys[key as usize];
        if k.down {
            k.down = false;
            k.kept = false;
            self.down = self.down.saturating_sub(1);
        }
    }

    fn sing(&mut self, key: u8, ch: u8, vel: f32, v: &Values) {
        self.clock += 1;
        let at = (0..VOICES)
            .find(|k| !self.voices[*k].env.is_on())
            .or_else(|| (0..VOICES).filter(|k| !self.voices[*k].env.is_held()).min_by_key(|k| self.voices[*k].age))
            .unwrap_or_else(|| (0..VOICES).min_by_key(|k| self.voices[*k].age).unwrap_or(0));
        let spread = v[P::S_SPREAD];
        let side = spread * if self.clock % 2 == 0 { 0.8 } else { -0.8 };
        let phase = [self.rng.unit(), self.rng.unit(), self.rng.unit()];
        let voice = &mut self.voices[at];
        if !voice.env.is_on() {
            voice.ladder = Ladder::default();
            voice.phase = phase;
            voice.cut = 0.0;
        }
        (voice.key, voice.ch, voice.vel, voice.age, voice.side) = (key, ch, vel, self.clock, side);
        voice.env.on();
    }

    fn hush(&mut self, key: u8, ch: u8) {
        for x in self.voices.iter_mut().filter(|x| x.key == key && x.ch == ch && x.env.is_held()) {
            x.env.off();
        }
    }

    /// Walks through the held notes for the synthesizer.
    fn arpeggio(&mut self, n: usize, v: &Values, ctx: &Ctx) {
        let mode = v.pick(P::PLAY);
        if mode == 0 || self.order.is_empty() {
            if let Some((key, ch)) = self.playing.take() {
                self.hush(key, ch);
            }
            self.step = -1;
            self.at = 0.0;
            return;
        }
        let per = PER_BEAT[v.pick(P::RATE).min(6)];
        let step = n as f64 * ctx.beats_per_sample() * per;
        self.at = if ctx.playing { ctx.beat * per } else { self.at + step };
        self.left -= step as f32;
        if self.left <= 0.0
            && let Some((key, ch)) = self.playing.take()
        {
            self.hush(key, ch);
        }
        let k = self.at.floor() as i64;
        if k == self.step {
            return;
        }
        self.step = k;
        if let Some((key, ch)) = self.playing.take() {
            self.hush(key, ch);
        }
        let octaves = v[P::SPAN] as usize;
        let count = self.order.len() * octaves;
        let walk = self.index;
        self.index = self.index.wrapping_add(1);
        let i = match mode {
            1 | 5 => walk % count,
            2 => count - 1 - walk % count,
            3 => {
                let turn = (2 * count).saturating_sub(2).max(1);
                let i = walk % turn;
                if i < count { i } else { turn - i }
            }
            _ => ((self.rng.unit() * count as f32) as usize).min(count - 1),
        };
        let (octave, rank) = (i / self.order.len(), i % self.order.len());
        // Sorted from low to high, except when the order of playing is wanted.
        let note = if mode == 5 {
            self.order[rank]
        } else {
            let mut low = 0u8;
            let mut found = self.order[0];
            for _ in 0..=rank {
                if let Some(o) = self.order.iter().filter(|o| o.0 >= low).min_by_key(|o| o.0) {
                    found = *o;
                    low = o.0 + 1;
                }
            }
            found
        };
        let key = note.0 as usize + 12 * octave;
        if key < 128 {
            self.sing(key as u8, note.1, note.2, v);
            self.playing = Some((key as u8, note.1));
            self.left = 0.05 + 0.95 * v[P::GATE];
        }
    }

    /// The saw of a note of the divider, made once in each round.
    fn wave(&mut self, note: usize, step: &[f64; 12], n: usize) {
        if note >= NOTES || self.made[note] == self.round {
            return;
        }
        self.made[note] = self.round;
        let (class, octave) = (note % 12, note / 12);
        let many = (1u64 << octave) as f64;
        let dt = (step[class] * many) as f32;
        let out = &mut self.waves[note];
        if dt > 0.45 {
            out.fill(0.0);
            return;
        }
        let mut p = self.master[class];
        for y in &mut out[..n] {
            p += step[class];
            let t = (p * many).fract() as f32;
            *y = saw(t, dt);
        }
    }
}

impl Engine for Machine {
    fn event(&mut self, e: Event, v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::On { key, ch, vel } => {
                let key = key & 127;
                let ch = ch & 15;
                self.strike(key, vel, v);
                if v.on(P::HOLD) && v.pick(P::PLAY) > 0 {
                    // A new chord replaces the one that is held for ever.
                    if self.down <= 1 {
                        self.order.clear();
                        self.index = 0;
                    }
                    self.latched = true;
                } else if self.order.is_empty() {
                    self.index = 0;
                }
                self.order.retain(|o| o.0 != key);
                if self.order.len() < 60 {
                    self.order.push((key, ch, vel));
                }
                if v.pick(P::PLAY) == 0 {
                    self.hush(key, ch);
                    if v[P::S_LEVEL] > 0.0 {
                        self.sing(key, ch, vel, v);
                    }
                }
            }
            Event::Off { key, ch, .. } => {
                let key = key & 127;
                if self.pedal {
                    self.keys[key as usize].kept = true;
                    return;
                }
                self.lift(key);
                self.hush(key, ch & 15);
                if !(v.on(P::HOLD) && v.pick(P::PLAY) > 0) {
                    self.order.retain(|o| o.0 != key);
                }
            }
            Event::Cc { cc: 64, value, .. } => {
                self.pedal = value > 0.5;
                if !self.pedal {
                    for key in 0..128u8 {
                        if self.keys[key as usize].kept {
                            self.lift(key);
                            for x in self.voices.iter_mut().filter(|x| x.key == key && x.env.is_held()) {
                                x.env.off();
                            }
                            if !v.on(P::HOLD) {
                                self.order.retain(|o| o.0 != key);
                            }
                        }
                    }
                }
            }
            Event::Bend { ch, semis } => self.bend[ch as usize & 15] = semis,
            Event::Pressure { value, .. } => self.press = value,
            Event::Panic => {
                self.keys = [Key::default(); 128];
                self.live.clear();
                self.order.clear();
                self.voices.iter_mut().for_each(|x| x.env.kill());
                (self.down, self.pedal, self.playing, self.together) = (0, false, None, 0.0);
                self.brigades.clear();
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let nf = n as f32;
        let rate = self.rate;
        let dt = nf / rate;
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen {
            let mut new = FIRST_STEPS;
            if ctx.shared.copy(STEPS, &mut new) {
                self.steps = new;
                self.seen = changed;
            }
        }
        if self.latched && !v.on(P::HOLD) {
            // Letting go of the hold also lets go of the chord.
            self.latched = false;
            let keys = &self.keys;
            self.order.retain(|o| keys[o.0 as usize].down);
        }
        self.arpeggio(n, v, ctx);

        // Pitch of the twelve oscillators.
        self.since += dt;
        self.vib = (self.vib + v[P::VIB_SPEED] * dt).fract();
        let deep = v[P::VIB_DEEP] * span(self.since, v[P::VIB_WAIT], v[P::VIB_WAIT] + 0.6, 0.0, 1.0)
            + 30.0 * self.press * (v[P::VIB_DEEP] > 0.0) as u8 as f32;
        let vib = deep * sine(self.vib);
        self.drift_wait -= dt;
        if self.drift_wait <= 0.0 {
            self.drift_wait = 0.8;
            for d in &mut self.drift_to {
                *d = self.rng.bell() * 5.0;
            }
        }
        let step: [f64; 12] = std::array::from_fn(|c| {
            self.drift[c] += (self.drift_to[c] - self.drift[c]) * (dt * 0.7).min(1.0);
            let cents = vib + self.drift[c] * v[P::DRIFT] + if v.on(P::MASTER) { chip_cents(c) } else { 0.0 };
            ((ctx.tuning.hz[60 + c] / 32.0) * (cents / 1200.0 + self.bend[0] / 12.0).exp2() / rate) as f64
        });

        // The keys: each has a gate of its own, or all share one.
        let together = v.pick(P::KEYING) == 1;
        let per = |seconds: f32| 1.0 - (-dt / seconds.max(0.0005)).exp();
        let (up, down, quick) = (per(v[P::ATTACK] * 0.45), per(v[P::RELEASE] * 0.3), per(0.008));
        let gate = (self.down > 0) as u8 as f32;
        self.together += (1.15 * gate - self.together) * if gate > 0.0 { up } else { down };
        self.together = self.together.min(1.0);
        self.follow += (gate - self.follow) * if gate > 0.0 { up } else { down };
        let fade = (-dt / v[P::CLAV_TIME].max(0.02) * 3.0).exp();
        let touch = v[P::TOUCH];
        let lowest = self.live.iter().copied().filter(|k| self.keys[*k as usize].down).min();
        self.round = self.round.wrapping_add(1).max(1);

        // One bus for each kind of filter: 16 foot, 8 foot low, 8 foot, 4 foot, brass, pulses.
        let mut bus = [[0f32; SLICE]; 8];
        const B16: usize = 0;
        const B8L: usize = 1;
        const B8: usize = 2;
        const B4: usize = 3;
        const HORNS: usize = 4;
        const VOICE: usize = 5;
        const PIPES: usize = 6;
        const PLUCK: usize = 7;
        let on = |k: usize| v.nth(P::ON_BASS, k) > 0.5;
        let used = [on(0), on(1), on(2), on(3), on(4) || on(5), on(6), on(7), on(8)];
        let stairs = v[P::STAIRS];
        // Sound that no section takes is not added up.
        let heard = [used[0], used[1], used[2], used[3], used[4], used[5], used[6], used[7]];
        let mut k = 0;
        while k < self.live.len() {
            let key = self.live[k] as usize;
            let c = &mut self.keys[key];
            let was = c.env * if together { 1.0 } else { c.env.sqrt() };
            let clav_was = c.pluck;
            if together {
                let to = (c.down || self.down == 0) as u8 as f32;
                c.env += (to - c.env) * quick;
            } else {
                c.env = (c.env + (1.15 * c.down as u8 as f32 - c.env) * if c.down { up } else { down }).min(1.0);
            }
            c.clav *= if c.down { fade } else { fade * 0.75 };
            let now = c.env * if together { 1.0 } else { c.env.sqrt() };
            c.pluck += (c.clav - c.pluck) * 0.4;
            let clav_now = c.pluck;
            let loud = mix(1.0, 0.25 + 0.95 * c.vel, touch);
            let gone = if together { c.env < 1e-4 || self.together < 2e-4 && self.down == 0 } else { !c.down && c.env < 1e-4 };
            if gone && !c.down {
                c.live = false;
                self.live.swap_remove(k);
                continue;
            }
            k += 1;
            let low = (key as f32) < v[P::LOW_BELOW] && (!v.on(P::ONE_LOW) || Some(key as u8) == lowest || !self.keys[key].down);
            // Small capacitors behind each octave make high keys rounder and softer.
            let even = db(span(key as f32, 48.0, 96.0, 0.0, -6.0));
            let (a, b) = (was * loud * even, now * loud * even);
            // What each key needs: 16 foot is the note itself an octave lower.
            for (feet, buses) in [(-12i32, [B16, usize::MAX, usize::MAX]), (0, [B8, B8L, HORNS]), (12, [B4, PIPES, usize::MAX])] {
                let wanted = match feet {
                    -12 => used[0] && low,
                    0 => used[1] && low || used[2] || used[4] || used[5] || used[6] || used[7],
                    _ => used[3] || used[5] || used[6] || used[7],
                };
                let note = key as i32 + feet;
                if !wanted || note < 0 {
                    continue;
                }
                self.wave(note as usize, &step, n);
                let rough = stairs > 0.0 && note + 48 < NOTES as i32;
                if rough {
                    self.wave(note as usize + 48, &step, n);
                }
                // The divider makes a staircase of sixteen steps instead of a ramp.
                let fine = if rough { stairs / 16.0 } else { 0.0 };
                let (main, tiny) = (self.waves[note as usize], self.waves[(note as usize + 48).min(NOTES - 1)]);
                for bus_at in buses.into_iter().filter(|b| *b != usize::MAX) {
                    if !heard[bus_at] || bus_at == B16 && !low || bus_at == B8L && !low {
                        continue;
                    }
                    for (i, y) in bus[bus_at][..n].iter_mut().enumerate() {
                        let g = a + (b - a) * i as f32 / nf;
                        *y += (main[i] - fine * tiny[i]) * g;
                    }
                }
                // Two saws an octave apart make a square, and squares are what throats and
                // reeds of plastic are made of.
                let share = match feet {
                    0 => 1.0,
                    12 => -0.5,
                    _ => 0.0,
                };
                if share != 0.0 && (used[5] || used[7]) {
                    if used[5] {
                        for (i, y) in bus[VOICE][..n].iter_mut().enumerate() {
                            *y += main[i] * share * (a + (b - a) * i as f32 / nf);
                        }
                    }
                    if used[7] {
                        let (ca, cb) = (clav_was * loud * even, clav_now * loud * even);
                        for (i, y) in bus[PLUCK][..n].iter_mut().enumerate() {
                            *y += main[i] * (0.6 + share) * (ca + (cb - ca) * i as f32 / nf);
                        }
                    }
                }
                if feet == 0 && used[6] {
                    for (i, y) in bus[PIPES][..n].iter_mut().enumerate() {
                        *y += 0.9 * main[i] * (a + (b - a) * i as f32 / nf);
                    }
                }
            }
        }
        for c in 0..12 {
            self.master[c] = (self.master[c] + step[c] * n as f64).fract();
        }

        // The sections.
        let bright = v[P::BRIGHT];
        let lift = 2f32.powf(1.3 * bright);
        let level = |k: usize| {
            let x = v.nth(P::V_BASS, k);
            x * x * 2.0
        };
        let mut strings = [0f32; SLICE];
        let mut brass = [0f32; SLICE];
        let pole = |f: f32| corner((f * lift).min(20_000.0), rate);
        let open = mix(1.0, 0.25 + 0.9 * if together { self.together } else { self.follow }, v[P::BRASS]);
        let vowel = v[P::VOWEL].clamp(0.0, 4.0);
        let (from, part) = ((vowel as usize).min(3), vowel - (vowel as usize).min(3) as f32);
        let mut loudness = [0f32; 9];
        if used[0] {
            let (k, g) = (pole(420.0), level(0) * 1.5);
            for i in 0..n {
                let x = self.tones[0].low(bus[B16][i], k);
                let y = self.tones[1].low(x, k) * g;
                loudness[0] = loudness[0].max(y.abs());
                strings[i] += y;
            }
        }
        if used[1] {
            let (k, h, g) = (pole(1100.0), corner(70.0, rate), level(1) * 0.9);
            for i in 0..n {
                let x = self.tones[2].low(bus[B8L][i], k);
                let x = self.tones[3].low(x, k);
                let y = self.tones[4].high(x, h) * g;
                loudness[1] = loudness[1].max(y.abs());
                strings[i] += y;
            }
        }
        if used[2] {
            let (k, h, g) = (pole(4200.0), corner(230.0, rate), level(2) * 0.55);
            let t = Tune::q(1800.0, 0.8, rate);
            for i in 0..n {
                let x = self.tones[5].low(bus[B8][i], k);
                let x = self.tones[6].high(x, h);
                let y = (x + 0.5 * self.bands[0].tick(x, &t).band) * g;
                loudness[2] = loudness[2].max(y.abs());
                strings[i] += y;
            }
        }
        if used[3] {
            let (k, h, g) = (pole(7800.0), corner(620.0, rate), level(3) * 0.60);
            let t = Tune::q(3200.0, 0.8, rate);
            for i in 0..n {
                let x = self.tones[7].low(bus[B4][i], k);
                let x = self.tones[8].high(x, h);
                let y = (x + 0.6 * self.bands[1].tick(x, &t).band) * g;
                loudness[3] = loudness[3].max(y.abs());
                strings[i] += y;
            }
        }
        if used[4] {
            for (which, f, q, g) in [(4usize, 1650.0f32, 1.6f32, 1.5f32), (5, 560.0, 1.3, 1.6)] {
                if !on(which) {
                    continue;
                }
                let t = Tune::q((f * open * lift).min(9000.0), q, rate);
                let g = g * level(which);
                for i in 0..n {
                    let o = self.bands[which - 2].tick(bus[HORNS][i], &t);
                    let y = (o.low * 0.55 + o.band) * g;
                    loudness[which] = loudness[which].max(y.abs());
                    brass[i] += y;
                }
            }
        }
        if used[5] {
            let tunes: [(Tune, f32); 4] = std::array::from_fn(|k| {
                let (a, b) = (FORMANTS[from][k], FORMANTS[from + 1][k]);
                (Tune::q(a.0 * (b.0 / a.0).powf(part) * 2f32.powf(0.35 * bright), 5.0 + k as f32, rate), db(mix(a.1, b.1, part)))
            });
            let g = level(6) * 2.2;
            for i in 0..n {
                let x = bus[VOICE][i];
                let mut y = 0.0;
                for (f, (t, a)) in self.choir.iter_mut().zip(&tunes) {
                    y += f.tick(x, t).band * a;
                }
                let y = y * g;
                loudness[6] = loudness[6].max(y.abs());
                strings[i] += y;
            }
        }
        if used[6] {
            let (k, g) = (pole(1500.0), level(7) * 0.8);
            for i in 0..n {
                let x = self.tones[9].low(bus[PIPES][i], k);
                let y = self.tones[10].low(x, k) * g;
                loudness[7] = loudness[7].max(y.abs());
                brass[i] += y;
            }
        }
        if used[7] {
            let (t, g) = (Tune::q(900.0 * lift, 0.7, rate), level(8) * 0.8);
            for i in 0..n {
                let o = self.bands[4].tick(bus[PLUCK][i], &t);
                // The keyers of these machines run out of voltage, which rounds the spikes.
                let y = soft(0.9 * (0.7 * o.high + 0.9 * o.band)) * g * 1.2;
                loudness[8] = loudness[8].max(y.abs());
                brass[i] += y;
            }
        }
        for (k, x) in loudness.into_iter().enumerate() {
            ctx.probe(SECTION + k, x);
        }

        // The pulse of the strings.
        let share = v[P::PULSE];
        if share > 0.0 {
            let per_beat = PER_BEAT[v.pick(P::PULSE_RATE).min(6)];
            self.pulse_at = if ctx.playing {
                ctx.beat * per_beat
            } else if self.down == 0 && self.follow < 0.01 {
                0.0
            } else {
                self.pulse_at + n as f64 * ctx.beats_per_sample() * per_beat
            };
            let k = (self.pulse_at.floor() as i64).rem_euclid(STEP_COUNT as i64) as usize;
            let to = mix(1.0, self.steps[k], share);
            let soft = per(0.002 + 0.06 * v[P::PULSE_SOFT]);
            let from = self.pulse;
            self.pulse += (to - self.pulse) * soft;
            for i in 0..n {
                let g = from + (self.pulse - from) * i as f32 / nf;
                strings[i] *= g;
                brass[i] *= g;
            }
            ctx.probe(STEP_NOW, k as f32);
        } else {
            self.pulse = 1.0;
            ctx.probe(STEP_NOW, -1.0);
        }
        if together {
            let g = self.together * self.together;
            strings[..n].iter_mut().chain(&mut brass[..n]).for_each(|x| *x *= g);
        }

        // The synthesizer.
        let (mut sl, mut sr) = ([0f32; SLICE], [0f32; SLICE]);
        let synth = v[P::S_LEVEL] * v[P::S_LEVEL] * 1.1;
        let shape = Shape::new(v[P::SA], v[P::SD], v[P::SS], v[P::SR]);
        let wave = v.pick(P::S_WAVE);
        let width = (0.5 * v[P::S_WIDTH] + 0.02).min(0.5) + 0.0;
        for x in self.voices.iter_mut().filter(|x| x.env.is_on()) {
            let was = x.env.value();
            let env = x.env.step(&shape, nf, rate);
            if synth <= 0.0 {
                continue;
            }
            let note = x.key as f32 + 12.0 * v[P::S_OCTAVE];
            let hz = ctx.tuning.at(note.clamp(0.0, 127.0)) * (vib / 1200.0 + self.bend[x.ch as usize] / 12.0).exp2();
            let off = v[P::S_DETUNE] / 1200.0;
            let steps = [hz * (-0.5 * off).exp2() / rate, hz * (0.5 * off).exp2() / rate, 0.5 * hz / rate];
            if steps[1] > 0.45 {
                continue;
            }
            let loud = mix(1.0, x.vel, v[P::S_TOUCH]);
            let octaves = 7.0 * v[P::S_ENV] * env * mix(1.0, x.vel, 0.6 * v[P::S_TOUCH]) + v[P::S_KEY] * (note - 60.0) / 12.0;
            let f = (v[P::S_CUT] * octaves.exp2()).clamp(25.0, 0.42 * rate);
            x.cut = if x.cut == 0.0 { f } else { x.cut + (f - x.cut) * 0.4 };
            let g = (std::f32::consts::PI * x.cut / rate).tan();
            let res = v[P::S_RES];
            let (left, right) = wright_dsp::pan(x.side);
            let more = 1.0 + 1.6 * res;
            for i in 0..n {
                let mut y = 0.0;
                for k in 0..2 {
                    let p = &mut x.phase[k];
                    *p += steps[k];
                    *p -= (*p >= 1.0) as u8 as f32;
                    y += match wave {
                        1 => {
                            let q = *p + width;
                            let q = q - (q >= 1.0) as u8 as f32;
                            saw(*p, steps[k]) - saw(q, steps[k])
                        }
                        2 => 1.6 * triangle(*p),
                        _ => saw(*p, steps[k]),
                    };
                }
                if wave == 3 {
                    let p = &mut x.phase[2];
                    *p += steps[2];
                    *p -= (*p >= 1.0) as u8 as f32;
                    let q = if *p >= 0.5 { *p - 0.5 } else { *p + 0.5 };
                    y += 0.9 * ((if *p < 0.5 { 1.0 } else { -1.0 }) + blep(*p, steps[2]) - blep(q, steps[2]));
                }
                let y = x.ladder.tick(y * 0.35, g, res * 1.02)[3] * more;
                let e = was + (env - was) * i as f32 / nf;
                let y = y * e * loud * synth;
                sl[i] += y * left;
                sr[i] += y * right;
            }
            x.ladder.settle();
        }
        ctx.probe(ARP_NOW, self.playing.map_or(-1.0, |p| p.0 as f32));

        // Low cut, the big filter and the resonator work on everything that is a string.
        let thin = corner(v[P::THIN], rate);
        let e = if together { self.together } else { self.follow };
        let f = (v[P::CUT]
            * (5.0 * v[P::CUT_ENV] * (e - if v[P::CUT_ENV] > 0.0 { 1.0 } else { 0.0 })
                + 1.5 * self.press * (v[P::CUT] < 17_000.0) as u8 as f32)
                .exp2())
        .clamp(30.0, 0.42 * rate);
        self.cut += (f - self.cut) * 0.3;
        let filter = self.cut < 17_000.0;
        let g = (std::f32::consts::PI * self.cut / rate).tan();
        let res = v[P::RES];
        let resonate = v.on(P::R_ON);
        let bands: [(Tune, f32); 3] = std::array::from_fn(|k| {
            (Tune::q(v.nth(P::R1_HZ, 3 * k), 0.7 * 16f32.powf(v.nth(P::R1_HZ, 3 * k + 1)), rate), db(v.nth(P::R1_HZ, 3 * k + 2)))
        });
        let too = v.on(P::E_BRASS);
        let synth_too = v.on(P::E_SYNTH);
        let mut wet = [0f32; SLICE];
        let mut dry = [0f32; SLICE];
        let mut input = 0f32;
        for i in 0..n {
            let mut x = strings[i] + if too { brass[i] } else { 0.0 };
            if filter {
                x = self.main[0].tick(x * 0.5, g, res)[3] * 2.0 * (1.0 + res);
            }
            x = self.dc[0].high(x, thin);
            if resonate {
                let mut y = x * v[P::R_DRY];
                for (f, (t, a)) in self.resonator.iter_mut().zip(&bands) {
                    y += f.tick(x, t).band * a;
                }
                x = y;
            }
            wet[i] = 0.16 * x;
            dry[i] = 0.16 * if too { 0.0 } else { brass[i] };
            if synth_too {
                wet[i] += 0.35 * (sl[i] + sr[i]);
                (sl[i], sr[i]) = (0.0, 0.0);
            }
            input = input.max(wet[i].abs());
        }
        ctx.probe(INPUT, input);
        self.main[0].settle();
        for f in self.bands.iter_mut().chain(&mut self.choir).chain(&mut self.resonator) {
            f.settle();
        }

        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let set = Setting {
            kind: v.pick(P::ENS),
            slow: v[P::ENS_SLOW],
            fast: v[P::ENS_FAST],
            slow_hz: v[P::SLOW_HZ],
            fast_hz: v[P::FAST_HZ],
            mix: v[P::ENS_MIX],
            age: v[P::ENS_AGE],
        };
        self.brigades.process(&wet[..n], &mut l[..n], &mut r[..n], &set, &mut self.rng);
        for (k, x) in self.brigades.shown.iter().enumerate() {
            ctx.probe(LINES + k, *x);
        }
        for i in 0..n {
            l[i] += dry[i] + 0.5 * sl[i];
            r[i] += dry[i] + 0.5 * sr[i];
        }
        self.phaser.process(
            &mut l[..n],
            &mut r[..n],
            v.on(P::PHASE),
            v.pick(P::PHASE_KIND),
            v[P::PHASE_SPEED],
            v[P::PHASE_DEPTH],
            v[P::PHASE_BACK],
            rate,
        );
        let level = db(v[P::LEVEL]);
        for i in 0..n {
            io.l[i] = l[i] * level;
            io.r[i] = r[i] * level;
        }
    }
}
