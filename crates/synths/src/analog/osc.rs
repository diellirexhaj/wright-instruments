//! Oscillators as they were built from capacitors: straight slopes, steps and corners. Each step
//! and each corner is put at its exact place between two samples and rounded there, so that even
//! high and synchronised notes stay clean.

use crate::kit::frac;
use crate::kit::over_len as MOST;
use crate::kit::sine;

pub const WAVES: &[&str] = &["Triangle", "Shark", "Saw", "Pulse", "Saw and pulse", "Saw and sub", "Sine"];

/// `2^x`, right to a third of a cent, without a table.
#[inline(always)]
pub fn two(x: f32) -> f32 {
    let x = x.clamp(-30.0, 30.0);
    let i = (x + 64.0) as i32 - 64;
    let f = x - i as f32;
    f32::from_bits(((i + 127) as u32) << 23) * (1.0 + f * (0.694_815_5 + f * (0.226_169_7 + f * 0.079_014_8)))
}

/// Rounds steps and corners with a smooth hill over four samples. Everything comes out two
/// samples late.
#[derive(Clone, Copy, Default)]
pub struct Rounder {
    late: [f32; 2],
    add: [f32; 4],
}

impl Rounder {
    /// A step of `h` that happened `t` samples before the present one.
    #[inline]
    pub fn step(&mut self, h: f32, t: f32) {
        let t2 = t * t;
        let (t3, t4) = (t2 * t, t2 * t2);
        self.add[0] += h * t4 / 24.0;
        self.add[1] += h * (-0.125 * t4 + t3 / 6.0 + 0.25 * t2 + t / 6.0 + 1.0 / 24.0);
        self.add[2] += h * (0.125 * t4 - t3 / 3.0 + 2.0 / 3.0 * t - 0.5);
        self.add[3] -= h * (1.0 - t).powi(4) / 24.0;
    }

    /// A change of the slope by `s` for each sample.
    #[inline]
    fn corner(&mut self, s: f32, t: f32) {
        let near = |y: f32| {
            let y2 = y * y;
            let (y3, y4) = (y2 * y, y2 * y2);
            -y4 * y / 40.0 + y4 / 24.0 + y3 / 12.0 + y2 / 12.0 + y / 24.0 + 1.0 / 120.0
        };
        let u = 1.0 - t;
        self.add[0] += s * t.powi(5) / 120.0;
        self.add[1] += s * near(t);
        self.add[2] += s * near(u);
        self.add[3] += s * u.powi(5) / 120.0;
    }

    #[inline]
    pub fn out(&mut self, y: f32) -> f32 {
        let out = self.late[0] + self.add[0];
        self.late = [self.late[1], y];
        self.add = [self.add[1], self.add[2], self.add[3], 0.0];
        out
    }
}

/// How a wave is put together: parts of a triangle, a saw, a pulse and a square an octave below.
#[derive(Clone, Copy)]
pub struct Shape {
    tri: f32,
    saw: f32,
    pulse: f32,
    sub: f32,
    sine: f32,
}

pub fn shape(kind: usize) -> Shape {
    let s = |tri, saw, pulse, sub, sine| Shape { tri, saw, pulse, sub, sine };
    match kind {
        0 => s(1.2, 0.0, 0.0, 0.0, 0.0),
        1 => s(0.6, 0.55, 0.0, 0.0, 0.0),
        2 => s(0.0, 1.0, 0.0, 0.0, 0.0),
        3 => s(0.0, 0.0, 0.75, 0.0, 0.0),
        4 => s(0.0, 0.62, 0.5, 0.0, 0.0),
        5 => s(0.0, 0.62, 0.0, 0.5, 0.0),
        _ => s(0.0, 0.0, 0.0, 0.0, 1.1),
    }
}

/// The wave without rounding, for pictures and for bending other oscillators.
#[inline]
pub fn plain(s: &Shape, p: f32, w: f32, up: bool) -> f32 {
    let mut y = 0.0;
    if s.tri > 0.0 {
        y += s.tri * if p < w { 2.0 * p / w - 1.0 } else { 1.0 - 2.0 * (p - w) / (1.0 - w) };
    }
    if s.saw > 0.0 {
        y += s.saw * (1.0 - 2.0 * p);
    }
    if s.pulse > 0.0 {
        y += s.pulse * (if p < w { 1.0 } else { -1.0 } - (2.0 * w - 1.0));
    }
    if s.sub > 0.0 {
        y += if up { s.sub } else { -s.sub };
    }
    if s.sine > 0.0 {
        y += s.sine * sine(p);
    }
    y
}

#[derive(Clone, Copy, Default)]
pub struct Osc {
    pub phase: f32,
    up: bool,
    round: Rounder,
    /// The newest value before rounding.
    pub raw: f32,
}

impl Osc {
    pub fn start(&mut self, phase: f32) {
        *self = Self { phase, ..Self::default() };
    }

    /// Goes on by `part` of a sample, which ends `after` samples before the present one. Returns
    /// how long ago it began a new turn, if it did.
    #[inline]
    fn go(&mut self, s: &Shape, d: f32, w: f32, part: f32, after: f32) -> Option<f32> {
        let mut p = self.phase + d * part;
        let mut turn = None;
        // The size of the corners of the triangle.
        let bend = if s.tri > 0.0 { s.tri * d * 2.0 / (w * (1.0 - w)) } else { 0.0 };
        let middle = |round: &mut Rounder, p: f32| {
            let t = (after + (p - w) / d).clamp(0.0, 1.0);
            if s.pulse > 0.0 {
                round.step(-2.0 * s.pulse, t);
            }
            if s.tri > 0.0 {
                round.corner(-bend, t);
            }
        };
        if self.phase < w && p >= w {
            middle(&mut self.round, p);
        }
        if p >= 1.0 {
            p -= 1.0;
            let t = (after + p / d).clamp(0.0, 1.0);
            turn = Some(t);
            self.up = !self.up;
            let sub = if self.up { 2.0 * s.sub } else { -2.0 * s.sub };
            let h = 2.0 * s.saw + 2.0 * s.pulse + sub;
            if h != 0.0 {
                self.round.step(h, t);
            }
            if s.tri > 0.0 {
                self.round.corner(bend, t);
            }
            if p >= w {
                middle(&mut self.round, p);
            }
        }
        self.phase = p;
        turn
    }

    /// One sample. `d` is the part of a turn in a sample, `w` the width, `sync` how long ago
    /// another oscillator pulled this one back to its beginning. Returns the sound and when a
    /// new turn began.
    #[inline]
    pub fn tick(&mut self, s: &Shape, d: f32, w: f32, sync: Option<f32>) -> (f32, Option<f32>) {
        let turn = self.advance(s, d.clamp(1e-7, 0.45), w, sync);
        self.raw = plain(s, self.phase, w, self.up);
        (self.round.out(self.raw), turn)
    }

    /// Moves on by a sample and rounds what happened on the way.
    #[inline]
    fn advance(&mut self, s: &Shape, d: f32, w: f32, sync: Option<f32>) -> Option<f32> {
        match sync {
            None => self.go(s, d, w, 1.0, 0.0),
            Some(t) => {
                self.go(s, d, w, 1.0 - t, t);
                let before = plain(s, self.phase, w, self.up);
                let rising = self.phase < w;
                self.phase = 0.0;
                let h = plain(s, 0.0, w, self.up) - before;
                self.round.step(h, t);
                if s.tri > 0.0 && !rising {
                    self.round.corner(s.tri * d * 2.0 / (w * (1.0 - w)), t);
                }
                self.go(s, d, w, t, 0.0);
                Some(t)
            }
        }
    }

    /// The same as [`Osc::tick`] for a whole slice, but many times quicker: only the few samples
    /// with a step or a corner need more than a simple formula, and the rest goes four at a time.
    /// `d` and `w` give the values for each sample, `out` says how many there are. `raw` gets the
    /// wave before rounding and `turns` when new turns began.
    #[inline(always)]
    pub fn run(
        &mut self,
        s: &Shape,
        d: impl Fn(usize) -> f32,
        w: impl Fn(usize) -> f32,
        sync: Option<&Turns>,
        out: &mut [f32],
        raw: &mut [f32; MOST],
        mut turns: Option<&mut Turns>,
    ) {
        let n = out.len();
        let mut add = [0f32; MOST + 4];
        add[..4].copy_from_slice(&self.round.add);
        let (mut at, mut wide, mut below) = ([0f32; MOST], [0f32; MOST], [0f32; MOST]);
        if let Some(t) = &mut turns {
            t.fill(f32::NAN);
        }
        let edge = s.tri > 0.0 || s.pulse > 0.0;
        if edge || sync.is_some() {
            for (i, x) in wide[..n].iter_mut().enumerate() {
                *x = w(i);
            }
        }
        let mut last = self.phase;
        for i in 0..n {
            let d = d(i).clamp(1e-7, 0.45);
            let w = wide[i];
            let p = last + d;
            let pulled = sync.map_or(f32::NAN, |t| t[i]);
            if p >= 1.0 || (edge && last < w && p >= w) || !pulled.is_nan() {
                self.phase = last;
                self.round.add.copy_from_slice(&add[i..i + 4]);
                let turn = self.advance(s, d, w, Some(pulled).filter(|t| !t.is_nan()));
                add[i..i + 4].copy_from_slice(&self.round.add);
                if let (Some(all), Some(t)) = (&mut turns, turn) {
                    all[i] = t;
                }
                last = self.phase;
            } else {
                last = p;
            }
            at[i] = last;
            if s.sub > 0.0 {
                below[i] = if self.up { s.sub } else { -s.sub };
            }
        }
        self.phase = last;
        let (at, wide, y) = (&at[..n], &wide[..n], &mut raw[..n]);
        y.fill(0.0);
        // The same sums as in `plain`.
        if s.tri > 0.0 {
            for ((y, p), w) in y.iter_mut().zip(at).zip(wide) {
                *y += s.tri * if p < w { 2.0 * p / w - 1.0 } else { 1.0 - 2.0 * (p - w) / (1.0 - w) };
            }
        }
        if s.saw > 0.0 {
            y.iter_mut().zip(at).for_each(|(y, p)| *y += s.saw * (1.0 - 2.0 * p));
        }
        if s.pulse > 0.0 {
            for ((y, p), w) in y.iter_mut().zip(at).zip(wide) {
                *y += s.pulse * (if p < w { 1.0 } else { -1.0 } - (2.0 * w - 1.0));
            }
        }
        if s.sub > 0.0 {
            y.iter_mut().zip(&below).for_each(|(y, b)| *y += b);
        }
        if s.sine > 0.0 {
            y.iter_mut().zip(at).for_each(|(y, p)| *y += s.sine * sine(*p));
        }
        self.raw = y[n - 1];
        let late = std::mem::take(&mut self.round.late);
        for i in 0..n.min(2) {
            out[i] = late[i] + add[i];
        }
        if n >= 2 {
            for ((o, y), a) in out[2..].iter_mut().zip(&y[..n - 2]).zip(&add[2..]) {
                *o = y + a;
            }
        }
        self.round.late = if n >= 2 { [y[n - 2], y[n - 1]] } else { [late[1], y[0]] };
        self.round.add.copy_from_slice(&add[n..n + 4]);
    }
}

/// How long before each sample of a slice a new turn began, NaN where none did.
pub type Turns = [f32; MOST];

/// Picture of a wave over two turns.
pub fn picture(kind: usize, w: f32, t: f32) -> f32 {
    let u = 2.0 * t;
    plain(&shape(kind), frac(u), w, u < 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::Rng;

    #[test]
    fn a_slice_is_the_same_as_single_samples() {
        let mut rng = Rng::new(8);
        for kind in 0..WAVES.len() {
            let s = shape(kind);
            let (mut a, mut b, mut lead) = (Osc::default(), Osc::default(), Osc::default());
            for round in 0..600 {
                let n = 1 + rng.bits() as usize % MOST;
                let (d0, d1) = (0.3 * rng.unit().powi(3), 0.02 * rng.unit());
                let (w0, w1) = (0.04 + 0.9 * rng.unit(), 0.01 * rng.both());
                let (d, w) = (|i: usize| d0 + d1 * i as f32 / 64.0, |i: usize| w0 + w1 * i as f32 / 64.0);
                let (mut skip, mut raw, mut turns, mut pull) = ([0f32; MOST], [0f32; MOST], [0f32; MOST], [0f32; MOST]);
                lead.run(&s, |_| 0.013, |_| 0.5, None, &mut skip[..n], &mut raw, Some(&mut pull));
                let sync = (round % 3 == 0).then_some(&pull);
                let mut out = [0f32; MOST];
                a.run(&s, d, w, sync, &mut out[..n], &mut raw, Some(&mut turns));
                for i in 0..n {
                    let (y, turn) = b.tick(&s, d(i), w(i), sync.map(|t| t[i]).filter(|t| !t.is_nan()));
                    assert_eq!((y, b.raw), (out[i], raw[i]), "{} round {round}, sample {i}", WAVES[kind]);
                    assert_eq!(turn, Some(turns[i]).filter(|t| !t.is_nan()));
                }
            }
        }
    }
}
