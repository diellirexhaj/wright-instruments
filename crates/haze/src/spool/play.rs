//! One tape under one head: what was played on it, calculated for the place where it runs just now.
//! Everything is a function of the place on the tape, so a tape that runs slower, stops or goes
//! backwards sounds as a tape does, and a key always starts in the same way.

use super::takes::{Group, Peak, TAKES, Wave};
use std::sync::LazyLock;
use wright_core::SLICE;
use wright_dsp::osc::{pulse, saw, sine};
use wright_dsp::{Pole, Rng, corner, db};

/// Most players and resonances of a group, and groups of a take.
pub const PLAYERS: usize = 6;
const PEAKS: usize = 8;
const GROUPS: usize = 2;
const ROUND: usize = 512;

/// One turn of every wave that repeats itself: shared by all plugins, about 40 kB.
static TURNS: LazyLock<Vec<Option<Box<[f32]>>>> = LazyLock::new(|| {
    TAKES
        .iter()
        .flat_map(|t| (0..GROUPS).map(move |g| t.groups.get(g)))
        .map(|g| match g.map(|g| g.wave) {
            Some(Wave::Tones(tones)) if repeats(tones) => {
                // Two turns of the key, so that tones an octave below find their place.
                let turn = |k: usize| {
                    let t = 2.0 * k as f64 / ROUND as f64;
                    tones.iter().map(|x| x.1 as f64 * (std::f64::consts::TAU * (t * x.0 as f64 + x.0 as f64 * 0.31)).sin()).sum::<f64>() as f32
                };
                Some((0..=ROUND).map(turn).collect())
            }
            _ => None,
        })
        .collect()
});

fn repeats(tones: &[(f32, f32, f32)]) -> bool {
    tones.iter().all(|t| t.2 == 0.0 && (2.0 * t.0).fract() == 0.0)
}

/// Calculates the shared tables; to be called before the sound begins.
pub fn prepare() {
    LazyLock::force(&TURNS);
}

/// A number between 0 and 1 that is always the same for the same place.
#[inline]
pub fn fate(seed: u32, k: i32) -> f32 {
    let mut x = seed.wrapping_mul(0x9e37_79b9) ^ (k as u32).wrapping_mul(0x85eb_ca6b);
    x = (x ^ x >> 15).wrapping_mul(0x2c1b_3c6d);
    x = (x ^ x >> 12).wrapping_mul(0x297a_2d39);
    (x >> 12) as f32 / 1_048_576.0
}

/// A smooth random way through time, −1 to 1.
#[inline]
pub fn wander(seed: u32, t: f32) -> f32 {
    let k = t.floor();
    let u = t - k;
    let u = u * u * (3.0 - 2.0 * u);
    let (a, b) = (fate(seed, k as i32), fate(seed, k as i32 + 1));
    2.0 * (a + (b - a) * u) - 1.0
}

/// Resonances side by side.
#[derive(Clone, Default)]
struct Body {
    b: [f32; PEAKS],
    a1: [f32; PEAKS],
    a2: [f32; PEAKS],
    z1: [f32; PEAKS],
    z2: [f32; PEAKS],
    n: usize,
    /// For which take, rate and speed the numbers above are.
    of: f32,
}

impl Body {
    fn set(&mut self, peaks: &[Peak], ratio: f32, rate: f32) {
        // Ears do not notice resonances that are half a percent off, and this is seldom needed so.
        if (self.of - ratio).abs() < 0.005 * ratio {
            return;
        }
        self.of = ratio;
        self.n = peaks.len().min(PEAKS);
        for (k, p) in peaks.iter().take(PEAKS).enumerate() {
            let w = std::f32::consts::TAU * (p.0 * ratio / rate).min(0.45);
            let alpha = w.sin() / (2.0 * p.1);
            let a0 = 1.0 / (1.0 + alpha);
            self.b[k] = alpha * a0 * db(p.2);
            self.a1[k] = -2.0 * w.cos() * a0;
            self.a2[k] = (1.0 - alpha) * a0;
        }
        for k in self.n..PEAKS {
            (self.b[k], self.a1[k], self.a2[k]) = (0.0, 0.0, 0.0);
        }
    }

    #[inline]
    fn run(&mut self, x: &mut [f32], direct: f32) {
        for x in x {
            let mut sum = 0.0;
            for k in 0..PEAKS {
                let y = self.b[k] * *x + self.z1[k];
                self.z1[k] = self.z2[k] - self.a1[k] * y;
                self.z2[k] = -self.b[k] * *x - self.a2[k] * y;
                sum += y;
            }
            *x = *x * direct + sum;
        }
    }
}

/// Who plays, as it was on the day of the recording.
#[derive(Clone, Copy, Default)]
struct Player {
    phase: f32,
    detune: f32,
    late: f32,
    sway: f32,
    slow: f32,
    seed: u32,
    level: f32,
}

#[derive(Clone, Default)]
struct Desk {
    players: [Player; PLAYERS],
    body: Body,
    soft: [Pole; 2],
    air: [Pole; 2],
    /// Phases of single tones that do not repeat themselves.
    lone: [[f32; 4]; PLAYERS],
}

/// A tape with one of its three tracks.
#[derive(Clone)]
pub struct Track {
    take: usize,
    desks: [Desk; GROUPS],
    rng: Rng,
}

/// How the tape runs during a slice.
pub struct Run {
    /// Seconds from the start of the recording, at its own speed.
    pub at: f32,
    /// How much faster than recorded; negative runs backwards.
    pub speed: f32,
    /// Pitch of the key when it was recorded, in Hz.
    pub hz: f32,
    pub rate: f32,
    /// Few players for what is only heard through the wall.
    pub faint: bool,
}

impl Track {
    pub fn new() -> Self {
        Self { take: usize::MAX, desks: Default::default(), rng: Rng::new(9) }
    }

    /// Puts a tape in. `day` makes a second machine another one.
    pub fn start(&mut self, take: usize, key: u8, day: u32) {
        self.take = take.min(TAKES.len() - 1);
        self.rng = Rng::new(day.wrapping_mul(7919) ^ (key as u32 * 131 + take as u32 * 17 + 1));
        for (g, desk) in self.desks.iter_mut().enumerate() {
            let seed = ((take as u32 * 64 + key as u32) * 16 + g as u32 * 8) ^ day << 20;
            for (k, p) in desk.players.iter_mut().enumerate() {
                let s = seed + k as u32;
                let bell = |n: i32| (fate(s, n) + fate(s, n + 50) + fate(s, n + 90)) * 2.0 / 3.0 - 1.0;
                *p = Player {
                    phase: fate(s, 1),
                    // Evenly spread and a little by chance, otherwise some keys beat and others do not.
                    detune: 0.6 * bell(2) + 0.7 * ((k as f32 * 0.618 + fate(seed, 9)).fract() * 2.0 - 1.0),
                    late: fate(s, 3),
                    sway: fate(s, 4),
                    slow: 1.0 + 0.12 * bell(5),
                    seed: s,
                    level: 1.0 + 0.25 * bell(6),
                };
            }
            desk.lone = std::array::from_fn(|k| std::array::from_fn(|j| fate(seed + k as u32, 20 + j as i32)));
            desk.body.of = 0.0;
            desk.body.z1 = [0.0; PEAKS];
            desk.body.z2 = [0.0; PEAKS];
            desk.soft = Default::default();
            desk.air = Default::default();
        }
    }

    pub fn is(&self, take: usize) -> bool {
        self.take == take
    }

    /// Adds what the head reads to `out`.
    pub fn run(&mut self, r: &Run, gain: f32, out: &mut [f32]) {
        let Some(take) = TAKES.get(self.take) else { return };
        let n = out.len();
        let ratio = r.speed.abs();
        if ratio < 0.002 || r.at < 0.0 {
            return;
        }
        let gain = gain * db(take.trim);
        let dt = n as f32 / r.rate;
        for (g, group) in take.groups.iter().enumerate().take(GROUPS) {
            let desk = &mut self.desks[g];
            let mut buf = [0f32; SLICE];
            let buf = &mut buf[..n];
            let players = if r.faint { group.players.min(2) } else { group.players.min(PLAYERS) };
            let share = group.level * gain / (players as f32).sqrt();
            let table = TURNS.get(self.take * GROUPS + g).and_then(|t| t.as_deref());
            let hz = r.hz * (group.apart / 12.0).exp2();
            // High strings and bars fall silent sooner.
            let brief = (hz / 330.0).max(0.2).powf(0.55);
            for k in 0..players {
                let (f, a) = desk.players[k].now(group, r.at, dt * r.speed, brief);
                let step = (hz * f * r.speed / r.rate).clamp(-0.45, 0.45);
                let a = a * share;
                let p = &mut desk.players[k];
                match group.wave {
                    Wave::Saw => {
                        for x in buf.iter_mut() {
                            p.phase = (p.phase + step).rem_euclid(1.0);
                            *x += a * saw(p.phase, step.abs());
                        }
                    }
                    Wave::Pulse(width) => {
                        // Less of the ground tone in a narrow one, which the level makes good.
                        let a = a * 0.75;
                        for x in buf.iter_mut() {
                            p.phase = (p.phase + step).rem_euclid(1.0);
                            *x += a * pulse(p.phase, step.abs(), width);
                        }
                    }
                    Wave::Tones(tones) => {
                        if let Some(t) = table {
                            // The table holds two turns.
                            let step = step * 0.5;
                            for x in buf.iter_mut() {
                                p.phase = (p.phase + step).rem_euclid(1.0);
                                let at = p.phase * ROUND as f32;
                                let i = (at as usize).min(ROUND - 1);
                                *x += a * (t[i] + (t[i + 1] - t[i]) * (at - i as f32));
                            }
                        } else {
                            for (j, tone) in tones.iter().enumerate().take(4) {
                                let step = step * tone.0;
                                if step.abs() > 0.46 {
                                    continue;
                                }
                                let fall = if tone.2 > 0.0 { (-6.9 * brief * r.at / tone.2).exp() } else { 1.0 };
                                let a = a * tone.1 * fall;
                                if a < 1e-6 {
                                    continue;
                                }
                                let phase = &mut desk.lone[k][j];
                                for x in buf.iter_mut() {
                                    *phase = (*phase + step).rem_euclid(1.0);
                                    *x += a * sine(*phase);
                                }
                            }
                        }
                    }
                    Wave::Air => {}
                }
            }
            // Strokes that begin anew make the string bright again each time.
            let since = if group.shake > 0.0 && group.falls == 0.0 && group.starts.0 < 0.02 { (r.at * group.shake).fract() / group.shake } else { r.at };
            let cut = group.cut.1 + (group.cut.0 - group.cut.1) * (-3.0 * since * brief / group.cut.2).exp();
            let c = corner((cut * ratio).min(0.45 * r.rate), r.rate);
            if !matches!(group.wave, Wave::Tones(_) | Wave::Air) {
                desk.soft[0].lows(buf, c);
            }
            if group.noise.0 > 0.0 && !r.faint {
                let swell = desk.players[0].now(group, r.at, 0.0, brief).1;
                // The bow bites, the breath spits.
                let a = share * (players as f32).sqrt() * group.noise.0 * swell * (1.0 + 2.5 * (-r.at / 0.05).exp());
                let (low, high) = (corner(group.noise.1 * 0.6 * ratio, r.rate), corner((group.noise.1 * 2.2 * ratio).min(0.45 * r.rate), r.rate));
                for x in buf.iter_mut() {
                    let y = desk.air[0].high(self.rng.both(), low);
                    *x += a * desk.air[1].low(y, high);
                }
            }
            if !group.body.is_empty() {
                desk.body.set(group.body, ratio, r.rate);
                desk.body.run(buf, group.direct);
            }
            // The microphone hears no more than this.
            let c = corner((take.top * 1.3 * ratio).min(0.45 * r.rate), r.rate);
            desk.soft[1].lows(buf, c);
            for (y, x) in out.iter_mut().zip(buf.iter()) {
                *y += x;
            }
        }
    }
}

impl Player {
    /// Pitch against the key, and loudness.
    fn now(&self, g: &Group, at: f32, passed: f32, brief: f32) -> (f32, f32) {
        let _ = passed;
        let late = self.late * g.starts.1 * g.starts.0;
        let t = at - late;
        if t <= 0.0 {
            return (1.0, 0.0);
        }
        let seed = self.seed;
        let mut cents = g.detune * (self.detune + 0.35 * wander(seed, at * 0.9));
        if g.sway.0 > 0.0 && g.sway.1 > 0.0 {
            let grown = ((t - g.sway.2) / 0.5).clamp(0.0, 1.0);
            let turn = (self.sway + at * g.sway.0 * self.slow + 0.10 * wander(seed ^ 77, at * 1.3)).rem_euclid(1.0);
            cents += g.sway.1 * grown * (1.0 + 0.35 * wander(seed ^ 78, at * 0.8)) * sine(turn);
        }
        if g.scoop > 0.0 {
            cents -= g.scoop * (0.4 + 0.9 * self.late) * (-t / 0.055).exp();
        }
        let up = (t / g.starts.0).min(1.0);
        let mut a = up * up * (3.0 - 2.0 * up) * self.level;
        if g.falls > 0.0 {
            a *= (-6.9 * brief * t / g.falls).exp();
        }
        if g.shake > 0.0 {
            let turn = (at * g.shake * self.slow + self.sway).rem_euclid(1.0);
            a *= if g.starts.0 < 0.02 {
                // Struck again and again.
                (turn / 0.03).min(1.0) * (-2.2 * turn).exp()
            } else {
                0.35 + 0.65 * (std::f32::consts::PI * turn).sin()
            };
        }
        (1.0 + cents * 0.000_577_8, a * (1.0 + g.wander * 0.8 * wander(seed ^ 79, at * 2.3)).max(0.0))
    }
}
