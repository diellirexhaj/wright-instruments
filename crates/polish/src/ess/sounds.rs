//! The built-in settings of Esswright.

use super::P::{self, *};
use wright_core::Preset;

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let sung = "Singing";
    let said = "Speaking";
    let all = "Whole voice";
    let other = "Not a voice";
    let hear = "Tools";
    vec![
        s(sung, "Soft s", &[]),
        s(sung, "Barely there", &[(RANGE, 4.0), (THRESHOLD, -31.0), (RELEASE, 0.05)]),
        s(sung, "Bright pop voice", &[(VOICE, 2.0), (RANGE, 8.0), (THRESHOLD, -36.0), (LOW, 5200.0), (SPLIT, 4600.0)]),
        s(sung, "Deep voice, dark s", &[(VOICE, 0.0), (LOW, 3900.0), (SPLIT, 3000.0), (RANGE, 9.0)]),
        s(sung, "Only the needles", &[(MODE, 2.0), (RANGE, 14.0), (THRESHOLD, -38.0)]),
        s(sung, "Airy and close", &[(VOICE, 4.0), (MODE, 2.0), (RANGE, 9.0), (THRESHOLD, -36.0), (RELEASE, 0.02)]),
        s(sung, "Compressed too hard", &[(RANGE, 14.0), (THRESHOLD, -40.0), (RELEASE, 0.05), (AHEAD, 0.004), (ATTACK, 0.0005)]),
        s(sung, "Doubles without lisp", &[(RANGE, 18.0), (THRESHOLD, -44.0), (RELEASE, 0.07)]),
        s(sung, "Choir", &[(LINK, 0.3), (MODE, 2.0), (RANGE, 8.0), (SURE, 0.5), (THRESHOLD, -38.0), (RELEASE, 0.08)]),
        s(sung, "Child", &[(VOICE, 3.0), (RANGE, 9.0), (LOW, 4800.0)]),
        s(said, "Clear speech", &[(MODE, 0.0), (RANGE, 6.0), (THRESHOLD, -33.0), (RELEASE, 0.03)]),
        s(
            said,
            "Late night radio",
            &[(VOICE, 0.0), (MODE, 1.0), (SPLIT, 2600.0), (LOW, 3600.0), (RANGE, 11.0), (THRESHOLD, -38.0), (POP, 1.0)],
        ),
        s(
            said,
            "Headset microphone",
            &[(RANGE, 12.0), (THRESHOLD, -38.0), (HARSH, 1.0), (HARSH_RANGE, 6.0), (POP, 1.0), (POP_RANGE, 24.0)],
        ),
        s(said, "Whispered story", &[(VOICE, 4.0), (MODE, 2.0), (RANGE, 10.0), (THRESHOLD, -40.0), (AHEAD, 0.003)]),
        s(said, "Long text, no edits", &[(MODE, 1.0), (RANGE, 8.0), (BREATH, 1.0), (BREATH_RANGE, 10.0), (POP, 1.0), (POP_RANGE, 15.0)]),
        s(all, "Clean voice, all at once", &[(BREATH, 1.0), (POP, 1.0), (HARSH, 1.0), (HARSH_RANGE, 4.0)]),
        s(all, "Breaths half as loud", &[(RANGE, 0.0), (BREATH, 1.0), (BREATH_RANGE, 6.0), (BREATH_FADE, 0.05)]),
        s(all, "Breaths gone", &[(RANGE, 0.0), (BREATH, 1.0), (BREATH_RANGE, 40.0), (BREATH_FIND, 0.65), (BREATH_FADE, 0.02)]),
        s(all, "Pops gone", &[(RANGE, 0.0), (POP, 1.0), (POP_RANGE, 30.0), (POP_FIND, 0.6), (POP_FREQ, 170.0)]),
        s(all, "Loud notes without edge", &[(RANGE, 4.0), (HARSH, 1.0), (HARSH_LEVEL, -34.0), (HARSH_RANGE, 9.0)]),
        s(
            all,
            "Nasal and hard",
            &[(RANGE, 5.0), (HARSH, 1.0), (HARSH_LOW, 1000.0), (HARSH_HIGH, 3000.0), (HARSH_LEVEL, -34.0), (HARSH_RANGE, 8.0)],
        ),
        s(
            other,
            "Cymbals over a voice mic",
            &[(VOICE, 5.0), (SURE, 0.4), (LOW, 6000.0), (HIGH, 16_000.0), (SPLIT, 5000.0), (THRESHOLD, -44.0), (RELEASE, 0.12)],
        ),
        s(
            other,
            "Hi-hat too close",
            &[
                (VOICE, 5.0),
                (LOW, 6500.0),
                (HIGH, 17_000.0),
                (SPLIT, 5500.0),
                (THRESHOLD, -46.0),
                (RANGE, 12.0),
                (RELEASE, 0.06),
                (ATTACK, 0.0003),
            ],
        ),
        s(
            other,
            "Fingers on strings",
            &[(VOICE, 5.0), (SURE, 0.9), (LOW, 2500.0), (HIGH, 9000.0), (SPLIT, 2000.0), (MODE, 2.0), (THRESHOLD, -46.0), (RANGE, 12.0)],
        ),
        s(
            other,
            "Bright mix, wide band",
            &[
                (VOICE, 5.0),
                (SURE, 0.0),
                (LOW, 5000.0),
                (HIGH, 14_000.0),
                (MODE, 1.0),
                (SPLIT, 4500.0),
                (THRESHOLD, -38.0),
                (RANGE, 5.0),
                (RELEASE, 0.1),
            ],
        ),
        s(other, "Middle of a finished mix", &[(PLACE, 1.0), (RANGE, 7.0), (THRESHOLD, -44.0), (MODE, 2.0)]),
        s(other, "Wide shimmer down", &[(PLACE, 2.0), (VOICE, 5.0), (SURE, 0.2), (RANGE, 6.0), (THRESHOLD, -50.0)]),
        s(other, "Reverb without hiss", &[(SIDE, 1.0), (MODE, 1.0), (RANGE, 24.0), (THRESHOLD, -44.0), (RELEASE, 0.12), (SPLIT, 3000.0)]),
        s(hear, "Only the s", &[(LISTEN, 1.0), (RANGE, 30.0), (THRESHOLD, -46.0), (SURE, 0.9)]),
        s(hear, "Loud s for finding them", &[(LISTEN, 2.0)]),
    ]
}
