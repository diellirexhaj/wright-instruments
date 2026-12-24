//! The plucked instruments of the world, as numbers.

use crate::parts::wood::{self, Body};

/// How it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Drum,
    Drop,
    Pear,
    Gourd,
    Small,
    Square,
    Triangle,
    Long,
    Harp,
    Lyre,
    Waisted,
    Trapeze,
}

#[derive(Clone, Copy, Debug)]
pub struct Lute {
    pub name: &'static str,
    pub shape: Shape,
    /// Strings with a neck, from the lowest place on it; -1 is not there. All of them -1 means one
    /// string for every note, as on a harp.
    pub open: [i32; 6],
    /// Strings next to each other that are plucked together: how many of the courses, from the
    /// first, have an octave instead of the same note. -1: single strings.
    pub pairs: i32,
    pub frets: bool,
    /// Seconds of ringing for the lowest and the highest string: whole, at 4 kHz.
    pub low: (f32, f32),
    pub high: (f32, f32),
    /// Stiffness in millionths.
    pub stiff: f32,
    pub body: Body,
    /// Distance from the bridge, edge of the finger or plectrum in milliseconds, its scratch, angle.
    pub place: f32,
    pub edge: f32,
    pub noise: f32,
    pub angle: f32,
    /// Flat bridge that lets the strings buzz.
    pub jawari: f32,
    /// How much the plectrum strikes the body.
    pub strike: f32,
    pub taraf: usize,
    /// Root of its usual tune, as a key.
    pub home: i32,
    /// Drone strings in semitones from there; 99 is not there.
    pub drones: [i32; 4],
    pub scale: &'static str,
}

const N: i32 = -1;
const ONE: [i32; 6] = [N; 6];
const NONE: [i32; 4] = [99; 4];

const WOOD: Lute = Lute {
    name: "",
    shape: Shape::Drop,
    open: [N, 55, 62, 69, 76, N],
    pairs: -1,
    frets: true,
    low: (5.0, 3.0),
    high: (1.0, 0.8),
    stiff: 60.0,
    body: wood::MANDOLIN,
    place: 0.16,
    edge: 0.16,
    noise: 0.08,
    angle: 0.4,
    jawari: 0.0,
    strike: 0.0,
    taraf: 0,
    drones: NONE,
    home: 60,
    scale: "Twelve equal steps",
};
const SKIN: Lute = Lute { shape: Shape::Drum, body: wood::BANJO, low: (1.9, 1.1), high: (0.75, 0.5), stiff: 40.0, strike: 0.15, ..WOOD };
const HARP: Lute = Lute {
    shape: Shape::Harp,
    open: ONE,
    body: wood::HARP,
    low: (7.0, 2.2),
    high: (0.6, 0.45),
    stiff: 45.0,
    place: 0.36,
    edge: 0.7,
    noise: 0.01,
    angle: 0.15,
    ..WOOD
};

pub const LUTES: &[Lute] = &[
    // Skin
    Lute { name: "Banjo, five strings", home: 55, open: [50, 55, 59, 62, 67, N], drones: [12, 7, 99, 99], edge: 0.13, ..SKIN },
    Lute { name: "Tenor banjo", home: 55, open: [N, 48, 55, 62, 69, N], ..SKIN },
    Lute { name: "Banjo with mandolin strings", home: 67, open: [N, 55, 62, 69, 76, N], pairs: 0, ..SKIN },
    Lute {
        name: "Shamisen",
        home: 62,
        shape: Shape::Square,
        open: [N, 50, 55, 62, N, N],
        frets: false,
        body: wood::SHAMISEN,
        low: (1.6, 0.8),
        high: (0.28, 0.25),
        jawari: 0.25,
        strike: 0.7,
        place: 0.13,
        edge: 0.12,
        noise: 0.14,
        scale: "In",
        ..SKIN
    },
    Lute {
        name: "Sanshin",
        home: 60,
        shape: Shape::Square,
        open: [N, 48, 53, 60, N, N],
        frets: false,
        body: wood::SHAMISEN,
        low: (1.3, 0.7),
        high: (0.14, 0.14),
        strike: 0.35,
        place: 0.2,
        edge: 0.4,
        scale: "Southern islands",
        ..SKIN
    },
    Lute {
        name: "Tar",
        home: 48,
        shape: Shape::Waisted,
        open: [N, 48, 55, 60, N, N],
        pairs: 1,
        body: wood::SHAMISEN,
        low: (3.2, 1.8),
        high: (0.9, 0.7),
        strike: 0.1,
        scale: "Shur",
        drones: [0, 12, 99, 99],
        ..SKIN
    },
    Lute {
        name: "Ngoni",
        home: 62,
        shape: Shape::Long,
        open: [N, 50, 57, 62, 69, N],
        frets: false,
        body: wood::KORA,
        low: (1.0, 0.6),
        high: (0.14, 0.12),
        place: 0.2,
        edge: 0.35,
        strike: 0.25,
        scale: "Five notes, minor",
        ..SKIN
    },
    // Small
    Lute { name: "Mandolin", home: 67, pairs: 0, ..WOOD },
    Lute {
        name: "Octave mandolin",
        home: 55,
        open: [N, 43, 50, 57, 64, N],
        pairs: 0,
        body: wood::PARLOUR,
        low: (7.0, 4.5),
        high: (1.2, 1.0),
        ..WOOD
    },
    Lute {
        name: "Ukulele",
        home: 60,
        shape: Shape::Small,
        open: [N, 67, 60, 64, 69, N],
        body: wood::UKULELE,
        low: (2.6, 1.8),
        high: (0.22, 0.22),
        stiff: 30.0,
        place: 0.27,
        edge: 0.45,
        noise: 0.02,
        angle: 0.55,
        ..WOOD
    },
    Lute {
        name: "Baritone ukulele",
        home: 55,
        shape: Shape::Small,
        open: [N, 50, 55, 59, 64, N],
        body: wood::UKULELE,
        low: (3.4, 2.4),
        high: (0.2, 0.22),
        stiff: 35.0,
        place: 0.27,
        edge: 0.55,
        noise: 0.02,
        angle: 0.55,
        ..WOOD
    },
    Lute {
        name: "Cavaquinho",
        home: 67,
        shape: Shape::Small,
        open: [N, 62, 67, 71, 74, N],
        body: wood::UKULELE,
        low: (3.0, 2.0),
        high: (0.9, 0.7),
        place: 0.2,
        ..WOOD
    },
    Lute {
        name: "Charango",
        home: 69,
        shape: Shape::Small,
        open: [67, 72, 76, 81, 76, N],
        pairs: 0,
        body: wood::UKULELE,
        low: (2.4, 1.6),
        high: (0.35, 0.3),
        stiff: 25.0,
        place: 0.24,
        edge: 0.28,
        noise: 0.03,
        scale: "Five notes, minor",
        ..WOOD
    },
    Lute {
        name: "Balalaika",
        home: 69,
        shape: Shape::Triangle,
        open: [N, 64, 64, 69, N, N],
        low: (2.8, 1.8),
        high: (0.6, 0.5),
        place: 0.24,
        edge: 0.3,
        scale: "Harmonic minor",
        drones: [7, 7, 99, 99],
        ..WOOD
    },
    Lute {
        name: "Contrabass balalaika",
        home: 45,
        shape: Shape::Triangle,
        open: [N, 28, 33, 38, N, N],
        body: wood::DOUBLE_BASS,
        low: (6.0, 4.0),
        high: (0.5, 0.45),
        stiff: 130.0,
        place: 0.22,
        edge: 0.5,
        scale: "Harmonic minor",
        ..WOOD
    },
    Lute {
        name: "Domra",
        home: 74,
        open: [N, 64, 69, 74, N, N],
        body: wood::BOWL,
        low: (2.8, 1.8),
        high: (0.7, 0.6),
        scale: "Harmonic minor",
        ..WOOD
    },
    // Long necks
    Lute {
        name: "Bouzouki, Greek",
        home: 50,
        shape: Shape::Pear,
        open: [N, 48, 53, 57, 62, N],
        pairs: 2,
        body: wood::BOWL,
        low: (6.0, 4.0),
        high: (1.5, 1.2),
        place: 0.13,
        scale: "Hijaz",
        drones: [0, 7, 99, 99],
        ..WOOD
    },
    Lute {
        name: "Baglamas",
        home: 62,
        shape: Shape::Pear,
        open: [N, 62, 69, 74, N, N],
        pairs: 1,
        body: wood::BOWL,
        low: (3.0, 2.0),
        high: (1.1, 0.9),
        scale: "Hijaz",
        drones: [0, 7, 99, 99],
        ..WOOD
    },
    Lute {
        name: "Bouzouki, Irish",
        home: 50,
        open: [N, 43, 50, 57, 62, N],
        pairs: 2,
        body: wood::AUDITORIUM,
        low: (9.0, 6.0),
        high: (1.6, 1.3),
        scale: "Mixolydian",
        drones: [0, 7, 99, 99],
        ..WOOD
    },
    Lute {
        name: "Saz, long neck",
        home: 57,
        shape: Shape::Pear,
        open: [N, 45, 50, 57, N, N],
        pairs: 2,
        body: wood::BOWL,
        low: (6.0, 4.2),
        high: (1.7, 1.4),
        place: 0.12,
        edge: 0.13,
        scale: "Huseyni",
        drones: [0, 5, 99, 99],
        ..WOOD
    },
    Lute {
        name: "Cura",
        home: 69,
        shape: Shape::Pear,
        open: [N, 57, 62, 69, N, N],
        pairs: 1,
        body: wood::BOWL,
        low: (3.4, 2.4),
        high: (1.2, 1.0),
        place: 0.12,
        edge: 0.12,
        scale: "Huseyni",
        drones: [0, 5, 99, 99],
        ..WOOD
    },
    Lute {
        name: "Çifteli",
        home: 64,
        shape: Shape::Pear,
        open: [N, 59, 64, N, N, N],
        body: wood::BOWL,
        low: (3.6, 2.6),
        high: (1.6, 1.3),
        place: 0.14,
        edge: 0.13,
        scale: "Phrygian",
        drones: [-5, 99, 99, 99],
        ..WOOD
    },
    Lute {
        name: "Sharki",
        home: 64,
        shape: Shape::Pear,
        open: [N, 54, 59, 64, N, N],
        pairs: 1,
        body: wood::BOWL,
        low: (4.6, 3.2),
        high: (1.6, 1.3),
        place: 0.14,
        edge: 0.14,
        scale: "Hijaz",
        drones: [-5, 0, 99, 99],
        ..WOOD
    },
    Lute {
        name: "Setar",
        home: 48,
        shape: Shape::Pear,
        open: [N, 48, 55, 60, N, N],
        pairs: 0,
        body: wood::BOWL,
        low: (4.4, 3.0),
        high: (1.0, 0.8),
        stiff: 30.0,
        edge: 0.22,
        place: 0.14,
        scale: "Homayun",
        drones: [0, 12, 99, 99],
        ..WOOD
    },
    Lute {
        name: "Dulcimer",
        home: 50,
        shape: Shape::Waisted,
        open: [N, 50, 57, 62, N, N],
        body: wood::DULCIMER,
        low: (6.0, 4.0),
        high: (1.5, 1.2),
        place: 0.18,
        scale: "Mixolydian",
        drones: [0, 7, 99, 99],
        ..WOOD
    },
    // Bowls without steel
    Lute {
        name: "Oud",
        home: 50,
        shape: Shape::Pear,
        open: [36, 41, 45, 50, 55, 60],
        pairs: 0,
        frets: false,
        body: wood::OUD,
        low: (3.4, 2.0),
        high: (0.16, 0.18),
        stiff: 40.0,
        place: 0.15,
        edge: 0.22,
        noise: 0.05,
        angle: 0.5,
        scale: "Bayati",
        drones: [0, -5, 99, 99],
        ..WOOD
    },
    Lute {
        name: "Lute, renaissance",
        home: 55,
        shape: Shape::Pear,
        open: [43, 48, 53, 57, 62, 67],
        pairs: 2,
        body: wood::OUD,
        low: (4.6, 2.6),
        high: (0.2, 0.2),
        stiff: 30.0,
        place: 0.2,
        edge: 0.6,
        noise: 0.01,
        angle: 0.6,
        scale: "Dorian",
        ..WOOD
    },
    Lute {
        name: "Pipa",
        home: 50,
        shape: Shape::Pear,
        open: [N, 45, 50, 52, 57, N],
        body: wood::BOWL,
        low: (3.0, 1.9),
        high: (0.7, 0.6),
        place: 0.13,
        edge: 0.18,
        strike: 0.15,
        scale: "Gong",
        ..WOOD
    },
    // India
    Lute {
        name: "Sitar",
        home: 48,
        shape: Shape::Gourd,
        open: [N, 36, 43, 48, 53, N],
        body: wood::SITAR,
        low: (11.0, 7.0),
        high: (3.2, 2.6),
        stiff: 25.0,
        place: 0.12,
        edge: 0.10,
        jawari: 0.75,
        taraf: 13,
        scale: "Yaman",
        drones: [12, 24, 7, 0],
        ..WOOD
    },
    Lute {
        name: "Surbahar",
        home: 43,
        shape: Shape::Gourd,
        open: [N, 31, 36, 43, 48, N],
        body: wood::SITAR,
        low: (15.0, 10.0),
        high: (3.0, 2.6),
        stiff: 40.0,
        place: 0.12,
        edge: 0.13,
        jawari: 0.65,
        taraf: 13,
        scale: "Darbari",
        drones: [12, 24, 7, 0],
        ..WOOD
    },
    Lute {
        name: "Tanpura",
        home: 48,
        shape: Shape::Gourd,
        open: ONE,
        body: wood::SITAR,
        low: (16.0, 9.0),
        high: (4.0, 3.0),
        stiff: 15.0,
        place: 0.45,
        edge: 1.2,
        noise: 0.0,
        angle: 0.3,
        jawari: 1.0,
        drones: [-5, 0, 0, -12],
        scale: "Yaman",
        ..WOOD
    },
    Lute {
        name: "Sarod",
        home: 48,
        shape: Shape::Gourd,
        open: [N, 36, 43, 48, 53, N],
        frets: false,
        body: wood::SHAMISEN,
        low: (8.0, 4.5),
        high: (2.0, 1.5),
        stiff: 30.0,
        place: 0.13,
        edge: 0.14,
        jawari: 0.15,
        strike: 0.12,
        taraf: 13,
        scale: "Bhairav",
        drones: [12, 24, 7, 0],
        ..WOOD
    },
    // Zithers
    Lute {
        name: "Koto",
        home: 62,
        shape: Shape::Long,
        open: ONE,
        body: wood::KOTO,
        low: (4.5, 2.4),
        high: (0.42, 0.36),
        stiff: 25.0,
        place: 0.09,
        edge: 0.18,
        noise: 0.05,
        angle: 0.4,
        scale: "Hirajoshi",
        ..WOOD
    },
    Lute {
        name: "Guzheng",
        home: 50,
        shape: Shape::Long,
        open: ONE,
        body: wood::KOTO,
        low: (9.0, 5.0),
        high: (1.6, 1.2),
        stiff: 45.0,
        place: 0.11,
        edge: 0.16,
        scale: "Gong",
        ..WOOD
    },
    Lute {
        name: "Kantele",
        home: 62,
        shape: Shape::Trapeze,
        open: ONE,
        body: wood::DULCIMER,
        low: (14.0, 9.0),
        high: (2.4, 2.0),
        stiff: 20.0,
        place: 0.3,
        edge: 0.4,
        noise: 0.01,
        scale: "Minor",
        ..WOOD
    },
    Lute {
        name: "Qanun",
        home: 60,
        shape: Shape::Trapeze,
        open: ONE,
        pairs: 0,
        body: wood::SHAMISEN,
        low: (3.4, 2.2),
        high: (0.5, 0.45),
        stiff: 25.0,
        place: 0.12,
        edge: 0.18,
        strike: 0.04,
        scale: "Rast",
        ..WOOD
    },
    Lute {
        name: "Zither with chords",
        home: 60,
        shape: Shape::Trapeze,
        open: ONE,
        pairs: 0,
        body: wood::DULCIMER,
        low: (9.0, 6.0),
        high: (1.8, 1.5),
        stiff: 55.0,
        place: 0.22,
        scale: "Major",
        ..WOOD
    },
    // Harps
    Lute {
        name: "Kora",
        home: 53,
        shape: Shape::Gourd,
        open: ONE,
        body: wood::KORA,
        low: (4.2, 2.6),
        high: (0.42, 0.36),
        stiff: 15.0,
        place: 0.24,
        edge: 0.3,
        noise: 0.02,
        strike: 0.05,
        scale: "Silaba",
        ..WOOD
    },
    Lute {
        name: "Hunter's harp",
        home: 55,
        shape: Shape::Gourd,
        open: ONE,
        body: wood::KORA,
        low: (1.8, 1.0),
        high: (0.12, 0.12),
        stiff: 20.0,
        place: 0.28,
        edge: 0.6,
        noise: 0.03,
        strike: 0.2,
        scale: "Five notes, minor",
        ..WOOD
    },
    Lute { name: "Harp, concert", home: 60, ..HARP },
    Lute { name: "Harp, Celtic", home: 62, body: wood::CLASSICAL, low: (5.5, 2.4), high: (0.7, 0.5), scale: "Dorian", ..HARP },
    Lute {
        name: "Harp with wire strings",
        home: 55,
        low: (16.0, 9.0),
        high: (2.6, 2.0),
        stiff: 30.0,
        place: 0.24,
        edge: 0.24,
        scale: "Mixolydian",
        ..HARP
    },
    Lute {
        name: "Lyre",
        home: 60,
        shape: Shape::Lyre,
        body: wood::UKULELE,
        low: (2.6, 1.4),
        high: (0.26, 0.24),
        place: 0.3,
        edge: 0.5,
        scale: "Tezeta",
        ..HARP
    },
    Lute {
        name: "Bass lyre, buzzing",
        home: 48,
        shape: Shape::Lyre,
        body: wood::KORA,
        low: (5.0, 2.8),
        high: (0.6, 0.5),
        place: 0.25,
        edge: 0.6,
        jawari: 0.9,
        scale: "Anchihoye",
        ..HARP
    },
];

pub const NAMES: &[&str] = &{
    let mut out = [""; LUTES.len()];
    let mut i = 0;
    while i < LUTES.len() {
        out[i] = LUTES[i].name;
        i += 1;
    }
    out
};

/// What it is plucked with: edge against the usual, scratch, angle, how much of the old sound it stops.
pub const HANDS: &[(&str, f32, f32, f32, f32)] = &[
    ("As usual", 1.0, 1.0, -1.0, 0.85),
    ("Fingertip", 3.6, 0.1, 0.6, 0.9),
    ("Nail", 1.5, 0.4, 0.5, 0.88),
    ("Thin plectrum", 0.8, 1.7, 0.3, 0.8),
    ("Hard plectrum", 0.6, 1.1, 0.45, 0.85),
    ("Wire thimble", 0.5, 1.3, 0.35, 0.85),
    ("Feather", 1.1, 2.6, 0.3, 0.7),
    ("Thumb", 6.0, 0.05, 0.75, 0.9),
];
pub const HAND_NAMES: &[&str] = &["As usual", "Fingertip", "Nail", "Thin plectrum", "Hard plectrum", "Wire thimble", "Feather", "Thumb"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_instrument_has_a_scale_that_exists() {
        for (k, l) in LUTES.iter().enumerate() {
            assert!(super::super::scales::SCALES.iter().any(|s| s.0 == l.scale), "{}: {}", l.name, l.scale);
            assert!(LUTES[..k].iter().all(|m| m.name != l.name), "{} is there twice", l.name);
        }
        assert!(HANDS.iter().map(|h| h.0).eq(HAND_NAMES.iter().copied()));
        println!("{} instruments", LUTES.len());
    }
}
