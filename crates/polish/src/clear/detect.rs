//! What sticks out of a spectrum, and how much to turn it down.

use super::level_of;
use crate::spectral::Reach;
use wright_dsp::{glide, mix, span};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub hard: bool,
    pub depth: f32,
    pub sharp: f32,
    pub select: f32,
    pub attack: f32,
    pub release: f32,
    pub max: f32,
    /// Sharpness, attack and release, more for the highs (positive) or for the lows.
    pub tilt: [f32; 3],
    pub link: f32,
    pub focus: f32,
    pub steer: bool,
    pub hop: usize,
}

pub struct Detector {
    rate: f32,
    bins: usize,
    /// Place of each bin: -1 at 100 Hz and below, 1 at 10 kHz and above.
    place: Vec<f32>,
    /// Tilt that makes music look level.
    pink: Vec<f32>,
    /// Smoothed power of both channels.
    calm: [Vec<f32>; 2],
    /// Level in dB, for the window.
    pub level: [Vec<f32>; 2],
    /// How much each bin is turned down, in dB.
    pub cut: [Vec<f32>; 2],
    curve: [Vec<f32>; 2],
    curve_for: [f32; 48],
    narrow: Reach,
    wide: Reach,
    peaks: Reach,
    skirt: Reach,
    narrow_for: [f32; 2],
    times_for: [f32; 5],
    attack: Vec<f32>,
    release: Vec<f32>,
    sums: Vec<f64>,
    line: Vec<u32>,
    a: Vec<f32>,
    b: Vec<f32>,
    c: Vec<f32>,
}

impl Detector {
    pub fn new(size: usize, rate: f32) -> Self {
        let bins = size / 2 + 1;
        let hz = |k: usize| k.max(1) as f32 * rate / size as f32;
        let zero = || vec![0f32; bins];
        let (mut wide, mut peaks) = (Reach::default(), Reach::default());
        wide.set(bins, |_| 1.3);
        // Wide enough to join the harmonics of a voice, so that a note is not taken for a
        // resonance, but never more than a third of an octave.
        peaks.set(bins, |k| ((hz(k) + 240.0) / hz(k)).log2().min(0.33));
        Self {
            rate,
            bins,
            place: (0..bins).map(|k| (hz(k) / 1000.0).log10().clamp(-1.0, 1.0)).collect(),
            pink: (0..bins).map(|k| 4.5 * (hz(k).clamp(40.0, 16_000.0) / 1000.0).log2()).collect(),
            calm: [zero(), zero()],
            level: [vec![-120.0; bins], vec![-120.0; bins]],
            cut: [zero(), zero()],
            curve: [zero(), zero()],
            curve_for: [f32::NAN; 48],
            narrow: Reach::room(bins),
            wide,
            peaks,
            skirt: Reach::room(bins),
            narrow_for: [f32::NAN; 2],
            times_for: [f32::NAN; 5],
            attack: zero(),
            release: zero(),
            sums: vec![0.0; bins + 1],
            line: vec![0; bins],
            a: zero(),
            b: zero(),
            c: zero(),
        }
    }

    fn prepare(&mut self, s: &Settings, get: &impl Fn(usize) -> f32) {
        let first = super::point(0, 0);
        let mut now = [0f32; 48];
        for (k, x) in now.iter_mut().enumerate() {
            *x = get(first + k);
        }
        if now != self.curve_for {
            self.curve_for = now;
            let read = |i: usize| now[i - first];
            for c in 0..2 {
                for k in 0..self.bins {
                    self.curve[c][k] = super::curve(&read, c, k as f32 * self.rate / (2 * (self.bins - 1)) as f32);
                }
            }
        }
        let sharp = [s.sharp, s.tilt[0]];
        if sharp != self.narrow_for {
            self.narrow_for = sharp;
            let place = &self.place;
            let width = |k: usize| 0.36 * 0.045f32.powf((sharp[0] + 0.5 * sharp[1] * place[k]).clamp(0.0, 1.0));
            self.narrow.set(self.bins, width);
            self.skirt.set(self.bins, |k| width(k) * 0.8);
        }
        let times = [s.attack, s.release, s.tilt[1], s.tilt[2], s.hop as f32];
        if times != self.times_for {
            self.times_for = times;
            let per_second = self.rate / s.hop as f32;
            for k in 0..self.bins {
                // Low notes need longer anyway, or the gain would follow their waves.
                let slow = |tilt: f32| 4f32.powf(-0.5 * self.place[k] + tilt * self.place[k]);
                self.attack[k] = glide(s.attack * slow(s.tilt[1]), per_second);
                self.release[k] = glide(s.release * slow(s.tilt[2]), per_second);
            }
        }
    }

    pub fn look(&mut self, power: &[Vec<f32>; 4], gain: &mut [Vec<f32>; 2], s: &Settings, get: impl Fn(usize) -> f32) {
        self.prepare(s, &get);
        let from = if s.steer { 2 } else { 0 };
        // Steady sounds are judged calmly, which leaves noise alone. Hard mode answers at once.
        let calm = if s.hard { 1.0 } else { glide(0.004 + 0.022 * s.sharp, self.rate / s.hop as f32) };
        for k in 0..self.bins {
            let (p, q) = (power[from][k], power[from + 1][k]);
            let both = 0.5 * (p + q);
            for (c, x) in [p, q].into_iter().enumerate() {
                let x = mix(x, both, s.link);
                self.calm[c][k] += (x - self.calm[c][k]) * calm;
            }
        }
        for c in 0..2 {
            if c == 1 && s.link >= 1.0 && self.curve[0] == self.curve[1] {
                let (a, b) = self.level.split_at_mut(1);
                b[0].copy_from_slice(&a[0]);
                let (a, b) = self.cut.split_at_mut(1);
                b[0].copy_from_slice(&a[0]);
                break;
            }
            self.channel(c, s);
        }
        for c in 0..2 {
            let share = if c == 0 { (1.0 - s.focus).min(1.0) } else { (1.0 + s.focus).min(1.0) };
            for (g, cut) in gain[c].iter_mut().zip(&self.cut[c]) {
                *g = if *cut < 0.002 { 1.0 } else { (-0.115_129_25 * cut * share).exp() };
            }
        }
    }

    fn channel(&mut self, c: usize, s: &Settings) {
        let bins = self.bins;
        // What the ear hears together: power within a narrow part of an octave.
        self.narrow.mean(&self.calm[c], &mut self.sums, &mut self.a);
        let mut top = -200f32;
        for k in 0..bins {
            let flat = level_of(self.a[k]);
            self.level[c][k] = flat;
            self.b[k] = flat + self.pink[k];
            top = top.max(self.b[k]);
        }
        let slope;
        if s.hard {
            // A fixed threshold, which sinks as the knob is turned up.
            slope = 0.35 + 0.65 * s.depth;
            let line = -10.0 - 40.0 * s.depth;
            self.c.fill(line);
        } else {
            slope = 1.3 * s.depth;
            for x in &mut self.b {
                *x = x.max(top - 66.0);
            }
            self.peaks.max(&self.b, &mut self.line, &mut self.a);
            self.wide.mean(&self.a, &mut self.sums, &mut self.c);
        }
        let margin = if s.hard { 10.0 * (s.select - 0.5) } else { 11.0 * s.select - 4.0 };
        let knee = 3.0;
        for k in 0..bins {
            let over = self.b[k] - self.c[k] - margin + self.curve[c][k];
            let over = if over <= -knee {
                0.0
            } else if over >= knee {
                over
            } else {
                (over + knee).powi(2) / (4.0 * knee)
            };
            let audible = span(self.level[c][k], -96.0, -80.0, 0.0, 1.0);
            self.a[k] = (over * slope * audible).min(s.max);
        }
        if s.depth <= 0.0 {
            self.a.fill(0.0);
        }
        // Rounds the notch, but keeps its depth.
        self.skirt.max(&self.a, &mut self.line, &mut self.b);
        self.skirt.mean(&self.b, &mut self.sums, &mut self.a);
        for k in 0..bins {
            let cut = &mut self.cut[c][k];
            let want = self.a[k];
            *cut += (want - *cut) * if want > *cut { self.attack[k] } else { self.release[k] };
        }
    }
}
