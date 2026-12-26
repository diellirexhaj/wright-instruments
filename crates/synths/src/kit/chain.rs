//! A chain of effects in any order. Every place holds any of them, also the same one twice.

use super::rows;
use crate::kit::sine;
use std::f32::consts::PI;
use wright_core::{Ctx, SLICE};
use wright_dsp::delay::Line;
use wright_dsp::dynamics::Bands;
use wright_dsp::grain::Shift;
use wright_dsp::space::{Room, Space};
use wright_dsp::store::{Later, Reach};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, corner, db, glide, mix, pan, soft, to_db};

rows! { $ K chain_defs {
    KIND = pick("_kind", "Effect", crate::kit::chain::KINDS, 0),
    ONE = pct("_one", "First knob", 0.5),
    TWO = pct("_two", "Second knob", 0.5),
    THREE = pct("_three", "Third knob", 0.5),
    MIX = pct("_mix", "Mix", 1.0),
} }

pub const KINDS: &[&str] = &[
    "Nothing",
    "Tube",
    "Clipper",
    "Folder",
    "Rectifier",
    "Crusher",
    "Three bands",
    "Many copies",
    "Flanger",
    "Phaser",
    "Shifter",
    "Ring",
    "Low-pass",
    "High-pass",
    "Band, peak",
    "Tuned comb",
    "Echo",
    "Room",
    "Shimmer",
    "Tone",
    "Width",
    "Chopper",
];

/// Named places in the list.
#[allow(dead_code)]
pub mod fx {
    pub const TUBE: usize = 1;
    pub const CLIP: usize = 2;
    pub const FOLD: usize = 3;
    pub const RECTIFY: usize = 4;
    pub const CRUSH: usize = 5;
    pub const BANDS: usize = 6;
    pub const COPIES: usize = 7;
    pub const FLANGER: usize = 8;
    pub const PHASER: usize = 9;
    pub const SHIFT: usize = 10;
    pub const RING: usize = 11;
    pub const LOW: usize = 12;
    pub const HIGH: usize = 13;
    pub const BAND: usize = 14;
    pub const COMB: usize = 15;
    pub const ECHO: usize = 16;
    pub const ROOM: usize = 17;
    pub const SHIMMER: usize = 18;
    pub const TONE: usize = 19;
    pub const WIDTH: usize = 20;
    pub const CHOP: usize = 21;
}

/// What the three knobs do.
pub fn labels(kind: usize) -> [&'static str; 3] {
    [
        ["", "", ""],
        ["Drive", "Lean", "Tone"],
        ["Drive", "Hardness", "Tone"],
        ["Folds", "Lean", "Tone"],
        ["Octave", "Drive", "Tone"],
        ["Bits", "Rate", "Tone"],
        ["Depth", "Speed", "Treble"],
        ["Speed", "Detune", "Size"],
        ["Speed", "Depth", "Feedback"],
        ["Speed", "Depth", "Feedback"],
        ["Shift", "Feedback", "Left and right"],
        ["Pitch", "Colour", "Left and right"],
        ["Corner", "Peak", "Drive"],
        ["Corner", "Peak", "Drive"],
        ["Corner", "Peak", "Drive"],
        ["Pitch", "Ringing", "Dark"],
        ["Time", "Feedback", "Tone"],
        ["Size", "Decay", "Tone"],
        ["Size", "Shimmer", "Tone"],
        ["Bass", "Middle", "Treble"],
        ["Width", "Mono bass", "Turn"],
        ["Beat", "Depth", "Softness"],
    ][kind.min(21)]
}

/// Musical lengths for echo and chopper, in quarter notes.
const STEPS: [(f32, &str); 12] = [
    (0.125, "1/32"),
    (1.0 / 6.0, "1/16 T"),
    (0.25, "1/16"),
    (1.0 / 3.0, "1/8 T"),
    (0.375, "1/16 dot"),
    (0.5, "1/8"),
    (2.0 / 3.0, "1/4 T"),
    (0.75, "1/8 dot"),
    (1.0, "1/4"),
    (1.5, "1/4 dot"),
    (2.0, "1/2"),
    (4.0, "1 bar"),
];

fn step(x: f32) -> (f32, &'static str) {
    STEPS[((x * 11.99) as usize).min(11)]
}

/// The place of the first knob for a length, for sounds.
#[allow(dead_code)]
pub fn beat(name: &str) -> f32 {
    (STEPS.iter().position(|s| s.1 == name).unwrap_or(5) as f32 + 0.5) / 12.0
}

/// How a knob reads for the player.
pub fn text(kind: usize, knob: usize, x: f32) -> String {
    let hz = |f: f32| if f < 1000.0 { format!("{f:.0} Hz") } else { format!("{:.1} kHz", f / 1000.0) };
    match (kind, knob) {
        (12..=14, 0) => hz(sweep(x)),
        (7..=9, 0) => format!("{:.2} Hz", slow(x)),
        (10, 0) => format!("{:+.1} Hz", shift(x)),
        (11, 0) => hz(20.0 * 250f32.powf(x)),
        (15, 0) => format!("{:+.0} st", (x * 48.0 - 24.0).round()),
        (16 | 21, 0) => step(x).1.into(),
        (5, 0) => format!("{:.1} bits", 16.0 - 14.5 * x),
        (19, _) => format!("{:+.1} dB", 30.0 * x - 15.0),
        (20, 0) => format!("{:.0} %", 200.0 * x),
        _ => format!("{:.0} %", 100.0 * x),
    }
}

fn sweep(x: f32) -> f32 {
    25.0 * 760f32.powf(x)
}
fn slow(x: f32) -> f32 {
    0.03 * 300f32.powf(x)
}
fn shift(x: f32) -> f32 {
    let y = 2.0 * x - 1.0;
    y * y * y.signum() * 1200.0
}

/// Two chains of all-passes whose outputs are a quarter turn apart.
#[derive(Clone, Copy, Default)]
struct Quarter {
    z: [[[f32; 2]; 2]; 8],
    late: f32,
}

const QUARTER: [f32; 8] = [0.479_400_87, 0.876_218_5, 0.976_597_5, 0.997_499_26, 0.161_758_5, 0.733_028_9, 0.945_349_7, 0.990_599_5];

impl Quarter {
    #[inline]
    fn tick(&mut self, x: f32) -> (f32, f32) {
        let mut run = |from: usize, mut x: f32| {
            for k in from..from + 4 {
                let z = &mut self.z[k];
                let y = QUARTER[k] * (x + z[1][1]) - z[0][1];
                z[0] = [x, z[0][0]];
                z[1] = [y, z[1][0]];
                x = y;
            }
            x
        };
        let (a, b) = (run(0, x), run(4, x));
        (std::mem::replace(&mut self.late, a), b)
    }
}

/// The area under a bend, so that a step from one sample to the next can take its mean. That
/// keeps the worst of the aliasing away without a higher rate.
fn area(kind: usize, x: f64, hard: f64) -> f64 {
    match kind {
        1 => {
            let a = x.abs();
            a + (-2.0 * a).exp().ln_1p() - std::f64::consts::LN_2
        }
        2 => {
            let a = x.abs() * (1.0 + hard);
            let a = if a < 1.0 { 0.5 * a * a } else { a - 0.5 };
            let b = x.abs();
            let soft = b + (-2.0 * b).exp().ln_1p() - std::f64::consts::LN_2;
            hard * a / (1.0 + hard) + (1.0 - hard) * soft
        }
        3 => 1.0 - x.cos(),
        _ => 0.5 * x * x.abs(),
    }
}

fn bend(kind: usize, x: f64, hard: f64) -> f64 {
    match kind {
        1 => x.tanh(),
        2 => hard * (x * (1.0 + hard)).clamp(-1.0, 1.0) + (1.0 - hard) * x.tanh(),
        3 => x.sin(),
        _ => x.abs(),
    }
}

/// The note of the tuned comb in Hz.
fn tuned(key: f32, one: f32) -> f32 {
    (key * ((one * 48.0 - 24.0).round() / 12.0).exp2()).clamp(20.0, 6000.0)
}

/// The time of the echo in samples.
fn echo(one: f32, ctx: &Ctx, rate: f32) -> f32 {
    (step(one).0 * 60.0 / ctx.tempo * rate).min(2.0 * rate)
}

struct Place {
    kind: usize,
    fade: f32,
    /// Only there for the kinds that need it, and only as long as they need it.
    line: Reach<[Line; 2]>,
    svf: [[Svf; 2]; 2],
    pole: [[Pole; 3]; 2],
    last: [f64; 2],
    held: [f32; 2],
    count: f32,
    turn: f32,
    all: [[f32; 12]; 2],
    back: [f32; 2],
    quarter: [Quarter; 2],
    bands: [Bands; 2],
    levels: [f32; 3],
    time: f32,
    shift: Later<[Shift; 2]>,
}

impl Place {
    fn new(rate: f32) -> Self {
        let bands = || Bands::new(&[120.0, 2400.0], rate);
        Self {
            kind: 0,
            fade: 0.0,
            line: Reach::new((2.05 * rate) as usize),
            svf: Default::default(),
            pole: Default::default(),
            last: [0.0; 2],
            held: [0.0; 2],
            count: 0.0,
            turn: 0.0,
            all: [[0.0; 12]; 2],
            back: [0.0; 2],
            quarter: Default::default(),
            bands: [bands(), bands()],
            levels: [0.0; 3],
            time: 0.0,
            shift: Later::new(move |_| [Shift::new(rate, 90.0), Shift::new(rate, 90.0)]),
        }
    }

    fn clear(&mut self) {
        self.line.clear();
        self.svf = Default::default();
        self.pole = Default::default();
        self.last = [0.0; 2];
        self.all = [[0.0; 12]; 2];
        self.back = [0.0; 2];
        self.quarter = Default::default();
        self.levels = [0.0; 3];
        self.time = 0.0;
        self.count = 0.0;
        self.turn = 0.0;
    }
}

pub struct Chain {
    places: Vec<Place>,
    /// Rooms are large, so all places share two.
    rooms: [Space; 2],
    rate: f32,
}

impl Chain {
    pub fn new(places: usize, rate: f32) -> Self {
        Self { places: (0..places).map(|_| Place::new(rate)).collect(), rooms: [Space::new(rate), Space::new(rate)], rate }
    }

    pub fn clear(&mut self) {
        self.places.iter_mut().for_each(Place::clear);
        self.rooms.iter_mut().for_each(Space::clear);
    }

    /// `x` are the values, the chain begins at `at`. `key` is the frequency of the last note, for
    /// the things that are tuned.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], x: &[f32], at: usize, key: f32, ctx: &Ctx) {
        let rate = self.rate;
        let n = l.len().min(SLICE);
        let mut room = 0;
        for (k, p) in self.places.iter_mut().enumerate() {
            let g = |i: K| x[at + k * K::N + i as usize];
            let kind = g(K::KIND) as usize;
            if p.kind != kind {
                // The old one fades out before the new one starts.
                p.fade -= 0.2;
                if p.fade <= 0.0 {
                    p.fade = 0.0;
                    if p.kind > 0 || kind > 0 {
                        p.clear();
                    }
                    p.kind = kind;
                }
            } else {
                p.fade = (p.fade + 0.12).min(1.0);
            }
            let kind = p.kind;
            let (one, two, three) = (g(K::ONE), g(K::TWO), g(K::THREE));
            let ms = rate / 1000.0;
            // The longest delay that this kind reads with these knobs.
            let long = match kind {
                7 => (4.0 + 22.0 * three) * 1.41 * ms + 2.0 * (0.15 + 3.4 * two * two) * ms,
                8 => (0.25 + 9.0 * two) * ms,
                15 => p.time.max(rate / tuned(key, one)) * 1.0012,
                16 => p.time.max(echo(one, ctx, rate)),
                _ => 0.0,
            };
            let there = if long > 0.0 {
                p.line.need(long as usize + 8).is_some()
            } else {
                p.line.rest();
                true
            };
            let there = if kind == 18 {
                p.shift.need(1).is_some()
            } else {
                p.shift.rest();
                there
            };
            if !there {
                // It comes in a moment, and then softly.
                p.fade = 0.0;
                room += (kind == 18) as usize;
                continue;
            }
            if kind == 0 {
                continue;
            }
            let m = g(K::MIX) * p.fade;
            let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
            a[..n].copy_from_slice(&l[..n]);
            b[..n].copy_from_slice(&r[..n]);
            match kind {
                1..=4 => {
                    let push = db(if kind == 4 { 24.0 * two } else { 36.0 * one });
                    let lean = if kind == 2 || kind == 4 { 0.0 } else { (two - 0.5).max(0.0) as f64 * 1.6 };
                    let hard = two as f64;
                    let tone = Tune::new(500.0 * 36f32.powf(three), 0.0, rate);
                    let low = corner(12.0, rate);
                    let make_up = if kind == 3 { 0.75 / push.powf(0.12) } else { 0.8 / push.powf(0.62) * (1.0 + 0.25 * one) };
                    for (c, buf) in [&mut a, &mut b].into_iter().enumerate() {
                        for x in &mut buf[..n] {
                            let y = (*x * push * 1.2) as f64 + lean;
                            let d = y - p.last[c];
                            let z = if d.abs() < 1e-4 {
                                bend(kind, 0.5 * (y + p.last[c]), hard)
                            } else {
                                (area(kind, y, hard) - area(kind, p.last[c], hard)) / d
                            };
                            p.last[c] = y;
                            let z = z as f32;
                            let z = if kind == 4 { mix(*x * push, z * 1.4, one) / push.powf(0.8) } else { z * make_up };
                            let z = p.pole[c][0].high(z, low);
                            *x = p.svf[c][0].tick(z, &tone).low;
                        }
                        p.svf[c][0].settle();
                    }
                }
                5 => {
                    let steps = 2f32.powf(15.0 - 14.5 * one);
                    let hold = (1.0 + two * two * 60.0) * rate / 48_000.0;
                    let tone = Tune::new(500.0 * 36f32.powf(three), 0.0, rate);
                    for i in 0..n {
                        p.count += 1.0;
                        if p.count >= hold {
                            p.count -= hold;
                            p.held = [(a[i] * steps).round() / steps, (b[i] * steps).round() / steps];
                        }
                        a[i] = p.svf[0][0].tick(p.held[0], &tone).low;
                        b[i] = p.svf[1][0].tick(p.held[1], &tone).low;
                    }
                }
                6 => {
                    // Quiet parts come up, loud parts go down, in each band by itself.
                    let (up, down) = (glide(0.002 + 0.02 * two, rate), glide(0.04 + 0.35 * two, rate));
                    let gain = [1.0 + 0.7 * one, 1.0 + 0.4 * one, (1.0 + one) * db(18.0 * three - 9.0)];
                    for i in 0..n {
                        let (mut u, mut v) = ([0f32; 3], [0f32; 3]);
                        p.bands[0].tick(a[i], &mut u);
                        p.bands[1].tick(b[i], &mut v);
                        (a[i], b[i]) = (0.0, 0.0);
                        for j in 0..3 {
                            let x = u[j].abs().max(v[j].abs());
                            let e = &mut p.levels[j];
                            *e += (x - *e) * if x > *e { up } else { down };
                            let level = to_db(*e);
                            let move_by = if level > -24.0 {
                                (-24.0 - level) * 0.75
                            } else if level > -70.0 {
                                ((-30.0 - level) * 0.6).clamp(0.0, 20.0)
                            } else {
                                0.0
                            };
                            let g = db(move_by * one) * gain[j];
                            a[i] += u[j] * g;
                            b[i] += v[j] * g;
                        }
                    }
                }
                7 => {
                    let depth = 0.15 + 3.4 * two * two;
                    let base = 4.0 + 22.0 * three;
                    let Some(line) = p.line.get() else { continue };
                    for i in 0..n {
                        p.turn += slow(one) / rate;
                        p.turn = crate::kit::frac(p.turn);
                        line[0].push(a[i]);
                        line[1].push(b[i]);
                        let (mut x, mut y) = (0.0, 0.0);
                        for j in 0..4 {
                            let q = j as f32;
                            let d = |s: f32| {
                                ((base * (0.6 + 0.27 * q) + depth * (1.0 + sine(p.turn * (1.0 + 0.13 * q) + s + 0.21 * q))) * ms).max(1.0)
                            };
                            x += line[j % 2].curve(d(0.0)) * if j < 2 { 0.75 } else { 0.4 };
                            y += line[(j + 1) % 2].curve(d(0.5)) * if j < 2 { 0.75 } else { 0.4 };
                        }
                        a[i] = 0.62 * a[i] + 0.55 * x;
                        b[i] = 0.62 * b[i] + 0.55 * y;
                    }
                }
                8 => {
                    let back = 1.9 * three - 0.95;
                    let Some(line) = p.line.get() else { continue };
                    for i in 0..n {
                        p.turn += slow(one) / rate;
                        p.turn = crate::kit::frac(p.turn);
                        for (c, x) in [&mut a[i], &mut b[i]].into_iter().enumerate() {
                            let w = 0.5 + 0.5 * sine(p.turn + 0.25 * c as f32);
                            let y = line[c].curve((0.25 + 9.0 * two * w * w) * ms);
                            line[c].push(soft(*x + y * back));
                            *x = 0.7 * (*x + y);
                        }
                    }
                }
                9 => {
                    let back = 0.93 * three;
                    p.turn += slow(one) * n as f32 / rate;
                    p.turn = crate::kit::frac(p.turn);
                    for (c, buf) in [&mut a, &mut b].into_iter().enumerate() {
                        let w = 0.5 + 0.5 * sine(p.turn + 0.2 * c as f32);
                        let g = (PI * 110.0 * 70f32.powf(0.1 + 0.9 * w * two) / rate).min(1.4).tan();
                        for x in &mut buf[..n] {
                            let mut y = soft(*x + back * p.back[c]);
                            for (j, z) in p.all[c].iter_mut().enumerate() {
                                let g = g * (0.7 + 0.06 * j as f32);
                                let v = (y - *z) * g / (1.0 + g);
                                let low = v + *z;
                                *z = low + v;
                                y = 2.0 * low - y;
                            }
                            p.back[c] = y;
                            *x = 0.65 * (*x + y);
                        }
                    }
                }
                10 | 11 => {
                    let ring = kind == 11;
                    let hz = if ring { 20.0 * 250f32.powf(one) } else { shift(one) };
                    let side = if three > 0.5 { 1.0 - 4.0 * (three - 0.5) } else { 1.0 };
                    let apart = if three < 0.5 { 0.5 * (0.5 - three) } else { 0.0 };
                    for i in 0..n {
                        p.turn = super::frac(p.turn + hz / rate);
                        p.count = super::frac(p.count + hz * side / rate);
                        for (c, x) in [&mut a[i], &mut b[i]].into_iter().enumerate() {
                            let turn = if c == 1 { p.count + apart } else { p.turn };
                            let (s, k) = (sine(turn), sine(turn + 0.25));
                            if ring {
                                // The colour bends the tone it is multiplied with towards a square.
                                let w = if two > 0.0 { soft(s * (1.0 + 8.0 * two * two)) } else { s };
                                *x *= 1.3 * w;
                            } else {
                                let (p0, q0) = p.quarter[c].tick(*x + 0.92 * two * p.back[c]);
                                let y = p0 * k + q0 * s;
                                p.back[c] = soft(y);
                                *x = y;
                            }
                        }
                    }
                }
                12..=14 => {
                    let t = Tune::new(sweep(one).min(rate * 0.45), 0.97 * two, rate);
                    let after = Tune::new(sweep(one).min(rate * 0.45), 0.35, rate);
                    let push = db(24.0 * three);
                    let pull = 1.0 / push.powf(0.7);
                    for (c, buf) in [&mut a, &mut b].into_iter().enumerate() {
                        for x in &mut buf[..n] {
                            let y = if three > 0.0 { soft(*x * push) * pull } else { *x };
                            let o = p.svf[c][0].tick(y, &t);
                            *x = match kind {
                                12 => p.svf[c][1].tick(o.low, &after).low,
                                13 => o.high,
                                _ => o.band * 1.4,
                            };
                            *x = 2.0 * soft(0.5 * *x);
                        }
                        p.svf[c][0].settle();
                        p.svf[c][1].settle();
                    }
                }
                15 => {
                    let hz = tuned(key, one);
                    let Some(line) = p.line.get() else { continue };
                    let dark = corner(16_000.0 * 0.05f32.powf(three), rate);
                    let late = (1.0 - dark) / dark;
                    let to = (rate / hz - late).max(1.5);
                    if p.time == 0.0 {
                        p.time = to;
                    }
                    let back = 0.6 + 0.395 * two.sqrt();
                    for i in 0..n {
                        p.time += (to - p.time) * 0.002;
                        for (c, x) in [&mut a[i], &mut b[i]].into_iter().enumerate() {
                            let y = p.pole[c][0].low(line[c].curve(p.time * (1.0 + 0.0012 * c as f32)), dark);
                            let y = *x * 0.35 + soft(y * back);
                            line[c].push(y);
                            *x = y;
                        }
                    }
                }
                16 => {
                    let to = echo(one, ctx, rate);
                    let Some(line) = p.line.get() else { continue };
                    if p.time == 0.0 {
                        p.time = to;
                    }
                    let (high, low) = (corner(700.0 * 24f32.powf(three), rate), corner(60.0 + 240.0 * (1.0 - three), rate));
                    for i in 0..n {
                        p.time += (to - p.time) * 0.0004;
                        let x = p.pole[0][0].low(line[0].curve(p.time), high);
                        let y = p.pole[1][0].low(line[1].curve(p.time), high);
                        let (x, y) = (p.pole[0][1].high(x, low), p.pole[1][1].high(y, low));
                        // It jumps from side to side.
                        line[0].push(0.5 * (a[i] + b[i]) + soft(y) * 1.02 * two);
                        line[1].push(x);
                        a[i] = x;
                        b[i] = y;
                    }
                    for i in 0..n {
                        // An echo comes on top of the sound and does not replace it.
                        l[i] += a[i] * m;
                        r[i] += b[i] * m;
                    }
                    continue;
                }
                17 | 18 => {
                    if room >= 2 {
                        continue;
                    }
                    let shimmer = if kind == 18 { two } else { 0.0 };
                    let decay = if kind == 18 { 2.0 + 9.0 * one } else { 0.3 * 50f32.powf(two) };
                    let set = Room {
                        size: 0.15 + 2.0 * one * one + 0.3 * one,
                        decay,
                        predelay: 0.004 + 0.03 * one,
                        damp: 1500.0 * 11f32.powf(three),
                        low: 110.0,
                        diffusion: 0.85,
                        motion: 0.35,
                        early: 0.3 * (1.0 - one),
                        width: 1.0,
                        freeze: false,
                    };
                    let mut up = p.shift.get();
                    let hold = &mut p.pole;
                    let cut = corner(5200.0, rate);
                    self.rooms[room].process_with(&mut a[..n], &mut b[..n], &set, |x| {
                        if shimmer > 0.0
                            && let Some(up) = &mut up
                        {
                            for (c, x) in x.iter_mut().enumerate() {
                                *x += hold[c][2].low(up[c].tick(*x, 2.0), cut) * shimmer * 0.75;
                            }
                        }
                    });
                    room += 1;
                    for i in 0..n {
                        l[i] = l[i] * (1.0 - 0.4 * m) + a[i] * m * 1.4;
                        r[i] = r[i] * (1.0 - 0.4 * m) + b[i] * m * 1.4;
                    }
                    continue;
                }
                19 => {
                    let g = [one, two, three].map(|x| db(30.0 * x - 15.0));
                    let (low, high) = (corner(220.0, rate), corner(3000.0, rate));
                    for (c, buf) in [&mut a, &mut b].into_iter().enumerate() {
                        for x in &mut buf[..n] {
                            let bass = p.pole[c][0].low(*x, low);
                            let rest = *x - bass;
                            let middle = p.pole[c][1].low(rest, high);
                            *x = bass * g[0] + middle * g[1] + (rest - middle) * g[2];
                        }
                    }
                }
                20 => {
                    let low = corner(30.0 + 500.0 * two * two, rate);
                    let (gl, gr) = pan(2.0 * three - 1.0);
                    for i in 0..n {
                        let (mid, mut side) = (0.5 * (a[i] + b[i]), 0.5 * (a[i] - b[i]));
                        if two > 0.0 {
                            side = p.pole[0][0].high(side, low);
                        }
                        side *= 2.0 * one;
                        a[i] = (mid + side) * gl;
                        b[i] = (mid - side) * gr;
                    }
                }
                _ => {
                    let beats = step(one).0 as f64;
                    for i in 0..n {
                        let t = ((ctx.beat + i as f64 * ctx.beats_per_sample()) / beats).rem_euclid(1.0) as f32;
                        let edge = 0.004 + 0.24 * three;
                        let open = (t / edge).min((0.5 - t) / edge).clamp(0.0, 1.0);
                        let g = 1.0 - two * (1.0 - open * open * (3.0 - 2.0 * open));
                        a[i] *= g;
                        b[i] *= g;
                    }
                }
            }
            for i in 0..n {
                l[i] = mix(l[i], a[i], m);
                r[i] = mix(r[i], b[i], m);
            }
        }
        self.rooms.iter_mut().skip(room).for_each(Space::rest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use wright_core::Shared;
    use wright_dsp::spectrum::tone_level;

    fn play(kind: usize, knobs: [f32; 4], f: f32) -> [Vec<f32>; 2] {
        let rate = 48_000.0;
        let mut c = Chain::new(1, rate);
        let mut ctx = Ctx::new(rate, Arc::new(Shared::new(1)));
        let x = [kind as f32, knobs[0], knobs[1], knobs[2], knobs[3]];
        let (mut l, mut r) = (Vec::new(), Vec::new());
        for k in 0..1500 {
            let mut a: [f32; 32] = std::array::from_fn(|i| 0.3 * (std::f32::consts::TAU * f * (k * 32 + i) as f32 / rate).sin());
            let mut b = a;
            c.run(&mut a, &mut b, &x, 0, 220.0, &ctx);
            ctx.beat += 32.0 * ctx.beats_per_sample();
            l.extend(a);
            r.extend(b);
        }
        [l, r]
    }

    #[test]
    fn all_effects_stay_calm() {
        for kind in 1..KINDS.len() {
            for knobs in [[0.0, 0.0, 0.0, 1.0], [1.0; 4], [0.5, 0.5, 0.5, 1.0], [1.0, 0.0, 1.0, 0.5]] {
                let [l, r] = play(kind, knobs, 220.0);
                let top = l.iter().chain(&r).fold(0f32, |m, x| if x.is_finite() { m.max(x.abs()) } else { f32::INFINITY });
                assert!(top < 6.0, "{} {knobs:?}: {top}", KINDS[kind]);
            }
        }
    }

    #[test]
    fn the_shifter_moves_a_tone_by_the_hertz_it_says() {
        // The first knob at three quarters is 300 Hz up.
        let [l, _] = play(fx::SHIFT, [0.75, 0.0, 0.5, 1.0], 1000.0);
        let y: Vec<f64> = l[8000..].iter().map(|x| *x as f64).collect();
        let at = |f: f64| tone_level(&y, f, 48_000.0);
        assert!(
            at(1300.0) > -13.0 && at(700.0) < at(1300.0) - 38.0 && at(1000.0) < at(1300.0) - 38.0,
            "{} {} {}",
            at(1300.0),
            at(700.0),
            at(1000.0)
        );
    }
}
