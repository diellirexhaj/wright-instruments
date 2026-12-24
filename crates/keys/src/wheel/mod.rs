//! Wheelwright: organs with drawbars. Ninety-one wheels turn all the time, the keys only connect
//! them. Behind them stand the scanner, the valves, two pedals, a spring and a turning speaker.

mod face;
pub mod sounds;
#[cfg(test)]
mod tests;
mod trims;
pub mod wheels;

use crate::parts::amp::{self, Amp, CABINETS};
use crate::parts::pedals::{DIRTS, Dirt, WAHS, Wah};
use crate::parts::rotary::{KINDS, Rotary, Spin};
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;
use wheels::{BUSES, Build, TICK, WHEELS, Wheels};
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::delay::{Line, Smear};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, db, mix, span};

pub const MODELS: &[&str] = &["Tonewheels", "Red combo", "Grey combo", "House organ"];
pub const VIBS: &[&str] = &["V1", "V2", "V3", "C1", "C2", "C3"];
pub const PLAYS: &[&str] = &["All upper", "Split", "MIDI channels"];
pub const TABS: &[&str] = &["Flute", "Oboe", "Trumpet", "Strings", "Kinura"];
/// The keys at the left end of a manual that call up registrations.
pub const SETS: &[&str] = &["Drawbars", "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];

const fn bar(id: &'static str, name: &'static str, default: f32) -> Def {
    Def::whole(id, name, 0.0, 8.0, default)
}

params! { P {
    "Upper manual" {
        U1 = bar("u1", "16'", 8.0), U2 = bar("u2", "5 1/3'", 8.0), U3 = bar("u3", "8'", 8.0), U4 = bar("u4", "4'", 0.0), U5 = bar("u5", "2 2/3'", 0.0),
        U6 = bar("u6", "2'", 0.0), U7 = bar("u7", "1 3/5'", 0.0), U8 = bar("u8", "1 1/3'", 0.0), U9 = bar("u9", "1'", 0.0),
        U_SET = Def::pick("u_set", "Preset key", SETS, 0)
    }
    "Lower manual" {
        L1 = bar("l1", "16'", 0.0), L2 = bar("l2", "5 1/3'", 0.0), L3 = bar("l3", "8'", 8.0), L4 = bar("l4", "4'", 6.0), L5 = bar("l5", "2 2/3'", 0.0),
        L6 = bar("l6", "2'", 0.0), L7 = bar("l7", "1 3/5'", 0.0), L8 = bar("l8", "1 1/3'", 0.0), L9 = bar("l9", "1'", 0.0),
        L_SET = Def::pick("l_set", "Preset key", SETS, 0)
    }
    "Pedals" {
        P16 = bar("p16", "16'", 8.0),
        P8 = bar("p8", "8'", 5.0),
        P_RING = Def::secs("p_ring", "Ring", 0.0, 3.0, 0.0)
    }
    "Percussion" {
        PERC = Def::switch("perc", "Percussion", false),
        PERC_SOFT = Def::switch("perc_soft", "Soft", false),
        PERC_FAST = Def::switch("perc_fast", "Fast", true),
        PERC_THIRD = Def::switch("perc_third", "Third", true),
        PERC_EACH = Def::switch("perc_each", "Every key", false),
        PERC_LEVEL = Def::pct("perc_level", "Percussion", 0.5),
        PERC_TIME = Def::num("perc_time", "Its length", 0.3, 4.0, 1.0, Unit::Percent).curved(Curve::Log)
    }
    "Vibrato" {
        VIB = Def::pick("vib", "Scanner", VIBS, 5),
        VIB_UP = Def::switch("vib_up", "Upper", false),
        VIB_LOW = Def::switch("vib_low", "Lower", false),
        VIB_SPEED = Def::hz("vib_speed", "Scanner speed", 3.0, 9.0, 6.9)
    }
    "Generator" {
        MODEL = Def::pick("model", "Generator", MODELS, 0),
        AGE = Def::pct("age", "Age", 0.25),
        LEAK = Def::pct("leak", "Leakage", 0.35),
        HUM = Def::pct("hum", "Hum", 0.1),
        CLICK = Def::pct("click", "Click", 0.5),
        CLICK_OFF = Def::pct("click_off", "Release click", 0.35),
        STAGGER = Def::pct("stagger", "Contacts", 0.4),
        ROB = Def::pct("rob", "Loading", 0.5),
        GEARS = Def::switch("gears", "Tuned by gears", true),
        FOLD = Def::switch("fold", "Fold back", true),
        REEDS = Def::pct("reeds", "Bright voice", 0.0),
        TAB = Def::pick("tab", "Its colour", TABS, 0)
    }
    "Manuals" {
        PLAY = Def::pick("play", "Played by", PLAYS, 0),
        SPLIT = Def::whole("split", "Lower below", 24.0, 84.0, 60.0),
        FEET_BELOW = Def::whole("feet_below", "Pedals below", 0.0, 60.0, 0.0),
        LOWER_UP = Def::whole("lower_up", "Lower octave", -2.0, 3.0, 1.0),
        CALL = Def::switch("call", "Lowest octave calls presets", false),
        L_LEVEL = Def::db("l_level", "Lower level", -24.0, 6.0, 0.0),
        P_LEVEL = Def::db("p_level", "Pedal level", -24.0, 6.0, 0.0)
    }
    "Valves" {
        SWELL = Def::pct("foot", "Swell pedal", 1.0),
        DRIVE = Def::pct("valves", "Drive", 0.2),
        BASS = Def::db("bass", "Bass", -12.0, 12.0, 0.0),
        TREBLE = Def::db("treble", "Treble", -12.0, 12.0, 0.0),
        WAH = Def::switch("wah", "Wah", false),
        WAH_KIND = Def::pick("wah_kind", "Moved by", WAHS, 3),
        WAH_DEPTH = Def::pct("wah_depth", "Depth", 0.5),
        WAH_PEAK = Def::pct("wah_peak", "Peak", 0.4),
        WAH_SPEED = Def::hz("wah_speed", "Speed", 0.05, 10.0, 1.0),
        DIRT = Def::switch("dirt", "Dirt", false),
        DIRT_KIND = Def::pick("dirt_kind", "Colour", DIRTS, 0),
        DIRT_AMOUNT = Def::pct("dirt_amount", "Amount", 0.3),
        DIRT_TONE = Def::pct("dirt_tone", "Tone", 0.5),
        SPRING = Def::pct("spring", "Spring", 0.0),
        LEVEL = Def::db("level", "Level", -24.0, 24.0, 0.0)
    }
    "Speaker" {
        TURN = Def::pick("turn", "Speed", &["Brake", "Slow", "Fast"], 1),
        SPEAKER = Def::pick("speaker", "Built as", KINDS, 0),
        ROTOR = Def::pct("rotor", "Share", 1.0),
        CABINET = Def::pick("cabinet", "Other speaker", CABINETS, 2),
        HORN_SLOW = Def::hz("horn_slow", "Horn slow", 0.2, 2.0, 0.8),
        HORN_FAST = Def::hz("horn_fast", "Horn fast", 3.0, 10.0, 6.7),
        DRUM_SLOW = Def::hz("drum_slow", "Drum slow", 0.2, 2.0, 0.67),
        DRUM_FAST = Def::hz("drum_fast", "Drum fast", 3.0, 10.0, 5.7),
        INERTIA = Def::num("inertia", "Inertia", 0.1, 4.0, 1.0, Unit::Percent).curved(Curve::Log),
        MIC_FAR = Def::num("mic_far", "Distance", 0.1, 3.0, 0.45, Unit::Percent),
        MIC_ANGLE = Def::num("mic_angle", "Angle", 0.0, 180.0, 110.0, Unit::Degrees),
        BALANCE = Def::both("balance", "Drum or horn", 0.0),
        WOOD = Def::pct("wood", "Walls", 0.45),
        MOTOR = Def::pct("motor", "Motor", 0.06)
    }
} }

/// What the twelve preset keys of the two manuals hold when nobody has changed them.
pub const UPPER: [[u8; 9]; 12] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0],
    [8, 8, 8, 0, 0, 0, 0, 0, 0],
    [8, 8, 8, 8, 0, 0, 0, 0, 0],
    [8, 8, 8, 6, 0, 0, 0, 0, 8],
    [8, 0, 8, 6, 0, 0, 0, 0, 4],
    [8, 6, 8, 8, 6, 5, 4, 5, 6],
    [8, 8, 8, 8, 8, 8, 8, 8, 8],
    [0, 0, 8, 7, 6, 0, 0, 0, 0],
    [6, 0, 8, 0, 8, 0, 6, 0, 0],
    [0, 0, 6, 8, 7, 6, 5, 4, 3],
    [8, 0, 0, 0, 0, 0, 0, 8, 8],
    [8, 0, 8, 8, 0, 8, 0, 0, 8],
];
pub const LOWER: [[u8; 9]; 12] = [
    [0, 0, 0, 0, 0, 0, 0, 0, 0],
    [0, 0, 8, 6, 0, 0, 0, 0, 0],
    [8, 3, 8, 0, 0, 0, 0, 0, 0],
    [0, 0, 8, 8, 0, 0, 0, 0, 0],
    [0, 0, 8, 6, 0, 4, 0, 0, 0],
    [0, 0, 7, 7, 5, 5, 4, 3, 2],
    [8, 4, 8, 8, 4, 4, 2, 2, 4],
    [0, 0, 4, 4, 2, 0, 0, 0, 0],
    [0, 0, 5, 4, 0, 3, 0, 0, 1],
    [0, 0, 6, 5, 4, 3, 2, 1, 0],
    [6, 0, 8, 0, 0, 0, 0, 0, 0],
    [0, 0, 8, 3, 6, 0, 0, 0, 0],
];
pub const TABLES: [&str; 2] = ["upper keys", "lower keys"];

pub fn factory(manual: usize) -> Vec<f32> {
    [&UPPER, &LOWER][manual.min(1)].iter().flatten().map(|x| *x as f32).collect()
}

pub const SPEC: Spec = Spec {
    name: "Wheelwright",
    id: "wheelwright",
    tagline: "Drawbar organs with every wheel, contact and valve, and the speaker that turns",
    size: (1180.0, 690.0),
    theme: Theme::new(0x1c100a, 0x2a1910, 0xf4ead6, 0xe0b25a)
        .second(0xb5302a)
        .glass(0x0d0906)
        .knob(Knob::Chicken, 0x1a1613)
        .surface(Surface::Wood)
        .faces(Face::Sans, Face::Serif)
        .round(3.0),
    defs: DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Organ::new(rate, shared)),
    face: face::draw,
    swell: false,
    channels: true,
    ..Spec::BASE
};

/// Probes: angles of horn and drum, their speeds, the called presets, and the loudness.
pub const HORN: usize = 0;
pub const DRUM: usize = 1;
pub const HORN_SPEED: usize = 2;
pub const DRUM_SPEED: usize = 3;
pub const CALLED: usize = 4;
pub const HOT: usize = 6;
/// First of 91 probes that show how much each wheel is heard.
pub const WHEEL_AT: usize = 16;

/// Two springs in a tank.
struct Spring {
    chirp: Vec<Smear>,
    line: [Line; 2],
    tone: [Pole; 2],
    low: Pole,
    rate: f32,
}

impl Spring {
    fn new(rate: f32) -> Self {
        Self {
            chirp: (0..14).map(|k| Smear::new(rate * (0.00042 + 0.000013 * k as f32))).collect(),
            line: [Line::new((rate * 0.06) as usize), Line::new((rate * 0.06) as usize)],
            tone: Default::default(),
            low: Pole::default(),
            rate,
        }
    }

    fn process(&mut self, x: &mut [f32], amount: f32) {
        if amount <= 0.0 {
            return;
        }
        let (k, cut) = (corner(3800.0, self.rate), corner(180.0, self.rate));
        for x in x {
            // Long waves are faster than short ones in a coil of wire.
            let mut y = self.low.high(*x, cut);
            for c in &mut self.chirp {
                y = c.tick(y, 0.62, 0.0);
            }
            let (a, b) = (self.line[0].read(0.0331 * self.rate), self.line[1].read(0.0413 * self.rate));
            let (a, b) = (self.tone[0].low(a, k), self.tone[1].low(b, k));
            self.line[0].push(y - 0.72 * b);
            self.line[1].push(0.6 * y + 0.70 * a);
            *x += (a - 0.8 * b) * amount * 0.9;
        }
    }
}

struct Organ {
    rate: f32,
    wheels: Wheels,
    /// What each manual holds down: the key that was pressed gives the manual and the contacts.
    held: Vec<(u8, u8, u8, [u8; 9])>,
    kept: Vec<u8>,
    sustain: bool,
    rng: Rng,
    perc: f32,
    perc_keys: u32,
    sets: [[f32; 108]; 2],
    seen: u32,
    called: [usize; 2],
    line: Line,
    scan: f32,
    scan_tone: Pole,
    valves: Amp,
    wah: Wah,
    dirt: Dirt,
    spring: Spring,
    rotary: Rotary,
    cabinet: Amp,
    body: [Svf; 3],
    foot: f32,
    swell: f32,
    swell_low: Pole,
    wind: [Pole; 2],
    bend: f32,
    started: bool,
    shown: u32,
    hot: f32,
}

/// Level of a drawbar that is pulled out so far: three decibels for each step.
#[inline]
fn pulled(steps: f32) -> f32 {
    if steps < 0.5 { 0.0 } else { db(-3.0 * (8.0 - steps)) }
}

impl Organ {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        let mut sets = [[0f32; 108]; 2];
        for (set, from) in sets.iter_mut().zip([&UPPER, &LOWER]) {
            for (s, x) in set.iter_mut().zip(from.iter().flatten()) {
                *s = *x as f32;
            }
        }
        Self {
            rate,
            wheels: Wheels::new(rate),
            held: Vec::with_capacity(256),
            kept: Vec::with_capacity(256),
            sustain: false,
            rng: Rng::new(41),
            perc: 0.0,
            perc_keys: 0,
            sets,
            seen: 0,
            called: [0; 2],
            line: Line::new((0.004 * rate) as usize + 16),
            scan: 0.0,
            scan_tone: Pole::default(),
            valves: Amp::new(rate),
            wah: Wah::default(),
            dirt: Dirt::default(),
            spring: Spring::new(rate),
            rotary: Rotary::new(rate),
            cabinet: Amp::new(rate),
            body: Default::default(),
            foot: 1.0,
            swell: 1.0,
            swell_low: Pole::default(),
            wind: Default::default(),
            bend: 0.0,
            started: false,
            shown: 0,
            hot: 0.0,
        }
    }

    /// Which manual a key belongs to, and which key it is there.
    fn place(&self, key: u8, ch: u8, v: &Values) -> (usize, i32) {
        let k = key as i32;
        match v.pick(P::PLAY) {
            2 => match ch {
                1 => (1, k),
                2 => (2, k),
                _ => (0, k),
            },
            1 if key < v[P::FEET_BELOW] as u8 => (2, k),
            1 if key < v[P::SPLIT] as u8 => (1, k + 12 * v[P::LOWER_UP] as i32),
            _ => (0, k),
        }
    }

    fn press(&mut self, key: u8, ch: u8, vel: f32, v: &Values) {
        let (manual, k) = self.place(key, ch, v);
        if v.on(P::CALL) && manual < 2 && (24..36).contains(&key) {
            self.called[manual] = (key - 24) as usize + 1;
            return;
        }
        if self.held.len() >= 250 {
            return;
        }
        let wheels = v.pick(P::MODEL) == 0;
        let mut contacts = [255u8; 9];
        // Nine springs under the key do not touch their bars at the same moment.
        let spread = if wheels { v[P::STAGGER] * (0.004 + 0.012 * (1.0 - vel)) * self.rate } else { 0.0 };
        let click = v[P::CLICK];
        for foot in 0..9 {
            let lowest = if wheels && manual < 2 { 12 } else { 0 };
            let Some(w) = self.wheels.wheel(if manual == 2 { k.min(60) } else { k }, foot, lowest, v.on(P::FOLD)) else {
                continue;
            };
            contacts[foot] = w as u8;
            let wait = spread * self.rng.unit();
            self.wheels.touch(manual, foot, w, true, wait as u32);
            // They bounce, too.
            if wheels && click > 0.3 && self.rng.unit() < click - 0.25 {
                let gap = (0.0004 + 0.0011 * self.rng.unit()) * self.rate;
                let at = wait + (0.0004 + 0.001 * self.rng.unit()) * self.rate;
                self.wheels.touch(manual, foot, w, false, at as u32);
                self.wheels.touch(manual, foot, w, true, (at + gap) as u32);
            }
            if manual == 0 {
                self.wheels.touch(3, foot, w, true, wait as u32);
            }
        }
        if manual == 0 {
            if self.perc_keys == 0 || v.on(P::PERC_EACH) {
                self.perc = 1.0;
            }
            self.perc_keys += 1;
        }
        self.held.push((key, ch, manual as u8, contacts));
    }

    fn release(&mut self, key: u8, ch: u8, v: &Values) {
        while let Some(at) = self.held.iter().position(|h| h.0 == key && h.1 == ch) {
            let (_, _, manual, contacts) = self.held.swap_remove(at);
            let spread = v[P::STAGGER] * 0.003 * self.rate;
            for (foot, w) in contacts.into_iter().enumerate().filter(|c| c.1 != 255) {
                let wait = (spread * self.rng.unit()) as u32;
                self.wheels.touch(manual as usize, foot, w as usize, false, wait);
                if manual == 0 {
                    self.wheels.touch(3, foot, w as usize, false, wait);
                }
            }
            if manual == 0 {
                self.perc_keys = self.perc_keys.saturating_sub(1);
            }
        }
    }

    fn read_sets(&mut self, ctx: &Ctx) {
        let changed = ctx.shared.changed.load(Relaxed);
        if changed != self.seen {
            let mut new = [[0f32; 108]; 2];
            for (new, from) in new.iter_mut().zip([&UPPER, &LOWER]) {
                for (s, x) in new.iter_mut().zip(from.iter().flatten()) {
                    *s = *x as f32;
                }
            }
            if ctx.shared.copy(TABLES[0], &mut new[0]) && ctx.shared.copy(TABLES[1], &mut new[1]) {
                self.sets = new;
                self.seen = changed;
            }
        }
    }
}

impl Engine for Organ {
    fn event(&mut self, e: Event, v: &Values, _ctx: &mut Ctx) {
        match e {
            Event::On { key, ch, vel } => {
                self.kept.retain(|k| *k != key);
                self.release(key, ch, v);
                self.press(key, ch, vel, v);
            }
            Event::Off { key, ch, .. } => {
                if self.sustain {
                    if self.kept.len() < 250 {
                        self.kept.push(key);
                    }
                } else {
                    self.release(key, ch, v);
                }
            }
            Event::Cc { cc: 64, value, .. } => {
                self.sustain = value > 0.5;
                if !self.sustain {
                    while let Some(k) = self.kept.pop() {
                        for ch in 0..16 {
                            self.release(k, ch, v);
                        }
                    }
                }
            }
            Event::Cc { cc: 11, value, .. } => self.foot = value,
            Event::Bend { semis, .. } => self.bend = semis,
            Event::Panic => {
                self.held.clear();
                self.kept.clear();
                self.perc_keys = 0;
                self.sustain = false;
                self.wheels.open_all();
                self.valves.clear();
                self.cabinet.clear();
                self.rotary.clear();
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        let rate = self.rate;
        self.read_sets(ctx);
        let model = v.pick(P::MODEL);
        let wheels = model == 0;
        self.wheels.tune(
            &ctx.tuning.hz,
            self.bend,
            &Build { model, age: v[P::AGE], leak: if wheels { v[P::LEAK] } else { 0.0 }, gears: v.on(P::GEARS) },
        );

        // Drawbars, or what a preset key has instead.
        for manual in 0..2 {
            let first = [P::U1, P::L1][manual];
            let called = match v.pick([P::U_SET, P::L_SET][manual]) {
                0 if v.on(P::CALL) => self.called[manual],
                k => k,
            };
            ctx.probe(CALLED + manual, called as f32);
            for foot in 0..9 {
                let steps = if called > 0 { self.sets[manual][(called - 1) * 9 + foot] } else { v.nth(first, foot) };
                self.wheels.feet[manual][foot] = pulled(steps);
            }
        }
        let (p16, p8) = (pulled(v[P::P16]), pulled(v[P::P8]));
        self.wheels.feet[2] = [p16, 0.12 * p16, p8, 0.42 * p8, 0.10 * p8 + 0.05 * p16, 0.14 * p8, 0.0, 0.0, 0.0];
        let perc = v.on(P::PERC);
        if perc && wheels {
            // The percussion borrows the contact of the highest drawbar.
            self.wheels.feet[0][8] = 0.0;
        }
        self.wheels.feet[3] = [0.0; 9];
        self.wheels.feet[3][if v.on(P::PERC_THIRD) { 4 } else { 3 }] = perc as u8 as f32;

        let speed = |t: f32| 1.0 - (-1.0 / (t * rate)).exp();
        let up = speed(0.0045 * 0.012f32.powf(v[P::CLICK]) * if wheels { 1.0 } else { 0.7 });
        let down = speed(0.0060 * 0.012f32.powf(v[P::CLICK_OFF]));
        let ring = if v[P::P_RING] > 0.01 { speed(v[P::P_RING] * 0.25) } else { down };
        let time = v[P::PERC_TIME] * if v.on(P::PERC_FAST) { 0.19 } else { 0.62 };
        let fade = (-1.0 / (time * rate)).exp();
        let loud = v[P::PERC_LEVEL] * 3.2 * if v.on(P::PERC_SOFT) { 0.5 } else { 1.0 };
        let upper = if perc && !v.on(P::PERC_SOFT) && wheels { 0.75 } else { 1.0 };
        let (low, feet) = (db(v[P::L_LEVEL]), db(v[P::P_LEVEL]) * 1.25);
        let idle = v[P::HUM] * v[P::HUM] * 0.006;
        let reeds = v[P::REEDS];

        // The scanner: how far along the line it reaches.
        let kind = v.pick(P::VIB);
        let reach = [0.36, 0.64, 1.0][kind % 3] * 0.00115 * rate;
        let chorus = kind >= 3;
        let (vib_up, vib_low) = (v.on(P::VIB_UP), v.on(P::VIB_LOW));
        let mut mono = [0f32; SLICE];
        let mut colour = [0f32; SLICE];
        let mut at = 0;
        while at < n {
            let m = TICK.min(n - at);
            let mut bus = [[0f32; TICK]; BUSES];
            self.wheels.render(&mut bus, m, [up, up, up, up], [down, down, ring, down], v[P::ROB], idle);
            let mut bright = [[0f32; TICK]; BUSES];
            if reeds > 0.0 {
                self.wheels.bright(&mut bright, m);
            }
            for t in 0..m {
                self.perc *= fade;
                let hit = bus[3][t] * self.perc * loud;
                let (a, b, c) = (bus[0][t] * (1.0 - 0.6 * reeds) * upper + hit, bus[1][t] * (1.0 - 0.6 * reeds) * low, bus[2][t] * feet);
                let (wet, dry) = (
                    if vib_up { a } else { 0.0 } + if vib_low { b } else { 0.0 },
                    if vib_up { 0.0 } else { a } + if vib_low { 0.0 } else { b } + c,
                );
                self.line.push(wet);
                self.scan += v[P::VIB_SPEED] / rate;
                self.scan -= self.scan.floor();
                let p = 1.0 - (2.0 * self.scan - 1.0).abs();
                // Nine plates pick the signal up, and the arm fades from one to the next.
                let k = p * 8.0;
                let (i, f) = (k.floor().min(7.0), k - k.floor().min(7.0));
                let (x0, x1) = (self.line.read(i * reach / 8.0), self.line.read((i + 1.0) * reach / 8.0));
                let y = self.scan_tone.low(mix(x0, x1, f), 1.0 - 0.32 * p);
                let y = if chorus { 0.72 * (y + wet) } else { y };
                mono[at + t] = y + dry;
                colour[at + t] = reeds * (bright[0][t] * upper + bright[1][t] * low + 0.6 * bright[2][t] * feet);
            }
            at += m;
        }
        if reeds > 0.0 {
            // The tabs of the small organs are fixed filters.
            let (f, q, g) = [
                ([700.0, 1400.0, 2400.0], [0.6, 0.6, 0.6], [0.9, 0.2, 0.0]),
                ([950.0, 1500.0, 3000.0], [2.5, 3.0, 1.5], [0.5, 1.2, 0.3]),
                ([800.0, 1300.0, 2600.0], [0.8, 1.0, 1.0], [0.5, 0.9, 0.6]),
                ([1800.0, 3400.0, 6000.0], [0.5, 0.6, 0.6], [0.2, 0.7, 0.9]),
                ([2500.0, 4200.0, 7000.0], [2.0, 2.0, 1.0], [0.3, 1.2, 0.8]),
            ][v.pick(P::TAB).min(4)];
            let tunes: [Tune; 3] = std::array::from_fn(|k| Tune::q(f[k], q[k], rate));
            for i in 0..n {
                let x = colour[i];
                let mut y = 0.0;
                for k in 0..3 {
                    let o = self.body[k].tick(x, &tunes[k]);
                    y += g[k] * if k == 0 { o.low + o.band } else { o.band };
                }
                mono[i] += y * 0.75;
            }
            self.body.iter_mut().for_each(Svf::settle);
        }

        // The swell pedal takes the middle first and leaves the bass, as the ear does.
        let foot = v[P::SWELL] * self.foot;
        let level = 0.018 + 0.982 * foot * foot;
        let k = corner(240.0, rate);
        for x in &mut mono[..n] {
            self.swell += (level - self.swell) * 0.002;
            let low = self.swell_low.low(*x, k);
            *x = (*x - low) * self.swell + low * self.swell.powf(0.72);
        }
        let mut hot = 0f32;
        let mut twin = [0f32; SLICE];
        for i in 0..n {
            mono[i] *= 0.16;
            hot = hot.max(mono[i].abs());
        }
        let drive = v[P::DRIVE];
        twin[..n].copy_from_slice(&mono[..n]);
        let set =
            amp::Setting { cabinet: 0, gain: 0.05 + 0.75 * drive, bass: v[P::BASS], middle: 0.0, treble: v[P::TREBLE], distance: 0.0 };
        self.valves.process(&mut mono[..n], &mut twin[..n], &set);
        self.hot = (self.hot * 0.98).max(hot * (1.0 + 6.0 * drive));
        ctx.probe(HOT, self.hot);
        self.wah.process(
            &mut mono[..n],
            &mut twin[..n],
            v.on(P::WAH),
            v.pick(P::WAH_KIND),
            v[P::WAH_DEPTH],
            v[P::WAH_PEAK],
            v[P::WAH_SPEED],
            rate,
        );
        self.dirt.process(&mut mono[..n], &mut twin[..n], v.on(P::DIRT), v.pick(P::DIRT_KIND), v[P::DIRT_AMOUNT], v[P::DIRT_TONE], rate);
        self.spring.process(&mut mono[..n], v[P::SPRING]);

        let spin = Spin {
            kind: v.pick(P::SPEAKER),
            speed: v.pick(P::TURN),
            turns: [v[P::HORN_SLOW], v[P::HORN_FAST], v[P::DRUM_SLOW], v[P::DRUM_FAST]],
            inertia: v[P::INERTIA],
            distance: v[P::MIC_FAR],
            angle: v[P::MIC_ANGLE],
            balance: v[P::BALANCE],
            wood: v[P::WOOD],
            width: 1.0,
        };
        if !self.started {
            self.started = true;
            self.rotary.settle(&spin);
        }
        let rotor = v[P::ROTOR];
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let motor = v[P::MOTOR] * v[P::MOTOR] * 0.03;
        if motor > 0.0 {
            // Air that the horn moves, and the motors.
            let k = corner(900.0, rate);
            let fast = span(self.rotary.speeds[0], 0.0, 7.0, 0.15, 1.0);
            for x in &mut mono[..n] {
                let w = self.wind[0].low(self.rng.both(), k);
                *x += self.wind[1].low(w, k) * motor * fast * 6.0;
            }
        }
        self.rotary.process(&mono[..n], &mut l[..n], &mut r[..n], &spin);
        self.shown += n as u32;
        if self.shown > (rate * 0.02) as u32 {
            self.shown = 0;
            for w in 0..WHEELS {
                ctx.probe(WHEEL_AT + w, self.wheels.shown(w));
            }
        }
        ctx.probe(HORN, self.rotary.angles[0]);
        ctx.probe(DRUM, self.rotary.angles[1]);
        ctx.probe(HORN_SPEED, self.rotary.speeds[0]);
        ctx.probe(DRUM_SPEED, self.rotary.speeds[1]);
        if rotor < 1.0 {
            let mut other = mono;
            let mut twin = mono;
            let set = amp::Setting { cabinet: v.pick(P::CABINET), gain: 0.03, bass: 0.0, middle: 0.0, treble: 0.0, distance: 0.2 };
            self.cabinet.process(&mut other[..n], &mut twin[..n], &set);
            for i in 0..n {
                l[i] = mix(other[i], l[i], rotor);
                r[i] = mix(twin[i], r[i], rotor);
            }
        }
        let level = 0.8 * db(v[P::LEVEL]);
        for i in 0..n {
            io.l[i] = l[i] * level;
            io.r[i] = r[i] * level;
        }
    }
}
