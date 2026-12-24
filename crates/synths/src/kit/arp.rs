//! Plays the held keys one after another, or a drawn row of steps from one key. It follows the
//! beat of the song to the sample.

use super::rows;
use wright_core::{Event, Shared};
use wright_dsp::Rng;

pub const MODES: &[&str] = &["Up", "Down", "Up and down", "Down and up", "Inside out", "As played", "Chance", "Chord", "Newest key"];

rows! { $ A arp_defs {
    ON = switch("_on", "On", false),
    MODE = pick("_mode", "Order", crate::kit::arp::MODES, 0),
    RATE = pick("_rate", "Beat", wright_core::common::SYNC, 10),
    OCTAVES = whole("_octaves", "Octaves", 1.0, 4.0, 1.0),
    GATE = num("_gate", "Length", 0.05, 1.5, 0.6, wright_core::Unit::Percent),
    SWING = pct("_swing", "Swing", 0.0),
    STEPS = whole("_steps", "Steps", 1.0, 32.0, 16.0),
    CHANCE = pct("_chance", "Chance", 1.0),
    LATCH = switch("_latch", "Keep playing", false),
} }

pub const LONGEST: usize = 32;
/// Tables of the steps: loudness (0 is a rest), pitch, length and a free lane for movement.
pub const LANES: [(&str, f32, f32, f32); 4] =
    [("arp level", 0.0, 1.0, 0.8), ("arp pitch", -24.0, 24.0, 0.0), ("arp length", 0.0, 1.0, 0.5), ("arp move", -1.0, 1.0, 0.0)];

#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub mode: usize,
    pub beats: f32,
    pub octaves: usize,
    pub gate: f32,
    pub swing: f32,
    pub steps: usize,
    pub chance: f32,
    pub latch: bool,
}

impl Set {
    pub fn read(x: &[f32], at: usize) -> Self {
        let g = |k: A| x[at + k as usize];
        let beats = super::beats(g(A::RATE));
        Self {
            mode: g(A::MODE) as usize,
            beats: if beats > 0.0 { beats } else { 0.25 },
            octaves: g(A::OCTAVES).max(1.0) as usize,
            gate: g(A::GATE),
            swing: g(A::SWING),
            steps: (g(A::STEPS) as usize).clamp(1, LONGEST),
            chance: g(A::CHANCE),
            latch: g(A::LATCH) > 0.5,
        }
    }
}

const HELD: usize = 24;

/// Notes that begin or end at one moment.
#[derive(Clone, Copy)]
pub struct Notes {
    list: [Event; 2 * HELD + 2],
    n: usize,
}

impl Default for Notes {
    fn default() -> Self {
        Self { list: [Event::Panic; 2 * HELD + 2], n: 0 }
    }
}

impl Notes {
    pub fn push(&mut self, e: Event) {
        if self.n < self.list.len() {
            self.list[self.n] = e;
            self.n += 1;
        }
    }

    pub fn iter(&self) -> impl Iterator<Item = Event> {
        self.list.into_iter().take(self.n)
    }
}

pub struct Arp {
    lanes: [[f32; LONGEST]; 4],
    held: [(u8, u8, f32); HELD],
    n: usize,
    down: usize,
    sounding: [(u8, u8); HELD],
    m: usize,
    off_at: f64,
    next_at: f64,
    origin: f64,
    step: i64,
    count: usize,
    fresh: bool,
    rng: Rng,
    /// Value of the free lane at the last step.
    pub lane: f32,
    /// The step that sounds now, for the window.
    pub shown: usize,
}

impl Default for Arp {
    fn default() -> Self {
        Self {
            lanes: LANES.map(|l| [l.3; LONGEST]),
            held: [(0, 0, 0.0); HELD],
            n: 0,
            down: 0,
            sounding: [(0, 0); HELD],
            m: 0,
            off_at: 0.0,
            next_at: 0.0,
            origin: 0.0,
            step: 0,
            count: 0,
            fresh: false,
            rng: Rng::new(71),
            lane: 0.0,
            shown: 0,
        }
    }
}

impl Arp {
    /// Takes over the drawn steps. False if somebody is drawing at this moment.
    pub fn load(&mut self, shared: &Shared) -> bool {
        self.lanes.iter_mut().zip(LANES).all(|(lane, (name, _, _, start))| {
            let mut new = [start; LONGEST];
            let ok = shared.copy(name, &mut new);
            if ok {
                *lane = new;
            }
            ok
        })
    }

    /// A key goes down or up. Everything else is not its business.
    pub fn event(&mut self, e: Event, set: &Set) {
        match e {
            Event::On { key, ch, vel } => {
                if set.latch && self.down == 0 {
                    self.n = 0;
                }
                self.down += 1;
                self.remove(key);
                if self.n == HELD {
                    self.held.copy_within(1.., 0);
                    self.n -= 1;
                }
                self.fresh |= self.n == 0;
                self.held[self.n] = (key, ch, vel);
                self.n += 1;
            }
            Event::Off { key, .. } => {
                self.down = self.down.saturating_sub(1);
                if !set.latch {
                    self.remove(key);
                }
            }
            _ => {}
        }
    }

    fn remove(&mut self, key: u8) {
        let mut m = 0;
        for k in 0..self.n {
            if self.held[k].0 != key {
                self.held[m] = self.held[k];
                m += 1;
            }
        }
        self.n = m;
    }

    pub fn clear(&mut self) {
        self.n = 0;
        self.m = 0;
        self.down = 0;
    }

    /// Ends what sounds, for when it is switched off.
    pub fn stop(&mut self, out: &mut Notes) {
        for (key, ch) in &self.sounding[..self.m] {
            out.push(Event::Off { key: *key, ch: *ch, vel: 0.5 });
        }
        self.clear();
    }

    pub fn is_busy(&self) -> bool {
        self.n > 0 || self.m > 0
    }

    fn time(&self, step: i64, set: &Set) -> f64 {
        let len = set.beats as f64;
        self.origin + step as f64 * len + if step.rem_euclid(2) == 1 { 0.66 * set.swing as f64 * len } else { 0.0 }
    }

    /// Which of the held notes comes at place `k`, with its octave.
    fn pick(&mut self, set: &Set) -> (usize, usize) {
        let all = self.n * set.octaves;
        let k = self.count;
        let zigzag = |k: usize| {
            let turn = (2 * all).saturating_sub(2).max(1);
            let j = k % turn;
            if j < all { j } else { turn - j }
        };
        let place = match set.mode {
            1 => all - 1 - k % all,
            2 => zigzag(k),
            3 => all - 1 - zigzag(k),
            4 => {
                let j = k % all;
                if j % 2 == 0 { j / 2 } else { all - 1 - j / 2 }
            }
            6 => (self.rng.bits() as usize >> 4) % all,
            _ => k % all,
        };
        (place % self.n, place / self.n)
    }

    /// Everything that happens at `beat`. Returns the number of samples until something happens
    /// again, at most `left`. `per` is how many beats go by in one sample.
    pub fn next(&mut self, set: &Set, beat: f64, per: f64, playing: bool, left: usize, out: &mut Notes) -> usize {
        let len = set.beats as f64;
        let now = beat + per * 0.5;
        if self.n > 0 {
            if self.fresh {
                self.fresh = false;
                self.count = 0;
                if playing {
                    self.origin = 0.0;
                    self.step = (beat / len - 0.15).ceil() as i64;
                } else {
                    self.origin = beat;
                    self.step = 0;
                }
                self.next_at = self.time(self.step, set);
            } else if (self.next_at - beat).abs() > 2.1 * len {
                // The song has jumped, or the beat was changed.
                self.step = ((beat - self.origin) / len).ceil() as i64;
                self.next_at = self.time(self.step, set);
            }
        }
        for _ in 0..4 {
            let starts = self.n > 0 && self.next_at <= now;
            if starts {
                self.play(set, beat, out);
                self.step += 1;
                self.next_at = self.time(self.step, set);
            } else if self.m > 0 && self.off_at <= now {
                for (key, ch) in &self.sounding[..self.m] {
                    out.push(Event::Off { key: *key, ch: *ch, vel: 0.5 });
                }
                self.m = 0;
            } else {
                break;
            }
        }
        let mut until = f64::MAX;
        if self.m > 0 {
            until = self.off_at;
        }
        if self.n > 0 {
            until = until.min(self.next_at);
        }
        let samples = ((until - beat) / per).round().clamp(1.0, 1e6) as usize;
        samples.min(left)
    }

    fn play(&mut self, set: &Set, beat: f64, out: &mut Notes) {
        let at = self.step.rem_euclid(set.steps as i64) as usize;
        self.shown = at;
        self.lane = self.lanes[3][at];
        let level = self.lanes[0][at];
        if level <= 0.0 || (set.chance < 1.0 && self.rng.unit() > set.chance) {
            return;
        }
        let old = self.sounding;
        let old = &old[..self.m];
        let mut sorted = self.held;
        let sorted = &mut sorted[..self.n];
        if set.mode != 5 && set.mode != 8 {
            sorted.sort_unstable_by_key(|h| h.0);
        }
        let shift = self.lanes[1][at].round();
        let mut new = [(0u8, 0u8, 0f32); HELD];
        let mut n = 0;
        let mut add = |h: (u8, u8, f32), octave: usize| {
            let key = h.0 as f32 + shift + 12.0 * octave as f32;
            if n < HELD && (0.0..=127.0).contains(&key) {
                new[n] = (key as u8, h.1, (h.2 * level / 0.8).clamp(0.02, 1.0));
                n += 1;
            }
        };
        match set.mode {
            7 => {
                let octave = self.count % set.octaves;
                sorted.iter().for_each(|h| add(*h, octave));
            }
            8 => add(sorted[self.n - 1], self.count % set.octaves),
            _ => {
                let (k, octave) = self.pick(set);
                add(sorted[k], octave);
            }
        }
        self.count += 1;
        let len = self.lanes[2][at] * 2.0 * set.gate;
        // A long step holds on into the next one, so that tied voices glide.
        let tied = |k: u8| !new[..n].iter().any(|q| q.0 == k);
        for (key, ch) in old.iter().filter(|o| !tied(o.0)) {
            out.push(Event::Off { key: *key, ch: *ch, vel: 0.5 });
        }
        for (key, ch, vel) in &new[..n] {
            out.push(Event::On { key: *key, ch: *ch, vel: *vel });
        }
        for (key, ch) in old.iter().filter(|o| tied(o.0)) {
            out.push(Event::Off { key: *key, ch: *ch, vel: 0.5 });
        }
        self.m = n;
        for (s, q) in self.sounding.iter_mut().zip(&new[..n]) {
            *s = (q.0, q.1);
        }
        let space = self.time(self.step + 1, set) - beat;
        self.off_at =
            beat + if len >= 0.99 { space + set.beats as f64 * (len as f64 - 0.99) + 1e-6 } else { set.beats as f64 * len as f64 };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notes(set: &Set, keys: &[u8], samples: usize) -> Vec<(usize, u8)> {
        let mut arp = Arp::default();
        for key in keys {
            arp.event(Event::On { key: *key, ch: 0, vel: 0.8 }, set);
        }
        let per = 2.0 / 48_000.0;
        let (mut at, mut found) = (0usize, Vec::new());
        let mut open = 0i32;
        while at < samples {
            let mut out = Notes::default();
            let n = arp.next(set, 3.7 + at as f64 * per, per, false, 32, &mut out);
            for e in out.iter() {
                match e {
                    Event::On { key, .. } => {
                        found.push((at, key));
                        open += 1;
                    }
                    Event::Off { .. } => open -= 1,
                    _ => {}
                }
            }
            assert!((0..=8).contains(&open));
            at += n;
        }
        found
    }

    #[test]
    fn steps_come_on_the_beat_in_the_right_order() {
        let set = Set { mode: 0, beats: 0.25, octaves: 2, gate: 0.5, swing: 0.0, steps: 16, chance: 1.0, latch: false };
        let got = notes(&set, &[64, 60, 67], 48_000);
        let keys: Vec<u8> = got.iter().map(|g| g.1).collect();
        assert_eq!(&keys[..7], &[60, 64, 67, 72, 76, 79, 60]);
        for (k, (at, _)) in got.iter().enumerate() {
            assert!((*at as i64 - 6000 * k as i64).abs() <= 1, "step {k} at {at}");
        }
        let keys: Vec<u8> = notes(&Set { mode: 2, octaves: 1, ..set }, &[60, 64, 67], 48_000).iter().map(|g| g.1).collect();
        assert_eq!(&keys[..6], &[60, 64, 67, 64, 60, 64]);
        let swung = notes(&Set { swing: 0.5, ..set }, &[60], 24_000);
        assert!((swung[1].0 as i64 - 7980).abs() <= 1, "{swung:?}");
        assert_eq!(notes(&Set { mode: 7, ..set }, &[60, 64, 67], 100).len(), 3);
    }
}
