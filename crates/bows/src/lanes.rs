//! Several players at once. Every number becomes a row with one place for each player, and the
//! compiler turns the sums over a row into a few instructions for all of them.

use crate::player::{both, whole};
use wright_dsp::Rng;

/// The smaller of two numbers. `f32::min` also has to care for what is no number.
#[inline(always)]
pub fn less(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

#[inline(always)]
pub fn more(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// Two to the power of `x`, right to about one part in ten million and several times as fast as the
/// one in the library. Not for pitch: there even that adds up from round to round.
#[inline(always)]
pub fn two_to(x: f32) -> f32 {
    let x = less(more(x, -120.0), 120.0);
    let i = whole(x);
    let f = x - i;
    let y = 1.0
        + f * (std::f32::consts::LN_2
            + f * (0.240_226_5
                + f * (0.055_504_11 + f * (0.009_618_129 + f * (0.001_333_355_8 + f * (0.000_154_035_3 + f * 0.000_015_252_7))))));
    f32::from_bits(y.to_bits().wrapping_add(((i as i32) << 23) as u32))
}

/// Decibels to a factor.
#[inline(always)]
pub fn loud(db: f32) -> f32 {
    two_to(db * 0.166_096_4)
}

/// `(to / from).powf(part)` times `from`, quick when the two are close to each other.
#[inline]
pub fn nearer(from: f32, to: f32, part: f32) -> f32 {
    let u = to / from - 1.0;
    if u.abs() < 0.03 {
        let y = part * u * (1.0 - u * (0.5 - u * (1.0 / 3.0 - u * (0.25 - u * 0.2))));
        from + from * (y * (1.0 + y * (0.5 + y * (1.0 / 6.0 + y * (1.0 / 24.0)))))
    } else {
        from * (1.0 + u).powf(part)
    }
}

/// A row from the numbers of the players; empty places get zeros.
#[inline(always)]
pub fn each<P, const W: usize>(players: &[Option<&mut P>], f: impl Fn(&P) -> f32) -> [f32; W] {
    std::array::from_fn(|k| players.get(k).and_then(Option::as_ref).map_or(0.0, |p| f(p)))
}

#[inline(always)]
pub fn sines<const W: usize>(turns: &[f32; W]) -> [f32; W] {
    let mut out = [0f32; W];
    for k in 0..W {
        out[k] = both(turns[k]).0;
    }
    out
}

/// One random number from -1 to 1 for each player, from a source of their own.
#[inline(always)]
pub fn noises<const W: usize>(rng: &mut [Rng; W]) -> [f32; W] {
    let mut out = [0f32; W];
    for k in 0..W {
        out[k] = rng[k].both();
    }
    out
}

/// What has faded so far that the processor would become slow is set to zero, once in a slice, and
/// so is what is no number.
#[inline(always)]
pub fn quiet(x: f32) -> f32 {
    if x.abs() >= 1e-18 && x.abs() < f32::INFINITY { x } else { 0.0 }
}

/// The numbers of a resonance, the same as in `wright_dsp::svf`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Tuned {
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl Tuned {
    pub fn q(freq: f32, q: f32, rate: f32) -> Self {
        let k = 1.0 / q.max(0.05);
        let g = (std::f32::consts::PI * (freq / rate).clamp(0.0001, 0.49)).tan();
        let a1 = 1.0 / (1.0 + g * (g + k));
        Self { k, a1, a2: g * a1, a3: g * g * a1 }
    }
}

/// What a resonance is doing.
pub type Moves = [f32; 2];

/// A resonance of each player.
pub struct Bells<const W: usize> {
    k: [f32; W],
    a1: [f32; W],
    a2: [f32; W],
    a3: [f32; W],
    a: [f32; W],
    b: [f32; W],
}

impl<const W: usize> Bells<W> {
    #[inline(always)]
    pub fn new<P>(players: &[Option<&mut P>], tune: impl Fn(&P) -> &Tuned, moves: impl Fn(&P) -> &Moves) -> Self {
        Self {
            k: each(players, |p| tune(p).k),
            a1: each(players, |p| tune(p).a1),
            a2: each(players, |p| tune(p).a2),
            a3: each(players, |p| tune(p).a3),
            a: each(players, |p| moves(p)[0]),
            b: each(players, |p| moves(p)[1]),
        }
    }

    /// The low and the middle part of `x`.
    #[inline(always)]
    pub fn tick(&mut self, x: &[f32; W]) -> ([f32; W], [f32; W]) {
        let (mut low, mut band) = ([0f32; W], [0f32; W]);
        for k in 0..W {
            let v3 = x[k] - self.b[k];
            let v1 = self.a1[k] * self.a[k] + self.a2[k] * v3;
            let v2 = self.b[k] + self.a2[k] * self.a[k] + self.a3[k] * v3;
            self.a[k] = 2.0 * v1 - self.a[k];
            self.b[k] = 2.0 * v2 - self.b[k];
            low[k] = v2;
            band[k] = v1 * self.k[k];
        }
        (low, band)
    }

    /// The same for some of the players only; for the others time stands still.
    #[inline(always)]
    pub fn band_of(&mut self, x: &[f32; W], on: &[bool; W]) -> [f32; W] {
        let (a, b) = (self.a, self.b);
        let (_, mut band) = self.tick(x);
        for k in 0..W {
            self.a[k] = if on[k] { self.a[k] } else { a[k] };
            self.b[k] = if on[k] { self.b[k] } else { b[k] };
            band[k] = if on[k] { band[k] } else { 0.0 };
        }
        band
    }

    #[inline(always)]
    pub fn moves(&self, k: usize) -> Moves {
        [quiet(self.a[k]), quiet(self.b[k])]
    }
}

/// A one-pole filter of each player.
pub struct Poles<const W: usize> {
    pub y: [f32; W],
    pub k: [f32; W],
}

impl<const W: usize> Poles<W> {
    #[inline(always)]
    pub fn low(&mut self, x: &[f32; W]) -> [f32; W] {
        for k in 0..W {
            self.y[k] += (x[k] - self.y[k]) * self.k[k];
        }
        self.y
    }

    #[inline(always)]
    pub fn high(&mut self, x: &[f32; W]) -> [f32; W] {
        let mut out = [0f32; W];
        for k in 0..W {
            self.y[k] += (x[k] - self.y[k]) * self.k[k];
            out[k] = x[k] - self.y[k];
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_powers_are_right() {
        for k in -4000..4000 {
            let x = k as f32 * 0.013;
            assert!((two_to(x) / x.exp2() - 1.0).abs() < 6e-7, "{x}");
        }
        for (from, to, part) in [(500.0, 510.0, 0.03), (500.0, 488.0, 1.0), (1500.0, 2400.0, 0.2), (700.0, 700.0, 0.4)] {
            assert!((nearer(from, to, part) / (from * (to / from as f32).powf(part)) - 1.0).abs() < 4e-7, "{from} {to} {part}");
        }
    }
}
