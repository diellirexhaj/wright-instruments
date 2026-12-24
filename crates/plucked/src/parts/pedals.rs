//! Pedals for low strings: octaves below, and a filter that follows the touch.

use wright_dsp::clip::Rectifier;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, corner, mix};

/// Turns every second wave upside down, which halves the frequency, and rounds off the rest.
struct Halver {
    rate: f32,
    first: Svf,
    last: Svf,
    pole: Pole,
    in_tune: Tune,
    out_tune: Tune,
    freq: f32,
    since: f32,
    peak: f32,
    fall: f32,
    armed: bool,
    before: f32,
    sign: f32,
    left: u32,
}

impl Halver {
    fn new(rate: f32) -> Self {
        let mut h = Self {
            rate,
            first: Svf::default(),
            last: Svf::default(),
            pole: Pole::default(),
            in_tune: Tune::q(150.0, 0.7, rate),
            out_tune: Tune::q(80.0, 0.7, rate),
            freq: 90.0,
            since: 0.0,
            peak: 0.0,
            fall: (-1.0 / (0.08 * rate)).exp(),
            armed: false,
            before: 0.0,
            sign: 1.0,
            left: 0,
        };
        h.aim();
        h
    }

    fn aim(&mut self) {
        self.in_tune = Tune::q(self.freq * 1.25, 0.75, self.rate);
        self.out_tune = Tune::q(self.freq * 0.62, 0.75, self.rate);
        self.left = 64;
    }

    #[inline]
    fn tick(&mut self, x: f32) -> f32 {
        if self.left == 0 {
            self.aim();
        }
        self.left -= 1;
        let y = self.first.tick(x, &self.in_tune).low;
        self.peak = (self.peak * self.fall).max(-y);
        self.since += 1.0;
        if y < -0.4 * self.peak && self.peak > 1e-5 {
            self.armed = true;
        }
        if self.armed && self.before <= 0.0 && y > 0.0 {
            self.armed = false;
            self.sign = -self.sign;
            let f = (self.rate / self.since).clamp(22.0, 420.0);
            // A new note takes over at once, a stumble does not.
            let k = if (f / self.freq).log2().abs() < 0.08 { 0.3 } else { 0.55 };
            self.freq += (f - self.freq) * k;
            self.since = 0.0;
        }
        self.before = y;
        let z = self.last.tick(y * self.sign, &self.out_tune).low;
        self.pole.low(z, corner(self.freq * 0.9, self.rate)) * 2.4
    }

    fn settle(&mut self) {
        self.first.settle();
        self.last.settle();
    }
}

/// One octave up, one and two octaves down.
pub struct Octaver {
    one: Halver,
    two: Halver,
    up: Rectifier,
    dc: Pole,
    soft: Svf,
    rate: f32,
}

impl Octaver {
    pub fn new(rate: f32) -> Self {
        Self { one: Halver::new(rate), two: Halver::new(rate), up: Rectifier::default(), dc: Pole::default(), soft: Svf::default(), rate }
    }

    /// Adds the octaves to the dry sound.
    pub fn process(&mut self, x: &mut [f64], dry: f32, down: f32, deep: f32, up: f32) {
        let slow = corner(40.0, self.rate);
        let tune = Tune::q(2600.0, 0.7, self.rate);
        for x in x {
            let i = *x as f32;
            let a = self.one.tick(i);
            let b = if deep > 0.0 { self.two.tick(a) } else { 0.0 };
            let c = if up > 0.0 {
                let r = self.up.tick(self.soft.tick(i, &tune).low as f64) as f32;
                self.dc.high(r, slow)
            } else {
                0.0
            };
            *x = (dry * i + down * a + deep * b + up * 1.4 * c) as f64;
        }
        self.one.settle();
        self.two.settle();
        self.soft.settle();
    }
}

/// A filter that opens when the player plays harder.
pub struct Follower {
    rate: f32,
    filter: Svf,
    level: f32,
    pub place: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Follow {
    /// How little it takes to open it, 0 to 1.
    pub touch: f32,
    /// Where it rests, in Hz, and how far it goes in octaves; negative goes down.
    pub from: f32,
    pub range: f32,
    pub sharp: f32,
    /// Seconds until it is closed again.
    pub back: f32,
    /// 0 is a low-pass, 1 a band-pass.
    pub band: f32,
    pub mix: f32,
}

impl Follower {
    pub fn new(rate: f32) -> Self {
        Self { rate, filter: Svf::default(), level: 0.0, place: 200.0 }
    }

    pub fn process(&mut self, x: &mut [f64], f: &Follow) {
        let (up, down) = (1.0 - (-1.0 / (0.006 * self.rate)).exp(), 1.0 - (-1.0 / (f.back.max(0.01) * self.rate)).exp());
        let gain = 0.8 * 40f32.powf(f.touch);
        for part in x.chunks_mut(8) {
            let mut now = self.level;
            for v in part.iter() {
                let v = v.abs() as f32;
                now += (v - now) * if v > now { up } else { down };
            }
            self.level = now;
            let open = 1.0 - (-gain * now).exp();
            self.place = (f.from * (f.range * open).exp2()).clamp(40.0, self.rate * 0.4);
            let tune = Tune::q(self.place, f.sharp, self.rate);
            let even = 1.0 / f.sharp.max(1.0).sqrt();
            for v in part {
                let o = self.filter.tick(*v as f32, &tune);
                let wet = mix(o.low * even * 1.3, o.band * 1.5, f.band);
                *v = mix(*v as f32, wet, f.mix) as f64;
            }
        }
        self.filter.settle();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::spectrum::tone_level;

    #[test]
    fn the_octaver_halves_the_frequency_twice() {
        let rate = 48_000.0;
        for f in [41.2f64, 65.4, 110.0, 196.0] {
            // A wave as rich as that of a string.
            let x: Vec<f64> = (0..96_000)
                .map(|n| (1..9).map(|h| 0.3 / h as f64 * (std::f64::consts::TAU * f * h as f64 * n as f64 / rate + h as f64).sin()).sum())
                .collect();
            let run = |dry: f32, down: f32, deep: f32, up: f32| {
                let mut o = Octaver::new(rate as f32);
                let mut y = x.clone();
                for b in y.chunks_mut(32) {
                    o.process(b, dry, down, deep, up);
                }
                y[48_000..].to_vec()
            };
            let (one, two, up) = (run(0.0, 1.0, 0.0, 0.0), run(0.0, 0.0, 1.0, 0.0), run(0.0, 0.0, 0.0, 1.0));
            let level = |y: &[f64], k: f64| tone_level(y, f * k, rate);
            println!(
                "{f}: one down {:.1} dB (the note itself {:.1}), two down {:.1} dB (one down {:.1}), up {:.1} dB (itself {:.1})",
                level(&one, 0.5),
                level(&one, 1.0),
                level(&two, 0.25),
                level(&two, 0.5),
                level(&up, 2.0),
                level(&up, 1.0)
            );
            assert!(level(&one, 0.5) > level(&one, 1.0) + 15.0 && level(&one, 0.5) > -22.0);
            assert!(level(&two, 0.25) > level(&two, 0.5) + 10.0);
        }
    }
}
