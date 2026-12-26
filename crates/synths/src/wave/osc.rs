//! One wavetable oscillator of a voice: up to sixteen copies that read a table through two bends.

use super::table::{LEVELS, SIZE, Table, Wave};
use crate::kit::frac;
use crate::kit::over_len as MOST;
use crate::kit::sine;
use wright_dsp::osc::blep;
use wright_dsp::{Rng, soft};

pub const UNISON: usize = 16;

pub const WARPS: &[&str] = &[
    "Straight",
    "Sync",
    "Soft sync",
    "Bend early",
    "Bend late",
    "Bend both",
    "Squeeze",
    "Lean",
    "Mirror",
    "Steps",
    "Fold",
    "Drive",
    "Duller",
    "FM by A",
    "FM by B",
    "FM by C",
    "FM by sub",
    "FM by noise",
    "FM of itself",
    "Ring by A",
    "Ring by B",
    "Ring by C",
    "Ring by sub",
    "Loudness by A",
    "Loudness by B",
    "Loudness by C",
];

/// Named places in the list.
#[allow(dead_code)]
pub mod warp {
    pub const SYNC: f32 = 1.0;
    pub const SOFT_SYNC: f32 = 2.0;
    pub const EARLY: f32 = 3.0;
    pub const LATE: f32 = 4.0;
    pub const BOTH: f32 = 5.0;
    pub const SQUEEZE: f32 = 6.0;
    pub const LEAN: f32 = 7.0;
    pub const MIRROR: f32 = 8.0;
    pub const STEPS: f32 = 9.0;
    pub const FOLD: f32 = 10.0;
    pub const DRIVE: f32 = 11.0;
    pub const DULL: f32 = 12.0;
    pub const FM_A: f32 = 13.0;
    pub const FM_B: f32 = 14.0;
    pub const FM_C: f32 = 15.0;
    pub const FM_SUB: f32 = 16.0;
    pub const FM_NOISE: f32 = 17.0;
    pub const FM_SELF: f32 = 18.0;
    pub const RING_A: f32 = 19.0;
    pub const RING_B: f32 = 20.0;
    pub const RING_C: f32 = 21.0;
    pub const RING_SUB: f32 = 22.0;
    pub const AM_B: f32 = 24.0;
    pub const AM_C: f32 = 25.0;
}

/// Added to a small number and taken away again, it leaves the nearest whole number. The compiler
/// does this for four samples at once, which it cannot with `floor`, nor cheaply with `as i32`.
const ROUND: f32 = 12_582_912.0;

pub const STACKS: &[&str] =
    &["Even", "Dense middle", "Wide ends", "By chance", "Octaves up", "Octave below", "Fifths", "Fourths", "Major", "Minor", "Overtones"];

pub struct Set<'a> {
    pub table: &'a Table,
    pub place: f32,
    pub hz: f32,
    pub warps: [(usize, f32); 2],
    pub voices: usize,
    pub detune: f32,
    pub blend: f32,
    pub width: f32,
    pub stack: usize,
    pub scatter: f32,
}

/// Sounds of the other oscillators for this slice: A, B, C, sub, noise.
pub type Others = [[f32; MOST]; 5];

pub struct Osc {
    phase: [f32; UNISON],
    itself: [f32; UNISON],
    ratio: [f32; UNISON],
    gain: [[f32; 2]; UNISON],
    /// What `ratio` and `gain` were worked out for.
    made: [f32; 5],
    place: f32,
    amount: [f32; 2],
    fresh: bool,
}

impl Osc {
    pub fn new() -> Self {
        Self {
            phase: [0.0; UNISON],
            itself: [0.0; UNISON],
            ratio: [1.0; UNISON],
            gain: [[1.0; 2]; UNISON],
            made: [f32::NAN; 5],
            place: 0.0,
            amount: [0.0; 2],
            fresh: true,
        }
    }

    pub fn start(&mut self, phase: f32, chance: f32, rng: &mut Rng) {
        for p in &mut self.phase {
            *p = frac(phase + chance * rng.unit());
        }
        self.itself = [0.0; UNISON];
        self.fresh = true;
    }

    fn spread(&mut self, s: &Set) {
        let n = s.voices.clamp(1, UNISON);
        let now = [n as f32, s.detune, s.blend, s.width, s.stack as f32];
        if now == self.made {
            return;
        }
        self.made = now;
        let cents = 100.0 * s.detune * s.detune;
        let mut power = 0.0;
        for k in 0..n {
            // From -1 to 1; a single copy is in the middle.
            let u = if n == 1 { 0.0 } else { 2.0 * k as f32 / (n - 1) as f32 - 1.0 };
            let place = match s.stack {
                1 => u * u.abs().sqrt() * u.abs(),
                2 => u.abs().sqrt() * u.signum(),
                3 => {
                    let mut r = Rng::new(k as u32 * 77 + 5);
                    r.bits();
                    r.both()
                }
                _ => u,
            };
            let from_middle = if k * 2 < n { n / 2 - k } else { k - (n - 1) / 2 - 1 };
            let notes: &[f32] = match s.stack {
                4 => &[0.0, 12.0, 24.0],
                5 => &[0.0, -12.0],
                6 => &[0.0, 7.0, 12.0],
                7 => &[0.0, 5.0, 12.0],
                8 => &[0.0, 4.0, 7.0, 12.0],
                9 => &[0.0, 3.0, 7.0, 12.0],
                10 => &[0.0, 12.0, 19.02, 24.0, 27.86],
                _ => &[0.0],
            };
            self.ratio[k] = ((place * cents / 100.0 + notes[k % notes.len()]) / 12.0).exp2();
            let middle = if n <= 2 { true } else { from_middle == 0 || (n % 2 == 0 && from_middle == 1) };
            let g = if middle { 1.0 } else { s.blend };
            let side = if n == 1 { 0.0 } else { u.abs() * if k % 2 == 0 { 1.0 } else { -1.0 } * if n == 2 { 1.0 } else { 1.0 - 0.0 * u } };
            let (l, r) = wright_dsp::pan(side * s.width);
            self.gain[k] = [g * l, g * r];
            power += g * g;
        }
        let level = 1.0 / power.max(1e-6).powf(0.46);
        for g in &mut self.gain[..n] {
            *g = g.map(|x| x * level);
        }
    }

    /// Adds nothing: `l`, `r` and `mono` are overwritten. `mono` is what others hear of it.
    pub fn run(&mut self, s: &Set, rate: f32, others: &Others, l: &mut [f32], r: &mut [f32], mono: &mut [f32]) {
        self.spread(s);
        let n = l.len();
        l.fill(0.0);
        r.fill(0.0);
        let voices = s.voices.clamp(1, UNISON);
        if self.fresh {
            self.fresh = false;
            self.place = s.place;
            self.amount = [s.warps[0].1, s.warps[1].1];
        }
        let place = (std::mem::replace(&mut self.place, s.place), s.place);
        let was = std::mem::replace(&mut self.amount, [s.warps[0].1, s.warps[1].1]);
        // How much faster than normal the table is read at the worst place decides which
        // overtones still fit below the limit.
        let mut slope = 1.0f32;
        let mut duller = 0.0f32;
        for (kind, a) in s.warps {
            slope *= match kind {
                1 | 2 => ratio(a),
                3..=5 => (4.0 * a).exp2(),
                // The kink where the squeezed wave ends is as steep as the wave is there.
                6 => (1.0 + 0.9 * (6.0 * a).min(1.0)) / (1.0 - 0.95 * a),
                7 => 0.5 / (0.5 - 0.48 * a),
                8 => 2.0 / (0.06 + 0.94 * a),
                // Bent overtones make new ones, so the highest are left out before.
                10 | 11 => 1.0 + 0.8 * a,
                13..=18 => 1.0 + 3.0 * a * a,
                _ => 1.0,
            };
            if kind == 12 {
                duller = a;
            }
        }
        let frames = s.table.frames;
        let last = (frames - 1) as f32;
        let mut ph = [0f32; MOST];
        let mut master = [0f32; MOST];
        let mut y = [0f32; MOST];
        let step = 1.0 / n as f32;
        let (mut spot, mut part) = ([0u32; MOST], [0f32; MOST]);
        for k in 0..voices {
            let dt = (s.hz * self.ratio[k] / rate).min(0.45);
            let from = self.phase[k];
            for (i, p) in ph[..n].iter_mut().enumerate() {
                let x = from + dt * i as f32;
                let y = x - ((x + ROUND) - ROUND);
                *p = y + if y < 0.0 { 1.0 } else { 0.0 };
            }
            self.phase[k] = frac(from + dt * n as f32);
            let synced = s.warps[0].0 == 1;
            if synced || s.warps.iter().any(|w| w.0 == 2) {
                master = ph;
            }
            for (j, (kind, a)) in s.warps.into_iter().enumerate() {
                warp_phase(kind, was[j], a, &mut ph[..n], others, self.itself[k]);
            }
            // The version of the wave with as many overtones as fit.
            let mut top = (SIZE / 2) as f32 * dt * slope;
            let mut level = 0;
            while top > 0.72 && level < LEVELS - 1 {
                top *= 0.5;
                level += 1;
            }
            let dull = duller * (LEVELS - 1 - level) as f32;
            level += dull as usize;
            // Copies may sit at different places in the table.
            let u = if voices == 1 { 0.0 } else { 2.0 * k as f32 / (voices - 1) as f32 - 1.0 };
            let (p0, p1) = ((place.0 + s.scatter * u).clamp(0.0, 1.0) * last, (place.1 + s.scatter * u).clamp(0.0, 1.0) * last);
            let frame = (0.5 * (p0 + p1)) as usize;
            let ((a, sa), (b, sb)) = (s.table.wave(frame, level), s.table.wave((frame + 1).min(frames - 1), level));
            let (t0, t1) = ((p0 - frame as f32).clamp(0.0, 1.0), (p1 - frame as f32).clamp(0.0, 1.0));
            let dt_t = (t1 - t0) * step;
            // Places first, then the table, then the arithmetic: only the middle part has to go
            // value by value.
            for ((j, f), p) in spot[..n].iter_mut().zip(&mut part[..n]).zip(&ph[..n]) {
                // The whole part stands in the lowest bits of the sum. On a whole number it may be
                // one less with a rest of 1, which is the same place in the table.
                let x = p * SIZE as f32;
                let whole = (x - 0.5) + ROUND;
                *j = whole.to_bits();
                *f = x - (whole - ROUND);
            }
            for (i, y) in y[..n].chunks_mut(4).enumerate() {
                let i = 4 * i;
                // Two neighbours at once, the second one in the upper half.
                let pair = |wave: &Wave, k: usize| {
                    let j = spot[i + k] as usize & (SIZE - 1);
                    (wave[j] as u16 as u32 | (wave[j + 1] as u16 as u32) << 16) as i32
                };
                let (pa, pb): ([i32; 4], [i32; 4]) = (std::array::from_fn(|k| pair(a, k)), std::array::from_fn(|k| pair(b, k)));
                let low = |p: [i32; 4]| p.map(|p| ((p << 16) >> 16) as f32);
                let high = |p: [i32; 4]| p.map(|p| (p >> 16) as f32);
                let (a0, a1, b0, b1) = (low(pa), high(pa), low(pb), high(pb));
                let four: [f32; 4] = std::array::from_fn(|k| {
                    let f = part[i + k];
                    let (ya, yb) = ((a0[k] + (a1[k] - a0[k]) * f) * sa, (b0[k] + (b1[k] - b0[k]) * f) * sb);
                    ya + (yb - ya) * (t0 + dt_t * (i + k) as f32)
                });
                y.copy_from_slice(&four[..y.len()]);
            }
            if duller > 0.0 && level < LEVELS - 1 {
                let (c, sc) = s.table.wave(frame, level + 1);
                let f1 = dull.fract();
                for i in 0..n {
                    let x = ph[i] * SIZE as f32;
                    let j = x as i32 as usize & (SIZE - 1);
                    let f = x - (x as i32) as f32;
                    let (c0, c1) = (c[j] as f32, c[j + 1] as f32);
                    y[i] += ((c0 + (c1 - c0) * f) * sc - y[i]) * f1;
                }
            }
            if synced {
                // The jump at the end of each turn gets round corners.
                let read = |p: f32| {
                    let mut q = [p];
                    warp_phase(s.warps[1].0, was[1], s.warps[1].1, &mut q, others, self.itself[k]);
                    let x = q[0] * SIZE as f32;
                    let j = x as i32 as usize & (SIZE - 1);
                    let (a, b) = (a[j] as f32 * sa, b[j] as f32 * sb);
                    a + (b - a) * t1
                };
                let jump = 0.5 * (read(0.0) - read(frac(ratio(s.warps[0].1))));
                for i in 0..n {
                    let p = master[i];
                    if p < dt || p > 1.0 - dt {
                        y[i] += jump * blep(p, dt);
                    }
                }
            }
            for (j, (kind, a)) in s.warps.into_iter().enumerate() {
                warp_level(kind, was[j], a, &mut y[..n], &master, others);
            }
            self.itself[k] = 0.5 * (self.itself[k] + y[n - 1]);
            let [gl, gr] = self.gain[k];
            for i in 0..n {
                l[i] += y[i] * gl;
                r[i] += y[i] * gr;
            }
        }
        for i in 0..n {
            mono[i] = 0.5 * (l[i] + r[i]);
        }
    }
}

/// How often the table fits into one turn.
pub fn ratio(a: f32) -> f32 {
    1.0 + 15.0 * a * a
}

/// The bend of the phase alone, for the picture in the window.
pub fn bent(kind: usize, a: f32, p: f32) -> f32 {
    let mut q = [p];
    warp_phase(kind, a, a, &mut q, &[[0.0; MOST]; 5], 0.0);
    q[0]
}

/// The part of a bend that works on the height, for the picture.
pub fn shaped(kind: usize, a: f32, p: f32, y: f32) -> f32 {
    let mut q = [y];
    let mut m = [0.0; MOST];
    m[0] = p;
    warp_level(kind, a, a, &mut q, &m, &[[0.0; MOST]; 5]);
    q[0]
}

#[inline]
fn early(p: f32, k: f32) -> f32 {
    p / (p + (1.0 - p) * k)
}

fn warp_phase(kind: usize, a0: f32, a1: f32, ph: &mut [f32], others: &Others, itself: f32) {
    let step = (a1 - a0) / ph.len() as f32;
    macro_rules! each {
        ($at:expr, |$p:ident, $k:ident| $body:expr) => {{
            let at = $at;
            let (k0, k1) = (at(a0), at(a1));
            let slide = (k1 - k0) / ph.len() as f32;
            for (i, p) in ph.iter_mut().enumerate() {
                let ($p, $k) = (*p, k0 + slide * i as f32);
                *p = $body;
            }
        }};
    }
    match kind {
        1 | 2 => each!(ratio, |p, k| frac(p * k)),
        3 => each!(|a: f32| (-4.0 * a).exp2(), |p, k| early(p, k).min(0.999_999)),
        4 => each!(|a: f32| (4.0 * a).exp2(), |p, k| early(p, k).min(0.999_999)),
        5 => each!(|a: f32| (4.0 * a).exp2(), |p, k| if p < 0.5 { 0.5 * early(2.0 * p, k) } else { 1.0 - 0.5 * early(2.0 - 2.0 * p, k) }
            .min(0.999_999)),
        6 => each!(|a: f32| 1.0 / (1.0 - 0.95 * a), |p, k| (p * k).min(0.999_999)),
        7 => each!(|a: f32| 0.5 - 0.48 * a, |p, k| if p < k { 0.5 * p / k } else { 0.5 + 0.5 * (p - k) / (1.0 - k) }.min(0.999_999)),
        8 => each!(|a: f32| 0.97 - 0.47 * a, |p, k| if p < k { p / k } else { (1.0 - p) / (1.0 - k) }.clamp(0.0, 0.999_999)),
        9 => each!(|a: f32| (8.0 - 6.6 * a).exp2(), |p, k| ((p * k).floor() / k).min(0.999_999)),
        13..=17 => {
            let m = &others[kind - 13];
            for (i, p) in ph.iter_mut().enumerate() {
                let a = a0 + step * i as f32;
                *p = frac(*p + 2.0 * a * a * m[i.min(MOST - 1)]);
            }
        }
        18 => {
            for (i, p) in ph.iter_mut().enumerate() {
                let a = a0 + step * i as f32;
                *p = frac(*p + 0.6 * a * a * itself + 0.22 * a * sine(*p));
            }
        }
        _ => {}
    }
}

fn warp_level(kind: usize, a0: f32, a1: f32, y: &mut [f32], master: &[f32; MOST], others: &Others) {
    let step = (a1 - a0) / y.len() as f32;
    macro_rules! each {
        (|$y:ident, $a:ident, $i:ident| $body:expr) => {
            for ($i, y) in y.iter_mut().enumerate() {
                let ($y, $a) = (*y, a0 + step * $i as f32);
                *y = $body;
            }
        };
    }
    match kind {
        2 => each!(|y, a, i| {
            let p = master[i];
            let w = 1.0 - p * p;
            y * (1.0 - (4.0 * a).min(1.0) * (1.0 - w * 1.35))
        }),
        10 => each!(|y, a, _i| if a <= 0.0 {
            y
        } else {
            let k = 1.0 + 7.0 * a * a;
            let g = (8.0 * a).min(1.0);
            y + (sine(0.25 * y * k) - y) * g
        }),
        11 => each!(|y, a, _i| {
            let k = 1.0 + 24.0 * a * a;
            soft(y * k) / (0.35 * (k - 1.0) + 1.0).min(1.7)
        }),
        19..=22 => {
            let m = &others[kind - 19];
            each!(|y, a, i| y * (1.0 - a + 1.4 * a * m[i]));
        }
        23..=25 => {
            let m = &others[kind - 23];
            each!(|y, a, i| y * (1.0 - a * (0.5 - 0.7 * m[i])));
        }
        _ => {}
    }
}
