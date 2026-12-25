//! Filters worked out as circuits. The parts that bend the signal are taken as resistors whose
//! value follows from the last voltages, and then the whole network is solved at once, loop of
//! feedback included. So nothing waits for the next sample, and pitch and resonance stay right.

/// `tanh(x) / x`: how much a pair of transistors still conducts.
#[inline(always)]
pub fn grip(x: f32) -> f32 {
    let (p, q) = grips(x);
    p / q
}

/// The same as a fraction. Divisions take longer than everything else in a filter, so the
/// circuits below carry the two halves along and divide only once for several things.
#[inline(always)]
fn grips(x: f32) -> (f32, f32) {
    let a = (x * x).min(60.0);
    ((a + 105.0) * a + 945.0, (15.0 * a + 420.0) * a + 945.0)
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
        self.step(x, Self::tuned(g, k), k)
    }

    /// The corner for [`Transistors::step`]. Below a feedback of 4 it stays as it is.
    #[inline(always)]
    pub fn tuned(g: f32, k: f32) -> f32 {
        quicker(k - 4.0, g, 0.076, 0.65, 8.5)
    }

    #[inline(always)]
    pub fn step(&mut self, x: f32, g: f32, k: f32) -> [f32; 5] {
        let s = &mut self.s;
        let half = 0.5 * (x + self.before);
        self.before = x;
        // Every step is `y = h * (s + g * before)`, with `h = t / (1 + g * t)` and `t = p / q`.
        let (p, q) = grips(half - k * s[3]);
        let ([p0, p1, p2, p3], [q0, q1, q2, q3]) = {
            let t = [grips(s[0]), grips(s[1]), grips(s[2]), grips(s[3])];
            (t.map(|t| t.0), t.map(|t| t.1))
        };
        let h0 = p0 / (q0 + g * p0);
        let h1 = p1 / (q1 + g * p1);
        let h2 = p2 / (q2 + g * p2);
        let e3 = 1.0 / (q3 + g * p3);
        let d3 = q3 * e3;
        // The voltage of the last step as a line over what goes in, which closes the loop.
        let a = d3 * (s[3] + g * h2 * (s[2] + g * h1 * (s[1] + g * h0 * s[0])));
        let b = d3 * g * h2 * g * h1 * g * h0 * g;
        let x0 = p * (x - k * a) / (q + k * b * p);
        let y0 = h0 * (s[0] + g * x0);
        let y1 = h1 * (s[1] + g * y0);
        let y2 = h2 * (s[2] + g * y1);
        let y3l = p3 * e3 * (s[3] + g * y2);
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
        let (p0, q0) = grips(x - k * (s[3] - fed));
        let ((p1, q1), (p2, q2)) = (grips(s[0] - s[1]), grips(s[1] - s[2]));
        let ((p3, q3), (p4, q4)) = (grips(s[2] - s[3]), grips(s[3]));
        // Four fractions with one division.
        let (q12, q34) = (q1 * q2, q3 * q4);
        let i = f / (q12 * q34);
        let (i12, i34) = (i * q34, i * q12);
        let (t1, t2, t3, t4) = (p1 * q2 * i12, p2 * q1 * i12, p3 * q4 * i34, p4 * q3 * i34);
        let d4 = 1.0 / (1.0 + t3 + t4);
        let (a4, b4) = (s[3] * d4, t3 * d4);
        let d3 = 1.0 / (1.0 + t2 + t3 - t3 * b4);
        let (a3, b3) = ((s[2] + t3 * a4) * d3, t2 * d3);
        let d2 = 1.0 / (1.0 + t1 + t2 - t2 * b3);
        let (a2, b2) = ((s[1] + t2 * a3) * d2, t1 * d2);
        let d1 = 1.0 / (1.0 + 2.0 * t1 - 2.0 * t1 * b2);
        let (a1, b1) = ((s[0] + 2.0 * t1 * a2) * d1, 2.0 * f * p0 * d1);
        // The last step as a line over what goes in, which closes the loop.
        let (a, b) = (a4 + b4 * (a3 + b3 * (a2 + b2 * a1)), b4 * b3 * b2 * b1);
        let y1 = a1 + b1 * (x + k * fed - k * a) / (q0 + k * b);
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
        self.step(x, Self::tuned(g, k), k)
    }

    /// The corner for [`Cascade::step`]. Below a feedback of 4 it stays as it is.
    #[inline(always)]
    pub fn tuned(g: f32, k: f32) -> f32 {
        quicker(k - 4.0, g, 0.187, 0.5, 6.2)
    }

    #[inline(always)]
    pub fn step(&mut self, x: f32, g: f32, k: f32) -> [f32; 5] {
        let s = &mut self.s;
        // The feedback goes through an amplifier of its own, which bends first.
        let loop_grip = grip(0.8 * k * s[3].abs().min(4.0) * 0.5);
        let k = k * loop_grip;
        let u0 = x - k * s[3];
        let t = [grips(0.7 * (u0 - s[0])), grips(0.7 * (s[0] - s[1])), grips(0.7 * (s[1] - s[2])), grips(0.7 * (s[2] - s[3]))];
        // `d = 1 / (1 + t)` and `h = t / (1 + t)`, where `t = g * p / q`.
        let e = t.map(|(p, q)| 1.0 / (q + g * p));
        let d = [t[0].1 * e[0], t[1].1 * e[1], t[2].1 * e[2], t[3].1 * e[3]];
        let h = [g * t[0].0 * e[0], g * t[1].0 * e[1], g * t[2].0 * e[2], g * t[3].0 * e[3]];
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
        let clip = |u: f32| u * grip(if u > 0.0 { 0.9 } else { 0.75 } * u);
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

/// A circuit whose state is a few numbers, so that several can be worked out side by side.
pub trait Circuit: Copy + Default {
    fn pack(&self) -> [f32; 6];
    fn unpack(s: [f32; 6]) -> Self;
}

impl Circuit for Transistors {
    #[inline(always)]
    fn pack(&self) -> [f32; 6] {
        let [a, b, c, d] = self.s;
        [a, b, c, d, self.before, 0.0]
    }
    #[inline(always)]
    fn unpack([a, b, c, d, before, _]: [f32; 6]) -> Self {
        Self { s: [a, b, c, d], before }
    }
}

impl Circuit for Diode {
    #[inline(always)]
    fn pack(&self) -> [f32; 6] {
        let [a, b, c, d] = self.s;
        [a, b, c, d, self.slow, 0.0]
    }
    #[inline(always)]
    fn unpack([a, b, c, d, slow, _]: [f32; 6]) -> Self {
        Self { s: [a, b, c, d], slow }
    }
}

impl Circuit for Cascade {
    #[inline(always)]
    fn pack(&self) -> [f32; 6] {
        let [a, b, c, d] = self.s;
        [a, b, c, d, 0.0, 0.0]
    }
    #[inline(always)]
    fn unpack([a, b, c, d, ..]: [f32; 6]) -> Self {
        Self { s: [a, b, c, d] }
    }
}

impl Circuit for Ring2 {
    #[inline(always)]
    fn pack(&self) -> [f32; 6] {
        [self.s[0], self.s[1], 0.0, 0.0, 0.0, 0.0]
    }
    #[inline(always)]
    fn unpack([a, b, ..]: [f32; 6]) -> Self {
        Self { s: [a, b] }
    }
}

impl Circuit for Scream {
    #[inline(always)]
    fn pack(&self) -> [f32; 6] {
        let [a, b, c] = self.s;
        [a, b, c, 0.0, 0.0, 0.0]
    }
    #[inline(always)]
    fn unpack([a, b, c, ..]: [f32; 6]) -> Self {
        Self { s: [a, b, c] }
    }
}

/// Two of them, one behind the other.
impl Circuit for [Scream; 2] {
    #[inline(always)]
    fn pack(&self) -> [f32; 6] {
        let ([a, b, c], [d, e, f]) = (self[0].s, self[1].s);
        [a, b, c, d, e, f]
    }
    #[inline(always)]
    fn unpack([a, b, c, d, e, f]: [f32; 6]) -> Self {
        [Scream { s: [a, b, c] }, Scream { s: [d, e, f] }]
    }
}

/// Hands out a list in groups of at most eight of the same kind, because only those can go side by
/// side. The list changes its order.
pub fn alike<T: Copy>(mut list: &mut [T], kind: impl Fn(T) -> usize, mut run: impl FnMut(usize, &[T])) {
    while let Some(first) = list.first() {
        let now = kind(*first);
        let mut same = 0;
        for k in 0..list.len() {
            if kind(list[k]) == now {
                list.swap(k, same);
                same += 1;
            }
        }
        let (group, rest) = list.split_at_mut(same);
        group.chunks(8).for_each(|g| run(now, g));
        list = rest;
    }
}

/// `W` circuits of one kind side by side. Each is a long chain in which every step waits for the
/// one before, so four or eight of them take hardly longer than one.
pub struct Row<const W: usize>([[f32; W]; 6]);

impl<const W: usize> Row<W> {
    pub fn new() -> Self {
        Self([[0.0; W]; 6])
    }

    pub fn put(&mut self, j: usize, c: &impl Circuit) {
        for (row, x) in self.0.iter_mut().zip(c.pack()) {
            row[j] = x;
        }
    }

    pub fn get<C: Circuit>(&self, j: usize) -> C {
        C::unpack(self.0.map(|row| row[j]))
    }

    /// One sample of each. `tick` has to be the same work for all of them.
    #[inline(always)]
    pub fn tick<C: Circuit>(&mut self, tick: impl Fn(&mut C, usize) -> f32) -> [f32; W] {
        let mut out = [0f32; W];
        let [a, b, c, d, e, f] = &mut self.0;
        for j in 0..W {
            let mut q = C::unpack([a[j], b[j], c[j], d[j], e[j], f[j]]);
            out[j] = tick(&mut q, j);
            [a[j], b[j], c[j], d[j], e[j], f[j]] = q.pack();
        }
        out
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
