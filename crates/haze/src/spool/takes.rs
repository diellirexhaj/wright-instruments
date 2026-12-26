//! What is on the tapes: forty recordings, described by who plays, on what, and how. Nothing is
//! recorded; the players are calculated while a tape runs.

/// A resonance: Hz, how narrow, dB.
pub type Peak = (f32, f32, f32);

/// What makes the wave.
#[derive(Clone, Copy, Debug)]
pub enum Wave {
    /// Bow, lips, vocal cords, a plucked string.
    Saw,
    /// A reed on a straight pipe, or an organ pipe that is closed: share of the time it is open.
    Pulse(f32),
    /// Single tones: how many times the pitch, how loud, seconds to lose 60 dB (0 never).
    Tones(&'static [(f32, f32, f32)]),
    /// Only air.
    Air,
}

/// Some who play the same.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    pub players: usize,
    /// Half tones from the key.
    pub apart: f32,
    pub level: f32,
    pub wave: Wave,
    pub body: &'static [Peak],
    /// How much passes beside the resonances.
    pub direct: f32,
    /// Brightness at the start, later, and seconds in between.
    pub cut: (f32, f32, f32),
    /// Seconds until they are there, and how unequal they start.
    pub starts: (f32, f32),
    /// Seconds to lose 60 dB, 0 for those who play on.
    pub falls: f32,
    /// Cents between the players.
    pub detune: f32,
    /// Vibrato: turns a second, cents, seconds until it comes.
    pub sway: (f32, f32, f32),
    /// Cents they start too low.
    pub scoop: f32,
    /// How much the loudness of each one wanders.
    pub wander: f32,
    /// Bow, breath or hiss, and where it lies in Hz.
    pub noise: (f32, f32),
    /// Strokes a second for those who tremble, 0 for a long tone.
    pub shake: f32,
}

const G: Group = Group {
    players: 1,
    apart: 0.0,
    level: 1.0,
    wave: Wave::Saw,
    body: &[],
    direct: 1.0,
    cut: (4000.0, 4000.0, 1.0),
    starts: (0.06, 0.3),
    falls: 0.0,
    detune: 5.0,
    sway: (5.6, 14.0, 0.3),
    scoop: 0.0,
    wander: 0.25,
    noise: (0.0, 2000.0),
    shake: 0.0,
};

pub struct Take {
    pub name: &'static str,
    /// For the label in the window.
    pub color: u32,
    pub groups: &'static [Group],
    /// Highest frequency that the microphone and the tape kept.
    pub top: f32,
    /// Makes all takes equally loud, in dB, measured.
    pub trim: f32,
}

const VIOLIN: &[Peak] =
    &[(282.0, 9.0, 2.0), (455.0, 8.0, 3.0), (550.0, 9.0, 3.0), (960.0, 5.0, -1.0), (1550.0, 4.0, -1.0), (2550.0, 2.6, 5.0), (3900.0, 3.0, 1.0)];
const VIOLA: &[Peak] =
    &[(218.0, 9.0, 3.0), (355.0, 8.0, 4.0), (470.0, 7.0, 2.0), (780.0, 5.0, 0.0), (1250.0, 4.0, 1.0), (2050.0, 2.8, 3.0), (3100.0, 3.0, -2.0)];
const CELLO: &[Peak] =
    &[(98.0, 8.0, 2.0), (178.0, 8.0, 4.0), (225.0, 7.0, 3.0), (400.0, 5.0, 1.0), (640.0, 4.0, 1.0), (1150.0, 3.0, 1.0), (2050.0, 2.6, 2.0)];
const BASS: &[Peak] = &[(62.0, 6.0, 3.0), (108.0, 7.0, 4.0), (190.0, 5.0, 2.0), (330.0, 4.0, 1.0), (620.0, 3.0, 0.0), (1300.0, 3.0, -2.0)];
const MEN_AH: &[Peak] = &[(640.0, 7.0, 10.0), (1090.0, 9.0, 7.0), (2520.0, 14.0, 5.0), (2900.0, 14.0, 5.0), (3350.0, 14.0, -3.0)];
const WOMEN_AH: &[Peak] = &[(820.0, 7.0, 10.0), (1190.0, 9.0, 8.0), (2820.0, 13.0, 1.0), (3700.0, 13.0, 0.0), (4900.0, 14.0, -8.0)];
const BOYS_AH: &[Peak] = &[(760.0, 6.0, 9.0), (1420.0, 8.0, 5.0), (3050.0, 10.0, 6.0), (4150.0, 11.0, 4.0)];
const HUM: &[Peak] = &[(270.0, 4.0, 10.0), (1020.0, 7.0, -9.0), (2200.0, 9.0, -14.0)];
const WHISPER: &[Peak] = &[(780.0, 5.0, 4.0), (1500.0, 6.0, 5.0), (2700.0, 7.0, 6.0), (4100.0, 6.0, 3.0)];
const TRUMPET: &[Peak] = &[(1150.0, 2.0, 6.0), (2300.0, 2.2, 3.0), (4200.0, 2.5, -2.0)];
const TROMBONE: &[Peak] = &[(520.0, 2.0, 5.0), (1100.0, 2.4, 2.0), (2300.0, 2.5, -3.0)];
const HORN: &[Peak] = &[(330.0, 2.2, 6.0), (720.0, 2.4, 1.0), (1500.0, 3.0, -7.0)];
const SAX: &[Peak] = &[(420.0, 3.0, 4.0), (850.0, 3.0, 5.0), (1700.0, 3.5, 3.0), (2900.0, 3.5, 2.0)];
const OBOE: &[Peak] = &[(1080.0, 3.4, 10.0), (2900.0, 3.6, 6.0)];
const BASSOON: &[Peak] = &[(440.0, 3.6, 9.0), (1180.0, 4.0, 3.0), (2200.0, 4.0, -4.0)];
const CLARINET: &[Peak] = &[(1500.0, 2.0, 3.0), (3000.0, 3.0, 0.0)];
const WOODEN: &[Peak] = &[(105.0, 7.0, 5.0), (205.0, 6.0, 4.0), (410.0, 5.0, 1.0), (1700.0, 3.0, 0.0)];
const BOX: &[Peak] = &[(240.0, 6.0, 3.0), (590.0, 5.0, 3.0), (2100.0, 3.0, 4.0), (4200.0, 3.0, 3.0)];

const FLUTE: Wave = Wave::Tones(&[(1.0, 1.0, 0.0), (2.0, 0.34, 0.0), (3.0, 0.16, 0.0), (4.0, 0.045, 0.0), (5.0, 0.022, 0.0), (6.0, 0.008, 0.0)]);
const LOW_FLUTE: Wave = Wave::Tones(&[(1.0, 1.0, 0.0), (2.0, 0.55, 0.0), (3.0, 0.30, 0.0), (4.0, 0.10, 0.0), (5.0, 0.05, 0.0)]);
const RECORDER: Wave = Wave::Tones(&[(1.0, 1.0, 0.0), (2.0, 0.09, 0.0), (3.0, 0.13, 0.0), (4.0, 0.02, 0.0), (5.0, 0.03, 0.0)]);
const PRINCIPAL: Wave = Wave::Tones(&[
    (0.5, 0.42, 0.0),
    (1.0, 1.0, 0.0),
    (2.0, 0.72, 0.0),
    (3.0, 0.36, 0.0),
    (4.0, 0.44, 0.0),
    (6.0, 0.22, 0.0),
    (8.0, 0.18, 0.0),
    (12.0, 0.07, 0.0),
]);
const VIBES: Wave = Wave::Tones(&[(1.0, 1.0, 7.0), (4.0, 0.22, 2.2), (10.1, 0.09, 0.35), (5.6, 0.05, 0.12)]);
const MUSIC_BOX: Wave = Wave::Tones(&[(1.0, 1.0, 3.2), (6.27, 0.24, 0.9), (17.5, 0.06, 0.2), (2.02, 0.10, 1.6)]);
const GLASS: Wave = Wave::Tones(&[(1.0, 1.0, 0.0), (2.0, 0.07, 0.0), (3.01, 0.035, 0.0)]);
const SAW_BLADE: Wave = Wave::Tones(&[(1.0, 1.0, 0.0), (2.0, 0.05, 0.0), (2.76, 0.012, 0.0)]);
const HARP_OF_WIND: Wave = Wave::Tones(&[(1.0, 0.7, 0.0), (2.0, 1.0, 0.0), (3.0, 0.8, 0.0), (4.0, 0.55, 0.0), (5.0, 0.4, 0.0), (6.0, 0.25, 0.0), (8.0, 0.16, 0.0)]);

const BOWED: Group = Group { noise: (0.05, 3200.0), starts: (0.085, 0.45), sway: (5.9, 17.0, 0.25), scoop: 14.0, ..G };
const SUNG: Group = Group {
    direct: 0.05,
    cut: (3200.0, 5200.0, 0.2),
    starts: (0.10, 0.6),
    detune: 9.0,
    sway: (5.3, 24.0, 0.5),
    scoop: 45.0,
    wander: 0.3,
    noise: (0.05, 2600.0),
    ..G
};
const BLOWN: Group = Group { starts: (0.05, 0.5), sway: (5.0, 7.0, 0.8), scoop: 30.0, noise: (0.018, 1800.0), wander: 0.2, ..G };
const STRUCK: Group = Group { starts: (0.002, 0.0), sway: (0.0, 0.0, 0.0), wander: 0.0, detune: 1.5, noise: (0.0, 2000.0), ..G };

const fn take(name: &'static str, color: u32, top: f32, trim: f32, groups: &'static [Group]) -> Take {
    Take { name, color, groups, top, trim }
}

pub const TAKES: [Take; 40] = [
    take("Three violins", 0xb4532e, 7000.0, 0.0, &[Group { players: 3, body: VIOLIN, direct: 0.55, cut: (5200.0, 4200.0, 0.3), detune: 7.0, ..BOWED }]),
    take(
        "Violin section",
        0xc46a35,
        7500.0,
        0.0,
        &[
            Group { players: 4, body: VIOLIN, direct: 0.5, cut: (4600.0, 3900.0, 0.4), detune: 11.0, starts: (0.14, 0.6), ..BOWED },
            Group { players: 3, body: VIOLA, level: 0.8, direct: 0.5, cut: (4000.0, 3400.0, 0.4), detune: 12.0, starts: (0.15, 0.6), ..BOWED },
        ],
    ),
    take("Violas", 0x9d4a2b, 6500.0, 0.0, &[Group { players: 3, body: VIOLA, direct: 0.55, cut: (3800.0, 3200.0, 0.3), detune: 7.0, sway: (5.5, 16.0, 0.3), ..BOWED }]),
    take(
        "Cello",
        0x7f3a22,
        6000.0,
        0.0,
        &[Group { players: 1, body: CELLO, direct: 0.6, cut: (3600.0, 2700.0, 0.25), sway: (5.2, 20.0, 0.35), noise: (0.06, 2400.0), ..BOWED }],
    ),
    take(
        "Cellos and violins",
        0xa65a3a,
        7000.0,
        0.0,
        &[
            Group { players: 2, body: CELLO, apart: -12.0, direct: 0.6, cut: (3000.0, 2300.0, 0.3), ..BOWED },
            Group { players: 3, body: VIOLIN, level: 0.75, direct: 0.5, cut: (4800.0, 4000.0, 0.3), detune: 8.0, ..BOWED },
        ],
    ),
    take(
        "Double basses",
        0x5c2c1c,
        4200.0,
        0.0,
        &[Group { players: 2, body: BASS, apart: -12.0, direct: 0.7, cut: (2200.0, 1500.0, 0.3), sway: (4.7, 11.0, 0.5), noise: (0.07, 1400.0), ..BOWED }],
    ),
    take(
        "Trembling strings",
        0xd0813f,
        7500.0,
        0.0,
        &[
            Group { players: 4, body: VIOLIN, direct: 0.5, cut: (4400.0, 3800.0, 0.4), detune: 13.0, shake: 11.5, noise: (0.09, 3500.0), sway: (5.0, 5.0, 0.4), ..BOWED },
            Group { players: 2, body: VIOLA, direct: 0.5, cut: (3600.0, 3200.0, 0.4), detune: 13.0, shake: 10.7, noise: (0.09, 3000.0), sway: (5.0, 5.0, 0.4), ..BOWED },
        ],
    ),
    take(
        "Plucked strings",
        0xe0a060,
        7000.0,
        0.0,
        &[Group { players: 4, body: VIOLA, direct: 0.4, cut: (4200.0, 500.0, 0.07), falls: 0.85, detune: 7.0, starts: (0.003, 3.0), noise: (0.0, 2000.0), ..STRUCK }],
    ),
    take(
        "Flute",
        0x3f8f8a,
        7000.0,
        0.0,
        &[Group { wave: FLUTE, sway: (5.1, 9.0, 0.35), starts: (0.055, 0.0), scoop: 25.0, noise: (0.075, 1500.0), wander: 0.45, ..G }],
    ),
    take(
        "Three flutes",
        0x57a89c,
        7000.0,
        0.0,
        &[Group { players: 3, wave: FLUTE, sway: (4.9, 8.0, 0.3), starts: (0.065, 0.6), scoop: 30.0, noise: (0.06, 1500.0), detune: 7.0, wander: 0.4, ..G }],
    ),
    take(
        "Low flute",
        0x2f6f70,
        5000.0,
        0.0,
        &[Group { wave: LOW_FLUTE, apart: -12.0, sway: (4.6, 7.0, 0.4), starts: (0.08, 0.0), scoop: 25.0, noise: (0.10, 900.0), wander: 0.4, ..G }],
    ),
    take(
        "Recorder",
        0x86c2a0,
        7000.0,
        0.0,
        &[Group { wave: RECORDER, apart: 12.0, sway: (5.0, 3.0, 0.6), starts: (0.03, 0.0), scoop: 40.0, noise: (0.035, 3000.0), wander: 0.2, ..G }],
    ),
    take(
        "Mixed choir",
        0x6b5aa8,
        6500.0,
        0.0,
        &[Group { players: 4, body: MEN_AH, ..SUNG }, Group { players: 4, body: WOMEN_AH, level: 0.8, sway: (5.6, 26.0, 0.5), ..SUNG }],
    ),
    take("Women", 0x9a6fc0, 7000.0, 0.0, &[Group { players: 4, body: WOMEN_AH, sway: (5.6, 24.0, 0.45), ..SUNG }]),
    take("Men", 0x4a3f86, 6000.0, 0.0, &[Group { players: 4, body: MEN_AH, cut: (2600.0, 4200.0, 0.25), ..SUNG }]),
    take(
        "Boys",
        0xb99be0,
        7500.0,
        0.0,
        &[Group { players: 5, body: BOYS_AH, sway: (5.4, 7.0, 0.8), detune: 10.0, noise: (0.07, 3400.0), scoop: 35.0, ..SUNG }],
    ),
    take(
        "One soprano",
        0xc982c9,
        7500.0,
        0.0,
        &[Group { players: 1, body: WOMEN_AH, apart: 0.0, sway: (5.9, 48.0, 0.6), detune: 0.0, noise: (0.035, 3000.0), scoop: 60.0, starts: (0.13, 0.0), ..SUNG }],
    ),
    take(
        "Humming",
        0x7a6a98,
        4000.0,
        0.0,
        &[Group { players: 5, body: HUM, direct: 0.02, cut: (1500.0, 1800.0, 0.3), sway: (5.0, 14.0, 0.6), noise: (0.02, 900.0), starts: (0.14, 0.6), ..SUNG }],
    ),
    take(
        "Trumpets",
        0xd9a326,
        8000.0,
        0.0,
        &[Group { players: 3, body: TRUMPET, direct: 0.5, cut: (700.0, 4600.0, 0.045), detune: 6.0, starts: (0.035, 0.5), ..BLOWN }],
    ),
    take(
        "Brass section",
        0xc98a1e,
        7000.0,
        0.0,
        &[
            Group { players: 2, body: TRUMPET, direct: 0.5, cut: (700.0, 3600.0, 0.06), detune: 6.0, ..BLOWN },
            Group { players: 3, body: TROMBONE, direct: 0.5, cut: (450.0, 2700.0, 0.07), detune: 7.0, apart: -12.0, level: 0.9, ..BLOWN },
        ],
    ),
    take(
        "French horns",
        0xb58735,
        4500.0,
        0.0,
        &[Group { players: 3, body: HORN, direct: 0.4, cut: (380.0, 1500.0, 0.09), detune: 6.0, starts: (0.08, 0.5), noise: (0.012, 900.0), ..BLOWN }],
    ),
    take(
        "Trombones",
        0xa8701c,
        5500.0,
        0.0,
        &[Group { players: 3, body: TROMBONE, direct: 0.5, cut: (420.0, 2300.0, 0.07), detune: 6.0, starts: (0.06, 0.5), ..BLOWN }],
    ),
    take(
        "Saxophones",
        0xe0b04a,
        7000.0,
        0.0,
        &[Group { players: 3, body: SAX, direct: 0.45, cut: (1400.0, 3400.0, 0.05), detune: 9.0, sway: (5.3, 17.0, 0.35), noise: (0.06, 2200.0), ..BLOWN }],
    ),
    take(
        "Clarinet",
        0x4d7a55,
        6500.0,
        0.0,
        &[Group { wave: Wave::Pulse(0.5), body: CLARINET, direct: 0.8, cut: (900.0, 2200.0, 0.05), sway: (4.8, 3.0, 0.8), noise: (0.022, 2000.0), ..BLOWN }],
    ),
    take(
        "Oboe",
        0x6a944f,
        7500.0,
        0.0,
        &[Group { wave: Wave::Pulse(0.17), body: OBOE, direct: 0.25, cut: (2400.0, 4800.0, 0.04), sway: (5.4, 11.0, 0.35), noise: (0.018, 3000.0), ..BLOWN }],
    ),
    take(
        "Bassoon",
        0x4a5f2f,
        5000.0,
        0.0,
        &[Group { wave: Wave::Pulse(0.22), body: BASSOON, apart: -12.0, direct: 0.3, cut: (1200.0, 2600.0, 0.05), sway: (4.9, 8.0, 0.5), ..BLOWN }],
    ),
    take(
        "Church organ",
        0x3d5f9a,
        7500.0,
        0.0,
        &[Group { wave: PRINCIPAL, players: 2, detune: 3.0, sway: (0.0, 0.0, 0.0), starts: (0.045, 0.2), scoop: 6.0, wander: 0.05, noise: (0.012, 2500.0), ..G }],
    ),
    take(
        "Accordion",
        0xa33a3a,
        7000.0,
        0.0,
        &[Group { players: 3, wave: Wave::Pulse(0.26), body: SAX, direct: 0.7, cut: (3000.0, 3400.0, 0.1), detune: 15.0, sway: (0.0, 0.0, 0.0), starts: (0.035, 0.2), wander: 0.08, noise: (0.008, 2500.0), ..G }],
    ),
    take("Vibraphone", 0x7fa5b8, 7500.0, 0.0, &[Group { wave: VIBES, sway: (5.6, 0.0, 0.0), ..STRUCK }]),
    take(
        "Nylon guitar",
        0xc79a5b,
        6500.0,
        0.0,
        &[Group { body: WOODEN, direct: 0.6, cut: (3400.0, 420.0, 0.35), falls: 4.2, ..STRUCK }],
    ),
    take(
        "Harpsichord",
        0x8a6d3a,
        8500.0,
        0.0,
        &[Group { players: 2, body: BOX, direct: 0.5, cut: (9000.0, 2500.0, 0.9), falls: 4.5, detune: 2.5, ..STRUCK }],
    ),
    take(
        "Mandolins",
        0xd4a85c,
        8000.0,
        0.0,
        &[Group { players: 4, body: BOX, direct: 0.5, cut: (5200.0, 2600.0, 0.5), detune: 9.0, shake: 13.5, starts: (0.01, 1.0), ..STRUCK }],
    ),
    take(
        "Piano in the next room",
        0x4f4a45,
        3800.0,
        0.0,
        &[Group { players: 2, body: WOODEN, direct: 0.7, cut: (2600.0, 350.0, 0.6), falls: 7.0, detune: 2.0, ..STRUCK }],
    ),
    take("Music box", 0xe3b7a0, 9000.0, 0.0, &[Group { wave: MUSIC_BOX, apart: 12.0, ..STRUCK }]),
    take(
        "Singing saw",
        0x98a4a8,
        6000.0,
        0.0,
        &[Group { wave: SAW_BLADE, apart: 12.0, sway: (5.7, 42.0, 0.15), starts: (0.12, 0.0), scoop: 160.0, noise: (0.02, 2400.0), wander: 0.35, ..G }],
    ),
    take(
        "Glasses",
        0xb5d5d8,
        7000.0,
        0.0,
        &[Group { players: 3, wave: GLASS, apart: 0.0, sway: (3.1, 3.0, 0.0), starts: (0.22, 0.8), scoop: 0.0, detune: 4.0, noise: (0.012, 3600.0), wander: 0.6, ..G }],
    ),
    take(
        "Whispering",
        0x8b8b95,
        7500.0,
        0.0,
        &[Group { players: 1, wave: Wave::Air, body: WHISPER, direct: 0.0, cut: (6000.0, 6000.0, 1.0), noise: (1.0, 700.0), wander: 1.0, starts: (0.12, 0.0), shake: 4.3, ..G }],
    ),
    take(
        "Harp in the wind",
        0x9fbf8f,
        6500.0,
        0.0,
        &[Group { players: 3, wave: HARP_OF_WIND, sway: (0.6, 4.0, 0.0), starts: (0.55, 0.8), detune: 6.0, noise: (0.10, 800.0), wander: 1.0, ..G }],
    ),
    take(
        "Swarm of bees",
        0xc9a227,
        6000.0,
        0.0,
        &[Group { players: 6, body: SAX, direct: 0.5, cut: (2400.0, 2400.0, 1.0), detune: 38.0, sway: (3.7, 45.0, 0.0), starts: (0.25, 0.8), wander: 0.9, ..G }],
    ),
    take(
        "Voice of a wire",
        0x6fb0c9,
        5000.0,
        0.0,
        &[Group { wave: LOW_FLUTE, apart: 0.0, sway: (6.1, 38.0, 0.1), starts: (0.16, 0.0), scoop: 330.0, wander: 0.2, noise: (0.004, 2000.0), ..G }],
    ),
];

pub const NAMES: &[&str] = &{
    let mut out = [""; TAKES.len()];
    let mut k = 0;
    while k < out.len() {
        out[k] = TAKES[k].name;
        k += 1;
    }
    out
};
