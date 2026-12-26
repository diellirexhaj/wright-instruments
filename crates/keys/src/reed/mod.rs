//! Squeezewright: instruments with free reeds. Steel tongues in several ranks, a bellows that
//! runs out and turns round, a left hand that knows its chords, and a mouth that bends the notes.

mod face;
pub mod hands;
pub mod reeds;
pub mod sounds;
#[cfg(test)]
mod tests;
mod trims;

use crate::parts::Thumps;
use crate::parts::amp::{self, Amp, CABINETS};
use hands::{BUTTONS, Harmony, Hit, RHYTHM_NAMES, RHYTHMS};
use reeds::{BUILDS, LOWEST, NOTHING, REGIONS, SIZE, STEELS, STRENGTHS, Shape, Waves, waves};
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::osc::sine;
use wright_dsp::shelf::Shelf;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, mix, span};

pub const MODELS: [&str; BUILDS.len()] = {
    let mut names = [""; BUILDS.len()];
    let mut k = 0;
    while k < names.len() {
        names[k] = BUILDS[k].name;
        k += 1;
    }
    names
};

/// Ranks of tongues: 16 foot, three of 8 foot, 4 foot.
pub const RANKS: usize = 5;
const OCTAVES: [f32; RANKS] = [-12.0, 0.0, 0.0, 0.0, 12.0];
pub const REGISTERS: &[&str] = &[
    "By hand",
    "Bassoon",
    "Clarinet",
    "Piccolo",
    "Bandoneon",
    "Organ",
    "Oboe",
    "Celeste",
    "Musette",
    "Accordion",
    "Harmonium",
    "High musette",
    "Master",
];
/// The ranks of each register, one bit for each from the lowest on.
pub const DRAWN: [u8; 13] = [0, 0b00001, 0b00010, 0b10000, 0b00011, 0b10001, 0b10010, 0b00110, 0b01110, 0b00111, 0b10011, 0b10110, 0b11111];
pub const SOURCES: &[&str] = &["Touch", "Foot pedal", "Aftertouch", "Breath", "By itself"];
pub const SHAKES: &[&str] = &["Off", "Two", "Three", "Four", "Five", "Two and rest"];
/// How strong each stroke of a bellows shake is.
pub const STROKES: [&[f32]; 6] =
    [&[1.0], &[1.0, 0.72], &[1.0, 0.62, 0.78], &[1.0, 0.60, 0.80, 0.66], &[1.0, 0.60, 0.74, 0.82, 0.66], &[1.0, 0.8, 0.0]];
pub const STEPS: &[&str] = &["1/8", "1/8T", "1/16", "1/16T", "1/32"];
const PER_BEAT: [f64; 5] = [2.0, 3.0, 4.0, 6.0, 8.0];
pub const LEFTS: &[&str] = &["Off", "Free bass", "Buttons", "Finds chords"];
pub const BASSES: &[&str] = &["Soft", "Tenor", "Alto", "Full", "Master"];
/// Ranks of the bass side, from the contrabass upwards.
const BASS_DRAWN: [u8; 5] = [0b00011, 0b00110, 0b01100, 0b01011, 0b11111];
pub const DRONES: &[&str] = &["None", "Root", "Root + fifth", "Root + octave", "All three"];

params! { P {
    "Instrument" {
        MODEL = Def::pick("model", "Instrument", &MODELS, 0),
        REGISTER = Def::pick("register", "Register", REGISTERS, 9),
        R1 = Def::switch("r1", "Reeds 16'", true),
        R2 = Def::switch("r2", "Reeds 8'", true),
        R3 = Def::switch("r3", "Reeds 8' sharp", false),
        R4 = Def::switch("r4", "Reeds 8' flat", false),
        R5 = Def::switch("r5", "Reeds 4'", false),
        V1 = Def::db("v1", "16'", -24.0, 6.0, 0.0),
        V2 = Def::db("v2", "8'", -24.0, 6.0, 0.0),
        V3 = Def::db("v3", "8' sharp", -24.0, 6.0, 0.0),
        V4 = Def::db("v4", "8' flat", -24.0, 6.0, 0.0),
        V5 = Def::db("v5", "4'", -24.0, 6.0, 0.0),
        MUSETTE = Def::cents("musette", "Tremolo", 0.0, 40.0, 12.0),
        EVEN = Def::pct("even", "Same beat", 0.5),
        OCTAVE = Def::cents("octave_off", "Octaves off", -10.0, 10.0, 1.5),
        AGE = Def::pct("age", "Age", 0.2)
    }
    "Reeds" {
        SPEAK = Def::num("speak", "Speech", 0.3, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        EDGE = Def::both("edge", "Edge", 0.0),
        DROP = Def::num("drop", "Goes flat", 0.0, 4.0, 1.0, Unit::Percent),
        SCOOP = Def::cents("scoop", "Scoop", 0.0, 300.0, 0.0),
        SCOOP_TIME = Def::secs("scoop_time", "Scoop time", 0.02, 0.6, 0.12),
        LEGATO = Def::switch("legato", "One note at a time", false),
        BESIDE = Def::pct("beside", "Hole beside", 0.0)
    }
    "Bellows" {
        SOURCE = Def::pick("source", "Moved by", SOURCES, 0),
        PRESS = Def::pct("press", "Pressure", 0.75),
        TOUCH = Def::pct("touch", "By touch", 0.6),
        PHRASE = Def::both("phrase", "Swells", 0.15),
        PHRASE_TIME = Def::secs("phrase_time", "Swell time", 0.1, 6.0, 1.2),
        LENGTH = Def::secs("length", "Length", 1.0, 20.0, 6.0),
        TURN = Def::pct("turn", "Turning heard", 0.4),
        SHAKE = Def::pick("shake", "Shake", SHAKES, 0),
        SHAKE_STEP = Def::pick("shake_step", "Strokes", STEPS, 2),
        SHAKE_DEEP = Def::pct("shake_deep", "Shake depth", 0.8),
        VIB_DEEP = Def::pct("vib_deep", "Vibrato", 0.0),
        VIB_SPEED = Def::hz("vib_speed", "Vibrato speed", 2.0, 10.0, 5.4),
        VIB_WAIT = Def::secs("vib_wait", "Vibrato waits", 0.0, 2.0, 0.35)
    }
    "Left hand" {
        LEFT = Def::pick("left", "Left hand", LEFTS, 0),
        SPLIT = Def::whole("split", "Left below", 24.0, 84.0, 55.0),
        L_REG = Def::pick("l_reg", "Bass register", BASSES, 3),
        RHYTHM = Def::pick("rhythm", "Rhythm", &RHYTHM_NAMES, 0),
        SWING = Def::pct("swing", "Swing", 0.0),
        L_LEVEL = Def::db("l_level", "Bass", -24.0, 6.0, 0.0),
        C_LEVEL = Def::db("c_level", "Chords", -24.0, 6.0, -3.0),
        DRONE = Def::pick("drone", "Drones", DRONES, 0),
        DRONE_KEY = Def::whole("drone_key", "Drone key", 24.0, 72.0, 48.0),
        D_LEVEL = Def::db("d_level", "Drones", -24.0, 6.0, -6.0)
    }
    "Body" {
        BODY = Def::num("body", "Body", 0.0, 1.5, 1.0, Unit::Percent),
        CHAMBER = Def::pct("chamber", "Chamber", 0.2),
        GRILLE = Def::pct("grille", "Lid", 0.0),
        HANDS = Def::pct("hands", "Hands closed", 0.0),
        FLUTTER = Def::pct("flutter", "Hands move", 0.0),
        FLUTTER_SPEED = Def::hz("flutter_speed", "Hand speed", 0.2, 10.0, 4.5),
        WIDTH = Def::pct("spread", "Width", 0.6),
        AIR = Def::pct("air", "Air", 0.25),
        CLACK = Def::pct("clack", "Keys", 0.25),
        CREAK = Def::pct("creak", "Bellows noise", 0.2)
    }
    "Microphone" {
        AMP = Def::pct("amp", "Amp share", 0.0),
        DRIVE = Def::pct("drive_in", "Drive", 0.4),
        CABINET = Def::pick("cabinet", "Amp", CABINETS, 3),
        BASS = Def::db("bass", "Bass", -12.0, 12.0, 0.0),
        TREBLE = Def::db("treble", "Treble", -12.0, 12.0, 0.0),
        LEVEL = Def::db("level", "Level", -24.0, 24.0, 0.0)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Squeezewright",
    id: "squeezewright",
    tagline: "Accordions, bandoneon, concertinas, mouth organs and harmoniums with steel tongues and real wind",
    size: (1200.0, 700.0),
    theme: Theme::new(0x3a0a12, 0x54121c, 0xfff1dc, 0xf2c14e)
        .second(0x49b6a6)
        .glass(0x1a0509)
        .knob(Knob::Cream, 0xf6ead0)
        .surface(Surface::Marble)
        .faces(Face::Round, Face::Poster)
        .round(9.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Squeeze::new(rate, shared)),
    face: face::draw,
    swell: false,
    ..Spec::BASE
};

/// Probes: place of the bellows from 0 to 1, its direction, the pressure, the chord that was
/// found (root + 12 x kind, -1 for none), how closed the hands are, and from [`SOUNDING`] on how
/// strongly each key sounds.
pub const PLACE: usize = 0;
pub const WAY: usize = 1;
pub const WIND: usize = 2;
pub const FOUND: usize = 3;
pub const CLOSED: usize = 4;
pub const SOUNDING: usize = 16;
/// The wind of the last seconds, going round, and where it was written last.
pub const PAST: usize = 160;
pub const LONG: usize = 120;
pub const PAST_AT: usize = 5;

const MOST: usize = 360;
const RIGHT: u8 = 0;
const LOW: u8 = 1;
const CHORD: u8 = 2;
const DRONE_SIDE: u8 = 3;

#[derive(Clone, Copy, Default)]
struct Tongue {
    off: bool,
    side: u8,
    key: u8,
    ch: u8,
    rank: u8,
    steel: u8,
    region: u8,
    chamber: bool,
    /// A whole turn is the whole range of the number, so that it wraps by itself.
    phase: u32,
    note: f32,
    /// What its maker and the years have done to its pitch.
    cents: f32,
    scoop: f32,
    amp: f32,
    level: f32,
    left: f32,
    right: f32,
    /// Seconds since it was opened, and when it closes by itself.
    age: f32,
    life: f32,
    /// How quickly this one starts against the others.
    ease: f32,
    drift: f32,
}

#[derive(Clone, Copy, Default)]
struct Held {
    key: u8,
    ch: u8,
    vel: f32,
    side: u8,
}

struct Squeeze {
    rate: f32,
    tongues: Vec<Tongue>,
    held: Vec<Held>,
    kept: Vec<(u8, u8)>,
    pedal: bool,
    /// Keys of the left hand.
    left: u128,
    left_vel: f32,
    harmony: Option<Harmony>,
    /// Where the accompaniment is in its pattern, in quarters.
    at: f64,
    /// Notes of the accompaniment with the seconds they still last.
    playing: Vec<(u8, u8, f32)>,
    droning: usize,
    drone_key: i32,
    mask: u8,
    low_mask: u8,
    // The bellows.
    touch: f32,
    touched: f32,
    foot: f32,
    breath: f32,
    press: [f32; 16],
    bend: [f32; 16],
    wind: f32,
    place: f32,
    way: f32,
    dip: f32,
    phrase: f32,
    stroke: f64,
    last_stroke: i64,
    accent: f32,
    vib: f32,
    flutter: f32,
    closed: f32,
    flow: f32,
    // The body.
    body: [[[Svf; 3]; 2]; 3],
    floor: [[Pole; 2]; 2],
    top: [[Pole; 2]; 2],
    lid: [Pole; 2],
    cup: [Svf; 2],
    air: [Svf; 2],
    thumps: Thumps,
    rng: Rng,
    amp: Amp,
    drive: f32,
    past: usize,
    past_wait: f32,
    tables: Shelf<Waves>,
    /// The steels of the tongues that sounded in the last slice.
    heard: u64,
}

impl Squeeze {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        Self {
            rate,
            tongues: Vec::with_capacity(MOST),
            held: Vec::with_capacity(256),
            kept: Vec::with_capacity(256),
            pedal: false,
            left: 0,
            left_vel: 0.8,
            harmony: None,
            at: 0.0,
            playing: Vec::with_capacity(32),
            droning: 0,
            drone_key: 0,
            mask: 0,
            low_mask: 0,
            touch: 0.8,
            touched: 0.8,
            foot: 1.0,
            breath: 0.0,
            press: [0.0; 16],
            bend: [0.0; 16],
            wind: 0.0,
            place: 0.3,
            way: 1.0,
            dip: 0.0,
            phrase: 0.0,
            stroke: 0.0,
            last_stroke: 0,
            accent: 1.0,
            vib: 0.0,
            flutter: 0.0,
            closed: 0.0,
            flow: 0.0,
            body: Default::default(),
            floor: Default::default(),
            top: Default::default(),
            lid: Default::default(),
            cup: Default::default(),
            air: Default::default(),
            thumps: Thumps::new(rate),
            rng: Rng::new(303),
            amp: Amp::new(rate),
            drive: 0.0,
            past: 0,
            past_wait: 0.0,
            tables: Shelf::new(STEELS.len(), waves),
            heard: 0,
        }
    }

    /// Asks for the waves of the instrument that is chosen and of the tongues that sound.
    fn fetch(&mut self, v: &Values) -> bool {
        let build = &BUILDS[v.pick(P::MODEL).min(BUILDS.len() - 1)];
        self.tables.need(self.heard | 1 << build.steel | 1 << build.low_steel)
    }

    fn drawn(v: &Values) -> u8 {
        match v.pick(P::REGISTER) {
            0 => (0..RANKS).fold(0, |m, k| m | ((v.nth(P::R1, k) > 0.5) as u8) << k),
            r => DRAWN[r.min(12)],
        }
    }

    /// Opens the tongues of one note. `side` says which part of the instrument it belongs to.
    fn open(&mut self, side: u8, key: u8, ch: u8, vel: f32, ranks: u8, v: &Values) {
        let build = &BUILDS[v.pick(P::MODEL).min(BUILDS.len() - 1)];
        let deep = side != RIGHT;
        let steel = if deep { build.low_steel } else { build.steel };
        for rank in (0..RANKS).filter(|r| ranks >> r & 1 == 1) {
            if self.tongues.len() >= MOST {
                return;
            }
            let note = key as f32
                + if side == LOW && v.pick(P::LEFT) != 1 {
                    [0.0, 12.0, 12.0, 24.0, 36.0][rank]
                } else if side == RIGHT {
                    OCTAVES[rank]
                } else {
                    [0.0, 12.0, 0.0, 12.0, 24.0][rank]
                };
            if !(8.0..=124.0).contains(&note) {
                continue;
            }
            // Every tongue has its own small faults, always the same ones.
            let mut own = Rng::new((side as u32 * 7919 + rank as u32 * 104_729 + key as u32 * 31 + v.pick(P::MODEL) as u32 * 977) | 1);
            let age = v[P::AGE];
            let mut cents = own.bell() * (0.8 + 9.0 * age * age);
            if side == RIGHT {
                // The beating is either even in cents or even in time.
                let even = mix(1.0, 2f32.powf((72.0 - key as f32) / 12.0).clamp(0.3, 4.0), v[P::EVEN]);
                cents += match rank {
                    2 => v[P::MUSETTE] * even,
                    3 => -0.9 * v[P::MUSETTE] * even,
                    0 => -v[P::OCTAVE],
                    4 => v[P::OCTAVE],
                    _ => 0.0,
                };
            }
            let level = match side {
                RIGHT => db(v.nth(P::V1, rank)),
                LOW => db(v[P::L_LEVEL] + [0.0, -1.0, -3.0, -4.0, -7.0][rank]) * 0.9,
                CHORD => db(v[P::C_LEVEL]) * 0.42,
                _ => db(v[P::D_LEVEL]) * 0.7,
            } * db(own.bell() * 2.5 * age + span(note, 36.0, 100.0, 1.5, -3.5));
            let width = v[P::WIDTH] * if build.shape == Shape::Mouth { 0.45 } else { 1.0 };
            let place = width
                * match side {
                    RIGHT => {
                        0.15 + 0.55 * span(key as f32, 48.0, 96.0, -0.4, 1.0) * if build.shape == Shape::Box { 1.0 } else { 1.4 }
                            - if build.shape == Shape::Box { 0.0 } else { 0.35 }
                    }
                    LOW => -0.55,
                    CHORD => -0.65 + 0.03 * (key % 12) as f32,
                    _ => 0.0,
                };
            let (left, right) = wright_dsp::pan(place.clamp(-1.0, 1.0));
            let region = ((note - LOWEST) / 6.0).clamp(0.0, (REGIONS - 1) as f32) as u8;
            let scoop = if side == RIGHT { v[P::SCOOP] * (0.4 + 0.6 * vel) } else { 0.0 };
            self.tongues.push(Tongue {
                off: false,
                side,
                key,
                ch,
                rank: rank as u8,
                steel: steel as u8,
                region,
                chamber: rank < 2 && !deep,
                phase: (self.rng.unit() * TURN) as u32,
                note,
                cents,
                scoop,
                amp: 0.03,
                level,
                left,
                right,
                age: 0.0,
                life: f32::MAX,
                ease: (1.0 + 0.5 * age * own.bell()).clamp(0.4, 2.0),
                drift: 0.0,
            });
        }
    }

    fn close(&mut self, side: u8, key: u8, ch: u8) {
        for t in &mut self.tongues {
            if t.side == side && t.key == key && t.ch == ch {
                t.off = true;
            }
        }
    }

    /// A key of the right hand goes down.
    fn press(&mut self, key: u8, ch: u8, vel: f32, v: &Values) {
        if v.on(P::LEGATO) {
            for t in self.tongues.iter_mut().filter(|t| t.side == RIGHT) {
                t.off = true;
            }
        } else {
            self.close(RIGHT, key, ch);
        }
        if self.held.is_empty() {
            self.phrase = 0.0;
        }
        self.touch = vel;
        if self.held.len() < 250 {
            self.held.push(Held { key, ch, vel, side: RIGHT });
        }
        self.open(RIGHT, key, ch, vel, self.mask, v);
        let beside = v[P::BESIDE];
        if beside > 0.0 && key < 120 {
            // The lips slide over the hole beside for a moment.
            let from = self.tongues.len();
            self.open(RIGHT, key + if matches!(key % 12, 0 | 5 | 7) { 4 } else { 3 }, ch, vel, self.mask, v);
            let life = 0.03 + 0.09 * self.rng.unit() * beside;
            for t in &mut self.tongues[from..] {
                t.life = life;
                t.level *= 0.55 * beside;
            }
        }
    }

    fn lift(&mut self, key: u8, ch: u8, v: &Values) {
        self.held.retain(|h| !(h.key == key && h.ch == ch));
        self.close(RIGHT, key, ch);
        if v.on(P::LEGATO) {
            // Back to the note that is still held.
            if let Some(h) = self.held.last().copied()
                && !self.tongues.iter().any(|t| t.side == RIGHT && !t.off)
            {
                self.open(RIGHT, h.key, h.ch, h.vel, self.mask, v);
            }
        }
    }

    fn is_left(key: u8, v: &Values) -> bool {
        v.pick(P::LEFT) > 0 && (key as f32) < v[P::SPLIT]
    }

    /// Lowest tongue of a bass note: all of them lie within one octave, from E on.
    fn bass_key(class: u8) -> u8 {
        28 + (class + 12 - 4) % 12
    }

    /// Notes of a chord lie within one octave too, from G on.
    fn chord_key(class: u8) -> u8 {
        55 + (class + 12 - 7) % 12
    }

    fn sound(&mut self, what: Hit, h: Harmony, vel: f32, seconds: f32, v: &Values) {
        let low = BASS_DRAWN[v.pick(P::L_REG).min(4)];
        let third = CHORD_THIRD[h.kind as usize];
        let bass = |c: u8| Self::bass_key((h.root + c) % 12);
        let place = -0.6;
        self.thumps.add(v[P::CLACK] * 0.012, 700.0, 0.014, place);
        match what {
            Hit::Chord => {
                for n in BUTTONS[h.kind as usize] {
                    let key = Self::chord_key((h.root + n) % 12);
                    self.close(CHORD, key, 0);
                    self.open(CHORD, key, 0, vel, if v.pick(P::L_REG) >= 3 { 0b11 } else { 0b01 }, v);
                    self.last(CHORD, key, seconds);
                }
            }
            _ => {
                let key = bass(match what {
                    Hit::Root => 0,
                    Hit::Third => third,
                    _ => {
                        if h.kind == 5 {
                            6
                        } else {
                            7
                        }
                    }
                });
                self.close(LOW, key, 0);
                self.open(LOW, key, 0, vel, low, v);
                self.last(LOW, key, seconds);
            }
        }
    }

    fn last(&mut self, side: u8, key: u8, seconds: f32) {
        self.playing.retain(|p| !(p.0 == side && p.1 == key));
        if self.playing.len() < 32 {
            self.playing.push((side, key, seconds));
        }
    }

    fn hush(&mut self) {
        self.playing.clear();
        for t in &mut self.tongues {
            if t.side == LOW || t.side == CHORD {
                t.off = true;
            }
        }
    }

    /// The left hand has changed what it holds.
    fn left_moved(&mut self, v: &Values) {
        let mode = v.pick(P::LEFT);
        if mode < 2 {
            return;
        }
        let rhythm = v.pick(P::RHYTHM);
        // With buttons the octave from C3 on has the chords and everything below it single notes.
        let chords = self.left >> 48 << 48;
        let new = if mode == 3 { hands::find(self.left) } else { hands::buttons(chords) };
        if new == self.harmony {
            return;
        }
        if self.harmony.is_none() {
            self.at = 0.0;
        }
        self.harmony = new;
        if rhythm == 0 {
            for t in &mut self.tongues {
                if t.side == CHORD || mode == 3 && t.side == LOW {
                    t.off = true;
                }
            }
            if let Some(h) = new {
                self.sound(Hit::Chord, h, self.left_vel, f32::MAX, v);
                if mode == 3 {
                    self.sound(Hit::Root, h, self.left_vel, f32::MAX, v);
                }
            }
        } else if new.is_none() {
            self.hush();
        }
    }

    /// Plays the pattern from one moment to the next.
    fn accompany(&mut self, n: usize, v: &Values, ctx: &Ctx) {
        let dt = n as f32 / self.rate;
        let mut k = 0;
        while k < self.playing.len() {
            self.playing[k].2 -= dt;
            if self.playing[k].2 <= 0.0 {
                let (side, key, _) = self.playing.swap_remove(k);
                self.close(side, key, 0);
            } else {
                k += 1;
            }
        }
        let rhythm = &RHYTHMS[v.pick(P::RHYTHM).min(RHYTHMS.len() - 1)];
        let (Some(h), false) = (self.harmony, rhythm.hits.is_empty()) else {
            return;
        };
        let long = rhythm.beats as f64;
        let step = n as f64 * ctx.beats_per_sample();
        if ctx.playing {
            self.at = ctx.beat.rem_euclid(long);
        }
        let (from, to) = (self.at, self.at + step);
        let quarter = 60.0 / ctx.tempo.max(20.0) as f32;
        for (when, what, length, vel) in rhythm.hits {
            // Swing moves everything that falls between the beats.
            let part = when.fract();
            let late = if (part - 0.5).abs() < 0.01 { v[P::SWING] / 6.0 } else { 0.0 };
            let when = (when + late) as f64;
            if (from..to).contains(&when) || (from..to).contains(&(when + long)) {
                self.sound(*what, h, vel * (0.4 + 0.6 * self.left_vel), length * quarter, v);
                self.accent = 0.85 + 0.25 * vel;
            }
        }
        self.at = to.rem_euclid(long);
    }

    /// Another register was chosen while keys are down.
    fn registers(&mut self, v: &Values) {
        let (new, low) = (Self::drawn(v), BASS_DRAWN[v.pick(P::L_REG).min(4)]);
        if low != self.low_mask {
            self.low_mask = low;
        }
        if new == self.mask {
            return;
        }
        if self.mask != 0 {
            self.thumps.add(v[P::CLACK] * 0.05, 1500.0, 0.02, 0.4);
            self.thumps.add(v[P::CLACK] * 0.05, 500.0, 0.03, 0.4);
        }
        let more = new & !self.mask;
        for t in &mut self.tongues {
            if t.side == RIGHT && new >> t.rank & 1 == 0 {
                t.off = true;
            }
        }
        self.mask = new;
        let from = if v.on(P::LEGATO) { self.held.len().saturating_sub(1) } else { 0 };
        for k in from..self.held.len() {
            let h = self.held[k];
            if h.side == RIGHT {
                self.open(RIGHT, h.key, h.ch, h.vel, more, v);
            }
        }
    }

    fn drones(&mut self, v: &Values) {
        let any = !self.held.is_empty() || self.left != 0;
        let (want, key) = if any { (v.pick(P::DRONE), v[P::DRONE_KEY] as i32) } else { (0, self.drone_key) };
        if want == self.droning && key == self.drone_key {
            return;
        }
        for t in &mut self.tongues {
            if t.side == DRONE_SIDE {
                t.off = true;
            }
        }
        (self.droning, self.drone_key) = (want, key);
        let notes: &[i32] = [&[][..], &[0], &[0, 7], &[0, 12], &[0, 7, 12]][want.min(4)];
        for n in notes {
            self.open(DRONE_SIDE, (key + n).clamp(0, 127) as u8, 0, 0.7, 0b1, v);
        }
    }

    /// Wind of this moment, before each channel adds its own.
    fn squeeze(&mut self, n: usize, v: &Values, ctx: &mut Ctx) -> f32 {
        let dt = n as f32 / self.rate;
        let ease = |t: f32| 1.0 - (-dt / t).exp();
        self.touched += (self.touch - self.touched) * ease(0.03);
        self.phrase += dt;
        let amount = match v.pick(P::SOURCE) {
            0 => mix(1.0, 0.25 + 1.0 * self.touched, v[P::TOUCH]),
            1 => self.foot,
            2 => 0.35 + 0.8 * self.press[0],
            3 => self.breath,
            // Nobody at the bellows: long breaths that come and go.
            _ => 0.82 + 0.18 * sine(self.phrase / (1.7 * v[P::LENGTH]) + 0.05) + 0.05 * sine(self.phrase * 0.71),
        };
        // Each phrase opens, or falls away when the knob is turned to the left.
        let swell = v[P::PHRASE];
        let t = (self.phrase / v[P::PHRASE_TIME]).min(1.0);
        let t = t * t * (3.0 - 2.0 * t);
        let swell = if swell >= 0.0 { mix(1.0, 0.45 + 0.7 * t, swell) } else { mix(1.0, 1.1 - 0.75 * t, -swell) };
        let mut want = v[P::PRESS] * amount * swell * self.accent;
        self.accent += (1.0 - self.accent) * ease(0.12);

        // It opens and closes, and it is not endless.
        self.place += self.way * (0.25 + self.wind) * self.flow.min(1.5) * dt / v[P::LENGTH];
        let mut turned = false;
        if !(0.0..=1.0).contains(&self.place) {
            self.place = self.place.clamp(0.0, 1.0);
            turned = true;
        }
        let shake = v.pick(P::SHAKE).min(5);
        if shake > 0 && !self.tongues.is_empty() {
            let per = PER_BEAT[v.pick(P::SHAKE_STEP).min(4)];
            let step = if ctx.playing { ctx.beat * per } else { self.stroke + n as f64 * ctx.beats_per_sample() * per };
            self.stroke = step;
            let k = step.floor() as i64;
            if k != self.last_stroke {
                self.last_stroke = k;
                turned = true;
            }
            let strokes = STROKES[shake];
            let strong = strokes[k.rem_euclid(strokes.len() as i64) as usize];
            let part = (step - step.floor()) as f32;
            // Between two strokes the air stands still for a moment.
            let arch = (part * 9.0).min((1.0 - part) * 6.0).clamp(0.0, 1.0);
            want *= mix(1.0, strong * arch, v[P::SHAKE_DEEP]);
        } else {
            self.stroke = 0.0;
            self.last_stroke = 0;
        }
        if turned {
            self.way = -self.way;
            if shake == 0 {
                self.dip = 1.0;
                self.thumps.add(v[P::CREAK] * 0.030, 260.0, 0.05, -0.1);
            }
            self.thumps.add(v[P::CREAK] * 0.010, 1300.0, 0.02, -0.1);
        }
        self.dip *= (-dt / 0.045).exp();
        want *= 1.0 - v[P::TURN] * self.dip;
        // Shaking arms are quicker than playing ones.
        self.wind += (want - self.wind) * ease(if shake > 0 { 0.005 } else { 0.012 });
        self.wind.clamp(0.0, 1.4)
    }
}

const TURN: f32 = 4_294_967_296.0;

/// The third of each kind of chord.
const CHORD_THIRD: [u8; 10] = [4, 3, 4, 3, 4, 3, 4, 3, 5, 4];

impl Engine for Squeeze {
    fn ready(&mut self, e: &Event, v: &Values, _: &Ctx) -> bool {
        !matches!(e, Event::On { .. }) || self.fetch(v)
    }

    fn event(&mut self, e: Event, v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::On { key, ch, vel } => {
                let key = key & 127;
                self.mask = if self.mask == 0 { Self::drawn(v) } else { self.mask };
                self.kept.retain(|k| k.0 != key);
                if Self::is_left(key, v) {
                    self.left |= 1 << key;
                    self.left_vel = vel;
                    if self.held.is_empty() {
                        self.touch = vel;
                    }
                    self.thumps.add(v[P::CLACK] * 0.016, 600.0, 0.016, -0.6);
                    match v.pick(P::LEFT) {
                        1 => {
                            self.close(LOW, key, ch);
                            self.open(LOW, key, ch, vel, [0b01, 0b10, 0b1000, 0b11, 0b11011][v.pick(P::L_REG).min(4)], v);
                        }
                        2 if key < 48 => {
                            // The row above the basses has their thirds.
                            let class = if key < 36 { (key + 4) % 12 } else { key % 12 };
                            self.close(LOW, key, ch);
                            let low = Self::bass_key(class);
                            let from = self.tongues.len();
                            self.open(LOW, low, ch, vel, BASS_DRAWN[v.pick(P::L_REG).min(4)], v);
                            for t in &mut self.tongues[from..] {
                                t.key = key;
                            }
                        }
                        _ => self.left_moved(v),
                    }
                } else {
                    self.thumps.add(v[P::CLACK] * (0.4 + 0.6 * vel) * 0.022, 900.0, 0.012, 0.35);
                    self.press(key, ch & 15, vel, v);
                }
            }
            Event::Off { key, ch, .. } => {
                let key = key & 127;
                if self.pedal {
                    if self.kept.len() < 250 {
                        self.kept.push((key, ch));
                    }
                    return;
                }
                self.thumps.add(v[P::CLACK] * 0.014, 500.0, 0.018, 0.35);
                self.let_go(key, ch, v);
            }
            Event::Cc { cc: 64, value, .. } => {
                self.pedal = value > 0.5;
                if !self.pedal {
                    while let Some((key, ch)) = self.kept.pop() {
                        self.let_go(key, ch, v);
                    }
                }
            }
            Event::Cc { cc: 11, value, .. } => self.foot = value,
            Event::Cc { cc: 2, value, .. } => self.breath = value,
            Event::Bend { ch, semis } => self.bend[ch as usize & 15] = semis,
            Event::Pressure { ch, value } => self.press[ch as usize & 15] = value,
            Event::Panic => {
                self.tongues.clear();
                self.held.clear();
                self.kept.clear();
                self.playing.clear();
                self.left = 0;
                self.harmony = None;
                self.pedal = false;
                self.droning = 0;
                self.press = [0.0; 16];
                self.thumps.clear();
                self.amp.clear();
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let nf = n as f32;
        let rate = self.rate;
        let dt = nf / rate;
        self.registers(v);
        self.accompany(n, v, ctx);
        self.drones(v);
        let wind = self.squeeze(n, v, ctx);
        let build = &BUILDS[v.pick(P::MODEL).min(BUILDS.len() - 1)];
        self.fetch(v);
        self.heard = 0;

        self.vib += v[P::VIB_SPEED] * dt;
        self.vib -= self.vib.floor();
        let vib = sine(self.vib);
        let vib_deep = v[P::VIB_DEEP];
        let wait = v[P::VIB_WAIT];
        let scoop = (-dt / v[P::SCOOP_TIME]).exp();
        let mut bus = [[[0f32; SLICE]; 2]; 3];
        let mut flow = 0.0;
        let mut loud = [0f32; 128];
        let mut k = 0;
        while k < self.tongues.len() {
            let t = &mut self.tongues[k];
            t.age += dt;
            if t.age > t.life {
                t.off = true;
            }
            let s = &STEELS[t.steel as usize];
            let shaking = vib_deep * span(t.age, wait, wait + 0.4, 0.0, 1.0);
            let p = (wind
                + if v.pick(P::SOURCE) == 2 {
                    0.8 * (self.press[t.ch as usize & 15] - self.press[0])
                } else {
                    0.35 * self.press[t.ch as usize & 15]
                })
                * (1.0 + 0.30 * shaking * vib);
            // Below a certain wind a tongue does not move at all.
            let to = if t.off { 0.0 } else { ((p - 0.04) / 0.96).max(0.0).powf(0.75).min(1.25) };
            t.drift += (self.rng.both() - t.drift) * 0.02;
            let cents =
                t.cents - t.scoop - s.drop * v[P::DROP] * t.amp * span(t.note, 30.0, 90.0, 1.6, 0.6) + 28.0 * shaking * vib + 1.5 * t.drift;
            t.scoop *= scoop;
            let hz = ctx.tuning.at(t.note) * (cents / 1200.0 + self.bend[t.ch as usize & 15] / 12.0).exp2();
            let step = (hz / rate).min(0.45);
            // A tongue needs its time to start, but without wind it chops no air and is silent at once.
            let speed = if t.off {
                1.0 / (0.010 + 4.0 / hz)
            } else if to < t.amp {
                1.0 / (0.004 + 2.0 / hz)
            } else {
                hz * (0.35 + p) / (s.turns * v[P::SPEAK] * t.ease) * if t.amp < 0.3 { 1.6 } else { 1.0 }
            };
            let amp = t.amp + (to - t.amp) * (1.0 - (-dt * speed).exp());
            let mut a = t.amp;
            let grow = (amp - a) / nf;
            t.amp = amp;
            let b = if t.side != RIGHT {
                2
            } else if t.chamber {
                1
            } else {
                0
            };
            let (l, r) = bus[b].split_at_mut(1);
            let (left, right) = (t.left * t.level, t.right * t.level);
            self.heard |= 1 << t.steel;
            let waves: [&[f32; SIZE + 1]; STRENGTHS] = match self.tables.get(t.steel as usize) {
                Some(table) => std::array::from_fn(|q| table.get(t.region as usize, q)),
                None => [&NOTHING; STRENGTHS],
            };
            let (mut phase, step) = (t.phase, (step * TURN) as u32);
            const REST: u32 = 32 - SIZE.trailing_zeros();
            for (l, r) in l[0][..n].iter_mut().zip(&mut r[0][..n]) {
                let i = (phase >> REST) as usize;
                let f = (phase & ((1 << REST) - 1)) as f32 * (1.0 / (1u32 << REST) as f32);
                let q = a.min(1.0) * (STRENGTHS - 1) as f32;
                let j = (q as usize).min(STRENGTHS - 2);
                let g = q - j as f32;
                let (u, w) = (waves[j], waves[j + 1]);
                let y = (u[i] + (u[i + 1] - u[i]) * f) * (1.0 - g) + (w[i] + (w[i + 1] - w[i]) * f) * g;
                let y = y * a.max(1.0);
                *l += y * left;
                *r += y * right;
                a += grow;
                phase = phase.wrapping_add(step);
            }
            t.phase = phase;
            flow += t.amp * span(t.note, 30.0, 96.0, 0.5, 0.12);
            let shown = &mut loud[t.key as usize & 127];
            *shown = shown.max(t.amp);
            if t.off && t.amp < 0.004 {
                self.tongues.swap_remove(k);
            } else {
                k += 1;
            }
        }
        self.flow = flow;
        for (k, x) in loud.iter().enumerate() {
            ctx.probe(SOUNDING + k, *x);
        }

        // The box, with its three humps for each side of the instrument.
        let tunes: [Tune; 3] = std::array::from_fn(|k| Tune::q(build.body[k].0, 1.4 / build.body[k].1, rate));
        let gains: [f32; 3] = std::array::from_fn(|k| db(build.body[k].2 * v[P::BODY]) - 1.0);
        let chamber = v[P::CHAMBER];
        // Reeds in the chamber lose their top and gain a hollow hump.
        let (dark, hump) = (corner(9000.0 * 0.11f32.powf(chamber), rate), Tune::q(880.0, 1.1, rate));
        let floor = corner(build.floor, rate);
        let top = corner(build.top * 2.2f32.powf(v[P::EDGE]), rate);
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        for (side, out) in [&mut l, &mut r].into_iter().enumerate() {
            for i in 0..n {
                let c = bus[1][side][i];
                let c = if chamber > 0.0 {
                    let c = self.top[1][side].low(c, dark);
                    c + 0.9 * chamber * self.body[1][side][0].tick(c, &hump).band
                } else {
                    c
                };
                let mut x = self.floor[0][side].high(bus[0][side][i] + c, floor);
                for k in 0..3 {
                    x += gains[k] * self.body[0][side][k].tick(x, &tunes[k]).band;
                }
                let mut low = bus[2][side][i];
                for k in 0..2 {
                    low += 0.7 * gains[k] * self.body[2][side][k].tick(low, &tunes[k]).band;
                }
                let x = x + low;
                // The edge knob closes this pole or, to the right, adds what it holds back.
                let y = self.top[0][side].low(x, top);
                out[i] = y + (x - y) * (0.35 + 0.9 * v[P::EDGE]).max(0.0);
            }
        }

        // Air through all the gaps, more of it when more tongues sound.
        let noise = v[P::AIR] * v[P::AIR] * (flow * 0.022 + 0.0015 * (flow > 0.01) as u8 as f32) * (0.3 + wind);
        if noise > 1e-7 {
            let t = Tune::q(if build.shape == Shape::Mouth { 2600.0 } else { 1500.0 }, 0.7, rate);
            for i in 0..n {
                let (a, b) = (self.rng.both(), self.rng.both());
                l[i] += noise * self.air[0].tick(a, &t).band * 2.0;
                r[i] += noise * self.air[1].tick(b, &t).band * 2.0;
            }
        }
        self.thumps.process(&mut l[..n], &mut r[..n]);

        // Hands around the instrument, or a lid over the grille.
        self.flutter += v[P::FLUTTER_SPEED] * dt;
        self.flutter -= self.flutter.floor();
        let to = (v[P::HANDS] + v[P::FLUTTER] * (0.5 - 0.5 * sine(self.flutter + 0.25)) * (1.0 - 0.5 * v[P::HANDS])).clamp(0.0, 1.0);
        self.closed += (to - self.closed) * (1.0 - (-dt / 0.012).exp());
        let c = self.closed;
        if c > 0.002 {
            let t = Tune::q(5200.0 * 0.13f32.powf(c), 0.8 + 1.5 * c, rate);
            let (keep, more) = (1.0 - c, 0.85 * c);
            for (out, f) in [&mut l, &mut r].into_iter().zip(&mut self.cup) {
                for x in &mut out[..n] {
                    let o = f.tick(*x, &t);
                    *x = *x * keep + (o.low + 0.7 * o.band) * more;
                }
            }
        }
        let lid = v[P::GRILLE];
        if lid > 0.001 {
            let k = corner(9000.0 * 0.12f32.powf(lid), rate);
            for (out, f) in [&mut l, &mut r].into_iter().zip(&mut self.lid) {
                for x in &mut out[..n] {
                    *x = f.low(*x, k);
                }
            }
        }

        let share = v[P::AMP];
        for i in 0..n {
            l[i] *= 0.085;
            r[i] *= 0.085;
        }
        if share > 0.001 || v[P::BASS] != 0.0 || v[P::TREBLE] != 0.0 {
            self.drive += (v[P::DRIVE] - self.drive) * 0.05;
            let (mut a, mut b) = (l, r);
            let set = amp::Setting {
                cabinet: if share > 0.001 { v.pick(P::CABINET) } else { 0 },
                gain: if share > 0.001 { self.drive } else { 0.0 },
                bass: v[P::BASS],
                middle: 0.0,
                treble: v[P::TREBLE],
                distance: 0.15,
            };
            self.amp.process(&mut a[..n], &mut b[..n], &set);
            let share = if share > 0.001 { share } else { 1.0 };
            for i in 0..n {
                l[i] = mix(l[i], a[i], share);
                r[i] = mix(r[i], b[i], share);
            }
        }
        for f in self.body.iter_mut().flatten().flatten().chain(&mut self.cup).chain(&mut self.air) {
            f.settle();
        }
        let level = db(v[P::LEVEL]);
        for i in 0..n {
            io.l[i] = l[i] * level;
            io.r[i] = r[i] * level;
        }
        self.past_wait += dt;
        if self.past_wait > 0.042 {
            self.past_wait = 0.0;
            self.past = (self.past + 1) % LONG;
            ctx.probe(PAST + self.past, if self.tongues.is_empty() { 0.0 } else { self.wind });
            ctx.probe(PAST_AT, self.past as f32);
        }
        ctx.probe(PLACE, self.place);
        ctx.probe(WAY, self.way);
        ctx.probe(WIND, if self.tongues.is_empty() { 0.0 } else { self.wind });
        ctx.probe(FOUND, self.harmony.map_or(-1.0, |h| (h.root + 12 * h.kind) as f32));
        ctx.probe(CLOSED, c);
    }
}

impl Squeeze {
    fn let_go(&mut self, key: u8, ch: u8, v: &Values) {
        if self.left >> key & 1 == 1 {
            self.left &= !(1 << key);
            self.close(LOW, key, ch);
            self.left_moved(v);
        }
        self.lift(key, ch & 15, v);
    }
}
