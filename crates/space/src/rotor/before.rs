//! What stands in front of the rotor: the scanner of an organ, a lamp between light cells, and
//! ways to shake the volume.

use crate::kit::Ring;
use wright_core::SLICE;
use wright_dsp::osc::sine;
use wright_dsp::{Pole, corner, glide, mix};

pub const SCANS: &[&str] = &["Off", "V1", "C1", "V2", "C2", "V3", "C3"];
pub const TREMS: &[&str] = &["Off", "Valve bias", "Lamp and cell", "Two bands", "Chopper", "Side to side"];
/// Longest way of the scanner in seconds for V1, V2 and V3.
pub const WAYS: [f32; 3] = [0.000_30, 0.000_62, 0.001_05];
/// Samples that the scanner needs before its first tap.
const LEAST: f32 = 6.0;

/// A line of coils with a wheel of taps: delays go up and down again.
pub struct Scanner {
    ring: [Ring; 2],
    pub place: f32,
    last: f32,
    on: f32,
    wet: f32,
    soft: [Pole; 2],
}

impl Scanner {
    pub fn new(rate: f32) -> Self {
        let ring = || Ring::new((0.003 * rate) as usize + 128);
        Self { ring: [ring(), ring()], place: 0.0, last: LEAST, on: 0.0, wet: 1.0, soft: Default::default() }
    }

    pub fn run(&mut self, kind: usize, turns: f32, l: &mut [f32], r: &mut [f32], rate: f32) {
        let n = l.len();
        let now = n as f32 / rate;
        self.ring[0].push(l);
        self.ring[1].push(r);
        let goal = if kind > 0 { 1.0 } else { 0.0 };
        let was = self.on;
        self.on += (goal - was).clamp(-now / 0.02, now / 0.02);
        if was == 0.0 && self.on == 0.0 {
            return;
        }
        let k = kind.max(1) - 1;
        self.place = (self.place + turns * now).fract();
        // The taps lie so that the pitch swings almost like a sine.
        let x = 0.5 - 0.5 * sine((self.place + 0.25).fract());
        let next = LEAST + WAYS[k / 2] * rate * x;
        let wet0 = self.wet;
        self.wet += (if k % 2 == 1 { 0.5 } else { 1.0 } - wet0) * glide(0.01, rate / n as f32);
        // Far down the line some treble is lost.
        let c = corner(11_000.0 - 5000.0 * x * WAYS[k / 2] / WAYS[2], rate);
        for (ear, x) in [l, r].into_iter().enumerate() {
            let mut far = [0f32; SLICE];
            let mut near = [0f32; SLICE];
            self.ring[ear].bend(self.last + n as f32, next + n as f32, &mut far[..n]);
            self.ring[ear].read(LEAST as usize + n, &mut near[..n]);
            for i in 0..n {
                let t = i as f32 / n as f32;
                let y = self.soft[ear].low(far[i], c);
                let w = mix(wet0, self.wet, t);
                // Two that are not in step are softer than one.
                x[i] = mix(x[i], (near[i] * (1.0 - w) + y * w) * (1.0 + 0.5 * (1.0 - w)), mix(was, self.on, t));
            }
        }
        self.last = next;
    }
}

/// Four turns of phase whose capacitors are unlike, moved by a lamp that glows on.
pub struct Vibe {
    pub place: f32,
    lamp: [f32; 2],
    a: [[f32; 4]; 2],
    s: [[[f32; 2]; 4]; 2],
    back: [f32; 2],
    on: f32,
    wet: f32,
}

pub struct Glow {
    pub on: bool,
    pub turns: f32,
    /// Place in the beat, if it follows the song.
    pub fixed: Option<f32>,
    pub depth: f32,
    pub vibrato: bool,
    pub back: f32,
    pub apart: f32,
}

impl Vibe {
    pub fn new() -> Self {
        Self { place: 0.0, lamp: [0.5; 2], a: [[0.0; 4]; 2], s: Default::default(), back: [0.0; 2], on: 0.0, wet: 0.5 }
    }

    /// Returns how bright the lamp is.
    pub fn run(&mut self, g: &Glow, l: &mut [f32], r: &mut [f32], rate: f32) -> f32 {
        let n = l.len();
        let now = n as f32 / rate;
        let per = rate / n as f32;
        self.place = g.fixed.unwrap_or_else(|| (self.place + g.turns * now).fract());
        let was = self.on;
        self.on += (if g.on { 1.0 } else { 0.0 } - was).clamp(-now / 0.02, now / 0.02);
        for ear in 0..2 {
            let p = self.place + 0.5 * g.apart * ear as f32;
            // A lamp heats up faster than it cools, and the cells are slower still in the dark.
            let light = (0.5 + 0.5 * sine(p.fract())).powf(1.5);
            self.lamp[ear] += (light - self.lamp[ear]) * if light > self.lamp[ear] { glide(0.012, per) } else { glide(0.045, per) };
        }
        if was == 0.0 && self.on == 0.0 {
            return self.lamp[0];
        }
        let wet0 = self.wet;
        self.wet += (if g.vibrato { 1.0 } else { 0.5 } - wet0) * glide(0.01, per);
        for (ear, x) in [l, r].into_iter().enumerate() {
            let up = (g.depth * 4.6 * self.lamp[ear] + (1.0 - g.depth) * 2.0).exp2();
            let goal: [f32; 4] = [58.0f32, 9.0, 1900.0, 210.0].map(|f| {
                let t = (std::f32::consts::PI * (f * up / rate).min(0.45)).tan();
                (t - 1.0) / (t + 1.0)
            });
            let from = self.a[ear];
            self.a[ear] = goal;
            for (i, x) in x.iter_mut().enumerate() {
                let t = i as f32 / n as f32;
                let mut y = *x + g.back * 0.72 * self.back[ear];
                for k in 0..4 {
                    let a = from[k] + (goal[k] - from[k]) * t;
                    let s = &mut self.s[ear][k];
                    let out = a * y + s[0] - a * s[1];
                    *s = [y, out];
                    y = out;
                }
                self.back[ear] = y;
                let w = mix(wet0, self.wet, t);
                *x = mix(*x, (*x * (1.0 - w) + y * w) * (1.0 + 0.5 * (1.0 - w)) * (1.0 - 0.3 * g.back), mix(was, self.on, t));
            }
            for v in self.s[ear].iter_mut().flatten() {
                if v.abs() < 1e-18 {
                    *v = 0.0;
                }
            }
        }
        self.lamp[0]
    }
}

pub struct Shake {
    pub kind: usize,
    pub turns: f32,
    pub fixed: Option<f32>,
    pub depth: f32,
}

#[derive(Default)]
pub struct Tremolo {
    pub place: f32,
    /// Volume below and above the middle for both sides.
    gain: [[f32; 2]; 2],
    split: [Pole; 2],
    lamp: f32,
    begun: bool,
}

impl Tremolo {
    /// Returns the volume of the left side.
    pub fn run(&mut self, s: &Shake, l: &mut [f32], r: &mut [f32], rate: f32) -> f32 {
        let n = l.len();
        let now = n as f32 / rate;
        self.place = s.fixed.unwrap_or_else(|| (self.place + s.turns * now).fract());
        let wave = sine(self.place);
        let d = s.depth;
        let even = 1.0 + 0.22 * d;
        let goal = match s.kind {
            1 => [[(1.0 - d * (0.5 + 0.5 * wave).powf(1.35)) * even; 2]; 2],
            2 => {
                // The cell sees the lamp at once and forgets it slowly.
                let light = if wave > 0.1 { 1.0 } else { 0.0 };
                self.lamp +=
                    (light - self.lamp) * if light > self.lamp { glide(0.010, rate / n as f32) } else { glide(0.055, rate / n as f32) };
                [[(1.0 - d * self.lamp) * even; 2]; 2]
            }
            3 => {
                let (a, b) = ((1.0 - d * (0.5 + 0.5 * wave)) * even, (1.0 - d * (0.5 - 0.5 * wave)) * even);
                [[a, b], [a, b]]
            }
            4 => {
                let open = (0.5 + wave * 9.0).clamp(0.0, 1.0);
                [[(1.0 - d * (1.0 - open)) * (1.0 + 0.35 * d); 2]; 2]
            }
            5 => {
                let side = |way: f32| (std::f32::consts::FRAC_PI_4 * (1.0 + way * d * wave)).sin() * std::f32::consts::SQRT_2;
                let (a, b) = (side(1.0), side(-1.0));
                [[a; 2], [b; 2]]
            }
            _ => [[1.0; 2]; 2],
        };
        if !self.begun {
            self.begun = true;
            self.gain = goal;
        }
        let was = self.gain;
        let c = glide(0.0015, rate / n as f32);
        for ear in 0..2 {
            for k in 0..2 {
                self.gain[ear][k] += (goal[ear][k] - was[ear][k]) * c;
            }
        }
        if was == [[1.0; 2]; 2] && self.gain == was {
            return 1.0;
        }
        let middle = corner(780.0, rate);
        for (ear, x) in [l, r].into_iter().enumerate() {
            let (a, b) = (was[ear], self.gain[ear]);
            for (i, x) in x.iter_mut().enumerate() {
                let t = i as f32 / n as f32;
                let low = self.split[ear].low(*x, middle);
                *x = low * mix(a[0], b[0], t) + (*x - low) * mix(a[1], b[1], t);
            }
        }
        self.gain[0][0]
    }
}
