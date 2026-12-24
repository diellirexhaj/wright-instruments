//! The basses, their strings and their coils.

use crate::parts::wood::{self, Body};

#[derive(Clone, Copy, Debug)]
pub struct Bass {
    pub name: &'static str,
    pub shape: Shape,
    /// The usual strings, see [`STRINGS`].
    pub strings: usize,
    /// Two pickups, see [`COILS`], and their places from the bridge as shares of the string.
    pub coils: [(usize, f32); 2],
    /// How loud each is when the instrument leaves the shop.
    pub mix: (f32, f32),
    pub frets: bool,
    pub body: Body,
    /// How much of the body a microphone hears.
    pub air: f32,
    pub sustain: f32,
    /// Length of the string against 34 inches: longer strings are stiffer to the touch and purer.
    pub scale: f32,
    /// Built-in electronics: raises bass and treble.
    pub active: bool,
}

/// How it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Classic,
    Slim,
    Modern,
    Hollow,
    Violin,
    Stick,
    Box,
    Upright,
}

const WOOD: Bass = Bass {
    name: "",
    shape: Shape::Classic,
    strings: 0,
    coils: [(1, 0.175), (0, 0.075)],
    mix: (1.0, 0.0),
    frets: true,
    body: wood::DREADNOUGHT,
    air: 0.0,
    sustain: 1.0,
    scale: 1.0,
    active: false,
};

pub const BASSES: &[Bass] = &[
    Bass { name: "Split coil", ..WOOD },
    Bass { name: "Two single coils", shape: Shape::Slim, coils: [(0, 0.195), (0, 0.072)], mix: (1.0, 1.0), ..WOOD },
    Bass { name: "Split and single", coils: [(1, 0.175), (0, 0.07)], mix: (1.0, 0.8), ..WOOD },
    Bass { name: "One big humbucker", coils: [(2, 0.105), (2, 0.105)], mix: (1.0, 0.0), active: true, strings: 1, ..WOOD },
    Bass {
        name: "Two soap bars, active",
        shape: Shape::Modern,
        coils: [(3, 0.185), (3, 0.08)],
        mix: (1.0, 1.0),
        active: true,
        strings: 1,
        sustain: 1.2,
        ..WOOD
    },
    Bass {
        name: "Neck through, 35 inches",
        shape: Shape::Modern,
        coils: [(3, 0.17), (3, 0.07)],
        mix: (0.8, 1.0),
        active: true,
        strings: 1,
        sustain: 1.35,
        scale: 1.03,
        ..WOOD
    },
    Bass { name: "British, bright", shape: Shape::Slim, coils: [(4, 0.21), (4, 0.085)], mix: (0.8, 1.0), strings: 1, ..WOOD },
    Bass {
        name: "Short, mudbucker",
        shape: Shape::Classic,
        coils: [(5, 0.27), (2, 0.08)],
        mix: (1.0, 0.25),
        strings: 2,
        sustain: 0.8,
        scale: 0.9,
        ..WOOD
    },
    Bass {
        name: "Violin body",
        shape: Shape::Violin,
        coils: [(6, 0.29), (6, 0.1)],
        mix: (1.0, 0.5),
        strings: 2,
        body: wood::ARCHTOP,
        air: 0.2,
        sustain: 0.55,
        scale: 0.9,
        ..WOOD
    },
    Bass {
        name: "Semi-hollow, short",
        shape: Shape::Hollow,
        coils: [(5, 0.24), (6, 0.09)],
        mix: (1.0, 0.5),
        strings: 2,
        body: wood::ARCHTOP,
        air: 0.25,
        sustain: 0.65,
        scale: 0.9,
        ..WOOD
    },
    Bass { name: "Lipstick coils", shape: Shape::Hollow, coils: [(4, 0.2), (4, 0.1)], mix: (1.0, 1.0), sustain: 0.75, scale: 0.9, ..WOOD },
    Bass {
        name: "Without a head, graphite",
        shape: Shape::Stick,
        coils: [(3, 0.165), (3, 0.075)],
        mix: (1.0, 1.0),
        active: true,
        strings: 1,
        sustain: 1.5,
        ..WOOD
    },
    Bass { name: "Student's first", coils: [(0, 0.15), (0, 0.07)], mix: (1.0, 0.0), sustain: 0.7, scale: 0.93, ..WOOD },
    Bass {
        name: "Piezo only",
        shape: Shape::Modern,
        coils: [(7, 0.0), (7, 0.0)],
        mix: (1.0, 0.0),
        active: true,
        strings: 1,
        sustain: 1.2,
        ..WOOD
    },
    Bass {
        name: "Fretless, two single coils",
        shape: Shape::Slim,
        coils: [(0, 0.195), (0, 0.072)],
        mix: (0.7, 1.0),
        frets: false,
        sustain: 0.85,
        ..WOOD
    },
    Bass {
        name: "Fretless, split coil and flats",
        coils: [(1, 0.175), (0, 0.07)],
        mix: (1.0, 0.0),
        frets: false,
        strings: 3,
        sustain: 0.8,
        ..WOOD
    },
    Bass {
        name: "Fretless, modern",
        shape: Shape::Modern,
        coils: [(3, 0.175), (3, 0.075)],
        mix: (0.6, 1.0),
        frets: false,
        active: true,
        strings: 2,
        ..WOOD
    },
    Bass {
        name: "Acoustic bass guitar",
        shape: Shape::Box,
        coils: [(7, 0.0), (7, 0.0)],
        mix: (1.0, 0.0),
        strings: 4,
        body: wood::JUMBO,
        air: 1.0,
        sustain: 0.6,
        ..WOOD
    },
    Bass {
        name: "Acoustic, fretless",
        shape: Shape::Box,
        coils: [(7, 0.0), (7, 0.0)],
        mix: (1.0, 0.0),
        strings: 5,
        body: wood::JUMBO,
        air: 1.0,
        sustain: 0.5,
        frets: false,
        ..WOOD
    },
    Bass {
        name: "Upright, steel",
        shape: Shape::Upright,
        coils: [(7, 0.0), (7, 0.0)],
        mix: (1.0, 0.0),
        strings: 6,
        body: wood::DOUBLE_BASS,
        air: 1.0,
        sustain: 0.42,
        scale: 1.22,
        frets: false,
        ..WOOD
    },
    Bass {
        name: "Upright, gut",
        shape: Shape::Upright,
        coils: [(7, 0.0), (7, 0.0)],
        mix: (1.0, 0.0),
        strings: 7,
        body: wood::DOUBLE_BASS,
        air: 1.0,
        sustain: 0.36,
        scale: 1.22,
        frets: false,
        ..WOOD
    },
    Bass {
        name: "Upright, electric",
        shape: Shape::Stick,
        coils: [(7, 0.0), (3, 0.09)],
        mix: (1.0, 0.35),
        strings: 6,
        sustain: 0.8,
        scale: 1.2,
        frets: false,
        ..WOOD
    },
];
pub const NAMES: &[&str] = &[
    "Split coil",
    "Two single coils",
    "Split and single",
    "One big humbucker",
    "Two soap bars, active",
    "Neck through, 35 inches",
    "British, bright",
    "Short, mudbucker",
    "Violin body",
    "Semi-hollow, short",
    "Lipstick coils",
    "Without a head, graphite",
    "Student's first",
    "Piezo only",
    "Fretless, two single coils",
    "Fretless, split coil and flats",
    "Fretless, modern",
    "Acoustic bass guitar",
    "Acoustic, fretless",
    "Upright, steel",
    "Upright, gut",
    "Upright, electric",
];

/// Seconds of ringing for the lowest and the highest string (whole, at 4 kHz), stiffness in
/// millionths, roundness of the attack, and noise under the fingers.
#[derive(Clone, Copy, Debug)]
pub struct Strings {
    pub name: &'static str,
    pub low: (f32, f32),
    pub high: (f32, f32),
    pub stiff: f32,
    pub soft: f32,
    pub squeak: f32,
}

pub const STRINGS: &[Strings] = &[
    Strings { name: "Nickel, round", low: (13.0, 9.0), high: (1.0, 0.9), stiff: 130.0, soft: 1.0, squeak: 0.8 },
    Strings { name: "Steel, round", low: (14.0, 10.0), high: (1.9, 1.5), stiff: 140.0, soft: 0.8, squeak: 1.0 },
    Strings { name: "Half round", low: (11.0, 7.5), high: (0.55, 0.55), stiff: 150.0, soft: 1.3, squeak: 0.4 },
    Strings { name: "Flat wound", low: (8.0, 5.5), high: (0.22, 0.26), stiff: 170.0, soft: 1.9, squeak: 0.05 },
    Strings { name: "Bronze", low: (7.0, 5.0), high: (0.8, 0.7), stiff: 150.0, soft: 1.0, squeak: 1.0 },
    Strings { name: "Tape wound nylon", low: (6.0, 4.2), high: (0.12, 0.13), stiff: 90.0, soft: 2.4, squeak: 0.05 },
    Strings { name: "Steel for uprights", low: (9.0, 6.0), high: (0.26, 0.28), stiff: 190.0, soft: 1.8, squeak: 0.1 },
    Strings { name: "Gut", low: (5.0, 3.2), high: (0.08, 0.09), stiff: 110.0, soft: 3.2, squeak: 0.1 },
];
pub const STRING_NAMES: &[&str] =
    &["As built", "Nickel, round", "Steel, round", "Half round", "Flat wound", "Bronze", "Tape wound nylon", "Steel for uprights", "Gut"];

/// Resonance with the usual cable, sharpness, level, width of the pickup as a share of the
/// string, and how much it bends the wave.
pub const COILS: &[(&str, f32, f32, f32, f32, f32)] = &[
    ("Single coil", 4600.0, 1.8, 0.85, 0.0, 0.10),
    ("Split coil", 3400.0, 1.5, 1.15, 0.0, 0.14),
    ("Big humbucker", 3900.0, 1.4, 1.3, 0.045, 0.12),
    ("Soap bar", 5800.0, 0.9, 1.0, 0.03, 0.05),
    ("Bright coil", 6400.0, 1.7, 0.8, 0.0, 0.08),
    ("Mudbucker", 1700.0, 0.9, 1.5, 0.05, 0.2),
    ("Staple coil", 4100.0, 1.2, 0.9, 0.03, 0.1),
    ("Piezo", 9000.0, 0.7, 0.9, 0.0, 0.0),
    ("Stacked coil", 5000.0, 1.1, 0.75, 0.0, 0.05),
    ("Hot, ceramic", 2700.0, 2.3, 1.7, 0.03, 0.22),
    ("Clean, active", 11_000.0, 0.75, 0.95, 0.025, 0.02),
    ("Fat single coil", 2900.0, 1.1, 1.15, 0.012, 0.18),
    ("Filter coil", 7600.0, 2.2, 0.8, 0.055, 0.07),
    ("Very wide", 4400.0, 0.9, 1.2, 0.085, 0.1),
];
pub const COIL_NAMES: &[&str] = &[
    "As built",
    "Single coil",
    "Split coil",
    "Big humbucker",
    "Soap bar",
    "Bright coil",
    "Mudbucker",
    "Staple coil",
    "Piezo",
    "Stacked coil",
    "Hot, ceramic",
    "Clean, active",
    "Fat single coil",
    "Filter coil",
    "Very wide",
];

/// Open strings from the lowest; -1 is not there. The bass has up to six.
pub const TUNINGS: &[(&str, [i32; 6])] = &[
    ("Four strings", [-1, 28, 33, 38, 43, -1]),
    ("Five, with a low B", [23, 28, 33, 38, 43, -1]),
    ("Six strings", [23, 28, 33, 38, 43, 48]),
    ("Five, with a high C", [-1, 28, 33, 38, 43, 48]),
    ("Drop D", [-1, 26, 33, 38, 43, -1]),
    ("Half a step down", [-1, 27, 32, 37, 42, -1]),
    ("A step down", [-1, 26, 31, 36, 41, -1]),
    ("Drop C", [-1, 24, 31, 36, 41, -1]),
    ("Four from B", [-1, 23, 28, 33, 38, -1]),
    ("Fifths", [-1, 24, 31, 38, 45, -1]),
    ("Piccolo", [-1, 40, 45, 50, 55, -1]),
];
pub const TUNING_NAMES: &[&str] = &[
    "Four strings",
    "Five, with a low B",
    "Six strings",
    "Five, with a high C",
    "Drop D",
    "Half a step down",
    "A step down",
    "Drop C",
    "Four from B",
    "Fifths",
    "Piccolo",
];

/// Edge in milliseconds, scratch, angle, how long it rests on the string.
pub const HANDS: &[(&str, f32, f32, f32, f32)] = &[
    ("Two fingers", 0.62, 0.015, 0.72, 0.9),
    ("First finger", 0.55, 0.015, 0.7, 0.95),
    ("Second finger", 0.75, 0.015, 0.75, 0.95),
    ("Thumb", 1.3, 0.006, 0.85, 0.6),
    ("Pick", 0.16, 0.09, 0.45, 0.85),
    ("Slap and pop", 0.3, 0.05, 0.3, 0.9),
];
pub const HAND_NAMES: &[&str] = &["Two fingers", "First finger", "Second finger", "Thumb", "Pick", "Slap and pop"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lists_of_names_belong_to_the_data() {
        assert!(BASSES.iter().map(|g| g.name).eq(NAMES.iter().copied()));
        assert!(TUNINGS.iter().map(|g| g.0).eq(TUNING_NAMES.iter().copied()));
        assert!(STRINGS.iter().map(|g| g.name).eq(STRING_NAMES[1..].iter().copied()));
        assert!(COILS.iter().map(|g| g.0).eq(COIL_NAMES[1..].iter().copied()));
        assert!(HANDS.iter().map(|g| g.0).eq(HAND_NAMES.iter().copied()));
    }
}
