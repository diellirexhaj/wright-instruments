//! The clipper of transistors and diodes, at half the price.

/// A knee between two limits that stay where they are, so that half of the work of the last step can
/// be used again. Like the clippers of wright-dsp it gives the mean of the curve between two inputs.
#[derive(Clone, Copy, Debug, Default)]
pub struct Knee {
    x: f64,
    sum: f64,
}

impl Knee {
    #[inline]
    pub fn tick(&mut self, x: f64, pos: f64, neg: f64, knee: f64) -> f64 {
        let (u, limit, sign) = if x >= 0.0 { (x, pos, 1.0) } else { (-x, neg, -1.0) };
        let (start, end) = (limit * (1.0 - knee), limit * (1.0 + knee));
        let c = 1.0 / (12.0 * knee * limit);
        let v = u.min(end);
        let over = (v - start).max(0.0);
        // The curve and the area below it.
        let y = v - 3.0 * c * over * over;
        let sum = 0.5 * v * v - c * over * over * over + limit * (u - v);
        let d = x - self.x;
        let mean = if d.abs() < 1e-6 { sign * y } else { ((sum - self.sum) / d).clamp(-neg, pos) };
        self.x = x;
        self.sum = sum;
        mean
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::clip::KneeClip;

    #[test]
    fn gives_the_same_as_the_clipper_of_wright_dsp() {
        let (mut a, mut b) = (Knee::default(), KneeClip::default());
        let mut worst = 0f64;
        for i in 0..20_000 {
            let x = 3.0 * (i as f64 * 0.013).sin() * (i as f64 * 0.0007).cos();
            worst = worst.max((a.tick(x, 0.9, 0.6, 0.3) - b.tick(x, 0.9, 0.6, 0.3)).abs());
        }
        assert!(worst < 1e-6, "{worst}");
    }
}
