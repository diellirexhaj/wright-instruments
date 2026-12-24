//! Distortion pedals for the upper half of a bass. The clipping runs at eight times the usual rate,
//! the filters around it, which add no overtones, at the rate of the host.

use super::knee::Knee;
use wright_dsp::clip::{Rectifier, SoftClip};
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::oversample::Oversampler;
use wright_dsp::{db_to_gain, one_pole_coeff};

pub const KINDS: &[&str] = &["Tube", "Overdrive", "Distortion", "Modern", "Fuzz", "Octave fuzz", "Splutter", "Folded"];

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Dirt {
    /// 0 to 1.
    pub drive: f32,
    pub tone: f32,
    /// Treble and bass in front of the clipping: -1 cuts, 1 raises.
    pub attack: f32,
    pub grunt: f32,
}

/// What makes one pedal different from another: corners in front, middle hump in dB and its place,
/// most gain in dB, corner behind, level.
struct Voice {
    low: f64,
    hump: (f64, f64),
    gain: (f64, f64),
    high: f64,
    level: f64,
}

const VOICES: [Voice; 8] = [
    Voice { low: 40.0, hump: (500.0, 2.0), gain: (4.0, 40.0), high: 9000.0, level: 0.62 },
    Voice { low: 180.0, hump: (720.0, 6.0), gain: (6.0, 44.0), high: 6500.0, level: 0.72 },
    Voice { low: 90.0, hump: (900.0, 3.0), gain: (12.0, 52.0), high: 7500.0, level: 0.55 },
    Voice { low: 140.0, hump: (1600.0, 5.0), gain: (10.0, 50.0), high: 8500.0, level: 0.55 },
    Voice { low: 35.0, hump: (350.0, 3.0), gain: (24.0, 66.0), high: 5500.0, level: 0.42 },
    Voice { low: 80.0, hump: (600.0, 3.0), gain: (20.0, 54.0), high: 7000.0, level: 0.48 },
    Voice { low: 60.0, hump: (800.0, 4.0), gain: (24.0, 60.0), high: 6000.0, level: 0.42 },
    Voice { low: 60.0, hump: (500.0, 0.0), gain: (4.0, 30.0), high: 8000.0, level: 0.62 },
];

/// What clips.
struct Circuit {
    kind: usize,
    soft: [SoftClip; 2],
    hard: Knee,
    up: Rectifier,
    gain: f64,
    want: f64,
    shift: f64,
    env: f64,
    quick: f64,
    slow: f64,
}

pub struct Pedal {
    over: Oversampler,
    b: Circuit,
    rate: f64,
    set: Dirt,
    /// Low cut, hump, grunt, attack.
    front: [Biquad; 4],
    /// Without the constant part, two gentle treble cuts, tone.
    behind: [Biquad; 5],
}

impl Pedal {
    pub fn new(rate: f32) -> Self {
        let over = Oversampler::new(rate as f64, wright_core::SLICE);
        let r = rate as f64 * over.factor() as f64;
        let flat = Biquad::new(Coeffs::UNITY);
        let b = Circuit {
            kind: 0,
            soft: Default::default(),
            hard: Knee::default(),
            up: Rectifier::default(),
            gain: 1.0,
            want: 1.0,
            shift: 0.0,
            env: 0.0,
            quick: one_pole_coeff(0.002, r),
            slow: one_pole_coeff(0.05, r),
        };
        let mut all = Self { over, b, rate: rate as f64, set: Dirt::default(), front: [flat; 4], behind: [flat; 5] };
        all.turn();
        all.b.gain = all.b.want;
        all
    }

    pub fn latency(&self) -> usize {
        self.over.latency()
    }

    pub fn process(&mut self, x: &mut [f64], kind: usize, set: &Dirt) {
        let kind = kind.min(KINDS.len() - 1);
        if kind != self.b.kind || *set != self.set {
            self.b.kind = kind;
            self.set = *set;
            self.turn();
        }
        for f in &mut self.front {
            f.process(x);
            f.settle();
        }
        let b = &mut self.b;
        self.over.process(x, |fast| b.run(fast));
        for f in &mut self.behind {
            f.process(x);
            f.settle();
        }
    }

    fn turn(&mut self) {
        let (v, s, r) = (&VOICES[self.b.kind], self.set, self.rate);
        let t = 2.0 * s.tone as f64 - 1.0;
        let front = [
            Coeffs::highpass1(v.low, r),
            Coeffs::peak(v.hump.0, v.hump.1, 0.6, r),
            Coeffs::low_shelf(220.0, 9.0 * s.grunt as f64, r),
            Coeffs::high_shelf(1800.0, 9.0 * s.attack as f64, r),
        ];
        let behind = [
            Coeffs::highpass1(12.0, r),
            Coeffs::lowpass1(v.high, r),
            Coeffs::lowpass1((v.high * 1.6).min(r * 0.4), r),
            Coeffs::high_shelf(1500.0, 11.0 * t, r),
            Coeffs::low_shelf(400.0, -3.0 * t, r),
        ];
        for (f, c) in self.front.iter_mut().zip(front).chain(self.behind.iter_mut().zip(behind)) {
            f.c = c;
        }
        self.b.want = db_to_gain(v.gain.0 + (v.gain.1 - v.gain.0) * s.drive as f64);
    }
}

impl Circuit {
    fn run(&mut self, buf: &mut [f64]) {
        let level = VOICES[self.kind].level;
        let step = (self.want - self.gain) / buf.len() as f64;
        for x in buf {
            self.gain += step;
            let v = *x * self.gain;
            let y = match self.kind {
                // One lopsided stage into another.
                0 => {
                    let over = (v - 0.9).max(0.0);
                    let to = 0.2 * over / (1.0 + 0.25 * over);
                    self.shift += (to - self.shift) * if to > self.shift { self.quick } else { self.slow };
                    let a = self.soft[0].tick(v - self.shift, 0.9, 1.3);
                    self.soft[1].tick(-1.6 * a, 1.0, 1.0)
                }
                // Diodes in the feedback: some of the clean sound always comes through.
                1 => self.soft[0].tick(v, 0.55, 0.65) + 0.06 * v.clamp(-4.0, 4.0),
                2 => self.hard.tick(v, 0.8, 0.8, 0.25),
                3 => {
                    let a = self.soft[0].tick(v, 1.2, 0.9);
                    self.hard.tick(2.2 * a, 0.85, 0.85, 0.4)
                }
                // The working point runs away while the note is loud, which makes it squash and bloom.
                4 => {
                    let a = self.soft[0].tick(v * 0.35, 1.0, 0.5);
                    let to = 0.35 * a.abs();
                    self.shift += (to - self.shift) * if to > self.shift { self.quick } else { self.slow };
                    self.soft[1].tick(5.0 * (a - 0.6 * self.shift), 1.0, 0.8)
                }
                // Both halves of the wave folded to one side. The note is levelled first, because a
                // square wave folded that way would be silence.
                5 => {
                    let e = v.abs();
                    self.env += (e - self.env) * if e > self.env { self.quick } else { self.slow };
                    let m = self.env / (0.6 + self.env);
                    let a = v / (0.6 + self.env);
                    let b = self.up.tick(a) - 0.64 * m;
                    self.hard.tick(1.6 * a + 5.0 * m * b, 0.9, 0.9, 0.4)
                }
                // A starved transistor: quiet sounds do not get through.
                6 => {
                    let e = v.abs();
                    self.env += (e - self.env) * if e > self.env { self.quick } else { self.slow };
                    let open = (self.env * 0.5 - 0.15).clamp(0.0, 1.0);
                    let a = self.hard.tick(v - 0.5 * self.env.min(3.0) * 0.4, 1.0, 0.55, 0.1);
                    a * open.sqrt()
                }
                _ => {
                    // Waves that go too far come back.
                    let w = 0.6 * v;
                    self.soft[0].tick((w * std::f64::consts::FRAC_PI_2).sin() + 0.15 * w.clamp(-3.0, 3.0), 1.2, 1.2)
                }
            };
            *x = level * y;
        }
        self.gain = self.want;
        self.shift = wright_dsp::flush(self.shift);
        self.env = wright_dsp::flush(self.env);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::spectrum::tone_level;

    /// Level of a tone and of everything that was not in it, in dB.
    fn dirt(kind: usize, drive: f32, level: f64) -> (f64, f64) {
        let rate = 48_000.0;
        let mut p = Pedal::new(rate as f32);
        let mut x: Vec<f64> = (0..48_000).map(|i| level * (std::f64::consts::TAU * 400.0 * i as f64 / rate).sin()).collect();
        for c in x.chunks_mut(32) {
            p.process(c, kind, &Dirt { drive, tone: 0.5, ..Dirt::default() });
        }
        let x = &x[16_000..];
        let sum: f64 = x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64;
        let main = tone_level(x, 400.0, rate);
        let rest = (sum - 0.5 * 10f64.powf(main / 10.0)).max(1e-12);
        (10.0 * sum.log10(), 10.0 * rest.log10() - 10.0 * sum.log10())
    }

    #[test]
    fn more_drive_is_more_dirt_at_about_the_same_level() {
        for (k, name) in KINDS.iter().enumerate() {
            let (low, high) = (dirt(k, 0.1, 0.2), dirt(k, 0.8, 0.2));
            println!("{name:12} level {:6.1} -> {:6.1} dB, rest {:6.1} -> {:6.1} dB", low.0, high.0, low.1, high.1);
            assert!(high.1 > low.1 - 1.5 && high.1 > -22.0, "{name}: {low:?} {high:?}");
            assert!(high.0 < 0.0 && high.0 > -20.0, "{name}: {high:?}");
        }
    }
}
