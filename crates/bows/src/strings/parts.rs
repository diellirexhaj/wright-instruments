//! Who can play: twelve bowed instruments, and how they sit together.

use super::body::{self, Shell};

pub struct Kind {
    /// Open strings, the lowest first, as keys.
    pub strings: &'static [u8],
    /// Highest key that makes sense.
    pub top: u8,
    pub shell: &'static Shell,
    /// Where the losses of a string at 440 Hz begin, in Hz.
    pub gleam: f32,
    /// Seconds a plucked note rings: stopped and open.
    pub ring: (f32, f32),
    /// Round trips a clean start needs, and seconds on top.
    pub start: (f32, f32),
    /// Vibrato: speed, and cents to each side.
    pub vibrato: (f32, f32),
    /// Metres of hair.
    pub bow: f32,
    /// Strings that only ring along.
    pub under: &'static [u8],
    pub noise: f32,
}

pub const NAMES: &[&str] = &[
    "Violin",
    "Viola",
    "Cello",
    "Double bass",
    "Fiddle",
    "Hardanger fiddle",
    "Keyed fiddle",
    "Treble viol",
    "Bass viol",
    "Erhu",
    "Sarangi",
    "Octobass",
];

pub const KINDS: [Kind; 12] = [
    Kind {
        strings: &[55, 62, 69, 76],
        top: 105,
        shell: &body::VIOLIN,
        gleam: 11_500.0,
        ring: (0.55, 1.5),
        start: (5.0, 0.018),
        vibrato: (5.9, 24.0),
        bow: 0.65,
        under: &[],
        noise: 1.0,
    },
    Kind {
        strings: &[48, 55, 62, 69],
        top: 96,
        shell: &body::VIOLA,
        gleam: 10_000.0,
        ring: (0.65, 1.8),
        start: (5.0, 0.022),
        vibrato: (5.6, 23.0),
        bow: 0.64,
        under: &[],
        noise: 1.0,
    },
    Kind {
        strings: &[36, 43, 50, 57],
        top: 86,
        shell: &body::CELLO,
        gleam: 10_500.0,
        ring: (1.1, 3.0),
        start: (4.6, 0.022),
        vibrato: (5.4, 25.0),
        bow: 0.60,
        under: &[],
        noise: 0.9,
    },
    Kind {
        strings: &[24, 33, 38, 43],
        top: 72,
        shell: &body::BASS,
        gleam: 7_500.0,
        ring: (1.8, 5.0),
        start: (4.0, 0.028),
        vibrato: (4.9, 18.0),
        bow: 0.56,
        under: &[],
        noise: 0.9,
    },
    Kind {
        strings: &[55, 62, 69, 76],
        top: 100,
        shell: &body::FIDDLE,
        gleam: 15_000.0,
        ring: (0.6, 1.9),
        start: (4.0, 0.012),
        vibrato: (6.1, 12.0),
        bow: 0.62,
        under: &[],
        noise: 1.5,
    },
    Kind {
        strings: &[57, 62, 69, 76],
        top: 98,
        shell: &body::HARDANGER,
        gleam: 14_000.0,
        ring: (0.6, 2.0),
        start: (4.0, 0.012),
        vibrato: (6.0, 9.0),
        bow: 0.60,
        under: &[59, 62, 66, 69, 74],
        noise: 1.3,
    },
    Kind {
        strings: &[48, 55, 60, 69],
        top: 93,
        shell: &body::KEYED,
        gleam: 13_000.0,
        ring: (0.7, 2.0),
        start: (4.0, 0.014),
        vibrato: (5.8, 5.0),
        bow: 0.45,
        under: &[56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67],
        noise: 1.5,
    },
    Kind {
        strings: &[50, 55, 60, 64, 69, 74],
        top: 91,
        shell: &body::TREBLE_VIOL,
        gleam: 8_000.0,
        ring: (0.8, 1.5),
        start: (5.0, 0.026),
        vibrato: (5.2, 9.0),
        bow: 0.60,
        under: &[],
        noise: 1.3,
    },
    Kind {
        strings: &[33, 38, 43, 48, 52, 57, 62],
        top: 81,
        shell: &body::BASS_VIOL,
        gleam: 8_200.0,
        ring: (1.3, 2.6),
        start: (4.6, 0.026),
        vibrato: (5.0, 11.0),
        bow: 0.62,
        under: &[],
        noise: 1.2,
    },
    Kind {
        strings: &[62, 69],
        top: 98,
        shell: &body::ERHU,
        gleam: 13_000.0,
        ring: (0.5, 1.2),
        start: (4.5, 0.020),
        vibrato: (6.0, 38.0),
        bow: 0.70,
        under: &[],
        noise: 1.6,
    },
    Kind {
        strings: &[48, 55, 60],
        top: 84,
        shell: &body::SARANGI,
        gleam: 9_000.0,
        ring: (0.6, 1.4),
        start: (4.6, 0.024),
        vibrato: (5.4, 30.0),
        bow: 0.50,
        under: &[48, 50, 52, 53, 55, 57, 59, 60, 62, 64, 65, 67, 69, 71, 72],
        noise: 1.8,
    },
    Kind {
        strings: &[12, 19, 24],
        top: 55,
        shell: &body::OCTOBASS,
        gleam: 6_000.0,
        ring: (2.5, 7.0),
        start: (3.4, 0.035),
        vibrato: (4.4, 10.0),
        bow: 0.60,
        under: &[],
        noise: 0.9,
    },
];

pub const GROUPS: &[&str] = &["One player", "Section", "String quartet", "Chamber strings", "String orchestra"];

/// A group that plays the same: which instrument, where it sits (metres to the right and back), the
/// keys it likes, how many there are for eight players in the setting.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub kind: usize,
    pub seat: (f32, f32),
    pub keys: (u8, u8),
    pub share: f32,
}

pub const MOST_PARTS: usize = 5;

pub const SEATS: &[&str] = &["Classical", "Facing violins", "Everybody in the middle", "Spread out"];

/// The parts of a group. A solo instrument and a section take `kind`.
pub fn parts(group: usize, kind: usize, seats: usize) -> ([Part; MOST_PARTS], usize) {
    let k = &KINDS[kind.min(KINDS.len() - 1)];
    let one = Part { kind, seat: (0.0, 2.4), keys: (k.strings[0], k.top), share: 1.0 };
    let v = |x: f32, y: f32, keys: (u8, u8), share: f32| Part { kind: 0, seat: (x, y), keys, share };
    let mut all = match group {
        0 => return ([one; MOST_PARTS], 1),
        1 => return ([Part { seat: (0.0, 4.0), ..one }; MOST_PARTS], 1),
        2 => [
            v(-1.4, 2.0, (67, 100), 1.0),
            v(-0.6, 2.5, (58, 93), 1.0),
            Part { kind: 1, seat: (0.6, 2.5), keys: (50, 81), share: 1.0 },
            Part { kind: 2, seat: (1.4, 2.0), keys: (36, 71), share: 1.0 },
            one,
        ],
        _ => [
            v(-3.6, 3.4, (65, 105), if group == 3 { 0.5 } else { 1.1 }),
            v(-1.4, 4.6, (57, 84), if group == 3 { 0.5 } else { 1.0 }),
            Part { kind: 1, seat: (1.2, 4.6), keys: (50, 74), share: if group == 3 { 0.4 } else { 0.8 } },
            Part { kind: 2, seat: (3.3, 3.6), keys: (36, 63), share: if group == 3 { 0.35 } else { 0.7 } },
            Part { kind: 3, seat: (4.6, 5.6), keys: (24, 47), share: if group == 3 { 0.2 } else { 0.5 } },
        ],
    };
    let n = if group == 2 { 4 } else { 5 };
    match seats {
        1 => {
            all[1].seat = (3.4, 3.4);
            all[2].seat = (1.2, 4.6);
            all[3].seat = (-1.4, 4.6);
            if n == 5 {
                all[4].seat = (-4.4, 5.8);
            }
        }
        2 => all.iter_mut().for_each(|p| p.seat.0 *= 0.15),
        3 => all.iter_mut().for_each(|p| p.seat.0 *= 1.6),
        _ => {}
    }
    (all, n)
}

/// Where the left hand likes to be.
pub const POSITIONS: &[&str] = &["As it comes", "Low, open strings", "High", "1st string", "2nd string", "3rd string", "4th string"];

/// Chooses a string for a key. `taken` are strings that already sound for the same player.
pub fn string_for(k: &Kind, key: f32, position: usize, vibrato: bool, taken: u8) -> usize {
    let n = k.strings.len();
    let wanted = |s: usize| {
        let fret = key - k.strings[s] as f32;
        if fret < -0.01 {
            return 1000.0 - fret;
        }
        let place = match position {
            0 => (fret - 4.0).abs() * 0.5 + if fret < 0.5 && vibrato { 6.0 } else { 0.0 } + (fret - 12.0).max(0.0),
            1 => fret,
            2 => (fret - 11.0).abs(),
            _ => {
                let s0 = n.saturating_sub(position - 2);
                (s0 as f32 - s as f32).abs() * 8.0 + (fret - 24.0).max(0.0) * 9.0
            }
        };
        place + if taken >> s & 1 == 1 { 100.0 } else { 0.0 }
    };
    (0..n).min_by(|a, b| wanted(*a).total_cmp(&wanted(*b))).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hand_finds_sensible_strings() {
        let v = &KINDS[0];
        assert_eq!(string_for(v, 55.0, 0, true, 0), 0);
        assert_eq!(string_for(v, 69.0, 0, true, 0), 1, "an A with vibrato is not played on the open string");
        assert_eq!(string_for(v, 69.0, 1, true, 0), 2);
        assert_eq!(string_for(v, 72.0, 6, true, 0), 0);
        assert_eq!(string_for(v, 100.0, 0, true, 0), 3);
        assert_eq!(string_for(v, 72.0, 0, true, 1 << 2), 1);
    }

    #[test]
    fn every_key_of_an_orchestra_has_players() {
        let (p, n) = parts(4, 0, 0);
        for key in 24..=100u8 {
            assert!(p[..n].iter().any(|p| (p.keys.0..=p.keys.1).contains(&key)), "{key}");
        }
    }
}
