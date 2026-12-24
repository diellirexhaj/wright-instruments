//! The second kind of vocoder, as in speaking machines: many times a second a small model of the
//! throat is measured, a chain of tubes of different width, and the other sound is sent through it.
//! With few tubes and a loudspeaker before them it becomes a talk box.

use crate::pitch::dot;
use wright_dsp::{glide, mix};

/// Most tubes in the throat.
pub const TUBES: usize = 56;
/// Tubes that are enough to take the other sound's own colour away.
const PLAIN: usize = 16;
const RING: usize = 1 << 13;
const LONG: usize = 6144;

/// Measures sounds: reflections between the tubes, and how loud what drives them is.
struct Probe {
    ring: Vec<f32>,
    at: usize,
    piece: Vec<f32>,
    window: Vec<f32>,
}

impl Probe {
    fn new(length: usize) -> Self {
        let length = length.min(LONG);
        // Rises slowly and falls fast, so that it speaks about a moment that is not long ago.
        let top = 0.7 * length as f32;
        let window = (0..length)
            .map(|i| {
                let i = i as f32 + 0.5;
                let part = if i < top { i / top } else { (length as f32 - i) / (length as f32 - top) };
                0.5 - 0.5 * (std::f32::consts::PI * part).cos()
            })
            .collect();
        Self { ring: vec![0.0; RING], at: 0, piece: vec![0.0; length], window }
    }

    #[inline]
    fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & (RING - 1);
        self.ring[self.at] = x;
    }

    /// `speed` reads the sound faster, which moves the throat up. `sharp` below 1 widens the
    /// resonances. Gives the loudness of the drive, that of the sound itself, and that of the sound
    /// with its slope taken back.
    fn measure(&mut self, tubes: usize, speed: f32, sharp: f32, out: &mut [f32; TUBES]) -> (f32, f32, f32) {
        let n = self.piece.len();
        let speed = speed.clamp(0.4, 2.5).min((RING - 8) as f32 / n as f32);
        for i in 0..n {
            let back = (n - 1 - i) as f32 * speed;
            let k = back as usize;
            let part = back - k as f32;
            let at = |b: usize| self.ring[(self.at + RING - b) & (RING - 1)];
            self.piece[i] = mix(at(k), at(k + 1), part) * self.window[i];
        }
        let mut r = [0f32; TUBES + 1];
        for (lag, r) in r.iter_mut().enumerate().take(tubes + 1) {
            *r = dot(&self.piece[lag..], &self.piece);
        }
        // The window keeps 3/8 of the power.
        let power = 0.375 * n as f32;
        let loud = (r[0] / power).max(0.0).sqrt();
        // In a pause the throat keeps its last shape, and only the loudness falls.
        if loud < 3e-4 {
            return (0.0, loud, loud);
        }
        let (mut sum, mut full) = (0f32, 0f32);
        for x in &self.piece {
            full = x + TILT * full;
            sum += full * full;
        }
        let full = (sum / power).sqrt();
        // A little noise and a soft edge keep the model calm between the overtones.
        r[0] *= 1.001;
        for (lag, r) in r.iter_mut().enumerate().skip(1) {
            *r *= (-0.5 * (0.006 * lag as f32).powi(2)).exp();
        }
        let mut a = [0f32; TUBES + 1];
        a[0] = 1.0;
        let mut left = r[0];
        for i in 1..=tubes {
            let mut k = r[i];
            for j in 1..i {
                k += a[j] * r[i - j];
            }
            k = (-k / left).clamp(-0.9995, 0.9995);
            let old = a;
            for j in 1..i {
                a[j] = old[j] + k * old[i - j];
            }
            a[i] = k;
            left *= 1.0 - k * k;
        }
        // Wider resonances, then back to reflections.
        let mut g = 1.0;
        for x in a.iter_mut().skip(1) {
            g *= sharp;
            *x *= g;
        }
        for i in (1..=tubes).rev() {
            let k = a[i].clamp(-0.9995, 0.9995);
            out[i - 1] = k;
            let d = 1.0 / (1.0 - k * k);
            let old = a;
            for j in 1..i {
                a[j] = (old[j] - k * old[i - j]) * d;
            }
        }
        ((left / power).max(0.0).sqrt(), loud, full)
    }
}

pub struct Way {
    pub tubes: usize,
    /// Factor for the size of the throat, above 1 is smaller.
    pub throat: f32,
    /// 0.9 is soft, 1 as measured.
    pub sharp: f32,
    pub attack: f32,
    pub release: f32,
    pub freeze: bool,
    pub clear: f32,
}

pub struct Speech {
    rate: f32,
    hop: usize,
    left: usize,
    voice: Probe,
    other: Probe,
    /// Reflections: measured, and on the way there.
    goal: [f32; TUBES],
    now: [f32; TUBES],
    plain_goal: [f32; TUBES],
    plain: [f32; TUBES],
    /// What has to go into this shape of the throat so that 1 comes out, as a logarithm. A sharp
    /// resonance needs 70 dB less than an open throat, so this moves together with the tubes.
    unit: f32,
    unit_goal: f32,
    /// How much louder the voice is with its slope than without, as a logarithm.
    slope: f32,
    slope_goal: f32,
    unsloped: [f32; 2],
    /// How loud the voice is. Attack and release belong to this alone.
    loud: f32,
    loud_goal: f32,
    /// What is stored in the tubes, left and right together.
    store: [[f32; 2]; TUBES + 1],
    bare: [[f32; 2]; PLAIN],
    before: [[f32; 2]; 2],
    last_voice: f32,
    power: f32,
    quick: f32,
    gain: f32,
    /// Power of the answer lately, the one that it ought to have, and what makes both the same, as
    /// a logarithm.
    due: f32,
    came: f32,
    trim: f32,
    /// Samples for which the voice has spoken since the beginning.
    age: f32,
}

/// Makes the treble louder before measuring, as every voice loses it on the way out.
const TILT: f32 = 0.92;

impl Speech {
    pub fn new(rate: f32) -> Self {
        Self {
            rate,
            hop: (rate * 0.005) as usize,
            left: 0,
            voice: Probe::new((rate * 0.026) as usize),
            other: Probe::new((rate * 0.03) as usize),
            goal: [0.0; TUBES],
            now: [0.0; TUBES],
            plain_goal: [0.0; TUBES],
            plain: [0.0; TUBES],
            unit: 0.0,
            unit_goal: 0.0,
            slope: 0.0,
            slope_goal: 0.0,
            unsloped: [0.0; 2],
            loud: 0.0,
            loud_goal: 0.0,
            store: [[0.0; 2]; TUBES + 1],
            bare: [[0.0; 2]; PLAIN],
            before: [[0.0; 2]; 2],
            last_voice: 0.0,
            power: 0.01,
            quick: 0.0,
            gain: 0.0,
            due: 0.0,
            came: 0.0,
            trim: 0.0,
            age: 0.0,
        }
    }

    /// How strongly a frequency is let through now, for the window.
    pub fn response(&self, freq: f32, tubes: usize) -> f32 {
        let w = std::f32::consts::TAU * freq / self.rate;
        // From the reflections back to the polynomial.
        let mut a = [0f32; TUBES + 1];
        a[0] = 1.0;
        for i in 1..=tubes.min(TUBES) {
            let (k, old) = (self.now[i - 1], a);
            for j in 1..i {
                a[j] = old[j] + k * old[i - j];
            }
            a[i] = k;
        }
        let (mut re, mut im) = (0f32, 0f32);
        for (k, x) in a.iter().enumerate().take(tubes + 1) {
            re += x * (w * k as f32).cos();
            im -= x * (w * k as f32).sin();
        }
        let tilt = 1.0 + TILT * TILT - 2.0 * TILT * w.cos();
        self.loud * self.unit.exp() / ((re * re + im * im) * tilt).sqrt().max(1e-6)
    }

    pub fn run(&mut self, voice: &[f32], other: [&[f32]; 2], w: &Way, out: [&mut [f32]; 2]) {
        let tubes = w.tubes.clamp(4, TUBES);
        let [out_l, out_r] = out;
        let (rise, fall) = (glide(0.02, self.rate), glide(1.2, self.rate));
        let (hear, turn) = (glide(0.04, self.rate), glide(0.08, self.rate));
        // The throat moves as fast as the shorter of both times lets it.
        let shape = glide((w.attack * 0.5).clamp(0.002, 0.2), self.rate);
        let (up, down) = (glide(w.attack.max(0.002), self.rate), glide(w.release.max(0.004), self.rate));
        for t in 0..voice.len() {
            self.voice.push(voice[t] - TILT * self.last_voice);
            self.last_voice = voice[t];
            let mut x = [other[0][t], other[1][t]];
            // The other sound gets the same slope, and its own colour is taken away.
            for c in 0..2 {
                let flat = x[c] - TILT * self.before[0][c];
                self.before[0][c] = x[c];
                x[c] = flat;
            }
            self.other.push(0.5 * (x[0] + x[1]));
            if self.left == 0 {
                self.left = self.hop;
                if !w.freeze {
                    let (drive, loud, full) = self.voice.measure(tubes, w.throat, w.sharp, &mut self.goal);
                    self.loud_goal = loud;
                    if drive > 0.0 {
                        self.unit_goal = (drive / loud).ln();
                        self.slope_goal = (full / loud).ln();
                        if self.loud < 0.03 * loud {
                            // A word begins with its own throat and not with that of the last one.
                            (self.now, self.unit, self.slope) = (self.goal, self.unit_goal, self.slope_goal);
                        }
                    }
                }
                if w.clear > 0.0 {
                    self.other.measure(PLAIN, 1.0, 0.98, &mut self.plain_goal);
                }
                self.gain = 1.0 / (self.power.sqrt() + 2e-4);
            }
            self.left -= 1;
            for k in 0..tubes {
                self.now[k] += (self.goal[k] - self.now[k]) * shape;
            }
            self.unit += (self.unit_goal - self.unit) * shape;
            self.slope += (self.slope_goal - self.slope) * shape;
            if w.clear > 0.0 {
                let mut back = x;
                for k in 0..PLAIN {
                    self.plain[k] += (self.plain_goal[k] - self.plain[k]) * shape;
                    let r = self.plain[k] * w.clear;
                    let b = std::mem::replace(&mut self.bare[k], back);
                    for c in 0..2 {
                        back[c] = r * x[c] + b[c];
                        x[c] += r * b[c];
                    }
                }
            }
            let p = 0.5 * (x[0] * x[0] + x[1] * x[1]);
            // While the other sound pauses its loudness is remembered, or its next note would explode.
            self.quick += (p - self.quick) * rise;
            if p > self.power {
                self.power += (p - self.power) * rise;
            } else if self.quick > 0.003 * self.power {
                self.power += (p - self.power) * fall;
            }
            let d = self.loud_goal - self.loud;
            self.loud += d * if d > 0.0 { up } else { down };
            let g = self.unit.exp() * self.gain;
            let mut y = [x[0] * g, x[1] * g];
            for k in (0..tubes).rev() {
                let r = self.now[k];
                for c in 0..2 {
                    let b = self.store[k][c];
                    y[c] -= r * b;
                    self.store[k + 1][c] = b + r * y[c];
                }
            }
            for c in 0..2 {
                y[c] = if y[c].is_finite() { y[c].clamp(-64.0, 64.0) } else { 0.0 };
                self.store[0][c] = y[c];
            }
            // Which overtones meet which resonance is chance, so the loudness is watched, with the
            // slope that the ear gets. The voice is taken as the tubes have it now and not as it
            // comes in: a comparison with another moment gives bursts after every s.
            for (full, y) in self.unsloped.iter_mut().zip(y) {
                *full = y + TILT * *full;
            }
            let [a, b] = self.unsloped;
            let loud = self.loud * self.loud;
            self.came += (0.5 * (a * a + b * b) * loud - self.came) * hear;
            self.due += ((2.0 * self.slope).exp() * loud - self.due) * hear;
            if self.loud_goal >= 3e-4 && self.came > 1e-9 {
                // The very first word has no past, so it learns faster.
                self.age = (self.age + 1.0).min(self.rate);
                let turn = turn.max(1.0 / (self.age + 0.003 * self.rate));
                self.trim += ((0.5 * (self.due / self.came).ln()).clamp(-1.6, 1.6) - self.trim) * turn;
            }
            let g = self.loud * self.trim.exp();
            for c in 0..2 {
                let z = y[c] * g + TILT * self.before[1][c];
                self.before[1][c] = if z.abs() > 1e-15 { z } else { 0.0 };
            }
            [out_l[t], out_r[t]] = self.before[1];
        }
        if self.store.iter().flatten().chain(self.bare.iter().flatten()).any(|x| !x.is_finite()) {
            self.store = [[0.0; 2]; TUBES + 1];
            self.bare = [[0.0; 2]; PLAIN];
        }
    }
}
