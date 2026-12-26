//! Lutewright: plucked instruments of the world, with calculated strings, skins and gourds, with
//! the scales they are made for, quarter tones included, and with their ornaments and rhythms.

mod face;
pub mod instruments;
pub mod rolls;
pub mod scales;
mod sounds;

use crate::parts::clock::{Beat, Clock};
use crate::parts::neck::{Finger, NO_KEY, Up};
use crate::parts::noise::Noises;
use crate::parts::string::{Ears, Pluck, Set, Strand};
use crate::parts::wood::{self, Place, Wood};
use instruments::*;
use std::any::Any;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Spec, Unit, Values, params};
use wright_dsp::space::{Room, Space};
use wright_dsp::store::Later;
use wright_dsp::{Rng, db, mix};

const KEYS: &[&str] = &["As built", "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
const SCALE_LIST: &[&str] = &{
    let mut out = [""; scales::NAMES.len() + 1];
    out[0] = "As built";
    let mut i = 0;
    while i < scales::NAMES.len() {
        out[i + 1] = scales::NAMES[i];
        i += 1;
    }
    out
};
const ROLL_LIST: &[&str] = &{
    let mut out = [""; rolls::ROLLS.len()];
    let mut i = 0;
    while i < rolls::ROLLS.len() {
        out[i] = rolls::ROLLS[i].0;
        i += 1;
    }
    out
};
pub const ORNAMENTS: &[&str] =
    &["None", "Grace from below", "Grace from above", "Mordent", "Turn", "Trill", "Slide into it", "Slow swing", "Pressed string"];

params! { P {
    "Instrument" {
        LUTE = Def::pick("lute", "Instrument", instruments::NAMES, 0),
        RING = Def::num("ring", "Ringing", 0.2, 3.0, 1.0, Unit::Percent).curved(Curve::Log),
        AGE = Def::pct("age", "String age", 0.1),
        SIZE = Def::num("size", "Body size", 0.6, 1.7, 1.0, Unit::Percent),
        BRIGHT = Def::both("bright", "Wood", 0.0),
        BUZZ = Def::both("buzz", "Buzz", 0.0),
        PAIRS = Def::cents("pairs", "Pairs apart", 0.0, 30.0, 5.0),
        TARAF = Def::pct("taraf", "Strings below", 0.5),
        TARAF_RING = Def::secs("taraf_ring", "They ring for", 0.3, 12.0, 4.0).curved(Curve::Log)
    }
    "Scale" {
        KEY = Def::pick("key", "Root", KEYS, 0),
        SCALE = Def::pick("scale", "Scale", SCALE_LIST, 0),
        LAYOUT = Def::pick("layout", "Keys", &["All twelve", "White keys climb the scale", "Only notes of the scale"], 0)
    }
    "Right hand" {
        HAND = Def::pick("hand", "Played with", HAND_NAMES, 0),
        PLACE = Def::both("place", "Bridge to neck", 0.0),
        EDGE = Def::both("edge", "Attack", 0.0),
        SCRATCH = Def::pct("scratch", "Scratch", 0.5),
        STRIKE = Def::pct("strike", "Body stroke", 0.5),
        DYNAMICS = Def::num("dynamics", "Dynamics", 0.0, 50.0, 24.0, Unit::Db),
        TREMOLO = Def::pick("tremolo", "Tremolo", &["By key switch", "Long notes", "Every note"], 0),
        TREM_RATE = Def::hz("tremolo_rate", "Its speed", 4.0, 22.0, 12.0),
        HUMAN = Def::pct("human", "Human", 0.3)
    }
    "Left hand" {
        LEGATO = Def::pick("legato", "Tied notes", &["Plucked", "Hammer-on", "Slide"], 1),
        REACH = Def::whole("reach", "Reach", 1.0, 12.0, 3.0),
        GLIDE = Def::secs("glide", "Slide time", 0.02, 1.2, 0.12),
        ORNAMENT = Def::pick("ornament", "Ornament", ORNAMENTS, 0),
        ORN_OFTEN = Def::pct("orn_often", "How often", 0.35),
        ORN_SPEED = Def::hz("orn_speed", "Its speed", 2.0, 20.0, 11.0),
        VIB_DEPTH = Def::cents("vib_depth", "Vibrato", 0.0, 200.0, 45.0),
        VIB_RATE = Def::hz("vib_rate", "Vibrato speed", 1.0, 10.0, 5.4),
        VIB_SELF = Def::pct("vib_self", "By itself", 0.0),
        RELEASE = Def::secs("release", "Release", 0.03, 8.0, 0.12).curved(Curve::Log),
        SWITCHES = Def::pick("switches", "Key switches", &["While held", "Stay", "Off"], 0)
    }
    "Drone" {
        DRONE = Def::pick("drone", "Drone strings", &["Off", "With each note", "On the beat", "In a slow circle"], 0),
        DRONE_LEVEL = Def::db("drone_level", "Drone level", -36.0, 6.0, -8.0),
        DRONE_PACE = Def::pick("drone_pace", "Drone every", &["Two beats", "Beat", "Eighth", "Triplet", "Sixteenth"], 2)
    }
    "Rolls" {
        MODE = Def::pick("mode", "Play", &["Notes", "Rolls"], 0),
        ROLL = Def::pick("roll", "Roll", ROLL_LIST, 0),
        PACE = Def::pick("pace", "Pace", &["Half", "Normal", "Double"], 1),
        SWING = Def::pct("swing", "Swing", 0.0),
        SPREAD = Def::secs("spread", "Strum time", 0.0, 0.2, 0.02),
        ACCENT = Def::pct("accent", "Accents", 0.4),
        HOLD = Def::pick("hold", "Chord lasts", &["While held", "Until the next"], 0),
        START = Def::pick("start", "Begins", &["By itself", "With the song", "With the chord"], 0)
    }
    "Room" {
        MIC = Def::pick("mic", "Microphone", wood::MICS, 0),
        DISTANCE = Def::pct("distance", "Distance", 0.4),
        MIC_WIDTH = Def::pct("mic_width", "Stereo", 0.7),
        ROOM = Def::pct("room", "Room", 0.2),
        ROOM_SIZE = Def::pct("room_size", "Room size", 0.4),
        LEVEL = Def::db("level", "Level", -24.0, 24.0, 0.0)
    }
} }

pub const SPEC: Spec = Spec {
    name: "Lutewright",
    id: "lutewright",
    tagline: "Plucked instruments of the world with calculated strings, their scales, ornaments and rhythms",
    size: (1160.0, 660.0),
    theme: Theme::new(0xf1e4c6, 0xfaf1da, 0x3a2116, 0xb5371f)
        .second(0x1f5f74)
        .glass(0xe6d5ae)
        .dim(0x8a6a4c)
        .line(0xcfb98c)
        .knob(Knob::Wood, 0x7c4524)
        .faces(Face::Sans, Face::Serif)
        .round(3.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, _| Box::new(Player::new(rate)),
    heavy: Some(|order, _, rate| Box::new(build(order, rate)) as Box<dyn Any + Send>),
    face: face::draw,
    ..Spec::BASE
};

fn build(o: &[f32; 12], rate: f32) -> Wood {
    let l = &LUTES[(o[0] as usize).min(LUTES.len() - 1)];
    Wood::new(
        &l.body,
        &Place { size: o[1], bright: o[2], ring: 1.0, mic: o[3] as usize, distance: o[4], width: o[5], seed: o[0] as u32 + 90 },
        rate,
    )
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Art {
    Plain,
    Muted,
    Harmonic,
    Slide,
    Press,
    Trill,
    Grace,
    Tremolo,
    Drones,
    Knock,
}

const SWITCHED: [Art; 10] =
    [Art::Plain, Art::Muted, Art::Harmonic, Art::Slide, Art::Press, Art::Trill, Art::Grace, Art::Tremolo, Art::Drones, Art::Knock];
pub const SWITCH_NAMES: [&str; 10] = ["Plain", "Muted", "Harmonic", "Slide in", "Pressed", "Trill", "Grace", "Tremolo", "Drones", "Knock"];
pub const FIRST_SWITCH: u8 = 12;

#[derive(Clone, Copy, PartialEq, Debug)]
enum State {
    Ring,
    Muted,
    Lifted,
}

/// A figure played around a note: how far away, in semitones, and when the next one comes.
#[derive(Clone, Copy, Default)]
struct Figure {
    steps: [(f32, f32); 5],
    n: usize,
    at: usize,
    left: f32,
    /// Trills go round and round.
    round: bool,
    now: f32,
    swing: f32,
}

struct Course {
    strands: [Strand; 2],
    finger: Finger,
    set: Set,
    state: State,
    art: Art,
    figure: Figure,
    /// Distance of the second string in semitones: 0 or 12.
    second: f32,
    since: f32,
    down: bool,
    age: u32,
}

/// Thin strings under the others, which only answer to what the bridge does.
struct Below {
    lines: [Vec<f32>; 13],
    /// Scale, home and ring that the lengths were made for.
    tuned: (usize, i32, f32),
    at: usize,
    lens: [f32; 13],
    lows: [f32; 13],
    gain: [f32; 13],
    /// How much treble goes through at each turn, and how far the wave is moved by the flat bridge.
    soft: f32,
    jangle: f32,
}

impl Below {
    fn new(rate: f32) -> Self {
        let size = (rate / 55.0) as usize + 8;
        Self {
            lines: std::array::from_fn(|_| vec![0.0; size.next_power_of_two()]),
            tuned: (usize::MAX, 0, 0.0),
            at: 0,
            lens: [100.0; 13],
            lows: [0.0; 13],
            gain: [0.0; 13],
            soft: 1.0 - 0.28f32.powf(48_000.0 / rate),
            jangle: 0.35 * rate / 48_000.0,
        }
    }

    fn process(&mut self, n: usize, x: &[f32], out: &mut [f32], level: f32) {
        let mask = self.lines[0].len() - 1;
        for i in 0..n {
            self.at = (self.at + 1) & mask;
            let mut sum = 0.0;
            for (k, line) in self.lines.iter_mut().enumerate() {
                // The flat bridge makes them jangle.
                let d = self.lens[k] - (self.lows[k] * 40.0).clamp(-1.0, 1.0) * self.jangle;
                let w = d as usize;
                let f = d - w as f32;
                let (a, b) = (line[self.at.wrapping_sub(w) & mask], line[self.at.wrapping_sub(w + 1) & mask]);
                let y = a + (b - a) * f;
                self.lows[k] += (y - self.lows[k]) * self.soft;
                let z = self.lows[k] * self.gain[k] + 0.02 * x[i];
                line[self.at] = if z.abs() < 1e-15 { 0.0 } else { z };
                sum += y;
            }
            out[i] += sum * level;
        }
    }
}

struct Player {
    rate: f32,
    lute: Lute,
    which: usize,
    scale: usize,
    home: i32,
    courses: [Course; 10],
    drones: [Strand; 4],
    drone_at: usize,
    drone_clock: Clock,
    keys: Vec<(u8, u8, f32)>,
    pedal: bool,
    art: Art,
    hand: f32,
    bend: [f32; 16],
    push: [f32; 16],
    wheel: f32,
    phase: f32,
    clock: Clock,
    gather: f32,
    touch: f32,
    running: bool,
    /// Only there while a lute that has them is played.
    below: Later<Below>,
    wood: Wood,
    noises: Noises,
    space: Space,
    rng: Rng,
    rest: u32,
    count: u32,
    /// Slow average of the wave.
    middle: f32,
}

impl Player {
    fn new(rate: f32) -> Self {
        let set = Set { freq: 220.0, low: 1.0, high: 0.5, stiff: 0.0, apart: 0.0, longer: 1.0 };
        let course = |s: u32| Course {
            strands: [Strand::new(rate, 200.0, 200 + s), Strand::new(rate, 200.0, 230 + s)],
            finger: Finger::default(),
            set,
            state: State::Lifted,
            art: Art::Plain,
            figure: Figure::default(),
            second: 0.0,
            since: 9.0,
            down: false,
            age: 0,
        };
        Self {
            rate,
            lute: LUTES[0],
            which: usize::MAX,
            scale: 0,
            home: 60,
            courses: std::array::from_fn(|s| course(s as u32)),
            drones: std::array::from_fn(|s| Strand::new(rate, 200.0, 260 + s as u32)),
            drone_at: 0,
            drone_clock: Clock::default(),
            keys: Vec::with_capacity(128),
            pedal: false,
            art: Art::Plain,
            hand: 3.0,
            bend: [0.0; 16],
            push: [0.0; 16],
            wheel: 0.0,
            phase: 0.0,
            clock: Clock::default(),
            gather: -1.0,
            touch: 0.8,
            running: false,
            below: Later::new(move |_| Below::new(rate)),
            wood: Wood::none(),
            noises: Noises::new(rate, 77),
            space: Space::new(rate),
            rng: Rng::new(55),
            rest: u32::MAX / 2,
            count: 0,
            middle: 0.0,
        }
    }

    fn prepare(&mut self, v: &Values) {
        let which = v.pick(P::LUTE).min(LUTES.len() - 1);
        if which != self.which {
            self.which = which;
            self.lute = LUTES[which];
            for c in &mut self.courses {
                c.finger.held = false;
                c.state = State::Lifted;
            }
        }
        self.scale = match v.pick(P::SCALE) {
            0 => scales::SCALES.iter().position(|s| s.0 == self.lute.scale).unwrap_or(0),
            k => k - 1,
        };
        self.home = match v.pick(P::KEY) {
            0 => self.lute.home,
            k => {
                // The octave next to the usual one.
                let up = (k as i32 - 1 - self.lute.home).rem_euclid(12);
                self.lute.home + if up > 6 { up - 12 } else { up }
            }
        };
    }

    /// Makes room on all strings for their lowest notes, and on the ones of a harp for this key.
    fn room(&mut self, key: u8, v: &Values, ctx: &Ctx) -> bool {
        let (neck, lowest) = (self.neck(), self.hz_of(key, v, ctx));
        let mut all = true;
        for (s, c) in self.courses.iter_mut().enumerate() {
            let open = self.lute.open.get(s).map_or(-1, |o| *o as i32);
            let hz = match (neck, open >= 0) {
                // Keys below the open string are played on it as well.
                (true, true) => ctx.tuning.at(open as f32).min(53.0),
                (true, false) => continue,
                // Long enough for most notes, so that the one before can fade in it undisturbed.
                _ => lowest.min(53.0),
            };
            all &= c.strands.iter_mut().fold(true, |all, x| x.room(hz) && all);
        }
        for (x, up) in self.drones.iter_mut().zip(self.lute.drones).filter(|d| d.1 < 99) {
            all &= x.room(ctx.tuning.at(self.home as f32) * (up as f32 / 12.0).exp2());
        }
        all
    }

    fn neck(&self) -> bool {
        self.lute.open.iter().any(|o| *o >= 0)
    }

    /// What a key sounds, in Hz.
    fn hz_of(&self, key: u8, v: &Values, ctx: &Ctx) -> f32 {
        let layout = v.pick(P::LAYOUT);
        if self.scale == 0 && layout != 1 {
            return ctx.tuning.hz[key as usize & 127];
        }
        let home = ctx.tuning.at(self.home as f32);
        let cents = match layout {
            1 => {
                // The white key C next to the middle is the root.
                let (octave, class) = ((key as i32).div_euclid(12) - 5, key % 12);
                let white = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6][class as usize];
                let n = octave * 7 + white;
                let low = scales::climb(self.scale, n);
                if matches!(class, 1 | 3 | 6 | 8 | 10) { 0.5 * (low + scales::climb(self.scale, n + 1)) } else { low }
            }
            _ => {
                let far = key as i32 - self.home;
                let (step, belongs) = scales::step_near(self.scale, far.rem_euclid(12) as usize);
                let octave = 1200.0 * far.div_euclid(12) as f32;
                if layout == 2 && !belongs {
                    let at = octave + far.rem_euclid(12) as f32 * 100.0;
                    let (a, b) = (scales::neighbour(self.scale, at, false), scales::neighbour(self.scale, at, true));
                    if at - a <= b - at { a } else { b }
                } else {
                    octave + step
                }
            }
        };
        home * (cents / 1200.0).exp2()
    }

    /// Distance to the next step of the scale, in semitones.
    fn next_step(&self, hz: f32, up: bool, ctx: &Ctx) -> f32 {
        let cents = 1200.0 * (hz / ctx.tuning.at(self.home as f32)).log2();
        (scales::neighbour(self.scale, cents, up) - cents) / 100.0
    }

    fn setting(&self, s: usize, hz: f32, k: f32, v: &Values) -> Set {
        let l = &self.lute;
        // Between the low and the high strings, by pitch: a harp has no other measure.
        let t = if self.neck() { s as f32 / 5.0 } else { ((hz / 65.0).log2() / 4.0).clamp(0.0, 1.0) };
        let short = if self.neck() { (hz / k / self.courses[s].finger.open).max(0.5) } else { 1.0 };
        let (ring, age) = (v[P::RING], v[P::AGE]);
        Set {
            freq: hz,
            low: (mix(l.low.0, l.low.1, t) * ring * (1.0 - 0.4 * age) * short.powf(-0.5) * if k > 1.0 { 0.7 } else { 1.0 }).max(0.05),
            high: (mix(l.high.0, l.high.1, t) * ring.sqrt() * 0.2f32.powf(age) * short.powf(-0.25)).max(0.012),
            stiff: l.stiff * mix(1.0, 0.5, t) * 1e-6 * short * short * k * k,
            apart: 0.6,
            longer: 1.3,
        }
    }

    fn string_for(&self, key: u8, hz: f32, ctx: &Ctx) -> usize {
        let mut best = (0, f32::MAX);
        if !self.neck() {
            for (s, c) in self.courses.iter().enumerate() {
                let cost = if c.finger.key == key {
                    -1000.0
                } else {
                    c.strands[0].level * 100.0 + if c.finger.held { 500.0 - self.count.wrapping_sub(c.age).min(400) as f32 } else { 0.0 }
                };
                if cost < best.1 {
                    best = (s, cost);
                }
            }
            return best.0;
        }
        for (s, o) in self.lute.open.iter().enumerate().filter(|x| *x.1 >= 0) {
            let fret = 12.0 * (hz / ctx.tuning.at(*o as f32)).log2();
            let c = &self.courses[s];
            let mut cost = if fret.abs() < 0.3 { 0.5 } else { (fret - self.hand).abs() * 0.8 + 0.2 * fret.max(0.0) };
            if fret < -0.3 || fret > 26.0 {
                cost += 80.0 + fret.abs();
            }
            if c.finger.held {
                cost += if c.finger.key == key { -300.0 } else { 200.0 - 0.1 * self.count.wrapping_sub(c.age).min(400) as f32 };
            }
            if cost < best.1 {
                best = (s, cost);
            }
        }
        best.0
    }

    fn strike(&mut self, key: u8, ch: u8, vel: f32, art: Art, late: f32, v: &Values, ctx: &Ctx) {
        let hz = self.hz_of(key, v, ctx);
        let s = self.string_for(key, hz, ctx);
        let l = self.lute;
        let human = v[P::HUMAN];
        let open = if self.neck() { ctx.tuning.at(l.open[s.min(5)].max(0) as f32) } else { hz };
        self.count += 1;
        let k = if art == Art::Harmonic { 2.0 } else { 1.0 };
        let again = self.courses[s].finger.held && self.courses[s].finger.key == key;
        self.courses[s].finger.open = open;
        let set = self.setting(s, hz, k, v);
        let hand = &HANDS[v.pick(P::HAND).min(HANDS.len() - 1)];
        let vel = (vel * (1.0 - 0.12 * human * self.rng.unit())).clamp(0.02, 1.0);
        let short = if self.neck() { hz / open } else { 1.0 };
        let down = !again || !self.courses[s].down;
        // An up stroke comes from a little further away and is thinner.
        let place = (l.place * 2.4f32.powf(v[P::PLACE]) * short * (1.0 + 0.1 * human * self.rng.both()) * if down { 1.0 } else { 0.88 })
            .clamp(0.03, 0.5);
        let level = 0.5 * db((vel - 1.0) * v[P::DYNAMICS]) * if down { 1.0 } else { 0.85 } * if art == Art::Muted { 1.3 } else { 1.0 };
        let edge = l.edge
            * 0.001
            * hand.1
            * 4f32.powf(-v[P::EDGE])
            * (0.7 + 1.1 * (1.0 - vel).powi(2))
            * if art == Art::Muted { 1.6 } else { 1.0 };
        let pluck = Pluck {
            level,
            place,
            edge,
            angle: if hand.3 < 0.0 { l.angle } else { hand.3 },
            noise: l.noise * hand.2 * v[P::SCRATCH] * 1.6,
            stop: hand.4,
        };
        let buzz = (l.jawari + v[P::BUZZ]).clamp(0.0, 1.0);
        let second = if l.pairs < 0 {
            None
        } else if self.neck() && ((s as i32) - (if l.open[0] >= 0 { 0 } else { 1 })) < l.pairs {
            Some(12.0)
        } else {
            Some(0.0)
        };
        let neck = self.neck();
        let c = &mut self.courses[s];
        c.finger.put(key, ch, 12.0 * short.log2(), hz, vel);
        c.finger.tense = vel * vel * 0.003;
        c.set = set;
        c.state = if art == Art::Muted { State::Muted } else { State::Ring };
        c.art = art;
        c.since = 0.0;
        c.down = down;
        c.age = self.count;
        c.second = second.unwrap_or(-1.0);
        c.figure = Figure::default();
        if art == Art::Slide {
            let from = if neck { -(c.finger.fret.clamp(1.0, 4.0)) } else { -1.0 };
            c.finger.from(from, v[P::GLIDE] * self.rate);
        }
        for (k, x) in c.strands.iter_mut().enumerate() {
            let Some(up) = (if k == 0 { Some(0.0) } else { second }) else {
                continue;
            };
            let f = hz * (up / 12.0f32).exp2();
            x.tune(&Set { freq: f, ..set });
            x.buzz = buzz;
            // The plectrum meets the second string of a pair a moment later.
            let late = late + if k == 1 { 0.0022 * self.rate * (1.0 + human) } else { 0.0 };
            let level = if second.is_some() { 0.72 } else { 1.0 } * if up > 0.0 { 0.7 } else { 1.0 };
            x.pluck(&Pluck { level: pluck.level * level, ..pluck }, late);
        }
        self.rest = 0;
        if self.neck() && short > 1.03 {
            self.hand = mix(self.hand, 12.0 * short.log2(), 0.4);
        }
        let strike = l.strike * v[P::STRIKE] * 2.0;
        if strike > 0.0 && down {
            self.noises.add(0.22 * strike * level, 0.018, 850.0, true);
            self.noises.add(0.10 * strike * level, 0.005, 3800.0, true);
        }
        if !again {
            self.adorn(s, art, v, ctx);
            if v.pick(P::DRONE) == 1 && self.art != Art::Drones {
                self.drone(vel, late + 0.012 * self.rate, v, ctx);
            }
        }
    }

    /// Plans the figure around a new note.
    fn adorn(&mut self, s: usize, art: Art, v: &Values, ctx: &Ctx) {
        let kind = match art {
            Art::Press => 8,
            Art::Trill => 5,
            Art::Grace => 2,
            Art::Plain if self.rng.unit() < v[P::ORN_OFTEN] => v.pick(P::ORNAMENT),
            _ => 0,
        };
        if kind == 0 {
            return;
        }
        let base = self.courses[s].finger.base;
        let (up, down) = (self.next_step(base, true, ctx), self.next_step(base, false, ctx));
        let t = self.rate / v[P::ORN_SPEED];
        let mut f = Figure::default();
        let set: &[(f32, f32)] = match kind {
            1 => &[(down, t), (0.0, 0.0)],
            2 => &[(up, t), (0.0, 0.0)],
            3 => &[(0.0, t), (up, t), (0.0, 0.0)],
            4 => &[(up, t), (0.0, t), (down, t), (0.0, 0.0)],
            5 => &[(0.0, t), (up, t)],
            _ => &[],
        };
        f.round = kind == 5;
        f.n = set.len();
        f.steps[..f.n].copy_from_slice(set);
        if let Some(first) = set.first() {
            f.now = first.0;
            f.left = first.1;
        }
        let glide = v[P::GLIDE] * self.rate;
        let finger = &mut self.courses[s].finger;
        match kind {
            6 => finger.from(down, glide),
            7 => f.swing = up,
            // The hand presses the string behind the bridge after it was plucked.
            8 => {
                finger.base = base;
                finger.fall(up, glide.max(0.08 * self.rate));
            }
            _ => {}
        }
        self.courses[s].figure = f;
    }

    /// The other hand strikes the string without plucking it.
    fn tap(&mut self, s: usize, up: bool, vel: f32, v: &Values) {
        let level = (0.5 * db((vel - 1.0) * v[P::DYNAMICS]) * 0.36).max(self.courses[s].strands[0].level * 0.25);
        let c = &mut self.courses[s];
        let two = c.second >= 0.0;
        for x in c.strands.iter_mut().take(if two { 2 } else { 1 }) {
            x.pluck(
                &Pluck {
                    level: level * if two { 0.7 } else { 1.0 },
                    place: 0.46,
                    edge: if up { 0.0008 } else { 0.0005 },
                    angle: 0.55,
                    noise: 0.01,
                    stop: 0.0,
                },
                0.0,
            );
        }
        self.rest = 0;
    }

    fn tie(&mut self, s: usize, key: u8, vel: f32, slide: bool, v: &Values, ctx: &Ctx) {
        let hz = self.hz_of(key, v, ctx);
        let up = hz > self.courses[s].finger.base;
        let glide = v[P::GLIDE] * self.rate;
        self.courses[s].finger.tie(key, hz, vel, slide.then_some(glide));
        self.courses[s].set = self.setting(s, hz, 1.0, v);
        self.courses[s].art = Art::Plain;
        self.courses[s].figure = Figure::default();
        // The finger rubs along the string, or lands on the neck.
        let level = self.lute.noise.min(0.1) * v[P::SCRATCH];
        if slide {
            self.noises.add(0.35 * level, v[P::GLIDE] + 0.03, 1100.0 + 900.0 * self.rng.unit(), false);
        } else {
            self.tap(s, up, vel, v);
            self.noises.add(0.3 * level * vel, 0.012, 1500.0, true);
        }
        self.hand = mix(self.hand, self.courses[s].finger.fret, 0.4);
    }

    fn let_go(&mut self, s: usize) {
        let c = &mut self.courses[s];
        if c.finger.held {
            c.finger.held = false;
            c.finger.under = [NO_KEY; 4];
            c.state = State::Lifted;
        }
    }

    fn drone(&mut self, vel: f32, late: f32, v: &Values, ctx: &Ctx) {
        let mut wait = late;
        for k in 0..4 {
            if self.lute.drones[k] < 99 {
                self.drone_one(k, vel, wait, v, ctx);
                wait += 0.011 * self.rate;
            }
        }
    }

    fn drone_one(&mut self, k: usize, vel: f32, late: f32, v: &Values, ctx: &Ctx) {
        let l = &self.lute;
        let hz = ctx.tuning.at(self.home as f32) * (l.drones[k] as f32 / 12.0).exp2();
        let t = ((hz / 100.0).log2() / 3.0).clamp(0.0, 1.0);
        let set = Set {
            freq: hz,
            low: mix(l.low.0, l.low.1, t) * v[P::RING],
            high: mix(l.high.0, l.high.1, t) * v[P::RING].sqrt() * 0.2f32.powf(v[P::AGE]),
            stiff: l.stiff * 1e-6,
            apart: 0.8,
            longer: 1.3,
        };
        let x = &mut self.drones[k];
        x.tune(&set);
        x.buzz = (l.jawari + v[P::BUZZ]).clamp(0.0, 1.0);
        let level = 0.5 * db((vel - 1.0) * v[P::DYNAMICS] + v[P::DRONE_LEVEL]) * (1.0 - 0.15 * self.rng.unit());
        x.pluck(
            &Pluck { level, place: (l.place * 1.4).min(0.5), edge: l.edge * 0.0013, angle: l.angle, noise: l.noise * 0.5, stop: 0.6 },
            late,
        );
        self.rest = 0;
    }

    fn on(&mut self, key: u8, ch: u8, vel: f32, v: &Values, ctx: &Ctx) {
        match self.art {
            Art::Knock => {
                self.noises.add(0.5 * vel * vel, 0.05, 170.0 + 6.0 * key as f32, true);
                self.noises.add(0.12 * vel * vel, 0.01, 2100.0, true);
                self.rest = 0;
                return;
            }
            Art::Drones => return self.drone(vel, 0.0, v, ctx),
            _ => {}
        }
        let legato = v.pick(P::LEGATO);
        if legato > 0 && self.neck() && matches!(self.art, Art::Plain | Art::Trill | Art::Grace) {
            let near = (0..6).filter(|s| {
                let c = &self.courses[*s];
                c.finger.held
                    && c.finger.key != key
                    && c.finger.age > 0.05
                    && (c.finger.key as f32 - key as f32).abs() <= v[P::REACH]
                    && key as i32 >= self.lute.open[*s]
            });
            if let Some(s) = near.min_by(|a, b| self.courses[*a].finger.age.total_cmp(&self.courses[*b].finger.age)) {
                self.tie(s, key, vel, legato == 2, v, ctx);
                return;
            }
        }
        let art = if self.art == Art::Plain && v.pick(P::TREMOLO) == 2 { Art::Tremolo } else { self.art };
        self.strike(key, ch, vel, art, 0.0, v, ctx);
    }

    fn off(&mut self, key: u8, v: &Values, ctx: &Ctx) {
        for s in 0..10 {
            match self.courses[s].finger.up(key) {
                Up::Back(k) if !self.pedal => {
                    let vel = self.courses[s].finger.vel * 0.8;
                    self.tie(s, k, vel, v.pick(P::LEGATO) == 2, v, ctx);
                    self.courses[s].finger.came_back();
                }
                Up::Gone if !self.pedal => self.let_go(s),
                _ => {}
            }
        }
    }

    // ----------------------------------------------------------------- rolls

    fn stop(&mut self) {
        self.running = false;
        self.gather = -1.0;
        for s in 0..10 {
            self.let_go(s);
        }
    }

    fn roll(&mut self, n: usize, v: &Values, ctx: &Ctx) {
        if self.gather > 0.0 {
            self.gather -= n as f32;
            if self.gather <= 0.0 {
                self.gather = -1.0;
                if !self.running {
                    self.clock.start(ctx);
                }
                self.running = true;
                // Strings that do not belong to the new chord are lifted.
                for s in 0..10 {
                    let key = self.courses[s].finger.key;
                    if !self.keys.iter().any(|k| key != NO_KEY && key >= k.0 && (key - k.0).is_multiple_of(12)) {
                        self.let_go(s);
                    }
                }
            }
        }
        if !self.running || self.keys.is_empty() {
            return;
        }
        let roll = &rolls::ROLLS[v.pick(P::ROLL).min(rolls::ROLLS.len() - 1)];
        let song = match v.pick(P::START) {
            1 => true,
            2 => false,
            _ => ctx.playing,
        };
        let pace = [0.5, 1.0, 2.0][v.pick(P::PACE).min(2)];
        let long = (roll.1 * roll.2) as i64;
        let t = self.clock.advance(n, &Beat { per: roll.2 as f64, pace, swing: v[P::SWING] as f64, sixteenths: roll.2 >= 4.0, song }, ctx);
        let i = t.step.rem_euclid(long) as usize;
        ctx.probe(23, i as f32);
        if !t.new {
            return;
        }
        let (sign, loud) = rolls::sign(roll.3, i);
        let mut keys = [0u8; 12];
        let n = self.keys.len().min(12);
        for (a, b) in keys.iter_mut().zip(&self.keys) {
            *a = b.0;
        }
        keys[..n].sort_unstable();
        let keys = &keys[..n];
        let human = v[P::HUMAN];
        let vel =
            (self.touch * if loud { 1.0 } else { 1.0 - 0.4 * v[P::ACCENT] } * (1.0 - 0.15 * human * self.rng.unit())).clamp(0.05, 1.0);
        let late = t.late + human * self.rng.unit() * 0.005 * self.rate;
        match sign {
            b'1'..=b'9' => {
                let k = (sign - b'1') as usize;
                let key = keys[k % n] as usize + 12 * (k / n);
                if key < 116 {
                    self.strike(key as u8, 0, vel, Art::Plain, late, v, ctx);
                }
            }
            b'd' | b'u' | b'x' => {
                let art = if sign == b'x' { Art::Muted } else { Art::Plain };
                let gap = v[P::SPREAD] * self.rate / n as f32;
                let most = if self.neck() { n.min(5) } else { n };
                for k in 0..most {
                    let key = if sign == b'u' { keys[n - 1 - k] } else { keys[k] };
                    self.strike(key, 0, vel * if sign == b'u' { 0.85 } else { 1.0 }, art, late + gap * k as f32, v, ctx);
                }
                if sign == b'x' {
                    self.noises.add(0.12 * vel, 0.02, 900.0, true);
                }
            }
            b't' => self.drone(vel, late, v, ctx),
            b'.' => {
                for s in 0..10 {
                    self.let_go(s);
                }
            }
            _ => {}
        }
    }

    fn drones(&mut self, n: usize, v: &Values, ctx: &Ctx) {
        let mode = v.pick(P::DRONE);
        if mode < 2 {
            return;
        }
        if self.keys.is_empty() && !self.pedal {
            self.drone_clock.start(ctx);
            self.drone_at = 0;
            return;
        }
        let per = [0.5, 1.0, 2.0, 3.0, 4.0][v.pick(P::DRONE_PACE).min(4)];
        let song = ctx.playing;
        let t = self.drone_clock.advance(n, &Beat { per, pace: 1.0, swing: 0.0, sixteenths: false, song }, ctx);
        if !t.new {
            return;
        }
        let vel = 0.75 + 0.15 * self.rng.unit();
        if mode == 2 {
            self.drone(vel, t.late, v, ctx);
        } else {
            for _ in 0..4 {
                let k = self.drone_at % 4;
                self.drone_at += 1;
                if self.lute.drones[k] < 99 {
                    self.drone_one(k, vel, t.late, v, ctx);
                    break;
                }
            }
        }
    }
}

/// The room it stands in.
fn hall(v: &Values) -> Room {
    let size = v[P::ROOM_SIZE];
    Room {
        size: 0.12 + 0.9 * size,
        decay: 0.25 * 9f32.powf(size),
        predelay: 0.004 + 0.02 * size,
        damp: 5400.0,
        low: 140.0,
        early: 0.6,
        ..Room::default()
    }
}

impl Engine for Player {
    fn ready(&mut self, e: &Event, v: &Values, ctx: &Ctx) -> bool {
        let Event::On { key, .. } = *e else { return true };
        self.prepare(v);
        self.room(key, v, ctx)
    }

    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        self.prepare(v);
        let rolls = v.pick(P::MODE) == 1;
        match e {
            Event::On { key, ch, vel } => {
                if (FIRST_SWITCH..FIRST_SWITCH + 10).contains(&key) && v.pick(P::SWITCHES) < 2 {
                    self.art = SWITCHED[(key - FIRST_SWITCH) as usize];
                    return;
                }
                self.keys.retain(|k| k.0 != key);
                if self.keys.len() < 64 {
                    self.keys.push((key, ch, vel));
                }
                if rolls {
                    if v.pick(P::HOLD) == 1 && self.gather < 0.0 && self.running {
                        // A new chord takes the place of the one that was left.
                        self.keys.retain(|k| k.0 == key || ctx.shared.is_held(k.0));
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
                if v.pick(P::SWITCHES) == 0 && (FIRST_SWITCH..FIRST_SWITCH + 10).contains(&key) {
                    if self.art == SWITCHED[(key - FIRST_SWITCH) as usize] {
                        self.art = Art::Plain;
                    }
                    return;
                }
                if rolls {
                    let last = self.keys.len() == 1 && self.keys[0].0 == key;
                    if v.pick(P::HOLD) == 0 && !self.pedal {
                        self.keys.retain(|k| k.0 != key);
                        if last {
                            self.stop();
                        }
                    }
                } else {
                    self.keys.retain(|k| k.0 != key);
                    self.off(key, v, ctx);
                }
            }
            Event::Bend { ch, semis } => self.bend[ch as usize & 15] = semis,
            Event::Pressure { ch, value } => self.push[ch as usize & 15] = value,
            Event::Cc { cc: 1, value, .. } => self.wheel = value,
            Event::Cc { cc: 64, value, .. } => {
                let was = std::mem::replace(&mut self.pedal, value >= 0.5);
                if was && !self.pedal {
                    if rolls {
                        if v.pick(P::HOLD) == 0 {
                            self.keys.retain(|k| ctx.shared.is_held(k.0));
                            if self.keys.is_empty() {
                                self.stop();
                            }
                        }
                    } else {
                        for s in 0..10 {
                            if self.courses[s].finger.held && !ctx.shared.is_held(self.courses[s].finger.key) {
                                self.let_go(s);
                            }
                        }
                    }
                }
            }
            Event::Panic => {
                for c in &mut self.courses {
                    c.strands.iter_mut().for_each(Strand::silence);
                    c.finger.held = false;
                    c.state = State::Lifted;
                }
                self.drones.iter_mut().for_each(Strand::silence);
                if let Some(below) = self.below.get() {
                    below.lines.iter_mut().for_each(|l| l.fill(0.0));
                }
                self.keys.clear();
                self.running = false;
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
        self.prepare(v);
        ctx.order([self.which as f32, v[P::SIZE], v[P::BRIGHT], v[P::MIC], v[P::DISTANCE], v[P::MIC_WIDTH], 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        if v.pick(P::MODE) == 1 {
            self.roll(n, v, ctx);
        } else if self.running {
            self.stop();
        }
        self.drones(n, v, ctx);

        let (mut wood, mut none) = ([0f32; SLICE], [0f32; SLICE]);
        self.phase = (self.phase + n as f32 * v[P::VIB_RATE] / rate).fract();
        let wave = (std::f32::consts::TAU * self.phase).sin();
        let release = v[P::RELEASE];
        let ears = Ears { bridge: 1.0, ..Ears::default() };
        let seconds = n as f32 / rate;
        let tremolo = v.pick(P::TREMOLO);
        for s in 0..10 {
            // The figure goes on.
            let f = self.courses[s].figure;
            if f.n > 0 && self.courses[s].finger.held && f.at < f.n {
                let left = f.left - n as f32;
                self.courses[s].figure.left = left;
                if left <= 0.0 && (f.round || f.at + 1 < f.n) {
                    let at = (f.at + 1) % f.n;
                    let (to, time) = f.steps[at];
                    let up = to > f.now;
                    let g = &mut self.courses[s].figure;
                    g.at = at;
                    g.now = to;
                    g.left += time.max(n as f32);
                    if time == 0.0 {
                        g.n = 0;
                    }
                    let vel = self.courses[s].finger.vel * 0.9;
                    self.tap(s, up, vel, v);
                }
            }
            let again = self.courses[s].art == Art::Tremolo
                || (tremolo == 1 && self.courses[s].finger.age > 0.22 && self.courses[s].art == Art::Plain);
            self.courses[s].since += seconds;
            if again && self.courses[s].finger.held && self.courses[s].since > 1.0 / v[P::TREM_RATE] {
                let (key, ch, vel, age, art) = {
                    let c = &self.courses[s];
                    (c.finger.key, c.finger.ch, c.finger.vel.max(0.1), c.finger.age, c.art)
                };
                let under = self.courses[s].finger.under;
                self.strike(key, ch, vel, art, 0.0, v, ctx);
                self.courses[s].finger.age = age;
                self.courses[s].finger.vel = vel;
                self.courses[s].finger.under = under;
            }
            let c = &mut self.courses[s];
            let (low, high) = match c.state {
                State::Ring => (c.set.low, c.set.high),
                State::Muted => (0.16, 0.05),
                State::Lifted => (release.min(c.set.low), (release * 0.6).min(c.set.high)),
            };
            let f = &mut c.finger;
            let ch = f.ch as usize & 15;
            let bend = self.bend[0] + if ch > 0 { self.bend[ch] } else { 0.0 };
            let own = v[P::VIB_SELF] * ((f.age - 0.25) * 1.5).clamp(0.0, 1.0);
            let depth = (self.wheel.max(self.push[ch]) + own).min(1.0) * v[P::VIB_DEPTH] / 100.0;
            let frets = self.lute.frets;
            let swing = if c.figure.swing != 0.0 {
                c.figure.swing * (0.5 - 0.5 * (std::f32::consts::TAU * f.age * v[P::ORN_SPEED] * 0.4).cos())
            } else {
                0.0
            };
            // A pressed or bent string goes up in between the frets as well.
            let smooth = f.is_falling();
            let hz = f.pitch(n, rate, bend + depth * if frets { 0.5 + 0.5 * wave } else { wave } + c.figure.now + swing, frets && !smooth);
            for (k, x) in c.strands.iter_mut().enumerate() {
                if k == 1 && c.second < 0.0 && x.is_quiet() {
                    continue;
                }
                let up = if k == 1 { c.second.max(0.0) / 12.0 + v[P::PAIRS] / 1200.0 } else { 0.0 };
                x.damp(low, high);
                x.pitch((hz * up.exp2()).clamp(24.0, rate * 0.2), n as f32);
                x.process(None, &ears, &mut wood[..n], &mut none[..n]);
            }
            ctx.probe(s, c.strands[0].level);
            ctx.probe(10 + s, c.finger.shown_fret());
            ctx.probe(30 + s, if c.finger.held { c.finger.key as f32 } else { -1.0 });
        }
        for (k, x) in self.drones.iter_mut().enumerate() {
            x.process(None, &ears, &mut wood[..n], &mut none[..n]);
            ctx.probe(40 + k, if self.lute.drones[k] < 99 { x.level } else { -1.0 });
        }
        self.noises.process(&mut wood[..n], &mut none[..n], 0.0);
        let taraf = v[P::TARAF];
        if self.lute.taraf == 0 || taraf <= 0.0 {
            self.below.rest();
        } else if let Some(below) = self.below.need(1) {
            let now = (self.scale, self.home, v[P::TARAF_RING]);
            if now != below.tuned {
                below.tuned = now;
                let home = ctx.tuning.at(self.home as f32);
                for k in 0..13 {
                    let f = home * (scales::climb(self.scale, k as i32) / 1200.0).exp2();
                    // The low-pass in the loop takes time as well.
                    below.lens[k] = (rate / f - (1.0 - below.soft) / below.soft).max(4.0);
                    below.gain[k] = (-6.9 / (f * now.2)).exp();
                }
            }
            let x = wood;
            below.process(n, &x[..n], &mut wood[..n], 0.75 * taraf);
        }
        let loud = wood[..n].iter().fold(0f32, |a, x| a.max(x.abs()));
        self.rest = if loud > 1e-5 { 0 } else { self.rest.saturating_add(n as u32) };
        ctx.probe(20, self.home as f32);
        ctx.probe(26, self.count as f32);
        ctx.probe(21, self.scale as f32);
        ctx.probe(24, SWITCHED.iter().position(|a| *a == self.art).unwrap_or(0) as f32);
        ctx.probe(25, if self.running { 1.0 } else { 0.0 });
        if self.rest > (rate * 2.5) as u32 {
            // The next note finds its room ready.
            if v[P::ROOM] > 0.0 {
                self.space.keep(&hall(v))
            } else {
                self.space.rest()
            }
            return;
        }
        let (mut l, mut r) = ([0f64; SLICE], [0f64; SLICE]);
        for i in 0..n {
            // A flat bridge pushes the wave to one side, and that is not heard.
            self.middle += (wood[i] - self.middle) * (75.0 / rate);
            l[i] = (wood[i] - self.middle) as f64;
            r[i] = l[i];
        }
        self.wood.process(&mut l[..n], &mut r[..n]);
        let level = db(v[P::LEVEL]);
        let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
        for i in 0..n {
            a[i] = l[i] as f32 * level;
            b[i] = r[i] as f32 * level;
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
        let mut new = new.downcast::<Wood>().ok()?;
        std::mem::swap(&mut self.wood, &mut *new);
        Some(new)
    }
}
