//! The generator: 91 wheels with teeth that turn past magnets, the contacts under the keys that
//! connect them with the drawbars, and the oscillators of the small organs that came later.

use wright_dsp::osc::{blep, sine};
use wright_dsp::{Rng, db};

const LANES: usize = 8;
const GROUPS: usize = 12;
/// Room for the wheels; the last five are not used.
pub const WHEELS: usize = 91;
const ROOM: usize = LANES * GROUPS;
type Eight = [f32; LANES];
type Row = [Eight; GROUPS];

/// Distance of the nine drawbars from the key, in semitones.
pub const FEET: [i32; 9] = [-12, 7, 0, 12, 19, 24, 28, 31, 36];

/// Upper manual, lower manual, pedals and percussion.
pub const BUSES: usize = 4;
/// Samples between two looks at the contacts.
pub const TICK: usize = 8;

/// Teeth of the two gears that drive each of the twelve notes, C first.
const GEARS: [(f32, f32); 12] = [
    (85.0, 104.0),
    (71.0, 82.0),
    (67.0, 73.0),
    (105.0, 108.0),
    (103.0, 100.0),
    (84.0, 77.0),
    (74.0, 64.0),
    (98.0, 80.0),
    (96.0, 74.0),
    (88.0, 64.0),
    (67.0, 46.0),
    (108.0, 70.0),
];

/// Frequency of a wheel at the right speed of the motor, twenty turns per second.
pub fn gear_hz(wheel: usize) -> f32 {
    // The highest wheels would need 256 teeth. They have 192 and turn faster by a third.
    let (note, teeth) = if wheel < 84 { (wheel % 12, 2f32.powi(wheel as i32 / 12 + 1)) } else { (wheel - 84 + 5, 192.0) };
    let (a, b) = GEARS[note];
    20.0 * a / b * teeth
}

/// How the generator is built.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Build {
    /// 0 is the one with wheels, the others are transistor organs.
    pub model: usize,
    pub age: f32,
    pub leak: f32,
    pub gears: bool,
}

/// A contact that is about to close or open.
#[derive(Clone, Copy)]
struct Due {
    wait: u32,
    bus: u8,
    foot: u8,
    wheel: u8,
    by: i8,
}

pub struct Wheels {
    rate: f32,
    x: Row,
    y: Row,
    cos: Row,
    sin: Row,
    /// Share of the first, second and third harmonic in what the coil hears.
    c1: Row,
    c2: Row,
    c3: Row,
    gain: [Row; BUSES],
    target: [Row; BUSES],
    /// How many contacts are closed for a bus, a drawbar and a wheel.
    closed: Box<[[[i8; ROOM]; 9]; BUSES]>,
    due: Vec<Due>,
    level: [f32; ROOM],
    wobble: [f32; ROOM],
    /// Lowest octave of the divided oscillators, and their speed.
    phase: [f64; 12],
    step: [f64; 12],
    build: Build,
    tuned: [f32; 3],
    dirty: bool,
    pub feet: [[f32; 9]; BUSES],
    seen: [[f32; 9]; BUSES],
    time: f32,
}

impl Wheels {
    pub fn new(rate: f32) -> Self {
        let zero = [[0f32; LANES]; GROUPS];
        let mut rng = Rng::new(9);
        let (mut x, mut y) = (zero, zero);
        for (x, y) in x.iter_mut().flatten().zip(y.iter_mut().flatten()) {
            let a = rng.unit();
            (*x, *y) = (sine(a + 0.25), sine(a));
        }
        Self {
            rate,
            x,
            y,
            cos: zero,
            sin: zero,
            c1: zero,
            c2: zero,
            c3: zero,
            gain: [zero; BUSES],
            target: [zero; BUSES],
            closed: Box::new([[[0; ROOM]; 9]; BUSES]),
            due: Vec::with_capacity(4096),
            level: [1.0; ROOM],
            wobble: [0.0; ROOM],
            phase: std::array::from_fn(|k| k as f64 * 0.077),
            step: [0.0; 12],
            build: Build { model: 99, ..Build::default() },
            tuned: [0.0; 3],
            dirty: true,
            feet: [[0.0; 9]; BUSES],
            seen: [[-1.0; 9]; BUSES],
            time: 0.0,
        }
    }

    /// Sets the wheels up, if something has changed. `hz` are the frequencies of all keys.
    pub fn tune(&mut self, hz: &[f32; 128], bend: f32, b: &Build) {
        let now = [hz[69], hz[60] + hz[64] * 3.0, bend];
        if now == self.tuned && *b == self.build {
            return;
        }
        self.tuned = now;
        self.build = *b;
        self.dirty = true;
        let ratio = (bend / 12.0).exp2();
        let wheels = b.model == 0;
        for w in 0..ROOM {
            let (g, k) = (w / LANES, w % LANES);
            let mut f = hz[(w + 24).min(127)] * ratio;
            if wheels && b.gears && w < WHEELS {
                f *= gear_hz(w) / wright_dsp::hz(w as f32 + 24.0);
            }
            let on = (w < WHEELS && f < self.rate * 0.47) as u8 as f32;
            let a = std::f64::consts::TAU * (f / self.rate) as f64;
            self.cos[g][k] = a.cos() as f32;
            self.sin[g][k] = a.sin() as f32;
            let mut rng = Rng::new(w as u32 * 131 + 7);
            let odd = rng.bell();
            // Old capacitors let the top get weak and the wheels uneven.
            let fade = b.age * ((w as f32 - 48.0) / 43.0).max(0.0);
            self.level[w] = on * db(-1.6 * ((w as f32 - 50.0) / 12.0).max(0.0) + b.age * 3.5 * odd - 7.0 * fade);
            let (second, third) = match b.model {
                // The lowest twelve have square teeth, the others are nearly pure.
                0 if w < 12 => (0.02, 0.24),
                0 => (0.004 + 0.02 * b.age * rng.unit(), 0.006 + 0.02 * b.age * rng.unit()),
                1 => (0.0, 0.10),
                2 => (0.12, 0.16),
                _ => (0.03, 0.05),
            };
            // sin 2a = 2 sin a cos a, and sin 3a = 3 sin a - 4 sin³ a
            self.c1[g][k] = 1.0 + 3.0 * third;
            self.c2[g][k] = 2.0 * second;
            self.c3[g][k] = -4.0 * third;
        }
        for (k, s) in self.step.iter_mut().enumerate() {
            *s = (hz[24 + k] * ratio) as f64 / self.rate as f64;
        }
    }

    /// Which wheel a drawbar of a key uses. Manuals repeat an octave where the wheels end.
    pub fn wheel(&self, key: i32, foot: usize, lowest: i32, fold: bool) -> Option<usize> {
        let mut w = key + FEET[foot] - 24;
        if !fold {
            return (0..WHEELS as i32).contains(&w).then_some(w as usize);
        }
        while w < lowest {
            w += 12;
        }
        while w >= WHEELS as i32 {
            w -= 12;
        }
        Some(w as usize)
    }

    /// Closes or opens a contact after some samples.
    pub fn touch(&mut self, bus: usize, foot: usize, wheel: usize, on: bool, wait: u32) {
        if self.due.len() < self.due.capacity() {
            self.due.push(Due { wait, bus: bus as u8, foot: foot as u8, wheel: wheel as u8, by: if on { 1 } else { -1 } });
        }
    }

    pub fn open_all(&mut self) {
        self.due.clear();
        for c in self.closed.iter_mut().flatten().flatten() {
            *c = 0;
        }
        self.dirty = true;
    }

    fn contacts(&mut self, n: u32, rob: f32) {
        let (closed, dirty) = (&mut self.closed, &mut self.dirty);
        self.due.retain_mut(|d| {
            if d.wait >= n {
                d.wait -= n;
                return true;
            }
            let c = &mut closed[d.bus as usize][d.foot as usize][d.wheel as usize];
            *c = (*c + d.by).max(0);
            *dirty = true;
            false
        });
        if !*dirty && self.seen == self.feet {
            return;
        }
        self.dirty = false;
        self.seen = self.feet;
        let mut used = [0f32; ROOM];
        let mut want = [[0f32; ROOM]; BUSES];
        for bus in 0..BUSES {
            for foot in 0..9 {
                let level = self.feet[bus][foot];
                if level <= 0.0 {
                    continue;
                }
                for w in 0..ROOM {
                    let c = self.closed[bus][foot][w] as f32;
                    want[bus][w] += c * level;
                    used[w] += c;
                }
            }
        }
        let leak = self.build.leak;
        for bus in 0..BUSES {
            for w in 0..WHEELS {
                // A wheel that has to feed many contacts gets weaker.
                let own = |w: usize| want[bus][w] / (1.0 + rob * 0.16 * (used[w] - 1.0).max(0.0));
                let mut g = own(w);
                if leak > 0.0 {
                    let near = |d: i32| {
                        let k = w as i32 + d;
                        if (0..WHEELS as i32).contains(&k) { want[bus][k as usize] } else { 0.0 }
                    };
                    // Neighbours in the wiring, and the wheel that shares the same small box.
                    g += leak
                        * leak
                        * 0.045
                        * (near(-1)
                            + near(1)
                            + 0.7 * near(-2)
                            + 0.7 * near(2)
                            + 1.6 * near(-48)
                            + 1.6 * near(48)
                            + 0.5 * near(-5)
                            + 0.5 * near(7));
                }
                self.target[bus][w / LANES][w % LANES] = g * self.level[w];
            }
        }
    }

    /// Adds [`TICK`] or fewer samples to the buses. `up` and `down` are how quickly contacts close
    /// and open for each bus, `idle` the level of all wheels that is always there.
    pub fn render(&mut self, out: &mut [[f32; TICK]; BUSES], n: usize, up: [f32; BUSES], down: [f32; BUSES], rob: f32, idle: f32) {
        self.contacts(n as u32, rob);
        let age = self.build.age;
        if age > 0.0 {
            // Wheels that do not turn quite in the middle come closer once in a turn.
            self.time += n as f32 / self.rate;
            if self.time > 1000.0 {
                self.time -= 1000.0;
            }
            for w in 0..WHEELS {
                let turns = 16.0 + 1.9 * (w % 12) as f32;
                self.wobble[w] = age * (0.02 + 0.075 * ((w * 7 % 11) as f32 / 11.0)) * sine(self.time * turns + w as f32 * 0.37);
            }
        } else {
            self.wobble = [0.0; ROOM];
        }
        let busy: [bool; BUSES] = std::array::from_fn(|b| {
            self.gain[b].iter().zip(&self.target[b]).any(|(g, t)| g.iter().zip(t).any(|(g, t)| g.abs() > 1e-7 || *t != 0.0))
        });
        for g in 0..GROUPS {
            let (cos, sin) = (self.cos[g], self.sin[g]);
            let (mut x, mut y) = (self.x[g], self.y[g]);
            let mut waves = [[0f32; LANES]; TICK];
            for wave in waves.iter_mut().take(n) {
                for k in 0..LANES {
                    let nx = cos[k] * x[k] - sin[k] * y[k];
                    y[k] = sin[k] * x[k] + cos[k] * y[k];
                    x[k] = nx;
                    wave[k] = y[k] * (self.c1[g][k] + self.c3[g][k] * y[k] * y[k]) + self.c2[g][k] * nx * y[k];
                }
            }
            // Rounding would let the circles grow or shrink over the hours.
            for k in 0..LANES {
                let fix = 1.5 - 0.5 * (x[k] * x[k] + y[k] * y[k]);
                x[k] *= fix;
                y[k] *= fix;
            }
            (self.x[g], self.y[g]) = (x, y);
            let mut wob = [1f32; LANES];
            for k in 0..LANES {
                wob[k] = 1.0 + self.wobble[g * LANES + k];
            }
            for b in 0..BUSES {
                if !busy[b] {
                    continue;
                }
                let target = self.target[b][g];
                let mut gain = self.gain[b][g];
                let mut speed = [0f32; LANES];
                for k in 0..LANES {
                    speed[k] = if target[k] > gain[k] { up[b] } else { down[b] };
                }
                for t in 0..n {
                    let mut sum = [0f32; LANES];
                    for k in 0..LANES {
                        gain[k] += (target[k] - gain[k]) * speed[k];
                        sum[k] = gain[k] * waves[t][k] * wob[k];
                    }
                    out[b][t] += sum.iter().sum::<f32>();
                }
                for k in 0..LANES {
                    if (gain[k] - target[k]).abs() < 1e-7 {
                        gain[k] = target[k];
                    }
                }
                self.gain[b][g] = gain;
            }
            if idle > 0.0 {
                for t in 0..n {
                    out[0][t] += waves[t].iter().sum::<f32>() * idle * if g < 7 { 1.0 } else { 0.5 };
                }
            }
        }
    }

    /// How much of a wheel reaches the manuals and pedals now.
    pub fn shown(&self, w: usize) -> f32 {
        self.gain[..3].iter().map(|g| g[w / LANES][w % LANES]).fold(0.0, f32::max)
    }

    /// The bright voice of transistor organs: one oscillator for each of the twelve notes, all
    /// octaves below are divided from it and therefore locked together.
    pub fn bright(&mut self, out: &mut [[f32; TICK]; BUSES], n: usize) {
        for t in 0..n {
            for (p, s) in self.phase.iter_mut().zip(&self.step) {
                *p += s;
                if *p >= 1.0 {
                    *p -= 1.0;
                }
            }
            for w in 0..WHEELS {
                let (g, k) = (w / LANES, w % LANES);
                let sum = self.gain[0][g][k] + self.gain[1][g][k] + self.gain[2][g][k] + self.gain[3][g][k];
                if sum < 1e-6 {
                    continue;
                }
                let octave = (1u32 << (w / 12)) as f64;
                let phase = ((self.phase[w % 12] * octave).fract()) as f32;
                let dt = (self.step[w % 12] * octave) as f32;
                if dt > 0.4 {
                    continue;
                }
                let half = if phase < 0.5 { phase + 0.5 } else { phase - 0.5 };
                // A pulse with a slope, between a square and a saw.
                let y = 0.6 * ((if phase < 0.5 { 1.0 } else { -1.0 }) + blep(phase, dt) - blep(half, dt))
                    + 0.4 * (1.0 - 2.0 * phase + blep(phase, dt));
                for b in 0..BUSES {
                    out[b][t] += y * self.gain[b][g][k];
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_gears_are_nearly_in_tune() {
        for w in 0..WHEELS {
            let cents = 1200.0 * (gear_hz(w) / wright_dsp::hz(w as f32 + 24.0)).log2();
            // The last seven wheels have 192 teeth instead of 256 and turn with the gear of the
            // note a fifth higher. That fifth is pure, so they are 1.96 cents sharp on top, in the
            // real generator too. The first limit of 1.5 cents had forgotten this.
            let pure = if w >= 84 { 1.955 } else { 0.0 };
            assert!((cents - pure).abs() < 1.0, "wheel {w}: {cents} cents");
        }
        assert_eq!(gear_hz(45), 440.0);
    }
}
