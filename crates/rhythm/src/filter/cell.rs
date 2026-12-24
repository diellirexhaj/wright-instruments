//! The filters. Each kind follows a circuit or an idea of its own; all can be moved on every
//! sample without clicks.

use wright_dsp::delay::Line;
use wright_dsp::{soft, to_db};

pub const KINDS: &[&str] = &[
    "Ladder 24",
    "Ladder 12",
    "Ladder band",
    "Ladder high",
    "Diode 24",
    "Diode 12",
    "Sallen-Key low",
    "Sallen-Key high",
    "Clean low 6",
    "Clean low 12",
    "Clean low 24",
    "Clean high 12",
    "Clean high 24",
    "Clean band",
    "Narrow band",
    "Notch",
    "Notch row",
    "Bell",
    "Low shelf",
    "High shelf",
    "Comb",
    "Hollow comb",
    "Notch comb",
    "Vowels",
    "Small vowels",
    "Phaser",
    "Low-pass gate",
    "Sample rate",
];

/// Lowest and highest corner frequency.
pub const LOWEST: f32 = 20.0;
pub const HIGHEST: f32 = 20_000.0;

/// Angle at which the diode ladder turns the phase by half a round, and the feedback at which it
/// starts to sing. Both follow from its four equal capacitors.
const DIODE: (f32, f32) = (1.195_33, 18.390_7);

/// Formants of oo, oh, ah, eh and ee, and how loud they are.
const VOWELS: [[(f32, f32); 3]; 5] = [
    [(320.0, 1.0), (750.0, 0.35), (2650.0, 0.07)],
    [(450.0, 1.0), (850.0, 0.5), (2750.0, 0.09)],
    [(780.0, 1.0), (1180.0, 0.7), (2850.0, 0.2)],
    [(480.0, 1.0), (1800.0, 0.5), (2600.0, 0.35)],
    [(280.0, 1.0), (2250.0, 0.4), (3000.0, 0.35)],
];

/// What a filter needs to know, for one moment. Everything can be moved in straight lines.
#[derive(Clone, Copy, Debug, Default)]
pub struct Coef {
    /// Usually `tan(pi f / rate)` of up to five corners.
    pub g: [f32; 5],
    /// Damping, feedback or gain, as the kind needs it.
    pub k: f32,
    pub a: f32,
    pub b: f32,
}

impl Coef {
    pub fn new(kind: usize, freq: f32, res: f32, rate: f32) -> Self {
        let freq = freq.clamp(LOWEST, HIGHEST);
        let res = res.clamp(0.0, 1.0);
        let g = |f: f32| (std::f32::consts::PI * (f / rate).clamp(0.00001, 0.47)).tan();
        let damp = 2.0 * (-4.2 * res).exp();
        let mut c = Self { g: [g(freq); 5], k: damp, a: 0.0, b: 0.0 };
        match kind {
            0..=3 => c.k = 4.08 * res,
            4 | 5 => {
                c.g[0] = g(freq) / DIODE.0;
                c.k = DIODE.1 * 1.02 * res;
            }
            6 | 7 => c.k = 2.02 * res,
            10 | 12 => c.a = 1.85 - 0.7 * res,
            14 => c.k = damp * 0.75,
            16 => {
                for (k, m) in [1.0f32, 1.9, 3.4, 6.1].into_iter().enumerate() {
                    c.g[k] = g(freq * m);
                }
                c.k = 1.4 - 1.25 * res;
            }
            17 => {
                c.k = 0.7;
                c.a = 10f32.powf(res * 24.0 / 20.0) - 1.0;
            }
            18 | 19 => {
                c.k = 1.5;
                c.a = 10f32.powf((res - 0.5) * 48.0 / 20.0) - 1.0;
            }
            20..=22 => {
                c.g[0] = rate / freq * if kind == 21 { 0.5 } else { 1.0 };
                c.k = res * 0.985;
                // The echo loses a little of its treble each time.
                c.a = 1.0 - (-std::f32::consts::TAU * (9000.0 + 9000.0 * res) / rate).exp();
                c.b = (1.0 - c.k * c.k).sqrt().max(0.2);
            }
            23 | 24 => {
                let place = ((freq / 80.0).ln() / (150.0f32).ln()).clamp(0.0, 1.0) * 3.999;
                let (i, t) = (place as usize, place.fract());
                let size = if kind == 24 { 1.35 } else { 1.0 };
                for k in 0..3 {
                    let (p, q) = (VOWELS[i][k], VOWELS[i + 1][k]);
                    c.g[k] = g(p.0 * (q.0 / p.0).powf(t) * size);
                }
                c.g[3] = VOWELS[i][1].1 + (VOWELS[i + 1][1].1 - VOWELS[i][1].1) * t;
                c.g[4] = VOWELS[i][2].1 + (VOWELS[i + 1][2].1 - VOWELS[i][2].1) * t;
                c.k = 0.42 * (-2.6 * res).exp();
            }
            25 => {
                let t = g(freq);
                c.g[0] = (t - 1.0) / (t + 1.0);
                c.k = res * 0.93;
            }
            26 => {
                c.k = 1.9 - 1.3 * res;
                c.a = ((freq / 30.0).ln() / (400.0f32).ln()).clamp(0.0, 1.0).powf(1.6);
            }
            27 => c.g[0] = (2.0 * freq / rate).min(1.0),
            _ => {}
        }
        c
    }

    /// The change for each of `n` steps on the way to `to`.
    pub fn toward(&self, to: &Self, n: f32) -> Self {
        let part = 1.0 / n;
        let mut d = Self { g: [0.0; 5], k: (to.k - self.k) * part, a: (to.a - self.a) * part, b: (to.b - self.b) * part };
        for (d, (x, y)) in d.g.iter_mut().zip(self.g.iter().zip(&to.g)) {
            *d = (y - x) * part;
        }
        d
    }

    #[inline(always)]
    pub fn step(&mut self, d: &Self) {
        for (x, y) in self.g.iter_mut().zip(&d.g) {
            *x += y;
        }
        self.k += d.k;
        self.a += d.a;
        self.b += d.b;
    }
}

/// Low, band and high of one step of a state variable filter.
#[inline(always)]
fn state(s: &mut [f32], x: f32, g: f32, k: f32) -> (f32, f32, f32) {
    let a1 = 1.0 / (1.0 + g * (g + k));
    let v3 = x - s[1];
    let v1 = a1 * (s[0] + g * v3);
    let v2 = s[1] + g * v1;
    s[0] = 2.0 * v1 - s[0];
    s[1] = 2.0 * v2 - s[1];
    (v2, v1, x - k * v1 - v2)
}

/// One filter in one channel.
#[derive(Clone)]
pub struct Cell {
    s: [f32; 12],
    line: Line,
    hold: (f32, f32),
}

impl Cell {
    pub fn new(rate: f32) -> Self {
        Self { s: [0.0; 12], line: Line::new((rate / LOWEST) as usize + 16), hold: (0.0, 0.0) }
    }

    /// For another kind, whose memory means something else.
    pub fn clear(&mut self) {
        self.s = [0.0; 12];
        self.hold = (0.0, 0.0);
    }

    #[inline]
    pub fn tick(&mut self, kind: usize, x: f32, c: &Coef) -> f32 {
        let s = &mut self.s;
        match kind {
            0..=3 => {
                let h = c.g[0] / (1.0 + c.g[0]);
                let fixed = 1.0 - h;
                let sum = fixed * (h * h * h * s[0] + h * h * s[1] + h * s[2] + s[3]);
                let h4 = h * h * h * h;
                // Half the level into the bend, so that music at full level is only warmed.
                let input = 0.5 * x * (1.0 + 0.5 * c.k);
                let u = soft((input - c.k * sum) / (1.0 + c.k * h4));
                let mut y = [u; 5];
                for i in 0..4 {
                    let v = (y[i] - s[i]) * h;
                    y[i + 1] = v + s[i];
                    s[i] = y[i + 1] + v;
                }
                2.0 * match kind {
                    0 => y[4],
                    1 => y[2],
                    2 => 4.0 * (y[2] - 2.0 * y[3] + y[4]),
                    _ => (y[0] - 4.0 * y[1] + 6.0 * y[2] - 4.0 * y[3] + y[4]) / (1.0 + 0.5 * c.k),
                }
            }
            4 | 5 => {
                // Every stage loads the one before it: four equations that hang together, solved
                // once for the memory and once for the input.
                let g = c.g[0];
                let (d, e) = (1.0 + 2.0 * g, 1.0 + g);
                let m3 = 1.0 / e;
                let m2 = 1.0 / (d - g * g * m3);
                let m1 = 1.0 / (d - g * g * m2);
                let m0 = 1.0 / (d - g * g * m1);
                let solve = |r: [f32; 4]| {
                    let r2 = r[2] + g * m3 * r[3];
                    let r1 = r[1] + g * m2 * r2;
                    let y0 = (r[0] + g * m1 * r1) * m0;
                    let y1 = (r1 + g * y0) * m1;
                    let y2 = (r2 + g * y1) * m2;
                    [y0, y1, y2, (r[3] + g * y2) * m3]
                };
                let own = solve([s[0], s[1], s[2], s[3]]);
                // For an input of one the last stage gives this much.
                let last = g * m0 * g * m1 * g * m2 * g * m3;
                let input = 0.6 * x * (1.0 + 0.10 * c.k);
                let u = soft((input - c.k * own[3]) / (1.0 + c.k * last));
                let y = solve([s[0] + g * u, s[1], s[2], s[3]]);
                for i in 0..4 {
                    s[i] = 2.0 * y[i] - s[i];
                }
                if kind == 4 { y[3] / 0.6 } else { y[1] / 0.6 }
            }
            6 | 7 => {
                let g = c.g[0] / (1.0 + c.g[0]);
                let pass = 1.0 - g;
                let low = |s: &mut f32, x: f32| {
                    let v = (x - *s) * g;
                    let y = v + *s;
                    *s = y + v;
                    y
                };
                let input = x * 0.7;
                let (s1, s2) = (pass * s[1], pass * s[2]);
                let y = if kind == 6 {
                    let v = low(&mut s[0], input);
                    let u = (v + c.k * (pass * s1 - s2)) / (1.0 - c.k * g * pass);
                    // The diodes hold back only what comes round again.
                    let u = v + clip(u - v);
                    let y = low(&mut s[1], u);
                    low(&mut s[2], y);
                    y
                } else {
                    let v = input - low(&mut s[0], input);
                    let u = (v + c.k * (s2 - g * s1)) / (1.0 - c.k * g * pass);
                    let u = v + clip(u - v);
                    let y = u - low(&mut s[1], u);
                    low(&mut s[2], y);
                    y
                };
                y / 0.7
            }
            8 => {
                let h = c.g[0] / (1.0 + c.g[0]);
                let v = (x - s[0]) * h;
                let y = v + s[0];
                s[0] = y + v;
                y
            }
            9 => state(s, x, c.g[0], c.k).0,
            10 => {
                let y = state(s, x, c.g[0], c.k).0;
                state(&mut s[2..], y, c.g[0], c.a).0
            }
            11 => state(s, x, c.g[0], c.k).2,
            12 => {
                let y = state(s, x, c.g[0], c.k).2;
                state(&mut s[2..], y, c.g[0], c.a).2
            }
            13 => state(s, x, c.g[0], c.k).1 * c.k,
            14 => {
                let y = state(s, x, c.g[0], c.k).1 * c.k;
                state(&mut s[2..], y, c.g[0], c.k).1 * c.k
            }
            15 => x - state(s, x, c.g[0], c.k).1 * c.k,
            16 => {
                let mut y = x;
                for i in 0..4 {
                    y -= state(&mut s[2 * i..], y, c.g[i], c.k).1 * c.k;
                }
                y
            }
            17 => x + state(s, x, c.g[0], c.k).1 * c.k * c.a,
            18 => x + state(s, x, c.g[0], c.k).0 * c.a,
            19 => x + state(s, x, c.g[0], c.k).2 * c.a,
            20..=22 => {
                let old = self.line.curve(c.g[0] - 1.0);
                if kind == 22 {
                    self.line.push(x);
                    return 0.5 * (x + old * (0.3 + 0.7 * c.k));
                }
                s[0] += (old - s[0]) * c.a;
                let y = x * c.b + soft(s[0] * c.k * 0.5) * 2.0 * if kind == 21 { -1.0 } else { 1.0 };
                self.line.push(y);
                y
            }
            23 | 24 => {
                let a = state(s, x, c.g[0], c.k).1 * c.k;
                let b = state(&mut s[2..], x, c.g[1], c.k * 0.8).1 * c.k;
                let d = state(&mut s[4..], x, c.g[2], c.k * 0.7).1 * c.k;
                1.9 * (a + b * c.g[3] + d * c.g[4]) + 0.03 * x
            }
            25 => {
                let mut y = x + soft(s[8]) * c.k;
                for s in &mut s[..8] {
                    let out = c.g[0] * y + *s;
                    *s = y - c.g[0] * out;
                    y = out;
                }
                s[8] = y;
                0.6 * (x + y)
            }
            26 => state(s, x, c.g[0], c.k).0 * c.a,
            _ => {
                self.hold.0 += c.g[0];
                if self.hold.0 >= 1.0 {
                    self.hold.0 -= self.hold.0.floor();
                    self.hold.1 = x;
                }
                self.hold.1
            }
        }
    }

    pub fn settle(&mut self) {
        for s in &mut self.s {
            if s.abs() < 1e-18 || !s.is_finite() {
                *s = 0.0;
            }
        }
    }
}

/// Two diodes against each other.
#[inline(always)]
fn clip(x: f32) -> f32 {
    soft(x * 0.8) * 1.25
}

/// How much a kind of filter lets through at the frequency `f`, in dB, for quiet sound. This is
/// the same arithmetic as in `tick`, written for one steady tone.
pub fn response(kind: usize, c: &Coef, f: f32, rate: f32) -> f32 {
    use wright_dsp::realfft::num_complex::Complex32 as Z;
    let one = Z::new(1.0, 0.0);
    let turn = std::f32::consts::PI * (f / rate).min(0.499);
    // Frequency as the filters see it, against the corner `g`, and one sample back.
    let s = |g: f32| Z::new(0.0, turn.tan() / g);
    let back = |samples: f32| Z::from_polar(1.0, -2.0 * turn * samples);
    // Low, band and high of a state variable filter.
    let svf = |g: f32, k: f32| {
        let s = s(g);
        let d = one / (s * s + s * k + one);
        (d, s * d, s * s * d)
    };
    let k = c.k;
    let h = match kind {
        0..=3 => {
            let l = one / (one + s(c.g[0]));
            let (l2, l4) = (l * l, l * l * l * l);
            let tap = match kind {
                0 => l4,
                1 => l2,
                2 => (l2 - l2 * l * 2.0 + l4) * 4.0,
                _ => (one - l) * (one - l) * (one - l) * (one - l) / (1.0 + 0.5 * k),
            };
            tap * (1.0 + 0.5 * k) / (one + l4 * k)
        }
        4 | 5 => {
            let s = s(c.g[0]);
            let p1 = s + 1.0;
            let p2 = (s + 2.0) * p1 - 1.0;
            let p3 = (s + 2.0) * p2 - p1;
            let last = one / ((s + 2.0) * p3 - p2);
            (if kind == 4 { last } else { last * p2 }) * (1.0 + 0.1 * k) / (one + last * k)
        }
        6 | 7 => {
            let l = one / (one + s(c.g[0]));
            let loop_ = one - l * (one - l) * k;
            if kind == 6 { l * l / loop_ } else { (one - l) * (one - l) / loop_ }
        }
        8 => one / (one + s(c.g[0])),
        9 => svf(c.g[0], k).0,
        10 => svf(c.g[0], k).0 * svf(c.g[0], c.a).0,
        11 => svf(c.g[0], k).2,
        12 => svf(c.g[0], k).2 * svf(c.g[0], c.a).2,
        13 => svf(c.g[0], k).1 * k,
        14 => svf(c.g[0], k).1 * svf(c.g[0], k).1 * k * k,
        15 => one - svf(c.g[0], k).1 * k,
        16 => (0..4).map(|i| one - svf(c.g[i], k).1 * k).product(),
        17 => one + svf(c.g[0], k).1 * k * c.a,
        18 => one + svf(c.g[0], k).0 * c.a,
        19 => one + svf(c.g[0], k).2 * c.a,
        20 | 21 => {
            let dull = Z::from(c.a) / (one - back(1.0) * (1.0 - c.a));
            let echo = back(c.g[0]) * dull * k * if kind == 21 { -1.0 } else { 1.0 };
            Z::from(c.b) / (one - echo)
        }
        22 => (one + back(c.g[0]) * (0.3 + 0.7 * k)) * 0.5,
        23 | 24 => {
            let band = |g: f32, k2: f32| svf(g, k * k2).1 * k;
            (band(c.g[0], 1.0) + band(c.g[1], 0.8) * c.g[3] + band(c.g[2], 0.7) * c.g[4]) * 1.9 + 0.03
        }
        25 => {
            let pass = (Z::from(c.g[0]) + back(1.0)) / (one + back(1.0) * c.g[0]);
            let all = pass.powu(8);
            (one + all / (one - back(1.0) * all * k)) * 0.6
        }
        26 => svf(c.g[0], k).0 * c.a,
        _ => {
            let q = turn / c.g[0].max(1e-4);
            Z::from((q.sin() / q.max(1e-4)).abs())
        }
    };
    to_db(h.norm().max(1e-6))
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 192_000.0;

    /// Response of the running filter at one frequency, in dB.
    fn measure(kind: usize, freq: f32, res: f32, at: f32) -> f32 {
        let c = Coef::new(kind, freq, res, RATE);
        let mut cell = Cell::new(RATE);
        let n = 96_000;
        let ir: Vec<f32> = (0..n).map(|i| cell.tick(kind, if i == 0 { 1e-3 } else { 0.0 }, &c) * 1e3).collect();
        wright_dsp::gain_to_db(wright_dsp::spectrum::response_at(&ir, at as f64, RATE as f64)) as f32
    }

    #[test]
    fn slopes_and_corners_are_right() {
        // Kind, dB lost for each octave far above (or below) the corner.
        for (kind, slope, above) in [
            (0, 24.0, true),
            (1, 12.0, true),
            (4, 24.0, true),
            (6, 12.0, true),
            (8, 6.0, true),
            (9, 12.0, true),
            (10, 24.0, true),
            (11, 12.0, false),
            (12, 24.0, false),
            (7, 12.0, false),
            (3, 24.0, false),
        ] {
            let f = 1000.0;
            let (a, b) = if above { (f * 8.0, f * 16.0) } else { (f / 8.0, f / 16.0) };
            let lost = measure(kind, f, 0.0, a) - measure(kind, f, 0.0, b);
            assert!((lost - slope).abs() < 1.6, "{}: {lost:.1} dB for an octave", KINDS[kind]);
            let pass = measure(kind, f, 0.0, if above { 25.0 } else { 40_000.0 });
            assert!(pass.abs() < 1.5, "{} passes with {pass:.1} dB", KINDS[kind]);
        }
        for kind in [9, 10, 11, 12] {
            // A resonance of zero is damped critically, two poles lose 6 dB at the corner.
            let at = measure(kind, 1000.0, 0.0, 1000.0);
            assert!((-14.0..=-5.0).contains(&at), "{}: {at}", KINDS[kind]);
        }
    }

    #[test]
    fn the_peak_is_at_the_corner() {
        for kind in [0, 1, 2, 4, 5, 6, 7, 9, 10, 11, 12, 13, 14, 17] {
            for f in [110.0f32, 880.0, 5000.0] {
                let res = if matches!(kind, 5) { 0.97 } else { 0.92 };
                let top = (-60..=60)
                    .map(|k| f * (k as f32 / 240.0).exp2())
                    .map(|q| (q, measure(kind, f, res, q)))
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap()
                    .0;
                let cents = 1200.0 * (top / f).log2();
                assert!(cents.abs() < 45.0, "{} at {f}: the peak is {cents:.0} cents off", KINDS[kind]);
            }
        }
    }

    #[test]
    fn notches_and_teeth_are_where_they_belong() {
        assert!(measure(15, 1000.0, 0.3, 1000.0) < -50.0);
        for m in [1.0, 1.9, 3.4, 6.1] {
            assert!(measure(16, 500.0, 0.3, 500.0 * m) < -45.0, "{m}");
        }
        // A comb has its teeth on all harmonics, the hollow one only on the odd ones.
        let f = 200.0;
        for h in 1..5 {
            let tooth = measure(20, f, 0.9, f * h as f32) - measure(20, f, 0.9, f * (h as f32 + 0.5));
            assert!(tooth > 15.0, "{h}: {tooth}");
        }
        assert!(measure(21, f, 0.9, 3.0 * f) - measure(21, f, 0.9, 2.0 * f) > 15.0);
        assert!(measure(22, f, 1.0, 2.5 * f) < -25.0);
    }

    #[test]
    fn the_drawn_response_is_the_measured_one() {
        for kind in 0..KINDS.len() - 1 {
            let c = Coef::new(kind, 1000.0, 0.4, RATE);
            for f in [60.0f32, 310.0, 700.0, 1000.0, 1450.0, 3100.0, 9000.0] {
                let (drawn, real) = (response(kind, &c, f, RATE), measure(kind, 1000.0, 0.4, f));
                assert!((drawn - real).abs() < 0.5 || real < -60.0, "{} at {f:.0} Hz: drawn {drawn:.1}, real {real:.1}", KINDS[kind]);
            }
        }
    }

    #[test]
    fn nothing_blows_up() {
        let mut rng = wright_dsp::Rng::new(5);
        for kind in 0..KINDS.len() {
            let mut cell = Cell::new(RATE);
            let mut c = Coef::new(kind, 1000.0, 1.0, RATE);
            let mut peak = 0f32;
            for block in 0..4000 {
                let f = 20.0 * 1000f32.powf(rng.unit());
                let to = Coef::new(kind, f, if block % 3 == 0 { rng.unit() } else { 1.0 }, RATE);
                let d = c.toward(&to, 32.0);
                for _ in 0..32 {
                    c.step(&d);
                    peak = peak.max(cell.tick(kind, rng.both(), &c).abs());
                }
                cell.settle();
            }
            assert!(peak.is_finite() && peak < 45.0, "{}: {peak}", KINDS[kind]);
        }
    }
}
