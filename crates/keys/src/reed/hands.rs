//! What the left hand knows: which chord is held, and how to accompany with it.

/// Chords by the distance of their notes from the root, the clearest first.
pub const CHORDS: [(&str, &[u8]); 10] = [
    ("major", &[0, 4, 7]),
    ("minor", &[0, 3, 7]),
    ("seventh", &[0, 4, 7, 10]),
    ("minor seventh", &[0, 3, 7, 10]),
    ("major seventh", &[0, 4, 7, 11]),
    ("diminished", &[0, 3, 6, 9]),
    ("sixth", &[0, 4, 7, 9]),
    ("minor sixth", &[0, 3, 7, 9]),
    ("suspended", &[0, 5, 7]),
    ("augmented", &[0, 4, 8]),
];

/// What sounds when the chord button of each kind is pressed: three notes as in the instrument,
/// where the seventh and the diminished one go without their fifth.
pub const BUTTONS: [&[u8]; 10] =
    [&[0, 4, 7], &[0, 3, 7], &[0, 4, 10], &[0, 3, 7, 10], &[0, 4, 7, 11], &[0, 3, 9], &[0, 4, 7, 9], &[0, 3, 7, 9], &[0, 5, 7], &[0, 4, 8]];

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Harmony {
    /// Pitch class of the root and place in [`CHORDS`].
    pub root: u8,
    pub kind: u8,
}

/// Finds the chord in a set of keys, whatever its order.
pub fn find(keys: u128) -> Option<Harmony> {
    if keys == 0 {
        return None;
    }
    let mut classes = 0u16;
    for k in 0..128 {
        if keys >> k & 1 == 1 {
            classes |= 1 << (k % 12);
        }
    }
    let low = (keys.trailing_zeros() % 12) as u8;
    let has = |c: u8| classes >> (c % 12) & 1 == 1;
    let count = classes.count_ones() as i32;
    if count == 1 {
        return Some(Harmony { root: low, kind: 0 });
    }
    let mut best = (i32::MIN, Harmony { root: low, kind: 0 });
    for root in (0..12).filter(|r| has(*r)) {
        for (kind, (_, notes)) in CHORDS.iter().enumerate() {
            let there = notes.iter().filter(|n| has(root + **n)).count() as i32;
            let missing = notes.len() as i32 - there;
            // A chord without its fifth is still itself, one without its third hardly.
            let third = if has(root + notes[1]) { 0 } else { 6 };
            let score = 10 * there - 9 * missing - third - 8 * (count - there) + if root == low { 5 } else { 0 } - kind as i32 / 3;
            if score > best.0 {
                best = (score, Harmony { root, kind: kind as u8 });
            }
        }
    }
    Some(best.1)
}

/// The way of the small keyboards: the highest key is the root; a black key left of it makes the
/// chord minor, a white one adds the seventh.
pub fn buttons(keys: u128) -> Option<Harmony> {
    if keys == 0 {
        return None;
    }
    let root = 127 - keys.leading_zeros();
    let left = keys & !(1 << root);
    let black = |k: u32| matches!(k % 12, 1 | 3 | 6 | 8 | 10);
    let (mut minor, mut seventh) = (false, false);
    for k in 0..128 {
        if left >> k & 1 == 1 {
            if black(k) { minor = true } else { seventh = true }
        }
    }
    let kind = match (minor, seventh) {
        (false, false) => 0,
        (true, false) => 1,
        (false, true) => 2,
        _ => 3,
    };
    Some(Harmony { root: (root % 12) as u8, kind })
}

/// What a beat of an accompaniment asks for.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Hit {
    Root,
    Fifth,
    Third,
    Chord,
}
use Hit::*;

pub struct Rhythm {
    pub name: &'static str,
    /// Length in quarters.
    pub beats: f32,
    /// When, what, how long, how strong.
    pub hits: &'static [(f32, Hit, f32, f32)],
}

pub const RHYTHMS: [Rhythm; 14] = [
    Rhythm { name: "Held", beats: 4.0, hits: &[] },
    Rhythm {
        name: "Waltz",
        beats: 6.0,
        hits: &[
            (0.0, Root, 0.8, 1.0),
            (1.0, Chord, 0.35, 0.7),
            (2.0, Chord, 0.35, 0.65),
            (3.0, Fifth, 0.8, 0.95),
            (4.0, Chord, 0.35, 0.7),
            (5.0, Chord, 0.35, 0.65),
        ],
    },
    Rhythm {
        name: "Parisian waltz",
        beats: 6.0,
        hits: &[
            (0.0, Root, 0.9, 1.0),
            (0.96, Chord, 0.5, 0.8),
            (2.04, Chord, 0.25, 0.6),
            (3.0, Fifth, 0.9, 0.95),
            (3.96, Chord, 0.5, 0.8),
            (5.04, Chord, 0.25, 0.6),
        ],
    },
    Rhythm {
        name: "Polka",
        beats: 2.0,
        hits: &[(0.0, Root, 0.35, 1.0), (0.5, Chord, 0.2, 0.75), (1.0, Fifth, 0.35, 0.95), (1.5, Chord, 0.2, 0.75)],
    },
    Rhythm {
        name: "March",
        beats: 4.0,
        hits: &[(0.0, Root, 0.7, 1.0), (1.0, Chord, 0.4, 0.75), (2.0, Fifth, 0.7, 0.95), (3.0, Chord, 0.4, 0.75)],
    },
    Rhythm {
        name: "Tango",
        beats: 4.0,
        hits: &[
            (0.0, Root, 0.45, 1.0),
            (0.0, Chord, 0.35, 0.8),
            (1.0, Chord, 0.35, 0.8),
            (1.0, Root, 0.4, 0.7),
            (2.0, Fifth, 0.45, 0.9),
            (2.0, Chord, 0.35, 0.8),
            (3.0, Chord, 0.3, 0.75),
            (3.5, Root, 0.45, 1.0),
            (3.5, Chord, 0.4, 0.95),
        ],
    },
    Rhythm {
        name: "Milonga",
        beats: 2.0,
        hits: &[(0.0, Root, 0.6, 1.0), (0.75, Chord, 0.2, 0.85), (1.0, Fifth, 0.4, 0.8), (1.5, Chord, 0.35, 0.85)],
    },
    Rhythm {
        name: "Foxtrot",
        beats: 4.0,
        hits: &[(0.0, Root, 0.8, 0.95), (1.0, Chord, 0.25, 0.85), (2.0, Fifth, 0.8, 0.9), (3.0, Chord, 0.25, 0.85), (3.5, Chord, 0.2, 0.5)],
    },
    Rhythm {
        name: "Jig",
        beats: 3.0,
        hits: &[(0.0, Root, 0.7, 1.0), (1.0, Chord, 0.3, 0.7), (1.5, Fifth, 0.7, 0.95), (2.5, Chord, 0.3, 0.7)],
    },
    Rhythm {
        name: "Reel",
        beats: 4.0,
        hits: &[
            (0.0, Root, 0.6, 1.0),
            (0.5, Chord, 0.2, 0.6),
            (1.0, Chord, 0.25, 0.85),
            (1.5, Chord, 0.2, 0.6),
            (2.0, Fifth, 0.6, 0.95),
            (2.5, Chord, 0.2, 0.6),
            (3.0, Chord, 0.25, 0.85),
            (3.5, Third, 0.4, 0.7),
        ],
    },
    Rhythm {
        name: "Cumbia",
        beats: 4.0,
        hits: &[
            (0.0, Root, 0.9, 1.0),
            (1.0, Chord, 0.2, 0.8),
            (1.5, Chord, 0.2, 0.65),
            (2.0, Third, 0.45, 0.85),
            (3.0, Fifth, 0.45, 0.85),
            (3.0, Chord, 0.2, 0.8),
            (3.5, Chord, 0.2, 0.65),
        ],
    },
    Rhythm {
        name: "Bossa",
        beats: 4.0,
        hits: &[
            (0.0, Root, 1.3, 0.95),
            (0.0, Chord, 0.3, 0.6),
            (1.0, Chord, 0.25, 0.65),
            (1.5, Root, 0.45, 0.7),
            (2.0, Fifth, 1.3, 0.9),
            (2.5, Chord, 0.4, 0.75),
            (3.5, Fifth, 0.45, 0.7),
            (3.5, Chord, 0.3, 0.65),
        ],
    },
    Rhythm {
        name: "Two step",
        beats: 2.0,
        hits: &[
            (0.0, Root, 0.3, 1.0),
            (0.0, Chord, 0.2, 0.6),
            (0.5, Chord, 0.2, 0.9),
            (0.75, Chord, 0.15, 0.55),
            (1.0, Fifth, 0.3, 0.9),
            (1.5, Chord, 0.2, 0.95),
            (1.75, Chord, 0.15, 0.55),
        ],
    },
    Rhythm {
        name: "Slow air",
        beats: 8.0,
        hits: &[(0.0, Root, 3.9, 0.8), (0.5, Chord, 3.3, 0.5), (4.0, Fifth, 3.9, 0.7), (4.5, Third, 3.3, 0.45), (4.5, Chord, 3.3, 0.45)],
    },
];

pub const RHYTHM_NAMES: [&str; RHYTHMS.len()] = {
    let mut names = [""; RHYTHMS.len()];
    let mut k = 0;
    while k < names.len() {
        names[k] = RHYTHMS[k].name;
        k += 1;
    }
    names
};

#[cfg(test)]
mod tests {
    use super::*;

    fn set(keys: &[u8]) -> u128 {
        keys.iter().fold(0, |s, k| s | 1 << k)
    }

    #[test]
    fn chords_are_found_in_any_order() {
        for (kind, (name, notes)) in CHORDS.iter().enumerate() {
            for root in 0..12u8 {
                // With the root below it is always clear which chord is meant.
                let keys: Vec<u8> = notes.iter().map(|n| 48 + root + n).collect();
                let got = find(set(&keys)).expect("a chord");
                assert_eq!((got.root, got.kind), (root, kind as u8), "{name} on {root}");
            }
        }
        // The first inversion of C major and the second of A minor.
        assert_eq!(find(set(&[52, 55, 60])), Some(Harmony { root: 0, kind: 0 }));
        assert_eq!(find(set(&[52, 57, 60])), Some(Harmony { root: 9, kind: 1 }));
        assert_eq!(find(0), None);
    }

    #[test]
    fn one_finger_makes_a_chord() {
        assert_eq!(buttons(set(&[55])), Some(Harmony { root: 7, kind: 0 }));
        assert_eq!(buttons(set(&[54, 55])), Some(Harmony { root: 7, kind: 1 }));
        assert_eq!(buttons(set(&[53, 55])), Some(Harmony { root: 7, kind: 2 }));
        assert_eq!(buttons(set(&[53, 54, 55])), Some(Harmony { root: 7, kind: 3 }));
    }
}
