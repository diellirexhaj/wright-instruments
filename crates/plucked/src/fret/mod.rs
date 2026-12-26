//! Fretwright: acoustic and electric guitars. Six strings are calculated, a left hand finds the
//! grips for the chords that are played on the keyboard, and a right hand strums or picks them.

use crate::parts::chords;
mod face;
pub mod guitars;
pub mod patterns;
mod sounds;

use crate::parts::amp::{self, Amp, Knobs, Springs};
use crate::parts::cab::{self, Spot};
use crate::parts::string::{Ears, Pluck, Set, Strand};
use crate::parts::wood::{self, Place, Wood};
use chords::{Chord, Grip};
use guitars::*;
use std::any::Any;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::common::C;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::convolver::Convolver;
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::space::{Room, Space};
use wright_dsp::store::is_live;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, db, mix, span};

/// Guitar amps; the kinds for bass stand behind them in the same list.
const AMPS: &[&str] = &["American clean", "Tweed", "British chime", "British crunch", "High gain"];
const CABS: &[&str] = &["Combo, one 12", "Combo, two 12", "Stack, four 12", "Small, one 8"];
const CAB_MICS: &[&str] = &["Dynamic", "Large dynamic", "Wide dynamic", "Ribbon", "Condenser", "Measuring"];

params! { P {
    "Guitar" {
        GUITAR = Def::pick("guitar", "Guitar", GUITAR_NAMES, 0),
        STRINGS_ = Def::pick("strings", "Strings", STRING_NAMES, 0),
        AGE = Def::pct("age", "String age", 0.15),
        SIZE = Def::num("size", "Body size", 0.6, 1.6, 1.0, Unit::Percent),
        BRIGHT = Def::both("bright", "Wood", 0.0),
        RING = Def::num("ring", "Ringing", 0.3, 2.5, 1.0, Unit::Percent).curved(Curve::Log),
        ACTION = Def::pct("action", "Fret buzz", 0.0),
        SYMPATHY = Def::pct("sympathy", "Sympathy", 0.4),
        TUNING = Def::pick("tuning", "Tuning", TUNING_NAMES, 0),
        CAPO = Def::whole("capo", "Capo", 0.0, 12.0, 0.0),
        DETUNE = Def::pct("detune", "Out of tune", 0.12)
    }
    "Right hand" {
        HAND = Def::pick("hand", "Played with", HAND_NAMES, 0),
        PLACE = Def::both("place", "Bridge to neck", 0.0),
        EDGE = Def::both("edge", "Attack", 0.0),
        ANGLE = Def::both("angle", "Angle", 0.0),
        SCRATCH = Def::pct("scratch", "Pick noise", 0.4),
        PALM = Def::pct("palm", "Palm", 0.5),
        DYNAMICS = Def::num("dynamics", "Dynamics", 0.0, 50.0, 26.0, Unit::Db),
        PICK_SPEED = Def::hz("pick_speed", "Tremolo speed", 3.0, 20.0, 11.0)
    }
    "Left hand" {
        VIB_DEPTH = Def::cents("vib_depth", "Vibrato", 0.0, 120.0, 40.0),
        VIB_RATE = Def::hz("vib_rate", "Its speed", 2.0, 9.0, 5.2),
        VIB_SELF = Def::pct("vib_self", "By itself", 0.0),
        LEGATO = Def::pick("legato", "Tied notes", &["Picked", "Hammer-on", "Slide"], 1),
        REACH = Def::whole("reach", "Reach", 1.0, 12.0, 2.0),
        GLIDE = Def::secs("glide", "Slide time", 0.02, 0.8, 0.12),
        BENDS = Def::pick("bends", "Bend wheel", &["Bends", "Slides"], 0),
        SQUEAK = Def::pct("squeak", "Squeaks", 0.25),
        LIFT = Def::pct("lift", "Finger noise", 0.25),
        RELEASE = Def::secs("release", "Release", 0.03, 2.0, 0.09).curved(Curve::Log)
    }
    "Playing" {
        MODE = Def::pick("mode", "Play", &["Single notes", "Chords", "Patterns"], 0),
        AUTO = Def::switch("auto", "Strum each chord", true),
        HOLD = Def::pick("hold", "Chord lasts", &["While held", "Until the next"], 0),
        STYLE = Def::pick("style", "Grips", chords::STYLES, 0),
        POSITION = Def::whole("position", "From fret", 0.0, 12.0, 0.0),
        ROOT_BASS = Def::switch("root_bass", "Root in the bass", false),
        SWITCHES = Def::pick("switches", "Key switches", &["While held", "Stay", "Off"], 0),
        FROM = Def::pick("from", "Played from", &["A keyboard", "A guitar, strings on channels 1 to 6", "A guitar, strings on channels 6 to 1"], 0)
    }
    "Strumming" {
        SPREAD = Def::secs("spread", "Strum time", 0.0, 0.25, 0.03),
        STROKE_TOUCH = Def::pct("stroke_touch", "Faster when loud", 0.5),
        UP_LEVEL = Def::pct("up_level", "Up strokes", 0.7),
        HUMAN = Def::pct("human", "Human", 0.35),
        ACCENT = Def::pct("accent", "Accents", 0.5),
        GROOVE = Def::pick("groove", "Pattern", patterns::NAMES, 1),
        VARY = Def::pick("vary", "Variation", patterns::VARIATIONS, 0),
        PACE = Def::pick("pace", "Pace", &["Half", "Normal", "Double"], 1),
        SWING = Def::pct("swing", "Swing", 0.0),
        SWING_ON = Def::pick("swing_on", "Swing on", &["Eighths", "Sixteenths"], 0),
        STEPS = Def::whole("steps", "Steps", 1.0, 32.0, 16.0),
        GRID = Def::pick("grid", "Grid", &["Sixteenths", "Triplets", "Eighths"], 0),
        START = Def::pick("start", "Begins", &["By itself", "With the song", "With the chord"], 0)
    }
    "Microphones" {
        MIC = Def::pick("mic", "Microphone", wood::MICS, 0),
        DISTANCE = Def::pct("distance", "Distance", 0.4),
        MIC_WIDTH = Def::pct("mic_width", "Stereo", 0.7),
        ROOM = Def::pct("room", "Room", 0.18),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.35)
    }
    "Pickups" {
        ROUTE = Def::pick("route", "You hear", &["As built", "Microphones", "Pickup", "Pickup and amp", "Both"], 0),
        COIL = Def::pick("coil", "Pickups", COIL_NAMES, 0),
        SELECTOR = Def::pick("selector", "Selector", SWITCH, 0),
        TONE = Def::pct("tone", "Tone", 0.9),
        BLEND = Def::pct("blend", "Mics or amp", 0.5)
    }
    "Amplifier" {
        AMP = Def::pick("amp", "Amp", AMPS, 0),
        GAIN = Def::pct("gain", "Gain", 0.4),
        BASS = Def::pct("bass", "Bass", 0.45),
        MIDDLE = Def::pct("middle", "Middle", 0.5),
        TREBLE = Def::pct("treble", "Treble", 0.55),
        PRESENCE = Def::pct("presence", "Presence", 0.4),
        MASTER = Def::pct("master", "Master", 0.45),
        CAB = Def::pick("cab", "Loudspeaker", CABS, 0),
        CAB_MIC = Def::pick("cab_mic", "Its microphone", CAB_MICS, 0),
        CAB_OFF = Def::pct("cab_off", "Off the centre", 0.35),
        CAB_FAR = Def::pct("cab_far", "Away", 0.15),
        SPRING = Def::pct("spring", "Springs", 0.15),
        BOOST = Def::pct("boost", "Boost", 0.0),
        WAH_KIND = Def::pick("wah_kind", "Wah", &["Off", "Pedal", "Follows the touch"], 0),
        WAH = Def::pct("wah", "Wah place", 0.5)
    }
    "End" {
        LEVEL = Def::db("level", "Level", -24.0, 24.0, 0.0)
    }
} }

/// Tables with one number for every string: their name, what the window calls them, and their range.
/// The last one is in semitones, so that any tuning can be made.
pub const EACH: [(&str, &str, f32, f32); 4] = [
    ("each_level", "Loudness", -18.0, 6.0),
    ("each_ring", "How long it rings", -1.0, 1.0),
    ("each_tone", "Brightness", -1.0, 1.0),
    ("each_pitch", "Tuned up or down", -12.0, 12.0),
];

pub const SPEC: Spec = Spec {
    name: "Fretwright",
    id: "fretwright",
    tagline: "Acoustic and electric guitars with calculated strings, and two hands that know how to play them",
    size: (1160.0, 640.0),
    theme: Theme::new(0x1c1109, 0x2c1b10, 0xf6e7cd, 0xf0a63c)
        .second(0xd4532b)
        .glass(0x140b06)
        .dim(0xb99f80)
        .line(0x5a3c24)
        .knob(Knob::Wood, 0x3a2012)
        .faces(Face::Sans, Face::Serif)
        .round(7.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Guitarist::new(rate)),
    heavy: Some(|order, _, rate| Box::new(build(order, rate)) as Box<dyn Any + Send>),
    face: face::draw,
    channels: true,
    ..Spec::BASE
};

/// What the helper thread makes: the body and the loudspeaker.
struct Boxes {
    wood: Wood,
    cab: Convolver,
    /// What it was made for. The last number says whether the wood is there.
    order: [f32; 12],
}

/// No boxes have been built yet.
const NOTHING: [f32; 12] = [f32::NAN; 12];

fn build(o: &[f32; 12], rate: f32) -> Boxes {
    let g = &GUITARS[(o[0] as usize).min(GUITARS.len() - 1)];
    let place = Place { size: o[1], bright: o[2], ring: o[3], mic: o[4] as usize, distance: o[5], width: o[6], seed: o[0] as u32 + 1 };
    let spot = Spot { mic: o[8] as usize, off: o[9] as f64, far: o[10] as f64, horn: 0.0 };
    Boxes {
        wood: if o[11] > 0.0 { Wood::new(&g.body, &place, rate) } else { Wood::none() },
        cab: Convolver::new(&cab::response(&cab::GUITAR[(o[7] as usize).min(CABS.len() - 1)], &spot, rate)),
        order: *o,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Art {
    Open,
    Palm,
    Dead,
    Harmonic,
    Pinch,
    SlideIn,
    Fall,
    Tremolo,
    Tap,
}

/// The keys below the guitar in the mode for single notes.
const SWITCHED_ARTS: [Art; 9] =
    [Art::Open, Art::Palm, Art::Dead, Art::Harmonic, Art::Pinch, Art::SlideIn, Art::Fall, Art::Tremolo, Art::Tap];
pub const SWITCH_NAMES: [&str; 11] =
    ["Ringing", "Palm muted", "Dead note", "Harmonic", "Pinched", "Slide in", "Fall off", "Tremolo", "Tapped", "Knock", "Scrape"];
pub const FIRST_SWITCH: u8 = 24;
pub const STRUM_KEYS: u8 = 72;

/// What holds a string back.
#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Ring,
    Palm,
    Dead,
    /// The finger has let go.
    Lifted,
    /// Open and free to answer the others.
    Idle,
}

const NO_KEY: u8 = 255;

struct Course {
    strands: [Strand; 2],
    /// Frequency of the open string with the capo.
    open: f32,
    /// The lowest one it has room for.
    lowest: f32,
    /// The note without bends.
    base: f32,
    fret: i32,
    key: u8,
    ch: u8,
    /// Keys that wait below the one that sounds.
    under: [u8; 4],
    held: bool,
    art: Art,
    state: State,
    set: Set,
    vel: f32,
    age: f32,
    /// Semitones away from the note while a finger slides, and how fast that goes away.
    slide: f32,
    slide_step: f32,
    offset: f32,
    tense: f32,
    again: f32,
    down: bool,
}

#[derive(Clone, Copy)]
struct Plan {
    /// Samples from now; negative is free.
    wait: f32,
    string: usize,
    /// The key that is played, or [`NO_KEY`] for a string of the grip.
    key: u8,
    ch: u8,
    fret: i32,
    vel: f32,
    art: Art,
    up: bool,
}

#[derive(Clone, Copy, Default)]
struct Noise {
    level: f32,
    t: f32,
    len: f32,
    from: f32,
    to: f32,
    q: f32,
    filter: Svf,
}

struct Guitarist {
    rate: f32,
    g: Guitar,
    st: Strings,
    courses: [Course; 6],
    plans: [Plan; 64],
    /// Keys that are down, in the order in which they came: key, channel, strength.
    keys: Vec<(u8, u8, f32)>,
    pedal: bool,
    art: Art,
    hand: f32,
    bend: [f32; 16],
    push: [f32; 16],
    wheel: f32,
    phase: f32,
    // Chords
    chord: Option<Chord>,
    grip: Grip,
    gather: f32,
    touch: f32,
    vary: usize,
    vary_from: usize,
    paused: bool,
    origin: f64,
    last: i64,
    fresh: bool,
    strokes: [u8; patterns::STEPS],
    /// What is set for every string alone, from the lowest: see [`EACH`].
    each: [[f32; 6]; 4],
    seen: u32,
    // Sound
    boxes: Boxes,
    /// Whether anybody listens to the wood, or did since it was silent.
    air: bool,
    noises: [Noise; 4],
    next_noise: usize,
    rng: Rng,
    coil: Biquad,
    coil_for: (usize, f32),
    tone: Biquad,
    hump: Biquad,
    boost_for: f32,
    wah: Svf,
    wah_at: f32,
    follow: f32,
    amp: Amp,
    springs: Springs,
    space: Space,
    rest: u32,
    stroke_seen: f32,
}

impl Guitarist {
    fn new(rate: f32) -> Self {
        let course = |s: u32| Course {
            strands: [Strand::new(rate, 200.0, s * 2 + 1), Strand::new(rate, 200.0, s * 2 + 2)],
            open: 110.0,
            lowest: 110.0,
            base: 110.0,
            fret: 0,
            key: NO_KEY,
            ch: 0,
            under: [NO_KEY; 4],
            held: false,
            art: Art::Open,
            state: State::Lifted,
            set: Set { freq: 110.0, low: 1.0, high: 0.5, stiff: 0.0, apart: 0.0, longer: 1.0 },
            vel: 0.0,
            age: 0.0,
            slide: 0.0,
            slide_step: 0.0,
            offset: 0.0,
            tense: 0.0,
            again: 0.0,
            down: true,
        };
        Self {
            rate,
            g: GUITARS[0],
            st: STRINGS[0],
            courses: std::array::from_fn(|s| course(s as u32)),
            plans: [Plan { wait: -1.0, string: 0, key: NO_KEY, ch: 0, fret: 0, vel: 0.0, art: Art::Open, up: false }; 64],
            keys: Vec::with_capacity(128),
            pedal: false,
            art: Art::Open,
            hand: 2.0,
            bend: [0.0; 16],
            push: [0.0; 16],
            wheel: 0.0,
            phase: 0.0,
            chord: None,
            grip: [0; 6],
            gather: -1.0,
            touch: 0.0,
            vary: usize::MAX,
            vary_from: 0,
            paused: false,
            origin: 0.0,
            last: i64::MIN,
            fresh: false,
            strokes: default_strokes(),
            each: [[0.0; 6]; 4],
            seen: 0,
            boxes: Boxes { wood: Wood::none(), cab: Convolver::new(&[1.0]), order: NOTHING },
            air: true,
            noises: Default::default(),
            next_noise: 0,
            rng: Rng::new(11),
            coil: Biquad::new(Coeffs::UNITY),
            coil_for: (99, 0.0),
            tone: Biquad::new(Coeffs::UNITY),
            hump: Biquad::new(Coeffs::UNITY),
            boost_for: -1.0,
            wah: Svf::default(),
            wah_at: 700.0,
            follow: 0.0,
            amp: Amp::new(rate),
            springs: Springs::new(rate),
            space: Space::new(rate),
            rest: u32::MAX / 2,
            stroke_seen: 0.0,
        }
    }

    fn open_notes(&self, v: &Values) -> [i32; 6] {
        let notes = TUNINGS[v.pick(P::TUNING).min(TUNINGS.len() - 1)].1.map(|n| n + self.g.pitch + v[P::CAPO] as i32);
        std::array::from_fn(|s| notes[s] + self.each[3][s].round() as i32)
    }

    fn prepare(&mut self, v: &Values, ctx: &Ctx) {
        self.g = GUITARS[v.pick(P::GUITAR).min(GUITARS.len() - 1)];
        let st = v.pick(P::STRINGS_);
        self.st = STRINGS[if st == 0 { self.g.strings } else { st - 1 }.min(STRINGS.len() - 1)];
        let open = self.open_notes(v);
        // A tied note stays on its string and may be a whole reach below the one that sounds, also
        // below the open string. What the string did before has to be there by then.
        let down = if v[P::LEGATO] > 0.0 { (-v[P::REACH].max(0.0) / 12.0).exp2() } else { 1.0 };
        for (s, c) in self.courses.iter_mut().enumerate() {
            c.open = ctx.tuning.at(open[s] as f32);
            c.lowest = c.open.min(c.base) * down;
            c.strands.iter_mut().for_each(|x| _ = x.room(c.lowest));
        }
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen {
            let mut table = [0f32; patterns::STEPS];
            for (t, s) in table.iter_mut().zip(default_strokes()) {
                *t = s as f32;
            }
            let mut each = [[0f32; 6]; 4];
            let all = EACH.iter().zip(&mut each).all(|(e, to)| ctx.shared.copy(e.0, to));
            if all && ctx.shared.copy("strokes", &mut table) {
                self.seen = changed;
                for (to, (e, from)) in self.each.iter_mut().zip(EACH.iter().zip(each)) {
                    *to = from.map(|x| if x.is_finite() { x.clamp(e.2, e.3) } else { 0.0 });
                }
                self.strokes = table.map(|x| (x.max(0.0) as usize).min(patterns::SIGNS.len() - 1) as u8);
            }
        }
        if v.pick(P::VARY) != self.vary_from {
            self.vary_from = v.pick(P::VARY);
            self.vary = usize::MAX;
        }
    }

    fn noise(&mut self, level: f32, seconds: f32, from: f32, to: f32, q: f32) {
        if level > 1e-4 {
            self.noises[self.next_noise] = Noise { level, t: 0.0, len: seconds * self.rate, from, to, q, filter: Svf::default() };
            self.next_noise = (self.next_noise + 1) % self.noises.len();
            self.rest = 0;
        }
    }

    fn plan(&mut self, p: Plan) {
        if let Some(slot) = self.plans.iter_mut().find(|q| q.wait < 0.0) {
            *slot = Plan { wait: p.wait.max(0.0), ..p };
        }
    }

    // ----------------------------------------------------------------- one string

    /// How the string behaves for a note at `hz` that sounds as partial `k` of the stopped string.
    fn setting(&self, s: usize, hz: f32, k: f32, v: &Values) -> Set {
        let (st, g, t) = (&self.st, &self.g, s as f32 / 5.0);
        let open = self.courses[s].open;
        let short = (hz / k / open).max(0.25);
        let age = v[P::AGE];
        let ring = g.sustain * if k > 1.0 { 0.75 } else { 1.0 };
        let wound = s < st.wound;
        let (own_ring, own_tone) = (3f32.powf(self.each[1][s]), 4f32.powf(self.each[2][s]));
        let stiff = if wound { mix(st.stiff.0, st.stiff.0 * 0.55, s as f32 / 4.0) } else { st.stiff.1 * if s == 5 { 0.6 } else { 1.0 } };
        Set {
            freq: hz,
            low: (mix(st.low.0, st.low.1, t) * (1.0 - 0.45 * age) * ring * own_ring * short.powf(-0.45)).max(0.05),
            high: (mix(st.high.0, st.high.1, t) * 0.16f32.powf(age) * (ring * own_ring).sqrt() * own_tone * short.powf(-0.2)).max(0.012),
            stiff: stiff * 1e-6 * short * short * k * k,
            apart: 0.35 + 0.9 * (hz / 330.0).min(2.0),
            longer: if g.electric { 1.15 } else { 1.7 },
        }
    }

    fn strike(&mut self, p: &Plan, v: &Values, ctx: &Ctx) {
        let s = p.string;
        let open = self.open_notes(v)[s];
        let (hz, fret) = if p.key == NO_KEY {
            let f = self.grip[s].max(0) as i32;
            (ctx.tuning.at((open + f) as f32), f)
        } else {
            (ctx.tuning.hz[p.key as usize & 127], p.fret)
        };
        let hand = &HANDS[match v.pick(P::HAND) {
            0 => self.g.hand,
            h => h - 1,
        }
        .min(HANDS.len() - 1)];
        // Harmonics are higher partials of a longer string.
        let (hz, k) = match p.art {
            Art::Harmonic => (hz, 2.0),
            Art::Pinch => {
                if hz < 330.0 {
                    (hz * 4.0, 4.0)
                } else if hz < 700.0 {
                    (hz * 3.0, 3.0)
                } else {
                    (hz * 2.0, 2.0)
                }
            }
            _ => (hz, 1.0),
        };
        let set = self.setting(s, hz, k, v);
        let human = v[P::HUMAN];
        let vel = (p.vel * (1.0 - 0.12 * human * self.rng.unit())).clamp(0.01, 1.0);
        let (kind, gain, soft) = match p.art {
            Art::Palm => (State::Palm, 1.25, 1.7),
            // Six damped strings at once are a scratch, not a crack.
            Art::Dead => (State::Dead, 0.45, 2.0),
            Art::Harmonic => (State::Ring, 0.75, 1.0),
            Art::Pinch => (State::Ring, 0.55, 0.5),
            Art::Tap => (State::Ring, 0.5, 2.5),
            _ => (State::Ring, 1.0, 1.0),
        };
        let level =
            0.55 * gain * db((vel - 1.0) * v[P::DYNAMICS]) * if p.up { mix(0.55, 1.0, v[P::UP_LEVEL]) } else { 1.0 } * db(self.each[0][s]);
        let short = hz / self.courses[s].open;
        let place =
            (self.g.place * 2.2f32.powf(v[P::PLACE]) * (1.0 + 0.1 * human * self.rng.both()) * if p.up { 1.08 } else { 1.0 } * short
                / if k > 1.0 { k * 0.55 } else { 1.0 })
            .clamp(0.025, 0.5);
        let thick = if s < self.st.wound { 1.25 } else { 1.0 };
        let edge = hand.1
            * 0.001
            * self.st.soft
            * thick
            * soft
            * 4f32.powf(-v[P::EDGE] - 0.6 * self.each[2][s])
            * (0.75 + 1.3 * (1.0 - vel).powi(2));
        let pluck = Pluck {
            level,
            place,
            edge,
            angle: (hand.3 + 0.35 * v[P::ANGLE]).clamp(0.05, 0.95),
            noise: hand.2 * v[P::SCRATCH] * 2.2 * if p.art == Art::Tap { 0.2 } else { 1.0 },
            stop: hand.4,
        };
        let twelve = self.g.twelve;
        let detune = v[P::DETUNE];
        // Every string is a little off in its own way.
        let off = [0.3, -0.6, 0.5, -0.2, 0.8, -0.5][s] * detune * 9.0;
        let c = &mut self.courses[s];
        let hz = set.freq * (off / 1200.0).exp2();
        c.base = hz;
        c.set = Set { freq: hz, ..set };
        c.fret = fret;
        c.key = p.key;
        c.ch = p.ch;
        c.under = [NO_KEY; 4];
        c.held = true;
        c.art = p.art;
        c.state = kind;
        c.vel = vel;
        c.age = 0.0;
        c.down = !p.up;
        c.slide = 0.0;
        c.slide_step = 0.0;
        c.offset = 0.0;
        if p.art == Art::SlideIn {
            c.slide = -(fret.clamp(1, 4) as f32);
            c.slide_step = -c.slide / (v[P::GLIDE] * self.rate);
            c.offset = c.slide;
        }
        c.tense = vel * vel * mix(0.0042, 0.0016, s as f32 / 5.0) * if p.art == Art::Dead { 0.0 } else { 1.0 };
        c.again = 0.0;
        let hz_now = hz * (c.offset / 12.0).exp2();
        for (n, strand) in c.strands.iter_mut().enumerate().take(1 + twelve as usize) {
            // The lower four pairs are an octave apart, the upper two the same.
            let up = if n == 1 && s < 4 { 2.0 } else { 1.0 };
            let beat = if n == 1 { ((3.0 + 8.0 * detune) / 1200.0).exp2() } else { 1.0 };
            strand.tune(&Set { freq: hz_now * up * beat, stiff: set.stiff * if up > 1.0 { 0.5 } else { 1.0 }, ..set });
            strand.frets = if v[P::ACTION] > 0.02 { mix(0.9, 0.16, v[P::ACTION].sqrt()) } else { 0.0 };
            strand.pluck(&Pluck { level: level * if n == 1 { 0.7 } else { 1.0 }, ..pluck }, p.wait + n as f32 * 0.0025 * self.rate);
        }
        self.rest = 0;
        if p.key != NO_KEY && fret > 0 {
            self.hand = mix(self.hand, fret as f32, 0.5);
        }
        if kind == State::Dead {
            self.noise(0.05 * level, 0.03, 900.0, 500.0, 0.7);
        }
    }

    /// Seconds of ringing that the state of a string allows.
    fn damping(&self, c: &Course, s: usize, v: &Values) -> (f32, f32) {
        let palm = v[P::PALM];
        match c.state {
            State::Ring | State::Idle => (c.set.low, c.set.high),
            State::Palm => {
                let low = mix(1.5, 0.12, palm) * mix(1.15, 0.7, s as f32 / 5.0);
                (low.min(c.set.low), (low * mix(0.35, 0.16, palm)).min(c.set.high))
            }
            State::Dead => (0.045, 0.022),
            State::Lifted => (v[P::RELEASE], v[P::RELEASE] * 0.6),
        }
    }

    fn let_go(&mut self, s: usize, v: &Values) {
        let c = &mut self.courses[s];
        if !c.held {
            return;
        }
        c.held = false;
        c.age = 0.0;
        c.under = [NO_KEY; 4];
        let loud = c.strands[0].level;
        if matches!(c.state, State::Ring | State::Palm) {
            c.state = State::Lifted;
        }
        if loud > 1e-3 && c.fret > 0 {
            let level = 0.05 * v[P::LIFT] * loud.sqrt();
            self.noise(level, 0.018, 1100.0, 700.0, 0.8);
        }
    }

    // ----------------------------------------------------------------- single notes

    /// Finds the string for a note: near the hand, and not one that is busy.
    fn string_for(&self, key: u8, v: &Values) -> (usize, i32) {
        let open = self.open_notes(v);
        let mut best = (0, 0, f32::MAX);
        for (s, o) in open.iter().enumerate() {
            let fret = key as i32 - o;
            if fret < 0 && s > 0 {
                continue;
            }
            let c = &self.courses[s];
            let mut cost = (fret as f32 - self.hand).abs() * 0.7 + fret.max(0) as f32 * 0.25;
            if fret == 0 {
                cost = 1.5;
            }
            if !(0..=22).contains(&fret) {
                cost += 60.0 + fret.abs() as f32;
            }
            if c.held {
                cost += 200.0 - 20.0 * c.age.min(5.0);
            } else if c.strands[0].level > 0.01 {
                cost += 2.0;
            }
            if c.key == key {
                cost -= 250.0;
            }
            if cost < best.2 {
                best = (s, fret, cost);
            }
        }
        (best.0, best.1)
    }

    fn solo_on(&mut self, key: u8, ch: u8, vel: f32, v: &Values, ctx: &Ctx) {
        let reach = v[P::REACH];
        let legato = v.pick(P::LEGATO);
        let hz = ctx.tuning.hz[key as usize & 127];
        let from = v.pick(P::FROM);
        if from > 0 && ch < 6 {
            // A guitar with a pickup for every string says itself which one is played.
            let s = if from == 1 { 5 - ch as usize } else { ch as usize };
            let fret = key as i32 - self.open_notes(v)[s];
            if (0..=24).contains(&fret) {
                self.plan(Plan { wait: 0.0, string: s, key, ch, fret, vel, art: self.art, up: false });
                return;
            }
        }
        if legato > 0 && matches!(self.art, Art::Open | Art::Tap | Art::Palm) {
            let near = (0..6).filter(|s| {
                let c = &self.courses[*s];
                c.held
                    && c.key != NO_KEY
                    && c.key != key
                    && c.age > 0.06
                    && (c.key as f32 - key as f32).abs() <= reach
                    && matches!(c.art, Art::Open | Art::Tap | Art::Palm | Art::SlideIn)
            });
            if let Some(s) = near.min_by(|a, b| self.courses[*a].age.total_cmp(&self.courses[*b].age)) {
                self.tie(s, key, hz, vel, legato == 2, v);
                return;
            }
        }
        let (s, fret) = self.string_for(key, v);
        let jump = (fret - self.courses[s].fret).unsigned_abs();
        if self.courses[s].strands[0].level > 1e-3 && s < self.st.wound && jump > 2 && fret > 0 {
            self.squeak(jump as f32, v);
        }
        self.plan(Plan { wait: 0.0, string: s, key, ch, fret, vel, art: self.art, up: !self.courses[s].down && self.art == Art::Tremolo });
    }

    /// Goes on to another note on the same string without picking it.
    fn tie(&mut self, s: usize, key: u8, hz: f32, vel: f32, slide: bool, v: &Values) {
        let rate = self.rate;
        let c = &mut self.courses[s];
        if key > c.key || slide {
            c.under.rotate_right(1);
            c.under[0] = c.key;
        } else {
            c.under = [NO_KEY; 4];
            c.under[0] = c.key;
        }
        let semis = key as f32 - c.key as f32;
        let (up, was) = (semis > 0.0, c.strands[0].level);
        c.fret += semis as i32;
        c.key = key;
        c.base = hz;
        c.age = 0.0;
        c.art = Art::Open;
        let fresh = self.setting(s, hz, 1.0, v);
        let c = &mut self.courses[s];
        c.set = fresh;
        if slide {
            c.slide = -semis;
            c.slide_step = semis / (v[P::GLIDE] * rate);
            c.offset = c.slide;
            let far = semis.abs();
            self.squeak(far, v);
        } else {
            c.slide = 0.0;
            c.offset = 0.0;
            // The finger strikes the fret or snaps off the string.
            let level = 0.55 * db((vel - 1.0) * v[P::DYNAMICS]) * if up { 0.34 } else { 0.42 };
            let pluck = Pluck {
                level: level.max(was * 0.25),
                place: if up { 0.5 } else { 0.42 },
                edge: if up { 0.0011 } else { 0.0006 },
                angle: 0.6,
                noise: 0.01,
                stop: 0.0,
            };
            for strand in c.strands.iter_mut().take(1 + self.g.twelve as usize) {
                strand.pluck(&pluck, 0.0);
            }
            let click = 0.03 * v[P::LIFT] * vel;
            self.noise(click, 0.012, 1600.0, 900.0, 0.8);
        }
        self.hand = mix(self.hand, self.courses[s].fret as f32, 0.5);
        self.rest = 0;
    }

    fn solo_off(&mut self, key: u8, v: &Values, ctx: &Ctx) {
        for p in &mut self.plans {
            if p.wait > 0.0 && p.key == key {
                p.wait = -1.0;
            }
        }
        for s in 0..6 {
            let c = &mut self.courses[s];
            if let Some(k) = c.under.iter().position(|u| *u == key) {
                c.under.copy_within(k + 1.., k);
                c.under[3] = NO_KEY;
            }
            if c.held && c.key == key {
                let back = c.under[0];
                if back != NO_KEY && !self.pedal {
                    let rest = [c.under[1], c.under[2], c.under[3], NO_KEY];
                    let vel = c.vel * 0.8;
                    self.tie(s, back, ctx.tuning.hz[back as usize & 127], vel, v.pick(P::LEGATO) == 2, v);
                    self.courses[s].under = rest;
                } else if !self.pedal {
                    self.let_go(s, v);
                }
            }
        }
    }

    fn squeak(&mut self, frets: f32, v: &Values) {
        let chance = v[P::SQUEAK];
        if self.rng.unit() < 0.3 + chance {
            let level = 0.10 * chance * self.st.squeak * (0.4 + 0.15 * frets.min(5.0)) * (0.5 + self.rng.unit());
            let top = 1500.0 + 1500.0 * self.rng.unit();
            let to = top * (1.1 + 0.3 * self.rng.unit());
            self.noise(level, 0.05 + 0.014 * frets.min(8.0), top * 0.7, to, 5.0);
        }
    }

    // ----------------------------------------------------------------- chords

    /// The chord keys have settled: reads them and moves the left hand.
    fn new_chord(&mut self, v: &Values, ctx: &Ctx) {
        let mut held = [0u8; 16];
        let mut n = 0;
        for (k, ..) in &self.keys {
            if is_chord_key(*k) && n < 16 {
                held[n] = *k;
                n += 1;
            }
        }
        held[..n].sort_unstable();
        let Some(chord) = chords::read(&held[..n]) else {
            return;
        };
        let open = self.open_notes(v);
        let style = v.pick(P::STYLE);
        let grip = if style == 5 {
            chords::as_played(&held[..n], &open)
        } else {
            chords::grip(&chord, &open, v[P::POSITION] as i32, style, v.on(P::ROOT_BASS))
        };
        let before = self.grip;
        let first = self.chord.is_none();
        self.chord = Some(chord);
        self.grip = grip;
        let mut way = 0f32;
        for s in 0..6 {
            if grip[s] != before[s] || first {
                if before[s] > 0 && grip[s] > 0 && s < self.st.wound {
                    way = way.max((grip[s] - before[s]).unsigned_abs() as f32);
                }
                self.let_go(s, v);
            }
        }
        if way > 0.0 {
            self.squeak(way, v);
        }
        match v.pick(P::MODE) {
            1 if v.on(P::AUTO) => self.strum(false, Art::Open, self.touch, 0.0, v),
            2 => {
                if first {
                    self.origin = ctx.beat;
                    self.last = i64::MIN;
                }
                self.fresh = true;
            }
            _ => {}
        }
    }

    fn no_chord(&mut self, v: &Values) {
        self.chord = None;
        self.gather = -1.0;
        self.mute(v);
    }

    fn mute(&mut self, v: &Values) {
        for p in &mut self.plans {
            p.wait = -1.0;
        }
        for s in 0..6 {
            self.let_go(s, v);
        }
    }

    fn one(&mut self, s: usize, art: Art, vel: f32, after: f32) {
        self.plan(Plan { wait: after, string: s, key: NO_KEY, ch: 0, fret: 0, vel, art, up: false });
    }

    fn strum(&mut self, up: bool, art: Art, vel: f32, after: f32, v: &Values) {
        let faster = 2f32.powf(-1.6 * v[P::STROKE_TOUCH] * (vel - 0.5));
        let total = v[P::SPREAD] * self.rate * faster * if up { 0.8 } else { 1.0 };
        let human = v[P::HUMAN];
        // Up strokes seldom reach the bass strings.
        let most = if up { 3 + (vel * 2.4 + self.rng.unit()) as usize } else { 6 };
        let mut n = 0;
        let late = human * self.rng.unit() * 0.006 * self.rate;
        for i in 0..6 {
            let s = if up { 5 - i } else { i };
            if (self.grip[s] < 0 && art != Art::Dead) || n >= most {
                continue;
            }
            let t = n as f32 / 5.0;
            let wait = after + late + total * t * (1.1 - 0.1 * t) + human * self.rng.unit() * 0.0018 * self.rate;
            let vel = (vel * (1.0 - 0.25 * human * self.rng.unit())).max(0.02);
            self.plan(Plan { wait, string: s, key: NO_KEY, ch: 0, fret: 0, vel, art, up });
            n += 1;
        }
        self.stroke_seen = if up { -1.0 } else { 1.0 };
        if art == Art::Dead {
            self.noise(0.05 * vel, 0.05, 1500.0, 700.0, 0.6);
        }
    }

    /// Strings of the grip from the lowest to the highest.
    fn played(&self) -> ([usize; 6], usize) {
        let mut out = [0; 6];
        let mut n = 0;
        for s in 0..6 {
            if self.grip[s] >= 0 {
                out[n] = s;
                n += 1;
            }
        }
        (out, n)
    }

    fn other_bass(&self, v: &Values) -> usize {
        let (all, n) = self.played();
        let open = self.open_notes(v);
        let fifth = self.chord.map_or(7, |c| (c.root as i32 + 7) % 12);
        all[1.min(n.saturating_sub(1))..n.min(4)]
            .iter()
            .copied()
            .find(|s| (open[*s] + self.grip[*s] as i32) % 12 == fifth)
            .unwrap_or(all[1.min(n.saturating_sub(1))])
    }

    /// One sign of a pattern.
    fn stroke(&mut self, sign: u8, vel: f32, after: f32, v: &Values) {
        let (all, n) = self.played();
        let soft = vel * (1.0 - 0.55 * v[P::ACCENT]);
        let from_top = |k: usize| all[n.saturating_sub(k).max(1.min(n.saturating_sub(1)))];
        let bass = all[0];
        match sign {
            b'D' => self.strum(false, Art::Open, vel, after, v),
            b'd' => self.strum(false, Art::Open, soft, after, v),
            b'U' => self.strum(true, Art::Open, vel, after, v),
            b'u' => self.strum(true, Art::Open, soft, after, v),
            b'M' => self.strum(false, Art::Palm, vel, after, v),
            b'm' => self.strum(false, Art::Palm, soft, after, v),
            b'n' => self.strum(true, Art::Palm, soft, after, v),
            b'X' => self.strum(false, Art::Dead, vel, after, v),
            b'x' => self.strum(true, Art::Dead, soft, after, v),
            _ if n == 0 => {}
            b'B' => self.one(bass, Art::Open, vel, after),
            b'A' => self.one(self.other_bass(v), Art::Open, vel * 0.92, after),
            b'1'..=b'4' => self.one(from_top((sign - b'0') as usize), Art::Open, soft, after),
            b'q' | b'w' | b'e' => {
                self.one(bass, Art::Open, vel, after);
                self.one(
                    from_top(match sign {
                        b'q' => 1,
                        b'w' => 2,
                        _ => 3,
                    }),
                    Art::Open,
                    soft,
                    after + 0.002 * self.rate,
                );
            }
            b'c' | b'C' => {
                for (i, k) in [3, 2, 1].into_iter().enumerate() {
                    if n > k {
                        self.one(from_top(k), Art::Open, if sign == b'C' { vel } else { soft }, after + i as f32 * 0.003 * self.rate);
                    }
                }
                if sign == b'C' {
                    self.one(bass, Art::Open, vel, after);
                }
            }
            b'S' => self.mute(v),
            _ => {}
        }
    }

    /// The keys above (or far below) the chords.
    fn right_hand(&mut self, k: u8, vel: f32, v: &Values) {
        if v.pick(P::MODE) == 2 {
            match k {
                0 | 2 | 4 | 5 | 7 | 9 | 11 => self.vary = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6][k as usize],
                12 => self.vary = 0,
                1 => self.mute(v),
                3 => self.strum(false, Art::Dead, vel, 0.0, v),
                6 => self.strum(false, Art::Open, vel, 0.0, v),
                8 => self.strum(false, Art::Palm, vel, 0.0, v),
                _ => {
                    self.paused = true;
                    self.mute(v);
                }
            }
            return;
        }
        match k {
            0 => self.strum(false, Art::Open, vel, 0.0, v),
            1 => self.strum(false, Art::Palm, vel, 0.0, v),
            2 => self.strum(true, Art::Open, vel, 0.0, v),
            3 => self.one(self.other_bass(v), Art::Open, vel, 0.0),
            4 | 5 | 7 | 9 | 11 | 12 => {
                let s = match k {
                    4 => 0,
                    5 => 1,
                    7 => 2,
                    9 => 3,
                    11 => 4,
                    _ => 5,
                };
                if self.grip[s] >= 0 {
                    self.one(s, Art::Open, vel, 0.0);
                }
            }
            6 => self.strum(false, Art::Dead, vel, 0.0, v),
            8 => self.strum(true, Art::Dead, vel, 0.0, v),
            _ => self.mute(v),
        }
    }

    // ----------------------------------------------------------------- patterns

    fn pattern(&mut self, n: usize, v: &Values, ctx: &Ctx) {
        if self.chord.is_none() || self.paused {
            return;
        }
        let pace = [0.5, 1.0, 2.0][v.pick(P::PACE).min(2)];
        let own = self.strokes;
        let groove = v.pick(P::GROOVE);
        let (signs, beats): (&[u8], f32) = if groove == 0 {
            let n = (v[P::STEPS] as usize).clamp(1, patterns::STEPS);
            (&own[..n], n as f32 / [4.0, 3.0, 2.0][v.pick(P::GRID).min(2)])
        } else {
            patterns::steps(groove - 1)
        };
        let len = signs.len() as i64;
        let per = len as f64 / beats as f64;
        let per_sample = ctx.beats_per_sample() * pace;
        let song = match v.pick(P::START) {
            1 => true,
            2 => false,
            _ => ctx.playing,
        };
        let from = if song { ctx.beat } else { ctx.beat - self.origin } * pace;
        let to = from + n as f64 * per_sample;
        // Swing makes the first half of a beat longer than the second.
        let unit = if v.pick(P::SWING_ON) == 1 { 0.5 } else { 1.0 };
        let even = (per - 3.0).abs() < 0.1;
        let r = if even { 0.5 } else { 0.5 + 0.25 * v[P::SWING] as f64 };
        let straight = |p: f64| {
            let (b, f) = ((p / unit).floor(), (p / unit).rem_euclid(1.0));
            (b + if f < r { 0.5 * f / r } else { 0.5 + 0.5 * (f - r) / (1.0 - r) }) * unit
        };
        let swung = |p: f64| {
            let (b, f) = ((p / unit).floor(), (p / unit).rem_euclid(1.0));
            (b + if f < 0.5 { 2.0 * f * r } else { r + 2.0 * (f - 0.5) * (1.0 - r) }) * unit
        };
        let now = (straight(to) * per).ceil() as i64 - 1;
        let sign = |i: i64| {
            let k = i.rem_euclid(len) as usize;
            let s = if groove == 0 { patterns::SIGNS[signs[k] as usize] } else { signs[k] };
            let how = if self.vary == usize::MAX { v.pick(P::VARY) } else { self.vary };
            patterns::vary(s, k, len as usize, beats, how)
        };
        let onset = |i: i64| swung(i as f64 / per);
        ctx.probe(23, now.rem_euclid(len) as f32);
        let vel = self.touch;
        if now != self.last {
            let at = onset(now);
            if now == self.last.wrapping_add(1) || at >= from - 1e-9 {
                let late = ((at - from) / per_sample).clamp(0.0, n as f64) as f32;
                self.stroke(sign(now), vel, late, v);
                self.fresh = false;
            }
            self.last = now;
        } else if self.fresh {
            // A chord that comes a little late still gets the stroke it was meant for.
            if (from - onset(now)) * per < 0.45 && !matches!(sign(now), b'.' | b'S') {
                self.stroke(sign(now), vel, 0.0, v);
            }
        }
        if self.fresh && now == self.last {
            self.fresh = false;
        }
    }
}

fn default_strokes() -> [u8; patterns::STEPS] {
    let mut out = [0; patterns::STEPS];
    for (o, c) in out.iter_mut().zip(b"D...D.u...u.D.u.D...D.u...u.D.u.") {
        *o = patterns::SIGNS.iter().position(|s| s == c).unwrap_or(0) as u8;
    }
    out
}

fn is_chord_key(k: u8) -> bool {
    (37..STRUM_KEYS).contains(&k)
}

/// The room it stands in.
fn hall(v: &Values) -> Room {
    let size = v[P::ROOM_SIZE];
    Room {
        size: 0.12 + 0.9 * size,
        decay: 0.25 * 9f32.powf(size),
        predelay: 0.004 + 0.02 * size,
        damp: 5200.0,
        low: 140.0,
        early: 0.6,
        ..Room::default()
    }
}

impl Engine for Guitarist {
    fn ready(&mut self, e: &Event, v: &Values, ctx: &Ctx) -> bool {
        if !matches!(e, Event::On { .. }) {
            return true;
        }
        self.prepare(v, ctx);
        let wood = !self.air || self.boxes.order[11] > 0.0 || !is_live();
        // Every string asks, also when one before it has to wait.
        self.courses.iter_mut().flat_map(|c| c.strands.iter_mut().map(|x| x.room(c.lowest))).fold(wood, |all, x| all & x)
    }

    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        self.prepare(v, ctx);
        let solo = v.pick(P::MODE) == 0;
        // Whether every channel bends for itself.
        let guitar = solo && v.pick(P::FROM) > 0;
        let each = guitar || v.on(DEFS.len() + C::MPE as usize);
        match e {
            Event::On { key, ch, vel } => {
                let switches = v.pick(P::SWITCHES);
                if solo && switches < 2 && (FIRST_SWITCH..FIRST_SWITCH + 11).contains(&key) {
                    let k = (key - FIRST_SWITCH) as usize;
                    match SWITCHED_ARTS.get(k) {
                        Some(Art::Fall) => {
                            for c in self.courses.iter_mut().filter(|c| c.held) {
                                c.slide_step = -9.0 / (0.45 * self.rate);
                                c.art = Art::Fall;
                            }
                        }
                        Some(a) => self.art = *a,
                        None if k == 9 => self.noise(0.9 * vel, 0.05, 130.0, 95.0, 1.2),
                        None => self.noise(0.25 * vel, 0.5, 700.0, 3200.0, 3.0),
                    }
                    return;
                }
                if !solo && (STRUM_KEYS..=STRUM_KEYS + 12).contains(&key) {
                    self.right_hand(key - STRUM_KEYS, vel, v);
                } else if !solo && (24..=36).contains(&key) {
                    self.right_hand(key - 24, vel, v);
                } else if !solo && is_chord_key(key) {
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
                    self.solo_on(key, ch, vel, v, ctx);
                }
            }
            Event::Off { key, .. } => {
                if solo && v.pick(P::SWITCHES) == 0 && (FIRST_SWITCH..FIRST_SWITCH + 9).contains(&key) {
                    if self.art == SWITCHED_ARTS[(key - FIRST_SWITCH) as usize] {
                        self.art = Art::Open;
                    }
                    return;
                }
                if !solo && (key == STRUM_KEYS + 10 || key == 34) {
                    self.paused = false;
                }
                if !solo && is_chord_key(key) {
                    let before = self.keys.len();
                    self.keys.retain(|k| k.0 != key);
                    if before > 0 && self.keys.is_empty() && v.pick(P::HOLD) == 0 && !self.pedal {
                        if self.gather > 0.0 {
                            // The key was only touched; the chord is still played.
                            self.keys.push((key, 0, self.touch));
                            self.new_chord(v, ctx);
                            self.keys.clear();
                            self.gather = -1.0;
                        } else {
                            self.no_chord(v);
                        }
                    }
                } else {
                    self.solo_off(key, v, ctx);
                }
                // A key that was pressed in the other mode must not hang.
                self.keys.retain(|k| k.0 != key);
            }
            Event::Bend { ch, semis } => self.bend[if each { ch as usize & 15 } else { 0 }] = semis,
            Event::Pressure { ch, value } => self.push[ch as usize & 15] = value,
            Event::Cc { cc: 1, value, .. } => self.wheel = value,
            Event::Cc { cc: 64, value, .. } => {
                let was = std::mem::replace(&mut self.pedal, value >= 0.5);
                if was && !self.pedal {
                    if solo {
                        for s in 0..6 {
                            let c = &self.courses[s];
                            if c.held && c.key != NO_KEY && !ctx.shared.is_held(c.key) {
                                self.let_go(s, v);
                            }
                        }
                    } else if self.keys.is_empty() && v.pick(P::HOLD) == 0 {
                        self.no_chord(v);
                    }
                }
            }
            Event::Panic => {
                for c in &mut self.courses {
                    c.strands.iter_mut().for_each(Strand::silence);
                    c.held = false;
                    c.state = State::Lifted;
                }
                self.plans.iter_mut().for_each(|p| p.wait = -1.0);
                self.keys.clear();
                self.chord = None;
                self.pedal = false;
                self.paused = false;
                self.art = Art::Open;
                self.space.clear();
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        self.prepare(v, ctx);
        let electric = self.g.electric;
        let route = match v.pick(P::ROUTE) {
            0 if electric => 3,
            0 => 1,
            r => r,
        };
        let blend = v[P::BLEND];
        let (mics, wire) = match route {
            1 => (1.0, 0.0),
            2 | 3 => (0.0, 1.0),
            _ => ((2.0 - 2.0 * blend).min(1.0), (2.0 * blend).min(1.0)),
        };
        self.air = mics > 0.0 || (self.air && self.rest < rate as u32);
        ctx.order([
            v[P::GUITAR],
            v[P::SIZE],
            v[P::BRIGHT],
            v[P::RING],
            v[P::MIC],
            v[P::DISTANCE],
            v[P::MIC_WIDTH],
            v[P::CAB],
            v[P::CAB_MIC],
            v[P::CAB_OFF],
            v[P::CAB_FAR],
            self.air as u8 as f32,
        ]);
        let mode = v.pick(P::MODE);
        if mode == 0 && self.chord.is_some() {
            self.no_chord(v);
        }
        if self.gather > 0.0 {
            self.gather -= n as f32;
            if self.gather <= 0.0 {
                self.gather = -1.0;
                self.new_chord(v, ctx);
            }
        }
        if mode == 2 {
            self.pattern(n, v, ctx);
        }
        for i in 0..self.plans.len() {
            let p = self.plans[i];
            if p.wait >= 0.0 {
                if p.wait < n as f32 {
                    self.plans[i].wait = -1.0;
                    self.strike(&p, v, ctx);
                } else {
                    self.plans[i].wait -= n as f32;
                }
            }
        }

        // The strings.
        let kind = match v.pick(P::COIL) {
            0 => self.g.coil,
            c => c - 1,
        }
        .min(COILS.len() - 1);
        let piezo = kind == 7;
        let (_, peak, q, gain, wide, bark) = COILS[kind];
        let chosen = SWITCHED[v.pick(P::SELECTOR).min(6)];
        let mut coils = [(0.0, 0.0); 4];
        if !piezo && route != 1 {
            for k in 0..3 {
                coils[k] = (COIL_PLACES[k], chosen[k] * gain);
            }
            if wide > 0.0 && chosen.iter().filter(|c| **c != 0.0).count() == 1 {
                let k = chosen.iter().position(|c| *c != 0.0).unwrap_or(0);
                coils = [
                    (COIL_PLACES[k] + wide * 0.5, 0.5 * gain * chosen[k]),
                    (COIL_PLACES[k] - wide * 0.5, 0.5 * gain * chosen[k]),
                    (0.0, 0.0),
                    (0.0, 0.0),
                ];
            }
        }
        let (mut wood, mut coil) = ([0f32; SLICE], [0f32; SLICE]);
        self.phase = (self.phase + n as f32 * v[P::VIB_RATE] / rate).fract();
        let wave = 0.5 - 0.5 * (std::f32::consts::TAU * self.phase).cos();
        let smooth = 1.0 - (-(n as f32) / (0.004 * rate)).exp();
        let seconds = n as f32 / rate;
        let steel = v.pick(P::GUITAR) == 20;
        let guitar = v.pick(P::MODE) == 0 && v.pick(P::FROM) > 0;
        let sympathy = v[P::SYMPATHY];
        let twelve = 1 + self.g.twelve as usize;
        let mut again = [false; 6];
        for pass in 0..2 {
            for s in 0..6 {
                let idle = self.courses[s].state == State::Idle;
                if idle != (pass == 1) {
                    continue;
                }
                let (low, high) = self.damping(&self.courses[s], s, v);
                let bent = v.pick(P::BENDS) == 1;
                let c = &mut self.courses[s];
                c.age += seconds;
                c.tense *= 1.0 - seconds / 0.11;
                if c.slide_step != 0.0 {
                    let to = if c.art == Art::Fall { -9.0 } else { 0.0 };
                    c.slide += c.slide_step * n as f32;
                    if (to - c.slide) * c.slide_step <= 0.0 {
                        c.slide = to;
                        c.slide_step = 0.0;
                        if c.art == Art::Fall {
                            c.state = State::Lifted;
                        }
                    }
                }
                let wheel = if guitar {
                    self.bend[c.ch as usize & 15]
                } else {
                    self.bend[0] + if c.ch > 0 { self.bend[c.ch as usize & 15] } else { 0.0 }
                };
                let (steps, free) = if bent { (wheel, 0.0) } else { (0.0, wheel) };
                let to = c.slide + steps;
                // Between frets there is nothing, unless a steel bar lies on the strings.
                c.offset += (if steel { to } else { to.round() } - c.offset) * smooth;
                let own = v[P::VIB_SELF] * span(c.age, 0.25, 0.9, 0.0, 1.0);
                let depth = (self.wheel.max(self.push[c.ch as usize & 15]) + own).min(1.0) * v[P::VIB_DEPTH] / 100.0;
                let shaken = depth * if steel { 2.0 * wave - 1.0 } else { wave };
                if !idle {
                    let hz = c.base * ((c.offset + free + shaken) / 12.0).exp2() * (1.0 + c.tense);
                    for (k, strand) in c.strands.iter_mut().enumerate().take(twelve) {
                        let up = if k == 1 && s < 4 { 2.0 } else { 1.0 };
                        let beat = if k == 1 { ((3.0 + 8.0 * v[P::DETUNE]) / 1200.0).exp2() } else { 1.0 };
                        strand.damp(low, high);
                        strand.pitch((hz * up * beat).clamp(30.0, rate * 0.2), n as f32);
                    }
                    if c.art == Art::Tremolo && c.held && c.age > 1.0 / v[P::PICK_SPEED] {
                        again[s] = true;
                    }
                    if !c.held && c.state == State::Lifted && mode == 0 && sympathy > 0.0 && c.age > v[P::RELEASE] * 1.2 + 0.05 {
                        // Nobody touches it any more: it swings with the others.
                        c.state = State::Idle;
                        c.fret = 0;
                        c.key = NO_KEY;
                        let open = c.open;
                        let set = self.setting(s, open, 1.0, v);
                        let c = &mut self.courses[s];
                        c.set = set;
                        c.base = open;
                        c.strands[0].silence();
                        c.strands[0].tune(&set);
                        continue;
                    }
                }
                let c = &mut self.courses[s];
                let short = c.strands[0].set.freq / c.open;
                let ears = Ears { bridge: 1.0, coils: coils.map(|(p, g)| (p * short, g)), bark };
                if idle {
                    if sympathy > 0.0 && self.rest < rate as u32 * 4 {
                        let shake: [f32; SLICE] = std::array::from_fn(|i| wood[i] * sympathy * 0.004);
                        c.strands[0].process(Some(&shake[..n]), &ears, &mut wood[..n], &mut coil[..n]);
                    }
                } else {
                    for (k, strand) in c.strands.iter_mut().enumerate().take(twelve) {
                        let up = if k == 1 && s < 4 { 2.0 } else { 1.0 };
                        strand.process(None, &Ears { coils: ears.coils.map(|(p, g)| (p * up, g)), ..ears }, &mut wood[..n], &mut coil[..n]);
                    }
                }
                ctx.probe(s, c.strands[0].level.max(c.strands[1].level));
                ctx.probe(6 + s, c.fret as f32 + c.offset);
                ctx.probe(12 + s, if c.held { 1.0 } else { 0.0 });
            }
        }
        for s in 0..6 {
            if again[s] {
                let c = &self.courses[s];
                self.plan(Plan {
                    wait: 0.0,
                    string: s,
                    key: c.key,
                    ch: c.ch,
                    fret: c.fret,
                    vel: c.vel.max(0.1),
                    art: Art::Tremolo,
                    up: c.down,
                });
            }
        }
        for m in &mut self.noises {
            if m.level > 0.0 {
                let t = m.t / m.len;
                let tune = Tune::q(mix(m.from, m.to, t), m.q, rate);
                // Knocks start at once, squeaks swell.
                let hit = m.q < 2.0;
                for w in wood[..n].iter_mut() {
                    let t = m.t / m.len;
                    let e = if hit { (-5.0 * t).exp() * (m.t * 0.02).min(1.0) } else { (std::f32::consts::PI * t.min(1.0)).sin() };
                    *w += m.filter.tick(self.rng.both(), &tune).band * e * m.level * if hit { 3.0 } else { 1.6 };
                    m.t += 1.0;
                }
                if m.t >= m.len {
                    m.level = 0.0;
                }
            }
        }
        let loud = wood[..n].iter().chain(&coil[..n]).fold(0f32, |a, x| a.max(x.abs()));
        self.rest = if loud > 1e-5 { 0 } else { self.rest.saturating_add(n as u32) };
        ctx.probe(20, self.chord.map_or(-1.0, |c| c.root as f32));
        ctx.probe(21, self.chord.map_or(0.0, |c| c.kind as f32));
        ctx.probe(22, self.chord.map_or(0.0, |c| c.bass as f32));
        for s in 0..6 {
            ctx.probe(30 + s, self.grip[s] as f32);
        }
        ctx.probe(24, SWITCHED_ARTS.iter().position(|a| *a == self.art).unwrap_or(0) as f32);
        ctx.probe(25, if self.vary == usize::MAX { v[P::VARY] } else { self.vary as f32 });
        if self.stroke_seen != 0.0 {
            ctx.shared.probe[26].set(self.stroke_seen);
            ctx.shared.probe[27].set(ctx.shared.probe[27].get() + 1.0);
            self.stroke_seen = 0.0;
        }
        if self.rest > (rate * 2.5) as u32 {
            // The next note finds its room ready.
            if v[P::ROOM] > 0.0 {
                self.space.keep(&hall(v))
            } else {
                self.space.rest()
            }
            return;
        }

        // Wood and microphones.
        let level = db(v[P::LEVEL]);
        let (mut l, mut r) = ([0f64; SLICE], [0f64; SLICE]);
        // Before the first boxes come, the strings are heard as they are.
        if mics > 0.0 && self.boxes.order[11] != 0.0 {
            for i in 0..n {
                l[i] = (wood[i] * mics) as f64;
            }
            self.boxes.wood.process(&mut l[..n], &mut r[..n]);
        }
        // The wire from the pickup.
        if wire > 0.0 {
            let mut x = [0f64; SLICE];
            for i in 0..n {
                x[i] = (if piezo { wood[i] * 0.9 } else { coil[i] }) as f64;
            }
            let x = &mut x[..n];
            let tone = v[P::TONE];
            if self.coil_for != (kind, tone) {
                self.coil_for = (kind, tone);
                self.coil.c =
                    if piezo { Coeffs::peak(1900.0, 6.0, 0.9, rate as f64) } else { amp::pickup(peak, q * (0.35 + 0.65 * tone), rate) };
                self.tone.c = amp::tone_pot(tone, rate);
            }
            self.coil.process(x);
            self.tone.process(x);
            self.coil.settle();
            self.tone.settle();
            self.wah(x, v);
            if route == 2 {
                for i in 0..n {
                    l[i] += x[i] * 0.8;
                    r[i] += x[i] * 0.8;
                }
            } else {
                let boost = v[P::BOOST];
                if boost > 0.0 {
                    if boost != self.boost_for {
                        self.boost_for = boost;
                        self.hump.c = Coeffs::peak(780.0, 7.0 * boost as f64, 0.6, rate as f64).scaled(db(16.0 * boost) as f64);
                    }
                    self.hump.process(x);
                    self.hump.settle();
                }
                let knobs = Knobs {
                    gain: v[P::GAIN],
                    bass: v[P::BASS],
                    middle: v[P::MIDDLE],
                    treble: v[P::TREBLE],
                    presence: v[P::PRESENCE],
                    master: v[P::MASTER],
                };
                self.amp.process(x, v.pick(P::AMP), &knobs);
                self.boxes.cab.process(x);
                let spring = v[P::SPRING];
                // An amp turned down is quiet. Half of that is given back, so that clean sounds can keep up.
                let back = 0.5 * db(10.0 * (1.0 - v[P::GAIN]).powi(2)) as f64;
                for i in 0..n {
                    x[i] *= back;
                    let dry = x[i] * wire as f64;
                    let (a, b) = if spring > 0.0 { self.springs.tick(x[i] as f32) } else { (0.0, 0.0) };
                    let wet = 1.1 * (spring * wire) as f64;
                    l[i] += dry + a as f64 * wet;
                    r[i] += dry + b as f64 * wet;
                }
                self.springs.settle();
            }
        }
        let room = v[P::ROOM];
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        for i in 0..n {
            a[i] = l[i] as f32 * level;
            b[i] = r[i] as f32 * level;
            io.l[i] += a[i];
            io.r[i] += b[i];
        }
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

impl Guitarist {
    fn wah(&mut self, x: &mut [f64], v: &Values) {
        let kind = v.pick(P::WAH_KIND);
        if kind == 0 {
            return;
        }
        let place = v[P::WAH];
        let level = x.iter().fold(0f64, |a, x| a.max(x.abs())) as f32;
        let k = x.len() as f32 / self.rate;
        self.follow += (level - self.follow) * if level > self.follow { (k / 0.004).min(1.0) } else { (k / 0.16).min(1.0) };
        let to = if kind == 1 { place } else { (self.follow * mix(0.5, 5.0, place)).min(1.0) };
        let to = 380.0 * 6.2f32.powf(to);
        self.wah_at += (to - self.wah_at) * (k / 0.012).min(1.0);
        let tune = Tune::q(self.wah_at, 3.6, self.rate);
        for x in x.iter_mut() {
            let o = self.wah.tick(*x as f32, &tune);
            *x = (2.6 * o.band + 0.35 * o.low) as f64;
        }
        self.wah.settle();
    }
}
