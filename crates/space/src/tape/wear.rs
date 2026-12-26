//! What motors and time do: wobble, holes in the tape, a tape that stops.

use crate::kit::{Drift, Ring};
use wright_core::SLICE;
use wright_dsp::osc::sine;
use wright_dsp::store::Reach;
use wright_dsp::{Pole, Rng, corner, db, mix};

/// Samples to each side that a swing of `cents` at `freq` needs.
pub fn reach(cents: f32, freq: f32, rate: f32) -> f32 {
    ((cents / 1200.0).exp2() - 1.0) / (std::f32::consts::TAU * freq) * rate
}

/// Speed that is not steady.
pub struct Wobble {
    ring: Reach<[Ring; 2]>,
    wow: f32,
    flutter: f32,
    chance: [Drift; 4],
    last: [f32; 2],
}

pub struct Unsteady {
    /// Cents and turns per second.
    pub wow: (f32, f32),
    pub flutter: (f32, f32),
    /// 0 turns evenly, 1 wanders by chance.
    pub chance: f32,
    /// How different left and right are, 0 to 1.
    pub apart: f32,
}

impl Wobble {
    pub fn new(rate: f32) -> Self {
        Self { ring: Reach::new((0.35 * rate) as usize), wow: 0.0, flutter: 0.0, chance: [31, 32, 33, 34].map(Drift::new), last: [0.0; 2] }
    }

    /// Returns how far the left channel is off now, in seconds, for the picture.
    pub fn run(&mut self, u: &Unsteady, l: &mut [f32], r: &mut [f32], rate: f32) -> f32 {
        let n = l.len();
        let now = n as f32 / rate;
        self.wow = (self.wow + u.wow.1 * now).fract();
        self.flutter = (self.flutter + u.flutter.1 * now).fract();
        let far = [reach(u.wow.0, u.wow.1, rate), reach(u.flutter.0, u.flutter.1, rate)];
        // The random way: a smooth step between two values is 1.5 times as fast as its mean.
        let steps = [2.2 * u.wow.1, 2.2 * u.flutter.1];
        let wide = [far[0] * std::f32::consts::TAU / (1.5 * 2.2 * 1.3), far[1] * std::f32::consts::TAU / (1.5 * 2.2 * 1.3)];
        let c: [f32; 4] = std::array::from_fn(|k| self.chance[k].step(steps[k % 2] * now));
        let middle = far[0].max(wide[0] * u.chance) + far[1].max(wide[1] * u.chance) + SLICE as f32 + 12.0;
        let mut off = 0.0;
        // The tape swings as far to one side as to the other.
        let room = (2.0 * middle).max(self.last[0]).max(self.last[1]) as usize + 6 * SLICE;
        let Some(rings) = self.ring.need(room) else { return off };
        for (ear, x) in [l, r].into_iter().enumerate() {
            let p = ear as f32 * 0.25 * u.apart;
            let lone = if ear == 0 { 0.0 } else { u.apart };
            let even = far[0] * sine((self.wow + p).fract()) + far[1] * sine((self.flutter + p).fract());
            let odd = wide[0] * mix(c[0], c[2], lone) + wide[1] * mix(c[1], c[3], lone);
            let goal = middle + mix(even, odd, u.chance);
            if self.last[ear] == 0.0 {
                self.last[ear] = goal;
            }
            // Knobs that are turned must not tear the tape.
            let new = self.last[ear] + (goal - self.last[ear]).clamp(-0.5 * n as f32, 0.5 * n as f32);
            rings[ear].push(x);
            // The slice was just written, so the delay counts from its end.
            rings[ear].bend(self.last[ear] + n as f32, new + n as f32, x);
            self.last[ear] = new;
            if ear == 0 {
                off = (new - middle) / rate;
            }
        }
        off
    }

    pub fn clear(&mut self) {
        self.ring.clear();
    }

    /// It is switched off.
    pub fn rest(&mut self) {
        self.ring.rest();
    }
}

/// A tape that has lost some of its coat.
pub struct Worn {
    ring: Reach<[Ring; 2]>,
    rng: Rng,
    /// The hole that passes now: place 0 to 1, length in s, depth, side.
    hole: (f32, f32, f32, f32),
    ripple: [Drift; 2],
    skew: Drift,
    gain: [f32; 2],
    dull: [[Pole; 2]; 2],
    shift: [f32; 2],
    print: [Pole; 2],
}

pub struct Wear {
    /// Ups and downs of the level.
    pub level: f32,
    /// Holes: how many (0 to 1), how long in seconds.
    pub holes: f32,
    pub long: f32,
    /// Lost treble, 0 to 1.
    pub dull: f32,
    /// Crooked head: left and right come at different times.
    pub skew: f32,
    /// The layer below shines through, and whether it ever may with this setting.
    pub print: f32,
    pub prints: bool,
}

impl Worn {
    pub fn new(rate: f32) -> Self {
        Self {
            ring: Reach::new((1.3 * rate) as usize),
            rng: Rng::new(5),
            hole: (1.0, 0.1, 0.0, 0.0),
            ripple: [Drift::new(51), Drift::new(52)],
            skew: Drift::new(53),
            gain: [1.0; 2],
            dull: Default::default(),
            shift: [0.0; 2],
            print: Default::default(),
        }
    }

    pub fn clear(&mut self) {
        self.ring.clear();
    }

    /// It is switched off.
    pub fn rest(&mut self) {
        self.ring.rest();
    }

    /// Returns how much is left at the head, for the picture.
    pub fn run(&mut self, w: &Wear, l: &mut [f32], r: &mut [f32], rate: f32) -> f32 {
        let n = l.len();
        let now = n as f32 / rate;
        // The same delay for every length of slice.
        let least = SLICE as f32 + 8.0;
        let old = (1.1 * rate) as usize;
        // Holes come by chance, more often and deeper with the knob.
        if self.hole.0 >= 1.0 {
            let per = 0.25 + 5.5 * w.holes * w.holes;
            if w.holes > 0.005 && self.rng.unit() < per * now {
                self.hole =
                    (0.0, w.long * (0.35 + 1.3 * self.rng.unit()), w.holes.sqrt() * (0.35 + 0.65 * self.rng.unit()), self.rng.both());
            }
        } else {
            self.hole.0 += now / self.hole.1.max(0.004);
        }
        let shape = if self.hole.0 < 1.0 { (0.5 - 0.5 * (std::f32::consts::TAU * self.hole.0).cos()).sqrt() } else { 0.0 };
        let crooked = w.skew * self.skew.step(0.6 * now) * 0.0009 * rate;
        let far = if w.prints { old } else { (0.0009 * rate) as usize };
        let Some(rings) = self.ring.need(far + 6 * SLICE) else { return 0.0 };
        rings[0].push(l);
        rings[1].push(r);
        let mut left = 0.0;
        for (ear, x) in [l, r].into_iter().enumerate() {
            // Both channels lie on the same tape, but a hole is seldom as wide as both.
            let side = (1.0 - (if ear == 0 { self.hole.3 } else { -self.hole.3 }).max(0.0) * 0.8).max(0.0);
            let lost = (self.hole.2 * shape * side).min(0.985);
            let goal = (1.0 - lost) * db(5.0 * w.level * (self.ripple[ear].step(9.0 * now) - 0.4));
            let shift = if ear == 0 { crooked.max(0.0) } else { (-crooked).max(0.0) };
            let from = self.shift[ear];
            self.shift[ear] = shift;
            if from > 0.0 || shift > 0.0 {
                rings[ear].bend(least + n as f32 + from, least + n as f32 + shift, x);
            } else {
                rings[ear].read(least as usize + n, x);
            }
            let top = 20_000.0 * (1.0 - 0.96 * w.dull) * (1.0 - 0.94 * lost).max(0.03);
            let c = corner(top, rate);
            let g0 = std::mem::replace(&mut self.gain[ear], goal);
            for (i, v) in x.iter_mut().enumerate() {
                let y = if top < 19_000.0 {
                    let a = self.dull[ear][0].low(*v, c);
                    self.dull[ear][1].low(a, c)
                } else {
                    *v
                };
                *v = y * mix(g0, goal, i as f32 / n as f32);
            }
            left += 0.5 * goal;
            if w.print > 0.005 {
                // One turn of the reel later, quiet and without treble.
                let mut turn = [0f32; SLICE];
                rings[ear].read(old, &mut turn[..n]);
                let (c, g) = (corner(2400.0, rate), db(-44.0 + 30.0 * w.print));
                for (v, y) in x.iter_mut().zip(&turn) {
                    *v += self.print[ear].low(*y, c) * g;
                }
            }
        }
        left
    }
}

/// How a tape comes to a stand and starts again.
pub struct Halt {
    ring: Reach<[Ring; 2]>,
    speed: f32,
    /// 0 to 1 on the way down or up.
    way: f32,
    behind: f32,
    /// Share of the old tape while the present comes back.
    fade: f32,
    state: State,
    tone: [Pole; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Runs,
    Slows,
    Stands,
    Starts,
    Returns,
}

impl Halt {
    pub fn new(rate: f32) -> Self {
        Self {
            ring: Reach::new((10.0 * rate) as usize),
            speed: 1.0,
            way: 0.0,
            behind: 8.0,
            fade: 0.0,
            state: State::Runs,
            tone: Default::default(),
        }
    }

    /// Speed of the tape, 1 when it runs.
    pub fn speed(&self) -> f32 {
        self.speed
    }

    /// `bend` says whether the motor gives up at once (-1) or at the end (1).
    pub fn run(&mut self, stop: bool, times: (f32, f32), bend: f32, l: &mut [f32], r: &mut [f32], rate: f32) {
        let n = l.len();
        // A tape that stops falls back from the present, always slower than the present goes on, so
        // it needs no more than it will read in the next moment.
        let runs = self.state == State::Runs && !stop;
        let far = if runs || self.state == State::Stands { 0.0 } else { self.behind + 4000.0 };
        if let Some(rings) = self.ring.need(far as usize + 4 * SLICE) {
            rings[0].push(l);
            rings[1].push(r);
        }
        if runs {
            return;
        }
        let k = (1.6 * -bend).exp2();
        match (self.state, stop) {
            (State::Runs | State::Returns, true) => {
                self.state = State::Slows;
                self.way = 0.0;
                if self.fade == 0.0 {
                    self.behind = 8.0;
                }
            }
            (State::Starts, true) => {
                self.state = State::Slows;
                self.way = 1.0 - self.speed.powf(1.0 / k);
            }
            (State::Stands, false) => {
                self.state = State::Starts;
                self.way = 0.0;
                self.behind = 8.0;
            }
            (State::Slows, false) => {
                self.state = State::Starts;
                self.way = self.speed.powf(1.0 / k);
            }
            _ => {}
        }
        let now = n as f32 / rate;
        let was = self.speed;
        let share = self.fade;
        match self.state {
            State::Slows => {
                self.way = (self.way + now / times.0.max(0.01)).min(1.0);
                self.speed = (1.0 - self.way).powf(k);
                self.fade = (self.fade + now / 0.004).min(1.0);
                if self.way >= 1.0 {
                    self.state = State::Stands;
                }
            }
            State::Stands => {
                self.speed = 0.0;
                self.fade = 1.0;
                l.fill(0.0);
                r.fill(0.0);
                return;
            }
            State::Starts => {
                self.way = (self.way + now / times.1.max(0.01)).min(1.0);
                self.speed = self.way.powf(k);
                self.fade = 1.0;
                if self.way >= 1.0 {
                    self.state = State::Returns;
                }
            }
            State::Returns => {
                self.speed = 1.0;
                self.fade = (self.fade - now / 0.04).max(0.0);
                if self.fade == 0.0 {
                    self.state = State::Runs;
                    self.behind = 8.0;
                }
            }
            State::Runs => {}
        }
        let Some(rings) = self.ring.peek() else { return };
        let most = rings[0].longest() as f32 - 2.0 * SLICE as f32;
        let from = self.behind;
        self.behind = (from + (1.0 - 0.5 * (was + self.speed)) * n as f32).min(most);
        // A slow tape gives less, and hardly any treble.
        let loud = |s: f32| (4.0 * s).min(1.0);
        let c = corner(20_000.0 * self.speed.max(0.01).powf(0.8), rate);
        for (ear, x) in [l, r].into_iter().enumerate() {
            let mut old = [0f32; SLICE];
            rings[ear].bend(from + n as f32, self.behind + n as f32, &mut old[..n]);
            for (i, v) in x.iter_mut().enumerate() {
                let t = (i + 1) as f32 / n as f32;
                let y = if self.speed < 0.98 { self.tone[ear].low(old[i], c) } else { self.tone[ear].low(old[i], 1.0) };
                *v = mix(*v, y * mix(loud(was), loud(self.speed), t), mix(share, self.fade, t));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tape_that_stops_and_starts() {
        let rate = 48_000.0;
        let mut h = Halt::new(rate);
        let mut phase = 0f32;
        let mut out = Vec::new();
        for k in 0..6000 {
            let mut l: Vec<f32> = (0..32)
                .map(|_| {
                    phase = (phase + 440.0 / rate).fract();
                    0.5 * sine(phase)
                })
                .collect();
            let mut r = l.clone();
            let t = k as f32 * 32.0 / rate;
            h.run((1.0..2.0).contains(&t), (0.5, 0.3), 0.0, &mut l, &mut r, rate);
            out.extend(l);
        }
        let at = |t: f32| (t * rate) as usize;
        let peak = |a: f32, b: f32| out[at(a)..at(b)].iter().fold(0f32, |m, x| m.max(x.abs()));
        let ups = |a: f32, b: f32| out[at(a)..at(b)].windows(2).filter(|w| w[0] <= 0.0 && w[1] > 0.0).count();
        assert!(peak(1.55, 1.95) < 1e-4, "it does not stand still");
        assert!(ups(1.2, 1.3) < 32 && ups(1.2, 1.3) > 18, "{} waves on the way down", ups(1.2, 1.3));
        assert!((peak(2.6, 3.0) - 0.5).abs() < 0.01 && ups(2.6, 3.0).abs_diff(176) <= 1);
        // Nothing jumps.
        let jump = out.windows(2).fold(0f32, |m, w| m.max((w[1] - w[0]).abs()));
        assert!(jump < 0.06, "a jump of {jump}");
    }
}
