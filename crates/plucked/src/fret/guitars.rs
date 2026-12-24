//! The instruments: strings, bodies, coils and how they are usually tuned.

use crate::parts::wood::{self, Body};

/// Strings from the lowest to the highest.
#[derive(Clone, Copy, Debug)]
pub struct Strings {
    pub name: &'static str,
    /// Seconds until the bass and the treble at 4 kHz have faded by 60 dB, for the lowest and the
    /// highest string.
    pub low: (f32, f32),
    pub high: (f32, f32),
    /// Stiffness of the wound and of the plain strings, in millionths.
    pub stiff: (f32, f32),
    /// How many strings are wound, from below, and how loud they squeak.
    pub wound: usize,
    pub squeak: f32,
    /// How round the edge of a pluck gets, because the string itself is thick and soft.
    pub soft: f32,
}

pub const STRINGS: &[Strings] = &[
    Strings { name: "Bronze", low: (8.0, 3.6), high: (1.3, 0.75), stiff: (60.0, 28.0), wound: 4, squeak: 1.0, soft: 1.0 },
    Strings { name: "Phosphor", low: (8.6, 3.8), high: (1.1, 0.7), stiff: (55.0, 28.0), wound: 4, squeak: 0.8, soft: 1.1 },
    Strings { name: "Silk and steel", low: (6.0, 3.0), high: (0.55, 0.45), stiff: (32.0, 24.0), wound: 4, squeak: 0.5, soft: 1.6 },
    Strings { name: "Nylon", low: (4.6, 2.3), high: (0.32, 0.16), stiff: (24.0, 40.0), wound: 3, squeak: 0.7, soft: 2.4 },
    Strings { name: "Gut", low: (3.2, 1.7), high: (0.18, 0.10), stiff: (30.0, 60.0), wound: 2, squeak: 0.3, soft: 3.0 },
    Strings { name: "Nickel", low: (13.0, 6.5), high: (1.7, 1.1), stiff: (46.0, 14.0), wound: 3, squeak: 0.5, soft: 1.0 },
    Strings { name: "Steel, bright", low: (13.0, 6.5), high: (2.6, 1.5), stiff: (50.0, 14.0), wound: 3, squeak: 0.6, soft: 0.8 },
    Strings { name: "Flat wound", low: (9.0, 5.0), high: (0.45, 0.6), stiff: (70.0, 20.0), wound: 4, squeak: 0.0, soft: 1.8 },
];
pub const STRING_NAMES: &[&str] =
    &["As built", "Bronze", "Phosphor", "Silk and steel", "Nylon", "Gut", "Nickel", "Steel, bright", "Flat wound"];

#[derive(Clone, Copy, Debug)]
pub struct Guitar {
    pub name: &'static str,
    pub body: Body,
    pub strings: usize,
    pub electric: bool,
    /// The usual coils, see [`COILS`].
    pub coil: usize,
    /// Two strings for every course.
    pub twelve: bool,
    /// How the player usually strikes it, see [`HANDS`], and where.
    pub hand: usize,
    pub place: f32,
    /// Semitones above a guitar.
    pub pitch: i32,
    /// Factor for how long it rings.
    pub sustain: f32,
    /// How far the open string is from the frets: low actions buzz.
    pub level: f32,
}

const FLAT: Guitar = Guitar {
    name: "",
    body: wood::DREADNOUGHT,
    strings: 1,
    electric: false,
    coil: 7,
    twelve: false,
    hand: 3,
    place: 0.17,
    pitch: 0,
    sustain: 1.0,
    level: 1.0,
};
const SOLID: Guitar = Guitar { electric: true, strings: 5, coil: 0, hand: 3, place: 0.14, sustain: 1.0, ..FLAT };

pub const GUITARS: &[Guitar] = &[
    Guitar { name: "Dreadnought", ..FLAT },
    Guitar { name: "Auditorium", body: wood::AUDITORIUM, ..FLAT },
    Guitar { name: "Jumbo", body: wood::JUMBO, strings: 0, ..FLAT },
    Guitar { name: "Parlour", body: wood::PARLOUR, strings: 2, place: 0.2, hand: 0, ..FLAT },
    Guitar { name: "Twelve strings", body: wood::JUMBO, strings: 1, twelve: true, ..FLAT },
    Guitar { name: "Classical", body: wood::CLASSICAL, strings: 3, hand: 1, place: 0.2, ..FLAT },
    Guitar { name: "Flamenco", body: wood::FLAMENCO, strings: 3, hand: 1, place: 0.12, sustain: 0.6, ..FLAT },
    Guitar { name: "Manouche", body: wood::GYPSY, strings: 2, hand: 4, place: 0.12, sustain: 0.6, ..FLAT },
    Guitar { name: "Archtop", body: wood::ARCHTOP, strings: 7, hand: 3, place: 0.2, sustain: 0.55, ..FLAT },
    Guitar { name: "Resonator", body: wood::RESONATOR, strings: 0, hand: 5, place: 0.14, sustain: 0.8, ..FLAT },
    Guitar { name: "Baritone acoustic", body: wood::JUMBO, strings: 1, pitch: -5, ..FLAT },
    Guitar { name: "Solid, single coils", ..SOLID },
    Guitar { name: "Solid, humbuckers", coil: 3, sustain: 1.15, ..SOLID },
    Guitar { name: "Plank, bright bridge", strings: 6, coil: 1, ..SOLID },
    Guitar { name: "Soap bars", coil: 2, ..SOLID },
    Guitar { name: "Semi-hollow", body: wood::ARCHTOP, coil: 3, sustain: 0.85, ..SOLID },
    Guitar { name: "Jazz box", body: wood::ARCHTOP, strings: 7, coil: 3, sustain: 0.55, place: 0.22, ..SOLID },
    Guitar { name: "Hollow, gold foil", body: wood::ARCHTOP, coil: 5, sustain: 0.7, ..SOLID },
    Guitar { name: "Electric twelve strings", coil: 0, twelve: true, ..SOLID },
    Guitar { name: "Baritone electric", coil: 3, pitch: -5, ..SOLID },
    Guitar { name: "Lap steel", strings: 6, coil: 2, hand: 5, place: 0.1, sustain: 1.4, ..SOLID },
];
pub const GUITAR_NAMES: &[&str] = &[
    "Dreadnought",
    "Auditorium",
    "Jumbo",
    "Parlour",
    "Twelve strings",
    "Classical",
    "Flamenco",
    "Manouche",
    "Archtop",
    "Resonator",
    "Baritone acoustic",
    "Solid, single coils",
    "Solid, humbuckers",
    "Plank, bright bridge",
    "Soap bars",
    "Semi-hollow",
    "Jazz box",
    "Hollow, gold foil",
    "Electric twelve strings",
    "Baritone electric",
    "Lap steel",
];

/// Coils: resonance with the usual cable, sharpness, level, how far apart two coils of one pickup
/// sit (share of the string), and how much they bend the wave.
pub const COILS: &[(&str, f32, f32, f32, f32, f32)] = &[
    ("Single coil", 4700.0, 2.1, 0.75, 0.0, 0.10),
    ("Bright single coil", 6100.0, 2.4, 0.70, 0.0, 0.10),
    ("Soap bar", 3700.0, 1.6, 1.00, 0.0, 0.16),
    ("Humbucker", 3000.0, 1.5, 1.15, 0.028, 0.14),
    ("Hot humbucker", 2300.0, 1.2, 1.55, 0.028, 0.2),
    ("Gold foil", 5200.0, 1.1, 0.8, 0.0, 0.12),
    ("Active", 7500.0, 0.8, 1.2, 0.02, 0.02),
    ("Piezo", 12_000.0, 0.7, 0.8, 0.0, 0.0),
];
pub const COIL_NAMES: &[&str] =
    &["As built", "Single coil", "Bright single coil", "Soap bar", "Humbucker", "Hot humbucker", "Gold foil", "Active", "Piezo"];

/// Places of the three coils as shares of the string from the bridge.
pub const COIL_PLACES: [f32; 3] = [0.245, 0.15, 0.062];
pub const SWITCH: &[&str] = &["Neck", "Neck and middle", "Middle", "Middle and bridge", "Bridge", "Neck and bridge", "Out of phase"];
pub const SWITCHED: [[f32; 3]; 7] =
    [[1.0, 0.0, 0.0], [0.6, 0.6, 0.0], [0.0, 1.0, 0.0], [0.0, 0.6, 0.6], [0.0, 0.0, 1.15], [0.6, 0.0, 0.65], [0.75, 0.0, -0.75]];

/// What touches the string: edge in milliseconds, scratch, how much it moves sideways, and how
/// long it rests on the string.
pub const HANDS: &[(&str, f32, f32, f32, f32)] = &[
    ("Fingertips", 0.62, 0.02, 0.80, 0.5),
    ("Nails", 0.25, 0.05, 0.75, 0.5),
    ("Thin pick", 0.10, 0.16, 0.45, 0.7),
    ("Pick", 0.13, 0.10, 0.5, 0.8),
    ("Heavy pick", 0.18, 0.07, 0.55, 0.9),
    ("Thumb pick", 0.16, 0.09, 0.7, 0.8),
    ("Thumb", 1.0, 0.01, 0.85, 0.4),
];
pub const HAND_NAMES: &[&str] = &["As usual", "Fingertips", "Nails", "Thin pick", "Pick", "Heavy pick", "Thumb pick", "Thumb"];

/// Notes of the open strings.
pub const TUNINGS: &[(&str, [i32; 6])] = &[
    ("Standard", [40, 45, 50, 55, 59, 64]),
    ("Drop D", [38, 45, 50, 55, 59, 64]),
    ("Half a step down", [39, 44, 49, 54, 58, 63]),
    ("A step down", [38, 43, 48, 53, 57, 62]),
    ("Drop C", [36, 43, 48, 53, 57, 62]),
    ("DADGAD", [38, 45, 50, 55, 57, 62]),
    ("Open D", [38, 45, 50, 54, 57, 62]),
    ("Open G", [38, 43, 50, 55, 59, 62]),
    ("Open E", [40, 47, 52, 56, 59, 64]),
    ("Open C", [36, 43, 48, 55, 60, 64]),
    ("Double drop D", [38, 45, 50, 55, 59, 62]),
    ("Lute", [40, 45, 50, 54, 59, 64]),
    ("High strung", [52, 57, 62, 67, 59, 64]),
    ("All fourths", [40, 45, 50, 55, 60, 65]),
];
pub const TUNING_NAMES: &[&str] = &[
    "Standard",
    "Drop D",
    "Half a step down",
    "A step down",
    "Drop C",
    "DADGAD",
    "Open D",
    "Open G",
    "Open E",
    "Open C",
    "Double drop D",
    "Lute",
    "High strung",
    "All fourths",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lists_of_names_belong_to_the_data() {
        assert!(GUITARS.iter().map(|g| g.name).eq(GUITAR_NAMES.iter().copied()));
        assert!(TUNINGS.iter().map(|g| g.0).eq(TUNING_NAMES.iter().copied()));
        assert!(STRINGS.iter().map(|g| g.name).eq(STRING_NAMES[1..].iter().copied()));
        assert!(COILS.iter().map(|g| g.0).eq(COIL_NAMES[1..].iter().copied()));
        assert!(HANDS.iter().map(|g| g.0).eq(HAND_NAMES[1..].iter().copied()));
    }
}
