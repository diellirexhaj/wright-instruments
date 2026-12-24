//! The built-in sounds of Vocodewright. Most of them know their own chords, so that they sound
//! without a keyboard.

use super::P::{self, *};
use super::{BEAT, KINDS, LEARNED, OWN, ROOTS, TONE};
use wright_core::Preset;

// Places in the lists of chords and choices.
const ONE: f32 = 0.0;
const OCT: f32 = 1.0;
const FIFTH: f32 = 2.0;
const MAJ: f32 = 3.0;
const MIN: f32 = 4.0;
const SUS4: f32 = 5.0;
const SUS2: f32 = 6.0;
const MAJ7: f32 = 7.0;
const MIN7: f32 = 8.0;
const SEVEN: f32 = 9.0;
const MAJ9: f32 = 10.0;
const MIN9: f32 = 11.0;
const DIM: f32 = 13.0;
const AUG: f32 = 14.0;
const FOURTHS: f32 = 15.0;
const CLUSTER: f32 = 16.0;

/// Chords of a song: roots with their kinds, the rest repeats.
fn song(all: &[(f32, f32)]) -> (Vec<f32>, Vec<f32>) {
    (0..8).map(|k| all[k % all.len()]).unzip()
}

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, chords: &[(f32, f32)], set: &[(P, f32)]| {
        let (roots, kinds) = song(chords);
        Preset::new(bank, name).with(&[(COUNT, chords.len() as f32)]).with(set).array(ROOTS, roots).array(KINDS, kinds)
    };
    let (robots, songs, keys, talk, machines, beat, odd) =
        ("Robots", "Songs by heart", "On the keys", "Talk box", "Speaking machines", "In rhythm", "Not quite human");
    let still = (WALK, 0.0);
    let a_minor = [(9.0, MIN), (5.0, MAJ), (0.0, MAJ), (7.0, MAJ)];
    vec![
        s(songs, "Four chords and a tin man", &a_minor, &[]),
        s(
            robots,
            "Classic robot",
            &[(9.0, ONE)],
            &[still, (OCTAVE, 2.0), (UNISON, 1.0), (SUB, 0.0), (NOISE, 0.12), (BANDS, 2.0), (CLEAR, 0.7), (WIDE, 0.0)],
        ),
        s(
            robots,
            "Around the world",
            &[(4.0, MIN7), (9.0, MIN7), (11.0, MIN7), (7.0, MAJ7)],
            &[(BANDS, 1.0), (UNISON, 1.0), (PULSE, 0.5), (WIDTH, 0.3), (SHARP, 0.35), (RELEASE, 0.05), (ENSEMBLE, 0.3), (CLEAR, 0.45)],
        ),
        s(
            robots,
            "Rusty butler",
            &[(2.0, FIFTH)],
            &[still, (OCTAVE, 2.0), (RUST, 0.45), (CRUSH, 0.25), (BANDS, 0.0), (SHARP, 0.6), (ATTACK, 0.001), (HISS_KIND, 1.0)],
        ),
        s(
            robots,
            "Giant made of sheet metal",
            &[(4.0, OCT)],
            &[still, (OCTAVE, 1.0), (SHIFT, -6.0), (SUB, 0.7), (PULSE, 0.6), (ROOM, 0.35), (ROOM_SIZE, 0.7), (RUST, 0.2), (RELEASE, 0.09)],
        ),
        s(
            robots,
            "Small helper",
            &[(7.0, ONE)],
            &[
                still,
                (OCTAVE, 4.0),
                (SHIFT, 6.0),
                (SUB, 0.0),
                (UNISON, 1.0),
                (PULSE, 0.8),
                (SAW, 0.0),
                (WIDTH, 0.5),
                (BANDS, 3.0),
                (CRUSH, 0.3),
                (VIBRATO, 18.0),
                (VIB_RATE, 6.4),
            ],
        ),
        s(
            songs,
            "Slow strings that speak",
            &[(5.0, MAJ7), (4.0, MIN7), (2.0, MIN9), (7.0, SUS4)],
            &[
                (BANDS, 7.0),
                (UNISON, 7.0),
                (DETUNE, 26.0),
                (SPREAD, 1.0),
                (SYN_ATTACK, 0.35),
                (SYN_RELEASE, 0.9),
                (RELEASE, 0.16),
                (ENSEMBLE, 0.6),
                (ROOM, 0.35),
                (WIDE, 0.7),
                (WALK, 4.0),
            ],
        ),
        s(
            songs,
            "Neon drive",
            &[(6.0, MIN), (2.0, MAJ), (9.0, MAJ), (4.0, MAJ)],
            &[
                (UNISON, 5.0),
                (DETUNE, 22.0),
                (PULSE, 0.4),
                (ECHO, 0.35),
                (ECHO_BACK, 0.45),
                (ENSEMBLE, 0.4),
                (HISS, 0.75),
                (HIGH, 12_000.0),
            ],
        ),
        s(
            songs,
            "Gospel from a tin can",
            &[(5.0, MAJ), (0.0, SEVEN), (10.0, MAJ), (11.0, DIM)],
            &[
                (UNISON, 3.0),
                (PULSE, 0.7),
                (WIDTH, 0.4),
                (SAW, 0.3),
                (WALK, 2.0),
                (VIBRATO, 14.0),
                (VIB_RATE, 6.3),
                (LOW, 160.0),
                (HIGH, 6000.0),
                (RUST, 0.2),
            ],
        ),
        s(
            songs,
            "Late train home",
            &[(2.0, MIN9), (7.0, SEVEN), (0.0, MAJ9), (9.0, MIN7)],
            &[
                (MODE, 1.0),
                (TUBES, 30.0),
                (UNISON, 3.0),
                (SAW, 0.5),
                (PULSE, 0.4),
                (WIDTH, 0.35),
                (ROOM, 0.25),
                (ENSEMBLE, 0.35),
                (HISS, 0.45),
            ],
        ),
        s(
            songs,
            "Anthem",
            &[(0.0, MAJ), (7.0, MAJ), (9.0, MIN), (5.0, SUS2)],
            &[
                (UNISON, 7.0),
                (DETUNE, 34.0),
                (SPREAD, 1.0),
                (SUB, 0.5),
                (BANDS, 6.0),
                (CLEAR, 0.8),
                (HISS, 0.8),
                (VOICE, -14.0),
                (ROOM, 0.25),
                (TOGETHER, 0.0),
            ],
        ),
        s(songs, "Only my own melody", &[(0.0, OCT)], &[still, (NOTES, 2.0), (UNISON, 3.0), (GLIDE, 0.03), (BANDS, 5.0)]),
        s(
            songs,
            "Harmony on my melody",
            &[(0.0, MAJ)],
            &[still, (NOTES, 2.0), (UNISON, 3.0), (GLIDE, 0.02), (BANDS, 5.0), (VOICE, -8.0), (ENSEMBLE, 0.3)],
        ),
        s(keys, "Play me", &a_minor, &[(NOTES, 0.0), (SLOT, 0.0)]),
        s(
            keys,
            "Soft hands",
            &a_minor,
            &[
                (NOTES, 0.0),
                (BANDS, 6.0),
                (SAW, 0.35),
                (PULSE, 0.35),
                (WIDTH, 0.4),
                (SYN_ATTACK, 0.06),
                (SYN_RELEASE, 0.6),
                (RELEASE, 0.11),
                (ENSEMBLE, 0.5),
                (ROOM, 0.3),
                (CLEAR, 0.35),
            ],
        ),
        s(
            keys,
            "One finger, big chord",
            &[(0.0, MIN9)],
            &[(NOTES, 0.0), (ONE_KEY, 1.0), (UNISON, 5.0), (DETUNE, 24.0), (SPREAD, 0.9), (ENSEMBLE, 0.3)],
        ),
        s(keys, "Second input speaks", &a_minor, &[(NOTES, 0.0), (SOURCE, 1.0), (BANDS, 6.0), (CLEAR, 0.75), (WIDE, 0.0), (HISS, 0.7)]),
        s(
            keys,
            "Bass that talks",
            &a_minor,
            &[
                (NOTES, 0.0),
                (LINE, 1.0),
                (GLIDE, 0.05),
                (SUB, 0.9),
                (UNISON, 2.0),
                (DETUNE, 9.0),
                (BANDS, 3.0),
                (LOW, 70.0),
                (SHARP, 0.6),
                (RUST, 0.25),
                (WIDE, 0.0),
            ],
        ),
        s(
            talk,
            "Tube in the mouth",
            &a_minor,
            &[
                (MODE, 2.0),
                (NOTES, 2.0),
                (LINE, 1.0),
                (GLIDE, 0.04),
                (UNISON, 1.0),
                (SUB, 0.0),
                (NOISE, 0.0),
                (VIBRATO, 22.0),
                (VIB_RATE, 5.4),
                (HISS, 0.35),
            ],
        ),
        s(
            talk,
            "Funk lead on the keys",
            &a_minor,
            &[
                (MODE, 2.0),
                (NOTES, 0.0),
                (LINE, 1.0),
                (GLIDE, 0.07),
                (UNISON, 1.0),
                (SAW, 1.0),
                (SUB, 0.3),
                (NOISE, 0.0),
                (VIBRATO, 30.0),
                (VIB_RATE, 5.8),
                (DRIVE, 0.5),
                (HISS, 0.3),
            ],
        ),
        s(
            talk,
            "Stadium guitar",
            &[(9.0, FIFTH), (7.0, FIFTH), (2.0, FIFTH), (4.0, FIFTH)],
            &[
                (MODE, 2.0),
                (OCTAVE, 2.0),
                (DRIVE, 0.95),
                (HORN, 0.8),
                (TUBE, 120.0),
                (UNISON, 2.0),
                (SUB, 0.0),
                (ROOM, 0.35),
                (ECHO, 0.25),
                (TOGETHER, 0.0),
                (HISS, 0.3),
            ],
        ),
        s(
            talk,
            "Garden hose",
            &[(2.0, OCT)],
            &[
                still,
                (MODE, 2.0),
                (TUBE, 240.0),
                (HORN, 1.0),
                (DRIVE, 0.6),
                (OCTAVE, 2.0),
                (UNISON, 1.0),
                (PULSE, 0.8),
                (SAW, 0.2),
                (TUBES, 14.0),
            ],
        ),
        s(
            machines,
            "Clear as a bell",
            &[(0.0, MAJ9), (9.0, MIN9), (5.0, MAJ9), (7.0, SUS4)],
            &[(MODE, 1.0), (TUBES, 48.0), (UNISON, 5.0), (CLEAR, 1.0), (SHARP, 0.65), (HISS, 0.7), (WALK, 4.0)],
        ),
        s(
            machines,
            "Toy that spells words",
            &[(9.0, ONE)],
            &[
                still,
                (MODE, 1.0),
                (TUBES, 10.0),
                (OCTAVE, 2.0),
                (UNISON, 1.0),
                (SAW, 0.0),
                (PULSE, 1.0),
                (WIDTH, 0.12),
                (SUB, 0.0),
                (CRUSH, 0.55),
                (HISS_KIND, 1.0),
                (HISS, 0.5),
            ],
        ),
        s(
            machines,
            "Whispering computer",
            &[(0.0, ONE)],
            &[still, (MODE, 1.0), (SAW, 0.0), (SUB, 0.0), (NOISE, 1.0), (TUBES, 40.0), (ROOM, 0.3), (ROOM_SIZE, 0.6), (HISS, 0.5)],
        ),
        s(
            machines,
            "Whale at the terminal",
            &[(4.0, MIN), (0.0, MAJ7)],
            &[
                (MODE, 1.0),
                (SHIFT, -9.0),
                (OCTAVE, 2.0),
                (RELEASE, 0.4),
                (ATTACK, 0.05),
                (SYN_ATTACK, 0.4),
                (GLIDE, 0.25),
                (UNISON, 5.0),
                (ROOM, 0.55),
                (ROOM_SIZE, 0.95),
                (WALK, 4.0),
                (ECHO, 0.3),
            ],
        ),
        s(beat, "Chopped choir", &a_minor, &[(RHYTHM, 1.0), (PACE, 3.0), (UNISON, 5.0), (BANDS, 5.0), (ECHO, 0.3), (SPREAD, 0.9)]),
        s(
            beat,
            "Held vowel, sixteenths",
            &[(9.0, MIN7), (2.0, MIN7), (5.0, MAJ7), (4.0, SEVEN)],
            &[(RHYTHM, 0.9), (RELEASE, 1.2), (PULSE, 0.7), (WIDTH, 0.25), (SAW, 0.2), (BANDS, 6.0), (ECHO, 0.4), (ECHO_TIME, 2.0)],
        )
        .array(BEAT, vec![1.0, 0.3, 0.6, 1.0, 0.0, 0.8, 0.3, 0.7, 1.0, 0.3, 0.6, 1.0, 0.0, 0.8, 1.0, 0.7]),
        s(
            beat,
            "Pumping",
            &[(5.0, MAJ), (7.0, MAJ), (9.0, MIN), (9.0, MIN)],
            &[(RHYTHM, 0.85), (PACE, 3.0), (UNISON, 7.0), (DETUNE, 30.0), (SPREAD, 1.0), (SUB, 0.4), (RELEASE, 0.12)],
        )
        .array(BEAT, vec![0.0, 0.35, 0.75, 1.0, 0.0, 0.35, 0.75, 1.0, 0.0, 0.35, 0.75, 1.0, 0.0, 0.35, 0.75, 1.0]),
        s(
            beat,
            "Morse operator",
            &[(9.0, ONE)],
            &[
                still,
                (OCTAVE, 4.0),
                (RHYTHM, 1.0),
                (PACE, 4.0),
                (SAW, 0.0),
                (PULSE, 1.0),
                (UNISON, 1.0),
                (SUB, 0.0),
                (CRUSH, 0.35),
                (LOW, 180.0),
                (HIGH, 4000.0),
            ],
        )
        .array(BEAT, vec![1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 0.0]),
        s(odd, "Upside down", &a_minor, &[(SWAP, 2.0), (BANDS, 4.0), (UNISON, 5.0), (RELEASE, 0.08), (CLEAR, 0.9)]),
        s(
            odd,
            "Words shaken in a box",
            &[(2.0, SUS2), (9.0, SUS2)],
            &[(SWAP, 3.0), (BANDS, 6.0), (SHARP, 0.75), (ECHO, 0.35), (ROOM, 0.3), (WIDE, 1.0)],
        ),
        s(
            odd,
            "Stretched face",
            &[(0.0, FOURTHS), (10.0, FOURTHS)],
            &[(STRETCH, 0.7), (SHIFT, -4.0), (BANDS, 7.0), (UNISON, 3.0), (ENSEMBLE, 0.5), (WALK, 4.0)],
        ),
        s(
            odd,
            "Ghosts in the wires",
            &[(1.0, CLUSTER), (0.0, AUG)],
            &[
                (NOISE, 0.7),
                (SAW, 0.3),
                (BANDS, 8.0),
                (SHARP, 0.95),
                (RELEASE, 0.7),
                (ATTACK, 0.04),
                (ROOM, 0.6),
                (ROOM_SIZE, 0.9),
                (WALK, 4.0),
                (SYN_ATTACK, 0.5),
            ],
        ),
        s(
            odd,
            "Frozen word (switch Freeze)",
            &[(9.0, MIN9), (5.0, MAJ9)],
            &[(WALK, 3.0), (BANDS, 8.0), (UNISON, 7.0), (DETUNE, 20.0), (RELEASE, 0.3), (ROOM, 0.4), (ENSEMBLE, 0.4)],
        ),
        s(odd, "Chord that you taught it", &[(9.0, LEARNED as f32)], &[still, (UNISON, 3.0), (OCTAVE, 2.0), (TOGETHER, 0.0)])
            .array(OWN, vec![5.0, 0.0, 7.0, 10.0, 15.0, 17.0, 0.0, 0.0, 0.0]),
        s(
            odd,
            "Telephone from 1962",
            &[(4.0, MIN7), (9.0, SEVEN)],
            &[(LOW, 300.0), (HIGH, 3200.0), (BANDS, 2.0), (RUST, 0.35), (CRUSH, 0.4), (PULSE, 0.8), (SAW, 0.1), (WIDTH, 0.2)],
        )
        .array(TONE, vec![-12.0, -6.0, -2.0, 0.0, 3.0, 5.0, 6.0, 6.0, 5.0, 4.0, 2.0, 0.0, -4.0, -8.0, -14.0, -20.0]),
    ]
}
