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
    ("Dark nylon loop", 2.0),
    ("Spanish plucks for a drill beat", 9.5),
    ("Twelve strings at midnight", 6.0),
    ("Slid into, tuned down", 12.0),
    ("Picked in sixteenths", 5.0),
    ("Low strings, distorted and far", -11.0),
    ("Dusty jazz box", 3.5),
    ("Bedroom strings on cassette", 12.5),
    ("Emo arpeggio", 10.5),
    ("Emo lead, clean and wet", 3.5),
    ("Chopped guitar sample", 3.5),
    ("Tape slowed to half", 0.5),
    ("Neo soul chords", 13.0),
    ("Lazy strums and vinyl", 12.0),
    ("Plucks for a house loop", 12.0),
    ("Island house, nylon", 8.5),
    ("Strums under the kick", 16.5),
    ("Highlife, two clean strings", 11.0),
    ("Afro pop lead", 16.0),
    ("Bright pop layer, high strung", 8.0),
    ("Reggaeton strings", 6.0),
    ("Muted sixteenths", 20.0),
    ("Slinky, phase and spring", 18.0),
    ("Up strokes, church on Sunday", 15.5),
    ("Octaves with the thumb", 12.0),
    ("Late night, two bars", 10.0),
    ("Wah that follows the touch", 10.0),
    ("Slide on an open tuning", 19.0),
    ("Hammered and tapped, open D", 19.5),
    ("Fast bluegrass", -1.0),
    ("Slow air, let everything ring", 21.5),
    ("Bolero, lights low", 3.0),
    ("Flamenco fan", 9.0),
    ("Nylon through a chorus", 6.0),
    ("Glass and dotted echo", 2.0),
    ("Spy theme", 6.0),
    ("Eighties, chorus and compressor", 10.5),
    ("Gold foil and slap echo", -2.5),
    ("Fuzz with a broken battery", 15.5),
    ("Punk, one take", -11.5),
    ("Wall behind the chorus", -14.0),
    ("Lead with a long echo", -11.0),
    ("Slow and heavy", -11.0),
    ("Bowl of light", -2.5),
    ("Backwards guitar", -6.5),
    ("Harmonics in a cave", 0.5),
    ("Lap steel over the desert", 21.5),
    ("Tremolo picked in the distance", -5.0),
    ("Rust and rain", 7.0),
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
        // On all of these macro 1 opens the sound, macro 2 lets it ring and macro 3 turns up the amp.
        Preset::new(bank, name)
            .with(set)
            .fx(own, &rack.concat())
            .moved(own, 3, 10, BRIGHT, 0.4)
            .moved(own, 4, 11, RING, 0.4)
            .moved(own, 5, 12, GAIN, 0.5)
    };
    let (dark, dust, pop) = ("Trap and drill", "Lo-fi and emo", "House and pop");
    let (funk, air) = ("Funk and soul", "Ambient");
    let (steel, nylon, clean, drives) = ("Steel strings", "Nylon strings", "Electric, clean", "Electric, driven");
    let slide = |reach: f32, time: f32| [(LEGATO, 2.0), (REACH, reach), (GLIDE, time)];
    let with = |a: &[(P, f32)], b: &[(P, f32)]| -> Vec<(P, f32)> { a.iter().chain(b).copied().collect() };
    vec![
        // ---- trap and drill ----
        s(
            dark,
            "Dark nylon loop",
            &[(GUITAR, CLASSICAL), (HAND, 1.0), (PLACE, -0.4), (BRIGHT, -0.5), (RING, 0.7), (ROOM, 0.0), (MIC, 2.0)],
            &[tape(0.45, 0.35), eq(2.0, 2.0, 500.0, -7.0, 70.0), space(2.0, 0.28, 3.0, 0.3)],
        ),
        s(
            dark,
            "Spanish plucks for a drill beat",
            &[(GUITAR, FLAMENCO), (HAND, 2.0), (PLACE, 0.5), (EDGE, 0.4), (RING, 0.4), (ROOM, 0.0), (SQUEAK, 0.0)],
            &[tape(0.4, 0.6), echo(2.0, 8.0, 0.4, 0.3, 0.4), space(2.0, 0.24, 2.6, 0.4)],
        ),
        s(
            dark,
            "Clean electric, minor key",
            &[(GUITAR, SINGLE), (SELECTOR, 0.0), (ROUTE, 2.0), (TONE, 0.6), (RING, 1.2)],
            &[tape(0.4, 0.45), chorus(0.0, 0.5, 0.6, 0.6), echo(1.0, 8.0, 0.35, 0.22, 0.35), space(2.0, 0.34, 3.6, 0.35)],
        ),
        s(
            dark,
            "Twelve strings at midnight",
            &[(GUITAR, TWELVE), (HAND, 1.0), (BRIGHT, -0.3), (TUNING, 3.0), (ROOM, 0.0), (DETUNE, 0.4)],
            &[eq(-4.0, 0.0, 900.0, -4.0, 110.0), space(4.0, 0.42, 5.0, 0.25)],
        ),
        s(
            dark,
            "Slid into, tuned down",
            &with(&slide(12.0, 0.12), &[(GUITAR, HUMBUCKER), (TUNING, 4.0), (ROUTE, 2.0), (TONE, 0.5), (VIB_SELF, 0.3)]),
            &[drive(0.0, 0.4, 0.45), echo(1.0, 9.0, 0.35, 0.22, 0.3), space(2.0, 0.3, 3.0, 0.3)],
        ),
        s(
            dark,
            "Plucked harp, detuned",
            &[(GUITAR, CLASSICAL), (CAPO, 7.0), (HAND, 2.0), (PLACE, 0.8), (SIZE, 0.7), (ROOM, 0.0), (DETUNE, 0.8)],
            &[chorus(3.0, 0.5, 0.9, 0.8), tape(0.35, 0.5), space(5.0, 0.35, 5.0, 0.35)],
        ),
        s(
            dark,
            "Picked in sixteenths",
            &[(GUITAR, CLASSICAL), PATTERN, groove("Fingers: sixteenths"), (HAND, 2.0), (RING, 0.6), (ROOM, 0.0)],
            &[tape(0.5, 0.4), eq(-3.0, 2.0, 900.0, -4.0, 100.0), space(2.0, 0.28, 3.0, 0.3)],
        ),
        s(
            dark,
            "Low strings, distorted and far",
            &[(GUITAR, LOW_EL), (HAND, 5.0), (ROUTE, 3.0), (AMP, 3.0), (GAIN, 0.6), (CAB, 2.0), (CAB_FAR, 0.9)],
            &[eq(0.0, 0.0, 900.0, -8.0, 60.0), space(4.0, 0.45, 5.0, 0.25)],
        ),
        // ---- lo-fi and emo ----
        s(
            dust,
            "Dusty jazz box",
            &[(GUITAR, JAZZ), (HAND, 7.0), (ROUTE, 3.0), (AMP, 1.0), (TONE, 0.35), (GAIN, 0.3)],
            &[eq(0.0, 3.0, 650.0, -14.0, 100.0), crush(0.4, 0.4), comp(0.6, 0.6)],
        ),
        s(
            dust,
            "Bedroom strings on cassette",
            &[(GUITAR, PARLOUR), (HAND, 1.0), (AGE, 0.7), (SQUEAK, 0.7), (MIC, 0.0), (ROOM, 0.25), (ROOM_SIZE, 0.05)],
            &[tape(0.6, 0.35), chorus(0.0, 0.5, 0.8, 0.8), eq(2.0, 0.0, 900.0, -8.0, 90.0)],
        ),
        s(
            dust,
            "Emo arpeggio",
            &[
                (GUITAR, SINGLE),
                PATTERN,
                groove("Fingers: up and down"),
                (SELECTOR, 1.0),
                (HAND, 4.0),
                (ROUTE, 3.0),
                (GAIN, 0.42),
                (TUNING, 5.0),
            ],
            &[chorus(0.0, 0.8, 0.5, 0.5), space(3.0, 0.3, 2.6, 0.6)],
        ),
        s(
            dust,
            "Emo lead, clean and wet",
            &with(
                &slide(3.0, 0.06),
                &[(GUITAR, SEMI), (SELECTOR, 5.0), (HAND, 4.0), (ROUTE, 3.0), (AMP, 2.0), (GAIN, 0.36), (VIB_SELF, 0.25)],
            ),
            &[echo(1.0, 8.0, 0.4, 0.3, 0.5), chorus(3.0, 0.5, 0.5, 0.5), space(2.0, 0.36, 3.6, 0.6)],
        ),
        s(
            dust,
            "Chopped guitar sample",
            &[(GUITAR, ARCHTOP), CHORDS, (HAND, 4.0), (AGE, 0.6), (MIC, 3.0)],
            &[eq(-12.0, 5.0, 1100.0, -16.0, 240.0), crush(0.42, 0.45), pulse(1.0, 7.0, 0.85)],
        ),
        s(
            dust,
            "Tape slowed to half",
            &[(GUITAR, DREAD), CHORDS, (TUNING, 3.0), (SIZE, 1.5), (BRIGHT, -0.7), (RING, 1.8), (SPREAD, 0.09), (HOLD, 1.0)],
            &[tape(0.5, 0.25), chorus(0.0, 0.22, 1.0, 0.8), space(4.0, 0.3, 4.0, 0.2)],
        ),
        s(
            dust,
            "Neo soul chords",
            &[(GUITAR, SINGLE), PATTERN, groove("Neo soul"), (SELECTOR, 1.0), (HAND, 1.0), (ROUTE, 2.0), (TONE, 0.7), (SWING, 0.25)],
            &[comp(0.8, 0.8), chorus(3.0, 0.5, 0.4, 0.4), space(0.0, 0.16, 0.7, 0.5)],
        ),
        s(
            dust,
            "Lazy strums and vinyl",
            &[(GUITAR, CLASSICAL), PATTERN, groove("Hip hop: lazy"), (HAND, 7.0), (BRIGHT, -0.2), (HUMAN, 0.8)],
            &[eq(-2.0, 4.0, 800.0, -12.0, 130.0), tape(0.55, 0.4), comp(0.6, 0.5)],
        ),
        // ---- house and pop ----
        s(
            pop,
            "Plucks for a house loop",
            &[(GUITAR, SINGLE), (SELECTOR, 3.0), (HAND, 4.0), (ROUTE, 2.0), (RING, 0.3), (RELEASE, 0.03), (EDGE, 0.3)],
            &[comp(0.9, 0.9), eq(-8.0, 0.0, 900.0, 5.0, 180.0), echo(2.0, 8.0, 0.35, 0.24, 0.6), space(3.0, 0.16, 1.4, 0.7)],
        ),
        s(
            pop,
            "Island house, nylon",
            &[(GUITAR, CLASSICAL), (HAND, 2.0), (EDGE, 0.5), (PLACE, 0.3), (RING, 0.5), (ROOM, 0.0), (SQUEAK, 0.0)],
            &[comp(0.8, 0.8), eq(-6.0, 0.0, 900.0, 4.0, 130.0), echo(1.0, 8.0, 0.4, 0.25, 0.6), space(2.0, 0.2, 2.0, 0.6)],
        ),
        s(
            pop,
            "Strums under the kick",
            &[(GUITAR, DREAD), PATTERN, groove("Pop: sixteenths"), (HAND, 3.0), (ROOM, 0.0), (HUMAN, 0.1)],
            &[comp(0.8, 0.8), eq(-12.0, 0.0, 900.0, 5.0, 260.0), pulse(1.0, 5.0, 0.95)],
        ),
        s(
            pop,
            "Highlife, two clean strings",
            &[(GUITAR, SINGLE), PATTERN, groove("Calypso"), (SELECTOR, 5.0), (CAPO, 5.0), (HAND, 4.0), (ROUTE, 2.0), (RING, 0.6)],
            &[comp(0.8, 0.9), echo(1.0, 10.0, 0.2, 0.18, 0.6), space(3.0, 0.18, 1.5, 0.7)],
        ),
        s(
            pop,
            "Afro pop lead",
            &with(
                &slide(2.0, 0.04),
                &[(GUITAR, SINGLE), (SELECTOR, 1.0), (HAND, 4.0), (ROUTE, 3.0), (GAIN, 0.3), (CAPO, 2.0), (RING, 0.7)],
            ),
            &[comp(0.7, 0.8), chorus(0.0, 1.2, 0.4, 0.4), echo(2.0, 9.0, 0.3, 0.2, 0.5), space(3.0, 0.2, 1.6, 0.6)],
        ),
        s(
            pop,
            "Bright pop layer, high strung",
            &[(GUITAR, AUDI), CHORDS, (TUNING, 12.0), (HAND, 3.0), (BRIGHT, 0.4), (MIC, 5.0), (MIC_WIDTH, 1.0), (ROOM, 0.0)],
            &[comp(0.6, 0.6), eq(-14.0, 0.0, 900.0, 6.0, 300.0), chorus(3.0, 0.5, 0.6, 0.6)],
        ),
        s(
            pop,
            "Reggaeton strings",
            &[(GUITAR, CLASSICAL), PATTERN, groove("Reggaeton"), (HAND, 3.0), (RING, 0.5), (ROOM, 0.05)],
            &[comp(0.7, 0.8), eq(-4.0, 3.0, 1500.0, 2.0, 120.0), echo(2.0, 8.0, 0.25, 0.15, 0.5)],
        ),
        // ---- funk and soul ----
        s(
            funk,
            "Muted sixteenths",
            &[(GUITAR, SINGLE), PATTERN, groove("Funk: chicken"), (SELECTOR, 1.0), (HAND, 3.0), (ROUTE, 2.0)],
            &[drive(0.0, 0.5, 0.8), comp(1.0, 0.95), eq(-8.0, 3.0, 2200.0, 3.0, 200.0)],
        ),
        s(
            funk,
            "Slinky, phase and spring",
            &[(GUITAR, SEMI), PATTERN, groove("Funk: slinky"), (SELECTOR, 6.0), (HAND, 4.0), (ROUTE, 3.0), (GAIN, 0.4), (SPRING, 0.5)],
            &[phaser(0.5, 0.7, 0.5, 0.7), comp(0.9, 0.9)],
        ),
        s(
            funk,
            "Up strokes, church on Sunday",
            &[(GUITAR, HOLLOW), PATTERN, groove("Soul: up strokes"), (HAND, 4.0), (ROUTE, 3.0), (AMP, 1.0), (GAIN, 0.45)],
            &[sway(1.0, 5.4, 0.5), comp(0.7, 0.7), space(3.0, 0.2, 1.6, 0.5)],
        ),
        s(
            funk,
            "Octaves with the thumb",
            &[(GUITAR, JAZZ), (HAND, 7.0), (ROUTE, 3.0), (TONE, 0.55), (GAIN, 0.38), (RING, 0.8)],
            &[chorus(3.0, 0.5, 0.2, 0.5), comp(0.6, 0.7), space(0.0, 0.2, 0.6, 0.5)],
        ),
        s(
            funk,
            "Late night, two bars",
            &[(GUITAR, PLANK), PATTERN, groove("Funk: late night"), (SELECTOR, 0.0), (HAND, 1.0), (ROUTE, 2.0), (TONE, 0.6)],
            &[drive(0.0, 0.4, 0.6), comp(0.9, 0.8), echo(1.0, 8.0, 0.35, 0.22, 0.4), space(3.0, 0.2, 2.0, 0.5)],
        ),
        s(
            funk,
            "Wah that follows the touch",
            &[(GUITAR, SINGLE), (SELECTOR, 4.0), (HAND, 4.0), (ROUTE, 3.0), (WAH_KIND, 2.0), (WAH, 0.7), (GAIN, 0.5), (RING, 0.6)],
            &[comp(0.7, 0.8)],
        ),
        // ---- steel ----
        s(
            steel,
            "Slide on an open tuning",
            &with(
                &slide(12.0, 0.16),
                &[(GUITAR, DREAD), (TUNING, 7.0), (HAND, 6.0), (ACTION, 0.0), (VIB_SELF, 0.6), (VIB_DEPTH, 60.0), (VIB_RATE, 6.0)],
            ),
            &[comp(0.8, 0.6), drive(0.0, 0.4, 0.6)],
        ),
        s(
            steel,
            "Hammered and tapped, open D",
            &[
                (GUITAR, AUDI),
                (TUNING, 6.0),
                (LEGATO, 1.0),
                (REACH, 12.0),
                (HAND, 6.0),
                (SYMPATHY, 1.0),
                (RING, 1.4),
                (ROOM, 0.3),
                (ROOM_SIZE, 0.6),
            ],
            &[eq(0.0, 0.0, 900.0, 0.0, 60.0), comp(0.8, 0.7)],
        ),
        s(
            steel,
            "Fast bluegrass",
            &[(GUITAR, DREAD), PATTERN, groove("Country: fast bluegrass"), (HAND, 5.0), (BRIGHT, 0.25), (CAPO, 2.0), (ROOM, 0.05)],
            &[],
        ),
        s(
            steel,
            "Slow air, let everything ring",
            &[
                (GUITAR, JUMBO),
                PATTERN,
                groove("Pop: lots of air"),
                (HAND, 7.0),
                (RING, 2.4),
                (SPREAD, 0.12),
                (HOLD, 1.0),
                (ROOM, 0.4),
                (ROOM_SIZE, 0.8),
            ],
            &[comp(0.7, 0.4)],
        ),
        // ---- nylon ----
        s(
            nylon,
            "Bolero, lights low",
            &[(GUITAR, CLASSICAL), PATTERN, groove("Bolero"), (HAND, 7.0), (PLACE, -0.3), (ROOM, 0.25)],
            &[tape(0.4, 0.5), space(1.0, 0.2, 1.4, 0.4)],
        ),
        s(
            nylon,
            "Flamenco fan",
            &[(GUITAR, FLAMENCO), PATTERN, groove("Rumba: fan"), (HAND, 2.0), (BRIGHT, 0.25), (ACTION, 0.25), (ROOM, 0.15)],
            &[tape(0.4, 0.7)],
        ),
        s(
            nylon,
            "Nylon through a chorus",
            &[(GUITAR, CLASSICAL), (HAND, 1.0), (ROUTE, 2.0), (COIL, 8.0), (RING, 1.3)],
            &[chorus(1.0, 0.5, 0.7, 0.7), space(3.0, 0.28, 2.4, 0.6)],
        ),
        // ---- electric, clean ----
        s(
            clean,
            "Glass and dotted echo",
            &[(GUITAR, SINGLE), (SELECTOR, 3.0), (HAND, 4.0), (ROUTE, 3.0), (AMP, 2.0), (GAIN, 0.32), (TREBLE, 0.7)],
            &[echo(1.0, 8.0, 0.5, 0.45, 0.6), space(2.0, 0.2, 2.4, 0.6)],
        ),
        s(
            clean,
            "Spy theme",
            &[(GUITAR, HOLLOW), (SELECTOR, 4.0), (HAND, 5.0), (ROUTE, 3.0), (PLACE, 0.6), (SPRING, 0.85), (GAIN, 0.42)],
            &[sway(1.0, 6.2, 0.65)],
        ),
        s(
            clean,
            "Eighties, chorus and compressor",
            &[(GUITAR, SINGLE), CHORDS, (SELECTOR, 3.0), (HAND, 3.0), (ROUTE, 2.0), (SPREAD, 0.02)],
            &[comp(0.9, 0.7), chorus(1.0, 0.9, 0.9, 0.9), eq(-5.0, 0.0, 900.0, 5.0, 120.0), space(3.0, 0.24, 1.8, 0.8)],
        ),
        s(
            clean,
            "Gold foil and slap echo",
            &[(GUITAR, SOAP), (COIL, 6.0), (SELECTOR, 2.0), (HAND, 6.0), (ROUTE, 3.0), (AMP, 1.0), (GAIN, 0.5), (STRINGS_, 8.0)],
            &[echo(1.0, 10.0, 0.12, 0.35, 0.5)],
        ),
        // ---- electric, driven ----
        s(
            drives,
            "Fuzz with a broken battery",
            &[(GUITAR, HUMBUCKER), (ROUTE, 2.0), (SELECTOR, 0.0), (RING, 0.8)],
            &[drive(2.0, 0.85, 0.4), eq(0.0, 3.0, 1000.0, -5.0, 80.0), space(0.0, 0.14, 0.6, 0.5)],
        ),
        s(
            drives,
            "Punk, one take",
            &[(GUITAR, SOAP), PATTERN, groove("Rock: punk"), (STYLE, 3.0), (HAND, 5.0), (ROUTE, 3.0), (AMP, 3.0), (GAIN, 0.75), (CAB, 2.0)],
            &[],
        ),
        s(
            drives,
            "Wall behind the chorus",
            &[
                (GUITAR, HUMBUCKER),
                CHORDS,
                (STYLE, 3.0),
                (TUNING, 1.0),
                (HAND, 5.0),
                (ROUTE, 3.0),
                (AMP, 4.0),
                (GAIN, 0.7),
                (CAB, 2.0),
                (HOLD, 1.0),
            ],
            &[chorus(3.0, 0.5, 0.9, 0.9), space(2.0, 0.16, 1.8, 0.5), vec![(C::WIDTH, 1.6)]],
        ),
        s(
            drives,
            "Lead with a long echo",
            &with(
                &slide(4.0, 0.07),
                &[(GUITAR, HUMBUCKER), (SELECTOR, 4.0), (HAND, 5.0), (ROUTE, 3.0), (AMP, 4.0), (GAIN, 0.6), (VIB_SELF, 0.5), (BOOST, 0.5)],
            ),
            &[echo(1.0, 5.0, 0.45, 0.35, 0.4), space(2.0, 0.24, 3.0, 0.5)],
        ),
        s(
            drives,
            "Slow and heavy",
            &[
                (GUITAR, LOW_EL),
                PATTERN,
                groove("Rock: slow and heavy"),
                (STYLE, 3.0),
                (TUNING, 4.0),
                (HAND, 5.0),
                (ROUTE, 3.0),
                (AMP, 4.0),
                (GAIN, 0.85),
                (CAB, 2.0),
                (BASS, 0.7),
            ],
            &[],
        ),
        // ---- ambient ----
        s(
            air,
            "Bowl of light",
            &[(GUITAR, SINGLE), (SELECTOR, 0.0), (HAND, 1.0), (ROUTE, 2.0), (RING, 2.4), (EDGE, -0.8), (SCRATCH, 0.0)],
            &[lfo(4.0, 2.0), chorus(1.0, 0.3, 0.8, 0.7), echo(2.0, 5.0, 0.6, 0.4, 0.5), space(5.0, 0.55, 10.0, 0.6)],
        )
        .moved(own, 0, 1, LEVEL, 0.25),
        s(
            air,
            "Backwards guitar",
            &[(GUITAR, DREAD), CHORDS, (RING, 2.2), (HOLD, 1.0), (SCRATCH, 0.1), (ROOM, 0.0)],
            &[lfo(5.0, 2.0), echo(1.0, 7.0, 0.3, 0.2, 0.4), space(3.0, 0.4, 3.6, 0.6)],
        )
        .moved(own, 0, 1, LEVEL, 0.3),
        s(
            air,
            "Harmonics in a cave",
            &[(GUITAR, TWELVE_EL), (EDGE, -1.0), (PLACE, 0.7), (HAND, 2.0), (ROUTE, 2.0), (RING, 2.0), (CAPO, 5.0)],
            &[echo(2.0, 9.0, 0.6, 0.35, 0.7), space(5.0, 0.5, 9.0, 0.8)],
        ),
        s(
            air,
            "Lap steel over the desert",
            &with(
                &slide(12.0, 0.35),
                &[(GUITAR, LAP), (HAND, 6.0), (ROUTE, 3.0), (GAIN, 0.5), (VIB_SELF, 0.5), (VIB_RATE, 4.5), (RING, 2.0)],
            ),
            &[comp(0.9, 0.4), echo(1.0, 5.0, 0.5, 0.3, 0.4), space(2.0, 0.45, 6.0, 0.5)],
        ),
        s(
            air,
            "Tremolo picked in the distance",
            &[
                (GUITAR, SOAP),
                PATTERN,
                groove("Rock: tremolo"),
                (HAND, 4.0),
                (ROUTE, 3.0),
                (GAIN, 0.6),
                (CAB_FAR, 1.0),
                (RING, 1.6),
                (STYLE, 4.0),
            ],
            &[echo(1.0, 8.0, 0.5, 0.35, 0.4), space(5.0, 0.55, 8.0, 0.45)],
        ),
        s(
            air,
            "Rust and rain",
            &[(GUITAR, RESONATOR), (HAND, 6.0), (AGE, 1.0), (ACTION, 0.6), (DETUNE, 1.0), (SYMPATHY, 1.0), (ROOM, 0.3), (ROOM_SIZE, 0.9)],
            &[crush(0.3, 0.6), echo(1.0, 5.0, 0.65, 0.4, 0.25), space(5.0, 0.35, 6.0, 0.3)],
        ),
    ]
}
