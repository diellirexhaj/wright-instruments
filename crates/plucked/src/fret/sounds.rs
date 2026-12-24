//! The built-in sounds of Fretwright.

use super::P::{self, *};
use super::patterns::GROOVES;
use wright_core::Preset;
use wright_core::common::C;

/// Corrections in dB that bring every sound to the same loudness, measured with the bench.
const LEVELS: &[(&str, f32)] = &[
    ("Fingers on steel", 4.5),
    ("Dreadnought and pick", -0.5),
    ("Strums each chord", -1.0),
    ("Jumbo, wide open", -3.5),
    ("Twelve strings", 5.5),
    ("Twelve strings, strummed", -3.0),
    ("Parlour on the porch", 12.5),
    ("New strings, close", 2.5),
    ("Strings nobody changed", 2.0),
    ("Silk and steel", 10.5),
    ("Percussive and tapped", 16.5),
    ("Under the saddle", 3.0),
    ("Baritone, slow and low", 9.5),
    ("Concert guitar", 2.0),
    ("Close to the hole", 3.0),
    ("Flamenco, close to the bridge", 10.5),
    ("Rolled chords", 0.5),
    ("Gut and old wood", 5.0),
    ("Quiet evening", -2.0),
    ("Manouche lead", 7.5),
    ("Archtop from 1935", -2.0),
    ("Metal cone", 4.0),
    ("Bottleneck", 20.0),
    ("Tin roof", 5.0),
    ("Single coils, both", 6.5),
    ("Glass", 22.0),
    ("Plank with a pick and two fingers", 8.5),
    ("Smoky box", 18.5),
    ("Jazz chords", 8.0),
    ("Surf", 6.0),
    ("Out of phase", -2.5),
    ("Bell strings", 13.0),
    ("Straight into the desk", 0.0),
    ("Baritone twang", 5.5),
    ("Tweed on ten", -6.0),
    ("British crunch", -8.0),
    ("Power chords", -9.0),
    ("Singing lead", -10.5),
    ("Heavy, tuned down", -9.0),
    ("Chime at the edge", -3.5),
    ("Small amp, big trouble", -5.5),
    ("Crying pedal", -7.5),
    ("Lap steel, burning", -0.5),
    ("Around the fire", -2.0),
    ("Radio, 105 a minute", -2.0),
    ("Big chorus", -3.5),
    ("Ballad in three", -2.0),
    ("Boom chicka", -1.0),
    ("Train leaves at noon", 2.0),
    ("Island", -2.0),
    ("Bossa at the window", 7.0),
    ("Rumba", 12.5),
    ("La pompe", 24.0),
    ("Seven from the Balkans", -1.5),
    ("Sixteenths and scratches", 23.0),
    ("Disco wrist", 21.0),
    ("Wah on two and four", 24.0),
    ("Off the beat", 15.5),
    ("Four in the bar", -1.0),
    ("Shuffle in the cellar", -7.0),
    ("Palm muted eighths", -6.0),
    ("Gallop", -9.0),
    ("Three chords, full speed", -8.0),
    ("Drawn by hand", 0.5),
    ("Thumb goes its own way", -1.0),
    ("Lullaby", 7.0),
    ("Arpeggios in glass", 24.0),
    ("Study in up and down", 13.5),
    ("Metal rolls", 4.5),
    ("Trembling nylon", 1.0),
    ("Frozen lake", 15.0),
    ("Swelling strings", 4.5),
    ("Desert at dawn", 24.0),
    ("Harmonics over open strings", 3.5),
    ("Prepared with a paper strip", 0.0),
    ("Strummed on the porch", 1.5),
    ("Tapping foot", 7.0),
    ("High strung, behind the singer", 6.5),
    ("Six eight by candlelight", -1.5),
    ("Jig", 0.0),
    ("Tangos in the courtyard", 1.0),
    ("Milonga, midnight", 4.0),
    ("Eleven steps to the well", -1.5),
    ("Clav fingers", 6.0),
    ("Late train home", 12.5),
    ("Soul on the second beat", 17.5),
    ("Garage, one microphone", -5.0),
    ("Breakdown in drop C", -10.0),
    ("Riff over two bars", -7.5),
    ("Boogie box", -7.5),
    ("Bubble", 15.5),
    ("Ragtime thumb", 8.0),
    ("Five in the rain", 12.0),
    ("Baroque suite", 2.5),
    ("Cascades on twelve", 6.0),
    ("Bachata lead-in", 9.0),
    ("Reversed road", 13.0),
    ("Shipwreck", 7.0),
    ("Music box made of strings", 2.0),
    ("Low strings alone", 2.0),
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

const DREAD: f32 = 0.0;
const AUDI: f32 = 1.0;
const JUMBO: f32 = 2.0;
const PARLOUR: f32 = 3.0;
const TWELVE: f32 = 4.0;
const CLASSICAL: f32 = 5.0;
const FLAMENCO: f32 = 6.0;
const GYPSY: f32 = 7.0;
const ARCHTOP: f32 = 8.0;
const RESONATOR: f32 = 9.0;
const LOW_BOX: f32 = 10.0;
const SINGLE: f32 = 11.0;
const HUMBUCKER: f32 = 12.0;
const PLANK: f32 = 13.0;
const SOAP: f32 = 14.0;
const SEMI: f32 = 15.0;
const JAZZ: f32 = 16.0;
const HOLLOW: f32 = 17.0;
const TWELVE_EL: f32 = 18.0;
const LOW_EL: f32 = 19.0;
const LAP: f32 = 20.0;

const CHORDS: (P, f32) = (MODE, 1.0);
const PATTERN: (P, f32) = (MODE, 2.0);

fn groove(name: &str) -> (P, f32) {
    (GROOVE, GROOVES.iter().position(|g| g.0 == name).unwrap_or_else(|| panic!("there is no {name}")) as f32 + 1.0)
}

fn list() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let own = super::DEFS.len();
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(own, set);
    let hall = [(C::REVERB, 1.0), (C::REVERB_KIND, 2.0), (C::REVERB_DECAY, 2.6), (C::REVERB_MIX, 0.22)];
    let plate = [(C::REVERB, 1.0), (C::REVERB_KIND, 3.0), (C::REVERB_DECAY, 1.7), (C::REVERB_MIX, 0.18)];
    let steel = "Steel strings";
    let nylon = "Nylon strings";
    let old = "Wood and metal";
    let clean = "Electric, clean";
    let drive = "Electric, driven";
    let songs = "Plays songs";
    let rhythm = "Plays rhythm";
    let picked = "Plays with fingers";
    let film = "Film and dreams";
    vec![
        fx(s(steel, "Fingers on steel", &[(GUITAR, AUDI), (HAND, 1.0), (PLACE, 0.1), (MIC, 5.0)]), &plate),
        s(steel, "Dreadnought and pick", &[(GUITAR, DREAD), (MIC_WIDTH, 0.8)]),
        s(steel, "Strums each chord", &[(GUITAR, DREAD), CHORDS, (HAND, 3.0), (MIC, 5.0), (ROOM, 0.12)]),
        s(steel, "Jumbo, wide open", &[(GUITAR, JUMBO), CHORDS, (HAND, 3.0), (SPREAD, 0.045), (MIC, 5.0), (MIC_WIDTH, 1.0), (HOLD, 1.0)]),
        fx(s(steel, "Twelve strings", &[(GUITAR, TWELVE), (HAND, 3.0), (MIC, 5.0), (AGE, 0.05)]), &plate),
        s(steel, "Twelve strings, strummed", &[(GUITAR, TWELVE), CHORDS, (HAND, 3.0), (SPREAD, 0.05), (MIC, 5.0), (CAPO, 2.0)]),
        s(
            steel,
            "Parlour on the porch",
            &[(GUITAR, PARLOUR), (HAND, 1.0), (AGE, 0.55), (ROOM, 0.3), (ROOM_SIZE, 0.2), (DETUNE, 0.35), (MIC, 2.0)],
        ),
        s(
            steel,
            "New strings, close",
            &[(GUITAR, AUDI), (HAND, 2.0), (AGE, 0.0), (BRIGHT, 0.35), (MIC, 1.0), (DISTANCE, 0.15), (ROOM, 0.05), (SQUEAK, 0.5)],
        ),
        s(steel, "Strings nobody changed", &[(GUITAR, DREAD), (AGE, 0.95), (DETUNE, 0.6), (HAND, 6.0), (ROOM, 0.25)]),
        s(steel, "Silk and steel", &[(GUITAR, PARLOUR), (STRINGS_, 3.0), (HAND, 1.0), (PLACE, 0.35), (MIC, 0.0)]),
        s(
            steel,
            "Percussive and tapped",
            &[(GUITAR, AUDI), (LEGATO, 1.0), (REACH, 12.0), (LIFT, 0.8), (HAND, 2.0), (ACTION, 0.25), (TUNING, 5.0)],
        ),
        s(steel, "Under the saddle", &[(GUITAR, AUDI), (ROUTE, 2.0), (HAND, 4.0), (TONE, 1.0), (ROOM, 0.12)]),
        s(steel, "Baritone, slow and low", &[(GUITAR, LOW_BOX), (HAND, 1.0), (PLACE, 0.2), (MIC, 5.0), (ROOM, 0.25)]),
        fx(s(nylon, "Concert guitar", &[(GUITAR, CLASSICAL), (VIB_SELF, 0.18), (ROOM, 0.25), (ROOM_SIZE, 0.6)]), &hall),
        s(nylon, "Close to the hole", &[(GUITAR, CLASSICAL), (HAND, 1.0), (PLACE, 0.45), (DISTANCE, 0.1), (ROOM, 0.06), (SQUEAK, 0.45)]),
        s(nylon, "Flamenco, close to the bridge", &[(GUITAR, FLAMENCO), (PLACE, -0.4), (HAND, 2.0), (ACTION, 0.3), (DYNAMICS, 32.0)]),
        s(nylon, "Rolled chords", &[(GUITAR, FLAMENCO), CHORDS, (SPREAD, 0.11), (HAND, 2.0), (ACTION, 0.25), (STROKE_TOUCH, 0.9)]),
        s(nylon, "Gut and old wood", &[(GUITAR, CLASSICAL), (STRINGS_, 5.0), (SIZE, 0.85), (HAND, 1.0), (ROOM, 0.3), (ROOM_SIZE, 0.5)]),
        s(
            nylon,
            "Quiet evening",
            &[(GUITAR, CLASSICAL), CHORDS, (HAND, 1.0), (SPREAD, 0.075), (PLACE, 0.3), (EDGE, -0.3), (HOLD, 1.0), (ROOM, 0.3)],
        ),
        s(old, "Manouche lead", &[(GUITAR, GYPSY), (VIB_SELF, 0.35), (VIB_RATE, 6.2), (MIC, 1.0), (DYNAMICS, 32.0)]),
        s(
            old,
            "Archtop from 1935",
            &[(GUITAR, ARCHTOP), CHORDS, (STYLE, 2.0), (HAND, 3.0), (SPREAD, 0.022), (ROOM, 0.3), (ROOM_SIZE, 0.3)],
        ),
        s(old, "Metal cone", &[(GUITAR, RESONATOR), (HAND, 6.0), (TUNING, 7.0)]),
        s(
            old,
            "Bottleneck",
            &[
                (GUITAR, RESONATOR),
                (HAND, 6.0),
                (TUNING, 7.0),
                (LEGATO, 2.0),
                (REACH, 12.0),
                (GLIDE, 0.2),
                (VIB_SELF, 0.6),
                (VIB_RATE, 6.0),
                (BENDS, 0.0),
                (ROOM, 0.25),
            ],
        ),
        s(
            old,
            "Tin roof",
            &[(GUITAR, RESONATOR), (SIZE, 0.75), (AGE, 0.6), (ACTION, 0.5), (HAND, 4.0), (MIC, 1.0), (ROOM, 0.35), (ROOM_SIZE, 0.15)],
        ),
        s(clean, "Single coils, both", &[(GUITAR, SINGLE), (SELECTOR, 3.0), (GAIN, 0.3), (SPRING, 0.25)]),
        fx(
            s(clean, "Glass", &[(GUITAR, SINGLE), (SELECTOR, 1.0), (GAIN, 0.22), (TREBLE, 0.7), (SPRING, 0.2), (HAND, 1.0)]),
            &[
                (C::CHORUS, 1.0),
                (C::CHORUS_RATE, 0.45),
                (C::CHORUS_MIX, 0.4),
                (C::COMP, 1.0),
                (C::COMP_AMOUNT, 0.45),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 3.0),
                (C::REVERB_MIX, 0.2),
            ],
        ),
        s(
            clean,
            "Plank with a pick and two fingers",
            &[(GUITAR, PLANK), (SELECTOR, 4.0), (GAIN, 0.32), (TREBLE, 0.6), (HAND, 2.0), (DYNAMICS, 32.0), (SPRING, 0.12)],
        ),
        s(
            clean,
            "Smoky box",
            &[
                (GUITAR, JAZZ),
                (SELECTOR, 0.0),
                (TONE, 0.35),
                (HAND, 7.0),
                (GAIN, 0.25),
                (TREBLE, 0.35),
                (SPRING, 0.05),
                (CAB, 0.0),
                (CAB_MIC, 3.0),
            ],
        ),
        s(
            clean,
            "Jazz chords",
            &[(GUITAR, JAZZ), CHORDS, (STYLE, 2.0), (TONE, 0.4), (GAIN, 0.25), (TREBLE, 0.4), (SPREAD, 0.018), (CAB_MIC, 3.0)],
        ),
        fx(
            s(clean, "Surf", &[(GUITAR, SINGLE), (SELECTOR, 4.0), (GAIN, 0.35), (SPRING, 0.85), (HAND, 4.0), (DYNAMICS, 20.0)]),
            &[(C::TREM, 1.0), (C::TREM_KIND, 1.0), (C::TREM_RATE, 6.2), (C::TREM_DEPTH, 0.45)],
        ),
        s(clean, "Out of phase", &[(GUITAR, SEMI), (SELECTOR, 6.0), (GAIN, 0.42), (AMP, 1.0), (MIDDLE, 0.7)]),
        fx(
            s(clean, "Bell strings", &[(GUITAR, TWELVE_EL), (SELECTOR, 4.0), (AMP, 2.0), (GAIN, 0.28), (HAND, 3.0)]),
            &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.6), (C::COMP_SPEED, 0.6)],
        ),
        s(clean, "Straight into the desk", &[(GUITAR, SINGLE), (ROUTE, 2.0), (SELECTOR, 0.0), (HAND, 1.0), (ROOM, 0.0)]),
        s(clean, "Baritone twang", &[(GUITAR, LOW_EL), (COIL, 1.0), (SELECTOR, 4.0), (GAIN, 0.38), (SPRING, 0.45), (HAND, 4.0)]),
        s(drive, "Tweed on ten", &[(GUITAR, PLANK), (AMP, 1.0), (GAIN, 0.85), (MASTER, 0.7), (SELECTOR, 4.0), (CAB, 1.0), (SPRING, 0.05)]),
        s(
            drive,
            "British crunch",
            &[(GUITAR, HUMBUCKER), (AMP, 3.0), (GAIN, 0.6), (SELECTOR, 4.0), (CAB, 2.0), (SPRING, 0.0), (MASTER, 0.55)],
        ),
        s(
            drive,
            "Power chords",
            &[
                (GUITAR, HUMBUCKER),
                CHORDS,
                (STYLE, 3.0),
                (AMP, 3.0),
                (GAIN, 0.75),
                (SELECTOR, 4.0),
                (CAB, 2.0),
                (SPRING, 0.0),
                (SPREAD, 0.008),
                (HOLD, 0.0),
            ],
        ),
        fx(
            s(
                drive,
                "Singing lead",
                &[
                    (GUITAR, HUMBUCKER),
                    (AMP, 4.0),
                    (GAIN, 0.6),
                    (BOOST, 0.25),
                    (SELECTOR, 0.0),
                    (CAB, 2.0),
                    (VIB_SELF, 0.45),
                    (LEGATO, 1.0),
                    (REACH, 4.0),
                    (SPRING, 0.0),
                ],
            ),
            &[(C::DELAY, 1.0), (C::DELAY_TIME, 0.38), (C::DELAY_MIX, 0.22), (C::DELAY_BACK, 0.3)],
        ),
        s(
            drive,
            "Heavy, tuned down",
            &[
                (GUITAR, HUMBUCKER),
                (COIL, 5.0),
                (TUNING, 4.0),
                (AMP, 4.0),
                (GAIN, 0.72),
                (BASS, 0.6),
                (MIDDLE, 0.4),
                (TREBLE, 0.6),
                (CAB, 2.0),
                (SELECTOR, 4.0),
                (SPRING, 0.0),
                (BOOST, 0.2),
                (HAND, 5.0),
                (DYNAMICS, 18.0),
            ],
        ),
        s(
            drive,
            "Chime at the edge",
            &[(GUITAR, HOLLOW), (AMP, 2.0), (GAIN, 0.62), (MASTER, 0.65), (CAB, 1.0), (SELECTOR, 5.0), (SPRING, 0.15)],
        ),
        s(
            drive,
            "Small amp, big trouble",
            &[(GUITAR, SOAP), (AMP, 1.0), (GAIN, 1.0), (MASTER, 0.9), (CAB, 3.0), (BOOST, 0.4), (SELECTOR, 4.0), (SPRING, 0.0)],
        ),
        s(
            drive,
            "Crying pedal",
            &[(GUITAR, SINGLE), (AMP, 3.0), (GAIN, 0.55), (WAH_KIND, 1.0), (WAH, 0.4), (SELECTOR, 0.0), (CAB, 2.0), (SPRING, 0.0)],
        )
        .moved(own, 0, 3, WAH, 0.6)
        .moved(own, 1, 1, WAH, 0.25),
        s(
            drive,
            "Lap steel, burning",
            &[
                (GUITAR, LAP),
                (AMP, 1.0),
                (GAIN, 0.75),
                (LEGATO, 2.0),
                (REACH, 12.0),
                (GLIDE, 0.18),
                (VIB_SELF, 0.7),
                (VIB_RATE, 5.6),
                (SPRING, 0.35),
                (TUNING, 8.0),
            ],
        ),
        s(songs, "Around the fire", &[(GUITAR, DREAD), PATTERN, groove("Folk: campfire"), (HAND, 3.0), (MIC, 5.0)]),
        s(songs, "Radio, 105 a minute", &[(GUITAR, AUDI), PATTERN, groove("Pop: radio"), (HAND, 3.0), (MIC, 5.0), (AGE, 0.05)]),
        s(songs, "Big chorus", &[(GUITAR, TWELVE), PATTERN, groove("Pop: big chorus"), (HAND, 3.0), (MIC, 5.0), (MIC_WIDTH, 1.0)]),
        s(songs, "Ballad in three", &[(GUITAR, JUMBO), PATTERN, groove("Folk: waltz with ups"), (HAND, 1.0), (SPREAD, 0.05), (ROOM, 0.25)]),
        s(songs, "Boom chicka", &[(GUITAR, DREAD), PATTERN, groove("Folk: boom chicka"), (HAND, 4.0), (ACCENT, 0.4)]),
        s(songs, "Train leaves at noon", &[(GUITAR, PARLOUR), PATTERN, groove("Folk: train"), (HAND, 4.0), (MIC, 1.0), (AGE, 0.5)]),
        s(songs, "Island", &[(GUITAR, CLASSICAL), PATTERN, groove("Folk: island"), (CAPO, 5.0), (HAND, 1.0), (SPREAD, 0.022)]),
        s(
            songs,
            "Bossa at the window",
            &[(GUITAR, CLASSICAL), PATTERN, groove("Bossa nova"), (STYLE, 2.0), (HAND, 1.0), (SPREAD, 0.004), (ROOM, 0.2)],
        ),
        fx(
            s(songs, "Rumba", &[(GUITAR, FLAMENCO), PATTERN, groove("Rumba"), (HAND, 2.0), (SPREAD, 0.02), (ACTION, 0.2), (STYLE, 1.0)]),
            &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.6), (C::COMP_SPEED, 0.7)],
        ),
        fx(
            s(
                songs,
                "La pompe",
                &[(GUITAR, GYPSY), PATTERN, groove("Swing: pump"), (STYLE, 1.0), (HAND, 5.0), (EDGE, -0.45), (SPREAD, 0.03), (SWING, 0.5)],
            ),
            &[(C::DRIVE, 1.0), (C::DRIVE_KIND, 1.0), (C::DRIVE_AMOUNT, 0.4)],
        ),
        s(songs, "Seven from the Balkans", &[(GUITAR, DREAD), PATTERN, groove("Balkan: seven"), (HAND, 3.0), (TUNING, 1.0)]),
        fx(
            s(
                rhythm,
                "Sixteenths and scratches",
                &[
                    (GUITAR, SINGLE),
                    PATTERN,
                    groove("Funk: sixteen"),
                    (SELECTOR, 3.0),
                    (STYLE, 4.0),
                    (GAIN, 0.45),
                    (SPREAD, 0.008),
                    (HAND, 3.0),
                    (SPRING, 0.05),
                ],
            ),
            &[(C::DRIVE, 1.0), (C::DRIVE_KIND, 1.0), (C::DRIVE_AMOUNT, 0.55)],
        ),
        fx(
            s(
                rhythm,
                "Disco wrist",
                &[
                    (GUITAR, SINGLE),
                    PATTERN,
                    groove("Funk: disco"),
                    (SELECTOR, 1.0),
                    (STYLE, 4.0),
                    (GAIN, 0.45),
                    (SPREAD, 0.007),
                    (HAND, 2.0),
                ],
            ),
            &[
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 1.0),
                (C::DRIVE_AMOUNT, 0.55),
                (C::PHASER, 1.0),
                (C::PHASER_RATE, 0.3),
                (C::PHASER_MIX, 0.35),
            ],
        ),
        fx(
            s(
                rhythm,
                "Wah on two and four",
                &[
                    (GUITAR, SINGLE),
                    PATTERN,
                    groove("Funk: scratch"),
                    (WAH_KIND, 2.0),
                    (WAH, 0.55),
                    (STYLE, 4.0),
                    (GAIN, 0.45),
                    (SPREAD, 0.008),
                ],
            ),
            &[(C::DRIVE, 1.0), (C::DRIVE_KIND, 1.0), (C::DRIVE_AMOUNT, 0.55)],
        ),
        fx(
            s(
                rhythm,
                "Off the beat",
                &[
                    (GUITAR, SOAP),
                    PATTERN,
                    groove("Reggae: skank"),
                    (STYLE, 4.0),
                    (SPREAD, 0.01),
                    (GAIN, 0.25),
                    (TONE, 0.6),
                    (SPRING, 0.4),
                    (PACE, 1.0),
                ],
            ),
            &[
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 1.0),
                (C::DRIVE_AMOUNT, 0.45),
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 3.0),
                (C::DELAY_SYNC, 6.0),
                (C::DELAY_MIX, 0.2),
            ],
        ),
        s(
            rhythm,
            "Four in the bar",
            &[(GUITAR, ARCHTOP), PATTERN, groove("Jazz: four in the bar"), (STYLE, 2.0), (SPREAD, 0.016), (ROOM, 0.25)],
        ),
        s(rhythm, "Shuffle in the cellar", &[(GUITAR, SEMI), PATTERN, groove("Blues: shuffle"), (AMP, 1.0), (GAIN, 0.55), (HAND, 3.0)]),
        s(
            rhythm,
            "Palm muted eighths",
            &[
                (GUITAR, HUMBUCKER),
                PATTERN,
                groove("Rock: palm eighths"),
                (STYLE, 3.0),
                (AMP, 3.0),
                (GAIN, 0.72),
                (CAB, 2.0),
                (SELECTOR, 4.0),
                (SPRING, 0.0),
                (SPREAD, 0.006),
                (HUMAN, 0.15),
            ],
        ),
        s(
            rhythm,
            "Gallop",
            &[
                (GUITAR, HUMBUCKER),
                PATTERN,
                groove("Rock: gallop"),
                (STYLE, 3.0),
                (AMP, 4.0),
                (GAIN, 0.65),
                (CAB, 2.0),
                (SELECTOR, 4.0),
                (SPRING, 0.0),
                (SPREAD, 0.005),
                (HUMAN, 0.1),
                (HAND, 5.0),
                (COIL, 5.0),
            ],
        ),
        s(
            rhythm,
            "Three chords, full speed",
            &[
                (GUITAR, HUMBUCKER),
                PATTERN,
                groove("Rock: punk"),
                (STYLE, 3.0),
                (AMP, 3.0),
                (GAIN, 0.85),
                (CAB, 2.0),
                (SELECTOR, 4.0),
                (SPRING, 0.0),
                (SPREAD, 0.006),
                (PACE, 0.0),
            ],
        ),
        s(rhythm, "Drawn by hand", &[(GUITAR, DREAD), PATTERN, (GROOVE, 0.0), (HAND, 3.0)]).array(
            "strokes",
            [1, 0, 0, 4, 0, 0, 1, 0, 8, 0, 4, 4, 0, 4, 1, 9].iter().map(|x| *x as f32).chain(std::iter::repeat_n(0.0, 16)).collect(),
        ),
        s(
            picked,
            "Thumb goes its own way",
            &[(GUITAR, AUDI), PATTERN, groove("Fingers: thumb and pinch"), (HAND, 1.0), (MIC, 5.0), (CAPO, 2.0)],
        ),
        s(picked, "Lullaby", &[(GUITAR, CLASSICAL), PATTERN, groove("Fingers: lullaby"), (HAND, 1.0), (ROOM, 0.3)]),
        fx(
            s(
                picked,
                "Arpeggios in glass",
                &[(GUITAR, SINGLE), PATTERN, groove("Fingers: sixteenths"), (SELECTOR, 1.0), (HAND, 1.0), (GAIN, 0.22), (PACE, 0.0)],
            ),
            &[(C::CHORUS, 1.0), (C::CHORUS_KIND, 3.0), (C::CHORUS_MIX, 0.4), (C::REVERB, 1.0), (C::REVERB_MIX, 0.3)],
        ),
        s(picked, "Study in up and down", &[(GUITAR, PARLOUR), PATTERN, groove("Fingers: up and down"), (HAND, 2.0), (MIC, 2.0)]),
        s(picked, "Metal rolls", &[(GUITAR, RESONATOR), PATTERN, groove("Fingers: rolling"), (HAND, 6.0), (TUNING, 7.0)]),
        s(
            picked,
            "Trembling nylon",
            &[(GUITAR, CLASSICAL), PATTERN, groove("Fingers: tremolo"), (HAND, 2.0), (ROOM, 0.35), (ROOM_SIZE, 0.6), (ACCENT, 0.7)],
        ),
        fx(
            s(film, "Frozen lake", &[(GUITAR, LOW_EL), (GAIN, 0.3), (SPRING, 0.6), (HAND, 1.0)]),
            &[
                (C::TREM, 1.0),
                (C::TREM_KIND, 1.0),
                (C::TREM_RATE, 4.0),
                (C::TREM_DEPTH, 0.5),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_DECAY, 7.0),
                (C::REVERB_MIX, 0.4),
            ],
        ),
        fx(
            s(film, "Swelling strings", &[(GUITAR, HOLLOW), (EDGE, -0.9), (AMP, 2.0), (GAIN, 0.4), (SYMPATHY, 1.0), (RELEASE, 1.2)]),
            &[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 2.0),
                (C::DELAY_TIME, 0.42),
                (C::DELAY_BACK, 0.55),
                (C::DELAY_MIX, 0.4),
                (C::REVERB, 1.0),
                (C::REVERB_DECAY, 6.0),
                (C::REVERB_MIX, 0.4),
            ],
        ),
        fx(
            s(
                film,
                "Desert at dawn",
                &[(GUITAR, LAP), (LEGATO, 2.0), (REACH, 12.0), (GLIDE, 0.35), (VIB_SELF, 0.5), (GAIN, 0.3), (SPRING, 0.7), (HAND, 7.0)],
            ),
            &hall,
        ),
        fx(
            s(
                film,
                "Harmonics over open strings",
                &[(GUITAR, AUDI), (TUNING, 6.0), (SYMPATHY, 1.0), (RELEASE, 1.6), (HAND, 1.0), (MIC, 5.0), (RING, 1.6)],
            ),
            &hall,
        ),
        s(
            film,
            "Prepared with a paper strip",
            &[(GUITAR, CLASSICAL), (ACTION, 1.0), (PALM, 0.7), (LIFT, 1.0), (SQUEAK, 0.8), (SIZE, 0.7), (HAND, 5.0), (DETUNE, 0.5)],
        ),
        s(
            songs,
            "Strummed on the porch",
            &[(GUITAR, PARLOUR), PATTERN, groove("Country: two step"), (HAND, 4.0), (MIC, 2.0), (AGE, 0.35), (CAPO, 2.0)],
        ),
        s(
            songs,
            "Tapping foot",
            &[(GUITAR, AUDI), PATTERN, groove("Pop: tapping foot"), (HAND, 1.0), (MIC, 5.0), (SPREAD, 0.018), (TUNING, 3.0)],
        ),
        s(
            songs,
            "High strung, behind the singer",
            &[
                (GUITAR, DREAD),
                PATTERN,
                groove("Pop: acoustic duo"),
                (TUNING, 12.0),
                (HAND, 3.0),
                (MIC, 5.0),
                (MIC_WIDTH, 1.0),
                (BRIGHT, 0.2),
            ],
        ),
        s(
            songs,
            "Six eight by candlelight",
            &[(GUITAR, JUMBO), PATTERN, groove("Pop: six eight"), (HAND, 1.0), (SPREAD, 0.045), (ROOM, 0.3), (ROOM_SIZE, 0.6)],
        ),
        s(songs, "Jig", &[(GUITAR, DREAD), PATTERN, groove("Folk: jig"), (TUNING, 5.0), (HAND, 3.0), (SPREAD, 0.012), (ACCENT, 0.8)]),
        s(
            songs,
            "Tangos in the courtyard",
            &[
                (GUITAR, FLAMENCO),
                PATTERN,
                groove("Flamenco: tangos"),
                (HAND, 2.0),
                (SPREAD, 0.03),
                (ACTION, 0.25),
                (MIC, 1.0),
                (ROOM, 0.3),
                (ROOM_SIZE, 0.45),
                (CAPO, 2.0),
            ],
        ),
        s(
            songs,
            "Milonga, midnight",
            &[(GUITAR, CLASSICAL), PATTERN, groove("Milonga"), (HAND, 2.0), (SPREAD, 0.004), (MIC, 1.0), (ROOM, 0.22)],
        ),
        s(
            songs,
            "Eleven steps to the well",
            &[(GUITAR, GYPSY), PATTERN, groove("Balkan: eleven"), (HAND, 5.0), (SPREAD, 0.012), (ACCENT, 0.85)],
        ),
        fx(
            s(
                rhythm,
                "Clav fingers",
                &[
                    (GUITAR, SINGLE),
                    PATTERN,
                    groove("Funk: clav"),
                    (SELECTOR, 1.0),
                    (STYLE, 4.0),
                    (GAIN, 0.5),
                    (AMP, 2.0),
                    (SPREAD, 0.006),
                    (HAND, 2.0),
                    (PLACE, -0.5),
                    (SPRING, 0.0),
                ],
            ),
            &[(C::DRIVE, 1.0), (C::DRIVE_KIND, 1.0), (C::DRIVE_AMOUNT, 0.55)],
        ),
        fx(
            s(
                rhythm,
                "Late train home",
                &[
                    (GUITAR, SEMI),
                    PATTERN,
                    groove("Funk: late night"),
                    (SELECTOR, 3.0),
                    (STYLE, 2.0),
                    (GAIN, 0.4),
                    (TONE, 0.7),
                    (SPREAD, 0.02),
                ],
            ),
            &[
                (C::PHASER, 1.0),
                (C::PHASER_RATE, 0.22),
                (C::PHASER_MIX, 0.45),
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 1.0),
                (C::DRIVE_AMOUNT, 0.55),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 3.0),
                (C::REVERB_MIX, 0.18),
            ],
        ),
        fx(
            s(
                rhythm,
                "Soul on the second beat",
                &[
                    (GUITAR, PLANK),
                    PATTERN,
                    groove("Soul: Memphis"),
                    (SELECTOR, 2.0),
                    (STYLE, 4.0),
                    (GAIN, 0.42),
                    (SPREAD, 0.012),
                    (SPRING, 0.3),
                ],
            ),
            &[(C::DRIVE, 1.0), (C::DRIVE_KIND, 1.0), (C::DRIVE_AMOUNT, 0.55)],
        ),
        s(
            rhythm,
            "Garage, one microphone",
            &[
                (GUITAR, HOLLOW),
                PATTERN,
                groove("Rock: garage"),
                (AMP, 1.0),
                (GAIN, 0.8),
                (MASTER, 0.8),
                (CAB, 1.0),
                (CAB_FAR, 0.8),
                (SELECTOR, 4.0),
                (SPREAD, 0.012),
                (HAND, 5.0),
            ],
        ),
        s(
            rhythm,
            "Breakdown in drop C",
            &[
                (GUITAR, LOW_EL),
                PATTERN,
                groove("Rock: breakdown"),
                (STYLE, 3.0),
                (COIL, 5.0),
                (AMP, 4.0),
                (GAIN, 0.8),
                (CAB, 2.0),
                (SELECTOR, 4.0),
                (SPRING, 0.0),
                (SPREAD, 0.004),
                (HAND, 5.0),
                (HUMAN, 0.1),
                (BOOST, 0.3),
            ],
        ),
        s(
            rhythm,
            "Riff over two bars",
            &[
                (GUITAR, HUMBUCKER),
                PATTERN,
                groove("Rock: riff over two bars"),
                (STYLE, 3.0),
                (AMP, 3.0),
                (GAIN, 0.68),
                (CAB, 2.0),
                (SELECTOR, 4.0),
                (SPRING, 0.0),
                (SPREAD, 0.007),
            ],
        ),
        s(
            rhythm,
            "Boogie box",
            &[
                (GUITAR, JAZZ),
                PATTERN,
                groove("Blues: boogie"),
                (AMP, 1.0),
                (GAIN, 0.6),
                (SELECTOR, 0.0),
                (HAND, 6.0),
                (STYLE, 0.0),
                (SPRING, 0.1),
            ],
        ),
        fx(
            s(
                rhythm,
                "Bubble",
                &[
                    (GUITAR, SINGLE),
                    PATTERN,
                    groove("Reggae: bubble"),
                    (SELECTOR, 0.0),
                    (STYLE, 4.0),
                    (GAIN, 0.3),
                    (TONE, 0.45),
                    (SPREAD, 0.006),
                    (PALM, 0.7),
                ],
            ),
            &[(C::REVERB, 1.0), (C::REVERB_KIND, 1.0), (C::REVERB_MIX, 0.2)],
        ),
        s(
            picked,
            "Ragtime thumb",
            &[(GUITAR, PARLOUR), PATTERN, groove("Fingers: ragtime"), (HAND, 6.0), (MIC, 1.0), (AGE, 0.4), (SWING, 0.25), (SWING_ON, 1.0)],
        ),
        s(
            picked,
            "Five in the rain",
            &[(GUITAR, AUDI), PATTERN, groove("Fingers: in five"), (HAND, 1.0), (MIC, 5.0), (TUNING, 5.0), (ROOM, 0.35), (ROOM_SIZE, 0.7)],
        ),
        s(
            picked,
            "Baroque suite",
            &[
                (GUITAR, CLASSICAL),
                PATTERN,
                groove("Fingers: baroque"),
                (HAND, 2.0),
                (TUNING, 11.0),
                (CAPO, 3.0),
                (ROOM, 0.3),
                (ROOM_SIZE, 0.65),
            ],
        ),
        fx(
            s(
                picked,
                "Cascades on twelve",
                &[(GUITAR, TWELVE), PATTERN, groove("Fingers: cascades"), (HAND, 1.0), (MIC, 5.0), (MIC_WIDTH, 1.0), (PACE, 0.0)],
            ),
            &plate,
        ),
        s(
            picked,
            "Bachata lead-in",
            &[(GUITAR, CLASSICAL), PATTERN, groove("Bachata"), (HAND, 3.0), (EDGE, 0.35), (SPREAD, 0.004), (MIC, 1.0), (BRIGHT, 0.25)],
        ),
        fx(
            s(
                film,
                "Reversed road",
                &[(GUITAR, PLANK), (EDGE, -1.0), (LEGATO, 2.0), (REACH, 7.0), (GLIDE, 0.25), (GAIN, 0.45), (AMP, 1.0), (SPRING, 0.5)],
            ),
            &[
                (C::DELAY, 1.0),
                (C::DELAY_KIND, 1.0),
                (C::DELAY_TIME, 0.55),
                (C::DELAY_BACK, 0.6),
                (C::DELAY_MIX, 0.45),
                (C::PHASER, 1.0),
                (C::PHASER_RATE, 0.08),
                (C::PHASER_MIX, 0.5),
            ],
        ),
        fx(
            s(
                film,
                "Shipwreck",
                &[(GUITAR, LOW_BOX), (TUNING, 9.0), (DETUNE, 0.9), (AGE, 0.9), (SYMPATHY, 1.0), (PLACE, -0.8), (HAND, 5.0), (ACTION, 0.35)],
            ),
            &[
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 1.0),
                (C::DRIVE_AMOUNT, 0.5),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 2.0),
                (C::REVERB_DECAY, 5.0),
                (C::REVERB_MIX, 0.4),
            ],
        ),
        s(
            film,
            "Music box made of strings",
            &[(GUITAR, TWELVE), (CAPO, 12.0), (HAND, 2.0), (PLACE, -0.6), (SIZE, 0.6), (RING, 0.7), (MIC, 5.0), (ROOM, 0.3)],
        ),
        s(
            film,
            "Low strings alone",
            &[(GUITAR, LOW_BOX), (HAND, 7.0), (MIC, 1.0), (SIZE, 1.25), (ROOM, 0.35), (ROOM_SIZE, 0.8), (VIB_SELF, 0.2)],
        )
        .array("each_level", vec![3.0, 2.0, 0.0, -6.0, -9.0, -12.0])
        .array("each_ring", vec![1.0, 0.8, 0.5, 0.0, 0.0, 0.0])
        .array("each_pitch", vec![-5.0, 0.0, 0.0, 0.0, 0.0, 0.0]),
    ]
}
