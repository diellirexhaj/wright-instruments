//! Moves whole chords, with hardly any delay.
//!
//! The sound goes through 240 narrow filters whose outputs turn in the complex plane. Every group
//! of neighbours that hears the same partial is turned faster or slower together, by exactly as
//! much as that partial has to move. The filters themselves are left alone, so a pluck stays a
//! pluck, and there is no window that would have to be filled first.

use std::f32::consts::{PI, TAU};

/// The number of filters. All loops go over all of them, so that the compiler can do four or
/// eight at once.
pub const MOST: usize = 240;
/// Different shifts at the same time.
pub const VOICES: usize = 3;
/// Decisions are made every so many samples.
const STEP: usize = 32;
const STAGES: usize = 3;
/// Settings between narrow and wide filters.
const SHAPES: usize = 11;
type Row = [f32; MOST];

/// The angle of a complex number, about 0.0002 off at most.
#[inline]
fn angle(im: f32, re: f32) -> f32 {
    let (x, y) = (re.abs(), im.abs());
    let (small, large) = if x < y { (x, y) } else { (y, x) };
    let t = small / (large + 1e-30);
    let s = t * t;
    let a = ((((-0.013_480_47 * s + 0.057_477_314) * s - 0.121_239_07) * s + 0.195_635_92) * s - 0.332_994_6) * s * t + 0.999_995_6 * t;
    let a = if y > x { PI / 2.0 - a } else { a };
    let a = if re < 0.0 { PI - a } else { a };
    if im < 0.0 { -a } else { a }
}

/// Well below the first of these the filters lie evenly, above it their distance grows with the
/// frequency, and above the second even faster. The overtones of six strings are about 40 Hz apart,
/// up to 2 kHz and more, and that is where most of the filters have to be. An ear would put them
/// lower, and at the top nobody hears single partials.
const EVEN: f32 = 2000.0;
const TOP: f32 = 8000.0;
const BOTH: f32 = EVEN * TOP / (TOP - EVEN);

/// Width of the bands that an ear has.
fn erb(f: f32) -> f32 {
    24.7 * (0.004_37 * f + 1.0)
}

/// The number of a filter grows with this, and with frequency at this rate.
fn place(f: f32) -> f32 {
    BOTH * ((1.0 + f / EVEN) / (1.0 + f / TOP)).ln()
}

/// The frequency of a place.
fn at_place(p: f32) -> f32 {
    let y = (p / BOTH).exp();
    (y - 1.0) / (1.0 / EVEN - y / TOP)
}

/// The filters for one tightness, worked out before anything sounds.
#[derive(Clone)]
struct Shape {
    /// Middle of each band, radians per sample.
    middle: Row,
    pole_re: Row,
    pole_im: Row,
    gain: Row,
    /// What goes into each band: the gain of all its poles, turned so that its loudest moment
    /// meets that of its neighbours.
    into_re: Row,
    into_im: Row,
    /// Loudness of the bands with which all of them together change nothing.
    weight: Row,
    /// Turning of one step by the middle of the band alone.
    back_re: Row,
    back_im: Row,
}

impl Shape {
    fn new(rate: f32, tight: f32) -> Self {
        let mut s = Self {
            middle: [0.0; MOST],
            pole_re: [0.0; MOST],
            pole_im: [0.0; MOST],
            gain: [0.0; MOST],
            into_re: [0.0; MOST],
            into_im: [0.0; MOST],
            weight: [0.0; MOST],
            back_re: [1.0; MOST],
            back_im: [0.0; MOST],
        };
        // As narrow as their distance allows, or nearly as wide as those of an ear.
        let wide = ((tight - 0.2) / 0.8).max(0.0);
        let (low, high) = (place(34.0), place((rate * 0.44).min(14_500.0)));
        let step = (high - low) / (MOST - 1) as f32;
        // Such a filter is loudest a moment after a click, low ones later than high ones. All of
        // them are turned so that they swing together at that moment, or they would cancel out.
        let (mut lean, mut before) = (0f64, (0f64, 0f64));
        for k in 0..MOST {
            let f = at_place(low + step * k as f32);
            let apart = step * (1.0 + f / EVEN) * (1.0 + f / TOP);
            let width = apart.powf(1.0 - wide) * erb(f).max(apart).powf(wide);
            s.weight[k] = 2.0 * apart / width;
            // Three poles in a row are narrower than one.
            let edge = width / (2.0 * (2f32.powf(1.0 / STAGES as f32) - 1.0).sqrt());
            let r = (-TAU * edge / rate).exp();
            let w = TAU * f / rate;
            let late = 1.6 / (TAU * edge / rate) as f64;
            if k > 0 {
                lean -= 0.5 * (late + before.0) * (w as f64 - before.1);
            }
            before = (late, w as f64);
            let (sin, cos) = ((lean % std::f64::consts::TAU) as f32).sin_cos();
            let g = 1.0 - r;
            (s.into_re[k], s.into_im[k]) = (cos * g * g * g, sin * g * g * g);
            s.middle[k] = w;
            (s.pole_re[k], s.pole_im[k], s.gain[k]) = (r * w.cos(), r * w.sin(), g);
            (s.back_re[k], s.back_im[k]) = ((w * STEP as f32).cos(), (w * STEP as f32).sin());
        }
        // What the bands around it do to the middle of each band.
        const NEAR: usize = 48;
        let mut seen = vec![[(0f32, 0f32); 2 * NEAR + 1]; MOST];
        for (k, row) in seen.iter_mut().enumerate() {
            let (sin, cos) = s.middle[k].sin_cos();
            for (j, x) in row.iter_mut().enumerate() {
                let Some(b) = (k + j).checked_sub(NEAR).filter(|b| *b < MOST) else { continue };
                // Pole p, looked at from e^jw: 1 - p e^-jw.
                let (a, c) = (1.0 - (s.pole_re[b] * cos + s.pole_im[b] * sin), -(s.pole_im[b] * cos - s.pole_re[b] * sin));
                let d = a * a + c * c;
                let (p, q) = (a / d, -c / d);
                let (mut u, mut v) = (0.5 * s.into_re[b], 0.5 * s.into_im[b]);
                for _ in 0..STAGES {
                    (u, v) = (u * p - v * q, u * q + v * p);
                }
                *x = (u, v);
            }
        }
        for _ in 0..12 {
            let old = s.weight;
            for (k, row) in seen.iter().enumerate() {
                let (mut re, mut im) = (0.0, 0.0);
                for (j, x) in row.iter().enumerate() {
                    if let Some(w) = (k + j).checked_sub(NEAR).and_then(|b| old.get(b)) {
                        re += w * x.0;
                        im += w * x.1;
                    }
                }
                s.weight[k] = (old[k] / (re * re + im * im).sqrt().max(0.05)).min(4.0);
            }
        }
        s
    }
}

#[derive(Clone)]
struct Channel {
    re: [Row; STAGES],
    im: [Row; STAGES],
    /// What is kept while the sound is held.
    held_re: Row,
    held_im: Row,
}

impl Channel {
    const NEW: Self = Self { re: [[0.0; MOST]; STAGES], im: [[0.0; MOST]; STAGES], held_re: [0.0; MOST], held_im: [0.0; MOST] };
}

#[derive(Clone, Copy)]
struct Turn {
    re: Row,
    im: Row,
    by_re: Row,
    by_im: Row,
    /// Samples until a voice that became silent is forgotten.
    left: usize,
}

impl Turn {
    const NEW: Self = Self { re: [0.0; MOST], im: [0.0; MOST], by_re: [1.0; MOST], by_im: [0.0; MOST], left: 0 };
}

/// How one of the voices is moved.
#[derive(Clone, Copy)]
pub struct Voice {
    pub ratio: f32,
    /// 0 is silent.
    pub level: f32,
    /// How far the throat stays where it is.
    pub keep: f32,
    /// Factor for the size of the throat.
    pub throat: f32,
}

pub struct Chords {
    rate: f32,
    shapes: Vec<Shape>,
    shape: usize,
    channels: [Channel; 2],
    /// Left and right are the same, so only the left one is worked on.
    mono: bool,
    alike: usize,
    turns: [Turn; VOICES],
    /// Where the band was at the last decision, and how fast it turns on average.
    last_re: Row,
    last_im: Row,
    mean_re: Row,
    mean_im: Row,
    size: Row,
    speed: Row,
    owner: [usize; MOST],
    envelope: Row,
    due: usize,
    level: f32,
    pub held: bool,
    hold_in: f32,
    hold_re: Row,
    hold_im: Row,
}

impl Chords {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            shapes: (0..SHAPES).map(|k| Shape::new(rate, k as f32 / (SHAPES - 1) as f32)).collect(),
            shape: 3,
            channels: [Channel::NEW; 2],
            mono: true,
            alike: 0,
            turns: [Turn::NEW; VOICES],
            last_re: [0.0; MOST],
            last_im: [0.0; MOST],
            mean_re: [0.0; MOST],
            mean_im: [0.0; MOST],
            size: [0.0; MOST],
            speed: [0.0; MOST],
            owner: [0; MOST],
            envelope: [0.0; MOST],
            due: 0,
            level: 0.0,
            held: false,
            hold_in: 0.0,
            hold_re: [1.0; MOST],
            hold_im: [0.0; MOST],
        }
    }

    /// 0 has narrow filters for thick chords, 1 wide ones that answer fast.
    pub fn set(&mut self, tight: f32) {
        let shape = ((tight * (SHAPES - 1) as f32).round().max(0.0) as usize).min(SHAPES - 1);
        if shape == self.shape {
            return;
        }
        let (old, new) = (&self.shapes[self.shape], &self.shapes[shape]);
        // All the gain is at the entrance, so what is under way was made for other filters.
        for ch in &mut self.channels {
            for (stage, (re, im)) in ch.re.iter_mut().zip(&mut ch.im).enumerate() {
                for k in 0..MOST {
                    let g = (new.gain[k] / old.gain[k]).powi((STAGES - 1 - stage) as i32);
                    re[k] *= g;
                    im[k] *= g;
                }
            }
        }
        self.shape = shape;
    }

    /// `input` is left and right. Adds each voice to its own pair of outputs.
    pub fn run(&mut self, input: [&[f32]; 2], voices: &[Voice; VOICES], out: &mut [[&mut [f32]; 2]; VOICES]) {
        let len = input[0].len();
        let fade = 1.0 / (0.02 * self.rate);
        if input[0] != input[1] {
            if self.mono {
                self.channels[1] = self.channels[0].clone();
                self.mono = false;
            }
            self.alike = 0;
        } else if !self.mono {
            self.alike += len;
            // By then nothing is left of what was different.
            self.mono = self.alike > self.rate as usize && !self.held;
        }
        let sides = if self.mono { 1 } else { 2 };
        for t in 0..len {
            if self.due == 0 {
                self.due = STEP;
                self.decide(voices);
            }
            self.due -= 1;
            let hold = self.hold_in;
            self.hold_in = (self.hold_in + if self.held { fade } else { -fade }).clamp(0.0, 1.0);
            let s = &self.shapes[self.shape];
            for (c, ch) in self.channels[..sides].iter_mut().enumerate() {
                let x = input[c][t];
                let (mut u, mut v) = ([0f32; MOST], [0f32; MOST]);
                for k in 0..MOST {
                    u[k] = x * s.into_re[k];
                    v[k] = x * s.into_im[k];
                }
                for (re, im) in ch.re.iter_mut().zip(ch.im.iter_mut()) {
                    for k in 0..MOST {
                        let (a, b) = (re[k], im[k]);
                        u[k] += s.pole_re[k] * a - s.pole_im[k] * b;
                        v[k] += s.pole_re[k] * b + s.pole_im[k] * a;
                        re[k] = u[k];
                        im[k] = v[k];
                    }
                }
                if hold > 0.0 {
                    // Every partial goes on turning at its own speed.
                    for k in 0..MOST {
                        let (a, b) = (ch.held_re[k], ch.held_im[k]);
                        ch.held_re[k] = a * self.hold_re[k] - b * self.hold_im[k];
                        ch.held_im[k] = a * self.hold_im[k] + b * self.hold_re[k];
                        u[k] += (ch.held_re[k] - u[k]) * hold;
                        v[k] += (ch.held_im[k] - v[k]) * hold;
                    }
                }
                for (turn, out) in self.turns.iter().zip(out.iter_mut()) {
                    if turn.left == 0 {
                        continue;
                    }
                    let mut y = [0f32; 8];
                    for ((u, v), (re, im)) in
                        u.chunks_exact(8).zip(v.chunks_exact(8)).zip(turn.re.chunks_exact(8).zip(turn.im.chunks_exact(8)))
                    {
                        for j in 0..8 {
                            y[j] += u[j] * re[j] - v[j] * im[j];
                        }
                    }
                    let y = y.iter().sum::<f32>();
                    out[c][t] += y;
                    if sides == 1 {
                        out[1][t] += y;
                    }
                }
            }
            for turn in self.turns.iter_mut().filter(|t| t.left > 0) {
                for k in 0..MOST {
                    let (a, b) = (turn.re[k], turn.im[k]);
                    turn.re[k] = a * turn.by_re[k] - b * turn.by_im[k];
                    turn.im[k] = a * turn.by_im[k] + b * turn.by_re[k];
                }
            }
        }
        for ch in &mut self.channels[..sides] {
            for x in ch.re.iter_mut().chain(&mut ch.im).flatten().chain(&mut ch.held_re).chain(&mut ch.held_im) {
                if !(x.abs() > 1e-15 && x.is_finite()) {
                    *x = 0.0;
                }
            }
        }
    }

    /// Keeps what sounds now, or lets it go.
    pub fn hold(&mut self, on: bool) {
        if on && !self.held {
            for ch in &mut self.channels {
                ch.held_re = ch.re[STAGES - 1];
                ch.held_im = ch.im[STAGES - 1];
            }
            for k in 0..MOST {
                let w = self.speed[self.owner[k]];
                (self.hold_im[k], self.hold_re[k]) = w.sin_cos();
            }
        }
        self.held = on;
    }

    /// Finds the partials and how each group of bands has to turn.
    fn decide(&mut self, voices: &[Voice; VOICES]) {
        let s = &self.shapes[self.shape];
        let still = self.held && self.hold_in >= 1.0;
        let [a, b] = &self.channels;
        let b = if self.mono { a } else { b };
        let (are, aim, bre, bim) = if still {
            (&a.held_re, &a.held_im, &b.held_re, &b.held_im)
        } else {
            (&a.re[STAGES - 1], &a.im[STAGES - 1], &b.re[STAGES - 1], &b.im[STAGES - 1])
        };
        let mut power = [0f32; MOST];
        for k in 0..MOST {
            let (re, im) = (are[k] + bre[k], aim[k] + bim[k]);
            // How far it turned since the last time, beyond the middle of the band.
            let (a, b) = (re * self.last_re[k] + im * self.last_im[k], im * self.last_re[k] - re * self.last_im[k]);
            let (c, d) = (a * s.back_re[k] + b * s.back_im[k], b * s.back_re[k] - a * s.back_im[k]);
            // Low bands get more time, as their partials lie closer together.
            let slow = (s.middle[k] * 3.0).clamp(0.06, 0.6);
            self.mean_re[k] += (c - self.mean_re[k]) * slow;
            self.mean_im[k] += (d - self.mean_im[k]) * slow;
            (self.last_re[k], self.last_im[k]) = (re, im);
            power[k] = re * re + im * im;
            // Up at once, down slowly: a beat between two strings must not hide a partial.
            self.size[k] = if power[k] > self.size[k] { power[k] } else { self.size[k] + (power[k] - self.size[k]) * 0.12 };
        }
        let whole: f32 = power.iter().zip(&s.weight).map(|(p, w)| p * w * w).sum();
        // Something was struck: everything begins together again.
        let struck = whole > self.level * 4.0 + 1e-7;
        self.level = if whole > self.level { whole } else { self.level + (whole - self.level) * 0.02 };

        // The loudest of its neighbourhood owns a band.
        let mut up = [0usize; MOST];
        for (k, up) in up.iter_mut().enumerate() {
            *up = k;
            for j in [k.saturating_sub(1), (k + 1).min(MOST - 1)] {
                if self.size[j] > self.size[*up] {
                    *up = j;
                }
            }
        }
        // Uphill to the top, however long the way is: first all that climb to the left, then the rest.
        for k in 0..MOST {
            self.owner[k] = if up[k] < k { self.owner[k - 1] } else { k };
        }
        for k in (0..MOST).rev() {
            if up[k] > k {
                self.owner[k] = self.owner[k + 1];
            }
        }
        for k in 0..MOST {
            if self.owner[k] == k {
                self.speed[k] = s.middle[k] + angle(self.mean_im[k], self.mean_re[k]) / STEP as f32;
            }
        }
        if voices.iter().any(|v| v.keep > 0.0 || v.throat != 1.0) {
            // Loudness of the neighbourhood, wide enough to look past single partials.
            let mut sum = [0f32; MOST + 1];
            for k in 0..MOST {
                sum[k + 1] = sum[k] + self.size[k];
            }
            for k in 0..MOST {
                let (a, b) = (k.saturating_sub(13), (k + 14).min(MOST));
                let now = (sum[b] - sum[a]).max(0.0) / (b - a) as f32 + 1e-12;
                self.envelope[k] = if self.envelope[k] > 0.0 { self.envelope[k] + (now - self.envelope[k]) * 0.16 } else { now };
            }
        }
        let first = place(34.0);
        let scale = (MOST - 1) as f32 / (place(s.middle[MOST - 1] * self.rate / TAU) - first);
        for (turn, v) in self.turns.iter_mut().zip(voices) {
            if v.level > 0.0 {
                turn.left = (0.04 * self.rate) as usize;
            } else if turn.left > 0 {
                turn.left = turn.left.saturating_sub(STEP);
                if turn.left == 0 {
                    *turn = Turn::NEW;
                }
            }
            if turn.left == 0 {
                continue;
            }
            let still = (v.ratio - 1.0).abs() < 1e-5;
            let formant = v.keep > 0.0 || v.throat != 1.0;
            // What all bands of one partial have in common: how loud, and how far it is turned.
            let mut common = [(0f32, 0f32); MOST];
            for k in (0..MOST).filter(|k| self.owner[*k] == *k) {
                let w = self.speed[k];
                let to = w * v.ratio;
                let mut gain = if to > 2.95 || to < 0.0 { 0.0 } else { v.level };
                if formant && gain > 0.0 {
                    let at = |w: f32| {
                        let p = ((place((w * self.rate / TAU).max(34.0)) - first) * scale).clamp(0.0, (MOST - 1) as f32 - 0.01);
                        let i = p as usize;
                        self.envelope[i] + (self.envelope[i + 1] - self.envelope[i]) * p.fract()
                    };
                    // What a throat of that size would do at the new place.
                    let there = to / v.throat;
                    let want = at(if v.keep > 0.0 { there } else { w / v.throat });
                    let gone = (want / at(w)).clamp(1e-3, 250.0).sqrt();
                    gain *= if v.keep > 0.0 { gone.powf(v.keep) } else { gone };
                }
                common[k] = (gain, if still { 0.0 } else { angle(turn.im[k], turn.re[k]) });
            }
            // A band far from the middle of its partial hears just as much of the next one, which
            // would be moved to a wrong place. So the bands count less the quieter they are, and the
            // others make up for it: as steep as filters with four times the poles, without their delay.
            let steep = 3.0 * (12.0 * v.ratio.max(1e-3).log2().abs()).min(1.0);
            let mut share = [1f32; MOST];
            let mut sums = [(1e-20f32, 1e-20f32); MOST];
            for k in 0..MOST {
                let o = self.owner[k];
                let part = (self.size[k] / (self.size[o] + 1e-20)).min(1.0);
                share[k] = part.powf(0.5 * steep);
                let a = part.sqrt() * s.weight[k];
                sums[o].0 += a;
                sums[o].1 += a * share[k];
            }
            for k in 0..MOST {
                let o = self.owner[k];
                let (gain, goal) = common[o];
                let gain = gain * s.weight[k] * share[k] * (sums[o].0 / sums[o].1).min(8.0);
                let now = (turn.re[k] * turn.re[k] + turn.im[k] * turn.im[k]).sqrt();
                let mut off = goal - angle(turn.im[k], turn.re[k]);
                off -= TAU
                    * if off > PI {
                        1.0
                    } else if off < -PI {
                        -1.0
                    } else {
                        0.0
                    };
                if struck || now < 1e-6 {
                    // Nobody hears a jump inside a stroke.
                    let a = if struck { 0.0 } else { goal };
                    let level = if now >= 1e-6 {
                        now
                    } else if struck {
                        gain
                    } else {
                        gain * 0.05
                    };
                    (turn.im[k], turn.re[k]) = (a.sin() * level, a.cos() * level);
                    off = 0.0;
                }
                let by = self.speed[o] * (v.ratio - 1.0) + off * 0.35 / STEP as f32;
                let level = now.max(gain * 0.05).max(1e-7);
                let grow = 1.0 + ((gain - level) / level * 0.3).clamp(-0.6, 1.5) / STEP as f32;
                let (sin, cos) = by.sin_cos();
                (turn.by_re[k], turn.by_im[k]) = (cos * grow, sin * grow);
            }
        }
    }

    /// Loudness of a band for the window: place from 0 to 1 gives 0 to 1.
    pub fn seen(&self, at: f32) -> f32 {
        // Shown as an ear places them, which is not how the filters lie.
        let ear = |f: f32| (0.004_37 * f + 1.0).ln();
        let top = (self.rate * 0.44).min(14_500.0);
        let f = ((ear(34.0) + (ear(top) - ear(34.0)) * at).exp() - 1.0) / 0.004_37;
        let k = (((place(f) - place(34.0)) / (place(top) - place(34.0)) * (MOST - 1) as f32).round() as usize).min(MOST - 1);
        ((10.0 * (self.size[k] + 1e-9).log10() + 70.0) / 60.0).clamp(0.0, 1.0)
    }
}
