//! Curves that bend a wave. Each is a table together with its area, so that every curve, also a
//! drawn one, can be run with the mean between two samples instead of the value at one. That
//! takes away most of what would fold back from above half the sample rate.

/// The tables go from minus to plus this input; beyond it the curve stays where it is.
pub const REACH: f64 = 8.0;
const POINTS: usize = 4096;

#[derive(Clone, Debug, Default)]
pub struct Shape {
    /// Value, area up to this point.
    data: Vec<(f64, f64)>,
}

impl Shape {
    pub fn new(f: impl Fn(f64) -> f64) -> Self {
        let step = 2.0 * REACH / POINTS as f64;
        let mut area = 0.0;
        let mut last = f(-REACH);
        let data = (0..=POINTS)
            .map(|i| {
                let y = f(-REACH + step * i as f64);
                if i > 0 {
                    area += 0.5 * (last + y) * step;
                }
                last = y;
                (y, area)
            })
            .collect();
        Self { data }
    }

    /// Changes the table in place, for a curve that is drawn while it sounds.
    pub fn redraw(&mut self, f: impl Fn(f64) -> f64) {
        let step = 2.0 * REACH / POINTS as f64;
        let mut area = 0.0;
        let mut last = f(-REACH);
        for (i, slot) in self.data.iter_mut().enumerate() {
            let y = f(-REACH + step * i as f64);
            if i > 0 {
                area += 0.5 * (last + y) * step;
            }
            last = y;
            *slot = (y, area);
        }
    }

    #[inline]
    fn place(x: f64) -> (usize, f64) {
        let p = (x + REACH) * (POINTS as f64 / (2.0 * REACH));
        let k = (p as usize).min(POINTS - 1);
        (k, p - k as f64)
    }

    #[inline]
    pub fn at(&self, x: f64) -> f64 {
        if x <= -REACH {
            return self.data[0].0;
        }
        if x >= REACH {
            return self.data[POINTS].0;
        }
        let (k, t) = Self::place(x);
        let (a, b) = (self.data[k].0, self.data[k + 1].0);
        a + (b - a) * t
    }

    /// Area under the curve from the left end of the table to `x`.
    #[inline]
    fn area(&self, x: f64) -> f64 {
        if x <= -REACH {
            return (x + REACH) * self.data[0].0;
        }
        if x >= REACH {
            let (y, a) = self.data[POINTS];
            return a + (x - REACH) * y;
        }
        let step = 2.0 * REACH / POINTS as f64;
        let (k, t) = Self::place(x);
        let ((a, sum), (b, _)) = (self.data[k], self.data[k + 1]);
        sum + step * t * (a + 0.5 * (b - a) * t)
    }
}

/// Runs a wave through a [`Shape`].
#[derive(Clone, Copy, Debug, Default)]
pub struct Bender {
    x: f64,
    area: f64,
}

impl Bender {
    /// After the shape has changed.
    pub fn settle(&mut self, s: &Shape) {
        self.area = s.area(self.x);
    }

    #[inline]
    pub fn tick(&mut self, s: &Shape, x: f64) -> f64 {
        let area = s.area(x);
        let (x0, a0) = (self.x, self.area);
        self.x = x;
        self.area = area;
        let d = x - x0;
        if d.abs() < 1e-4 { s.at(0.5 * (x + x0)) } else { (area - a0) / d }
    }
}

/// Smooth, with its own limit for each half of the wave.
pub fn soft(x: f64, up: f64, down: f64) -> f64 {
    let l = if x >= 0.0 { up } else { down };
    x / (1.0 + (x / l) * (x / l)).sqrt()
}

/// Straight up to a corner; `knee` rounds it.
pub fn corner(x: f64, up: f64, down: f64, knee: f64) -> f64 {
    let (u, l, s) = if x >= 0.0 { (x, up, 1.0) } else { (-x, down, -1.0) };
    let start = l * (1.0 - knee);
    s * if u <= start {
        u
    } else if u < l * (1.0 + knee) {
        u - (u - start) * (u - start) / (4.0 * knee * l)
    } else {
        l
    }
}

/// Runs back and forth between the walls.
pub fn fold(x: f64) -> f64 {
    let t = (x + 1.0).rem_euclid(4.0);
    if t < 2.0 { t - 1.0 } else { 3.0 - t }
}

/// Opens only when the wave is strong enough.
pub fn starved(x: f64, dead: f64) -> f64 {
    let u = (x.abs() - dead).max(0.0);
    x.signum() * u * u / (u + 0.12)
}

/// Even steps.
pub fn steps(x: f64, count: f64) -> f64 {
    (x * count).round() / count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shape_gives_its_curve_back() {
        let s = Shape::new(|x| x.tanh());
        for x in [-9.0, -3.3, -0.4, 0.0, 0.123, 1.0, 5.0, 20.0] {
            assert!((s.at(x) - f64::tanh(x.clamp(-REACH, REACH))).abs() < 1e-5, "{x}");
        }
        // Slow waves come out as the curve says, however far they go.
        let mut b = Bender::default();
        b.settle(&s);
        for i in 0..20_000 {
            let x = 12.0 * (i as f64 * 0.002).sin();
            let y = b.tick(&s, x);
            assert!((y - (x.clamp(-REACH, REACH)).tanh()).abs() < 0.02, "{i}");
        }
    }

    #[test]
    fn the_mean_folds_less_back() {
        // A loud 5 kHz sine through a hard corner at 48 kHz: 13 times the pitch is 65 kHz, which
        // comes back at 17 kHz.
        let s = Shape::new(|x| x.clamp(-1.0, 1.0));
        let wave = |i: usize| 8.0 * (std::f64::consts::TAU * 5000.0 * i as f64 / 48_000.0 + 0.1).sin();
        let mut b = Bender::default();
        let plain: Vec<f64> = (0..48_000).map(|i| s.at(wave(i))).collect();
        let mean: Vec<f64> = (0..48_000).map(|i| b.tick(&s, wave(i))).collect();
        let level = |x: &[f64], f| wright_dsp::spectrum::tone_level(&x[4800..], f, 48_000.0);
        let (a, b) = (level(&plain, 17_000.0), level(&mean, 17_000.0));
        assert!(b < a - 8.0, "{a} dB without, {b} dB with the mean");
    }
}
