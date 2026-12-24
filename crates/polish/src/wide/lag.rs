//! Listens for how much later one side comes than the other, as with two microphones at
//! different distances. A little of the work is done in every slice, so that it never costs much.

/// Samples that are compared, and the longest time between both sides in seconds.
const LONG: usize = 4096;
const REACH: f32 = 0.02;
/// Shifts that are tried in one slice.
const AT_ONCE: usize = 6;

pub struct Lag {
    rate: f32,
    reach: usize,
    sides: [Vec<f32>; 2],
    last: [f32; 2],
    filled: usize,
    /// How much both are alike for every shift, with older results fading.
    alike: Vec<f32>,
    power: f32,
    power_now: f32,
    next: usize,
    /// How much later the right side comes in seconds, and how sure that is: from -1 (the same
    /// but upside down) over 0 (nothing in common) to 1.
    pub found: (f32, f32),
}

impl Lag {
    pub fn new(rate: f32) -> Self {
        let reach = (REACH * rate) as usize;
        let row = || vec![0.0; LONG + 2 * reach];
        Self {
            rate,
            reach,
            sides: [row(), row()],
            last: [0.0; 2],
            filled: 0,
            alike: vec![0.0; 2 * reach + 1],
            power: 0.0,
            power_now: 0.0,
            next: 0,
            found: (0.0, 0.0),
        }
    }

    #[inline]
    pub fn push(&mut self, x: [f32; 2]) {
        // Deep notes look the same for many shifts, so mostly the highs are compared.
        let y: [f32; 2] = std::array::from_fn(|c| x[c] - 0.95 * self.last[c]);
        self.last = x;
        if self.filled < self.sides[0].len() {
            self.sides[0][self.filled] = y[0];
            self.sides[1][self.filled] = y[1];
            self.filled += 1;
        }
    }

    /// Once for every slice.
    pub fn work(&mut self) {
        if self.filled < self.sides[0].len() {
            return;
        }
        let left = &self.sides[0][self.reach..self.reach + LONG];
        if self.next == 0 {
            let of = |s: &[f32]| s.iter().map(|x| x * x).sum::<f32>();
            self.power_now = (of(left) * of(&self.sides[1][self.reach..self.reach + LONG])).sqrt();
            if self.power_now < 1e-6 {
                // Silence says nothing.
                self.filled = 0;
                return;
            }
        }
        let to = (self.next + AT_ONCE).min(self.alike.len());
        for k in self.next..to {
            let sum = crate::spectral::dot(left, &self.sides[1][k..k + LONG]);
            self.alike[k] = 0.6 * self.alike[k] + sum;
        }
        self.next = to;
        if to < self.alike.len() {
            return;
        }
        self.next = 0;
        self.filled = 0;
        self.power = 0.6 * self.power + self.power_now;
        let mut best = 0;
        for (k, a) in self.alike.iter().enumerate() {
            if a.abs() > self.alike[best].abs() {
                best = k;
            }
        }
        // The top of a parabola through the best shift and its neighbours.
        let at = |k: usize| self.alike[k].abs();
        let part = if best > 0 && best + 1 < self.alike.len() {
            let (a, b, c) = (at(best - 1), at(best), at(best + 1));
            let bend = a - 2.0 * b + c;
            if bend < 0.0 { 0.5 * (a - c) / bend } else { 0.0 }
        } else {
            0.0
        };
        self.found = ((best as f32 + part - self.reach as f32) / self.rate, self.alike[best] / self.power.max(1e-9));
    }
}
