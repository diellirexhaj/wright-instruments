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
    let first = vec![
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
    ];
    [first, singing(), speaking(), whole(), others(), tools()].concat()
}

// ---- for everything that a beat is made of ----

fn new(bank: &str, name: &str, set: &[(P, f32)]) -> Preset {
    Preset::new(bank, name).with(set)
}

fn singing() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Singing", name, set);
    vec![
        s("Rap, spitting s", &[(VOICE, 0.0), (LOW, 4200.0), (RANGE, 13.0), (THRESHOLD, -42.0), (ATTACK, 0.0003), (RELEASE, 0.02)]),
        s(
            "Rap, t and k too",
            &[
                (VOICE, 5.0),
                (SURE, 0.25),
                (LOW, 3200.0),
                (HIGH, 13_000.0),
                (SPLIT, 2800.0),
                (RANGE, 7.0),
                (THRESHOLD, -42.0),
                (RELEASE, 0.015),
            ],
        ),
        s(
            "R&B, silk",
            &[
                (VOICE, 2.0),
                (RANGE, 6.0),
                (THRESHOLD, -40.0),
                (ATTACK, 0.002),
                (RELEASE, 0.08),
                (AHEAD, 0.004),
                (HARSH, 1.0),
                (HARSH_RANGE, 3.0),
            ],
        ),
        s(
            "Loud chorus",
            &[(MODE, 1.0), (VOICE, 2.0), (RANGE, 11.0), (THRESHOLD, -38.0), (HARSH, 1.0), (HARSH_LEVEL, -32.0), (HARSH_RANGE, 6.0)],
        ),
        s("Ad-libs before a long echo", &[(MODE, 1.0), (SPLIT, 3200.0), (RANGE, 22.0), (THRESHOLD, -46.0), (HOLD, 0.02), (RELEASE, 0.09)]),
        s("Backing voices, hardly an s", &[(MODE, 0.0), (RANGE, 20.0), (THRESHOLD, -46.0), (HOLD, 0.01), (RELEASE, 0.05), (AHEAD, 0.005)]),
        s("Vocal bus, last net", &[(MODE, 2.0), (SURE, 0.6), (RANGE, 5.0), (THRESHOLD, -38.0), (LINK, 0.7), (RELEASE, 0.05)]),
        s(
            "Old ballad, dark plate",
            &[
                (MODE, 1.0),
                (SPLIT, 2400.0),
                (VOICE, 1.0),
                (LOW, 3800.0),
                (RANGE, 10.0),
                (THRESHOLD, -40.0),
                (RELEASE, 0.14),
                (ATTACK, 0.003),
            ],
        ),
    ]
}

fn speaking() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Speaking", name, set);
    vec![
        s(
            "Voice-over, dry studio",
            &[(MODE, 2.0), (RANGE, 8.0), (THRESHOLD, -40.0), (BREATH, 1.0), (BREATH_RANGE, 14.0), (POP, 1.0), (POP_RANGE, 18.0)],
        ),
        s(
            "Interview on the street",
            &[
                (MODE, 1.0),
                (SPLIT, 3400.0),
                (RANGE, 10.0),
                (THRESHOLD, -42.0),
                (HARSH, 1.0),
                (HARSH_LEVEL, -36.0),
                (HARSH_RANGE, 7.0),
                (POP, 1.0),
                (POP_FREQ, 200.0),
            ],
        ),
        s(
            "Film dialogue, untouched feel",
            &[
                (BREATH_FIND, 0.75),
                (MODE, 2.0),
                (RANGE, 5.0),
                (THRESHOLD, -40.0),
                (AHEAD, 0.005),
                (RELEASE, 0.06),
                (BREATH, 1.0),
                (BREATH_RANGE, 6.0),
            ],
        ),
        s(
            "Shouted characters",
            &[
                (MODE, 1.0),
                (RANGE, 9.0),
                (THRESHOLD, -36.0),
                (HARSH, 1.0),
                (HARSH_LOW, 1800.0),
                (HARSH_HIGH, 6000.0),
                (HARSH_LEVEL, -38.0),
                (HARSH_RANGE, 12.0),
            ],
        ),
        s(
            "Audio book, breaths stay soft",
            &[(BREATH_FIND, 0.75), (MODE, 0.0), (RANGE, 7.0), (THRESHOLD, -39.0), (BREATH, 1.0), (BREATH_RANGE, 10.0), (BREATH_FADE, 0.10)],
        ),
    ]
}

fn whole() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Whole voice", name, set);
    vec![
        s(
            "Before a hard compressor",
            &[(RANGE, 10.0), (THRESHOLD, -42.0), (BREATH, 1.0), (BREATH_RANGE, 20.0), (BREATH_FIND, 0.5), (POP, 1.0)],
        ),
        s(
            "Rap, everything in order",
            &[
                (VOICE, 0.0),
                (MODE, 1.0),
                (RANGE, 9.0),
                (THRESHOLD, -40.0),
                (HARSH, 1.0),
                (HARSH_LEVEL, -36.0),
                (HARSH_RANGE, 5.0),
                (BREATH, 1.0),
                (BREATH_RANGE, 12.0),
            ],
        ),
        s("Mouth too near, thumps out", &[(RANGE, 0.0), (POP, 1.0), (POP_FREQ, 240.0), (POP_RANGE, 20.0), (POP_FIND, 0.4)]),
        s(
            "Honk of loud vowels",
            &[(RANGE, 0.0), (HARSH, 1.0), (HARSH_LOW, 800.0), (HARSH_HIGH, 2000.0), (HARSH_LEVEL, -36.0), (HARSH_RANGE, 7.0)],
        ),
    ]
}

fn others() -> Vec<Preset> {
    // Anything may be the culprit, not only an s.
    let s = |name: &str, set: &[(P, f32)]| new("Not a voice", name, [&[(VOICE, 5.0)], set].concat().as_slice());
    vec![
        s(
            "Saxophone, less reed",
            &[(SURE, 0.1), (LOW, 2500.0), (HIGH, 9000.0), (SPLIT, 2300.0), (MODE, 1.0), (THRESHOLD, -46.0), (RANGE, 6.0), (RELEASE, 0.10)],
        ),
        s(
            "Strings, less rosin",
            &[(SURE, 0.2), (LOW, 2200.0), (HIGH, 6000.0), (MODE, 2.0), (THRESHOLD, -56.0), (RANGE, 7.0), (ATTACK, 0.01), (RELEASE, 0.25)],
        ),
        s(
            "Acoustic guitar, softer pick",
            &[
                (SURE, 0.3),
                (LOW, 4000.0),
                (HIGH, 13_000.0),
                (SPLIT, 3500.0),
                (THRESHOLD, -50.0),
                (RANGE, 9.0),
                (ATTACK, 0.0002),
                (AHEAD, 0.003),
                (RELEASE, 0.02),
            ],
        ),
        s(
            "Hats inside a breakbeat",
            &[
                (SURE, 0.4),
                (LOW, 7000.0),
                (HIGH, 18_000.0),
                (SPLIT, 6500.0),
                (THRESHOLD, -52.0),
                (RANGE, 9.0),
                (ATTACK, 0.0002),
                (RELEASE, 0.05),
            ],
        ),
        s(
            "Snare, thinner wires",
            &[
                (SURE, 0.2),
                (LOW, 3500.0),
                (HIGH, 10_000.0),
                (SPLIT, 3000.0),
                (THRESHOLD, -40.0),
                (RANGE, 8.0),
                (ATTACK, 0.005),
                (HOLD, 0.05),
                (RELEASE, 0.10),
            ],
        ),
        s(
            "Distorted guitar, less wasps",
            &[
                (SURE, 0.0),
                (LOW, 3000.0),
                (HIGH, 8000.0),
                (SPLIT, 2700.0),
                (THRESHOLD, -50.0),
                (RANGE, 8.0),
                (ATTACK, 0.004),
                (RELEASE, 0.15),
            ],
        ),
        s(
            "Lead synth, only the sting",
            &[(RANGE, 0.0), (HARSH, 1.0), (HARSH_LOW, 2500.0), (HARSH_HIGH, 7000.0), (HARSH_LEVEL, -42.0), (HARSH_RANGE, 9.0)],
        ),
        s(
            "Trap master, hats and s",
            &[
                (SURE, 0.2),
                (LOW, 6000.0),
                (HIGH, 15_000.0),
                (SPLIT, 5800.0),
                (THRESHOLD, -48.0),
                (RANGE, 4.0),
                (ATTACK, 0.0005),
                (RELEASE, 0.04),
            ],
        ),
    ]
}

fn tools() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Tools", name, set);
    vec![s("Only the edge", &[(LISTEN, 1.0), (RANGE, 0.0), (HARSH, 1.0), (HARSH_LEVEL, -50.0), (HARSH_RANGE, 24.0), (TRIM, 3.0)])]
}
