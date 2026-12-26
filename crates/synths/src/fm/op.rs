//! What an operator is made of: waves, the levels and rates of the machine of 1983 in its own
//! numbers from 0 to 99, and the quick loops that bend a sine by other sines.

use crate::kit::frac;
use std::f32::consts::TAU;
use std::sync::Arc;
use wright_dsp::Rng;
use wright_dsp::store::Pool;

pub const WAVES: &[&str] = &[
    "Sine",
    "Half sine",
    "Folded sine",
    "Quarter sine",
    "Double half",
    "Camel",
    "Soft square",
    "Soft saw",
    "Triangle",
    "1 and 2",
    "1 and 3",
    "1 and 4",
    "1 and 5",
    "1, 2 and 3",
    "1, 3 and 5",
    "1, 2, 4 and 8",
    "Tap 4",
    "Tap 6",
    "Tap 9",
    "Pulse",
    "Bent sine",
    "Twice bent",
    "Reed",
    "Noise",
    "1 and 7",
    "1 and 9",
    "Even tones",
    "Wooden bar",
    "Clarinet",
    "Drawbars",
    "Aah",
    "Eee",
    "Plucked",
];
pub const NOISE: usize = 23;
pub const CURVES: &[&str] = &["Down, straight", "Down, bent", "Up, bent", "Up, straight"];
const SIZE: usize = 2048;

/// Everything but the sine and the noise is read from a table.
pub struct Tables(Vec<f32>);

/// A wave at a place from 0 to 1, as a formula.
fn formula(kind: usize, p: f32) -> f32 {
    let s = |n: f32| (TAU * n * p).sin();
    // A few overtones with a gentle end, so that nothing sharp is left.
    let sum =
        |n: usize, f: &dyn Fn(usize) -> f32| (1..=n).map(|k| f(k) * s(k as f32) * (1.0 - (k as f32 / (n + 1) as f32).powi(2))).sum::<f32>();
    let tap = |n: f32| s(n) * (0.5 + 0.5 * (TAU * p).cos()).powi(2);
    match kind {
        0 => s(1.0),
        1 => s(1.0).max(0.0) * 1.3 - 0.41,
        2 => s(0.5).abs() * 2.0 - 1.27,
        3 => (if frac(2.0 * p) < 0.5 { s(1.0).abs() } else { 0.0 }) * 1.4 - 0.44,
        4 => {
            if p < 0.5 {
                s(2.0)
            } else {
                0.0
            }
        }
        5 => (if p < 0.5 { s(2.0).abs() } else { 0.0 }) * 1.4 - 0.44,
        6 => 1.15 * sum(11, &|k| if k % 2 == 1 { 1.0 / k as f32 } else { 0.0 }),
        7 => 0.62 * sum(12, &|k| 1.0 / k as f32),
        8 => {
            0.81 * sum(9, &|k| match k % 4 {
                1 => 1.0 / (k * k) as f32,
                3 => -1.0 / (k * k) as f32,
                _ => 0.0,
            }) * 1.1
        }
        9 => 0.62 * (s(1.0) + s(2.0)),
        10 => 0.62 * (s(1.0) + s(3.0)),
        11 => 0.62 * (s(1.0) + s(4.0)),
        12 => 0.62 * (s(1.0) + s(5.0)),
        13 => 0.5 * (s(1.0) + s(2.0) + s(3.0)),
        14 => 0.5 * (s(1.0) + s(3.0) + s(5.0)),
        15 => 0.42 * (s(1.0) + s(2.0) + s(4.0) + s(8.0)),
        16 => tap(4.0),
        17 => tap(6.0),
        18 => tap(9.0),
        19 => 0.32 * sum(14, &|_| 1.0),
        20 => (TAU * p + 1.2 * s(1.0)).sin(),
        21 => (TAU * p + 1.6 * s(2.0)).sin(),
        22 => 0.7 * (1.4 * s(1.0) + 0.7 * s(2.0) + 0.5 * s(3.0) + 0.3 * s(5.0)).tanh(),
        24 => 0.52 * (s(1.0) + s(7.0)),
        25 => 0.55 * s(1.0) + 0.44 * s(9.0),
        26 => 0.17 * s(1.0) + 0.49 * s(2.0) + 0.34 * s(4.0) + 0.24 * s(6.0) + 0.17 * s(8.0),
        27 => 0.58 * s(1.0) + 0.32 * s(4.0) + 0.16 * s(10.0),
        28 => 0.61 * s(1.0) + 0.46 * s(3.0) + 0.3 * s(5.0) + 0.11 * s(7.0) + 0.12 * s(9.0) + 0.05 * s(11.0),
        29 => 0.36 * s(1.0) + 0.33 * s(2.0) + 0.22 * s(3.0) + 0.25 * s(4.0) + 0.16 * s(6.0) + 0.18 * s(8.0),
        30 => {
            0.19 * s(1.0)
                + 0.22 * s(2.0)
                + 0.31 * s(3.0)
                + 0.3 * s(4.0)
                + 0.16 * s(5.0)
                + 0.06 * s(6.0)
                + 0.05 * s(8.0)
                + 0.08 * s(9.0)
                + 0.06 * s(10.0)
        }
        31 => 0.43 * s(1.0) + 0.24 * s(2.0) + 0.05 * s(3.0) + 0.09 * s(9.0) + 0.18 * s(10.0) + 0.19 * s(11.0) + 0.11 * s(12.0),
        // Plucked at a quarter of its length: every fourth overtone is missing.
        32 => (1..=11).filter(|k| k % 4 != 0).map(|k| 0.55 / (k as f32).powf(0.8) * s(k as f32)).sum(),
        _ => frac((p * 24.0).floor() * 0.618_034 + (p * 24.0).floor().powi(2) * 0.137) * 2.0 - 1.0,
    }
}

impl Tables {
    /// All windows of the program read the same ones.
    pub fn shared() -> Arc<Self> {
        static ALL: Pool<(), Tables> = Pool::new();
        ALL.get((), Self::new)
    }

    pub fn new() -> Self {
        let mut all = Vec::with_capacity(WAVES.len() * (SIZE + 1));
        for kind in 0..WAVES.len() {
            all.extend((0..=SIZE).map(|i| formula(kind, frac(i as f32 / SIZE as f32))));
        }
        Self(all)
    }

    #[inline(always)]
    pub fn at(&self, kind: usize, t: f32) -> f32 {
        let p = frac(t) * SIZE as f32;
        let i = (p as usize).min(SIZE - 1);
        let row = kind * (SIZE + 1) + i;
        let (a, b) = (self.0[row], self.0[row + 1]);
        a + (b - a) * (p - i as f32)
    }

    /// [`Tables::at`] for many places, with the same values. Places first, then the table, then the
    /// arithmetic: only the middle part has to go sample by sample.
    #[inline]
    pub fn read(&self, kind: usize, places: &[f32], out: &mut [f32]) {
        const N: usize = 64;
        const ROUND: f32 = 12_582_912.0;
        #[inline(always)]
        fn floor(x: f32) -> f32 {
            let y = (x + ROUND) - ROUND;
            y - if y > x { 1.0 } else { 0.0 }
        }
        let row = &self.0[kind * (SIZE + 1)..][..SIZE + 1];
        for (t, out) in places.chunks(N).zip(out.chunks_mut(N)) {
            let n = t.len();
            let (mut at, mut part, mut a, mut b) = ([0u32; N], [0f32; N], [0f32; N], [0f32; N]);
            for i in 0..n {
                let p = (t[i] - floor(t[i])) * SIZE as f32;
                let whole = floor(p).min((SIZE - 1) as f32);
                // The whole part stands in the lowest bits of the sum.
                at[i] = (whole + ROUND).to_bits();
                part[i] = p - whole;
            }
            for i in 0..n {
                let j = at[i] as usize & (SIZE - 1);
                (a[i], b[i]) = (row[j], row[j + 1]);
            }
            for i in 0..n {
                out[i] = a[i] + (b[i] - a[i]) * part[i];
            }
        }
    }
}

pub fn picture(kind: usize, t: f32) -> f32 {
    if kind == 0 { (TAU * t).sin() } else { formula(kind, frac(t)) }
}

/// Sine of a turn, for any place within a million turns. Without a branch, so that four of them
/// are worked out at once.
#[allow(clippy::approx_constant)] // The first number of a fitted curve.
#[inline(always)]
pub fn sine(t: f32) -> f32 {
    const ROUND: f32 = 12_582_912.0;
    let x = t - ((t + ROUND) - ROUND);
    let b = 0.25 - (x.abs() - 0.25).abs();
    let q = b * b;
    (b * (6.283_185_3 + q * (-41.341_7 + q * (81.605_25 + q * (-76.705_86 + q * 41.5))))).copysign(x)
}

/// Loudness of a level from 0 to 99 in steps of 0.75 dB. The lowest twenty fall quicker.
pub fn level(x: f32) -> f32 {
    const LOW: [f32; 21] =
        [0.0, 5.0, 9.0, 13.0, 17.0, 20.0, 23.0, 25.0, 27.0, 29.0, 31.0, 33.0, 35.0, 37.0, 39.0, 41.0, 42.0, 43.0, 45.0, 46.0, 48.0];
    let x = x.clamp(0.0, 99.0);
    if x >= 20.0 {
        return 28.0 + x;
    }
    let i = x as usize;
    LOW[i] + (LOW[i + 1] - LOW[i]) * (x - i as f32)
}

/// What the place on the keyboard does to a level.
#[derive(Clone, Copy, Debug)]
pub struct Scaling {
    pub at: f32,
    pub left: f32,
    pub right: f32,
    pub left_curve: usize,
    pub right_curve: usize,
}

pub fn scaling(s: &Scaling, key: f32) -> f32 {
    let far = key - s.at;
    let (depth, curve) = if far >= 0.0 { (s.right, s.right_curve) } else { (s.left, s.left_curve) };
    let steps = far.abs() / 3.0;
    let y = if curve == 0 || curve == 3 {
        steps * depth * 329.0 / 4096.0
    } else {
        // Doubles about every five steps, from the measured curve.
        let bent = if steps < 9.0 { steps } else { 9.0 * ((steps - 9.0) * 0.145).exp() };
        bent.min(250.0) * depth * 329.0 / 32_768.0
    };
    if curve < 2 { -y } else { y }
}

/// How velocity from 0 to 1 moves a level, `sense` 0 to 7. Nothing at about 100 of 127.
pub fn touch(vel: f32, sense: f32) -> f32 {
    let v = (vel * 127.0).max(1.0);
    // The table of the machine is close to a logarithm.
    let y = 254.0 + 58.0 * (v / 127.0).log2() - 239.0;
    (sense * y / 8.0).floor() * 16.0
}

/// One envelope with four rates and four levels.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub rates: [f32; 4],
    pub levels: [f32; 4],
    /// How much quicker high keys are.
    pub quick: f32,
    /// Level of the operator with everything that moves it, in 1/256 of 6 dB.
    pub out: f32,
}

/// Where each of the four parts goes and how quick it is, in doublings and doublings in a second.
#[derive(Clone, Copy, Debug, Default)]
pub struct Way {
    goals: [f32; 4],
    speeds: [f32; 4],
}

impl Set {
    pub fn way(&self) -> Way {
        Way { goals: std::array::from_fn(|k| Env::goal(self, k)), speeds: std::array::from_fn(|k| Env::speed(self.rates[k], self.quick)) }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Env {
    /// Loudness in doublings: 15 is the loudest, 0 is silence.
    pub at: f32,
    pub stage: usize,
    tired: f32,
}

impl Default for Env {
    fn default() -> Self {
        Self { at: 0.0, stage: 3, tired: 0.0 }
    }
}

impl Env {
    pub fn goal(s: &Set, stage: usize) -> f32 {
        // The old machine halves the level of the envelope and drops what is left over.
        (((level(s.levels[stage]) * 0.5).floor() * 64.0 + s.out - 4256.0) / 256.0).max(0.0625)
    }

    /// Doublings in a second.
    pub fn speed(rate: f32, quick: f32) -> f32 {
        let q = ((rate.clamp(0.0, 99.0) * 41.0 / 64.0) as i32 + quick as i32).clamp(0, 63);
        ((4 + (q & 3)) << (q >> 2)) as f32 * 0.010_514
    }

    pub fn on(&mut self, s: &Set, fresh: bool) {
        if fresh {
            self.at = Self::goal(s, 3).min(6.0);
        }
        self.stage = 0;
        self.tired = 0.0;
    }

    pub fn off(&mut self) {
        self.stage = 3;
    }

    pub fn step(&mut self, way: &Way, dt: f32) -> f32 {
        let goal = way.goals[self.stage];
        let speed = way.speeds[self.stage] * dt;
        let done = if self.at < goal {
            // Rises start where one begins to hear them and get slower towards the top.
            self.at = self.at.max(6.7);
            self.at += speed * (17.0 - self.at).floor().max(1.0);
            self.at >= goal
        } else {
            self.at -= speed;
            self.at <= goal
        };
        if done {
            self.at = goal;
            if self.stage < 2 {
                self.stage += 1;
            } else if self.stage == 3 {
                // A sound that never ends by itself still has to end in a plugin.
                self.tired += 2.0 * dt;
            }
        }
        (self.at - self.tired).max(0.0)
    }

    /// Whether anything is still to be heard.
    pub fn sounds(&self) -> bool {
        self.stage < 3 || self.at - self.tired > 1.0
    }
}

/// The same for the pitch: levels from 0 to 99 with 50 in the middle, four octaves each way.
#[derive(Clone, Copy, Debug, Default)]
pub struct PitchEnv {
    at: f32,
    stage: usize,
}

pub fn pitch_level(x: f32) -> f32 {
    let d = x - 50.0;
    let a = d.abs();
    let y = if a <= 35.0 { a } else { 35.0 + 92.0 * ((a - 35.0) / 14.0).powf(1.9) };
    y.min(128.0).copysign(d) / 32.0
}

fn pitch_speed(rate: f32) -> f32 {
    const AT: [f32; 5] = [1.0, 14.0, 41.0, 94.0, 255.0];
    let x = rate.clamp(0.0, 99.0) / 99.0 * 4.0;
    let i = (x as usize).min(3);
    AT[i] * (AT[i + 1] / AT[i]).powf(x - i as f32) / 21.3
}

impl PitchEnv {
    pub fn on(&mut self, levels: &[f32; 4]) {
        self.at = pitch_level(levels[3]);
        self.stage = 0;
    }

    pub fn off(&mut self) {
        self.stage = 3;
    }

    /// Octaves.
    pub fn step(&mut self, rates: &[f32; 4], levels: &[f32; 4], dt: f32) -> f32 {
        let goal = pitch_level(levels[self.stage]);
        let d = goal - self.at;
        let most = pitch_speed(rates[self.stage]) * dt;
        if d.abs() <= most {
            self.at = goal;
            if self.stage < 2 {
                self.stage += 1;
            }
        } else {
            self.at += most.copysign(d);
        }
        self.at
    }
}

/// Held random numbers with soft ways between them.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hiss {
    from: f32,
    to: f32,
    at: f32,
}

impl Hiss {
    #[inline]
    pub fn next(&mut self, d: f32, rng: &mut Rng) -> f32 {
        self.at += (d * 8.0).min(1.0);
        if self.at >= 1.0 {
            self.at -= 1.0;
            self.from = self.to;
            self.to = rng.both();
        }
        self.from + (self.to - self.from) * self.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_places_of_a_table_at_once_are_the_same_as_each() {
        let tables = Tables::new();
        let mut rng = Rng::new(8);
        let mut places: Vec<f32> = (0..3000).map(|k| rng.both() * if k % 2 == 0 { 3.0 } else { 900.0 }).collect();
        places.extend([0.0, 1.0, -1.0, 0.999_999_94, -1e-9, 0.5, 2047.0 / 2048.0]);
        let mut out = vec![0f32; places.len()];
        for kind in 0..WAVES.len() {
            tables.read(kind, &places, &mut out);
            for (t, y) in places.iter().zip(&out) {
                assert_eq!(tables.at(kind, *t), *y, "{} at {t}", WAVES[kind]);
            }
        }
    }
}
