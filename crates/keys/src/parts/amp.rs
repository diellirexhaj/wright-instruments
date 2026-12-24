//! A valve amp with a cabinet, for two channels.

use super::half::Half;
use wright_dsp::db;
use wright_dsp::filters::{Biquad, Coeffs};

pub const CABINETS: &[&str] = &[
    "Straight to the desk",
    "Suitcase speakers",
    "Open twin",
    "Little student amp",
    "Big bass box",
    "Stack of four",
    "Hi-fi",
    "Pocket radio",
];

/// Low corner and its hump, a dip or bump in the middles, the edge, and where the treble ends.
struct Box8 {
    low: (f64, f64),
    chest: (f64, f64, f64),
    edge: (f64, f64, f64),
    top: (f64, f64),
    level: f32,
}

const BOXES: [Box8; 8] = [
    Box8 { low: (8.0, 0.7), chest: (300.0, 0.0, 1.0), edge: (3000.0, 0.0, 1.0), top: (22_000.0, 0.6), level: 0.0 },
    Box8 { low: (62.0, 0.9), chest: (240.0, 2.0, 0.8), edge: (2100.0, 2.5, 1.0), top: (5600.0, 0.75), level: -0.5 },
    Box8 { low: (82.0, 1.1), chest: (420.0, -3.0, 0.8), edge: (2900.0, 5.5, 1.1), top: (5200.0, 0.9), level: -0.5 },
    Box8 { low: (145.0, 1.2), chest: (640.0, 3.0, 0.9), edge: (2500.0, 4.0, 1.4), top: (4300.0, 1.0), level: 0.5 },
    Box8 { low: (42.0, 1.1), chest: (170.0, 3.0, 0.9), edge: (1300.0, -2.0, 1.0), top: (3000.0, 0.7), level: 0.5 },
    Box8 { low: (75.0, 1.3), chest: (500.0, -2.0, 0.7), edge: (3300.0, 6.0, 1.2), top: (4600.0, 1.0), level: -0.5 },
    Box8 { low: (45.0, 0.8), chest: (700.0, -1.0, 0.7), edge: (7000.0, 1.5, 0.7), top: (14_000.0, 0.7), level: 0.0 },
    Box8 { low: (430.0, 1.1), chest: (1000.0, 5.0, 1.2), edge: (2100.0, 5.0, 2.0), top: (3300.0, 1.0), level: 1.0 },
];

#[derive(Clone, Copy, PartialEq)]
pub struct Setting {
    pub cabinet: usize,
    /// 0 to 1: clean to screaming.
    pub gain: f32,
    pub bass: f32,
    pub middle: f32,
    pub treble: f32,
    /// 0 is right at the cloth, 1 across the room.
    pub distance: f32,
}

pub struct Amp {
    rate: f64,
    tone: [[Biquad; 3]; 2],
    speaker: [[Biquad; 5]; 2],
    half: Half,
    last: [[f32; 2]; 2],
    block: [f32; 2],
    seen: Option<Setting>,
}

/// Valve: linear when quiet, the upper half bends first. The mean over the way from the last
/// value to this one keeps the overtones from folding back.
#[inline]
fn valve(x0: f32, x1: f32) -> f32 {
    let f = |x: f32| {
        let l = if x > 0.0 { 1.0 } else { 1.35 };
        let u = x / l;
        l * l * ((1.0 + u * u).sqrt() - 1.0)
    };
    if (x1 - x0).abs() < 1e-3 {
        let x = 0.5 * (x0 + x1);
        let u = x / if x > 0.0 { 1.0 } else { 1.35 };
        x / (1.0 + u * u).sqrt()
    } else {
        (f(x1) - f(x0)) / (x1 - x0)
    }
}

impl Amp {
    pub fn new(rate: f32) -> Self {
        let b = Biquad::new(Coeffs::UNITY);
        Self {
            rate: rate as f64,
            tone: [[b; 3]; 2],
            speaker: [[b; 5]; 2],
            half: Half::default(),
            last: [[0.0; 2]; 2],
            block: [0.0; 2],
            seen: None,
        }
    }

    fn prepare(&mut self, s: &Setting) {
        if self.seen == Some(*s) {
            return;
        }
        self.seen = Some(*s);
        let r = self.rate;
        let b = &BOXES[s.cabinet.min(BOXES.len() - 1)];
        let tone = [
            Coeffs::low_shelf(160.0, s.bass as f64, r),
            Coeffs::peak(650.0, s.middle as f64, 0.7, r),
            Coeffs::high_shelf(2600.0, s.treble as f64, r),
        ];
        let far = s.distance as f64;
        let speaker = [
            Coeffs::highpass(b.low.0 * (1.0 + 0.25 * far), b.low.1, r),
            Coeffs::peak(b.chest.0, b.chest.1, b.chest.2, r),
            Coeffs::peak(b.edge.0, b.edge.1 * (1.0 - 0.6 * far), b.edge.2, r),
            Coeffs::lowpass((b.top.0 * (1.0 - 0.35 * far)).min(r * 0.45), b.top.1, r),
            Coeffs::high_shelf(6000.0, if s.cabinet == 0 { 0.0 } else { -4.0 * far }, r),
        ];
        for side in 0..2 {
            for (f, c) in self.tone[side].iter_mut().zip(tone) {
                f.c = c;
            }
            for (f, c) in self.speaker[side].iter_mut().zip(speaker) {
                f.c = c;
            }
        }
    }

    /// Two valve stages between the tone controls and the speaker.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], s: &Setting) {
        self.prepare(s);
        let push = db(-6.0 + 48.0 * s.gain * s.gain + 6.0 * s.gain);
        let second = 1.0 + 1.6 * s.gain;
        // Loud amps stay about as loud as quiet ones.
        let back = db(BOXES[s.cabinet.min(7)].level) * push.powf(-0.70) * 2f32.powf(-0.30) / second.powf(0.65);
        let dc = wright_dsp::corner(12.0, self.rate as f32);
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let mut x = [*a, *b];
            for k in 0..2 {
                x[k] = self.tone[k].iter_mut().fold(x[k] as f64, |y, f| f.tick(y)) as f32 * push;
            }
            let fast = self.half.up(x[0], x[1]);
            let fast = fast.map(|p| {
                let mut p = [p.0, p.1];
                for k in 0..2 {
                    let y = valve(self.last[k][0], p[k]);
                    self.last[k][0] = p[k];
                    let y = -y * second;
                    let z = valve(self.last[k][1], y);
                    self.last[k][1] = y;
                    p[k] = -z;
                }
                (p[0], p[1])
            });
            let y = self.half.down(fast[0], fast[1]);
            let mut y = [y.0, y.1];
            for k in 0..2 {
                self.block[k] += (y[k] - self.block[k]) * dc;
                y[k] = self.speaker[k].iter_mut().fold((y[k] - self.block[k]) as f64, |y, f| f.tick(y)) as f32 * back;
            }
            (*a, *b) = (y[0], y[1]);
        }
        self.half.settle();
        for f in self.tone.iter_mut().flatten().chain(self.speaker.iter_mut().flatten()) {
            f.settle();
        }
    }

    pub fn clear(&mut self) {
        let rate = self.rate;
        *self = Self::new(rate as f32);
    }
}
