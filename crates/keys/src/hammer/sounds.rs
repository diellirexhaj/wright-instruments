//! The built-in sounds of Hammerwright.

use super::P::{self, *};
use wright_core::Preset;
use wright_core::common::C;

pub fn all() -> Vec<Preset> {
    let mut all = list();
    for p in &mut all {
        if let Some((_, level)) = LEVELS.iter().find(|l| l.0 == p.name) {
            p.values.push((LEVEL as usize, *level));
        }
    }
    all
}

fn list() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let fx = |p: Preset, set: &[(C, f32)]| p.fx(super::DEFS.len(), set);
    let grand = "Concert grand";
    let studio = "Studio and baby grands";
    let up = "Uprights";
    let old = "Old pianos";
    let far = "Strings and plucks";
    let bars = "Bars and bells";
    let film = "Film and pop";
    let two = "Two at once";
    vec![
        s(grand, "Concert grand", &[]),
        s(grand, "From the tenth row", &[(VIEW, 1.0), (DISTANCE, 0.75), (ROOM, 0.45), (ROOM_SIZE, 0.75)]),
        s(grand, "Recital, spaced pair", &[(VIEW, 5.0), (DISTANCE, 0.5), (ROOM, 0.38), (ROOM_SIZE, 0.6), (LID, 1.0)]),
        s(grand, "Soft light", &[(SOFT, -0.4), (MEDIUM, -0.35), (LOUD, -0.2), (LID, 0.4), (KNOCK, 0.2), (AFTER, 1.3)]),
        s(grand, "Bright solo", &[(MEDIUM, 0.35), (LOUD, 0.45), (BRIGHT, 0.25), (LID, 1.0)]),
        s(grand, "Thunder", &[(SIZE, 1.35), (LOUD, 0.3), (CLANG, 0.7), (BODY, 1.4), (SYMPATHY, 1.5), (DYNAMICS, 48.0)]),
        s(grand, "Jazz trio", &[(VIEW, 2.0), (ROOM, 0.1), (MEDIUM, 0.15), (DECAY, 0.85), (LID, 0.6), (SPREAD, 0.6)]),
        s(grand, "Lid closed", &[(LID, 0.1), (BRIGHT, -0.3), (VIEW, 3.0), (BODY, 1.35)]),
        s(grand, "Four metres long", &[(SIZE, 1.6), (STIFF, 0.4), (DECAY, 1.8), (AFTER, 1.5), (CLANG, 0.5)]),
        s(studio, "Studio grand", &[(MODEL, 1.0), (VIEW, 2.0), (ROOM, 0.12)]),
        s(studio, "Singer and piano", &[(MODEL, 1.0), (SOFT, -0.2), (MEDIUM, -0.1), (ROOM, 0.25), (SPREAD, 0.7)]),
        s(studio, "Mix cutter", &[(MODEL, 1.0), (VIEW, 2.0), (BODY, 0.6), (BRIGHT, 0.35), (MEDIUM, 0.4), (LOUD, 0.5), (ROOM, 0.05)]),
        s(studio, "Mono, 1958", &[(MODEL, 1.0), (VIEW, 4.0), (BRIGHT, -0.2), (ROOM, 0.3), (ROOM_SIZE, 0.35), (UNISON, 1.6)]),
        s(studio, "Baby grand", &[(MODEL, 2.0)]),
        s(studio, "Living room", &[(MODEL, 2.0), (VIEW, 0.0), (ROOM, 0.3), (ROOM_SIZE, 0.2), (UNISON, 1.8), (CHARACTER, 0.5)]),
        s(up, "Upright", &[(MODEL, 3.0)]),
        s(up, "Practice room", &[(MODEL, 3.0), (ROOM, 0.35), (ROOM_SIZE, 0.15), (UNISON, 2.2), (KNOCK, 0.6)]),
        s(up, "Saloon", &[(MODEL, 4.0)]),
        s(up, "Ragtime roll", &[(MODEL, 4.0), (UNISON, 1.5), (DECAY, 0.7), (LOUD, 0.4), (VIEW, 2.0)]),
        s(up, "Felt", &[(MODEL, 5.0), (KNOCK, 0.55), (LIFT, 0.6), (PEDAL, 0.5), (VIEW, 2.0)]),
        s(up, "Felt at night", &[(MODEL, 5.0), (KNOCK, 0.7), (LIFT, 0.7), (ROOM, 0.35), (ROOM_SIZE, 0.5), (SOFT, -0.3), (AFTER, 1.6)]),
        s(up, "Left in the barn", &[(MODEL, 4.0), (UNISON, 3.4), (CHARACTER, 1.0), (DAMPER, 3.0), (STRETCH, 0.0), (BODY, 1.5)])
            .array("key tune", (0..88).map(|k| 9.0 * ((k * 37 % 19) as f32 / 9.0 - 1.0)).collect()),
        s(old, "Fortepiano 1795", &[(MODEL, 6.0)]),
        s(old, "Drawing room 1840", &[(MODEL, 7.0), (ROOM, 0.3), (ROOM_SIZE, 0.35)]),
        s(old, "Clavichord", &[(MODEL, 10.0), (VIEW, 2.0), (ROOM, 0.1)]),
        s(old, "Harpsichord", &[(MODEL, 9.0), (DYNAMICS, 6.0)]),
        s(old, "Harpsichord in church", &[(MODEL, 9.0), (DYNAMICS, 6.0), (ROOM, 0.6), (ROOM_SIZE, 0.9), (VIEW, 1.0)]),
        s(far, "Concert harp", &[(MODEL, 11.0), (VIEW, 5.0)]),
        s(far, "Harp in the mist", &[(MODEL, 11.0), (DECAY, 1.8), (ROOM, 0.7), (ROOM_SIZE, 0.95), (SYMPATHY, 1.6)]),
        s(far, "Cimbalom", &[(MODEL, 12.0)]),
        s(far, "Bowed by a machine", &[(MODEL, 12.0), (SOFT, 0.8), (MEDIUM, 0.8), (STRIKE, 0.35), (DECAY, 2.5), (SYMPATHY, 2.0)]),
        fx(
            s(film, "Electric grand", &[(MODEL, 8.0), (ROOM, 0.0)]),
            &[(C::CHORUS, 1.0), (C::CHORUS_RATE, 0.5), (C::CHORUS_MIX, 0.45), (C::EQ, 1.0), (C::EQ_HIGH, 4.0)],
        ),
        fx(
            s(film, "Eighties ballad", &[(MODEL, 8.0), (LOUD, 0.4), (MEDIUM, 0.3), (ROOM, 0.0)]),
            &[
                (C::CHORUS, 1.0),
                (C::CHORUS_KIND, 1.0),
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 3.0),
                (C::REVERB_DECAY, 2.6),
                (C::REVERB_MIX, 0.3),
            ],
        ),
        fx(
            s(film, "Pop stack", &[(MODEL, 1.0), (VIEW, 2.0), (MEDIUM, 0.4), (LOUD, 0.4), (ROOM, 0.05)]),
            &[(C::COMP, 1.0), (C::COMP_AMOUNT, 0.6), (C::EQ, 1.0), (C::EQ_HIGH, 5.0), (C::EQ_CUT, 90.0)],
        ),
        fx(
            s(film, "Endless", &[(SOFT, -0.5), (MEDIUM, -0.5), (LOUD, -0.4), (DECAY, 2.4), (AFTER, 2.0), (KNOCK, 0.05)]),
            &[
                (C::REVERB, 1.0),
                (C::REVERB_KIND, 5.0),
                (C::REVERB_DECAY, 9.0),
                (C::REVERB_MIX, 0.55),
                (C::DELAY, 1.0),
                (C::DELAY_MIX, 0.25),
            ],
        ),
        fx(
            s(film, "Tape found in the attic", &[(MODEL, 3.0), (UNISON, 2.5), (VIEW, 4.0), (BRIGHT, -0.4)]),
            &[
                (C::DRIVE, 1.0),
                (C::DRIVE_KIND, 1.0),
                (C::DRIVE_AMOUNT, 0.45),
                (C::DRIVE_TONE, 0.4),
                (C::CHORUS, 1.0),
                (C::CHORUS_RATE, 0.35),
                (C::CHORUS_DEPTH, 0.3),
                (C::CHORUS_MIX, 0.6),
            ],
        ),
        fx(
            s(film, "Under water", &[(SOFT, -0.6), (MEDIUM, -0.7), (LOUD, -0.7), (BRIGHT, -0.7)]),
            &[(C::PHASER, 1.0), (C::PHASER_RATE, 0.12), (C::REVERB, 1.0), (C::REVERB_MIX, 0.5), (C::REVERB_DECAY, 6.0)],
        ),
        fx(
            s(film, "Prepared with screws", &[(STIFF, 5.0), (UNISON, 4.0), (DECAY, 0.35), (STRIKE, 0.5), (KNOCK, 0.9), (CHARACTER, 1.0)]),
            &[],
        ),
        s(two, "Grand and celesta", &[(SECOND, 1.0), (MODEL2, 14.0), (BALANCE, 0.42)]),
        s(two, "Grand over bells", &[(SECOND, 1.0), (MODEL2, 15.0), (BALANCE, 0.35), (OCTAVE2, -1.0), (ROOM, 0.45), (ROOM_SIZE, 0.7)]),
        s(two, "Felt and harp", &[(MODEL, 5.0), (SECOND, 1.0), (MODEL2, 11.0), (BALANCE, 0.55), (ROOM, 0.4), (ROOM_SIZE, 0.6)]),
        s(
            two,
            "Two harpsichords, an octave apart",
            &[(MODEL, 9.0), (SECOND, 1.0), (MODEL2, 9.0), (OCTAVE2, 1.0), (BALANCE, 0.4), (DYNAMICS, 6.0)],
        ),
        s(two, "Marimba left, vibraphone right", &[(MODEL, 17.0), (SECOND, 2.0), (MODEL2, 16.0), (POINT, 60.0)]),
        s(two, "Cimbalom when it gets loud", &[(SECOND, 3.0), (MODEL2, 12.0), (FROM, 0.7)]),
        s(two, "Between grand and harpsichord", &[(SECOND, 4.0), (MODEL2, 9.0), (BALANCE, 0.45), (DYNAMICS, 24.0)]),
        s(two, "A clavichord two metres long", &[(MODEL, 1.0), (SECOND, 4.0), (MODEL2, 10.0), (BALANCE, 0.4)]),
        s(two, "Glass upright", &[(MODEL, 3.0), (SECOND, 1.0), (MODEL2, 19.0), (OCTAVE2, 1.0), (BALANCE, 0.3), (DECAY, 1.4)]),
        s(bars, "Toy piano", &[(MODEL, 13.0), (VIEW, 2.0)]),
        s(bars, "Celesta", &[(MODEL, 14.0)]),
        s(bars, "Tubular bells", &[(MODEL, 15.0), (ROOM, 0.5), (ROOM_SIZE, 0.8)]),
        s(bars, "Marimba", &[(MODEL, 16.0)]),
        fx(s(bars, "Vibraphone", &[(MODEL, 17.0)]), &[(C::TREM, 1.0), (C::TREM_KIND, 1.0), (C::TREM_RATE, 5.6), (C::TREM_DEPTH, 0.35)]),
        s(bars, "Vibraphone, motor off", &[(MODEL, 17.0), (DAMPER, 2.0), (ROOM, 0.3)]),
        s(bars, "Thumb piano", &[(MODEL, 18.0), (VIEW, 2.0)]),
        s(bars, "Glockenspiel", &[(MODEL, 19.0), (SOFT, -0.4), (MEDIUM, -0.3)]),
        s(bars, "Music box", &[(MODEL, 18.0), (STRIKE, 0.4), (DECAY, 2.6), (KNOCK, 0.6), (LIFT, 0.0), (ROOM, 0.3)]),
    ]
}

/// Makes all sounds about equally loud, measured with the same phrase.
const LEVELS: &[(&str, f32)] = &[
    ("Concert grand", -1e+00),
    ("From the tenth row", -0.9),
    ("Recital, spaced pair", -1e+00),
    ("Soft light", -2e+00),
    ("Thunder", -2e+00),
    ("Lid closed", -4e+00),
    ("Four metres long", -5e+00),
    ("Studio grand", 1e+00),
    ("Mix cutter", 3e+00),
    ("Baby grand", -2e+00),
    ("Practice room", 2e+00),
    ("Saloon", 5e+00),
    ("Ragtime roll", 5e+00),
    ("Felt", -0.8),
    ("Felt at night", -2e+00),
    ("Left in the barn", 2e+00),
    ("Drawing room 1840", 3e+00),
    ("Clavichord", 0.8),
    ("Harpsichord", -3e+00),
    ("Harpsichord in church", -6e+00),
    ("Concert harp", -4e+00),
    ("Harp in the mist", -5e+00),
    ("Cimbalom", 2e+00),
    ("Electric grand", 3e+00),
    ("Eighties ballad", 4e+00),
    ("Pop stack", 4e+00),
    ("Endless", -4e+00),
    ("Tape found in the attic", 2e+00),
    ("Under water", -2e+00),
    ("Prepared with screws", 4e+00),
    ("Toy piano", 4e+00),
    ("Celesta", 2e+00),
    ("Tubular bells", 2e+00),
    ("Vibraphone", 6e+00),
    ("Vibraphone, motor off", 4e+00),
    ("Thumb piano", 7e+00),
    ("Glockenspiel", 3e+00),
    ("Music box", 2e+00),
    ("Grand and celesta", -2.9),
    ("Grand over bells", -2.3),
    ("Two harpsichords, an octave apart", -4.8),
    ("Cimbalom when it gets loud", 1.5),
    ("Felt and harp", -3.7),
    ("Marimba left, vibraphone right", 4.5),
    ("Between grand and harpsichord", -2.8),
    ("A clavichord two metres long", 3.0),
];
