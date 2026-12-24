//! A limiter that knows the future: it sees every peak some milliseconds before it comes, also
//! the ones between the samples, and has the gain down in time on a smooth way. A second, very
//! short one behind it takes care of what the first leaves over.

use super::bs1770::TruePeak;
use wright_dsp::{db, glide, to_db};

/// Longest look into the future.
pub const LONGEST: f32 = 0.005;

/// The smallest of the last values, without looking at all of them each time.
struct Least {
    ring: Vec<(u32, f32)>,
    first: usize,
    count: usize,
    now: u32,
}

impl Least {
    fn new(longest: usize) -> Self {
        Self { ring: vec![(0, 1.0); (longest + 2).next_power_of_two()], first: 0, count: 0, now: 0 }
    }

    #[inline]
    fn push(&mut self, x: f32, window: usize) -> f32 {
        let mask = self.ring.len() - 1;
        self.now = self.now.wrapping_add(1);
        while self.count > 0 && self.ring[(self.first + self.count - 1) & mask].1 >= x {
            self.count -= 1;
        }
        while self.count > 0 && self.now.wrapping_sub(self.ring[self.first].0) >= window as u32 {
            self.first = (self.first + 1) & mask;
            self.count -= 1;
        }
        self.ring[(self.first + self.count) & mask] = (self.now, x);
        self.count += 1;
        self.ring[self.first].1
    }
}

/// Mean of the last values.
struct Mean {
    ring: Vec<f64>,
    at: usize,
    len: usize,
    sum: f64,
}

impl Mean {
    fn new(longest: usize) -> Self {
        Self { ring: vec![1.0; longest.max(1)], at: 0, len: 1, sum: 1.0 }
    }

    fn set(&mut self, len: usize) {
        let len = len.clamp(1, self.ring.len());
        if len != self.len {
            let size = self.ring.len();
            self.len = len;
            self.sum = (1..=len).map(|k| self.ring[(self.at + size - k) % size]).sum();
        }
    }

    #[inline]
    fn push(&mut self, x: f64) -> f64 {
        let size = self.ring.len();
        let old = self.at + size - self.len;
        self.sum += x - self.ring[if old >= size { old - size } else { old }];
        self.ring[self.at] = x;
        self.at += 1;
        if self.at == size {
            // Adding and taking away for hours would leave crumbs.
            self.at = 0;
            self.sum = (0..self.len).map(|k| self.ring[size - 1 - k]).sum();
        }
        self.sum / self.len as f64
    }
}

/// Turns gains that are needed at once into a smooth gain that is there in time.
struct Way {
    least: Least,
    a: Mean,
    b: Mean,
    late: Vec<f32>,
    at: usize,
    ahead: usize,
    longest: usize,
}

impl Way {
    fn new(longest: usize) -> Self {
        let longest = longest.max(4);
        Self {
            least: Least::new(longest + 2),
            a: Mean::new(longest),
            b: Mean::new(longest),
            late: vec![1.0; longest + 1],
            at: 0,
            ahead: 0,
            longest,
        }
    }

    fn set(&mut self, ahead: usize) {
        let ahead = ahead.clamp(2, self.longest);
        if ahead != self.ahead {
            self.ahead = ahead;
            self.a.set(ahead / 2 + 1);
            self.b.set(ahead - ahead / 2 + 1);
        }
    }

    /// The answer belongs to the sample `longest` ago.
    #[inline]
    fn push(&mut self, gain: f32) -> f32 {
        // One more than needed, because a peak between two samples needs both of them down.
        let m = self.least.push(gain, self.ahead + 2);
        let y = self.b.push(self.a.push(m as f64)) as f32;
        let size = self.late.len();
        self.late[self.at] = y;
        let back = (self.at + size - (self.longest - self.ahead)) % size;
        let out = self.late[back];
        self.at = if self.at + 1 == size { 0 } else { self.at + 1 };
        out
    }
}

/// What makes a kind of limiting.
#[derive(Clone, Copy)]
pub struct Manner {
    /// How much of the work the slow part does, which cannot be heard as easily.
    pub share: f32,
    /// How fast it lets go after a single peak, in seconds.
    pub fast: f32,
    pub hold: f32,
    /// Lets go slower the more there is to do.
    pub calm: f32,
    /// How much of a short peak is left to the second limiter, in dB. Keeps hits sharp.
    pub sharp: f32,
}

#[derive(Clone, Copy)]
pub struct Set {
    pub manner: Manner,
    /// In dB.
    pub ceiling: f32,
    pub between: bool,
    pub ahead: f32,
    pub attack: f32,
    pub release: f32,
    pub link_fast: f32,
    pub link_slow: f32,
}

struct Side {
    peak: TruePeak,
    second: TruePeak,
    /// Follows the peaks from above, for the slow part.
    top: f32,
    slow: f32,
    fast: f32,
    held: f32,
    way: Way,
    guard: Way,
    guarded: f32,
}

pub struct Limiter {
    rate: f32,
    sides: [Side; 2],
    past: Vec<[f32; 2]>,
    at: usize,
    middle: Vec<[f32; 2]>,
    middle_at: usize,
    longest: usize,
    guard: usize,
}

/// Level in dB above the ceiling. Quiet samples are not worth a logarithm.
#[inline]
fn above(peak: f32, ceiling: f32, limit: f32) -> f32 {
    if peak > limit { (to_db(peak) - ceiling).max(0.0) } else { 0.0 }
}

impl Limiter {
    pub fn new(rate: f32) -> Self {
        let longest = (LONGEST * rate).round() as usize;
        let guard = (0.0007 * rate).round() as usize;
        let side = || Side {
            peak: TruePeak::default(),
            second: TruePeak::default(),
            top: 0.0,
            slow: 0.0,
            fast: 0.0,
            held: 0.0,
            way: Way::new(longest),
            guard: Way::new(guard),
            guarded: 1.0,
        };
        let mut l = Self {
            rate,
            sides: [side(), side()],
            past: vec![[0.0; 2]; longest + TruePeak::DELAY + 1],
            at: 0,
            middle: vec![[0.0; 2]; guard + TruePeak::DELAY + 1],
            middle_at: 0,
            longest,
            guard,
        };
        for s in &mut l.sides {
            s.guard.set(guard);
        }
        l
    }

    pub fn latency(rate: f32) -> usize {
        (LONGEST * rate).round() as usize + (0.0007 * rate).round() as usize + 2 * TruePeak::DELAY
    }

    /// `key` is what decides, usually the sound itself. Gives back the most that was taken away
    /// on each side, in dB.
    pub fn run(&mut self, buf: &mut [[f64; 2]], key: Option<&[[f64; 2]]>, set: &Set) -> [f32; 2] {
        let rate = self.rate;
        let m = set.manner;
        let ceiling = set.ceiling - 0.01;
        let limit = db(ceiling);
        let ahead = (set.ahead * rate) as usize;
        for s in &mut self.sides {
            s.way.set(ahead);
        }
        let (attack, release) = (glide(set.attack, rate), glide(set.release, rate));
        let fall = glide(0.015, rate);
        let hold = m.hold * rate;
        let quick = 1.0 / (m.fast * (set.release / 0.2).clamp(0.1, 6.0).sqrt() * rate).max(1.0);
        let guard_release = glide(0.004, rate);
        let mut least = [1f32; 2];
        for (i, x) in buf.iter_mut().enumerate() {
            let k = key.map_or(*x, |k| k[i]);
            let mut need = [0f32; 2];
            for c in 0..2 {
                let t = self.sides[c].peak.push(k[c] as f32);
                let on = self.sides[c].peak.middle();
                need[c] = above(if set.between { t.max(on) } else { on }, ceiling, limit);
            }
            let most = need[0].max(need[1]);
            let mut gains = [1f32; 2];
            if most > 0.0 || self.sides.iter().any(|s| s.fast > 1e-4 || s.slow > 1e-4 || s.top > 1e-4) {
                for c in 0..2 {
                    let own = need[c];
                    let s = &mut self.sides[c];
                    let slowly = own + (most - own) * set.link_slow;
                    let now = own + (most - own) * set.link_fast;
                    s.top = if slowly > s.top { slowly } else { s.top + (slowly - s.top) * fall };
                    s.slow += (s.top - s.slow) * if s.top > s.slow { attack } else { release };
                    let base = s.slow * m.share;
                    // Short peaks may leave a little to the second limiter.
                    let now = (now - m.sharp * (now / 3.0).min(1.0)).max(base);
                    if now >= s.fast {
                        s.fast = now;
                        s.held = hold;
                    } else if s.held > 0.0 {
                        s.held -= 1.0;
                    } else {
                        s.fast += (base - s.fast) * (quick / (1.0 + m.calm * s.slow / 6.0)).min(1.0);
                    }
                    gains[c] = db(-s.fast);
                }
            }
            let size = self.past.len();
            self.past[self.at] = [x[0] as f32, x[1] as f32];
            let old = self.past[(self.at + size - self.longest - TruePeak::DELAY) % size];
            self.at = (self.at + 1) % size;
            let mut half = [0f32; 2];
            for c in 0..2 {
                gains[c] = self.sides[c].way.push(gains[c]);
                half[c] = old[c] * gains[c];
            }
            // The second one, always for both sides alike, sees the real result of the first.
            let mut p = 0f32;
            for c in 0..2 {
                let t = self.sides[c].second.push(half[c]);
                let on = self.sides[c].second.middle();
                p = p.max(if set.between { t.max(on) } else { on });
            }
            let want = if p > limit { limit / p } else { 1.0 };
            let size = self.middle.len();
            self.middle[self.middle_at] = half;
            let old = self.middle[(self.middle_at + size - self.guard - TruePeak::DELAY) % size];
            self.middle_at = (self.middle_at + 1) % size;
            let s = &mut self.sides[0];
            s.guarded = want.min(s.guarded + (1.0 - s.guarded) * guard_release);
            let g = s.guard.push(s.guarded);
            for c in 0..2 {
                least[c] = least[c].min(gains[c] * g);
                x[c] = (old[c] * g) as f64;
            }
        }
        least.map(to_db)
    }
}

pub const MANNERS: [Manner; 8] = [
    // Clear, Punch, Open, Even, Loud, Dense, Glue, Safe.
    Manner { share: 0.55, fast: 0.060, hold: 0.004, calm: 1.0, sharp: 0.0 },
    Manner { share: 0.40, fast: 0.028, hold: 0.002, calm: 0.6, sharp: 1.4 },
    Manner { share: 0.72, fast: 0.090, hold: 0.004, calm: 0.8, sharp: 0.7 },
    Manner { share: 0.60, fast: 0.045, hold: 0.003, calm: 1.0, sharp: 0.3 },
    Manner { share: 0.30, fast: 0.014, hold: 0.001, calm: 0.4, sharp: 1.8 },
    Manner { share: 0.10, fast: 0.007, hold: 0.001, calm: 0.2, sharp: 0.8 },
    Manner { share: 0.88, fast: 0.150, hold: 0.005, calm: 1.0, sharp: 0.0 },
    Manner { share: 0.50, fast: 0.220, hold: 0.012, calm: 1.5, sharp: 0.0 },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smallest_and_the_mean() {
        let mut rng = wright_dsp::Rng::new(3);
        let x: Vec<f32> = (0..3000).map(|_| rng.unit()).collect();
        let (mut l, mut m) = (Least::new(40), Mean::new(40));
        m.set(17);
        for k in 0..x.len() {
            let (a, b) = (l.push(x[k], 25), m.push(x[k] as f64));
            if k > 40 {
                assert_eq!(a, x[k - 24..=k].iter().copied().fold(9.0, f32::min));
                let mean = x[k - 16..=k].iter().map(|x| *x as f64).sum::<f64>() / 17.0;
                assert!((b - mean).abs() < 1e-9);
            }
        }
    }
}
