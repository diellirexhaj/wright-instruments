//! Delay lines.

/// A ring of samples that can be read at any distance, also between two samples.
#[derive(Clone, Debug)]
pub struct Line {
    data: Vec<f32>,
    mask: usize,
    at: usize,
}

impl Line {
    /// Room for at least `samples`.
    pub fn new(samples: usize) -> Self {
        let size = (samples + 8).next_power_of_two();
        Self { data: vec![0.0; size], mask: size - 1, at: 0 }
    }

    pub fn longest(&self) -> f32 {
        (self.mask - 4) as f32
    }

    pub fn clear(&mut self) {
        self.data.fill(0.0);
    }

    #[inline]
    pub fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & self.mask;
        self.data[self.at] = if x.abs() < 1e-18 { 0.0 } else { x };
    }

    /// The sample that was pushed `n` pushes ago, 0 is the newest.
    #[inline]
    pub fn at(&self, n: usize) -> f32 {
        self.data[self.at.wrapping_sub(n) & self.mask]
    }

    /// Straight line between samples: quick, a little dull.
    #[inline]
    pub fn read(&self, delay: f32) -> f32 {
        let d = delay.clamp(0.0, self.longest());
        let n = d as usize;
        let f = d - n as f32;
        self.at(n) + (self.at(n + 1) - self.at(n)) * f
    }

    /// A curve through four samples: for pitch and modulation.
    #[inline]
    pub fn curve(&self, delay: f32) -> f32 {
        let d = delay.clamp(1.0, self.longest() - 2.0);
        let n = d as usize;
        let f = d - n as f32;
        let (a, b, c, e) = (self.at(n - 1), self.at(n), self.at(n + 1), self.at(n + 2));
        let c1 = 0.5 * (c - a);
        let c2 = a - 2.5 * b + 2.0 * c - 0.5 * e;
        let c3 = 0.5 * (e - a) + 1.5 * (b - c);
        ((c3 * f + c2) * f + c1) * f + b
    }
}

/// An all-pass that smears a sound without colouring it.
#[derive(Clone, Debug)]
pub struct Smear {
    line: Line,
    pub len: f32,
}

impl Smear {
    pub fn new(len: f32) -> Self {
        Self { line: Line::new(len as usize * 2 + 64), len }
    }

    #[inline]
    pub fn tick(&mut self, x: f32, g: f32, wobble: f32) -> f32 {
        let old = self.line.read(self.len - 1.0 + wobble);
        let v = x - g * old;
        self.line.push(v);
        old + g * v
    }

    pub fn clear(&mut self) {
        self.line.clear();
    }
}
