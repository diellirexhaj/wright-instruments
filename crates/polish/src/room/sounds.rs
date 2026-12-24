//! The built-in settings of Duckwright.

use super::P::{self, *};
use super::{WEIGHT, WEIGHTS};
use wright_core::Preset;

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let drawn = |p: Preset, f: fn(f32) -> f32| p.array(WEIGHT, (0..WEIGHTS).map(|k| f(k as f32 / (WEIGHTS - 1) as f32)).collect());
    let voice = "Room for a voice";
    let low = "Room in the bass";
    let any = "Room for anything";
    let up = "Lifts and gaps";
    let own = "By itself";
    let odd = "Rhythm and special";
    vec![
        s(voice, "Voice over the band", &[]),
        s(voice, "Gently under the voice", &[(AMOUNT, 0.3), (RANGE, 8.0), (RELEASE, 0.25), (BLUR, 0.45)]),
        s(voice, "Words first", &[(AMOUNT, 0.6), (LOW, 900.0), (HIGH, 6500.0), (RANGE, 14.0), (RELEASE, 0.14)]),
        s(voice, "Only the middle steps back", &[(PLACE, 1.0), (FOCUS, -1.0), (AMOUNT, 0.6), (LOW, 180.0)]),
        s(voice, "Speaker over music", &[(AMOUNT, 0.6), (TOGETHER, 0.5), (HOLD, 0.3), (RELEASE, 0.7), (ATTACK, 0.03), (RANGE, 16.0)]),
        s(voice, "Guitars make a door", &[(AMOUNT, 0.45), (BANDS, 2.0), (CLASH, 0.8), (LOW, 250.0), (HIGH, 7000.0)]),
        s(voice, "Rap over a dense beat", &[(AMOUNT, 0.65), (ATTACK, 0.001), (RELEASE, 0.06), (BANDS, 2.0), (LOW, 200.0)]),
        s(
            low,
            "Kick before bass",
            &[(HIGH, 220.0), (AMOUNT, 0.75), (RANGE, 24.0), (ATTACK, 0.001), (RELEASE, 0.07), (AHEAD, 0.006), (SLOW, 0.0)],
        ),
        s(low, "Kick before bass, long", &[(HIGH, 220.0), (AMOUNT, 0.7), (RANGE, 20.0), (HOLD, 0.05), (RELEASE, 0.2)]),
        s(low, "Bass keeps its growl", &[(HIGH, 140.0), (AMOUNT, 0.9), (RANGE, 30.0), (RELEASE, 0.09), (BLUR, 0.1)]),
        s(low, "Bass before pads", &[(LOW, 30.0), (HIGH, 450.0), (AMOUNT, 0.6), (RELEASE, 0.3)]),
        s(any, "Snare through the wall", &[(LOW, 150.0), (AMOUNT, 0.6), (ATTACK, 0.0005), (RELEASE, 0.09), (AHEAD, 0.008)]),
        s(any, "Lead over chords", &[(AMOUNT, 0.5), (BANDS, 3.0), (CLASH, 0.6), (RELEASE, 0.18), (LOW, 200.0)]),
        s(any, "Only what clashes", &[(CLASH, 1.0), (AMOUNT, 0.7), (BANDS, 3.0), (BLUR, 0.12)]),
        s(any, "Dry before its reverb", &[(AMOUNT, 0.7), (RELEASE, 0.45), (HOLD, 0.05), (LEVEL, -48.0)]),
        s(any, "Dry before its echoes", &[(AMOUNT, 0.8), (RELEASE, 0.3), (TOGETHER, 0.4), (LEVEL, -45.0)]),
        s(any, "Drum bus, soft place", &[(AMOUNT, 0.35), (BANDS, 0.0), (BLUR, 0.6), (RANGE, 9.0), (RELEASE, 0.15)]),
        s(any, "As fine as it gets", &[(BANDS, 4.0), (BLUR, 0.03), (AMOUNT, 0.65), (RELEASE, 0.15)]),
        s(any, "Wide goes, middle stays", &[(PLACE, 1.0), (FOCUS, 1.0), (LINK, 0.0), (AMOUNT, 0.7)]),
        drawn(s(any, "Presence only", &[(AMOUNT, 0.7), (BLUR, 0.4)]), |t| 1.6 * (1.0 - ((t - 0.7) * 5.0).powi(2)).max(0.0)),
        drawn(s(any, "Bass and air", &[(AMOUNT, 0.65)]), |t| (((t - 0.5).abs() * 3.0).powi(2)).min(1.6)),
        s(up, "Follow the leader", &[(WAY, 1.0), (AMOUNT, 0.35), (RANGE, 6.0), (LEVEL, -36.0), (RELEASE, 0.2)]),
        s(up, "Dress the drums in noise", &[(WAY, 1.0), (AMOUNT, 0.9), (RANGE, 14.0), (LEVEL, -48.0), (ATTACK, 0.0005), (RELEASE, 0.05)]),
        s(up, "Fill around the voice", &[(WAY, 2.0), (AMOUNT, 0.4), (RANGE, 6.0), (RELEASE, 0.35), (ATTACK, 0.06)]),
        s(up, "Pads in the holes", &[(WAY, 2.0), (AMOUNT, 0.8), (RANGE, 10.0), (BANDS, 2.0), (RELEASE, 0.6), (ATTACK, 0.15)]),
        s(own, "Tame the loud bands", &[(SELF, 1.0), (AMOUNT, 0.35), (LEVEL, -32.0), (RANGE, 9.0), (RELEASE, 0.15), (TRIM, 3.0)]),
        s(
            own,
            "Level the spectrum",
            &[(SELF, 1.0), (AMOUNT, 0.6), (LEVEL, -48.0), (RANGE, 18.0), (BANDS, 2.0), (RELEASE, 0.4), (ATTACK, 0.05), (TRIM, 6.0)],
        ),
        s(
            own,
            "Quick grip on peaks",
            &[(SELF, 1.0), (AMOUNT, 0.5), (LEVEL, -26.0), (ATTACK, 0.0005), (RELEASE, 0.05), (BANDS, 0.0), (TRIM, 3.0)],
        ),
        s(odd, "Pump it all", &[(TOGETHER, 1.0), (AMOUNT, 0.8), (RANGE, 30.0), (ATTACK, 0.001), (HOLD, 0.03), (RELEASE, 0.25)]),
        s(
            odd,
            "Carved by the drums",
            &[(AMOUNT, 1.0), (RANGE, 48.0), (ATTACK, 0.0005), (RELEASE, 0.03), (LEVEL, -55.0), (BANDS, 3.0), (BLUR, 0.0)],
        ),
        s(odd, "Slow tide", &[(AMOUNT, 0.8), (ATTACK, 0.25), (RELEASE, 1.8), (BLUR, 0.7), (RANGE, 24.0)]),
        s(odd, "What is in the way", &[(SELF, 1.0), (LISTEN, 1.0), (AMOUNT, 1.0), (RANGE, 48.0)]),
    ]
}
