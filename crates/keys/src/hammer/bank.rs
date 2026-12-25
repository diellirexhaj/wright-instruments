//! The partials of the strings: sums of fading sines, sixteen at a time.
//!
//! A mode is a pair of numbers that turns in a circle and shrinks. Only one of the two is heard,
//! so within a slice each sample is calculated from the ones before it, which takes a quarter of
//! the work. The pair itself is carried from slice to slice, so nothing drifts.

use wright_core::SLICE;

pub const WIDE: usize = 16;
/// Lanes in which the sound of the modes is collected.
pub const HALF: usize = WIDE / 2;
type Row = [f32; WIDE];

/// The sum of some modes: lane `i` holds all modes whose number is `i` more than a multiple of
/// [`HALF`].
#[repr(C, align(32))]
#[derive(Clone, Copy)]
pub struct Sum(pub [[f32; HALF]; SLICE]);

impl Sum {
    pub const NOTHING: Self = Self([[0.0; HALF]; SLICE]);

    /// All lanes together.
    pub fn total(&self, n: usize) -> [f32; SLICE] {
        let mut out = [0f32; SLICE];
        for (out, x) in out[..n].iter_mut().zip(&self.0) {
            let half: [f32; HALF / 2] = std::array::from_fn(|i| x[i] + x[i + HALF / 2]);
            *out = (half[0] + half[1]) + (half[2] + half[3]);
        }
        out
    }
}

#[repr(C, align(32))]
#[derive(Clone, Copy)]
struct Block {
    x: Row,
    y: Row,
    /// Turns per sample, what is left after a sample, and what the damper leaves of that.
    turn: Row,
    loss: Row,
    damp: Row,
    drive: Row,
    /// Everything below follows from these: one step, and a whole slice of steps.
    cos: Row,
    sin: Row,
    cos_far: Row,
    sin_far: Row,
    /// `y[t + 2] = ahead * y[t] - back * y[t - 2]`.
    ahead: Row,
    back: Row,
    /// The same from one sample to the next, written so that low tones stay exact.
    pull: Row,
    keep: Row,
    mend: Row,
    less: Row,
    over: Row,
    push: Row,
    awake: bool,
    stale: bool,
}

const REST: Block = Block {
    x: [0.0; WIDE],
    y: [0.0; WIDE],
    turn: [0.0; WIDE],
    loss: [0.0; WIDE],
    damp: [1.0; WIDE],
    drive: [0.0; WIDE],
    cos: [0.0; WIDE],
    sin: [0.0; WIDE],
    cos_far: [0.0; WIDE],
    sin_far: [0.0; WIDE],
    ahead: [0.0; WIDE],
    back: [0.0; WIDE],
    pull: [0.0; WIDE],
    keep: [0.0; WIDE],
    mend: [0.0; WIDE],
    less: [0.0; WIDE],
    over: [0.0; WIDE],
    push: [0.0; WIDE],
    awake: false,
    stale: true,
};

/// Sine and cosine for 0 to half a turn, without a call for each of them.
#[inline(always)]
fn circle(turn: f32) -> (f64, f64) {
    let a = std::f64::consts::TAU * turn as f64 * 0.25;
    let q = a * a;
    let mut s = a * (1.0 + q * (-1.0 / 6.0 + q * (1.0 / 120.0 + q * (-1.0 / 5040.0 + q * (1.0 / 362_880.0 - q / 39_916_800.0)))));
    let mut c =
        1.0 + q * (-0.5 + q * (1.0 / 24.0 + q * (-1.0 / 720.0 + q * (1.0 / 40_320.0 + q * (-1.0 / 3_628_800.0 + q / 479_001_600.0)))));
    for _ in 0..2 {
        (s, c) = (2.0 * s * c, 1.0 - 2.0 * s * s);
    }
    (s, c)
}

impl Block {
    fn settle(&mut self) {
        self.stale = false;
        for i in 0..WIDE {
            let (s, c) = circle(self.turn[i]);
            self.cos[i] = c as f32 * self.loss[i] * self.damp[i];
            self.sin[i] = s as f32 * self.loss[i] * self.damp[i];
        }
        for i in 0..WIDE {
            // From the rounded numbers, so that both ways to calculate turn exactly alike.
            let (c, s) = (self.cos[i] as f64, self.sin[i] as f64);
            let keep = c * c + s * s;
            self.keep[i] = keep as f32;
            self.pull[i] = ((1.0 - c) * (1.0 - c) + s * s) as f32;
            self.less[i] = (c - 1.0) as f32;
            self.mend[i] = (0.5 * (keep - self.keep[i] as f64)) as f32;
            self.push[i] = (s * self.drive[i] as f64) as f32;
            self.ahead[i] = (2.0 * (c * c - s * s)) as f32;
            self.back[i] = (keep * keep) as f32;
            let (mut p, mut q) = (c, s);
            for _ in 0..SLICE.ilog2() {
                (p, q) = (p * p - q * q, 2.0 * p * q);
            }
            (self.cos_far[i], self.sin_far[i]) = (p as f32, q as f32);
        }
        for i in 0..WIDE {
            self.over[i] = if self.sin[i] != 0.0 { 1.0 / self.sin[i] } else { 0.0 };
        }
    }

    /// A whole slice without a push.
    fn ring(&mut self, out: &mut Sum) {
        for h in [0, HALF] {
            let half = |a: &Row| -> [f32; HALF] { std::array::from_fn(|i| a[h + i]) };
            let (c, s, x, y) = (half(&self.cos), half(&self.sin), half(&self.x), half(&self.y));
            let (ahead, back) = (half(&self.ahead), half(&self.back));
            let (mut p0, mut p1, mut q0, mut q1) = ([0f32; HALF], [0f32; HALF], [0f32; HALF], [0f32; HALF]);
            for i in 0..HALF {
                p0[i] = s[i] * x[i] + c[i] * y[i];
                let x1 = c[i] * x[i] - s[i] * y[i];
                p1[i] = s[i] * x1 + c[i] * p0[i];
                let x2 = c[i] * x1 - s[i] * p0[i];
                q0[i] = s[i] * x2 + c[i] * p1[i];
                let x3 = c[i] * x2 - s[i] * p1[i];
                q1[i] = s[i] * x3 + c[i] * q0[i];
            }
            let mut rows = out.0.as_chunks_mut::<2>().0.iter_mut();
            if let Some([a, b]) = rows.next() {
                for i in 0..HALF {
                    a[i] += p0[i];
                    b[i] += p1[i];
                }
            }
            for [a, b] in rows {
                for i in 0..HALF {
                    a[i] += q0[i];
                    b[i] += q1[i];
                    let next = ahead[i] * q0[i] - back[i] * p0[i];
                    p0[i] = q0[i];
                    q0[i] = next;
                    let next = ahead[i] * q1[i] - back[i] * p1[i];
                    p1[i] = q1[i];
                    q1[i] = next;
                }
            }
        }
        for i in 0..WIDE {
            let (x, y) = (self.x[i], self.y[i]);
            self.x[i] = self.cos_far[i] * x - self.sin_far[i] * y;
            self.y[i] = self.sin_far[i] * x + self.cos_far[i] * y;
        }
    }

    /// Any number of samples, pushed by `input` if there is one.
    fn step(&mut self, input: Option<&[f32]>, out: &mut [[f32; HALF]]) {
        let n = out.len();
        let (mut y, mut v) = (self.y, [0f32; WIDE]);
        let (keep, pull, push) = (self.keep, self.pull, self.push);
        for i in 0..WIDE {
            v[i] = self.sin[i] * self.x[i] + self.less[i] * y[i];
        }
        let add = |out: &mut [f32; HALF], y: &Row| {
            for i in 0..HALF {
                out[i] += y[i] + y[i + HALF];
            }
        };
        if let Some(input) = input {
            for (out, f) in out.iter_mut().zip(input) {
                for i in 0..WIDE {
                    y[i] += v[i];
                    v[i] = (keep[i] * v[i] + push[i] * f) - pull[i] * y[i];
                }
                add(out, &y);
            }
        } else {
            for out in out.iter_mut() {
                for i in 0..WIDE {
                    y[i] += v[i];
                    v[i] = keep[i] * v[i] - pull[i] * y[i];
                }
                add(out, &y);
            }
        }
        for i in 0..WIDE {
            // What rounding has taken from `keep` would change the decay of long notes.
            let mend = n as f32 * self.mend[i];
            let x = (v[i] - self.less[i] * y[i]) * self.over[i];
            self.x[i] = x + x * mend;
            self.y[i] = y[i] + y[i] * mend;
        }
    }
}

#[derive(Clone)]
pub struct Bank {
    blocks: Vec<Block>,
    rate: f32,
}

impl Bank {
    /// Makes room for `modes`; nothing is allocated afterwards.
    pub fn new(modes: usize, rate: f32) -> Self {
        Self { blocks: vec![REST; modes.div_ceil(WIDE)], rate }
    }

    /// Describes mode `i` without touching its movement: `t60` is the time in which it loses 60 dB.
    /// What is too high to be heard is silent.
    pub fn set(&mut self, i: usize, freq: f32, t60: f32, drive: f32) {
        let audible = freq > 1.0 && freq < self.rate * 0.47;
        let (b, k) = (&mut self.blocks[i / WIDE], i % WIDE);
        b.turn[k] = if audible { freq / self.rate } else { 0.0 };
        b.loss[k] = if audible { (-6.907_755 / (t60.max(1e-4) * self.rate)).exp() } else { 0.0 };
        b.drive[k] = if audible { drive } else { 0.0 };
        b.stale = true;
    }

    /// Silences all modes from `i` to the end of its block.
    pub fn mute_rest(&mut self, i: usize) {
        for j in i..i.next_multiple_of(WIDE).min(self.blocks.len() * WIDE) {
            self.set(j, 0.0, 1.0, 0.0);
        }
    }

    /// Changes only the pitch.
    pub fn tune(&mut self, i: usize, freq: f32) {
        let audible = freq > 1.0 && freq < self.rate * 0.47;
        let (b, k) = (&mut self.blocks[i / WIDE], i % WIDE);
        // A mode that was too high once stays silent until the next stroke describes it anew.
        b.turn[k] = if audible { freq / self.rate } else { 0.0 };
        if !audible {
            b.loss[k] = 0.0;
        }
        b.stale = true;
    }

    /// Makes what mode `i` is doing louder or softer.
    pub fn scale(&mut self, i: usize, by: f32) {
        let (b, k) = (&mut self.blocks[i / WIDE], i % WIDE);
        b.x[k] *= by;
        b.y[k] *= by;
    }

    /// Lets a damper press on the modes: `t60(i)` is the decay it would cause alone.
    pub fn damp(&mut self, blocks: std::ops::Range<usize>, mut t60: impl FnMut(usize) -> f32) {
        // Neighbours often have the same damper.
        let mut last = (f32::NAN, 1.0);
        for (n, b) in self.blocks[blocks.clone()].iter_mut().enumerate() {
            for k in 0..WIDE {
                let t = t60((blocks.start + n) * WIDE + k);
                if t != last.0 {
                    last = (t, (-6.907_755 / (t.max(1e-4) * self.rate)).exp());
                }
                b.damp[k] = last.1;
            }
            b.stale = true;
        }
    }

    pub fn undamp(&mut self) {
        for b in &mut self.blocks {
            b.damp = [1.0; WIDE];
            b.stale = true;
        }
    }

    /// Sets a mode moving at once, as a pluck does.
    pub fn kick(&mut self, i: usize, amount: f32) {
        let (b, k) = (&mut self.blocks[i / WIDE], i % WIDE);
        if b.loss[k] > 0.0 {
            b.y[k] += amount * b.drive[k].signum();
        }
        b.awake = true;
    }

    /// Stops the sound but keeps the modes.
    pub fn silence(&mut self) {
        for b in &mut self.blocks {
            b.x = [0.0; WIDE];
            b.y = [0.0; WIDE];
            b.awake = false;
        }
    }

    pub fn is_quiet(&self) -> bool {
        self.blocks.iter().all(|b| !b.awake)
    }

    /// Adds the next `n` samples of some blocks to `out`. `weight` says how loud a mode of size 1
    /// is heard: those that nobody hears any more fall asleep. Returns whether there was sound.
    pub fn process(&mut self, blocks: std::ops::Range<usize>, input: Option<&[f32]>, weight: f32, out: &mut Sum, n: usize) -> bool {
        let mut any = false;
        for b in &mut self.blocks[blocks] {
            if input.is_none() && !b.awake {
                continue;
            }
            any = true;
            if b.stale {
                b.settle();
            }
            if n == SLICE && input.is_none() {
                b.ring(out);
            } else {
                b.step(input, &mut out.0[..n]);
            }
            let mut size = [0f32; WIDE];
            for i in 0..WIDE {
                size[i] = b.x[i] * b.x[i] + b.y[i] * b.y[i];
            }
            // -120 dB below full scale: nobody hears it, and it must not become a denormal.
            b.awake = size.iter().fold(0f32, |a, x| a.max(*x)) * weight > 1e-12;
            if !b.awake {
                b.x = [0.0; WIDE];
                b.y = [0.0; WIDE];
            }
        }
        any
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::modal::{Modal, Mode};

    /// The bank against the one of `wright_dsp`, which turns the pair in every sample.
    #[test]
    fn it_sounds_like_the_plain_way() {
        for rate in [44_100.0, 48_000.0, 192_000.0] {
            let count = 40;
            let (mut fast, mut plain) = (Bank::new(count, rate), Modal::new(count, rate));
            let mode =
                |i: usize| (27.5 * (1.0 + i as f32 * 1.7).powf(1.3), 6.0 / (1.0 + 0.1 * i as f32), if i % 2 == 0 { 1.0 } else { -0.6 });
            for i in 0..count {
                let (freq, t60, drive) = mode(i);
                fast.set(i, freq, t60, drive);
                plain.set(i, Mode { freq, t60, drive, left: 1.0, right: 1.0 });
                fast.kick(i, 0.1);
                plain.kick(i, 0.1);
            }
            fast.mute_rest(count);
            let (mut sound, mut off) = (0f64, 0f64);
            for round in 0..3000 {
                // Pushes come and go, slices have any length, and once a damper falls.
                let n = if round % 7 == 3 { 1 + round % SLICE } else { SLICE };
                let push: Vec<f32> = (0..n).map(|i| 0.01 * (i as f32 * 0.3 + round as f32).sin()).collect();
                let input = (round % 400 < 20).then_some(&push[..]);
                if round == 1500 {
                    fast.damp(0..count.div_ceil(WIDE), |i| 0.4 + 0.01 * i as f32);
                    plain.damp(|i| 0.4 + 0.01 * i as f32);
                }
                let mut sum = Sum::NOTHING;
                fast.process(0..count.div_ceil(WIDE), input, 2.0, &mut sum, n);
                let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
                plain.process(input, &mut l[..n], &mut r[..n]);
                for (a, b) in sum.total(n)[..n].iter().zip(&l) {
                    sound += (*b as f64).powi(2);
                    off += ((a - b) as f64).powi(2);
                }
            }
            let off = 10.0 * (off / sound).log10();
            assert!(off < -70.0, "{off} dB at {rate} Hz");
        }
    }

    #[test]
    fn a_quarter_circle_is_exact() {
        for k in 0..=1000 {
            let t = k as f32 * 0.000_47;
            let w = std::f64::consts::TAU * t as f64;
            let (s, c) = circle(t);
            assert!((s - w.sin()).abs() < 2e-9 && (c - w.cos()).abs() < 2e-9, "{t}: {s} {c}");
        }
    }
}
