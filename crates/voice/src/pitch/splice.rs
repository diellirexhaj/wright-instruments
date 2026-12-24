//! The old way to change the pitch of a voice: play it faster or slower and leave out or repeat
//! whole swings, so that it stays in time. Hardly any delay, and the throat moves along.

use super::matching;
use super::tape::{Sinc, Tape};
use wright_dsp::osc::sine;

pub struct Splicer {
    /// How far the place that is read is behind.
    behind: f64,
    other: f64,
    fade: f32,
    step: f32,
    grain: usize,
}

impl Splicer {
    pub fn new(rate: f32) -> Self {
        Self { behind: 0.0, other: 0.0, fade: 0.0, step: 0.0, grain: ((rate / 24_000.0) as usize).max(1) }
    }

    /// Adds samples. `least` is the smallest distance to the newest sample; `period` is the
    /// length of a swing, 0 where nothing swings.
    pub fn run<const N: usize>(
        &mut self,
        tapes: [&Tape; N],
        calm: &Tape,
        sinc: &Sinc,
        least: f64,
        ratio: f32,
        period: f32,
        level: (f32, f32),
        out: [&mut [f32]; N],
    ) {
        let n = out[0].len();
        let first = tapes[0].now - n as i64 + 1;
        let ratio = if period > 0.0 { ratio.clamp(0.2, 5.0) } else { 1.0 };
        let table = Sinc::choose(ratio);
        let step = (level.1 - level.0) / n as f32;
        let least = least.max(10.0);
        let mut out = out;
        for i in 0..n {
            let now = first + i as i64;
            if self.fade <= 0.0 {
                let p = period as f64;
                let long = (period * 0.5).max(48.0);
                let low = least + ((ratio - 1.0).max(0.0) * long) as f64;
                let jump = if self.behind < low {
                    if period > 0.0 { p * ((low - self.behind) / p).ceil() } else { low - self.behind + 8.0 }
                } else if period > 0.0 && self.behind > low + p * 1.15 {
                    -p * ((self.behind - low) / p - 0.05).floor()
                } else if period <= 0.0 && self.behind > least + self.grain as f64 * 480.0 {
                    least + 8.0 - self.behind
                } else {
                    0.0
                };
                if jump != 0.0 {
                    let mut jump = jump;
                    if period > 0.0 {
                        // The exact place where the sound is the same again.
                        let at = (now as f64 - self.behind.max(low)) as i64;
                        let w = period as usize;
                        let reach = (period * 0.05).ceil() as usize + 1;
                        let (lag, alike) = matching(calm, at - w as i64 / 2 - reach as i64, w, -jump as f32, reach);
                        if alike > 0.5 {
                            jump = -lag as f64;
                        }
                    }
                    self.other = self.behind;
                    self.behind = (self.behind + jump).max(9.0);
                    self.fade = 1.0;
                    self.step = 1.0 / long;
                }
            }
            let a = level.0 + step * i as f32;
            if self.fade > 0.0 {
                let w = 0.5 - 0.5 * sine(self.fade * 0.5 + 0.25);
                for (o, t) in out.iter_mut().zip(&tapes) {
                    o[i] += a
                        * (t.read(now as f64 - self.behind, sinc, table) * (1.0 - w)
                            + t.read(now as f64 - self.other.max(9.0), sinc, table) * w);
                }
                self.other += (1.0 - ratio) as f64;
                self.fade -= self.step;
            } else {
                for (o, t) in out.iter_mut().zip(&tapes) {
                    o[i] += a * t.read(now as f64 - self.behind, sinc, table);
                }
            }
            self.behind += (1.0 - ratio) as f64;
        }
    }
}
