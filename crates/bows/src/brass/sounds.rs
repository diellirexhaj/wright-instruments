//! The built-in sounds of Brasswright.

use super::P::{self, *};
use super::STEPS;
use wright_core::Preset;
use wright_core::common::C;

/// The pattern as it is before anyone draws one: 1 short, 2 stab, 3 long, 4 accent, 5 fall.
pub const RIFF: [f32; STEPS] = [4.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 5.0, 0.0, 0.0, 0.0];

pub fn all() -> Vec<Preset> {
    let mut all = list();
    for p in &mut all {
        p.arrays.entry("riff".into()).or_insert_with(|| RIFF.to_vec());
        if let Some((_, level)) = LEVELS.iter().find(|l| l.0 == p.name) {
            p.values.push((LEVEL as usize, *level));
        }
    }
    all
}

/// What brings each sound to the same loudness, measured with `bench-bows levels`.
const LEVELS: &[(&str, f32)] = &[
    ("Trumpet", 8.7),
    ("Trombone", 4.3),
    ("French horn", 4.3),
    ("Flugelhorn, late", 8.8),
    ("Tuba", 0.7),
    ("Euphonium", 2.0),
    ("Piccolo trumpet", 8.4),
    ("Cornet on the bandstand", 8.9),
    ("Lead trumpet", 5.2),
    ("Lyrical trombone", 6.2),
    ("Growling trombone", -4.3),
    ("Alphorn across the valley", 5.0),
    ("Wagner tuba", 3.2),
    ("Trumpet on the wheel", 8.5),
    ("Midnight harmon", 8.7),
    ("Straight mute", 6.2),
    ("Cup mute", 8.4),
    ("Wah wah trumpet", 1.8),
    ("Plunger talk", -3.7),
    ("Wheel moves the plunger", 7.9),
    ("Bucket trombones", 3.8),
    ("Stopped horn", 0.5),
    ("Muted trumpets, close", 5.2),
    ("Big band", 0.6),
    ("Orchestra brass", 3.5),
    ("Six horns in the forest", -1.1),
    ("Brass quintet", 3.1),
    ("Trumpets together", 4.1),
    ("Trombones together", -2.0),
    ("Soft chorale", 11.0),
    ("Low brass", -5.5),
    ("Fanfare", 4.3),
    ("Village band", 3.8),
    ("Stabs", -0.7),
    ("Falls", -0.6),
    ("Doits", 0.4),
    ("Soft to loud", 1.7),
    ("Shakes", -1.4),
    ("Rips up", -3.9),
    ("Three horns and a groove", 1.0),
    ("Hits from the last row", 3.5),
    ("Funk line", -2.7),
    ("Soul answers", 0.0),
    ("Swinging eighths", -2.0),
    ("Marching", 0.8),
    ("Slow brass clouds", 3.0),
    ("Brass of the giants", -9.0),
    ("Trumpet through a radio", 6.0),
    ("Dub trombone", 2.7),
    ("Flutter in the fog", 11.6),
    ("Hand in tempo", -7.0),
];

fn list() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(super::DEFS.len(), set);
    let hall = |p: Preset, mix: f32, decay: f32| {
        p.fx(super::DEFS.len(), &[(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_DECAY, decay), (C::REVERB_MIX, mix)])
    };
    let plate = |p: Preset, mix: f32| {
        p.fx(super::DEFS.len(), &[(C::REVERB, 1.0), (C::REVERB_KIND, 3.0), (C::REVERB_DECAY, 1.4), (C::REVERB_MIX, mix)])
    };
    let riff = |p: Preset, steps: [f32; STEPS]| p.array("riff", steps.to_vec());
    let solo = "Solo";
    let muted = "With mutes";
    let section = "Sections";
    let hits = "Stabs and falls";
    let pattern = "Patterns";
    let odd = "Odd and new";
    vec![
        hall(s(solo, "Trumpet", &[]), 0.14, 2.2),
        hall(s(solo, "Trombone", &[(KIND, 4.0)]), 0.13, 2.1),
        hall(s(solo, "French horn", &[(KIND, 7.0), (DISTANCE, 0.45), (ROOM, 0.35)]), 0.18, 2.6),
        plate(s(solo, "Flugelhorn, late", &[(KIND, 3.0), (GLIDE, 0.2), (DYNAMICS, 0.45), (AIR, 1.5)]), 0.18),
        hall(s(solo, "Tuba", &[(KIND, 10.0)]), 0.10, 1.8),
        hall(s(solo, "Euphonium", &[(KIND, 9.0), (FEELING, 0.75)]), 0.15, 2.3),
        hall(s(solo, "Piccolo trumpet", &[(KIND, 1.0), (DYNAMICS, 0.6)]), 0.18, 2.6),
        hall(s(solo, "Cornet on the bandstand", &[(KIND, 2.0), (VIBRATO, 1.5), (VIB_DELAY, 0.15)]), 0.14, 2.0),
        plate(
            s(solo, "Lead trumpet", &[(TONGUE, 2.0), (DYNAMICS, 0.85), (BRASSY, 0.35), (SHAKE_RATE, 6.2), (ATTACK, 0.7), (DISTANCE, 0.1)]),
            0.13,
        ),
        hall(s(solo, "Lyrical trombone", &[(KIND, 4.0), (GLIDE, 0.35), (VIBRATO, 1.3), (FEELING, 0.9), (DYNAMICS, 0.45)]), 0.18, 2.6),
        plate(s(solo, "Growling trombone", &[(KIND, 4.0), (GROWL, 0.65), (START, 1.0), (DYNAMICS, 0.75), (MUTE_, 5.0)]), 0.11),
        hall(
            s(solo, "Alphorn across the valley", &[(KIND, 11.0), (SLUR, 3.0), (DISTANCE, 0.8), (ROOM, 0.5), (ROOM_SIZE, 0.95)]),
            0.30,
            4.5,
        ),
        hall(s(solo, "Wagner tuba", &[(KIND, 8.0), (DYNAMICS, 0.5)]), 0.20, 2.8),
        plate(s(solo, "Trumpet on the wheel", &[(FROM_, 2.0), (WHEEL, 0.0)]), 0.14),
        plate(
            s(
                muted,
                "Midnight harmon",
                &[(MUTE_, 3.0), (HAND, 0.0), (DYNAMICS, 0.40), (GLIDE, 0.18), (VIBRATO, 0.7), (DISTANCE, 0.0), (AIR, 1.6)],
            ),
            0.24,
        ),
        plate(s(muted, "Straight mute", &[(MUTE_, 1.0), (DYNAMICS, 0.62)]), 0.13),
        plate(s(muted, "Cup mute", &[(MUTE_, 2.0), (DYNAMICS, 0.5), (VIBRATO, 1.2)]), 0.15),
        plate(s(muted, "Wah wah trumpet", &[(MUTE_, 4.0), (HAND, 2.0), (START, 1.0), (DYNAMICS, 0.65)]), 0.12),
        plate(
            s(muted, "Plunger talk", &[(KIND, 4.0), (MUTE_, 5.0), (HAND, 4.0), (GROWL, 0.4), (START, 1.0), (DYNAMICS, 0.68), (GLIDE, 0.3)]),
            0.10,
        ),
        plate(s(muted, "Wheel moves the plunger", &[(MUTE_, 5.0), (HAND, 3.0), (DYNAMICS, 0.66)]), 0.12),
        hall(
            s(muted, "Bucket trombones", &[(KIND, 4.0), (GROUP, 1.0), (PLAYERS, 4.0), (MUTE_, 6.0), (VOICES_, 0.0), (DYNAMICS, 0.45)]),
            0.18,
            2.4,
        ),
        hall(s(muted, "Stopped horn", &[(KIND, 7.0), (MUTE_, 7.0), (DYNAMICS, 0.7)]), 0.16, 2.4),
        plate(s(muted, "Muted trumpets, close", &[(GROUP, 1.0), (PLAYERS, 4.0), (MUTE_, 2.0), (VOICES_, 0.0), (DYNAMICS, 0.5)]), 0.15),
        plate(s(section, "Big band", &[(GROUP, 3.0), (VOICES_, 0.0), (DYNAMICS, 0.66), (TIMING, 0.22)]), 0.13),
        hall(s(section, "Orchestra brass", &[(GROUP, 4.0), (VOICES_, 0.0), (DISTANCE, 0.45), (ROOM, 0.4), (ROOM_SIZE, 0.75)]), 0.18, 2.8),
        hall(
            s(
                section,
                "Six horns in the forest",
                &[(KIND, 7.0), (GROUP, 1.0), (PLAYERS, 6.0), (DYNAMICS, 0.68), (DISTANCE, 0.5), (ROOM, 0.45), (ROOM_SIZE, 0.8)],
            ),
            0.22,
            3.2,
        ),
        hall(s(section, "Brass quintet", &[(GROUP, 2.0), (VOICES_, 0.0), (DYNAMICS, 0.52), (ROOM, 0.3)]), 0.12, 2.0),
        plate(s(section, "Trumpets together", &[(GROUP, 1.0), (PLAYERS, 4.0), (DYNAMICS, 0.68), (TIMING, 0.25)]), 0.13),
        plate(s(section, "Trombones together", &[(KIND, 4.0), (GROUP, 1.0), (PLAYERS, 4.0), (DYNAMICS, 0.62), (VOICES_, 0.0)]), 0.13),
        hall(
            s(
                section,
                "Soft chorale",
                &[(GROUP, 4.0), (VOICES_, 0.0), (TONGUE, 6.0), (DYNAMICS, 0.28), (ATTACK, 0.3), (DISTANCE, 0.5), (ROOM, 0.4)],
            ),
            0.24,
            3.4,
        ),
        hall(
            s(section, "Low brass", &[(KIND, 6.0), (GROUP, 1.0), (PLAYERS, 5.0), (DYNAMICS, 0.75), (BRASSY, 0.3), (VOICES_, 0.0)]),
            0.18,
            2.8,
        ),
        hall(
            s(section, "Fanfare", &[(GROUP, 1.0), (PLAYERS, 6.0), (TONGUE, 2.0), (DYNAMICS, 0.8), (BRASSY, 0.2), (DISTANCE, 0.35)]),
            0.20,
            2.6,
        ),
        hall(
            s(
                section,
                "Village band",
                &[(KIND, 2.0), (GROUP, 1.0), (PLAYERS, 5.0), (TUNE, 0.85), (TIMING, 0.7), (VIBRATO, 1.4), (WILD, 1.7), (VOICES_, 0.0)],
            ),
            0.08,
            1.4,
        ),
        plate(
            s(
                hits,
                "Stabs",
                &[(GROUP, 3.0), (TONGUE, 4.0), (VOICES_, 0.0), (DYNAMICS, 0.80), (TIMING, 0.12), (BRASSY, 0.2), (SHORT, 0.12)],
            ),
            0.14,
        ),
        plate(s(hits, "Falls", &[(GROUP, 3.0), (TONGUE, 2.0), (ENDING, 1.0), (VOICES_, 0.0), (DYNAMICS, 0.78), (TIMING, 0.2)]), 0.13),
        plate(s(hits, "Doits", &[(GROUP, 1.0), (PLAYERS, 4.0), (TONGUE, 2.0), (ENDING, 3.0), (VOICES_, 0.0), (DYNAMICS, 0.76)]), 0.13),
        plate(
            s(hits, "Soft to loud", &[(GROUP, 3.0), (TONGUE, 5.0), (VOICES_, 0.0), (DYNAMICS, 0.80), (TIMING, 0.15), (FEELING, 0.2)]),
            0.14,
        ),
        plate(s(hits, "Shakes", &[(GROUP, 1.0), (PLAYERS, 4.0), (SHAKE, 0.85), (DYNAMICS, 0.78), (TONGUE, 2.0), (VOICES_, 0.0)]), 0.12),
        plate(
            s(
                hits,
                "Rips up",
                &[(KIND, 7.0), (GROUP, 1.0), (PLAYERS, 4.0), (START, 2.0), (START_SIZE, 0.9), (DYNAMICS, 0.82), (VOICES_, 0.0)],
            ),
            0.18,
        ),
        plate(
            s(
                hits,
                "Three horns and a groove",
                &[
                    (GROUP, 1.0),
                    (PLAYERS, 3.0),
                    (TONGUE, 3.0),
                    (DYNAMICS, 0.72),
                    (VOICES_, 0.0),
                    (DISTANCE, 0.0),
                    (ROOM, 0.12),
                    (SHORT, 0.09),
                ],
            ),
            0.09,
        ),
        hall(
            s(
                hits,
                "Hits from the last row",
                &[
                    (GROUP, 4.0),
                    (TONGUE, 4.0),
                    (DYNAMICS, 0.88),
                    (BRASSY, 0.3),
                    (VOICES_, 0.0),
                    (DISTANCE, 0.55),
                    (ROOM, 0.5),
                    (ROOM_SIZE, 0.85),
                ],
            ),
            0.22,
            3.0,
        ),
        plate(
            riff(
                s(
                    pattern,
                    "Funk line",
                    &[
                        (GROUP, 1.0),
                        (PLAYERS, 4.0),
                        (P::RIFF, 1.0),
                        (DYNAMICS, 0.74),
                        (TIMING, 0.12),
                        (VOICES_, 0.0),
                        (SHORT, 0.07),
                        (DISTANCE, 0.05),
                    ],
                ),
                RIFF,
            ),
            0.09,
        ),
        plate(
            riff(
                s(
                    pattern,
                    "Soul answers",
                    &[(GROUP, 3.0), (P::RIFF, 1.0), (DYNAMICS, 0.70), (TIMING, 0.18), (VOICES_, 0.0), (RIFF_BEAT, 10.0)],
                ),
                [0.0, 0.0, 0.0, 0.0, 4.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0, 0.0, 5.0, 0.0],
            ),
            0.13,
        ),
        plate(
            riff(
                s(
                    pattern,
                    "Swinging eighths",
                    &[
                        (GROUP, 3.0),
                        (P::RIFF, 1.0),
                        (RIFF_STEPS, 8.0),
                        (RIFF_BEAT, 7.0),
                        (RIFF_SWING, 1.0),
                        (DYNAMICS, 0.68),
                        (VOICES_, 0.0),
                    ],
                ),
                [1.0, 0.0, 0.0, 4.0, 0.0, 1.0, 1.0, 5.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            ),
            0.12,
        ),
        hall(
            riff(
                s(
                    pattern,
                    "Marching",
                    &[(GROUP, 4.0), (P::RIFF, 1.0), (RIFF_STEPS, 8.0), (RIFF_BEAT, 7.0), (DYNAMICS, 0.64), (VOICES_, 0.0)],
                ),
                [4.0, 1.0, 1.0, 1.0, 3.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            ),
            0.14,
            2.0,
        ),
        fx(
            s(
                odd,
                "Slow brass clouds",
                &[
                    (KIND, 7.0),
                    (GROUP, 1.0),
                    (PLAYERS, 6.0),
                    (VOICES_, 0.0),
                    (TONGUE, 6.0),
                    (ATTACK, 0.0),
                    (RELEASE, 1.0),
                    (DYNAMICS, 0.40),
                ],
            ),
            &[
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 2.0),
                (C::REVERB_DECAY, 7.0),
                (C::REVERB_MIX, 0.42),
                (C::CHORUS, 1.0),
                (C::CHORUS_KIND, 1.0),
                (C::CHORUS_MIX, 0.25),
            ],
        ),
        hall(
            s(
                odd,
                "Brass of the giants",
                &[
                    (KIND, 6.0),
                    (GROUP, 1.0),
                    (PLAYERS, 8.0),
                    (SIZE, 1.4),
                    (BRASSY, 0.8),
                    (DYNAMICS, 0.92),
                    (START, 4.0),
                    (START_SIZE, 0.8),
                    (VOICES_, 0.0),
                ],
            ),
            0.28,
            4.0,
        ),
        fx(
            s(odd, "Trumpet through a radio", &[(MUTE_, 2.0), (VIBRATO, 1.6), (VIB_DELAY, 0.1)]),
            &[
                (C::EQ, 1.0),
                (C::EQ_CUT, 380.0),
                (C::EQ_HIGH, -10.0),
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 0.0),
                (C::DRIVE_AMOUNT, 0.45),
                (C::DRIVE_MIX, 0.8),
                (C::WIDTH, 0.0),
            ],
        ),
        fx(
            s(odd, "Dub trombone", &[(KIND, 4.0), (GLIDE, 0.35), (START, 1.0), (DYNAMICS, 0.6)]),
            &[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 3.0),
                (C::DELAY_BACK, 0.55),
                (C::DELAY_MIX, 0.35),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 3.0),
                (C::REVERB_MIX, 0.2),
            ],
        ),
        hall(s(odd, "Flutter in the fog", &[(KIND, 3.0), (TONGUE, 7.0), (DYNAMICS, 0.35), (MUTE_, 6.0), (DISTANCE, 0.6)]), 0.34, 4.5),
        plate(
            s(
                odd,
                "Hand in tempo",
                &[(KIND, 4.0), (GROUP, 1.0), (PLAYERS, 3.0), (MUTE_, 5.0), (HAND, 5.0), (HAND_BEAT, 7.0), (VOICES_, 0.0), (DYNAMICS, 0.7)],
            ),
            0.12,
        ),
    ]
}
