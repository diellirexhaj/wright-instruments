//! Overtones, as valves, diodes and transformers add them.

/// Overtones at the inner rate. Soft sounds pass unchanged.
#[derive(Clone, Copy, Default)]
pub struct Paint {
    low: [f32; 2],
}

#[inline]
fn round_off(x: f32) -> f32 {
    x / (1.0 + x * x).sqrt()
}

impl Paint {
    /// `kind` from 1: tube, diode, bright, iron. `heat` is a gain, `k` the speed of the filter that
    /// tells the lows from the highs: 160 Hz, for the bright kind 3 kHz.
    #[inline]
    pub fn dab(&mut self, kind: usize, x: f32, c: usize, heat: f32, k: f32) -> f32 {
        match kind {
            1 => {
                // The bias bends one side more than the other.
                const BIAS: f32 = 0.3;
                let at = BIAS / (1.0f32 + BIAS * BIAS).sqrt();
                let slope = (1.0f32 + BIAS * BIAS).powf(-1.5);
                (round_off(x * heat * 0.7 + BIAS) - at) / (slope * heat * 0.7)
            }
            2 => {
                let y = x * heat;
                x / (1.0 + y * y * y.abs()).cbrt()
            }
            3 => {
                self.low[c] += (x - self.low[c]) * k;
                let high = x - self.low[c];
                self.low[c] + round_off(high * heat * 2.0) / (heat * 2.0) * (1.0 + 0.1 * heat.min(6.0))
            }
            _ => {
                self.low[c] += (x - self.low[c]) * k;
                x - self.low[c] + round_off(self.low[c] * heat) / heat
            }
        }
    }
}
