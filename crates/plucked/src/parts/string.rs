//! A plucked string: a wave that runs from the bridge to the finger and back. On every round it
//! loses a little, more in the treble, and high partials run ahead of low ones because the string
//! is stiff. Two such waves, one for each direction in which a string can swing, give the slow
//! beating and the two-stage decay of a real one.

use std::f32::consts::{PI, TAU};
use wright_dsp::Rng;
use wright_dsp::store::Later;

/// How a string is built and stretched.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub freq: f32,
    /// Seconds until the lowest partials have lost 60 dB, and the same at 4 kHz.
    pub low: f32,
    pub high: f32,
    /// Partial `n` lies at `n * sqrt(1 + stiff * n * n)`.
    pub stiff: f32,
    /// Difference between the two directions in cents, and how much longer the second one rings.
    pub apart: f32,
    pub longer: f32,
}

/// How the string is let go.
#[derive(Clone, Copy, Debug)]
pub struct Pluck {
    pub level: f32,
    /// Distance from the bridge as a share of the string.
    pub place: f32,
    /// Seconds that finger or pick need to slip off: short is bright.
    pub edge: f32,
    /// 0 plucks across the top, 1 towards it.
    pub angle: f32,
    /// Scratch of the pick or of the skin.
    pub noise: f32,
    /// How much of the old movement the pick stops before it lets go.
    pub stop: f32,
}

/// Where the string is heard.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ears {
    /// Force on the bridge, for bodies and piezo pickups.
    pub bridge: f32,
    /// Magnetic pickups: distance from the bridge as a share of the open string, and level.
    pub coils: [(f32, f32); 4],
    /// How much a coil bends the wave, because the string comes nearer and goes away.
    pub bark: f32,
}

const STAGES: usize = 4;
const TAPS: usize = 6;

#[derive(Clone)]
struct Wave {
    line: Vec<f32>,
    mask: usize,
    at: usize,
    /// Place in the line that is read, in samples, and where it is going.
    len: f32,
    goal: f32,
    step: f32,
    whole: usize,
    taps: [f32; TAPS],
    gain: f32,
    pole: f32,
    last: f32,
    lag: [f32; STAGES],
    /// Slow part of the swing, which a flat bridge follows.
    soft: f32,
}

/// Weights for a place between the third and the fourth of six samples.
#[inline]
fn between(f: f32) -> [f32; TAPS] {
    let (a, b, c, d, e, g) = (f + 2.0, f + 1.0, f, f - 1.0, f - 2.0, f - 3.0);
    let (ab, cd, eg) = (a * b, c * d, e * g);
    [-b * cd * eg / 120.0, a * cd * eg / 24.0, -ab * d * eg / 12.0, ab * c * eg / 12.0, -ab * cd * g / 24.0, ab * cd * e / 120.0]
}

impl Wave {
    fn new(samples: usize) -> Self {
        let size = samples.next_power_of_two();
        Self {
            line: vec![0.0; size],
            mask: size - 1,
            at: 0,
            len: 100.0,
            goal: 100.0,
            step: 0.0,
            whole: 100,
            taps: between(0.0),
            gain: 0.99,
            pole: 0.1,
            last: 0.0,
            lag: [0.0; STAGES],
            soft: 0.0,
        }
    }

    fn aim(&mut self) {
        self.whole = self.len as usize;
        self.taps = between(self.len - self.whole as f32);
    }

    #[inline]
    fn read(&self) -> f32 {
        let mut y = 0.0;
        for (k, t) in self.taps.iter().enumerate() {
            y += t * self.line[(self.at + 2).wrapping_sub(self.whole + k) & self.mask];
        }
        y
    }

    /// Goes on in a line of another length and leaves the old one in its place.
    fn move_to(&mut self, new: &mut Vec<f32>) {
        let size = self.line.len().min(new.len());
        for back in 0..size {
            let to = new.len() - 1 - back;
            new[to] = self.line[self.at.wrapping_sub(back) & self.mask];
        }
        std::mem::swap(&mut self.line, new);
        self.mask = self.line.len() - 1;
        self.at = self.mask;
        self.len = self.len.min(self.mask as f32 - 8.0);
        self.aim();
    }

    /// What was written `d` samples ago.
    #[inline]
    fn ago(&self, d: f32) -> f32 {
        let n = d as usize;
        let f = d - n as f32;
        let (a, b) = (self.line[self.at.wrapping_sub(n) & self.mask], self.line[self.at.wrapping_sub(n + 1) & self.mask]);
        a + (b - a) * f
    }

    #[inline]
    fn write(&mut self, x: f32) {
        self.at = (self.at + 1) & self.mask;
        self.line[self.at] = if x.abs() < 1e-15 { 0.0 } else { x };
    }
}

/// Delay of an all-pass of first order at an angular frequency, in samples.
fn lag_of(c: f32, w: f32) -> f32 {
    let (s, k) = w.sin_cos();
    // Phase of (c + z) / (1 + c z) with z = exp(-iw).
    ((-s).atan2(c + k) - (-c * s).atan2(1.0 + c * k)).rem_euclid(TAU).mul_add(-1.0, TAU) / w
}

fn lag_of_pole(p: f32, w: f32) -> f32 {
    let (s, k) = w.sin_cos();
    (p * s).atan2(1.0 - p * k) / w
}

/// For so many questions in a row a shorter line has to be enough before the string gets one.
const CALM: u32 = 8000;

/// Samples of memory for a pitch, with some room for a bend.
fn room_for(rate: f32, freq: f32) -> usize {
    ((rate / freq.max(8.0) * 1.1) as usize + 24).next_power_of_two().max(256)
}

pub struct Strand {
    rate: f32,
    waves: [Wave; 2],
    /// Lines of another length on their way here, or the old ones on their way back.
    lines: Later<[Vec<f32>; 2]>,
    back: bool,
    calm: u32,
    pub set: Set,
    /// All-pass that makes the string stiff.
    c: f32,
    stages: usize,
    pluck: Pluck,
    /// Samples since the pluck, and how long it lasts.
    t: f32,
    period: f32,
    choke: f32,
    choke_left: u32,
    rng: Rng,
    scratch: f32,
    /// The string hits the frets when it swings further than this. Zero switches it off.
    pub frets: f32,
    /// A flat bridge that the string lies on while it swings: 0 to 1.
    pub buzz: f32,
    /// How fast the flat bridge follows the swing, and how many samples that takes.
    follow: f32,
    behind: f32,
    pub level: f32,
}

impl Strand {
    /// `lowest` is the lowest frequency it has room for at first, see [`Self::room`].
    pub fn new(rate: f32, lowest: f32, seed: u32) -> Self {
        let room = room_for(rate, lowest);
        let pluck = Pluck { level: 0.0, place: 0.2, edge: 0.0002, angle: 0.5, noise: 0.0, stop: 0.0 };
        Self {
            rate,
            waves: [Wave::new(room), Wave::new(room)],
            lines: Later::new(|size| [vec![0.0; size], vec![0.0; size]]),
            back: false,
            calm: 0,
            set: Set { freq: 0.0, low: 3.0, high: 0.5, stiff: 0.0, apart: 0.0, longer: 1.0 },
            c: 0.0,
            stages: 0,
            pluck,
            t: f32::MAX,
            period: 100.0,
            choke: 1.0,
            choke_left: 0,
            rng: Rng::new(seed * 77 + 5),
            scratch: 0.0,
            frets: 0.0,
            buzz: 0.0,
            follow: 1.0 - (-TAU * 1800.0 / rate).exp(),
            behind: (-TAU * 1800.0 / rate).exp() / (1.0 - (-TAU * 1800.0 / rate).exp()),
            level: 0.0,
        }
    }

    /// Makes room for this pitch, once in every slice for the lowest one that may come. Says
    /// whether it is there; where nobody waits for the sound it always is.
    pub fn room(&mut self, freq: f32) -> bool {
        let (size, have) = (room_for(self.rate, freq), self.waves[0].line.len());
        if self.back {
            self.lines.leave();
            self.back = self.lines.get().is_some();
        }
        self.calm = if size < have { self.calm + 1 } else { 0 };
        if size == have || (size < have && self.calm < CALM) {
            if !self.back {
                self.lines.rest();
            }
            return true;
        }
        if !self.back
            && let Some(new) = self.lines.need(size)
        {
            self.waves.iter_mut().zip(new).for_each(|(w, line)| w.move_to(line));
            self.lines.leave();
            self.back = self.lines.get().is_some();
        }
        self.waves[0].line.len() >= size
    }

    /// Builds the string anew for a note. The wave on it stays.
    pub fn tune(&mut self, set: &Set) {
        self.room(set.freq);
        self.set = *set;
        self.loss(set.low, set.high);
        self.stiffen();
        for w in 0..2 {
            let d = self.length(w, set.freq);
            self.waves[w].len = d;
            self.waves[w].goal = d;
            self.waves[w].step = 0.0;
            self.waves[w].aim();
        }
        self.period = self.rate / set.freq;
    }

    /// Changes how fast it fades, for palms, fingers and dampers. The pitch stays.
    pub fn damp(&mut self, low: f32, high: f32) {
        if self.set.freq > 0.0 && (low != self.set.low || high != self.set.high) {
            self.set.low = low;
            self.set.high = high;
            self.loss(low, high);
            for w in 0..2 {
                let d = self.length(w, self.set.freq);
                self.waves[w].goal = d;
                self.waves[w].len = d;
                self.waves[w].step = 0.0;
                self.waves[w].aim();
            }
        }
    }

    /// Glides to a new pitch within `samples`.
    pub fn pitch(&mut self, freq: f32, samples: f32) {
        if (freq - self.set.freq).abs() < freq * 1e-6 {
            return;
        }
        self.room(freq);
        self.set.freq = freq;
        for w in 0..2 {
            let goal = self.length(w, freq);
            let wave = &mut self.waves[w];
            wave.goal = goal;
            wave.step = (goal - wave.len) / samples.max(1.0);
        }
    }

    fn loss(&mut self, low: f32, high: f32) {
        let f0 = self.set.freq;
        let top = 4000f32.max(f0 * 2.5).min(self.rate * 0.3);
        for (k, w) in self.waves.iter_mut().enumerate() {
            let more = if k == 1 { self.set.longer } else { 1.0 };
            let (s0, s4) = (6.907_755 / (low * more).max(0.003), 6.907_755 / (high * (0.5 + 0.5 * more)).max(0.001));
            // Loss per second grows with the square of the frequency.
            let at = |f: f32| s0 + (s4 - s0).max(s0 * 0.02) * (f / 4000.0).powi(2);
            let (w0, w1) = (TAU * f0 / self.rate, TAU * top / self.rate);
            let r = (-2.0 * (at(top) - at(f0)) / f0).exp().clamp(1e-6, 0.999_999);
            let q = w0.cos() - r * w1.cos();
            let u = 1.0 - r;
            let p = ((q - (q * q - u * u).max(0.0).sqrt()) / u).clamp(0.0, 0.97);
            let bend = (1.0 + p * p - 2.0 * p * w0.cos()).sqrt() / (1.0 - p);
            w.pole = p;
            w.gain = ((-at(f0) / f0).exp() * bend).min(0.999_995) * (1.0 - p);
        }
    }

    /// Finds the all-pass that puts a high partial where a stiff string has it.
    fn stiffen(&mut self) {
        let (f0, b) = (self.set.freq, self.set.stiff);
        let n = self.rate / f0;
        self.stages = if b <= 0.0 {
            0
        } else if n > 300.0 {
            4
        } else if n > 90.0 {
            2
        } else if n > 34.0 {
            1
        } else {
            0
        };
        self.c = 0.0;
        if self.stages == 0 {
            return;
        }
        // Exact around the twelfth partial of a low string: up to there the ear hears best how
        // stiff it is.
        let k = (2400.0 / f0).clamp(4.0, 12.0).floor();
        let real = k * f0 * ((1.0 + b * k * k) / (1.0 + b)).sqrt();
        if real > self.rate * 0.4 {
            return;
        }
        let (w0, w1) = (TAU * f0 / self.rate, TAU * real / self.rate);
        let p = self.waves[0].pole;
        let m = self.stages as f32;
        // How far the wave has turned at the partial, against the whole number of turns it needs.
        let wrong = |c: f32| {
            let rest = n - m * lag_of(c, w0) - lag_of_pole(p, w0);
            (rest + m * lag_of(c, w1) + lag_of_pole(p, w1)) * w1 - k * TAU
        };
        let most = (0.5 * n / m).max(1.2);
        let (mut low, mut high) = ((1.0 - most) / (1.0 + most), 0.0);
        if wrong(low) > 0.0 {
            self.c = low;
            return;
        }
        for _ in 0..16 {
            let c = 0.5 * (low + high);
            if wrong(c) > 0.0 { high = c } else { low = c }
        }
        self.c = 0.5 * (low + high);
    }

    /// Place to read for a pitch, once everything else that delays the wave is taken off.
    fn length(&self, w: usize, freq: f32) -> f32 {
        let f = freq * (self.set.apart * if w == 0 { -0.5 } else { 0.5 } / 1200.0).exp2();
        let a = TAU * f / self.rate;
        let stiff = if self.stages > 0 { self.stages as f32 * lag_of(self.c, a) } else { 0.0 };
        (self.rate / f - stiff - lag_of_pole(self.waves[w].pole, a) - 1.0).clamp(3.0, (self.waves[w].mask - 8) as f32)
    }

    /// `late` is how many samples from now the string is let go.
    pub fn pluck(&mut self, p: &Pluck, late: f32) {
        self.pluck = *p;
        let place = p.place.clamp(0.02, 0.5);
        self.pluck.place = place;
        // Close to the bridge the string is hard to move; players make up for half of it.
        self.pluck.level = p.level * (0.42 / (place * (1.0 - place)).sqrt()).sqrt();
        self.t = -late.max(0.0);
        self.period = self.rate / self.set.freq;
        let n = (0.0025 * self.rate) as u32;
        self.choke_left = n;
        self.choke = (1.0 - p.stop.clamp(0.0, 0.999)).powf(1.0 / (n as f32 / self.period).max(1.0));
        self.level = self.level.max(p.level.abs() * 0.5);
    }

    pub fn silence(&mut self) {
        for w in &mut self.waves {
            w.line.fill(0.0);
            w.last = 0.0;
            w.lag = [0.0; STAGES];
        }
        self.t = f32::MAX;
        self.level = 0.0;
    }

    pub fn is_quiet(&self) -> bool {
        self.level < 1e-5 && self.t > self.period * 1.5
    }

    /// Shape of the string at the moment it is let go, as the bridge feels it during one round.
    #[inline]
    fn push(&mut self) -> f32 {
        let p = &self.pluck;
        // The pick cannot be faster than the sound is sampled. On a string of a few samples the
        // two limits cross, which `clamp` answers by stopping the whole program.
        let edge = (p.edge * self.rate).min(self.period * 0.45).max(1.5);
        if self.t > self.period + edge + 1.0 {
            return 0.0;
        }
        let ramp = |t: f32| {
            let x = (t / edge).clamp(0.0, 1.0);
            x * x * x * (x * (x * 6.0 - 15.0) + 10.0)
        };
        let b = p.place;
        let shape = (1.0 - b) * ramp(self.t) - ramp(self.t - b * self.period) + b * ramp(self.t - self.period);
        let hiss = if p.noise > 0.0 && self.t >= 0.0 {
            let x = self.rng.both() * (-self.t / (0.0016 * self.rate)).exp();
            let y = x - self.scratch;
            self.scratch = x;
            y * p.noise
        } else {
            0.0
        };
        self.t += 1.0;
        (shape + hiss) * p.level
    }

    /// Adds the force on the bridge to `out` and what the coils hear to `coil`. `shake` is what
    /// comes in through the bridge.
    pub fn process(&mut self, shake: Option<&[f32]>, ears: &Ears, out: &mut [f32], coil: &mut [f32]) {
        if self.set.freq <= 0.0 || (shake.is_none() && self.is_quiet()) {
            self.level = 0.0;
            return;
        }
        let share = [(self.pluck.angle.clamp(0.0, 1.0) * PI * 0.5).sin(), (self.pluck.angle.clamp(0.0, 1.0) * PI * 0.5).cos()];
        let full = self.rate / self.set.freq;
        let (c, stages) = (self.c, self.stages);
        let mut peak = 0f32;
        let magnets = ears.coils.iter().any(|c| c.1 != 0.0);
        for (i, (o, m)) in out.iter_mut().zip(coil).enumerate() {
            let push = if self.t < f32::MAX { self.push() } else { 0.0 };
            let outside = shake.map_or(0.0, |s| s[i]);
            let choke = if self.choke_left > 0 {
                self.choke_left -= 1;
                self.choke
            } else {
                1.0
            };
            let (mut heard, mut felt) = (0.0, 0.0);
            for (k, w) in self.waves.iter_mut().enumerate() {
                if w.step != 0.0 {
                    w.len += w.step;
                    if (w.goal - w.len) * w.step <= 0.0 {
                        w.len = w.goal;
                        w.step = 0.0;
                    }
                    w.aim();
                }
                let mut x = if self.buzz > 0.0 {
                    // Where the string touches the flat bridge it is shorter, so crests run ahead of
                    // valleys and the wave gets steeper: that is the buzz. The slow part of the swing
                    // decides how far the string is wrapped around the bridge, at every sample rate.
                    w.soft += (w.ago((w.len - self.behind).max(1.0)) - w.soft) * self.follow;
                    let d = (w.len - (w.soft * self.buzz * 3.0).clamp(-1.0, 1.0) * 0.012 * w.len).max(3.0);
                    let n = d as usize;
                    let t = between(d - n as f32);
                    let mut y = 0.0;
                    for (j, t) in t.iter().enumerate() {
                        y += t * w.line[(w.at + 2).wrapping_sub(n + j) & w.mask];
                    }
                    y
                } else {
                    w.read()
                };
                for s in w.lag.iter_mut().take(stages) {
                    let y = c * x + *s;
                    *s = x - c * y;
                    x = y;
                }
                w.last = x * w.gain + w.pole * w.last;
                let mut y = w.last * choke;
                if self.frets > 0.0 && k == 0 {
                    // A fret stops one side of the swing.
                    let over = y - self.frets;
                    if over > 0.0 {
                        y = self.frets + over / (1.0 + 3.0 * over / self.frets);
                    }
                }
                y += push * share[k] + outside;
                w.write(y);
                let part = if k == 0 { 1.0 } else { 0.55 };
                heard += part * y;
                if magnets {
                    for (place, gain) in ears.coils {
                        if gain != 0.0 {
                            felt += part * gain * (y - w.ago((place * full).min(w.mask as f32 - 4.0)));
                        }
                    }
                }
            }
            *o += heard * ears.bridge;
            *m += felt + ears.bark * felt * felt;
            peak = peak.max(heard.abs());
        }
        for w in &mut self.waves {
            if !w.last.is_finite() || w.last.abs() > 50.0 {
                w.line.fill(0.0);
                w.last = 0.0;
                w.lag = [0.0; STAGES];
            }
        }
        self.level = self.level * 0.9 + 0.1 * peak;
    }

    /// Shape of the string for the picture: `n` points from the bridge to the nut.
    pub fn swing(&self) -> f32 {
        self.level
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(set: Set, seconds: f32) -> (Vec<f64>, f32) {
        let rate = 48_000.0;
        let mut s = Strand::new(rate, 30.0, 1);
        s.tune(&set);
        s.pluck(&Pluck { level: 0.5, place: 0.13, edge: 0.0001, angle: 1.0, noise: 0.0, stop: 0.0 }, 0.0);
        let mut out = vec![0f32; (seconds * rate) as usize];
        for b in out.chunks_mut(32) {
            let n = b.len();
            s.process(None, &Ears { bridge: 1.0, ..Ears::default() }, b, &mut [0.0; 32][..n]);
        }
        (out.iter().map(|x| *x as f64).collect(), rate)
    }

    fn near(x: &[f64], f: f32, rate: f32) -> f32 {
        let mut best = (f, -200.0);
        let mut width = f * 0.02;
        while width > f * 1e-5 {
            let mid = best.0;
            for k in -6..=6 {
                let g = mid + width * k as f32 / 6.0;
                let l = wright_dsp::spectrum::tone_level(x, g as f64, rate as f64);
                if l > best.1 {
                    best = (g, l);
                }
            }
            width *= 0.4;
        }
        best.0
    }

    #[test]
    fn it_is_in_tune_and_as_stiff_as_asked() {
        for (f, b) in [(41.2, 1.2e-4), (82.4, 6e-5), (196.0, 5e-5), (329.6, 3e-5), (880.0, 6e-5), (1318.5, 0.0)] {
            let (x, rate) = ring(Set { freq: f, low: 6.0, high: 2.0, stiff: b, apart: 0.0, longer: 1.0 }, 1.0);
            let cents = 1200.0 * (near(&x, f, rate) / f).log2();
            assert!(cents.abs() < 0.8, "{f}: {cents} cents off");
            for n in [5.0f32, 10.0] {
                let want = n * f * ((1.0 + b * n * n) / (1.0 + b)).sqrt();
                if want < 5000.0 {
                    let off = 1200.0 * (near(&x, want, rate) / want).log2();
                    assert!(off.abs() < 9.0, "{f}, partial {n}: {off} cents off");
                }
            }
        }
    }

    #[test]
    fn it_fades_as_asked() {
        for (f, low, high) in [(82.4, 6.0, 1.0), (330.0, 3.0, 0.5), (110.0, 0.3, 0.08)] {
            let (x, rate) = ring(Set { freq: f, low, high, stiff: 0.0, apart: 0.0, longer: 1.0 }, 1.6);
            let n = 4800;
            let gap = (low * 0.2).clamp(0.05, 0.8);
            let level = |t: f32| {
                let a = (t * rate) as usize;
                wright_dsp::spectrum::tone_level(&x[a..a + n], f as f64, rate as f64)
            };
            let t60 = 60.0 * gap / (level(0.05) - level(0.05 + gap)) as f32;
            assert!((t60 / low - 1.0).abs() < 0.2, "{f}: {t60} instead of {low}");
        }
    }

    #[test]
    fn a_buzzing_string_gets_brighter_and_still_dies() {
        let rate = 48_000.0;
        let run = |buzz: f32| {
            let mut s = Strand::new(rate, 30.0, 1);
            s.tune(&Set { freq: 138.6, low: 5.0, high: 1.6, stiff: 1e-5, apart: 0.3, longer: 1.3 });
            s.buzz = buzz;
            s.pluck(&Pluck { level: 0.5, place: 0.1, edge: 0.0008, angle: 0.8, noise: 0.0, stop: 0.0 }, 0.0);
            let mut out = vec![0f32; 48_000 * 6];
            for b in out.chunks_mut(32) {
                let n = b.len();
                s.process(None, &Ears { bridge: 1.0, ..Ears::default() }, b, &mut [0.0; 32][..n]);
            }
            let part = |a: usize| -> Vec<f64> { out[a..a + 8192].iter().map(|x| *x as f64).collect() };
            let high = |a: usize| {
                (20..40).map(|n| 10f64.powf(wright_dsp::spectrum::tone_level(&part(a), 138.6 * n as f64, rate as f64) / 20.0)).sum::<f64>()
            };
            let end = out[48_000 * 5..].iter().fold(0f32, |a, x| a.max(x.abs()));
            (high(9600), end, out.iter().fold(0f32, |a, x| a.max(x.abs())))
        };
        let (plain, buzzing) = (run(0.0), run(1.0));
        println!("{plain:?} {buzzing:?}");
        assert!(buzzing.0 > 4.0 * plain.0, "{plain:?} {buzzing:?}");
        assert!(buzzing.1 < 0.05 && buzzing.2 < 2.0, "{buzzing:?}");
    }
}
