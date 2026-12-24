//! Moves the pitch of a single line up or down. It reads from a short memory faster or slower than
//! it is written, and jumps by whole waves of the string, so that the seams cannot be heard.

use wright_dsp::delay::Line;
use wright_dsp::pitch::Tracker;

pub struct Shifter {
    rate: f32,
    line: Line,
    tracker: Tracker,
    period: f32,
    /// Distance of the head that is heard, and of the one it is leaving.
    now: f32,
    old: f32,
    fade: f32,
    step: f32,
}

impl Shifter {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            line: Line::new((rate * 0.12) as usize),
            tracker: Tracker::new(rate, 27.0, 420.0, 100.0),
            period: rate / 80.0,
            now: 64.0,
            old: 64.0,
            fade: 0.0,
            step: 1.0 / (0.006 * rate),
        }
    }

    /// Reads the pitch only, for a tuner.
    pub fn listen(&mut self, x: f32) -> wright_dsp::pitch::Reading {
        if self.tracker.push(x) {
            let r = self.tracker.reading;
            if r.freq > 20.0 && r.clarity > 0.7 {
                self.period = self.rate / r.freq;
            }
        }
        self.tracker.reading
    }

    /// `ratio` is 1 for the same pitch. Call [`Self::listen`] with the same sample first.
    pub fn tick(&mut self, x: f32, ratio: f32) -> f32 {
        self.line.push(x);
        let least = 24.0;
        let drift = 1.0 - ratio;
        self.now += drift;
        self.old += drift;
        if self.fade <= 0.0 {
            // As many waves as it takes to go on for a while.
            let jump = self.period * (0.012 * self.rate / self.period).ceil().max(1.0);
            // Reading fast eats up the distance, and the fade needs some of it as well.
            let spare = (drift.abs() / self.step).max(1.0);
            if drift < 0.0 && self.now < least + spare {
                self.old = self.now;
                self.now += jump.max(spare);
                self.fade = 1.0;
            } else if drift > 0.0 && self.now > least + jump + spare {
                self.old = self.now;
                self.now -= jump;
                self.fade = 1.0;
            }
        }
        let a = self.line.curve(self.now);
        if self.fade > 0.0 {
            let b = self.line.curve(self.old);
            let g = self.fade * self.fade * (3.0 - 2.0 * self.fade);
            self.fade -= self.step;
            a + (b - a) * g
        } else {
            a
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::spectrum::tone_level;

    #[test]
    fn a_low_string_moves_by_a_fourth_and_stays_clean() {
        let rate = 48_000.0;
        for semis in [-12.0f32, -5.0, 3.0, 7.0, 12.0] {
            let ratio = (semis / 12.0).exp2();
            let mut s = Shifter::new(rate);
            let wave =
                |i: usize| (1..12).map(|k| (std::f32::consts::TAU * 55.0 * k as f32 * i as f32 / rate).sin() / k as f32).sum::<f32>() * 0.3;
            let y: Vec<f64> = (0..96_000)
                .map(|i| {
                    let x = wave(i);
                    s.listen(x);
                    s.tick(x, ratio) as f64
                })
                .collect();
            let y = &y[30_000..];
            let main = tone_level(y, (55.0 * ratio) as f64, rate as f64);
            let between = tone_level(y, (55.0 * ratio * 1.5) as f64, rate as f64);
            println!("{semis:5.0} half steps: tone {main:.1} dB, between the partials {between:.1} dB");
            assert!(main > -13.5 && between < main - 26.0, "{semis}: {main} {between}");
        }
    }
}
