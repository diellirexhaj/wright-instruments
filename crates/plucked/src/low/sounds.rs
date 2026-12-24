//! The built-in sounds of Lowwright.

use super::P::{self, *};
use super::grooves::GROOVES;
use wright_core::Preset;
use wright_core::common::C;

/// Corrections in dB that bring every sound to the same loudness, measured with the bench.
const LEVELS: &[(&str, f32)] = &[
    ("Split coil through the stack", 7.0),
    ("Two single coils, both", 5.0),
    ("Bridge pickup, singing", 6.5),
    ("Big humbucker, fingers", 2.0),
    ("Five strings, active", 0.0),
    ("Through the neck, six strings", 0.0),
    ("Straight into the desk", 5.0),
    ("Graphite, clear as water", 0.5),
    ("Warm and round", 5.0),
    ("Burning tubes", -9.0),
    ("First bass, rehearsal room", 5.0),
    ("Pick on steel", 6.0),
    ("British and bright", -4.5),
    ("Palm and pick", 8.0),
    ("Down strokes all night", -4.0),
    ("Grinding", -5.0),
    ("Tuned to the floor", -5.5),
    ("Thumb and pull", 4.0),
    ("Big humbucker, slapped", 5.5),
    ("Slap when it gets loud", 1.0),
    ("Eighties studio", 5.0),
    ("Old thumb", 6.5),
    ("Singing without frets", 9.0),
    ("Fretless and chorus", 10.0),
    ("Flats without frets", 5.0),
    ("Six strings, chords", 4.5),
    ("Long slides", 15.0),
    ("Upright in the club", 8.5),
    ("Gut strings", 12.0),
    ("Upright, slapped", 13.0),
    ("Upright, pickup only", 14.0),
    ("Electric upright", 12.0),
    ("Acoustic bass guitar", 14.0),
    ("Unplugged, without frets", 16.5),
    ("Soul, 1966", 1.0),
    ("Violin body, felt pick", 5.5),
    ("Foam under the strings", 8.5),
    ("Semi-hollow, San Francisco", -7.0),
    ("Short and muddy", -11.5),
    ("Lipstick and thumb", 2.0),
    ("On the avenue", -3.5),
    ("Eighths with the drummer", -7.5),
    ("Walking home", 7.0),
    ("Sixteen ghosts", 5.0),
    ("Slap machine", 3.0),
    ("Mirror ball", 5.0),
    ("Roots and echo", -1.0),
    ("Shuffle in the back room", -11.0),
    ("Bossa, upright", 4.5),
    ("Seven eighths", 5.0),
    ("Gallop in armour", -11.0),
    ("Octave below", 3.5),
    ("Two octaves below, slow", 7.5),
    ("Organ pedals", 5.5),
    ("Rubber filter", 8.0),
    ("Space funk", 9.0),
    ("Filter falls shut", 1.5),
    ("Plucked synthesizer", 8.0),
    ("Whales", 17.0),
    ("Question and answer", 6.0),
    ("Slow blues in twelve", -12.0),
    ("Fuzz on every second bar", -17.0),
    ("Broken down, tuned low", -11.0),
    ("Fretless ballad", 7.0),
    ("Organ in the house", -2.0),
    ("Under the breakbeat", 6.5),
];

pub fn all() -> Vec<Preset> {
    let mut all = list();
    for p in &mut all {
        if let Some((_, level)) = LEVELS.iter().find(|l| l.0 == p.name) {
            p.values.push((LEVEL as usize, *level));
        }
    }
    all
}

const LINES: (P, f32) = (MODE, 1.0);

fn line(name: &str) -> (P, f32) {
    (LINE, GROOVES.iter().position(|g| g.0 == name).unwrap_or_else(|| panic!("there is no {name}")) as f32 + 1.0)
}

const FINGERS: (P, f32) = (HAND, 0.0);
const THUMB: (P, f32) = (HAND, 3.0);
const PICK: (P, f32) = (HAND, 4.0);
const SLAP: (P, f32) = (HAND, 5.0);
const FLATS: (P, f32) = (STRINGS_, 4.0);
const STEEL: (P, f32) = (STRINGS_, 2.0);

fn list() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let own = super::DEFS.len();
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(own, set);
    let fingers = "Fingers";
    let pick = "Pick";
    let slap = "Slap and pop";
    let free = "Without frets";
    let wood = "Upright and acoustic";
    let old = "Old records";
    let play = "Plays lines";
    let deep = "Pedals and synthesis";
    vec![
        s(fingers, "Split coil through the stack", &[(BASS, 0.0), FINGERS]),
        s(fingers, "Two single coils, both", &[(BASS, 1.0), (DI, 0.6), (CAB, 1.0)]),
        s(
            fingers,
            "Bridge pickup, singing",
            &[(BASS, 1.0), (LEVEL1, 0.15), (PLACE, -0.45), (PRE_MID, 4.0), (PRE_AT, 800.0), (DI, 0.7), (VIB_SELF, 0.15)],
        ),
        s(fingers, "Big humbucker, fingers", &[(BASS, 3.0), (DI, 0.5), (AMP, 3.0), (CAB, 2.0)]),
        s(fingers, "Five strings, active", &[(BASS, 4.0), (TUNING, 1.0), (DI, 0.75), (CAB, 3.0), (AMP, 3.0)]),
        s(fingers, "Through the neck, six strings", &[(BASS, 5.0), (TUNING, 2.0), (DI, 0.85), (AMP, 3.0), (CAB, 3.0), (MONO, 0.0)]),
        s(fingers, "Straight into the desk", &[(BASS, 0.0), (DI, 1.0), (STRINGS_, 3.0)]),
        s(fingers, "Graphite, clear as water", &[(BASS, 11.0), STEEL, (AGE, 0.0), (DI, 1.0), (HORN, 0.8)]),
        s(fingers, "Warm and round", &[(BASS, 0.0), FLATS, (TONE, 0.45), (AMP, 1.0), (CAB, 5.0), (DI, 0.35)]),
        s(fingers, "Burning tubes", &[(BASS, 0.0), (AMP, 0.0), (GAIN, 0.8), (MASTER, 0.7), (DI, 0.2), (MIDDLE, 0.65)]),
        s(fingers, "First bass, rehearsal room", &[(BASS, 12.0), (AMP, 3.0), (GAIN, 0.6), (CAB, 5.0), (DI, 0.1), (ROOM, 0.25), (AGE, 0.7)]),
        s(pick, "Pick on steel", &[(BASS, 0.0), PICK, STEEL, (DI, 0.35)]),
        s(
            pick,
            "British and bright",
            &[(BASS, 6.0), PICK, STEEL, (AGE, 0.05), (AMP, 2.0), (GAIN, 0.6), (TREBLE, 0.7), (CAB, 7.0), (DI, 0.25)],
        ),
        s(pick, "Palm and pick", &[(BASS, 0.0), PICK, (PALM, 0.55), FLATS, (AMP, 1.0), (CAB, 5.0)]),
        s(pick, "Down strokes all night", &[(BASS, 0.0), PICK, (AMP, 0.0), (GAIN, 0.65), (DYNAMICS, 12.0), (EDGE, 0.2), (ACTION, 0.3)]),
        fx(
            s(
                pick,
                "Grinding",
                &[
                    (BASS, 4.0),
                    PICK,
                    STEEL,
                    (TUNING, 1.0),
                    (AMP, 4.0),
                    (GAIN, 0.75),
                    (DI, 0.45),
                    (CAB, 1.0),
                    (DYNAMICS, 14.0),
                    (ACTION, 0.35),
                ],
            ),
            &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.5)],
        ),
        s(
            pick,
            "Tuned to the floor",
            &[(BASS, 5.0), PICK, STEEL, (GAUGE, 0.8), (TUNING, 7.0), (AMP, 4.0), (GAIN, 0.6), (CAB, 2.0), (DI, 0.4), (DYNAMICS, 12.0)],
        ),
        s(slap, "Thumb and pull", &[(BASS, 1.0), SLAP, STEEL, (AGE, 0.05), (DI, 0.9), (PRE_BASS, 4.0), (PRE_TREBLE, 5.0), (PRE_MID, -4.0)]),
        s(slap, "Big humbucker, slapped", &[(BASS, 3.0), SLAP, STEEL, (AGE, 0.0), (DI, 0.8), (CLANK, 0.75), (PRE_MID, -3.0)]),
        s(slap, "Slap when it gets loud", &[(BASS, 4.0), SLAP, STEEL, (POP, 2.0), (DI, 0.7), (CAB, 3.0)]),
        fx(
            s(slap, "Eighties studio", &[(BASS, 11.0), SLAP, STEEL, (AGE, 0.0), (DI, 1.0), (PRE_TREBLE, 4.0)]),
            &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.6), (C::CHORUS, 1.0), (C::CHORUS_RATE, 0.4), (C::CHORUS_MIX, 0.3)],
        ),
        s(slap, "Old thumb", &[(BASS, 0.0), SLAP, (STRINGS_, 1.0), (AGE, 0.6), (CLANK, 0.35), (POP, 0.0), (DI, 0.3)]),
        s(
            free,
            "Singing without frets",
            &[(BASS, 14.0), (PLACE, -0.5), (LEVEL1, 0.25), (VIB_SELF, 0.35), (MWAH, 0.6), (DI, 0.75), (LEGATO, 2.0), (GLIDE, 0.08)],
        ),
        fx(
            s(free, "Fretless and chorus", &[(BASS, 14.0), (LEVEL1, 0.3), (PLACE, -0.4), (MWAH, 0.7), (DI, 1.0), (VIB_SELF, 0.3)]),
            &[(C::CHORUS, 1.0), (C::CHORUS_KIND, 3.0), (C::CHORUS_MIX, 0.45), (C::REVERB, 1.0), (C::REVERB_MIX, 0.18)],
        ),
        s(free, "Flats without frets", &[(BASS, 15.0), (AMP, 1.0), (CAB, 5.0), (MWAH, 0.3), (TONE, 0.5)]),
        s(free, "Six strings, chords", &[(BASS, 16.0), (TUNING, 2.0), (MONO, 0.0), (DI, 0.9), (VIB_SELF, 0.2), (MWAH, 0.45)]),
        s(free, "Long slides", &[(BASS, 16.0), (LEGATO, 2.0), (REACH, 12.0), (GLIDE, 0.3), (MWAH, 0.9), (DI, 0.7)]),
        s(
            wood,
            "Upright in the club",
            &[(BASS, 19.0), (AIR, 0.8), (DI, 1.0), (LEVEL1, 0.35), (PLACE, 0.4), (MIC, 1.0), (ROOM, 0.12), (REACH, 2.0)],
        ),
        s(wood, "Gut strings", &[(BASS, 20.0), (AIR, 0.95), (DI, 1.0), (LEVEL1, 0.15), (PLACE, 0.5), (ROOM, 0.18), (REACH, 2.0)]),
        s(wood, "Upright, slapped", &[(BASS, 20.0), SLAP, (CLANK, 0.8), (AIR, 0.9), (DI, 1.0), (LEVEL1, 0.25), (MIC, 1.0), (ACTION, 0.4)]),
        s(wood, "Upright, pickup only", &[(BASS, 19.0), (AIR, 0.0), (DI, 0.5), (AMP, 1.0), (CAB, 5.0), (PRE_MID, -4.0)]),
        s(wood, "Electric upright", &[(BASS, 21.0), (DI, 0.7), (MWAH, 0.5), (VIB_SELF, 0.2)]),
        s(wood, "Acoustic bass guitar", &[(BASS, 17.0), (AIR, 0.8), (DI, 1.0), (LEVEL1, 0.4)]),
        s(
            wood,
            "Unplugged, without frets",
            &[(BASS, 18.0), (AIR, 0.9), (DI, 1.0), (LEVEL1, 0.3), (MWAH, 0.5), (VIB_SELF, 0.2), (ROOM, 0.2)],
        ),
        s(
            old,
            "Soul, 1966",
            &[(BASS, 0.0), FLATS, (HAND, 1.0), (AGE, 0.6), (TONE, 0.5), (AMP, 1.0), (GAIN, 0.55), (CAB, 5.0), (PALM, 0.15), (DI, 0.45)],
        ),
        s(old, "Violin body, felt pick", &[(BASS, 8.0), PICK, (EDGE, -0.6), (AMP, 2.0), (GAIN, 0.4), (CAB, 4.0), (DI, 0.2)]),
        s(old, "Foam under the strings", &[(BASS, 0.0), FLATS, (PALM, 0.45), PICK, (EDGE, -0.2), (AMP, 1.0), (CAB, 5.0), (TONE, 0.6)]),
        s(old, "Semi-hollow, San Francisco", &[(BASS, 9.0), PICK, (AMP, 2.0), (GAIN, 0.65), (CAB, 7.0), (DI, 0.1), (ROOM, 0.2)]),
        s(old, "Short and muddy", &[(BASS, 7.0), (AMP, 2.0), (GAIN, 0.75), (MASTER, 0.65), (CAB, 7.0), (DI, 0.0)]),
        s(old, "Lipstick and thumb", &[(BASS, 10.0), THUMB, (AMP, 1.0), (CAB, 5.0), (AGE, 0.5)]),
        s(
            play,
            "On the avenue",
            &[(BASS, 0.0), FLATS, (HAND, 1.0), LINES, line("Soul: on the avenue"), (AMP, 1.0), (CAB, 5.0), (AGE, 0.5)],
        ),
        s(play, "Eighths with the drummer", &[(BASS, 0.0), PICK, LINES, line("Rock: eighths"), (GAIN, 0.55)]),
        s(
            play,
            "Walking home",
            &[
                (BASS, 19.0),
                (AIR, 0.8),
                (DI, 1.0),
                (LEVEL1, 0.35),
                (PLACE, 0.4),
                (MIC, 1.0),
                LINES,
                line("Jazz: walking further"),
                (LENGTH, 1.0),
                (ROOM, 0.12),
            ],
        ),
        s(play, "Sixteen ghosts", &[(BASS, 1.0), LINES, line("Funk: ghosts"), (DI, 0.6), (CAB, 1.0)]),
        s(
            play,
            "Slap machine",
            &[(BASS, 3.0), SLAP, STEEL, (AGE, 0.0), LINES, line("Slap: machine"), (DI, 0.85), (POP, 0.0), (PRE_MID, -3.0)],
        ),
        s(play, "Mirror ball", &[(BASS, 0.0), LINES, line("Disco: good night"), (DI, 0.5), (LENGTH, 0.7)]),
        fx(
            s(
                play,
                "Roots and echo",
                &[
                    (BASS, 1.0),
                    FLATS,
                    THUMB,
                    LINES,
                    line("Reggae: roots"),
                    (TONE, 0.25),
                    (AMP, 0.0),
                    (LOWS, 0.75),
                    (TREBLE, 0.3),
                    (CAB, 6.0),
                    (DI, 0.2),
                ],
            ),
            &[(C::DELAY, 1.0), (C::DELAY_KIND, 3.0), (C::DELAY_SYNC, 6.0), (C::DELAY_MIX, 0.12)],
        ),
        s(play, "Shuffle in the back room", &[(BASS, 0.0), LINES, line("Blues: shuffle"), (AMP, 1.0), (GAIN, 0.6), (CAB, 5.0)]),
        s(
            play,
            "Bossa, upright",
            &[(BASS, 20.0), (AIR, 0.95), (DI, 1.0), (LEVEL1, 0.15), (PLACE, 0.5), LINES, line("Bossa nova"), (LENGTH, 1.0)],
        ),
        s(play, "Seven eighths", &[(BASS, 14.0), (LEVEL1, 0.4), LINES, line("Balkan: seven"), (DI, 0.7)]),
        s(
            play,
            "Gallop in armour",
            &[(BASS, 0.0), LINES, line("Rock: gallop"), STEEL, (AMP, 4.0), (GAIN, 0.5), (DI, 0.45), (CAB, 7.0), (DYNAMICS, 12.0)],
        ),
        s(deep, "Octave below", &[(BASS, 0.0), (OCT_ONE, 0.7), (DI, 0.5)]),
        s(deep, "Two octaves below, slow", &[(BASS, 14.0), (OCT_ONE, 0.5), (OCT_TWO, 0.7), (DI, 0.8), (REACH, 7.0)]),
        s(deep, "Organ pedals", &[(BASS, 15.0), (EDGE, -0.8), (OCT_ONE, 0.8), (OCT_UP, 0.6), (DI, 1.0), (TONE, 0.3)]),
        s(deep, "Rubber filter", &[(BASS, 1.0), (FOLLOW, 1.0), (FOLLOW_TOUCH, 0.55), (FOLLOW_SHARP, 0.6), (DI, 0.7)]),
        fx(
            s(
                deep,
                "Space funk",
                &[
                    (BASS, 3.0),
                    (OCT_ONE, 0.6),
                    (FOLLOW, 1.0),
                    (FOLLOW_TOUCH, 0.7),
                    (FOLLOW_SHARP, 0.75),
                    (DI, 0.8),
                    LINES,
                    line("Funk: on the one"),
                ],
            ),
            &[(C::PHASER, 1.0), (C::PHASER_RATE, 0.25), (C::PHASER_MIX, 0.4)],
        ),
        s(deep, "Filter falls shut", &[(BASS, 4.0), (FOLLOW, 1.0), (FOLLOW_RANGE, -3.5), (FOLLOW_TOUCH, 0.6), (DI, 0.9)]),
        fx(
            s(deep, "Plucked synthesizer", &[(BASS, 11.0), (STRINGS_, 6.0), (PALM, 0.35), (OCT_ONE, 0.6), (FOLLOW, 0.7), (DI, 1.0)]),
            &[
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 0.0),
                (C::DRIVE_AMOUNT, 0.35),
                (C::CHORUS, 1.0),
                (C::CHORUS_KIND, 1.0),
                (C::CHORUS_MIX, 0.35),
            ],
        ),
        fx(
            s(
                deep,
                "Whales",
                &[(BASS, 16.0), (LEGATO, 2.0), (REACH, 12.0), (GLIDE, 0.7), (EDGE, -1.0), (MWAH, 1.0), (VIB_SELF, 0.6), (DI, 1.0)],
            ),
            &[
                (C::DELAY, 1.0),
                (C::DELAY_TIME, 0.55),
                (C::DELAY_BACK, 0.55),
                (C::DELAY_MIX, 0.35),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_DECAY, 8.0),
                (C::REVERB_MIX, 0.45),
            ],
        ),
        s(
            play,
            "River soul",
            &[(BASS, 0.0), FLATS, (HAND, 1.0), (PALM, 0.2), LINES, line("Soul: river"), (AMP, 1.0), (CAB, 5.0), (AGE, 0.65), (TONE, 0.5)],
        ),
        s(
            play,
            "Question and answer",
            &[
                (BASS, 1.0),
                (LEVEL1, 0.3),
                LINES,
                line("Funk: question"),
                (PLACE, -0.4),
                (PRE_MID, 4.0),
                (PRE_AT, 900.0),
                (DI, 0.75),
                (CAB, 1.0),
            ],
        ),
        s(play, "Swamp thumb", &[(BASS, 1.0), SLAP, (STRINGS_, 1.0), LINES, line("Slap: swamp"), (DI, 0.8), (POP, 0.0), (SWING, 0.3)]),
        s(
            play,
            "Tumbao",
            &[(BASS, 20.0), (AIR, 0.9), (DI, 1.0), (LEVEL1, 0.2), LINES, line("Salsa: tumbao"), (PLACE, 0.4), (LENGTH, 0.9), (ROOM, 0.15)],
        ),
        s(
            play,
            "Tango, two in the morning",
            &[
                (BASS, 19.0),
                (AIR, 1.0),
                (DI, 1.0),
                (LEVEL1, 0.1),
                (MIC, 1.0),
                LINES,
                line("Tango"),
                (EDGE, 0.2),
                (LENGTH, 0.8),
                (ROOM, 0.25),
            ],
        ),
        s(
            play,
            "Five quarters, upright",
            &[(BASS, 19.0), (AIR, 0.75), (DI, 1.0), (LEVEL1, 0.4), LINES, line("Jazz: five"), (LENGTH, 1.0), (PLACE, 0.35)],
        ),
        s(
            play,
            "Slow blues in twelve",
            &[(BASS, 8.0), FLATS, LINES, line("Blues: twelve eight"), (AMP, 1.0), (GAIN, 0.6), (CAB, 5.0), (LENGTH, 0.9)],
        ),
        s(
            play,
            "Fuzz on every second bar",
            &[(BASS, 9.0), LINES, line("Rock: fuzz riff"), PICK, (AMP, 2.0), (GAIN, 0.95), (MASTER, 0.8), (CAB, 7.0), (DI, 0.15)],
        ),
        s(
            play,
            "Broken down, tuned low",
            &[
                (BASS, 5.0),
                (TUNING, 1.0),
                PICK,
                STEEL,
                LINES,
                line("Metal: breakdown"),
                (AMP, 4.0),
                (GAIN, 0.65),
                (DI, 0.4),
                (DYNAMICS, 10.0),
                (CLANK, 0.8),
            ],
        ),
        fx(
            s(play, "Eighties radio", &[(BASS, 4.0), PICK, LINES, line("Pop: eighties"), (DI, 0.9), (PALM, 0.15), (PRE_TREBLE, 3.0)]),
            &[(C::CHORUS, 1.0), (C::CHORUS_KIND, 1.0), (C::CHORUS_MIX, 0.4), (C::COMP, 1.0), (C::COMP_AMOUNT, 0.5)],
        ),
        s(
            play,
            "Fretless ballad",
            &[
                (BASS, 14.0),
                (LEVEL1, 0.25),
                LINES,
                line("Ballad: tenths"),
                (MWAH, 0.7),
                (VIB_SELF, 0.3),
                (GLIDE, 0.18),
                (DI, 0.9),
                (ROOM, 0.2),
            ],
        ),
        s(play, "Highlife", &[(BASS, 11.0), LINES, line("Afro: highlife"), (PLACE, -0.3), (PALM, 0.15), (DI, 0.9), (LENGTH, 0.6)]),
        s(
            play,
            "Heavy dub",
            &[
                (BASS, 7.0),
                FLATS,
                THUMB,
                LINES,
                line("Reggae: heavy"),
                (TONE, 0.12),
                (AMP, 0.0),
                (LOWS, 0.8),
                (TREBLE, 0.15),
                (CAB, 6.0),
                (DI, 0.1),
                (OCT_ONE, 0.15),
            ],
        ),
        s(
            deep,
            "Organ in the house",
            &[
                (BASS, 11.0),
                (OCT_ONE, 0.6),
                (OCT_UP, 0.45),
                (EDGE, -0.6),
                (TONE, 0.4),
                (DI, 1.0),
                LINES,
                line("House: organ"),
                (LENGTH, 0.55),
            ],
        ),
        s(
            deep,
            "Under the breakbeat",
            &[
                (BASS, 15.0),
                (EDGE, -1.0),
                (OCT_ONE, 0.9),
                (TONE, 0.15),
                (DI, 1.0),
                LINES,
                line("Drum and bass: rolling"),
                (GLIDE, 0.08),
                (LENGTH, 1.0),
            ],
        ),
        fx(
            s(deep, "Wobble, half speed", &[(BASS, 4.0), (OCT_ONE, 0.8), (DI, 0.9), (TONE, 0.45), LINES, line("Dubstep: half")]),
            &[(C::DRIVE, 1.0), (C::DRIVE_KIND, 3.0), (C::DRIVE_AMOUNT, 0.45), (C::LFO1_SYNC, 9.0)],
        )
        .moved(own, 0, 1, TONE, 0.45),
    ]
}
