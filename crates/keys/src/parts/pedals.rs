//! Boxes for the floor, each for two channels.

use super::half::Half;
use wright_dsp::delay::Line;
use wright_dsp::env::Follower;
use wright_dsp::osc::sine;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, corner, glide, mix, soft};

/// How many samples share one position of a slow movement.
const STEP: usize = 8;

/// Fades a pedal in and out, so that stepping on it does not click.
#[derive(Clone, Copy, Default)]
pub struct Fade(f32);

impl Fade {
    #[inline]
    pub fn step(&mut self, on: bool) -> f32 {
        let to = on as u8 as f32;
        self.0 += (to - self.0) * 0.12;
        if (self.0 - to).abs() < 0.002 {
            self.0 = to;
        }
        self.0
    }
}

pub const WAHS: &[&str] = &["Touch, up", "Touch, down", "Slow wave", "By foot", "Notch"];

#[derive(Default)]
pub struct Wah {
    fade: Fade,
    filter: [Svf; 2],
    env: Follower,
    phase: f32,
    place: f32,
}

impl Wah {
    /// `depth` is how far it opens, or where the foot stands. Returns the place of the filter.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], on: bool, kind: usize, depth: f32, peak: f32, speed: f32, rate: f32) -> f32 {
        let wet = self.fade.step(on);
        if wet == 0.0 {
            return self.place;
        }
        let (up, down) = (glide(0.006, rate), glide(0.12, rate));
        for (a, b) in l.chunks_mut(STEP).zip(r.chunks_mut(STEP)) {
            let n = a.len();
            for k in 0..n {
                self.env.tick(0.5 * (a[k] + b[k]), up, down);
            }
            self.phase = (self.phase + speed * n as f32 / rate).fract();
            let touch = (self.env.0 * 7.0 * depth.max(0.02)).min(1.0).powf(0.7);
            let want = match kind {
                0 => touch,
                1 => 1.0 - touch,
                3 => depth,
                _ => 0.5 + 0.5 * sine(self.phase) * depth,
            };
            self.place += (want - self.place) * 0.25;
            let notch = kind == 4;
            let freq = if notch { 220.0 * 16f32.powf(self.place) } else { 330.0 * 7.2f32.powf(self.place) };
            let q = if notch { 0.5 + 2.0 * (1.0 - peak) } else { 1.5 + 7.5 * peak };
            let t = Tune::q(freq, q, rate);
            for (k, buf) in [&mut *a, &mut *b].into_iter().enumerate() {
                for x in buf {
                    let o = self.filter[k].tick(*x, &t);
                    let y = if notch { *x - o.band } else { o.band * (1.0 + 0.9 * peak) + 0.18 * o.low + 0.05 * *x };
                    *x = mix(*x, y * if notch { 1.1 } else { 1.35 }, wet);
                }
            }
        }
        self.filter.iter_mut().for_each(Svf::settle);
        self.place
    }
}

pub const DIRTS: &[&str] = &["Warm", "Crunch", "Fuzz", "Octave"];

#[derive(Default)]
pub struct Dirt {
    fade: Fade,
    half: Half,
    low: [Pole; 2],
    dc: [Pole; 2],
    tone: [Svf; 2],
}

impl Dirt {
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], on: bool, kind: usize, amount: f32, tone: f32, rate: f32) {
        let wet = self.fade.step(on);
        if wet == 0.0 {
            return;
        }
        let push = 1.5 * 60f32.powf(amount);
        let t = Tune::q(700.0 * 11f32.powf(tone), 0.7, rate);
        // Less bass goes into the curve, as in most such boxes, so that chords stay clear.
        let cut = corner([60.0, 220.0, 40.0, 120.0][kind.min(3)], rate);
        let dc = corner(20.0, rate);
        let bend = |x: f32| match kind {
            0 => soft(x * 0.8 + 0.15) - soft(0.15),
            1 => {
                let y = x.clamp(-1.6, 1.2);
                (y - 0.11 * y * y * y).clamp(-0.95, 0.85)
            }
            2 => soft(x * 3.0 + 0.3).clamp(-0.72, 0.85),
            _ => 1.5 * soft(x * 1.5).abs() - 0.35 + 0.4 * soft(x),
        };
        let back = [0.80, 0.62, 0.55, 0.7][kind.min(3)] / push.powf(0.62) * 1.7;
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let x = [*a, *b];
            let h = [self.low[0].high(x[0], cut) + 0.25 * self.low[0].0, self.low[1].high(x[1], cut) + 0.25 * self.low[1].0];
            let fast = self.half.up(h[0] * push, h[1] * push).map(|p| (bend(p.0), bend(p.1)));
            let y = self.half.down(fast[0], fast[1]);
            for (k, (out, y)) in [(a, y.0), (b, y.1)].into_iter().enumerate() {
                let y = self.tone[k].tick(self.dc[k].high(y, dc), &t).low * back;
                *out = mix(x[k], y, wet);
            }
        }
        self.half.settle();
        self.tone.iter_mut().for_each(Svf::settle);
    }
}

pub const STAGES: &[&str] = &["Four stages", "Six stages", "Ten stages", "Lamp and eyes"];

#[derive(Default)]
pub struct Phaser {
    fade: Fade,
    s: [[f32; 10]; 2],
    back: [f32; 2],
    phase: f32,
    lamp: f32,
}

impl Phaser {
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], on: bool, kind: usize, speed: f32, depth: f32, feedback: f32, rate: f32) {
        let wet = self.fade.step(on);
        if wet == 0.0 {
            return;
        }
        let stages = [4, 6, 10, 4][kind.min(3)];
        for (a, b) in l.chunks_mut(STEP).zip(r.chunks_mut(STEP)) {
            let n = a.len();
            self.phase = (self.phase + speed * n as f32 / rate).fract();
            for (k, buf) in [&mut *a, &mut *b].into_iter().enumerate() {
                let p = self.phase + if k == 0 { 0.0 } else { 0.12 };
                let mut c = [0f32; 10];
                let coefficient = |f: f32| {
                    let t = (std::f32::consts::PI * (f / rate).min(0.45)).tan();
                    (t - 1.0) / (t + 1.0)
                };
                if kind == 3 {
                    // A bulb between four light-dependent resistors: it glows up faster than it
                    // cools down, and every resistor sits at another capacitor.
                    let glow = 0.5 + 0.5 * sine(p);
                    if k == 0 {
                        self.lamp +=
                            (glow - self.lamp) * if glow > self.lamp { 0.02 } else { 0.007 } * (48_000.0 / rate) * n as f32 / 8.0 * 2.0;
                    }
                    let glow = if k == 0 { self.lamp } else { 0.8 * self.lamp + 0.2 * glow };
                    let r = 7f32.powf((glow - 0.35) * 1.6 * depth);
                    for (c, f) in c.iter_mut().zip([95.0, 460.0, 2700.0, 640.0]) {
                        *c = coefficient(f * r);
                    }
                } else {
                    let sweep = 0.5 + 0.5 * wright_dsp::osc::slow(1, p);
                    c = [coefficient(260.0 * 14f32.powf(0.45 + (sweep - 0.45) * depth)); 10];
                }
                for x in buf {
                    let mut y = soft(*x + self.back[k] * feedback * 0.86);
                    for (s, c) in self.s[k][..stages].iter_mut().zip(&c) {
                        let o = c * y + *s;
                        *s = y - c * o;
                        y = o;
                    }
                    self.back[k] = if y.abs() < 1e-15 { 0.0 } else { y };
                    *x = mix(*x, 0.62 * (*x + y), wet);
                }
            }
        }
        for s in self.s.iter_mut().flatten() {
            if s.abs() < 1e-15 {
                *s = 0.0;
            }
        }
    }
}

pub const WAVERS: &[&str] = &["Chorus", "Vibrato", "Flanger", "Double"];

/// Everything that is made of one short, moving delay.
pub struct Waver {
    fade: Fade,
    lines: [Line; 2],
    phase: f32,
}

impl Waver {
    pub fn new(rate: f32) -> Self {
        Self { fade: Fade::default(), lines: [Line::new((0.05 * rate) as usize), Line::new((0.05 * rate) as usize)], phase: 0.0 }
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], on: bool, kind: usize, speed: f32, depth: f32, share: f32, rate: f32) {
        let wet = self.fade.step(on);
        if wet == 0.0 {
            return;
        }
        let ms = rate / 1000.0;
        let step = speed / rate;
        let (base, swing, back) = [(7.5, 3.6, 0.0), (5.0, 2.6, 0.0), (0.7, 4.2, 0.62), (19.0, 1.2, 0.0)][kind.min(3)];
        // The same bend at every speed: slow waves may go further.
        let swing = swing * depth / (1.0 + speed * if kind == 2 { 0.1 } else { 0.5 });
        let share = if kind == 1 { 1.0 } else { 0.72 * share };
        let dry = if kind == 1 { 0.0 } else { 1.0 - 0.3 * share };
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            self.phase += step;
            self.phase -= self.phase.floor();
            for (k, x) in [(0, a), (1, b)] {
                let w = 0.5 + 0.5 * sine(self.phase + if k == 0 || kind == 1 { 0.0 } else { 0.25 });
                let y = self.lines[k].curve((base + 2.0 * swing * w) * ms);
                self.lines[k].push(*x + soft(y * back));
                *x = mix(*x, *x * dry + y * share, wet);
            }
        }
    }
}
