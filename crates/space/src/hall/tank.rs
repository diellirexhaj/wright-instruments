//! Sixteen delay lines that feed each other without losing energy, and the filters that take it
//! away again at the speed that is asked for in every band.

use crate::kit::{Blur, Drift, Ring, Slide};
use wright_core::SLICE;
use wright_dsp::osc::sine;
use wright_dsp::store::Reach;

pub const N: usize = 16;
pub const BANDS: usize = 9;
/// Where the decay is set. The first and the last one reach to the ends.
pub const CENTRES: [f32; BANDS] = [45.0, 90.0, 180.0, 360.0, 720.0, 1440.0, 2880.0, 5760.0, 10_500.0];

pub type Lanes = [[f32; SLICE]; N];
type Row = [f32; N];

fn kind_of(b: usize) -> usize {
    match b {
        0 => 2,
        8 => 3,
        _ => 1,
    }
}

const Q: f32 = 1.15;

/// How the bands reach into each other, turned around: from wanted levels to settings.
fn solve(rate: f32) -> [[f32; BANDS]; BANDS] {
    let response =
        |b: usize, at: f32| crate::eq::curve(kind_of(b), CENTRES[b], -3.0, if kind_of(b) == 1 { Q } else { 0.7 }, rate, at) / -3.0;
    let mut m = [[0f64; 2 * BANDS]; BANDS];
    for (r, row) in m.iter_mut().enumerate() {
        // The shelves are asked well inside their flat part.
        let at = [30.0, 90.0, 180.0, 360.0, 720.0, 1440.0, 2880.0, 5760.0, 14_500.0][r];
        for b in 0..BANDS {
            row[b] = response(b, at) as f64;
        }
        row[BANDS + r] = 1.0;
    }
    for c in 0..BANDS {
        let best = (c..BANDS).max_by(|a, b| m[*a][c].abs().total_cmp(&m[*b][c].abs())).unwrap_or(c);
        m.swap(c, best);
        let d = m[c][c];
        m[c].iter_mut().for_each(|x| *x /= d);
        let row = m[c];
        for r in (0..BANDS).filter(|r| *r != c) {
            let f = m[r][c];
            for (x, y) in m[r].iter_mut().zip(row) {
                *x -= f * y;
            }
        }
    }
    std::array::from_fn(|r| std::array::from_fn(|c| m[r][BANDS + c] as f32))
}

/// Nine bands for sixteen lanes at once.
pub struct Fade {
    tan: [f32; BANDS],
    solve: [[f32; BANDS]; BANDS],
    a: [[Row; 3]; BANDS],
    m: [[Row; 3]; BANDS],
    s: [[Row; 2]; BANDS],
    gain: Row,
    goal: Row,
    set_for: ([f32; BANDS], Row),
}

impl Fade {
    pub fn new(rate: f32) -> Self {
        Self {
            tan: CENTRES.map(|f| (std::f32::consts::PI * (f / rate).min(0.45)).tan()),
            solve: solve(rate),
            a: [[[0.0; N]; 3]; BANDS],
            m: [[[0.0; N]; 3]; BANDS],
            s: [[[0.0; N]; 2]; BANDS],
            gain: [1.0; N],
            goal: [1.0; N],
            set_for: ([f32::NAN; BANDS], [f32::NAN; N]),
        }
    }

    pub fn clear(&mut self) {
        self.s = [[[0.0; N]; 2]; BANDS];
    }

    /// `loss` in dB per second for every band, `len` in seconds for every lane.
    pub fn set(&mut self, loss: &[f32; BANDS], len: &Row) {
        if self.set_for.0 == *loss && self.set_for.1 == *len {
            return;
        }
        self.set_for = (*loss, *len);
        let mean = loss.iter().sum::<f32>() / BANDS as f32;
        let mut unit = [0f32; BANDS];
        for (u, row) in unit.iter_mut().zip(&self.solve) {
            *u = row.iter().zip(loss).map(|(m, x)| m * (mean - x)).sum();
        }
        for j in 0..N {
            self.goal[j] = wright_dsp::db(-mean * len[j]);
        }
        for b in 0..BANDS {
            let t = self.tan[b];
            for j in 0..N {
                let gain = (unit[b] * len[j]).clamp(-30.0, 30.0);
                let a = (gain * 0.057_564_63).exp();
                let (g, k, m) = match kind_of(b) {
                    1 => (t, 1.0 / (Q * a), [1.0, (a * a - 1.0) / (Q * a), 0.0]),
                    2 => (t / a.sqrt(), 1.0 / 0.7, [1.0, (a - 1.0) / 0.7, a * a - 1.0]),
                    _ => (t * a.sqrt(), 1.0 / 0.7, [a * a, (1.0 - a) * a / 0.7, 1.0 - a * a]),
                };
                let a1 = 1.0 / (1.0 + g * (g + k));
                for (row, x) in self.a[b].iter_mut().zip([a1, g * a1, g * g * a1]) {
                    row[j] = x;
                }
                for (row, x) in self.m[b].iter_mut().zip(m) {
                    row[j] = x;
                }
            }
        }
    }

    pub fn run(&mut self, v: &mut Lanes, n: usize) {
        let mut step = [0f32; N];
        for j in 0..N {
            step[j] = (self.goal[j] - self.gain[j]) / n as f32;
        }
        let mut t = [[0f32; N]; SLICE];
        for (i, row) in t[..n].iter_mut().enumerate() {
            for j in 0..N {
                self.gain[j] += step[j];
                row[j] = v[j][i] * self.gain[j];
            }
        }
        for ((a, m), s) in self.a.iter().zip(&self.m).zip(&mut self.s) {
            let [s0, s1] = s;
            for x in &mut t[..n] {
                for j in 0..N {
                    let v3 = x[j] - s1[j];
                    let v1 = a[0][j] * s0[j] + a[1][j] * v3;
                    let v2 = s1[j] + a[1][j] * s0[j] + a[2][j] * v3;
                    s0[j] = 2.0 * v1 - s0[j];
                    s1[j] = 2.0 * v2 - s1[j];
                    x[j] = m[0][j] * x[j] + m[1][j] * v1 + m[2][j] * v2;
                }
            }
            for j in 0..N {
                if s0[j].abs() < 1e-18 {
                    s0[j] = 0.0;
                }
                if s1[j].abs() < 1e-18 {
                    s1[j] = 0.0;
                }
            }
        }
        for (i, row) in t[..n].iter().enumerate() {
            for j in 0..N {
                v[j][i] = row[j];
            }
        }
    }
}

/// How the lines move.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Motion {
    #[default]
    Sine,
    Drift,
    Chaos,
}

/// What the tank should be like in this slice.
#[derive(Clone, Copy, Debug)]
pub struct Setting {
    /// Whole samples.
    pub lens: Row,
    pub blurs: Row,
    pub blur_gain: f32,
    /// How well the lines of a side mix, 0 to 1.
    pub mixing: f32,
    /// How much the two sides mix, 0 to 1.
    pub cross: f32,
    pub loss: [f32; BANDS],
    /// Depth in samples and speed in Hz of the movement.
    pub depth: f32,
    pub speed: f32,
    pub motion: Motion,
    pub freeze: bool,
    /// Steps of an old converter in the loop, 0 for none.
    pub grain: f32,
    /// Old machines moved their lines in whole samples.
    pub stepped: bool,
}

pub struct Tank {
    rate: f32,
    /// Two lines of nearly the same length together, one of each side.
    lines: [Reach<[Ring; 2]>; N / 2],
    len: [Slide; N],
    blurs: Vec<Blur>,
    fade: Fade,
    phase: f32,
    drifts: Vec<Drift>,
    sway: Row,
    energy: f32,
    kept: Option<f32>,
    /// Seconds since it was frozen.
    held: f32,
}

/// The longest line in seconds.
pub const LONGEST: f32 = 0.42;

impl Tank {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            lines: std::array::from_fn(|_| Reach::new((LONGEST * rate) as usize + 2048)),
            len: [Slide::new(1000.0); N],
            blurs: (0..N).map(|_| Blur::new((0.06 * rate) as usize)).collect(),
            fade: Fade::new(rate),
            phase: 0.0,
            drifts: (0..N as u32).map(|k| Drift::new(k * 71 + 5)).collect(),
            sway: [0.0; N],
            energy: 0.0,
            kept: None,
            held: 0.0,
        }
    }

    pub fn clear(&mut self) {
        self.lines.iter_mut().for_each(Reach::clear);
        self.blurs.iter_mut().for_each(Blur::clear);
        self.fade.clear();
        self.energy = 0.0;
        self.kept = None;
    }

    /// Takes the lengths at once. Only while it is silent.
    pub fn jump(&mut self, s: &Setting) {
        for j in 0..N {
            self.len[j] = Slide::new(s.lens[j]);
            self.blurs[j].len = Slide::new(s.blurs[j]);
        }
    }

    pub fn energy(&self) -> f32 {
        self.energy
    }

    /// Nothing comes in now, but it may at any moment.
    pub fn keep(&mut self, lens: &Row, blurs: Option<&Row>, depth: f32) {
        self.fit(lens, depth);
        for (j, blur) in self.blurs.iter_mut().enumerate() {
            match blurs {
                Some(b) => blur.keep(b[j]),
                None => blur.rest(),
            }
        }
    }

    /// Gives the lines the length that they need.
    fn fit(&mut self, lens: &Row, depth: f32) {
        for (j, pair) in self.lines.iter_mut().enumerate() {
            let far = [j, j + N / 2].map(|j| self.len[j].now.max(lens[j]));
            pair.need((far[0].max(far[1]) + depth) as usize + 4 * SLICE);
        }
    }

    /// `inject` goes into the lines, `out` gets what comes out of them, left in the first eight.
    pub fn run(&mut self, inject: &Lanes, out: &mut Lanes, n: usize, s: &Setting) {
        let mut before = self.sway;
        self.phase = (self.phase + s.speed * n as f32 / self.rate).fract();
        let steps = s.speed * n as f32 / self.rate;
        for j in 0..N {
            let own = 0.72 + 0.56 * ((j * 7 % N) as f32 / N as f32);
            let x = match s.motion {
                Motion::Sine => sine(self.phase * if j % 2 == 0 { 1.0 } else { -1.0 } + j as f32 * 0.1931),
                Motion::Drift => self.drifts[j].step(steps * 2.4 * own),
                Motion::Chaos => 1.7 * self.drifts[j].step(steps * 5.0 * own),
            };
            self.sway[j] = x * s.depth;
        }
        if s.stepped {
            self.sway = self.sway.map(f32::round);
            before = self.sway;
        }
        self.fit(&s.lens, s.depth);
        let mut lens = [0f32; N];
        for j in 0..N {
            self.len[j].goal = s.lens[j];
            self.blurs[j].len.goal = s.blurs[j];
            let (a, b) = self.len[j].step(n, 0.12);
            // Room for the movement and for the reading between samples.
            let low = n as f32 + 8.0;
            let shift = s.depth.min(s.lens[j] * 0.3);
            let (p, q) = (before[j].clamp(-shift, shift), self.sway[j].clamp(-shift, shift));
            match self.lines[j % (N / 2)].peek() {
                Some(pair) => pair[j / (N / 2)].bend((a + p).max(low), (b + q).max(low), &mut out[j][..n]),
                None => out[j][..n].fill(0.0),
            }
            if s.blur_gain > 0.0 {
                self.blurs[j].run(&mut out[j][..n], s.blur_gain, (0.0, 0.0));
            } else {
                self.blurs[j].rest();
            }
            lens[j] = (s.lens[j] + if s.blur_gain > 0.0 { s.blurs[j] } else { 0.0 }) / self.rate;
        }
        if !s.freeze {
            self.fade.set(&s.loss, &lens);
            self.fade.run(out, n);
        }
        let now = out.iter().flat_map(|l| &l[..n]).map(|x| x * x).sum::<f32>() / (n * N) as f32;
        self.energy += (now - self.energy) * (n as f32 / self.rate * 3.0).min(1.0);
        // Moving lines lose a little; a frozen sound gets that back.
        let mut hold = 1.0;
        if s.freeze {
            self.held += n as f32 / self.rate;
            // Before, the filters took a part away on every round, so the level to keep is only
            // known when all lines have gone round without them.
            if self.held > 1.2 {
                let kept = *self.kept.get_or_insert(self.energy);
                if self.energy > 1e-12 {
                    hold = (kept / self.energy).clamp(0.5, 2.0).powf(0.05);
                }
            }
        } else {
            self.kept = None;
            self.held = 0.0;
        }
        let mut v = *out;
        turn(&mut v, n, s.mixing, s.cross);
        for j in 0..N {
            let lane = &mut v[j];
            for i in 0..n {
                lane[i] = lane[i] * hold + inject[j][i];
            }
            if s.grain > 0.0 {
                // Rounds to steps; adding and subtracting a large number does it for a whole
                // slice at once.
                const BIG: f32 = 12_582_912.0;
                let up = 1.0 / s.grain;
                for x in &mut lane[..n] {
                    *x = ((*x * up + BIG) - BIG) * s.grain;
                }
            }
            if let Some(pair) = self.lines[j % (N / 2)].get() {
                pair[j / (N / 2)].push(&lane[..n]);
            }
        }
    }
}

/// Mixes the lines by turning pairs. Turns lose no energy, whatever the angle.
fn turn(v: &mut Lanes, n: usize, mixing: f32, cross: f32) {
    let quarter = std::f32::consts::FRAC_PI_4;
    for step in [1usize, 2, 4, 8] {
        let (s, c) = (quarter * if step == 8 { cross } else { mixing }).sin_cos();
        for i in (0..N).step_by(step * 2) {
            for j in i..i + step {
                let (a, b) = v.split_at_mut(j + step);
                let (a, b) = (&mut a[j], &mut b[0]);
                for k in 0..n {
                    let (p, q) = (a[k], b[k]);
                    a[k] = c * p + s * q;
                    b[k] = c * q - s * p;
                }
            }
        }
    }
    // Every line continues in another one, so that no group of them stays among itself.
    for half in v.chunks_mut(N / 2) {
        half.rotate_right(3);
    }
}

/// Lengths between two times in ms, spread evenly in the logarithm, without common factors.
pub fn lengths(short: f32, long: f32, rate: f32, seed: u32) -> Row {
    let mut rng = wright_dsp::Rng::new(seed);
    let mut out = [0f32; N];
    let mut taken = [0usize; N];
    for k in 0..N {
        // The two sides alternate.
        let place = (k % 8 * 2 + k / 8) as f32;
        let t = ((place + 0.5 + 0.6 * rng.both() * 0.5) / N as f32).clamp(0.0, 1.0);
        let ms = short * (long / short).powf(t);
        let mut x = ((ms * rate / 1000.0) as usize).clamp(SLICE + 12, (LONGEST * rate) as usize);
        while !is_prime(x) || taken.contains(&x) {
            x += 1;
        }
        taken[k] = x;
        out[k] = x as f32;
    }
    out
}

fn is_prime(x: usize) -> bool {
    x > 1 && (2..).take_while(|d| d * d <= x).all(|d| !x.is_multiple_of(d))
}
