//! The built-in settings of Punchwright.

use super::P::{self, *};
use wright_core::Preset;

const KICK: f32 = 1.0;
const SNARE: f32 = 2.0;
const CLAP: f32 = 3.0;
const TOM: f32 = 4.0;
const RIM: f32 = 5.0;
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
    let first = vec![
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
    ];
    [first, kits(), singles(), replaced(), played(), repairs(), odd()].concat()
}

// ---- for everything that a beat is made of ----

/// The attack of a new setting is 6 dB; these begin at nothing.
fn new(bank: &str, name: &str, set: &[(P, f32)]) -> Preset {
    Preset::new(bank, name).with(&[(ATTACK, 0.0)]).with(set)
}

fn kits() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Drum kit", name, set);
    vec![
        s(
            "Trap drums, hard fronts",
            &[(ATTACK, 4.0), (A1, 3.0), (A3, 7.0), (S2, -6.0), (LENGTH, 0.005), (CLIP, 1.0), (DRIVE, 2.0), (CEILING, -1.0), (TRIM, -2.0)],
        ),
        s("House drums, round", &[(A1, 4.0), (A3, -5.0), (S1, 3.0), (S3, -4.0), (LENGTH, 0.025), (TAIL, 0.30), (TRIM, -1.0)]),
        s("Breakbeat, ghosts louder", &[(ATTACK, -5.0), (S2, 9.0), (S3, 7.0), (TAIL, 0.12), (FIND, 0.7), (TRIM, -1.0)]),
        s(
            "Drum and bass, whip",
            &[(A2, 5.0), (A3, 8.0), (S1, -8.0), (S2, 4.0), (X1, 120.0), (X2, 900.0), (LENGTH, 0.004), (TAIL, 0.10), (TRIM, -1.5)],
        ),
        s("Lo-fi drums, no fronts", &[(ATTACK, -10.0), (A3, -12.0), (SUSTAIN, 2.0), (LENGTH, 0.012), (TAIL, 0.20), (TRIM, 1.0)]),
    ]
}

fn singles() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Single drums", name, set);
    vec![
        s("808 with a knock", &[(A2, 9.0), (A3, 14.0), (X1, 90.0), (X2, 900.0), (LENGTH, 0.010), (S1, 1.0), (TRIM, -3.0)]),
        s("808, shorter", &[(S1, -24.0), (S2, -24.0), (TAIL, 1.5), (FIND, 0.8)]),
        s("Trap kick, all front", &[(ATTACK, 9.0), (A3, 6.0), (SUSTAIN, -14.0), (LENGTH, 0.006), (TAIL, 0.25), (TRIM, -4.5)]),
        s("House kick, soft beater", &[(A2, -7.0), (A3, -12.0), (A1, 3.0), (S1, 4.0), (LENGTH, 0.020), (TRIM, -1.0)]),
        s("Clap, dry as paper", &[(ATTACK, 4.0), (SUSTAIN, -18.0), (TAIL, 0.20), (LENGTH, 0.030), (TRIM, -1.5)]),
        s("Snare, only the crack", &[(ATTACK, 6.0), (S1, -20.0), (S2, -16.0), (S3, -10.0), (TAIL, 0.25), (LENGTH, 0.006), (TRIM, -2.5)]),
        s("Shaker, softer hand", &[(ATTACK, -12.0), (LENGTH, 0.010), (SUSTAIN, 3.0), (TAIL, 0.06), (BANDS_USED, 0.0), (TRIM, 2.0)]),
        s("Tom, tone sings on", &[(S1, 9.0), (S2, 6.0), (S3, -6.0), (TAIL, 0.90), (TRIM, -2.0)]),
    ]
}

fn replaced() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Own drums", name, set);
    vec![
        s(
            "808 boom under a weak kick",
            &[(HIT, SUB), (HIT_LEVEL, -7.0), (HIT_PITCH, -5.0), (HIT_DECAY, 0.8), (KEY_HIGH, 160.0), (TRIG_REST, 0.20), (TRIM, -2.0)],
        ),
        s("Kick under a breakbeat", &[(HIT, KICK), (HIT_LEVEL, -8.0), (KEY_HIGH, 130.0), (TRIG_REST, 0.10), (A1, -6.0), (TRIM, -1.0)]),
        s(
            "Rim on top of the snare",
            &[(HIT, RIM), (HIT_LEVEL, -4.0), (HIT_PITCH, 3.0), (KEY_LOW, 150.0), (KEY_HIGH, 2500.0), (TRIG_REST, 0.12)],
        ),
        s(
            "Clap instead of the snare",
            &[
                (HIT, CLAP),
                (HIT_LEVEL, -4.0),
                (LAYER, SNAP),
                (LAYER_LEVEL, -16.0),
                (KEEP, 0.0),
                (KEY_LOW, 150.0),
                (TRIG_REST, 0.15),
                (HIT_VARY, 0.4),
            ],
        ),
    ]
}

fn played() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Strings and keys", name, set);
    vec![
        s("Pluck bass, more pluck", &[(A2, 7.0), (A3, 12.0), (X1, 140.0), (X2, 900.0), (LENGTH, 0.008), (S2, -4.0), (TRIM, -4.0)]),
        s("Pluck bass, longer notes", &[(SUSTAIN, 12.0), (TAIL, 0.35), (ATTACK, -3.0), (TRIM, -2.0)]),
        s("Reese bass, notes hit", &[(ATTACK, 7.0), (A3, 4.0), (LENGTH, 0.030), (FIND, 0.7), (TRIM, -2.0)]),
        s("Piano, harder hammers", &[(A2, 5.0), (A3, 10.0), (LENGTH, 0.006), (S1, -4.0), (TAIL, 0.50), (TRIM, -1.0)]),
        s("Electric piano, bark first", &[(ATTACK, 8.0), (SUSTAIN, -5.0), (LENGTH, 0.035), (TAIL, 0.60), (TRIM, -2.5)]),
        s("Funk guitar, snappy", &[(ATTACK, 5.0), (SUSTAIN, -12.0), (LENGTH, 0.005), (TAIL, 0.15), (X1, 250.0), (TRIM, -1.5)]),
        s("Brass, short stabs", &[(ATTACK, 5.0), (SUSTAIN, -16.0), (LENGTH, 0.040), (TAIL, 0.40), (TRIM, -1.5)]),
        s("Saxophone, softer tongue", &[(A2, -7.0), (A3, -12.0), (LENGTH, 0.040), (FIND, 0.7), (S3, 2.0)]),
        s(
            "Lead synth, clicks at the front",
            &[(CLICK, 7.0), (CLICK_LOW, 1500.0), (CLICK_DECAY, 0.012), (ATTACK, 4.0), (LENGTH, 0.004), (TRIM, -4.0)],
        ),
    ]
}

fn repairs() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Repair", name, set);
    vec![s("Rap, hard consonants eased", &[(CLICK, -9.0), (CLICK_LOW, 2500.0), (CLICK_DECAY, 0.010), (A3, -5.0), (LENGTH, 0.010)])]
}

fn odd() -> Vec<Preset> {
    let s = |name: &str, set: &[(P, f32)]| new("Loud and odd", name, set);
    vec![s("Drum bus, tips off", &[(CLIP, 1.0), (DRIVE, 9.0), (CEILING, -4.0), (SOFT, 0.6), (S1, -4.0), (TRIM, -3.0)])]
}
