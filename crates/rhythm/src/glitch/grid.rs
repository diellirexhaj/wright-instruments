//! The grid: thirteen lanes, up to 64 steps, twelve scenes, chance, and patterns by themselves.

use crate::time::swung;
use wright_dsp::Rng;

pub const STEPS: usize = 64;
pub const LANES: usize = 13;
pub const SCENES: usize = 12;
/// One scene as a table: 0 is empty, 1 to 2 starts a block with the value 0 to 1, -1 goes on.
pub const TABLE: usize = LANES * STEPS;
pub const NAMES: [&str; SCENES] =
    ["scene 1", "scene 2", "scene 3", "scene 4", "scene 5", "scene 6", "scene 7", "scene 8", "scene 9", "scene 10", "scene 11", "scene 12"];

pub const STUTTER: usize = 0;
pub const SLICE: usize = 1;
pub const REVERSE: usize = 2;
pub const TAPE: usize = 3;
pub const SPEED: usize = 4;
pub const SCRATCH: usize = 5;
pub const GATE: usize = 6;
pub const PITCH: usize = 7;
pub const CRUSH: usize = 8;
pub const FILTER: usize = 9;
pub const SWIRL: usize = 10;
pub const ECHO: usize = 11;
pub const ROOM: usize = 12;
/// Lanes before this one decide what is read from the tape. The first of them that has a block wins.
pub const TIMES: usize = 6;

pub struct Lane {
    pub name: &'static str,
    pub what: &'static str,
    /// Values to choose from. Empty: anything from 0 to 100 %.
    pub list: &'static [&'static str],
}

pub const ALL: [Lane; LANES] = [
    Lane {
        name: "Stutter",
        what: "Repeats the first piece of the block",
        list: &["1/4", "1/8", "1/8 T", "1/16", "1/16 T", "1/32", "1/32 T", "1/64", "1/64 T", "1/128"],
    },
    Lane {
        name: "Slice",
        what: "Plays what was there some steps ago",
        list: &["-1", "-2", "-3", "-4", "-5", "-6", "-7", "-8", "-12", "-16"],
    },
    Lane { name: "Reverse", what: "Plays backwards, whole or in pieces", list: &["whole", "1/2", "1/3", "1/4", "1/6", "1/8"] },
    Lane { name: "Tape", what: "Stops, starts or spins back like a deck", list: &[] },
    Lane {
        name: "Speed",
        what: "Slower from here, or faster up to now",
        list: &["x 1/4", "x 1/3", "x 1/2", "x 2/3", "x 3/4", "x 5/4", "x 3/2", "x 2", "x 3", "x 4"],
    },
    Lane { name: "Scratch", what: "The needle follows a drawn curve", list: &["A", "B", "C", "D"] },
    Lane { name: "Gate", what: "Chops, open for this share of each part", list: &[] },
    Lane {
        name: "Pitch",
        what: "Higher or lower at the same speed",
        list: &["-24", "-12", "-7", "-5", "-3", "+3", "+5", "+7", "+12", "+24"],
    },
    Lane { name: "Crush", what: "Fewer bits and fewer samples", list: &[] },
    Lane { name: "Filter", what: "Any of 28 filters, moved by the block", list: &[] },
    Lane { name: "Swirl", what: "Phasers, flangers and choruses", list: &[] },
    Lane { name: "Echo", what: "Throws this part into the echo", list: &[] },
    Lane { name: "Room", what: "Throws this part into the room", list: &[] },
];

/// Quarters of the stutters.
pub const REPEATS: [f64; 10] = [1.0, 0.5, 1.0 / 3.0, 0.25, 1.0 / 6.0, 0.125, 1.0 / 12.0, 0.0625, 1.0 / 24.0, 0.03125];
pub const BACK: [f64; 10] = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 12.0, 16.0];
pub const PARTS: [f64; 6] = [1.0, 2.0, 3.0, 4.0, 6.0, 8.0];
pub const SPEEDS: [f64; 10] = [0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 0.75, 1.25, 1.5, 2.0, 3.0, 4.0];
pub const TONES: [f32; 10] = [-24.0, -12.0, -7.0, -5.0, -3.0, 3.0, 5.0, 7.0, 12.0, 24.0];

pub fn index(value: f32, n: usize) -> usize {
    ((value * n as f32) as usize).min(n - 1)
}

/// The value as it is shown.
pub fn say(lane: usize, value: f32) -> String {
    let list = ALL[lane].list;
    if list.is_empty() { format!("{:.0} %", value * 100.0) } else { list[index(value, list.len())].into() }
}

/// Reads a scene written by hand: dots are empty, a digit starts a block, dashes make it longer.
/// Digits count through the list of the lane, or stand for 0 to 100 %. Short rows are repeated.
pub fn scene(rows: &[(usize, &str)]) -> Vec<f32> {
    let mut t = vec![0.0; TABLE];
    for (lane, row) in rows {
        let list = ALL[*lane].list.len();
        let cells: Vec<f32> = row
            .bytes()
            .map(|c| match c {
                b'-' => -1.0,
                b'0'..=b'9' => {
                    let d = (c - b'0') as f32;
                    1.0 + if list == 0 { d / 9.0 } else { (d + 0.5) / list as f32 }
                }
                _ => 0.0,
            })
            .collect();
        for s in 0..STEPS {
            t[lane * STEPS + s] = cells[s % cells.len()];
        }
    }
    t
}

/// A block of a lane at one moment.
#[derive(Clone, Copy, Debug, Default)]
pub struct Block {
    pub on: bool,
    /// Another number for each block that is played.
    pub id: i64,
    pub value: f32,
    /// First step and number of steps.
    pub first: usize,
    pub steps: usize,
}

/// The block that covers a step.
pub fn block(table: &[f32], lane: usize, step: usize, steps: usize) -> Option<Block> {
    let row = &table[lane * STEPS..(lane + 1) * STEPS];
    let mut first = step;
    while row[first] < 0.0 && first > 0 {
        first -= 1;
    }
    if row[first] < 1.0 {
        return None;
    }
    let mut n = 1;
    while first + n < steps && row[first + n] < 0.0 {
        n += 1;
    }
    Some(Block { on: true, id: 0, value: (row[first] - 1.0).clamp(0.0, 1.0), first, steps: n })
}

/// The dice: the same for the same place of the song, so that a song sounds the same each time.
pub fn dice(seed: u32, lane: usize, step: usize, round: i64) -> Rng {
    let mut h = seed.wrapping_mul(0x9E37_79B1)
        ^ (round as u32).wrapping_mul(0x85EB_CA77)
        ^ ((lane * STEPS + step + 1) as u32).wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 13;
    let mut r = Rng::new(h | 1);
    r.bits();
    r.bits();
    r
}

/// How the steps lie in the song.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Raster {
    pub steps: usize,
    /// Quarters.
    pub unit: f64,
    pub share: f64,
    /// Beat at which the first step stands.
    pub origin: f64,
}

impl Raster {
    /// Number of the step since the origin.
    pub fn count(&self, beat: f64) -> i64 {
        // A thousandth of a sample too early still counts as this step.
        ((swung(beat - self.origin, self.unit, self.share) / self.unit) + 1e-7).floor() as i64
    }

    /// Beat at which a step starts.
    pub fn edge(&self, count: i64) -> f64 {
        let late = if count.rem_euclid(2) == 1 { 2.0 * self.share - 1.0 } else { 0.0 };
        self.origin + (count as f64 + late) * self.unit
    }
}

pub const STYLES: &[&str] = &["Chops", "Fill at the end", "Slow motion", "Robots", "Turntable", "Clouds", "Anything"];

/// Lane, how likely, block lengths in steps, lowest and highest value.
type Part = (usize, f32, &'static [usize], f32, f32);

const RULES: [&[Part]; 7] = [
    &[
        (STUTTER, 0.4, &[1, 2, 2], 0.3, 0.8),
        (SLICE, 0.6, &[1, 1, 2], 0.0, 0.8),
        (GATE, 0.35, &[1, 2, 4], 0.3, 0.7),
        (PITCH, 0.12, &[1, 2], 0.1, 0.9),
        (FILTER, 0.15, &[2, 4], 0.4, 0.9),
    ],
    &[
        (STUTTER, 0.8, &[1, 2, 2], 0.3, 0.95),
        (REVERSE, 0.3, &[2, 4], 0.0, 0.4),
        (TAPE, 0.25, &[4, 4], 0.7, 1.0),
        (CRUSH, 0.3, &[2, 4], 0.4, 0.9),
        (ECHO, 0.4, &[1, 2], 0.6, 1.0),
        (PITCH, 0.2, &[2], 0.6, 1.0),
    ],
    &[
        (SPEED, 0.5, &[8, 8, 16], 0.2, 0.45),
        (TAPE, 0.25, &[4, 8], 0.8, 1.0),
        (REVERSE, 0.3, &[4, 8], 0.0, 0.2),
        (ROOM, 0.4, &[4, 8], 0.4, 0.9),
        (FILTER, 0.3, &[8, 16], 0.4, 0.7),
    ],
    &[
        (STUTTER, 0.6, &[1, 1, 2], 0.6, 1.0),
        (CRUSH, 0.5, &[1, 2, 4], 0.5, 1.0),
        (PITCH, 0.4, &[1, 2], 0.0, 1.0),
        (FILTER, 0.4, &[1, 2], 0.3, 1.0),
        (GATE, 0.3, &[2, 4], 0.3, 0.6),
        (SWIRL, 0.25, &[2, 4], 0.3, 0.9),
    ],
    &[
        (SCRATCH, 0.7, &[2, 4, 4], 0.0, 1.0),
        (TAPE, 0.2, &[2, 4], 0.7, 1.0),
        (REVERSE, 0.3, &[1, 2], 0.0, 0.4),
        (SLICE, 0.2, &[1, 2], 0.0, 0.6),
        (GATE, 0.2, &[1, 2], 0.4, 0.8),
    ],
    &[
        (ECHO, 0.5, &[1, 1, 2], 0.5, 1.0),
        (ROOM, 0.45, &[1, 2], 0.5, 1.0),
        (SWIRL, 0.35, &[4, 8], 0.3, 0.8),
        (FILTER, 0.35, &[4, 8], 0.3, 0.8),
        (REVERSE, 0.2, &[2, 4], 0.0, 0.1),
        (PITCH, 0.12, &[2, 4], 0.8, 1.0),
    ],
    &[
        (STUTTER, 0.25, &[1, 2], 0.2, 1.0),
        (SLICE, 0.25, &[1, 2], 0.0, 1.0),
        (REVERSE, 0.2, &[1, 2, 4], 0.0, 0.8),
        (TAPE, 0.12, &[4], 0.6, 1.0),
        (SPEED, 0.12, &[4, 8], 0.0, 1.0),
        (SCRATCH, 0.15, &[2, 4], 0.0, 1.0),
        (GATE, 0.2, &[1, 2, 4], 0.2, 0.8),
        (PITCH, 0.2, &[1, 2], 0.0, 1.0),
        (CRUSH, 0.2, &[1, 2], 0.3, 1.0),
        (FILTER, 0.2, &[1, 2, 4], 0.2, 1.0),
        (SWIRL, 0.15, &[2, 4], 0.2, 0.9),
        (ECHO, 0.2, &[1, 2], 0.5, 1.0),
        (ROOM, 0.15, &[1, 2], 0.5, 1.0),
    ],
];

/// Makes a pattern. `keep` lanes are taken over from `old`.
pub fn invent(style: usize, seed: u32, density: f32, steps: usize, old: &[f32], keep: impl Fn(usize) -> bool) -> Vec<f32> {
    let mut r = Rng::new(seed.wrapping_mul(0x9E37_79B1) | 1);
    r.bits();
    r.bits();
    let mut t = vec![0.0; TABLE];
    for lane in 0..LANES {
        if keep(lane) {
            t[lane * STEPS..(lane + 1) * STEPS].copy_from_slice(&old[lane * STEPS..(lane + 1) * STEPS]);
        }
    }
    let rules = RULES[style.min(RULES.len() - 1)];
    for &(lane, often, lengths, low, high) in rules {
        if keep(lane) {
            continue;
        }
        let mut s = 0;
        while s < steps {
            let len = lengths[(r.unit() * lengths.len() as f32) as usize % lengths.len()];
            if s % len != 0 || s + len > steps {
                s += 1;
                continue;
            }
            // The first quarter mostly stays, so that the rhythm can be recognised.
            let part = (s % 16) as f32 / 16.0;
            let place = match style {
                1 => {
                    if s * 4 >= steps * 3 {
                        1.6
                    } else {
                        0.0
                    }
                }
                2 | 5 => 0.8,
                _ => {
                    if part < 0.125 {
                        0.15
                    } else {
                        0.5 + 0.8 * part
                    }
                }
            };
            let free = lane >= TIMES || (0..TIMES).all(|l| t[l * STEPS + s..l * STEPS + s + len].iter().all(|x| *x == 0.0));
            if free && r.unit() < often * place * density * 1.4 {
                let list = ALL[lane].list.len();
                let v = low + (high - low) * r.unit();
                let v = if list > 0 { (index(v, list) as f32 + 0.5) / list as f32 } else { v };
                t[lane * STEPS + s] = 1.0 + v;
                t[lane * STEPS + s + 1..lane * STEPS + s + len].fill(-1.0);
            }
            s += len;
        }
    }
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_read_as_they_are_written() {
        let t = scene(&[(STUTTER, "....3--.9-......"), (GATE, "4---")]);
        assert!(block(&t, STUTTER, 3, 16).is_none());
        let b = block(&t, STUTTER, 6, 16).unwrap();
        assert_eq!((b.first, b.steps, index(b.value, 10)), (4, 3, 3));
        assert_eq!(say(STUTTER, b.value), "1/16");
        // Rows go on by themselves, and blocks end where the pattern ends.
        assert_eq!(block(&t, STUTTER, 25, 32).unwrap().first, 24);
        assert_eq!(block(&t, GATE, 6, 7).unwrap().steps, 3);
        assert_eq!(say(GATE, block(&t, GATE, 6, 16).unwrap().value), "44 %");
    }

    #[test]
    fn edges_and_steps_agree() {
        for share in [0.5, 0.62, 0.75] {
            let r = Raster { steps: 16, unit: 0.25, share, origin: 1.3 };
            for k in -9..40 {
                assert_eq!(r.count(r.edge(k)), k, "{share}");
                assert_eq!(r.count(r.edge(k + 1) - 1e-4), k, "{share}");
            }
        }
    }

    #[test]
    fn invented_patterns_are_different_and_whole() {
        for style in 0..STYLES.len() {
            let mut seen: Vec<Vec<f32>> = Vec::new();
            for seed in 1..9 {
                let t = invent(style, seed, 0.7, 16, &[0.0; TABLE], |_| false);
                for lane in 0..LANES {
                    // A block never goes on without having begun.
                    let row = &t[lane * STEPS..(lane + 1) * STEPS];
                    assert!(row[0] >= 0.0 && row.windows(2).all(|w| w[1] >= 0.0 || w[0] != 0.0));
                    assert!(row[16..].iter().all(|x| *x == 0.0));
                }
                for s in 0..16 {
                    assert!((0..TIMES).filter(|l| block(&t, *l, s, 16).is_some()).count() <= 1);
                }
                seen.push(t);
            }
            let filled = seen.iter().filter(|t| t.iter().any(|x| *x > 0.0)).count();
            assert!(filled >= 6, "{}: only {filled} of 8 have something in them", STYLES[style]);
            assert!(seen.iter().enumerate().all(|(k, t)| t.iter().all(|x| *x == 0.0) || !seen[..k].contains(t)));
        }
    }
}
