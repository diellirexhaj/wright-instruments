//! Two channels at two or four times the rate, for everything that bends the wave.

use std::f64::consts::PI;

/// Left and right, the even and the odd chain of each.
type Four = [f32; 4];

/// Coefficients of an elliptic half-band filter made of all-passes, after Valenzuela and
/// Constantinides (1983). `transition` is a share of the lower rate.
fn half_band<const L: usize>(transition: f64) -> [[f32; 2]; L] {
    let k = ((1.0 - 2.0 * transition) * PI / 4.0).tan().powi(2);
    let root = (1.0 - k * k).powf(0.25);
    let e = 0.5 * (1.0 - root) / (1.0 + root);
    let q = e * (1.0 + 2.0 * e.powi(4) + 15.0 * e.powi(8) + 150.0 * e.powi(12));
    let order = (4 * L + 1) as f64;
    let coefficient = |number: usize| {
        let angle = (number + 1) as f64 * PI / order;
        let sign = |j: i32| if j % 2 == 0 { 1.0 } else { -1.0 };
        let above: f64 = (0..12).map(|j| sign(j) * q.powi(j * (j + 1)) * ((2 * j + 1) as f64 * angle).sin()).sum();
        let below: f64 = (1..12).map(|j| sign(j) * q.powi(j * j) * ((2 * j) as f64 * angle).cos()).sum();
        let w = (above * q.powf(0.25) / (0.5 + below)).powi(2);
        let x = ((1.0 - w * k) * (1.0 - w / k)).sqrt() / (1.0 + w);
        ((1.0 - x) / (1.0 + x)) as f32
    };
    std::array::from_fn(|i| [coefficient(2 * i), coefficient(2 * i + 1)])
}

#[derive(Clone)]
struct Chain<const L: usize> {
    c: [[f32; 2]; L],
    memory: [Four; L],
    last: Four,
}

impl<const L: usize> Chain<L> {
    fn new(transition: f64) -> Self {
        Self { c: half_band(transition), memory: [[0.0; 4]; L], last: [0.0; 4] }
    }

    #[inline(always)]
    fn step(&mut self, mut x: Four) -> Four {
        for i in 0..L {
            let after = if i + 1 < L { self.memory[i + 1] } else { self.last };
            let before = self.memory[i];
            let c = [self.c[i][0], self.c[i][1], self.c[i][0], self.c[i][1]];
            let mut y = [0f32; 4];
            for k in 0..4 {
                y[k] = before[k] + c[k] * (x[k] - after[k]);
            }
            self.memory[i] = x;
            x = y;
        }
        self.last = x;
        x
    }

    /// Delay of one way for low tones, in samples of the slow side, half of a round trip.
    fn round_trip(&self) -> f64 {
        2.0 * self.c.iter().map(|c| (1.0 - c[0] as f64) / (1.0 + c[0] as f64)).sum::<f64>() - 0.5
    }

    fn settle(&mut self) {
        for x in self.memory.iter_mut().flatten().chain(&mut self.last) {
            if x.abs() < 1e-18 || !x.is_finite() {
                *x = 0.0;
            }
        }
    }
}

/// Most samples of the fast side for one of the slow side.
pub const MOST: usize = 4;

#[derive(Clone)]
pub struct Over {
    up: (Chain<4>, Chain<2>),
    down: (Chain<4>, Chain<2>),
    pub factor: usize,
    pad: [[f32; 2]; MOST],
    pad_len: usize,
    pad_at: usize,
    latency: usize,
}

impl Over {
    /// Four times below 70 kHz, twice below 140 kHz, otherwise nothing is done.
    pub fn new(rate: f32) -> Self {
        Self::up_to(rate, 4)
    }

    /// For machines that bend the wave only a little, twice is enough.
    pub fn up_to(rate: f32, most: usize) -> Self {
        let factor = if rate < 70_000.0 {
            4
        } else if rate < 140_000.0 {
            2
        } else {
            1
        }
        .min(most);
        let (first, second) = (Chain::<4>::new(0.04), Chain::<2>::new(0.14));
        let fast = match factor {
            4 => 4.0 * first.round_trip() + 2.0 * second.round_trip(),
            2 => 2.0 * first.round_trip(),
            _ => 0.0,
        };
        let latency = (fast / factor as f64 - 0.05).ceil().max(0.0);
        Self {
            up: (first.clone(), second.clone()),
            down: (first, second),
            factor,
            pad: [[0.0; 2]; MOST],
            pad_len: (latency * factor as f64 - fast).round().max(0.0) as usize,
            pad_at: 0,
            latency: latency as usize,
        }
    }

    /// Delay of the whole way in samples of the slow side.
    pub fn latency(&self) -> usize {
        self.latency
    }

    #[inline]
    pub fn up(&mut self, x: [f32; 2]) -> [[f32; 2]; MOST] {
        if self.factor == 1 {
            return [x, [0.0; 2], [0.0; 2], [0.0; 2]];
        }
        let a = self.up.0.step([x[0], x[0], x[1], x[1]]);
        let two = [[a[0], a[2]], [a[1], a[3]]];
        if self.factor == 2 {
            return [two[0], two[1], [0.0; 2], [0.0; 2]];
        }
        let b = self.up.1.step([two[0][0], two[0][0], two[0][1], two[0][1]]);
        let c = self.up.1.step([two[1][0], two[1][0], two[1][1], two[1][1]]);
        [[b[0], b[2]], [b[1], b[3]], [c[0], c[2]], [c[1], c[3]]]
    }

    #[inline]
    pub fn down(&mut self, mut x: [[f32; 2]; MOST]) -> [f32; 2] {
        if self.pad_len > 0 {
            for y in &mut x[..self.factor] {
                std::mem::swap(y, &mut self.pad[self.pad_at]);
                self.pad_at = (self.pad_at + 1) % self.pad_len;
            }
        }
        let half = |a: Four| [0.5 * (a[0] + a[1]), 0.5 * (a[2] + a[3])];
        match self.factor {
            1 => x[0],
            2 => half(self.down.0.step([x[1][0], x[0][0], x[1][1], x[0][1]])),
            _ => {
                let a = half(self.down.1.step([x[1][0], x[0][0], x[1][1], x[0][1]]));
                let b = half(self.down.1.step([x[3][0], x[2][0], x[3][1], x[2][1]]));
                half(self.down.0.step([b[0], a[0], b[1], a[1]]))
            }
        }
    }

    pub fn settle(&mut self) {
        self.up.0.settle();
        self.up.1.settle();
        self.down.0.settle();
        self.down.1.settle();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::spectrum::tone_level;

    #[test]
    fn up_and_down_only_takes_time() {
        for rate in [44_100.0f32, 48_000.0, 96_000.0, 192_000.0] {
            for f in [200.0f32, 3000.0, 12_000.0, 18_000.0] {
                let mut o = Over::new(rate);
                let x = |k: f32| (std::f32::consts::TAU * f * k / rate).sin();
                let (mut worst, late) = (0f32, o.latency() as f32);
                let mut out = Vec::new();
                for k in 0..8000 {
                    let fast = o.up([x(k as f32), 0.0]);
                    let y = o.down(fast);
                    out.push(y[0] as f64);
                    if k > 4000 {
                        worst = worst.max((y[0] - x(k as f32 - late)).abs());
                    }
                }
                let level = tone_level(&out[2000..], f as f64, rate as f64);
                assert!(level.abs() < 0.05, "{rate} {f}: {level} dB");
                // What is left is at most half a sample of the fast side, which cannot be padded.
                let most = std::f32::consts::TAU * f / rate * 0.5 / o.factor as f32;
                assert!(f > 4000.0 || worst < most + 0.002, "{rate} {f}: {worst} away after {late}");
            }
        }
    }

    #[test]
    fn mirrors_of_the_sound_stay_out() {
        let mut o = Over::new(48_000.0);
        let mut fast = Vec::new();
        for k in 0..12_000 {
            let x = (std::f32::consts::TAU * 15_000.0 * k as f32 / 48_000.0).sin();
            fast.extend(o.up([x, 0.0]).map(|y| y[0] as f64));
        }
        for f in [33_000.0, 63_000.0, 81_000.0] {
            let level = tone_level(&fast[8000..], f, 192_000.0);
            assert!(level < -60.0, "{f}: {level}");
        }
    }
}
