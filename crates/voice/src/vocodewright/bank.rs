//! The first kind of vocoder: the voice is measured in many bands, and the same bands of another
//! sound are opened as far.
//!
//! All bands are worked on side by side in plain arrays, so that the compiler can do four or eight
//! of them at once.

use wright_dsp::glide;

pub const MOST: usize = 64;
type Row = [f32; MOST];

/// Two equal band filters in a row for every band.
struct Shape {
    a1: Row,
    a2: Row,
    a3: Row,
    k: Row,
}

impl Shape {
    fn new() -> Self {
        Self { a1: [0.0; MOST], a2: [0.0; MOST], a3: [0.0; MOST], k: [1.0; MOST] }
    }

    fn set(&mut self, i: usize, freq: f32, q: f32, rate: f32) {
        let g = (std::f32::consts::PI * (freq / rate).clamp(0.0002, 0.46)).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        (self.a1[i], self.a2[i], self.a3[i], self.k[i]) = (a1, g * a1, g * g * a1, k);
    }
}

#[derive(Clone, Copy)]
struct State {
    a: Row,
    b: Row,
}

impl State {
    const NEW: Self = Self { a: [0.0; MOST], b: [0.0; MOST] };

    /// One sample through all bands. `x` is what goes in and what comes out, `low` the same a
    /// quarter of a swing later.
    #[inline]
    fn tick(&mut self, s: &Shape, x: &mut Row, low: &mut Row, n: usize) {
        let (a, b) = (&mut self.a[..n], &mut self.b[..n]);
        let (x, low) = (&mut x[..n], &mut low[..n]);
        let (a1, a2, a3, k) = (&s.a1[..n], &s.a2[..n], &s.a3[..n], &s.k[..n]);
        for i in 0..n {
            let v3 = x[i] - b[i];
            let v1 = a1[i] * a[i] + a2[i] * v3;
            let v2 = b[i] + a2[i] * a[i] + a3[i] * v3;
            a[i] = 2.0 * v1 - a[i];
            b[i] = 2.0 * v2 - b[i];
            x[i] = v1 * k[i];
            low[i] = v2 * k[i];
        }
    }

    fn settle(&mut self) {
        for x in self.a.iter_mut().chain(&mut self.b) {
            if !(x.abs() > 1e-15 && x.is_finite()) {
                *x = 0.0;
            }
        }
    }
}

/// Where the bands are and what drives what.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Plan {
    pub bands: usize,
    pub low: f32,
    pub high: f32,
    /// Semitones that the singing bands lie above the listening ones.
    pub shift: f32,
    /// 0 leaves the distances, 1 doubles them, -1 puts all bands on one place.
    pub stretch: f32,
    pub sharp: f32,
    pub order: usize,
}

pub struct Bank {
    rate: f32,
    plan: Option<Plan>,
    hear: Shape,
    sing: Shape,
    voice: [State; 2],
    other: [[State; 2]; 2],
    /// How loud each band of the voice is now.
    pub level: Row,
    from: [usize; MOST],
    sign: Row,
    /// Loudness of each band of the other sound, slowly followed.
    power: Row,
    /// Loudness of all of it, quickly and slowly followed.
    quick: f32,
    whole: f32,
    gain: Row,
    /// Places of the singing bands in Hz.
    pub place: Row,
}

pub struct Move {
    /// Seconds.
    pub attack: f32,
    pub release: f32,
    pub freeze: bool,
    /// How far all bands of the other sound are made equally loud.
    pub clear: f32,
    /// 0 is mono, 1 puts neighbours far left and right.
    pub wide: f32,
}

impl Bank {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            plan: None,
            hear: Shape::new(),
            sing: Shape::new(),
            voice: [State::NEW; 2],
            other: [[State::NEW; 2]; 2],
            level: [0.0; MOST],
            from: std::array::from_fn(|i| i),
            sign: std::array::from_fn(|i| if i % 2 == 0 { 1.0 } else { -1.0 }),
            power: [1e-3; MOST],
            quick: 0.0,
            whole: 0.0,
            gain: [0.0; MOST],
            place: [0.0; MOST],
        }
    }

    pub fn set(&mut self, p: Plan) {
        if self.plan == Some(p) {
            return;
        }
        let n = p.bands.clamp(4, MOST);
        if self.plan.is_none_or(|old| old.bands != p.bands) {
            // Other bands mean something else: what they remember would be wrong.
            self.level = [0.0; MOST];
            self.power = [1e-3; MOST];
        }
        self.plan = Some(p);
        let top = p.high.min(self.rate * 0.44).max(p.low * 2.0);
        let ratio = (top / p.low).powf(1.0 / (n - 1) as f32);
        // Neighbours meet where each has lost 6 dB; with changing signs their sum is flat there.
        let q = 1.0 / (ratio.sqrt() - 1.0 / ratio.sqrt());
        for i in 0..n {
            let f = p.low * ratio.powi(i as i32);
            // Bands that are narrower than the distance of two overtones would hear every other
            // one of them empty, and tear holes into the words.
            self.hear.set(i, f, q.min(f / 150.0).max(0.6), self.rate);
            let f = 700.0 * (f / 700.0).powf(1.0 + p.stretch) * 2f32.powf(p.shift / 12.0);
            self.place[i] = f;
            self.sing.set(i, f.clamp(30.0, self.rate * 0.45), q * p.sharp / (1.0 + p.stretch).max(0.25), self.rate);
            self.from[i] = match p.order {
                0 => i,
                // Pairs, upside down, and mixed in a fixed way that touches every band once.
                1 => (i ^ 1).min(n - 1),
                2 => n - 1 - i,
                _ => {
                    let step = [7, 11, 13, 5, 3].into_iter().find(|s| n % s != 0).unwrap_or(1);
                    (i * step + 2) % n
                }
            };
        }
    }

    fn bands(&self) -> usize {
        self.plan.map_or(0, |p| p.bands.clamp(4, MOST))
    }

    /// `out` becomes the vocoded sound. `tone` holds a gain for every band.
    pub fn run(&mut self, voice: &[f32], other: [&[f32]; 2], tone: &[f32; MOST], m: &Move, out: [&mut [f32]; 2]) {
        let n = self.bands();
        // Whole groups of eight are faster than a remainder; the bands above `n` stay silent.
        let wide = n.next_multiple_of(8).min(MOST);
        let (up, down) = (glide(m.attack, self.rate), glide(m.release, self.rate));
        let hold = if m.freeze { 0.0 } else { 1.0 };
        let (rise, fall) = (glide(0.03, self.rate), glide(1.2, self.rate));
        let steps = 1.0 / voice.len().max(1) as f32;

        // How loud each band has to be made, from what it was like until now.
        let mut goal = [0.0; MOST];
        let whole = (self.power[..n].iter().sum::<f32>() / n.max(1) as f32).sqrt();
        for i in 0..n {
            let own = self.power[i].sqrt();
            // A band with nothing in it is not dragged up from the noise.
            let floor = whole * 0.02 + 1e-4;
            goal[i] = (whole + 1e-4).powf(m.clear - 1.0) * (own + floor).powf(-m.clear) * tone[i] * self.sign[i];
        }
        let mut step = [0.0; MOST];
        for i in 0..n {
            step[i] = (goal[i] - self.gain[i]) * steps;
        }
        let (mut left, mut right) = ([0.0; MOST], [0.0; MOST]);
        for i in 0..n {
            let side = m.wide * if i / 2 % 2 == 0 { -1.0 } else { 1.0 } * if i % 2 == 0 { 1.0 } else { 0.6 };
            (left[i], right[i]) = wright_dsp::pan(side * 0.9);
        }
        let plain = self.plan.is_none_or(|p| p.order == 0);
        let [out_l, out_r] = out;
        for (t, x) in voice.iter().enumerate() {
            let (mut v, mut late) = ([0.0; MOST], [0.0; MOST]);
            v[..n].fill(*x);
            self.voice[0].tick(&self.hear, &mut v, &mut late, wide);
            self.voice[1].tick(&self.hear, &mut v, &mut late, wide);
            for i in 0..wide {
                // The two outputs are a quarter of a swing apart, so this is the height of the
                // swing at any moment, without the ripple of a rectifier.
                let x = (v[i] * v[i] + late[i] * late[i]).sqrt();
                let d = x - self.level[i];
                let k = if d > 0.0 { up } else { down };
                self.level[i] += d * k * hold;
            }
            let (mut a, mut b) = ([0.0; MOST], [0.0; MOST]);
            a[..n].fill(other[0][t]);
            b[..n].fill(other[1][t]);
            for (state, x) in [(0, &mut a), (1, &mut b)] {
                self.other[state][0].tick(&self.sing, x, &mut late, wide);
                self.other[state][1].tick(&self.sing, x, &mut late, wide);
            }
            // While the other sound pauses, the loudness of its bands is remembered, or its next note
            // would explode.
            let p = 0.5 * (other[0][t] * other[0][t] + other[1][t] * other[1][t]);
            self.quick += (p - self.quick) * rise;
            self.whole += (p - self.whole) * if p > self.whole { rise } else { fall * 0.3 };
            let fall = if self.quick > 0.003 * self.whole { fall } else { 0.0 };
            for i in 0..wide {
                let p = 0.5 * (a[i] * a[i] + b[i] * b[i]);
                let d = p - self.power[i];
                self.power[i] += d * if d > 0.0 { rise } else { fall };
                self.gain[i] += step[i];
            }
            let mut open = self.level;
            if !plain {
                for (o, from) in open[..n].iter_mut().zip(&self.from[..n]) {
                    *o = self.level[from & (MOST - 1)];
                }
            }
            for i in 0..wide {
                let g = open[i] * self.gain[i];
                a[i] *= g * left[i];
                b[i] *= g * right[i];
            }
            let (mut l, mut r) = ([0f32; 4], [0f32; 4]);
            for (a, b) in a[..wide].chunks_exact(4).zip(b[..wide].chunks_exact(4)) {
                for j in 0..4 {
                    l[j] += a[j];
                    r[j] += b[j];
                }
            }
            // `level` is the height of a swing, `power` its mean square.
            out_l[t] = l.iter().sum::<f32>() * std::f32::consts::FRAC_1_SQRT_2;
            out_r[t] = r.iter().sum::<f32>() * std::f32::consts::FRAC_1_SQRT_2;
        }
        for s in self.voice.iter_mut().chain(self.other.iter_mut().flatten()) {
            s.settle();
        }
        for x in self.level.iter_mut().chain(&mut self.power).chain(&mut self.gain) {
            if !(x.abs() > 1e-15 && x.is_finite()) {
                *x = 0.0;
            }
        }
    }
}
