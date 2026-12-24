//! Scales, for everything here that has to know which notes belong together.

const fn mask(steps: &[u32]) -> u16 {
    let mut m = 0;
    let mut k = 0;
    while k < steps.len() {
        m |= 1 << steps[k];
        k += 1;
    }
    m
}

macro_rules! scales {
    ($( $name:literal: $($step:literal)* ),* $(,)?) => {
        /// Bit k is set if the note k semitones above the key belongs to the scale.
        pub const MASKS: &[u16] = &[ $( mask(&[$($step),*]) ),* ];
        pub const SCALES: &[&str] = &[ $( $name ),* ];
    };
}

scales! {
    "Chromatic": 0 1 2 3 4 5 6 7 8 9 10 11,
    "Major": 0 2 4 5 7 9 11,
    "Minor": 0 2 3 5 7 8 10,
    "Harmonic minor": 0 2 3 5 7 8 11,
    "Melodic minor": 0 2 3 5 7 9 11,
    "Dorian": 0 2 3 5 7 9 10,
    "Phrygian": 0 1 3 5 7 8 10,
    "Lydian": 0 2 4 6 7 9 11,
    "Mixolydian": 0 2 4 5 7 9 10,
    "Locrian": 0 1 3 5 6 8 10,
    "Major pentatonic": 0 2 4 7 9,
    "Minor pentatonic": 0 3 5 7 10,
    "Blues": 0 3 5 6 7 10,
    "Major blues": 0 2 3 4 7 9,
    "Bebop": 0 2 4 5 7 9 10 11,
    "Whole tones": 0 2 4 6 8 10,
    "Half and whole": 0 1 3 4 6 7 9 10,
    "Whole and half": 0 2 3 5 6 8 9 11,
    "Augmented": 0 3 4 7 8 11,
    "Double harmonic": 0 1 4 5 7 8 11,
    "Hungarian minor": 0 2 3 6 7 8 11,
    "Phrygian major": 0 1 4 5 7 8 10,
    "Neapolitan": 0 1 3 5 7 9 11,
    "Persian": 0 1 4 5 6 8 11,
    "Ukrainian Dorian": 0 2 3 6 7 9 10,
    "Altered": 0 1 3 4 6 8 10,
    "Enigmatic": 0 1 4 6 8 10 11,
    "Prometheus": 0 2 4 6 9 10,
    "Hirajoshi": 0 2 3 7 8,
    "In": 0 1 5 7 8,
    "Iwato": 0 1 5 6 10,
    "Yo": 0 2 5 7 9,
    "Pelog": 0 1 3 7 8,
    "Suspended": 0 2 5 7 10,
    "Major chord": 0 4 7,
    "Minor chord": 0 3 7,
    "Fifths": 0 7,
    "Only the key": 0,
}

/// Whether a MIDI note belongs to a scale.
#[inline]
pub fn belongs(scale: usize, key: usize, note: i32) -> bool {
    MASKS[scale.min(MASKS.len() - 1)] >> (note - key as i32).rem_euclid(12) & 1 == 1
}

/// The note of the scale that is closest to `note`; a tie goes down.
pub fn closest(scale: usize, key: usize, note: i32) -> i32 {
    (0..12).flat_map(|d| [note - d, note + d]).find(|n| belongs(scale, key, *n)).unwrap_or(note)
}

/// Goes up or down by so many steps of the scale.
pub fn climb(scale: usize, key: usize, from: i32, steps: i32) -> i32 {
    let mut n = closest(scale, key, from);
    for _ in 0..steps.abs() {
        loop {
            n += steps.signum();
            if belongs(scale, key, n) {
                break;
            }
        }
    }
    n
}

/// How common each note is in major and minor keys (Krumhansl and Kessler's listeners).
const MAJOR: [f32; 12] = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88];
const MINOR: [f32; 12] = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];

/// Finds the key of a song from how long each note was sung. Returns the key, whether it is
/// minor, and how sure that is, 0 to 1.
pub fn key_of(sung: &[f32; 12]) -> (usize, bool, f32) {
    let mean = sung.iter().sum::<f32>() / 12.0;
    let mut all = [(0f32, 0usize, false); 24];
    for (i, slot) in all.iter_mut().enumerate() {
        let (key, minor) = (i % 12, i >= 12);
        let profile = if minor { &MINOR } else { &MAJOR };
        let pm = profile.iter().sum::<f32>() / 12.0;
        let (mut xy, mut xx, mut yy) = (0f32, 1e-9f32, 1e-9f32);
        for n in 0..12 {
            let (x, y) = (sung[(n + key) % 12] - mean, profile[n] - pm);
            xy += x * y;
            xx += x * x;
            yy += y * y;
        }
        *slot = (xy / (xx * yy).sqrt(), key, minor);
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let sure = (all[0].0.max(0.0) * (0.55 + 3.0 * (all[0].0 - all[1].0))).clamp(0.0, 1.0);
    (all[0].1, all[0].2, sure)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scales_are_climbed_step_by_step() {
        // C major: a third above E is G, above F is A.
        assert_eq!(climb(1, 0, 64, 2), 67);
        assert_eq!(climb(1, 0, 65, 2), 69);
        assert_eq!(climb(1, 0, 60, -1), 59);
        assert_eq!(climb(1, 0, 60, 7), 72);
        assert_eq!(closest(1, 2, 60), 59, "C is not in D major");
        assert_eq!(climb(0, 0, 61, 5), 66);
    }

    #[test]
    fn the_key_is_found() {
        // Seconds on each note of a tune in D major and one in A minor.
        let mut d = [0f32; 12];
        for (n, t) in [(2, 5.0), (4, 2.0), (6, 3.0), (7, 2.0), (9, 4.0), (11, 1.5), (1, 1.0)] {
            d[n] = t;
        }
        assert_eq!((key_of(&d).0, key_of(&d).1), (2, false));
        let mut a = [0f32; 12];
        for (n, t) in [(9, 5.0), (11, 1.0), (0, 3.5), (2, 2.0), (4, 3.5), (5, 1.0), (7, 1.0)] {
            a[n] = t;
        }
        assert_eq!((key_of(&a).0, key_of(&a).1), (9, true));
    }
}
