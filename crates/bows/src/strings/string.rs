//! One string under a bow, after McIntyre, Schumacher and Woodhouse: two pieces of string, on
//! either side of the bow, carry waves to the bridge and to the finger. Where the bow touches,
//! rosin sticks and slips.

use super::bank::{Ring, Swing};
use crate::line::Line;
use wright_dsp::{Rng, corner};

/// How the hair and the rosin rub: strength of sticking, of fast slipping, and the speed at which
/// one turns into the other, in metres per second.
#[derive(Clone, Copy, Debug)]
pub struct Rosin {
    pub stick: f32,
    pub slip: f32,
    pub speed: f32,
}

/// What the player does at this moment.
#[derive(Clone, Copy, Debug, Default)]
pub struct Touch {
    /// Metres per second, negative for an up-bow.
    pub speed: f32,
    /// Bow force divided by twice the wave resistance of the string.
    pub force: f32,
    /// Roughness of hair and rosin, 0 to 1.
    pub rough: f32,
}

/// What a string does with the waves on it.
#[derive(Clone, Copy, Debug)]
pub struct Loss {
    /// Share of a wave that comes back from the bridge and from the finger.
    pub keep: f32,
    /// Coefficients of the two low-passes, 1 lets everything through.
    pub bridge: f32,
    pub finger: f32,
    /// How easily the string rolls under the bow, compared with how easily it moves, and how fast
    /// it winds back.
    pub roll: f32,
    pub unwind: f32,
    /// `1 / (1 + roll)`.
    pub stiff: f32,
}

#[derive(Clone)]
pub struct BowedString {
    nut: Line,
    bridge: Line,
    low: [f32; 2],
    sticks: bool,
    noise: [f32; 2],
    wound: f32,
    /// Samples since the string last let go of the hair, and a running measure of the period.
    since: f32,
    count: u32,
    span: f32,
    goal: f32,
    /// How much shorter the string has to be than calculated, learned by listening.
    pub ear: f32,
}

impl BowedString {
    pub fn new(longest: usize) -> Self {
        Self {
            nut: Line::new(longest),
            // The bow never comes further than the middle of the string.
            bridge: Line::new((longest + 8) / 2 - 8),
            low: [0.0; 2],
            sticks: true,
            noise: [0.0; 2],
            wound: 0.0,
            since: 0.0,
            count: 0,
            span: 0.0,
            goal: 0.0,
            ear: 1.0,
        }
    }

    /// Goes on with the movement of a string with longer or shorter memory.
    pub fn follow(&mut self, old: &Self) {
        let Self { nut, bridge, low, sticks, noise, wound, since, count, span, goal, ear } = old;
        self.nut.follow(nut);
        self.bridge.follow(bridge);
        (self.low, self.sticks, self.noise, self.wound, self.since) = (*low, *sticks, *noise, *wound, *since);
        (self.count, self.span, self.goal, self.ear) = (*count, *span, *goal, *ear);
    }

    pub fn clear(&mut self) {
        self.nut.clear();
        self.bridge.clear();
        self.low = [0.0; 2];
        self.sticks = true;
        self.forget();
    }

    /// Makes room for a round of `period` samples.
    pub fn fit(&mut self, period: f32, place: f32) {
        self.bridge.fit((period * place) as usize + 2);
        self.nut.fit((period * (1.0 - place)) as usize + 2);
    }

    /// Starts to listen anew.
    pub fn forget(&mut self) {
        self.span = 0.0;
        self.goal = 0.0;
        self.count = 0;
        self.since = 0.0;
    }

    /// Delay of the two low-passes for the fundamental, in samples.
    pub fn filter_delay(l: &Loss, period: f32) -> f32 {
        let w = std::f32::consts::TAU / period;
        let one = |k: f32| {
            let p = 1.0 - k;
            (p * w.sin()).atan2(1.0 - p * w.cos()) / w
        };
        one(l.bridge) + one(l.finger)
    }

    /// Lets the string go from a triangle, as a finger does: `place` is the share of the string
    /// between finger and bridge, `soft` the width of the finger in samples.
    pub fn pluck(&mut self, period: f32, place: f32, amount: f32, soft: f32, mix: f32) {
        let near = (period * place).max(2.0);
        let far = (period - near).max(2.0);
        self.fit(period, place);
        let (steep, flat) = (amount * (1.0 - place), -amount * place);
        // Where one slope turns into the other, the flesh makes it round.
        let edge = |age: f32, len: f32| {
            let d = age.min(len - age) + 0.5 * soft;
            let t = (d / soft.max(1.0)).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        };
        for j in 0..=(near as usize + 3) {
            let i = self.bridge.at.wrapping_sub(j) & self.bridge.mask;
            let new = flat + (steep - flat) * edge(j as f32, near);
            self.bridge.data[i] = self.bridge.data[i] * (1.0 - mix) + new;
        }
        for j in 0..=(far as usize + 3) {
            let i = self.nut.at.wrapping_sub(j) & self.nut.mask;
            let new = -(flat + (steep - flat) * (1.0 - edge(j as f32, far)));
            self.nut.data[i] = self.nut.data[i] * (1.0 - mix) + new;
        }
    }

    /// Hits the string at `place`: a short push of `width` samples.
    pub fn strike(&mut self, amount: f32, width: f32) {
        let n = width.max(2.0) as usize;
        self.bridge.fit(n);
        self.nut.fit(n);
        for j in 0..n {
            let w = (std::f32::consts::PI * (j as f32 + 0.5) / n as f32).sin();
            let (a, b) = (self.bridge.at.wrapping_sub(j) & self.bridge.mask, self.nut.at.wrapping_sub(j) & self.nut.mask);
            self.bridge.data[a] += amount * w;
            self.nut.data[b] += amount * w;
        }
    }

    /// One sample. `period` is the length of a whole round trip in samples without the delay of the
    /// losses, `wanted` the one that should be heard, `place` the share of it
    /// between bow and bridge. Returns the force on the bridge.
    #[inline]
    pub fn tick(&mut self, period: f32, wanted: f32, place: f32, t: &Touch, rosin: &Rosin, l: &Loss, rng: &mut Rng) -> f32 {
        let near = (period * place).max(2.0);
        let far = (period - near).max(2.0);
        // What is read was written one step ago.
        let a = self.bridge.read(near - 1.0);
        let b = self.nut.read(far - 1.0);
        self.low[0] += (a - self.low[0]) * l.bridge;
        self.low[1] += (b - self.low[1]) * l.finger;
        let from_bridge = -self.low[0] * l.keep;
        let from_nut = -self.low[1] * l.keep;
        let free = from_bridge + from_nut;
        let mut push = 0.0;
        if t.force > 0.0 {
            self.noise[0] += (rng.both() - self.noise[0]) * 0.35;
            let force = t.force * (1.0 + t.rough * self.noise[0]) * (1.0 + l.roll);
            let want = t.speed - free + l.roll * self.wound;
            let sign = if want < 0.0 { -1.0 } else { 1.0 };
            let w = want * sign;
            let was = self.sticks;
            if self.sticks {
                self.sticks = w <= force * rosin.stick;
            }
            let mut moved = w;
            if !self.sticks {
                // The slipping speed that fits both the string and the rubbing.
                let a = w - force * rosin.slip;
                let half = 0.5 * (a - rosin.speed);
                let d = half * half + rosin.speed * (w - force * rosin.stick);
                if d >= 0.0 && half + d.sqrt() > 0.0 {
                    moved = w - (half + d.sqrt());
                } else {
                    self.sticks = true;
                }
            }
            push = sign * moved * l.stiff;
            self.wound += (push - self.wound) * l.unwind;
            self.since += 1.0;
            if was && !self.sticks {
                self.listen(wanted);
            }
        } else {
            self.sticks = true;
            self.wound = 0.0;
        }
        let quiet = |x: f32| if x.abs() < 1e-15 { 0.0 } else { x };
        self.nut.push(quiet(from_bridge + push));
        self.bridge.push(quiet(from_nut + push));
        self.low[0]
    }

    /// Lends the string to the bank for a slice.
    pub fn lend(&mut self) -> (Ring<'_>, Ring<'_>, Swing) {
        let (nut, a) = self.nut.ring();
        let (bridge, b) = self.bridge.ring();
        (
            Ring { data: nut, at: a },
            Ring { data: bridge, at: b },
            Swing { low: self.low, sticks: self.sticks, noise: self.noise[0], wound: self.wound, since: self.since, ..Swing::default() },
        )
    }

    pub fn take_back(&mut self, s: &Swing, at: [usize; 2]) {
        (self.nut.at, self.bridge.at) = (at[0], at[1]);
        (self.low, self.sticks, self.noise[0], self.wound) = (s.low, s.sticks, s.noise, s.wound);
        for (since, wanted) in &s.slips[..s.slipped.min(4)] {
            self.since = *since;
            self.listen(*wanted);
        }
        self.since = s.since;
    }

    /// Compares the time between slips with the length that was asked for.
    fn listen(&mut self, wanted: f32) {
        // A second slip within one round belongs to the first.
        if self.since < wanted * 0.6 {
            return;
        }
        if self.since > wanted * 1.4 {
            self.count = 0;
            self.span = 0.0;
            self.goal = 0.0;
        } else {
            self.count += 1;
            self.span += self.since;
            self.goal += wanted;
        }
        self.since = 0.0;
    }

    /// Corrects the length by what was heard during at least `samples`.
    pub fn tune(&mut self, samples: f32) {
        if self.span < samples || self.count < 3 {
            return;
        }
        let off = self.goal / self.span;
        // Whoever is further off than two thirds of a half tone hears something else. A finger that
        // comes from an open string starts up to 40 cents away.
        if (off - 1.0).abs() < 0.038 {
            self.ear = (self.ear * off.powf(0.7)).clamp(0.965, 1.015);
        }
        self.span = 0.0;
        self.goal = 0.0;
        self.count = 0;
    }

    pub fn is_quiet(&self) -> bool {
        self.low[0].abs() + self.low[1].abs() < 1e-6
    }
}

/// Coefficient of a one-pole low-pass that keeps its corner at any rate.
pub fn low(freq: f32, rate: f32) -> f32 {
    corner(freq, rate)
}
