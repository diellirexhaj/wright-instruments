//! Twice the rate and back, for two channels at once.

use std::f64::consts::PI;

const L: usize = 4;
type Four = [f32; 4];

/// Halves of an elliptic half-band filter made of all-passes. The lanes are left and right of the
/// first path, then of the second one.
#[derive(Clone, Copy)]
struct Chain {
    m: [Four; L + 1],
}

impl Chain {
    #[inline(always)]
    fn step(&mut self, c: &[Four; L], mut x: Four) -> Four {
        for i in 0..L {
            let mut y = [0f32; 4];
            for k in 0..4 {
                y[k] = c[i][k] * (x[k] - self.m[i + 1][k]) + self.m[i][k];
            }
            self.m[i] = x;
            x = y;
        }
        self.m[L] = x;
        x
    }

    fn settle(&mut self) {
        for m in self.m.iter_mut().flatten() {
            if m.abs() < 1e-15 || !m.is_finite() {
                *m = 0.0;
            }
        }
    }
}

#[derive(Clone)]
pub struct Half {
    c: [Four; L],
    up: Chain,
    down: Chain,
}

impl Default for Half {
    fn default() -> Self {
        // After Valenzuela and Constantinides (1983): passes up to 0.43 of the slow rate.
        let k = ((1.0 - 2.0 * 0.034) * PI / 4.0).tan().powi(2);
        let root = (1.0 - k * k).powf(0.25);
        let e = 0.5 * (1.0 - root) / (1.0 + root);
        let q = e * (1.0 + 2.0 * e.powi(4) + 15.0 * e.powi(8) + 150.0 * e.powi(12));
        let order = (4 * L + 1) as f64;
        let one = |number: usize| {
            let angle = (number + 1) as f64 * PI / order;
            let sign = |j: i32| if j % 2 == 0 { 1.0 } else { -1.0 };
            let above: f64 = (0..12).map(|j| sign(j) * q.powi(j * (j + 1)) * ((2 * j + 1) as f64 * angle).sin()).sum();
            let below: f64 = (1..12).map(|j| sign(j) * q.powi(j * j) * ((2 * j) as f64 * angle).cos()).sum();
            let w = (above * q.powf(0.25) / (0.5 + below)).powi(2);
            let x = ((1.0 - w * k) * (1.0 - w / k)).sqrt() / (1.0 + w);
            ((1.0 - x) / (1.0 + x)) as f32
        };
        let c = std::array::from_fn(|i| {
            let (a, b) = (one(2 * i), one(2 * i + 1));
            [a, a, b, b]
        });
        Self { c, up: Chain { m: [[0.0; 4]; L + 1] }, down: Chain { m: [[0.0; 4]; L + 1] } }
    }
}

impl Half {
    /// One pair in, two pairs out, the earlier one first.
    #[inline]
    pub fn up(&mut self, l: f32, r: f32) -> [(f32, f32); 2] {
        let y = self.up.step(&self.c, [l, r, l, r]);
        [(y[0], y[1]), (y[2], y[3])]
    }

    #[inline]
    pub fn down(&mut self, first: (f32, f32), second: (f32, f32)) -> (f32, f32) {
        let y = self.down.step(&self.c, [second.0, second.1, first.0, first.1]);
        (0.5 * (y[0] + y[2]), 0.5 * (y[1] + y[3]))
    }

    pub fn settle(&mut self) {
        self.up.settle();
        self.down.settle();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_audible_passes_and_the_rest_does_not_fold_back() {
        let level = |f: f64| {
            let mut h = Half::default();
            let mut top = 0f32;
            let at = |n: usize| (2.0 * PI * f * n as f64 / 96_000.0).sin() as f32;
            for n in 0..20_000 {
                let y = h.down((at(2 * n), 0.0), (at(2 * n + 1), 0.0));
                if n > 10_000 {
                    top = top.max(y.0.abs());
                }
            }
            20.0 * top.log10()
        };
        for f in [100.0, 5000.0, 20_000.0] {
            assert!(level(f).abs() < 0.1, "{f}: {}", level(f));
        }
        for f in [28_000.0, 33_000.0, 45_000.0] {
            assert!(level(f) < -80.0, "{f}: {}", level(f));
        }
    }
}
