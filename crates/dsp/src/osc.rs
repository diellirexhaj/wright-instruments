//! Oscillators without audible aliasing.

use std::f32::consts::TAU;

/// Rounds the corner of a jump at phase 0.
#[inline]
pub fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// A phase between 0 and 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Phase(pub f32);

impl Phase {
    #[inline]
    pub fn step(&mut self, dt: f32) -> f32 {
        self.0 += dt;
        self.0 -= self.0.floor();
        self.0
    }
}

#[inline]
pub fn saw(t: f32, dt: f32) -> f32 {
    2.0 * t - 1.0 - blep(t, dt)
}

/// `width` between 0 and 1. The result has no direct current.
#[inline]
pub fn pulse(t: f32, dt: f32, width: f32) -> f32 {
    let w = width.clamp(0.02, 0.98);
    let u = t - w + if t < w { 1.0 } else { 0.0 };
    (if t < w { 1.0 } else { -1.0 }) + blep(t, dt) - blep(u, dt) - (2.0 * w - 1.0)
}

#[inline]
pub fn triangle(t: f32) -> f32 {
    1.0 - 4.0 * (t - 0.5).abs()
}

/// Added to a number of ordinary size and taken away again, it leaves the nearest whole number.
/// `floor` is a call into the system library on ordinary processors and keeps the compiler from
/// calculating several samples at once.
const WHOLE: f32 = 12_582_912.0;

/// A sine from a phase of any size, good to about -100 dB and quick to calculate many at once.
#[inline]
pub fn sine(t: f32) -> f32 {
    let t = t - ((t + WHOLE) - WHOLE);
    // Folds into a quarter, then a short odd series.
    let a = if t > 0.25 {
        0.5 - t
    } else if t < -0.25 {
        -0.5 - t
    } else {
        t
    };
    let x = a * TAU;
    let y = x * x;
    x * (1.0 + y * (-0.166_666_57 + y * (0.008_333_03 + y * (-0.000_198_07 + y * 2.6e-6))))
}

/// Slow waves for modulation. `shape`: 0 sine, 1 triangle, 2 saw up, 3 saw down, 4 square.
#[inline]
pub fn slow(shape: usize, t: f32) -> f32 {
    let t = t - t.floor();
    match shape {
        0 => sine(t),
        1 => triangle((t + 0.25).fract()),
        2 => 2.0 * t - 1.0,
        3 => 1.0 - 2.0 * t,
        _ => {
            if t < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_quick_sine_is_a_sine() {
        for k in 0..1000 {
            let t = k as f32 * 0.0137 - 5.0;
            assert!((sine(t) - (t as f64 * std::f64::consts::TAU).sin() as f32).abs() < 2e-5, "{t}");
        }
    }

    #[test]
    fn rounding_without_floor_gives_the_same_sine() {
        // As it was written before, for phases up to four million turns.
        let slow = |t: f32| {
            let t = t - (t + 0.5).floor();
            let a = if t > 0.25 {
                0.5 - t
            } else if t < -0.25 {
                -0.5 - t
            } else {
                t
            };
            let x = a * TAU;
            let y = x * x;
            x * (1.0 + y * (-0.166_666_57 + y * (0.008_333_03 + y * (-0.000_198_07 + y * 2.6e-6))))
        };
        for bits in (0..4_000_000f32.to_bits()).step_by(997) {
            let t = f32::from_bits(bits);
            assert!(sine(t) == slow(t) && sine(-t) == slow(-t), "{t}: {} {}", sine(t), slow(t));
        }
    }
}
