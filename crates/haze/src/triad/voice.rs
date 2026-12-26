//! The soft sound that Triadwright has of its own, so that it can be heard without another plugin.

use wright_core::SLICE;
use wright_dsp::osc::{saw, sine};
use wright_dsp::{Pole, Rng, corner};

pub const SOUNDS: &[&str] = &["Off", "Felt piano", "Soft pad", "Pluck", "Nylon", "Bell", "Organ", "Soft voices", "Electric piano"];

/// How a sound is made: two saws under a filter, and a sine that is bent by another one.
struct Tone {
    saw: f32,
    /// Cents between the saws.
    beat: f32,
    sine: f32,
    /// How many times the pitch bends it, how far, and how fast that ends.
    bend: (f32, f32, f32),
    attack: f32,
    /// Seconds to lose 60 dB at middle C, 0 stays.
    fall: f32,
    release: f32,
    /// Brightness as a factor of the pitch, at first, later, and seconds in between.
    cut: (f32, f32, f32),
    knock: f32,
    level: f32,
}

const TONES: [Tone; 8] = [
    Tone { saw: 0.55, beat: 1.6, sine: 0.6, bend: (1.0, 0.25, 0.25), attack: 0.003, fall: 8.0, release: 0.35, cut: (7.0, 2.2, 0.35), knock: 0.10, level: 1.05 },
    Tone { saw: 0.8, beat: 11.0, sine: 0.25, bend: (1.0, 0.0, 1.0), attack: 0.35, fall: 0.0, release: 1.4, cut: (2.2, 3.6, 1.2), knock: 0.0, level: 0.62 },
    Tone { saw: 1.0, beat: 5.0, sine: 0.2, bend: (1.0, 0.0, 1.0), attack: 0.001, fall: 2.6, release: 0.25, cut: (16.0, 1.6, 0.14), knock: 0.0, level: 0.95 },
    Tone { saw: 0.9, beat: 0.8, sine: 0.5, bend: (2.0, 0.2, 0.03), attack: 0.001, fall: 4.5, release: 0.22, cut: (11.0, 2.0, 0.22), knock: 0.14, level: 0.95 },
    Tone { saw: 0.0, beat: 0.0, sine: 1.0, bend: (3.51, 1.8, 1.4), attack: 0.001, fall: 7.0, release: 1.2, cut: (30.0, 30.0, 1.0), knock: 0.0, level: 0.62 },
    Tone { saw: 0.12, beat: 0.6, sine: 1.0, bend: (2.0, 0.9, 0.0), attack: 0.008, fall: 0.0, release: 0.07, cut: (9.0, 9.0, 1.0), knock: 0.02, level: 0.52 },
    Tone { saw: 0.7, beat: 16.0, sine: 0.35, bend: (1.0, 0.0, 1.0), attack: 0.16, fall: 0.0, release: 0.6, cut: (3.0, 3.8, 0.5), knock: 0.0, level: 0.62 },
    Tone { saw: 0.0, beat: 0.0, sine: 1.0, bend: (1.0, 1.15, 1.1), attack: 0.001, fall: 7.0, release: 0.3, cut: (40.0, 40.0, 1.0), knock: 0.05, level: 0.72 },
];

#[derive(Clone, Default)]
struct Voice {
    on: bool,
    down: bool,
    key: u8,
    hand: u8,
    vel: f32,
    hz: f32,
    phase: [f32; 4],
    t: f32,
    gone: f32,
    gain: f32,
    low: [Pole; 2],
    knock: Pole,
    age: u32,
}

const VOICES: usize = 24;

pub struct Sound {
    voices: Vec<Voice>,
    rng: Rng,
    count: u32,
}

impl Sound {
    pub fn new() -> Self {
        Self { voices: vec![Voice::default(); VOICES], rng: Rng::new(3), count: 0 }
    }

    pub fn on(&mut self, key: u8, hand: u8, vel: f32, hz: f32) {
        self.count += 1;
        let k = self.voices.iter().position(|q| !q.on).unwrap_or_else(|| self.voices.iter().enumerate().min_by_key(|q| (q.1.down, q.1.age)).map_or(0, |q| q.0));
        let phase = std::array::from_fn(|_| self.rng.unit());
        self.voices[k] = Voice { on: true, down: true, key, hand, vel, hz, phase, age: self.count, ..Voice::default() };
    }

    pub fn off(&mut self, key: u8, hand: u8) {
        for q in self.voices.iter_mut().filter(|q| q.on && q.key == key && q.hand == hand) {
            q.down = false;
        }
    }

    pub fn silent(&self) -> bool {
        self.voices.iter().all(|q| !q.on)
    }

    pub fn stop(&mut self) {
        self.voices.iter_mut().for_each(|q| q.on = false);
    }

    /// `bright` in octaves, `tail` as a factor of the time that notes ring on.
    pub fn render(&mut self, kind: usize, bright: f32, tail: f32, bend: f32, rate: f32, l: &mut [f32], r: &mut [f32]) {
        let Some(tone) = kind.checked_sub(1).and_then(|k| TONES.get(k)) else {
            self.stop();
            return;
        };
        let n = l.len();
        let dt = n as f32 / rate;
        let lighter = bright.exp2();
        for q in self.voices.iter_mut().filter(|q| q.on) {
            q.t += dt;
            if !q.down {
                q.gone += dt;
            }
            let hz = q.hz * bend;
            // High notes ring shorter.
            let brief = (hz / 262.0).max(0.1).powf(0.6);
            let up = (q.t / tone.attack.max(dt)).min(1.0);
            let mut goal = tone.level * 0.16 * q.vel * up * up * (3.0 - 2.0 * up);
            if tone.fall > 0.0 {
                goal *= (-6.9 * q.t * brief / tone.fall).exp();
            }
            // Low notes carry less far than their numbers say.
            goal *= (hz / 262.0).powf(-0.18).clamp(0.6, 1.5);
            if !q.down {
                goal *= (-6.9 * q.gone / (tone.release * tail)).exp();
            }
            let from = q.gain;
            q.gain = goal;
            let shine = lighter * (0.45 + 0.75 * q.vel);
            let cut = hz * (tone.cut.1 + (tone.cut.0 - tone.cut.1) * (-3.0 * q.t / tone.cut.2).exp()) * shine;
            let c = corner(cut.clamp(120.0, 0.45 * rate), rate);
            let deep = if tone.bend.2 > 0.0 { tone.bend.1 * (-3.0 * q.t * brief / tone.bend.2).exp() } else { tone.bend.1 } * shine.min(1.6) * (900.0 / hz).min(1.0);
            let step = (hz / rate).min(0.4);
            let apart = (tone.beat / 2400.0).exp2();
            let (a, b) = (step * apart, step / apart);
            let mut buf = [0f32; SLICE];
            for x in buf[..n].iter_mut() {
                q.phase[0] = (q.phase[0] + a).fract();
                q.phase[1] = (q.phase[1] + b).fract();
                q.phase[2] = (q.phase[2] + step).fract();
                q.phase[3] = (q.phase[3] + (step * tone.bend.0).min(0.45)).fract();
                if tone.saw > 0.0 {
                    *x = tone.saw * (saw(q.phase[0], a) + saw(q.phase[1], b));
                }
                *x += tone.sine * 1.6 * sine((q.phase[2] + deep * 0.16 * sine(q.phase[3]) + 1.0).fract());
            }
            if tone.knock > 0.0 && q.t < 0.05 {
                let k = corner(1400.0, rate);
                let a = tone.knock * 6.0 * (-q.t / 0.007).exp();
                for x in buf[..n].iter_mut() {
                    *x += a * q.knock.low(self.rng.both(), k);
                }
            }
            q.low[0].lows(&mut buf[..n], c);
            q.low[1].lows(&mut buf[..n], c);
            let place = ((q.key as f32 - 60.0) / 60.0).clamp(-0.45, 0.45);
            let (gl, gr) = wright_dsp::pan(place);
            for (k, x) in buf[..n].iter().enumerate() {
                let g = from + (goal - from) * (k as f32 + 1.0) / n as f32;
                l[k] += gl * g * x;
                r[k] += gr * g * x;
            }
            if !q.down && goal < 3e-5 || q.t > 0.1 && goal < 1e-5 && tone.fall > 0.0 {
                q.on = false;
            }
        }
    }
}
