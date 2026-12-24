//! Grows harmonics out of four bands. Only the harmonics come out: what the curve does to the
//! note itself is taken away again, so that nothing has to be mixed with anything.

use super::BANDS;
use crate::crest::Crest;
use wright_core::SLICE;
use wright_dsp::oversample::Oversampler;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{glide, mix};

#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub amount: f32,
    pub kind: usize,
    pub even: f32,
    pub wide: f32,
    pub low: f32,
    pub high: f32,
}

/// The two halves of a character: the first makes odd harmonics, the second even ones.
#[inline]
pub fn curves(kind: usize, u: f32) -> (f32, f32) {
    match kind {
        // Round on both sides, so that high harmonics fall off quickly.
        0 => {
            let r = (1.0 + u * u).sqrt();
            (u / r, r - 1.0)
        }
        // Straight for quiet sounds, and only bends when it is pushed. No corner anywhere, or
        // its harmonics would fold back.
        1 => {
            let q = u * u;
            (u / (1.0 + q * q).sqrt().sqrt(), 0.5 * q / (1.0 + 0.25 * q))
        }
        // A core that is full: almost only the third.
        2 => {
            let q = u * u;
            (u * q / (1.0 + 0.5 * q * q).sqrt(), q / (1.0 + 0.5 * q))
        }
        // A sharp corner: many harmonics up to the top.
        _ => {
            let q = u * u;
            (u / (1.0 + q * q * q).sqrt().cbrt(), (q + 0.09).sqrt() - 0.3)
        }
    }
}

const TABLE: usize = 256;
/// Smallest and largest strength in the table, as powers of two.
const FROM: f32 = -6.0;
const TO: f32 = 6.0;

/// How much of the note itself a curve lets through, and how strong its harmonics are, for a sine
/// of each strength.
#[derive(Clone, Copy, Debug, Default)]
struct Known {
    note: f32,
    odd: f32,
    even: f32,
    rest: f32,
}

fn study(kind: usize, strength: f32) -> Known {
    const N: usize = 256;
    let (mut note, mut mean) = (0f64, 0f64);
    let wave = |k: usize| (std::f64::consts::TAU * k as f64 / N as f64).sin();
    for k in 0..N {
        let s = wave(k);
        let (o, e) = curves(kind, (s * strength as f64) as f32);
        note += o as f64 * s * 2.0 / N as f64;
        mean += e as f64 / N as f64;
    }
    let (mut odd, mut even) = (0f64, 0f64);
    for k in 0..N {
        let s = wave(k);
        let (o, e) = curves(kind, (s * strength as f64) as f32);
        odd += (o as f64 - note * s).powi(2) / N as f64;
        even += (e as f64 - mean).powi(2) / N as f64;
    }
    // Compared to a sine of size one.
    Known { note: (note / strength as f64) as f32, odd: (2.0 * odd).sqrt() as f32, even: (2.0 * even).sqrt() as f32, rest: mean as f32 }
}

#[derive(Clone, Copy, Debug, Default)]
struct Voice {
    split: [Svf; 2],
    clean: Svf,
}

/// What changes within a slice, in a straight line from the old value to the new one.
#[derive(Clone, Copy, Debug, Default)]
struct Moving {
    /// Strengths of the odd and the even half.
    odd: f32,
    even: f32,
    note: f32,
    rest: f32,
    /// One over what the sound is divided by before the curve.
    push: f32,
    wide: f32,
}

impl Moving {
    fn map(self, o: Self, f: impl Fn(f32, f32) -> f32) -> Self {
        Self {
            odd: f(self.odd, o.odd),
            even: f(self.even, o.even),
            note: f(self.note, o.note),
            rest: f(self.rest, o.rest),
            push: f(self.push, o.push),
            wide: f(self.wide, o.wide),
        }
    }
}

struct Band {
    voices: [Voice; 2],
    crest: Crest,
    peak: f32,
    tune: [Tune; 2],
    clean: Tune,
    kind: usize,
    amount: f32,
    now: Moving,
    on: bool,
}

/// What is the same for all bands during one slice.
struct Set {
    dense: f32,
    follow: f32,
    down: f32,
    span: u32,
    samples: u32,
}

fn known(all: &[[Known; TABLE]], kind: usize, strength: f32) -> Known {
    let x = ((strength.max(1e-4).log2() - FROM) / (TO - FROM) * (TABLE - 1) as f32).clamp(0.0, TABLE as f32 - 1.001);
    let (i, t) = (x as usize, x.fract());
    let (a, b) = (all[kind.min(3)][i], all[kind.min(3)][i + 1]);
    Known { note: mix(a.note, b.note, t), odd: mix(a.odd, b.odd, t), even: mix(a.even, b.even, t), rest: mix(a.rest, b.rest, t) }
}

impl Band {
    /// Adds the harmonics of this band and returns how strong they are.
    fn render(&mut self, x: [&[f64]; 2], row: &Row, all: &[[Known; TABLE]], set: &Set, sum: &mut [[f32; SLICE * 8]; 2]) -> f32 {
        let len = x[0].len().min(SLICE * 8);
        let mut part = [[0f32; SLICE * 8]; 2];
        let mut most = 0f32;
        for c in 0..2 {
            let v = &mut self.voices[c];
            for (to, from) in part[c][..len].iter_mut().zip(x[c]) {
                let high = v.split[0].tick(*from as f32, &self.tune[0]).high;
                *to = v.split[1].tick(high, &self.tune[1]).low;
                most = most.max(to.abs());
            }
        }
        // The loudness is known before the sound is bent, so that the start of a hit is not
        // taken for something enormous.
        let most = self.crest.tick(most, set.samples, set.span);
        self.peak = if most > self.peak { most } else { self.peak + (most - self.peak) * set.down };
        let peak = self.peak.max(1e-5);
        // At -12 dB both ways of measuring agree.
        let size = peak.powf(set.follow) * 0.25f32.powf(1.0 - set.follow);
        // A dense curve makes tones up to far beyond hearing. In a high band they would come back
        // as wrong ones, and nobody would have heard the right ones anyway.
        let dense = set.dense.min(36_000.0 / row.high);
        let strength = (peak / size * dense).min(60.0);
        let k = known(all, row.kind, strength);
        let full = known(all, row.kind, dense);
        let (odd, even) = ((1.0 - row.even).min(1.0), (1.0 + row.even).min(1.0));
        // However dense, together they are as strong as the note at 100 %, less 3 dB.
        let loud = ((full.odd * odd).powi(2) + (full.even * even).powi(2)).sqrt().max(1e-3);
        let g = self.amount * size / loud * 0.7;
        let to = Moving { odd: g * odd, even: g * even, note: k.note, rest: k.rest, push: dense / size, wide: row.wide };
        if !self.on || self.kind != row.kind {
            self.now = to;
            self.kind = row.kind;
        }
        let share = 1.0 / len.max(1) as f32;
        let step = to.map(self.now, |a, b| (a - b) * share);
        let (from, limit) = (self.now, strength * 1.3);
        for (c, part) in part.iter_mut().enumerate() {
            let v = &mut self.voices[c];
            let mut m = from;
            for y in &mut part[..len] {
                m = m.map(step, |a, s| a + s);
                let u = (*y * m.push).clamp(-limit, limit);
                let (o, e) = curves(self.kind, u);
                let new = (o - m.note * u) * m.odd + (e - m.rest) * m.even;
                // No rumble below the band.
                *y = v.clean.tick(new, &self.clean).high;
            }
        }
        self.now = to;
        let mut loudest = 0f32;
        for i in 0..len {
            let (mid, side) = ((part[0][i] + part[1][i]) * 0.5, (part[0][i] - part[1][i]) * 0.5 * row.wide);
            sum[0][i] += mid + side;
            sum[1][i] += mid - side;
            loudest = loudest.max(mid.abs() + side.abs());
        }
        loudest
    }
}

pub struct Grower {
    over: [Oversampler; 2],
    fast: f32,
    known: Vec<[Known; TABLE]>,
    bands: [Band; BANDS],
    tops: [Svf; 2],
    pub level: [f32; BANDS],
}

impl Grower {
    pub fn new(rate: f32) -> Self {
        let over: [Oversampler; 2] = std::array::from_fn(|_| Oversampler::new(rate as f64, SLICE));
        let fast = rate * over[0].factor() as f32;
        let t = Tune::q(1000.0, 0.7, fast);
        let known =
            (0..4).map(|kind| std::array::from_fn(|k| study(kind, (FROM + (TO - FROM) * k as f32 / (TABLE - 1) as f32).exp2()))).collect();
        let bands = std::array::from_fn(|_| Band {
            voices: Default::default(),
            crest: Crest::default(),
            peak: 0.0,
            tune: [t, t],
            clean: t,
            kind: 9,
            amount: 0.0,
            now: Moving::default(),
            on: false,
        });
        Self { over, fast, known, bands, tops: Default::default(), level: [0.0; BANDS] }
    }

    pub fn latency(&self) -> usize {
        self.over[0].latency()
    }

    /// `follow` 1 makes the same harmonics for quiet and for loud sounds, 0 makes more of them the
    /// louder it gets, as a machine does.
    #[expect(clippy::too_many_arguments)]
    pub fn render(
        &mut self,
        x: &[[f32; SLICE]; 2],
        n: usize,
        rows: &[Row; BANDS],
        dense: f32,
        follow: f32,
        top: f32,
        out: &mut [[f32; SLICE]; 2],
    ) {
        let fast = self.fast;
        let rate = fast / self.over[0].factor() as f32;
        for (q, row) in self.bands.iter_mut().zip(rows) {
            q.amount += (row.amount * row.amount - q.amount) * 0.12;
            if row.amount == 0.0 && q.amount < 1e-5 {
                q.amount = 0.0;
            }
            q.tune = [Tune::q(row.low.min(fast * 0.4), 0.707, fast), Tune::q(row.high.min(fast * 0.4), 0.707, fast)];
            q.clean = Tune::q((row.low * 1.2).max(30.0), 0.707, fast);
        }
        let mut buf = [[0f64; SLICE]; 2];
        for (to, from) in buf.iter_mut().zip(x) {
            to[..n].iter_mut().zip(from).for_each(|(a, b)| *a = *b as f64);
        }
        let set = Set { dense, follow, down: glide(0.12, rate / n.max(1) as f32), span: (0.02 * rate) as u32, samples: n as u32 };
        // No fizz above the top, and nothing far above hearing that could fold back.
        let dull = Tune::q(top.min(fast * 0.4), 0.707, fast);
        let tops = &mut self.tops;
        let (bands, known, level) = (&mut self.bands, &self.known, &mut self.level);
        let [left, right] = &mut self.over;
        let [bl, br] = &mut buf;
        // One inside the other, so that both sides are there at the same time.
        left.process(&mut bl[..n], |fl| {
            right.process(&mut br[..n], |fr| {
                // The oversampler never goes beyond eight times.
                let mut sum = [[0f32; SLICE * 8]; 2];
                for ((q, row), most) in bands.iter_mut().zip(rows).zip(level.iter_mut()) {
                    *most = if q.amount > 0.0 { q.render([&*fl, &*fr], row, known, &set, &mut sum) } else { 0.0 };
                    q.on = q.amount > 0.0;
                }
                for ((to, from), filter) in [fl, fr].into_iter().zip(&sum).zip(tops.iter_mut()) {
                    to.iter_mut().zip(from).for_each(|(a, b)| *a = filter.tick(*b, &dull).low as f64);
                }
            });
        });
        for (to, from) in out.iter_mut().zip(&buf) {
            to[..n].iter_mut().zip(from).for_each(|(a, b)| *a = *b as f32);
        }
        for v in self.bands.iter_mut().flat_map(|b| &mut b.voices) {
            v.split.iter_mut().for_each(Svf::settle);
            v.clean.settle();
        }
        self.tops.iter_mut().for_each(Svf::settle);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_curve_without_its_note_is_only_harmonics() {
        for kind in 0..4 {
            // A diode is straight until its corner.
            for strength in [if kind == 3 { 1.1f32 } else { 0.5 }, 1.4, 4.0] {
                let k = study(kind, strength);
                let n = 512;
                let (mut one, mut two, mut three) = (0f32, 0f32, 0f32);
                for i in 0..n {
                    let a = std::f32::consts::TAU * i as f32 / n as f32;
                    let u = strength * a.sin();
                    let (o, e) = curves(kind, u);
                    let y = (o - k.note * u) + (e - k.rest);
                    one += y * a.sin() * 2.0 / n as f32;
                    two += y * (2.0 * a).cos() * 2.0 / n as f32;
                    three += y * (3.0 * a).sin() * 2.0 / n as f32;
                }
                assert!(one.abs() < 0.003 && two.abs() > 0.01 && three.abs() > 0.0005, "{kind} at {strength}: {one} {two} {three}");
            }
        }
    }
}
