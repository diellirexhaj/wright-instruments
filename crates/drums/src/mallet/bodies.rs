//! What can be struck: how a string, a bar, a skin, a plate, a bell, a bowl or a tube swings,
//! from the equations of each. A position runs from 0 at the edge to 1 in the middle.

use crate::parts::head;

pub const NAMES: &[&str] = &[
    "String",
    "Free bar",
    "Marimba bar",
    "Xylophone bar",
    "Tongue",
    "Skin",
    "Kettledrum",
    "Plate",
    "Bell",
    "Bowl",
    "Glass",
    "Open tube",
    "Closed tube",
    "Drawn",
];
pub const STRING: f32 = 0.0;
pub const BAR: f32 = 1.0;
pub const MARIMBA: f32 = 2.0;
pub const XYLOPHONE: f32 = 3.0;
pub const TONGUE: f32 = 4.0;
pub const SKIN: f32 = 5.0;
pub const KETTLE: f32 = 6.0;
pub const PLATE: f32 = 7.0;
pub const BELL: f32 = 8.0;
pub const BOWL: f32 = 9.0;
pub const GLASS: f32 = 10.0;
pub const OPEN: f32 = 11.0;
pub const CLOSED: f32 = 12.0;
pub const DRAWN: f32 = 13.0;

/// The most partials one body can have.
pub const MOST: usize = 32;
/// Partials that can be drawn by hand: 16 ratios, then 16 strengths.
pub const OWN: usize = 16;

/// One way of swinging.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Partial {
    /// Pitch compared with the note that is heard.
    pub ratio: f32,
    /// Swing where it is struck, where it is heard, and where the other body touches it.
    pub hit: f32,
    pub hear: f32,
    pub touch: f32,
    /// How fast it loses energy to the air, compared with the others.
    pub air: f32,
}

/// The first own drawing: a small gong.
pub fn drawing() -> Vec<f32> {
    let mut t = vec![1.0, 1.52, 2.0, 2.44, 2.71, 3.38, 4.12, 4.9, 5.6, 6.4, 7.7, 8.9, 10.2, 11.9, 13.6, 15.8];
    t.extend((0..OWN).map(|k| 1.0 / (1.0 + 0.22 * k as f32)));
    t
}

/// Bar that is free at both ends; `x` from 0 to 0.5.
pub fn free(n: usize, x: f64) -> f32 {
    let k = match n {
        1 => 4.730_041,
        2 => 7.853_205,
        3 => 10.995_608,
        _ => (n as f64 + 0.5) * std::f64::consts::PI,
    };
    // Beyond the first few the exact formula subtracts huge numbers; this is the same shape.
    let y = std::f64::consts::SQRT_2 * (k * x + std::f64::consts::FRAC_PI_4).cos()
        + (-k * x).exp()
        + if n % 2 == 1 { 1.0 } else { -1.0 } * (-k * (1.0 - x)).exp();
    y as f32
}

/// Bar that is held at one end; `x` is 0 at the free end and 1 where it is held.
pub fn held(n: usize, x: f64) -> f32 {
    let k = match n {
        1 => 1.875_104,
        2 => 4.694_091,
        3 => 7.854_757,
        _ => (n as f64 - 0.5) * std::f64::consts::PI,
    };
    let s = if n < 6 { (k.cosh() + k.cos()) / (k.sinh() + k.sin()) } else { 1.0 };
    let z = k * (1.0 - x);
    let y = if n < 6 {
        z.cosh() - z.cos() - s * (z.sinh() - z.sin())
    } else {
        std::f64::consts::SQRT_2 * (k * x + std::f64::consts::FRAC_PI_4).cos() + (-k * x).exp()
    };
    // All shapes start with a positive swing at the tip.
    (if n < 6 && n % 2 == 0 { -y } else { y }) as f32
}

const BELLS: [(f32, f32); 20] = [
    (0.5, 0.55),
    (1.0, 0.8),
    (1.183, 1.0),
    (1.506, 0.45),
    (2.0, 1.0),
    (2.514, 0.4),
    (2.662, 0.45),
    (3.011, 0.75),
    (3.4, 0.2),
    (4.166, 0.6),
    (4.6, 0.2),
    (5.433, 0.45),
    (6.05, 0.15),
    (6.796, 0.35),
    (7.5, 0.12),
    (8.215, 0.28),
    (9.65, 0.22),
    (11.2, 0.18),
    (12.8, 0.14),
    (14.5, 0.1),
];
/// Ways in which the rim of a wine glass swings, measured on real ones.
const GLASSES: [f32; 8] = [1.0, 2.32, 4.25, 6.63, 9.38, 12.6, 16.2, 20.4];

/// Fills `out` with the partials of a body and tells how many there are. The one with the
/// ratio 1 is the note that is played. `hit`, `hear` and `touch` are places.
pub fn fill(kind: usize, stretch: f32, [hit, hear, touch]: [f32; 3], own: &[f32], out: &mut [Partial; MOST]) -> usize {
    // Bends the whole row of partials without moving the first one.
    let bent = |r: f32| if r > 1.0 { r.powf((0.5 * stretch).exp2()) } else { r };
    let mut n = 0;
    let mut add = |ratio: f32, at: &dyn Fn(f32) -> f32, level: f32, air: f32| {
        if n < MOST && ratio > 0.0 {
            out[n] = Partial { ratio: bent(ratio), hit: at(hit) * level, hear: at(hear), touch: at(touch), air };
            n += 1;
        }
    };
    let pi = std::f32::consts::PI;
    match kind {
        1 | 2 | 3 => {
            for k in 1..=18usize {
                let ratio = match (kind, k) {
                    // The hollow under a marimba bar brings the second partial to two octaves,
                    // that of a xylophone to an octave and a fifth.
                    (_, 1) => 1.0,
                    (2, 2) => 3.98,
                    (2, 3) => 9.6,
                    (3, 2) => 3.0,
                    (3, 3) => 6.3,
                    (2, _) => 9.6 * ((k as f32 + 0.5) / 3.5).powf(1.75),
                    (3, _) => 6.3 * ((k as f32 + 0.5) / 3.5).powf(1.8),
                    _ => ((k as f32 + 0.5) / 1.5056).powi(2),
                };
                // Struck in the middle, only every second one speaks.
                add(ratio, &|x| free(k, 0.5 * x as f64), 0.7, if kind == 1 { 1.0 } else { 1.0 + 0.4 * (k as f32 - 1.0) });
                // Bars also twist, struck anywhere but in the middle.
                if k <= 5 {
                    add(ratio.max(1.0) * (1.73 + 0.21 * k as f32), &|x| (1.0 - x) * (k as f32 * 0.5 * pi * x).cos(), 0.12, 2.0);
                }
            }
        }
        4 => {
            for k in 1..=12usize {
                let ratio = [1.0, 6.267, 17.55, 34.39][..].get(k - 1).copied().unwrap_or(34.39 * ((k as f32 - 0.5) / 3.5).powi(2));
                add(ratio, &|x| held(k, 0.85 * x as f64), 0.6, 1.0);
            }
        }
        5 | 6 => {
            let first = if kind == 5 { 2.404_825_6 } else { 3.831_706 };
            // The air on a kettledrum is heavy and pulls the low partials towards 2 : 3 : 4 : 5.
            let load = |z: f32| if kind == 5 { z } else { z / (1.0 + 12.0 / z).sqrt() };
            for s in head::shapes() {
                let ratio = load(s.zero) / load(first);
                // Rings that all move the same way push the air best and are over first.
                let air = if s.m == 0 { if kind == 6 { 6.0 } else { 1.4 } } else { 1.0 };
                add(ratio, &|x| s.at(0.97 * (1.0 - x)) * (s.m as f32 * 0.35 * (1.0 - x)).cos(), 0.7, air);
            }
        }
        7 => {
            // A plate with sides of 1 to 1.37 that rests on its edges.
            let base = 1.0 + 1.0 / (1.37f32 * 1.37);
            let mut all = [(0.0f32, 0usize, 0usize); 64];
            for (i, a) in all.iter_mut().enumerate() {
                let (p, q) = (i % 8 + 1, i / 8 + 1);
                *a = (((p * p) as f32 + (q * q) as f32 / (1.37 * 1.37)) / base, p, q);
            }
            all.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            for (r, p, q) in all {
                add(r, &|x| 1.4 * (p as f32 * pi * (0.05 + 0.40 * x)).sin() * (q as f32 * pi * (0.08 + 0.39 * x)).sin(), 1.0, 1.0);
            }
        }
        8 => {
            for (k, (r, level)) in BELLS.into_iter().enumerate() {
                let turn = 0.9 + 0.55 * k as f32;
                add(r, &|x| 0.35 + 0.65 * (turn * x).cos().abs(), level, 1.0 + 0.05 * k as f32);
                // No bell is perfectly round, so that every partial is two and beats slowly.
                if k < 8 {
                    add(r * (1.0008 + 0.0004 * k as f32), &|x| 0.35 * (turn * x + 0.6).sin(), level, 1.0);
                }
            }
        }
        9 | 10 => {
            for k in 2..=14usize {
                let m = k as f32;
                let r = if kind == 9 {
                    m * (m * m - 1.0) / (m * m + 1.0).sqrt() / 2.683_28
                } else {
                    GLASSES.get(k - 2).copied().unwrap_or(20.4 * (m / 9.0).powi(2))
                };
                let split = if kind == 9 { 0.0035 } else { 0.0012 };
                // Towards the foot nothing moves.
                add(r, &|x| (1.0 - 0.8 * x).powf(1.0 + 0.2 * m), 1.0 / m.sqrt(), 1.0);
                add(r * (1.0 + split / (m - 1.0)), &|x| 0.6 * (1.0 - 0.8 * x).powf(1.0 + 0.2 * m), 1.0 / m.sqrt(), 1.0);
            }
        }
        11 => (1..=MOST).for_each(|k| add(k as f32, &|x| (k as f32 * pi * (0.02 + 0.48 * x)).sin(), 1.0, 1.0 + 0.03 * k as f32)),
        12 => (1..=MOST).for_each(|k| {
            add(2.0 * k as f32 - 1.0, &|x| ((2.0 * k as f32 - 1.0) * 0.5 * pi * (0.02 + 0.96 * x)).sin(), 1.0, 1.0 + 0.03 * k as f32)
        }),
        13 => {
            for k in 0..OWN {
                let (Some(r), Some(level)) = (own.get(k), own.get(OWN + k)) else {
                    break;
                };
                if *level > 0.001 {
                    add(r.clamp(0.1, 64.0), &|x| 0.3 + 0.7 * ((k as f32 + 1.0) * 0.5 * pi * x).sin().abs(), *level, 1.0);
                }
            }
        }
        _ => {
            // A little stiffness is in every string.
            let b = 0.000_12f32;
            (1..=MOST).for_each(|k| {
                let m = k as f32;
                add(m * ((1.0 + b * m * m) / (1.0 + b)).sqrt(), &|x| (m * pi * (0.015 + 0.485 * x)).sin(), 1.0, 1.0);
            });
        }
    }
    n
}
