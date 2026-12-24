//! A piece of string or of tube in which a wave travels.

const LEAST: usize = 64;

#[derive(Clone)]
pub struct Line {
    pub data: Vec<f32>,
    pub at: usize,
    pub mask: usize,
}

impl Line {
    pub fn new(n: usize) -> Self {
        let size = (n + 8).next_power_of_two();
        Self { data: vec![0.0; size], at: 0, mask: size.min(LEAST) - 1 }
    }

    pub fn clear(&mut self) {
        self.data[..=self.mask].fill(0.0);
        self.at = 0;
        self.mask = self.data.len().min(LEAST) - 1;
    }

    /// Makes room for a wave of `n` samples. A short string turns round in a small ring, so that a
    /// whole orchestra fits into the fast memory of the processor.
    pub fn fit(&mut self, n: usize) {
        while self.mask < n + 6 && self.mask + 1 < self.data.len() {
            let size = self.mask + 1;
            // What lies behind the present moment moves up with the end of the ring.
            self.data.copy_within(self.at + 1..size, size + self.at + 1);
            self.data[self.at + 1..=size + self.at].fill(0.0);
            self.mask = 2 * size - 1;
        }
    }

    /// The ring itself and the place of the newest sample.
    pub fn ring(&mut self) -> (&mut [f32], usize) {
        (&mut self.data[..=self.mask], self.at)
    }

    #[inline]
    pub fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & self.mask;
        self.data[self.at] = x;
    }

    /// Third-order interpolation; `d` is at least 1.
    #[inline]
    pub fn read(&self, d: f32) -> f32 {
        let n = d as usize;
        let f = d - n as f32;
        // Cut to the ring first: then no index can lie outside and nothing has to be checked.
        let ring = &self.data[..=self.mask];
        if ring.is_empty() {
            return 0.0;
        }
        let m = ring.len() - 1;
        let i = self.at.wrapping_sub(n - 1);
        let (a, b, c, e) = (ring[i & m], ring[i.wrapping_sub(1) & m], ring[i.wrapping_sub(2) & m], ring[i.wrapping_sub(3) & m]);
        // Lagrange keeps the level of the treble steadier than a spline.
        let (p, q, r) = (f + 1.0, f - 1.0, f - 2.0);
        -a * f * q * r * (1.0 / 6.0) + b * p * q * r * 0.5 - c * p * f * r * 0.5 + e * p * f * q * (1.0 / 6.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growing_keeps_the_wave() {
        let mut line = Line::new(1000);
        let mut long = Line::new(1000);
        long.fit(1000);
        for k in 0..900 {
            line.fit(k / 3);
            let x = (k as f32 * 0.1).sin();
            line.push(x);
            long.push(x);
            for d in [1.0, 7.3, (k / 3) as f32] {
                assert!((line.read(d.max(1.0)) - long.read(d.max(1.0))).abs() < 1e-6, "{k} {d}");
            }
        }
    }
}
