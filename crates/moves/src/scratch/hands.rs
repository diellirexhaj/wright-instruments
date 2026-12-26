//! What the two hands do: the one on the record as a line of places, the one on the fader as
//! stretches in which it is closed. One round of a scratch goes from 0 to 1.

/// How the record gets to the end of a piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Go {
    /// The hand takes it to a place, in reaches after the cue.
    To(f32),
    /// The hand lets it run: speed at the start and at the end, and how the one becomes the other.
    Speed(f32, f32, f32),
    /// The needle is somewhere else.
    Jump(f32),
}
use Go::*;

pub struct Scratch {
    pub name: &'static str,
    /// Beats of one round where it sounds best.
    pub beats: f32,
    /// End of each piece, and how it goes there. It begins at the cue.
    pub hand: &'static [(f32, Go)],
    /// Where the fader is closed.
    pub shut: &'static [(f32, f32)],
    /// Happens once, however long the key is held.
    pub once: bool,
}

const fn s(name: &'static str, beats: f32, hand: &'static [(f32, Go)], shut: &'static [(f32, f32)]) -> Scratch {
    Scratch { name, beats, hand, shut, once: false }
}
const fn once(name: &'static str, beats: f32, hand: &'static [(f32, Go)], shut: &'static [(f32, f32)]) -> Scratch {
    Scratch { name, beats, hand, shut, once: true }
}

pub const SCRATCHES: &[Scratch] = &[
    s("Baby", 0.5, &[(0.5, To(1.0)), (1.0, To(0.0))], &[]),
    s("Forward", 0.5, &[(0.55, To(1.0)), (1.0, To(0.0))], &[(0.55, 1.0)]),
    s("Backward", 0.5, &[(0.45, To(1.0)), (1.0, To(0.0))], &[(0.0, 0.45)]),
    s("Stab", 0.5, &[(0.30, To(1.0)), (0.75, To(0.0)), (1.0, To(0.0))], &[(0.22, 1.0)]),
    s("Chirp", 0.5, &[(0.5, To(1.0)), (1.0, To(0.0))], &[(0.36, 0.64)]),
    s("Tear", 1.0, &[(0.5, To(1.0)), (0.68, To(0.5)), (0.75, To(0.5)), (1.0, To(0.0))], &[]),
    s(
        "Tear in three",
        1.0,
        &[
            (0.14, To(0.34)),
            (0.17, To(0.34)),
            (0.31, To(0.67)),
            (0.34, To(0.67)),
            (0.50, To(1.0)),
            (0.64, To(0.66)),
            (0.67, To(0.66)),
            (0.81, To(0.33)),
            (0.84, To(0.33)),
            (1.0, To(0.0)),
        ],
        &[],
    ),
    s(
        "Transformer",
        1.0,
        &[(0.5, To(1.0)), (1.0, To(0.0))],
        &[(0.08, 0.125), (0.205, 0.25), (0.33, 0.375), (0.455, 0.5), (0.58, 0.625), (0.705, 0.75), (0.83, 0.875), (0.955, 1.0)],
    ),
    s("Flare, one click", 0.5, &[(0.5, To(1.0)), (1.0, To(0.0))], &[(0.23, 0.29), (0.73, 0.79)]),
    s("Flare, two clicks", 1.0, &[(0.5, To(1.0)), (1.0, To(0.0))], &[(0.15, 0.19), (0.32, 0.36), (0.65, 0.69), (0.82, 0.86)]),
    s(
        "Flare, three clicks",
        1.0,
        &[(0.5, To(1.0)), (1.0, To(0.0))],
        &[(0.11, 0.14), (0.235, 0.265), (0.36, 0.39), (0.61, 0.64), (0.735, 0.765), (0.86, 0.89)],
    ),
    s(
        "Crab",
        0.5,
        &[(0.5, To(1.0)), (1.0, To(0.0))],
        &[(0.0, 0.03), (0.10, 0.14), (0.21, 0.25), (0.32, 0.36), (0.45, 0.54), (0.61, 0.65), (0.72, 0.76), (0.83, 0.87), (0.96, 1.0)],
    ),
    s(
        "Twiddle",
        0.5,
        &[(0.5, To(1.0)), (1.0, To(0.0))],
        &[(0.12, 0.17), (0.30, 0.35), (0.46, 0.5), (0.62, 0.67), (0.80, 0.85), (0.96, 1.0)],
    ),
    s(
        "Scribble",
        0.5,
        &[
            (0.125, To(0.22)),
            (0.25, To(0.02)),
            (0.375, To(0.24)),
            (0.5, To(0.03)),
            (0.625, To(0.25)),
            (0.75, To(0.02)),
            (0.875, To(0.22)),
            (1.0, To(0.0)),
        ],
        &[],
    ),
    s(
        "Orbit",
        1.0,
        &[(0.25, To(1.0)), (0.5, To(0.0)), (0.75, To(1.0)), (1.0, To(0.0))],
        &[(0.11, 0.14), (0.25, 0.27), (0.36, 0.39), (0.49, 0.51), (0.61, 0.64), (0.75, 0.77), (0.86, 0.89), (0.99, 1.0)],
    ),
    s("Drag", 2.0, &[(0.6, To(1.0)), (1.0, To(0.0))], &[]),
    s(
        "Rubbing",
        1.0,
        &[
            (0.10, To(0.22)),
            (0.15, To(0.20)),
            (0.25, To(0.46)),
            (0.30, To(0.43)),
            (0.40, To(0.72)),
            (0.45, To(0.69)),
            (0.55, To(1.0)),
            (0.65, To(0.78)),
            (0.70, To(0.80)),
            (0.80, To(0.44)),
            (0.85, To(0.47)),
            (1.0, To(0.0)),
        ],
        &[],
    ),
    s(
        "Boomerang",
        1.0,
        &[(0.25, To(1.0)), (0.375, To(0.5)), (0.5, To(1.0)), (0.75, To(0.0)), (0.875, To(0.5)), (1.0, To(0.0))],
        &[(0.24, 0.26), (0.49, 0.51), (0.74, 0.76)],
    ),
    s("Chop", 0.5, &[(0.40, To(1.0)), (0.9, To(0.0)), (1.0, To(0.0))], &[(0.0, 0.07), (0.34, 1.0)]),
    s(
        "Uzi",
        1.0,
        &[
            (0.0625, To(0.16)),
            (0.125, To(0.08)),
            (0.1875, To(0.28)),
            (0.25, To(0.2)),
            (0.3125, To(0.40)),
            (0.375, To(0.32)),
            (0.4375, To(0.52)),
            (0.5, To(0.44)),
            (0.5625, To(0.64)),
            (0.625, To(0.56)),
            (0.6875, To(0.52)),
            (0.75, To(0.36)),
            (0.8125, To(0.36)),
            (0.875, To(0.18)),
            (0.9375, To(0.2)),
            (1.0, To(0.0)),
        ],
        &[],
    ),
    s("Swing", 1.0, &[(0.333, To(1.0)), (0.5, To(0.0)), (0.833, To(1.0)), (1.0, To(0.0))], &[(0.30, 0.36), (0.80, 0.86)]),
    s(
        "Beat juggle",
        1.0,
        &[
            (0.25, Speed(1.0, 1.0, 1.0)),
            (0.25, Jump(0.0)),
            (0.5, Speed(1.0, 1.0, 1.0)),
            (0.5, Jump(0.0)),
            (0.75, Speed(1.0, 1.0, 1.0)),
            (0.75, Jump(0.5)),
            (1.0, Speed(1.0, 1.0, 1.0)),
        ],
        &[],
    ),
    s(
        "Pull and let go",
        2.0,
        &[(0.09, To(0.5)), (0.18, To(0.0)), (0.27, To(0.5)), (0.36, To(0.0)), (1.0, Speed(1.0, 1.0, 1.0))],
        &[(0.97, 1.0)],
    ),
    once("Backspin", 2.0, &[(0.05, Speed(1.0, -6.0, 1.0)), (1.0, Speed(-6.0, 0.0, 1.6))], &[]),
    once("Needle drop", 4.0, &[(0.06, Speed(0.0, 1.0, 1.0)), (1.0, Speed(1.0, 1.0, 1.0))], &[]),
    once("Brake", 2.0, &[(0.12, Speed(1.0, 1.0, 1.0)), (1.0, Speed(1.0, 0.0, 0.9))], &[]),
    once("Spin up", 4.0, &[(0.5, Speed(0.0, 1.0, 1.0)), (1.0, Speed(1.0, 1.0, 1.0))], &[]),
    // The lines of this one are in two tables.
    s("Drawn by you", 1.0, &[(1.0, To(0.0))], &[]),
];

pub const DRAWN: usize = SCRATCHES.len() - 1;
pub const DROP: usize = 24;
/// Points of the drawn hand, and steps of the drawn fader.
pub const POINTS: usize = 33;
pub const CUTS: usize = 32;

pub const fn names() -> [&'static str; SCRATCHES.len()] {
    let mut out = [""; SCRATCHES.len()];
    let mut k = 0;
    while k < out.len() {
        out[k] = SCRATCHES[k].name;
        k += 1;
    }
    out
}
pub const NAMES: &[&str] = &names();

/// What the drawn one is until somebody draws: a wave with four cuts.
pub fn first_hand() -> [f32; POINTS] {
    std::array::from_fn(|k| (0.5 - 0.5 * (std::f32::consts::TAU * k as f32 / 32.0).cos()) * if k < 16 { 1.0 } else { 0.9 })
}
pub fn first_fader() -> [f32; CUTS] {
    std::array::from_fn(|k| (k % 8 != 5) as u8 as f32)
}

/// Turns are never sharp: 0 is as straight as a hand can, 1 is one round swing.
#[inline]
pub fn ease(t: f32, round: f32) -> f32 {
    let s = t * t * (3.0 - 2.0 * t);
    t + (s - t) * round
}

/// Where the record is at a place in the round, as a picture: in reaches. `seconds` is the length
/// of the round and `reach` that of a reach. A `quick` hand is there earlier and waits.
pub fn place(k: usize, u: f32, quick: f32, round: f32, seconds: f32, reach: f32, drawn: &[f32; POINTS]) -> f32 {
    if k == DRAWN {
        let x = u.clamp(0.0, 1.0) * (POINTS - 1) as f32;
        let i = (x as usize).min(POINTS - 2);
        return drawn[i] + (drawn[i + 1] - drawn[i]) * (x - i as f32);
    }
    let (mut from, mut x) = (0.0, 0.0);
    for (end, go) in SCRATCHES[k].hand {
        let long = (end - from).max(1e-6);
        let t = ((u - from) / long).clamp(0.0, 1.0);
        let done = u >= *end;
        let next = match *go {
            To(y) => x + (y - x) * ease((t * quick).min(1.0), round),
            Speed(a, b, p) => x + ran(a, b, p, t) * long * seconds / reach.max(1e-3),
            Jump(y) => {
                if done {
                    y
                } else {
                    x
                }
            }
        };
        if !done {
            return next;
        }
        (from, x) = (*end, next);
    }
    x
}

/// How far something went whose speed goes from `a` to `b`, in units of its time.
#[inline]
pub fn ran(a: f32, b: f32, p: f32, t: f32) -> f32 {
    b * t + (a - b) * (1.0 - (1.0 - t).powf(p + 1.0)) / (p + 1.0)
}

pub fn is_open(k: usize, u: f32, drawn: &[f32; CUTS]) -> bool {
    if k == DRAWN {
        return drawn[((u * CUTS as f32) as usize).min(CUTS - 1)] > 0.5;
    }
    !SCRATCHES[k].shut.iter().any(|(a, b)| u >= *a && u < *b)
}
