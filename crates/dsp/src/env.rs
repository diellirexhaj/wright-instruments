//! Envelopes.

use crate::glide;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Stage {
    #[default]
    Off,
    Attack,
    Hold,
    Decay,
    Release,
}

/// Attack, hold, decay, sustain and release with the curves of an analogue envelope. Times are
/// seconds.
#[derive(Clone, Copy, Debug)]
pub struct Shape {
    pub attack: f32,
    pub hold: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
}

impl Shape {
    pub fn new(attack: f32, decay: f32, sustain: f32, release: f32) -> Self {
        Self { attack, hold: 0.0, decay, sustain, release }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Env {
    stage: Stage,
    value: f32,
    held: f32,
}

impl Env {
    pub fn on(&mut self) {
        self.stage = Stage::Attack;
        self.held = 0.0;
    }

    /// Starts from zero, for sounds that need the same attack each time.
    pub fn restart(&mut self) {
        self.value = 0.0;
        self.on();
    }

    pub fn off(&mut self) {
        if self.stage != Stage::Off {
            self.stage = Stage::Release;
        }
    }

    pub fn kill(&mut self) {
        *self = Self::default();
    }

    pub fn is_on(&self) -> bool {
        self.stage != Stage::Off
    }

    pub fn is_held(&self) -> bool {
        !matches!(self.stage, Stage::Off | Stage::Release)
    }

    pub fn value(&self) -> f32 {
        self.value
    }

    /// Advances by `steps` samples at `rate` and returns the new value.
    #[inline]
    pub fn step(&mut self, s: &Shape, steps: f32, rate: f32) -> f32 {
        let rate = rate / steps;
        match self.stage {
            Stage::Off => {}
            Stage::Attack => {
                // Aims above the top, so that it gets there in time and with a natural bend.
                self.value += (1.25 - self.value) * glide(s.attack.max(0.0005) * 0.62, rate);
                if self.value >= 1.0 {
                    self.value = 1.0;
                    self.stage = if s.hold > 0.0 { Stage::Hold } else { Stage::Decay };
                }
            }
            Stage::Hold => {
                self.held += 1.0 / rate;
                if self.held >= s.hold {
                    self.stage = Stage::Decay;
                }
            }
            Stage::Decay => {
                self.value += (s.sustain - self.value) * glide(s.decay.max(0.001) * 0.25, rate);
                if s.sustain <= 0.0001 && self.value < 0.0001 {
                    self.kill();
                }
            }
            Stage::Release => {
                self.value -= self.value * glide(s.release.max(0.002) * 0.2, rate);
                if self.value < 0.00005 {
                    self.kill();
                }
            }
        }
        self.value
    }
}

/// Follows how loud a signal is.
#[derive(Clone, Copy, Debug, Default)]
pub struct Follower(pub f32);

impl Follower {
    #[inline]
    pub fn tick(&mut self, x: f32, up: f32, down: f32) -> f32 {
        let x = x.abs();
        self.0 += (x - self.0) * if x > self.0 { up } else { down };
        if self.0 < 1e-12 {
            self.0 = 0.0;
        }
        self.0
    }
}
