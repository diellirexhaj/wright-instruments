//! Chipwright: four tracks of small sounds, each made by a chip of its own choice, moved by lists
//! of numbers fifty times in a second, and a pattern to write music with.

mod face;
pub use face::compose;
pub mod sound;
mod sounds;
pub mod track;

use crate::analog::osc::{Osc, plain, shape};
use crate::fm::op::sine;
use crate::kit::arp::{Notes, arp_defs};
use crate::kit::chain::chain_defs;
use crate::kit::circuit::Ring2;
use crate::kit::clock::Clock;
use crate::kit::env::{self, Env, env_defs};
use crate::kit::lfo::lfo_defs;
use crate::kit::matrix::connections;
use crate::kit::over::MOST;
use crate::kit::synth::{Basics, Layout, Moment, PATTERN, Synth, Time, Voice, show, sources, src};
use crate::kit::{beats, frac, join, rows, start, total};
use sound::{CHIPS, DRUM_RATE, Drums, Hit, Shift, Stairs, WAVE_NAMES, chip, heights, quarter};
use track::{COMMANDS, FIELD, ORDER, PATTERNS, ROWS, TRACKS, command};
use wright_core::face::*;
use wright_core::{Ctx, Def, Event, Shared, Spec, params};
use wright_dsp::{Pole, Rng, corner, db, mix, pan, soft};

const VOICES: usize = 16;
pub const MODES: &[&str] = &["Many voices", "One voice", "One, tied", "Chord in one voice"];
pub const TICKS: &[&str] = &["50 Hz", "60 Hz", "100 Hz", "200 Hz", "25 Hz"];
const TICK_HZ: [f32; 5] = [50.0, 60.0, 100.0, 200.0, 25.0];
pub const BOXES: &[&str] = &["Straight out", "Console", "Pocket machine", "Home computer", "Arcade cabinet", "Old television"];

params! { P {
    "Machine" {
        TICK = Def::pick("tick", "Clock", TICKS, 1),
        KEYS = Def::pick("keys", "Keys play", &["All tracks", "One after the other", "By MIDI channel"], 0),
        STEPPED = Def::switch("stepped", "16 steps of loudness", true),
        BITS = Def::whole("bits", "Bits", 1.0, 16.0, 16.0),
        RATE = Def::hz("rate", "Sample rate", 1000.0, 48_000.0, 48_000.0),
        BOX = Def::pick("box", "Speaker", BOXES, 0),
        SQUASH = Def::pct("squash", "Mixer bends", 0.15)
    }
    "Filter" {
        KIND = Def::pick("kind", "Lets through", &["Low", "Band", "High", "Both"], 0),
        HZ = Def::hz("hz", "Corner", 30.0, 14_000.0, 1800.0),
        RES = Def::pct("res", "Resonance", 0.3),
        BY_ENV = Def::both("by_env", "Envelope", 0.0),
        BY_KEY = Def::pct("by_key", "Key", 0.0),
        PUSH = Def::pct("push", "Drive", 0.2)
    }
    "Voices" {
        MODE = Def::pick("mode", "Playing", MODES, 0),
        COUNT = Def::whole("count", "Voices", 1.0, 16.0, 8.0),
        GLIDE = Def::secs("glide", "Glide", 0.0, 2.0, 0.0),
        GLIDE_ALL = Def::switch("glide_all", "Always glide", true),
        TOUCH = Def::pct("touch", "Touch", 0.4),
        TUNE = Def::semi("tune", "Tune", -24.0, 24.0, 0.0),
        LEVEL = Def::db("level", "Level", -30.0, 24.0, 0.0)
    }
    "Pattern" {
        RUN = Def::pick("run", "Pattern runs", &["Never", "With the song", "While a key is down", "Always"], 0),
        ROW = Def::pick("row", "Row", wright_core::common::SYNC, 10),
        LENGTH = Def::whole("length", "Rows", 1.0, 32.0, 32.0),
        SWING = Def::pct("swing", "Swing", 0.0),
        PARTS = Def::whole("parts", "Patterns in a row", 1.0, 16.0, 1.0)
    }
} }

rows! { $ T track_defs {
    ON = switch("_on", "On", false),
    CHIP = pick("_chip", "Chip", crate::chip::sound::CHIPS, 0),
    LEVEL = pct("_level", "Level", 0.8),
    PAN = both("_pan", "Pan", 0.0),
    OCTAVE = whole("_octave", "Octave", -4.0, 4.0, 0.0),
    SEMI = whole("_semi", "Semi", -12.0, 12.0, 0.0),
    FINE = cents("_fine", "Fine", -100.0, 100.0, 0.0),
    DUTY = pct("_duty", "Width", 0.5),
    WAVE = pick("_wave", "Wave", crate::chip::sound::WAVE_NAMES, 1),
    ATTACK = secs("_attack", "Attack", 0.0, 4.0, 0.0),
    DECAY = secs("_decay", "Decay", 0.0, 8.0, 0.3),
    SUSTAIN = pct("_sustain", "Sustain", 0.7),
    RELEASE = secs("_release", "Release", 0.0, 8.0, 0.05),
    SPEED = whole("_speed", "Ticks", 1.0, 16.0, 1.0),
    VIB = pct("_vib", "Vibrato", 0.0),
    VIB_HZ = hz("_vib_hz", "Its speed", 0.5, 25.0, 6.0),
    VIB_WAIT = secs("_vib_wait", "Its delay", 0.0, 2.0, 0.2),
    SLIDE = both("_slide", "Slide", 0.0),
    RATIO = whole("_ratio", "FM ratio", 0.0, 15.0, 1.0),
    INDEX = pct("_index", "FM depth", 0.4),
    FADE = secs("_fade", "FM fade", 0.01, 8.0, 0.6),
    BACK = pct("_back", "Feedback", 0.0),
    FILTER = switch("_filter", "Filter", false),
    RING = switch("_ring", "Ring", false),
    SYNC = switch("_sync", "Sync", false),
} }
crate::kit::sound::places!(T);

const TRACK_1: [Def; T::N] = {
    let mut d = track_defs!("t1", "Track 1");
    d[T::ON as usize] = Def::switch("t1_on", "On", true).on_page("Track 1");
    d
};

pub const SOURCES: &[&str] = sources!["Envelope 1", "LFO 1", "LFO 2"];
pub const ENV1: usize = src::OWN;
pub const LFO1: usize = src::OWN + 1;
pub const SLOTS: usize = 16;
pub const PLACES: usize = 3;
const LINKS: [[Def; 5]; SLOTS] = connections!(SOURCES; 1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16);

const GROUPS: &[&[Def]] = &[
    DEFS,
    &TRACK_1,
    &track_defs!("t2", "Track 2"),
    &track_defs!("t3", "Track 3"),
    &track_defs!("t4", "Track 4"),
    &env_defs!("e1", "Envelope 1"),
    &lfo_defs!("l1", "Own LFO 1"),
    &lfo_defs!("l2", "Own LFO 2"),
    &arp_defs!("arp", "Arpeggiator"),
    &chain_defs!("c1", "Place 1"),
    &chain_defs!("c2", "Place 2"),
    &chain_defs!("c3", "Place 3"),
    LINKS.as_flattened(),
];
pub const ALL: &[Def] = &join::<{ total(GROUPS) }>(GROUPS);
const TRACK: usize = start(GROUPS, 1);
pub const ENV: usize = start(GROUPS, 5);
pub const LFO: usize = start(GROUPS, 6);
pub const ARP: usize = start(GROUPS, 8);
pub const CHAIN: usize = start(GROUPS, 9);
pub const MATRIX: usize = start(GROUPS, 12);
pub const WAVE_TABLES: [&str; 2] = ["lfo 1", "lfo 2"];

pub const fn track_at(k: usize) -> usize {
    TRACK + k * T::N
}
pub const fn lfo_at(k: usize) -> usize {
    LFO + k * crate::kit::lfo::L::N
}

/// The lists of numbers of a track: loudness, notes, width and bend. In each table first the
/// length, then the step to go back to (or -1), then the numbers.
pub const LISTS: usize = 4;
pub const LONGEST: usize = 32;
pub const LIST_NAMES: [&str; LISTS] = ["Loudness", "Notes", "Width", "Bend"];
pub const LIST_RANGE: [(f32, f32); LISTS] = [(0.0, 15.0), (-24.0, 24.0), (0.0, 8.0), (-100.0, 100.0)];
pub const LIST_TABLES: [[&str; LISTS]; TRACKS] = [
    ["loud 1", "note 1", "width 1", "bend 1"],
    ["loud 2", "note 2", "width 2", "bend 2"],
    ["loud 3", "note 3", "width 3", "bend 3"],
    ["loud 4", "note 4", "width 4", "bend 4"],
];
/// The player's own waves of 32 steps.
pub const OWN: [&str; TRACKS] = ["own 1", "own 2", "own 3", "own 4"];

static LAYOUT: Layout = Layout {
    defs: ALL,
    links: MATRIX,
    slots: SLOTS,
    mode: P::MODE as usize,
    voices: P::COUNT as usize,
    glide: P::GLIDE as usize,
    glide_all: P::GLIDE_ALL as usize,
    touch: P::TOUCH as usize,
    tune: P::TUNE as usize,
    level: P::LEVEL as usize,
    envs: &[ENV],
    env_from: ENV1,
    lfos: &[lfo_at(0), lfo_at(1)],
    lfo_from: LFO1,
    waves: &WAVE_TABLES,
    arp: ARP,
    chain: CHAIN,
    places: PLACES,
    most: VOICES,
    over: |_, rate| if rate < 64_000.0 { 2 } else { 1 },
    order: |_| [0.0; 12],
    gain: 0.24,
};

pub const SPEC: Spec = Spec {
    name: "Chipwright",
    id: "chipwright",
    tagline: "Four tracks of chip sounds with lists of numbers and a pattern to write songs",
    size: (1240.0, 720.0),
    theme: Theme::new(0x1b1b3a, 0x2a2a5a, 0xf4f4e0, 0x58e858)
        .second(0xf83880)
        .glass(0x08081c)
        .dim(0x9c9cd0)
        .line(0x4c4c8c)
        .knob(Knob::Pixel, 0x5c5ca8)
        .surface(Surface::Flat)
        .faces(Face::Pixel, Face::Pixel)
        .round(0.0),
    channels: true,
    defs: ALL,
    presets: sounds::all,
    engine: |rate, _| Box::new(Synth::<One>::new(&LAYOUT, rate)),
    face: face::draw,
    ..Spec::BASE
};

/// A list as it is played.
#[derive(Clone, Copy)]
struct List([f32; LONGEST + 2]);

impl List {
    fn at(&self, step: usize) -> Option<f32> {
        let n = (self.0[0] as usize).min(LONGEST);
        if n == 0 {
            return None;
        }
        let back = self.0[1];
        let i = if step < n {
            step
        } else if back >= 0.0 && (back as usize) < n {
            back as usize + (step - n) % (n - back as usize)
        } else {
            n - 1
        };
        Some(self.0[2 + i])
    }
}

pub struct Data {
    lists: [[List; LISTS]; TRACKS],
    own: [[f32; 32]; TRACKS],
    drums: Drums,
    patterns: Box<[[f32; track::LEN]; PATTERNS]>,
    order: [f32; ORDER],
    clock: Clock,
    /// The note that each track of the pattern plays, 0 for none.
    notes: [u8; TRACKS],
    commands: [(u8, u8); TRACKS],
    /// Row and pattern for the window, and the key that moves everything.
    shown: (i32, i32),
    root: Option<u8>,
    speaker: [[Pole; 4]; 2],
    ring: [Ring2; 2],
    held: [f32; 2],
    at: f32,
}

#[derive(Clone, Copy)]
struct Part {
    osc: Osc,
    stairs: Stairs,
    shift: Shift,
    hit: Hit,
    env: Env,
    fm: [f32; 4],
    back: [f32; 2],
    fade: f32,
    /// The plain turn, for the track behind that is synchronised to this one.
    turn: f32,
    gain: f32,
    slide: f32,
    shake: f32,
}

struct One {
    parts: [Part; TRACKS],
    /// Which tracks this note plays.
    mask: u8,
    ticks: u32,
    to_tick: f32,
    age: f32,
    filter: Ring2,
    chord: f32,
    /// What the command of the pattern has done to the pitch and the loudness.
    moved: f32,
    faded: f32,
    fresh: bool,
}

fn tick_hz(x: &[f32]) -> f32 {
    TICK_HZ[(x[P::TICK as usize] as usize).min(TICK_HZ.len() - 1)]
}

fn is_on(x: &[f32], k: usize) -> bool {
    x[track_at(k) + T::ON as usize] > 0.5
}

impl Voice for One {
    type Data = Data;

    fn data(_: f32) -> Data {
        let mut patterns = Box::new([[0f32; track::LEN]; PATTERNS]);
        let blank = track::empty();
        patterns.iter_mut().for_each(|p| p.copy_from_slice(&blank));
        Data {
            lists: [[List([0.0; LONGEST + 2]); LISTS]; TRACKS],
            own: [heights(0); TRACKS],
            drums: Drums::new(),
            patterns,
            order: std::array::from_fn(|k| (k % PATTERNS) as f32),
            clock: Clock::default(),
            notes: [0; TRACKS],
            commands: [(0, 0); TRACKS],
            shown: (-1, 0),
            root: None,
            speaker: Default::default(),
            ring: Default::default(),
            held: [0.0; 2],
            at: 1.0,
        }
    }

    fn new(_: f32, _: usize) -> Self {
        let part = Part {
            osc: Osc::default(),
            stairs: Stairs::default(),
            shift: Shift::default(),
            hit: Hit::default(),
            env: Env::default(),
            fm: [0.0; 4],
            back: [0.0; 2],
            fade: 0.0,
            turn: 0.0,
            gain: 0.0,
            slide: 0.0,
            shake: 0.0,
        };
        Self {
            parts: [part; TRACKS],
            mask: 0,
            ticks: 0,
            to_tick: 0.0,
            age: 0.0,
            filter: Ring2::default(),
            chord: 0.0,
            moved: 0.0,
            faded: 1.0,
            fresh: true,
        }
    }

    fn read(d: &mut Data, shared: &Shared) -> bool {
        // A table that is gone must not leave its old numbers behind.
        let lists = d.lists.iter_mut().zip(LIST_TABLES).all(|(row, names)| {
            row.iter_mut().zip(names).all(|(l, name)| {
                l.0 = [0.0; LONGEST + 2];
                shared.copy(name, &mut l.0)
            })
        });
        let own = d.own.iter_mut().zip(OWN).all(|(o, name)| {
            *o = heights(0);
            shared.copy(name, o)
        });
        let patterns = d.patterns.iter_mut().zip(track::TABLES).all(|(p, name)| {
            for (i, x) in p.iter_mut().enumerate() {
                *x = if i % FIELD == 1 { -1.0 } else { 0.0 };
            }
            shared.copy(name, p)
        });
        d.order = std::array::from_fn(|k| (k % PATTERNS) as f32);
        lists && own && patterns && shared.copy(track::ORDER_TABLE, &mut d.order)
    }

    fn begin(&mut self, b: &Basics, _: &Data, fresh: bool, _: &mut Rng) {
        let n = b.note;
        let on = (0..TRACKS).filter(|k| is_on(&b.x, *k)).count().max(1);
        self.mask = if n.ch >= PATTERN {
            1 << (n.ch - PATTERN).min(3)
        } else {
            match b.x[P::KEYS as usize] as usize {
                1 => {
                    let which = b.count as usize % on;
                    (0..TRACKS).filter(|k| is_on(&b.x, *k)).nth(which).map_or(1, |k| 1 << k)
                }
                2 => 1 << (n.ch & 3),
                _ => (0..TRACKS).fold(0, |m, k| m | (is_on(&b.x, k) as u8) << k),
            }
        };
        (self.ticks, self.to_tick, self.age, self.moved, self.faded) = (0, 0.0, 0.0, 0.0, 1.0);
        self.chord = n.key as f32;
        self.fresh |= fresh;
        for (k, p) in self.parts.iter_mut().enumerate() {
            if self.mask >> k & 1 == 0 {
                p.env.kill();
                continue;
            }
            p.env.on();
            p.fade = 1.0;
            (p.slide, p.shake) = (0.0, 0.0);
            p.hit.start(n.key as usize % 12);
            if fresh {
                p.osc.start(0.0);
                p.stairs.start(0.0);
                (p.fm, p.back, p.turn, p.gain) = ([0.0; 4], [0.0; 2], 0.0, 0.0);
            }
        }
        if fresh {
            self.filter = Ring2::default();
        }
    }

    fn end(&mut self) {
        self.parts.iter_mut().for_each(|p| p.env.off());
    }

    fn alive(&self) -> Option<bool> {
        Some(self.parts.iter().enumerate().any(|(k, p)| self.mask >> k & 1 == 1 && (p.env.is_on() || p.gain > 1e-4)))
    }

    fn play(&mut self, b: &mut Basics, m: &Moment<Data>, _: &mut Rng, l: &mut [f32], r: &mut [f32]) {
        let x = &b.x;
        let p = |p: P| x[p as usize];
        let (fast, len, d) = (m.fast, m.len, m.data);
        let step = 1.0 / len as f32;
        let note = b.note;
        let from_pattern = note.ch >= PATTERN;
        let (what, value) = if from_pattern { d.commands[(note.ch - PATTERN) as usize & 3] } else { (0, 0) };
        // The clock of the machine: everything but the waves themselves waits for it.
        self.to_tick -= m.dt * tick_hz(x);
        while self.to_tick <= 0.0 {
            self.to_tick += 1.0;
            if self.age > 0.0 {
                self.ticks += 1;
            }
            let v = value as f32;
            match what {
                command::UP => self.moved += v / 16.0,
                command::DOWN => self.moved -= v / 16.0,
                command::FADE => self.faded = (self.faded - v / 256.0).max(0.0),
                command::CUT if self.ticks >= value as u32 => self.faded = 0.0,
                command::REPEAT if value > 0 && self.ticks > 0 && self.ticks.is_multiple_of(value as u32) => {
                    for p in &mut self.parts {
                        p.env.on();
                        p.hit.start(note.key as usize % 12);
                    }
                }
                _ => {}
            }
            self.chord = note.key as f32;
            if p(P::MODE) as usize == 3 && !from_pattern {
                // One voice runs through all keys that are down.
                let keys = || (0..128u8).filter(|k| m.ctx.shared.is_held(*k));
                let n = keys().count();
                if n > 0 {
                    self.chord = keys().nth(self.ticks as usize % n).unwrap_or(note.key) as f32;
                }
            }
        }
        let base = b.pitch - note.key as f32
            + self.chord
            + self.moved
            + match what {
                command::ARP => [0.0, (value >> 4) as f32, (value & 15) as f32][self.ticks as usize % 3],
                command::VIBRATO => (value & 15) as f32 / 16.0 * (std::f32::consts::TAU * self.age * (2.0 + (value >> 4) as f32)).sin(),
                _ => 0.0,
            };
        self.age += m.dt;
        let velocity = mix(1.0, note.vel, p(P::TOUCH));
        let (mut dry, mut wet) = ([[0f32; MOST]; 2], [[0f32; MOST]; 2]);
        let mut last_turn = [f32::NAN; MOST];
        let mut last_half = [1f32; MOST];
        let mut any_wet = false;
        let first = std::mem::take(&mut self.fresh);
        let mask = self.mask;
        for (k, q) in self.parts.iter_mut().enumerate() {
            let t = |t: T| x[track_at(k) + t as usize];
            if mask >> k & 1 == 0 {
                continue;
            }
            let lists = &d.lists[k];
            let at = self.ticks as usize / t(T::SPEED).max(1.0) as usize;
            let set = env::Set::adsr(t(T::ATTACK), t(T::DECAY), t(T::SUSTAIN), t(T::RELEASE));
            let e = q.env.step(&set, m.dt);
            let mut loud = e * velocity * self.faded * lists[0].at(at).map_or(1.0, |v| v / 15.0);
            let kind = t(T::CHIP) as usize;
            // The triangle of the console has no loudness of its own: it is on or off.
            if p(P::STEPPED) > 0.5 {
                loud = if kind == chip::STAIRS { (loud > 0.12) as u8 as f32 } else { (loud * 15.0).round() / 15.0 };
            }
            let goal = loud * t(T::LEVEL).powi(2);
            let was = if first { 0.0 } else { q.gain };
            q.gain = goal;
            q.slide += t(T::SLIDE) * t(T::SLIDE).abs() * 240.0 * m.dt;
            q.shake = frac(q.shake + t(T::VIB_HZ) * m.dt);
            let shake = if self.age > t(T::VIB_WAIT) { t(T::VIB).powi(2) * 2.0 * sine(q.shake) } else { 0.0 };
            let pitch = base
                + 12.0 * t(T::OCTAVE)
                + t(T::SEMI)
                + 0.01 * t(T::FINE)
                + lists[1].at(at).unwrap_or(0.0)
                + 0.01 * lists[3].at(at).unwrap_or(0.0)
                + (q.slide + shake).clamp(-96.0, 96.0);
            let hz = m.ctx.tuning.at(pitch.clamp(-24.0, 150.0));
            let dt = (hz / fast).min(0.45);
            let duty = match (what, lists[2].at(at)) {
                (command::WIDTH, _) => value as f32 / 255.0,
                (_, Some(v)) => v / 8.0,
                _ => t(T::DUTY),
            };
            let sync = t(T::SYNC) > 0.5 && k > 0;
            let ring = t(T::RING) > 0.5 && k > 0;
            // The plain turns, for whoever comes next.
            let (mut turns, mut half) = ([f32::NAN; MOST], [1f32; MOST]);
            let next = (k + 1..TRACKS).find(|k| mask >> k & 1 == 1);
            if next.is_some_and(|k| x[track_at(k) + T::SYNC as usize] > 0.5 || x[track_at(k) + T::RING as usize] > 0.5) {
                for i in 0..len {
                    q.turn += dt;
                    if q.turn >= 1.0 {
                        q.turn -= 1.0;
                        turns[i] = (q.turn / dt).clamp(0.0, 1.0);
                    }
                    half[i] = if q.turn < 0.5 { 1.0 } else { -1.0 };
                }
            } else {
                q.turn = frac(q.turn + dt * len as f32);
            }
            let mut y = [0f32; MOST];
            let hard = |i: usize| (sync && !last_turn[i].is_nan()).then(|| last_turn[i]);
            match kind {
                chip::PULSE | chip::WIDE | chip::ARCADE | chip::SAW | chip::TRIANGLE | chip::MIXED | chip::BIT => {
                    let w = match kind {
                        chip::PULSE => quarter(duty),
                        chip::ARCADE => 0.5,
                        _ => duty.clamp(0.02, 0.98),
                    };
                    let s = shape(match kind {
                        chip::SAW => 2,
                        chip::TRIANGLE | chip::MIXED => 0,
                        _ => 3,
                    });
                    let w1 = if kind == chip::TRIANGLE || kind == chip::MIXED { 0.5 } else { w };
                    let pull = sync.then_some(&last_turn);
                    q.osc.run(&s, |_| dt, |_| w1, pull, &mut y[..len], &mut [0.0; MOST], None);
                    if kind == chip::MIXED {
                        // Two waves at once pull each other down: only the tops are left.
                        for y in &mut y[..len] {
                            *y = 1.4 * ((*y / 1.2 + 1.0 - 1.6 * w).max(0.0) * 1.2).min(1.0) - 0.5;
                        }
                    }
                    if kind == chip::BIT {
                        // Two tones on one wire: a fifth above, taken in turns.
                        let s = shape(3);
                        for y in &mut y[..len] {
                            q.fm[0] = frac(q.fm[0] + dt * 1.4983);
                            *y = 0.7 * (*y + 0.8 * plain(&s, q.fm[0], 0.25, true));
                        }
                    }
                    if kind == chip::ARCADE && duty > 0.55 {
                        // The envelope of the chip runs so fast that it becomes a buzzing saw.
                        for y in &mut y[..len] {
                            q.fm[0] = frac(q.fm[0] + dt * 0.5);
                            *y *= 1.0 - q.fm[0] * (duty - 0.55) * 2.0;
                        }
                    }
                }
                chip::STAIRS => {
                    for (i, y) in y[..len].iter_mut().enumerate() {
                        *y = 1.15
                            * q.stairs.tick(dt, 32, hard(i), |k| if k < 16 { 1.0 - k as f32 / 7.5 } else { (k - 16) as f32 / 7.5 - 1.0 });
                    }
                }
                chip::WAVE => {
                    let wave = if t(T::WAVE) < 0.5 { d.own[k] } else { heights(t(T::WAVE) as usize) };
                    let mean = wave.iter().sum::<f32>() / 32.0;
                    for (i, y) in y[..len].iter_mut().enumerate() {
                        *y = q.stairs.tick(dt, 32, hard(i), |k| (wave[k] - mean) / 7.5);
                    }
                }
                chip::NOISE | chip::HOME_NOISE => {
                    let home = kind == chip::HOME_NOISE;
                    let speed = dt * if home { 16.0 } else { 32.0 };
                    for y in &mut y[..len] {
                        *y = q.shift.tick(speed, duty > 0.55, home) * if home { 1.5 } else { 1.0 };
                    }
                }
                chip::FM2 | chip::FM4 => {
                    let ratio = if t(T::RATIO) < 0.5 { 0.5 } else { t(T::RATIO) };
                    q.fade *= (-m.dt / t(T::FADE).max(0.01)).exp();
                    let deep = t(T::INDEX).powi(2) * 1.6 * (0.12 + 0.88 * q.fade);
                    let fed = t(T::BACK).powi(2) * 0.35;
                    let four = kind == chip::FM4;
                    for (i, y) in y[..len].iter_mut().enumerate() {
                        if hard(i).is_some() {
                            q.fm[0] = 0.0;
                        }
                        let a = sine(q.fm[1] + fed * (q.back[0] + q.back[1]));
                        q.back = [q.back[1], a];
                        let mut push = a * deep;
                        q.fm[1] = frac(q.fm[1] + dt * ratio);
                        if four {
                            // The second pair sits an octave higher and a little beside.
                            let c = sine(q.fm[3]);
                            q.fm[3] = frac(q.fm[3] + dt * ratio * 2.003);
                            push += sine(q.fm[2] + c * deep) * deep * 0.5;
                            q.fm[2] = frac(q.fm[2] + dt * 1.998);
                        }
                        *y = 0.95 * sine(q.fm[0] + push);
                        q.fm[0] = frac(q.fm[0] + dt);
                    }
                }
                _ => {
                    let speed =
                        DRUM_RATE / fast * ((t(T::SEMI) + 0.01 * t(T::FINE) + lists[1].at(at).unwrap_or(0.0)) / 12.0 + t(T::OCTAVE)).exp2();
                    for y in &mut y[..len] {
                        *y = 1.5 * q.hit.tick(speed, &d.drums);
                    }
                    if q.hit.done(&d.drums) {
                        q.env.kill();
                    }
                }
            }
            if ring {
                for (y, h) in y[..len].iter_mut().zip(&last_half) {
                    *y *= h;
                }
            }
            (last_turn, last_half) = (turns, half);
            let (gl, gr) = pan(t(T::PAN));
            let filtered = t(T::FILTER) > 0.5;
            any_wet |= filtered;
            let out = if filtered { &mut wet } else { &mut dry };
            for i in 0..len {
                let g = was + (goal - was) * i as f32 * step;
                out[0][i] += y[i] * g * gl;
                out[1][i] += y[i] * g * gr;
            }
        }
        if any_wet {
            let octaves = p(P::BY_KEY) * (b.pitch - 60.0) / 12.0 + 7.0 * p(P::BY_ENV) * b.from[ENV1];
            let g = (std::f32::consts::PI * (p(P::HZ) * octaves.exp2()).clamp(20.0, fast * 0.4) / fast).tan();
            let k = 1.9 * (1.0 - p(P::RES)) + 0.12;
            let push = db(18.0 * p(P::PUSH));
            let pull = push.powf(0.7);
            let kind = p(P::KIND) as usize;
            for i in 0..len {
                // One filter for both sides, as there was only one on the chip.
                let mid = 0.5 * (wet[0][i] + wet[1][i]);
                let [low, band, high] = self.filter.tick(mid * push, g, k);
                let y = match kind {
                    0 => low,
                    1 => band,
                    2 => high,
                    _ => low + high,
                } * 1.5
                    / pull;
                dry[0][i] += y;
                dry[1][i] += y;
            }
            self.filter.settle();
        }
        for i in 0..len {
            l[i] += dry[0][i];
            r[i] += dry[1][i];
        }
        b.loud = self.parts.iter().map(|p| p.gain).fold(0.0, f32::max);
    }

    fn hears(d: &mut Data, e: Event, x: &[f32]) -> bool {
        if x[P::RUN as usize] as usize != 2 {
            return false;
        }
        match e {
            Event::On { key, .. } => d.root = Some(key),
            Event::Off { key, .. } if d.root == Some(key) => d.root = None,
            _ => {}
        }
        true
    }

    fn steps(d: &mut Data, x: &[f32], ctx: &mut Ctx, t: Time, left: usize, out: &mut Notes) -> usize {
        let run = match x[P::RUN as usize] as usize {
            0 => false,
            1 => ctx.playing,
            2 => d.root.is_some(),
            _ => true,
        };
        if !run {
            if d.clock.runs() {
                d.clock.stop();
                d.shown = (-1, 0);
                for (k, n) in d.notes.iter_mut().enumerate() {
                    if *n > 0 {
                        out.push(Event::Off { key: std::mem::take(n), ch: PATTERN + k as u8, vel: 0.0 });
                    }
                }
            }
            return left;
        }
        let len = beats(x[P::ROW as usize]);
        let len = if len > 0.0 { len } else { 0.25 } as f64;
        let song = (x[P::RUN as usize] as usize == 1).then_some(t.beat);
        let (n, new) = d.clock.next(song, t.per, len, x[P::SWING as usize], left);
        let Some(at) = new else {
            return n;
        };
        let rows = (x[P::LENGTH as usize] as i64).clamp(1, ROWS as i64);
        let parts = (x[P::PARTS as usize] as i64).clamp(1, ORDER as i64);
        let (row, part) = (at.rem_euclid(rows) as usize, at.div_euclid(rows).rem_euclid(parts) as usize);
        let pattern = (d.order[part].max(0.0) as usize).min(PATTERNS - 1);
        d.shown = (row as i32, pattern as i32);
        // The key that is held moves the whole pattern; the middle C leaves it as it is written.
        let up = d.root.filter(|_| x[P::RUN as usize] as usize == 2).map_or(0, |r| r as i32 - 60);
        for k in 0..TRACKS {
            let i = (row * TRACKS + k) * FIELD;
            let [note, loud, what, value] = [0, 1, 2, 3].map(|j| d.patterns[pattern][i + j]);
            d.commands[k] = ((what.max(0.0) as u8).min(COMMANDS.len() as u8 - 1), value.clamp(0.0, 255.0) as u8);
            if note == 0.0 {
                continue;
            }
            let ch = PATTERN + k as u8;
            if d.notes[k] > 0 {
                out.push(Event::Off { key: std::mem::take(&mut d.notes[k]), ch, vel: 0.0 });
            }
            if note > 0.0 {
                let drums = x[track_at(k) + T::CHIP as usize] as usize == chip::DRUMS;
                let key = (note as i32 + if drums { 0 } else { up }).clamp(1, 127) as u8;
                let vel = if loud < 0.0 { 0.8 } else { loud / 15.0 };
                out.push(Event::On { key, ch, vel });
                d.notes[k] = key;
            }
        }
        n
    }

    fn after(d: &mut Data, l: &mut [f32], r: &mut [f32], x: &[f32], ctx: &Ctx) {
        let p = |p: P| x[p as usize];
        let rate = ctx.rate;
        let squash = p(P::SQUASH);
        let bits = p(P::BITS);
        let steps = (bits - 1.0).exp2();
        let slower = (p(P::RATE) / rate).min(1.0);
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            d.at += slower;
            let take = d.at >= 1.0;
            if take {
                d.at -= 1.0;
            }
            for (side, y) in [a, b].into_iter().enumerate() {
                let mut z = *y;
                if squash > 0.0 {
                    // The mixers of the old machines were a few resistors: loud parts push each other down.
                    z = z * (1.0 + 0.25 * squash) / (1.0 + squash * (0.5 * z.abs() + 0.12 * z).max(0.0));
                }
                if take {
                    d.held[side] = if bits < 15.5 { (z * 0.5 * steps).round() / steps * 2.0 } else { z };
                }
                if slower < 1.0 || bits < 15.5 {
                    z = d.held[side];
                }
                *y = z;
            }
        }
        let c = |hz: f32| corner(hz, rate);
        let g = |hz: f32| (std::f32::consts::PI * hz / rate).tan();
        for (side, y) in [l, r].into_iter().enumerate() {
            let [s0, s1, s2, s3] = &mut d.speaker[side];
            let ring = &mut d.ring[side];
            match p(P::BOX) as usize {
                0 => {}
                1 => {
                    s0.highs(y, c(60.0));
                    s1.lows(y, c(13_000.0));
                }
                2 => {
                    s0.highs(y, c(230.0));
                    s1.highs(y, c(150.0));
                    let g = g(3200.0);
                    for y in y {
                        let [low, band, _] = ring.tick(*y * 0.5, g, 0.9);
                        *y = 2.4 * soft(low + 0.55 * band);
                    }
                }
                3 => {
                    s0.highs(y, c(12.0));
                    s1.lows(y, c(9000.0));
                    y.iter_mut().for_each(|y| *y = 1.6 * soft(*y * 0.7));
                }
                4 => {
                    s0.highs(y, c(110.0));
                    let g = g(2100.0);
                    for y in y {
                        let [low, band, _] = ring.tick(*y * 0.7, g, 0.7);
                        *y = 1.7 * soft(0.75 * *y + 0.6 * band + 0.3 * low);
                    }
                }
                _ => {
                    s0.highs(y, c(260.0));
                    s2.highs(y, c(140.0));
                    y.iter_mut().for_each(|y| *y = 1.8 * soft(*y));
                    s1.lows(y, c(4200.0));
                    s3.lows(y, c(5200.0));
                    y.iter_mut().for_each(|y| *y *= 1.3);
                }
            }
        }
        for k in 0..TRACKS {
            ctx.probe(show::OWN + 8 + k, d.notes[k] as f32);
        }
        ctx.probe(show::OWN + 12, d.shown.0 as f32);
        ctx.probe(show::OWN + 13, d.shown.1 as f32);
    }

    fn clear(d: &mut Data) {
        d.clock.stop();
        d.notes = [0; TRACKS];
        d.root = None;
        d.speaker = Default::default();
        d.ring = Default::default();
    }

    fn show(&self, _: &Basics, _: &Data, ctx: &Ctx, any: bool) {
        for (k, p) in self.parts.iter().enumerate() {
            ctx.probe(show::OWN + k, if any && self.mask >> k & 1 == 1 { p.gain } else { 0.0 });
        }
        ctx.probe(show::OWN + 4, if any { self.ticks as f32 } else { -1.0 });
    }
}

const _: () = assert!(CHIPS.len() == 14 && WAVE_NAMES.len() == 16);
