//! An equaliser whose bands can be moved while they sound, and the curve of each for the window.

use wright_dsp::to_db;

pub const KINDS: &[&str] = &["Off", "Bell", "Low shelf", "High shelf", "Low cut", "High cut", "Notch"];

/// Gentle cuts that run once (12 dB per octave), for loops, where every round cuts again.
pub const LOW_CUT: usize = 7;
pub const HIGH_CUT: usize = 8;

/// Coefficients of a trapezoidal state variable filter that mixes its three outputs.
#[derive(Clone, Copy, Debug, Default)]
struct Mix {
    g: f32,
    k: f32,
    m: [f32; 3],
}

fn mix_of(kind: usize, freq: f32, gain: f32, q: f32, rate: f32) -> Mix {
    let a = 10f32.powf(gain / 40.0);
    let g = (std::f32::consts::PI * (freq / rate).clamp(0.0001, 0.49)).tan();
    let q = q.max(0.05);
    match kind {
        1 => Mix { g, k: 1.0 / (q * a), m: [1.0, (a * a - 1.0) / (q * a), 0.0] },
        2 => Mix { g: g / a.sqrt(), k: 1.0 / q, m: [1.0, (a - 1.0) / q, a * a - 1.0] },
        3 => Mix { g: g * a.sqrt(), k: 1.0 / q, m: [a * a, (1.0 - a) * a / q, 1.0 - a * a] },
        4 | LOW_CUT => Mix { g, k: 1.0 / q, m: [1.0, -1.0 / q, -1.0] },
        5 | HIGH_CUT => Mix { g, k: 1.0 / q, m: [0.0, 0.0, 1.0] },
        6 => Mix { g, k: 1.0 / q, m: [1.0, -1.0 / q, 0.0] },
        _ => Mix { g, k: 1.0, m: [1.0, 0.0, 0.0] },
    }
}

/// Response of a band in dB at one frequency.
pub fn curve(kind: usize, freq: f32, gain: f32, q: f32, rate: f32, at: f32) -> f32 {
    if kind == 0 {
        return 0.0;
    }
    let c = mix_of(kind, freq, gain, q, rate);
    let w = (std::f32::consts::PI * (at / rate).min(0.499)).tan() / c.g;
    // With s = jw: the band output is s / d and the low one 1 / d, where d = 1 - w² + jkw.
    let (dr, di) = (1.0 - w * w, c.k * w);
    let (nr, ni) = (c.m[0] * dr + c.m[2], c.m[0] * di + c.m[1] * w);
    let level = to_db((nr.hypot(ni) / dr.hypot(di)).max(1e-6));
    // The cuts run twice.
    if kind == 4 || kind == 5 { 2.0 * level } else { level }
}

/// One band for two channels.
#[derive(Clone, Copy, Debug, Default)]
pub struct Band {
    kind: usize,
    set: [f32; 4],
    a: [f32; 3],
    m: [f32; 3],
    s: [[[f32; 2]; 2]; 2],
}

impl Band {
    /// Cheap if nothing has changed.
    pub fn tune(&mut self, kind: usize, freq: f32, gain: f32, q: f32, rate: f32) {
        let set = [freq, gain, q, rate];
        if self.kind == kind && self.set == set {
            return;
        }
        if self.kind != kind {
            self.s = Default::default();
        }
        self.kind = kind;
        self.set = set;
        let c = mix_of(kind, freq, gain, q, rate);
        let a1 = 1.0 / (1.0 + c.g * (c.g + c.k));
        self.a = [a1, c.g * a1, c.g * c.g * a1];
        self.m = c.m;
    }

    #[inline]
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32]) {
        // A bell or shelf of 0 dB does nothing.
        if self.kind == 0 || (matches!(self.kind, 1..=3) && self.set[1].abs() < 0.01) {
            return;
        }
        let ([a1, a2, a3], [m0, m1, m2]) = (self.a, self.m);
        let stages = if self.kind == 4 || self.kind == 5 { 2 } else { 1 };
        for s in &mut self.s[..stages] {
            for (x, y) in l.iter_mut().zip(r.iter_mut()) {
                let mut v = [*x, *y];
                for c in 0..2 {
                    let v3 = v[c] - s[1][c];
                    let v1 = a1 * s[0][c] + a2 * v3;
                    let v2 = s[1][c] + a2 * s[0][c] + a3 * v3;
                    s[0][c] = 2.0 * v1 - s[0][c];
                    s[1][c] = 2.0 * v2 - s[1][c];
                    v[c] = m0 * v[c] + m1 * v1 + m2 * v2;
                }
                [*x, *y] = v;
            }
            for v in s.iter_mut().flatten() {
                if v.abs() < 1e-18 {
                    *v = 0.0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_core::harness::sine;

    #[test]
    fn the_drawn_curve_is_what_one_hears() {
        for (kind, gain) in [(1usize, 9.0f32), (1, -12.0), (2, 6.0), (3, -8.0), (4, 0.0), (5, 0.0), (6, 0.0)] {
            for at in [150.0f32, 900.0, 5000.0] {
                let mut b = Band::default();
                b.tune(kind, 700.0, gain, 0.8, 48_000.0);
                let mut s = sine(48_000.0, at, 0.5, 0.6);
                for (l, r) in s.l.chunks_mut(32).zip(s.r.chunks_mut(32)) {
                    b.run(l, r);
                }
                let got = s.cut(0.2, 0.6).tone(at) + 6.02;
                let drawn = curve(kind, 700.0, gain, 0.8, 48_000.0, at);
                assert!((got - drawn).abs() < 0.15, "{} at {at}: {got} and {drawn}", KINDS[kind]);
            }
        }
    }
}
