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
        // Two, three and four.
        s(
            pairs,
            "Octave down ad-lib",
            &[(-1.0, 0.0, -2.2, 0.011)],
            NONE,
            &[(SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0), (LEAD, -4.0), (DARK, 0.3)],
        )
        .array(STEPS, steps(&[&[-12.0], &[-24.0], &[-12.0]])),
        s(
            pairs,
            "R&B stack, close",
            &[(-6.0, -0.3, 0.4, 0.007), (-6.0, 0.3, 0.1, 0.009), (-8.0, -0.65, 0.8, 0.012), (-7.0, 0.65, -0.6, 0.01)],
            &[&[2.0, 4.0, 6.0, -3.0], &[2.0, 5.0, 7.0, -2.0], &[1.0, 3.0, 5.0, -4.0], &[2.0, 4.0, 8.0, -5.0]],
            &[(HISS, 0.7), (TIMING, 0.12), (LOOSE, 0.15), (DARK, 0.45), (LEAD_TUNE, 0.6), (DOUBLE, 0.3)],
        ),
        s(
            pairs,
            "Third above, sixth below",
            &[(-5.0, 0.4, 0.3, 0.01), (-5.0, -0.4, -1.0, 0.014)],
            &[&[2.0, -5.0], &[3.0, -4.0], &[2.0, -3.0]],
            &[(LOOSE, 0.25), (SCOOP, 0.3)],
        ),
        s(
            pairs,
            "Drill hook in fourths",
            &[(-4.0, -0.7, -0.6, 0.006), (-4.0, 0.7, -1.4, 0.009)],
            NONE,
            &[(SOURCE, 1.0), (LEAD_TUNE, 1.0), (LOOSE, 0.05), (TIMING, 0.05), (DARK, 0.4)],
        )
        .array(STEPS, steps(&[&[5.0, -7.0], &[-5.0, -12.0], &[7.0, -5.0]])),
        s(
            pairs,
            "Answer comes late",
            &[(-3.0, -0.85, 0.2, 0.19), (-4.0, 0.85, -0.3, 0.24)],
            &[&[2.0, 4.0], &[-3.0, 2.0], &[3.0, 5.0]],
            &[(TIMING, 0.6), (LEAD, 0.0), (DARK, 0.3)],
        ),
        s(
            pairs,
            "Seventh on top",
            &[(-5.0, -0.5, 0.0, 0.009), (-6.0, 0.5, 0.4, 0.012), (-7.0, 0.0, 1.0, 0.015)],
            &[&[2.0, 4.0, 6.0], &[2.0, 3.0, 6.0], &[1.0, 4.0, 6.0]],
            &[(LEAD_TUNE, 0.4), (LOOSE, 0.2), (HISS, 0.2)],
        ),
        s(
            pairs,
            "Afro call in thirds",
            &[(-3.0, -0.4, 0.5, 0.012), (-7.0, 0.6, 1.8, 0.02)],
            &[&[2.0, 9.0], &[2.0, 7.0], &[4.0, 9.0]],
            &[(CHOIR, 1.0), (LOOSE, 0.45), (SCOOP, 0.45), (DOUBLE, 0.5), (TIMING, 0.4)],
        ),
        s(
            pairs,
            "Boy band chorus",
            &[(-4.0, -0.75, 0.3, 0.008), (-4.0, 0.75, 0.6, 0.012), (-5.0, -0.3, 1.2, 0.016), (-6.0, 0.3, -1.4, 0.01)],
            &[&[2.0, 4.0, 7.0, -5.0], &[3.0, 5.0, 7.0, -4.0], &[1.0, 4.0, 6.0, -3.0]],
            &[(LEAD_TUNE, 1.0), (DOUBLE, 0.7), (LOOSE, 0.12), (TIMING, 0.2), (HISS, 0.5), (CHOIR, 1.0), (WIDE, 0.6)],
        ),
        s(
            pairs,
            "Duet with a deep voice",
            &[(0.0, 0.35, -3.2, 0.016)],
            &[&[-7.0], &[-5.0], &[-9.0]],
            &[(LEAD_PAN, -0.35), (LOOSE, 0.45), (SCOOP, 0.35), (TIMING, 0.5), (LEAD, -1.0)],
        )
        .with(&[(VIB_1, 28.0)]),
        s(
            pairs,
            "Minor third and fifth, dark",
            &[(-4.0, -0.55, -0.9, 0.01), (-5.0, 0.55, -1.3, 0.014)],
            &[&[2.0, 4.0], &[2.0, -3.0], &[-2.0, -5.0]],
            &[(SCALE, 2.0), (DARK, 0.65), (HISS, 0.1), (LEAD, -2.0), (DOUBLE, 0.25)],
        ),
        // Choirs.
        s(
            choirs,
            "Choir from one voice",
            &all8,
            &[&[0.0, 2.0, 4.0, 7.0, -3.0, 9.0, -5.0, -7.0]],
            &[
                (CHOIR, 3.0),
                (LOOSE, 0.5),
                (TIMING, 0.5),
                (SIZES, 0.8),
                (SCOOP, 0.25),
                (WIDE, 0.9),
                (LEAD, -10.0),
                (DARK, 0.25),
                (HISS, 0.25),
            ],
        ),
        s(
            choirs,
            "Trap choir in minor",
            &all8,
            &[&[0.0, 2.0, 4.0, -7.0, -3.0, -5.0, -10.0, -14.0], &[0.0, 2.0, 5.0, -7.0, -2.0, -5.0, -9.0, -14.0]],
            &[
                (SCALE, 2.0),
                (CHOIR, 2.0),
                (THROATS, -1.6),
                (DARK, 0.55),
                (LOOSE, 0.35),
                (LEAD, -8.0),
                (WIDE, 0.85),
                (SCOOP, 0.0),
                (GLIDE, 0.06),
            ],
        ),
        s(
            choirs,
            "Drill choir, empty fifths",
            &[(-3.0, -0.9, 1.0, 0.012), (-3.0, 0.9, 0.4, 0.018), (-4.0, -0.4, -1.8, 0.02), (-4.0, 0.4, 2.2, 0.015)],
            NONE,
            &[(SOURCE, 1.0), (CHOIR, 3.0), (LOOSE, 0.4), (TIMING, 0.35), (LEAD, -14.0), (DARK, 0.2), (HISS, 0.05), (WIDE, 0.7)],
        )
        .array(STEPS, steps(&[&[12.0, 7.0, -12.0, 19.0], &[12.0, 5.0, -12.0, 17.0]])),
        s(
            choirs,
            "Women at the back",
            &[(-3.0, -0.8, 1.8, 0.02), (-3.0, 0.8, 2.4, 0.026), (-5.0, 0.0, 2.8, 0.03)],
            &[&[4.0, 7.0, 9.0], &[5.0, 7.0, 9.0], &[3.0, 7.0, 10.0]],
            &[(CHOIR, 2.0), (THROATS, 1.0), (LOOSE, 0.35), (TIMING, 0.5), (LEAD, -3.0), (DARK, 0.5), (WIDE, 0.8)],
        )
        .with(&[(VIB_1, 26.0), (VIB_2, 30.0), (VIB_3, 22.0)]),
        s(
            choirs,
            "Men at the back",
            &[(-3.0, -0.7, -1.8, 0.02), (-3.0, 0.7, -2.4, 0.026), (-4.0, 0.0, -3.0, 0.03)],
            &[&[-3.0, -5.0, -7.0], &[-2.0, -5.0, -7.0], &[-3.0, -7.0, -10.0]],
            &[(CHOIR, 2.0), (LOOSE, 0.45), (TIMING, 0.55), (LEAD, -2.0), (DARK, 0.15), (HISS, 0.45), (WIDE, 0.7), (SCOOP, 0.4)],
        ),
        s(
            choirs,
            "Boys in a stone church",
            &[(-3.0, -0.5, 3.4, 0.015), (-3.0, 0.5, 3.0, 0.02), (-4.0, 0.0, 4.2, 0.024)],
            &[&[7.0, 9.0, 11.0], &[7.0, 10.0, 12.0], &[8.0, 10.0, 12.0]],
            &[
                (CHOIR, 3.0),
                (LOOSE, 0.1),
                (TIMING, 0.3),
                (SIZES, 0.25),
                (LEAD, -20.0),
                (DARK, 0.3),
                (SCOOP, 0.0),
                (GLIDE, 0.08),
                (WIDE, 0.6),
            ],
        ),
        s(
            choirs,
            "Opera chorus",
            &four,
            &[&[2.0, 4.0, 7.0, -7.0], &[3.0, 5.0, 7.0, -4.0]],
            &[(CHOIR, 2.0), (VIB_RATE, 5.8), (VIB_DELAY, 0.05), (THROATS, -0.8), (LEAD, -6.0), (LOOSE, 0.4), (WIDE, 0.8), (SCOOP, 0.5)],
        )
        .with(&[(VIB_1, 70.0), (VIB_2, 80.0), (VIB_3, 65.0), (VIB_4, 85.0)]),
        s(
            choirs,
            "Stadium sings along",
            &all8,
            &[&[0.0, 0.0, -7.0, 0.0, -7.0, 0.0, 7.0, 0.0]],
            &[
                (CHOIR, 3.0),
                (LOOSE, 1.0),
                (TIMING, 1.0),
                (SIZES, 1.0),
                (SCOOP, 0.8),
                (WIDE, 1.0),
                (LEAD, -9.0),
                (HISS, 0.6),
                (IN_TUNE, 0.7),
            ],
        ),
        s(
            choirs,
            "Gospel, whole row standing",
            &all8,
            &[
                &[2.0, 4.0, 7.0, 9.0, -3.0, 11.0, -7.0, 0.0],
                &[2.0, 5.0, 7.0, 9.0, -2.0, 12.0, -7.0, 0.0],
                &[1.0, 3.0, 5.0, 8.0, -4.0, 10.0, -6.0, 0.0],
            ],
            &[(CHOIR, 1.0), (SCOOP, 0.9), (LOOSE, 0.6), (THROATS, 0.8), (WIDE, 0.8), (HISS, 0.5), (LEAD, 0.0), (DARK, 0.0)],
        ),
        s(
            choirs,
            "Chords sliding under a word",
            &four,
            &[&[2.0, 4.0, 6.0, -3.0], &[1.0, 4.0, 7.0, -5.0]],
            &[(CHOIR, 2.0), (GLIDE, 0.45), (FOLLOW, 0.05), (DARK, 0.8), (HISS, 0.0), (LEAD, -5.0), (WIDE, 1.0), (SCOOP, 0.0)],
        ),
        // On the keys.
        s(
            keys,
            "Keys, soft oohs",
            &all8,
            NONE,
            &[
                (SOURCE, 2.0),
                (HISS, 0.0),
                (DARK, 0.85),
                (CHOIR, 1.0),
                (LEAD, -3.0),
                (LOOSE, 0.25),
                (GLIDE, 0.08),
                (THROATS, -1.0),
                (WIDE, 0.7),
            ],
        ),
        s(
            keys,
            "Chord stays when I let go",
            &all8,
            NONE,
            &[(SOURCE, 2.0), (LATCH, 1.0), (CHOIR, 2.0), (LEAD, -8.0), (LOOSE, 0.5), (WIDE, 0.9), (DARK, 0.1), (HISS, 0.4)],
        ),
        s(
            keys,
            "One key, one sliding shadow",
            &[(-1.0, 0.0, -1.0, 0.008)],
            NONE,
            &[(SOURCE, 2.0), (GLIDE, 0.3), (FOLLOW, 0.2), (LEAD, -5.0), (LOOSE, 0.1)],
        ),
        s(
            keys,
            "Close to my voice, hard",
            &four,
            NONE,
            &[
                (SOURCE, 3.0),
                (LOOSE, 0.0),
                (TIMING, 0.0),
                (SIZES, 0.0),
                (FOLLOW, 0.0),
                (SCOOP, 0.0),
                (LEAD_TUNE, 1.0),
                (GLIDE, 0.0),
                (THROATS, 0.8),
            ],
        ),
        // One voice, wider.
        s(
            wide,
            "Wide lead, nobody sees how",
            &[(-7.0, -1.0, 0.2, 0.013), (-7.0, 1.0, -0.2, 0.019)],
            NONE,
            &[(SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0), (LOOSE, 0.1), (TIMING, 0.1), (HISS, 0.1), (SCOOP, 0.0)],
        )
        .with(&[(CENTS_1, -9.0), (CENTS_2, 9.0)]),
        s(
            wide,
            "Slap from both walls",
            &[(-4.0, -1.0, 0.0, 0.09), (-6.0, 1.0, 0.0, 0.145)],
            NONE,
            &[(SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0), (LOOSE, 0.2), (TIMING, 0.1), (DARK, 0.4), (HISS, 0.4)],
        ),
        s(
            wide,
            "Whispers all around",
            &all8,
            NONE,
            &[
                (SOURCE, 1.0),
                (IN_TUNE, 0.0),
                (FOLLOW, 1.0),
                (HISS, 1.0),
                (DARK, 1.0),
                (TIMING, 1.0),
                (LOOSE, 0.4),
                (LEAD, -2.0),
                (THROATS, 2.0),
                (WIDE, 1.0),
            ],
        ),
        s(
            wide,
            "Hook, four takes",
            &[(-3.0, -0.8, 0.2, 0.015), (-3.0, 0.8, -0.3, 0.022), (-4.0, -0.35, 0.5, 0.03), (-4.0, 0.35, -0.6, 0.011)],
            NONE,
            &[(SOURCE, 1.0), (LEAD_TUNE, 1.0), (IN_TUNE, 1.0), (LOOSE, 0.15), (TIMING, 0.45), (HISS, 0.6), (SCOOP, 0.1)],
        ),
        s(
            wide,
            "Thick, but in the middle",
            &[(-3.0, -0.1, 1.2, 0.01), (-3.0, 0.1, -1.4, 0.016), (-6.0, 0.0, -2.6, 0.02)],
            NONE,
            &[(SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0), (LOOSE, 0.35), (WIDE, 0.0), (DARK, 0.2), (HISS, 0.2)],
        )
        .array(STEPS, steps(&[&[0.0, 0.0, -12.0]])),
        s(
            wide,
            "Left asks, right repeats",
            &[(1.0, 0.95, 0.3, 0.25)],
            NONE,
            &[(SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0), (LEAD_PAN, -0.95), (LOOSE, 0.2), (TIMING, 0.0), (HISS, 0.8)],
        ),
        // Not of this world.
        s(
            odd,
            "Monster under the bed",
            &[(-1.0, 0.0, -6.0, 0.015), (-3.0, -0.6, -7.5, 0.025), (-3.0, 0.6, -5.0, 0.03)],
            NONE,
            &[(SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0), (LEAD, -18.0), (LOOSE, 0.7), (HISS, 0.7), (DARK, 0.2)],
        )
        .array(STEPS, steps(&[&[-12.0, -17.0, -24.0], &[-12.0, -13.0, -24.0]])),
        s(
            odd,
            "Minor seconds in the dark",
            &four,
            NONE,
            &[(SOURCE, 1.0), (CHOIR, 2.0), (LOOSE, 0.3), (GLIDE, 0.2), (DARK, 0.7), (LEAD, -9.0), (WIDE, 1.0), (SCOOP, 0.0)],
        )
        .array(STEPS, steps(&[&[1.0, -1.0, 6.0, -6.0], &[1.0, 2.0, -11.0, 13.0]])),
        s(
            odd,
            "Two forks, beating",
            &[(-1.0, -0.7, 0.0, 0.006), (-1.0, 0.7, 0.0, 0.006)],
            NONE,
            &[(SOURCE, 1.0), (FOLLOW, 0.0), (IN_TUNE, 1.0), (LEAD, -7.0), (LOOSE, 0.0), (TIMING, 0.0), (SIZES, 0.0), (SCOOP, 0.0)],
        )
        .with(&[(CENTS_1, 42.0), (CENTS_2, -42.0)]),
        s(
            odd,
            "Diminished nightmare",
            &all8,
            NONE,
            &[(SOURCE, 1.0), (LOOSE, 0.5), (GLIDE, 0.35), (THROATS, -1.5), (LEAD, -5.0), (WIDE, 0.9), (HISS, 0.5), (VIB_RATE, 3.2)],
        )
        .array(STEPS, steps(&[&[3.0, 6.0, 9.0, 12.0, -3.0, -6.0, -9.0, 15.0]]))
        .with(&[(VIB_1, 60.0), (VIB_4, 90.0), (VIB_8, 100.0)]),
        s(
            odd,
            "Falls down the stairs behind me",
            &[(-3.0, -0.8, 0.0, 0.05), (-4.0, 0.8, -0.4, 0.1), (-5.0, -0.5, -0.8, 0.15), (-6.0, 0.5, -1.2, 0.2), (-7.0, 0.0, -1.6, 0.25)],
            &[&[-1.0, -2.0, -3.0, -4.0, -5.0], &[1.0, 2.0, 3.0, 4.0, 5.0]],
            &[(LOOSE, 0.1), (TIMING, 0.0), (HISS, 0.3)],
        ),
        s(
            odd,
            "Major chord out of speech",
            &[(-2.0, -0.6, 0.0, 0.006), (-2.0, 0.6, 0.0, 0.006), (-3.0, 0.0, 0.8, 0.006)],
            NONE,
            &[
                (CROWD, -3.5),
                (SOURCE, 1.0),
                (FOLLOW, 0.0),
                (LEAD_TUNE, 1.0),
                (LOOSE, 0.0),
                (TIMING, 0.0),
                (SIZES, 0.0),
                (SCOOP, 0.0),
                (GLIDE, 0.0),
                (EVEN, 0.0),
            ],
        )
        .array(STEPS, steps(&[&[4.0, 7.0, 12.0], &[3.0, 7.0, 12.0], &[5.0, 9.0, 12.0]])),
        s(
            odd,
            "Insects learn the melody",
            &[(-4.0, -0.9, 7.0, 0.03), (-5.0, 0.9, 8.0, 0.05), (-6.0, 0.2, 6.0, 0.07)],
            NONE,
            &[(SOURCE, 1.0), (CHOIR, 1.0), (LOOSE, 0.9), (TIMING, 0.9), (LEAD, -16.0), (HISS, 0.8), (VIB_RATE, 9.0), (VIB_DELAY, 0.0)],
        )
        .array(STEPS, steps(&[&[19.0, 24.0, 16.0]]))
        .with(&[(VIB_1, 110.0), (VIB_2, 90.0), (VIB_3, 120.0)]),
        // Frozen.
        s(
            frozen,
            "Cold fifths (switch Freeze)",
            &[(-3.0, -0.9, 0.4, 0.01), (-3.0, 0.9, 0.0, 0.015), (-4.0, 0.0, -2.0, 0.02), (-6.0, 0.4, 2.0, 0.012)],
            NONE,
            &[(SOURCE, 1.0), (CHOIR, 2.0), (MOVE, 0.25), (LOOSE, 0.25), (LEAD, -12.0), (WIDE, 1.0), (GLIDE, 0.4), (DARK, 0.5)],
        )
        .array(STEPS, steps(&[&[7.0, -5.0, -12.0, 14.0]])),
        s(
            frozen,
            "Vowel for the breakdown (switch Freeze)",
            &all8,
            &[&[0.0, 4.0, 7.0, 11.0, -3.0, 9.0, -7.0, 14.0]],
            &[(SCALE, 2.0), (CHOIR, 3.0), (MOVE, 0.8), (LOOSE, 0.35), (DARK, 0.35), (LEAD, -3.0), (WIDE, 0.9), (THROATS, 1.2)],
        ),
        s(
            pairs,
            "Two octaves down, trailer voice",
            &[(-2.0, -0.25, -3.0, 0.012), (0.0, 0.25, -4.5, 0.02)],
            NONE,
            &[(SOURCE, 1.0), (IN_TUNE, 0.0), (FOLLOW, 1.0), (LEAD, -9.0), (DARK, 0.5), (HISS, 0.5), (LOOSE, 0.2)],
        )
        .array(STEPS, steps(&[&[-12.0, -24.0]])),
        s(
            choirs,
            "Lo-fi oohs, a little flat",
            &trio,
            &[&[2.0, 4.0, -3.0], &[1.0, 4.0, -2.0]],
            &[
                (CHOIR, 1.0),
                (LOOSE, 0.9),
                (TIMING, 0.7),
                (DARK, 1.0),
                (HISS, 0.0),
                (IN_TUNE, 0.6),
                (LEAD, -12.0),
                (WIDE, 0.4),
                (THROATS, -0.5),
            ],
        )
        .with(&[(CENTS_1, -18.0), (CENTS_2, -24.0), (CENTS_3, -12.0)]),
        s(
            keys,
            "Keys, metal choir",
            &all8,
            NONE,
            &[
                (SOURCE, 2.0),
                (THROATS, 4.0),
                (LOOSE, 0.0),
                (TIMING, 0.2),
                (SCOOP, 0.0),
                (FOLLOW, 0.0),
                (LEAD, -20.0),
                (DARK, 0.0),
                (HISS, 0.8),
                (WIDE, 1.0),
            ],
        ),
    ]
}
