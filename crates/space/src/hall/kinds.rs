//! What makes the algorithms different from each other.

use super::first::Course;
use super::tank::{BANDS, Motion};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum How {
    /// Lines that feed each other.
    Tank,
    /// A burst whose loudness follows a course.
    Burst(Course),
    Springs,
    /// Convolution with a calculated space, or with the player's own response.
    Place,
    Own,
}

/// What the window draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sight {
    Room,
    Stage,
    Tiles,
    Hall,
    Opera,
    Arena,
    Sheet,
    Foil,
    Coils,
    Church,
    Cathedral,
    Cave,
    Canyon,
    Tunnel,
    Gate,
    Reverse,
    Bloom,
    Stairs,
    Endless,
    Chance,
    Racks,
    Wave,
    Booth,
    Trees,
    Disc,
}

#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub name: &'static str,
    pub about: &'static str,
    pub how: How,
    pub sight: Sight,
    /// Metres at a size of 100 %: wide, high, deep.
    pub room: [f32; 3],
    pub walls: f32,
    /// Share of the first reflections.
    pub early: f32,
    /// Shortest and longest line in ms.
    pub lines: (f32, f32),
    /// All-passes in the lines: shortest and longest in ms, and strength.
    pub blurs: (f32, f32, f32),
    /// All-passes before the lines: number, longest in ms, strength.
    pub smear: (usize, f32, f32),
    pub mixing: f32,
    /// Time in ms over which the sound gets into the lines, as it does in a large space.
    pub build: f32,
    /// Part of the smeared input that is heard at once.
    pub direct: f32,
    /// Decay in the nine bands relative to the knob.
    pub tilt: [f32; BANDS],
    /// Speed and depth relative to the knobs, and how it moves.
    pub speed: f32,
    pub depth: f32,
    pub motion: Motion,
    /// All-passes that draw high and low tones apart, as in a sheet of steel.
    pub spread: usize,
    /// Bits and bandwidth of an old converter, 0 for none.
    pub bits: f32,
    pub band: f32,
    /// Correction so that all are about equally loud.
    pub level: f32,
}

const AIR: [f32; BANDS] = [1.0, 1.0, 1.0, 1.0, 1.0, 0.95, 0.82, 0.62, 0.40];
const STONE: [f32; BANDS] = [1.15, 1.15, 1.12, 1.08, 1.0, 0.85, 0.62, 0.38, 0.2];
const HARD: [f32; BANDS] = [0.8, 0.85, 0.95, 1.0, 1.0, 1.0, 0.95, 0.85, 0.65];
const STEEL: [f32; BANDS] = [1.5, 1.4, 1.25, 1.1, 1.0, 0.9, 0.78, 0.62, 0.45];
const DARK: [f32; BANDS] = [1.1, 1.1, 1.1, 1.05, 1.0, 0.8, 0.5, 0.28, 0.16];
const OPEN: [f32; BANDS] = [1.0, 1.0, 1.0, 1.0, 0.95, 0.75, 0.5, 0.3, 0.18];
const EVEN: [f32; BANDS] = [0.9, 1.0, 1.0, 1.0, 1.0, 1.0, 0.95, 0.88, 0.72];

const BASE: Kind = Kind {
    name: "",
    about: "",
    how: How::Tank,
    sight: Sight::Hall,
    room: [20.0, 14.0, 34.0],
    walls: 0.8,
    early: 1.0,
    lines: (31.0, 97.0),
    blurs: (4.0, 11.0, 0.5),
    smear: (6, 13.0, 0.62),
    mixing: 1.0,
    build: 0.0,
    direct: 0.0,
    tilt: AIR,
    speed: 1.0,
    depth: 1.0,
    motion: Motion::Sine,
    spread: 0,
    bits: 0.0,
    band: 0.0,
    level: 1.0,
};

pub const KINDS: &[Kind] = &[
    Kind {
        name: "Small room",
        about: "Close walls, over quickly",
        sight: Sight::Room,
        room: [4.2, 2.7, 5.6],
        walls: 0.78,
        early: 1.3,
        lines: (7.3, 23.0),
        blurs: (1.9, 4.9, 0.5),
        smear: (4, 4.7, 0.55),
        tilt: AIR,
        depth: 0.35,
        level: 0.85,
        ..BASE
    },
    Kind {
        name: "Wooden room",
        about: "Warm, with a clear first moment",
        sight: Sight::Stage,
        room: [8.5, 4.4, 12.0],
        walls: 0.82,
        early: 1.2,
        lines: (13.0, 39.0),
        blurs: (3.1, 7.9, 0.5),
        smear: (5, 7.1, 0.6),
        tilt: [0.9, 1.0, 1.1, 1.12, 1.0, 0.88, 0.66, 0.46, 0.3],
        depth: 0.4,
        level: 0.87,
        ..BASE
    },
    Kind {
        name: "Drum room",
        about: "Bright, hard and dense at once",
        sight: Sight::Tiles,
        room: [6.4, 4.0, 8.2],
        walls: 0.93,
        early: 1.5,
        lines: (9.7, 27.0),
        blurs: (2.3, 6.1, 0.55),
        smear: (6, 5.3, 0.66),
        direct: 0.35,
        tilt: HARD,
        depth: 0.25,
        level: 0.6,
        ..BASE
    },
    Kind {
        name: "Ambience",
        about: "Mostly reflections, hardly a tail",
        sight: Sight::Room,
        room: [9.0, 4.0, 11.0],
        walls: 0.88,
        early: 2.3,
        lines: (9.0, 31.0),
        blurs: (2.9, 7.3, 0.5),
        smear: (5, 9.0, 0.6),
        tilt: AIR,
        depth: 0.4,
        level: 0.47,
        ..BASE
    },
    Kind {
        name: "Echo chamber",
        about: "Dense and even, without a shape",
        sight: Sight::Room,
        room: [6.0, 3.4, 9.5],
        walls: 0.95,
        early: 0.35,
        lines: (17.0, 53.0),
        blurs: (4.3, 13.0, 0.6),
        smear: (8, 11.0, 0.68),
        direct: 0.25,
        tilt: EVEN,
        depth: 0.3,
        ..BASE
    },
    Kind {
        name: "Tiled chamber",
        about: "Bright chamber with a ringing edge",
        sight: Sight::Tiles,
        room: [4.6, 3.1, 7.0],
        walls: 0.96,
        early: 0.7,
        lines: (15.0, 47.0),
        blurs: (2.3, 7.1, 0.55),
        smear: (6, 6.1, 0.66),
        direct: 0.3,
        tilt: HARD,
        depth: 0.6,
        level: 0.85,
        ..BASE
    },
    Kind {
        name: "Concert hall",
        about: "Grows slowly, moves gently",
        sight: Sight::Hall,
        room: [22.0, 17.0, 42.0],
        walls: 0.84,
        early: 0.9,
        lines: (37.0, 109.0),
        blurs: (5.3, 14.0, 0.5),
        smear: (6, 17.0, 0.62),
        build: 38.0,
        tilt: AIR,
        ..BASE
    },
    Kind {
        name: "Bright hall",
        about: "Open treble, wide movement",
        sight: Sight::Hall,
        room: [18.0, 13.0, 32.0],
        walls: 0.88,
        early: 0.8,
        lines: (29.0, 89.0),
        blurs: (4.7, 11.0, 0.5),
        smear: (6, 13.0, 0.62),
        build: 18.0,
        tilt: EVEN,
        speed: 1.3,
        depth: 1.5,
        level: 0.89,
        ..BASE
    },
    Kind {
        name: "Opera house",
        about: "Soft velvet, dark and close",
        sight: Sight::Opera,
        room: [24.0, 19.0, 30.0],
        walls: 0.66,
        early: 0.9,
        lines: (31.0, 97.0),
        blurs: (7.0, 17.0, 0.58),
        smear: (8, 19.0, 0.68),
        build: 22.0,
        tilt: DARK,
        depth: 1.1,
        motion: Motion::Sine,
        level: 1.3,
        ..BASE
    },
    Kind {
        name: "Arena",
        about: "Enormous, with single far walls",
        sight: Sight::Arena,
        room: [70.0, 26.0, 95.0],
        walls: 0.72,
        early: 1.5,
        lines: (71.0, 173.0),
        blurs: (9.0, 23.0, 0.5),
        smear: (4, 23.0, 0.55),
        build: 110.0,
        tilt: OPEN,
        depth: 1.2,
        level: 0.92,
        ..BASE
    },
    Kind {
        name: "Steel plate",
        about: "Dense from the start, no room at all",
        sight: Sight::Sheet,
        early: 0.0,
        lines: (23.0, 71.0),
        blurs: (3.7, 11.0, 0.62),
        smear: (6, 7.3, 0.68),
        direct: 0.55,
        tilt: STEEL,
        depth: 0.7,
        spread: 26,
        level: 1.2,
        ..BASE
    },
    Kind {
        name: "Gold foil",
        about: "Short, silky, very smooth plate",
        sight: Sight::Foil,
        early: 0.0,
        lines: (17.0, 53.0),
        blurs: (5.1, 12.0, 0.66),
        smear: (8, 9.7, 0.7),
        direct: 0.6,
        tilt: [0.9, 1.0, 1.05, 1.05, 1.0, 0.92, 0.8, 0.66, 0.5],
        depth: 1.1,
        motion: Motion::Sine,
        spread: 10,
        level: 1.17,
        ..BASE
    },
    Kind {
        name: "Springs",
        about: "Four coils that drip and boing",
        how: How::Springs,
        sight: Sight::Coils,
        early: 0.0,
        tilt: [0.8, 0.9, 1.0, 1.0, 1.0, 0.95, 0.85, 0.7, 0.5],
        level: 0.95,
        ..BASE
    },
    Kind {
        name: "Church",
        about: "Stone, a late and long answer",
        sight: Sight::Church,
        room: [14.0, 15.0, 36.0],
        walls: 0.93,
        early: 0.7,
        lines: (43.0, 131.0),
        blurs: (7.0, 19.0, 0.55),
        smear: (6, 23.0, 0.65),
        build: 65.0,
        tilt: STONE,
        depth: 0.5,
        level: 1.1,
        ..BASE
    },
    Kind {
        name: "Cathedral",
        about: "Rises like a wave, dark at the end",
        sight: Sight::Cathedral,
        room: [34.0, 36.0, 115.0],
        walls: 0.94,
        early: 0.35,
        lines: (67.0, 191.0),
        blurs: (13.0, 31.0, 0.6),
        smear: (8, 41.0, 0.68),
        build: 190.0,
        tilt: STONE,
        depth: 0.6,
        motion: Motion::Drift,
        level: 1.45,
        ..BASE
    },
    Kind {
        name: "Cave",
        about: "Uneven rock, single drops of echo",
        sight: Sight::Cave,
        room: [16.0, 9.0, 48.0],
        walls: 0.9,
        early: 1.6,
        lines: (47.0, 167.0),
        blurs: (3.0, 9.0, 0.3),
        smear: (2, 7.0, 0.45),
        mixing: 0.42,
        build: 90.0,
        tilt: [1.3, 1.25, 1.2, 1.1, 1.0, 0.8, 0.55, 0.35, 0.2],
        depth: 0.2,
        level: 0.47,
        ..BASE
    },
    Kind {
        name: "Canyon",
        about: "Far walls that answer one by one",
        sight: Sight::Canyon,
        room: [130.0, 60.0, 210.0],
        walls: 0.6,
        early: 2.2,
        lines: (143.0, 397.0),
        blurs: (17.0, 43.0, 0.45),
        smear: (3, 19.0, 0.5),
        mixing: 0.26,
        build: 240.0,
        tilt: OPEN,
        depth: 0.25,
        motion: Motion::Drift,
        level: 0.79,
        ..BASE
    },
    Kind {
        name: "Tunnel",
        about: "A pipe with fluttering ends",
        sight: Sight::Tunnel,
        room: [6.0, 5.0, 90.0],
        walls: 0.95,
        early: 1.2,
        lines: (24.0, 33.0),
        blurs: (9.0, 27.0, 0.6),
        smear: (4, 9.0, 0.6),
        mixing: 0.55,
        build: 30.0,
        tilt: [1.4, 1.35, 1.25, 1.1, 1.0, 0.8, 0.55, 0.32, 0.18],
        depth: 0.15,
        level: 0.45,
        ..BASE
    },
    Kind {
        name: "Gate",
        about: "A wall of echo that is cut off",
        how: How::Burst(Course::Gate),
        sight: Sight::Gate,
        early: 0.0,
        smear: (4, 7.0, 0.6),
        tilt: [1.0; BANDS],
        depth: 0.5,
        level: 1.23,
        ..BASE
    },
    Kind {
        name: "Reverse",
        about: "Swells up and stops",
        how: How::Burst(Course::Reverse),
        sight: Sight::Reverse,
        early: 0.0,
        smear: (4, 9.0, 0.6),
        tilt: [1.0; BANDS],
        depth: 0.5,
        level: 1.7,
        ..BASE
    },
    Kind {
        name: "Bloom",
        about: "Opens over a whole second",
        sight: Sight::Bloom,
        early: 0.0,
        lines: (59.0, 181.0),
        blurs: (29.0, 57.0, 0.7),
        smear: (8, 89.0, 0.72),
        build: 700.0,
        tilt: EVEN,
        depth: 1.2,
        motion: Motion::Drift,
        level: 1.7,
        ..BASE
    },
    Kind {
        name: "Shimmer",
        about: "Each round climbs up in pitch",
        sight: Sight::Stairs,
        early: 0.0,
        lines: (41.0, 127.0),
        blurs: (11.0, 29.0, 0.65),
        smear: (8, 43.0, 0.7),
        build: 120.0,
        tilt: EVEN,
        depth: 1.2,
        level: 1.4,
        ..BASE
    },
    Kind {
        name: "Endless",
        about: "Keeps everything until you play more",
        sight: Sight::Endless,
        early: 0.0,
        lines: (53.0, 151.0),
        blurs: (17.0, 41.0, 0.62),
        smear: (8, 47.0, 0.7),
        build: 160.0,
        tilt: [1.0; BANDS],
        depth: 0.8,
        motion: Motion::Drift,
        level: 1.0,
        ..BASE
    },
    Kind {
        name: "Random space",
        about: "Every line wanders on its own",
        sight: Sight::Chance,
        room: [26.0, 15.0, 38.0],
        early: 0.4,
        lines: (33.0, 113.0),
        blurs: (7.0, 23.0, 0.6),
        smear: (8, 23.0, 0.66),
        build: 45.0,
        tilt: EVEN,
        speed: 1.0,
        depth: 2.6,
        motion: Motion::Chaos,
        level: 1.2,
        ..BASE
    },
    Kind {
        name: "First digital",
        about: "Coarse steps, few echoes, much charm",
        sight: Sight::Racks,
        room: [20.0, 12.0, 30.0],
        early: 0.6,
        lines: (61.0, 139.0),
        blurs: (1.0, 2.0, 0.0),
        smear: (3, 11.0, 0.55),
        mixing: 0.8,
        build: 25.0,
        tilt: [1.0, 1.1, 1.1, 1.05, 1.0, 0.85, 0.6, 0.35, 0.2],
        speed: 0.8,
        depth: 2.2,
        bits: 11.0,
        band: 8000.0,
        level: 1.6,
        ..BASE
    },
    Kind {
        name: "Studio rack",
        about: "Lush, grainy, always in motion",
        sight: Sight::Racks,
        room: [21.0, 14.0, 33.0],
        early: 0.5,
        lines: (41.0, 119.0),
        blurs: (5.0, 13.0, 0.5),
        smear: (4, 15.0, 0.6),
        build: 30.0,
        tilt: [1.2, 1.2, 1.15, 1.05, 1.0, 0.9, 0.72, 0.5, 0.3],
        speed: 1.4,
        depth: 2.6,
        bits: 14.0,
        band: 13_000.0,
        level: 1.6,
        ..BASE
    },
    Kind {
        name: "Calculated space",
        about: "Every reflection of a real place",
        how: How::Place,
        sight: Sight::Wave,
        early: 0.0,
        smear: (0, 1.0, 0.0),
        level: 1.45,
        ..BASE
    },
    Kind {
        name: "Own response",
        about: "Your recording of a space, as WAV",
        how: How::Own,
        sight: Sight::Wave,
        early: 0.0,
        smear: (0, 1.0, 0.0),
        level: 1.45,
        ..BASE
    },
];

pub const NAMES: &[&str] = &{
    let mut out = [""; KINDS.len()];
    let mut i = 0;
    while i < out.len() {
        out[i] = KINDS[i].name;
        i += 1;
    }
    out
};

/// Colours of whole periods.
pub struct Era {
    /// Bandwidth in Hz and bits, 0 for as good as today.
    pub band: f32,
    pub bits: f32,
    /// The lines move in whole samples.
    pub stepped: bool,
    /// Extra movement.
    pub motion: f32,
    /// Tubes and transformers.
    pub warm: f32,
    /// Low corner in Hz.
    pub low: f32,
}

pub const ERA_NAMES: &[&str] = &["Today", "Nineties", "Eighties", "Seventies", "Sixties", "Toy"];
pub const ERAS: &[Era] = &[
    Era { band: 0.0, bits: 0.0, stepped: false, motion: 1.0, warm: 0.0, low: 0.0 },
    Era { band: 17_000.0, bits: 16.0, stepped: false, motion: 1.1, warm: 0.0, low: 20.0 },
    Era { band: 12_500.0, bits: 14.0, stepped: false, motion: 1.6, warm: 0.0, low: 30.0 },
    Era { band: 8000.0, bits: 11.5, stepped: true, motion: 1.4, warm: 0.0, low: 50.0 },
    Era { band: 6500.0, bits: 0.0, stepped: false, motion: 0.7, warm: 0.75, low: 110.0 },
    Era { band: 4200.0, bits: 8.0, stepped: true, motion: 1.0, warm: 0.3, low: 180.0 },
];
