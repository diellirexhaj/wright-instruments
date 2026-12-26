//! A piece of string or of tube in which a wave travels.

const LEAST: usize = 64;

/// How long the lines of all players have to be. It grows at once and shrinks after a while,
/// because nobody plays the lowest note all the time.
#[derive(Clone, Copy, Debug, Default)]
pub struct Length {
    now: usize,
    calm: u32,
}

impl Length {
    /// A few seconds, counted in slices.
    const PATIENCE: u32 = 6000;

    /// A wave of `n` samples has to fit. Returns the length for [`Line::new`].
    pub fn at_least(&mut self, n: f32) -> usize {
        let size = (n as usize + 8).next_power_of_two().max(512) - 8;
        self.calm = if size < self.now { self.calm + 1 } else { 0 };
        if size > self.now || self.calm > Self::PATIENCE {
            (self.now, self.calm) = (size, 0);
        }
        self.now
    }
}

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

    /// Goes on with the wave of a line of another length, as much of it as there is room for.
    pub fn follow(&mut self, old: &Line) {
        let size = (old.mask + 1).min(self.data.len());
        for back in 0..size {
            self.data[size - 1 - back] = old.data[old.at.wrapping_sub(back) & old.mask];
        }
        (self.at, self.mask) = (size - 1, size - 1);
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
    fn a_line_of_another_length_goes_on() {
        let mut old = Line::new(500);
        old.fit(400);
        (0..900).for_each(|k| old.push(k as f32));
        let heard = [1.0, 60.5, 200.0].map(|d| old.read(d));
        assert_eq!((heard[0], heard[2]), (898.0, 699.0));
        for size in [250, 500, 3000] {
            let mut new = Line::new(size);
            new.follow(&old);
            assert_eq!([1.0, 60.5, 200.0].map(|d| new.read(d)), heard);
            new.fit(size.min(600));
            assert_eq!([1.0, 60.5, 200.0].map(|d| new.read(d)), heard);
        }
        let mut length = Length::default();
        assert_eq!((length.at_least(300.0), length.at_least(900.0), length.at_least(300.0)), (504, 1016, 1016));
        (0..Length::PATIENCE).for_each(|_| _ = length.at_least(300.0));
        assert_eq!(length.at_least(300.0), 504);
    }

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
