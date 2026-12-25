//! A tube that is blown, in three ways. Over an edge, as in a flute, the jet of air swings into the
//! tube and out of it and is driven by the wave that comes back. Through a reed on a cylinder, as in
//! a clarinet, the reed closes while the pressure in the mouthpiece is low, after Guillemain,
//! Kergomard and Voinier. Through a reed on a cone the closing takes a nearly constant time at every
//! pitch, which is where the formants of oboe, bassoon and saxophone come from (Voigt, Fricke):
//! there the pulses are formed first and the tube rings with them, because the tube alone would jump
//! between its registers.

use wright_dsp::corner;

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

/// What a tube is doing, apart from the wave in it.
#[derive(Clone, Copy)]
pub struct Pipe {
    pub low: f32,
    pub dc: f32,
    pub hiss: f32,
    /// Reed: how far it is open and how fast that changes.
    pub reed: (f32, f32),
    pub phase: f32,
    pub shiver: f32,
    /// Jet: how far it swings on average.
    pub swing: f32,
    /// Listening to itself.
    pub heard: f32,
    pub smooth: f32,
    pub since: f32,
    count: u32,
    span: f32,
    goal: f32,
    pub ear: f32,
}

impl Pipe {
    pub fn new() -> Self {
        Self {
            low: 0.0,
            dc: 0.0,
            hiss: 0.0,
            reed: (1.0, 0.0),
            phase: 0.0,
            shiver: 0.0,
            swing: 0.0,
            heard: 0.0,
            smooth: 0.0,
            since: 0.0,
            count: 0,
            span: 0.0,
            goal: 0.0,
            ear: 1.0,
        }
    }

    pub fn clear(&mut self) {
        self.low = 0.0;
        self.dc = 0.0;
        self.reed = (1.0, 0.0);
        self.phase = 0.0;
        self.swing = 0.0;
        self.forget();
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

    /// The wave rises through the middle between two samples, `last` and `now`, `since` samples after
    /// it did so before.
    pub fn hear(&mut self, last: f32, now: f32, since: &mut f32, period: f32) {
        let part = last / (last - now);
        let heard = *since - 1.0 + part;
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
            *since = 1.0 - part;
        }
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
