//! A round skin: which shapes it can swing in, how high and how long each of them sounds, how
//! well a blow at some place reaches them, and how well a microphone hears them.

use std::sync::OnceLock;

const RADII: usize = 33;
/// Shapes that are calculated. The first are the lowest.
pub const SHAPES: usize = 80;

/// One way of swinging: `m` lines through the middle and `n` circles stay still.
pub struct Shape {
    pub m: usize,
    pub n: usize,
    /// The number that gives the frequency: zeros of the Bessel function of order `m`.
    pub zero: f32,
    along: [f32; RADII],
}

impl Shape {
    /// Swing at a distance from the middle, 0 to 1.
    #[inline]
    pub fn at(&self, r: f32) -> f32 {
        let q = r.clamp(0.0, 1.0) * (RADII - 1) as f32;
        let i = (q as usize).min(RADII - 2);
        self.along[i] + (self.along[i + 1] - self.along[i]) * (q - i as f32)
    }
}

fn bessel(m: usize, x: f64) -> f64 {
    let n = 96;
    let f = |t: f64| (m as f64 * t - x * t.sin()).cos();
    let step = std::f64::consts::PI / n as f64;
    let inner: f64 = (1..n).map(|k| f(k as f64 * step)).sum();
    (inner + 0.5 * (f(0.0) + f(std::f64::consts::PI))) / n as f64
}

/// All shapes from the lowest up. Calculated once, when the first drum is built.
pub fn shapes() -> &'static [Shape] {
    static ALL: OnceLock<Vec<Shape>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = Vec::new();
        for m in 0..24 {
            let mut x = 0.5 + m as f64;
            let mut before = bessel(m, x);
            let mut n = 1;
            while x < 28.0 {
                let y = bessel(m, x + 0.25);
                if before.signum() != y.signum() {
                    let (mut a, mut b) = (x, x + 0.25);
                    for _ in 0..30 {
                        let c = 0.5 * (a + b);
                        if bessel(m, c).signum() == before.signum() { a = c } else { b = c }
                    }
                    let size = bessel(m + 1, a).abs() / if m == 0 { 1.0 } else { std::f64::consts::SQRT_2 };
                    let along = std::array::from_fn(|i| (bessel(m, a * i as f64 / (RADII - 1) as f64) / size) as f32);
                    all.push(Shape { m, n, zero: a as f32, along });
                    n += 1;
                }
                before = y;
                x += 0.25;
            }
        }
        all.sort_by(|a, b| a.zero.total_cmp(&b.zero));
        all.truncate(SHAPES);
        all
    })
}

/// Everything about a drum that decides on its modes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    /// Lowest note in Hz.
    pub freq: f32,
    /// Radius in metres.
    pub radius: f32,
    /// Weight of the air that moves along, compared with the skin.
    pub air: f32,
    /// How strongly the air inside couples the two heads, 0 for an open drum.
    pub spring: f32,
    /// Tuning of the lower head compared with the upper one.
    pub other: f32,
    /// Seconds until the lowest mode has lost 60 dB.
    pub ring: f32,
    /// How many times the lowest note a mode has to be to lose energy twice as fast.
    pub dull: f32,
    /// Stiffness of the skin, which spreads the high modes.
    pub stiff: f32,
    /// Distance of the close microphone in metres and its place on the radius.
    pub near: f32,
    pub mic: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Tone {
    pub freq: f32,
    pub t60: f32,
    /// Heard by the close microphone, and from above.
    pub close: f32,
    pub over: f32,
    /// Shape in [`shapes`] and share of the blow it gets.
    pub shape: usize,
    pub share: f32,
}

impl Skin {
    /// How a mode of this number of lines loses its energy: round ones push the most air.
    fn radiation(m: usize) -> f32 {
        [0.85, 0.62, 0.55, 0.55, 0.58, 0.62][m.min(5)]
    }

    fn ratio(&self, zero: f32) -> f32 {
        const FIRST: f32 = 2.404_825_6;
        let weight = |z: f32| 1.0 + self.air * FIRST / z;
        zero / FIRST
            * (weight(FIRST) / weight(zero)).sqrt()
            * ((1.0 + self.stiff * zero * zero) / (1.0 + self.stiff * FIRST * FIRST)).sqrt()
    }

    /// Fills `out` with the modes, lowest first is not guaranteed. Returns how many there are.
    pub fn tones(&self, out: &mut [Tone]) -> usize {
        let mut count = 0;
        for (i, s) in shapes().iter().enumerate() {
            let ratio = self.ratio(s.zero);
            let k = s.zero / self.radius;
            // A sound field close to a skin fades the faster with distance, the finer the pattern.
            // The microphone stands a third of a half circle away from the stick.
            let near = (-k * self.near).exp() * s.at(self.mic) * (s.m as f32).cos();
            let far = [1.0, 0.55, 0.34, 0.24, 0.18, 0.14][s.m.min(5)]
                * s.at(if s.m == 0 { 0.0 } else { 0.55 }).abs().min(1.6)
                * if s.n % 2 == 0 { -1.0 } else { 1.0 }
                * (-k * 0.02).exp();
            // The air inside splits the simplest shapes in two: both heads the same way, and
            // against each other.
            let coupling = self.spring
                * match (s.m, s.n) {
                    (0, 1) => 1.0,
                    (1, 1) => 0.22,
                    (0, 2) => 0.18,
                    _ => 0.0,
                };
            let mut put = |freq: f32, share: f32, slower: f32| {
                if let Some(t) = out.get_mut(count) {
                    let over_first = freq / self.freq;
                    let t60 = self.ring * slower / (Self::radiation(s.m) + (over_first / self.dull).powf(1.35));
                    // Sound is made by acceleration, so high modes are louder than they move; a
                    // microphone close by lifts the low ones again.
                    *t = Tone { freq, t60, close: near * over_first.sqrt(), over: far * over_first.powf(0.8), shape: i, share };
                    count += 1;
                }
            };
            if coupling > 0.0 {
                let (a, b) = (1.0, self.other * self.other);
                let (mid, half) = (0.5 * (a + b) + coupling, 0.5 * (a - b));
                let root = (half * half + coupling * coupling).sqrt();
                let (low, high) = ((mid - root).max(0.05), mid + root);
                // Share of the upper head in each of the two.
                let part = 0.5 * (1.0 - half / root);
                let scale = if (s.m, s.n) == (0, 1) { low } else { 1.0 };
                put(self.freq * ratio * (low / scale).sqrt(), part, 1.0);
                put(self.freq * ratio * (high / scale).sqrt(), 1.0 - part, 0.6);
            } else {
                put(self.freq * ratio, 1.0, 1.0);
            }
        }
        count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_shapes_have_the_known_zeros() {
        let s = shapes();
        assert_eq!(s.len(), SHAPES);
        for (i, (m, z)) in [(0, 2.4048), (1, 3.8317), (2, 5.1356), (0, 5.5201), (3, 6.3802), (1, 7.0156)].into_iter().enumerate() {
            assert!(s[i].m == m && (s[i].zero - z).abs() < 1e-3, "{i}: {} {}", s[i].m, s[i].zero);
        }
        // Unit weight: the middle of the first shape is 1 / J1(2.4048).
        assert!((s[0].at(0.0) - 1.9262).abs() < 0.01 && s[0].at(1.0).abs() < 1e-3);
    }
}
