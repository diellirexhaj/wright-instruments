//! The sound that is made to speak: a small synthesizer with up to seven saws and pulses for every
//! key.

use wright_core::SLICE;
use wright_dsp::osc::{pulse, saw, sine};
use wright_dsp::{Pole, Rng, glide, hz, pan};

const NOTES: usize = 10;
pub const MANY: usize = 7;

pub struct Patch {
    pub saw: f32,
    pub pulse: f32,
    pub width: f32,
    pub sub: f32,
    pub noise: f32,
    pub unison: usize,
    /// Cents between the outermost of a group.
    pub detune: f32,
    pub spread: f32,
    pub attack: f32,
    pub release: f32,
    pub glide: f32,
    pub bend: f32,
    pub vibrato: f32,
    pub speed: f32,
}

#[derive(Clone, Copy)]
struct Note {
    key: i32,
    held: bool,
    age: u32,
    goal: f32,
    pitch: f32,
    vel: f32,
    level: f32,
    phase: [f32; MANY],
    sub: f32,
}

pub struct Synth {
    rate: f32,
    notes: [Note; NOTES],
    count: u32,
    last: f32,
    rng: Rng,
    hiss: Pole,
    sway: f32,
}

impl Synth {
    pub fn new(rate: f32) -> Self {
        let mut rng = Rng::new(4711);
        let notes = std::array::from_fn(|_| Note {
            key: -1,
            held: false,
            age: 0,
            goal: 0.0,
            pitch: 0.0,
            vel: 1.0,
            level: 0.0,
            phase: std::array::from_fn(|_| rng.unit()),
            sub: 0.0,
        });
        Self { rate, notes, count: 0, last: 0.0, rng, hiss: Pole(0.0), sway: 0.0 }
    }

    /// The keys that shall sound now. What sounds and is not among them fades out.
    pub fn hold(&mut self, keys: &[(i32, f32)], sliding: bool) {
        for n in &mut self.notes {
            if n.held && !keys.iter().any(|k| k.0 == n.key) {
                n.held = false;
            }
        }
        for (key, vel) in keys {
            if self.notes.iter().any(|n| n.held && n.key == *key) {
                continue;
            }
            self.count += 1;
            // The same key again, or one that slides over from a note that just ended, or the
            // quietest.
            let slide = sliding
                .then(|| {
                    self.notes.iter().position(|n| !n.held && n.age != self.count && n.level > 0.02 && !keys.iter().any(|k| k.0 == n.key))
                })
                .flatten();
            let at = self.notes.iter().position(|n| n.key == *key && n.level > 0.0).or(slide).unwrap_or_else(|| {
                let worth = |n: &Note| n.level + if n.held { 10.0 } else { 0.0 };
                (0..NOTES).min_by(|a, b| worth(&self.notes[*a]).total_cmp(&worth(&self.notes[*b]))).unwrap_or(0)
            });
            let n = &mut self.notes[at];
            if n.level < 0.02 {
                n.pitch = if sliding && self.last > 0.0 { self.last } else { *key as f32 };
            }
            (n.key, n.held, n.age, n.goal, n.vel) = (*key, true, self.count, *key as f32, *vel);
            self.last = *key as f32;
        }
    }

    pub fn silence(&mut self) {
        for n in &mut self.notes {
            (n.held, n.level) = (false, 0.0);
        }
    }

    pub fn run(&mut self, p: &Patch, left: &mut [f32], right: &mut [f32]) {
        let len = left.len().min(SLICE);
        let seconds = len as f32 / self.rate;
        self.sway += p.speed * seconds;
        self.sway -= self.sway.floor();
        let sway = p.bend + p.vibrato / 100.0 * sine(self.sway);
        let many = p.unison.clamp(1, MANY);
        let share = 0.32 / (many as f32).sqrt();
        let (up, down) = (glide(p.attack * 0.35, self.rate), glide(p.release * 0.3, self.rate));
        let slide = glide(p.glide * 0.35, 1.0 / seconds.max(1e-6));
        for n in &mut self.notes {
            if !n.held && n.level < 1e-4 {
                n.level = 0.0;
                continue;
            }
            n.pitch += (n.goal - n.pitch) * slide;
            let (mut a, mut b) = ([0f32; SLICE], [0f32; SLICE]);
            for k in 0..many {
                let place = if many == 1 { 0.0 } else { 2.0 * k as f32 / (many - 1) as f32 - 1.0 };
                // Not evenly apart, or the group would beat in time.
                let off = place * (1.0 + 0.13 * (k as f32 * 2.7).sin()) * p.detune * 0.005;
                let dt = (hz(n.pitch + sway + off) / self.rate).min(0.45);
                let (gl, gr) = pan(place * p.spread * if k % 2 == 0 { 1.0 } else { -1.0 });
                let mut t = n.phase[k];
                for i in 0..len {
                    t += dt;
                    if t >= 1.0 {
                        t -= 1.0;
                    }
                    let mut x = 0.0;
                    if p.saw > 0.0 {
                        x += p.saw * saw(t, dt);
                    }
                    if p.pulse > 0.0 {
                        x += p.pulse * pulse(t, dt, p.width);
                    }
                    a[i] += x * gl;
                    b[i] += x * gr;
                }
                n.phase[k] = t;
            }
            let dt = (hz(n.pitch + sway - 12.0) / self.rate).min(0.45);
            let goal = if n.held { 1.0 } else { 0.0 };
            let k = if n.held { up } else { down };
            let vel = 0.4 + 0.6 * n.vel;
            for i in 0..len {
                n.level += (goal - n.level) * k;
                let mut deep = 0.0;
                if p.sub > 0.0 {
                    n.sub += dt;
                    if n.sub >= 1.0 {
                        n.sub -= 1.0;
                    }
                    deep = p.sub * 1.4 * pulse(n.sub, dt, 0.5);
                }
                let g = n.level * vel;
                left[i] += (a[i] * share + deep * 0.32) * g;
                right[i] += (b[i] * share + deep * 0.32) * g;
            }
        }
        if p.noise > 0.0 {
            let loud: f32 = self.notes.iter().map(|n| n.level).sum::<f32>().min(1.0) * p.noise * 0.3;
            for i in 0..len {
                let x = self.rng.both();
                let y = self.hiss.high(self.rng.both() * 0.5, 0.2);
                left[i] += (x + y) * loud;
                right[i] += (x - y) * loud;
            }
        }
    }
}
