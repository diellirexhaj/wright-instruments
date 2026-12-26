//! The built-in sounds of Echowright.

use super::face::rhythm;
use super::{
    DEFS, FIELDS,
    P::{self, *},
    TABLE, TAPS, styles,
};
use wright_core::Preset;
use wright_core::common::C;

/// Number of a machine by its name, so that the list may grow.
fn at(name: &str) -> f32 {
    styles::NAMES.iter().position(|n| *n == name).unwrap_or(0) as f32
}

/// Beats as the list of the framework counts them.
const FREE: f32 = 0.0;
const TWO_BARS: f32 = 2.0;
const BAR: f32 = 3.0;
const HALF: f32 = 4.0;
const QUARTER: f32 = 5.0;
const TRIPLET: f32 = 6.0;
const EIGHTH: f32 = 7.0;
const DOTTED: f32 = 8.0;
const EIGHTH_T: f32 = 9.0;
const SIXTEENTH: f32 = 10.0;

/// Heads given as place in sixteenths, level, side and tone.
fn heads(all: &[(f32, f32, f32, f32)]) -> Vec<f32> {
    let mut t = vec![0.0; TAPS * FIELDS];
    for (k, (place, level, pan, tone)) in all.iter().enumerate().take(TAPS) {
        t[k * FIELDS..(k + 1) * FIELDS].copy_from_slice(&[place / 16.0, *level, *pan, *tone]);
    }
    t
}

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, machine: &str, set: &[(P, f32)]| Preset::new(bank, name).with(&[(STYLE, at(machine))]).with(set);
    // Patterns: one table of heads each.
    let p = |bank: &str, name: &str, machine: &str, table: Vec<f32>, set: &[(P, f32)]| {
        Preset::new(bank, name).with(&[(STYLE, at(machine)), (MODE, 3.0)]).with(set).array(TABLE, table)
    };
    let tape = "Tape and drum";
    let dub = "Dub";
    let chip = "Buckets and oil";
    let bits = "Numbers";
    let vocal = "For voices";
    let guitar = "For guitars";
    let short = "Short and double";
    let rhythm_bank = "Patterns";
    let cloud = "Clouds";
    let odd = "Odd machines";
    let moved = |p: Preset, slot: usize, source: usize, to: P, amount: f32| p.moved(DEFS.len(), slot, source, to, amount);
    let beats = "For beats";
    let synth = "Synths and keys";
    vec![
        s(tape, "Quarter on tape", "Tape loop, tubes", &[]),
        s(
            tape,
            "Old green box",
            "Tape loop, transistors",
            &[(SYNC1, DOTTED), (FEEDBACK, 0.5), (DRIVE, 0.25), (AGE, 1.3), (HISS, 0.35), (MIX, 0.34)],
        ),
        s(tape, "Three rounds and gone", "Studio tape", &[(FEEDBACK, 0.28), (HIGH, 6500.0), (MIX, 0.26)]),
        s(tape, "Half speed, half time", "Studio tape, half speed", &[(SYNC1, HALF), (FEEDBACK, 0.4), (LOW, 160.0), (MIX, 0.3)]),
        s(tape, "Steel wheel", "Magnetic drum", &[(MODE, 3.0), (PAT_SYNC, HALF), (FEEDBACK, 0.35), (MIX, 0.34)])
            .array(TABLE, rhythm(&[4, 8, 12, 16])),
        s(tape, "Hot valves on the wheel", "Magnetic drum, tubes", &[(SYNC1, DOTTED), (DRIVE, 0.45), (FEEDBACK, 0.52), (MIX, 0.32)]),
        s(tape, "Tape on its last legs", "Tape loop, worn out", &[(FEEDBACK, 0.55), (AGE, 1.6), (HISS, 0.5), (MIX, 0.38)]),
        s(tape, "Mixtape", "Cassette", &[(SYNC1, EIGHTH), (SWING, 0.32), (FEEDBACK, 0.45), (HISS, 0.4), (MIX, 0.32)]),
        s(
            dub,
            "Dub siren tail",
            "Tape loop, transistors",
            &[(SYNC1, DOTTED), (FEEDBACK, 0.86), (LOW, 260.0), (HIGH, 3400.0), (EDGE, 1.3), (DRIVE, 0.4), (MIX, 0.36)],
        ),
        moved(
            s(
                dub,
                "Snare into the hills",
                "Tape loop, tubes",
                &[(MODE, 2.0), (SYNC1, DOTTED), (FEEDBACK, 0.78), (LOW, 420.0), (HIGH, 4800.0), (SPREAD, 1.4), (MIX, 0.36)],
            ),
            0,
            1,
            HIGH,
            -0.2,
        ),
        s(
            dub,
            "It keeps going by itself",
            "Magnetic drum, tubes",
            &[(FEEDBACK, 1.06), (LOW, 220.0), (HIGH, 2800.0), (EDGE, 1.6), (DUCK, 9.0), (DUCK_AT, -34.0), (MIX, 0.24)],
        ),
        s(
            dub,
            "Steppers",
            "Tape loop, transistors",
            &[(SYNC1, EIGHTH_T), (FEEDBACK, 0.7), (LOW, 180.0), (HIGH, 2600.0), (ACCENT, 0.4), (MIX, 0.36)],
        ),
        moved(
            s(
                dub,
                "Hand on the high cut",
                "Bucket brigade, long",
                &[(SYNC1, DOTTED), (FEEDBACK, 0.82), (HIGH, 1300.0), (EDGE, 3.0), (LOW, 120.0), (MIX, 0.36)],
            )
            .fx(DEFS.len(), &[(C::LFO1_RATE, 0.09)]),
            0,
            1,
            HIGH,
            0.3,
        ),
        s(chip, "Round and dark", "Bucket brigade", &[(TIME, 0.33), (SYNC1, FREE), (FEEDBACK, 0.42), (MOD, 0.0012), (MIX, 0.36)]),
        s(
            chip,
            "Slow clock",
            "Bucket brigade, long",
            &[(TIME, 0.55), (SYNC1, FREE), (FEEDBACK, 0.6), (MOD, 0.002), (MOD_RATE, 0.35), (MIX, 0.38)],
        ),
        s(
            chip,
            "Leaking pedal",
            "Bucket brigade, cheap",
            &[(TIME, 0.26), (SYNC1, FREE), (FEEDBACK, 0.72), (DRIVE, 0.3), (HISS, 0.5), (MIX, 0.38)],
        ),
        s(
            chip,
            "Chorus and echo",
            "Bucket brigade, bright",
            &[(SYNC1, EIGHTH), (FEEDBACK, 0.36), (MOD, 0.0042), (MOD_RATE, 0.7), (MOD_PHASE, 180.0), (MIX, 0.4)],
        ),
        s(chip, "Disc in oil", "Oil can", &[(TIME, 0.18), (SYNC1, FREE), (FEEDBACK, 0.58), (MIX, 0.44)]),
        s(
            chip,
            "Surf at night",
            "Oil can, bright",
            &[(TIME, 0.135), (SYNC1, FREE), (FEEDBACK, 0.5), (SPREAD, 1.4), (OFFSET, 0.018), (MIX, 0.4)],
        ),
        s(bits, "Every echo as the first", "Clean", &[(FEEDBACK, 0.4), (MIX, 0.24)]),
        s(bits, "Left and right", "Clean", &[(MODE, 2.0), (SYNC1, EIGHTH), (FEEDBACK, 0.55), (HIGH, 9000.0), (SPREAD, 1.3), (MIX, 0.28)]),
        s(bits, "First years", "Digital, first years", &[(SYNC1, DOTTED), (FEEDBACK, 0.5), (MOD, 0.0016), (MIX, 0.32)]),
        s(
            bits,
            "Rack with a range",
            "Digital rack",
            &[(MODE, 1.0), (SYNC1, QUARTER), (SYNC2, DOTTED), (FEEDBACK, 0.46), (CROSS, 0.3), (MIX, 0.3)],
        ),
        s(bits, "Eight bit alley", "Old sampler", &[(SYNC1, SIXTEENTH), (FEEDBACK, 0.66), (HIGH, 8000.0), (MIX, 0.3)]),
        s(bits, "Up or down", "One bit", &[(SYNC1, EIGHTH), (FEEDBACK, 0.62), (DRIVE, 0.2), (MIX, 0.34)]),
        s(bits, "Plastic box", "Toy", &[(SYNC1, SIXTEENTH), (FEEDBACK, 0.7), (MODE, 2.0), (MIX, 0.36)]),
        s(
            vocal,
            "Behind the lead",
            "Digital, nineties",
            &[(FEEDBACK, 0.3), (LOW, 300.0), (HIGH, 4500.0), (DUCK, 10.0), (DUCK_AT, -34.0), (SPREAD, 1.4), (MIX, 0.36)],
        ),
        s(
            vocal,
            "Last word",
            "Studio tape",
            &[(SYNC1, HALF), (FEEDBACK, 0.5), (LOW, 250.0), (HIGH, 5200.0), (DUCK, 18.0), (DUCK_AT, -38.0), (DUCK_TIME, 0.4), (MIX, 0.44)],
        ),
        s(vocal, "On the phone", "Telephone", &[(FEEDBACK, 0.34), (DRIVE, 0.3), (MIX, 0.38)]),
        s(
            vocal,
            "Wide whisper",
            "Digital, nineties",
            &[
                (MODE, 1.0),
                (SYNC1, FREE),
                (SYNC2, FREE),
                (TIME, 0.083),
                (TIME2, 0.119),
                (FEEDBACK, 0.12),
                (LOW, 220.0),
                (DETUNE, 8.0),
                (SPREAD, 1.5),
                (MIX, 0.34),
            ],
        ),
        s(vocal, "Through the crowd", "Megaphone", &[(SYNC1, DOTTED), (FEEDBACK, 0.4), (MIX, 0.36)]),
        s(guitar, "Dotted eighth", "Digital rack", &[(SYNC1, DOTTED), (FEEDBACK, 0.4), (MOD, 0.0008), (MIX, 0.42)]),
        s(
            guitar,
            "Stadium in two times",
            "Digital rack",
            &[(MODE, 1.0), (SYNC1, DOTTED), (SYNC2, QUARTER), (FEEDBACK, 0.42), (HIGH, 6500.0), (SPREAD, 1.4), (MIX, 0.38)],
        ),
        s(guitar, "Solo on the cliff", "Tape loop, tubes", &[(TIME, 0.46), (SYNC1, FREE), (FEEDBACK, 0.38), (OFFSET, 0.022), (MIX, 0.34)]),
        s(guitar, "Combo at the end of the hall", "Tube amplifier", &[(SYNC1, TRIPLET), (FEEDBACK, 0.44), (DIFFUSE, 0.35), (MIX, 0.34)]),
        s(short, "Rockabilly slap", "Tape loop, tubes", &[(TIME, 0.118), (SYNC1, FREE), (FEEDBACK, 0.1), (DRIVE, 0.3), (MIX, 0.42)]),
        s(
            short,
            "Doubled",
            "Studio tape",
            &[(TIME, 0.027), (SYNC1, FREE), (OFFSET, 0.011), (FEEDBACK, 0.0), (WOW, 6.0), (WOW_RATE, 0.6), (MIX, 0.46)],
        ),
        s(
            short,
            "Drum room from two heads",
            "Magnetic drum",
            &[
                (MODE, 1.0),
                (SYNC1, FREE),
                (SYNC2, FREE),
                (TIME, 0.031),
                (TIME2, 0.047),
                (FEEDBACK, 0.42),
                (CROSS, 0.5),
                (HIGH, 6000.0),
                (MIX, 0.34),
            ],
        ),
        s(short, "Tuned pipe", "Clean", &[(TIME, 0.00455), (SYNC1, FREE), (FEEDBACK, 0.93), (HIGH, 5000.0), (MIX, 0.15)]),
        s(
            short,
            "Jet over the runway",
            "Bucket brigade, bright",
            &[(TIME, 0.0036), (SYNC1, FREE), (FEEDBACK, 0.72), (MOD, 0.0024), (MOD_RATE, 0.11), (MOD_PHASE, 40.0), (MIX, 0.36)],
        ),
        p(
            rhythm_bank,
            "Three three two",
            "Tape loop, transistors",
            rhythm(&[3, 6, 8, 11, 14, 16]),
            &[(PAT_SYNC, BAR), (FEEDBACK, 0.3), (MIX, 0.36)],
        ),
        p(rhythm_bank, "Gallop", "Magnetic drum", rhythm(&[3, 4, 7, 8, 11, 12, 15, 16]), &[(PAT_SYNC, BAR), (FEEDBACK, 0.25), (MIX, 0.32)]),
        p(
            rhythm_bank,
            "Clave across the street",
            "Digital, nineties",
            rhythm(&[3, 6, 10, 12, 16]),
            &[(PAT_SYNC, BAR), (FEEDBACK, 0.4), (LOW, 200.0), (SPREAD, 1.3), (MIX, 0.34)],
        ),
        p(
            rhythm_bank,
            "Stairs up",
            "Clean",
            heads(&[
                (2.0, 0.25, -0.9, -0.5),
                (4.0, 0.35, -0.6, -0.35),
                (6.0, 0.45, -0.3, -0.2),
                (8.0, 0.55, 0.0, 0.0),
                (10.0, 0.65, 0.3, 0.1),
                (12.0, 0.75, 0.6, 0.2),
                (14.0, 0.9, 0.9, 0.3),
            ]),
            &[(PAT_SYNC, BAR), (FEEDBACK, 0.0), (MIX, 0.36)],
        ),
        p(
            rhythm_bank,
            "Falling pebbles",
            "Digital, first years",
            heads(&[
                (4.0, 0.9, -0.5, 0.1),
                (7.0, 0.8, 0.5, 0.2),
                (9.25, 0.7, -0.7, 0.25),
                (11.0, 0.6, 0.7, 0.3),
                (12.3, 0.5, -0.9, 0.35),
                (13.3, 0.42, 0.9, 0.4),
                (14.0, 0.35, -0.3, 0.45),
                (14.5, 0.3, 0.3, 0.5),
                (14.9, 0.25, 0.0, 0.55),
            ]),
            &[(PAT_SYNC, BAR), (FEEDBACK, 0.2), (MIX, 0.4)],
        ),
        p(
            rhythm_bank,
            "Shuffle in the shed",
            "Tape loop, tubes",
            rhythm(&[2, 4, 6, 8, 10, 12, 14, 16]),
            &[(PAT_SYNC, BAR), (SWING, 0.66), (FEEDBACK, 0.15), (MIX, 0.3)],
        ),
        p(
            rhythm_bank,
            "Two bars of memory",
            "Digital rack",
            heads(&[
                (3.0, 0.7, -0.8, 0.0),
                (5.0, 0.5, 0.8, -0.3),
                (8.0, 0.8, 0.0, 0.0),
                (11.0, 0.6, 0.6, -0.3),
                (13.0, 0.5, -0.6, 0.0),
                (16.0, 0.7, 0.0, -0.4),
            ]),
            &[(PAT_SYNC, TWO_BARS), (FEEDBACK, 0.45), (PAT_BACK, 0.0), (MIX, 0.36)],
        ),
        s(cloud, "Fog over the harbour", "Fog", &[(FEEDBACK, 0.62), (SPREAD, 1.4), (MIX, 0.42)]),
        s(cloud, "Only a cloud is left", "Fog bank", &[(SYNC1, HALF), (FEEDBACK, 0.72), (LOW, 180.0), (SPREAD, 1.6), (MIX, 0.42)]),
        s(
            cloud,
            "Octaves going up",
            "Fog",
            &[(SYNC1, EIGHTH), (PITCH, 12.0), (FEEDBACK, 0.62), (HIGH, 6500.0), (DIFFUSE, 0.4), (MIX, 0.36)],
        ),
        s(cloud, "Down the well", "Fog bank", &[(PITCH, -5.0), (FEEDBACK, 0.7), (DETUNE, 9.0), (MIX, 0.42)]),
        s(cloud, "Swimming pool, lights out", "Under water", &[(SYNC1, DOTTED), (FEEDBACK, 0.6), (MIX, 0.42)]),
        moved(
            s(cloud, "Breathing haze", "Fog", &[(SYNC1, HALF), (FEEDBACK, 0.75), (BACKWARDS, 2.0), (MOD, 0.003), (MIX, 0.42)]),
            0,
            1,
            DIFFUSE,
            0.25,
        ),
        s(odd, "Backwards, each one", "Backwards tape", &[(FEEDBACK, 0.4), (MIX, 0.46)]),
        s(odd, "There and back again", "Backwards, clean", &[(SYNC1, HALF), (BACKWARDS, 2.0), (FEEDBACK, 0.6), (MIX, 0.42)]),
        s(odd, "Station from far away", "Short wave", &[(SYNC1, HALF), (FEEDBACK, 0.55), (HISS, 0.6), (MIX, 0.46), (LEVEL, 2.0)]),
        s(odd, "Kitchen at noon", "Kitchen radio", &[(SYNC1, EIGHTH), (FEEDBACK, 0.4), (HISS, 0.3), (MIX, 0.36)]),
        s(odd, "Steel wire", "Wire recorder", &[(SYNC1, DOTTED), (FEEDBACK, 0.5), (HISS, 0.5), (MIX, 0.42)]),
        s(
            odd,
            "Fifths up the stairs",
            "Digital, nineties",
            &[(SYNC1, EIGHTH), (PITCH, 7.0), (FEEDBACK, 0.58), (HIGH, 7000.0), (MODE, 2.0), (MIX, 0.32)],
        ),
        s(odd, "Robot in the lift", "One bit", &[(TIME, 0.012), (SYNC1, FREE), (FEEDBACK, 0.84), (PITCH, -12.0), (MIX, 0.34)]),
        s(odd, "Late for the train", "Film sound", &[(SYNC1, EIGHTH), (FEEL, 0.03), (SWING, 0.2), (FEEDBACK, 0.48), (MIX, 0.36)]),
        s(
            odd,
            "Loud ones die, quiet ones live",
            "Digital rack",
            &[(SYNC1, SIXTEENTH), (FEEDBACK, 0.85), (DYNAMICS, 0.7), (HIGH, 5200.0), (MIX, 0.3)],
        ),
        // Voices.
        s(
            vocal,
            "Slap echo, dry and quick",
            "Studio tape",
            &[(TIME, 0.092), (SYNC1, FREE), (FEEDBACK, 0.0), (LOW, 220.0), (HIGH, 7000.0), (MIX, 0.36)],
        ),
        s(
            vocal,
            "Drill hook, dotted and dark",
            "Digital, nineties",
            &[
                (LEVEL, 3.0),
                (SYNC1, DOTTED),
                (FEEDBACK, 0.38),
                (LOW, 350.0),
                (HIGH, 1900.0),
                (DUCK, 8.0),
                (DUCK_AT, -34.0),
                (SPREAD, 1.7),
                (MIX, 0.48),
            ],
        ),
        s(
            vocal,
            "Ad-lib thrown half a bar",
            "Telephone",
            &[
                (MODE, 2.0),
                (SYNC1, HALF),
                (FEEDBACK, 0.62),
                (LOW, 500.0),
                (DUCK, 14.0),
                (DUCK_AT, -36.0),
                (SPREAD, 2.0),
                (MIX, 0.52),
                (LEVEL, 2.0),
            ],
        ),
        s(
            vocal,
            "Soft eighths under a ballad",
            "Fog",
            &[
                (MODE, 1.0),
                (SYNC1, EIGHTH),
                (SYNC2, DOTTED),
                (FEEDBACK, 0.3),
                (DETUNE, 14.0),
                (LOW, 260.0),
                (DUCK, 6.0),
                (SPREAD, 1.6),
                (MIX, 0.4),
            ],
        ),
        s(
            vocal,
            "The voice falls an octave",
            "Digital, nineties",
            &[(SYNC1, QUARTER), (PITCH, -12.0), (FEEDBACK, 0.45), (LOW, 90.0), (HIGH, 3600.0), (DUCK, 6.0), (MIX, 0.42)],
        ),
        s(vocal, "Answer from the front door", "Intercom", &[(SYNC1, HALF), (FEEDBACK, 0.24), (DRIVE, 0.4), (MIX, 0.46), (LEVEL, 2.0)]),
        s(vocal, "Notes to a secretary", "Dictation machine", &[(SYNC1, EIGHTH), (FEEDBACK, 0.5), (AGE, 1.4), (HISS, 0.3), (MIX, 0.38)]),
        s(
            vocal,
            "Four of me, all around",
            "Studio tape",
            &[
                (MODE, 3.0),
                (PAT_SYNC, FREE),
                (PAT_TIME, 0.16),
                (FEEDBACK, 0.0),
                (WOW, 9.0),
                (WOW_RATE, 0.9),
                (LOW, 180.0),
                (SPREAD, 1.4),
                (MIX, 0.42),
            ],
        )
        .array(TABLE, heads(&[(3.0, 0.8, -1.0, 0.0), (5.5, 0.75, 1.0, 0.1), (9.0, 0.6, -0.5, -0.2), (14.0, 0.5, 0.6, -0.3)])),
        s(
            vocal,
            "Swells up before the word",
            "Backwards, clean",
            &[(SYNC1, QUARTER), (FEEDBACK, 0.0), (LOW, 250.0), (HIGH, 6000.0), (SPREAD, 1.5), (MIX, 0.56)],
        ),
        // Beats.
        s(
            beats,
            "Ping-pong, sixteenths",
            "Clean",
            &[(MODE, 2.0), (SYNC1, SIXTEENTH), (FEEDBACK, 0.62), (LOW, 300.0), (SPREAD, 1.6), (MIX, 0.28)],
        ),
        s(
            beats,
            "Ping-pong, dotted",
            "Digital rack",
            &[(MODE, 2.0), (SYNC1, DOTTED), (FEEDBACK, 0.58), (LOW, 180.0), (HIGH, 7000.0), (SPREAD, 1.8), (MIX, 0.34)],
        ),
        s(
            beats,
            "Rumble behind the kick",
            "Tape loop, transistors",
            &[
                (SYNC1, SIXTEENTH),
                (FEEDBACK, 0.8),
                (HIGH, 220.0),
                (EDGE, 1.4),
                (DRIVE, 0.6),
                (DUCK, 12.0),
                (DUCK_AT, -30.0),
                (DUCK_TIME, 0.08),
                (SPREAD, 0.2),
                (LEVEL, 9.0),
                (MIX, 0.48),
            ],
        ),
        p(
            beats,
            "Hats scatter to both sides",
            "Clean",
            heads(&[
                (1.0, 0.8, -1.0, 0.2),
                (2.5, 0.65, 1.0, 0.2),
                (3.0, 0.5, -0.6, 0.3),
                (5.0, 0.75, 0.8, 0.2),
                (6.5, 0.5, -0.9, 0.3),
                (7.5, 0.6, 0.4, 0.4),
            ]),
            &[(PAT_SYNC, HALF), (FEEDBACK, 0.3), (LOW, 2000.0), (LEVEL, 3.0), (MIX, 0.42)],
        ),
        s(
            beats,
            "Snare throw in triplets",
            "Magnetic drum, tubes",
            &[(MODE, 2.0), (SYNC1, TRIPLET), (FEEDBACK, 0.66), (LOW, 380.0), (HIGH, 5000.0), (SPREAD, 1.5), (MIX, 0.34)],
        ),
        s(
            beats,
            "House stab that rolls on",
            "Digital, first years",
            &[(SYNC1, DOTTED), (FEEDBACK, 0.74), (LOW, 420.0), (HIGH, 3200.0), (EDGE, 1.8), (SWING, 0.3), (MIX, 0.42)],
        ),
        s(
            beats,
            "Two-step shuffle",
            "Old sampler",
            &[(SYNC1, SIXTEENTH), (SWING, 0.6), (FEEDBACK, 0.5), (ACCENT, 0.6), (LOW, 200.0), (HIGH, 5000.0), (MIX, 0.32)],
        ),
        p(
            beats,
            "Guitar line from Lagos",
            "Studio tape",
            rhythm(&[2, 5, 7, 10, 13, 15]),
            &[(PAT_SYNC, BAR), (FEEDBACK, 0.12), (LOW, 260.0), (HIGH, 8000.0), (SPREAD, 1.2), (MIX, 0.38)],
        ),
        p(
            beats,
            "Always off the beat",
            "Tape loop, tubes",
            rhythm(&[2, 6, 10, 14]),
            &[(PAT_SYNC, BAR), (FEEDBACK, 0.0), (LOW, 150.0), (DRIVE, 0.35), (MIX, 0.4)],
        ),
        moved(
            s(
                beats,
                "Techno tunnel, filter in motion",
                "Digital rack",
                &[(SYNC1, DOTTED), (FEEDBACK, 0.84), (LOW, 300.0), (HIGH, 1500.0), (EDGE, 4.5), (MIX, 0.44)],
            )
            .fx(DEFS.len(), &[(C::LFO1_SYNC, 1.0), (C::LFO1_SHAPE, 1.0)]),
            0,
            1,
            HIGH,
            0.32,
        ),
        // Synths and keys.
        s(
            synth,
            "Arpeggio climbs in fourths",
            "Clean",
            &[(SYNC1, SIXTEENTH), (PITCH, 5.0), (FEEDBACK, 0.66), (HIGH, 7000.0), (LOW, 240.0), (MODE, 2.0), (MIX, 0.38)],
        ),
        s(
            synth,
            "Pad smeared to the sides",
            "Fog bank",
            &[
                (MODE, 1.0),
                (SYNC1, BAR),
                (SYNC2, HALF),
                (FEEDBACK, 0.55),
                (DIFFUSE, 1.0),
                (DIFFUSE_SIZE, 0.9),
                (SPREAD, 2.0),
                (LOW, 240.0),
                (MIX, 0.52),
            ],
        ),
        s(
            synth,
            "Trance lead with a shadow",
            "Digital, nineties",
            &[
                (MODE, 1.0),
                (SYNC1, DOTTED),
                (SYNC2, EIGHTH),
                (FEEDBACK, 0.5),
                (MOD, 0.003),
                (MOD_RATE, 0.5),
                (LOW, 320.0),
                (SPREAD, 1.7),
                (MIX, 0.36),
            ],
        ),
        s(
            synth,
            "Grains fall upwards",
            "Fog",
            &[
                (SYNC1, SIXTEENTH),
                (BACKWARDS, 2.0),
                (PITCH, 12.0),
                (FEEDBACK, 0.7),
                (DIFFUSE, 0.6),
                (LOW, 350.0),
                (SPREAD, 1.6),
                (MIX, 0.42),
            ],
        ),
        s(
            synth,
            "Bits in triplets",
            "One bit",
            &[(MODE, 2.0), (SYNC1, EIGHTH_T), (PITCH, 7.0), (FEEDBACK, 0.56), (LOW, 300.0), (MIX, 0.34)],
        ),
        s(
            synth,
            "Echo on a swing",
            "Bucket brigade, bright",
            &[(SYNC1, QUARTER), (MOD, 0.016), (MOD_SYNC, HALF), (MOD_PHASE, 180.0), (FEEDBACK, 0.52), (MIX, 0.36)],
        ),
        s(
            synth,
            "Bass stays, the top repeats",
            "Clean",
            &[(SYNC1, EIGHTH), (FEEDBACK, 0.48), (LOW, 900.0), (FILTER_AT, 1.0), (SPREAD, 1.5), (LEVEL, 2.0), (MIX, 0.38)],
        ),
        // Guitars.
        s(guitar, "One clean repeat, fast fingers", "Clean", &[(SYNC1, DOTTED), (FEEDBACK, 0.0), (HIGH, 9000.0), (MIX, 0.49)]),
        s(
            guitar,
            "Wall of blurred strings",
            "Fog",
            &[
                (SYNC1, QUARTER),
                (FEEDBACK, 0.8),
                (MOD, 0.007),
                (MOD_RATE, 0.9),
                (DETUNE, 22.0),
                (HIGH, 4200.0),
                (DRIVE, 0.6),
                (SPREAD, 1.7),
                (MIX, 0.48),
            ],
        ),
        s(
            guitar,
            "Desert town at noon",
            "Magnetic drum",
            &[(TIME, 0.31), (SYNC1, FREE), (FEEDBACK, 0.52), (LOW, 260.0), (DIFFUSE, 0.45), (WOW, 7.0), (OFFSET, -0.02), (MIX, 0.36)],
        ),
        s(
            guitar,
            "Reggae upstroke",
            "Bucket brigade",
            &[(SYNC1, EIGHTH_T), (FEEDBACK, 0.6), (LOW, 300.0), (DRIVE, 0.3), (ACCENT, -0.5), (MIX, 0.38)],
        ),
        // Tape and dub.
        s(
            tape,
            "Wobbling cassette, half bar",
            "Cassette",
            &[(SYNC1, HALF), (WOW, 45.0), (WOW_RATE, 0.4), (FEEDBACK, 0.4), (HISS, 0.3), (MIX, 0.42)],
        ),
        s(
            dub,
            "Siren through a megaphone",
            "Megaphone",
            &[(MODE, 2.0), (SYNC1, QUARTER), (FEEDBACK, 0.88), (LOW, 700.0), (HIGH, 2400.0), (EDGE, 2.0), (DUCK, 10.0), (MIX, 0.42)],
        ),
        moved(
            s(
                dub,
                "Bass drops out of the echo",
                "Tape loop, tubes",
                &[(SYNC1, DOTTED), (FEEDBACK, 0.8), (LOW, 200.0), (EDGE, 2.4), (HIGH, 5000.0), (MIX, 0.36)],
            )
            .fx(DEFS.len(), &[(C::LFO1_SYNC, 2.0), (C::LFO1_SHAPE, 2.0)]),
            0,
            1,
            LOW,
            0.45,
        ),
        // Very short.
        s(
            short,
            "Two wires tuned to a fifth",
            "Clean",
            &[
                (MODE, 1.0),
                (SYNC1, FREE),
                (SYNC2, FREE),
                (TIME, 0.00909),
                (TIME2, 0.00606),
                (FEEDBACK, 0.94),
                (CROSS, 0.12),
                (HIGH, 6500.0),
                (LOW, 90.0),
                (MIX, 0.14),
            ],
        ),
        s(
            short,
            "Metal box, very small",
            "Toy",
            &[(TIME, 0.0078), (SYNC1, FREE), (FEEDBACK, 0.82), (DIFFUSE, 0.3), (OFFSET, 0.004), (MIX, 0.3)],
        ),
        s(
            short,
            "Bigger than one take",
            "Digital rack",
            &[
                (MODE, 1.0),
                (SYNC1, FREE),
                (SYNC2, FREE),
                (TIME, 0.014),
                (TIME2, 0.033),
                (FEEDBACK, 0.0),
                (DETUNE, 20.0),
                (SPREAD, 2.0),
                (LOW, 150.0),
                (MIX, 0.46),
            ],
        ),
        // Patterns.
        p(
            rhythm_bank,
            "Heartbeat",
            "Under water",
            rhythm(&[2, 8, 10, 16]),
            &[(PAT_SYNC, BAR), (FEEDBACK, 0.35), (DRIVE, 0.4), (LEVEL, 2.0), (MIX, 0.44)],
        ),
        p(
            rhythm_bank,
            "Faster until it hums",
            "Digital rack",
            heads(&[
                (4.0, 0.5, 0.0, 0.0),
                (7.0, 0.55, -0.4, 0.0),
                (9.2, 0.6, 0.4, 0.0),
                (10.9, 0.65, -0.6, 0.0),
                (12.2, 0.7, 0.6, 0.0),
                (13.2, 0.75, -0.8, 0.0),
                (14.0, 0.8, 0.8, 0.0),
                (14.6, 0.85, -0.9, 0.1),
                (15.1, 0.9, 0.9, 0.1),
                (15.5, 0.95, -1.0, 0.2),
                (15.8, 1.0, 1.0, 0.2),
            ]),
            &[(PAT_SYNC, TWO_BARS), (FEEDBACK, 0.0), (LOW, 200.0), (MIX, 0.36)],
        ),
        p(
            rhythm_bank,
            "Five in the time of four",
            "Magnetic drum, tubes",
            heads(&[
                (3.2, 0.9, -0.8, 0.0),
                (6.4, 0.75, 0.8, -0.1),
                (9.6, 0.65, -0.5, -0.2),
                (12.8, 0.55, 0.5, -0.3),
                (16.0, 0.45, 0.0, -0.4),
            ]),
            &[(PAT_SYNC, BAR), (FEEDBACK, 0.4), (LOW, 160.0), (MIX, 0.36)],
        ),
        // Strange ones.
        s(
            odd,
            "Radio play from the past",
            "Film sound",
            &[(SYNC1, HALF), (BACKWARDS, 1.0), (FEEDBACK, 0.5), (HISS, 0.5), (LEVEL, 2.0), (MIX, 0.46)],
        ),
        s(
            odd,
            "Every round a tone lower",
            "Tape loop, worn out",
            &[(SYNC1, EIGHTH), (PITCH, -2.0), (FEEDBACK, 0.86), (AGE, 1.5), (LOW, 120.0), (MIX, 0.34)],
        ),
        s(
            odd,
            "Hold the bar (switch Freeze)",
            "Clean",
            &[(SYNC1, BAR), (FEEDBACK, 0.7), (LOW, 120.0), (HIGH, 9000.0), (DUCK, 4.0), (MIX, 0.4)],
        ),
    ]
}
