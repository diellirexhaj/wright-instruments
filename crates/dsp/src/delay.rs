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

/// Most samples that [`Line::curves`], [`Line::reads`] and [`Smear::run`] take at once.
pub const BLOCK: usize = 32;

/// How far the delays of a block may lie apart to be read from one copied piece.
const APART: usize = 64;

impl Line {
    /// Pushes several samples, the oldest first.
    pub fn pushes(&mut self, x: &[f32]) {
        let mut rest = x;
        while !rest.is_empty() {
            let from = (self.at + 1) & self.mask;
            let n = rest.len().min(self.data.len() - from);
            for (z, x) in self.data[from..from + n].iter_mut().zip(&rest[..n]) {
                *z = if x.abs() < 1e-18 { 0.0 } else { *x };
            }
            self.at = (self.at + n) & self.mask;
            rest = &rest[n..];
        }
    }

    /// `out[0]` is the sample that was pushed `from` pushes ago, newer ones follow.
    pub(crate) fn piece(&self, from: usize, out: &mut [f32]) {
        let a = self.at.wrapping_sub(from) & self.mask;
        let n = out.len().min(self.data.len() - a);
        let (one, two) = out.split_at_mut(n);
        one.copy_from_slice(&self.data[a..a + n]);
        two.copy_from_slice(&self.data[..two.len()]);
    }

    /// Four neighbours for each sample of a block, from the newest to the oldest, and the places
    /// between the middle two. `far` is the distance of the second of them.
    #[inline(always)]
    fn block<const N: usize>(&self, far: &[f32], ahead: usize, mut each: impl FnMut(usize, &[f32], usize)) {
        // Sample `i` of the block is read when `i` others have been pushed.
        let m = far.len().min(BLOCK);
        let mut n = [0i32; BLOCK];
        let (mut low, mut high) = (i32::MAX, 0);
        for (n, d) in n[..m].iter_mut().zip(far) {
            *n = *d as i32;
            low = low.min(*n);
            high = high.max(*n);
        }
        debug_assert!(low as usize + 1 >= m + ahead, "{low} is too near for a block of {m}");
        let mut piece = [0f32; BLOCK + APART + 4];
        let (low, high) = (low as usize, high as usize);
        let back = N - 1 - ahead;
        if high - low <= APART {
            let from = high + back;
            self.piece(from, &mut piece[..high - low + m + N - 1]);
            let mut i = 0;
            while i < m {
                let j = i + n[i..m].iter().take_while(|k| **k == n[i]).count();
                each(i, &piece[high - n[i] as usize + i..][..j - i + N - 1], j);
                i = j;
            }
        } else {
            for i in 0..m {
                let mut w = [0f32; N];
                for (k, w) in w.iter_mut().enumerate() {
                    *w = self.at(n[i] as usize + back - k - i);
                }
                each(i, &w, i + 1);
            }
        }
    }

    /// The same as [`Line::curve`] before each of the next pushes: `out[i]` is what `curve(delay[i])`
    /// says after `i` more samples. No delay may be shorter than one more than the block.
    pub fn curves(&self, delay: &[f32], out: &mut [f32]) {
        let m = delay.len();
        let top = self.longest() - 2.0;
        let mut far = [0f32; BLOCK];
        far[..m].iter_mut().zip(delay).for_each(|(f, d)| *f = d.clamp(1.0, top));
        let far = &far[..m];
        self.block::<4>(far, 1, |i, w, j| {
            let n = far[i] as i32 as f32;
            let (e, c, b, a) = (&w[..j - i], &w[1..][..j - i], &w[2..][..j - i], &w[3..][..j - i]);
            let (out, far) = (&mut out[i..j], &far[i..j]);
            for k in 0..j - i {
                let f = far[k] - n;
                let (a, b, c, e) = (a[k], b[k], c[k], e[k]);
                let c1 = 0.5 * (c - a);
                let c2 = a - 2.5 * b + 2.0 * c - 0.5 * e;
                let c3 = 0.5 * (e - a) + 1.5 * (b - c);
                out[k] = ((c3 * f + c2) * f + c1) * f + b;
            }
        });
    }

    /// The same as [`Line::read`] before each of the next pushes. No delay may be shorter than the block.
    pub fn reads(&self, delay: &[f32], out: &mut [f32]) {
        let m = delay.len();
        let top = self.longest();
        let mut far = [0f32; BLOCK];
        far[..m].iter_mut().zip(delay).for_each(|(f, d)| *f = d.clamp(0.0, top));
        let far = &far[..m];
        self.block::<2>(far, 0, |i, w, j| {
            let n = far[i] as i32 as f32;
            let (b, a) = (&w[..j - i], &w[1..][..j - i]);
            let (out, far) = (&mut out[i..j], &far[i..j]);
            for k in 0..j - i {
                out[k] = a[k] + (b[k] - a[k]) * (far[k] - n);
            }
        });
    }
}

/// An all-pass that smears a sound without colouring it.
#[derive(Clone, Debug)]
pub struct Smear {
    pub(crate) line: Line,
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

    /// The same as [`Smear::tick`] for several samples, at most [`BLOCK`] and fewer than it is long.
    pub fn run(&mut self, x: &mut [f32], g: f32, wobble: &[f32]) {
        let m = x.len();
        let (mut far, mut old, mut v) = ([0f32; BLOCK], [0f32; BLOCK], [0f32; BLOCK]);
        far[..m].iter_mut().zip(wobble).for_each(|(f, w)| *f = self.len - 1.0 + w);
        self.line.reads(&far[..m], &mut old[..m]);
        for i in 0..m {
            v[i] = x[i] - g * old[i];
            x[i] = old[i] + g * v[i];
        }
        self.line.pushes(&v[..m]);
    }

    pub fn clear(&mut self) {
        self.line.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_are_the_same_as_single_samples() {
        let mut rng = crate::Rng::new(3);
        let (mut one, mut two) = (Line::new(1000), Line::new(1000));
        let (mut a, mut b) = (Smear::new(200.0), Smear::new(200.0));
        let mut d = 300.0;
        for round in 0..400 {
            let m = 1 + rng.bits() as usize % BLOCK;
            // Slow and quick movement, and now and then too long.
            d = (d + [0.0, 0.4, 9.0, 80.0][round % 4] * rng.both() * 4.0).clamp(40.0, 1100.0);
            let by = [0.0, 0.03, 0.9, 7.0][round / 4 % 4] * rng.both();
            let far: Vec<f32> = (0..m).map(|i| (d + by * i as f32).max(BLOCK as f32 + 1.0)).collect();
            let x: Vec<f32> = (0..m).map(|_| if rng.unit() < 0.1 { 1e-20 } else { rng.both() }).collect();
            let (mut curves, mut reads) = (vec![0.0; m], vec![0.0; m]);
            two.curves(&far, &mut curves);
            two.reads(&far, &mut reads);
            two.pushes(&x);
            for i in 0..m {
                assert_eq!((one.curve(far[i]), one.read(far[i])), (curves[i], reads[i]), "round {round}, sample {i}");
                one.push(x[i]);
            }
            let mut y = x.clone();
            let wobble: Vec<f32> = (0..m).map(|_| -20.0 * rng.unit()).collect();
            b.run(&mut y, 0.6, &wobble);
            for i in 0..m {
                assert_eq!(a.tick(x[i], 0.6, wobble[i]), y[i]);
            }
        }
    }
}
