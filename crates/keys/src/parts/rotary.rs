//! A speaker that turns: a horn above and a drum below, in a wooden box, with two microphones in
//! front of it. The way from the mouth of the horn to each microphone is calculated for every
//! sample; the changing pitch, loudness and colour all come from that.

use std::f32::consts::TAU;
use wright_dsp::delay::Line;
use wright_dsp::dynamics::Split;
use wright_dsp::osc::sine;
use wright_dsp::{Pole, corner, mix};

/// How a box is built: mouth of the horn and radius of the drum in metres, where the two share
/// the sound, the rough edge of the horn (Hz, strength), how much the slats let through of the
/// back of the sound, and how dull the drum is.
struct Built {
    horn: f32,
    drum: f32,
    share: f32,
    edge: (f32, f32),
    back: f32,
    dull: f32,
}

pub const KINDS: &[&str] = &["Tall box", "Low box", "Open slats", "Wide horn", "Small, one rotor", "Two steel horns"];
const BUILT: [Built; 6] = [
    Built { horn: 0.19, drum: 0.10, share: 800.0, edge: (1500.0, 0.55), back: 0.55, dull: 520.0 },
    Built { horn: 0.17, drum: 0.09, share: 900.0, edge: (1250.0, 0.75), back: 0.70, dull: 430.0 },
    Built { horn: 0.19, drum: 0.11, share: 760.0, edge: (2100.0, 0.40), back: 0.16, dull: 800.0 },
    Built { horn: 0.25, drum: 0.14, share: 620.0, edge: (980.0, 0.65), back: 0.40, dull: 460.0 },
    Built { horn: 0.11, drum: 0.13, share: 2600.0, edge: (3200.0, 0.20), back: 0.60, dull: 1100.0 },
    Built { horn: 0.21, drum: 0.05, share: 360.0, edge: (2700.0, 0.95), back: 0.30, dull: 300.0 },
];

#[derive(Clone, Copy)]
pub struct Spin {
    /// One of [`KINDS`].
    pub kind: usize,
    /// 0 stands still, 1 slow, 2 fast.
    pub speed: usize,
    /// Turns per second: horn slow and fast, drum slow and fast.
    pub turns: [f32; 4],
    /// 1 takes as long as the real motors.
    pub inertia: f32,
    /// Metres between the box and the microphones.
    pub distance: f32,
    /// Angle between them in degrees.
    pub angle: f32,
    /// -1 only the drum, 1 only the horn.
    pub balance: f32,
    /// Share of the sound that comes back from the walls of the box.
    pub wood: f32,
    /// Stereo spread, 0 is one point.
    pub width: f32,
}

#[derive(Default, Clone, Copy)]
struct Ear {
    horn: Pole,
    back: Pole,
    drum: Pole,
}

pub struct Rotary {
    rate: f32,
    kind: usize,
    split: Split,
    horn: Line,
    drum: Line,
    pub angles: [f32; 2],
    pub speeds: [f32; 2],
    ears: [Ear; 2],
    bump: [wright_dsp::svf::Svf; 1],
}

const SOUND: f32 = 343.0;

impl Rotary {
    pub fn new(rate: f32) -> Self {
        let line = || Line::new((0.03 * rate) as usize);
        Self {
            rate,
            kind: 0,
            split: Split::new(800.0, rate),
            horn: line(),
            drum: line(),
            angles: [0.0, 0.3],
            speeds: [0.8, 0.7],
            ears: [Ear::default(); 2],
            bump: Default::default(),
        }
    }

    pub fn clear(&mut self) {
        self.horn.clear();
        self.drum.clear();
        self.ears = [Ear::default(); 2];
        self.split = Split::new(BUILT[self.kind].share, self.rate);
    }

    /// Starts with the speed it would have after a while.
    pub fn settle(&mut self, s: &Spin) {
        self.speeds = [0, 1].map(|k| match s.speed {
            0 => 0.0,
            v => s.turns[2 * k + v - 1],
        });
    }

    /// Takes one channel and gives two.
    pub fn process(&mut self, input: &[f32], l: &mut [f32], r: &mut [f32], s: &Spin) {
        let rate = self.rate;
        for k in 0..2 {
            let want = match s.speed {
                0 => 0.0,
                v => s.turns[2 * k + v - 1],
            };
            // The horn is light, the drum is not. Both slow down later than they speed up.
            let faster = want > self.speeds[k];
            let time = [[0.55, 0.32], [1.5, 1.7]][k][faster as usize] * s.inertia.max(0.02);
            let gap = want - self.speeds[k];
            let most = s.turns[2 * k + 1] / (time * 2.6);
            let step = (gap / time).clamp(-most, most) * input.len() as f32 / rate;
            self.speeds[k] += if step.abs() > gap.abs() { gap } else { step };
            if want == 0.0 && self.speeds[k] < 0.02 {
                self.speeds[k] = 0.0;
            }
        }
        let kind = s.kind.min(BUILT.len() - 1);
        if kind != self.kind {
            self.kind = kind;
            self.split.tune(BUILT[kind].share, rate);
        }
        let built = &BUILT[kind];
        let half = s.angle.to_radians() * 0.5 / TAU;
        let far = s.distance.max(0.12) + 0.28;
        let (top, low) = ((1.0 + s.balance).min(1.0), (1.0 - s.balance).min(1.0));
        let per = rate / SOUND;
        let (horn_r, drum_r) = (built.horn, built.drum);
        let closest = (far - horn_r) * per - 2.0;
        // The horn has a rough edge, in most boxes between one and two kilohertz.
        let edge = wright_dsp::svf::Tune::q(built.edge.0, 1.1, rate);
        let slow = corner(1500.0, rate);
        let dull = corner(built.dull, rate);
        for (i, x) in input.iter().enumerate() {
            let (a, b) = self.split.tick(*x);
            let b = b + built.edge.1 * self.bump[0].tick(b, &edge).band;
            self.horn.push(b);
            self.drum.push(a);
            for k in 0..2 {
                self.angles[k] += self.speeds[k] / rate;
                self.angles[k] -= self.angles[k].floor();
            }
            let mut out = [0f32; 2];
            for (m, ear) in self.ears.iter_mut().enumerate() {
                let place = if m == 0 { -half } else { half };
                let face = sine(self.angles[0] - place + 0.25);
                let d = (far * far + horn_r * horn_r - 2.0 * far * horn_r * face).sqrt();
                let y = self.horn.curve(d * per - closest);
                // Towards the microphone the horn is loud and bright, away from it dull.
                let near = 0.5 + 0.5 * face;
                let near = near * near;
                let y1 = ear.horn.low(y, slow);
                let mut h = (y1 + (y - y1) * (0.10 + 0.95 * near)) * (0.42 + 0.58 * near) * far / d;
                // What leaves the other side hits the back of the box first.
                let e = (far * far + 0.16 + 0.8 * far * face).sqrt();
                let z = self.horn.curve((e + 0.42) * per - closest);
                h += s.wood * built.back * ear.back.low(z, slow) * (1.0 - 0.75 * near);
                let turn = sine(-self.angles[1] - place + 0.25);
                let d = (far * far + drum_r * drum_r - 2.0 * far * drum_r * turn).sqrt();
                let y = self.drum.curve(d * per - closest);
                let y1 = ear.drum.low(y, dull);
                let g = 0.5 + 0.5 * turn;
                let w = (y1 * (0.86 + 0.14 * g) + (y - y1) * (0.25 + 0.75 * g)) * 1.05;
                out[m] = h * top + w * low;
            }
            let mid = 0.5 * (out[0] + out[1]);
            l[i] = mix(mid, out[0], s.width);
            r[i] = mix(mid, out[1], s.width);
        }
        self.bump[0].settle();
    }
}
