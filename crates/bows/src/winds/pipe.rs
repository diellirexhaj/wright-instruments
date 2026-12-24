//! A tube that is blown, in three ways. Over an edge, as in a flute, the jet of air swings into the
//! tube and out of it and is driven by the wave that comes back. Through a reed on a cylinder, as in
//! a clarinet, the reed closes while the pressure in the mouthpiece is low, after Guillemain,
//! Kergomard and Voinier. Through a reed on a cone the closing takes a nearly constant time at every
//! pitch, which is where the formants of oboe, bassoon and saxophone come from (Voigt, Fricke):
//! there the pulses are formed first and the tube rings with them, because the tube alone would jump
//! between its registers.

use crate::line::Line;
use crate::player::sine;
use wright_dsp::{Pole, Rng, corner};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Jet,
    /// A jet across a tube that is closed at the other end.
    Closed,
    Reed,
    Cone,
}

/// How it is blown at this moment, constant for a slice.
#[derive(Clone, Copy, Debug, Default)]
pub struct Blow {
    /// Pressure from 0 to 1, where 1 is as loud as it gets.
    pub press: f32,
    /// Strength of the hiss in the air stream.
    pub noise: f32,
    /// Jet: how strongly it swings, and how far it is beside the edge, as a share of the swing.
    pub drive: f32,
    pub offset: f32,
    /// Jet: 1 hears itself after half a round and so jumps an octave up, below 0 holds the lowest tone.
    pub over: f32,
    /// Jet: how much of its own pitch the tongue gives the tone to begin with.
    pub seed: f32,
    /// Reed: opening between the lips. Cone: share of the round in which the reed is closed.
    pub lips: f32,
    /// Cone: how long the reed takes to close and to open, as shares of the closed time.
    pub edges: (f32, f32),
    /// Low-pass of the open end, and what comes back from it.
    pub cut: f32,
    pub keep: f32,
}

#[derive(Clone)]
pub struct Pipe {
    line: Line,
    low: f32,
    dc: f32,
    hiss: Pole,
    /// Reed: how far it is open and how fast that changes.
    reed: (f32, f32),
    phase: f32,
    shiver: f32,
    /// Jet: how far it swings on average.
    swing: f32,
    /// Listening to itself.
    last: f32,
    smooth: f32,
    since: f32,
    count: u32,
    span: f32,
    goal: f32,
    pub ear: f32,
}

impl Pipe {
    pub fn new(longest: usize) -> Self {
        Self {
            line: Line::new(longest),
            low: 0.0,
            dc: 0.0,
            hiss: Pole(0.0),
            reed: (1.0, 0.0),
            phase: 0.0,
            shiver: 0.0,
            swing: 0.0,
            last: 0.0,
            smooth: 0.0,
            since: 0.0,
            count: 0,
            span: 0.0,
            goal: 0.0,
            ear: 1.0,
        }
    }

    pub fn clear(&mut self) {
        self.line.clear();
        self.low = 0.0;
        self.dc = 0.0;
        self.reed = (1.0, 0.0);
        self.phase = 0.0;
        self.swing = 0.0;
        self.forget();
    }

    /// Makes room for a round of `period` samples.
    pub fn fit(&mut self, period: f32) {
        self.line.fit((period * 1.12) as usize + 2);
    }

    pub fn forget(&mut self) {
        self.count = 0;
        self.span = 0.0;
        self.goal = 0.0;
        self.since = 0.0;
    }

    /// Delay of the low-pass at the open end for the fundamental, in samples.
    pub fn end_delay(cut: f32, period: f32) -> f32 {
        let w = std::f32::consts::TAU / period;
        let p = 1.0 - cut;
        (p * w.sin()).atan2(1.0 - p * w.cos()) / w
    }

    /// One sample. `period` is what should be heard, `delay` that of the open end, `rate` the
    /// number of samples per second. Returns the sound outside and the hiss of the air.
    #[inline]
    pub fn tick(&mut self, family: Family, period: f32, delay: f32, b: &Blow, wide: (f32, f32), rng: &mut Rng) -> f32 {
        let white = rng.both();
        let hiss = self.hiss.low(white, wide.0);
        let round = period * self.ear;
        let out = match family {
            Family::Jet | Family::Closed => {
                let closed = family == Family::Closed;
                let x = if closed {
                    -self.line.read((round * 0.5 - delay - 1.0).max(1.0))
                } else {
                    self.line.read((round - delay - 1.0).max(1.0))
                };
                let tap = if b.over > 0.0 || (b.over < 0.0 && !closed) {
                    let short = if closed {
                        -self.line.read((round / 6.0 - delay - 1.0).max(1.0))
                    } else {
                        self.line.read((round * 0.5 - delay - 1.0).max(1.0))
                    };
                    x + (short - x) * b.over
                } else {
                    x
                };
                self.low += (x - self.low) * b.cut;
                let mut at = tap + b.noise * hiss;
                if b.seed > 0.0 {
                    self.phase = (self.phase + 1.0 / period).fract();
                    at += b.seed * sine(self.phase);
                }
                at *= b.drive;
                // The lips aim beside the edge by a share of the swing. That makes the even partials
                // and keeps them at every loudness. The jet cannot swing further than all the way in
                // or out.
                self.swing += (at.abs() - self.swing) * wide.1;
                at += b.offset * 1.57 * self.swing;
                let s = at / (1.0 + at * at).sqrt();
                self.dc += (s - self.dc) * wide.1;
                let push = (s - self.dc) * b.lips * b.press;
                let quiet = b.keep * self.low;
                self.line.push(if quiet.abs() + push.abs() < 1e-15 { 0.0 } else { quiet + push });
                x
            }
            Family::Reed => {
                let back = self.line.read((round * 0.5 - delay - 1.0).max(1.0));
                self.low += (back - self.low) * b.cut;
                let from = -self.low * b.keep;
                let mouth = b.press * (1.0 + b.noise * hiss);
                let d = mouth - 2.0 * from;
                let zh = b.lips * self.reed.0.max(0.0);
                let (flow, drop) = if d >= 0.0 {
                    let w = 0.5 * ((zh * zh + 4.0 * d).sqrt() - zh);
                    (zh * w, w * w)
                } else {
                    let w = 0.5 * ((zh * zh - 4.0 * d).sqrt() - zh);
                    (-zh * w, -w * w)
                };
                // The reed follows the pressure with its own weight.
                let (w, damp) = b.edges;
                self.reed.1 += w * w * ((1.0 - drop) - self.reed.0) - damp * w * self.reed.1;
                self.reed.0 = (self.reed.0 + self.reed.1).min(3.0);
                if self.reed.0 < 0.0 {
                    self.reed = (0.0, self.reed.1.max(0.0));
                }
                self.line.push(from + flow);
                back - self.low * b.keep
            }
            Family::Cone => {
                self.phase += 1.0 / period * (1.0 + self.shiver);
                if self.phase >= 1.0 {
                    self.phase -= 1.0;
                    // No two rounds are quite the same.
                    self.shiver = 0.0035 * b.noise.min(2.0) * rng.both();
                }
                let shut = b.lips;
                let (c, o) = (shut * b.edges.0, shut * b.edges.1);
                let ease = |t: f32| {
                    let t = t.clamp(0.0, 1.0);
                    t * t * (3.0 - 2.0 * t)
                };
                let dip = ease(self.phase / c) - ease((self.phase - shut) / o);
                let open = 1.0 - dip;
                let push = b.press * (shut * (1.0 + 0.5 * (b.edges.1 - b.edges.0)) - dip) + b.noise * hiss * open * open * b.press;
                let x = self.line.read((period - delay - 1.0).max(1.0));
                self.low += (x - self.low) * b.cut;
                let y = push + b.keep * self.low;
                self.line.push(if y.abs() < 1e-15 { 0.0 } else { y });
                y
            }
        };
        if family != Family::Cone {
            // Listens for the moments in which its own wave rises through the middle.
            self.smooth += (out - self.smooth) * (9.0 / period).min(1.0);
            self.since += 1.0;
            if self.last < 0.0 && self.smooth >= 0.0 {
                let part = self.last / (self.last - self.smooth);
                let heard = self.since - 1.0 + part;
                if heard > 0.6 * period {
                    if heard < 1.6 * period {
                        self.count += 1;
                        self.span += heard;
                        self.goal += period;
                    } else {
                        self.count = 0;
                        self.span = 0.0;
                        self.goal = 0.0;
                    }
                    self.since = 1.0 - part;
                }
            }
            self.last = self.smooth;
        }
        out
    }

    /// Corrects the length by what was heard during at least `samples`.
    pub fn tune(&mut self, samples: f32) {
        if self.span < samples || self.count < 4 {
            return;
        }
        let off = self.goal / self.span;
        if (off - 1.0).abs() < 0.08 {
            self.ear = (self.ear * off.powf(0.6)).clamp(0.90, 1.10);
        }
        self.span = 0.0;
        self.goal = 0.0;
        self.count = 0;
    }
}

/// Coefficient of a one-pole low-pass.
pub fn low(freq: f32, rate: f32) -> f32 {
    corner(freq, rate)
}
