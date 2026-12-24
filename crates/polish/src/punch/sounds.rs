//! The built-in settings of Punchwright.

use super::P::{self, *};
use wright_core::Preset;

const KICK: f32 = 1.0;
const SNARE: f32 = 2.0;
const CLAP: f32 = 3.0;
const TOM: f32 = 4.0;
const HAT: f32 = 6.0;
const SNAP: f32 = 7.0;
const SUB: f32 = 8.0;

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, set: &[(P, f32)]| Preset::new(bank, name).with(set);
    let kit = "Drum kit";
    let one = "Single drums";
    let more = "Own drums";
    let play = "Strings and keys";
    let fix = "Repair";
    let mix = "Loud and odd";
    vec![
        s(kit, "More punch", &[(TRIM, -2.5)]),
        s(kit, "Punch below, snap above", &[(ATTACK, 0.0), (A1, 7.0), (A3, 9.0), (S2, -3.0)]),
        s(kit, "Dry room", &[(ATTACK, 2.0), (SUSTAIN, -10.0), (TAIL, 0.35)]),
        s(kit, "Big room", &[(ATTACK, 3.0), (SUSTAIN, 9.0), (TAIL, 0.4), (S1, -6.0), (TRIM, -3.0)]),
        s(kit, "Tight low end", &[(ATTACK, 0.0), (A1, 5.0), (S1, -10.0), (S2, -3.0)]),
        s(kit, "Bright sticks", &[(ATTACK, 0.0), (BANDS_USED, 3.0), (A3, 6.0), (A4, 9.0), (LENGTH, 0.006)]),
        s(kit, "Softer hands", &[(ATTACK, -7.0), (SUSTAIN, 3.0), (LENGTH, 0.02)]),
        s(kit, "Parallel weight", &[(ATTACK, -8.0), (SUSTAIN, 14.0), (MIX, 0.4), (TAIL, 0.5), (TRIM, -1.0)]),
        s(one, "Kick with a front", &[(ATTACK, 0.0), (A1, 6.0), (A2, 4.0), (A3, 12.0), (S2, -6.0), (LENGTH, 0.008), (TRIM, -2.0)]),
        s(one, "Kick without its ring", &[(ATTACK, 4.0), (S1, -14.0), (S2, -12.0), (TAIL, 0.3), (TRIM, -0.5)]),
        s(one, "Snare crack", &[(ATTACK, 3.0), (A2, 4.0), (A3, 8.0), (X1, 180.0), (LENGTH, 0.007), (CLIP, 1.0), (DRIVE, 1.0)]),
        s(one, "Snare with a long tail", &[(ATTACK, 2.0), (S2, 6.0), (S3, 12.0), (TAIL, 0.45), (TRIM, -2.0)]),
        s(
            one,
            "Toms that stop in time",
            &[
                (ATTACK, 4.0),
                (GATE, 1.0),
                (GATE_LEVEL, -26.0),
                (GATE_HOLD, 0.12),
                (GATE_RELEASE, 0.25),
                (GATE_RANGE, 30.0),
                (KEY_HIGH, 900.0),
                (TRIM, -0.5),
            ],
        ),
        s(
            one,
            "Snare without the hi-hat",
            &[(ATTACK, 3.0), (GATE, 1.0), (GATE_LEVEL, -24.0), (GATE_RANGE, 18.0), (GATE_HOLD, 0.08), (KEY_LOW, 120.0), (KEY_HIGH, 1500.0)],
        ),
        s(one, "Hi-hat, shorter", &[(ATTACK, 2.0), (SUSTAIN, -12.0), (TAIL, 0.15), (BANDS_USED, 0.0)]),
        s(one, "Overheads calmed down", &[(ATTACK, -6.0), (LENGTH, 0.015), (S4, 2.0), (BANDS_USED, 3.0)]),
        s(
            more,
            "Deep note under the kick",
            &[(ATTACK, 2.0), (HIT, SUB), (HIT_LEVEL, -9.0), (KEY_HIGH, 200.0), (TRIG_REST, 0.12), (TRIM, -1.5)],
        ),
        s(
            more,
            "Kick replaced",
            &[
                (ATTACK, 0.0),
                (HIT, KICK),
                (HIT_LEVEL, -4.0),
                (LAYER, SNAP),
                (LAYER_LEVEL, -18.0),
                (KEEP, 0.0),
                (KEY_HIGH, 250.0),
                (TRIG_REST, 0.1),
                (TRIM, -1.5),
            ],
        ),
        s(
            more,
            "Clap on the snare",
            &[(ATTACK, 2.0), (HIT, CLAP), (HIT_LEVEL, -10.0), (KEY_LOW, 180.0), (TRIG_REST, 0.15), (TRIG_LEVEL, -22.0)],
        ),
        s(
            more,
            "Snare and clap at once",
            &[
                (ATTACK, 0.0),
                (HIT, SNARE),
                (HIT_LEVEL, -8.0),
                (LAYER, CLAP),
                (LAYER_LEVEL, -7.0),
                (KEEP, 0.4),
                (KEY_LOW, 150.0),
                (TRIG_REST, 0.12),
            ],
        ),
        s(more, "Snare from anything", &[(ATTACK, 0.0), (HIT, SNARE), (HIT_LEVEL, -5.0), (KEEP, 0.0), (TRIG_REST, 0.09), (TRIM, 0.5)]),
        s(more, "A click for the speakers", &[(ATTACK, 0.0), (HIT, SNAP), (HIT_LEVEL, -12.0), (HIT_TONE, 0.7), (KEY_HIGH, 400.0)]),
        s(
            more,
            "Toms from a table",
            &[(ATTACK, 0.0), (HIT, TOM), (HIT_LEVEL, -4.0), (KEEP, 0.2), (HIT_VARY, 0.7), (TRIG_REST, 0.08), (TRIM, -3.0)],
        ),
        s(
            more,
            "Hats on every hit",
            &[(ATTACK, 0.0), (HIT, HAT), (HIT_LEVEL, -10.0), (HIT_DECAY, 0.35), (TRIG_REST, 0.04), (HIT_VARY, 0.8)],
        ),
        s(more, "Only sends notes", &[(ATTACK, 0.0), (NOTES, 1.0), (TRIG_SPREAD, 1.0)]),
        s(play, "Pick closer", &[(ATTACK, 0.0), (A2, 4.0), (A3, 7.0), (LENGTH, 0.008), (TAIL, 0.4)]),
        s(play, "Bass, even fingers", &[(ATTACK, -4.0), (SUSTAIN, 5.0), (A1, -2.0), (TAIL, 0.6), (LENGTH, 0.025)]),
        s(play, "Piano further away", &[(ATTACK, -7.0), (SUSTAIN, 4.0), (LENGTH, 0.03), (TAIL, 0.6)]),
        s(play, "Strummed, more wood", &[(ATTACK, 0.0), (CLICK, -9.0), (CLICK_LOW, 2500.0), (CLICK_DECAY, 0.03), (S2, 4.0)]),
        s(
            fix,
            "Clicks and crackle out",
            &[(ATTACK, 0.0), (CLICK, -24.0), (CLICK_FIND, 0.75), (CLICK_FINE, 0.2), (CLICK_LOW, 1500.0), (CLICK_DECAY, 0.004)],
        ),
        s(fix, "Beater softer, body stays", &[(ATTACK, 0.0), (CLICK, -14.0), (CLICK_LOW, 1200.0), (CLICK_DECAY, 0.02)]),
        s(fix, "Less room on the voice", &[(ATTACK, 0.0), (SUSTAIN, -7.0), (TAIL, 0.2), (BANDS_USED, 3.0), (X1, 200.0), (S1, 4.0)]),
        s(mix, "Loud, tips cut", &[(ATTACK, 5.0), (CLIP, 1.0), (DRIVE, 5.0), (CEILING, -2.0), (SOFT, 0.2), (TRIM, -3.0)]),
        s(
            mix,
            "Whole mix, a little life",
            &[(ATTACK, 0.0), (A1, 2.0), (A2, 1.5), (A3, 2.5), (A4, 2.0), (BANDS_USED, 3.0), (FIND, 0.4), (LENGTH, 0.02)],
        ),
        s(mix, "Only the clicks", &[(ATTACK, 21.0), (SUSTAIN, -24.0), (LENGTH, 0.004), (TAIL, 0.8), (FIND, 0.9), (TRIM, -18.0)]),
        s(mix, "Backwards feel", &[(ATTACK, -24.0), (SUSTAIN, 18.0), (LENGTH, 0.08), (TAIL, 0.8), (FIND, 0.8), (TRIM, -7.5)]),
    ]
}
