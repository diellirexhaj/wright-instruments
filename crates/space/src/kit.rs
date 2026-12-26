//! Parts that the plugins of this crate share: delay lines that work on whole slices, smearing,
//! and things that follow the loudness.

use std::sync::LazyLock;
use wright_core::{Preset, SLICE};
use wright_dsp::store::{Long, Reach};
use wright_dsp::{db, glide, to_db};

const TAPS: usize = 8;
const PHASES: usize = 64;
/// The start of the ring is written behind its end too, so that short reads never wrap.
const SPARE: usize = 64;

/// Windowed sinc for reading between samples. Straight or cubic lines lose treble, and in a loop
/// that loss adds up with every round.
static BETWEEN: LazyLock<Vec<[f32; TAPS]>> = LazyLock::new(|| {
    (0..=PHASES)
        .map(|p| {
            let f = p as f64 / PHASES as f64;
            let mut row = [0f64; TAPS];
            for (k, c) in row.iter_mut().enumerate() {
                let x = k as f64 - 3.0 - f;
                let sinc = if x.abs() < 1e-9 { 1.0 } else { (std::f64::consts::PI * x).sin() / (std::f64::consts::PI * x) };
                let w = (x / 4.3 * std::f64::consts::FRAC_PI_2).cos().max(0.0);
                *c = sinc * w.powf(1.35);
            }
            let sum: f64 = row.iter().sum();
            row.map(|c| (c / sum) as f32)
        })
        .collect()
});

/// A delay line for slices. Reading comes before writing: `delay` counts from the sample that is
/// written next.
#[derive(Clone, Debug)]
pub struct Ring {
    data: Vec<f32>,
    mask: usize,
    at: usize,
    table: &'static [[f32; TAPS]],
}

impl Ring {
    pub fn new(samples: usize) -> Self {
        let size = (samples + 2 * SPARE).next_power_of_two();
        Self { data: vec![0.0; size + SPARE], mask: size - 1, at: 0, table: &BETWEEN }
    }

    pub fn longest(&self) -> usize {
        self.mask - SPARE
    }

    pub fn clear(&mut self) {
        self.data.fill(0.0);
    }

    #[inline]
    pub fn push(&mut self, x: &[f32]) {
        let size = self.mask + 1;
        for v in x {
            let v = if v.abs() < 1e-18 { 0.0 } else { *v };
            self.data[self.at] = v;
            if self.at < SPARE {
                self.data[self.at + size] = v;
            }
            self.at = (self.at + 1) & self.mask;
        }
    }

    /// Whole samples; `delay` is at least the length of `out`.
    #[inline]
    pub fn read(&self, delay: usize, out: &mut [f32]) {
        let from = self.at.wrapping_sub(delay) & self.mask;
        out.copy_from_slice(&self.data[from..from + out.len()]);
    }

    /// Adds what was heard `delay` samples ago. The slice that was just written counts too, so
    /// `delay` starts at 0 and is measured from its first sample.
    #[inline]
    pub fn add_after(&self, delay: usize, gain: f32, out: &mut [f32]) {
        let from = self.at.wrapping_sub(delay + out.len()) & self.mask;
        for (o, x) in out.iter_mut().zip(&self.data[from..]) {
            *o += x * gain;
        }
    }

    /// The same without adding.
    #[inline]
    pub fn read_after(&self, delay: usize, out: &mut [f32]) {
        self.read(delay + out.len(), out);
    }

    /// A single place between two samples, `delay` at least 4.
    #[inline]
    pub fn point(&self, delay: f32) -> f32 {
        let d = delay.clamp(5.0, self.longest() as f32);
        let whole = d.ceil();
        let f = (whole - d) * PHASES as f32;
        let p = (f as usize).min(PHASES - 1);
        let t = f - p as f32;
        let from = self.at.wrapping_sub(whole as usize + 3) & self.mask;
        let x: &[f32; TAPS] = self.data[from..from + TAPS].as_array().unwrap_or(&[0.0; TAPS]);
        let (a, b) = (&self.table[p], &self.table[p + 1]);
        let mut sum = [0f32; 4];
        for k in 0..4 {
            sum[k] = x[k] * (a[k] + (b[k] - a[k]) * t) + x[k + 4] * (a[k + 4] + (b[k + 4] - a[k + 4]) * t);
        }
        sum[0] + sum[1] + sum[2] + sum[3]
    }

    /// A delay that moves evenly from one length to another during the slice. Both are at least
    /// the length of `out` plus 5.
    #[inline]
    pub fn bend(&self, from: f32, to: f32, out: &mut [f32]) {
        let n = out.len();
        if from == to && from.fract() == 0.0 {
            self.read(from as usize, out);
            return;
        }
        let step = (to - from) / n as f32;
        for (i, o) in out.iter_mut().enumerate() {
            *o = self.point(from + step * (i + 1) as f32 - i as f32);
        }
    }
}

impl Long for Ring {
    const SPARE: usize = 2 * SPARE;

    fn with(samples: usize) -> Self {
        Self::new(samples)
    }

    fn follow(&mut self, old: &Self) {
        let (from, room) = (old.mask + 1, self.mask + 1);
        let mut left = from.min(room);
        while left > 0 {
            let (i, j) = (old.at.wrapping_sub(left) & old.mask, self.at.wrapping_sub(left) & self.mask);
            let n = left.min(from - i).min(room - j);
            self.data[j..j + n].copy_from_slice(&old.data[i..i + n]);
            left -= n;
        }
        if room > from {
            // Where the old one ends there is silence now, so its oldest samples come up slowly.
            let fade = (from / 8).min(512);
            for k in 0..fade {
                let j = self.at.wrapping_sub(from - k) & self.mask;
                self.data[j] *= k as f32 / fade as f32;
            }
        }
        self.data.copy_within(..SPARE, room);
    }

    fn clear(&mut self) {
        Ring::clear(self);
    }
}

/// A length that follows its goal without jumps.
#[derive(Clone, Copy, Debug)]
pub struct Slide {
    pub now: f32,
    pub goal: f32,
}

impl Slide {
    pub fn new(x: f32) -> Self {
        Self { now: x, goal: x }
    }

    /// Start and end for the next `n` samples. `speed` is samples per sample.
    #[inline]
    pub fn step(&mut self, n: usize, speed: f32) -> (f32, f32) {
        let from = self.now;
        let most = speed * n as f32;
        self.now += (self.goal - self.now).clamp(-most, most);
        if (self.now - self.goal).abs() < 1e-3 {
            self.now = self.goal;
        }
        (from, self.now)
    }
}

/// An all-pass that smears without colouring, for slices. It takes memory for the length that it
/// has now.
pub struct Blur {
    ring: Reach<Ring>,
    pub len: Slide,
}

impl Blur {
    pub fn new(longest: usize) -> Self {
        Self { ring: Reach::new(longest + 64), len: Slide::new(longest as f32) }
    }

    pub fn clear(&mut self) {
        self.ring.clear();
    }

    /// It is not used in this slice.
    #[inline]
    pub fn rest(&mut self) {
        self.ring.rest();
    }

    /// Nothing comes in now, but it may at any moment, and then it will be so long.
    #[inline]
    pub fn keep(&mut self, len: f32) {
        self.ring.need(len as usize + 3 * SLICE);
    }

    /// `sway` moves the length: its value at the start and at the end of the slice.
    #[inline]
    pub fn run(&mut self, x: &mut [f32], g: f32, sway: (f32, f32)) {
        let n = x.len();
        let low = n as f32 + 6.0;
        let far = self.len.now.max(self.len.goal) + sway.0.max(sway.1);
        let (a, b) = self.len.step(n, 0.1);
        let Some(ring) = self.ring.need(far as usize + 3 * SLICE) else {
            // The same as with an empty one.
            x.iter_mut().for_each(|x| *x *= g);
            return;
        };
        let mut old = [0f32; SLICE];
        ring.bend((a + sway.0).max(low), (b + sway.1).max(low), &mut old[..n]);
        let mut new = [0f32; SLICE];
        for i in 0..n {
            new[i] = x[i] - g * old[i];
            x[i] = old[i] + g * new[i];
        }
        ring.push(&new[..n]);
    }
}

/// Turns something down while something else is loud.
#[derive(Clone, Copy, Debug, Default)]
pub struct Duck {
    level: f32,
    gain: f32,
}

impl Duck {
    /// Gain in dB for this slice, zero or less. `depth` is the most it takes away.
    pub fn step(&mut self, l: &[f32], r: &[f32], depth: f32, threshold: f32, release: f32, rate: f32) -> f32 {
        let n = l.len();
        let peak = l.iter().chain(r).fold(0f32, |a, x| a.max(x.abs()));
        let per = rate / n.max(1) as f32;
        self.level += (peak - self.level) * if peak > self.level { glide(0.002, per) } else { glide(0.03, per) };
        let over = ((to_db(self.level) - threshold) / 18.0).clamp(0.0, 1.0);
        let goal = -depth * over;
        self.gain += (goal - self.gain) * if goal < self.gain { glide(0.008, per) } else { glide(release.max(0.01), per) };
        self.gain
    }

    pub fn gain(&self) -> f32 {
        db(self.gain)
    }
}

/// Smooth chance: moves from one random value to the next.
#[derive(Clone, Copy, Debug)]
pub struct Drift {
    from: f32,
    to: f32,
    t: f32,
    rng: wright_dsp::Rng,
}

impl Drift {
    pub fn new(seed: u32) -> Self {
        let mut rng = wright_dsp::Rng::new(seed);
        Self { from: rng.both(), to: rng.both(), t: rng.unit(), rng }
    }

    /// `steps` is how many new values are reached in this moment (a small number).
    #[inline]
    pub fn step(&mut self, steps: f32) -> f32 {
        self.t += steps;
        if self.t >= 1.0 {
            self.t = self.t.fract();
            self.from = self.to;
            self.to = self.rng.both();
        }
        let s = self.t * self.t * (3.0 - 2.0 * self.t);
        self.from + (self.to - self.from) * s
    }
}

/// How a digital machine stores a number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Code {
    /// Even steps of so many bits.
    Even(f32),
    /// Steps that grow with the level.
    Log(f32),
    /// Few digits and a range that follows the level.
    Range(f32),
    /// Only up or down, one bit at a time.
    Delta,
    None,
}

/// A clock that holds each value and a code that rounds it.
#[derive(Clone, Copy, Debug)]
pub struct Convert {
    held: [f32; 2],
    phase: f32,
    /// Value, step and the last bits of the one-bit machine.
    delta: [(f32, f32, u8); 2],
    rng: wright_dsp::Rng,
    late: f32,
}

impl Default for Convert {
    fn default() -> Self {
        Self { held: [0.0; 2], phase: 0.0, delta: [(0.0, 0.01, 0); 2], rng: wright_dsp::Rng::new(91), late: 0.0 }
    }
}

impl Convert {
    fn round(&mut self, code: Code, ear: usize, x: f32) -> f32 {
        match code {
            Code::None => x,
            Code::Even(bits) => {
                let k = (bits - 1.0).exp2();
                (x * k).round() / k
            }
            Code::Log(bits) => {
                let k = (bits - 1.0).exp2();
                let u = (1.0 + 255.0 * x.abs().min(1.0)).ln() / 256f32.ln();
                (256f32.powf((u * k).round() / k) - 1.0) / 255.0 * x.signum()
            }
            Code::Range(bits) => {
                let range = [1.0f32, 0.25, 0.0625, 0.015_625].into_iter().rfind(|s| x.abs() < *s).unwrap_or(1.0);
                let k = (bits - 1.0).exp2() / range;
                (x * k).round() / k
            }
            Code::Delta => {
                let (value, size, bits) = &mut self.delta[ear];
                let up = x > *value;
                *bits = (*bits << 1 | up as u8) & 7;
                *size = if *bits == 0 || *bits == 7 { *size * 1.5 + 0.0002 } else { *size * 0.93 }.clamp(0.0004, 0.22);
                *value = *value * 0.9995 + if up { *size } else { -*size };
                *value
            }
        }
    }

    /// `clock` in Hz, 0 for every sample. `shaky` lets the clock tremble, up to 1.
    pub fn run(&mut self, clock: f32, code: Code, shaky: f32, l: &mut [f32], r: &mut [f32], rate: f32) {
        let step = if clock > 0.0 { (clock / rate).min(1.0) } else { 1.0 };
        for (x, y) in l.iter_mut().zip(r.iter_mut()) {
            self.phase += step;
            if self.phase >= 1.0 + self.late {
                self.phase = (self.phase - 1.0).min(1.0);
                self.late = if shaky > 0.0 { 0.9 * shaky * self.rng.both() } else { 0.0 };
                self.held = [self.round(code, 0, *x), self.round(code, 1, *y)];
            }
            [*x, *y] = self.held;
        }
    }
}

/// Keeps the loudness of something that was bent: compares the energy before and after.
#[derive(Clone, Copy, Debug)]
pub struct Match {
    before: f32,
    after: f32,
    gain: f32,
    /// Slices since the sound began.
    heard: f32,
}

impl Default for Match {
    fn default() -> Self {
        Self { before: 0.0, after: 0.0, gain: 1.0, heard: 0.0 }
    }
}

impl Match {
    /// Gains at the start and the end of this slice. `guess` is used until something was heard.
    pub fn step(&mut self, before: f32, after: f32, guess: f32, n: usize, rate: f32) -> (f32, f32) {
        if self.before < 1e-7 {
            self.heard = 0.0;
        }
        if before > 1e-7 || self.heard > 0.0 {
            self.heard += 1.0;
        }
        // An even mean of all that was heard at first, then of the last quarter of a second.
        let g = glide(0.25, rate / n as f32).max(1.0 / self.heard.max(1.0));
        self.before += (before - self.before) * g;
        self.after += (after - self.after) * g;
        let from = self.gain;
        self.gain = if self.before > 1e-7 && self.after > 1e-9 {
            // What comes out is a few samples late: that counts in the very first moments, so the
            // guess leads there.
            let sure = (self.heard / 16.0).min(1.0);
            let heard = (self.before / self.after).sqrt().clamp(0.02, 8.0);
            guess * (heard / guess.max(1e-4)).powf(sure)
        } else {
            guess
        };
        (from, self.gain)
    }
}

/// Corrections in dB, measured with the bench, added to what the sounds already say about `level`.
pub fn even_out(mut all: Vec<Preset>, level: usize, by: &[(&str, f32)]) -> Vec<Preset> {
    for (name, db) in by {
        let p = all.iter_mut().find(|p| p.name == *name);
        debug_assert!(p.is_some(), "there is no sound {name:?}");
        if let Some(p) = p {
            match p.values.iter_mut().rev().find(|v| v.0 == level) {
                Some(v) => v.1 += db,
                None => p.values.push((level, *db)),
            }
        }
    }
    all
}

/// A fixed wait, so that the straight way arrives together with one that needs time.
#[derive(Clone, Debug)]
pub struct Pad {
    ring: [Ring; 2],
    pub late: usize,
}

impl Pad {
    pub fn new(late: usize) -> Self {
        let ring = || Ring::new(late + 2 * SLICE);
        Self { ring: [ring(), ring()], late }
    }

    pub fn run(&mut self, l: &mut [f32], r: &mut [f32]) {
        for (ring, x) in self.ring.iter_mut().zip([l, r]) {
            ring.push(x);
            ring.read(self.late + x.len(), x);
        }
    }
}

/// A fuse against many gains on top of each other: it does nothing up to 15 dB above full scale
/// and lets nothing out beyond 22 dB.
#[inline]
pub fn fuse(x: f32) -> f32 {
    if x.abs() <= 6.0 { x } else { x.signum() * (6.0 + 6.0 * ((x.abs() - 6.0) / 6.0).tanh()) }
}

/// How the dry and the wet part share the way: both are whole in the middle.
#[inline]
pub fn balance(mix: f32) -> (f32, f32) {
    ((2.0 - 2.0 * mix).min(1.0), (2.0 * mix).min(1.0))
}

/// Seconds of a beat setting, or of the free time if it is 0.
#[inline]
pub fn seconds(free: f32, sync: usize, tempo: f32) -> f32 {
    let beats = wright_core::common::BEATS[sync.min(12)];
    if beats > 0.0 { beats * 60.0 / tempo.max(20.0) } else { free }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ring_keeps_its_sound_when_it_grows_and_shrinks() {
        let mut ring: Reach<Ring> = Reach::new(60_000);
        let mut count = 0f32;
        let mut play = |ring: &mut Reach<Ring>, room: usize, slices: usize| {
            for _ in 0..slices {
                let r = ring.need(room).expect("it is there at once");
                let x: [f32; SLICE] = std::array::from_fn(|k| count + k as f32 + 1.0);
                r.push(&x);
                count += SLICE as f32;
            }
            // Every place still holds what was written there.
            let r = ring.need(room).expect("it is there");
            let mut out = [0f32; SLICE];
            for back in [SLICE, 700, 1500] {
                r.read(back, &mut out);
                assert_eq!(out[0], count - back as f32 + 1.0, "{room} {back}");
            }
        };
        play(&mut ring, 1900, 200);
        play(&mut ring, 30_000, 0);
        play(&mut ring, 30_000, 900);
        play(&mut ring, 1900, 7000);
        assert!(ring.peek().is_some_and(|r| r.longest() < 8000));
    }

    #[test]
    fn reading_between_samples_keeps_the_treble() {
        for (freq, limit) in [(1000.0f32, 0.02f32), (8000.0, 0.05), (14_000.0, 0.3)] {
            let mut ring = Ring::new(4000);
            let mut peak = 0f32;
            for k in 0..200 {
                let x: Vec<f32> =
                    (0..32).map(|i| (std::f64::consts::TAU * freq as f64 * (k * 32 + i) as f64 / 48_000.0).sin() as f32).collect();
                let mut y = [0f32; 32];
                ring.bend(100.5, 100.5, &mut y);
                ring.push(&x);
                if k > 20 {
                    peak = y.iter().fold(peak, |a, x| a.max(x.abs()));
                }
            }
            assert!(to_db(peak).abs() < limit, "{freq}: {} dB", to_db(peak));
        }
    }

    #[test]
    fn a_ring_is_exact_to_the_sample() {
        let mut ring = Ring::new(500);
        let mut out = vec![0f32; 640];
        for k in 0..20 {
            let mut x = [0f32; 32];
            if k == 0 {
                x[3] = 1.0;
            }
            ring.bend(321.0, 321.0, &mut out[k * 32..k * 32 + 32]);
            ring.push(&x);
        }
        assert_eq!(out.iter().position(|x| *x == 1.0), Some(324));
    }
}
