//! Things that are played with the hand: what each of them is made of, five ways to strike it,
//! and one voice that can be any of them.

use crate::parts::bank::Bank;
use crate::parts::dice;
use crate::parts::grains::{Blows, Rattle};
use crate::parts::head::{SHAPES, Skin, Tone, shapes};
use wright_core::SLICE;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, mix};

pub const STROKES: usize = 5;
pub const NAMES: &[&str] = &[
    "Conga",
    "Bongo",
    "Djembe",
    "Goblet drum",
    "Frame drum",
    "Low drum",
    "Tabla",
    "Bass tabla",
    "Cajon",
    "Clay pot",
    "Shaker",
    "Tambourine",
    "Claves",
    "Wood block",
    "Agogo",
    "Guiro",
    "Palms",
    "Triangle",
    "Tupan",
    "Dhol",
    "Taiko",
    "Timbales",
    "Talking drum",
    "Cuica",
    "Surdo",
    "Tamborim",
    "Bodhran",
    "Castanets",
    "Finger cymbals",
    "Janggu",
    "Mridangam",
    "Riq",
    "Finger snap",
    "Stomp",
    "Shekere",
    "Shime daiko",
];

pub const CONGA: f32 = 0.0;
pub const BONGO: f32 = 1.0;
pub const DJEMBE: f32 = 2.0;
pub const GOBLET: f32 = 3.0;
pub const FRAME: f32 = 4.0;
pub const LOW: f32 = 5.0;
pub const TABLA: f32 = 6.0;
pub const BAYAN: f32 = 7.0;
pub const CAJON: f32 = 8.0;
pub const POT: f32 = 9.0;
pub const SHAKER: f32 = 10.0;
pub const TAMBOURINE: f32 = 11.0;
pub const CLAVES: f32 = 12.0;
pub const BLOCK: f32 = 13.0;
pub const AGOGO: f32 = 14.0;
pub const GUIRO: f32 = 15.0;
pub const PALMS: f32 = 16.0;
pub const TRIANGLE: f32 = 17.0;
pub const TUPAN: f32 = 18.0;
pub const DHOL: f32 = 19.0;
pub const TAIKO: f32 = 20.0;
pub const TIMBALES: f32 = 21.0;
pub const TALKING: f32 = 22.0;
pub const CUICA: f32 = 23.0;
pub const SURDO: f32 = 24.0;
pub const TAMBORIM: f32 = 25.0;
pub const BODHRAN: f32 = 26.0;
pub const CASTANETS: f32 = 27.0;
pub const CYMBALS: f32 = 28.0;
pub const JANGGU: f32 = 29.0;
pub const MRIDANGAM: f32 = 30.0;
pub const RIQ: f32 = 31.0;
pub const SNAP: f32 = 32.0;
pub const STOMP: f32 = 33.0;
pub const SHEKERE: f32 = 34.0;
pub const SHIME: f32 = 35.0;

enum Modes {
    /// Radius in metres, weight of the air, spring of the air inside, brightness, stiffness.
    Skin(f32, f32, f32, f32, f32),
    /// Ratio, strength, length.
    List(&'static [(f32, f32, f32)]),
    /// Several things in one: the two skins of a barrel, a skin and its shell, two drums and a bell.
    Parts(&'static [Part]),
}

/// Most parts that an instrument has.
const PARTS: usize = 4;

struct Part {
    /// Pitch, seconds until 60 dB are lost, and how loud it is beside the others.
    hz: f32,
    ring: f32,
    level: f32,
    what: What,
}

enum What {
    /// As in [`Modes::Skin`], and how many of its shapes are calculated.
    Skin(f32, f32, f32, f32, f32, usize),
    List(&'static [(f32, f32, f32)]),
}

/// The air inside: pitch, seconds until 60 dB are lost, strength.
type Cavity = (f32, f32, f32);

pub struct Kind {
    pub name: &'static str,
    /// Pitch of the open stroke, and seconds until 60 dB are lost.
    pub hz: f32,
    pub ring: f32,
    modes: Modes,
    cavity: Cavity,
    /// Seeds, wires or jingles: strength, seconds, hits in a second, pitch and sharpness of the
    /// noise, and whether they strike the modes instead of being heard themselves.
    rattle: (f32, f32, f32, f32, f32, bool),
    /// What the knob for these is called.
    pub extra: &'static str,
    /// Measured, so that the open strokes of all are about equally loud and no stroke jumps out.
    loud: f32,
    pub strokes: [Stroke; STROKES],
}

/// One way to strike.
#[derive(Clone, Copy)]
pub struct Stroke {
    pub name: &'static str,
    /// Place on the radius, milliseconds of contact, strength.
    at: f32,
    touch: f32,
    level: f32,
    /// How much of the lowest mode is left, and the seconds in which the hand ends the sound.
    low: f32,
    damp: f32,
    /// How well it moves the air inside, the noise of the skin and its pitch.
    air: f32,
    snap: f32,
    snap_hz: f32,
    /// Energy for seeds and jingles, whatever the strength of the blow on the body is, and seconds
    /// over which it comes.
    seeds: f32,
    over: f32,
    /// Semitones: at once, and slowly while it rings.
    pitch: f32,
    slide: f32,
    /// Seconds in which most of the slide is done.
    pace: f32,
    /// More blows after the first: how many, and seconds between them.
    more: (u32, f32),
    /// How strongly the blow meets each part of an instrument that has several.
    on: [f32; PARTS],
    /// Seconds for which a wet cloth rubs instead of a blow: it sticks and slips once in a round.
    rub: f32,
}

const S: Stroke = Stroke {
    name: "",
    at: 0.7,
    touch: 2.0,
    level: 1.0,
    low: 1.0,
    damp: 0.0,
    air: 0.0,
    snap: 0.0,
    snap_hz: 2000.0,
    seeds: 0.0,
    over: 0.004,
    pitch: 0.0,
    slide: 0.0,
    pace: 0.11,
    more: (0, 0.0),
    on: [1.0, 0.0, 0.0, 0.0],
    rub: 0.0,
};
const NO_AIR: Cavity = (0.0, 0.1, 0.0);
const NO_SEEDS: (f32, f32, f32, f32, f32, bool) = (0.0, 0.1, 1000.0, 5000.0, 1.0, false);

/// Open, slap, bass, mute and tip, as on a conga; other drums start from these.
const HANDS: [Stroke; STROKES] = [
    Stroke { name: "Open", at: 0.64, touch: 2.2, air: 0.12, snap: 0.10, snap_hz: 1800.0, ..S },
    Stroke { name: "Slap", at: 0.80, touch: 0.45, level: 1.15, low: 0.30, damp: 0.20, air: 0.05, snap: 0.55, snap_hz: 3200.0, ..S },
    Stroke { name: "Bass", at: 0.12, touch: 6.5, level: 1.0, low: 0.55, damp: 0.16, air: 1.0, snap: 0.05, snap_hz: 600.0, ..S },
    Stroke { name: "Mute", at: 0.60, touch: 2.8, level: 0.8, damp: 0.07, air: 0.1, snap: 0.22, snap_hz: 1500.0, ..S },
    Stroke { name: "Tip", at: 0.50, touch: 1.4, level: 0.42, damp: 0.05, air: 0.06, snap: 0.40, snap_hz: 2500.0, ..S },
];

const fn named(mut all: [Stroke; STROKES], names: [&'static str; STROKES]) -> [Stroke; STROKES] {
    let mut i = 0;
    while i < STROKES {
        all[i].name = names[i];
        i += 1;
    }
    all
}

/// Sticks and beaters on wood and metal: high, accent, low, muted, soft.
const fn sticks(names: [&'static str; STROKES], touch: f32, low: f32, damp: f32) -> [Stroke; STROKES] {
    [
        Stroke { name: names[0], touch, ..S },
        Stroke { name: names[1], touch: touch * 0.7, level: 1.25, ..S },
        Stroke { name: names[2], touch: touch * 1.2, pitch: low, ..S },
        Stroke { name: names[3], touch: touch * 1.3, level: 0.75, damp, ..S },
        Stroke { name: names[4], touch: touch * 1.6, level: 0.4, ..S },
    ]
}

pub static KINDS: [Kind; 36] = [
    Kind {
        name: "Conga",
        hz: 196.0,
        ring: 0.75,
        modes: Modes::Skin(0.14, 0.35, 0.0, 4.5, 0.0003),
        cavity: (68.0, 0.17, 0.6),
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 0.90,
        strokes: HANDS,
    },
    Kind {
        name: "Bongo",
        hz: 392.0,
        ring: 0.34,
        modes: Modes::Skin(0.085, 0.2, 0.0, 5.0, 0.0004),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.20,
        strokes: [
            HANDS[0],
            HANDS[1],
            Stroke { name: "Heel", at: 0.35, touch: 4.0, damp: 0.10, snap: 0.12, snap_hz: 900.0, ..S },
            HANDS[3],
            Stroke { name: "Finger", ..HANDS[4] },
        ],
    },
    Kind {
        name: "Djembe",
        hz: 330.0,
        ring: 0.40,
        modes: Modes::Skin(0.15, 0.25, 0.0, 6.5, 0.0004),
        cavity: (74.0, 0.24, 1.3),
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 0.79,
        strokes: named(HANDS, ["Tone", "Slap", "Bass", "Mute", "Ghost"]),
    },
    Kind {
        name: "Goblet drum",
        hz: 415.0,
        ring: 0.32,
        modes: Modes::Skin(0.11, 0.15, 0.0, 9.0, 0.0005),
        cavity: (98.0, 0.28, 1.3),
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.36,
        strokes: [
            Stroke { name: "Tone", touch: 1.6, ..HANDS[0] },
            Stroke { name: "Tek", at: 0.93, touch: 0.35, level: 1.1, low: 0.5, air: 0.03, snap: 0.35, snap_hz: 4200.0, ..S },
            Stroke { name: "Doum", at: 0.25, touch: 4.0, low: 0.6, air: 1.0, damp: 0.5, snap: 0.05, snap_hz: 900.0, ..S },
            Stroke { name: "Pa", touch: 0.6, damp: 0.05, level: 1.1, snap: 0.7, snap_hz: 2600.0, ..S },
            Stroke { name: "Ka", at: 0.92, touch: 0.5, level: 0.5, low: 0.4, snap: 0.3, snap_hz: 3600.0, ..S },
        ],
    },
    Kind {
        name: "Frame drum",
        hz: 84.0,
        ring: 1.1,
        modes: Modes::Skin(0.25, 1.6, 0.0, 5.0, 0.0002),
        cavity: NO_AIR,
        rattle: (0.35, 0.10, 2600.0, 7500.0, 1.2, false),
        extra: "Rings",
        loud: 0.65,
        strokes: [
            Stroke { name: "Open", at: 0.55, touch: 3.0, snap: 0.06, seeds: 0.6, ..S },
            Stroke { name: "Tak", at: 0.94, touch: 0.5, low: 0.4, snap: 0.35, snap_hz: 3400.0, seeds: 0.8, ..S },
            Stroke { name: "Dum", at: 0.30, touch: 4.5, snap: 0.04, snap_hz: 700.0, seeds: 0.5, ..S },
            Stroke { name: "Slap", at: 0.2, touch: 0.7, damp: 0.06, snap: 0.7, snap_hz: 2200.0, seeds: 1.0, ..S },
            Stroke { name: "Finger", at: 0.90, touch: 0.9, level: 0.4, low: 0.4, snap: 0.2, snap_hz: 2800.0, seeds: 0.16, ..S },
        ],
    },
    Kind {
        name: "Low drum",
        hz: 62.0,
        ring: 0.9,
        modes: Modes::Skin(0.27, 0.9, 0.8, 3.0, 0.0002),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.26,
        strokes: [
            Stroke { name: "Open", at: 0.35, touch: 5.0, snap: 0.05, snap_hz: 900.0, ..S },
            Stroke { name: "Accent", at: 0.4, touch: 3.2, level: 1.2, snap: 0.12, snap_hz: 1600.0, ..S },
            Stroke { name: "Deep", at: 0.05, touch: 7.0, ..S },
            Stroke { name: "Mute", at: 0.4, touch: 5.0, level: 0.9, damp: 0.12, snap: 0.06, snap_hz: 900.0, ..S },
            Stroke { name: "Rim", at: 0.97, touch: 0.6, level: 0.7, low: 0.05, damp: 0.05, snap: 0.6, snap_hz: 1700.0, ..S },
        ],
    },
    Kind {
        // The black spot in the middle of the skin brings the partials into line.
        name: "Tabla",
        hz: 293.66,
        ring: 1.2,
        modes: Modes::List(&[
            (1.0, 0.55, 1.0),
            (2.0, 1.0, 1.0),
            (3.01, 0.8, 0.85),
            (4.02, 0.5, 0.65),
            (5.06, 0.35, 0.5),
            (6.2, 0.22, 0.35),
            (7.4, 0.18, 0.28),
            (9.3, 0.14, 0.2),
            (11.3, 0.1, 0.15),
            (13.7, 0.08, 0.1),
        ]),
        cavity: (150.0, 0.10, 0.25),
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 0.82,
        strokes: [
            Stroke { name: "Tin", at: 0.5, touch: 1.4, air: 0.1, snap: 0.05, ..S },
            Stroke { name: "Na", at: 0.95, touch: 0.4, low: 0.15, snap: 0.25, snap_hz: 3800.0, ..S },
            Stroke { name: "Tun", at: 0.1, touch: 2.4, air: 0.4, ..S },
            Stroke { name: "Te", at: 0.2, touch: 1.0, level: 0.8, damp: 0.03, snap: 0.4, snap_hz: 1700.0, air: 0.3, ..S },
            Stroke { name: "Ti", at: 0.3, touch: 0.8, level: 0.5, damp: 0.03, snap: 0.4, snap_hz: 2300.0, air: 0.2, ..S },
        ],
    },
    Kind {
        name: "Bass tabla",
        hz: 88.0,
        ring: 1.3,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (1.93, 0.35, 0.6), (2.9, 0.2, 0.4), (3.9, 0.15, 0.3), (5.1, 0.1, 0.2), (6.6, 0.08, 0.12)]),
        cavity: (70.0, 0.15, 0.3),
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 0.72,
        strokes: [
            Stroke { name: "Ge", at: 0.4, touch: 3.0, air: 0.4, snap: 0.05, slide: 3.0, ..S },
            Stroke { name: "Ghe", at: 0.4, touch: 2.6, level: 1.1, air: 0.4, snap: 0.08, slide: 8.0, ..S },
            Stroke { name: "Low", at: 0.3, touch: 3.4, air: 0.6, slide: -3.0, ..S },
            Stroke { name: "Ka", at: 0.2, touch: 1.2, level: 0.9, low: 0.3, damp: 0.035, snap: 0.6, snap_hz: 1100.0, air: 0.4, ..S },
            Stroke { name: "Ke", at: 0.2, touch: 1.0, level: 0.5, low: 0.3, damp: 0.03, snap: 0.5, snap_hz: 1500.0, air: 0.2, ..S },
        ],
    },
    Kind {
        name: "Cajon",
        hz: 178.0,
        ring: 0.16,
        modes: Modes::List(&[
            (1.0, 1.0, 1.0),
            (1.63, 0.7, 0.8),
            (2.3, 0.6, 0.6),
            (2.95, 0.6, 0.5),
            (3.8, 0.5, 0.4),
            (4.9, 0.5, 0.35),
            (6.3, 0.45, 0.3),
            (8.1, 0.4, 0.25),
            (10.4, 0.35, 0.2),
            (13.2, 0.3, 0.18),
        ]),
        cavity: (82.0, 0.20, 1.5),
        rattle: (0.5, 0.09, 5000.0, 4800.0, 0.8, false),
        extra: "Wires",
        loud: 0.61,
        strokes: [
            Stroke { name: "Tone", at: 0.8, touch: 1.8, air: 0.25, snap: 0.12, snap_hz: 1500.0, seeds: 0.5, ..S },
            Stroke { name: "Slap", at: 0.95, touch: 0.5, level: 1.1, low: 0.4, air: 0.1, snap: 0.6, snap_hz: 2800.0, seeds: 0.9, ..S },
            Stroke { name: "Bass", at: 0.3, touch: 6.0, low: 0.8, air: 1.0, snap: 0.06, snap_hz: 500.0, seeds: 0.18, ..S },
            Stroke { name: "Palm", at: 0.5, touch: 3.5, level: 0.85, damp: 0.05, air: 0.35, snap: 0.2, snap_hz: 1000.0, seeds: 0.3, ..S },
            Stroke { name: "Finger", at: 0.95, touch: 0.9, level: 0.4, low: 0.4, snap: 0.35, snap_hz: 2400.0, seeds: 0.2, ..S },
        ],
    },
    Kind {
        name: "Clay pot",
        hz: 410.0,
        ring: 0.20,
        modes: Modes::List(&[(1.0, 0.5, 1.0), (2.05, 0.6, 0.8), (2.9, 0.5, 0.7), (4.1, 0.4, 0.6), (5.6, 0.3, 0.4), (7.7, 0.25, 0.3)]),
        cavity: (92.0, 0.40, 1.6),
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.29,
        strokes: [
            Stroke { name: "Clay", at: 0.8, touch: 0.9, air: 0.12, snap: 0.08, ..S },
            Stroke { name: "Ring", at: 0.95, touch: 0.4, level: 1.1, air: 0.05, snap: 0.15, snap_hz: 3600.0, ..S },
            Stroke { name: "Hole", at: 0.2, touch: 7.0, low: 0.2, air: 1.0, slide: 5.0, ..S },
            Stroke { name: "Closed", at: 0.2, touch: 6.0, low: 0.2, air: 0.9, slide: -4.0, damp: 0.25, ..S },
            Stroke { name: "Finger", at: 0.8, touch: 0.8, level: 0.45, air: 0.06, snap: 0.15, ..S },
        ],
    },
    Kind {
        name: "Shaker",
        hz: 6200.0,
        ring: 0.02,
        modes: Modes::List(&[]),
        cavity: NO_AIR,
        rattle: (1.0, 0.055, 4200.0, 6200.0, 1.6, false),
        extra: "Seeds",
        loud: 0.57,
        strokes: [
            Stroke { name: "Forward", seeds: 1.0, over: 0.045, ..S },
            Stroke { name: "Accent", seeds: 1.7, over: 0.030, ..S },
            Stroke { name: "Back", seeds: 0.62, over: 0.060, ..S },
            Stroke { name: "Short", seeds: 0.8, over: 0.008, ..S },
            Stroke { name: "Roll", seeds: 0.6, over: 0.03, more: (7, 0.055), ..S },
        ],
    },
    Kind {
        name: "Tambourine",
        hz: 5200.0,
        ring: 0.30,
        modes: Modes::List(&[
            (1.0, 0.8, 1.0),
            (1.05, 0.7, 0.9),
            (1.31, 0.9, 1.0),
            (1.38, 0.7, 0.8),
            (1.62, 1.0, 0.9),
            (1.74, 0.8, 0.8),
            (2.02, 0.9, 0.7),
            (2.21, 0.7, 0.7),
            (2.55, 0.6, 0.5),
            (2.9, 0.4, 0.4),
        ]),
        cavity: NO_AIR,
        rattle: (0.9, 0.09, 420.0, 6000.0, 1.0, true),
        extra: "Rings",
        loud: 0.20,
        strokes: [
            Stroke { name: "Hit", touch: 0.5, level: 0.25, seeds: 0.6, over: 0.002, snap: 0.25, snap_hz: 900.0, ..S },
            Stroke { name: "Accent", touch: 0.4, level: 0.35, seeds: 1.0, over: 0.002, snap: 0.45, snap_hz: 1100.0, ..S },
            Stroke { name: "Shake", level: 0.0, seeds: 0.7, over: 0.05, ..S },
            Stroke { name: "Mute", touch: 0.6, level: 0.2, seeds: 0.5, over: 0.002, damp: 0.05, snap: 0.3, snap_hz: 700.0, ..S },
            Stroke { name: "Roll", level: 0.0, seeds: 0.55, over: 0.03, more: (9, 0.05), ..S },
        ],
    },
    Kind {
        name: "Claves",
        hz: 2480.0,
        ring: 0.085,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (2.71, 0.35, 0.5), (5.2, 0.15, 0.3)]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.86,
        strokes: sticks(["Open", "Accent", "Low", "Mute", "Soft"], 0.22, -3.0, 0.02),
    },
    Kind {
        name: "Wood block",
        hz: 860.0,
        ring: 0.095,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (1.58, 0.6, 0.8), (2.34, 0.45, 0.6), (3.6, 0.3, 0.4), (5.1, 0.2, 0.3)]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.76,
        strokes: sticks(["High", "Accent", "Low", "Mute", "Soft"], 0.4, -5.0, 0.03),
    },
    Kind {
        name: "Agogo",
        hz: 720.0,
        ring: 0.45,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (1.53, 0.5, 0.8), (2.42, 0.6, 0.7), (3.13, 0.35, 0.6), (4.4, 0.3, 0.5), (6.2, 0.2, 0.35)]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 0.91,
        strokes: sticks(["High", "Accent", "Low", "Mute", "Soft"], 0.35, -5.0, 0.06),
    },
    Kind {
        name: "Guiro",
        hz: 1450.0,
        ring: 0.022,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (1.42, 0.8, 0.8), (1.93, 0.7, 0.7), (2.7, 0.6, 0.5), (3.7, 0.4, 0.4)]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 2.60,
        strokes: [
            Stroke { name: "Scrape", touch: 0.3, level: 0.55, more: (22, 0.0075), ..S },
            Stroke { name: "Long", touch: 0.3, level: 0.5, more: (44, 0.0085), ..S },
            Stroke { name: "Back", touch: 0.3, level: 0.45, more: (14, 0.0065), pitch: 2.0, ..S },
            Stroke { name: "Tap", touch: 0.4, ..S },
            Stroke { name: "Short", touch: 0.3, level: 0.5, more: (7, 0.0065), ..S },
        ],
    },
    Kind {
        name: "Palms",
        hz: 980.0,
        ring: 0.030,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (1.35, 0.9, 0.9), (1.9, 0.7, 0.7), (2.7, 0.5, 0.5), (3.9, 0.3, 0.4)]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.51,
        strokes: [
            Stroke { name: "Clear", touch: 0.3, snap: 0.9, snap_hz: 2100.0, ..S },
            Stroke { name: "Loud", touch: 0.2, level: 1.25, snap: 1.2, snap_hz: 2600.0, ..S },
            Stroke { name: "Hollow", touch: 0.8, snap: 0.7, snap_hz: 900.0, pitch: -7.0, ..S },
            Stroke { name: "Two", touch: 0.3, level: 0.8, snap: 0.7, snap_hz: 1800.0, more: (1, 0.017), ..S },
            Stroke { name: "Snap", touch: 0.2, level: 0.5, snap: 0.6, snap_hz: 3300.0, pitch: 7.0, ..S },
        ],
    },
    Kind {
        name: "Triangle",
        hz: 1480.0,
        ring: 3.4,
        modes: Modes::List(&[
            (1.0, 0.35, 1.0),
            (2.31, 1.0, 1.0),
            (3.72, 0.8, 0.85),
            (4.93, 0.7, 0.75),
            (6.4, 0.6, 0.55),
            (7.7, 0.5, 0.45),
            (9.8, 0.3, 0.35),
        ]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 0.93,
        strokes: [
            Stroke { name: "Open", touch: 0.14, ..S },
            Stroke { name: "Accent", touch: 0.10, level: 1.3, ..S },
            Stroke { name: "Let ring", touch: 0.2, level: 0.6, ..S },
            Stroke { name: "Closed", touch: 0.14, level: 0.9, damp: 0.07, ..S },
            Stroke { name: "Soft", touch: 0.2, level: 0.4, damp: 0.05, ..S },
        ],
    },
    // The big drum of the Balkans: a thick stick on the heavy skin, a thin rod on the light one.
    Kind {
        name: "Tupan",
        hz: 74.0,
        ring: 0.75,
        modes: Modes::Parts(&[
            Part { hz: 74.0, ring: 0.75, level: 1.0, what: What::Skin(0.26, 0.9, 0.5, 3.0, 0.0004, 44) },
            Part { hz: 152.0, ring: 0.38, level: 0.55, what: What::Skin(0.26, 1.3, 0.0, 7.0, 0.0001, 36) },
        ]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.10,
        strokes: [
            Stroke { name: "Stick", at: 0.35, touch: 4.2, on: [1.0, 0.18, 0.0, 0.0], snap: 0.08, snap_hz: 1100.0, ..S },
            Stroke {
                name: "Switch",
                at: 0.85,
                touch: 0.25,
                level: 0.8,
                low: 0.5,
                on: [0.02, 1.0, 0.0, 0.0],
                snap: 0.45,
                snap_hz: 4200.0,
                ..S
            },
            Stroke { name: "Deep", at: 0.08, touch: 6.0, level: 1.1, on: [1.0, 0.22, 0.0, 0.0], snap: 0.04, snap_hz: 700.0, ..S },
            Stroke {
                name: "Pressed",
                at: 0.35,
                touch: 4.5,
                level: 0.9,
                damp: 0.09,
                on: [1.0, 0.1, 0.0, 0.0],
                snap: 0.1,
                snap_hz: 900.0,
                ..S
            },
            Stroke {
                name: "Light switch",
                at: 0.9,
                touch: 0.3,
                level: 0.42,
                low: 0.5,
                on: [0.0, 1.0, 0.0, 0.0],
                snap: 0.4,
                snap_hz: 3800.0,
                ..S
            },
        ],
    },
    // A paste inside the bass skin makes it heavy; a hard blow stretches it, and its pitch falls back.
    Kind {
        name: "Dhol",
        hz: 78.0,
        ring: 0.6,
        modes: Modes::Parts(&[
            Part { hz: 78.0, ring: 0.6, level: 1.0, what: What::Skin(0.19, 0.6, 0.35, 2.6, 0.0002, 40) },
            Part { hz: 330.0, ring: 0.22, level: 0.6, what: What::Skin(0.17, 0.15, 0.0, 6.0, 0.0005, 40) },
        ]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.30,
        strokes: [
            Stroke {
                name: "Ge",
                at: 0.4,
                touch: 3.2,
                pitch: 3.0,
                slide: -3.0,
                pace: 0.07,
                on: [1.0, 0.1, 0.0, 0.0],
                snap: 0.06,
                snap_hz: 900.0,
                ..S
            },
            Stroke { name: "Na", at: 0.9, touch: 0.22, level: 0.75, low: 0.6, on: [0.0, 1.0, 0.0, 0.0], snap: 0.5, snap_hz: 3600.0, ..S },
            Stroke {
                name: "Dha",
                at: 0.45,
                touch: 1.4,
                level: 0.85,
                pitch: 3.0,
                slide: -3.0,
                pace: 0.07,
                on: [1.0, 0.9, 0.0, 0.0],
                snap: 0.4,
                snap_hz: 3600.0,
                ..S
            },
            Stroke { name: "Ke", at: 0.4, touch: 2.6, level: 0.8, damp: 0.05, on: [1.0, 0.1, 0.0, 0.0], snap: 0.2, snap_hz: 1000.0, ..S },
            Stroke { name: "Ti", at: 0.92, touch: 0.3, level: 0.42, low: 0.6, on: [0.0, 1.0, 0.0, 0.0], snap: 0.35, snap_hz: 4000.0, ..S },
        ],
    },
    // Thick hide on both ends of a hollow trunk. The rim is struck as well and sounds of wood.
    Kind {
        name: "Taiko",
        hz: 66.0,
        ring: 1.4,
        modes: Modes::Parts(&[
            Part { hz: 66.0, ring: 1.4, level: 1.0, what: What::Skin(0.38, 0.55, 1.0, 3.2, 0.0012, 60) },
            Part {
                hz: 540.0,
                ring: 0.07,
                level: 0.6,
                what: What::List(&[
                    (1.0, 1.0, 1.0),
                    (1.47, 0.8, 0.8),
                    (2.1, 0.7, 0.6),
                    (2.9, 0.5, 0.5),
                    (4.2, 0.35, 0.35),
                    (6.1, 0.2, 0.25),
                ]),
            },
        ]),
        cavity: (95.0, 0.35, 0.35),
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.00,
        strokes: [
            Stroke { name: "Don", at: 0.34, touch: 7.0, air: 0.4, on: [1.0, 0.05, 0.0, 0.0], snap: 0.1, snap_hz: 700.0, ..S },
            Stroke { name: "Ka", at: 0.96, touch: 0.35, level: 0.5, on: [0.04, 1.0, 0.0, 0.0], snap: 0.3, snap_hz: 1900.0, ..S },
            Stroke { name: "Deep don", at: 0.25, touch: 10.0, level: 1.25, air: 1.0, snap: 0.06, snap_hz: 500.0, ..S },
            Stroke { name: "Tsu", at: 0.34, touch: 6.0, level: 0.85, damp: 0.12, air: 0.2, snap: 0.12, snap_hz: 800.0, ..S },
            Stroke { name: "Ko", at: 0.36, touch: 6.0, level: 0.42, air: 0.2, snap: 0.1, snap_hz: 900.0, ..S },
        ],
    },
    // Two drums with steel shells, the shell itself and the bell between them.
    Kind {
        name: "Timbales",
        hz: 330.0,
        ring: 0.45,
        modes: Modes::Parts(&[
            Part { hz: 330.0, ring: 0.45, level: 1.0, what: What::Skin(0.178, 0.15, 0.0, 9.0, 0.0006, 27) },
            Part { hz: 247.0, ring: 0.5, level: 1.0, what: What::Skin(0.19, 0.18, 0.0, 9.0, 0.0006, 27) },
            Part {
                hz: 1250.0,
                ring: 0.12,
                level: 0.5,
                what: What::List(&[(1.0, 0.8, 1.0), (1.37, 1.0, 0.9), (1.9, 0.8, 0.8), (2.6, 0.7, 0.6), (3.7, 0.5, 0.5), (5.2, 0.3, 0.4)]),
            },
            Part {
                hz: 760.0,
                ring: 0.28,
                level: 0.7,
                what: What::List(&[(1.0, 1.0, 1.0), (1.51, 0.8, 0.8), (2.6, 0.5, 0.6), (3.4, 0.35, 0.5), (4.7, 0.25, 0.35)]),
            },
        ]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 0.95,
        strokes: [
            Stroke { name: "High", at: 0.4, touch: 0.9, on: [1.0, 0.1, 0.06, 0.0], snap: 0.12, snap_hz: 2600.0, ..S },
            Stroke { name: "Rim shot", at: 0.9, touch: 0.35, level: 1.0, on: [1.0, 0.1, 0.3, 0.0], snap: 0.4, snap_hz: 2800.0, ..S },
            Stroke { name: "Low", at: 0.4, touch: 1.1, on: [0.1, 1.0, 0.06, 0.0], snap: 0.12, snap_hz: 2200.0, ..S },
            Stroke { name: "Shell", at: 0.5, touch: 0.25, level: 0.45, on: [0.02, 0.02, 1.0, 0.0], snap: 0.1, snap_hz: 4500.0, ..S },
            Stroke { name: "Bell", at: 0.5, touch: 0.3, level: 0.7, on: [0.0, 0.0, 0.0, 1.0], snap: 0.05, snap_hz: 4000.0, ..S },
        ],
    },
    // Pressing the cords under the arm stretches both skins, and the drum speaks.
    Kind {
        name: "Talking drum",
        hz: 165.0,
        ring: 0.45,
        modes: Modes::Skin(0.08, 0.2, 0.9, 4.5, 0.0003),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.20,
        strokes: [
            Stroke { name: "Middle", at: 0.4, touch: 1.8, snap: 0.08, snap_hz: 1600.0, ..S },
            Stroke { name: "Rising", at: 0.4, touch: 1.6, pitch: -3.0, slide: 10.0, pace: 0.09, snap: 0.08, snap_hz: 1600.0, ..S },
            Stroke {
                name: "Falling",
                at: 0.4,
                touch: 1.6,
                level: 1.05,
                pitch: 7.0,
                slide: -12.0,
                pace: 0.10,
                snap: 0.08,
                snap_hz: 1600.0,
                ..S
            },
            Stroke { name: "High, held", at: 0.4, touch: 1.4, level: 0.9, pitch: 7.0, damp: 0.09, snap: 0.14, snap_hz: 1900.0, ..S },
            Stroke { name: "Light", at: 0.5, touch: 1.6, level: 0.42, pitch: 2.0, damp: 0.2, snap: 0.12, snap_hz: 1900.0, ..S },
        ],
    },
    // A wet cloth pulls at a reed that is tied to the skin from inside, and lets go once in a round.
    Kind {
        name: "Cuica",
        hz: 311.13,
        ring: 0.10,
        modes: Modes::List(&[
            (1.0, 1.0, 1.0),
            (2.0, 0.8, 0.9),
            (3.0, 0.45, 0.8),
            (4.0, 0.35, 0.7),
            (5.0, 0.2, 0.6),
            (6.0, 0.14, 0.5),
            (7.0, 0.1, 0.45),
            (8.0, 0.08, 0.4),
        ]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 0.20,
        strokes: [
            Stroke { name: "High", touch: 0.7, level: 0.5, pitch: 7.0, rub: 0.16, snap: 0.03, snap_hz: 2400.0, ..S },
            Stroke { name: "Rising", touch: 0.7, level: 0.5, pitch: 1.0, slide: 9.0, pace: 0.08, rub: 0.24, snap: 0.03, ..S },
            Stroke { name: "Low", touch: 0.9, level: 0.5, rub: 0.20, snap: 0.03, snap_hz: 1600.0, ..S },
            Stroke { name: "Falling", touch: 0.7, level: 0.5, pitch: 9.0, slide: -8.0, pace: 0.09, rub: 0.26, snap: 0.03, ..S },
            Stroke { name: "Short", touch: 0.9, level: 0.26, pitch: 5.0, rub: 0.07, snap: 0.04, ..S },
        ],
    },
    // The heart of the samba: a wide light drum and a soft beater, and the other hand on the skin.
    Kind {
        name: "Surdo",
        hz: 55.0,
        ring: 1.5,
        modes: Modes::Skin(0.28, 0.8, 0.6, 2.6, 0.0002),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.05,
        strokes: [
            Stroke { name: "Open", at: 0.3, touch: 6.0, snap: 0.05, snap_hz: 700.0, ..S },
            Stroke { name: "Rim", at: 0.97, touch: 0.6, level: 0.8, low: 0.05, damp: 0.06, snap: 0.6, snap_hz: 1800.0, ..S },
            Stroke { name: "Deep", at: 0.05, touch: 8.0, level: 1.1, ..S },
            Stroke { name: "Closed", at: 0.3, touch: 6.0, level: 0.95, damp: 0.09, snap: 0.07, snap_hz: 700.0, ..S },
            Stroke { name: "Hand", at: 0.5, touch: 5.0, level: 0.42, damp: 0.12, snap: 0.2, snap_hz: 800.0, ..S },
        ],
    },
    Kind {
        name: "Tamborim",
        hz: 620.0,
        ring: 0.12,
        modes: Modes::Skin(0.075, 0.05, 0.0, 8.0, 0.0008),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.50,
        strokes: [
            Stroke { name: "Open", at: 0.4, touch: 0.5, snap: 0.4, snap_hz: 3000.0, ..S },
            Stroke { name: "Accent", at: 0.7, touch: 0.3, level: 1.2, snap: 0.6, snap_hz: 3600.0, ..S },
            Stroke { name: "Turned", at: 0.3, touch: 0.9, level: 0.9, pitch: -2.0, snap: 0.25, snap_hz: 2400.0, ..S },
            Stroke { name: "Pressed", at: 0.4, touch: 0.5, level: 0.9, pitch: 2.0, damp: 0.035, snap: 0.45, snap_hz: 3200.0, ..S },
            Stroke { name: "Finger", at: 0.3, touch: 1.2, level: 0.3, damp: 0.04, snap: 0.3, snap_hz: 1800.0, ..S },
        ],
    },
    // One hand strikes with a short stick that has two ends, the other presses the skin from inside.
    Kind {
        name: "Bodhran",
        hz: 98.0,
        ring: 0.5,
        modes: Modes::Skin(0.22, 1.1, 0.0, 3.4, 0.0002),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.25,
        strokes: [
            Stroke { name: "Down", at: 0.5, touch: 2.4, damp: 0.6, snap: 0.14, snap_hz: 1700.0, ..S },
            Stroke { name: "Rim", at: 0.96, touch: 0.6, level: 0.8, low: 0.15, damp: 0.12, snap: 0.5, snap_hz: 2300.0, ..S },
            Stroke { name: "Low", at: 0.2, touch: 4.2, level: 1.1, snap: 0.05, snap_hz: 800.0, ..S },
            Stroke { name: "Pressed", at: 0.5, touch: 2.2, level: 0.9, pitch: 5.0, damp: 0.10, snap: 0.2, snap_hz: 1900.0, ..S },
            Stroke { name: "Up, light", at: 0.55, touch: 2.0, level: 0.42, damp: 0.16, snap: 0.25, snap_hz: 1900.0, ..S },
        ],
    },
    Kind {
        name: "Castanets",
        hz: 1750.0,
        ring: 0.035,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (1.32, 0.8, 0.9), (1.9, 0.7, 0.7), (2.8, 0.6, 0.5), (4.1, 0.4, 0.4)]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.80,
        strokes: [
            Stroke { name: "Click", touch: 0.18, ..S },
            Stroke { name: "Both hands", touch: 0.15, level: 1.1, more: (1, 0.012), ..S },
            Stroke { name: "Low pair", touch: 0.2, pitch: -4.0, ..S },
            Stroke { name: "Roll", touch: 0.18, level: 0.7, more: (5, 0.05), ..S },
            Stroke { name: "Light", touch: 0.22, level: 0.4, ..S },
        ],
    },
    Kind {
        name: "Finger cymbals",
        hz: 2650.0,
        ring: 1.6,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (1.83, 0.55, 0.8), (2.74, 0.6, 0.7), (3.61, 0.35, 0.5), (4.9, 0.25, 0.35)]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 0.85,
        strokes: [
            Stroke { name: "Ring", touch: 0.12, ..S },
            Stroke { name: "Clap", touch: 0.15, level: 1.1, damp: 0.04, snap: 0.4, snap_hz: 5500.0, ..S },
            Stroke { name: "Low one", touch: 0.16, pitch: -1.2, ..S },
            Stroke { name: "Choked", touch: 0.14, level: 0.9, damp: 0.09, ..S },
            Stroke { name: "Light", touch: 0.18, level: 0.4, damp: 0.6, ..S },
        ],
    },
    // An hourglass with a thick skin for the soft mallet and a thin one for the bamboo stick.
    Kind {
        name: "Janggu",
        hz: 96.0,
        ring: 0.5,
        modes: Modes::Parts(&[
            Part { hz: 96.0, ring: 0.5, level: 1.0, what: What::Skin(0.2, 0.5, 0.3, 2.6, 0.0003, 40) },
            Part { hz: 262.0, ring: 0.3, level: 0.6, what: What::Skin(0.2, 0.3, 0.0, 6.0, 0.0003, 40) },
        ]),
        cavity: (118.0, 0.2, 0.3),
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.15,
        strokes: [
            Stroke { name: "Gung", at: 0.3, touch: 4.0, air: 0.5, on: [1.0, 0.1, 0.0, 0.0], snap: 0.05, snap_hz: 800.0, ..S },
            Stroke {
                name: "Deok",
                at: 0.7,
                touch: 0.3,
                level: 0.75,
                air: 0.05,
                on: [0.04, 1.0, 0.0, 0.0],
                snap: 0.35,
                snap_hz: 3200.0,
                ..S
            },
            Stroke { name: "Deong", at: 0.4, touch: 1.8, level: 0.85, air: 0.5, on: [1.0, 0.9, 0.0, 0.0], snap: 0.3, snap_hz: 3000.0, ..S },
            Stroke { name: "Gung, closed", at: 0.3, touch: 4.0, level: 0.9, damp: 0.07, air: 0.3, snap: 0.1, snap_hz: 900.0, ..S },
            Stroke { name: "Gi", at: 0.85, touch: 0.35, level: 0.42, on: [0.0, 1.0, 0.0, 0.0], snap: 0.3, snap_hz: 3400.0, ..S },
        ],
    },
    // One long drum: the right skin has a black spot and sings in whole partials, the left one is bass.
    Kind {
        name: "Mridangam",
        hz: 261.63,
        ring: 1.0,
        modes: Modes::Parts(&[
            Part {
                hz: 261.63,
                ring: 1.0,
                level: 1.0,
                what: What::List(&[
                    (1.0, 0.5, 0.9),
                    (2.0, 1.0, 1.0),
                    (3.0, 0.85, 0.85),
                    (4.01, 0.5, 0.6),
                    (5.03, 0.35, 0.45),
                    (6.1, 0.2, 0.3),
                    (8.2, 0.14, 0.2),
                    (11.0, 0.08, 0.12),
                ]),
            },
            Part {
                hz: 130.81,
                ring: 0.55,
                level: 1.1,
                what: What::List(&[(1.0, 1.0, 1.0), (1.95, 0.4, 0.6), (2.9, 0.25, 0.4), (3.9, 0.15, 0.25), (5.2, 0.1, 0.15)]),
            },
        ]),
        cavity: (120.0, 0.12, 0.3),
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 0.85,
        strokes: [
            Stroke { name: "Dhin", at: 0.5, touch: 1.3, air: 0.1, on: [1.0, 0.1, 0.0, 0.0], snap: 0.05, ..S },
            Stroke { name: "Nam", at: 0.95, touch: 0.4, low: 0.2, snap: 0.25, snap_hz: 3600.0, ..S },
            Stroke { name: "Thom", at: 0.3, touch: 4.0, air: 0.5, on: [0.0, 1.0, 0.0, 0.0], snap: 0.05, snap_hz: 700.0, ..S },
            Stroke { name: "Ta", at: 0.3, touch: 0.8, damp: 0.03, air: 0.2, on: [1.0, 0.2, 0.0, 0.0], snap: 0.5, snap_hz: 1800.0, ..S },
            Stroke { name: "Ki", at: 0.3, touch: 0.8, level: 0.45, damp: 0.03, air: 0.1, snap: 0.4, snap_hz: 2400.0, ..S },
        ],
    },
    // A small tight frame drum with five pairs of heavy cymbals.
    Kind {
        name: "Riq",
        hz: 210.0,
        ring: 0.35,
        modes: Modes::Skin(0.11, 0.2, 0.0, 7.0, 0.0003),
        cavity: NO_AIR,
        rattle: (0.95, 0.16, 650.0, 8300.0, 2.2, false),
        extra: "Rings",
        loud: 1.10,
        strokes: [
            Stroke { name: "Dum", at: 0.3, touch: 3.0, snap: 0.05, snap_hz: 900.0, seeds: 0.35, ..S },
            Stroke { name: "Tak", at: 0.94, touch: 0.45, low: 0.3, snap: 0.35, snap_hz: 3600.0, seeds: 0.7, ..S },
            Stroke { name: "Slap", at: 0.15, touch: 0.8, level: 0.8, damp: 0.05, snap: 0.6, snap_hz: 1500.0, seeds: 0.9, ..S },
            Stroke { name: "Rings", level: 0.0, seeds: 0.8, ..S },
            Stroke { name: "Shake", level: 0.0, seeds: 0.35, over: 0.04, ..S },
        ],
    },
    Kind {
        name: "Finger snap",
        hz: 1750.0,
        ring: 0.028,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (1.7, 0.6, 0.7), (2.6, 0.5, 0.5), (3.9, 0.3, 0.4)]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.90,
        strokes: [
            Stroke { name: "Snap", touch: 0.18, snap: 0.8, snap_hz: 2600.0, ..S },
            Stroke { name: "Loud", touch: 0.14, level: 1.25, snap: 1.0, snap_hz: 3000.0, ..S },
            Stroke { name: "Low", touch: 0.25, pitch: -4.0, snap: 0.6, snap_hz: 1600.0, ..S },
            Stroke { name: "Two hands", touch: 0.18, level: 0.8, snap: 0.7, snap_hz: 2500.0, more: (1, 0.014), ..S },
            Stroke { name: "Soft", touch: 0.25, level: 0.42, snap: 0.6, snap_hz: 2200.0, ..S },
        ],
    },
    // A foot on a floor of boards.
    Kind {
        name: "Stomp",
        hz: 62.0,
        ring: 0.22,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (1.7, -0.7, 0.7), (2.6, 0.5, 0.5), (3.9, -0.35, 0.35), (6.3, 0.2, 0.2), (9.5, -0.12, 0.12)]),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.00,
        strokes: [
            Stroke { name: "Stomp", touch: 5.0, snap: 0.15, snap_hz: 500.0, ..S },
            Stroke { name: "Heel", touch: 0.8, level: 0.8, low: 0.3, pitch: 2.0, snap: 0.4, snap_hz: 1400.0, ..S },
            Stroke { name: "Both feet", touch: 6.0, level: 0.8, snap: 0.12, snap_hz: 400.0, more: (1, 0.016), ..S },
            Stroke { name: "Muffled", touch: 6.0, level: 0.9, damp: 0.06, snap: 0.1, snap_hz: 400.0, ..S },
            Stroke { name: "Toe", touch: 1.4, level: 0.42, low: 0.5, pitch: 3.0, snap: 0.3, snap_hz: 1100.0, ..S },
        ],
    },
    // A gourd in a net of beads; the palm on its bottom moves the air in it.
    Kind {
        name: "Shekere",
        hz: 165.0,
        ring: 0.16,
        modes: Modes::List(&[(1.0, 1.0, 1.0), (2.1, 0.3, 0.6), (3.4, 0.2, 0.4)]),
        cavity: NO_AIR,
        rattle: (1.0, 0.075, 2600.0, 4600.0, 1.3, false),
        extra: "Beads",
        loud: 0.80,
        strokes: [
            Stroke { name: "Shake", level: 0.0, seeds: 1.0, over: 0.03, ..S },
            Stroke { name: "Accent", touch: 4.0, level: 0.15, seeds: 1.05, over: 0.018, ..S },
            Stroke { name: "Bottom", touch: 5.0, seeds: 0.6, ..S },
            Stroke { name: "Catch", touch: 3.0, level: 0.1, seeds: 0.8, over: 0.006, ..S },
            Stroke { name: "Back", level: 0.0, seeds: 0.5, over: 0.05, ..S },
        ],
    },
    // The small taiko that keeps the time: thick hide, stretched as hard as the ropes allow.
    Kind {
        name: "Shime daiko",
        hz: 520.0,
        ring: 0.17,
        modes: Modes::Skin(0.13, 0.12, 0.5, 5.0, 0.0025),
        cavity: NO_AIR,
        rattle: NO_SEEDS,
        extra: "Air",
        loud: 1.60,
        strokes: [
            Stroke { name: "Ten", at: 0.2, touch: 1.1, snap: 0.18, snap_hz: 2200.0, ..S },
            Stroke { name: "Edge", at: 0.85, touch: 0.6, level: 1.1, low: 0.4, snap: 0.4, snap_hz: 2900.0, ..S },
            Stroke { name: "Deep ten", at: 0.05, touch: 1.7, level: 1.05, snap: 0.1, snap_hz: 1500.0, ..S },
            Stroke { name: "Pressed", at: 0.3, touch: 1.2, level: 0.85, damp: 0.04, snap: 0.25, snap_hz: 1800.0, ..S },
            Stroke { name: "Tsuku", at: 0.3, touch: 1.2, level: 0.42, snap: 0.2, snap_hz: 2300.0, ..S },
        ],
    },
];

/// What the player has set for one instrument.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Set {
    pub kind: usize,
    /// Semitones.
    pub tune: f32,
    /// All from 0 to 1, with 0.5 as the instrument is by itself.
    pub ring: f32,
    pub tone: f32,
    pub extra: f32,
    pub hand: f32,
}

const MOST: usize = SHAPES + 8;
/// Partials of a lengthy kind may be split in two so that they shimmer.
const PAIRS: usize = 2;

#[derive(Clone)]
pub struct Hand {
    rate: f32,
    set: Option<Set>,
    bank: Bank,
    tones: [Tone; MOST],
    count: usize,
    /// Modes from here on are the air inside.
    air_from: usize,
    /// Where the modes of each part end, and the seconds in which a hand ends its sound.
    ends: [u8; PARTS],
    held: [f32; PARTS],
    /// The cloth that rubs: samples left and at the beginning, part of a round, force, contact.
    rub: (f32, f32, f32, f32, f32),
    pace: f32,
    /// What does not move in the sound of the newer kinds: a blow pushes to one side only.
    still: [f32; 2],
    blows: Blows,
    rattle: Rattle,
    rng: Rng,
    noise: [Svf; 2],
    seeds: [Svf; 2],
    snap: f32,
    snap_keep: f32,
    snap_tune: Tune,
    slide: f32,
    slide_at: f32,
    bend: f32,
    norm: f32,
    /// Blows still to come: how many, samples between them and until the next, force, contact.
    more: (u32, f32, f32, f32, f32),
    seeds_next: (f32, f32),
    pub alive: bool,
}

/// How loud a shape of a skin is beside the drum.
fn heard(t: &Tone, radius: f32) -> f32 {
    let size = std::f32::consts::TAU * t.freq * radius / 343.0;
    let far = (size / (1.0 + size)).powi(shapes()[t.shape].m.min(6) as i32);
    0.35 * t.close + 0.65 * t.over * far
}

fn fall(seconds: f32, rate: f32) -> f32 {
    (-6.907_755 / (seconds.max(1e-4) * rate)).exp()
}

impl Hand {
    pub fn new(rate: f32, seed: u32) -> Self {
        Self {
            rate,
            set: None,
            bank: Bank::new(MOST, rate),
            tones: [Tone::default(); MOST],
            count: 0,
            air_from: 0,
            ends: [MOST as u8; PARTS],
            held: [0.0; PARTS],
            rub: (0.0, 1.0, 0.0, 0.0, 0.0),
            pace: S.pace,
            still: [0.0; 2],
            blows: Blows::default(),
            rattle: Rattle::new(seed),
            rng: Rng::new(seed + 1),
            noise: Default::default(),
            seeds: Default::default(),
            snap: 0.0,
            snap_keep: 0.0,
            snap_tune: Tune::q(2000.0, 1.0, rate),
            slide: 0.0,
            slide_at: 0.0,
            bend: 1.0,
            norm: 1.0,
            more: (0, 0.0, 0.0, 0.0, 0.0),
            seeds_next: (0.0, 0.0),
            alive: false,
        }
    }

    pub fn stop(&mut self) {
        self.bank.silence();
        self.blows.clear();
        self.rattle.stop();
        self.snap = 0.0;
        self.more.0 = 0;
        self.rub.0 = 0.0;
        self.held = [0.0; PARTS];
        self.still = [0.0; 2];
        self.alive = false;
    }

    /// Builds the instrument. Does nothing if nothing has changed.
    pub fn shape(&mut self, s: &Set) {
        if self.set == Some(*s) {
            return;
        }
        let other = self.set.is_none_or(|o| o.kind != s.kind);
        if other {
            self.stop();
        }
        self.set = Some(*s);
        let k = &KINDS[s.kind.min(KINDS.len() - 1)];
        let up = (s.tune / 12.0).exp2();
        let long = 9f32.powf(2.0 * s.ring - 1.0);
        let bright = 3f32.powf(2.0 * s.tone - 1.0);
        self.count = 0;
        self.ends = [MOST as u8; PARTS];
        match k.modes {
            Modes::Parts(all) => {
                for (p, part) in all.iter().enumerate() {
                    let from = self.count;
                    match part.what {
                        What::Skin(radius, air, spring, dull, stiff, most) => {
                            let skin = Skin {
                                freq: part.hz * up,
                                radius,
                                air,
                                spring,
                                other: 1.1,
                                ring: part.ring * long * 0.85,
                                dull: dull * bright,
                                stiff,
                                near: 0.05 / bright.sqrt(),
                                mic: 0.55,
                            };
                            self.count += skin.tones(&mut self.tones[from..(from + most).min(MOST - 1)]);
                            for t in &mut self.tones[from..self.count] {
                                t.close = heard(t, radius);
                            }
                        }
                        What::List(list) => {
                            for (i, (ratio, level, ring)) in list.iter().enumerate() {
                                for j in 0..PAIRS {
                                    let split = 1.0 + 0.004 * j as f32 * (0.5 + dice(i as u32, 5, 9));
                                    let tilt = ratio.powf(0.9 * (2.0 * s.tone - 1.0));
                                    self.tones[self.count] = Tone {
                                        freq: part.hz * up * ratio * split,
                                        t60: part.ring * ring * long,
                                        close: level * tilt * if j == 0 { 1.0 } else { 0.45 },
                                        over: 0.0,
                                        shape: i,
                                        share: 1.0,
                                    };
                                    self.count += 1;
                                }
                            }
                        }
                    }
                    self.ends[p] = self.count as u8;
                    // The same blow makes every part as loud as its table says.
                    let all = (from..self.count).map(|i| {
                        let d = self.feel(k, i, 0.5) * self.tones[i].close;
                        d * d / (1.0 + (self.tones[i].freq * 0.0018).powi(4))
                    });
                    let share = part.level / all.sum::<f32>().sqrt().max(1e-6);
                    self.tones[from..self.count].iter_mut().for_each(|t| t.close *= share);
                }
            }
            Modes::Skin(radius, air, spring, dull, stiff) => {
                let skin = Skin {
                    freq: k.hz * up,
                    radius,
                    air,
                    spring,
                    other: 1.1,
                    ring: k.ring * long * 0.85,
                    dull: dull * bright,
                    stiff,
                    near: 0.05 / bright.sqrt(),
                    mic: 0.55,
                };
                self.count = skin.tones(&mut self.tones[..SHAPES + 3]);
                // Heard partly close by, partly from a step away. A shape with lines through the
                // middle pushes the air to one side and pulls it from the other, and a skin that
                // is small beside the wave hardly sends that anywhere: this is why the round first
                // shape is the note of a conga, although the hand strikes near the rim.
                for t in &mut self.tones[..self.count] {
                    t.close = heard(t, radius);
                }
            }
            Modes::List(all) => {
                for (i, (ratio, level, ring)) in all.iter().enumerate() {
                    for j in 0..PAIRS {
                        let split = 1.0 + 0.004 * j as f32 * (0.5 + dice(i as u32, 5, 9));
                        let tilt = ratio.powf(0.9 * (2.0 * s.tone - 1.0));
                        self.tones[self.count] = Tone {
                            freq: k.hz * up * ratio * split,
                            t60: k.ring * ring * long,
                            close: level * tilt * if j == 0 { 1.0 } else { 0.45 },
                            over: 0.0,
                            shape: i,
                            share: 1.0,
                        };
                        self.count += 1;
                    }
                }
            }
        }
        self.air_from = self.count;
        if k.cavity.2 > 0.0 {
            let (hz, t60, level) = k.cavity;
            self.tones[self.count] = Tone {
                freq: hz * (s.tune / 24.0).exp2(),
                t60: t60 * long.sqrt(),
                close: level * (0.25 + 1.5 * s.extra),
                over: 0.0,
                shape: 0,
                share: 1.0,
            };
            self.count += 1;
        }
        // All instruments are brought to the same loudness, measured on the open stroke.
        let mut sum = 1e-9;
        for i in 0..self.count {
            let t = self.tones[i];
            let d = self.reach(i, &k.strokes[0], k.strokes[0].at) * t.close;
            sum += d * d / (1.0 + (t.freq * k.strokes[0].touch * 0.0012).powi(4));
        }
        self.norm = 0.5 * k.loud / sum.sqrt().max(1e-3);
        for i in 0..self.count {
            let t = self.tones[i];
            self.bank.set(i, t.freq, t.t60);
            // Every partial comes from a slightly different side.
            let side = if i < self.air_from { 0.35 * (2.0 * dice(i as u32, 11, 4) - 1.0) } else { 0.0 };
            self.bank.gain(i, t.close * self.norm * (1.0 - side), t.close * self.norm * (1.0 + side));
        }
        self.bank.cut(self.count);
    }

    /// How well a stroke reaches a mode.
    fn reach(&self, i: usize, s: &Stroke, at: f32) -> f32 {
        let t = &self.tones[i];
        if i >= self.air_from {
            return s.air;
        }
        let k = &KINDS[self.set.map_or(0, |s| s.kind)];
        if let Modes::Parts(_) = k.modes {
            let p = self.part(i);
            let first = if p == 0 { 0 } else { self.ends[p - 1] as usize };
            let low = if t.freq < 1.25 * self.tones[first].freq { s.low } else { 1.0 };
            return self.feel(k, i, at) * low * s.on[p];
        }
        let low = if t.freq < 1.25 * self.tones[0].freq { s.low } else { 1.0 };
        match k.modes {
            Modes::Skin(..) => t.share * shapes()[t.shape].at(at) * low * 0.7,
            _ => (0.35 + 0.65 * (at * 1.57 * (1.0 + 0.8 * t.shape as f32)).sin().abs()) * low,
        }
    }

    /// Part of the instrument that a mode belongs to.
    fn part(&self, i: usize) -> usize {
        self.ends.iter().position(|e| i < *e as usize).unwrap_or(0)
    }

    /// How a mode of a part feels a blow at this place.
    fn feel(&self, k: &Kind, i: usize, at: f32) -> f32 {
        let (t, p) = (&self.tones[i], self.part(i));
        match k.modes {
            Modes::Parts(all) if matches!(all[p].what, What::Skin(..)) => t.share * shapes()[t.shape].at(at),
            _ => 0.35 + 0.65 * (at * 1.57 * (1.0 + 0.8 * t.shape as f32)).sin().abs(),
        }
    }

    /// `human` from 0 to 1 is how different two strokes are that should be the same.
    pub fn strike(&mut self, stroke: usize, vel: f32, human: f32) {
        let Some(set) = self.set else {
            return;
        };
        let k = &KINDS[set.kind.min(KINDS.len() - 1)];
        let s = &k.strokes[stroke.min(STROKES - 1)];
        let rate = self.rate;
        let mut wild = || human * self.rng.bell();
        let (a, b, c, d) = (wild(), wild(), wild(), wild());
        let at = (s.at + 0.05 * a).clamp(0.02, 0.98);
        let hand = vel.powf(1.5) * (1.0 + 0.10 * b).max(0.3);
        let force = s.level * hand;
        // A hard hand and a strong blow leave the skin sooner.
        let touch = s.touch * 0.001 * 3f32.powf(1.0 - 2.0 * set.hand) * (1.35 - 0.5 * vel) * (1.0 + 0.10 * c).max(0.4);
        for i in 0..self.count {
            let x = self.reach(i, s, at);
            self.bank.drive(i, x);
        }
        // The hand that stays on it, or has left it. What it does not touch goes on ringing.
        let parts = matches!(k.modes, Modes::Parts(_));
        for (held, on) in self.held.iter_mut().zip(s.on) {
            if on > 0.2 || !parts {
                *held = s.damp;
            }
        }
        let (tones, air, held, ends) = (self.tones, self.air_from, self.held, self.ends);
        self.bank.fade(|i| {
            let damp = held[ends.iter().position(|e| i < *e as usize).unwrap_or(0)];
            if damp > 0.0 && i < air { 1.0 / (1.0 / tones[i].t60.max(1e-4) + 1.0 / damp) } else { tones[i].t60 }
        });
        // A rod on the other skin leaves the pitch of the first one alone.
        if !parts || s.on[0] > 0.2 || !self.alive {
            self.bend = ((s.pitch + 0.12 * d) / 12.0).exp2();
            self.slide = s.slide;
            self.slide_at = 0.0;
            self.pace = s.pace;
        }
        if s.rub > 0.0 {
            self.rub = (s.rub * rate, s.rub * rate, 0.0, force, touch * rate);
        } else {
            self.rub.0 = 0.0;
            self.blows.add(0.0, touch * rate, force);
        }
        self.snap = s.snap * force * (0.35 + 0.9 * set.hand) * 0.55 * k.loud;
        self.snap_keep = fall(0.012 + 22.0 / s.snap_hz, rate);
        self.snap_tune = Tune::q((s.snap_hz * 2f32.powf(2.0 * set.tone - 1.0) * (1.0 + 0.08 * a)).min(rate * 0.4), 1.1, rate);
        self.more = (s.more.0, s.more.1 * rate, s.more.1 * rate, force, touch * rate);
        let seeds = s.seeds * hand * k.rattle.0 * if k.rattle.0 >= 0.9 { 0.4 + 1.2 * set.extra } else { 2.0 * set.extra };
        if seeds > 0.0 {
            self.rattle.push(seeds, s.over * rate);
        }
        self.seeds_next = (seeds, s.over * rate);
        self.alive = true;
    }

    /// Adds the sound. `tension` lets a hard blow sound higher at first.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], tension: f32) {
        let n = l.len().min(r.len()).min(SLICE);
        let Some(set) = self.set.filter(|_| self.alive) else {
            return;
        };
        let k = &KINDS[set.kind.min(KINDS.len() - 1)];
        let rate = self.rate;
        if self.more.0 > 0 {
            self.more.2 -= n as f32;
            while self.more.0 > 0 && self.more.2 < 0.0 {
                self.more.0 -= 1;
                let wait = (self.more.2 + n as f32).max(0.0);
                self.more.2 += self.more.1 * (1.0 + 0.12 * self.rng.both());
                let level = self.more.3 * (0.75 + 0.5 * self.rng.unit());
                self.blows.add(wait, self.more.4, level);
                if self.seeds_next.0 > 0.0 {
                    self.rattle.push(self.seeds_next.0 * (0.8 + 0.4 * self.rng.unit()), self.seeds_next.1);
                }
            }
        }
        let mut tension = tension;
        if self.rub.0 > 0.0 {
            self.scrub(n, k.hz * (set.tune / 12.0).exp2());
            tension = 0.0;
        }
        let mut force = [0f32; SLICE];
        let mut busy = self.blows.fill(&mut force[..n]);
        if self.snap > 1e-5 {
            for t in 0..n {
                let o = self.noise[0].tick(self.rng.both(), &self.snap_tune);
                let x = o.band * self.snap;
                self.snap *= self.snap_keep;
                l[t] += x;
                r[t] += x;
            }
            self.noise[0].settle();
        } else {
            self.snap = 0.0;
        }
        if !self.rattle.is_quiet() {
            let (_, t60, hits, hz, q, inside) = k.rattle;
            let keep = fall(t60 * 4f32.powf(2.0 * set.ring - 1.0), rate);
            // Rings are few and seeds are many.
            let chance = (hits * 3f32.powf(2.0 * set.extra - 1.0) / rate).min(1.0);
            let ring = fall(if inside { 0.0012 } else { 0.004 }, rate);
            let tune = Tune::q((hz * (set.tune / 24.0).exp2() * 1.6f32.powf(2.0 * set.tone - 1.0)).min(rate * 0.42), q, rate);
            // The sum over a second is the same at every rate.
            let level = (48_000.0 / rate).sqrt();
            for t in 0..n {
                let x = self.rattle.tick(keep, chance, ring);
                if inside {
                    force[t] += x * 0.9 * 48_000.0 / rate;
                } else {
                    let a = self.seeds[0].tick(x * level, &tune);
                    let y = self.seeds[1].tick(a.band + 0.25 * a.high, &tune);
                    let y = (y.band + 0.3 * y.high) * 5.0 * k.loud;
                    l[t] += y;
                    r[t] += y;
                }
            }
            self.seeds.iter_mut().for_each(Svf::settle);
            busy |= inside;
        }
        self.slide_at += n as f32 / rate;
        let slide = self.slide * (1.0 - (-self.slide_at / self.pace).exp());
        let swing = if tension > 0.003 {
            let s = self.bank.swing();
            1.0 + 0.10 * tension * s / (0.5 + s)
        } else {
            1.0
        };
        let bend = self.bend * (slide / 12.0).exp2() * swing;
        self.bank.process(busy.then_some(&force[..n]), bend, 1.0, &mut l[..n], &mut r[..n]);
        if set.kind >= TUPAN as usize {
            let slow = 88.0 / rate;
            for t in 0..n {
                self.still[0] += (l[t] - self.still[0]) * slow;
                self.still[1] += (r[t] - self.still[1]) * slow;
                l[t] -= self.still[0];
                r[t] -= self.still[1];
            }
        }
        self.alive =
            !self.bank.is_quiet() || self.blows.busy || self.snap > 0.0 || !self.rattle.is_quiet() || self.more.0 > 0 || self.rub.0 > 0.0;
    }

    /// The cloth takes the skin along and slips, once in every round of the pitch it has now.
    fn scrub(&mut self, n: usize, hz: f32) {
        let (mut left, whole, mut at, force, touch) = self.rub;
        let slide = self.slide * (1.0 - (-self.slide_at / self.pace).exp());
        let round = self.rate / (hz * self.bend * (slide / 12.0).exp2());
        // The hand moves slowly at both ends of its way.
        let speed = (std::f32::consts::PI * (1.0 - left / whole)).sin().max(0.0).powf(0.6);
        while at < n as f32 {
            let level = force * speed * (1.0 + 0.10 * self.rng.both());
            self.blows.add((at + 0.01 * round * self.rng.both()).max(0.0), touch.min(0.6 * round), level);
            at += round;
        }
        left -= n as f32;
        self.rub = (left, whole, at - n as f32, force, touch);
    }

    /// Loudness for the lamps.
    pub fn swing(&self) -> f32 {
        mix(0.0, 1.0, self.bank.swing().sqrt().min(1.0)).max(self.snap)
    }
}
