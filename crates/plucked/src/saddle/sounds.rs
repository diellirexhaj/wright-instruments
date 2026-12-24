//! The built-in sounds of Woodwright.

use super::P::{self, *};
use super::bodies::{KINDS, PICKUPS};
use wright_core::Preset;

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
