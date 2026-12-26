//! Drumwright: an acoustic drum kit that is calculated. Every skin, shell, cymbal and wire
//! swings by itself, and all microphones hear all of them.

mod face;
pub mod grooves;
pub mod pieces;
mod sounds;

use crate::parts::bus::Bus;
use crate::parts::clock::{Clock, RUN, Sent};
use crate::parts::head::shapes;
use crate::parts::strip::{Set, Strip};
use pieces::*;
use std::sync::Arc;
use wright_core::face::*;
use wright_core::{Ctx, Curve, Def, Engine, Event, Io, SLICE, Shared, Spec, Unit, Values, params};
use wright_dsp::delay::Line;
use wright_dsp::space::{Room, Space};
use wright_dsp::{Pole, corner, db, glide, pan};

pub const ROOMS: &[&str] = &["Booth", "Studio", "Live room", "Garage", "Club", "Hall", "Church", "Stairwell"];
/// Size, decay, first reflections, treble, delay before it starts.
const ROOM: [(f32, f32, f32, f32, f32); 8] = [
    (0.12, 0.22, 1.0, 5000.0, 0.001),
    (0.22, 0.45, 0.9, 8000.0, 0.003),
    (0.38, 0.85, 0.8, 9500.0, 0.006),
    (0.30, 0.65, 1.0, 5200.0, 0.004),
    (0.55, 1.1, 0.6, 6000.0, 0.010),
    (0.95, 2.0, 0.4, 7500.0, 0.018),
    (1.9, 4.6, 0.25, 5200.0, 0.030),
    (0.50, 2.4, 0.8, 11_000.0, 0.004),
];

params! { P {
    "Playing" {
        RIGHT = Def::pick("right", "Right hand", STICKS, 0),
        LEFT = Def::pick("left", "Left hand", STICKS, 0),
        BEATER = Def::pick("beater", "Beater", BEATERS, 0),
        HEEL = Def::pct("heel", "Beater stays", 0.35),
        HUMAN = Def::pct("human", "Every hit differs", 0.4),
        DYNAMICS = Def::num("dynamics", "Dynamics", 0.0, 60.0, 30.0, Unit::Db),
        MAP = Def::pick("map", "Notes", &["General MIDI", "Electronic kit"], 0).personal()
    }
    "Snare wires" {
        WIRES = Def::num("wires", "Wires", 0.0, 2.0, 1.0, Unit::Percent),
        TENSION = Def::pct("tension", "Tension", 0.45),
        STRANDS = Def::pct("strands", "Strands", 1.0),
        BUZZ = Def::pct("buzz", "Shared buzz", 0.3)
    }
    "Hi-hat stand" {
        OPEN = Def::pct("open", "Open", 0.8),
        TIGHT = Def::pct("tight", "Closed", 0.5),
        CHICK = Def::db("chick", "Pedal", -24.0, 12.0, 0.0)
    }
    "Microphones" {
        BLEED = Def::pct("bleed", "Bleed", 0.35),
        HEIGHT = Def::num("height", "Height", 0.5, 2.0, 1.0, Unit::Percent),
        SPREAD = Def::pct("spread", "Width", 0.8),
        SEEN_FROM = Def::pick("seen_from", "Seen from", &["Drummer", "Audience"], 0),
        ROOM_KIND = Def::pick("room_kind", "Room", ROOMS, 1),
        ROOM_SIZE = Def::num("room_size", "Room size", 0.5, 2.0, 1.0, Unit::Percent),
        ROOM_FAR = Def::pct("room_far", "Distance", 0.4),
        GATE = Def::pct("gate", "Room gate", 0.0),
        PLATE = Def::secs("plate", "Plate decay", 0.3, 6.0, 1.6)
    }
    "Whole kit" {
        KIT_LEVEL = Def::db("kit_level", "Kit", -24.0, 24.0, 0.0),
        KIT_TUNE = Def::semi("kit_tune", "Tuning", -12.0, 12.0, 0.0),
        PRESS = Def::pct("press", "Press together", 0.2),
        HEAT = Def::pct("heat", "Tape", 0.1)
    }
    "Groove" {
        RUNS = Def::pick("runs", "Play", RUN, 0),
        GROOVE = Def::pick("groove", "Groove", grooves::NAMES, 0),
        PART = Def::pick("part", "Part", grooves::PARTS, 0),
        BUSY = Def::pct("busy", "Busy", 0.5),
        FORCE = Def::pct("force", "Force", 0.65),
        SWING = Def::both("swing", "Swing", 0.0),
        LOOSE = Def::pct("loose", "Looseness", 0.25),
        LEAN = Def::num("lean", "Lean", -30.0, 30.0, 0.0, Unit::None),
        SPEED = Def::pick("speed", "Speed", &["Half", "Normal", "Double"], 1),
        FILL_EVERY = Def::pick("fill_every", "Fill every", &["Never", "2 bars", "4 bars", "8 bars", "16 bars"], 0),
        FILL = Def::pick("fill", "Fill", grooves::FILLS, 0),
        SENDS = Def::switch("sends", "Send the notes", true)
    }
} }

/// What can be set for each piece. Cymbals and small things use some of them for something else.
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum T {
    LEVEL,
    TUNE,
    SIZE,
    RING,
    KIND,
    PLACE,
    HARD,
    BEND,
    DEPTH,
    SHELL,
}
pub const FIELDS: usize = 10;
pub const WASH: T = T::BEND;
pub const THICK: T = T::DEPTH;
pub const BELL: T = T::SHELL;

/// What can be set for each channel of the mixer.
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(usize)]
pub enum S {
    LEVEL,
    PAN,
    MUTE,
    SOLO,
    FLIP,
    CUT,
    LOW,
    MID,
    MID_AT,
    HIGH,
    COMP,
    SNAP,
    DRIVE,
    SEND,
}
pub const KNOBS: usize = 14;
pub const CHANNELS: usize = 12;
pub const CHANNEL: [&str; CHANNELS] =
    ["Kick", "Snare", "Wires", "Hi-hat", "Tom 1", "Tom 2", "Tom 3", "Tom 4", "Ride", "Bells", "Above", "Room"];
pub const ABOVE: usize = 10;
pub const FAR: usize = 11;

macro_rules! drum {
    ($id:literal, $name:literal, $head:expr, $place:expr, $bend:expr, $shell:expr) => {
        [
            Def::db(concat!($id, "_level"), "Level", -30.0, 12.0, 0.0).on_page($name),
            Def::semi(concat!($id, "_tune"), "Tuning", -12.0, 12.0, 0.0).on_page($name),
            Def::num(concat!($id, "_size"), "Size", 0.6, 1.6, 1.0, Unit::Percent).on_page($name),
            Def::pct(concat!($id, "_ring"), "Ringing", 0.5).on_page($name),
            Def::pick(concat!($id, "_head"), "Head", HEADS, $head).on_page($name),
            Def::pct(concat!($id, "_place"), "Struck at", $place).on_page($name),
            Def::pct(concat!($id, "_hard"), "Hardness", 0.5).on_page($name),
            Def::pct(concat!($id, "_bend"), "Pitch drop", $bend).on_page($name),
            Def::num(concat!($id, "_depth"), "Depth", 0.4, 2.0, 1.0, Unit::Percent).on_page($name),
            Def::pick(concat!($id, "_shell"), "Shell", SHELLS, $shell).on_page($name),
        ]
    };
}
macro_rules! cymbal {
    ($id:literal, $name:literal, $alloy:expr, $place:expr) => {
        [
            Def::db(concat!($id, "_level"), "Level", -30.0, 12.0, 0.0).on_page($name),
            Def::semi(concat!($id, "_tune"), "Tuning", -12.0, 12.0, 0.0).on_page($name),
            Def::num(concat!($id, "_size"), "Size", 0.6, 1.6, 1.0, Unit::Percent).on_page($name),
            Def::pct(concat!($id, "_ring"), "Ringing", 0.5).on_page($name),
            Def::pick(concat!($id, "_alloy"), "Metal", ALLOYS, $alloy).on_page($name),
            Def::pct(concat!($id, "_place"), "Struck at", $place).on_page($name),
            Def::pct(concat!($id, "_hard"), "Hardness", 0.5).on_page($name),
            Def::pct(concat!($id, "_wash"), "Wash", 0.5).on_page($name),
            Def::num(concat!($id, "_thick"), "Thickness", 0.5, 2.0, 1.0, Unit::Percent).curved(Curve::Log).on_page($name),
            Def::pct(concat!($id, "_bell"), "Bell", 0.5).on_page($name),
        ]
    };
}
macro_rules! small {
    ($id:literal, $name:literal, $kinds:expr) => {
        [
            Def::db(concat!($id, "_level"), "Level", -30.0, 12.0, 0.0).on_page($name),
            Def::semi(concat!($id, "_tune"), "Tuning", -12.0, 12.0, 0.0).on_page($name),
            Def::num(concat!($id, "_size"), "Size", 0.6, 1.6, 1.0, Unit::Percent).on_page($name),
            Def::pct(concat!($id, "_ring"), "Ringing", 0.5).on_page($name),
            Def::pick(concat!($id, "_kind"), "Kind", $kinds, 0).on_page($name),
            Def::pct(concat!($id, "_place"), "Struck at", 0.5).on_page($name),
            Def::pct(concat!($id, "_hard"), "Hardness", 0.5).on_page($name),
            Def::pct(concat!($id, "_dense"), "Density", 0.5).on_page($name),
            Def::num(concat!($id, "_weight"), "Weight", 0.5, 2.0, 1.0, Unit::Percent).on_page($name),
            Def::pct(concat!($id, "_body"), "Body", 0.5).on_page($name),
        ]
    };
}
macro_rules! channel {
    ($id:literal, $name:literal, $pan:expr, $level:expr) => {
        [
            Def::db(concat!($id, "_vol"), "Volume", -60.0, 12.0, $level).on_page($name),
            Def::both(concat!($id, "_pan"), "Left or right", $pan).on_page($name),
            Def::switch(concat!($id, "_mute"), "Mute", false).on_page($name),
            Def::switch(concat!($id, "_solo"), "Solo", false).on_page($name),
            Def::switch(concat!($id, "_flip"), "Flip phase", false).on_page($name),
            Def::hz(concat!($id, "_cut"), "Low cut", 10.0, 800.0, 10.0).on_page($name),
            Def::db(concat!($id, "_low"), "Bass", -18.0, 18.0, 0.0).on_page($name),
            Def::db(concat!($id, "_mid"), "Middle", -18.0, 18.0, 0.0).on_page($name),
            Def::hz(concat!($id, "_midat"), "Middle at", 100.0, 8000.0, 500.0).on_page($name),
            Def::db(concat!($id, "_high"), "Treble", -18.0, 18.0, 0.0).on_page($name),
            Def::pct(concat!($id, "_comp"), "Compress", 0.0).on_page($name),
            Def::both(concat!($id, "_snap"), "Attack", 0.0).on_page($name),
            Def::pct(concat!($id, "_drive"), "Drive", 0.0).on_page($name),
            Def::pct(concat!($id, "_send"), "To the plate", 0.0).on_page($name),
        ]
    };
}

const PIECE_DEFS: [[Def; FIELDS]; PIECES] = [
    drum!("kick", "Kick", 2, 0.06, 0.45, 0),
    drum!("snare", "Snare", 1, 0.10, 0.22, 0),
    drum!("tom1", "Tom 1", 0, 0.22, 0.25, 0),
    drum!("tom2", "Tom 2", 0, 0.22, 0.25, 0),
    drum!("tom3", "Tom 3", 0, 0.22, 0.25, 0),
    drum!("tom4", "Tom 4", 0, 0.22, 0.25, 0),
    cymbal!("hat", "Hi-hat", 0, 0.70),
    cymbal!("crash", "Crash 1", 0, 0.92),
    cymbal!("crashb", "Crash 2", 0, 0.92),
    cymbal!("ride", "Ride", 1, 0.45),
    cymbal!("china", "China", 0, 0.9),
    cymbal!("splash", "Splash", 0, 0.85),
    small!("cow", "Cowbell", BELLS),
    small!("tamb", "Tambourine", JINGLES),
];
const CHANNEL_DEFS: [[Def; KNOBS]; CHANNELS] = [
    channel!("mk", "Kick channel", 0.0, 0.0),
    channel!("ms", "Snare channel", 0.0, 0.0),
    channel!("mw", "Wires channel", 0.0, -6.0),
    channel!("mh", "Hi-hat channel", -0.35, -9.0),
    channel!("m1", "Tom 1 channel", -0.30, 0.0),
    channel!("m2", "Tom 2 channel", 0.10, 0.0),
    channel!("m3", "Tom 3 channel", 0.38, 0.0),
    channel!("m4", "Tom 4 channel", 0.55, 0.0),
    channel!("mr", "Ride channel", 0.40, -12.0),
    channel!("mb", "Bells channel", 0.20, -3.0),
    channel!("mo", "Above channel", 0.0, -1.0),
    channel!("mf", "Room channel", 0.0, -9.0),
];

const OWN: usize = DEFS.len();
const TOTAL: usize = OWN + PIECES * FIELDS + CHANNELS * KNOBS;
const fn join() -> [Def; TOTAL] {
    let mut out = [DEFS[0]; TOTAL];
    let mut i = 0;
    while i < OWN {
        out[i] = DEFS[i];
        i += 1;
    }
    let mut p = 0;
    while p < PIECES * FIELDS {
        out[OWN + p] = PIECE_DEFS[p / FIELDS][p % FIELDS];
        p += 1;
    }
    let mut c = 0;
    while c < CHANNELS * KNOBS {
        out[OWN + PIECES * FIELDS + c] = CHANNEL_DEFS[c / KNOBS][c % KNOBS];
        c += 1;
    }
    out
}
pub const ALL_DEFS: &[Def] = &join();

/// Number of a setting of a piece, and of a channel.
pub const fn piece(p: usize, t: T) -> usize {
    OWN + p * FIELDS + t as usize
}
pub const fn channel(c: usize, s: S) -> usize {
    OWN + PIECES * FIELDS + c * KNOBS + s as usize
}

pub const SPEC: Spec = Spec {
    name: "Drumwright",
    id: "drumwright",
    tagline: "An acoustic drum kit whose skins, shells, cymbals and wires are calculated",
    size: (1200.0, 700.0),
    theme: Theme::new(0x11242b, 0x1a323b, 0xf3efe6, 0xff6b4a)
        .second(0xf0c057)
        .glass(0x0a171c)
        .knob(Knob::Studio, 0x23282b)
        .faces(Face::Round, Face::Poster)
        .round(4.0),
    defs: ALL_DEFS,
    presets: sounds::all,
    engine: |rate, shared| Box::new(Kit::new(rate, shared)),
    face: face::draw,
    sends: true,
    ..Spec::BASE
};

/// What a key does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hit {
    pub piece: usize,
    pub art: Art,
    /// How far the hi-hat is open: the setting for open, closed, or something between.
    pub open: f32,
    pub soft: f32,
}

/// The note map. Keys above the 48 that have a meaning repeat it, so that every key sounds.
pub fn map(key: u8, electronic: bool) -> Hit {
    let h = |piece, art| Hit { piece, art, open: -1.0, soft: 1.0 };
    let hat = |art, open| Hit { piece: HAT, art, open, soft: 1.0 };
    let key = if key >= 60 {
        36 + (key - 60) % 24
    } else if key < 22 {
        36 + key % 12
    } else {
        key
    };
    if electronic {
        match key {
            50 => return h(TOM, Art::Rim),
            45 => return h(TOM + 1, Art::Hit),
            47 => return h(TOM + 1, Art::Rim),
            58 => return h(TOM + 2, Art::Rim),
            39 => return h(TOM + 3, Art::Rim),
            52 => return h(CRASH2, Art::Edge),
            55 => return h(CRASH, Art::Edge),
            49 => return h(CRASH, Art::Hit),
            57 => return h(CRASH2, Art::Hit),
            _ => {}
        }
    }
    match key {
        22 => hat(Art::Edge, 0.0),
        23 => hat(Art::Hit, 0.0),
        24 => hat(Art::Edge, 0.22),
        25 => hat(Art::Edge, 0.45),
        26 => hat(Art::Edge, 1.0),
        27 => hat(Art::Splash, 0.6),
        28 => h(CHINA, Art::Hit),
        29 => h(CRASH, Art::Choke),
        30 => h(RIDE, Art::Edge),
        31 => h(SNARE, Art::Cross),
        32 => h(SNARE, Art::Edge),
        33 => Hit { soft: 0.55, ..h(SNARE, Art::Hit) },
        34 => h(CRASH2, Art::Choke),
        35 => Hit { soft: 0.8, ..h(KICK, Art::Hit) },
        36 => h(KICK, Art::Hit),
        37 => h(SNARE, Art::Cross),
        38 => h(SNARE, Art::Hit),
        39 => h(TAMBOURINE, Art::Clap),
        40 => h(SNARE, Art::Rim),
        41 => h(TOM + 3, Art::Hit),
        42 => hat(Art::Hit, 0.0),
        43 => h(TOM + 2, Art::Hit),
        44 => hat(Art::Pedal, 0.0),
        45 => h(TOM + 1, Art::Edge),
        46 => hat(Art::Edge, 1.0),
        47 => h(TOM + 1, Art::Hit),
        48 => h(TOM, Art::Hit),
        49 => h(CRASH, Art::Edge),
        50 => h(TOM, Art::Rim),
        51 => h(RIDE, Art::Hit),
        52 => h(CHINA, Art::Edge),
        53 => h(RIDE, Art::Bell),
        54 => h(TAMBOURINE, Art::Hit),
        55 => h(SPLASH, Art::Edge),
        56 => h(COWBELL, Art::Hit),
        57 => h(CRASH2, Art::Edge),
        58 => h(TAMBOURINE, Art::Edge),
        _ => h(RIDE, Art::Edge),
    }
}

/// Where the pieces stand, in metres: to the right, forward, up. The drummer sits at the origin.
pub const PLACE: [(f32, f32, f32); PIECES] = [
    (0.10, 0.75, 0.30),
    (-0.22, 0.35, 0.65),
    (-0.12, 0.72, 0.90),
    (0.25, 0.72, 0.88),
    (0.58, 0.42, 0.62),
    (0.78, 0.05, 0.60),
    (-0.62, 0.40, 0.90),
    (-0.60, 0.92, 1.25),
    (0.62, 1.0, 1.28),
    (0.72, 0.62, 1.05),
    (1.05, 0.55, 1.35),
    (0.06, 1.05, 1.22),
    (0.12, 0.95, 1.0),
    (-0.85, 0.75, 1.05),
];
/// The piece that each close microphone belongs to.
const OWNER: [usize; 10] = [KICK, SNARE, SNARE, HAT, TOM, TOM + 1, TOM + 2, TOM + 3, RIDE, COWBELL];
/// Which channel hears a piece directly; the ones with 255 are heard only from above.
const HOME: [u8; PIECES] = [0, 1, 4, 5, 6, 7, 3, 255, 255, 8, 255, 255, 9, 9];

struct Kit {
    rate: f32,
    drums: Vec<Drum>,
    plates: Vec<Cymbal>,
    small: Vec<Small>,
    lines: Vec<[Line; 2]>,
    awake: [u32; PIECES],
    /// Delay in samples and strength for every microphone, 8 with bleed and the pair above.
    paths: [[(usize, f32); 12]; PIECES],
    paths_for: [f32; 3],
    dull: [Pole; 10],
    strips: Vec<Strip>,
    space: Space,
    plate: Space,
    space_sleep: u32,
    plate_sleep: u32,
    gate: (f32, f32),
    bus: Bus,
    /// What each drum gave in the last slice; the others and the wires feel it.
    shake: [[f32; SLICE]; 6],
    pedal: Option<f32>,
    count: u32,
    last: (u64, bool),
    now: u64,
    clock: Clock,
    sent: Sent,
    player: grooves::Player,
    flash: [f32; PIECES],
    turn: usize,
}

const LINE: f32 = 0.012;

impl Kit {
    fn new(rate: f32, _shared: &Arc<Shared>) -> Self {
        // Calculated once for all skins, and never while a note waits for it.
        shapes();
        Self {
            rate,
            drums: (0..6).map(|k| Drum::new(k, rate)).collect(),
            plates: (0..6).map(|k| Cymbal::new(k, rate)).collect(),
            small: vec![Small::new(COWBELL, rate), Small::new(TAMBOURINE, rate)],
            lines: (0..PIECES).map(|_| [Line::new((rate * LINE) as usize + SLICE), Line::new((rate * LINE) as usize + SLICE)]).collect(),
            awake: [0; PIECES],
            paths: [[(0, 0.0); 12]; PIECES],
            paths_for: [f32::NAN; 3],
            dull: Default::default(),
            strips: vec![Strip::new(); CHANNELS],
            space: Space::new(rate),
            plate: Space::new(rate),
            space_sleep: 0,
            plate_sleep: 0,
            gate: (0.0, 0.0),
            bus: Bus::default(),
            shake: [[0.0; SLICE]; 6],
            pedal: None,
            count: 0,
            last: (0, false),
            now: 0,
            clock: Clock::default(),
            sent: Sent::default(),
            player: grooves::Player::new(),
            flash: [0.0; PIECES],
            turn: 0,
        }
    }

    fn build_of(p: usize, v: &Values) -> Build {
        let mut b: Build = std::array::from_fn(|k| v[piece(p, T::LEVEL) + k]);
        b[0] = 0.0;
        b[1] += v[P::KIT_TUNE];
        b
    }

    fn build(&mut self, p: usize, v: &Values) -> bool {
        let b = Self::build_of(p, v);
        match p {
            0..6 => self.drums[p].build(&b),
            6..12 => self.plates[p - 6].build(&b),
            _ => self.small[p - 12].build(&b),
        }
    }

    fn hit(&mut self, h: Hit, vel: f32, wait: f32, v: &Values) {
        self.build(h.piece, v);
        self.count = self.count.wrapping_add(1);
        // Quick notes are played with alternating hands.
        let since = self.now.saturating_sub(self.last.0) as f32 / self.rate;
        let left = since < 0.32 && !self.last.1;
        self.last = (self.now, left);
        let vel = (vel * h.soft).clamp(0.01, 1.0);
        let force = db((vel - 1.0) * v[P::DYNAMICS]) * 1.35;
        let t = Touch { vel, force, stick: v.pick(if left { P::LEFT } else { P::RIGHT }), seed: self.count, human: v[P::HUMAN], wait };
        match h.piece {
            0..6 => self.drums[h.piece].strike(h.art, &t, v.pick(P::BEATER), v[P::HEEL]),
            6..12 => {
                let c = &mut self.plates[h.piece - 6];
                if h.piece == HAT {
                    let full = v[P::OPEN];
                    let open = match (h.art, self.pedal) {
                        (Art::Pedal, _) => 0.0,
                        (Art::Splash, _) => 0.7,
                        (_, Some(p)) if h.open == 0.0 || h.open == 1.0 => (1.0 - p) * full,
                        _ => h.open.max(0.0) * full,
                    };
                    c.lift(open, h.art != Art::Pedal);
                }
                if h.art == Art::Choke {
                    c.choke();
                } else {
                    let force = if h.art == Art::Pedal { t.force * db(v[P::CHICK]) } else { t.force };
                    c.strike(h.art, &Touch { force, ..t });
                }
            }
            _ => self.small[h.piece - 12].strike(h.art, &t),
        }
        self.awake[h.piece] = (self.rate * 0.05) as u32;
        self.flash[h.piece] = vel;
        self.space_sleep = 0;
    }

    /// Times of flight from every piece to every microphone.
    fn place(&mut self, v: &Values) {
        let now = [v[P::HEIGHT], v[P::SPREAD], v[P::SEEN_FROM]];
        if now == self.paths_for {
            return;
        }
        self.paths_for = now;
        let longest = self.rate * LINE - 2.0;
        let side = if now[2] > 0.5 { -1.0 } else { 1.0 };
        for (p, at) in PLACE.iter().enumerate() {
            let away = |x: f32, y: f32, z: f32| ((at.0 - x).powi(2) + (at.1 - y).powi(2) + (at.2 - z).powi(2)).sqrt();
            for (c, owner) in OWNER.iter().enumerate() {
                let q = PLACE[*owner];
                let d = away(q.0, q.1, q.2 + 0.05) + 0.04;
                let own = *owner == p;
                let g = if own { 0.0 } else { (0.075 / d).min(0.5) * if p >= HAT { 0.55 } else { 1.0 } * if c == 0 { 0.5 } else { 1.0 } };
                self.paths[p][c] = (((d / 343.0 * self.rate).min(longest)) as usize, g);
            }
            // Two microphones above, aimed at the snare so that it arrives at both together.
            let high = 1.0 + 0.95 * now[0];
            let wide = 0.62 * now[1];
            let snare = PLACE[SNARE];
            let near = |x: f32| ((snare.0 - x).powi(2) + (snare.1 - 0.45).powi(2) + (snare.2 - high).powi(2)).sqrt();
            for (k, x) in [-wide * side, wide * side].into_iter().enumerate() {
                let d = away(x, 0.45, high);
                // Close to the time of the other microphones, or the low notes of the drums cancel.
                let late = ((d - near(x)) * 0.8 + 0.25).max(0.0) / 343.0 * self.rate;
                // The direction counts more than the distance, as with cardioid microphones.
                let aim = pan((at.0 * side * now[1] * 0.9).clamp(-0.85, 0.85));
                self.paths[p][10 + k] = (late.min(longest) as usize, (0.95 / d).min(1.6) * if k == 0 { aim.0 } else { aim.1 });
            }
        }
    }

    fn groove(&mut self, v: &Values, ctx: &mut Ctx, n: usize) {
        let run = self.clock.turn(ctx, v.pick(P::RUNS), n);
        let sends = v.on(P::SENDS);
        let Some((from, to, jump)) = run else {
            if self.player.active {
                self.player.active = false;
                self.sent.all_off(ctx);
            }
            return;
        };
        self.player.active = true;
        if ctx.shared.changed.load(std::sync::atomic::Ordering::Relaxed) != self.player.seen {
            self.player.learn(&ctx.shared);
        }
        let set = grooves::Set {
            groove: v.pick(P::GROOVE),
            part: v.pick(P::PART),
            busy: v[P::BUSY],
            force: v[P::FORCE],
            swing: v[P::SWING],
            loose: v[P::LOOSE],
            lean: v[P::LEAN] / 1000.0 * ctx.tempo / 60.0,
            speed: [0.5, 1.0, 2.0][v.pick(P::SPEED).min(2)],
            fill_every: [0, 2, 4, 8, 16][v.pick(P::FILL_EVERY).min(4)],
            fill: v.pick(P::FILL),
        };
        let mut hits = [grooves::Note::default(); 24];
        let count = self.player.play(&set, from, to, jump, ctx.tempo, &mut hits);
        let per = ctx.beats_per_sample();
        for h in &hits[..count] {
            let offset = (((h.beat - from) / per).max(0.0) as usize).min(n - 1);
            self.hit(map(h.key, false), h.vel, offset as f32, v);
            if sends {
                self.sent.on(ctx, h.key, h.vel, offset, (self.rate * 0.06) as i64);
            }
        }
        if count > 0 {
            ctx.probe(200, from as f32);
        }
        ctx.probe(201, self.player.place(&set, from));
    }
}

impl Engine for Kit {
    fn event(&mut self, e: Event, v: &Values, ctx: &mut Ctx) {
        match e {
            Event::On { key, vel, .. } => {
                let h = map(key, v.on(P::MAP));
                self.hit(h, vel, 0.0, v);
            }
            Event::Cc { cc: 4, value, .. } => {
                // The pedal of an electronic kit: 127 is closed.
                self.pedal = Some(value);
                self.plates[0].lift((1.0 - value) * v[P::OPEN], false);
            }
            Event::KeyPressure { key, value, .. } => {
                // A hand that grips a cymbal.
                let h = map(key, v.on(P::MAP));
                if value > 0.4 && (HAT..=SPLASH).contains(&h.piece) {
                    self.plates[h.piece - 6].choke();
                }
            }
            Event::Panic => {
                self.drums.iter_mut().for_each(Drum::silence);
                self.plates.iter_mut().for_each(Cymbal::silence);
                self.small.iter_mut().for_each(Small::silence);
                self.lines.iter_mut().flatten().for_each(Line::clear);
                self.space.clear();
                self.plate.clear();
                self.sent.all_off(ctx);
            }
            _ => {}
        }
    }

    fn render(&mut self, io: &mut Io, v: &Values, ctx: &mut Ctx) {
        let n = io.l.len();
        self.now += n as u64;
        self.place(v);
        self.sent.pass(ctx, n);
        self.groove(v, ctx, n);
        // Changed settings reach pieces that already ring, one piece at a time.
        for _ in 0..PIECES {
            self.turn = (self.turn + 1) % PIECES;
            if self.awake[self.turn] > 0 && self.build(self.turn, v) {
                break;
            }
        }
        let mut mics = [[0f32; SLICE]; 10];
        let mut leak = [[0f32; SLICE]; 10];
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        let bleed = v[P::BLEED] * 1.6;
        let buzz = v[P::BUZZ];
        let shaken = self.shake;
        let mut shake = [[0f32; SLICE]; 6];
        let mut any = false;
        for p in 0..PIECES {
            if self.awake[p] == 0 {
                // The wires hear the other drums even if nobody hits the snare.
                let wake = p == SNARE && buzz > 0.01 && v[P::WIRES] > 0.0 && shaken.iter().any(|s| s[..n].iter().any(|x| x.abs() > 2e-3));
                if !wake {
                    continue;
                }
                self.build(p, v);
                self.awake[p] = (self.rate * 0.05) as u32;
            }
            any = true;
            let mut out = Out::default();
            let quiet = match p {
                0..6 => {
                    let d = &mut self.drums[p];
                    // Two drums that shake each other must not build up: far less than what the
                    // slower of them loses in the same time.
                    let push: [f32; SLICE] = std::array::from_fn(|t| {
                        (0..6).filter(|q| *q != p).map(|q| shaken[q][t]).sum::<f32>() * buzz * if p == SNARE { 2.5e-4 } else { 5e-5 }
                    });
                    d.process(&mut out, n, [v[P::WIRES], v[P::TENSION], v[P::STRANDS]], (buzz > 0.01 && p != KICK).then_some(&push[..n]));
                    d.is_quiet()
                }
                6..12 => {
                    let c = &mut self.plates[p - 6];
                    c.process(&mut out, n, v[P::TIGHT]);
                    c.is_quiet()
                }
                _ => {
                    let c = &mut self.small[p - 12];
                    c.process(&mut out, n);
                    c.is_quiet()
                }
            };
            self.awake[p] = if quiet { self.awake[p].saturating_sub(n as u32) } else { (self.rate * 0.05) as u32 };
            let level = db(v[piece(p, T::LEVEL)]);
            let home = HOME[p] as usize;
            let line = &mut self.lines[p];
            for t in 0..n {
                let c = out.close[t] * level;
                if p < 6 {
                    shake[p][t] = c;
                }
                if home < 10 {
                    mics[home][t] += c;
                }
                if p == SNARE {
                    mics[2][t] += out.under[t] * level;
                }
                line[0].push(out.l[t] * level);
                line[1].push(out.r[t] * level);
            }
            if bleed > 0.001 {
                for (c, leak) in leak.iter_mut().enumerate() {
                    let (late, g) = self.paths[p][c];
                    let g = g * bleed;
                    if g > 0.0 {
                        for t in 0..n {
                            leak[t] += line[0].at(late + n - 1 - t) * g;
                        }
                    }
                }
            }
            let ((tl, gl), (tr, gr)) = (self.paths[p][10], self.paths[p][11]);
            for t in 0..n {
                let back = n - 1 - t;
                l[t] += line[0].at(tl + back) * gl;
                r[t] += line[1].at(tr + back) * gr;
            }
        }
        self.shake = shake;
        let soften = corner(4200.0, self.rate);
        for (c, m) in mics.iter_mut().enumerate() {
            for t in 0..n {
                m[t] += self.dull[c].low(leak[c][t], soften);
            }
        }

        // The mixer.
        let s = |c: usize, k: S| v[channel(c, k)];
        let solo = (0..CHANNELS).any(|c| s(c, S::SOLO) > 0.5);
        let heard = |c: usize| s(c, S::MUTE) < 0.5 && (!solo || s(c, S::SOLO) > 0.5);
        let set = |c: usize| Set {
            cut: s(c, S::CUT),
            low: s(c, S::LOW),
            mid: s(c, S::MID),
            mid_at: s(c, S::MID_AT),
            high: s(c, S::HIGH),
            comp: s(c, S::COMP),
            snap: s(c, S::SNAP),
            drive: s(c, S::DRIVE),
        };
        let (mut ol, mut or) = ([0f32; SLICE], [0f32; SLICE]);
        let (mut pl, mut pr) = ([0f32; SLICE], [0f32; SLICE]);
        let sending = (0..CHANNELS).any(|c| s(c, S::SEND) > 0.001 && heard(c));
        let side = if v[P::SEEN_FROM] > 0.5 { -1.0 } else { 1.0 };
        let mut deliver = |c: usize, a: &[f32], b: &[f32], ol: &mut [f32; SLICE], or: &mut [f32; SLICE]| {
            let g = db(s(c, S::LEVEL)) * if s(c, S::LEVEL) <= -59.9 { 0.0 } else { 1.0 } * if s(c, S::FLIP) > 0.5 { -1.0 } else { 1.0 };
            let (gl, gr) = pan((s(c, S::PAN) * side).clamp(-1.0, 1.0));
            let send = s(c, S::SEND);
            for t in 0..n {
                ol[t] += a[t] * g * gl;
                or[t] += b[t] * g * gr;
            }
            if send > 0.001 {
                for t in 0..n {
                    pl[t] += a[t] * g.abs() * gl * send;
                    pr[t] += b[t] * g.abs() * gr * send;
                }
            }
        };
        let (rl, rr) = (l, r);
        if any || self.space_sleep < (self.rate * 0.4) as u32 {
            for c in 0..10 {
                if heard(c) {
                    self.strips[c].process(&mut mics[c][..n], None, &set(c), self.rate);
                    let m = mics[c];
                    deliver(c, &m[..n], &m[..n], &mut ol, &mut or);
                }
            }
            if heard(ABOVE) {
                self.strips[ABOVE].process(&mut l[..n], Some(&mut r[..n]), &set(ABOVE), self.rate);
                deliver(ABOVE, &l[..n], &r[..n], &mut ol, &mut or);
            }
        }
        // The room hears the whole kit.
        let kind = ROOM[v.pick(P::ROOM_KIND).min(7)];
        let size = v[P::ROOM_SIZE];
        let tail = (kind.1 * size + 0.5) * self.rate;
        self.space_sleep = if any { 0 } else { self.space_sleep.saturating_add(n as u32) };
        let far = v[P::ROOM_FAR];
        let room = Room {
            size: kind.0 * size,
            decay: kind.1 * size,
            predelay: kind.4 + 0.022 * far * size,
            damp: kind.3 * (1.25 - 0.5 * far),
            low: 60.0,
            diffusion: 0.85,
            motion: 0.05,
            early: kind.2 * (1.3 - 0.8 * far),
            width: 1.1,
            freeze: false,
        };
        if !heard(FAR) || s(FAR, S::LEVEL) <= -59.9 {
            self.space.rest();
        } else if (self.space_sleep as f32) >= tail {
            self.space.keep(&room);
        } else {
            let (mut a, mut b) = (rl.map(|x| x * 1.9), rr.map(|x| x * 1.9));
            let gate = v[P::GATE];
            let key = rl[..n].iter().zip(&rr[..n]).fold(0f32, |m, (x, y)| m.max(x.abs()).max(y.abs()));
            self.space.process(&mut a[..n], &mut b[..n], &room);
            if gate > 0.005 {
                // Open for a moment after every loud hit, then shut at once.
                if key > 0.10 {
                    self.gate.0 = (0.40 - 0.33 * gate) * self.rate;
                }
                self.gate.0 -= n as f32;
                let to = if self.gate.0 > 0.0 { 1.0 } else { 0.0 };
                let k = glide(if to > 0.5 { 0.001 } else { 0.012 }, self.rate);
                for t in 0..n {
                    self.gate.1 += (to - self.gate.1) * k;
                    a[t] *= self.gate.1;
                    b[t] *= self.gate.1;
                }
            }
            self.strips[FAR].process(&mut a[..n], Some(&mut b[..n]), &set(FAR), self.rate);
            deliver(FAR, &a[..n], &b[..n], &mut ol, &mut or);
        }
        self.plate_sleep = if any { 0 } else { self.plate_sleep.saturating_add(n as u32) };
        let room = Room {
            size: 0.42,
            decay: v[P::PLATE],
            predelay: 0.008,
            damp: 9500.0,
            low: 180.0,
            diffusion: 1.0,
            motion: 0.2,
            early: 0.0,
            width: 1.2,
            freeze: false,
        };
        if !sending {
            self.plate.rest();
        } else if (self.plate_sleep as f32) >= (v[P::PLATE] + 0.3) * self.rate {
            self.plate.keep(&room);
        } else {
            self.plate.process(&mut pl[..n], &mut pr[..n], &room);
            for t in 0..n {
                ol[t] += pl[t] * 1.3;
                or[t] += pr[t] * 1.3;
            }
        }

        // Drums need room above their average.
        for t in 0..n {
            io.l[t] = ol[t] * 0.62;
            io.r[t] = or[t] * 0.62;
        }
        self.bus.process(io.l, io.r, v[P::PRESS], v[P::HEAT], v[P::KIT_LEVEL], self.rate);

        for p in 0..PIECES {
            self.flash[p] *= 1.0 - n as f32 / (self.rate * 0.22);
            ctx.probe(p, self.flash[p]);
        }
        for c in 0..CHANNELS {
            ctx.probe(40 + c, self.strips[c].level);
        }
        ctx.probe(60, self.plates[0].open);
    }
}
