//! Filters worked out as circuits. The parts that bend the signal are taken as resistors whose
//! value follows from the last voltages, and then the whole network is solved at once, loop of
//! feedback included. So nothing waits for the next sample, and pitch and resonance stay right.

/// `tanh(x) / x`: how much a pair of transistors still conducts.
#[inline(always)]
pub fn grip(x: f32) -> f32 {
    let a = (x * x).min(60.0);
    ((a + 105.0) * a + 945.0) / ((15.0 * a + 420.0) * a + 945.0)
}

#[inline(always)]
fn alive(x: f32) -> f32 {
    if x.abs() < 1e-18 || !x.is_finite() { 0.0 } else { x }
}

/// Four pairs of transistors on top of each other.
#[derive(Clone, Copy, Debug, Default)]
pub struct Transistors {
    s: [f32; 4],
    before: f32,
}

/// A loop that sings is held down by the bending of its parts, which also makes them slower. How
/// much faster they have to run so that the song stays in tune, measured on the circuits below.
#[inline(always)]
fn quicker(over: f32, g: f32, by: f32, less: f32, high: f32) -> f32 {
    if over <= 0.0 {
        return g;
    }
    let d = over;
    g * (1.0 + by * d / ((1.0 + less * d) * (1.0 + high * g)))
}

impl Transistors {
    /// `g` is `tan(pi f / rate)`, `k` the feedback: it sings from 4 on. Returns what goes in and
    /// the voltage of the four steps.
    #[inline(always)]
    pub fn tick(&mut self, x: f32, g: f32, k: f32) -> [f32; 5] {
        let g = quicker(k - 4.0, g, 0.076, 0.65, 8.5);
        let s = &mut self.s;
        let half = 0.5 * (x + self.before);
        self.before = x;
        let t0 = grip(half - k * s[3]);
        let t = [grip(s[0]), grip(s[1]), grip(s[2]), grip(s[3])];
        let d = [1.0 / (1.0 + g * t[0]), 1.0 / (1.0 + g * t[1]), 1.0 / (1.0 + g * t[2]), 1.0 / (1.0 + g * t[3])];
        let f3 = g * t[2] * d[3];
        let f2 = g * t[1] * d[2] * f3;
        let f1 = g * t[0] * d[1] * f2;
        let f0 = g * t0 * d[0] * f1;
        let y3 = (d[3] * s[3] + f3 * d[2] * s[2] + f2 * d[1] * s[1] + f1 * d[0] * s[0] + f0 * x) / (1.0 + k * f0);
        let u = x - k * y3;
        let x0 = t0 * u;
        let y0 = t[0] * d[0] * (s[0] + g * x0);
        let y1 = t[1] * d[1] * (s[1] + g * y0);
        let y2 = t[2] * d[2] * (s[2] + g * y1);
        let y3l = t[3] * y3;
        s[0] += 2.0 * g * (x0 - y0);
        s[1] += 2.0 * g * (y0 - y1);
        s[2] += 2.0 * g * (y1 - y2);
        s[3] += 2.0 * g * (y2 - y3l);
        [x0, y0, y1, y2, y3l]
    }

    pub fn settle(&mut self) {
        self.s = self.s.map(alive);
    }
}

/// Four pairs of diodes, where every step also loads the one before. The first capacitor is
/// half as large as the others, as in the little silver box.
#[derive(Clone, Copy, Debug, Default)]
pub struct Diode {
    s: [f32; 4],
    /// Slow part of the feedback, which the coupling capacitors keep away.
    slow: f32,
}

impl Diode {
    pub fn from_state(s: &[f32]) -> Self {
        Self { s: [s[0], s[1], s[2], s[3]], slow: s[4] }
    }

    pub fn to_state(self, s: &mut [f32]) {
        s[..4].copy_from_slice(&self.s);
        s[4] = self.slow;
    }

    /// `res` 0 to 1, a little above 1 it sings. `block` is the coefficient of the high-pass in
    /// the feedback, 0 for none.
    #[inline(always)]
    pub fn tick(&mut self, x: f32, g: f32, res: f32, block: f32) -> f32 {
        // The loop turns the phase around at 1.414 times the corner of one step.
        let f = g * std::f32::consts::FRAC_1_SQRT_2;
        let k = 17.0 * res;
        let s = &mut self.s;
        let fed = if block > 0.0 { self.slow } else { 0.0 };
        let t0 = grip(x - k * (s[3] - fed));
        let t1 = f * grip(s[0] - s[1]);
        let t2 = f * grip(s[1] - s[2]);
        let t3 = f * grip(s[2] - s[3]);
        let t4 = f * grip(s[3]);
        let d4 = 1.0 / (1.0 + t3 + t4);
        let (a4, b4) = (s[3] * d4, t3 * d4);
        let d3 = 1.0 / (1.0 + t2 + t3 - t3 * b4);
        let (a3, b3) = ((s[2] + t3 * a4) * d3, t2 * d3);
        let d2 = 1.0 / (1.0 + t1 + t2 - t2 * b3);
        let (a2, b2) = ((s[1] + t2 * a3) * d2, t1 * d2);
        let d1 = 1.0 / (1.0 + 2.0 * t1 - 2.0 * t1 * b2);
        let (a1, b1) = ((s[0] + 2.0 * t1 * a2) * d1, 2.0 * f * t0 * d1);
        // The last step as a line over what goes in, which closes the loop.
        let (a, b) = (a4 + b4 * (a3 + b3 * (a2 + b2 * a1)), b4 * b3 * b2 * b1);
        let u = (x + k * fed - k * a) / (1.0 + k * b);
        let y1 = a1 + b1 * u;
        let y2 = a2 + b2 * y1;
        let y3 = a3 + b3 * y2;
        let y4 = a4 + b4 * y3;
        s[0] = 2.0 * y1 - s[0];
        s[1] = 2.0 * y2 - s[1];
        s[2] = 2.0 * y3 - s[2];
        s[3] = 2.0 * y4 - s[3];
        self.slow += (y4 - self.slow) * block;
        y4
    }

    pub fn settle(&mut self) {
        self.s = self.s.map(alive);
        self.slow = alive(self.slow);
    }
}

/// Four amplifiers whose gain is a current, one behind the other: the sound of the famous
/// Japanese and Californian machines with many voices.
#[derive(Clone, Copy, Debug, Default)]
pub struct Cascade {
    s: [f32; 4],
}

impl Cascade {
    /// Like [`Transistors::tick`].
    #[inline(always)]
    pub fn tick(&mut self, x: f32, g: f32, k: f32) -> [f32; 5] {
        let g = quicker(k - 4.0, g, 0.187, 0.5, 6.2);
        let s = &mut self.s;
        // The feedback goes through an amplifier of its own, which bends first.
        let loop_grip = grip(0.8 * k * s[3].abs().min(4.0) * 0.5);
        let k = k * loop_grip;
        let u0 = x - k * s[3];
        let t = [g * grip(0.7 * (u0 - s[0])), g * grip(0.7 * (s[0] - s[1])), g * grip(0.7 * (s[1] - s[2])), g * grip(0.7 * (s[2] - s[3]))];
        let d = t.map(|t| 1.0 / (1.0 + t));
        let h = [t[0] * d[0], t[1] * d[1], t[2] * d[2], t[3] * d[3]];
        let a = d[3] * s[3] + h[3] * (d[2] * s[2] + h[2] * (d[1] * s[1] + h[1] * d[0] * s[0]));
        let b = h[0] * h[1] * h[2] * h[3];
        let u = (x - k * a) / (1.0 + k * b);
        let y0 = d[0] * s[0] + h[0] * u;
        let y1 = d[1] * s[1] + h[1] * y0;
        let y2 = d[2] * s[2] + h[2] * y1;
        let y3 = d[3] * s[3] + h[3] * y2;
        for (s, y) in s.iter_mut().zip([y0, y1, y2, y3]) {
            *s = 2.0 * y - *s;
        }
        [u, y0, y1, y2, y3]
    }

    pub fn settle(&mut self) {
        self.s = self.s.map(alive);
    }
}

/// Two integrators in a ring, which bend softly: low, band and high at once.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ring2 {
    s: [f32; 2],
}

impl Ring2 {
    /// `k` is the damping: 2 is none of the resonance, 0 rings for ever.
    #[inline(always)]
    pub fn tick(&mut self, x: f32, g: f32, k: f32) -> [f32; 3] {
        let s = &mut self.s;
        // A pair of diodes across the band limits the ringing.
        let k = k + 0.55 * (1.0 - grip(0.9 * s[0]));
        let (g1, g2) = (g * grip(0.35 * s[0]), g * grip(0.35 * s[1]));
        let a1 = 1.0 / (1.0 + g1 * (g2 + k));
        let v1 = a1 * (s[0] + g1 * (x - s[1]));
        let v2 = s[1] + g2 * v1;
        s[0] = 2.0 * v1 - s[0];
        s[1] = 2.0 * v2 - s[1];
        [v2, v1, x - k * v1 - v2]
    }

    pub fn settle(&mut self) {
        self.s = self.s.map(alive);
    }
}

/// Two steps with positive feedback that is cut off by diodes: rough, and it screams.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scream {
    s: [f32; 3],
}

impl Scream {
    /// `k` 0 to 2, it sings at 2. `high` lets the treble through instead of the bass.
    #[inline(always)]
    pub fn tick(&mut self, x: f32, g: f32, k: f32, high: bool) -> f32 {
        let s = &mut self.s;
        let i = 1.0 / (1.0 + g);
        let h = g * i;
        let a0 = 1.0 / (1.0 - k * h + k * h * h);
        let d = (x - s[0]) * h;
        let low1 = d + s[0];
        s[0] = low1 + d;
        // The diodes let the loop grow to about one volt and then hold it there, unevenly.
        let clip = |u: f32| if u > 0.0 { u * grip(0.9 * u) } else { u * grip(0.75 * u) };
        if high {
            let u = clip(a0 * (x - low1 - s[1] * h * i + s[2] * i));
            let y = k * u;
            let d = (y - s[1]) * h;
            let top = y - d - s[1];
            s[1] = d + s[1] + d;
            let d = (top - s[2]) * h;
            s[2] = d + s[2] + d;
            u
        } else {
            let u = clip(a0 * (low1 - s[2] * i + s[1] * (k - k * h) * i));
            let d = (u - s[1]) * h;
            let y = d + s[1];
            s[1] = y + d;
            let d = (k * y - s[2]) * h;
            s[2] = d + s[2] + d;
            y
        }
    }

    pub fn settle(&mut self) {
        self.s = self.s.map(alive);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::PI;
    use wright_dsp::spectrum::tone_level;

    const RATE: f32 = 96_000.0;

    /// Gain in dB for a quiet sine.
    fn gain(f: f32, mut tick: impl FnMut(f32) -> f32) -> f32 {
        let y: Vec<f64> = (0..24_000).map(|k| tick(0.001 * (2.0 * PI * f * k as f32 / RATE).sin()) as f64).collect();
        tone_level(&y[8000..], f as f64, RATE as f64) as f32 + 60.0
    }

    /// Frequency at which a filter sings by itself.
    fn song(mut tick: impl FnMut(f32) -> f32) -> f32 {
        let y: Vec<f32> = (0..96_000).map(|k| tick(if k < 20 { 0.3 } else { 0.0 })).collect();
        let y = &y[48_000..];
        let ups: Vec<usize> = (1..y.len()).filter(|k| y[k - 1] < 0.0 && y[*k] >= 0.0).collect();
        assert!(ups.len() > 4 && y.iter().fold(0f32, |m, x| m.max(x.abs())) > 0.02, "it does not sing");
        (ups.len() - 1) as f32 * RATE / (ups[ups.len() - 1] - ups[0]) as f32
    }

    fn g(f: f32) -> f32 {
        (PI * f / RATE).tan()
    }

    #[test]
    fn slopes_are_right_and_the_song_is_in_tune() {
        let far = |f: &mut dyn FnMut(f32) -> f32| (f(4000.0), f(8000.0));
        let mut t = |f: f32| {
            let mut c = Transistors::default();
            gain(f, |x| c.tick(x, g(500.0), 0.0)[4])
        };
        assert!(t(50.0).abs() < 0.3);
        let (a, b) = far(&mut t);
        assert!((a - b - 24.0).abs() < 1.5, "ladder {a} {b}");
        let mut t = |f: f32| {
            let mut c = Cascade::default();
            gain(f, |x| c.tick(x, g(500.0), 0.0)[4])
        };
        let (a, b) = far(&mut t);
        assert!((a - b - 24.0).abs() < 1.5, "cascade {a} {b}");
        let mut t = |f: f32| {
            let mut c = Ring2::default();
            gain(f, |x| c.tick(x, g(500.0), 1.41)[0])
        };
        let (a, b) = far(&mut t);
        assert!((a - b - 12.0).abs() < 1.0, "ring {a} {b}");
        // The diode ladder: flat below, about 18 dB in the first octaves, 24 far away.
        let t = |f: f32| {
            let mut c = Diode::default();
            gain(f, |x| c.tick(x, g(500.0), 0.0, 0.0))
        };
        assert!(t(20.0).abs() < 1.0, "{}", t(20.0));
        let near = t(1000.0) - t(2000.0);
        assert!((13.0..21.0).contains(&near), "diodes {near}");
        for f in [110.0, 880.0, 3520.0] {
            let mut c = Transistors::default();
            let got = song(|x| c.tick(x, g(f), 4.3)[4]);
            assert!((1200.0 * (got / f).log2()).abs() < 25.0, "ladder sings {got} instead of {f}");
            let mut c = Cascade::default();
            let got = song(|x| c.tick(x, g(f), 4.6)[4]);
            assert!((1200.0 * (got / f).log2()).abs() < 25.0, "cascade sings {got} instead of {f}");
            let mut c = Diode::default();
            let got = song(|x| c.tick(x, g(f), 1.1, 0.0));
            assert!((1200.0 * (got / f).log2()).abs() < 60.0, "diodes sing {got} instead of {f}");
        }
    }

    #[test]
    fn nothing_explodes() {
        let mut rng = wright_dsp::Rng::new(5);
        let mut top = 0f32;
        let (mut a, mut b, mut c, mut d, mut e) =
            (Transistors::default(), Diode::default(), Cascade::default(), Ring2::default(), Scream::default());
        for k in 0..200_000 {
            let f = g(20.0 * 900f32.powf(if k % 900 < 450 { rng.unit() } else { 0.9 }));
            let x = 6.0 * rng.both();
            for y in [
                a.tick(x, f, 5.0)[4],
                b.tick(x, f, 1.2, 0.01),
                c.tick(x, f, 5.0)[4],
                d.tick(x, f, 0.02)[0],
                e.tick(x, f, 2.1, k % 2000 < 1000),
            ] {
                top = if y.is_finite() { top.max(y.abs()) } else { f32::INFINITY };
            }
        }
        assert!(top < 60.0, "{top}");
    }
}
