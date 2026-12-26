//! The built-in sounds of Hazewright.

use super::P::{self, *};
use super::{HEIGHTS, ICE, heights};
use wright_core::Preset;

const FREE: f32 = 0.0;
const BAR: f32 = 3.0;
const HALF: f32 = 4.0;
const QUARTER: f32 = 5.0;
const TRIPLET: f32 = 6.0;
const EIGHTH: f32 = 7.0;
const DOTTED: f32 = 8.0;
const EIGHTH_T: f32 = 9.0;
const SIXTEENTH: f32 = 10.0;
/// Places in the list of what takes hold.
const EVERY_8: f32 = 1.0;
const EVERY_4: f32 = 2.0;
const EVERY_2: f32 = 3.0;
const EVERY_BAR: f32 = 4.0;
const TWO_BARS: f32 = 5.0;

/// Steps in which it freezes, written as `x` and `.`.
fn ice(text: &str) -> Vec<f32> {
    let all: Vec<f32> = text.chars().filter(|c| *c != ' ').map(|c| (c == 'x') as u8 as f32).collect();
    (0..super::COUNT_ICE).map(|k| all[k % all.len()]).collect()
}

/// What brings each sound to the loudness of the others, measured with music.
const TRIMS: &[(&str, f32)] = &[
    ("Whisper cloud", 9.0),
    ("Between the beats", 9.0),
    ("Answers in grains", 8.0),
    ("Breath behind the chords", 6.0),
    ("Half as fast", -1.5),
    ("Into the mist", 2.0),
    ("Halo", 8.5),
    ("Snow on the roof", 2.0),
    ("Whole sky", -3.0),
    ("Fifths above", -1.0),
    ("Cellar below", -2.5),
    ("Swarm", -2.5),
    ("Slow rain", -1.0),
    ("Leaves", 2.5),
    ("Room without walls", -3.0),
    ("Octaves above", -5.5),
    ("Stairs of light", -3.0),
    ("Organ in the clouds", -5.0),
    ("Nothing left but light", -4.5),
    ("Down the well", -2.5),
    ("Hold this moment", -3.5),
    ("Frozen on each bar", -1.0),
    ("One breath for ever", -12.0),
    ("Ice, cracking", 3.0),
    ("Skating", -1.5),
    ("Sixteenths, scattered", 1.0),
    ("Triplet dust", 4.0),
    ("Broken clock", -1.0),
    ("Three against four", 3.0),
    ("Echo that takes its time", 2.0),
    ("Glacier", -1.0),
    ("Slow and an octave down", -2.0),
    ("Backwards every half", -2.0),
    ("Tape that changes its mind", 5.0),
    ("Under the floor", -2.5),
    ("Slow lava", -7.5),
    ("Radio in the fog", 9.0),
    ("Iron clouds", -6.5),
    ("Words melt", 9.0),
    ("Shredder", -3.5),
    ("Sand storm", 3.0),
    ("Robot dissolves", -3.5),
    ("Tape on fire", -4.0),
    ("Reverse gravity", -1.5),
];

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| {
        let trim = TRIMS.iter().find(|t| t.0 == name).map_or(0.0, |t| t.1);
        Preset::new(bank, name).with(set).with(&[(LEVEL, trim)])
    };
    // The same with other heights.
    let h = |bank: &str, name: &str, high: &[(i32, f32)], set: &[(P, f32)]| s(bank, name, set).array(HEIGHTS, heights(high));
    let gentle = "Gentle";
    let clouds = "Clouds";
    let climb = "Climbing";
    let frozen = "Frozen";
    let time = "In time";
    let long = "Stretched";
    let behind = "Backwards";
    let dark = "Dark";
    let voices = "Voices";
    let wild = "Wild";
    vec![
        h(
            gentle,
            "Into the mist",
            &[(12, 1.0), (7, 0.25), (24, 0.12)],
            &[
                (SIZE, 0.4),
                (COUNT, 9.0),
                (STRAY, 0.45),
                (PLACE, 0.06),
                (OTHER, 0.35),
                (BLUR, 0.5),
                (TIME, 5.0),
                (GLASS, 0.45),
                (VALLEY, 0.4),
                (ECHO, 5.0),
                (FEED, 0.35),
                (LOW, 140.0),
                (DUCK, 0.35),
                (SPREAD, 0.9),
                (MIX, 0.45),
            ],
        ),
        s(gentle, "A little mist", &[(COUNT, 5.0), (STRAY, 0.08), (BLUR, 0.4), (TIME, 1.6), (VALLEY, 0.2), (LOW, 180.0), (MIX, 0.26)]),
        s(
            gentle,
            "Halo",
            &[(GRAINS, 0.0), (BLUR, 1.0), (TIME, 6.0), (GLASS, 0.75), (MELT, 0.3), (LOW, 320.0), (VALLEY, 0.25), (DUCK, 0.4), (MIX, 0.36)],
        ),
        s(
            gentle,
            "Slow shutter",
            &[(SIZE, 0.75), (COUNT, 2.0), (STRAY, 0.0), (UNEVEN, 0.0), (PLACE, 0.32), (DRIFT, 9.0), (SPREAD, 1.0), (VALLEY, 0.1), (MIX, 0.4)],
        ),
        h(
            gentle,
            "Snow on the roof",
            &[(12, 1.0), (24, 0.8), (19, 0.3)],
            &[
                (SIZE, 0.07),
                (COUNT, 1.6),
                (STRAY, 1.1),
                (UNEVEN, 1.0),
                (OTHER, 1.0),
                (SPREAD, 1.0),
                (VALLEY, 0.45),
                (ECHO, 3.0),
                (LIGHT, 0.8),
                (LOW, 500.0),
                (MIX, 0.42),
            ],
        ),
        s(gentle, "Softer edges", &[(GRAINS, 0.0), (BLUR, 1.0), (TIME, 0.45), (GLASS, 0.0), (MELT, 0.1), (VALLEY, 0.0), (LOW, 90.0), (MIX, 0.42)]),
        s(
            gentle,
            "Breath behind the chords",
            &[(SIZE, 0.9), (COUNT, 6.0), (STRAY, 0.6), (PLACE, 0.15), (DRIFT, 16.0), (HIGH, 3200.0), (LOW, 200.0), (DUCK, 0.35), (VALLEY, 0.3), (MIX, 0.5)],
        ),
        s(
            clouds,
            "Whole sky",
            &[
                (SIZE, 0.6),
                (COUNT, 16.0),
                (STRAY, 1.4),
                (SPREAD, 1.0),
                (DRIFT, 12.0),
                (BLUR, 0.3),
                (TIME, 6.0),
                (VALLEY, 0.55),
                (ECHO, 8.0),
                (FEED, 0.55),
                (LOW, 160.0),
                (MIX, 0.5),
            ],
        ),
        h(
            clouds,
            "Fifths above",
            &[(7, 1.0), (19, 0.5), (12, 0.5)],
            &[(SIZE, 0.5), (COUNT, 8.0), (STRAY, 0.5), (OTHER, 0.7), (VALLEY, 0.4), (BLUR, 0.35), (LOW, 260.0), (SPREAD, 0.9), (MIX, 0.42)],
        ),
        h(
            clouds,
            "Cellar below",
            &[(-12, 1.0), (-5, 0.3)],
            &[(SIZE, 0.8), (COUNT, 6.0), (STRAY, 0.5), (OTHER, 0.8), (HIGH, 2400.0), (LOW, 45.0), (VALLEY, 0.35), (LIGHT, 0.2), (MIX, 0.42)],
        ),
        s(
            clouds,
            "Swarm",
            &[(SIZE, 0.045), (COUNT, 5.0), (STRAY, 0.35), (DRIFT, 60.0), (SPREAD, 1.0), (UNEVEN, 1.0), (SOFT, 0.7), (VALLEY, 0.15), (MIX, 0.5)],
        ),
        h(
            clouds,
            "Slow rain",
            &[(12, 1.0), (0, 0.6), (16, 0.2)],
            &[
                (SIZE, 0.12),
                (COUNT, 0.9),
                (STRAY, 2.0),
                (UNEVEN, 1.0),
                (SOFT, 0.35),
                (OTHER, 0.6),
                (SPREAD, 1.0),
                (VALLEY, 0.5),
                (ECHO, 5.0),
                (FEED, 0.3),
                (MIX, 0.46),
            ],
        ),
        s(
            clouds,
            "Leaves",
            &[(SIZE, 0.16), (COUNT, 2.4), (STRAY, 0.9), (BACK, 0.5), (DRIFT, 25.0), (SPREAD, 1.0), (HIGH, 7000.0), (LOW, 240.0), (VALLEY, 0.25), (MIX, 0.42)],
        ),
        s(
            clouds,
            "Room without walls",
            &[(SIZE, 0.28), (COUNT, 12.0), (STRAY, 0.5), (FEED, 0.75), (HIGH, 6000.0), (LOW, 150.0), (VALLEY, 0.6), (ROOM, 1.0), (ECHO, 12.0), (MIX, 0.4)],
        ),
        h(
            climb,
            "Octaves above",
            &[(12, 1.0)],
            &[
                (SIZE, 0.45),
                (COUNT, 8.0),
                (STRAY, 0.25),
                (PITCH, 12.0),
                (FEED, 0.62),
                (LOW, 240.0),
                (HIGH, 9000.0),
                (BLUR, 0.5),
                (TIME, 4.0),
                (GLASS, 0.6),
                (VALLEY, 0.5),
                (ECHO, 6.0),
                (MIX, 0.4),
            ],
        ),
        h(
            climb,
            "Stairs of light",
            &[(12, 1.0), (7, 0.7), (19, 0.4)],
            &[
                (SIZE, 0.3),
                (COUNT, 6.0),
                (STRAY, 0.05),
                (PLACE, 0.4),
                (PLACE_BEAT, DOTTED),
                (OTHER, 0.85),
                (FEED, 0.72),
                (LOW, 300.0),
                (HIGH, 10_000.0),
                (VALLEY, 0.4),
                (MIX, 0.4),
            ],
        ),
        h(
            climb,
            "Organ in the clouds",
            &[(12, 1.0), (0, 0.6), (-12, 0.4), (19, 0.4), (24, 0.3)],
            &[(SIZE, 0.8), (COUNT, 16.0), (STRAY, 0.7), (OTHER, 0.9), (DRIFT, 3.0), (BLUR, 0.7), (TIME, 8.0), (GLASS, 0.8), (VALLEY, 0.35), (LOW, 90.0), (MIX, 0.45)],
        ),
        h(
            climb,
            "Nothing left but light",
            &[(12, 1.0), (24, 1.0)],
            &[
                (SIZE, 0.6),
                (COUNT, 10.0),
                (STRAY, 0.9),
                (OTHER, 1.0),
                (FEED, 0.55),
                (LOW, 700.0),
                (BLUR, 0.8),
                (TIME, 14.0),
                (GLASS, 0.7),
                (VALLEY, 0.6),
                (ECHO, 10.0),
                (LIGHT, 0.9),
                (MIX, 0.42),
            ],
        ),
        h(
            climb,
            "Down the well",
            &[(-12, 1.0)],
            &[(SIZE, 0.5), (COUNT, 7.0), (STRAY, 0.2), (PITCH, -12.0), (FEED, 0.6), (LOW, 35.0), (HIGH, 3000.0), (VALLEY, 0.45), (LIGHT, 0.15), (PLACE, 0.2), (MIX, 0.38)],
        ),
        s(
            frozen,
            "Hold this moment",
            &[(FREEZE, 0.0), (PIECE, 0.4), (STRAY, 0.18), (SIZE, 0.35), (COUNT, 10.0), (DRIFT, 4.0), (BLUR, 0.45), (GLASS, 0.6), (TIME, 2.0), (VALLEY, 0.3), (KEYS, 2.0), (MIX, 0.5)],
        ),
        s(
            frozen,
            "Frozen on each bar",
            &[(RHYTHM, 1.0), (STEP, 1.0), (SIZE, 0.3), (COUNT, 9.0), (STRAY, 0.12), (BLUR, 0.4), (TIME, 1.2), (VALLEY, 0.25), (DUCK, 0.0), (MIX, 0.5)],
        )
        .array(ICE, ice("......xx......xx")),
        s(
            frozen,
            "One breath for ever",
            &[(GRAINS, 0.0), (BLUR, 1.0), (TIME, 60.0), (MELT, 0.15), (GLASS, 0.5), (VALLEY, 0.3), (ECHO, 8.0), (LOW, 120.0), (WHEN, 3.0), (KEYS, 2.0), (MIX, 0.4)],
        ),
        s(
            frozen,
            "Ice, cracking",
            &[(RHYTHM, 1.0), (STEP, 3.0), (SIZE, 0.03), (COUNT, 2.0), (STRAY, 0.09), (SOFT, 0.15), (UNEVEN, 0.9), (DRIFT, 40.0), (SPREAD, 1.0), (LOW, 400.0), (VALLEY, 0.3), (LIGHT, 0.9), (MIX, 0.5)],
        )
        .array(ICE, ice("..xx...x.xx....x")),
        s(
            frozen,
            "Last chord",
            &[(WHEN, 4.0), (SIZE, 0.9), (COUNT, 12.0), (STRAY, 0.4), (PIECE, 0.8), (BLUR, 0.6), (GLASS, 0.85), (TIME, 12.0), (MELT, 0.5), (VALLEY, 0.4), (DUCK, 0.25), (MIX, 0.4)],
        ),
        s(
            frozen,
            "Skating",
            &[(RHYTHM, 1.0), (STEP, 0.0), (WALK, 0.5), (PIECE, 0.5), (SIZE, 0.12), (COUNT, 4.0), (STRAY, 0.0), (UNEVEN, 0.0), (DRIFT, 0.0), (SPREAD, 0.5), (VALLEY, 0.15), (MIX, 0.6)],
        )
        .array(ICE, ice(".x.x.xx..x.x.xxx")),
        s(
            time,
            "Sixteenths, scattered",
            &[(BEAT, SIXTEENTH), (SIZE, 0.1), (COUNT, 4.0), (STRAY, 0.6), (UNEVEN, 0.0), (SOFT, 0.3), (SPREAD, 1.0), (DRIFT, 0.0), (VALLEY, 0.15), (LOW, 200.0), (MIX, 0.45)],
        ),
        h(
            time,
            "Triplet dust",
            &[(12, 1.0), (19, 0.5), (24, 0.5)],
            &[
                (BEAT, EIGHTH_T),
                (SIZE, 0.09),
                (COUNT, 4.0),
                (STRAY, 0.35),
                (UNEVEN, 0.05),
                (SOFT, 0.4),
                (OTHER, 0.6),
                (SPREAD, 1.0),
                (FEED, 0.45),
                (PLACE_BEAT, TRIPLET),
                (LOW, 350.0),
                (VALLEY, 0.25),
                (MIX, 0.42),
            ],
        ),
        s(
            time,
            "Broken clock",
            &[(BEAT, SIXTEENTH), (SIZE, 0.13), (COUNT, 2.4), (STRAY, 0.0), (PLACE_BEAT, DOTTED), (BACK, 0.35), (UNEVEN, 0.0), (SOFT, 0.1), (DRIFT, 0.0), (SPREAD, 0.9), (VALLEY, 0.08), (MIX, 0.5)],
        ),
        h(
            time,
            "Three against four",
            &[(12, 1.0), (7, 0.5)],
            &[
                (BEAT, TRIPLET),
                (SIZE, 0.28),
                (COUNT, 4.0),
                (STRAY, 0.0),
                (UNEVEN, 0.0),
                (PLACE_BEAT, QUARTER),
                (OTHER, 0.4),
                (FEED, 0.5),
                (DRIFT, 0.0),
                (LOW, 220.0),
                (HIGH, 8000.0),
                (VALLEY, 0.2),
                (MIX, 0.4),
            ],
        ),
        s(
            time,
            "Answers in grains",
            &[(BEAT, EIGHTH), (SIZE, 0.24), (COUNT, 6.0), (STRAY, 0.02), (PLACE_BEAT, HALF), (FEED, 0.42), (SPREAD, 0.9), (DUCK, 0.4), (LOW, 180.0), (VALLEY, 0.2), (MIX, 0.45)],
        ),
        s(
            time,
            "Between the beats",
            &[(BEAT, EIGHTH), (UNEVEN, 0.0), (SIZE, 0.16), (COUNT, 4.0), (STRAY, 0.25), (DUCK, 0.5), (SPREAD, 0.8), (HIGH, 9000.0), (LOW, 250.0), (VALLEY, 0.35), (ECHO, 1.5), (MIX, 0.5)],
        ),
        s(
            long,
            "Half as fast",
            &[(PACE, 0.5), (GRAB, EVERY_BAR), (SIZE, 0.16), (COUNT, 4.0), (STRAY, 0.012), (UNEVEN, 0.2), (DRIFT, 0.0), (SPREAD, 0.4), (VALLEY, 0.15), (LOW, 120.0), (MIX, 0.45)],
        ),
        s(
            long,
            "Echo that takes its time",
            &[
                (PACE, 0.25),
                (GRAB, EVERY_2),
                (PLACE_BEAT, QUARTER),
                (SIZE, 0.22),
                (COUNT, 6.0),
                (STRAY, 0.03),
                (UNEVEN, 0.3),
                (FEED, 0.35),
                (SPREAD, 0.7),
                (BLUR, 0.3),
                (TIME, 2.0),
                (LOW, 200.0),
                (HIGH, 7000.0),
                (VALLEY, 0.3),
                (MIX, 0.42),
            ],
        ),
        s(
            long,
            "Glacier",
            &[(PACE, 0.08), (GRAB, TWO_BARS), (SIZE, 0.6), (COUNT, 12.0), (STRAY, 0.06), (DRIFT, 8.0), (SPREAD, 1.0), (BLUR, 0.6), (TIME, 9.0), (GLASS, 0.7), (VALLEY, 0.5), (ECHO, 9.0), (LOW, 90.0), (MIX, 0.42)],
        ),
        h(
            long,
            "Slow and an octave down",
            &[(-12, 1.0)],
            &[(PACE, 0.5), (GRAB, EVERY_BAR), (PITCH, -12.0), (SIZE, 0.24), (COUNT, 5.0), (STRAY, 0.02), (DRIFT, 5.0), (HIGH, 4000.0), (LOW, 40.0), (VALLEY, 0.25), (MIX, 0.42)],
        ),
        s(
            behind,
            "Backwards every half",
            &[(PACE, -1.0), (GRAB, EVERY_2), (SIZE, 0.2), (COUNT, 4.0), (STRAY, 0.0), (UNEVEN, 0.0), (DRIFT, 0.0), (SPREAD, 0.3), (VALLEY, 0.25), (MIX, 0.48)],
        ),
        s(
            behind,
            "Pulled into the bar",
            &[(PACE, -1.0), (GRAB, EVERY_BAR), (SIZE, 0.3), (COUNT, 5.0), (STRAY, 0.02), (UNEVEN, 0.2), (BLUR, 0.4), (TIME, 1.5), (LOW, 180.0), (VALLEY, 0.45), (ECHO, 3.0), (SPREAD, 0.8), (MIX, 0.4)],
        ),
        h(
            behind,
            "Reverse cloud, rising",
            &[(12, 1.0), (7, 0.4)],
            &[(BACK, 1.0), (SIZE, 0.9), (COUNT, 7.0), (STRAY, 0.8), (OTHER, 0.45), (FEED, 0.4), (LOW, 220.0), (SPREAD, 1.0), (VALLEY, 0.4), (SOFT, 1.0), (MIX, 0.44)],
        ),
        s(
            behind,
            "Tape that changes its mind",
            &[(PACE, -0.5), (GRAB, EVERY_4), (SIZE, 0.11), (COUNT, 3.0), (STRAY, 0.0), (UNEVEN, 0.1), (BACK, 0.25), (DRIFT, 18.0), (HIGH, 6500.0), (VALLEY, 0.1), (MIX, 0.55)],
        ),
        s(
            dark,
            "Under the floor",
            &[(PITCH, -12.0), (SIZE, 0.9), (COUNT, 8.0), (STRAY, 0.6), (HIGH, 900.0), (LOW, 30.0), (BLUR, 0.4), (TIME, 5.0), (VALLEY, 0.45), (LIGHT, 0.05), (MIX, 0.42)],
        ),
        h(
            dark,
            "Slow lava",
            &[(-12, 1.0), (-7, 0.5), (-1, 0.15)],
            &[(SIZE, 1.4), (COUNT, 9.0), (STRAY, 1.0), (OTHER, 0.8), (DRIFT, 35.0), (FEED, 0.7), (HIGH, 1800.0), (LOW, 40.0), (BLUR, 0.6), (TIME, 10.0), (GLASS, 0.1), (VALLEY, 0.4), (LIGHT, 0.1), (MIX, 0.4)],
        ),
        s(
            dark,
            "Radio in the fog",
            &[(SIZE, 0.05), (COUNT, 1.8), (STRAY, 0.12), (SOFT, 0.15), (UNEVEN, 0.8), (LOW, 700.0), (HIGH, 2600.0), (SPREAD, 0.2), (DRIFT, 20.0), (FEED, 0.5), (PLACE, 0.09), (VALLEY, 0.3), (MIX, 0.55)],
        ),
        h(
            dark,
            "Iron clouds",
            &[(1, 0.5), (6, 1.0), (13, 0.5), (-11, 0.7)],
            &[(SIZE, 0.5), (COUNT, 10.0), (STRAY, 0.4), (OTHER, 0.75), (FEED, 0.6), (LOW, 70.0), (HIGH, 5000.0), (BLUR, 0.5), (TIME, 6.0), (GLASS, 0.9), (VALLEY, 0.5), (MIX, 0.4)],
        ),
        h(
            voices,
            "Choir out of one",
            &[(0, 1.0), (12, 0.5), (-12, 0.35), (7, 0.25)],
            &[(SIZE, 0.35), (COUNT, 14.0), (STRAY, 0.09), (PLACE, 0.03), (OTHER, 0.6), (DRIFT, 22.0), (SPREAD, 1.0), (LOW, 130.0), (VALLEY, 0.3), (MIX, 0.42)],
        ),
        s(
            voices,
            "Whisper cloud",
            &[(SIZE, 0.05), (COUNT, 7.0), (STRAY, 0.5), (LOW, 1600.0), (SPREAD, 1.0), (UNEVEN, 1.0), (VALLEY, 0.35), (LIGHT, 1.0), (DUCK, 0.0), (MIX, 0.45)],
        ),
        s(
            voices,
            "Words melt",
            &[(GRAINS, 0.0), (BLUR, 1.0), (TIME, 3.5), (MELT, 1.0), (GLASS, 0.15), (LOW, 160.0), (VALLEY, 0.2), (DUCK, 0.5), (MIX, 0.42)],
        ),
        s(
            voices,
            "Cut and smeared",
            &[(BEAT, EIGHTH), (SIZE, 0.2), (COUNT, 4.0), (STRAY, 0.5), (UNEVEN, 0.0), (SOFT, 0.05), (BLUR, 0.45), (TIME, 1.2), (GLASS, 0.5), (DRIFT, 0.0), (LOW, 150.0), (VALLEY, 0.15), (MIX, 0.5)],
        ),
        h(
            wild,
            "Shredder",
            &[(12, 0.6), (-12, 1.0), (24, 0.3), (5, 0.3)],
            &[(SIZE, 0.022), (COUNT, 3.0), (STRAY, 0.25), (SOFT, 0.0), (OTHER, 0.7), (BACK, 0.5), (UNEVEN, 0.3), (SPREAD, 1.0), (FEED, 0.6), (VALLEY, 0.05), (MIX, 0.6)],
        ),
        s(
            wild,
            "Sand storm",
            &[(SIZE, 0.014), (COUNT, 9.0), (STRAY, 1.6), (SOFT, 0.4), (DRIFT, 100.0), (UNEVEN, 1.0), (SPREAD, 1.0), (LOW, 300.0), (VALLEY, 0.25), (MIX, 0.55)],
        ),
        h(
            wild,
            "Metal rain",
            &[(6, 1.0), (13, 1.0), (22, 0.8), (17, 0.5)],
            &[(SIZE, 0.09), (COUNT, 2.0), (STRAY, 0.7), (SOFT, 0.05), (OTHER, 1.0), (FEED, 0.65), (LOW, 600.0), (PLACE, 0.11), (SPREAD, 1.0), (VALLEY, 0.4), (LIGHT, 0.9), (MIX, 0.45)],
        ),
        s(
            wild,
            "Robot dissolves",
            &[(SIZE, 0.02), (COUNT, 1.0), (UNEVEN, 0.0), (STRAY, 0.0), (SOFT, 0.3), (DRIFT, 0.0), (PACE, 0.35), (GRAB, EVERY_8), (SPREAD, 0.0), (VALLEY, 0.1), (MIX, 0.65)],
        ),
        s(
            wild,
            "Tape on fire",
            &[(PACE, 1.6), (GRAB, EVERY_BAR), (PLACE_BEAT, BAR), (SIZE, 0.08), (COUNT, 3.0), (STRAY, 0.02), (DRIFT, 45.0), (FEED, 0.82), (LOW, 200.0), (HIGH, 5000.0), (VALLEY, 0.15), (MIX, 0.5)],
        ),
        h(
            wild,
            "Reverse gravity",
            &[(12, 1.0), (24, 0.6)],
            &[(PACE, -0.7), (GRAB, EVERY_BAR), (OTHER, 0.6), (SIZE, 0.35), (COUNT, 7.0), (STRAY, 0.15), (FEED, 0.65), (LOW, 260.0), (BEAT, FREE), (SPREAD, 1.0), (VALLEY, 0.45), (MIX, 0.45)],
        ),
    ]
}
