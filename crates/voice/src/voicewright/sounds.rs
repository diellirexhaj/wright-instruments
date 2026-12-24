//! The built-in sounds of Voicewright. Key and scale are left to the song.

use super::P::{self, *};
use wright_core::Preset;

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let own = super::DEFS.len();
    let every = "Every day";
    let pop = "Heard on records";
    let robot = "Machines";
    let vib = "Vibrato";
    let other = "Somebody else";
    let play = "Played on keys";
    let tone = "Instruments";
    // Which of the twelve notes are used, for sounds that need a chord.
    let notes = |p: Preset, on: &[usize]| {
        let set: Vec<(usize, f32)> = (0..12).map(|k| (NOTE_C as usize + k, if on.contains(&k) { 1.0 } else { 2.0 })).collect();
        p.with(&set)
    };
    vec![
        s(every, "In tune", &[]),
        s(every, "Nobody will notice", &[(SPEED, 0.16), (HUMAN, 0.6), (SLACK, 12.0), (FLEX, 0.2)]),
        s(every, "Only the long notes", &[(SPEED, 0.22), (HUMAN, 0.0), (SLACK, 8.0), (OWN_VIB, 1.0)]),
        s(every, "Firm lead", &[(SPEED, 0.018), (HUMAN, 0.4)]),
        s(every, "Backing voices", &[(SPEED, 0.01), (HUMAN, 0.1), (OWN_VIB, 0.5)]),
        s(every, "Keeps the blue notes", &[(FLEX, 0.6), (SPEED, 0.05), (HUMAN, 0.3)]),
        s(every, "Less vibrato", &[(SPEED, 0.12), (OWN_VIB, 0.35), (HUMAN, 0.3)]),
        s(every, "Rap, on the edge of singing", &[(SPEED, 0.03), (FLEX, 0.35), (TYPE, 3.0), (STRICT, 0.35)]),
        s(every, "Breathy and close", &[(SPEED, 0.08), (STRICT, 0.15), (HUMAN, 0.5), (SLACK, 6.0)]),
        s(pop, "Radio", &[(SPEED, 0.008), (HUMAN, 0.2)]),
        s(pop, "Shiny chorus", &[(SPEED, 0.004), (HUMAN, 0.0), (THROAT, 0.6), (OWN_VIB, 0.4)]),
        s(pop, "Melodic trap", &[(SPEED, 0.0), (HUMAN, 0.0), (MODE, 1.0), (STEADY, 0.0), (KEEP, 0.0)]),
        s(pop, "Yodelling machine", &[(SPEED, 0.0), (HUMAN, 0.0), (MODE, 1.0), (STEADY, 0.0), (KEEP, 0.0), (SCALE, 11.0)]),
        s(pop, "Smooth runs", &[(SPEED, 0.0), (HUMAN, 0.0), (GLIDE, 0.09)]),
        s(pop, "Sliding steps", &[(SPEED, 0.0), (HUMAN, 0.0), (GLIDE, 0.28), (SCALE, 10.0)]),
        s(pop, "Double, a little off", &[(SPEED, 0.05), (DETUNE, 9.0), (BLEND, 0.5), (THROAT, 0.7)]),
        s(robot, "Hard steps", &[(SPEED, 0.0), (HUMAN, 0.0), (OWN_VIB, 0.0), (STEADY, 0.0)]),
        s(robot, "One note robot", &[(SPEED, 0.0), (HUMAN, 0.0), (SCALE, 37.0), (OWN_VIB, 0.0)]),
        s(robot, "Fifths only", &[(SPEED, 0.0), (HUMAN, 0.0), (SCALE, 36.0), (GLIDE, 0.03)]),
        notes(s(robot, "Arpeggio from speech", &[(SPEED, 0.0), (HUMAN, 0.0), (STEADY, 0.0), (MODE, 1.0), (STRICT, 0.3)]), &[0, 3, 7, 10]),
        s(
            robot,
            "Tin voice",
            &[
                (SPEED, 0.0),
                (HUMAN, 0.0),
                (THROAT, 5.0),
                (VIB_SHAPE, 3.0),
                (VIB_RATE, 11.0),
                (VIB_DEPTH, 60.0),
                (VIB_DELAY, 0.0),
                (VIB_RISE, 0.0),
                (VIB_WANDER, 0.0),
            ],
        ),
        s(
            vib,
            "Late vibrato",
            &[(SPEED, 0.02), (HUMAN, 0.0), (OWN_VIB, 0.0), (VIB_SHAPE, 1.0), (VIB_DEPTH, 38.0), (VIB_DELAY, 0.35), (VIB_RISE, 0.5)],
        ),
        s(
            vib,
            "Opera",
            &[
                (SPEED, 0.03),
                (VIB_SHAPE, 1.0),
                (VIB_DEPTH, 85.0),
                (VIB_RATE, 5.9),
                (VIB_DELAY, 0.1),
                (VIB_RISE, 0.3),
                (VIB_LOUD, 0.4),
                (VIB_THROAT, 0.15),
                (THROAT, -0.8),
            ],
        ),
        s(
            vib,
            "Old gramophone star",
            &[(SPEED, 0.02), (VIB_SHAPE, 2.0), (VIB_DEPTH, 60.0), (VIB_RATE, 7.2), (VIB_DELAY, 0.05), (VIB_RISE, 0.1), (VIB_LOUD, 0.5)],
        ),
        s(vib, "More of my own", &[(SPEED, 0.10), (OWN_VIB, 1.8), (HUMAN, 0.5)]),
        s(
            vib,
            "Trill",
            &[
                (SPEED, 0.0),
                (HUMAN, 0.0),
                (VIB_SHAPE, 3.0),
                (VIB_DEPTH, 100.0),
                (VIB_RATE, 7.5),
                (VIB_DELAY, 0.2),
                (VIB_RISE, 0.0),
                (VIB_WANDER, 0.1),
                (VIB_LOUD, 0.0),
            ],
        ),
        s(other, "Bigger person", &[(THROAT, -2.6)]),
        s(other, "Smaller person", &[(THROAT, 2.6)]),
        s(other, "Her brother", &[(TRANSPOSE, -9.0), (THROAT, -3.0)]),
        s(other, "His sister", &[(TRANSPOSE, 9.0), (THROAT, 3.2)]),
        s(other, "Giant", &[(TRANSPOSE, -12.0), (THROAT, -7.0), (SPEED, 0.1)]),
        s(other, "Cartoon mouse", &[(TRANSPOSE, 12.0), (THROAT, 7.0)]),
        s(other, "Tape at double speed", &[(TRANSPOSE, 12.0), (KEEP, 0.0)]),
        s(other, "Third above", &[(TRANSPOSE, 4.0), (IN_KEY, 1.0), (SCALE, 1.0), (SPEED, 0.01)]),
        s(play, "Sing what I play", &[(KEYS, 2.0), (EMPTY, 2.0), (SPEED, 0.012), (HUMAN, 0.1)]),
        s(play, "Play it in my range", &[(KEYS, 3.0), (EMPTY, 2.0), (SPEED, 0.02)]),
        s(play, "Pulled into the chord", &[(KEYS, 1.0), (SPEED, 0.005), (HUMAN, 0.0)]),
        s(play, "Sampler", &[(KEYS, 2.0), (EMPTY, 2.0), (SPEED, 0.0), (HUMAN, 0.0), (OWN_VIB, 0.0), (KEEP, 0.0), (MODE, 1.0)]),
        s(tone, "Saxophone and flute", &[(TYPE, 4.0), (SPEED, 0.09), (HUMAN, 0.4), (STRICT, 0.6)]),
        s(tone, "Violin without frets", &[(TYPE, 4.0), (SPEED, 0.14), (SLACK, 7.0), (HUMAN, 0.3)]),
        s(tone, "Bass guitar", &[(TYPE, 3.0), (SPEED, 0.04), (STRICT, 0.6), (KEEP, 0.0)]),
        s(tone, "Lead guitar, hard", &[(TYPE, 4.0), (SPEED, 0.0), (HUMAN, 0.0), (KEEP, 0.0)]),
        s(tone, "Slow siren", &[(SPEED, 0.3), (HUMAN, 0.0), (AMOUNT, 0.6)]).moved(own, 0, 1, DETUNE, 0.35),
    ]
}
