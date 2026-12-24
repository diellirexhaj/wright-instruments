//! Slow waves that the player draws, and some that nobody can foresee.

use super::env::bend;
use super::rows;
use wright_core::Shared;
use wright_dsp::Rng;

pub const MODES: &[&str] = &["Free", "Note", "Once"];
pub const KINDS: &[&str] = &["Drawn", "Steps by chance", "Drift", "Chaos", "Wild chaos"];

rows! { $ L lfo_defs {
    RATE = hz("_rate", "Speed", 0.01, 200.0, 2.0),
    SYNC = pick("_sync", "Beat", wright_core::common::SYNC, 0),
    MODE = pick("_mode", "Start", crate::kit::lfo::MODES, 0),
    KIND = pick("_kind", "Kind", crate::kit::lfo::KINDS, 0),
    PHASE = num("_phase", "Phase", 0.0, 1.0, 0.0, wright_core::Unit::Percent),
    FADE = secs("_fade", "Fade", 0.0, 10.0, 0.0),
    SMOOTH = pct("_smooth", "Soft", 0.0),
} }

/// Corner points at most, and numbers in a table: how many points, then place, height and bend
/// of each. Heights go from 0 to 1.
pub const POINTS: usize = 40;
pub const LEN: usize = 1 + 3 * POINTS;
const FINE: usize = 256;

/// Height of a drawn wave at `t` from 0 to 1.
pub fn height(points: &[[f32; 3]], t: f32) -> f32 {
    let Some(last) = points.last() else {
        return 0.5;
    };
    let mut before = [0.0, last[1], 0.0];
    for p in points {
        if t < p[0] {
            let w = p[0] - before[0];
            return if w < 1e-6 { p[1] } else { before[1] + (p[1] - before[1]) * bend((t - before[0]) / w, before[2]) };
        }
        before = *p;
    }
    before[1]
}

pub fn unpack(table: &[f32]) -> Vec<[f32; 3]> {
    let n = (table.first().copied().unwrap_or(0.0).max(0.0) as usize).min(POINTS).min(table.len().saturating_sub(1) / 3);
    (0..n).map(|k| [table[1 + 3 * k], table[2 + 3 * k], table[3 + 3 * k]]).collect()
}

pub fn pack(points: &[[f32; 3]]) -> Vec<f32> {
    let n = points.len().min(POINTS);
    let mut out = vec![n as f32];
    out.extend(points[..n].iter().flatten().map(|x| (x * 1e4).round() / 1e4));
    out
}

/// Waves to start from.
pub const STARTS: [(&str, &[[f32; 3]]); 12] = [
    ("Sine", &[[0.0, 0.5, 0.36], [0.25, 1.0, -0.36], [0.5, 0.5, 0.36], [0.75, 0.0, -0.36], [1.0, 0.5, 0.0]]),
    ("Triangle", &[[0.0, 0.5, 0.0], [0.25, 1.0, 0.0], [0.75, 0.0, 0.0], [1.0, 0.5, 0.0]]),
    ("Fall", &[[0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]),
    ("Rise", &[[0.0, 0.0, 0.0], [1.0, 1.0, 0.0]]),
    ("Square", &[[0.0, 1.0, 0.0], [0.5, 1.0, 0.0], [0.5, 0.0, 0.0], [1.0, 0.0, 0.0]]),
    ("Pluck", &[[0.0, 1.0, 0.75], [1.0, 0.0, 0.0]]),
    ("Pump", &[[0.0, 0.0, -0.4], [0.7, 1.0, 0.0], [1.0, 1.0, 0.0]]),
    ("Swell", &[[0.0, 0.0, -0.7], [1.0, 1.0, 0.0]]),
    (
        "Steps",
        &[
            [0.0, 1.0, 0.0],
            [0.25, 1.0, 0.0],
            [0.25, 0.4, 0.0],
            [0.5, 0.4, 0.0],
            [0.5, 0.75, 0.0],
            [0.75, 0.75, 0.0],
            [0.75, 0.1, 0.0],
            [1.0, 0.1, 0.0],
        ],
    ),
    ("Gallop", &[[0.0, 1.0, 0.6], [0.5, 0.0, 0.0], [0.5, 1.0, 0.6], [0.75, 0.0, 0.0], [0.75, 1.0, 0.6], [1.0, 0.0, 0.0]]),
    (
        "Bounce",
        &[[0.0, 1.0, -0.4], [0.3, 0.0, 0.4], [0.5, 0.6, -0.4], [0.68, 0.0, 0.4], [0.8, 0.3, -0.4], [0.9, 0.0, 0.0], [1.0, 0.0, 0.0]],
    ),
    (
        "Rises",
        &[
            [0.0, 0.0, 0.0],
            [0.25, 0.5, 0.0],
            [0.25, 0.1, 0.0],
            [0.5, 0.7, 0.0],
            [0.5, 0.25, 0.0],
            [0.75, 0.9, 0.0],
            [0.75, 0.4, 0.0],
            [1.0, 1.0, 0.0],
        ],
    ),
];

/// A drawn wave, ready to be read quickly. From -1 to 1.
#[derive(Clone)]
pub struct Wave([f32; FINE + 1]);

impl Default for Wave {
    fn default() -> Self {
        let mut w = Self([0.0; FINE + 1]);
        w.fill(STARTS[0].1);
        w
    }
}

impl Wave {
    fn fill(&mut self, points: &[[f32; 3]]) {
        for (k, y) in self.0.iter_mut().enumerate() {
            // Just before the end, so that a jump back stays a jump.
            let t = if k == FINE { 0.99999 } else { k as f32 / FINE as f32 };
            *y = 2.0 * height(points, t) - 1.0;
        }
    }

    /// Takes over what was drawn. False if somebody is drawing at this moment.
    pub fn load(&mut self, shared: &Shared, table: &str) -> bool {
        let mut raw = [0f32; LEN];
        if !shared.copy(table, &mut raw) {
            return false;
        }
        let n = (raw[0].max(0.0) as usize).min(POINTS);
        if n == 0 {
            self.fill(STARTS[0].1);
            return true;
        }
        let mut points = [[0f32; 3]; POINTS];
        for (p, r) in points.iter_mut().zip(raw[1..].as_chunks::<3>().0) {
            *p = *r;
        }
        self.fill(&points[..n]);
        true
    }

    #[inline]
    pub fn at(&self, t: f32) -> f32 {
        let x = t.clamp(0.0, 1.0) * FINE as f32;
        let i = (x as usize).min(FINE - 1);
        let (a, b) = (self.0[i], self.0[i + 1]);
        // A jump must not turn into a ramp.
        if (a - b).abs() > 0.35 { a } else { a + (b - a) * (x - i as f32) }
    }
}

pub struct Set {
    pub hz: f32,
    /// Length of one turn in quarter notes, 0 if it runs freely.
    pub beats: f32,
    pub mode: usize,
    pub kind: usize,
    pub phase: f32,
    pub fade: f32,
    pub smooth: f32,
}

impl Set {
    pub fn read(x: &[f32], at: usize) -> Self {
        let g = |k: L| x[at + k as usize];
        Self {
            hz: g(L::RATE),
            beats: super::beats(g(L::SYNC)),
            mode: g(L::MODE) as usize,
            kind: g(L::KIND) as usize,
            phase: g(L::PHASE),
            fade: g(L::FADE),
            smooth: g(L::SMOOTH),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Lfo {
    pub turn: f32,
    age: f32,
    ended: bool,
    chance: [f32; 2],
    chaos: [f32; 3],
    slow: f32,
    rng: Rng,
}

impl Lfo {
    pub fn new(seed: u32) -> Self {
        let mut rng = Rng::new(seed);
        Self {
            turn: 0.0,
            age: 0.0,
            ended: false,
            chance: [rng.both(), rng.both()],
            chaos: [0.9 + 0.2 * rng.unit(), 0.3, 0.4],
            slow: f32::NAN,
            rng,
        }
    }

    pub fn start(&mut self) {
        self.turn = 0.0;
        self.age = 0.0;
        self.ended = false;
        self.slow = f32::NAN;
        self.chance = [self.rng.both(), self.rng.both()];
    }

    /// Moves on by `dt` seconds; `beat` is the place in the song.
    pub fn step(&mut self, s: &Set, w: &Wave, dt: f32, beat: f64, tempo: f32) -> f32 {
        let step = if s.beats > 0.0 { tempo / 60.0 / s.beats * dt } else { s.hz * dt };
        let before = self.turn;
        if s.mode == 0 && s.beats > 0.0 {
            self.turn = (beat / s.beats as f64).rem_euclid(1.0) as f32;
        } else if !self.ended {
            self.turn += step;
            if self.turn >= 1.0 {
                if s.mode == 2 {
                    self.ended = true;
                    self.turn = 1.0;
                } else {
                    self.turn -= self.turn.floor();
                }
            }
        }
        if self.turn < before {
            self.chance = [self.chance[1], self.rng.both()];
        }
        let y = match s.kind {
            0 => w.at(if self.ended { 0.99999 } else { super::frac(self.turn + s.phase) }),
            1 => self.chance[0],
            2 => {
                let t = self.turn * self.turn * (3.0 - 2.0 * self.turn);
                self.chance[0] + (self.chance[1] - self.chance[0]) * t
            }
            kind => {
                // Two well-known systems that never repeat, in small steps.
                let h = (step * if kind == 3 { 1.0 } else { 7.0 }).min(0.4);
                let n = (h / 0.01).ceil().max(1.0);
                for _ in 0..n as usize {
                    let ([x, y, z], h) = (self.chaos, h / n);
                    let d = if kind == 3 {
                        [10.0 * (y - x), x * (28.0 - 25.0 * z) - y, 25.0 * x * y - 8.0 / 3.0 * z]
                    } else {
                        [-y - z, x + 0.2 * y, 0.02 + z * (10.0 * x - 5.7)]
                    };
                    for (c, d) in self.chaos.iter_mut().zip(d) {
                        *c = (*c + d * h).clamp(-3.0, 3.0);
                    }
                }
                self.chaos[0].clamp(-1.0, 1.0)
            }
        };
        self.age += dt;
        let y = if s.fade > 0.0 { y * (self.age / s.fade).min(1.0) } else { y };
        if s.smooth > 0.0 && self.slow.is_finite() {
            let k = 1.0 - (-dt / (0.25 * s.smooth * s.smooth)).exp();
            self.slow += (y - self.slow) * k;
        } else {
            self.slow = y;
        }
        self.slow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_drawn_wave_comes_back_and_jumps_stay_jumps() {
        for (name, points) in STARTS {
            assert_eq!(unpack(&pack(points)).len(), points.len());
            let mut w = Wave::default();
            w.fill(points);
            for k in 0..200 {
                let t = (k as f32 + 0.5) / 200.0;
                assert!((w.at(t) - (2.0 * height(points, t) - 1.0)).abs() < 0.12, "{name} at {t}");
            }
        }
        let mut w = Wave::default();
        w.fill(STARTS[4].1);
        assert_eq!((w.at(0.49), w.at(0.51)), (1.0, -1.0));
    }

    #[test]
    fn it_turns_as_often_as_it_should() {
        let mut l = Lfo::new(3);
        let s = Set { hz: 5.0, beats: 0.0, mode: 1, kind: 0, phase: 0.0, fade: 0.0, smooth: 0.0 };
        let w = Wave::default();
        let (mut last, mut ups) = (0.0, 0);
        for _ in 0..3000 {
            let y = l.step(&s, &w, 0.001, 0.0, 120.0);
            ups += (last < 0.0 && y >= 0.0) as u32;
            last = y;
        }
        assert!((14..=15).contains(&ups), "{ups}");
        for kind in 1..5 {
            let s = Set { kind, ..Set { hz: 5.0, beats: 0.0, mode: 0, kind: 0, phase: 0.0, fade: 0.0, smooth: 0.2 } };
            let all: Vec<f32> = (0..5000).map(|_| l.step(&s, &w, 0.001, 0.0, 120.0)).collect();
            let (low, high) = all.iter().fold((9f32, -9f32), |m, x| (m.0.min(*x), m.1.max(*x)));
            assert!(high - low > 0.5 && low >= -1.0 && high <= 1.0, "{kind}: {low} to {high}");
        }
    }
}
