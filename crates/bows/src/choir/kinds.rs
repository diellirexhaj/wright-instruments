//! Voices, and how they stand together.

pub struct Kind {
    pub name: &'static str,
    /// Keys that people sing.
    pub low: u8,
    pub top: u8,
    /// Size of mouth and throat for the first two formants against a tenor, and the three above.
    pub scale: (f32, f32),
    pub above: [f32; 3],
    pub vibrato: (f32, f32),
    /// Folds: 0 tense, 1 loose.
    pub loose: f32,
    /// How much the formants above gather where an orchestra is weak.
    pub ring: f32,
    pub gain: f32,
}

/// Formants after the tables of sung vowels from IRCAM, and Sundberg.
pub const KINDS: [Kind; 9] = [
    Kind {
        name: "Soprano",
        low: 59,
        top: 86,
        scale: (1.17, 1.13),
        above: [2900.0, 3900.0, 4950.0],
        vibrato: (5.9, 58.0),
        loose: 0.55,
        ring: 0.45,
        gain: 1.0,
    },
    Kind {
        name: "Alto",
        low: 52,
        top: 77,
        scale: (1.13, 1.08),
        above: [2780.0, 3550.0, 4800.0],
        vibrato: (5.6, 50.0),
        loose: 0.50,
        ring: 0.45,
        gain: 1.0,
    },
    Kind {
        name: "Countertenor",
        low: 52,
        top: 76,
        scale: (1.06, 1.05),
        above: [2720.0, 3250.0, 3900.0],
        vibrato: (5.6, 42.0),
        loose: 0.62,
        ring: 0.40,
        gain: 1.0,
    },
    Kind {
        name: "Tenor",
        low: 47,
        top: 72,
        scale: (1.0, 1.0),
        above: [2650.0, 3050.0, 3450.0],
        vibrato: (5.6, 48.0),
        loose: 0.32,
        ring: 0.90,
        gain: 1.0,
    },
    Kind {
        name: "Baritone",
        low: 43,
        top: 67,
        scale: (0.96, 0.98),
        above: [2500.0, 2850.0, 3250.0],
        vibrato: (5.3, 46.0),
        loose: 0.32,
        ring: 0.95,
        gain: 1.0,
    },
    Kind {
        name: "Bass",
        low: 38,
        top: 64,
        scale: (0.92, 0.94),
        above: [2380.0, 2680.0, 3050.0],
        vibrato: (5.1, 44.0),
        loose: 0.34,
        ring: 0.90,
        gain: 1.0,
    },
    Kind {
        name: "Deep bass",
        low: 28,
        top: 55,
        scale: (0.86, 0.88),
        above: [2250.0, 2520.0, 2900.0],
        vibrato: (4.8, 34.0),
        loose: 0.40,
        ring: 0.70,
        gain: 1.05,
    },
    Kind {
        name: "Boy",
        low: 57,
        top: 84,
        scale: (1.26, 1.22),
        above: [3250.0, 4250.0, 5300.0],
        vibrato: (5.8, 14.0),
        loose: 0.66,
        ring: 0.30,
        gain: 1.0,
    },
    Kind {
        name: "Girl",
        low: 57,
        top: 84,
        scale: (1.24, 1.24),
        above: [3200.0, 4200.0, 5250.0],
        vibrato: (6.0, 18.0),
        loose: 0.60,
        ring: 0.25,
        gain: 1.0,
    },
];

pub const NAMES: &[&str] = &[
    KINDS[0].name,
    KINDS[1].name,
    KINDS[2].name,
    KINDS[3].name,
    KINDS[4].name,
    KINDS[5].name,
    KINDS[6].name,
    KINDS[7].name,
    KINDS[8].name,
];

pub const GROUPS: &[&str] = &["One singer", "One voice", "Women", "Men", "Mixed choir", "Boys and men", "Children", "Vocal quartet"];

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub kind: usize,
    pub seat: (f32, f32),
    pub keys: (u8, u8),
    /// Part of the singers, all together one.
    pub share: f32,
}

pub const MOST_PARTS: usize = 5;

pub fn parts(group: usize, kind: usize) -> ([Part; MOST_PARTS], usize) {
    let p = |kind: usize, x: f32, y: f32, low: u8, top: u8, share: f32| Part { kind, seat: (x, y), keys: (low, top), share };
    let k = &KINDS[kind.min(KINDS.len() - 1)];
    let one = p(kind, 0.0, 0.0, k.low, k.top, 1.0);
    match group {
        0 | 1 => ([one; MOST_PARTS], 1),
        2 => ([p(0, -0.5, 0.2, 67, 127, 0.5), p(1, 0.5, 0.2, 0, 66, 0.5), one, one, one], 2),
        3 => ([p(3, -0.5, 0.2, 55, 127, 0.45), p(5, 0.4, 0.2, 41, 54, 0.45), p(6, 0.7, 0.5, 0, 40, 0.25), one, one], 3),
        5 => (
            [
                p(7, -0.45, 0.1, 64, 127, 0.5),
                p(2, 0.0, 0.3, 57, 63, 0.25),
                p(3, 0.3, 0.5, 50, 56, 0.25),
                p(5, 0.6, 0.5, 41, 49, 0.25),
                p(6, 0.7, 0.5, 0, 40, 0.2),
            ],
            5,
        ),
        6 => ([p(8, -0.4, 0.2, 60, 127, 0.5), p(7, 0.4, 0.2, 0, 127, 0.5), one, one, one], 2),
        7 => {
            ([p(0, -0.6, 0.0, 65, 127, 1.0), p(1, -0.2, 0.0, 57, 72, 1.0), p(3, 0.2, 0.0, 48, 64, 1.0), p(5, 0.6, 0.0, 0, 56, 1.0), one], 4)
        }
        _ => (
            [
                p(0, -0.62, 0.2, 65, 127, 0.28),
                p(1, -0.15, 0.4, 57, 66, 0.26),
                p(3, 0.25, 0.5, 49, 58, 0.24),
                p(5, 0.65, 0.4, 40, 50, 0.24),
                p(6, 0.75, 0.6, 0, 41, 0.20),
            ],
            5,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_has_somebody_to_sing_it() {
        for group in 2..GROUPS.len() {
            let (p, n) = parts(group, 0);
            for key in 0..=127u8 {
                assert!(p[..n].iter().any(|p| (p.keys.0..=p.keys.1).contains(&key)), "{group} {key}");
            }
        }
    }
}
