//! Filters whose loudness curve is that of the analogue original up to the top of the band.
//!
//! Every shape is first written as analogue sections. The usual way to make them digital bends
//! the curve near half the sample rate. Here the poles are placed where the analogue ones ring,
//! the zeros are fitted to the wanted curve, and a few steps of least squares (in decibels)
//! remove most of what is left. The result runs without any delay.

use std::f64::consts::{FRAC_1_SQRT_2, PI, TAU};
use wright_dsp::db_to_gain;
use wright_dsp::realfft::num_complex::Complex64;

/// `(b0 s² + b1 s + b2) / (a0 s² + a1 s + a2)` with `s = j` at the frequency `f`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Section {
    pub b: [f64; 3],
    pub a: [f64; 3],
    pub f: f64,
}

impl Section {
    pub const ONE: Section = Section { b: [0.0, 0.0, 1.0], a: [0.0, 0.0, 1.0], f: 1000.0 };

    /// Square of the gain at a frequency.
    #[inline]
    pub fn power(&self, freq: f64) -> f64 {
        let u = (freq / self.f) * (freq / self.f);
        let (n, d) = (self.b[2] - self.b[0] * u, self.a[2] - self.a[0] * u);
        (n * n + self.b[1] * self.b[1] * u) / (d * d + self.a[1] * self.a[1] * u).max(1e-300)
    }

    pub fn response(&self, freq: f64) -> Complex64 {
        let w = freq / self.f;
        let part = |c: &[f64; 3]| Complex64::new(c[2] - c[0] * w * w, c[1] * w);
        part(&self.b) / part(&self.a)
    }

    fn times(&self, o: &Section) -> Section {
        // Both of first order: together they are one of second order at the frequency of `self`.
        let r = self.f / o.f;
        let join = |x: &[f64; 3], y: &[f64; 3]| [x[1] * y[1] * r, x[1] * y[2] + x[2] * y[1] * r, x[2] * y[2]];
        Section { b: join(&self.b, &o.b), a: join(&self.a, &o.a), f: self.f }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Shape {
    Bell,
    LowShelf,
    LowCut,
    HighShelf,
    HighCut,
    Notch,
    BandPass,
    TiltShelf,
    FlatTilt,
    AllPass,
}

impl Shape {
    pub const ALL: [Shape; 10] = [
        Shape::Bell,
        Shape::LowShelf,
        Shape::LowCut,
        Shape::HighShelf,
        Shape::HighCut,
        Shape::Notch,
        Shape::BandPass,
        Shape::TiltShelf,
        Shape::FlatTilt,
        Shape::AllPass,
    ];

    pub fn of(k: usize) -> Shape {
        Self::ALL[k.min(9)]
    }

    pub fn has_gain(self) -> bool {
        matches!(self, Shape::Bell | Shape::LowShelf | Shape::HighShelf | Shape::TiltShelf | Shape::FlatTilt)
    }
}

/// Slopes in steps of 6 dB per octave; one more is the wall.
pub const STEEPEST: usize = 16;
pub const WALL: usize = STEEPEST + 1;
pub const MOST: usize = 8;

/// The sections of one band.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chain {
    pub s: [Section; MOST],
    pub n: usize,
    pub through: bool,
}

impl Chain {
    fn new() -> Self {
        Self { s: [Section::ONE; MOST], n: 0, through: false }
    }

    fn push(&mut self, b: [f64; 3], a: [f64; 3], f: f64) {
        if self.n < MOST {
            self.s[self.n] = Section { b, a, f };
            self.n += 1;
        }
    }

    pub fn sections(&self) -> &[Section] {
        &self.s[..self.n]
    }

    pub fn power(&self, f: f64) -> f64 {
        self.sections().iter().map(|s| s.power(f)).product()
    }

    pub fn response(&self, f: f64) -> Complex64 {
        self.sections().iter().map(|s| s.response(f)).product()
    }
}

/// Damping of the pairs of a Butterworth filter: `1 / Q`, the least damped pair last.
fn pairs(n: usize) -> impl Iterator<Item = f64> {
    (1..=n / 2).rev().map(move |k| 2.0 * ((2 * k - 1) as f64 * PI / (2 * n) as f64).sin())
}

/// The two pairs of poles that a complex pole `p` of the low-pass becomes around `f`.
fn split(p: Complex64, width: f64) -> [[f64; 3]; 2] {
    let h = p * width * 0.5;
    let root = (h * h - 1.0).sqrt();
    [h + root, h - root].map(|r| [1.0, -2.0 * r.re, r.norm_sqr()])
}

/// The analogue sections of a band. `slope` counts steps of 6 dB per octave.
pub fn chain(shape: Shape, f: f64, gain: f64, q: f64, slope: usize) -> Chain {
    let mut c = Chain::new();
    let q = q.max(0.02);
    let n = slope.clamp(1, STEEPEST);
    let wall = slope >= WALL;
    match shape {
        Shape::LowCut | Shape::HighCut => {
            let flip = |x: [f64; 3]| if shape == Shape::LowCut { [x[2], x[1], x[0]] } else { x };
            if wall {
                // Flat in the pass band and at least 96 dB down from a third above the corner on.
                let deep = (10f64.powf(9.6) - 1.0).sqrt();
                let edge = (deep.acosh() / STEEPEST as f64).cosh();
                let mu = deep.asinh() / STEEPEST as f64;
                for k in (1..=STEEPEST / 2).rev() {
                    let t = (2 * k - 1) as f64 * PI / (2 * STEEPEST) as f64;
                    let p = Complex64::new(-mu.sinh() * t.sin(), mu.cosh() * t.cos()).inv() * edge;
                    let z = edge / t.cos();
                    let m = p.norm_sqr();
                    c.push(flip([m / (z * z), 0.0, m]), flip([1.0, -2.0 * p.re, m]), f);
                }
            } else {
                if n % 2 == 1 {
                    c.push(if shape == Shape::LowCut { [0.0, 1.0, 0.0] } else { [0.0, 0.0, 1.0] }, [0.0, 1.0, 1.0], f);
                }
                let last = n / 2;
                for (k, d) in pairs(n).enumerate() {
                    let d = if k + 1 == last { d * FRAC_1_SQRT_2 / q } else { d };
                    c.push(flip([0.0, 0.0, 1.0]), [1.0, d, 1.0], f);
                }
            }
        }
        Shape::LowShelf | Shape::HighShelf | Shape::TiltShelf => {
            let (up, down) = (db_to_gain(gain / (2 * n) as f64), db_to_gain(-gain / (2 * n) as f64));
            let high = shape != Shape::LowShelf;
            let flip = |x: [f64; 3]| if high { [x[2], x[1], x[0]] } else { x };
            if n % 2 == 1 {
                let line = |g: f64| if high { [0.0, g, 1.0] } else { [0.0, 1.0, g] };
                c.push(line(up), line(down), f);
            }
            let last = n / 2;
            for (k, d) in pairs(n).enumerate() {
                let d = if k + 1 == last { d * FRAC_1_SQRT_2 / q } else { d };
                c.push(flip([1.0, up * d, up * up]), flip([1.0, down * d, down * down]), f);
            }
            if shape == Shape::TiltShelf {
                let g = db_to_gain(-gain / 2.0);
                c.s[0].b = c.s[0].b.map(|x| x * g);
            }
        }
        Shape::Bell | Shape::BandPass | Shape::Notch => {
            let m = n.div_ceil(2);
            let width = 1.0 / q;
            let bell = shape == Shape::Bell;
            let (up, down) = if bell { (db_to_gain(gain / (2 * m) as f64), db_to_gain(-gain / (2 * m) as f64)) } else { (1.0, 1.0) };
            let top = match shape {
                Shape::BandPass => [0.0, width, 0.0],
                _ => [1.0, 0.0, 1.0],
            };
            if m % 2 == 1 {
                c.push(if bell { [1.0, up * width, 1.0] } else { top }, [1.0, down * width, 1.0], f);
            }
            for k in 1..=m / 2 {
                let t = (2 * k - 1) as f64 * PI / (2 * m) as f64;
                let p = Complex64::new(-t.sin(), t.cos());
                let poles = if shape == Shape::Notch { split(p.inv(), width) } else { split(p * down, width) };
                let zeros = split(p * up, width);
                for i in 0..2 {
                    c.push(if bell { zeros[i] } else { top }, poles[i], f);
                }
            }
        }
        Shape::FlatTilt => {
            // A straight line made of small steps, one for each octave.
            let each = gain / 5.0;
            let (up, down) = (db_to_gain(each / 2.0), db_to_gain(-each / 2.0));
            for k in 0..6 {
                let one = |f: f64| Section { b: [0.0, up, 1.0], a: [0.0, down, 1.0], f };
                let low = 14.0 * 4f64.powi(k);
                let s = one(low).times(&one(low * 2.0));
                c.push(s.b, s.a, s.f);
            }
            let g = 1.0 / c.power(f).sqrt();
            c.s[0].b = c.s[0].b.map(|x| x * g);
        }
        Shape::AllPass => {
            c.through = true;
            if n == 1 {
                c.push([0.0, -1.0, 1.0], [0.0, 1.0, 1.0], f);
            } else {
                for _ in 0..n / 2 {
                    c.push([1.0, -1.0 / q, 1.0], [1.0, 1.0 / q, 1.0], f);
                }
            }
        }
    }
    c
}

/// What a running section needs: one step of a state variable filter and how its three outputs
/// are mixed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tune {
    pub x: [f64; 6],
}

impl Tune {
    pub const PASS: Tune = Tune { x: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0] };

    /// From `s² b0 + s b1 + b2` over `s² + s a1 + a2`, where `s` is `j tan(w / 2)`.
    fn new(b: [f64; 3], a1: f64, a2: f64) -> Self {
        let g = a2.max(1e-18).sqrt();
        let k = a1 / g;
        let t = 1.0 / (1.0 + g * (g + k));
        let (high, band, low) = (b[0], b[1] / g, b[2] / (g * g));
        Self { x: [t, g * t, g * g * t, high, band - k * high, low - high] }
    }

    /// The response of the running filter.
    pub fn response(&self, freq: f64, rate: f64) -> Complex64 {
        let [a1, a2, _, c0, c1, c2] = self.x;
        let g = a2 / a1;
        let k = (1.0 / a1 - 1.0) / g - g;
        let s = Complex64::new(0.0, (PI * freq / rate).tan() / g);
        let d = s * s + s * k + 1.0;
        let (v1, v2) = (s / d, d.inv());
        Complex64::new(c0, 0.0) + v1 * c1 + v2 * c2
    }
}

const WIDE: usize = 20;
const NEAR: [f64; 9] = [0.0, -0.3, 0.3, -0.8, 0.8, -1.8, 1.8, -4.0, 4.0];
const POINTS: usize = WIDE + NEAR.len();

/// The frequencies at which a filter is compared with its original.
#[derive(Clone, Copy, Debug)]
pub struct Grid {
    f: [f64; POINTS],
    u: [f64; POINTS],
    rate: f64,
}

impl Grid {
    pub fn new(freq: f64, q: f64, rate: f64) -> Self {
        let top = (0.4545 * rate).min(20_500.0);
        let bottom = (freq / 16.0).clamp(4.0, 400.0);
        let f: [f64; POINTS] = std::array::from_fn(|k| {
            if k < WIDE {
                bottom * (top / bottom).powf(k as f64 / (WIDE - 1) as f64)
            } else {
                (freq * (NEAR[k - WIDE] / (2.0 * q.max(0.5))).exp()).clamp(bottom, top)
            }
        });
        Self { f, u: f.map(|f| (PI * f / rate).tan().powi(2)), rate }
    }
}

/// Solves a small system of equations with a positive matrix. Returns false if there is none.
fn solve<const N: usize>(m: &mut [[f64; N]; N], y: &mut [f64; N]) -> bool {
    for i in 0..N {
        let p = m[i][i];
        if p.abs() < 1e-300 || !p.is_finite() {
            return false;
        }
        for j in i + 1..N {
            let r = m[j][i] / p;
            for k in i..N {
                m[j][k] -= r * m[i][k];
            }
            y[j] -= r * y[i];
        }
    }
    for i in (0..N).rev() {
        let sum: f64 = (i + 1..N).map(|k| m[i][k] * y[k]).sum();
        y[i] = (y[i] - sum) / m[i][i];
    }
    true
}

/// Makes a whole band digital. `fine` takes the time to polish the result, which is right for
/// everything that does not move all the time. Each section then also makes good what the ones
/// before it have missed.
pub fn digital(c: &Chain, grid: &Grid, fine: bool, out: &mut [Tune; MOST]) -> usize {
    let mut owed = [1.0; POINTS];
    for (s, t) in c.sections().iter().zip(out.iter_mut()) {
        *t = one(s, grid, c.through, false, &mut owed);
    }
    if fine && !c.through {
        // Steep bands do not always gain from it.
        let mut other = *out;
        for (s, t) in c.sections().iter().zip(other.iter_mut()) {
            *t = one(s, grid, c.through, true, &mut owed);
        }
        if miss(c, grid, &other) < miss(c, grid, out) {
            *out = other;
        }
    }
    c.n
}

/// How far a finished band is from its original, in the parts that one hears.
fn miss(c: &Chain, grid: &Grid, t: &[Tune; MOST]) -> f64 {
    grid.f
        .iter()
        .map(|f| {
            let want = c.power(*f).max(1e-14);
            let got: f64 = t[..c.n].iter().map(|t| t.response(*f, grid.rate).norm_sqr()).product();
            (got.max(1e-14) / want).ln().powi(2) * (want * 100.0).min(1.0)
        })
        .sum()
}

fn one(s: &Section, grid: &Grid, through: bool, fine: bool, owed: &mut [f64; POINTS]) -> Tune {
    let rate = grid.rate;
    let mut s = *s;
    if s.a[0] == 0.0 && s.a[1] == 0.0 {
        return Tune::PASS;
    }
    if s.a[0] == 0.0 && s.b[0] == 0.0 {
        // First order: a pair that cancels itself gives the fit something to work with.
        let c = (0.42 * rate / s.f).max(1.3);
        let more = |x: [f64; 3]| [x[1], x[2] + c * x[1], c * x[2]];
        if through {
            let g = (PI * (s.f / rate).min(0.49)).tan();
            return Tune::new([-1.0, 0.0, g * g], 2.0 * g, g * g);
        }
        s = Section { b: more(s.b), a: more(s.a), f: s.f };
    }
    // Zeros that ring more than the poles are easier to hit as poles of the upside-down curve.
    let (dz, dp) = (s.b[1] * s.b[1] * s.a[0] * s.a[2], s.a[1] * s.a[1] * s.b[0] * s.b[2]);
    let regular = s.b.iter().all(|x| *x > 0.0);
    let flip = regular && !through && if (dz - dp).abs() > 1e-6 * dp.abs() { dz < dp } else { s.b[2] * s.a[0] < s.a[2] * s.b[0] };
    if flip {
        std::mem::swap(&mut s.a, &mut s.b);
    }
    // Poles at the place where the analogue ones ring.
    let wn = (TAU * s.f / rate * (s.a[2] / s.a[0]).sqrt()).min(60.0);
    let zeta = s.a[1] / (2.0 * (s.a[0] * s.a[2]).sqrt());
    let e = (-zeta * wn).exp();
    let turn = if zeta <= 1.0 {
        e * (wn * (1.0 - zeta * zeta).sqrt()).cos()
    } else {
        0.5 * ((wn * ((zeta * zeta - 1.0).sqrt() - zeta)).exp() + (-wn * ((zeta * zeta - 1.0).sqrt() + zeta)).exp())
    };
    let (z1, z2) = (-2.0 * turn, e * e);
    let below = 1.0 - z1 + z2;
    let mut pn = ((1.0 + z1 + z2) / below).max(1e-14);
    let mut pk = (2.0 * (1.0 - z2) / below).powi(2).max(1e-20);
    if through {
        let (a1, a2) = (pk.sqrt(), pn);
        return Tune::new([1.0, -a1, a2], a1, a2);
    }
    let mut want = grid.f.map(|f| s.power(f).max(1e-14));
    let best = want.iter().fold(0f64, |a, x| a.max(*x));
    // Zeros that must stay exactly where they are: at 0 Hz or on a frequency that vanishes.
    let at_zero = s.b[2] == 0.0;
    let both_at_zero = at_zero && s.b[1] == 0.0 && s.f < 0.06 * rate;
    let gone = s.f * (s.b[2] / s.b[0].max(1e-30)).sqrt() / rate;
    let vanishing = s.b[1] == 0.0 && s.b[0] > 0.0 && s.b[2] > 0.0 && gone < 0.49;
    let hole = (PI * gone.min(0.49)).tan().powi(2);
    let mut m = [[0f64; 3]; 3];
    let mut y = [0f64; 3];
    for (u, t) in grid.u.iter().zip(&want) {
        let d = t * ((pn - u).powi(2) + pk * u);
        // Around a hole nobody counts decibels: there the loud parts have to fit.
        let w = if vanishing { (t / best).powi(2) } else { 1.0 } / (d * d);
        let basis = if vanishing {
            [0.0, 0.0, (hole - u).powi(2)]
        } else {
            [if at_zero { 0.0 } else { 1.0 }, if both_at_zero { 0.0 } else { *u }, u * u]
        };
        for i in 0..3 {
            for j in 0..3 {
                m[i][j] += w * basis[i] * basis[j];
            }
            y[i] += w * basis[i] * d;
        }
    }
    for i in 0..3 {
        if m[i][i] == 0.0 {
            m[i][i] = 1.0;
            y[i] = 0.0;
        }
        m[i][i] *= 1.0 + 1e-12;
    }
    if !solve(&mut m, &mut y) {
        return Tune::PASS;
    }
    let top = if vanishing { y[2].max(1e-300) } else { y[2].max(1e-9 * want[WIDE - 1] * grid.u[WIDE - 1].max(1.0)) };
    let (mut zn, mut zk) = if vanishing {
        (hole, 0.0)
    } else {
        let zn = (y[0].max(0.0) / top).sqrt();
        (zn, (y[1] / top + 2.0 * zn).max(0.0))
    };
    let mut gain = top;
    if fine {
        let free = [true, !at_zero && !vanishing && zn > 0.0, !both_at_zero && !vanishing && zk > 0.0, true, true];
        for (w, o) in want.iter_mut().zip(owed.iter()) {
            *w *= if flip { 1.0 / o } else { *o };
        }
        polish(grid, &want, &mut [&mut gain, &mut zn, &mut zk, &mut pn, &mut pk], free, if vanishing { 1e-3 * best } else { 0.0 });
        for ((o, w), u) in owed.iter_mut().zip(&want).zip(&grid.u) {
            let left = w * ((pn - u).powi(2) + pk * u) / (gain * ((zn - u).powi(2) + zk * u)).max(1e-300);
            *o = if flip { 1.0 / left } else { left }.clamp(0.7, 1.4);
        }
    }
    let (g, b1, a1) = (gain.sqrt(), zk.sqrt(), pk.sqrt());
    if flip {
        // Upside down again.
        Tune::new([1.0 / g, a1 / g, pn / g], b1, zn)
    } else {
        Tune::new([g, g * b1, g * zn], a1, pn)
    }
}

/// Moves poles and zeros until the difference in decibels is as small as it gets.
fn polish(grid: &Grid, want: &[f64; POINTS], x: &mut [&mut f64; 5], free: [bool; 5], floor: f64) {
    let mut p: [f64; 5] = std::array::from_fn(|k| x[k].max(1e-300).ln());
    let goal = want.map(f64::ln);
    // What nobody hears counts less.
    let weight: [f64; POINTS] = std::array::from_fn(|k| if want[k] < floor { 0.0 } else { (1.0 + (goal[k] + 6.9) / 6.9).clamp(0.03, 1.0) });
    let off = |p: &[f64; 5]| {
        let v: [f64; 5] = std::array::from_fn(|k| if free[k] || k > 2 { p[k].exp() } else { *x[k] });
        (v, move |u: f64| ((v[1] - u).powi(2) + v[2] * u, (v[3] - u).powi(2) + v[4] * u))
    };
    let cost = |p: &[f64; 5]| {
        let (_, parts) = off(p);
        (0..POINTS)
            .map(|i| {
                let (n, d) = parts(grid.u[i]);
                (weight[i] * (p[0] + (n.max(1e-300) / d.max(1e-300)).ln() - goal[i])).powi(2)
            })
            .sum::<f64>()
    };
    let mut damp = 1e-3;
    let mut now = cost(&p);
    for _ in 0..12 {
        let (v, parts) = off(&p);
        let mut m = [[0f64; 5]; 5];
        let mut y = [0f64; 5];
        for i in 0..POINTS {
            let u = grid.u[i];
            let (n, d) = parts(u);
            let (n, d) = (n.max(1e-300), d.max(1e-300));
            let e = weight[i] * (p[0] + (n / d).ln() - goal[i]);
            let row = [1.0, 2.0 * (v[1] - u) * v[1] / n, u * v[2] / n, -2.0 * (v[3] - u) * v[3] / d, -u * v[4] / d];
            for a in (0..5).filter(|a| free[*a]) {
                for b in (0..5).filter(|b| free[*b]) {
                    m[a][b] += weight[i] * weight[i] * row[a] * row[b];
                }
                y[a] -= weight[i] * row[a] * e;
            }
        }
        for a in 0..5 {
            m[a][a] = if free[a] { m[a][a] * (1.0 + damp) + 1e-9 } else { 1.0 };
        }
        if !solve(&mut m, &mut y) {
            break;
        }
        let next: [f64; 5] = std::array::from_fn(|k| p[k] + y[k].clamp(-1.0, 1.0));
        let then = cost(&next);
        if then < now {
            let gained = now - then;
            (p, now) = (next, then);
            damp *= 0.2;
            if gained < 1e-9 {
                break;
            }
        } else {
            damp *= 12.0;
            if damp > 1e6 {
                break;
            }
        }
    }
    for k in 0..5 {
        if free[k] {
            *x[k] = p[k].exp();
        }
    }
}

/// Two channels through one section. New settings are reached in a straight line within one
/// slice, so that moving controls stay silent.
#[derive(Clone, Copy, Debug)]
pub struct Cell {
    now: [f64; 6],
    goal: [f64; 6],
    s: [[f64; 2]; 2],
}

impl Default for Cell {
    fn default() -> Self {
        Self { now: Tune::PASS.x, goal: Tune::PASS.x, s: [[0.0; 2]; 2] }
    }
}

impl Cell {
    pub fn set(&mut self, t: Tune) {
        self.goal = t.x;
    }

    pub fn jump(&mut self, t: Tune) {
        self.goal = t.x;
        self.now = t.x;
    }

    pub fn clear(&mut self) {
        self.s = [[0.0; 2]; 2];
    }

    /// `C` channels at once: `[left, right]` or only the first.
    #[inline]
    pub fn run<const C: usize>(&mut self, buf: &mut [[f64; C]]) {
        let step = if self.now == self.goal {
            None
        } else {
            Some(std::array::from_fn::<f64, 6, _>(|k| (self.goal[k] - self.now[k]) / buf.len().max(1) as f64))
        };
        let mut c = self.now;
        let mut s = self.s;
        for x in buf.iter_mut() {
            if let Some(d) = &step {
                for k in 0..6 {
                    c[k] += d[k];
                }
            }
            for i in 0..C {
                let v3 = x[i] - s[1][i];
                let v1 = c[0] * s[0][i] + c[1] * v3;
                let v2 = s[1][i] + c[1] * s[0][i] + c[2] * v3;
                s[0][i] = 2.0 * v1 - s[0][i];
                s[1][i] = 2.0 * v2 - s[1][i];
                x[i] = c[3] * x[i] + c[4] * v1 + c[5] * v2;
            }
        }
        for row in &mut s {
            *row = row.map(wright_dsp::flush);
        }
        self.s = s;
        self.now = self.goal;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Largest distance in dB between a band and its analogue original, where that is louder
    /// than `floor`.
    pub fn distance(shape: Shape, f: f64, gain: f64, q: f64, slope: usize, rate: f64, floor: f64, fine: bool) -> (f64, f64) {
        let c = chain(shape, f, gain, q, slope);
        let grid = Grid::new(f, q, rate);
        let mut t = [Tune::PASS; MOST];
        let n = digital(&c, &grid, fine, &mut t);
        let t = &t[..n];
        let mut worst = (0.0, 0.0);
        for k in 0..400 {
            let x = 20.0 * 1000f64.powf(k as f64 / 399.0);
            let want = 10.0 * c.power(x).max(1e-30).log10();
            let got = 20.0 * t.iter().map(|t| t.response(x, rate)).product::<Complex64>().norm().max(1e-30).log10();
            if want > floor && (want - got).abs() > worst.0 {
                worst = ((want - got).abs(), x);
            }
        }
        worst
    }

    #[test]
    #[ignore = "prints a table"]
    fn table() {
        for rate in [44_100.0, 48_000.0, 96_000.0] {
            for (name, shape, gain, q, slope) in [
                ("bell +12", Shape::Bell, 12.0, 1.0, 2),
                ("bell -12", Shape::Bell, -12.0, 1.0, 2),
                ("bell +24 wide", Shape::Bell, 24.0, 0.4, 2),
                ("bell +6 q.3", Shape::Bell, 6.0, 0.3, 2),
                ("bell -18 q8", Shape::Bell, -18.0, 8.0, 2),
                ("bell +9 24", Shape::Bell, 9.0, 1.0, 4),
                ("bell -9 96", Shape::Bell, -9.0, 1.0, 16),
                ("low shelf", Shape::LowShelf, 9.0, 0.71, 2),
                ("high shelf", Shape::HighShelf, 9.0, 0.71, 2),
                ("high shelf -", Shape::HighShelf, -15.0, 0.71, 2),
                ("shelf 6", Shape::HighShelf, 9.0, 0.71, 1),
                ("shelf 48", Shape::HighShelf, 9.0, 0.71, 8),
                ("low cut 6", Shape::LowCut, 0.0, 0.71, 1),
                ("low cut 12", Shape::LowCut, 0.0, 0.71, 2),
                ("low cut 96", Shape::LowCut, 0.0, 0.71, 16),
                ("low wall", Shape::LowCut, 0.0, 0.71, 17),
                ("high cut 6", Shape::HighCut, 0.0, 0.71, 1),
                ("high cut 12", Shape::HighCut, 0.0, 0.71, 2),
                ("high cut q3", Shape::HighCut, 0.0, 3.0, 2),
                ("high cut 96", Shape::HighCut, 0.0, 0.71, 16),
                ("high wall", Shape::HighCut, 0.0, 0.71, 17),
                ("notch", Shape::Notch, 0.0, 1.0, 2),
                ("notch 24", Shape::Notch, 0.0, 1.0, 4),
                ("band pass", Shape::BandPass, 0.0, 1.0, 2),
                ("band pass 36", Shape::BandPass, 0.0, 1.0, 6),
                ("tilt", Shape::TiltShelf, 9.0, 0.71, 1),
                ("flat tilt", Shape::FlatTilt, 9.0, 1.0, 1),
            ] {
                print!("{rate:>6} {name:<14}");
                for f in [30.0, 200.0, 1000.0, 4000.0, 8000.0, 12_000.0, 16_000.0, 20_000.0] {
                    let (a, at) = distance(shape, f, gain, q, slope, rate, -40.0, true);
                    let b = distance(shape, f, gain, q, slope, rate, -40.0, false).0;
                    print!(" {a:5.2}/{b:5.2}@{:<4.1}", at / 1000.0);
                }
                println!();
            }
        }
    }
}
