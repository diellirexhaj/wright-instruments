//! The machines an echo can come from: what each does to the sound on every round.

use crate::kit::Code;

/// What the window shows for a machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Works {
    Tape,
    Drum,
    Oil,
    Buckets,
    Memory,
    Radio,
    Haze,
    Mirror,
}

#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub name: &'static str,
    pub about: &'static str,
    pub works: Works,
    /// Low and high cut in Hz (0 is none), and how much the high cut rings.
    pub low: f32,
    pub high: f32,
    pub edge: f32,
    /// Frequency, gain in dB and Q.
    pub bell: (f32, f32, f32),
    /// How far into saturation it works, in dB; below -60 it is clean.
    pub push: f32,
    /// Limits of the two half waves, and the hardness of the corner (0 is soft).
    pub shape: (f64, f64),
    pub knee: f64,
    pub clock: f32,
    pub code: Code,
    /// How sluggish its noise reduction is.
    pub breath: f32,
    /// Its own noise in dB.
    pub hiss: f32,
    /// Slow and fast changes of speed in cents, and how often the slow one turns per second.
    pub wow: f32,
    pub flutter: f32,
    pub turn: f32,
    pub smear: f32,
    pub drops: f32,
}

const CLEAN: Style = Style {
    name: "Clean",
    about: "Nothing is lost, every echo as the first",
    works: Works::Memory,
    low: 0.0,
    high: 0.0,
    edge: 0.6,
    bell: (1000.0, 0.0, 1.0),
    push: -99.0,
    shape: (1.0, 1.0),
    knee: 0.0,
    clock: 0.0,
    code: Code::None,
    breath: 0.0,
    hiss: -120.0,
    wow: 0.0,
    flutter: 0.0,
    turn: 0.6,
    smear: 0.0,
    drops: 0.0,
};
const TAPE: Style = Style {
    works: Works::Tape,
    low: 35.0,
    high: 13_000.0,
    push: 0.0,
    shape: (1.0, 1.0),
    hiss: -62.0,
    wow: 3.0,
    flutter: 1.5,
    turn: 0.7,
    ..CLEAN
};
const CHIP: Style = Style {
    works: Works::Buckets,
    low: 60.0,
    high: 3800.0,
    edge: 0.72,
    push: 0.0,
    shape: (0.9, 1.1),
    knee: 0.35,
    breath: 0.6,
    hiss: -66.0,
    ..CLEAN
};
const BITS: Style = Style { works: Works::Memory, low: 20.0, high: 9000.0, edge: 0.8, hiss: -90.0, ..CLEAN };
const AIR: Style = Style { works: Works::Radio, push: 6.0, shape: (0.8, 1.0), knee: 0.3, hiss: -56.0, ..CLEAN };

pub const STYLES: [Style; 36] = [
    Style {
        name: "Tape loop, tubes",
        about: "Warm, round, darker with every turn of the loop",
        low: 55.0,
        high: 6200.0,
        bell: (190.0, 1.4, 0.7),
        push: 7.0,
        shape: (1.0, 0.72),
        wow: 6.0,
        flutter: 3.0,
        turn: 0.8,
        ..TAPE
    },
    Style {
        name: "Tape loop, transistors",
        about: "A long loop and several heads, firm middle",
        low: 90.0,
        high: 5200.0,
        bell: (900.0, 1.6, 0.6),
        push: 5.0,
        shape: (0.9, 0.95),
        wow: 7.0,
        flutter: 4.0,
        turn: 1.1,
        ..TAPE
    },
    Style {
        name: "Tape loop, worn out",
        about: "Weak motor, dirty heads, holes in the tape",
        low: 130.0,
        high: 3300.0,
        bell: (700.0, 2.2, 0.7),
        push: 9.0,
        shape: (0.8, 0.66),
        wow: 22.0,
        flutter: 9.0,
        turn: 0.55,
        drops: 0.8,
        hiss: -50.0,
        ..TAPE
    },
    Style {
        name: "Studio tape",
        about: "A large machine at full speed, only a little softer",
        low: 28.0,
        high: 15_000.0,
        bell: (70.0, 1.2, 0.8),
        push: 2.0,
        wow: 1.5,
        flutter: 0.8,
        turn: 0.5,
        hiss: -70.0,
        ..TAPE
    },
    Style {
        name: "Studio tape, half speed",
        about: "More bass, less treble, fuller",
        low: 24.0,
        high: 9000.0,
        bell: (52.0, 2.4, 0.8),
        push: 5.0,
        wow: 3.0,
        flutter: 1.2,
        turn: 0.4,
        ..TAPE
    },
    Style {
        name: "Cassette",
        about: "Small tracks, small motor, a soft hiss",
        low: 60.0,
        high: 7600.0,
        bell: (110.0, 1.6, 0.8),
        push: 8.0,
        shape: (0.85, 0.85),
        wow: 12.0,
        flutter: 7.0,
        turn: 1.4,
        breath: 0.4,
        hiss: -52.0,
        ..TAPE
    },
    Style {
        name: "Wire recorder",
        about: "Steel wire instead of tape, thin and hollow",
        low: 260.0,
        high: 3600.0,
        edge: 1.1,
        bell: (1500.0, 4.0, 0.9),
        push: 9.0,
        shape: (0.7, 0.8),
        wow: 16.0,
        flutter: 11.0,
        turn: 1.9,
        hiss: -48.0,
        ..TAPE
    },
    Style {
        name: "Dictation machine",
        about: "Made for words, not for music",
        low: 320.0,
        high: 3000.0,
        edge: 1.0,
        bell: (1700.0, 5.0, 1.0),
        push: 12.0,
        shape: (0.6, 0.6),
        wow: 20.0,
        flutter: 10.0,
        turn: 2.3,
        breath: 0.8,
        hiss: -47.0,
        ..TAPE
    },
    Style {
        name: "Magnetic drum",
        about: "Runs evenly and very clear, a hard steel wheel",
        works: Works::Drum,
        low: 75.0,
        high: 8400.0,
        bell: (2400.0, 2.0, 0.7),
        push: 5.0,
        shape: (1.0, 0.8),
        wow: 2.5,
        flutter: 5.0,
        turn: 2.6,
        hiss: -64.0,
        ..TAPE
    },
    Style {
        name: "Magnetic drum, tubes",
        about: "The same wheel, pushed by hot valves",
        works: Works::Drum,
        low: 95.0,
        high: 5600.0,
        bell: (1200.0, 2.6, 0.6),
        push: 11.0,
        shape: (1.0, 0.55),
        wow: 5.0,
        flutter: 6.0,
        turn: 2.2,
        hiss: -58.0,
        ..TAPE
    },
    Style {
        name: "Oil can",
        about: "A charge on a disc in oil, short, dark, swimming",
        works: Works::Oil,
        low: 170.0,
        high: 1900.0,
        edge: 0.9,
        bell: (560.0, 4.5, 0.8),
        push: 5.0,
        shape: (0.8, 0.7),
        wow: 34.0,
        flutter: 7.0,
        turn: 1.7,
        smear: 0.55,
        hiss: -54.0,
        ..TAPE
    },
    Style {
        name: "Oil can, bright",
        about: "Fresh oil, still never quite in tune",
        works: Works::Oil,
        low: 120.0,
        high: 4600.0,
        bell: (900.0, 2.5, 0.7),
        push: 4.0,
        wow: 22.0,
        flutter: 4.0,
        turn: 2.4,
        smear: 0.4,
        ..TAPE
    },
    Style { name: "Bucket brigade", about: "Passes the charge on, round and dark", low: 70.0, high: 3300.0, push: 5.0, ..CHIP },
    Style {
        name: "Bucket brigade, long",
        about: "More buckets, slower clock, whistling edge",
        low: 80.0,
        high: 2100.0,
        edge: 0.95,
        push: 7.0,
        clock: 9000.0,
        breath: 0.9,
        hiss: -58.0,
        ..CHIP
    },
    Style {
        name: "Bucket brigade, bright",
        about: "Short chain with a fast clock",
        low: 60.0,
        high: 6400.0,
        push: 3.0,
        breath: 0.35,
        ..CHIP
    },
    Style {
        name: "Bucket brigade, cheap",
        about: "Leaky buckets without noise reduction",
        low: 160.0,
        high: 2700.0,
        edge: 1.2,
        push: 12.0,
        shape: (0.55, 0.8),
        knee: 0.15,
        clock: 7200.0,
        breath: 0.0,
        hiss: -46.0,
        ..CHIP
    },
    Style { name: "Clean", ..CLEAN },
    Style {
        name: "Digital, first years",
        about: "Twelve bits and a steep filter",
        high: 7200.0,
        edge: 0.95,
        clock: 17_000.0,
        code: Code::Even(12.0),
        push: 1.0,
        shape: (1.0, 1.0),
        knee: 0.05,
        ..BITS
    },
    Style {
        name: "Digital rack",
        about: "Coarse steps that follow the level, solid and warm",
        low: 30.0,
        high: 10_500.0,
        edge: 0.7,
        clock: 32_000.0,
        code: Code::Range(9.0),
        push: 3.0,
        shape: (1.0, 0.92),
        breath: 0.25,
        ..BITS
    },
    Style {
        name: "Digital, nineties",
        about: "Smooth and a little rounded",
        high: 14_500.0,
        edge: 0.65,
        clock: 0.0,
        code: Code::Even(16.0),
        ..BITS
    },
    Style {
        name: "Digital pedal",
        about: "Eight bits, squeezed and stretched again",
        low: 70.0,
        high: 5800.0,
        edge: 0.8,
        clock: 15_600.0,
        code: Code::Log(8.0),
        breath: 0.5,
        push: 4.0,
        shape: (0.9, 0.9),
        knee: 0.1,
        hiss: -64.0,
        ..BITS
    },
    Style {
        name: "One bit",
        about: "Only up or down: grainy, trembling edges",
        low: 80.0,
        high: 4600.0,
        edge: 0.7,
        clock: 34_000.0,
        code: Code::Delta,
        push: 2.0,
        hiss: -60.0,
        ..BITS
    },
    Style {
        name: "Old sampler",
        about: "Low rate, no filter, ringing treble",
        low: 25.0,
        high: 0.0,
        clock: 13_500.0,
        code: Code::Even(10.0),
        push: 2.0,
        shape: (1.0, 1.0),
        knee: 0.04,
        ..BITS
    },
    Style {
        name: "Toy",
        about: "Six bits in a plastic box",
        low: 280.0,
        high: 4200.0,
        edge: 1.4,
        bell: (1300.0, 5.0, 1.2),
        clock: 7800.0,
        code: Code::Even(6.0),
        push: 6.0,
        shape: (0.7, 0.7),
        knee: 0.05,
        ..BITS
    },
    Style {
        name: "Telephone",
        about: "Three octaves of a voice",
        low: 330.0,
        high: 3300.0,
        edge: 0.95,
        bell: (1900.0, 4.0, 0.9),
        code: Code::Log(8.0),
        clock: 8000.0,
        ..AIR
    },
    Style {
        name: "Kitchen radio",
        about: "Medium wave through a small loudspeaker",
        low: 190.0,
        high: 4300.0,
        edge: 0.9,
        bell: (820.0, 4.5, 0.8),
        push: 9.0,
        breath: 0.5,
        ..AIR
    },
    Style {
        name: "Short wave",
        about: "Fades and comes back from far away",
        low: 260.0,
        high: 2700.0,
        edge: 1.3,
        bell: (1100.0, 5.0, 1.1),
        push: 10.0,
        drops: 1.6,
        wow: 9.0,
        turn: 0.3,
        hiss: -42.0,
        ..AIR
    },
    Style {
        name: "Megaphone",
        about: "All middle, shouted",
        low: 520.0,
        high: 3900.0,
        edge: 1.2,
        bell: (1800.0, 9.0, 1.6),
        push: 17.0,
        shape: (0.5, 0.7),
        knee: 0.2,
        ..AIR
    },
    Style {
        name: "Intercom",
        about: "Behind a grille next to the door",
        low: 430.0,
        high: 2600.0,
        edge: 1.5,
        bell: (1000.0, 6.0, 1.8),
        push: 14.0,
        shape: (0.55, 0.55),
        knee: 0.12,
        hiss: -48.0,
        ..AIR
    },
    Style {
        name: "Film sound",
        about: "Light through a flickering strip",
        low: 110.0,
        high: 5200.0,
        bell: (2600.0, 2.5, 0.8),
        push: 8.0,
        shape: (0.75, 0.9),
        wow: 9.0,
        flutter: 9.0,
        turn: 2.9,
        hiss: -48.0,
        drops: 0.3,
        ..AIR
    },
    Style {
        name: "Tube amplifier",
        about: "Every echo through a hot combo",
        low: 95.0,
        high: 4800.0,
        bell: (2300.0, 4.5, 0.8),
        push: 16.0,
        shape: (1.0, 0.5),
        hiss: -58.0,
        ..AIR
    },
    Style {
        name: "Under water",
        about: "Heavy, slow, without edges",
        works: Works::Haze,
        low: 40.0,
        high: 780.0,
        edge: 1.5,
        bell: (260.0, 4.0, 0.8),
        push: 0.0,
        wow: 26.0,
        turn: 0.35,
        smear: 0.6,
        ..CLEAN
    },
    Style {
        name: "Fog",
        about: "Echoes that melt into each other",
        works: Works::Haze,
        low: 90.0,
        high: 5400.0,
        smear: 0.95,
        wow: 5.0,
        turn: 0.4,
        push: 0.0,
        ..CLEAN
    },
    Style {
        name: "Fog bank",
        about: "After three rounds only a cloud is left",
        works: Works::Haze,
        low: 140.0,
        high: 3400.0,
        smear: 1.35,
        wow: 9.0,
        turn: 0.25,
        push: 2.0,
        ..CLEAN
    },
    Style {
        name: "Backwards tape",
        about: "The reel is turned round, every echo swells up",
        works: Works::Mirror,
        low: 60.0,
        high: 7000.0,
        push: 5.0,
        shape: (1.0, 0.8),
        wow: 6.0,
        flutter: 2.0,
        hiss: -62.0,
        ..CLEAN
    },
    Style { name: "Backwards, clean", about: "Turned round and otherwise untouched", works: Works::Mirror, ..CLEAN },
];

pub const NAMES: &[&str] = &{
    let mut out = [""; STYLES.len()];
    let mut k = 0;
    while k < STYLES.len() {
        out[k] = STYLES[k].name;
        k += 1;
    }
    out
};
