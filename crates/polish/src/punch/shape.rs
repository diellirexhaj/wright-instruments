//! Follows one band and tells how far it has jumped and how far it has fallen.

use super::full;
use crate::crest::Crest;
use wright_dsp::{glide, mix, span, to_db};

/// The most that one jump can count, in dB.
const FAR: f32 = 24.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Times {
    /// Samples that a peak is held at least, so that the waves of the band do not count as hits.
    hold: u32,
    fall: f32,
    slow: f32,
    tail: f32,
    /// Jump in dB that counts as a full one.
    need: f32,
    up: f32,
    down: f32,
}

impl Times {
    /// `low` is the deepest note of the band.
    pub fn new(low: f32, length: f32, tail: f32, find: f32, rate: f32) -> Self {
        let wave = 0.55 / low.max(40.0);
        // Twice as long as a wave of the band needs, because deeper ones leak into it. Below
        // the first band there is nothing.
        let hold = if low <= 40.0 { 1.0 } else { 2.0 } * wave.max(0.0006);
        Self {
            hold: (hold * rate) as u32,
            fall: 1.0 - glide(wave.max(0.002), rate),
            slow: glide(length, rate),
            tail: glide(tail, rate),
            need: mix(16.0, 3.0, find),
            up: glide((wave * 0.08).clamp(0.0001, 0.0012), rate),
            down: glide((wave * 0.5).clamp(0.001, 0.006), rate),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Follow {
    crest: Crest,
    peak: f32,
    /// Follows upwards slowly, and downwards slowly, in dB.
    rise: f32,
    fall: f32,
    gain: f32,
}

impl Default for Follow {
    fn default() -> Self {
        Self { crest: Crest::default(), peak: 0.0, rise: -120.0, fall: -120.0, gain: 0.0 }
    }
}

impl Follow {
    /// How much this moment is an attack and how much it is a tail, 0 to 1 each. Nothing below
    /// `floor` counts: that is what the band below may leak into this one.
    #[inline]
    pub fn look(&mut self, x: f32, floor: f32, t: &Times) -> (f32, f32) {
        self.peak = (self.peak * t.fall).max(self.crest.tick(x.abs(), 1, t.hold));
        let now = to_db(self.peak.max(floor).max(1e-6));
        if now > self.rise {
            // However quiet it was before, a jump counts for no more than so much.
            let from = self.rise.max(now - FAR);
            self.rise = from + (now - from) * t.slow;
        } else {
            self.rise = now;
        }
        if now >= self.fall {
            self.fall = now;
        } else {
            self.fall = (self.fall - (self.fall - now) * t.tail).min(now + FAR);
        }
        // What is almost silent is not lifted.
        let there = span(now, -84.0, -66.0, 0.0, 1.0);
        (full(now - self.rise, t.need), full(self.fall - now, t.need) * there)
    }

    pub fn peak(&self) -> f32 {
        self.peak
    }

    #[inline]
    pub fn gain(&mut self, want: f32, hit: f32, t: &Times) -> f32 {
        // What the last tail got must be gone before a hit begins, so then it falls quickly too.
        self.gain +=
            (want - self.gain) * if want.abs() > self.gain.abs() { t.up } else { mix(t.down, (2.0 * t.up).max(t.down).min(1.0), hit) };
        if self.gain.abs() < 1e-4 {
            self.gain = 0.0;
        }
        self.gain
    }
}
