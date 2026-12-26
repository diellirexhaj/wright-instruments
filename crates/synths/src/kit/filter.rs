//! One filter with many characters, in stereo, for each voice. The corner may be moved as fast
//! as one likes: everything glides within a slice.

use super::circuit::alike;
use super::{Last, frac, sine};
use std::f32::consts::{PI, TAU};
use wright_dsp::delay::Line;
use wright_dsp::store::Reach;
use wright_dsp::{Pole, corner, db, soft};

pub const KINDS: &[&str] = &[
    "Ladder low 24",
    "Ladder low 18",
    "Ladder low 12",
    "Ladder low 6",
    "Ladder band 12",
    "Ladder band 24",
    "Ladder high 24",
    "Ladder high 12",
    "Clean low 12",
    "Clean low 24",
    "Clean low 48",
    "Clean high 12",
    "Clean high 24",
    "Clean band 12",
    "Clean band 24",
    "Low to high",
    "Notch",
    "Two notches",
    "Bell",
    "Low shelf",
    "High shelf",
    "Dirty low",
    "Dirty high",
    "Diode low",
    "Comb plus",
    "Comb minus",
    "Comb dark",
    "Tube",
    "Phaser 4",
    "Phaser 8",
    "Phaser 12",
    "Vowels",
    "Two peaks",
    "Ring",
    "Sample rate",
    "Low and comb",
];

/// Named places in the list.
#[allow(dead_code)]
pub mod kind {
    pub const LADDER: usize = 0;
    pub const LADDER18: usize = 1;
    pub const LADDER12: usize = 2;
    pub const LADDER6: usize = 3;
    pub const LADDER_BAND: usize = 4;
    pub const LADDER_BAND24: usize = 5;
    pub const LADDER_HIGH: usize = 6;
    pub const LOW12: usize = 8;
    pub const LOW24: usize = 9;
    pub const LOW48: usize = 10;
    pub const HIGH12: usize = 11;
    pub const HIGH24: usize = 12;
    pub const BAND12: usize = 13;
    pub const BAND24: usize = 14;
    pub const MORPH: usize = 15;
    pub const NOTCH: usize = 16;
    pub const NOTCHES: usize = 17;
    pub const BELL: usize = 18;
    pub const DIRTY: usize = 21;
    pub const DIRTY_HIGH: usize = 22;
    pub const DIODE: usize = 23;
    pub const COMB: usize = 24;
    pub const COMB_MINUS: usize = 25;
    pub const COMB_DARK: usize = 26;
    pub const TUBE: usize = 27;
    pub const PHASER4: usize = 28;
    pub const PHASER8: usize = 29;
    pub const PHASER12: usize = 30;
    pub const VOWELS: usize = 31;
    pub const PEAKS: usize = 32;
    pub const RING: usize = 33;
    pub const RATE: usize = 34;
    pub const LOW_COMB: usize = 35;
}

/// What the third knob does for each kind.
pub fn third(kind: usize) -> &'static str {
    match kind {
        0..=7 => "Bass stays",
        15 => "Low to high",
        16 => "Width",
        17 | 28..=30 => "Spread",
        18..=20 => "Lift",
        24..=27 | 35 => "Dark",
        31 => "Vowel",
        32 => "Distance",
        33 => "Dry part",
        34 => "Steps",
        _ => "Colour",
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Set {
    pub kind: usize,
    pub hz: f32,
    /// 0 to 1, above that some of them sing.
    pub res: f32,
    /// 0 to 1.
    pub drive: f32,
    /// The third knob, 0 to 1.
    pub more: f32,
}

/// First and second formant and their strength for a, e, i, o, u.
const VOWELS: [[f32; 6]; 5] = [
    [730.0, 1090.0, 2440.0, 1.0, 0.60, 0.28],
    [530.0, 1840.0, 2480.0, 1.0, 0.42, 0.33],
    [290.0, 2290.0, 3010.0, 1.0, 0.28, 0.24],
    [500.0, 870.0, 2410.0, 1.0, 0.45, 0.10],
    [320.0, 800.0, 2240.0, 1.0, 0.28, 0.07],
];

pub struct Filter {
    /// States of both channels.
    s: [[f32; 26]; 2],
    g: f32,
    res: f32,
    drive: f32,
    more: f32,
    kind: usize,
    /// For the combs, else not there.
    lines: Reach<[Line; 2]>,
    turn: f32,
    dc: [Pole; 2],
    pushed: Last<1, 2>,
}

/// How the four controls go through a slice, and the gain before and behind.
struct Glide {
    from: [f32; 4],
    step: [f32; 4],
    push: f32,
    pull: f32,
}

/// The trapezoidal state variable filter: low, band (gain 1 at the corner) and high.
#[inline(always)]
fn svf(s: &mut [f32], x: f32, g: f32, k: f32) -> [f32; 3] {
    let a1 = 1.0 / (1.0 + g * (g + k));
    let v3 = x - s[1];
    let v1 = a1 * (s[0] + g * v3);
    let v2 = s[1] + g * v1;
    s[0] = 2.0 * v1 - s[0];
    s[1] = 2.0 * v2 - s[1];
    [v2, v1 * k, x - k * v1 - v2]
}

/// Four steps in a loop. `mix` says how much one hears of what goes in and of each step.
#[inline(always)]
fn ladder([x, g, q, m]: [f32; 4], s: &mut [f32; 4], mix: &[f32; 5]) -> f32 {
    let k = 4.3 * q;
    let i = 1.0 / (1.0 + g);
    let h = g * i;
    let sum = i * (h * (h * (h * s[0] + s[1]) + s[2]) + s[3]);
    let u = 1.6 * soft((x * (1.0 + 0.8 * m * k) - k * sum) / (1.0 + k * h * h * h * h) / 1.6);
    let mut v = u;
    let mut out = u * mix[0];
    for (s, mix) in s.iter_mut().zip(&mix[1..]) {
        let d = (v - *s) * h;
        v = d + *s;
        *s = v + d;
        out += v * mix;
    }
    out
}

const LADDERS: [[f32; 5]; 8] = [
    [0.0, 0.0, 0.0, 0.0, 1.0],
    [0.0, 0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0, 0.0],
    [0.0, 2.0, -2.0, 0.0, 0.0],
    [0.0, 0.0, 4.0, -8.0, 4.0],
    [1.0, -4.0, 6.0, -4.0, 1.0],
    [1.0, -2.0, 1.0, 0.0, 0.0],
];

/// Two steps: low, high, band or a way from one to the other.
#[inline(always)]
fn two_steps(kind: usize, [x, g, q, m]: [f32; 4], s: &mut [f32; 2]) -> f32 {
    let o = svf(s, 2.0 * soft(0.5 * x), g, 2.0 - 1.96 * q);
    let y = match kind {
        8 => o[0],
        11 => o[2],
        13 => o[1],
        _ => {
            if m < 0.5 {
                o[0] * (1.0 - 2.0 * m) + o[1] * 2.0 * m
            } else {
                o[1] * (2.0 - 2.0 * m) + o[2] * (2.0 * m - 1.0)
            }
        }
    };
    3.0 * soft(y / 3.0)
}

/// Two halves with different bends make a steep corner without a bump.
#[inline(always)]
fn four_steps(kind: usize, [x, g, q, _]: [f32; 4], s: &mut [f32; 4]) -> f32 {
    let (k1, k2) = (1.848 - 1.80 * q, 0.765 - 0.60 * q);
    let x = 2.0 * soft(0.5 * x);
    let (at, k1, k2) = match kind {
        9 => (0, k1, k2),
        12 => (2, k1, k2),
        _ => (1, 1.4 - 1.34 * q, 1.4 - 1.34 * q),
    };
    let a = svf(&mut s[..2], x, g, k1.max(0.05))[at];
    3.0 * soft(svf(&mut s[2..], a, g, k2)[at] / 3.0)
}

#[inline(always)]
fn eight_steps([x, g, q, _]: [f32; 4], s: &mut [f32; 8]) -> f32 {
    let mut y = 2.0 * soft(0.5 * x);
    for (j, k) in [1.962, 1.663, 1.111, 0.390].into_iter().enumerate() {
        let k = if j == 3 { k - 0.34 * q } else { k };
        y = svf(&mut s[2 * j..2 * j + 2], y, g, k)[0];
    }
    3.0 * soft(y / 3.0)
}

#[inline(always)]
fn two_peaks([x, g, q, m]: [f32; 4], s: &mut [f32; 4]) -> f32 {
    let far = 1.0 + 7.0 * m * m;
    let k = 1.2 - 1.12 * q;
    let a = svf(&mut s[..2], x, g, k);
    let b = svf(&mut s[2..], x, g * far, k);
    2.0 * soft(0.5 * (a[1] + b[1] + 0.25 * a[0]))
}

/// The filter of one voice with its sound, which changes in place.
pub struct Job<'a> {
    pub filter: &'a mut Filter,
    pub l: &'a mut [f32],
    pub r: &'a mut [f32],
    pub set: Set,
}

/// Runs the filters of all voices. Four voices of the same kind go side by side, which takes
/// hardly longer than one.
pub fn run_all<'a>(jobs: impl Iterator<Item = Job<'a>>, rate: f32) {
    const JOBS: usize = 24;
    let mut jobs = jobs.fuse();
    loop {
        let mut all: [Option<Job>; JOBS] = std::array::from_fn(|_| jobs.next());
        let mut order: [u8; JOBS] = std::array::from_fn(|k| k as u8);
        let n = all.iter().flatten().count();
        if n == 0 {
            return;
        }
        let kinds: [usize; JOBS] = std::array::from_fn(|k| all[k].as_ref().map_or(0, |j| j.set.kind));
        alike(
            &mut order[..n],
            |k| kinds[k as usize],
            |kind, group| {
                for four in group.chunks(4) {
                    let list: [Option<Job>; 4] = std::array::from_fn(|k| four.get(k).and_then(|k| all[*k as usize].take()));
                    if four.len() > 1 && matches!(kind, 0..=15 | 32) {
                        side_by_side(kind, list, rate);
                    } else {
                        list.into_iter().flatten().for_each(|j| j.filter.run(j.l, j.r, &j.set, rate));
                    }
                }
            },
        );
    }
}

/// Up to four voices, each with two channels.
#[inline(never)]
fn side_by_side(kind: usize, mut jobs: [Option<Job>; 4], rate: f32) {
    const W: usize = 8;
    const MOST: usize = super::over_len;
    let len = jobs.iter().flatten().map(|j| j.l.len()).max().unwrap_or(0);
    let mut xs = [[0f32; W]; MOST];
    let (mut now, mut step, mut pull) = ([[0f32; W]; 3], [[0f32; W]; 3], [0f32; W]);
    for (j, job) in jobs.iter_mut().enumerate() {
        let Some(job) = job else { continue };
        let glide = job.filter.begin(&job.set, len, rate);
        for (c, x) in [&*job.l, &*job.r].into_iter().enumerate() {
            let w = 2 * j + c;
            for (k, at) in [0, 1, 3].into_iter().enumerate() {
                (now[k][w], step[k][w]) = (glide.from[at], glide.step[at]);
            }
            pull[w] = glide.pull;
            xs.iter_mut().zip(x).for_each(|(xs, x)| xs[w] = x * glide.push);
        }
    }
    macro_rules! through {
        ($N:literal, |$x:ident, $s:ident| $body:expr) => {{
            let mut states = [[0f32; W]; $N];
            for (j, job) in jobs.iter().enumerate() {
                for (c, from) in job.iter().flat_map(|j| &j.filter.s).enumerate() {
                    states.iter_mut().zip(from).for_each(|(s, x)| s[2 * j + c] = *x);
                }
            }
            for x in &mut xs[..len] {
                for (now, step) in now.iter_mut().zip(&step) {
                    now.iter_mut().zip(step).for_each(|(a, b)| *a += b);
                }
                for j in 0..W {
                    let mut own: [f32; $N] = std::array::from_fn(|k| states[k][j]);
                    let ($x, $s) = ([x[j], now[0][j], now[1][j], now[2][j]], &mut own);
                    x[j] = $body * pull[j];
                    for (s, x) in states.iter_mut().zip(own) {
                        s[j] = x;
                    }
                }
            }
            for (j, job) in jobs.iter_mut().enumerate() {
                for (c, to) in job.iter_mut().flat_map(|j| &mut j.filter.s).enumerate() {
                    states.iter().zip(to).for_each(|(s, x)| *x = s[2 * j + c]);
                }
            }
        }};
    }
    match kind {
        0..=7 => {
            let mix = &LADDERS[kind];
            through!(4, |x, s| ladder(x, s, mix));
        }
        8 => through!(2, |x, s| two_steps(8, x, s)),
        11 => through!(2, |x, s| two_steps(11, x, s)),
        13 => through!(2, |x, s| two_steps(13, x, s)),
        15 => through!(2, |x, s| two_steps(15, x, s)),
        9 => through!(4, |x, s| four_steps(9, x, s)),
        12 => through!(4, |x, s| four_steps(12, x, s)),
        14 => through!(4, |x, s| four_steps(14, x, s)),
        10 => through!(8, |x, s| eight_steps(x, s)),
        _ => through!(4, |x, s| two_peaks(x, s)),
    }
    for (j, job) in jobs.iter_mut().enumerate() {
        for (c, x) in job.iter_mut().flat_map(|j| [&mut *j.l, &mut *j.r]).enumerate() {
            xs.iter().zip(x).for_each(|(xs, x)| *x = xs[2 * j + c]);
        }
    }
}

/// Whether this kind sends its sound through a delay line.
fn has_lines(kind: usize) -> bool {
    matches!(kind, 24..=27 | 35..)
}

impl Filter {
    pub fn new(rate: f32) -> Self {
        Self {
            s: [[0.0; 26]; 2],
            g: 0.0,
            res: 0.0,
            drive: 0.0,
            more: 0.0,
            kind: usize::MAX,
            lines: Reach::new((rate / 19.0) as usize),
            turn: 0.0,
            dc: Default::default(),
            pushed: Last::default(),
        }
    }

    pub fn clear(&mut self) {
        self.s = [[0.0; 26]; 2];
        self.lines.clear();
        self.kind = usize::MAX;
        self.dc = Default::default();
    }

    /// For a voice that is silent: gets what this kind needs, so that it is there with the first
    /// note, and gives back what it does not need.
    pub fn ready(&mut self, kind: usize) {
        if has_lines(kind) {
            self.lines.need(usize::MAX);
        } else {
            self.lines.leave();
        }
    }

    /// Where the controls come from and go to in this slice.
    fn begin(&mut self, set: &Set, len: usize, rate: f32) -> Glide {
        let hz = set.hz.clamp(16.0, rate * 0.45);
        // Kinds that count in samples glide along the length, the others along the angle.
        let by_length = matches!(set.kind, 24..=27);
        let g1 = if by_length { rate / hz.max(20.0) } else { (PI * hz / rate).tan() };
        if self.kind != set.kind {
            self.kind = set.kind;
            self.s = [[0.0; 26]; 2];
            (self.g, self.res, self.drive, self.more) = (g1, set.res, set.drive, set.more);
        }
        let from = [self.g, self.res, self.drive, self.more];
        let to = [g1, set.res, set.drive, set.more];
        let step = std::array::from_fn::<f32, 4, _>(|k| (to[k] - from[k]) / len as f32);
        [self.g, self.res, self.drive, self.more] = to;
        let [push, pull] = self.pushed.get([set.drive], || {
            let push = db(30.0 * set.drive);
            [push, 1.0 / push.powf(0.75)]
        });
        Glide { from, step, push, pull }
    }

    /// Changes both channels in place.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], set: &Set, rate: f32) {
        let n = l.len() as f32;
        let hz = set.hz.clamp(16.0, rate * 0.45);
        let Glide { from, step, push, pull } = self.begin(set, l.len(), rate);
        let to = [self.g, self.res, self.drive, self.more];
        // What needs a power or an angle is worked out at both ends and goes straight between them.
        let ends = |f: &dyn Fn(f32) -> f32, k: usize| (f(from[k]), (f(to[k]) - f(from[k])) / n);
        // The commonest kinds go through both channels side by side. One channel is a long chain in
        // which every step waits for the one before; two chains next to each other take hardly
        // longer than one, and what both need is divided only once.
        if matches!(set.kind, 0..=15 | 28..=32) {
            let mut now = from;
            macro_rules! pair {
                (|$x:ident, $g:ident, $q:ident, $m:ident, $s:ident| $body:expr) => {
                    for (x0, x1) in l.iter_mut().zip(r.iter_mut()) {
                        for (a, b) in now.iter_mut().zip(step) {
                            *a += b;
                        }
                        let ($g, $q, $m) = (now[0], now[1], now[3]);
                        for (x, $s) in [x0, x1].into_iter().zip(&mut self.s) {
                            let $x = *x * push;
                            *x = $body * pull;
                        }
                    }
                };
            }
            fn part<const N: usize>(s: &mut [f32; 26]) -> &mut [f32; N] {
                s.first_chunk_mut().expect("no kind has more states")
            }
            match set.kind {
                0..=7 => {
                    let mix = &LADDERS[set.kind];
                    pair!(|x, g, q, m, s| ladder([x, g, q, m], part(s), mix));
                }
                8 | 11 | 13 | 15 => {
                    let kind = set.kind;
                    pair!(|x, g, q, m, s| two_steps(kind, [x, g, q, m], part(s)));
                }
                9 | 12 | 14 => {
                    let kind = set.kind;
                    pair!(|x, g, q, m, s| four_steps(kind, [x, g, q, m], part(s)));
                }
                10 => pair!(|x, g, q, m, s| eight_steps([x, g, q, m], part(s))),
                31 => {
                    let at = set.more * 3.999;
                    let (i, f) = (at as usize, at.fract());
                    let v: [f32; 6] = std::array::from_fn(|k| VOWELS[i][k] + (VOWELS[i + 1][k] - VOWELS[i][k]) * f);
                    pair!(|x, g, q, _m, s| {
                        // The corner makes the head bigger or smaller, 1 kHz is a natural one.
                        let one = g * 0.001;
                        let k = 0.32 - 0.27 * q;
                        let mut y = 0.0;
                        for j in 0..3 {
                            y += svf(&mut s[2 * j..2 * j + 2], x, (one * v[j]).min(3.0), k * (1.0 - 0.2 * j as f32))[1] * v[3 + j];
                        }
                        soft(1.7 * y)
                    });
                }
                32 => pair!(|x, g, q, m, s| two_peaks([x, g, q, m], part(s))),
                _ => {
                    let n = (set.kind - 27) * 4;
                    let (mut far, by) = ends(&|m| (1.0 + 24.0 * m).powf(1.0 / n as f32), 3);
                    for (x0, x1) in l.iter_mut().zip(r.iter_mut()) {
                        for (a, b) in now.iter_mut().zip(step) {
                            *a += b;
                        }
                        far += by;
                        let mut f = now[0] * (1.0 - 0.8 * now[3]);
                        let mut share = [0f32; 12];
                        for z in &mut share[..n] {
                            *z = f;
                            f *= far;
                        }
                        share.iter_mut().for_each(|z| *z /= 1.0 + *z);
                        let x = [*x0 * push, *x1 * push];
                        let mut y: [f32; 2] = std::array::from_fn(|c| soft(x[c] + self.s[c][25] * 0.92 * now[1]));
                        for (j, a) in share[..n].iter().enumerate() {
                            // First-order all-passes, one after the other.
                            for (y, s) in y.iter_mut().zip(&mut self.s) {
                                let v = (*y - s[j]) * a;
                                let low = v + s[j];
                                s[j] = low + v;
                                *y = 2.0 * low - *y;
                            }
                        }
                        (self.s[0][25], self.s[1][25]) = (y[0], y[1]);
                        (*x0, *x1) = (0.6 * (x[0] + y[0]) * pull, 0.6 * (x[1] + y[1]) * pull);
                    }
                }
            }
            return;
        }
        let mut lines = if has_lines(set.kind) { self.lines.need(usize::MAX) } else { None };
        for (c, buf) in [l, r].into_iter().enumerate() {
            let s = &mut self.s[c];
            // Without it, which can only be for a moment, one hears what goes in.
            let mut line = lines.as_mut().map(|l| &mut l[c]);
            let mut now = from;
            macro_rules! each {
                (|$x:ident, $g:ident, $q:ident, $m:ident| $body:expr) => {
                    for x in buf.iter_mut() {
                        for (a, b) in now.iter_mut().zip(step) {
                            *a += b;
                        }
                        let ($x, $g, $q, $m) = (*x * push, now[0], now[1], now[3]);
                        *x = $body * pull;
                    }
                };
            }
            match set.kind {
                16 => each!(|x, g, q, m| {
                    let o = svf(&mut s[..2], x, g, 2.6 - 2.4 * m.max(q * 0.98));
                    soft(x - o[1])
                }),
                17 => each!(|x, g, q, m| {
                    let far = 1.15 + 5.0 * m;
                    let k = 1.6 - 1.4 * q;
                    let a = x - svf(&mut s[..2], x, g / far, k)[1];
                    soft(a - svf(&mut s[2..4], a, g * far, k)[1])
                }),
                18 => {
                    let (mut lift, by) = ends(&|m| db(48.0 * m - 24.0), 3);
                    each!(|x, g, q, _m| {
                        lift += by;
                        let o = svf(&mut s[..2], x, g, (1.8 - 1.7 * q) / lift.max(1.0).sqrt());
                        2.0 * soft(0.5 * (x + o[1] * (lift - 1.0)))
                    });
                }
                19 | 20 => {
                    let at = if set.kind == 19 { 0 } else { 2 };
                    let (mut lift, by) = ends(&|m| db(36.0 * m - 18.0), 3);
                    each!(|x, g, q, _m| {
                        lift += by;
                        let o = svf(&mut s[..2], x, g, 1.42 - 1.2 * q);
                        2.0 * soft(0.5 * (x + o[at] * (lift - 1.0)))
                    });
                }
                21 | 22 => {
                    // Two poles with a clipped loop of positive feedback around the second one.
                    let low = set.kind == 21;
                    each!(|x, g, q, _m| {
                        let k = 0.02 + 2.08 * q;
                        let i = 1.0 / (1.0 + g);
                        let h = g * i;
                        let a0 = 1.0 / (1.0 - k * h + k * h * h);
                        if low {
                            let d = (x - s[0]) * h;
                            let y1 = d + s[0];
                            s[0] = y1 + d;
                            let u = 1.5 * soft(a0 * (y1 - s[2] * i + s[1] * (k - k * h) * i) / 1.5);
                            let d = (u - s[1]) * h;
                            let y = d + s[1];
                            s[1] = y + d;
                            let d = (k * y - s[2]) * h;
                            s[2] = d + s[2] + d;
                            y * (1.0 + 0.4 * k)
                        } else {
                            let d = (x - s[0]) * h;
                            let y1 = x - d - s[0];
                            s[0] = d + s[0] + d;
                            let u = 1.5 * soft(a0 * (y1 - s[1] * h * i + s[2] * i) / 1.5);
                            let y = k * u;
                            let d = (y - s[1]) * h;
                            let high = y - d - s[1];
                            s[1] = d + s[1] + d;
                            let d = (high - s[2]) * h;
                            s[2] = d + s[2] + d;
                            u * (1.0 + 0.4 * k)
                        }
                    });
                }
                23 => {
                    let mut d = super::circuit::Diode::from_state(&s[..5]);
                    each!(|x, g, q, m| d.tick(x * (1.0 + m), g, q, 0.0) * (1.3 + 9.0 * q));
                    d.to_state(&mut s[..5]);
                }
                24..=27 => {
                    let damp = corner(18_000.0 * 0.03f32.powf(set.more), rate);
                    let sign = if matches!(set.kind, 25 | 27) { -1.0 } else { 1.0 };
                    let dark = if set.kind >= 26 { damp * 0.35 } else { damp };
                    let delay = 0.6 + (1.0 - dark) / dark.max(0.02) * 0.5;
                    let low = &mut self.dc[c];
                    let size = if set.kind == 27 { 0.5 } else { 1.0 };
                    each!(|x, g, q, _m| {
                        let y = line.as_ref().map_or(0.0, |l| l.curve((g * size - delay).max(1.0)));
                        s[0] += (y - s[0]) * dark;
                        let back = 0.4 + 0.59 * q;
                        let y = x * (1.0 - 0.55 * q) + 1.5 * soft(sign * s[0] * back / 1.5);
                        let z = y - low.low(y, 0.0008);
                        if let Some(l) = &mut line {
                            l.push(z);
                        }
                        y
                    });
                }
                33 => {
                    let dt = hz / rate;
                    let mut t = self.turn;
                    each!(|x, _g, _q, m| {
                        t = frac(t + dt);
                        x * (m + (1.0 - m) * sine(t))
                    });
                    if c == 1 {
                        self.turn = t;
                    }
                }
                34 => {
                    let dt = 2.0 * hz / rate;
                    let steps = 2f32.powf(13.0 - 11.0 * set.more);
                    each!(|x, _g, q, _m| {
                        s[0] += dt;
                        if s[0] >= 1.0 {
                            s[0] -= s[0].floor();
                            s[1] = (x * steps).round() / steps + q * 0.6 * s[1] * (1.0 - s[1] * s[1]).max(0.0);
                        }
                        s[1]
                    });
                }
                _ => {
                    // The comb sits on the corner of the low-pass, two octaves below.
                    let (mut length, by) = ends(&|g| (4.0 * rate / (g.atan() * rate / PI).max(80.0)).max(1.0), 0);
                    each!(|x, g, q, m| {
                        length += by;
                        let o = svf(&mut s[..2], x, g, 1.6 - 1.2 * q);
                        let y = line.as_ref().map_or(0.0, |l| l.curve(length));
                        s[3] += (y - s[3]) * (0.7 - 0.5 * m);
                        let y = o[0] + soft(s[3] * (0.3 + 0.65 * q));
                        if let Some(l) = &mut line {
                            l.push(y);
                        }
                        0.8 * y
                    });
                }
            }
            for z in s.iter_mut() {
                if z.abs() < 1e-18 || !z.is_finite() {
                    *z = 0.0;
                }
            }
        }
    }
}

/// Gain in dB of a filter at some frequencies, for the curve in the window. Quick and plain:
/// it listens to what a short click does.
pub fn response(set: &Set, at: &[f32]) -> Vec<f32> {
    const RATE: f32 = 48_000.0;
    const N: usize = 2048;
    let mut f = Filter::new(RATE);
    let (mut a, mut b) = (vec![0f32; N], vec![0f32; N]);
    a[0] = 0.02;
    f.run(&mut a, &mut b, &Set { drive: 0.0, ..*set }, RATE);
    at.iter()
        .map(|hz| {
            let w = TAU * hz / RATE;
            // Goertzel's way: one multiplication for each sample.
            let (mut p, mut q) = (0f64, 0f64);
            let c = 2.0 * (w as f64).cos();
            for x in &a {
                (p, q) = (*x as f64 + c * p - q, p);
            }
            let power = p * p + q * q - c * p * q;
            10.0 * (power / 0.0004).max(1e-13).log10() as f32
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gains(kind: usize, hz: f32, at: &[f32]) -> Vec<f32> {
        response(&Set { kind, hz, res: 0.0, drive: 0.0, more: 0.0 }, at)
    }

    #[test]
    fn slopes_are_as_steep_as_their_names() {
        for (kind, low, slope) in [
            (0, true, 24.0),
            (1, true, 18.0),
            (2, true, 12.0),
            (3, true, 6.0),
            (6, false, 24.0),
            (8, true, 12.0),
            (9, true, 24.0),
            (10, true, 48.0),
            (11, false, 12.0),
            (12, false, 24.0),
        ] {
            // Two to three octaves away, or one to two for the steepest: what is quieter than
            // -110 dB drowns in the rounding of single precision.
            let far = if slope > 30.0 { 2.0 } else { 4.0 };
            let g = if low {
                gains(kind, 300.0, &[40.0, 300.0 * far, 600.0 * far])
            } else {
                gains(kind, 6000.0, &[19_000.0, 6000.0 / far, 3000.0 / far])
            };
            assert!(g[0].abs() < 2.5, "{}: {g:?}", KINDS[kind]);
            assert!((g[1] - g[2] - slope).abs() < slope * 0.16 + 0.6, "{}: {g:?}", KINDS[kind]);
        }
        let g = gains(kind::NOTCH, 1000.0, &[100.0, 1000.0, 10_000.0]);
        assert!(g[0] > -2.0 && g[1] < -30.0 && g[2] > -2.0, "{g:?}");
        let g = response(&Set { kind: kind::COMB, hz: 500.0, res: 0.9, drive: 0.0, more: 0.0 }, &[250.0, 500.0, 750.0, 1000.0]);
        assert!(g[1] > g[0] + 12.0 && g[3] > g[2] + 12.0, "{g:?}");
    }

    #[test]
    fn several_together_sound_like_each_alone() {
        const N: usize = 5;
        let mut rng = wright_dsp::Rng::new(9);
        for kind in 0..KINDS.len() {
            let mut one: [Filter; N] = std::array::from_fn(|_| Filter::new(96_000.0));
            let mut all: [Filter; N] = std::array::from_fn(|_| Filter::new(96_000.0));
            let mut far = 0f32;
            for round in 0..40 {
                let mut a: [[[f32; 64]; 2]; N] = std::array::from_fn(|_| [0; 2].map(|_| std::array::from_fn(|_| 0.5 * rng.both())));
                let mut b = a;
                let len = if round % 5 == 4 { 7 } else { 64 };
                let set = |v: usize| Set {
                    // One of them is of another kind.
                    kind: if v == 1 { (kind + 1) % KINDS.len() } else { kind },
                    hz: 200.0 + 900.0 * v as f32 + 30.0 * round as f32,
                    res: 0.15 * v as f32,
                    drive: 0.1 * v as f32,
                    more: 0.2 * v as f32,
                };
                for (v, (f, [l, r])) in one.iter_mut().zip(&mut a).enumerate() {
                    f.run(&mut l[..len], &mut r[..len], &set(v), 96_000.0);
                }
                run_all(
                    all.iter_mut().zip(&mut b).enumerate().map(|(v, (filter, [l, r]))| Job {
                        filter,
                        l: &mut l[..len],
                        r: &mut r[..len],
                        set: set(v),
                    }),
                    96_000.0,
                );
                for (a, b) in a.as_flattened().as_flattened().iter().zip(b.as_flattened().as_flattened()) {
                    far = far.max((a - b).abs());
                }
            }
            assert!(far < 1e-5, "{}: {far}", KINDS[kind]);
        }
    }

    #[test]
    fn nothing_explodes() {
        let mut rng = wright_dsp::Rng::new(5);
        for kind in 0..KINDS.len() {
            for (res, drive, more) in [(0.0, 0.0, 0.0), (1.0, 0.0, 1.0), (1.0, 1.0, 0.5), (0.5, 0.3, 0.2)] {
                let mut f = Filter::new(96_000.0);
                let mut top = 0f32;
                for k in 0..600 {
                    let mut a: [f32; 64] = std::array::from_fn(|_| rng.both());
                    let mut b = a;
                    let hz = if k % 7 == 0 { 20.0 * 1000f32.powf(rng.unit()) } else { 700.0 };
                    f.run(&mut a, &mut b, &Set { kind, hz, res, drive, more }, 96_000.0);
                    top = a.iter().chain(&b).fold(top, |m, x| if x.is_finite() { m.max(x.abs()) } else { f32::INFINITY });
                }
                assert!(top < 30.0 && top > 0.001, "{} {res} {drive} {more}: {top}", KINDS[kind]);
            }
        }
    }
}
