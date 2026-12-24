//! The end of a kit: a compressor, tape, and peaks that round off instead of clipping.

use wright_dsp::dynamics::Comp;
use wright_dsp::{Pole, corner, db, soft};

#[derive(Default)]
pub struct Bus {
    press: Comp,
    tape: [Pole; 2],
    dc: [Pole; 2],
}

impl Bus {
    /// `press` and `heat` from 0 to 1, `last` in dB behind both.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], press: f32, heat: f32, last: f32, rate: f32) {
        let last = db(last);
        let push = 1.0 + 9.0 * heat * heat;
        let lean = 0.06 * heat;
        let (threshold, ratio) = (-14.0 - 20.0 * press, 1.5 + 4.0 * press);
        let up = db((-threshold - 6.0) * (1.0 - 1.0 / ratio) * 0.55 * press.sqrt());
        let warm = corner(16_000.0 - 8000.0 * heat, rate);
        let dc = corner(8.0, rate);
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            if press > 0.005 {
                let g = db(self.press.tick(*a, *b, threshold, ratio, 0.010, 0.11, rate)) * up;
                *a *= g;
                *b *= g;
            }
            if heat > 0.005 {
                *a = self.tape[0].low(*a, warm);
                *b = self.tape[1].low(*b, warm);
                *a = (soft(*a * push + lean) - soft(lean)) / push.powf(0.8);
                *b = (soft(*b * push + lean) - soft(lean)) / push.powf(0.8);
            }
            *a = round_off(self.dc[0].high(*a, dc) * last);
            *b = round_off(self.dc[1].high(*b, dc) * last);
        }
    }
}

/// Straight up to -4 dB, then a bend that never reaches 0 dB.
pub fn round_off(x: f32) -> f32 {
    let m = x.abs();
    if m <= 0.63 { x } else { x.signum() * (0.63 + 0.33 * (1.0 - (-(m - 0.63) / 0.33).exp())) }
}
