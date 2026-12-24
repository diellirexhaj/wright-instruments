//! Where the sound stands: simple panning, or a round head with two ears.

use wright_dsp::delay::Line;
use wright_dsp::{Pole, corner};

#[derive(Clone, Copy, Debug)]
pub enum Weights {
    Mix([f32; 4]),
    Head,
}

impl Weights {
    pub fn new(kind: usize, pan: f32) -> Self {
        let quarter = std::f32::consts::FRAC_PI_2;
        match kind {
            0 => Self::Mix([1.0 - pan.max(0.0), 0.0, 0.0, 1.0 + pan.min(0.0)]),
            // What is on the far side moves over instead of getting lost.
            1 => {
                let (s, c) = (pan.abs() * quarter).sin_cos();
                if pan >= 0.0 { Self::Mix([c, 0.0, s, 1.0]) } else { Self::Mix([1.0, s, 0.0, c]) }
            }
            _ => Self::Head,
        }
    }
}

/// Radius of a head and the speed of sound.
const RADIUS: f32 = 0.0875;
const SOUND: f32 = 343.0;

/// How strongly the highs reach an ear, seen from which the sound comes at this angle. After the
/// model of a stiff ball by Brown and Duda.
pub fn highs(angle: f32) -> f32 {
    1.05 + 0.95 * (angle.to_degrees() * 1.2).to_radians().cos()
}

/// How much later than in the middle of the head the sound arrives at an ear, in seconds.
pub fn arrives(angle: f32) -> f32 {
    let quarter = std::f32::consts::FRAC_PI_2;
    RADIUS / SOUND * if angle < quarter { -angle.cos() } else { angle - quarter }
}

/// Reads between samples, from no delay at all.
#[inline]
pub fn later(line: &Line, delay: f32) -> f32 {
    if delay < 1.0 { line.read(delay) } else { line.curve(delay) }
}

pub struct Head {
    rate: f32,
    line: Line,
    poles: [Pole; 2],
    gain: [f32; 2],
    delay: [f32; 2],
    to: ([f32; 2], [f32; 2]),
    k: f32,
    wide: f32,
    level: f32,
}

impl Head {
    pub fn new(rate: f32) -> Self {
        let ahead = highs(std::f32::consts::FRAC_PI_2);
        let k = corner(2.0 * SOUND / RADIUS / ahead / std::f32::consts::TAU, rate);
        Self {
            rate,
            line: Line::new((0.002 * rate) as usize + 8),
            poles: Default::default(),
            gain: [1.0; 2],
            delay: [0.0; 2],
            to: ([1.0; 2], [0.0; 2]),
            k,
            wide: 1.0,
            level: 1.0,
        }
    }

    /// From -1, at the left ear, to 1, at the right ear.
    pub fn aim(&mut self, pan: f32) {
        let quarter = std::f32::consts::FRAC_PI_2;
        let angle = pan * quarter;
        for (c, at) in [quarter + angle, quarter - angle].into_iter().enumerate() {
            self.to.0[c] = highs(at) / highs(quarter);
            self.to.1[c] = arrives(at) * self.rate;
        }
        self.wide = 1.0 - 0.8 * pan.abs();
        self.level = 1.0 - 0.25 * pan.abs();
    }

    #[inline]
    pub fn tick(&mut self, m: f32, s: f32) -> [f32; 2] {
        self.line.push(m);
        // The nearer ear hears it at once, the other one later.
        let least = self.delay[0].min(self.delay[1]);
        std::array::from_fn(|c| {
            self.gain[c] += (self.to.0[c] - self.gain[c]) * 0.002;
            self.delay[c] += (self.to.1[c] - self.delay[c]) * 0.002;
            let x = later(&self.line, self.delay[c] - least);
            let low = self.poles[c].low(x, self.k);
            let side = if c == 0 { s } else { -s };
            (self.gain[c] * x + (1.0 - self.gain[c]) * low) * self.level + side * self.wide
        })
    }
}
