//! Lowwright: electric and upright basses with calculated strings, played with fingers, thumb or
//! pick, and a player who knows lines for the chords on the keyboard.

pub mod basses;
mod face;
pub mod grooves;
mod sounds;

use crate::parts::amp::{self, Amp, Knobs};
use crate::parts::cab::{self, Spot};
use crate::parts::chords;
use crate::parts::clock::{Beat, Clock};
use crate::parts::neck::{Finger, NO_KEY, Up};
use crate::parts::noise::Noises;
use crate::parts::pedals::{Follow, Follower, Octaver};
use crate::parts::string::{Ears, Pluck, Set, Strand};
use crate::parts::wood::{self, Place, Wood};
use basses::*;
use grooves::{How, Line, Step};
use std::any::Any;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::common::C;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::convolver::Convolver;
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::space::{Room, Space};
use wright_dsp::store::is_live;
use wright_dsp::{Rng, db, mix};

const AMPS: &[&str] = &["Bass stack", "Studio combo", "British bass", "Transistor", "Modern drive"];
/// Where they stand in the list of all amps.
const FIRST_AMP: usize = 5;
const CABS: &[&str] = &["Eight 10", "Four 10", "Four 10 and horn", "Two 10 and horn", "Two 12", "One 15", "One 18", "Four 12"];
const CAB_MICS: &[&str] = &["Dynamic", "Large dynamic", "Wide dynamic", "Ribbon", "Condenser", "Measuring"];

/// How much longer the strings are than the bass has them: from 28 to 41 inches for the usual one.
fn longer(v: &Values) -> f32 {
    1.21f32.powf(v[P::SCALE])
}

params! { P {
    "Bass" {
        BASS = Def::pick("bass", "Bass", NAMES, 0),
        STRINGS_ = Def::pick("strings", "Strings", STRING_NAMES, 0),
        AGE = Def::pct("age", "String age", 0.2),
        GAUGE = Def::both("gauge", "Gauge", 0.0),
        SCALE = Def::both("scale", "Length", 0.0),
        TUNING = Def::pick("tuning", "Tuning", TUNING_NAMES, 0),
        ACTION = Def::pct("action", "Fret buzz", 0.08),
        FRETS = Def::pick("frets", "Neck", &["As built", "With frets", "Without frets"], 0),
        MWAH = Def::pct("mwah", "Growl, no frets", 0.4)
    }
    "Right hand" {
        HAND = Def::pick("hand", "Played with", HAND_NAMES, 0),
        PLACE = Def::both("place", "Bridge to neck", 0.0),
        EDGE = Def::both("edge", "Attack", 0.0),
        PALM = Def::pct("palm", "Palm", 0.0),
        DYNAMICS = Def::num("dynamics", "Dynamics", 0.0, 50.0, 22.0, Unit::Db),
        ALTERNATE = Def::pct("alternate", "Finger to finger", 0.35),
        GHOST_BELOW = Def::pct("ghost_below", "Ghosts below", 0.12),
        POP = Def::pick("pop", "Pops", &["By key only", "High strings", "When loud"], 1),
        CLANK = Def::pct("clank", "Clank", 0.6),
        SCRATCH = Def::pct("scratch", "Finger noise", 0.35)
    }
    "Left hand" {
        MONO = Def::switch("mono", "One note at a time", true),
        LEGATO = Def::pick("legato", "Tied notes", &["Plucked", "Hammer-on", "Slide"], 1),
        REACH = Def::whole("reach", "Reach", 1.0, 12.0, 4.0),
        GLIDE = Def::secs("glide", "Slide time", 0.02, 1.0, 0.13),
        HAND_AT = Def::whole("hand_at", "Position", 0.0, 15.0, 2.0),
        OPEN = Def::switch("open", "Open strings", true),
        VIB_DEPTH = Def::cents("vib_depth", "Vibrato", 0.0, 100.0, 30.0),
        VIB_RATE = Def::hz("vib_rate", "Its speed", 2.0, 9.0, 4.8),
        VIB_SELF = Def::pct("vib_self", "By itself", 0.0),
        RELEASE = Def::secs("release", "Release", 0.02, 2.0, 0.07).curved(Curve::Log),
        SQUEAK = Def::pct("squeak", "Slide noise", 0.25),
        LIFT = Def::pct("lift", "Lifted fingers", 0.3)
    }
    "Playing" {
        MODE = Def::pick("mode", "Play", &["Notes", "Lines"], 0),
        SWITCHES = Def::pick("switches", "Key switches", &["While held", "Stay", "Off"], 0),
        FROM = Def::pick("from", "Played from", &["A keyboard", "A bass, one channel for each string"], 0),
        LINE = Def::pick("line", "Line", grooves::NAMES, 1),
        VARY = Def::pick("vary", "Variation", grooves::VARIATIONS, 0),
        PACE = Def::pick("pace", "Pace", &["Half", "Normal", "Double"], 1),
        SWING = Def::pct("swing", "Swing", 0.0),
        SWING_ON = Def::pick("swing_on", "Swing on", &["Eighths", "Sixteenths"], 1),
        LENGTH = Def::pct("length", "Note length", 0.92),
        ACCENT = Def::pct("accent", "Accents", 0.4),
        HUMAN = Def::pct("human", "Human", 0.3),
        HOLD = Def::pick("hold", "Chord lasts", &["While held", "Until the next"], 0),
        START = Def::pick("start", "Begins", &["By itself", "With the song", "With the chord"], 0),
        STEPS = Def::whole("steps", "Steps", 1.0, 32.0, 16.0),
        GRID = Def::pick("grid", "Grid", &["Sixteenths", "Triplets", "Eighths"], 0)
    }
    "Pickups" {
        COIL1 = Def::pick("coil1", "Neck pickup", COIL_NAMES, 0),
        AT1 = Def::both("at1", "Its place", 0.0),
        LEVEL1 = Def::pct("level1", "Its level", 1.0),
        COIL2 = Def::pick("coil2", "Bridge pickup", COIL_NAMES, 0),
        AT2 = Def::both("at2", "Its place", 0.0),
        LEVEL2 = Def::pct("level2", "Its level", 1.0),
        PIEZO = Def::pct("piezo", "Piezo", 0.0),
        TONE = Def::pct("tone", "Tone", 0.85),
        PRE_BASS = Def::db("pre_bass", "Bass", -15.0, 15.0, 0.0),
        PRE_MID = Def::db("pre_mid", "Middle", -15.0, 15.0, 0.0),
        PRE_AT = Def::hz("pre_at", "Middle at", 150.0, 3000.0, 650.0),
        PRE_TREBLE = Def::db("pre_treble", "Treble", -15.0, 15.0, 0.0)
    }
    "Pedals" {
        OCT_ONE = Def::pct("oct_one", "One down", 0.0),
        OCT_TWO = Def::pct("oct_two", "Two down", 0.0),
        OCT_UP = Def::pct("oct_up", "One up", 0.0),
        FOLLOW = Def::pct("follow", "Touch filter", 0.0),
        FOLLOW_TOUCH = Def::pct("follow_touch", "Touch", 0.5),
        FOLLOW_RANGE = Def::num("follow_range", "Range", -4.0, 5.0, 3.5, Unit::None),
        FOLLOW_SHARP = Def::pct("follow_sharp", "Sharpness", 0.45)
    }
    "Amplifier" {
        DI = Def::pct("di", "Amp or wire", 0.4),
        AMP = Def::pick("amp", "Amp", AMPS, 0),
        GAIN = Def::pct("gain", "Gain", 0.35),
        LOWS = Def::pct("lows", "Bass", 0.5),
        MIDDLE = Def::pct("middle", "Middle", 0.5),
        TREBLE = Def::pct("treble", "Treble", 0.5),
        PRESENCE = Def::pct("presence", "Presence", 0.35),
        MASTER = Def::pct("master", "Master", 0.4),
        CAB = Def::pick("cab", "Loudspeaker", CABS, 0),
        CAB_MIC = Def::pick("cab_mic", "Its microphone", CAB_MICS, 1),
        CAB_OFF = Def::pct("cab_off", "Off the centre", 0.35),
        CAB_FAR = Def::pct("cab_far", "Away", 0.2),
        HORN = Def::pct("horn", "Horn", 0.3)
    }
    "Air" {
        AIR = Def::pct("air", "Microphone", 0.6),
        MIC = Def::pick("mic", "It stands at", wood::MICS, 0),
        DISTANCE = Def::pct("distance", "Distance", 0.3),
        BRIGHT = Def::both("bright", "Wood", 0.0),
        ROOM = Def::pct("room", "Room", 0.0),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.3),
        LEVEL = Def::db("level", "Level", -24.0, 24.0, 0.0)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Lowwright",
    id: "lowwright",
    tagline: "Electric and upright basses with calculated strings, and a player who knows the lines",
    size: (1160.0, 640.0),
    theme: Theme::new(0x0a1024, 0x121b38, 0xe6ecff, 0x4cc3ff)
        .second(0xff5fa8)
        .glass(0x060a18)
        .dim(0x8d9cc8)
        .line(0x2a3868)
        .knob(Knob::Neon, 0x182347)
        .faces(Face::Light, Face::Poster)
        .round(10.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Bassist::new(rate)),
    heavy: Some(|order, _, rate| Box::new(build(order, rate)) as Box<dyn Any + Send>),
    face: face::draw,
    channels: true,
    ..Spec::BASE
};

struct Boxes {
    wood: Wood,
    cab: Convolver,
    /// What it was made for. The last number says whether the wood is there.
    order: [f32; 12],
}

/// A tied note stays on its string and may be a whole reach below the one that sounds.
fn below(v: &Values) -> f32 {
    if v[P::LEGATO] > 0.0 { (-v[P::REACH].max(0.0) / 12.0).exp2() } else { 1.0 }
}

/// No boxes have been built yet.
const NOTHING: [f32; 12] = [f32::NAN; 12];

fn build(o: &[f32; 12], rate: f32) -> Boxes {
    let b = &BASSES[(o[0] as usize).min(BASSES.len() - 1)];
    let place = Place { size: 1.0, bright: o[1], ring: 1.0, mic: o[2] as usize, distance: o[3], width: 0.5, seed: o[0] as u32 + 40 };
    let spot = Spot { mic: o[5] as usize, off: o[6] as f64, far: o[7] as f64, horn: o[8] as f64 };
    Boxes {
        wood: if o[11] > 0.0 { Wood::new(&b.body, &place, rate) } else { Wood::none() },
        cab: Convolver::new(&cab::response(&cab::BASS[(o[4] as usize).min(CABS.len() - 1)], &spot, rate)),
        order: *o,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Art {
    Plain,
    Muted,
    Ghost,
    Slap,
    Pop,
    Harmonic,
    Slide,
    Fall,
    Tap,
    Tremolo,
}

/// The keys below the bass in the mode for notes.
const SWITCHED: [Art; 10] =
    [Art::Plain, Art::Muted, Art::Ghost, Art::Slap, Art::Pop, Art::Harmonic, Art::Slide, Art::Fall, Art::Tap, Art::Tremolo];
pub const SWITCH_NAMES: [&str; 10] = ["Plain", "Palm", "Ghost", "Slap", "Pop", "Harmonic", "Slide in", "Slide off", "Tapped", "Tremolo"];
pub const FIRST_SWITCH: u8 = 12;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Ring,
    Muted,
    Dead,
    Lifted,
}

struct Course {
    strand: Strand,
    finger: Finger,
    set: Set,
    state: State,
    art: Art,
    there: bool,
}

struct Bassist {
    rate: f32,
    b: Bass,
    st: Strings,
    fretted: bool,
    courses: [Course; 6],
    keys: Vec<(u8, u8, f32)>,
    pedal: bool,
    art: Art,
    second: bool,
    hand: f32,
    bend: [f32; 16],
    push: [f32; 16],
    wheel: f32,
    phase: f32,
    // Lines
    lines: Vec<Line>,
    own: Line,
    chord: Option<chords::Chord>,
    root: i32,
    touch: f32,
    clock: Clock,
    gather: f32,
    vary: usize,
    vary_from: usize,
    lift_in: f32,
    playing: Option<u8>,
    seen: u32,
    // Sound
    boxes: Boxes,
    /// Whether anybody listens to the wood, or did since it was silent.
    air: bool,
    noises: Noises,
    rng: Rng,
    coil: Biquad,
    tone: Biquad,
    pre: [Biquad; 3],
    set_for: [f32; 8],
    octaver: Octaver,
    follower: Follower,
    amp: Amp,
    space: Space,
    rest: u32,
    late: [f64; 64],
    late_at: usize,
}

impl Bassist {
    fn new(rate: f32) -> Self {
        let course = |s: u32| Course {
            strand: Strand::new(rate, 200.0, 60 + s),
            finger: Finger::default(),
            set: Set { freq: 55.0, low: 1.0, high: 0.5, stiff: 0.0, apart: 0.0, longer: 1.0 },
            state: State::Lifted,
            art: Art::Plain,
            there: true,
        };
        let flat = Biquad::new(Coeffs::UNITY);
        Self {
            rate,
            b: BASSES[0],
            st: STRINGS[0],
            fretted: true,
            courses: std::array::from_fn(|s| course(s as u32)),
            keys: Vec::with_capacity(128),
            pedal: false,
            art: Art::Plain,
            second: false,
            hand: 2.0,
            bend: [0.0; 16],
            push: [0.0; 16],
            wheel: 0.0,
            phase: 0.0,
            lines: grooves::GROOVES.iter().map(grooves::read).collect(),
            own: own_line(&default_line(), 16, 4.0),
            chord: None,
            root: 28,
            touch: 0.8,
            clock: Clock::default(),
            gather: -1.0,
            vary: usize::MAX,
            vary_from: 0,
            lift_in: -1.0,
            playing: None,
            seen: 0,
            boxes: Boxes { wood: Wood::none(), cab: Convolver::new(&[1.0]), order: NOTHING },
            air: true,
            noises: Noises::new(rate, 31),
            rng: Rng::new(23),
            coil: flat,
            tone: flat,
            pre: [flat; 3],
            set_for: [f32::NAN; 8],
            octaver: Octaver::new(rate),
            follower: Follower::new(rate),
            amp: Amp::new(rate),
            space: Space::new(rate),
            rest: u32::MAX / 2,
            late: [0.0; 64],
            late_at: 0,
        }
    }

    fn prepare(&mut self, v: &Values, ctx: &Ctx) {
        self.b = BASSES[v.pick(P::BASS).min(BASSES.len() - 1)];
        let st = v.pick(P::STRINGS_);
        self.st = STRINGS[if st == 0 { self.b.strings } else { st - 1 }.min(STRINGS.len() - 1)];
        self.fretted = match v.pick(P::FRETS) {
            1 => true,
            2 => false,
            _ => self.b.frets,
        };
        let open = TUNINGS[v.pick(P::TUNING).min(TUNINGS.len() - 1)].1;
        for (c, o) in self.courses.iter_mut().zip(open) {
            c.there = o >= 0;
            c.finger.open = ctx.tuning.at(o.max(0) as f32);
            if c.there {
                c.strand.room(c.finger.open.min(c.finger.base) * below(v));
            }
        }
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen {
            let mut table = default_line();
            if ctx.shared.copy("line", &mut table) {
                self.seen = changed;
                self.own = own_line(&table, 16, 4.0);
            }
        }
        if v.pick(P::VARY) != self.vary_from {
            self.vary_from = v.pick(P::VARY);
            self.vary = usize::MAX;
        }
    }

    fn setting(&self, s: usize, hz: f32, k: f32, v: &Values) -> Set {
        let (st, b, t) = (&self.st, &self.b, s as f32 / 5.0);
        let short = (hz / k / self.courses[s].finger.open).max(0.25);
        let (age, gauge) = (v[P::AGE], v[P::GAUGE]);
        let wood = if self.fretted { 1.0 } else { 0.75 };
        let long = b.scale * longer(v);
        let ring = b.sustain * wood * longer(v).sqrt() * if k > 1.0 { 0.7 } else { 1.0 };
        Set {
            freq: hz,
            low: (mix(st.low.0, st.low.1, t) * (1.0 - 0.5 * age) * ring * (1.0 + 0.2 * gauge) * short.powf(-0.5)).max(0.05),
            high: (mix(st.high.0, st.high.1, t) * 0.14f32.powf(age) * ring.sqrt() * (1.0 - 0.25 * gauge) * short.powf(-0.25)).max(0.012),
            stiff: st.stiff * mix(1.0, 0.42, t) * 1e-6 * short * short * k * k * 1.7f32.powf(gauge) / long.powi(3),
            apart: 0.5,
            longer: 1.25,
        }
    }

    /// Finds the string: near the hand, not busy.
    fn string_for(&self, key: u8, art: Art, v: &Values) -> usize {
        let open = TUNINGS[v.pick(P::TUNING).min(TUNINGS.len() - 1)].1;
        let hand = 0.5 * (self.hand + v[P::HAND_AT]);
        let mut best = (1, f32::MAX);
        for (s, o) in open.iter().enumerate().filter(|x| *x.1 >= 0) {
            let fret = key as i32 - o;
            let c = &self.courses[s];
            let mut cost = (fret as f32 - hand).abs() + 0.15 * fret.max(0) as f32;
            if fret == 0 {
                cost = if v.on(P::OPEN) { 1.2 } else { 40.0 };
            }
            if !(0..=24).contains(&fret) {
                cost += 80.0 + fret.abs() as f32;
            }
            // The good harmonics sit at the middle, a third and a quarter of an open string.
            if art == Art::Harmonic {
                cost = match fret {
                    12 => 0.0,
                    19 => 2.0,
                    24 => 3.0,
                    _ => 20.0 + cost,
                };
            }
            if c.finger.held && !v.on(P::MONO) {
                cost += 200.0;
            }
            if c.finger.key == key && c.finger.held {
                cost -= 300.0;
            }
            // Popping is done on the high strings.
            if art == Art::Pop && s < 3 {
                cost += 6.0;
            }
            if cost < best.1 {
                best = (s, cost);
            }
        }
        best.0
    }

    fn strike(&mut self, key: u8, ch: u8, vel: f32, art: Art, late: f32, v: &Values, ctx: &Ctx) {
        let s = match (v.pick(P::FROM), v.pick(P::MODE)) {
            // Channel 1 is the highest string that is there, as bass pickups for MIDI have it.
            (1, 0) => (0..6).rev().filter(|s| self.courses[*s].there).nth(ch as usize).unwrap_or_else(|| self.string_for(key, art, v)),
            _ => self.string_for(key, art, v),
        };
        let hz = ctx.tuning.hz[key as usize & 127];
        let human = v[P::HUMAN];
        let mut hand = v.pick(P::HAND).min(HANDS.len() - 1);
        let mut art = art;
        if art == Art::Plain && hand == 5 {
            let high = s >= 3 || (s == 2 && key > 45);
            art = if v.pick(P::POP) == 2 && vel > 0.82 || v.pick(P::POP) == 1 && high { Art::Pop } else { Art::Slap };
        }
        if matches!(art, Art::Plain | Art::Slap) && vel < v[P::GHOST_BELOW] {
            art = Art::Ghost;
        }
        if hand == 0 {
            // First and second finger take turns, and are not the same.
            self.second = !self.second;
        }
        let other = hand == 0 && self.second;
        if hand == 5 && matches!(art, Art::Muted | Art::Harmonic) {
            hand = 3;
        }
        let h = &HANDS[match art {
            Art::Slap => 3,
            Art::Pop => 5,
            _ if other => 2,
            _ => hand,
        }];
        let (hz, k) = if art == Art::Harmonic { (hz, 2.0) } else { (hz, 1.0) };
        let set = self.setting(s, hz, k, v);
        let uneven = 1.0 - human * 0.14 * self.rng.unit() - if other { 0.16 * v[P::ALTERNATE] } else { 0.0 };
        let vel = (vel * uneven).clamp(0.02, 1.0);
        let (state, gain, edge, level_frets) = match art {
            Art::Muted => (State::Muted, 1.2, 1.7, 0.0),
            Art::Ghost => (State::Dead, 0.9, 1.2, 0.0),
            Art::Slap => (State::Ring, 1.5, 0.18, mix(0.40, 0.07, v[P::CLANK])),
            Art::Pop => (State::Ring, 1.45, 0.15, mix(0.42, 0.08, v[P::CLANK])),
            // Touched where the string has its node, and played with soft flesh.
            Art::Harmonic => (State::Ring, 0.9, 1.5, 0.0),
            Art::Tap => (State::Ring, 0.55, 1.2, 0.0),
            _ => (State::Ring, 1.0, 1.0, 0.0),
        };
        let ghost = if art == Art::Ghost { vel.max(0.45) } else { vel };
        let level = 0.55 * gain * db((ghost - 1.0) * v[P::DYNAMICS]);
        let c = &mut self.courses[s];
        let short = hz / c.finger.open;
        // The right hand stands above the pickups, slapping at the end of the neck.
        let from_bridge = match art {
            Art::Slap => 0.31,
            Art::Pop => 0.24,
            Art::Tap => 0.45,
            _ => 0.15 * 2.2f32.powf(v[P::PLACE]) / longer(v),
        } * if other { 0.92 } else { 1.0 };
        let place = (from_bridge * short * (1.0 + 0.08 * human * self.rng.both())).clamp(0.03, 0.5);
        let soft = self.st.soft * edge * 4f32.powf(-v[P::EDGE]) * (0.7 + 1.2 * (1.0 - vel).powi(2));
        let pluck = Pluck {
            level,
            place,
            edge: h.1 * 0.001 * soft,
            angle: if art == Art::Pop { 0.12 } else { h.3 },
            noise: h.2 * v[P::SCRATCH] * 2.6,
            stop: h.4,
        };
        let fret = 12.0 * short.log2();
        c.finger.put(key, ch, fret, hz, vel);
        c.finger.tense = vel * vel * 0.0045 * if matches!(art, Art::Slap | Art::Pop) { 1.6 } else { 1.0 };
        if art == Art::Slide {
            c.finger.from(-(fret.clamp(1.0, 5.0)), v[P::GLIDE] * self.rate);
        }
        c.set = set;
        c.state = state;
        c.art = art;
        let start = c.finger.pitch(1, self.rate, 0.0, self.fretted);
        c.strand.tune(&Set { freq: start, ..set });
        let low_action =
            if v[P::ACTION] > 0.02 && self.fretted && art != Art::Harmonic { mix(0.95, 0.2, v[P::ACTION].sqrt()) } else { 0.0 };
        c.strand.frets = if level_frets > 0.0 { level_frets } else { low_action };
        c.strand.buzz = if self.fretted { 0.0 } else { 0.55 * v[P::MWAH] };
        c.strand.pluck(&pluck, late);
        self.rest = 0;
        if fret > 0.5 {
            // A key that no bass has must not pull the hand off the neck.
            self.hand = mix(self.hand, fret.min(17.0), 0.4);
        }
        if v.on(P::MONO) {
            for o in 0..6 {
                if o != s {
                    self.let_go(o, v, true);
                }
            }
        }
        match art {
            Art::Slap => self.noises.add(0.34 * level * (0.4 + v[P::CLANK]), 0.012, 2700.0, true),
            Art::Pop => self.noises.add(0.20 * level * (0.4 + v[P::CLANK]), 0.009, 3600.0, true),
            Art::Ghost => self.noises.add(0.05 * level, 0.02, 700.0, true),
            _ => {}
        }
    }

    fn tie(&mut self, s: usize, key: u8, hz: f32, vel: f32, slide: bool, v: &Values) {
        let up = hz > self.courses[s].finger.base;
        let far = (12.0 * (hz / self.courses[s].finger.base).log2()).abs();
        let samples = v[P::GLIDE] * self.rate;
        self.courses[s].finger.tie(key, hz, vel, slide.then_some(samples));
        let set = self.setting(s, hz, 1.0, v);
        let c = &mut self.courses[s];
        c.set = set;
        c.art = Art::Plain;
        if slide {
            let level = 0.07 * v[P::SQUEAK] * self.st.squeak * (0.5 + 0.1 * far.min(8.0));
            self.noises.add(level, v[P::GLIDE] + 0.03, 900.0 + 900.0 * self.rng.unit(), false);
        } else {
            let level = (0.5 * db((vel - 1.0) * v[P::DYNAMICS]) * 0.42).max(c.strand.level * 0.2);
            c.strand.pluck(&Pluck { level, place: 0.46, edge: if up { 0.0014 } else { 0.0008 }, angle: 0.6, noise: 0.01, stop: 0.0 }, 0.0);
            self.noises.add(0.02 * v[P::LIFT] * vel, 0.01, 1300.0, true);
        }
        self.hand = mix(self.hand, self.courses[s].finger.fret.min(17.0), 0.4);
        self.rest = 0;
    }

    fn let_go(&mut self, s: usize, v: &Values, at_once: bool) {
        let c = &mut self.courses[s];
        if !c.finger.held {
            return;
        }
        c.finger.held = false;
        c.finger.under = [NO_KEY; 4];
        let loud = c.strand.level;
        if c.state != State::Dead {
            c.state = State::Lifted;
        }
        if !at_once && loud > 2e-3 && c.finger.fret > 0.5 {
            let level = 0.06 * v[P::LIFT] * loud.sqrt();
            self.noises.add(level, 0.016, 900.0, true);
        }
    }

    fn on(&mut self, key: u8, ch: u8, vel: f32, v: &Values, ctx: &Ctx) {
        let legato = v.pick(P::LEGATO);
        if legato > 0 && v.pick(P::FROM) == 0 && matches!(self.art, Art::Plain | Art::Tap | Art::Muted) {
            let hz = ctx.tuning.hz[key as usize & 127];
            let open = TUNINGS[v.pick(P::TUNING).min(TUNINGS.len() - 1)].1;
            let near = (0..6).filter(|s| {
                let c = &self.courses[*s];
                c.finger.held
                    && c.finger.key != key
                    && c.finger.age > 0.05
                    && (c.finger.key as f32 - key as f32).abs() <= v[P::REACH]
                    && c.state != State::Dead
                    && key as i32 >= open[*s]
            });
            if let Some(s) = near.min_by(|a, b| self.courses[*a].finger.age.total_cmp(&self.courses[*b].finger.age)) {
                self.tie(s, key, hz, vel, legato == 2, v);
                return;
            }
        }
        self.strike(key, ch, vel, self.art, 0.0, v, ctx);
    }

    fn off(&mut self, key: u8, v: &Values, ctx: &Ctx) {
        for s in 0..6 {
            match self.courses[s].finger.up(key) {
                Up::Back(k) if !self.pedal => {
                    let vel = self.courses[s].finger.vel * 0.8;
                    self.tie(s, k, ctx.tuning.hz[k as usize & 127], vel, v.pick(P::LEGATO) == 2, v);
                    self.courses[s].finger.came_back();
                }
                Up::Gone if !self.pedal => self.let_go(s, v, false),
                _ => {}
            }
        }
    }

    // ----------------------------------------------------------------- lines

    fn new_chord(&mut self, v: &Values, ctx: &Ctx) {
        let mut held = [0u8; 16];
        let n = self.keys.len().min(16);
        for (h, k) in held.iter_mut().zip(&self.keys) {
            *h = k.0;
        }
        held[..n].sort_unstable();
        let Some(chord) = chords::read(&held[..n]) else {
            return;
        };
        if self.chord.is_none() {
            self.clock.start(ctx);
        }
        self.chord = Some(chord);
        // The root goes where a bass has it, below its twelfth fret.
        let lowest = TUNINGS[v.pick(P::TUNING).min(TUNINGS.len() - 1)].1.iter().copied().filter(|o| *o >= 0).min().unwrap_or(28);
        let from = lowest.max(26);
        self.root = from + (chord.root as i32 - from).rem_euclid(12);
    }

    fn stop(&mut self, v: &Values) {
        self.chord = None;
        self.gather = -1.0;
        self.lift_in = -1.0;
        self.playing = None;
        for s in 0..6 {
            self.let_go(s, v, false);
        }
    }

    /// The key for a step above the root.
    fn key_of(&self, s: &Step, lowest: i32) -> u8 {
        let has = |k: i32| self.chord.is_some_and(|c| c.notes >> k & 1 == 1);
        let shift = match s.open {
            3 if has(3) && !has(4) => -1,
            3 if has(5) && !has(4) => 1,
            5 if has(6) && !has(7) => -1,
            5 if has(8) && !has(7) => 1,
            7 if has(9) && has(6) => -2,
            7 if !has(11) => -1,
            _ => 0,
        };
        let mut key = self.root + s.semis as i32 + shift;
        while key < lowest {
            key += 12;
        }
        key.clamp(0, 127) as u8
    }

    fn line(&mut self, n: usize, v: &Values, ctx: &Ctx) {
        if self.lift_in > 0.0 {
            self.lift_in -= n as f32;
            if self.lift_in <= 0.0 {
                for s in 0..6 {
                    self.let_go(s, v, false);
                }
                self.playing = None;
            }
        }
        if self.chord.is_none() {
            return;
        }
        let which = v.pick(P::LINE);
        let line = if which == 0 {
            let n = (v[P::STEPS] as usize).clamp(1, grooves::STEPS);
            Line { n, beats: n as f32 / [4.0, 3.0, 2.0][v.pick(P::GRID).min(2)], ..self.own }
        } else {
            self.lines[(which - 1).min(self.lines.len() - 1)]
        };
        let per = line.n as f64 / line.beats as f64;
        let pace = [0.5, 1.0, 2.0][v.pick(P::PACE).min(2)];
        let song = match v.pick(P::START) {
            1 => true,
            2 => false,
            _ => ctx.playing,
        };
        let t = self.clock.advance(n, &Beat { per, pace, swing: v[P::SWING] as f64, sixteenths: v.pick(P::SWING_ON) == 1, song }, ctx);
        let i = t.step.rem_euclid(line.n as i64) as usize;
        ctx.probe(23, i as f32);
        if !t.new {
            return;
        }
        let how = if self.vary == usize::MAX { v.pick(P::VARY) } else { self.vary };
        let step = line.vary(i, how);
        let next = line.vary((i + 1) % line.n, how);
        let long = (60.0 / ctx.tempo as f64 / per / pace) as f32 * self.rate;
        let lowest = TUNINGS[v.pick(P::TUNING).min(TUNINGS.len() - 1)].1.iter().copied().filter(|o| *o >= 0).min().unwrap_or(28);
        let vel = self.touch * if step.loud { 1.0 } else { 1.0 - 0.35 * v[P::ACCENT] };
        let late = t.late + v[P::HUMAN] * self.rng.unit() * 0.004 * self.rate;
        let key = self.key_of(&step, lowest);
        match step.how {
            How::Rest => self.lift_in = t.late.max(1.0),
            How::Hold => {}
            How::Ghost => {
                let key = self.playing.unwrap_or(self.root.clamp(0, 127) as u8);
                self.strike(key, 0, vel * 0.7, Art::Ghost, late, v, ctx);
                self.lift_in = -1.0;
            }
            How::Tie if self.playing.is_some() => {
                let s = (0..6).find(|s| self.courses[*s].finger.held);
                match s {
                    Some(s) if self.courses[s].finger.key != key => {
                        self.tie(s, key, ctx.tuning.hz[key as usize], vel, false, v);
                        self.courses[s].finger.under = [NO_KEY; 4];
                    }
                    _ => self.strike(key, 0, vel, Art::Plain, late, v, ctx),
                }
                self.playing = Some(key);
                self.lift_in = -1.0;
            }
            h => {
                let art = match h {
                    How::Pop => Art::Pop,
                    How::Slide => Art::Slide,
                    _ => Art::Plain,
                };
                self.strike(key, 0, vel, art, late, v, ctx);
                self.playing = Some(key);
                self.lift_in = if h == How::Short { long * 0.5 } else { -1.0 };
            }
        }
        if !matches!(step.how, How::Rest | How::Short) && !matches!(next.how, How::Hold | How::Tie) && v[P::LENGTH] < 0.995 {
            self.lift_in = (long * v[P::LENGTH]).max(1.0);
        }
    }
}

/// Steps of the drawn line: two numbers for each, what to do and how far above the root.
fn default_line() -> [f32; grooves::STEPS * 2] {
    let mut out = [0.0; grooves::STEPS * 2];
    for (i, w) in
        [(2, 0), (1, 0), (4, 0), (2, 0), (0, 0), (4, 0), (2, 12), (1, 0), (2, 0), (1, 0), (4, 0), (2, 7), (2, 9), (1, 0), (2, 10), (1, 0)]
            .iter()
            .enumerate()
    {
        out[i * 2] = w.0 as f32;
        out[i * 2 + 1] = w.1 as f32;
    }
    out
}

const HOWS: [How; 8] = [How::Rest, How::Hold, How::Note, How::Short, How::Ghost, How::Pop, How::Tie, How::Slide];

fn own_line(table: &[f32; grooves::STEPS * 2], n: usize, beats: f32) -> Line {
    let mut line = Line { steps: [Step::default(); grooves::STEPS], n, beats };
    for (s, t) in line.steps.iter_mut().zip(table.chunks(2)) {
        *s = Step { how: HOWS[(t[0].max(0.0) as usize).min(7)], semis: t[1].clamp(-12.0, 24.0) as i8, open: 0, loud: false };
    }
    line
}

/// The room it stands in.
fn hall(v: &Values) -> Room {
    let size = v[P::ROOM_SIZE];
    Room {
        size: 0.12 + 0.9 * size,
        decay: 0.25 * 8f32.powf(size),
        predelay: 0.004 + 0.02 * size,
        damp: 4200.0,
        low: 220.0,
        early: 0.6,
        ..Room::default()
    }
}

impl Engine for Bassist {
    fn ready(&mut self, e: &Event, v: &Values, ctx: &Ctx) -> bool {
        if !matches!(e, Event::On { .. }) {
            return true;
        }
        self.prepare(v, ctx);
        let wood = !self.air || self.boxes.order[11] > 0.0 || !is_live();
        // Every string asks, also when one before it has to wait.
        self.courses.iter_mut().filter(|c| c.there).fold(wood, |all, c| all & c.strand.room(c.finger.open.min(c.finger.base) * below(v)))
    }

    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        self.prepare(v, ctx);
        let lines = v.pick(P::MODE) == 1;
        let each = (!lines && v.pick(P::FROM) == 1) || v.on(DEFS.len() + C::MPE as usize);
        match e {
            Event::On { key, ch, vel } => {
                if (FIRST_SWITCH..FIRST_SWITCH + 10).contains(&key) && (lines || v.pick(P::SWITCHES) < 2) {
                    let k = (key - FIRST_SWITCH) as usize;
                    if lines {
                        match k {
                            0 | 2 | 4 | 5 | 7 | 9 => self.vary = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5][k],
                            _ => self.vary = 6,
                        }
                    } else if SWITCHED[k] == Art::Fall {
                        for c in self.courses.iter_mut().filter(|c| c.finger.held) {
                            c.finger.fall(-9.0, 0.5 * self.rate);
                        }
                    } else {
                        self.art = SWITCHED[k];
                    }
                    return;
                }
                if lines {
                    self.keys.retain(|k| k.0 != key);
                    if self.keys.len() < 64 {
                        self.keys.push((key, ch, vel));
                    }
                    if self.gather < 0.0 {
                        self.gather = 0.014 * self.rate;
                        self.touch = vel;
                    }
                    self.touch = self.touch.max(vel);
                } else {
                    self.on(key, ch, vel, v, ctx);
                }
            }
            Event::Off { key, .. } => {
                if !lines && v.pick(P::SWITCHES) == 0 && (FIRST_SWITCH..FIRST_SWITCH + 10).contains(&key) {
                    if self.art == SWITCHED[(key - FIRST_SWITCH) as usize] {
                        self.art = Art::Plain;
                    }
                    return;
                }
                let before = self.keys.len();
                self.keys.retain(|k| k.0 != key);
                if lines {
                    if before > 0 && self.keys.is_empty() && v.pick(P::HOLD) == 0 && !self.pedal {
                        self.stop(v);
                    }
                } else {
                    self.off(key, v, ctx);
                }
            }
            Event::Bend { ch, semis } => self.bend[if each { ch as usize & 15 } else { 0 }] = semis,
            Event::Pressure { ch, value } => self.push[ch as usize & 15] = value,
            Event::Cc { cc: 1, value, .. } => self.wheel = value,
            Event::Cc { cc: 64, value, .. } => {
                let was = std::mem::replace(&mut self.pedal, value >= 0.5);
                if was && !self.pedal {
                    if lines {
                        if self.keys.is_empty() && v.pick(P::HOLD) == 0 {
                            self.stop(v);
                        }
                    } else {
                        for s in 0..6 {
                            let f = &self.courses[s].finger;
                            if f.held && !ctx.shared.is_held(f.key) {
                                self.let_go(s, v, false);
                            }
                        }
                    }
                }
            }
            Event::Panic => {
                for c in &mut self.courses {
                    c.strand.silence();
                    c.finger.held = false;
                    c.state = State::Lifted;
                }
                self.keys.clear();
                self.chord = None;
                self.playing = None;
                self.pedal = false;
                self.art = Art::Plain;
                self.space.clear();
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        self.prepare(v, ctx);
        let air = v[P::AIR] * self.b.air;
        self.air = air > 0.0 || (self.air && self.rest < rate as u32);
        ctx.order([
            v[P::BASS],
            v[P::BRIGHT],
            v[P::MIC],
            v[P::DISTANCE],
            v[P::CAB],
            v[P::CAB_MIC],
            v[P::CAB_OFF],
            v[P::CAB_FAR],
            v[P::HORN],
            0.0,
            0.0,
            self.air as u8 as f32,
        ]);
        let lines = v.pick(P::MODE) == 1;
        if !lines && self.chord.is_some() {
            self.stop(v);
        }
        if self.gather > 0.0 {
            self.gather -= n as f32;
            if self.gather <= 0.0 {
                self.gather = -1.0;
                self.new_chord(v, ctx);
            }
        }
        if lines {
            self.line(n, v, ctx);
        }

        // Pickups.
        let kind = |p: P, own: usize| {
            match v.pick(p) {
                0 => own,
                c => c - 1,
            }
            .min(COILS.len() - 1)
        };
        let (one, two) = (kind(P::COIL1, self.b.coils[0].0), kind(P::COIL2, self.b.coils[1].0));
        let (l1, l2) = (v[P::LEVEL1] * self.b.mix.0, v[P::LEVEL2] * self.b.mix.1);
        let (c1, c2) = (&COILS[one], &COILS[two]);
        let mut piezo = v[P::PIEZO];
        let mut taps = [(0.0, 0.0); 4];
        let mut bark = 0.0;
        for (k, (c, id, level, own, at)) in
            [(c1, one, l1, self.b.coils[0].1, v[P::AT1]), (c2, two, l2, self.b.coils[1].1, v[P::AT2])].into_iter().enumerate()
        {
            if id == 7 {
                piezo += level;
            } else if level > 0.0 {
                let place = (own.max(0.05) * 1.8f32.powf(at)).clamp(0.02, 0.42);
                let half = c.4 * 0.5;
                taps[2 * k] = (place + half, 0.5 * level * c.3);
                taps[2 * k + 1] = ((place - half).max(0.01), 0.5 * level * c.3);
                bark += c.5 * level;
            }
        }
        // Strings.
        let (mut wood, mut coil) = ([0f32; SLICE], [0f32; SLICE]);
        self.phase = (self.phase + n as f32 * v[P::VIB_RATE] / rate).fract();
        let wave = (std::f32::consts::TAU * self.phase).sin();
        let palm = v[P::PALM];
        let from_bass = !lines && v.pick(P::FROM) == 1;
        let release = v[P::RELEASE];
        for s in 0..6 {
            let c = &mut self.courses[s];
            let (low, high) = match c.state {
                State::Ring if palm > 0.0 => {
                    let low = c.set.low * (0.13 / c.set.low).min(1.0).powf(palm.sqrt());
                    (low, c.set.high.min(low * mix(1.0, 0.25, palm)))
                }
                State::Ring => (c.set.low, c.set.high),
                State::Muted => {
                    let low = mix(0.9, 0.16, palm);
                    (low, low * 0.28)
                }
                State::Dead => (0.05, 0.03),
                State::Lifted => (release, release * 0.6),
            };
            let f = &mut c.finger;
            let ch = f.ch as usize & 15;
            let bend = if from_bass { self.bend[ch] } else { self.bend[0] + if ch > 0 { self.bend[ch] } else { 0.0 } };
            let own = v[P::VIB_SELF] * ((f.age - 0.25) * 1.5).clamp(0.0, 1.0);
            let depth = (self.wheel.max(self.push[ch]) + own).min(1.0) * v[P::VIB_DEPTH] / 100.0;
            // With frets the finger can only pull the string up; without them it rolls both ways.
            let shaken = depth * if self.fretted { 0.5 + 0.5 * wave } else { wave };
            let hz = f.pitch(n, rate, bend + shaken, self.fretted);
            if f.is_falling() && f.shown_fret() < f.fret - 8.9 {
                c.state = State::Lifted;
            }
            if c.art == Art::Tremolo && c.finger.held && c.finger.age > 0.095 {
                let (key, ch, vel) = (c.finger.key, c.finger.ch, c.finger.vel.max(0.1));
                self.strike(key, ch, vel, Art::Tremolo, 0.0, v, ctx);
            }
            let c = &mut self.courses[s];
            c.strand.damp(low, high);
            c.strand.pitch(hz.clamp(18.0, rate * 0.2), n as f32);
            let short = c.strand.set.freq / c.finger.open;
            let ears = Ears { bridge: 1.0, coils: taps.map(|(p, g)| (p * short, g)), bark };
            c.strand.process(None, &ears, &mut wood[..n], &mut coil[..n]);
            ctx.probe(s, if c.there { c.strand.level } else { -1.0 });
            ctx.probe(6 + s, c.finger.shown_fret());
            ctx.probe(12 + s, if c.finger.held { 1.0 } else { 0.0 });
        }
        // The coils hear only what shakes the string.
        self.noises.process(&mut wood[..n], &mut coil[..n], 0.6);
        let loud = wood[..n].iter().chain(&coil[..n]).fold(0f32, |a, x| a.max(x.abs()));
        self.rest = if loud > 1e-5 { 0 } else { self.rest.saturating_add(n as u32) };
        ctx.probe(20, self.chord.map_or(-1.0, |c| c.root as f32));
        ctx.probe(21, self.chord.map_or(0.0, |c| c.kind as f32));
        ctx.probe(24, SWITCHED.iter().position(|a| *a == self.art).unwrap_or(0) as f32);
        ctx.probe(25, if self.vary == usize::MAX { v[P::VARY] } else { self.vary as f32 });
        if self.rest > (rate * 2.0) as u32 {
            // The next note finds its room ready.
            if v[P::ROOM] > 0.0 {
                self.space.keep(&hall(v))
            } else {
                self.space.rest()
            }
            return;
        }

        // The wire.
        let mut x = [0f64; SLICE];
        for i in 0..n {
            x[i] = (coil[i] + piezo * 0.8 * wood[i]) as f64;
        }
        let x = &mut x[..n];
        let tone = v[P::TONE];
        let sum = (l1 + l2).max(1e-3);
        let peak = ((c1.1.ln() * l1 + c2.1.ln() * l2) / sum).exp();
        let q = (c1.2 * l1 + c2.2 * l2) / sum;
        let extra = if self.b.active { 3.0 } else { 0.0 };
        let now = [peak, q, tone, v[P::PRE_BASS] + extra, v[P::PRE_MID], v[P::PRE_AT], v[P::PRE_TREBLE] + extra, piezo];
        if now != self.set_for {
            self.set_for = now;
            let r = rate as f64;
            self.coil.c = amp::pickup(peak.min(rate * 0.45), q * (0.4 + 0.6 * tone), rate);
            self.tone.c = amp::tone_pot(tone, rate);
            self.pre[0].c = Coeffs::low_shelf(75.0, now[3] as f64, r);
            self.pre[1].c = Coeffs::peak(now[5] as f64, now[4] as f64, 0.8, r);
            self.pre[2].c = Coeffs::high_shelf(3200.0, now[6] as f64, r);
        }
        for f in [&mut self.coil, &mut self.tone].into_iter().chain(&mut self.pre) {
            f.process(x);
            f.settle();
        }
        let (a, b, c) = (v[P::OCT_ONE], v[P::OCT_TWO], v[P::OCT_UP]);
        if a + b + c > 0.0 {
            self.octaver.process(x, 1.0, a, b, c);
        }
        if v[P::FOLLOW] > 0.0 {
            let range = v[P::FOLLOW_RANGE];
            let from = if range >= 0.0 { 170.0 } else { 2400.0 };
            self.follower.process(
                x,
                &Follow {
                    touch: v[P::FOLLOW_TOUCH],
                    from,
                    range,
                    sharp: 0.7 * 12f32.powf(v[P::FOLLOW_SHARP]),
                    back: 0.14,
                    band: 0.25,
                    mix: v[P::FOLLOW],
                },
            );
        }
        let di = v[P::DI];
        let (wire, box_) = ((2.0 * di).min(1.0) as f64, (2.0 - 2.0 * di).min(1.0) as f64);
        let mut out = [0f64; SLICE];
        // The amp answers a little later; the wire waits for it.
        let delay = self.amp.latency().min(63);
        for i in 0..n {
            self.late[self.late_at] = x[i];
            out[i] = 0.75 * wire * self.late[(self.late_at + 64 - delay) % 64];
            self.late_at = (self.late_at + 1) % 64;
        }
        if box_ > 0.0 {
            let knobs = Knobs {
                gain: v[P::GAIN],
                bass: v[P::LOWS],
                middle: v[P::MIDDLE],
                treble: v[P::TREBLE],
                presence: v[P::PRESENCE],
                master: v[P::MASTER],
            };
            self.amp.process(x, FIRST_AMP + v.pick(P::AMP), &knobs);
            self.boxes.cab.process(x);
            for i in 0..n {
                out[i] += box_ * x[i];
            }
        }
        let level = db(v[P::LEVEL]);
        let (mut l, mut r) = ([0f64; SLICE], [0f64; SLICE]);
        // Before the first boxes come, the strings are heard as they are.
        if air > 0.0 && self.boxes.order[11] != 0.0 {
            for i in 0..n {
                l[i] = (wood[i] * air) as f64;
            }
            self.boxes.wood.process(&mut l[..n], &mut r[..n]);
        }
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        for i in 0..n {
            a[i] = (out[i] + l[i]) as f32 * level;
            b[i] = (out[i] + r[i]) as f32 * level;
            io.l[i] += a[i];
            io.r[i] += b[i];
        }
        let room = v[P::ROOM];
        if room > 0.0 {
            self.space.process(&mut a[..n], &mut b[..n], &hall(v));
            for i in 0..n {
                io.l[i] += a[i] * room;
                io.r[i] += b[i] * room;
            }
        } else {
            self.space.rest();
        }
    }

    fn receive(&mut self, new: Box<dyn Any + Send>) -> Option<Box<dyn Any + Send>> {
        // Swapped inside its box: the sound must neither ask for memory nor give it back.
        let mut new = new.downcast::<Boxes>().ok()?;
        if new.order[..11] == self.boxes.order[..11] {
            // Only the wood came or went; the cabinet goes on sounding.
            std::mem::swap(&mut self.boxes.wood, &mut new.wood);
            std::mem::swap(&mut self.boxes.order, &mut new.order);
        } else {
            std::mem::swap(&mut self.boxes, &mut *new);
        }
        Some(new)
    }
}
