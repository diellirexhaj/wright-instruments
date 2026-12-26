//! The built-in sounds of Voicewright. Key and scale are left to the song, except where
//! a name says the key.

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
    let hard = "In a key";
    let layer = "Second voices";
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
        // Every day.
        s(every, "Soft natural tuning", &[(SPEED, 0.13), (HUMAN, 0.35), (SLACK, 16.0), (AMOUNT, 0.8), (OWN_VIB, 1.1)]),
        s(every, "R&B, the runs stay free", &[(SPEED, 0.04), (HUMAN, 0.9), (FLEX, 0.75), (OWN_VIB, 1.5)]),
        s(every, "Old singer, kind hands", &[(SPEED, 0.4), (AMOUNT, 0.6), (HUMAN, 0.0), (OWN_VIB, 0.35), (THROAT, -0.4)]),
        s(every, "Choir take, pulled together", &[(SPEED, 0.03), (HUMAN, 0.0), (OWN_VIB, 0.15), (AMOUNT, 0.92), (THROAT, 0.3)]),
        s(every, "Low rap with a hint of melody", &[(SPEED, 0.012), (FLEX, 0.7), (TYPE, 3.0), (THROAT, -1.2), (STRICT, 0.3)]),
        // Hard and heard on records. Where the name says a key, the key is set.
        s(hard, "Hard tuning in C minor", &[(KEY, 0.0), (SCALE, 2.0), (SPEED, 0.0), (HUMAN, 0.0), (STEADY, 0.0), (OWN_VIB, 0.0)]),
        s(hard, "Hard tuning in F minor, darker", &[(KEY, 5.0), (SCALE, 2.0), (SPEED, 0.0), (HUMAN, 0.0), (STEADY, 0.0), (THROAT, -2.2)]),
        s(
            hard,
            "Hard tuning in A minor, bright glide",
            &[(KEY, 9.0), (SCALE, 2.0), (SPEED, 0.0), (HUMAN, 0.0), (GLIDE, 0.06), (OWN_VIB, 0.1), (THROAT, 1.3)],
        ),
        s(hard, "Bright hook in C major", &[(KEY, 0.0), (SCALE, 1.0), (SPEED, 0.003), (HUMAN, 0.0), (THROAT, 1.6), (OWN_VIB, 0.3)]),
        s(
            hard,
            "Drill hook in D minor",
            &[(KEY, 2.0), (SCALE, 3.0), (SPEED, 0.0), (HUMAN, 0.0), (STEADY, 0.0), (OWN_VIB, 0.0), (THROAT, -1.5), (GLIDE, 0.02)],
        ),
        s(
            hard,
            "Afro chorus in G major",
            &[(KEY, 7.0), (SCALE, 10.0), (SPEED, 0.002), (HUMAN, 0.0), (GLIDE, 0.05), (DETUNE, 6.0), (BLEND, 0.8)],
        ),
        s(hard, "Blues in E, sliding in", &[(KEY, 4.0), (SCALE, 12.0), (SPEED, 0.04), (HUMAN, 0.2), (GLIDE, 0.16), (OWN_VIB, 1.4)]),
        s(
            hard,
            "Desert turns in D",
            &[(KEY, 2.0), (SCALE, 19.0), (SPEED, 0.0), (HUMAN, 0.0), (GLIDE, 0.035), (VIB_SHAPE, 1.0), (VIB_DEPTH, 28.0), (VIB_RATE, 6.4)],
        ),
        s(
            hard,
            "Paper lanterns in E",
            &[
                (KEY, 4.0),
                (SCALE, 28.0),
                (SPEED, 0.006),
                (HUMAN, 0.0),
                (THROAT, 1.0),
                (GLIDE, 0.02),
                (VIB_SHAPE, 1.0),
                (VIB_DEPTH, 20.0),
                (VIB_DELAY, 0.4),
            ],
        ),
        s(hard, "Ends on the minor chord of A", &[(KEY, 9.0), (SCALE, 35.0), (SPEED, 0.0), (HUMAN, 0.0), (OWN_VIB, 0.0), (THROAT, 0.5)]),
        s(
            hard,
            "Jumps to the chord of F major",
            &[(KEY, 5.0), (SCALE, 34.0), (SPEED, 0.0), (HUMAN, 0.0), (MODE, 1.0), (STEADY, 0.0), (KEEP, 0.0)],
        ),
        // Second voices.
        s(layer, "Octave down ad-lib", &[(TRANSPOSE, -12.0), (THROAT, -2.0), (SPEED, 0.01), (HUMAN, 0.0), (BLEND, 0.62)]),
        s(layer, "Octave up, glassy", &[(TRANSPOSE, 12.0), (THROAT, 2.5), (SPEED, 0.0), (HUMAN, 0.0), (BLEND, 0.4)]),
        s(layer, "Two octaves down, under the hook", &[(TRANSPOSE, -24.0), (THROAT, -4.0), (SPEED, 0.01), (BLEND, 0.5)]),
        s(
            layer,
            "Fourth below, in the scale",
            &[(TRANSPOSE, -5.0), (IN_KEY, 1.0), (SCALE, 1.0), (SPEED, 0.008), (BLEND, 0.5), (THROAT, -0.8)],
        ),
        s(layer, "Fifth above, like a ghost", &[(TRANSPOSE, 7.0), (SPEED, 0.02), (THROAT, 1.5), (BLEND, 0.28)]),
        s(layer, "Sixth below, in the scale", &[(TRANSPOSE, -9.0), (IN_KEY, 1.0), (SCALE, 1.0), (SPEED, 0.012), (THROAT, -1.4)]),
        s(layer, "Same note, another head", &[(BLEND, 0.5), (THROAT, 4.0), (DETUNE, -14.0), (SPEED, 0.03)]),
        // Machines.
        s(
            robot,
            "Commander behind a mask",
            &[(TRANSPOSE, -7.0), (THROAT, -5.0), (SPEED, 0.0), (HUMAN, 0.0), (OWN_VIB, 0.0), (SCALE, 37.0), (AMOUNT, 1.0)],
        ),
        s(
            robot,
            "Toy with a loose battery",
            &[
                (TRANSPOSE, 7.0),
                (THROAT, 9.0),
                (SPEED, 0.0),
                (HUMAN, 0.0),
                (VIB_SHAPE, 3.0),
                (VIB_RATE, 8.5),
                (VIB_DEPTH, 140.0),
                (VIB_DELAY, 0.0),
                (VIB_RISE, 0.0),
                (VIB_WANDER, 0.6),
            ],
        ),
        s(robot, "Whole tones, no way home", &[(SCALE, 15.0), (SPEED, 0.0), (HUMAN, 0.0), (OWN_VIB, 0.0), (GLIDE, 0.02), (MODE, 1.0)]),
        notes(s(robot, "Two notes, a tritone apart", &[(SPEED, 0.0), (HUMAN, 0.0), (OWN_VIB, 0.0), (STEADY, 0.0)]), &[0, 6]),
        notes(
            s(
                robot,
                "Doorbell from any word",
                &[(SPEED, 0.0), (HUMAN, 0.0), (OWN_VIB, 0.0), (TRANSPOSE, 12.0), (THROAT, 3.0), (GLIDE, 0.12)],
            ),
            &[4, 0, 7],
        ),
        s(
            robot,
            "Throat like a machine gun",
            &[
                (SPEED, 0.0),
                (HUMAN, 0.0),
                (VIB_SHAPE, 3.0),
                (VIB_RATE, 12.0),
                (VIB_DEPTH, 0.0),
                (VIB_LOUD, 1.0),
                (VIB_THROAT, 1.0),
                (VIB_DELAY, 0.0),
                (VIB_RISE, 0.0),
                (VIB_WANDER, 0.0),
            ],
        ),
        // Vibrato.
        s(
            vib,
            "Goat on the hill",
            &[
                (SPEED, 0.02),
                (OWN_VIB, 0.0),
                (VIB_SHAPE, 2.0),
                (VIB_RATE, 10.5),
                (VIB_DEPTH, 75.0),
                (VIB_LOUD, 0.9),
                (VIB_DELAY, 0.05),
                (VIB_RISE, 0.0),
                (VIB_WANDER, 0.5),
            ],
        ),
        s(
            vib,
            "Slow waves under the long notes",
            &[(SPEED, 0.03), (OWN_VIB, 0.0), (VIB_SHAPE, 1.0), (VIB_RATE, 2.1), (VIB_DEPTH, 140.0), (VIB_DELAY, 0.1), (VIB_RISE, 0.5)],
        ),
        s(
            vib,
            "Soul singer, last line",
            &[
                (SPEED, 0.05),
                (HUMAN, 0.4),
                (VIB_SHAPE, 1.0),
                (VIB_RATE, 6.3),
                (VIB_DEPTH, 105.0),
                (VIB_DELAY, 0.3),
                (VIB_RISE, 0.7),
                (VIB_LOUD, 0.6),
                (GLIDE, 0.06),
            ],
        ),
        s(
            vib,
            "Every note scooped from below",
            &[
                (SPEED, 0.0),
                (HUMAN, 0.0),
                (VIB_SHAPE, 4.0),
                (VIB_RATE, 1.6),
                (VIB_DEPTH, 160.0),
                (VIB_DELAY, 0.0),
                (VIB_RISE, 0.0),
                (VIB_LOUD, 0.0),
                (VIB_WANDER, 0.0),
            ],
        ),
        s(
            vib,
            "Loudness shakes, pitch stands",
            &[
                (SPEED, 0.01),
                (OWN_VIB, 0.0),
                (VIB_SHAPE, 1.0),
                (VIB_RATE, 5.0),
                (VIB_DEPTH, 0.0),
                (VIB_LOUD, 0.9),
                (VIB_THROAT, 0.3),
                (VIB_DELAY, 0.1),
            ],
        ),
        // Somebody else.
        s(other, "Trailer narrator", &[(TRANSPOSE, -5.0), (THROAT, -3.2), (AMOUNT, 0.0)]),
        s(other, "Villain on the telephone", &[(TRANSPOSE, -10.0), (THROAT, -6.5), (AMOUNT, 0.0), (DETUNE, -20.0), (BLEND, 0.85)]),
        s(other, "Child", &[(TRANSPOSE, 6.0), (THROAT, 4.0), (AMOUNT, 0.3)]),
        s(other, "Helium, same song", &[(THROAT, 9.0), (SPEED, 0.04)]),
        s(other, "Slowed and low", &[(TRANSPOSE, -4.0), (KEEP, 0.0), (AMOUNT, 0.6), (SPEED, 0.06), (OWN_VIB, 1.5)]),
        s(other, "Sped up for the internet", &[(TRANSPOSE, 4.0), (KEEP, 0.0), (AMOUNT, 0.8), (SPEED, 0.02), (OWN_VIB, 0.8)]),
        s(other, "Witness, face hidden", &[(TRANSPOSE, -7.0), (KEEP, 0.0), (AMOUNT, 0.0), (OWN_VIB, 0.4)]),
        s(other, "Troll in a small body", &[(TRANSPOSE, -9.0), (THROAT, 7.0), (AMOUNT, 0.0)]),
        // Keys.
        s(play, "Monster on the low keys", &[(KEYS, 2.0), (EMPTY, 2.0), (THROAT, -7.0), (SPEED, 0.01), (HUMAN, 0.0), (TRANSPOSE, -12.0)]),
        s(play, "Keys slide the hook around", &[(KEYS, 2.0), (EMPTY, 1.0), (GLIDE, 0.18), (SPEED, 0.0), (HUMAN, 0.0), (OWN_VIB, 0.3)]),
        s(
            play,
            "Only the keys I hold, hard",
            &[(KEYS, 1.0), (EMPTY, 1.0), (SPEED, 0.0), (HUMAN, 0.0), (MODE, 1.0), (STEADY, 0.0), (KEEP, 0.0)],
        ),
        // Instruments.
        s(tone, "Trumpet, straight as a ruler", &[(TYPE, 4.0), (SPEED, 0.012), (KEEP, 0.0), (HUMAN, 0.0), (OWN_VIB, 0.0), (SCALE, 1.0)]),
        s(
            tone,
            "808 slides, on the note",
            &[(TYPE, 4.0), (SPEED, 0.0), (KEEP, 0.0), (GLIDE, 0.10), (SCALE, 2.0), (HUMAN, 0.0), (TRANSPOSE, -12.0)],
        ),
        s(
            tone,
            "Cello with a slow hand",
            &[
                (TYPE, 4.0),
                (SPEED, 0.07),
                (GLIDE, 0.12),
                (VIB_SHAPE, 1.0),
                (VIB_RATE, 4.6),
                (VIB_DEPTH, 32.0),
                (VIB_DELAY, 0.15),
                (THROAT, -1.5),
            ],
        ),
    ]
}
