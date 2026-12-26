//! Finds feedback and turns it down. A plucked string gets quieter from the first moment on; a
//! tone that stays as loud as it is, or grows, comes from the loudspeaker.

use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::stft::Stft;
use wright_dsp::store::Later;
use wright_dsp::to_db;

pub const NOTCHES: usize = 6;
const TRACKS: usize = 16;

#[derive(Clone, Copy, Debug, Default)]
struct Track {
    freq: f32,
    /// Windows since it appeared, its level then and now, both slowly followed.
    age: u32,
    first: f32,
    now: f32,
    missed: u32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Notch {
    pub freq: f32,
    pub depth: f32,
    /// Windows since it was needed.
    quiet: u32,
}

/// Only there while somebody asks for the guard.
struct Ear {
    stft: Stft,
    level: Vec<f32>,
}

pub struct Guard {
    rate: f32,
    size: usize,
    ear: Later<Ear>,
    tracks: [Track; TRACKS],
    pub notches: [Notch; NOTCHES],
    filters: [Biquad; NOTCHES],
    shown: [f32; NOTCHES],
}

/// How it behaves.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    /// Seconds a tone must stay before it is caught.
    pub patience: f32,
    pub deepest: f32,
    /// Seconds until a notch that is not needed any more goes away; zero keeps it.
    pub keep: f32,
}

impl Guard {
    pub fn new(rate: f32) -> Self {
        let size = ((rate * 0.06) as usize).next_power_of_two();
        Self {
            rate,
            size,
            ear: Later::new(|size| Ear { stft: Stft::new(size, 4, 1, 0), level: vec![0.0; size / 2 + 1] }),
            tracks: [Track::default(); TRACKS],
            notches: [Notch::default(); NOTCHES],
            filters: [Biquad::new(Coeffs::UNITY); NOTCHES],
            shown: [0.0; NOTCHES],
        }
    }

    pub fn clear(&mut self) {
        self.tracks = [Track::default(); TRACKS];
        self.notches = [Notch::default(); NOTCHES];
    }

    /// Nobody asks for it in this slice.
    pub fn rest(&mut self) {
        self.ear.rest();
    }

    #[inline]
    pub fn listen(&mut self, x: f32, m: &Manner) {
        let Some(Ear { stft, level }) = self.ear.need(self.size) else { return };
        let gain = 4.0 / self.size as f32;
        let mut new = false;
        stft.tick(&[x], &mut [], |bins| {
            for (l, b) in level.iter_mut().zip(&bins[0]) {
                *l = to_db(b.norm() * gain * 0.785);
            }
            new = true;
        });
        if new {
            self.look(m);
        }
    }

    fn look(&mut self, m: &Manner) {
        let Some(Ear { stft, level }) = self.ear.peek() else { return };
        let step = self.rate / self.size as f32;
        let per_second = self.rate / stft.hop() as f32;
        for t in &mut self.tracks {
            t.missed += 1;
        }
        let last = ((7000.0 / step) as usize).min(level.len() - 12);
        for k in ((55.0 / step) as usize).max(3)..last {
            let y = level[k];
            if y < -58.0 || y < level[k - 1] || y <= level[k + 1] {
                continue;
            }
            // A pure tone stands alone.
            let around = 0.25 * (level[k.saturating_sub(4)] + level[k + 4] + level[k.saturating_sub(5)] + level[k + 5]);
            if y < around + 16.0 {
                continue;
            }
            let (a, b, c) = (level[k - 1], y, level[k + 1]);
            let freq = (k as f32 + 0.5 * (a - c) / (a - 2.0 * b + c).min(-1e-3)) * step;
            let near = |t: &Track| t.age > 0 && (t.freq / freq - 1.0).abs() < 0.02 + 0.6 * step / freq;
            if let Some(t) = self.tracks.iter_mut().find(|t| near(t)) {
                t.age += 1;
                t.missed = 0;
                t.freq += (freq - t.freq) * 0.3;
                // Until the window is full the level only seems to rise, and a new note on the
                // same string starts again.
                if t.age < 7 {
                    t.first = t.first.max(y);
                } else if y > t.now + 6.0 {
                    t.first = y;
                    t.age = 1;
                }
                t.now += (y - t.now) * 0.4;
            } else if let Some(t) = self.tracks.iter_mut().max_by_key(|t| t.missed) {
                *t = Track { freq, age: 1, first: y, now: y, missed: 0 };
            }
        }
        let wait = (m.patience * per_second) as u32;
        let mut caught = [0f32; NOTCHES];
        let mut found = 0;
        for t in &mut self.tracks {
            if t.missed > 3 {
                t.age = 0;
                continue;
            }
            if t.age >= wait {
                // Strings lose at least one or two dB in this time, even the deepest.
                if t.now > t.first - 0.5 && found < NOTCHES {
                    caught[found] = t.freq;
                    found += 1;
                }
                t.age = 1;
                t.first = t.now;
            }
        }
        let long = (m.keep * per_second) as u32;
        for n in &mut self.notches {
            n.quiet += 1;
            if n.depth < 0.0 && m.keep > 0.0 && n.quiet > long {
                n.depth = (n.depth + 6.0 / per_second).min(0.0);
            }
        }
        for f in caught.into_iter().take(found) {
            let i = self.notches.iter().position(|n| n.depth < 0.0 && (n.freq / f - 1.0).abs() < 0.045);
            let i = i.or_else(|| self.notches.iter().position(|n| n.depth >= 0.0)).unwrap_or_else(|| {
                // All are in use: the one that was needed least recently moves.
                self.notches.iter().enumerate().max_by_key(|n| n.1.quiet).map_or(0, |n| n.0)
            });
            let n = &mut self.notches[i];
            if (n.freq / f - 1.0).abs() > 0.045 {
                n.depth = 0.0;
            }
            n.freq = f;
            n.depth = (n.depth - 9.0).max(m.deepest);
            n.quiet = 0;
        }
    }

    /// Turns the found tones down.
    pub fn process(&mut self, x: &mut [f64], active: bool) {
        for (k, f) in self.filters.iter_mut().enumerate() {
            let goal = if active { self.notches[k].depth } else { 0.0 };
            if goal == 0.0 && self.shown[k] > -0.05 {
                self.shown[k] = 0.0;
                continue;
            }
            self.shown[k] += (goal - self.shown[k]) * 0.02;
            f.c = Coeffs::peak(self.notches[k].freq.clamp(30.0, 9000.0) as f64, self.shown[k] as f64, 14.0, self.rate as f64);
            f.process(x);
            f.settle();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 48_000.0;
    const MANNER: Manner = Manner { patience: 0.5, deepest: -24.0, keep: 0.0 };

    #[test]
    fn a_howl_is_caught_and_turned_down() {
        for f in [98.0f32, 196.0, 431.0, 2300.0] {
            let mut g = Guard::new(RATE);
            let (mut end, mut caught) = (0f64, 0.0);
            let n = (RATE * 5.0) as usize;
            for b in 0..n / 32 {
                let mut x = [0f64; 32];
                for (i, x) in x.iter_mut().enumerate() {
                    let t = (b * 32 + i) as f32 / RATE;
                    *x = (0.003 * (t * 1.5).exp().min(40.0) * (std::f32::consts::TAU * f * t).sin()) as f64;
                    g.listen(*x as f32, &MANNER);
                }
                g.process(&mut x, true);
                if caught == 0.0 && g.notches[0].depth < 0.0 {
                    caught = b as f32 * 32.0 / RATE;
                }
                if b * 32 > n - 9600 {
                    end = x.iter().fold(end, |a, x| a.max(x.abs()));
                }
            }
            println!(
                "{f} Hz: caught after {caught:.2} s at {:.1} Hz, now {:.1} dB, left {:.1} dB of {:.1}",
                g.notches[0].freq,
                g.notches[0].depth,
                to_db(end as f32),
                to_db(0.12)
            );
            assert!((g.notches[0].freq / f - 1.0).abs() < 0.01);
            assert!(to_db(end as f32) < to_db(0.12) - 18.0);
        }
    }

    #[test]
    fn a_plucked_string_is_left_alone() {
        for f in [82.4f32, 110.0, 196.0, 329.6, 659.3] {
            let mut g = Guard::new(RATE);
            for i in 0..(RATE * 6.0) as usize {
                let t = i as f32 / RATE;
                // A long ringing string: 60 dB in ten seconds.
                let x: f32 = (1..9)
                    .map(|n| (std::f32::consts::TAU * f * n as f32 * t).sin() * (-t * 0.69 * (1.0 + 0.4 * n as f32)).exp() / n as f32)
                    .sum();
                g.listen(0.3 * x, &MANNER);
            }
            println!("{f} Hz: {:?}", g.notches.iter().filter(|n| n.depth < 0.0).collect::<Vec<_>>());
            assert!(g.notches.iter().all(|n| n.depth == 0.0));
        }
    }
}
