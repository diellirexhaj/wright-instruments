//! The built-in sounds of Harmonywright. The key is left to the song.

use super::P::{self, *};
use super::{STEPS, VOICES};
use wright_core::Preset;

/// Six chords; missing voices and chords repeat what is there.
fn steps(all: &[&[f32]]) -> Vec<f32> {
    let mut t = vec![0.0; 6 * VOICES];
    for (k, x) in t.iter_mut().enumerate() {
        let row = all[(k / VOICES).min(all.len() - 1)];
        *x = row[(k % VOICES) % row.len()];
    }
    t
}

/// Settings for the first voices: level, side, throat, late.
fn voices(all: &[(f32, f32, f32, f32)]) -> Vec<(usize, f32)> {
    let mut out = Vec::new();
    for k in 0..VOICES {
        let at = ON_1 as usize + 7 * k;
        match all.get(k) {
            Some(v) => out.extend([(at, 1.0), (at + 1, v.0), (at + 2, v.1), (at + 3, v.2), (at + 4, v.3)]),
            None => out.push((at, 0.0)),
        }
    }
    out
}

pub fn all() -> Vec<Preset> {
    let s = |bank: &str, name: &str, who: &[(f32, f32, f32, f32)], notes: &[&[f32]], set: &[(P, f32)]| {
        Preset::new(bank, name).with(&voices(who)).with(set).array(STEPS, steps(notes))
    };
    let (pairs, choirs, keys, wide, odd, frozen) =
        ("Two and three", "Choirs", "On the keys", "One voice, wider", "Not of this world", "Frozen");
    const NONE: &[&[f32]] = &[&[0.0]];
    let pair = [(-5.0, -0.45, 0.3, 0.008), (-6.0, 0.45, -0.4, 0.013)];
    let trio = [(-5.0, -0.5, 0.4, 0.008), (-5.0, 0.5, 0.0, 0.014), (-7.0, 0.1, -1.0, 0.019)];
    let four = [(-5.0, -0.6, 0.6, 0.008), (-5.0, 0.5, 0.2, 0.013), (-6.0, -0.2, -0.8, 0.018), (-6.0, 0.7, -1.6, 0.011)];
    let all8 = [
        (-6.0, -0.4, 0.5, 0.008),
        (-6.0, 0.4, 0.2, 0.013),
        (-7.0, -0.8, -0.6, 0.018),
        (-7.0, 0.8, 0.9, 0.011),
        (-7.0, -0.2, -1.5, 0.021),
        (-8.0, 0.2, 1.4, 0.016),
        (-8.0, -1.0, -2.2, 0.025),
        (-8.0, 1.0, 1.8, 0.02),
    ];
    vec![
        s(pairs, "Third and fifth above", &pair, &[&[2.0, 4.0], &[2.0, 5.0], &[3.0, 5.0], &[2.0, -3.0], &[4.0, 7.0], &[-2.0, 2.0]], &[]),
        s(pairs, "Third above", &[(-4.0, 0.25, 0.2, 0.012)], &[&[2.0], &[3.0], &[4.0], &[5.0], &[7.0], &[-2.0]], &[]),
        s(
            pairs,
            "Third below, close",
            &[(-4.0, -0.2, -0.3, 0.009)],
            &[&[-2.0], &[-3.0], &[-4.0], &[-5.0], &[-7.0], &[2.0]],
            &[(TIMING, 0.2), (LOOSE, 0.25)],
        ),
        s(
            pairs,
            "Brothers at one microphone",
            &[(-1.0, 0.12, -0.5, 0.006)],
            &[&[2.0], &[-3.0], &[3.0], &[4.0], &[-2.0], &[5.0]],
            &[(FOLLOW, 0.9), (TIMING, 0.15), (LOOSE, 0.3), (SCOOP, 0.1), (HISS, 0.15)],
        ),
        s(
            pairs,
            "Country trio",
            &[(-3.0, -0.5, 0.6, 0.01), (-4.0, 0.5, -0.8, 0.015)],
            &[&[2.0, -3.0], &[2.0, -2.0], &[3.0, -2.0], &[4.0, 2.0], &[-3.0, -5.0], &[2.0, 4.0]],
            &[(SCOOP, 0.55), (LEAD_TUNE, 0.3)],
        ),
        s(
            pairs,
            "Octaves around the lead",
            &[(-6.0, -0.3, -1.5, 0.012), (-10.0, 0.3, 1.5, 0.015)],
            &[&[-7.0, 7.0]],
            &[(SCALE, 0.0), (SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0)],
        )
        .array(STEPS, steps(&[&[-12.0, 12.0], &[-12.0, -24.0], &[12.0, 24.0], &[-12.0, 7.0], &[-5.0, 12.0], &[-12.0, 12.0]])),
        s(pairs, "Power fifths", &[(-4.0, -0.5, -0.4, 0.007), (-5.0, 0.5, -1.5, 0.011)], NONE, &[(SOURCE, 1.0), (LOOSE, 0.2)])
            .array(STEPS, steps(&[&[7.0, -12.0], &[7.0, -5.0], &[12.0, 7.0], &[5.0, -12.0], &[7.0, 12.0], &[-5.0, -12.0]])),
        s(
            choirs,
            "Four parts",
            &four,
            &[
                &[2.0, 4.0, -3.0, -7.0],
                &[2.0, 5.0, -2.0, -7.0],
                &[3.0, 5.0, -2.0, -5.0],
                &[2.0, 4.0, 7.0, -3.0],
                &[-2.0, -5.0, -7.0, 2.0],
                &[4.0, 7.0, 9.0, -7.0],
            ],
            &[(LEAD, -1.0)],
        ),
        s(
            choirs,
            "Village choir",
            &all8,
            &[&[0.0, 2.0, 4.0, 7.0, -3.0, -7.0, -5.0, 9.0]],
            &[(CHOIR, 1.0), (LOOSE, 0.8), (TIMING, 0.85), (SIZES, 0.9), (SCOOP, 0.5), (WIDE, 0.8), (LEAD, -4.0), (DARK, 0.35)],
        ),
        s(
            choirs,
            "Cathedral, far away",
            &all8,
            &[&[2.0, 4.0, 7.0, -7.0, -3.0, 9.0, -5.0, 11.0]],
            &[
                (CHOIR, 3.0),
                (LOOSE, 0.55),
                (TIMING, 1.0),
                (SIZES, 0.7),
                (WIDE, 1.0),
                (LEAD, -14.0),
                (DARK, 0.75),
                (HISS, 0.1),
                (GLIDE, 0.12),
            ],
        ),
        s(
            choirs,
            "Gospel stabs",
            &four,
            &[
                &[2.0, 4.0, 7.0, -3.0],
                &[2.0, 5.0, 7.0, -2.0],
                &[1.0, 3.0, 5.0, -2.0],
                &[2.0, 4.0, 6.0, 8.0],
                &[3.0, 5.0, 7.0, -7.0],
                &[-1.0, 2.0, 4.0, 6.0],
            ],
            &[(CHOIR, 2.0), (SCOOP, 0.7), (LOOSE, 0.5), (TIMING, 0.45), (THROATS, 0.6), (WIDE, 0.7), (LEAD_TUNE, 0.5)],
        ),
        s(
            choirs,
            "Low monks",
            &[(-3.0, -0.6, -2.4, 0.012), (-3.0, 0.6, -2.0, 0.02), (-4.0, 0.0, -3.4, 0.016)],
            &[&[-7.0, -10.0, -14.0], &[-7.0, -7.0, -14.0], &[-3.0, -7.0, -14.0]],
            &[(CHOIR, 3.0), (LEAD, -20.0), (DARK, 0.6), (LOOSE, 0.45), (TIMING, 0.7), (FOLLOW, 0.2), (GLIDE, 0.16)],
        ),
        s(
            choirs,
            "Children in the next room",
            &[(-3.0, -0.7, 2.6, 0.015), (-3.0, 0.7, 3.2, 0.022), (-5.0, 0.0, 2.9, 0.018)],
            &[&[7.0, 9.0, 11.0], &[7.0, 9.0, 4.0], &[7.0, 10.0, 5.0]],
            &[(CHOIR, 3.0), (LEAD, -18.0), (DARK, 0.45), (LOOSE, 0.95), (TIMING, 0.9), (SCOOP, 0.45)],
        ),
        s(
            choirs,
            "Tight oohs",
            &trio,
            &[&[-2.0, -4.0, 2.0], &[-2.0, -5.0, 3.0], &[-3.0, -5.0, 2.0]],
            &[(CHOIR, 1.0), (LOOSE, 0.15), (TIMING, 0.2), (DARK, 0.5), (HISS, 0.0), (LEAD, -3.0), (LEAD_TUNE, 1.0)],
        ),
        s(
            choirs,
            "Barbershop",
            &[(-3.0, -0.35, 0.8, 0.007), (-4.0, 0.35, -0.6, 0.01), (-3.0, 0.0, -2.2, 0.013)],
            &[&[2.0, -3.0, -7.0], &[4.0, -2.0, -8.0], &[2.0, -1.0, -5.0], &[3.0, -2.0, -7.0], &[1.0, -3.0, -5.0], &[2.0, -3.0, -10.0]],
            &[(FOLLOW, 0.8), (LOOSE, 0.2), (TIMING, 0.12), (LEAD_TUNE, 0.8), (SCOOP, 0.35)],
        )
        .with(&[(VIB_1, 18.0), (VIB_2, 14.0), (VIB_3, 10.0)]),
        s(keys, "Sing the chord I play", &all8, NONE, &[(SOURCE, 2.0), (LEAD, -3.0)]),
        s(keys, "Chord near my voice", &trio, NONE, &[(SOURCE, 3.0), (LEAD, -2.0), (GLIDE, 0.05)]),
        s(
            keys,
            "Big hand, big choir",
            &all8,
            NONE,
            &[(SOURCE, 3.0), (LATCH, 1.0), (CHOIR, 1.0), (LEAD, -8.0), (LOOSE, 0.55), (TIMING, 0.6), (WIDE, 0.8)],
        ),
        s(
            keys,
            "Machine chords",
            &all8,
            NONE,
            &[
                (SOURCE, 2.0),
                (LEAD, -60.0),
                (LOOSE, 0.0),
                (TIMING, 0.0),
                (SIZES, 0.0),
                (SCOOP, 0.0),
                (FOLLOW, 0.0),
                (GLIDE, 0.0),
                (HISS, 0.6),
            ],
        ),
        s(
            keys,
            "Slides between chords",
            &four,
            NONE,
            &[(SOURCE, 2.0), (LATCH, 1.0), (GLIDE, 0.35), (LEAD, -10.0), (CHOIR, 1.0), (DARK, 0.4), (WIDE, 0.6)],
        ),
        s(wide, "Double", &[], NONE, &[(DOUBLE, 0.7)]),
        s(wide, "Double, tight and tuned", &[], NONE, &[(DOUBLE, 0.8), (LEAD_TUNE, 1.0), (LOOSE, 0.1), (TIMING, 0.1), (DOUBLE_WIDE, 1.0)]),
        s(wide, "Drunk double", &[], NONE, &[(DOUBLE, 0.9), (LOOSE, 1.0), (TIMING, 1.0), (SIZES, 0.8)]),
        s(
            wide,
            "Eight of me",
            &all8,
            NONE,
            &[(SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0), (LOOSE, 0.7), (TIMING, 0.8), (SIZES, 0.35), (SCOOP, 0.35), (LEAD, -3.0)],
        ),
        s(
            wide,
            "Octave under, whispered",
            &[(-7.0, 0.0, -1.0, 0.01)],
            NONE,
            &[(SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0), (DOUBLE, 0.35), (HISS, 1.0)],
        )
        .array(STEPS, steps(&[&[-12.0], &[-24.0], &[12.0]])),
        s(
            odd,
            "Giants and mice",
            &[(-3.0, -0.6, -7.0, 0.02), (-7.0, 0.6, 7.0, 0.012)],
            NONE,
            &[(SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0)],
        )
        .array(STEPS, steps(&[&[-12.0, 12.0], &[-19.0, 7.0], &[-24.0, 19.0]])),
        s(
            odd,
            "Whole tone fog",
            &four,
            &[&[1.0, 2.0, -1.0, -2.0], &[1.0, 3.0, 5.0, -1.0]],
            &[(SCALE, 15.0), (CHOIR, 1.0), (LOOSE, 0.6), (GLIDE, 0.3), (DARK, 0.6), (LEAD, -6.0), (WIDE, 1.0)],
        ),
        s(
            odd,
            "Swarm",
            &all8,
            NONE,
            &[(SOURCE, 1.0), (CHOIR, 1.0), (LOOSE, 1.0), (TIMING, 1.0), (SIZES, 1.0), (GLIDE, 0.4), (WIDE, 1.0), (LEAD, -9.0)],
        )
        .array(STEPS, steps(&[&[0.0, 0.35, -0.4, 0.8, -0.9, 1.3, -1.4, 0.1]])),
        s(odd, "Trembling chorus", &trio, &[&[2.0, 4.0, -3.0]], &[(VIB_RATE, 7.4), (VIB_DELAY, 0.0), (LEAD, -4.0)]).with(&[
            (VIB_1, 80.0),
            (VIB_2, 95.0),
            (VIB_3, 70.0),
        ]),
        s(
            frozen,
            "Hold it (switch Freeze)",
            &trio,
            &[&[2.0, 4.0, -3.0], &[2.0, 5.0, -2.0], &[3.0, 5.0, -2.0]],
            &[(CHOIR, 1.0), (MOVE, 0.5), (LEAD, -2.0)],
        ),
        s(
            frozen,
            "Organ of one vowel",
            &all8,
            NONE,
            &[(SOURCE, 2.0), (LATCH, 1.0), (MOVE, 0.1), (LEAD, -6.0), (CHOIR, 1.0), (LOOSE, 0.2), (DARK, 0.3), (SCOOP, 0.0)],
        ),
        s(
            frozen,
            "Slow cloud",
            &all8,
            &[&[0.0, 2.0, 4.0, 7.0, 9.0, -3.0, -7.0, 11.0]],
            &[(CHOIR, 2.0), (MOVE, 1.0), (LOOSE, 0.8), (GLIDE, 0.5), (DARK, 0.65), (WIDE, 1.0), (LEAD, -6.0)],
        ),
    ]
}
