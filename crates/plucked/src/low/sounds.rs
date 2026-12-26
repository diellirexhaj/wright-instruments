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
    ("Resonant pluck", 8.5),
    ("Rubber band, short", 19.0),
    ("Squelch from a small box", 24.0),
    ("Two octaves of synthesizer", 13.0),
    ("Resonance turned over", 6.0),
    ("Pluck with a hole in it", 13.5),
    ("Reso bass, four to the bar", 6.5),
    ("Steps in the filter", 6.5),
    ("Soft pluck, round corner", 11.0),
    ("Glass pluck, high strings", 11.0),
    ("Pluck through a crusher", 12.0),
    ("Metal pluck, folded", 8.5),
    ("Wide pluck for the drop", 9.5),
    ("Acid line", 8.5),
    ("Drill slides, two octaves", 8.5),
    ("Low and distorted", -0.5),
    ("Short thump, no tail", 21.0),
    ("Plugg bass, soft and round", 4.0),
    ("Garage bass, off the beat", 8.5),
    ("Organ bass on strings", 11.0),
    ("Deep house, fingers", 8.0),
    ("Reese from two basses", 0.5),
    ("Rolling breaks", 8.5),
    ("Wobble in triplets", 8.0),
    ("Donk", 18.5),
    ("Disco octaves, polished", 9.0),
    ("Neo soul, behind the beat", 8.5),
    ("Bright fingers at the bridge", 6.5),
    ("Fingers through a turning filter", 5.5),
    ("Muted pick, spaghetti western", 9.0),
    ("Grit for a chorus", -2.5),
    ("Chorus pick, cold wave", 2.5),
    ("Slap into the filter", 8.5),
    ("Slap line, machine tight", 6.5),
    ("Fretless, long slides and chorus", 17.5),
    ("Fretless and dry thumb", 14.5),
    ("Upright, sampled for hip hop", 19.0),
    ("Upright walks alone", 12.0),
    ("Slapped by the bluegrass band", 8.5),
    ("Acoustic bass, campfire", 11.5),
    ("Dub siren weather", 6.5),
    ("Tape that stopped twice", 16.0),
    ("Afro groove, two against three", 8.0),
    ("Dusty loop, two bars", 1.0),
    ("One note, all night", 9.5),
    ("Bass that thinks it is a cello", 24.0),
    ("Engine room", 3.0),
];

pub fn all() -> Vec<Preset> {
    let mut all = list();
    all.extend(more());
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

/// Pieces of the effect rack, written short.
type Fx = Vec<(C, f32)>;

fn drive(kind: f32, amount: f32, tone: f32) -> Fx {
    vec![(C::DRIVE, 1.0), (C::DRIVE_KIND, kind), (C::DRIVE_AMOUNT, amount), (C::DRIVE_TONE, tone)]
}

fn tape(amount: f32, tone: f32) -> Fx {
    drive(1.0, amount, tone)
}

fn crush(amount: f32, tone: f32) -> Fx {
    drive(4.0, amount, tone)
}

/// Low, middle and high in dB, where the middle is and where everything below ends.
fn eq(low: f32, mid: f32, at: f32, high: f32, cut: f32) -> Fx {
    vec![(C::EQ, 1.0), (C::EQ_LOW, low), (C::EQ_MID, mid), (C::EQ_FREQ, at), (C::EQ_HIGH, high), (C::EQ_CUT, cut)]
}

fn comp(amount: f32, speed: f32) -> Fx {
    vec![(C::COMP, 1.0), (C::COMP_AMOUNT, amount), (C::COMP_SPEED, speed)]
}

/// 0 room, 1 chamber, 2 hall, 3 plate, 4 church, 5 cave.
fn space(kind: f32, mix: f32, decay: f32, tone: f32) -> Fx {
    vec![(C::REVERB, 1.0), (C::REVERB_KIND, kind), (C::REVERB_MIX, mix), (C::REVERB_DECAY, decay), (C::REVERB_TONE, tone)]
}

/// Kind 0 clean, 1 tape, 2 ping-pong, 3 dub. Time 5 quarter, 7 eighth, 8 dotted eighth, 9 eighth triplet, 10 sixteenth.
fn echo(kind: f32, time: f32, back: f32, mix: f32, tone: f32) -> Fx {
    vec![(C::DELAY, 1.0), (C::DELAY_KIND, kind), (C::DELAY_SYNC, time), (C::DELAY_BACK, back), (C::DELAY_MIX, mix), (C::DELAY_TONE, tone)]
}

/// 0 chorus, 1 ensemble, 2 flanger, 3 detune.
fn chorus(kind: f32, rate: f32, depth: f32, mix: f32) -> Fx {
    vec![(C::CHORUS, 1.0), (C::CHORUS_KIND, kind), (C::CHORUS_RATE, rate), (C::CHORUS_DEPTH, depth), (C::CHORUS_MIX, mix)]
}

fn phaser(rate: f32, depth: f32, back: f32, mix: f32) -> Fx {
    vec![(C::PHASER, 1.0), (C::PHASER_RATE, rate), (C::PHASER_DEPTH, depth), (C::PHASER_BACK, back), (C::PHASER_MIX, mix)]
}

/// In time with the song. 0 left and right, 1 loudness, 2 filter.
fn pulse(kind: f32, time: f32, depth: f32) -> Fx {
    vec![(C::TREM, 1.0), (C::TREM_KIND, kind), (C::TREM_SYNC, time), (C::TREM_DEPTH, depth)]
}

/// The same at a speed of its own.
fn sway(kind: f32, rate: f32, depth: f32) -> Fx {
    vec![(C::TREM, 1.0), (C::TREM_KIND, kind), (C::TREM_RATE, rate), (C::TREM_DEPTH, depth)]
}

/// A slow oscillator that follows the song. Shape 0 sine, 1 triangle, 2 rise, 3 fall, 4 square, 5 random, 6 drift.
fn lfo(time: f32, shape: f32) -> Fx {
    vec![(C::LFO1_SYNC, time), (C::LFO1_SHAPE, shape)]
}

/// Sounds for beats, songs and films of today.
fn more() -> Vec<Preset> {
    let own = super::DEFS.len();
    let s = |bank: &str, name: &str, set: &[(P, f32)], rack: &[Fx]| {
        // On all of these macro 1 opens the touch filter, macro 2 adds the octave below and macro 3 drives the amp.
        Preset::new(bank, name)
            .with(set)
            .fx(own, &rack.concat())
            .moved(own, 3, 10, FOLLOW, 0.8)
            .moved(own, 4, 11, OCT_ONE, 0.7)
            .moved(own, 5, 12, GAIN, 0.5)
    };
    let (res, trap, club) = ("Resonant plucks", "Trap and drill", "House, garage and breaks");
    let (fingers, pick, slap, free) = ("Fingers", "Pick", "Slap and pop", "Without frets");
    let (wood, old, play, deep) = ("Upright and acoustic", "Old records", "Plays lines", "Pedals and synthesis");
    // The filter that opens with the touch: how far, how sharp, how much of it.
    let touch = |much: f32, range: f32, sharp: f32| [(FOLLOW, much), (FOLLOW_RANGE, range), (FOLLOW_SHARP, sharp), (DI, 1.0)];
    let with = |a: &[(P, f32)], b: &[(P, f32)]| -> Vec<(P, f32)> { a.iter().chain(b).copied().collect() };
    vec![
        // ---- resonant plucks ----
        s(
            res,
            "Resonant pluck",
            &with(&touch(1.0, 4.5, 0.85), &[(BASS, 4.0), PICK, (PALM, 0.3), (FOLLOW_TOUCH, 0.7), (OCT_ONE, 0.3)]),
            &[comp(0.6, 0.8), drive(0.0, 0.3, 0.7)],
        ),
        s(
            res,
            "Rubber band, short",
            &with(&touch(1.0, 3.6, 0.9), &[(BASS, 0.0), FLATS, (PALM, 0.75), (FOLLOW_TOUCH, 0.6), (RELEASE, 0.03), (TONE, 0.6)]),
            &[comp(0.8, 0.9)],
        ),
        s(
            res,
            "Squelch from a small box",
            &with(
                &touch(1.0, 5.0, 1.0),
                &[(BASS, 11.0), PICK, STEEL, (PALM, 0.4), (FOLLOW_TOUCH, 0.85), (LEGATO, 2.0), (REACH, 12.0), (GLIDE, 0.06)],
            ),
            &[drive(0.0, 0.55, 0.65), comp(0.6, 0.8)],
        ),
        s(
            res,
            "Two octaves of synthesizer",
            &with(&touch(0.9, 4.0, 0.7), &[(BASS, 4.0), PICK, (PALM, 0.5), (OCT_ONE, 0.8), (OCT_TWO, 0.4), (FOLLOW_TOUCH, 0.6)]),
            &[comp(0.7, 0.8), chorus(3.0, 0.5, 0.3, 0.4)],
        ),
        s(
            res,
            "Resonance turned over",
            &with(&touch(1.0, -4.0, 0.95), &[(BASS, 5.0), PICK, (PALM, 0.2), (FOLLOW_TOUCH, 0.7), (BRIGHT, 0.3)]),
            &[drive(0.0, 0.4, 0.75), comp(0.5, 0.7)],
        ),
        s(
            res,
            "Pluck with a hole in it",
            &with(&touch(1.0, 4.4, 0.8), &[(BASS, 2.0), PICK, (COIL1, 13.0), (PALM, 0.35), (OCT_UP, 0.5)]),
            &[phaser(0.3, 0.6, 0.6, 0.5), comp(0.6, 0.8)],
        ),
        s(
            res,
            "Reso bass, four to the bar",
            &with(&touch(1.0, 3.0, 0.9), &[(BASS, 4.0), PICK, (PALM, 0.15), (OCT_ONE, 0.5), (RELEASE, 0.2)]),
            &[lfo(5.0, 3.0), drive(0.0, 0.45, 0.6), comp(0.6, 0.6)],
        )
        .moved(own, 0, 1, FOLLOW_RANGE, 0.25),
        s(
            res,
            "Steps in the filter",
            &with(&touch(1.0, 1.0, 0.95), &[(BASS, 11.0), PICK, STEEL, (PALM, 0.1), (OCT_ONE, 0.4), (RELEASE, 0.2)]),
            &[lfo(10.0, 5.0), drive(0.0, 0.4, 0.7), comp(0.7, 0.8)],
        )
        .moved(own, 0, 1, FOLLOW_RANGE, 0.45),
        s(
            res,
            "Soft pluck, round corner",
            &with(&touch(0.8, 2.4, 0.35), &[(BASS, 0.0), FLATS, THUMB, (PALM, 0.45), (OCT_ONE, 0.4), (TONE, 0.5)]),
            &[comp(0.6, 0.6)],
        ),
        s(
            res,
            "Glass pluck, high strings",
            &with(&touch(1.0, 4.0, 0.7), &[(BASS, 11.0), (TUNING, 10.0), PICK, STEEL, (PALM, 0.3), (EDGE, 0.5), (RELEASE, 0.04)]),
            &[comp(0.7, 0.9), echo(2.0, 8.0, 0.35, 0.2, 0.5)],
        ),
        s(
            res,
            "Pluck through a crusher",
            &with(&touch(1.0, 3.8, 0.75), &[(BASS, 4.0), PICK, (PALM, 0.5), (OCT_ONE, 0.5)]),
            &[crush(0.5, 0.7), comp(0.6, 0.8)],
        ),
        s(
            res,
            "Metal pluck, folded",
            &with(&touch(0.6, 4.2, 0.6), &[(BASS, 11.0), PICK, STEEL, (PALM, 0.4), (PLACE, 0.8)]),
            &[drive(3.0, 0.6, 0.65), comp(0.7, 0.9)],
        ),
        s(
            res,
            "Wide pluck for the drop",
            &with(&touch(1.0, 4.2, 0.65), &[(BASS, 5.0), PICK, (PALM, 0.4), (OCT_ONE, 0.6), (OCT_UP, 0.5)]),
            &[drive(0.0, 0.4, 0.75), chorus(1.0, 0.5, 0.7, 0.6), space(3.0, 0.14, 1.0, 0.6), comp(0.7, 0.8)],
        ),
        s(
            res,
            "Acid line",
            &with(
                &touch(1.0, 3.4, 1.0),
                &[(BASS, 11.0), PICK, STEEL, LINES, line("Electro: acid"), (LEGATO, 2.0), (REACH, 12.0), (GLIDE, 0.05), (ACCENT, 0.9)],
            ),
            &[lfo(1.0, 0.0), drive(0.0, 0.6, 0.7), comp(0.6, 0.8)],
        )
        .moved(own, 0, 1, FOLLOW_RANGE, 0.2),
        // ---- trap and drill ----
        s(
            trap,
            "Sub with a finger on it",
            &[
                (BASS, 14.0),
                (EDGE, -1.0),
                (OCT_ONE, 1.0),
                (OCT_TWO, 0.3),
                (TONE, 0.1),
                (DI, 1.0),
                (RELEASE, 0.5),
                (SCRATCH, 0.0),
                (CLANK, 0.0),
            ],
            &[comp(0.5, 0.4), drive(0.0, 0.3, 0.25)],
        ),
        s(
            trap,
            "Drill slides, two octaves",
            &[
                (BASS, 14.0),
                (LEGATO, 2.0),
                (REACH, 12.0),
                (GLIDE, 0.14),
                (OCT_ONE, 1.0),
                (TONE, 0.25),
                (DI, 1.0),
                (RELEASE, 0.35),
                (CLANK, 0.0),
            ],
            &[drive(0.0, 0.6, 0.35), comp(0.7, 0.6), eq(3.0, 0.0, 900.0, -6.0, 24.0)],
        ),
        s(
            trap,
            "Low and distorted",
            &[(BASS, 3.0), (OCT_ONE, 0.9), (TONE, 0.5), (DI, 0.7), (AMP, 4.0), (GAIN, 0.8), (CAB, 6.0), (PALM, 0.1)],
            &[drive(2.0, 0.4, 0.4), comp(0.6, 0.6)],
        ),
        s(
            trap,
            "Short thump, no tail",
            &[(BASS, 7.0), FLATS, THUMB, (PALM, 1.0), (OCT_ONE, 0.8), (DI, 1.0), (TONE, 0.3), (RELEASE, 0.02)],
            &[comp(0.9, 0.95), drive(0.0, 0.5, 0.4)],
        ),
        s(
            trap,
            "Plugg bass, soft and round",
            &[(BASS, 16.0), THUMB, (EDGE, -0.6), (OCT_ONE, 0.7), (OCT_UP, 0.2), (TONE, 0.35), (DI, 1.0), (RELEASE, 0.25)],
            &[chorus(0.0, 0.6, 0.4, 0.35), space(1.0, 0.1, 0.8, 0.4), comp(0.5, 0.5)],
        ),
        // ---- club ----
        s(
            club,
            "Garage bass, off the beat",
            &with(&touch(0.6, 2.6, 0.5), &[(BASS, 0.0), LINES, line("Electro: off the beat"), (PALM, 0.4), (OCT_ONE, 0.7), (LENGTH, 0.5)]),
            &[comp(0.7, 0.8)],
        ),
        s(
            club,
            "Organ bass on strings",
            &[
                (BASS, 15.0),
                (PALM, 0.3),
                (OCT_ONE, 0.6),
                (OCT_UP, 0.8),
                (EDGE, -1.0),
                (DI, 1.0),
                (TONE, 0.4),
                (CLANK, 0.0),
                (RELEASE, 0.03),
            ],
            &[comp(0.9, 0.9), drive(0.0, 0.35, 0.5)],
        ),
        s(
            club,
            "Deep house, fingers",
            &[(BASS, 1.0), FLATS, LINES, line("House: deep"), (OCT_ONE, 0.4), (TONE, 0.4), (DI, 0.9), (PALM, 0.3)],
            &[comp(0.7, 0.6), chorus(3.0, 0.5, 0.2, 0.3)],
        ),
        s(
            club,
            "Reese from two basses",
            &[(BASS, 4.0), (OCT_ONE, 0.7), (OCT_UP, 0.3), (DI, 1.0), (TONE, 0.55), (RELEASE, 0.4)],
            &[chorus(3.0, 0.5, 1.0, 1.0), phaser(0.35, 0.8, 0.7, 0.8), drive(0.0, 0.55, 0.45), comp(0.7, 0.6)],
        ),
        s(
            club,
            "Rolling breaks",
            &[(BASS, 0.0), LINES, line("Drum and bass: rolling"), (OCT_ONE, 0.8), (TONE, 0.4), (DI, 0.8), (GAIN, 0.6), (LENGTH, 0.8)],
            &[drive(0.0, 0.5, 0.4), comp(0.8, 0.8)],
        ),
        s(
            club,
            "Wobble in triplets",
            &with(&touch(1.0, 0.5, 0.8), &[(BASS, 4.0), (OCT_ONE, 0.8), (RELEASE, 0.4)]),
            &[lfo(9.0, 0.0), drive(0.0, 0.65, 0.6), comp(0.8, 0.5)],
        )
        .moved(own, 0, 1, FOLLOW_RANGE, 0.4),
        s(
            club,
            "Donk",
            &[(BASS, 11.0), PICK, STEEL, (PALM, 0.85), (PLACE, 1.0), (OCT_UP, 0.7), (DI, 1.0), (RELEASE, 0.02), (BRIGHT, 0.4)],
            &[eq(-2.0, 10.0, 750.0, -4.0, 60.0), comp(0.9, 0.95), drive(0.0, 0.4, 0.6)],
        ),
        s(
            club,
            "Disco octaves, polished",
            &[(BASS, 5.0), LINES, line("Disco: octaves"), PICK, (PALM, 0.15), (DI, 0.9), (PRE_BASS, 4.0), (PRE_TREBLE, 4.0)],
            &[comp(0.8, 0.8), eq(2.0, -3.0, 400.0, 4.0, 40.0)],
        ),
        // ---- fingers ----
        s(
            fingers,
            "Neo soul, behind the beat",
            &[(BASS, 1.0), FLATS, (PLACE, -0.6), (PALM, 0.2), (TONE, 0.45), (DI, 0.6), (AMP, 1.0), (LEGATO, 1.0), (REACH, 5.0)],
            &[comp(0.5, 0.5)],
        ),
        s(
            fingers,
            "Bright fingers at the bridge",
            &[(BASS, 1.0), STEEL, (PLACE, 1.0), (EDGE, 0.4), (LEVEL1, 0.1), (PRE_MID, 4.0), (PRE_AT, 900.0), (DI, 0.7), (AMP, 3.0)],
            &[],
        ),
        s(
            fingers,
            "Fingers through a turning filter",
            &[(BASS, 0.0), (DI, 0.7), (TONE, 0.8)],
            &[phaser(0.5, 0.8, 0.5, 0.8), comp(0.5, 0.6)],
        ),
        // ---- pick ----
        s(
            pick,
            "Muted pick, spaghetti western",
            &[(BASS, 9.0), PICK, FLATS, (PALM, 0.8), (AMP, 1.0), (GAIN, 0.5), (DI, 0.2)],
            &[space(3.0, 0.24, 1.8, 0.5), sway(1.0, 6.0, 0.3)],
        ),
        s(
            pick,
            "Grit for a chorus",
            &[(BASS, 0.0), PICK, STEEL, (AMP, 4.0), (GAIN, 0.85), (DI, 0.35), (TREBLE, 0.7), (CAB, 0.0), (PLACE, 0.4)],
            &[comp(0.5, 0.6)],
        ),
        s(
            pick,
            "Chorus pick, cold wave",
            &[(BASS, 0.0), PICK, STEEL, (PLACE, 0.6), (DI, 0.9), (PRE_TREBLE, 5.0), (PRE_BASS, -3.0)],
            &[chorus(0.0, 0.7, 0.9, 0.9), echo(1.0, 7.0, 0.3, 0.16, 0.5), space(3.0, 0.18, 1.8, 0.6)],
        ),
        // ---- slap ----
        s(
            slap,
            "Slap into the filter",
            &with(&touch(0.9, 4.0, 0.7), &[(BASS, 5.0), SLAP, STEEL, (POP, 2.0), (FOLLOW_TOUCH, 0.7)]),
            &[comp(0.8, 0.9)],
        ),
        s(
            slap,
            "Slap line, machine tight",
            &[
                (BASS, 4.0),
                SLAP,
                STEEL,
                LINES,
                line("Slap: machine"),
                (HUMAN, 0.0),
                (DI, 0.9),
                (PRE_BASS, 5.0),
                (PRE_MID, -6.0),
                (PRE_TREBLE, 5.0),
            ],
            &[comp(0.9, 0.9)],
        ),
        // ---- without frets ----
        s(
            free,
            "Fretless, long slides and chorus",
            &[(BASS, 16.0), (LEGATO, 2.0), (REACH, 12.0), (GLIDE, 0.22), (MWAH, 0.9), (VIB_SELF, 0.5), (DI, 0.9), (PLACE, 0.4)],
            &[comp(0.8, 0.5), chorus(1.0, 0.4, 0.7, 0.6), echo(1.0, 5.0, 0.3, 0.16, 0.4), space(2.0, 0.24, 2.6, 0.5)],
        ),
        s(
            free,
            "Fretless and dry thumb",
            &[(BASS, 15.0), THUMB, (PALM, 0.5), (MWAH, 0.6), (TONE, 0.3), (AMP, 1.0), (DI, 0.2), (VIB_SELF, 0.2)],
            &[drive(0.0, 0.3, 0.5)],
        ),
        // ---- upright ----
        s(
            wood,
            "Upright, sampled for hip hop",
            &[(BASS, 20.0), (PLACE, -0.4), (PALM, 0.2), (MIC, 0.0)],
            &[eq(4.0, 2.0, 700.0, -14.0, 45.0), crush(0.38, 0.4), comp(0.8, 0.7)],
        ),
        s(
            wood,
            "Upright walks alone",
            &[(BASS, 19.0), LINES, line("Jazz: walking with skips"), (ROOM, 0.4), (ROOM_SIZE, 0.4), (HUMAN, 0.6), (VIB_SELF, 0.2)],
            &[],
        ),
        s(
            wood,
            "Slapped by the bluegrass band",
            &[(BASS, 20.0), SLAP, LINES, line("Bluegrass"), (CLANK, 1.0), (ACTION, 0.0), (ROOM, 0.25)],
            &[comp(0.6, 0.8)],
        ),
        s(
            wood,
            "Acoustic bass, campfire",
            &[(BASS, 17.0), PICK, (PLACE, -0.3), (ROOM, 0.35), (ROOM_SIZE, 0.2), (RELEASE, 0.2)],
            &[drive(1.0, 0.3, 0.6)],
        ),
        // ---- old records ----
        s(
            old,
            "Dub siren weather",
            &[(BASS, 0.0), FLATS, LINES, line("Reggae: stepper"), (TONE, 0.1), (PALM, 0.4), (PRE_BASS, 8.0), (CAB, 6.0), (DI, 0.2)],
            &[echo(3.0, 8.0, 0.6, 0.3, 0.2), comp(0.7, 0.5)],
        ),
        s(
            old,
            "Tape that stopped twice",
            &[(BASS, 8.0), FLATS, (PALM, 0.5), (AGE, 0.9), (AMP, 1.0), (GAIN, 0.45)],
            &[tape(0.6, 0.35), chorus(0.0, 0.45, 0.8, 0.8), eq(3.0, 0.0, 900.0, -12.0, 50.0)],
        ),
        // ---- lines ----
        s(
            play,
            "Afro groove, two against three",
            &[(BASS, 1.0), LINES, line("Afro: two against three"), (PALM, 0.35), (DI, 0.8), (OCT_ONE, 0.2), (TONE, 0.6)],
            &[comp(0.7, 0.8), eq(3.0, 0.0, 900.0, 1.0, 35.0)],
        ),
        s(
            play,
            "Dusty loop, two bars",
            &[(BASS, 0.0), FLATS, LINES, line("Hip hop: dusty"), (PALM, 0.3), (SWING, 0.3), (AMP, 1.0)],
            &[crush(0.42, 0.42), eq(4.0, 0.0, 900.0, -10.0, 40.0), comp(0.7, 0.5)],
        ),
        s(
            play,
            "One note, all night",
            &with(&touch(0.8, 1.6, 0.6), &[(BASS, 4.0), PICK, LINES, line("Techno: one note"), (PALM, 0.5), (HUMAN, 0.0)]),
            &[lfo(1.0, 1.0), drive(0.0, 0.5, 0.6), comp(0.7, 0.8)],
        )
        .moved(own, 0, 1, FOLLOW_RANGE, 0.25),
        s(
            play,
            "Nine beats from the Balkans",
            &[(BASS, 9.0), PICK, LINES, line("Balkan: nine"), (PALM, 0.2), (AMP, 0.0), (DI, 0.5), (TREBLE, 0.6)],
            &[],
        ),
        // ---- pedals ----
        s(
            deep,
            "Bass that thinks it is a cello",
            &[
                (BASS, 14.0),
                (EDGE, -0.5),
                (VIB_SELF, 0.8),
                (LEGATO, 2.0),
                (REACH, 7.0),
                (GLIDE, 0.12),
                (SCRATCH, 0.0),
                (RELEASE, 0.6),
                (DI, 1.0),
                (TONE, 0.45),
                (OCT_UP, 0.25),
            ],
            &[lfo(4.0, 2.0), tape(0.5, 0.45), comp(0.9, 0.3), space(2.0, 0.35, 3.6, 0.4)],
        )
        .moved(own, 0, 1, LEVEL, 0.2),
        s(
            deep,
            "Engine room",
            &[(BASS, 21.0), (TUNING, 7.0), (OCT_ONE, 1.0), (OCT_TWO, 0.8), (AMP, 4.0), (GAIN, 1.0), (DI, 0.3), (RELEASE, 1.0)],
            &[pulse(2.0, 7.0, 0.8), drive(2.0, 0.5, 0.35), space(5.0, 0.2, 4.0, 0.2)],
        ),
    ]
}
