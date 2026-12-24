//! Drums that are laid under the hits, calculated and never the same twice.

use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, mix, soft};

const VOICES: usize = 8;
const WAVES: usize = 4;

#[derive(Clone, Copy, Debug)]
struct Voice {
    kind: usize,
    age: u32,
    vel: f32,
    phase: [f32; WAVES],
    step: [f32; WAVES],
    level: [f32; WAVES],
    fall: [f32; WAVES],
    /// How far the pitch starts above, and how fast that goes away.
    bend: f32,
    bend_fall: f32,
    hiss: f32,
    hiss_fall: f32,
    drive: f32,
    band: [Svf; 2],
    tune: [Tune; 2],
    on: bool,
}

impl Voice {
    fn silent(rate: f32) -> Self {
        Self {
            kind: 0,
            age: 0,
            vel: 0.0,
            phase: [0.0; WAVES],
            step: [0.0; WAVES],
            level: [0.0; WAVES],
            fall: [0.0; WAVES],
            bend: 0.0,
            bend_fall: 1.0,
            hiss: 0.0,
            hiss_fall: 0.0,
            drive: 1.0,
            band: Default::default(),
            tune: [Tune::q(1000.0, 0.7, rate); 2],
            on: false,
        }
    }
}

pub struct Drum {
    rate: f32,
    voices: [Voice; VOICES],
    next: usize,
    rng: Rng,
}

impl Drum {
    pub fn new(rate: f32) -> Self {
        Self { rate, voices: [Voice::silent(rate); VOICES], next: 0, rng: Rng::new(77) }
    }

    pub fn strike(&mut self, kind: usize, vel: f32, gain: f32, semis: f32, decay: f32, tone: f32, vary: f32) {
        let rate = self.rate;
        let mut any = |x: f32| 1.0 + x * vary * self.rng.both();
        let pitch = 2f32.powf(semis / 12.0) * any(0.025);
        let long = 5f32.powf(2.0 * decay - 1.0) * any(0.10);
        let fall = |seconds: f32| (-1.0 / (seconds.max(0.0005) * rate)).exp();
        let step = |hz: f32| (hz * pitch / rate).min(0.45);
        let mut v = Voice { kind, vel: vel * any(0.12) * gain, on: true, ..Voice::silent(rate) };
        // Loud hits are brighter.
        let bright = (tone * (0.55 + 0.45 * vel) * any(0.15)).clamp(0.0, 1.0);
        let waves: &[(f32, f32, f32)] = match kind {
            1 => &[(50.0, 1.0, 0.17)],
            2 => &[(186.0, 0.6, 0.075), (332.0, 0.35, 0.05)],
            4 => &[(112.0, 0.9, 0.24), (178.0, 0.25, 0.10)],
            5 => &[(815.0, 0.6, 0.016), (1720.0, 0.5, 0.010), (430.0, 0.3, 0.03)],
            6 => &[(5230.0, 0.10, 0.03), (6910.0, 0.10, 0.04), (8420.0, 0.08, 0.05), (10_370.0, 0.07, 0.04)],
            8 => &[(46.0, 0.9, 0.34)],
            _ => &[],
        };
        for (k, (f, level, seconds)) in waves.iter().enumerate() {
            v.step[k] = step(*f * any(0.01));
            v.level[k] = *level;
            v.fall[k] = fall(seconds * long);
        }
        let (hiss, seconds, low, high) = match kind {
            1 => (0.9 * bright, 0.004, 900.0, 7000.0),
            2 => (0.35 + 0.9 * bright, 0.11 * long, 700.0 + 1500.0 * bright, 5000.0 + 9000.0 * bright),
            3 => (1.5, 0.10 * long, 750.0, 1800.0 + 5000.0 * bright),
            4 => (0.35 * bright, 0.012, 300.0, 4000.0),
            5 => (0.6 * bright, 0.004, 1500.0, 9000.0),
            6 => (0.55, 0.05 * long, 5200.0 + 2500.0 * bright, 17_000.0),
            7 => (1.4, 0.0022 * long, 700.0 + 2500.0 * bright, 3000.0 + 12_000.0 * bright),
            _ => (0.0, 0.01, 1000.0, 4000.0),
        };
        v.hiss = hiss;
        v.hiss_fall = fall(seconds);
        v.tune = [Tune::q((low * pitch).min(rate * 0.4), 0.707, rate), Tune::q((high * pitch).min(rate * 0.45), 0.707, rate)];
        match kind {
            1 => (v.bend, v.bend_fall, v.drive) = (3.6 + 2.0 * bright, fall(0.014), 1.0 + 1.6 * bright),
            2 => (v.bend, v.bend_fall) = (0.5, fall(0.012)),
            4 => (v.bend, v.bend_fall) = (0.55, fall(0.05)),
            _ => {}
        }
        // The oldest one gives way.
        self.voices[self.next] = v;
        self.next = (self.next + 1) % VOICES;
    }

    #[inline]
    pub fn tick(&mut self) -> [f32; 2] {
        let mut out = [0f32; 2];
        for v in self.voices.iter_mut().filter(|v| v.on) {
            let bend = 1.0 + v.bend;
            v.bend *= v.bend_fall;
            let mut body = 0f32;
            let mut loudest = v.hiss;
            for k in 0..WAVES {
                if v.level[k] > 1e-5 {
                    body += v.level[k] * (std::f32::consts::TAU * v.phase[k]).sin();
                    v.phase[k] = (v.phase[k] + v.step[k] * bend).fract();
                    v.level[k] *= v.fall[k];
                    loudest = loudest.max(v.level[k]);
                }
            }
            if v.kind == 8 {
                // A deep tone without a click at the start.
                body *= (v.age as f32 / (0.004 * self.rate)).min(1.0);
            }
            if v.drive > 1.0 {
                body = soft(body * v.drive) / v.drive.sqrt();
            }
            let white = self.rng.both();
            let mut hiss = v.hiss;
            if v.kind == 3 {
                // Several hands, one just after the other.
                let ms = v.age as f32 / self.rate * 1000.0;
                let again = if ms < 22.0 { ms % 10.5 } else { ms - 21.0 };
                hiss *= mix((-again / 2.6).exp(), 1.0, if ms < 22.0 { 0.0 } else { 0.5 });
            } else if v.hiss > 1e-5 {
                v.hiss *= v.hiss_fall;
            }
            if v.kind == 3 && v.age as f32 > 0.022 * self.rate {
                v.hiss *= v.hiss_fall;
            }
            let high = v.band[0].tick(white * hiss, &v.tune[0]).high;
            let noise = v.band[1].tick(high, &v.tune[1]).low;
            let y = (body + noise) * v.vel;
            // A little width for what is noise.
            out[0] += y + 0.12 * noise * v.vel * white;
            out[1] += y - 0.12 * noise * v.vel * white;
            v.age += 1;
            v.on = loudest > 3e-5;
        }
        out
    }
}
