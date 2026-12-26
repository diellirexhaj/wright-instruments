//! What something sounds like when it lands: a deep blow, a door, metal, glass, a blast of horns.

use super::{dice, left};
use wright_core::SLICE;
use wright_dsp::modal::{Modal, Mode};
use wright_dsp::osc::{Phase, saw, sine};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, hz, soft};

pub const KINDS: &[&str] = &[
    "Deep hit",
    "Bunker door",
    "Metal",
    "Crash",
    "Glass",
    "Blast",
    "Blast, two notes",
    "Thunder",
    "Giant drum",
    "Soft landing",
    "Machine",
];

const MODES: usize = 96;

/// Which partials ring.
#[derive(Clone, Copy, PartialEq)]
enum Set {
    None,
    /// Many, unevenly spread between two frequencies.
    Plate,
    Skin,
    /// Waits for splinters to strike it.
    Splinters,
    Clang,
}

struct Law {
    /// Level, Hz at the start and at the end, seconds of the fall, decay: fixed and per length.
    boom: [f32; 6],
    /// Level, Hz, quality, kind (0 low, 1 band, 2 high, 3 low and rumbling), attack, decay: fixed and per length.
    noise: [[f32; 7]; 3],
    set: Set,
    count: usize,
    /// Lowest and highest Hz, decay per length, level.
    modes: [f32; 4],
    brass: f32,
    gain: f32,
}

const NO: [f32; 7] = [0.0, 1000.0, 1.0, 0.0, 0.001, 0.1, 0.0];

const LAWS: [Law; 11] = [
    Law {
        boom: [0.95, 165.0, 43.0, 0.050, 0.10, 0.85],
        noise: [
            [0.55, 420.0, 0.8, 0.0, 0.001, 0.09, 0.06],
            [0.30, 2600.0, 0.6, 1.0, 0.001, 0.05, 0.02],
            [0.13, 260.0, 0.8, 3.0, 0.02, 0.2, 0.9],
        ],
        set: Set::Skin,
        count: 12,
        modes: [58.0, 900.0, 0.35, 0.35],
        brass: 0.0,
        gain: 1.0,
    },
    Law {
        boom: [0.60, 120.0, 52.0, 0.035, 0.10, 0.35],
        noise: [[0.60, 900.0, 0.7, 0.0, 0.001, 0.07, 0.05], [0.22, 3400.0, 0.8, 1.0, 0.001, 0.05, 0.05], NO],
        set: Set::Plate,
        count: 40,
        modes: [68.0, 1500.0, 0.75, 1.05],
        brass: 0.0,
        gain: 1.0,
    },
    Law {
        boom: [0.25, 140.0, 70.0, 0.030, 0.10, 0.10],
        noise: [[0.30, 3000.0, 0.7, 1.0, 0.001, 0.04, 0.02], NO, NO],
        set: Set::Clang,
        count: 72,
        modes: [174.0, 7600.0, 1.10, 1.30],
        brass: 0.0,
        gain: 1.0,
    },
    Law {
        boom: [0.0, 100.0, 60.0, 0.03, 0.1, 0.1],
        noise: [[0.42, 6200.0, 0.6, 2.0, 0.002, 0.10, 0.62], [0.26, 3300.0, 0.7, 1.0, 0.002, 0.10, 0.50], NO],
        set: Set::Plate,
        count: 96,
        modes: [310.0, 9800.0, 1.15, 0.95],
        brass: 0.0,
        gain: 1.0,
    },
    Law {
        boom: [0.0, 100.0, 60.0, 0.03, 0.1, 0.1],
        noise: [[0.50, 5200.0, 0.7, 2.0, 0.001, 0.12, 0.05], [0.24, 2400.0, 0.9, 1.0, 0.001, 0.08, 0.05], NO],
        set: Set::Splinters,
        count: 64,
        modes: [1700.0, 11_500.0, 0.22, 1.35],
        brass: 0.0,
        gain: 1.0,
    },
    Law {
        boom: [0.40, 90.0, 41.0, 0.050, 0.10, 0.45],
        noise: [[0.12, 1400.0, 0.8, 1.0, 0.030, 0.10, 0.45], NO, NO],
        set: Set::None,
        count: 0,
        modes: [0.0; 4],
        brass: 1.0,
        gain: 1.0,
    },
    Law {
        boom: [0.40, 90.0, 41.0, 0.050, 0.10, 0.45],
        noise: [[0.12, 1400.0, 0.8, 1.0, 0.030, 0.10, 0.45], NO, NO],
        set: Set::None,
        count: 0,
        modes: [0.0; 4],
        brass: 1.0,
        gain: 1.0,
    },
    Law {
        boom: [0.18, 80.0, 38.0, 0.080, 0.20, 0.60],
        noise: [
            [1.90, 150.0, 0.8, 3.0, 0.015, 0.40, 1.00],
            [0.50, 1800.0, 0.6, 0.0, 0.001, 0.16, 0.12],
            [0.80, 420.0, 0.7, 3.0, 0.010, 0.30, 0.45],
        ],
        set: Set::None,
        count: 0,
        modes: [0.0; 4],
        brass: 0.0,
        gain: 1.0,
    },
    Law {
        boom: [0.45, 98.0, 46.0, 0.055, 0.10, 0.45],
        noise: [[0.50, 640.0, 0.7, 0.0, 0.001, 0.08, 0.02], [0.16, 2200.0, 0.8, 1.0, 0.001, 0.03, 0.01], NO],
        set: Set::Skin,
        count: 24,
        modes: [47.0, 1200.0, 0.75, 1.15],
        brass: 0.0,
        gain: 1.0,
    },
    Law {
        boom: [0.75, 62.0, 44.0, 0.120, 0.20, 0.80],
        noise: [[0.40, 340.0, 0.7, 0.0, 0.050, 0.25, 0.35], [0.05, 4200.0, 0.6, 2.0, 0.080, 0.30, 0.40], NO],
        set: Set::None,
        count: 0,
        modes: [0.0; 4],
        brass: 0.0,
        gain: 1.0,
    },
    Law {
        boom: [0.80, 900.0, 39.0, 0.045, 0.10, 0.50],
        noise: [[0.24, 5200.0, 0.8, 1.0, 0.001, 0.05, 0.12], NO, NO],
        set: Set::Clang,
        count: 32,
        modes: [98.0, 3600.0, 0.55, 0.85],
        brass: 0.25,
        gain: 1.0,
    },
];

/// How it is struck.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub kind: usize,
    /// Half tones, 0 is as it is.
    pub tune: f32,
    /// The key for the horns of a blast.
    pub note: f32,
    /// Seconds.
    pub long: f32,
    pub color: f32,
    pub seed: u32,
}

pub struct Hit {
    blow: Blow,
    rate: f32,
    /// Seconds since it was struck.
    age: f32,
    pub on: bool,
    modal: Modal,
    phase: f32,
    fall: f32,
    boom: f32,
    noise: [(f32, f32); 3],
    filters: [[Svf; 2]; 3],
    rumble: (f32, f32, f32),
    horns: [Phase; 6],
    drift: [f32; 6],
    mouth: [[Svf; 2]; 2],
    bounce: f32,
    shard: f32,
    rng: Rng,
}

impl Hit {
    pub fn new(rate: f32) -> Self {
        Self {
            blow: Blow { kind: 0, tune: 0.0, note: 36.0, long: 1.0, color: 0.5, seed: 0 },
            rate,
            age: 0.0,
            on: false,
            modal: Modal::new(MODES, rate),
            phase: 0.0,
            fall: 0.0,
            boom: 0.0,
            noise: [(0.0, 0.0); 3],
            filters: Default::default(),
            rumble: (0.0, 0.0, 0.0),
            horns: Default::default(),
            drift: [0.0; 6],
            mouth: Default::default(),
            bounce: 0.0,
            shard: 0.0,
            rng: Rng::new(11),
        }
    }

    pub fn stop(&mut self) {
        self.on = false;
        self.modal.silence();
    }

    pub fn strike(&mut self, b: Blow) {
        let law = &LAWS[b.kind.min(LAWS.len() - 1)];
        let up = (b.tune / 12.0).exp2();
        let long = b.long.max(0.05);
        self.blow = Blow { kind: b.kind.min(LAWS.len() - 1), long, ..b };
        self.age = 0.0;
        self.on = true;
        self.phase = 0.0;
        self.fall = 1.0;
        self.boom = 1.0;
        self.noise = [(1.0, 0.0); 3];
        self.rumble = (0.6, 0.6, 0.0);
        self.rng = Rng::new(b.seed.wrapping_mul(31).wrapping_add(7));
        self.bounce = if b.kind == 1 { 0.085 } else { f32::MAX };
        self.shard = 0.0;
        self.modal.clear();
        for (k, p) in self.horns.iter_mut().enumerate() {
            p.0 = dice(b.seed, k as u32 + 50);
        }
        let bright = 2.0 * (b.color - 0.5);
        for i in 0..law.count {
            let d = |k: u32| dice(b.kind as u32 * 131 + k + b.seed % 5, i as u32);
            let t = (i as f32 + d(0)) / law.count as f32;
            let [lo, hi, per, level] = law.modes;
            let (f, slow, loud) = match law.set {
                Set::Plate => {
                    let f = lo + (hi - lo) * t.powf(1.45);
                    (f, 1.0 / (1.0 + f / (lo * 9.0)), (0.35 + 1.1 * d(1)) * (f / (lo * 2.5)).min(1.0).powf(0.4))
                }
                Set::Skin => {
                    const SKIN: [f32; 12] = [1.0, 1.594, 2.136, 2.296, 2.653, 2.918, 3.156, 3.501, 3.600, 3.652, 4.060, 4.154];
                    let f = lo * SKIN[i % 12] * if i >= 12 { 2.62 } else { 1.0 };
                    (f, 1.0 / (1.0 + 0.55 * i as f32), 1.6 / (1.0 + 0.30 * i as f32))
                }
                Set::Splinters => (lo + (hi - lo) * t.powf(1.3), 0.5 + d(2), 0.5 + d(1)),
                Set::Clang => {
                    // Bars and tubes at once: stretched, never in tune with each other.
                    let k = i as f32;
                    let f = lo * (1.0 + 0.62 * k + 0.055 * k * k) * (0.97 + 0.06 * d(0));
                    (f.min(hi * 1.6), 1.0 / (1.0 + f / (lo * 11.0)), (0.5 + d(1)) / (1.0 + 0.045 * k))
                }
                Set::None => (0.0, 1.0, 0.0),
            };
            let tilt = (f / 1000.0).clamp(0.05, 20.0).powf(0.45 * bright);
            let turn = (d(3) - 0.5) * if law.set == Set::Skin { 0.5 } else { 1.3 };
            let loud = loud * level * tilt * 0.75 / (law.count as f32).sqrt();
            self.modal.set(
                i,
                Mode {
                    freq: (f * up).min(17_000.0),
                    t60: (per * long * slow).max(0.03),
                    drive: if d(4) > 0.5 { 1.0 } else { -1.0 },
                    left: loud * (0.785 + turn).cos() * 1.414,
                    right: loud * (0.785 + turn).sin() * 1.414,
                },
            );
            if law.set != Set::Splinters {
                self.modal.kick(i, 0.6 + 0.4 * d(6));
            }
        }
        self.modal.undamp();
    }

    pub fn render(&mut self, level: f32, l: &mut [f32], r: &mut [f32]) {
        if !self.on {
            return;
        }
        let n = l.len().min(r.len()).min(SLICE);
        let (rate, b) = (self.rate, self.blow);
        let law = &LAWS[b.kind];
        let up = (b.tune / 12.0).exp2();
        let (mut a, mut c) = ([0f32; SLICE], [0f32; SLICE]);
        let bright = 2.0 * (b.color - 0.5);
        let mut loudest = 0f32;

        // The deep part.
        if law.boom[0] > 0.0 && self.boom > 1e-4 {
            let [lv, from, to, fall, fixed, per] = law.boom;
            let keep = left(fixed + per * b.long, rate);
            let drop = (-1.0 / (fall * rate)).exp();
            let rise = 1.0 / (0.0015 * rate);
            let mut t = self.age * rate;
            for k in 0..n {
                let f = to * up * (from / to).powf(self.fall);
                self.phase += f / rate;
                self.phase -= (self.phase as i32) as f32;
                self.fall *= drop;
                self.boom *= keep;
                let x = soft(1.5 * sine(self.phase) * self.boom) * lv * (t * rise).min(1.0);
                t += 1.0;
                a[k] += x;
                c[k] += x;
            }
            loudest = loudest.max(self.boom);
        }

        // The noise around it.
        let whole = (rate / 48_000.0).sqrt();
        for (j, ns) in law.noise.iter().enumerate() {
            let [lv, f, q, kind, attack, fixed, per] = *ns;
            let (env, up_now) = &mut self.noise[j];
            if lv <= 0.0 || *env < 1e-4 {
                continue;
            }
            let rumbling = kind == 3.0;
            let cut = f * up.sqrt() * (1.4 * bright).exp2() * (1.0 + if kind == 0.0 { 2.5 * *env * *env } else { 0.0 });
            let tune = Tune::q(cut.min(rate * 0.42), q, rate);
            let keep = left(fixed + per * b.long, rate);
            let lift = 1.0 - (-1.0 / (attack.max(0.0003) * rate)).exp();
            for k in 0..n {
                *env *= keep;
                *up_now += (1.0 - *up_now) * lift;
                let mut g = *env * *up_now * lv * whole;
                if rumbling {
                    self.rumble.2 -= 1.0;
                    if self.rumble.2 <= 0.0 {
                        self.rumble.1 = 0.25 + 1.3 * self.rng.unit() * self.rng.unit();
                        self.rumble.2 = rate * (0.05 + 0.16 * self.rng.unit());
                    }
                    self.rumble.0 += (self.rumble.1 - self.rumble.0) * (14.0 / rate);
                    g *= 2.6 * self.rumble.0;
                }
                let (u, v) = (self.filters[j][0].tick(self.rng.both(), &tune), self.filters[j][1].tick(self.rng.both(), &tune));
                let (u, v) = match kind as usize {
                    1 => (u.band, v.band),
                    2 => (u.high, v.high),
                    _ => (u.low * 1.8, v.low * 1.8),
                };
                a[k] += u * g;
                c[k] += v * g;
            }
            self.filters[j].iter_mut().for_each(Svf::settle);
            loudest = loudest.max(*env);
        }

        // What rings.
        if law.count > 0 {
            if law.set == Set::Splinters && self.age < 0.25 + 0.35 * b.long.min(3.0) {
                self.shard -= n as f32 / rate;
                while self.shard <= 0.0 {
                    let gone = self.age / (0.25 + 0.35 * b.long.min(3.0));
                    let many = if self.age < 0.004 { 24 } else { 2 };
                    let force = (1.0 - gone).max(0.05) * (0.3 + 0.7 * self.rng.unit());
                    for _ in 0..many {
                        let i = self.rng.bits() as usize % law.count;
                        self.modal.kick(i, force * if self.age < 0.004 { 0.9 } else { 1.5 });
                    }
                    self.shard += (0.004 + 0.075 * gone * gone) * (0.3 + 1.4 * self.rng.unit());
                }
                loudest = 1.0;
            }
            if self.age < self.bounce && self.age + n as f32 / rate >= self.bounce {
                // The door springs back into its lock.
                for i in 0..law.count {
                    self.modal.kick(i, 0.35 * dice(77, i as u32));
                }
                self.noise[1].0 = self.noise[1].0.max(0.7);
            }
            self.modal.process(None, &mut a[..n], &mut c[..n]);
            if !self.modal.is_quiet() {
                loudest = loudest.max(0.01);
            }
        }

        if law.brass > 0.0 {
            loudest = loudest.max(self.blast(law.brass, n, &mut a, &mut c));
        }

        let g = level * law.gain;
        for k in 0..n {
            l[k] += a[k] * g;
            r[k] += c[k] * g;
        }
        self.age += n as f32 / rate;
        if loudest < 2e-4 {
            self.on = false;
        }
    }

    /// Six saws in three octaves, blown through one mouth that opens and tears. Returns the envelope.
    fn blast(&mut self, amount: f32, n: usize, a: &mut [f32; SLICE], c: &mut [f32; SLICE]) -> f32 {
        let (rate, b, t) = (self.rate, self.blow, self.age);
        let hold = 0.42 * b.long;
        let env = (1.0 - (-t / 0.028).exp()) * if t < hold { 1.0 - 0.25 * t / hold } else { 0.75 * (-(t - hold) * 5.5 / b.long).exp() };
        let mut note = b.note + b.tune;
        if b.kind == 6 && t > 0.40 * b.long {
            note -= 1.0;
        }
        // It is pushed up into its note, as lips do it.
        note -= 0.9 * (-t / 0.045).exp();
        let base = hz(note);
        let growl = 1.0 + 0.22 * env * sine(t * 27.0) + 0.10 * sine(t * 5.1);
        let open = (230.0 + base * 1.5) * (1.0 + (7.0 + 30.0 * b.color * b.color) * env.powf(1.6)) * (1.0 + 0.25 * sine(t * 27.0));
        let tune = Tune::new(open.min(rate * 0.4), 0.22, rate);
        let nose = Tune::q(1150.0, 1.4, rate);
        const PARTS: [(f32, f32, f32); 6] =
            [(0.5, 0.75, -0.2), (0.5, 0.75, 0.2), (1.0, 1.0, -0.8), (1.0, 1.0, 0.8), (2.0, 0.50, 0.6), (1.4983, 0.40, -0.6)];
        let mut buf = [[0f32; SLICE]; 2];
        for (j, (ratio, loud, side)) in PARTS.into_iter().enumerate() {
            self.drift[j] += (self.rng.both() * 11.0 - self.drift[j]) * 0.004;
            let cents = [-7.0, 6.0, -11.0, 9.0, 4.0, -5.0][j] + self.drift[j];
            let dt = base * ratio * (cents / 1200.0).exp2() / rate;
            let (gl, gr) = wright_dsp::pan(side * 0.8);
            for k in 0..n {
                let x = saw(self.horns[j].step(dt), dt) * loud;
                buf[0][k] += x * gl;
                buf[1][k] += x * gr;
            }
        }
        let push = (0.7 + 1.9 * env) * growl;
        for k in 0..n {
            for (side, out) in [&mut *a, &mut *c].into_iter().enumerate() {
                let x = soft(buf[side][k] * push * 0.55);
                let o = self.mouth[0][side].tick(x, &tune);
                let y = o.low + 0.45 * self.mouth[1][side].tick(o.low, &nose).band;
                out[k] += soft(y * 1.4) * env * 0.62 * amount;
            }
        }
        self.mouth.iter_mut().flatten().for_each(Svf::settle);
        env
    }
}
