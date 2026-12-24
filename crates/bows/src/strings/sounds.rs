//! The built-in sounds of Stringwright.

use super::P::{self, *};
use wright_core::Preset;
use wright_core::common::C;

pub fn all() -> Vec<Preset> {
    let mut all = list();
    for p in &mut all {
        if SHORT.contains(&p.name.as_str()) {
            // Short notes are all peak; this lets them be heard beside held ones.
            for (c, x) in
                [(C::COMP, 1.0), (C::COMP_AMOUNT, if PLUCKED.contains(&p.name.as_str()) { 0.85 } else { 0.55 }), (C::COMP_SPEED, 0.85)]
            {
                p.values.push((super::DEFS.len() + c as usize, x));
            }
        }
        if let Some((_, level)) = LEVELS.iter().find(|l| l.0 == p.name) {
            p.values.push((LEVEL as usize, *level));
        }
    }
    all
}

const SHORT: &[&str] = &[
    "Pizzicato strings",
    "Violin, plucked",
    "Cello, plucked",
    "Bouncing bows",
    "Short and on the string",
    "Hit with the wood",
    "Solo violin, bouncing",
    "Running eighths",
];

/// Of these, the ones that are over almost as soon as they begin.
const PLUCKED: &[&str] = &["Pizzicato strings", "Violin, plucked", "Hit with the wood"];

/// What brings each sound to the same loudness, measured with `bench-bows levels`.
const LEVELS: &[(&str, f32)] = &[
    ("Violin alone", 3.8),
    ("Cello by the window", 2.8),
    ("Viola, dark and near", 3.7),
    ("Double bass, bowed", -1.2),
    ("Violin in a dry booth", 2.8),
    ("Heart on the sleeve", 1.8),
    ("Cello, all the way", 0.1),
    ("Whispered violin", 9.5),
    ("On the lowest string", 1.5),
    ("Violin on the wheel", 3.8),
    ("Cello for breath", 2.8),
    ("Two at a time", 5.1),
    ("String orchestra", 1.2),
    ("Chamber strings", 5.2),
    ("String quartet", 1.3),
    ("First violins", 1.4),
    ("Violas together", 2.3),
    ("Eight cellos", 1.8),
    ("Six basses", -2.5),
    ("Violins facing each other", 4.4),
    ("Mutes on", 10.1),
    ("Orchestra on the pedal", 2.0),
    ("Pizzicato strings", 4.9),
    ("Violin, plucked", 2.1),
    ("Upright bass", -0.5),
    ("Cello, plucked", 7.2),
    ("Slap against the board", -1.3),
    ("Bouncing bows", 8.9),
    ("Short and on the string", 6.4),
    ("Heavy accents", -3.0),
    ("Thrown bow", 0.9),
    ("Hit with the wood", 9.6),
    ("Solo violin, bouncing", 11.4),
    ("Fiddle at the dance", 6.1),
    ("Fiddle with ringing strings", 5.1),
    ("Keyed fiddle", 1.0),
    ("Gut strings, no vibrato", 4.4),
    ("Bass viol", -0.1),
    ("Treble viol", -0.7),
    ("Consort of viols", -2.2),
    ("Erhu", 2.9),
    ("Sarangi", 3.2),
    ("Fiddlers together", 3.7),
    ("Octobass", -1.6),
    ("Trembling at the bridge", 6.9),
    ("Tremolo strings", 5.7),
    ("Glass harmonics", 9.5),
    ("Over the fingerboard", 4.5),
    ("Trills in the violins", 1.8),
    ("Rubbed with the wood", 5.3),
    ("Sea-sick cluster", 0.5),
    ("Angry bow", -8.2),
    ("Violin of a giant", 1.7),
    ("Endless pad", 4.6),
    ("Strings from an old record", 3.6),
    ("Disco strings", 1.0),
    ("Cello into the fog", 5.6),
    ("Something is coming", -0.5),
    ("Small group, close", 7.2),
    ("Running eighths", 7.9),
];

fn list() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(super::DEFS.len(), set);
    let hall = |p: Preset, mix: f32, decay: f32| {
        p.fx(super::DEFS.len(), &[(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_DECAY, decay), (C::REVERB_MIX, mix)])
    };
    let solo = "Solo";
    let group = "Groups";
    let short = "Short and struck";
    let folk = "Early and folk";
    let colour = "Colours";
    let film = "Film and pop";
    vec![
        hall(s(solo, "Violin alone", &[]), 0.13, 2.2),
        hall(s(solo, "Cello by the window", &[(KIND, 2.0), (FEELING, 0.65)]), 0.12, 2.0),
        hall(s(solo, "Viola, dark and near", &[(KIND, 1.0), (BRIGHT, -0.1), (DISTANCE, 0.12)]), 0.12, 2.2),
        hall(s(solo, "Double bass, bowed", &[(KIND, 3.0), (GLIDE, 0.15)]), 0.10, 1.8),
        s(solo, "Violin in a dry booth", &[(ROOM, 0.0), (DISTANCE, 0.0), (NOISE, 0.5)]),
        hall(s(solo, "Heart on the sleeve", &[(VIBRATO, 1.45), (WILD, 1.3), (GLIDE, 0.5), (FEELING, 0.95), (DYNAMICS, 0.65)]), 0.20, 2.8),
        hall(
            s(solo, "Cello, all the way", &[(KIND, 2.0), (VIBRATO, 1.3), (GLIDE, 0.45), (FEELING, 0.95), (DYNAMICS, 0.68), (PRESS, 0.15)]),
            0.18,
            2.6,
        ),
        hall(s(solo, "Whispered violin", &[(DYNAMICS, 0.25), (PLACE, 0.70), (NOISE, 0.55), (VIBRATO, 0.6), (MUTE, 1.0)]), 0.20, 2.6),
        hall(s(solo, "On the lowest string", &[(POSITION, 6.0), (VIBRATO, 1.2), (PRESS, 0.2), (DYNAMICS, 0.65)]), 0.15, 2.2),
        hall(s(solo, "Violin on the wheel", &[(FROM_, 2.0), (WHEEL, 0.0)]), 0.13, 2.2),
        hall(s(solo, "Cello for breath", &[(KIND, 2.0), (FROM_, 4.0)]), 0.12, 2.0),
        hall(s(solo, "Two at a time", &[(VOICES_, 3.0), (GLIDE, 0.12)]), 0.14, 2.2),
        hall(s(group, "String orchestra", &[(GROUP, 4.0), (PLAYERS, 9.0), (ROOM, 0.4), (ROOM_SIZE, 0.7), (DISTANCE, 0.4)]), 0.14, 2.6),
        hall(s(group, "Chamber strings", &[(GROUP, 3.0), (PLAYERS, 9.0), (ROOM, 0.3), (DISTANCE, 0.25)]), 0.12, 2.0),
        hall(s(group, "String quartet", &[(GROUP, 2.0), (VOICES_, 0.0), (ROOM, 0.3), (DISTANCE, 0.15)]), 0.09, 1.8),
        hall(s(group, "First violins", &[(GROUP, 1.0), (PLAYERS, 14.0), (DISTANCE, 0.35)]), 0.16, 2.6),
        hall(s(group, "Violas together", &[(GROUP, 1.0), (KIND, 1.0), (PLAYERS, 10.0), (DISTANCE, 0.35)]), 0.16, 2.6),
        hall(s(group, "Eight cellos", &[(GROUP, 1.0), (KIND, 2.0), (PLAYERS, 8.0), (DISTANCE, 0.30)]), 0.16, 2.6),
        hall(s(group, "Six basses", &[(GROUP, 1.0), (KIND, 3.0), (PLAYERS, 6.0), (DISTANCE, 0.35)]), 0.12, 2.4),
        hall(
            s(group, "Violins facing each other", &[(GROUP, 4.0), (SEATS_, 1.0), (PLAYERS, 8.0), (WIDE, 1.0), (DISTANCE, 0.2)]),
            0.12,
            2.3,
        ),
        hall(
            s(
                group,
                "Mutes on",
                &[(GROUP, 4.0), (PLAYERS, 8.0), (MUTE, 1.0), (DYNAMICS, 0.40), (PLACE, 0.52), (ATTACK, 0.30), (DISTANCE, 0.4)],
            ),
            0.20,
            3.0,
        ),
        hall(s(group, "Orchestra on the pedal", &[(GROUP, 4.0), (PLAYERS, 9.0), (FROM_, 3.0), (PEDAL, 2.0), (DISTANCE, 0.4)]), 0.15, 2.6),
        hall(s(short, "Pizzicato strings", &[(GROUP, 3.0), (PLAYERS, 8.0), (STROKE, 7.0), (TIMING, 0.28), (VOICES_, 0.0)]), 0.18, 2.4),
        hall(s(short, "Violin, plucked", &[(STROKE, 7.0), (LETRING, 1.3), (VOICES_, 0.0)]), 0.12, 1.8),
        s(
            short,
            "Upright bass",
            &[(KIND, 3.0), (STROKE, 7.0), (LETRING, 1.5), (DISTANCE, 0.0), (ROOM, 0.08), (VIBRATO, 0.5), (GLIDE, 0.3), (BRIGHT, 0.15)],
        ),
        hall(s(short, "Cello, plucked", &[(KIND, 2.0), (STROKE, 7.0), (LETRING, 1.6), (VOICES_, 0.0)]), 0.12, 1.8),
        s(short, "Slap against the board", &[(KIND, 3.0), (STROKE, 8.0), (DISTANCE, 0.0), (ROOM, 0.12)]),
        hall(
            s(short, "Bouncing bows", &[(GROUP, 3.0), (PLAYERS, 8.0), (STROKE, 4.0), (TIMING, 0.25), (VOICES_, 0.0), (DYNAMICS, 0.62)]),
            0.16,
            2.2,
        ),
        hall(
            s(
                short,
                "Short and on the string",
                &[(GROUP, 4.0), (PLAYERS, 7.0), (STROKE, 3.0), (TIMING, 0.25), (VOICES_, 0.0), (DYNAMICS, 0.66)],
            ),
            0.16,
            2.2,
        ),
        hall(
            s(
                short,
                "Heavy accents",
                &[(GROUP, 4.0), (PLAYERS, 9.0), (STROKE, 2.0), (ATTACK, 0.85), (PRESS, 0.25), (DYNAMICS, 0.75), (VOICES_, 0.0)],
            ),
            0.16,
            2.4,
        ),
        hall(s(short, "Thrown bow", &[(STROKE, 5.0), (VOICES_, 0.0), (DYNAMICS, 0.62)]), 0.14, 2.0),
        hall(s(short, "Hit with the wood", &[(GROUP, 3.0), (PLAYERS, 9.0), (STROKE, 9.0), (VOICES_, 0.0), (TIMING, 0.45)]), 0.20, 2.2),
        hall(s(short, "Solo violin, bouncing", &[(STROKE, 4.0), (VOICES_, 0.0), (ROOM, 0.2)]), 0.13, 2.0),
        s(
            folk,
            "Fiddle at the dance",
            &[
                (KIND, 4.0),
                (FEELING, 0.45),
                (VIBRATO, 0.45),
                (GLIDE, 0.30),
                (SCOOP, 0.25),
                (NOISE, 0.55),
                (POSITION, 1.0),
                (HAIR, 0.8),
                (VOICES_, 3.0),
            ],
        ),
        hall(
            s(folk, "Fiddle with ringing strings", &[(KIND, 5.0), (SYMPATHY, 1.6), (VIBRATO, 0.4), (POSITION, 1.0), (NOISE, 0.5)]),
            0.14,
            2.4,
        ),
        hall(s(folk, "Keyed fiddle", &[(KIND, 6.0), (SYMPATHY, 1.5), (VIBRATO, 0.6), (GLIDE, 0.0), (NOISE, 0.5)]), 0.14, 2.4),
        hall(
            s(folk, "Gut strings, no vibrato", &[(STRING, 1.0), (VIBRATO, 0.18), (WILD, 0.8), (PLACE, 0.48), (GLIDE, 0.08), (NOISE, 0.5)]),
            0.16,
            2.6,
        ),
        hall(s(folk, "Bass viol", &[(KIND, 8.0), (STRING, 1.0), (VIBRATO, 0.6), (GLIDE, 0.06), (VOICES_, 0.0)]), 0.18, 2.8),
        hall(s(folk, "Treble viol", &[(KIND, 7.0), (STRING, 1.0), (VIBRATO, 0.6), (GLIDE, 0.05)]), 0.18, 2.8),
        hall(
            s(
                folk,
                "Consort of viols",
                &[(GROUP, 1.0), (PLAYERS, 4.0), (KIND, 8.0), (STRING, 1.0), (VIBRATO, 0.3), (TIMING, 0.25), (VOICES_, 0.0), (DIVISI, 1.0)],
            ),
            0.22,
            3.2,
        ),
        hall(s(folk, "Erhu", &[(KIND, 9.0), (VIBRATO, 1.1), (GLIDE, 0.55), (SCOOP, 0.15), (STRING, 2.0)]), 0.20, 2.6),
        hall(s(folk, "Sarangi", &[(KIND, 10.0), (GLIDE, 0.75), (SYMPATHY, 1.8), (STRING, 1.0), (VIBRATO, 0.9)]), 0.16, 2.6),
        hall(
            s(
                folk,
                "Fiddlers together",
                &[(KIND, 4.0), (GROUP, 1.0), (PLAYERS, 6.0), (VIBRATO, 0.3), (TUNE, 0.55), (TIMING, 0.4), (NOISE, 0.55)],
            ),
            0.10,
            1.6,
        ),
        hall(s(folk, "Octobass", &[(KIND, 11.0), (PRESS, 0.1), (DYNAMICS, 0.7)]), 0.14, 2.6),
        hall(
            s(
                colour,
                "Trembling at the bridge",
                &[(GROUP, 4.0), (PLAYERS, 7.0), (STROKE, 6.0), (PLACE, 0.06), (DYNAMICS, 0.5), (NOISE, 0.55)],
            ),
            0.22,
            3.0,
        ),
        hall(s(colour, "Tremolo strings", &[(GROUP, 4.0), (PLAYERS, 8.0), (STROKE, 6.0), (DYNAMICS, 0.55)]), 0.16, 2.6),
        hall(
            s(colour, "Glass harmonics", &[(GROUP, 1.0), (PLAYERS, 8.0), (HARMONIC, 1.0), (DYNAMICS, 0.4), (VIBRATO, 0.0), (NOISE, 0.55)]),
            0.30,
            4.0,
        ),
        hall(
            s(
                colour,
                "Over the fingerboard",
                &[(GROUP, 1.0), (PLAYERS, 12.0), (PLACE, 0.85), (PRESS, -0.35), (DYNAMICS, 0.40), (NOISE, 0.6), (ATTACK, 0.2)],
            ),
            0.24,
            3.2,
        ),
        hall(s(colour, "Trills in the violins", &[(GROUP, 1.0), (PLAYERS, 10.0), (TRILL, 2.0), (VIBRATO, 0.0)]), 0.20, 2.6),
        hall(s(colour, "Rubbed with the wood", &[(GROUP, 1.0), (KIND, 2.0), (PLAYERS, 6.0), (STROKE, 10.0), (NOISE, 0.8)]), 0.26, 3.0),
        hall(
            s(
                colour,
                "Sea-sick cluster",
                &[(GROUP, 1.0), (PLAYERS, 16.0), (TUNE, 1.0), (TIMING, 1.0), (GLIDE, 0.95), (WILD, 2.0), (VOICES_, 0.0), (SCOOP, 1.0)],
            ),
            0.26,
            3.6,
        ),
        hall(s(colour, "Angry bow", &[(KIND, 2.0), (SAFE, 0.0), (PRESS, 0.95), (NOISE, 0.8), (DYNAMICS, 0.8), (PLACE, 0.25)]), 0.12, 2.0),
        hall(s(colour, "Violin of a giant", &[(SIZE, 1.4), (KIND, 2.0), (AIR, 0.6), (HILL, -0.5), (POSITION, 2.0)]), 0.18, 3.0),
        fx(
            s(
                film,
                "Endless pad",
                &[
                    (GROUP, 4.0),
                    (PLAYERS, 8.0),
                    (ATTACK, 0.0),
                    (RELEASE, 1.0),
                    (DYNAMICS, 0.42),
                    (FEELING, 0.4),
                    (HAIR, 3.0),
                    (PLACE, 0.6),
                    (VOICES_, 0.0),
                ],
            ),
            &[
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 2.0),
                (C::REVERB_DECAY, 6.0),
                (C::REVERB_MIX, 0.38),
                (C::CHORUS, 1.0),
                (C::CHORUS_KIND, 1.0),
                (C::CHORUS_MIX, 0.25),
            ],
        ),
        fx(
            s(
                film,
                "Strings from an old record",
                &[(GROUP, 1.0), (PLAYERS, 12.0), (VIBRATO, 1.5), (GLIDE, 0.6), (VOICES_, 0.0), (BRIGHT, -0.2)],
            ),
            &[
                (C::EQ, 1.0),
                (C::EQ_CUT, 160.0),
                (C::EQ_HIGH, -9.0),
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 1.0),
                (C::DRIVE_AMOUNT, 0.35),
                (C::DRIVE_MIX, 0.6),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 3.0),
                (C::REVERB_MIX, 0.18),
                (C::WIDTH, 0.4),
            ],
        ),
        fx(
            s(
                film,
                "Disco strings",
                &[
                    (GROUP, 1.0),
                    (PLAYERS, 12.0),
                    (ATTACK, 0.75),
                    (DYNAMICS, 0.68),
                    (GLIDE, 0.35),
                    (BRIGHT, 0.35),
                    (VOICES_, 0.0),
                    (DISTANCE, 0.1),
                ],
            ),
            &[
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 3.0),
                (C::REVERB_DECAY, 1.8),
                (C::REVERB_MIX, 0.20),
                (C::COMP, 1.0),
                (C::COMP_AMOUNT, 0.35),
            ],
        ),
        fx(
            s(film, "Cello into the fog", &[(KIND, 2.0), (GLIDE, 0.5), (PLACE, 0.55), (DYNAMICS, 0.45), (FEELING, 0.8)]),
            &[
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 4.0),
                (C::REVERB_DECAY, 7.0),
                (C::REVERB_MIX, 0.42),
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 1.0),
                (C::DELAY_MIX, 0.18),
            ],
        ),
        hall(
            s(film, "Something is coming", &[(GROUP, 1.0), (KIND, 3.0), (PLAYERS, 8.0), (STROKE, 6.0), (PLACE, 0.18), (DYNAMICS, 0.6)]),
            0.22,
            3.4,
        ),
        hall(
            s(
                film,
                "Small group, close",
                &[(GROUP, 3.0), (PLAYERS, 4.0), (DISTANCE, 0.0), (ROOM, 0.15), (NOISE, 0.55), (TUNE, 0.45), (DYNAMICS, 0.45)],
            ),
            0.12,
            1.8,
        ),
        hall(
            s(
                film,
                "Running eighths",
                &[
                    (GROUP, 4.0),
                    (PLAYERS, 7.0),
                    (STROKE, 4.0),
                    (DYNAMICS, 0.55),
                    (TIMING, 0.22),
                    (VOICES_, 0.0),
                    (BRIGHT, 0.2),
                    (DISTANCE, 0.15),
                ],
            ),
            0.12,
            1.8,
        ),
    ]
}
