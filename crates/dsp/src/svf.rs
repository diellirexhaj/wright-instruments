//! A filter that can be swept fast without clicks or blowing up.

/// Low-pass, band-pass and high-pass at once, after Simper's trapezoidal state variable filter.
#[derive(Clone, Copy, Debug, Default)]
pub struct Svf {
    a: f32,
    b: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Tune {
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

impl Tune {
    /// `resonance` from 0 (none) to 1 (on the edge of ringing for ever).
    #[inline]
    pub fn new(freq: f32, resonance: f32, rate: f32) -> Self {
        Self::with_k(freq, 2.0 - 1.98 * resonance.clamp(0.0, 1.0), rate)
    }

    #[inline]
    pub fn q(freq: f32, q: f32, rate: f32) -> Self {
        Self::with_k(freq, 1.0 / q.max(0.05), rate)
    }

    #[inline]
    fn with_k(freq: f32, k: f32, rate: f32) -> Self {
        let g = (std::f32::consts::PI * (freq / rate).clamp(0.0001, 0.49)).tan();
        let a1 = 1.0 / (1.0 + g * (g + k));
        Self { k, a1, a2: g * a1, a3: g * g * a1 }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Out {
    pub low: f32,
    pub band: f32,
    pub high: f32,
}

impl Svf {
    #[inline]
    pub fn tick(&mut self, x: f32, t: &Tune) -> Out {
        let v3 = x - self.b;
        let v1 = t.a1 * self.a + t.a2 * v3;
        let v2 = self.b + t.a2 * self.a + t.a3 * v3;
        self.a = 2.0 * v1 - self.a;
        self.b = 2.0 * v2 - self.b;
        Out { low: v2, band: v1 * t.k, high: x - t.k * v1 - v2 }
    }

    pub fn settle(&mut self) {
        if self.a.abs() < 1e-18 {
            self.a = 0.0;
        }
        if self.b.abs() < 1e-18 {
            self.b = 0.0;
        }
        if !self.a.is_finite() || !self.b.is_finite() {
            *self = Self::default();
        }
    }
}

/// A transistor ladder: four poles with saturation in each, solved without a unit delay for the
/// linear part.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ladder {
    s: [f32; 4],
}

impl Ladder {
    /// `g` is `tan(pi f / rate)`, `res` 0 to about 1.1 (it sings above 1). Returns the output of
    /// each pole, so that any slope can be mixed.
    #[inline]
    pub fn tick(&mut self, x: f32, g: f32, res: f32) -> [f32; 4] {
        let h = g / (1.0 + g);
        let k = 4.0 * res;
        let fixed = |s: f32| s / (1.0 + g);
        let sum = h * h * h * fixed(self.s[0]) + h * h * fixed(self.s[1]) + h * fixed(self.s[2]) + fixed(self.s[3]);
        let mut u = (x - k * sum) / (1.0 + k * h * h * h * h);
        u = crate::soft(u);
        let mut out = [0.0; 4];
        for (s, o) in self.s.iter_mut().zip(&mut out) {
            let v = (u - *s) * h;
            let y = v + *s;
            *s = y + v;
            *o = y;
            u = y;
        }
        out
    }

    pub fn settle(&mut self) {
        for s in &mut self.s {
            if s.abs() < 1e-18 || !s.is_finite() {
                *s = 0.0;
            }
        }
    }
}
