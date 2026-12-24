//! Sound that was packed too small: frames of a spectrum from which most is thrown away.

use std::sync::Arc;
use wright_dsp::realfft::num_complex::Complex32;
use wright_dsp::realfft::{ComplexToReal, RealFftPlanner, RealToComplex};
use wright_dsp::{Rng, mix, to_db};

pub const KINDS: &[&str] = &["Music file", "Voice call", "Bad line", "Frozen frames"];

struct Ear {
    input: Vec<f32>,
    out: Vec<f32>,
    /// Loudness of every place in the last frame, and what was played there.
    kept: Vec<f32>,
    last: Vec<Complex32>,
}

pub struct Codec {
    size: usize,
    at: usize,
    ears: [Ear; 2],
    window: Vec<f32>,
    forward: Arc<dyn RealToComplex<f32>>,
    back: Arc<dyn ComplexToReal<f32>>,
    time: Vec<f32>,
    freq: Vec<Complex32>,
    work: Vec<Complex32>,
    rng: Rng,
    /// Frames for which the line is still gone.
    gone: usize,
    rate: f32,
    pub lost: f32,
}

pub struct Pack {
    pub kind: usize,
    /// How much is thrown away, 0 to 1.
    pub amount: f32,
    /// How often frames get lost, 0 to 1.
    pub gaps: f32,
    pub mix: f32,
}

impl Codec {
    pub fn new(rate: f32) -> Self {
        let size = if rate < 60_000.0 {
            512
        } else if rate < 120_000.0 {
            1024
        } else {
            2048
        };
        let mut plan = RealFftPlanner::<f32>::new();
        let (forward, back) = (plan.plan_fft_forward(size), plan.plan_fft_inverse(size));
        let ear = || Ear {
            input: vec![0.0; size],
            out: vec![0.0; size],
            kept: vec![0.0; size / 2 + 1],
            last: vec![Complex32::default(); size / 2 + 1],
        };
        let work = vec![Complex32::default(); forward.get_scratch_len().max(back.get_scratch_len())];
        Self {
            size,
            at: 0,
            ears: [ear(), ear()],
            window: (0..size).map(|i| (std::f32::consts::PI * (i as f32 + 0.5) / size as f32).sin()).collect(),
            forward,
            back,
            time: vec![0.0; size],
            freq: vec![Complex32::default(); size / 2 + 1],
            work,
            rng: Rng::new(64),
            gone: 0,
            rate,
            lost: 0.0,
        }
    }

    /// Samples by which everything comes later.
    #[cfg(test)]
    pub fn late(&self) -> usize {
        self.size
    }

    pub fn clear(&mut self) {
        for e in &mut self.ears {
            e.input.fill(0.0);
            e.out.fill(0.0);
            e.kept.fill(0.0);
            e.last.fill(Complex32::default());
        }
    }

    pub fn run(&mut self, p: &Pack, l: &mut [f32], r: &mut [f32]) {
        let half = self.size / 2;
        for i in 0..l.len() {
            for (ear, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let e = &mut self.ears[ear];
                // The oldest sample leaves as the new one comes in; both rings turn together.
                let dry = std::mem::replace(&mut e.input[self.at], *x);
                let wet = std::mem::replace(&mut e.out[self.at], 0.0);
                *x = mix(dry, wet, p.mix);
            }
            self.at += 1;
            if self.at % half == 0 {
                self.at %= self.size;
                self.frame(p);
            }
        }
    }

    fn frame(&mut self, p: &Pack) {
        if self.gone > 0 {
            self.gone -= 1;
        } else if self.rng.unit() < 0.16 * p.gaps * p.gaps {
            self.gone = 1 + (self.rng.unit() * (4.0 + 22.0 * p.gaps)) as usize;
        }
        let chance = self.rng;
        for ear in 0..2 {
            // Both channels lose the same frames and the same places.
            self.rng = chance;
            for i in 0..self.size {
                self.time[i] = self.ears[ear].input[(self.at + i) % self.size] * self.window[i];
            }
            if self.forward.process_with_scratch(&mut self.time, &mut self.freq, &mut self.work).is_err() {
                return;
            }
            self.throw_away(p, ear);
            let last = self.freq.len() - 1;
            self.freq[0].im = 0.0;
            self.freq[last].im = 0.0;
            if self.back.process_with_scratch(&mut self.freq, &mut self.time, &mut self.work).is_err() {
                return;
            }
            let g = 1.0 / self.size as f32;
            let e = &mut self.ears[ear];
            for i in 0..self.size {
                e.out[(self.at + i) % self.size] += self.time[i] * self.window[i] * g;
            }
        }
    }

    fn throw_away(&mut self, p: &Pack, ear: usize) {
        let a = p.amount;
        let bins = self.freq.len();
        let hz = self.rate / self.size as f32;
        let e = &mut self.ears[ear];
        if self.gone > 0 {
            self.lost = 1.0;
            match p.kind {
                // The decoder repeats what it had, a little quieter each time.
                0 | 3 => {
                    for (x, y) in self.freq.iter_mut().zip(&mut e.last) {
                        *y *= 0.93;
                        // Turned by half a frame, so that a repeated tone goes on.
                        *x = *y;
                    }
                }
                _ => self.freq.fill(Complex32::default()),
            }
            return;
        }
        self.lost = 0.0;
        let loudest = self.freq.iter().fold(1e-9f32, |m, x| m.max(x.norm_sqr())).sqrt();
        let top = match p.kind {
            0 => 19_000.0 * (0.13f32).powf(a),
            1 => 6500.0 * 0.42f32.powf(a),
            2 => 9000.0 * 0.25f32.powf(a),
            _ => 30_000.0 - 12_000.0 * a,
        };
        let low = if p.kind == 1 { 120.0 + 230.0 * a } else { 0.0 };
        // What lies this far below the loudest place of its neighbourhood is thrown away.
        let depth = mix(-66.0, if p.kind == 1 { -7.0 } else { -5.0 }, a.sqrt());
        let coarse = mix(0.4, 9.0, a);
        let mut near = 0f32;
        for k in 0..bins {
            let f = k as f32 * hz;
            let x = self.freq[k];
            let size = x.norm();
            near = (near * 0.84).max(size).max(loudest * 0.012);
            let ahead = self.freq.get(k + 2).map_or(0.0, |y| y.norm());
            let rel = to_db((size / near.max(ahead)).max(1e-6));
            let keep;
            if f > top || f < low {
                keep = 0.0;
            } else if p.kind == 3 {
                // Loudness is only renewed now and then.
                keep = if self.rng.unit() < (1.0 - a).powi(3) + 0.03 { size } else { e.kept[k] * 0.995 };
            } else {
                // A little memory, so that places switch on and off in clumps.
                let still = if e.kept[k] > 0.0 { -4.0 } else { 2.0 };
                if rel < depth + still + 5.0 * a * self.rng.both() {
                    keep = 0.0;
                } else {
                    let d = to_db(size.max(1e-9));
                    keep = wright_dsp::db((d / coarse).round() * coarse);
                }
            }
            e.kept[k] = keep;
            let mut y = if size > 1e-9 { x * (keep / size) } else { Complex32::default() };
            if p.kind == 1 && a > 0.3 {
                // A voice coder knows where the sound is, but hardly when.
                let turn = (a - 0.3) * 1.2 * self.rng.both();
                y *= Complex32::from_polar(1.0, std::f32::consts::PI * turn);
            }
            self.freq[k] = y;
            e.last[k] = y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn with_nothing_thrown_away_it_is_only_late() {
        let mut c = Codec::new(48_000.0);
        // Frozen frames at zero renew every place each time.
        let p = Pack { kind: 3, amount: 0.0, gaps: 0.0, mix: 1.0 };
        let mut rng = Rng::new(9);
        let x: Vec<f32> = (0..9600).map(|_| 0.3 * rng.both()).collect();
        let (mut l, mut r) = (x.clone(), x.clone());
        for (a, b) in l.chunks_mut(30).zip(r.chunks_mut(30)) {
            c.run(&p, a, b);
        }
        let late = c.late();
        for i in 2000..9600 {
            assert!((l[i] - x[i - late]).abs() < 1e-3, "{i}: {} and {}", l[i], x[i - late]);
        }
    }
}
