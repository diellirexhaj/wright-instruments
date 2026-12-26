//! The built-in sounds of Woodwright.

use super::P::{self, *};
use super::bodies::{KINDS, PICKUPS};
use wright_core::Preset;
use wright_core::common::C;

/// Corrections in dB that bring every sound to the loudness of what goes in, measured with the bench.
const LEVELS: &[(&str, f32)] = &[
    ("Dreadnought in the studio", 1.5),
    ("Fingers on rosewood", 6.0),
    ("Jumbo that strums", 6.5),
    ("Old small parlour", 2.0),
    ("Mahogany and voice", 4.5),
    ("Modern, cut away", 4.0),
    ("Twelve frets by the fire", 0.0),
    ("Low baritone", 0.5),
    ("Swing with an oval hole", 2.5),
    ("Steel cone and slide", 7.5),
    ("Archtop next to the drums", 5.0),
    ("Concert guitar, cedar", 2.0),
    ("Concert guitar in the hall", 2.5),
    ("Flamenco, close and dry", 2.5),
    ("Bossa on a stool", 4.0),
    ("Ukulele without the box", 5.0),
    ("Mandolin on one microphone", 6.5),
    ("Violin, no longer thin", 8.0),
    ("Viola in the section", 4.5),
    ("Cello, warm", 5.5),
    ("Double bass, plucked", 4.0),
    ("Acoustic bass guitar", 3.0),
    ("Banjo off its bridge", 5.5),
    ("Oud and bouzouki", 8.0),
    ("Loud stage, safe", 4.5),
    ("Next to the monitors", 5.5),
    ("Cuts through a band", 4.5),
    ("Alone in a small café", 6.5),
    ("My own microphone", 0.5),
    ("Two players, left and right", 5.5),
    ("Twelve strings from six", 3.0),
    ("Only less quack", 1.5),
    ("From the magnet to the air", 2.0),
    ("Church, late in the evening", 4.0),
    ("Slide on the lap", 4.0),
    ("Carbon in the rain", 6.0),
    ("Lute by candlelight", 3.5),
    ("Sitar, plugged in", 6.5),
    ("Harp with a glued pickup", 5.5),
    ("Thin body made deep", 3.5),
    ("Guitar loop, dark and small", 5.0),
    ("Trap nylon, wide and wet", 2.5),
    ("Guitar for house, thin and quick", 4.5),
    ("Old sample, wooden box", 4.0),
    ("Strums that breathe with the bar", 7.5),
    ("Slope shoulders, round and dark", 2.0),
    ("Jumbo in rosewood, two microphones", 2.5),
    ("Travel guitar grows up", 2.0),
    ("Close enough to hear the wood", 4.0),
    ("Half as large as usual", 2.5),
    ("Lullaby, one lamp on", 4.0),
    ("Flamenco in a stone yard", 5.0),
    ("Tenor ukulele, soft thumb", 4.5),
    ("Baritone ukulele, two players", 4.0),
    ("Octave mandolin in the pub", 5.0),
    ("Bouzouki by an open window", 2.5),
    ("Oud, deep belly", 1.0),
    ("Violin on a small stage", 10.0),
    ("Cello in the chapel", 7.0),
    ("Double bass, gut and growl", 3.0),
    ("Festival at noon", 3.0),
    ("One guitar fills the room", 3.5),
    ("Pickup only, repaired", 4.0),
    ("High strings for a chorus", 6.0),
    ("Pressed flat, fifties radio", 1.5),
    ("Four players in a hall", 1.5),
    ("Any string in a banjo", 1.5),
    ("Strings in a tin cone", 11.0),
    ("Body made of ice", 3.0),
    ("A box as large as a door", -5.5),
    ("Wood that opens and closes", 7.0),
    ("Heard through the floor", 4.0),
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

fn wood(name: &str) -> (P, f32) {
    (BODY, KINDS.iter().position(|k| k.name == name).unwrap_or_else(|| panic!("there is no {name}")) as f32)
}

fn pickup(name: &str) -> (P, f32) {
    (PICKUP, PICKUPS.iter().position(|k| k.0 == name).unwrap_or_else(|| panic!("there is no {name}")) as f32)
}

fn list() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let (steel, nylon, others, stage, studio) = ("Steel strings", "Nylon strings", "Other instruments", "On stage", "Studio and more");
    vec![
        s(steel, "Dreadnought in the studio", &[wood("Dreadnought, spruce"), (ROOM, 0.15)]),
        s(
            steel,
            "Fingers on rosewood",
            &[wood("Orchestra size"), (MIC, 0.0), (DISTANCE, 0.55), (MIC_WIDTH, 0.7), (HIGHS, 1.5), (ROOM, 0.18), (PRESS, 0.15)],
        ),
        s(steel, "Jumbo that strums", &[wood("Jumbo, maple"), (SOFT, 0.35), (MIC, 2.0), (LOWS, -2.0), (PRESS, 0.3)]),
        s(steel, "Old small parlour", &[wood("Parlour"), (BRIGHT, -0.2), (DISTANCE, 0.25), (ROOM_KIND, 0.0), (ROOM, 0.2)]),
        s(steel, "Mahogany and voice", &[wood("Dreadnought, mahogany"), (MIDS, -2.0), (MIDS_AT, 420.0), (PRESS, 0.2)]),
        s(
            steel,
            "Modern, cut away",
            &[wood("Grand auditorium"), (AIR, 3.0), (MIC, 5.0), (MIC_WIDTH, 0.9), (PRESS, 0.25), (ROOM, 0.2), (ROOM_KIND, 2.0)],
        ),
        s(
            steel,
            "Twelve frets by the fire",
            &[wood("Twelve frets, small"), (DISTANCE, 0.3), (HIGHS, -1.5), (ROOM_KIND, 0.0), (ROOM, 0.25)],
        ),
        s(steel, "Low baritone", &[wood("Baritone"), (LOW_CUT, 32.0), (RING, 1.3), (MIC, 1.0)]),
        s(steel, "Swing with an oval hole", &[wood("Oval hole, swing"), (SOFT, 0.0), (QUACK, 0.35), (DISTANCE, 0.3)]),
        s(steel, "Steel cone and slide", &[wood("Resonator"), (MIC, 1.0), (DISTANCE, 0.3), (BLEND, 0.65), (ROOM, 0.2)]),
        s(
            steel,
            "Archtop next to the drums",
            &[wood("Archtop"), pickup("Magnet in the hole"), (DISTANCE, 0.35), (HIGHS, -2.0), (PRESS, 0.25)],
        ),
        s(
            steel,
            "Blues from 1930",
            &[wood("Ladder braced, 1930"), (MIC, 1.0), (DISTANCE, 0.25), (AIR, -6.0), (LOW_CUT, 90.0), (ROOM_KIND, 0.0), (ROOM, 0.25)],
        ),
        s(
            steel,
            "Slide on the lap",
            &[wood("On the lap, koa"), (SOFT, 0.3), (QUACK, 0.6), (DISTANCE, 0.35), (ROOM_KIND, 2.0), (ROOM, 0.28)],
        ),
        s(
            steel,
            "Harp guitar, both hands",
            &[wood("Harp guitar"), (LOW_CUT, 28.0), (MIC, 5.0), (MIC_WIDTH, 1.0), (DISTANCE, 0.5), (ROOM_KIND, 2.0), (ROOM, 0.25)],
        ),
        s(steel, "Carbon in the rain", &[wood("Carbon"), (MIC, 5.0), (MIC_WIDTH, 0.8), (HIGHS, -1.0), (PRESS, 0.2), (ROOM, 0.2)]),
        s(nylon, "Concert guitar, cedar", &[wood("Concert guitar, cedar"), (QUACK, 0.6), (ROOM_KIND, 2.0), (ROOM, 0.25), (DISTANCE, 0.5)]),
        s(
            nylon,
            "Concert guitar in the hall",
            &[wood("Concert guitar, spruce"), (QUACK, 0.6), (MIC, 4.0), (DISTANCE, 0.8), (ROOM_KIND, 3.0), (ROOM, 0.4)],
        ),
        s(
            nylon,
            "Flamenco, close and dry",
            &[wood("Flamenco"), (QUACK, 0.4), (SOFT, 0.0), (MIC, 1.0), (DISTANCE, 0.15), (ROOM_KIND, 0.0), (ROOM, 0.12)],
        ),
        s(nylon, "Bossa on a stool", &[wood("Concert guitar, cedar"), (SOFT, 0.4), (HIGHS, -2.5), (PRESS, 0.3), (ROOM, 0.15)]),
        s(others, "Ukulele without the box", &[wood("Ukulele"), (LOW_CUT, 130.0), (QUACK, 0.65), (ROOM, 0.15)]),
        s(
            others,
            "Mandolin on one microphone",
            &[wood("Mandolin"), (LOW_CUT, 120.0), (QUACK, 0.4), (MIC, 2.0), (ROOM_KIND, 0.0), (ROOM, 0.2)],
        ),
        s(
            others,
            "Violin, no longer thin",
            &[
                wood("Violin"),
                pickup("In the bridge, bowed"),
                (LOW_CUT, 150.0),
                (QUACK, 0.0),
                (SOFT, 0.0),
                (DISTANCE, 0.6),
                (ROOM_KIND, 2.0),
                (ROOM, 0.3),
            ],
        ),
        s(
            others,
            "Viola in the section",
            &[
                wood("Viola"),
                pickup("In the bridge, bowed"),
                (LOW_CUT, 100.0),
                (QUACK, 0.0),
                (SOFT, 0.0),
                (DOUBLE, 0.6),
                (DOUBLE_LOOSE, 0.8),
                (ROOM_KIND, 3.0),
                (ROOM, 0.35),
            ],
        ),
        s(
            others,
            "Cello, warm",
            &[
                wood("Cello"),
                pickup("In the bridge, bowed"),
                (LOW_CUT, 50.0),
                (QUACK, 0.0),
                (SOFT, 0.0),
                (DISTANCE, 0.5),
                (HIGHS, -2.0),
                (ROOM_KIND, 2.0),
                (ROOM, 0.25),
            ],
        ),
        s(
            others,
            "Double bass, plucked",
            &[
                wood("Double bass"),
                pickup("In the bridge, bowed"),
                (LOW_CUT, 32.0),
                (QUACK, 0.7),
                (SOFT, 0.3),
                (DISTANCE, 0.25),
                (PRESS, 0.3),
                (ROOM, 0.1),
            ],
        ),
        s(others, "Acoustic bass guitar", &[wood("Acoustic bass guitar"), (LOW_CUT, 32.0), (QUACK, 0.7), (PRESS, 0.35), (ROOM, 0.08)]),
        s(others, "Banjo off its bridge", &[wood("Banjo"), (LOW_CUT, 110.0), (QUACK, 0.2), (SOFT, 0.1), (ROOM_KIND, 0.0), (ROOM, 0.15)]),
        s(others, "Oud and bouzouki", &[wood("Bouzouki"), (LOW_CUT, 80.0), (QUACK, 0.45), (DISTANCE, 0.35), (ROOM, 0.18)]),
        s(others, "Lute by candlelight", &[wood("Lute"), (QUACK, 0.5), (SOFT, 0.35), (DISTANCE, 0.55), (ROOM_KIND, 2.0), (ROOM, 0.35)]),
        s(others, "Sitar, plugged in", &[wood("Sitar"), (LOW_CUT, 70.0), (QUACK, 0.2), (SOFT, 0.0), (ROOM_KIND, 1.0), (ROOM, 0.22)]),
        s(
            others,
            "Harp with a glued pickup",
            &[
                wood("Harp"),
                pickup("Glued under the top"),
                (LOW_CUT, 30.0),
                (QUACK, 0.0),
                (MIC, 5.0),
                (MIC_WIDTH, 0.9),
                (DISTANCE, 0.7),
                (ROOM_KIND, 3.0),
                (ROOM, 0.35),
            ],
        ),
        s(
            stage,
            "Loud stage, safe",
            &[
                wood("Dreadnought, spruce"),
                (BLEND, 0.45),
                (GUARD, 1.0),
                (LOW_CUT, 90.0),
                (NOTCH_AT, 185.0),
                (NOTCH, -6.0),
                (ROOM, 0.0),
                (PRESS, 0.25),
                (MIC_WIDTH, 0.0),
            ],
        ),
        s(
            stage,
            "Next to the monitors",
            &[
                wood("Grand auditorium"),
                (BLEND, 0.35),
                (GUARD, 1.0),
                (DEEP, -36.0),
                (KEEP, 0.0),
                (LOW_CUT, 110.0),
                (NOTCH_AT, 105.0),
                (NOTCH, -12.0),
                (ROOM, 0.0),
                (MIC_WIDTH, 0.0),
            ],
        ),
        s(
            stage,
            "Cuts through a band",
            &[
                wood("Dreadnought, spruce"),
                (BLEND, 0.5),
                (LOWS, -5.0),
                (MIDS, 2.5),
                (MIDS_AT, 2400.0),
                (PRESS, 0.55),
                (PRESS_TIME, 0.7),
                (GUARD, 2.0),
                (ROOM, 0.0),
                (LOW_CUT, 120.0),
            ],
        ),
        s(
            stage,
            "Alone in a small café",
            &[wood("Orchestra size"), (BLEND, 0.6), (GUARD, 2.0), (ROOM, 0.25), (ROOM_KIND, 2.0), (PRESS, 0.2), (LOW_CUT, 70.0)],
        ),
        s(
            stage,
            "Thin body made deep",
            &[wood("Slope shoulders"), (SIZE, 1.12), (BLEND, 0.65), (LOWS, 2.5), (GUARD, 1.0), (LOW_CUT, 60.0), (ROOM, 0.05), (PRESS, 0.3)],
        ),
        s(studio, "My own microphone", &[(SOURCE, 1.0), (BLEND, 1.0), (ROOM, 0.0), (SOFT, 0.0), (QUACK, 0.25)]),
        s(
            studio,
            "Two players, left and right",
            &[wood("Orchestra size"), (DOUBLE, 0.9), (DOUBLE_LATE, 0.024), (DOUBLE_LOOSE, 0.6), (MIC_WIDTH, 0.8), (ROOM, 0.2)],
        ),
        s(
            studio,
            "Twelve strings from six",
            &[wood("Jumbo, rosewood"), (DOUBLE, 1.0), (DOUBLE_LATE, 0.007), (DOUBLE_LOOSE, 1.0), (AIR, 4.0), (HIGHS, 2.0)],
        ),
        s(studio, "Only less quack", &[(BLEND, 0.0), (QUACK, 0.8), (SOFT, 0.3), (ROOM, 0.0)]),
        s(
            studio,
            "From the magnet to the air",
            &[wood("Dreadnought, spruce"), pickup("Magnet in the hole"), (COLOUR, 1.0), (QUACK, 0.1), (BLEND, 0.85), (AIR, 3.0)],
        ),
        s(
            studio,
            "Church, late in the evening",
            &[wood("Concert guitar, spruce"), (MIC, 4.0), (DISTANCE, 0.9), (ROOM_KIND, 4.0), (ROOM, 0.6), (SOFT, 0.4)],
        ),
    ]
}

/// Sounds for songs, beats and stages of today.
fn more() -> Vec<Preset> {
    let own = super::DEFS.len();
    let s = |bank: &str, name: &str, set: &[(P, f32)]| {
        // On all of these macro 1 adds air, macro 2 the second player and macro 3 the room.
        Preset::new(bank, name).with(set).moved(own, 3, 10, AIR, 0.35).moved(own, 4, 11, DOUBLE, 0.7).moved(own, 5, 12, ROOM, 0.6)
    };
    let (steel, nylon, others, stage, studio) = ("Steel strings", "Nylon strings", "Other instruments", "On stage", "Studio and more");
    let (beats, odd) = ("For beats", "Wrong boxes and far places");
    vec![
        // ---- beats ----
        s(
            beats,
            "Guitar loop, dark and small",
            &[
                wood("Travel guitar"),
                (BRIGHT, -0.8),
                (HIGHS, -9.0),
                (AIR, -12.0),
                (LOWS, -4.0),
                (LOW_CUT, 110.0),
                (PRESS, 0.7),
                (ROOM, 0.0),
            ],
        ),
        s(
            beats,
            "Trap nylon, wide and wet",
            &[
                wood("Concert guitar, cedar"),
                (DOUBLE, 0.8),
                (DOUBLE_LATE, 0.03),
                (HIGHS, -4.0),
                (ROOM_KIND, 3.0),
                (ROOM, 0.7),
                (ROOM_SIZE, 1.6),
                (LOW_CUT, 90.0),
            ],
        ),
        s(
            beats,
            "Guitar for house, thin and quick",
            &[
                wood("Thin, for the stage"),
                (LOW_CUT, 260.0),
                (LOWS, -8.0),
                (HIGHS, 5.0),
                (AIR, 6.0),
                (PRESS, 0.8),
                (PRESS_TIME, 0.1),
                (ROOM, 0.0),
            ],
        ),
        s(
            beats,
            "Old sample, wooden box",
            &[
                wood("Ladder braced, 1930"),
                (MIDS, 8.0),
                (MIDS_AT, 1100.0),
                (HIGHS, -12.0),
                (AIR, -12.0),
                (LOW_CUT, 220.0),
                (PRESS, 0.9),
                (ROOM, 0.2),
                (ROOM_KIND, 0.0),
            ],
        ),
        s(beats, "Strums that breathe with the bar", &[wood("Jumbo, maple"), (PRESS, 0.5), (HIGHS, 2.0), (LOW_CUT, 120.0), (ROOM, 0.2)])
            .fx(own, &[(C::LFO1_SYNC, 5.0), (C::LFO1_SHAPE, 2.0)])
            .moved(own, 0, 1, LEVEL, 0.14),
        // ---- steel ----
        s(
            steel,
            "Slope shoulders, round and dark",
            &[wood("Slope shoulders"), (BRIGHT, -0.4), (LOWS, 2.0), (HIGHS, -3.0), (DISTANCE, 0.2), (MIC, 2.0)],
        ),
        s(
            steel,
            "Jumbo in rosewood, two microphones",
            &[wood("Jumbo, rosewood"), (MIC, 5.0), (MIC_WIDTH, 1.0), (RING, 1.5), (LOWS, 3.0), (AIR, 4.0), (ROOM_KIND, 2.0), (ROOM, 0.15)],
        ),
        s(
            steel,
            "Travel guitar grows up",
            &[wood("Travel guitar"), (SIZE, 1.35), (RING, 1.4), (LOWS, 5.0), (LOW_CUT, 40.0), (DISTANCE, 0.3), (ROOM, 0.18)],
        ),
        s(
            steel,
            "Close enough to hear the wood",
            &[
                wood("Orchestra size"),
                (DISTANCE, 0.0),
                (MIC, 1.0),
                (BLEND, 1.0),
                (RING, 1.7),
                (LOWS, -9.0),
                (MIDS, 10.0),
                (MIDS_AT, 1900.0),
                (AIR, 6.0),
                (ROOM, 0.0),
                (DETAIL, 1.0),
            ],
        ),
        s(
            steel,
            "Half as large as usual",
            &[
                wood("Parlour"),
                (BLEND, 1.0),
                (SIZE, 0.7),
                (RING, 0.35),
                (BRIGHT, 0.7),
                (LOWS, -9.0),
                (LOW_CUT, 160.0),
                (ROOM_KIND, 0.0),
                (ROOM, 0.45),
                (ROOM_SIZE, 0.6),
            ],
        ),
        // ---- nylon ----
        s(
            nylon,
            "Lullaby, one lamp on",
            &[
                wood("Concert guitar, spruce"),
                (HIGHS, -11.0),
                (AIR, -12.0),
                (LOWS, 3.0),
                (SOFT, 0.9),
                (PRESS, 0.9),
                (PRESS_TIME, 0.8),
                (DISTANCE, 0.2),
                (ROOM_KIND, 3.0),
                (ROOM, 0.45),
                (ROOM_SIZE, 0.8),
            ],
        ),
        s(
            nylon,
            "Flamenco in a stone yard",
            &[wood("Flamenco"), (MIC, 4.0), (DISTANCE, 0.7), (RING, 0.5), (HIGHS, 3.0), (ROOM_KIND, 2.0), (ROOM, 0.55), (ROOM_SIZE, 1.8)],
        ),
        // ---- others ----
        s(
            others,
            "Tenor ukulele, soft thumb",
            &[wood("Tenor ukulele"), (SOFT, 0.6), (HIGHS, -4.0), (LOW_CUT, 90.0), (DISTANCE, 0.3), (PRESS, 0.3)],
        ),
        s(
            others,
            "Baritone ukulele, two players",
            &[wood("Baritone ukulele"), (DOUBLE, 0.7), (DOUBLE_LOOSE, 0.8), (MIC_WIDTH, 0.9), (LOW_CUT, 70.0), (ROOM, 0.2)],
        ),
        s(
            others,
            "Octave mandolin in the pub",
            &[wood("Octave mandolin"), (MIDS, 3.0), (MIDS_AT, 900.0), (ROOM_KIND, 0.0), (ROOM, 0.45), (ROOM_SIZE, 1.5)],
        ),
        s(
            others,
            "Bouzouki by an open window",
            &[
                wood("Bouzouki"),
                (MIC, 1.0),
                (DOUBLE, 0.6),
                (DOUBLE_LATE, 0.018),
                (HIGHS, 7.0),
                (AIR, 10.0),
                (LOWS, -11.0),
                (DISTANCE, 0.5),
                (ROOM_KIND, 2.0),
                (ROOM, 0.35),
                (LOW_CUT, 160.0),
            ],
        ),
        s(
            others,
            "Oud, deep belly",
            &[wood("Oud"), (SIZE, 1.3), (LOWS, 4.0), (HIGHS, -4.0), (RING, 1.4), (LOW_CUT, 35.0), (ROOM_KIND, 2.0), (ROOM, 0.25)],
        ),
        s(
            others,
            "Violin on a small stage",
            &[
                wood("Violin"),
                pickup("In the bridge, bowed"),
                (LOW_CUT, 170.0),
                (HIGHS, -3.0),
                (DISTANCE, 0.6),
                (ROOM_KIND, 1.0),
                (ROOM, 0.3),
                (GUARD, 1.0),
            ],
        ),
        s(
            others,
            "Cello in the chapel",
            &[wood("Cello"), pickup("In the bridge, bowed"), (MIC, 4.0), (DISTANCE, 0.9), (ROOM_KIND, 4.0), (ROOM, 0.6), (LOWS, 2.0)],
        ),
        s(
            others,
            "Double bass, gut and growl",
            &[
                wood("Double bass"),
                (LOW_CUT, 28.0),
                (MIDS, 5.0),
                (MIDS_AT, 800.0),
                (PRESS, 0.6),
                (DISTANCE, 0.1),
                (ROOM, 0.08),
                (SIZE, 1.15),
            ],
        ),
        // ---- stage ----
        s(
            stage,
            "Festival at noon",
            &[
                wood("Dreadnought, spruce"),
                (BLEND, 0.5),
                (LOW_CUT, 90.0),
                (LOWS, 5.0),
                (MIDS, -13.0),
                (MIDS_AT, 480.0),
                (HIGHS, 8.0),
                (AIR, 6.0),
                (PRESS, 1.0),
                (PRESS_TIME, 0.1),
                (GUARD, 1.0),
                (DEEP, -24.0),
                (ROOM, 0.0),
            ],
        ),
        s(
            stage,
            "One guitar fills the room",
            &[
                wood("Harp guitar"),
                (DOUBLE, 0.5),
                (DOUBLE_LATE, 0.045),
                (LOWS, 5.0),
                (LOW_CUT, 30.0),
                (PRESS, 0.5),
                (ROOM, 0.3),
                (ROOM_KIND, 3.0),
            ],
        ),
        s(
            stage,
            "Pickup only, repaired",
            &[
                wood("Grand auditorium"),
                (BLEND, 0.1),
                (QUACK, 1.0),
                (SOFT, 1.0),
                (COLOUR, 1.0),
                (LOWS, 5.0),
                (HIGHS, -8.0),
                (PRESS, 0.6),
                (ROOM, 0.05),
            ],
        ),
        // ---- studio ----
        s(
            studio,
            "High strings for a chorus",
            &[
                wood("Twelve frets, small"),
                (LOW_CUT, 300.0),
                (LOWS, -12.0),
                (AIR, 10.0),
                (HIGHS, 5.0),
                (DOUBLE, 0.9),
                (DOUBLE_LATE, 0.012),
                (MIC_WIDTH, 1.0),
            ],
        ),
        s(
            studio,
            "Pressed flat, fifties radio",
            &[
                wood("Archtop"),
                (PRESS, 1.0),
                (PRESS_TIME, 0.8),
                (MIC, 3.0),
                (MIC_WIDTH, 0.0),
                (HIGHS, -8.0),
                (AIR, -12.0),
                (LOWS, -6.0),
                (ROOM_KIND, 1.0),
                (ROOM, 0.35),
            ],
        ),
        s(
            studio,
            "Four players in a hall",
            &[
                wood("Dreadnought, mahogany"),
                (DOUBLE, 1.0),
                (DOUBLE_LATE, 0.055),
                (DOUBLE_LOOSE, 1.0),
                (ROOM_KIND, 3.0),
                (ROOM, 0.45),
                (ROOM_SIZE, 1.3),
            ],
        ),
        // ---- wrong boxes ----
        s(
            odd,
            "Any string in a banjo",
            &[
                wood("Banjo"),
                (BLEND, 1.0),
                (SIZE, 0.7),
                (RING, 0.3),
                (MIDS, 10.0),
                (MIDS_AT, 2600.0),
                (LOWS, -10.0),
                (ROOM, 0.0),
                (PRESS, 0.6),
            ],
        ),
        s(
            odd,
            "Strings in a tin cone",
            &[
                wood("Resonator"),
                (BLEND, 1.0),
                (SIZE, 0.7),
                (RING, 1.8),
                (MIDS, 8.0),
                (MIDS_AT, 1900.0),
                (LOW_CUT, 200.0),
                (ROOM_KIND, 2.0),
                (ROOM, 0.2),
            ],
        ),
        s(
            odd,
            "Body made of ice",
            &[
                wood("Harp"),
                (BLEND, 1.0),
                (RING, 2.0),
                (SIZE, 1.4),
                (AIR, 10.0),
                (LOWS, -6.0),
                (ROOM_KIND, 4.0),
                (ROOM, 0.75),
                (ROOM_SIZE, 2.0),
            ],
        ),
        s(
            odd,
            "A box as large as a door",
            &[
                wood("Double bass"),
                (BLEND, 1.0),
                (SIZE, 1.4),
                (RING, 1.6),
                (LOWS, 6.0),
                (HIGHS, -10.0),
                (LOW_CUT, 20.0),
                (ROOM_KIND, 0.0),
                (ROOM, 0.4),
                (ROOM_SIZE, 2.0),
            ],
        ),
        s(odd, "Wood that opens and closes", &[wood("Sitar"), (BLEND, 0.8), (ROOM, 0.25), (RING, 1.5)])
            .fx(own, &[(C::LFO1_SYNC, 3.0), (C::LFO1_SHAPE, 0.0), (C::LFO2_SYNC, 4.0), (C::LFO2_SHAPE, 1.0)])
            .moved(own, 0, 1, MIDS_AT, 0.45)
            .moved(own, 1, 2, HIGHS, 0.4)
            .with(&[(MIDS, 12.0)]),
        s(
            odd,
            "Heard through the floor",
            &[
                wood("Cello"),
                (BLEND, 0.9),
                (BRIGHT, -1.0),
                (HIGHS, -15.0),
                (AIR, -12.0),
                (LOWS, 8.0),
                (DISTANCE, 1.0),
                (MIC, 4.0),
                (ROOM_KIND, 1.0),
                (ROOM, 0.5),
            ],
        ),
    ]
}
