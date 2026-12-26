//! The built-in sounds of Glitchwright. Rows are written as they look on the screen: dots are
//! empty, a digit starts a block and tells its value, dashes make it longer.

use super::P::{self, *};
use super::chain::{CHAIN, Chain, led_by};
use super::grid::*;
use super::{COUNTS, CURVES};
use crate::curve;
use crate::filter::cell;
use crate::phase::machine;
use crate::time::length;
use wright_core::Preset;

type Scene<'a> = &'a [(usize, &'a str)];

const fn l(name: &str) -> f32 {
    length(name) as f32
}

fn circuit(name: &str) -> f32 {
    cell::KINDS.iter().position(|k| *k == name).unwrap_or(0) as f32
}

fn swirl(name: &str) -> f32 {
    machine::KINDS.iter().position(|k| *k == name).unwrap_or(0) as f32
}

fn steps(n: &str) -> f32 {
    COUNTS.iter().position(|k| *k == n).unwrap_or(2) as f32
}

fn p(bank: &str, name: &str, scenes: &[Scene], set: &[(P, f32)]) -> Preset {
    let mut p = Preset::new(bank, name).with(set);
    for (k, rows) in scenes.iter().enumerate() {
        p = p.array(NAMES[k], scene(rows));
    }
    p
}

fn drawn(p: Preset, slot: usize, name: &str) -> Preset {
    p.array(CURVES[slot], curve::table(name))
}

/// In another order: these first, then the others as usual.
fn led(p: Preset, first: &[&str]) -> Preset {
    p.array(CHAIN, led_by(first).write())
}

/// The same, and the room also hears the echo.
fn led_through(p: Preset, first: &[&str]) -> Preset {
    p.array(CHAIN, Chain { through: true, ..led_by(first) }.write())
}

pub fn all() -> Vec<Preset> {
    let chop = "Chops";
    let fill = "Fills";
    let slow = "Half time";
    let deck = "Turntable";
    let bot = "Machines";
    let air = "Clouds";
    let key = "Played by keys";
    vec![
        p(
            chop,
            "First cut",
            &[
                &[(STUTTER, "......3-....5-3-"), (SLICE, "...3......5....."), (GATE, "....6-..6-......"), (ECHO, "..............7-")],
                &[(STUTTER, "..5-....3---7-9-"), (REVERSE, "....0---........"), (FILTER, "........4-------")],
                &[(SLICE, "..1..3..1..5..7."), (GATE, "5---------------"), (ROOM, "........6-......")],
                &[(STUTTER, "3---5---7---9---"), (PITCH, "............8---")],
            ],
            &[(ORDER, 0.0), (EC_FEED, 0.4)],
        ),
        p(
            chop,
            "Loop, dealt again",
            &[&[(SLICE, "..1.3..5.1..7.3.")], &[(SLICE, ".4.4..2.6.6...8-")], &[(SLICE, "7...3...1.1.5.5.")]],
            &[(CH1, 0.75), (ORDER, 3.0), (LAST, 3.0)],
        ),
        p(
            chop,
            "Sixteenths, half open",
            &[&[(GATE, "4---------------"), (STUTTER, "..............5-")], &[(GATE, "2-------6-------"), (FILTER, "7-------3-------")]],
            &[(GA_SOFT, 0.003)],
        ),
        p(
            chop,
            "Trip over the bar line",
            &[
                &[(STUTTER, "............2---"), (SLICE, "..4..4..4......."), (REVERSE, "..........0-....")],
                &[(STUTTER, "......4-......4-"), (GATE, "5-----..5-----..")],
            ],
            &[(ORDER, 1.0), (LAST, 2.0), (SWING, 0.3)],
        ),
        p(
            chop,
            "Garage hands",
            &[
                &[(SLICE, "...2..1...4..1.."), (PITCH, "......8-......7."), (GATE, "..6...6...6...6."), (ROOM, "..........5-....")],
                &[(STUTTER, "...5...5..3-...7"), (PITCH, "..........1-....")],
            ],
            &[(SWING, 0.55), (RO_TIME, 1.1), (ORDER, 1.0), (LAST, 2.0)],
        ),
        p(
            chop,
            "Vocal in slices",
            &[
                &[(STUTTER, "0---..3-....3-5-"), (PITCH, "....8-..7-......"), (GATE, "........6-------")],
                &[(SLICE, "2-..2-..5-..5-.."), (PITCH, "..5-..7-..8-..9-")],
            ],
            &[(ST_LESS, 0.2), (PI_MIX, 0.8)],
        ),
        p(
            chop,
            "Only sometimes",
            &[&[(STUTTER, "3.3.3.3.3.3.3.3."), (REVERSE, ".0...0...0...0.."), (CRUSH, "6-6-6-6-6-6-6-6-"), (ECHO, "8.8.8.8.8.8.8.8.")]],
            &[(CH0, 0.22), (CH2, 0.3), (CH8, 0.2), (CH11, 0.15)],
        ),
        p(
            chop,
            "Three against four",
            &[&[(GATE, "6--6--6--6--6--6--6--6--"), (STUTTER, "..................3--5--")]],
            &[(STEPS_, steps("24")), (GA_CHOPS, 1.0)],
        ),
        led(
            p(
                chop,
                "A room in pieces",
                &[
                    &[(ROOM, "7---------------"), (GATE, "5---------------"), (STUTTER, "............3---")],
                    &[(ROOM, "7---------------"), (GATE, "3-6-3-6-3-6-8---"), (SLICE, "......3.....5...")],
                ],
                &[(RO_TIME, 3.5), (RO_SIZE, 0.7), (RO_MIX, 0.6), (GA_SOFT, 0.004), (ORDER, 1.0), (LAST, 2.0), (LEVEL, 1.0)],
            ),
            &["Room"],
        ),
        p(
            fill,
            "Snare roll at the end",
            &[
                &[(STUTTER, "............3-5-")],
                &[(STUTTER, "............5-7-"), (PITCH, "............7-8-")],
                &[(STUTTER, "........1---3-5-")],
            ],
            &[(ORDER, 1.0), (LAST, 3.0), (ST_LESS, 0.1)],
        ),
        p(
            fill,
            "Fourth bar, everything",
            &[&[
                (STUTTER, "................................................1---3---5---7-9-"),
                (FILTER, "................................................2---------------"),
                (ECHO, "............................................................6---"),
            ]],
            &[(STEPS_, steps("64")), (FI_KIND, circuit("Clean high 12")), (FI_SWEEP, 0.6)],
        ),
        p(
            fill,
            "Rising repeats",
            &[&[(STUTTER, "........3-------")], &[(STUTTER, "........5-------")]],
            &[(ST_PITCH, 1.0), (ORDER, 1.0), (LAST, 2.0)],
        ),
        p(
            fill,
            "Falling repeats",
            &[&[(STUTTER, "............5---"), (ROOM, "............7---")]],
            &[(ST_PITCH, -2.0), (ST_LESS, 0.12), (RO_TIME, 1.6)],
        ),
        p(
            fill,
            "Backwards into the one",
            &[&[(REVERSE, "............0---"), (ROOM, "............6---")], &[(REVERSE, "............1---"), (FILTER, "............5---")]],
            &[(ORDER, 1.0), (LAST, 2.0)],
        ),
        led(
            p(
                fill,
                "The echo gets stuck",
                &[
                    &[(ECHO, "....8.......8..."), (STUTTER, "..............5-")],
                    &[(ECHO, "....8......8...."), (STUTTER, "............1-3-")],
                ],
                &[(EC_TIME, l("1/8 dot")), (EC_FEED, 0.55), (EC_MIX, 0.7), (ORDER, 1.0), (LAST, 2.0)],
            ),
            &["Echo"],
        ),
        led(
            p(
                fill,
                "Room before its word",
                &[
                    &[(ROOM, "........9---...."), (REVERSE, "............0---")],
                    &[(ROOM, "....9---9---...."), (REVERSE, "........0-..0---")],
                ],
                &[(RO_TIME, 4.0), (RO_SIZE, 0.8), (RO_MIX, 0.8), (ORDER, 1.0), (LAST, 2.0)],
            ),
            &["Room"],
        ),
        p(fill, "Brake before the drop", &[&[(TAPE, "........................9-------")]], &[(STEPS_, steps("32"))]),
        p(
            fill,
            "Last beat in the bathroom",
            &[&[(ROOM, "............9---"), (GATE, "..............3-")]],
            &[(RO_TIME, 3.4), (RO_SIZE, 0.8), (RO_MIX, 0.8)],
        ),
        p(slow, "Half the speed", &[&[(SPEED, "2---------------")]], &[(UNIT, l("1/8"))]),
        p(slow, "Half, pitch kept", &[&[(SPEED, "2-------2-------"), (PITCH, "8---------------")]], &[(UNIT, l("1/8"))]),
        p(
            slow,
            "Half, only the second bar",
            &[&[(SPEED, "................2---------------"), (FILTER, "................6---------------")]],
            &[(STEPS_, steps("32")), (FI_KIND, circuit("Ladder 24")), (FI_PEAK, 0.15)],
        ),
        p(
            slow,
            "A quarter of the speed",
            &[&[(SPEED, "0---------------"), (ROOM, "5---------------")]],
            &[(UNIT, l("1/8")), (RO_TIME, 4.0), (LEVEL, -3.0)],
        ),
        p(slow, "Slower in triplets", &[&[(SPEED, "3---4---3---1---")]], &[]),
        p(slow, "Fast forward, then slow", &[&[(SPEED, "7---2-------6---")]], &[]),
        p(
            slow,
            "Syrup",
            &[&[(SPEED, "4-----------2---"), (SWIRL, "5---------------"), (GATE, "............6---")]],
            &[(SW_KIND, swirl("Vibrato")), (SW_HZ, 0.6), (SW_MIX, 1.0), (SW_DEPTH, 0.5)],
        ),
        p(deck, "Baby steps", &[&[(SCRATCH, "....0---....0---")], &[(SCRATCH, "..0-..0-....1---")]], &[(SC_REACH, l("1/4"))]),
        p(
            deck,
            "Transformer",
            &[&[(SCRATCH, "....1-------1---"), (GATE, "....5-------5---")]],
            &[(GA_CHOPS, 2.0), (SC_REACH, l("1/2")), (LEVEL, -2.0)],
        ),
        drawn(
            drawn(
                p(
                    deck,
                    "Drawn by hand",
                    &[&[(SCRATCH, "0---1---2---3---")], &[(SCRATCH, "....3---..0---..")]],
                    &[(SC_REACH, l("1/4 dot"))],
                ),
                0,
                "Triangle",
            ),
            1,
            "Fall",
        ),
        led(
            p(
                deck,
                "The hall on the plate",
                &[&[(ROOM, "8---------------"), (SCRATCH, "....0---....1---")], &[(ROOM, "8---------------"), (TAPE, "............9---")]],
                &[(SC_REACH, l("1/2")), (RO_TIME, 2.6), (RO_MIX, 0.55), (ORDER, 1.0), (LAST, 2.0)],
            ),
            &["Room"],
        ),
        p(deck, "Power off", &[&[(TAPE, "........9-------")], &[(TAPE, "....7---....9---")]], &[]),
        p(deck, "Power on", &[&[(TAPE, "4---....4---....")]], &[(TA_KIND, 1.0)]),
        p(deck, "Spin it back", &[&[(TAPE, "............8---"), (ECHO, "............6---")]], &[(TA_KIND, 2.0), (EC_FEED, 0.35)]),
        p(deck, "Record stairs", &[&[(SCRATCH, "2-------2-------")]], &[(SC_REACH, l("1/2")), (LEVEL, -3.0)]),
        p(
            bot,
            "Bits and ends",
            &[&[(CRUSH, "..5-....8---..6-"), (STUTTER, "........5-..7-..")], &[(CRUSH, "9---4---9---4---")]],
            &[(ORDER, 1.0), (LAST, 2.0)],
        ),
        p(
            bot,
            "Telephone queue",
            &[&[(FILTER, "5---------------"), (CRUSH, "3-------....5---"), (STUTTER, "......3-......5-")]],
            &[(FI_KIND, circuit("Narrow band")), (FI_PEAK, 0.1), (CR_BITS, 7.0), (CR_RATE, 9.0), (CR_PUSH, 0.9), (LEVEL, 9.5)],
        ),
        p(bot, "Notes from repeats", &[&[(STUTTER, "9-..8-..9-..7-.."), (PITCH, "..8-..6-..7-..5-")]], &[(GA_SOFT, 0.002), (LEVEL, -3.0)]),
        p(
            bot,
            "Robot learns to speak",
            &[&[(FILTER, "1-3-6-2-8-4-0-5-"), (GATE, "7---------------"), (CRUSH, "......5-......5-")]],
            &[(FI_KIND, circuit("Vowels")), (FI_PEAK, 0.7), (LEVEL, 7.5)],
        ),
        p(
            bot,
            "Ladder with sixteen rungs",
            &[&[(FILTER, "2536172849305162")]],
            &[(FI_KIND, circuit("Ladder 24")), (FI_PEAK, 0.72), (FI_SWEEP, -0.3)],
        ),
        p(
            bot,
            "Wires crossed",
            &[&[(STUTTER, "7.5...9.7...5.9."), (CRUSH, "..7...4...9...6."), (PITCH, "...0...9...1...8"), (SWIRL, "6-------3-------")]],
            &[(CH0, 0.7), (CH8, 0.7), (CH7, 0.7), (STRAY, 0.25), (SW_KIND, swirl("Clean flanger")), (SW_FEED, 0.8)],
        ),
        led(
            p(
                bot,
                "Dirt that sinks",
                &[&[(CRUSH, "6-----..8---...."), (PITCH, "....1-..1-0-..1-"), (STUTTER, "......5-......7-")]],
                &[(CR_BITS, 5.0), (CR_RATE, 10.0), (CR_PUSH, 0.4)],
            ),
            &["Crush", "Cuts"],
        ),
        led(
            p(
                bot,
                "Filter into broken bits",
                &[&[(FILTER, "2---6---4---8---"), (CRUSH, "7---------------"), (GATE, "......5-......5-")]],
                &[(FI_KIND, circuit("Ladder 24")), (FI_PEAK, 0.6), (FI_SWEEP, 0.4), (CR_BITS, 5.0), (CR_RATE, 7.0), (LEVEL, 3.0)],
            ),
            &["Cuts", "Gate", "Pitch", "Filter"],
        ),
        p(bot, "Octave ladder", &[&[(PITCH, "1-..8-..1-..9-..")]], &[(PI_MIX, 0.7)]),
        p(air, "Every fourth word", &[&[(ECHO, "......7-......9-")]], &[(EC_FEED, 0.62), (EC_TIME, l("1/8 dot"))]),
        p(
            air,
            "Dub engineer",
            &[
                &[(ECHO, "....8.......9..."), (ROOM, "........7-......"), (GATE, "............5---")],
                &[(ECHO, "..........9-...."), (FILTER, "........3-------")],
            ],
            &[(EC_FEED, 0.72), (EC_TIME, l("1/4 dot")), (EC_TONE, 0.25), (ORDER, 1.0), (LAST, 2.0)],
        ),
        p(air, "Rooms open and close", &[&[(ROOM, "..8-....8-....8-"), (REVERSE, "......0-......0-")]], &[(RO_TIME, 3.0), (RO_SIZE, 0.7)]),
        p(
            air,
            "Swirl on two and four",
            &[&[(SWIRL, "....6---....3---")]],
            &[(SW_KIND, swirl("Tape flanger")), (SW_HZ, 0.5), (SW_DEPTH, 0.9)],
        ),
        led_through(
            p(
                air,
                "Mist through a fence",
                &[&[(ECHO, "9---9---9---9---"), (ROOM, "8---------------"), (GATE, "3-3-3-3-3-3-5---")]],
                &[(EC_FEED, 0.6), (EC_TIME, l("1/8 dot")), (RO_TIME, 6.0), (RO_SIZE, 0.9), (RO_MIX, 0.5), (GA_SOFT, 0.008)],
            ),
            &["Echo", "Room"],
        ),
        led(
            p(
                air,
                "The tail turns",
                &[&[(ROOM, "....8-......8-.."), (SWIRL, "5---------------")]],
                &[(SW_KIND, swirl("Endless phaser")), (SW_HZ, 0.35), (SW_FEED, 0.7), (RO_TIME, 5.0), (RO_SIZE, 0.75), (RO_MIX, 0.8)],
            ),
            &["Cuts", "Gate", "Pitch", "Crush", "Filter", "Room"],
        ),
        p(
            air,
            "Octave clouds",
            &[&[(PITCH, "8---------------"), (ROOM, "7---------------"), (ECHO, "....6-......6-..")]],
            &[(PI_MIX, 0.35), (RO_TIME, 5.0), (RO_TONE, 0.7), (EC_TIME, l("1/4"))],
        ),
        p(
            air,
            "Tide",
            &[&[(FILTER, "3---------------"), (REVERSE, "........0-------"), (ROOM, "........8-------")]],
            &[(FI_SWEEP, 0.8), (FI_KIND, circuit("Clean low 24")), (UNIT, l("1/8"))],
        ),
        p(
            key,
            "Twelve gestures",
            &[
                &[(STUTTER, "3---------------")],
                &[(STUTTER, "5---------------")],
                &[(STUTTER, "7---------------")],
                &[(STUTTER, "1---3---5---7---")],
                &[(REVERSE, "0---0---0---0---")],
                &[(TAPE, "9-------........")],
                &[(SPEED, "2---------------")],
                &[(SCRATCH, "0---1---0---1---")],
                &[(GATE, "4---------------")],
                &[(FILTER, "9---------------")],
                &[(CRUSH, "8---------------")],
                &[(ROOM, "9---------------"), (ECHO, "9---------------")],
            ],
            &[(NOTE, 3.0), (FI_SWEEP, -0.9), (STARTS, 1.0)],
        ),
        p(
            key,
            "Twelve stutters",
            &[
                &[(STUTTER, "0---------------")],
                &[(STUTTER, "1---------------")],
                &[(STUTTER, "2---------------")],
                &[(STUTTER, "3---------------")],
                &[(STUTTER, "4---------------")],
                &[(STUTTER, "5---------------")],
                &[(STUTTER, "6---------------")],
                &[(STUTTER, "7---------------")],
                &[(STUTTER, "8---------------")],
                &[(STUTTER, "9---------------")],
                &[(STUTTER, "3-3-5-5-7-7-9-9-")],
                &[(STUTTER, "9-7-5-3-1-------")],
            ],
            &[(NOTE, 2.0), (STARTS, 0.0)],
        ),
        p(
            key,
            "Left hand conducts",
            &[
                &[(GATE, "6---------------")],
                &[(SLICE, "..1.3..5.1..7.3.")],
                &[(GATE, "3---------------"), (FILTER, "4-------7-------")],
                &[(STUTTER, "..5-..5-..5-5-7-")],
                &[(SPEED, "2-------2-------")],
                &[(SCRATCH, "....0---....1---")],
                &[(CRUSH, "6---------------")],
                &[(SWIRL, "5---------------")],
                &[(ECHO, "8---............")],
                &[(ROOM, "8---............")],
                &[(PITCH, "1---------------")],
                &[(PITCH, "8---------------")],
            ],
            &[(NOTE, 1.0), (STARTS, 3.0)],
        ),
        // Chops.
        p(
            chop,
            "Stutter on the last beat",
            &[&[(STUTTER, "............1---"), (GATE, "............7-7-")], &[(STUTTER, "............3---"), (PITCH, "..............8-")]],
            &[(ORDER, 1.0), (LAST, 2.0)],
        ),
        p(
            chop,
            "Drill hats, sudden triplets",
            &[
                &[(STUTTER, "......4-......6-")],
                &[(STUTTER, "..4-......4-6-8-")],
                &[(STUTTER, "....2---......4-"), (PITCH, "....8---........")],
            ],
            &[(ORDER, 1.0), (LAST, 3.0), (ST_LESS, 0.12)],
        ),
        p(
            chop,
            "Voice cut into a melody",
            &[
                &[(SLICE, "0-1-2-3-4-5-6-7-"), (PITCH, "3-4-3-7-3-4-5-8-"), (GATE, "7-7-7-7-7-7-7-7-")],
                &[(SLICE, "3---3---1-1-7---"), (PITCH, "7---8---7-6-4---"), (GATE, "8---8---6-6-8---")],
            ],
            &[(PI_MIX, 1.0), (ORDER, 1.0), (LAST, 2.0), (GA_SOFT, 0.006)],
        ),
        p(
            chop,
            "Jersey bounce",
            &[
                &[(SLICE, "....3-....5-8-1-"), (GATE, "8---8---8-8-8-8-")],
                &[(SLICE, "....3-..7-5-8-5-"), (STUTTER, "......3-........"), (GATE, "8---8---8-8-8-8-")],
            ],
            &[(ORDER, 1.0), (LAST, 2.0)],
        ),
        p(
            chop,
            "Break in the blender",
            &[
                &[(SLICE, "..5-1-..7-3-..1-"), (REVERSE, "......1-........"), (STUTTER, "............5-..")],
                &[(SLICE, "7-..3---..5-1-3-"), (REVERSE, "..2-....2-......")],
                &[(STUTTER, "3---......5---7-"), (SLICE, "....7-3-1-......")],
            ],
            &[(ORDER, 3.0), (LAST, 3.0), (CH1, 0.9)],
        ),
        p(chop, "Every fourth sixteenth is missing", &[&[(GATE, "...0...0...0...0")]], &[(GA_SOFT, 0.004)]),
        p(
            chop,
            "Two bars straight, one beat wild",
            &[&[
                (STUTTER, "............................3-5-"),
                (PITCH, "............................7-9-"),
                (CRUSH, "............................6---"),
            ]],
            &[(STEPS_, steps("32"))],
        ),
        p(
            chop,
            "Quick feet",
            &[&[(STUTTER, "4-----..4-----..4---6---"), (PITCH, "......1-......1-........")]],
            &[(STEPS_, steps("24")), (UNIT, l("1/16")), (ST_LESS, 0.08)],
        ),
        // Fills.
        p(fill, "Tape stop on the last beat", &[&[(TAPE, "............9---")]], &[(TA_KIND, 0.0)]),
        p(
            fill,
            "Every fourth bar runs down",
            &[&[], &[], &[], &[(TAPE, "9---------------"), (ROOM, "............6---")]],
            &[(TA_KIND, 0.0), (ORDER, 1.0), (LAST, 4.0), (SCENE, 4.0)],
        ),
        p(
            fill,
            "Spun back before the drop",
            &[&[(TAPE, "........9-------"), (ROOM, "..............8-")], &[(STUTTER, "....3---5---7-9-")]],
            &[(TA_KIND, 2.0), (ORDER, 1.0), (LAST, 2.0), (RO_TIME, 3.0)],
        ),
        p(
            fill,
            "Riser out of repeats",
            &[&[
                (STUTTER, "1-------3-------5-------7---9---"),
                (FILTER, "1-------3-------5-------7---9---"),
                (ROOM, "................3-------6-------"),
            ]],
            &[(STEPS_, steps("32")), (ST_PITCH, 1.0), (FI_KIND, circuit("Clean high 24")), (FI_PEAK, 0.3), (LEVEL, 0.0)],
        ),
        p(
            fill,
            "Snare rush in triplets",
            &[&[(STUTTER, "........2---4-6-"), (PITCH, "............6-8-")], &[(STUTTER, "........4---6-8-"), (GATE, "........8---7-6-")]],
            &[(ORDER, 1.0), (LAST, 2.0)],
        ),
        p(
            fill,
            "Beat out, echo stays",
            &[&[(GATE, "............0---"), (ECHO, "..........9-....")]],
            &[(EC_TIME, l("1/8")), (EC_FEED, 0.7), (EC_MIX, 0.9)],
        ),
        p(
            fill,
            "Echo thrown on the four",
            &[&[(ECHO, "............9---")], &[(ECHO, "....9-......9---")]],
            &[(EC_TIME, l("1/8 dot")), (EC_FEED, 0.76), (EC_TONE, 0.35), (EC_MIX, 0.8), (ORDER, 1.0), (LAST, 2.0)],
        ),
        p(
            fill,
            "Second half through a bad cable",
            &[&[(CRUSH, "........8-------"), (FILTER, "........6-------")]],
            &[(CR_BITS, 4.0), (CR_RATE, 20.0), (CR_PUSH, 0.4), (FI_KIND, circuit("Clean band")), (LEVEL, 1.0)],
        ),
        // Half time and other speeds.
        p(
            slow,
            "Half-time in a dark room",
            &[&[(SPEED, "2---------------"), (FILTER, "6---------------"), (ROOM, "5---------------")]],
            &[(FI_KIND, circuit("Ladder 12")), (RO_TIME, 3.0), (RO_TONE, 0.25), (RO_MIX, 0.6), (LEVEL, 2.0)],
        ),
        p(
            slow,
            "Half-time, answer in full",
            &[&[(SPEED, "2-------........")], &[(SPEED, "2-----------....")]],
            &[(ORDER, 1.0), (LAST, 2.0)],
        ),
        p(
            slow,
            "Two thirds, dragging its feet",
            &[&[(SPEED, "3-------3-------"), (CRUSH, "2---------------")]],
            &[(CR_BITS, 12.0), (CR_RATE, 3.0), (CR_MIX, 0.6)],
        ),
        p(
            slow,
            "Quarter speed, deep water",
            &[&[(SPEED, "0---------------"), (SWIRL, "6---------------"), (FILTER, "5---------------")]],
            &[(SW_KIND, swirl("Tape flanger")), (SW_HZ, 0.15), (FI_KIND, circuit("Clean low 12")), (LEVEL, -4.0)],
        ),
        p(slow, "Double-time answer", &[&[(SPEED, "........7-------")], &[(SPEED, "....7---....8---")]], &[(ORDER, 1.0), (LAST, 2.0)]),
        p(slow, "The motor finds its speed", &[&[(SPEED, "0---1---2---3---4---............")]], &[(STEPS_, steps("32"))]),
        // Turntable.
        p(
            deck,
            "Scratch into the one",
            &[&[(SCRATCH, "............0-1-")], &[(SCRATCH, "............2---")]],
            &[(SC_REACH, l("1/4")), (ORDER, 1.0), (LAST, 2.0)],
        ),
        p(deck, "Scratching in eighths", &[&[(SCRATCH, "0-0-1-0-0-1-2-3-")]], &[(SC_REACH, l("1/8"))]),
        p(
            deck,
            "Finger on the record",
            &[&[(TAPE, "......7-......7-")], &[(TAPE, "..5-......5-9---")]],
            &[(TA_KIND, 0.0), (ORDER, 1.0), (LAST, 2.0)],
        ),
        p(
            deck,
            "Started by hand, every bar",
            &[&[(TAPE, "9-------........")], &[(TAPE, "9---............"), (SCRATCH, "............1---")]],
            &[(TA_KIND, 1.0), (ORDER, 1.0), (LAST, 2.0)],
        ),
        // Machines.
        p(
            bot,
            "Robot in sixteenths",
            &[&[(CRUSH, "7---------------"), (GATE, "5---------------"), (PITCH, "4---4-4-5---3-3-")]],
            &[(LEVEL, 2.0), (CR_BITS, 5.0), (CR_RATE, 16.0), (GA_CHOPS, 2.0), (GA_SOFT, 0.003)],
        ),
        p(
            bot,
            "Modem on the line",
            &[&[(CRUSH, "9-3-7-1-8-4-9-2-"), (PITCH, "9.8.9.7.8.9.7.9."), (STUTTER, "7-9-8-7-9-7-8-9-")]],
            &[(CR_BITS, 3.0), (CR_RATE, 24.0), (CR_MIX, 0.8), (LEVEL, -1.0)],
        ),
        p(
            bot,
            "A tone out of anything",
            &[&[(STUTTER, "9---....9---9-9-"), (FILTER, "7---....5---4-3-")]],
            &[(ST_LESS, 0.0), (FI_KIND, circuit("Ladder 24")), (FI_PEAK, 0.5)],
        ),
        p(
            bot,
            "Filter types a letter",
            &[&[(FILTER, "2.7.4.9.1.6.3.8.")], &[(FILTER, "8.8.3.5.9.1.7.2.")]],
            &[(FI_KIND, circuit("Clean band")), (FI_PEAK, 0.55), (FI_SWEEP, -0.3), (ORDER, 1.0), (LAST, 2.0), (LEVEL, 3.0)],
        ),
        p(bot, "Octave switchboard", &[&[(PITCH, "1-..8-..1-8-..9-"), (GATE, "6-6-6-6-6-6-6-6-")]], &[(PI_MIX, 1.0), (GA_SOFT, 0.004)]),
        p(
            bot,
            "Phone line for two beats",
            &[&[(FILTER, "........6-------"), (CRUSH, "........3-------")]],
            &[(FI_KIND, circuit("Clean band")), (FI_PEAK, 0.1), (CR_BITS, 8.0), (CR_RATE, 6.0), (CR_PUSH, 0.6), (LEVEL, 1.0)],
        ),
        // Clouds.
        led(
            p(
                air,
                "One moment, held for a bar",
                &[
                    &[(STUTTER, "5---------------"), (ROOM, "9---------------")],
                    &[(STUTTER, "7-------5-------"), (ROOM, "9---------------")],
                ],
                &[(LEVEL, -3.0), (ST_LESS, 0.04), (RO_TIME, 8.0), (RO_SIZE, 0.9), (RO_MIX, 0.8), (ORDER, 1.0), (LAST, 2.0)],
            ),
            &["Cuts", "Room"],
        ),
        led_through(
            p(
                air,
                "Shimmer behind the chords",
                &[&[(PITCH, "8---------------"), (ECHO, "7---------------"), (ROOM, "8---------------")]],
                &[
                    (PI_MIX, 0.35),
                    (EC_TIME, l("1/4")),
                    (EC_FEED, 0.6),
                    (EC_TONE, 0.7),
                    (RO_TIME, 5.0),
                    (RO_TONE, 0.75),
                    (RO_MIX, 0.6),
                    (LEVEL, 1.0),
                ],
            ),
            &["Pitch", "Echo", "Room"],
        ),
        p(
            air,
            "Swirl in the gaps",
            &[&[(SWIRL, "....7---....9---"), (ECHO, "......6-......6-")]],
            &[(SW_KIND, swirl("Metal flanger")), (SW_FEED, 0.8), (SW_HZ, 0.4), (SW_MIX, 0.6), (EC_TIME, l("1/16 dot"))],
        ),
        p(
            air,
            "Clouds drift backwards",
            &[&[(REVERSE, "1---1---1---1---"), (ROOM, "7---------------")], &[(REVERSE, "0-------1---1---"), (ROOM, "8---------------")]],
            &[(RO_TIME, 4.0), (RO_MIX, 0.6), (FADE, 0.012), (ORDER, 1.0), (LAST, 2.0)],
        ),
        p(
            air,
            "Low octave under a wet street",
            &[&[(PITCH, "1---------------"), (ROOM, "6---------------"), (SWIRL, "4---------------")]],
            &[(PI_MIX, 0.5), (SW_KIND, swirl("Two-sided chorus")), (RO_TIME, 2.6), (RO_TONE, 0.2), (RO_MIX, 0.5), (LEVEL, 3.5)],
        ),
        p(
            air,
            "Ping-pong between the drums",
            &[&[(ECHO, "..7...7...7...7."), (GATE, "8---------------")]],
            &[(EC_TIME, l("1/8 T")), (EC_FEED, 0.55), (EC_TONE, 0.8), (EC_MIX, 0.8)],
        ),
        // Played by keys.
        p(
            key,
            "Deck under the fingers",
            &[
                &[(TAPE, "9---------------")],
                &[(TAPE, "5-------5-------")],
                &[(SCRATCH, "0---1---2---3---")],
                &[(SCRATCH, "2-------2-------")],
                &[(SPEED, "2---------------")],
                &[(SPEED, "3---------------")],
                &[(SPEED, "0---------------")],
                &[(SPEED, "7---------------")],
                &[(REVERSE, "0---------------")],
                &[(REVERSE, "2---2---2---2---")],
                &[(SPEED, "5-------7-------")],
                &[(SCRATCH, "3-3-3-3-1---1---")],
            ],
            &[(NOTE, 2.0), (STARTS, 0.0)],
        ),
        p(
            key,
            "Breakdown, one key each",
            &[
                &[],
                &[(FILTER, "5---------------")],
                &[(ROOM, "9---------------")],
                &[(ECHO, "9---------------")],
                &[(CRUSH, "8---------------")],
                &[(SWIRL, "8---------------")],
                &[(GATE, "5---------------")],
                &[(GATE, "2-2-2-2-2-2-2-2-")],
                &[(PITCH, "1---------------")],
                &[(PITCH, "8---------------")],
                &[(FILTER, "2---------------"), (ROOM, "7---------------")],
                &[(CRUSH, "5---------------"), (ECHO, "6---------------")],
            ],
            &[(NOTE, 1.0), (STARTS, 2.0), (RO_TIME, 3.5), (EC_FEED, 0.65)],
        ),
        p(
            chop,
            "Lo-fi loop with gaps",
            &[&[(GATE, "9--.9-9.9--.9-7."), (CRUSH, "4---------------"), (REVERSE, ".............1--")]],
            &[(CR_BITS, 9.0), (CR_RATE, 4.0), (CR_MIX, 0.7), (SWING, 0.35)],
        ),
        p(
            chop,
            "Dice for a whole bar",
            &[&[(STUTTER, "1.2.3.4.5.3.2.5."), (SLICE, ".3.1.5.7.1.3.5.7"), (PITCH, "8-..1-..7-..4-..")]],
            &[(CH0, 0.45), (CH1, 0.5), (CH7, 0.35), (STRAY, 0.4)],
        ),
    ]
}
