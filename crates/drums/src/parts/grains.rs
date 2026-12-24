//! Things made of many small hits: the pulse of a stick, beads in a shaker, jingles, and the
//! wires under a snare drum.

use wright_dsp::{Pole, Rng, corner};

/// Forces that sticks, hands and beaters put into something while they touch it.
#[derive(Clone, Default)]
pub struct Blows {
    all: [Blow; 8],
    next: usize,
    pub busy: bool,
}

#[derive(Clone, Copy, Default)]
struct Blow {
    /// Samples until it starts (negative) or since it has.
    at: f32,
    len: f32,
    level: f32,
}

impl Blows {
    /// `wait` and `len` in samples. The sum of the force is `level`, however long it takes.
    pub fn add(&mut self, wait: f32, len: f32, level: f32) {
        self.all[self.next] = Blow { at: -wait.max(0.0), len: len.max(1.5), level };
        self.next = (self.next + 1) % self.all.len();
        self.busy = true;
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Adds the force of the next samples. Returns whether there was any.
    pub fn fill(&mut self, out: &mut [f32]) -> bool {
        if !self.busy {
            return false;
        }
        let n = out.len() as f32;
        let mut busy = false;
        for b in &mut self.all {
            if b.level == 0.0 {
                continue;
            }
            busy = true;
            if b.at + n > 0.0 {
                // Quick rise, slower fall: the skin throws the stick back. What lies between two
                // samples is summed exactly, so that a short blow is as strong at every rate.
                let sum = |u: f32| {
                    let u = u.clamp(0.0, 1.0);
                    u * u * (6.0 - 8.0 * u + 3.0 * u * u)
                };
                let mut before = sum(b.at / b.len);
                for (k, o) in out.iter_mut().enumerate() {
                    let now = sum((b.at + k as f32 + 1.0) / b.len);
                    *o += b.level * (now - before);
                    before = now;
                }
            }
            b.at += n;
            if b.at >= b.len {
                b.level = 0.0;
            }
        }
        self.busy = busy;
        busy
    }
}

/// Many small bodies that hit something: beads, jingles, seeds. Their number and energy decide
/// how often, and chance decides when.
#[derive(Clone)]
pub struct Rattle {
    energy: f32,
    /// What is still being put in: per sample, and for how many samples.
    feed: (f32, f32),
    grit: f32,
    rng: Rng,
}

impl Rattle {
    pub fn new(seed: u32) -> Self {
        Self { energy: 0.0, feed: (0.0, 0.0), grit: 0.0, rng: Rng::new(seed) }
    }

    /// Gives energy, spread over some samples: a stroke with a shaker takes time.
    pub fn push(&mut self, energy: f32, samples: f32) {
        let samples = samples.max(1.0);
        self.feed = (energy / samples, samples);
    }

    pub fn stop(&mut self) {
        self.energy = 0.0;
        self.feed = (0.0, 0.0);
        self.grit = 0.0;
    }

    pub fn is_quiet(&self) -> bool {
        self.energy < 1e-5 && self.feed.1 <= 0.0 && self.grit < 1e-6
    }

    /// `keep` is what is left of the energy after a sample, `chance` the probability of a hit in
    /// one, `ring` what is left of the noise of a hit after a sample.
    #[inline]
    pub fn tick(&mut self, keep: f32, chance: f32, ring: f32) -> f32 {
        if self.feed.1 > 0.0 {
            self.energy += self.feed.0;
            self.feed.1 -= 1.0;
        }
        self.energy *= keep;
        if self.rng.unit() < chance {
            self.grit += self.energy * self.rng.unit();
        }
        let y = self.grit * self.rng.both();
        self.grit *= ring;
        y
    }
}

const STRANDS: usize = 20;

/// Snare wires. Each strand lies on the lower head, is thrown off when the head moves away
/// faster than it can follow, and rattles where it lands.
#[derive(Clone)]
pub struct Wires {
    place: [f32; STRANDS],
    speed: [f32; STRANDS],
    /// How the head moves where the strand lies, and how hard it is pulled back.
    share: [f32; STRANDS],
    pull: [f32; STRANDS],
    before: f32,
    grit: f32,
    body: [Pole; 2],
    air: Pole,
    top: Pole,
    rng: Rng,
    pub busy: bool,
}

impl Wires {
    pub fn new() -> Self {
        let mut rng = Rng::new(17);
        Self {
            place: [0.0; STRANDS],
            speed: [0.0; STRANDS],
            share: std::array::from_fn(|_| 0.55 + 0.6 * rng.unit()),
            pull: std::array::from_fn(|_| 0.25 + 1.5 * rng.unit()),
            before: 0.0,
            grit: 0.0,
            body: Default::default(),
            air: Pole::default(),
            top: Pole::default(),
            rng,
            busy: false,
        }
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }

    /// `head` is how far the lower head has moved. `tension` 0 (loose) to 1 (choked), `strands`
    /// how many of them are there, 0 to 1. Adds the noise of the wires to `out` and gives back
    /// what they do to the head in `back`.
    pub fn process(&mut self, head: &[f32], tension: f32, strands: f32, rate: f32, out: &mut [f32], back: &mut [f32]) {
        let dt = 48_000.0 / rate;
        // The stronger the wires are pulled, the sooner they are back, and the harder they land.
        let pull = 0.000_015 * 30f32.powf(tension) * dt * dt;
        let bounce = 0.55 - 0.35 * tension;
        let ring = (-1.0 / (rate * (0.0016 - 0.0009 * tension))).exp();
        let used = ((strands * STRANDS as f32).round() as usize).clamp(1, STRANDS);
        let (low, high, top) = (corner(700.0 + 700.0 * tension, rate), corner(4500.0, rate), corner(9500.0, rate));
        let scale = (rate / 48_000.0).sqrt() * 50.0 / (used as f32).sqrt();
        // A strand that only lies there is pulled on too, which must not count as landing.
        let floor = 4.0 * pull;
        let mut most = 0f32;
        for (t, h) in head.iter().enumerate() {
            let speed = *h - self.before;
            self.before = *h;
            let mut hit = 0.0;
            for k in 0..used {
                self.speed[k] -= pull * self.pull[k];
                self.place[k] += self.speed[k];
                let at = *h * self.share[k];
                if self.place[k] <= at {
                    let skin = speed * self.share[k];
                    let meet = skin - self.speed[k];
                    self.place[k] = at;
                    if meet > floor {
                        hit += meet;
                        self.speed[k] = skin + bounce * meet;
                    } else {
                        // It lies on the skin and still chatters a little.
                        self.speed[k] = skin;
                        hit += 0.05 * skin.abs();
                    }
                }
            }
            back[t] = -hit * 0.4;
            self.grit = (self.grit + hit / dt * (0.5 + self.rng.unit())) * ring;
            let x = self.grit * self.rng.both() * scale;
            // Coiled steel: no bass, and a slope at the very top.
            let rough = self.body[0].high(x, low);
            let y = self.top.low(self.body[1].low(self.air.high(rough, low), high), top);
            out[t] += y;
            most = most.max(y.abs()).max(self.grit);
        }
        self.busy = most > 1e-6;
    }
}
