//! Decides how far a voice has to move, moment by moment.

use crate::pitch::note_of;
use crate::scales::belongs;
use wright_core::Tuning;
use wright_dsp::osc::slow;
use wright_dsp::{Rng, glide, span};

/// What the player has set, in plain numbers.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub amount: f32,
    pub speed: f32,
    pub glide: f32,
    pub human: f32,
    pub flex: f32,
    /// Semitones that nobody minds.
    pub slack: f32,
    /// The singer's own vibrato, 1 is unchanged.
    pub own: f32,
    /// Whether vibrato may change the note that is aimed at.
    pub steady: bool,
    /// Classic: no way back to the last note, no smoothing.
    pub hard: bool,
    pub transpose: f32,
    /// Transposed notes stay in the scale.
    pub in_key: bool,
    pub shape: usize,
    pub rate: f32,
    pub depth: f32,
    pub delay: f32,
    pub rise: f32,
    pub wander: f32,
}

/// What a key means for the correction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Aim {
    #[default]
    Off,
    On,
    /// Notes near this one stay as they are.
    Leave,
}

/// Keys that may be aimed at, and where they are.
pub struct Goals {
    pub aim: [Aim; 128],
    pub pitch: [f32; 128],
}

impl Default for Goals {
    fn default() -> Self {
        Self { aim: [Aim::On; 128], pitch: std::array::from_fn(|k| k as f32) }
    }
}

impl Goals {
    /// `own` says for each of the twelve notes: 0 as the scale, 1 on, 2 off, 3 leave alone.
    pub fn from_scale(&mut self, scale: usize, key: usize, own: &[usize; 12]) {
        for (k, a) in self.aim.iter_mut().enumerate() {
            *a = match own[k % 12] {
                0 => {
                    if belongs(scale, key, k as i32) {
                        Aim::On
                    } else {
                        Aim::Off
                    }
                }
                1 => Aim::On,
                3 => Aim::Leave,
                _ => Aim::Off,
            };
        }
    }

    pub fn tune(&mut self, tuning: &Tuning, cents: &[f32; 12]) {
        for (k, p) in self.pitch.iter_mut().enumerate() {
            *p = note_of(tuning.hz[k]) + cents[k % 12] / 100.0;
        }
    }

    /// The closest key that may be aimed at.
    pub fn closest(&self, note: f32) -> Option<usize> {
        let middle = note.round() as i32;
        let far = |k: i32| (self.pitch[k as usize] - note).abs();
        (middle - 12..=middle + 12)
            .filter(|k| (0..128).contains(k) && self.aim[*k as usize] != Aim::Off)
            .min_by(|a, b| far(*a).total_cmp(&far(*b)))
            .map(|k| k as usize)
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Moved {
    /// Semitones to add.
    pub shift: f32,
    /// Where the made vibrato stands, -1 to 1, and how strong it is.
    pub wave: f32,
}

/// The middle that a voice swings around. An average would come too late when the voice slides
/// into a note, so this takes the pitch itself while it goes one way, and the middle between
/// the last two turning points as soon as it swings.
#[derive(Default)]
struct Middle {
    top: f32,
    bottom: f32,
    /// Farthest point since the last turn, and which way it goes.
    far: f32,
    up: bool,
    /// Turning points that were seen, up to two.
    turns: u8,
    since: f32,
    /// Whether the next turn is the first one of this note.
    first: bool,
    /// Distance between the two turns before.
    swing: f32,
    /// Everything that was heard since the last turn, and its average for the half swing before.
    sum: f32,
    count: f32,
    half: f32,
}

impl Middle {
    fn begin(&mut self, p: f32) {
        *self = Self { far: p, first: true, ..Self::default() };
    }

    fn step(&mut self, p: f32, seconds: f32) -> f32 {
        self.since += seconds;
        self.sum += p;
        self.count += 1.0;
        if self.up == (p > self.far) {
            self.far = p;
        } else if (p - self.far).abs() > 0.07 {
            if self.up {
                self.top = self.far
            } else {
                self.bottom = self.far
            }
            // The first way a note goes is mostly the slide into it, and no swing.
            let swing = if self.turns > 0 { self.top - self.bottom } else { 0.0 };
            self.turns = if self.first && self.since < 0.12 {
                0
            } else if self.since < 0.045 || swing > 0.9 && !(0.5 * swing..=2.0 * swing).contains(&self.swing) {
                // Too short for a voice, or a slide from somewhere else. Only its end belongs to
                // this note.
                1
            } else {
                (self.turns + 1).min(2)
            };
            self.swing = swing;
            self.first = false;
            self.up = !self.up;
            self.far = p;
            self.since = 0.0;
            self.half = self.sum / self.count;
            (self.sum, self.count) = (0.0, 0.0);
        }
        // Slower than any vibrato, or out of its reach: a new note.
        if self.since > 0.22 || self.turns == 2 && (p > self.top + 0.25 || p < self.bottom - 0.25) {
            self.turns = 0;
            self.first = true;
        }
        if self.turns == 2 && self.top - self.bottom < 2.6 { self.half } else { p }
    }
}

pub struct Tuner {
    pub key: Option<usize>,
    middle: Middle,
    around: f32,
    /// How long and how far the voice was closer to another key.
    doubt: f32,
    /// Where the goal is on its way to.
    goal: f32,
    slow: f32,
    mean: f32,
    calm: f32,
    pub held: f32,
    silent: f32,
    phase: f32,
    wander: [f32; 4],
    rng: Rng,
}

impl Default for Tuner {
    fn default() -> Self {
        Self {
            key: None,
            middle: Middle::default(),
            around: 0.0,
            doubt: 0.0,
            goal: 0.0,
            slow: 0.0,
            mean: 0.0,
            calm: 0.0,
            held: 0.0,
            silent: 1.0,
            phase: 0.0,
            wander: [0.0; 4],
            rng: Rng::new(11),
        }
    }
}

impl Tuner {
    /// The note that the voice swings around.
    pub fn around(&self) -> f32 {
        self.around
    }

    /// `now` is the note that is sung, `forced` a note that must be sung whatever is near.
    /// `seconds` passed since the last call.
    pub fn step(&mut self, now: Option<f32>, goals: &Goals, forced: Option<f32>, bend: f32, s: &Set, seconds: f32) -> Moved {
        let Some(p) = now else {
            self.silent += seconds;
            if self.silent > 0.09 {
                self.key = None;
                self.slow = 0.0;
                self.held = 0.0;
            }
            return Moved::default();
        };
        let k = |time: f32| glide(time, 1.0 / seconds);
        let fresh = self.silent > 0.09 || self.key.is_none();
        self.silent = 0.0;
        if fresh {
            self.middle.begin(p);
            self.doubt = 0.0;
        }
        if fresh || (p - self.mean).abs() > 1.6 {
            self.mean = p;
            self.calm = p;
        }
        self.mean += (p - self.mean) * k(0.09);
        self.calm += (p - self.calm) * k(0.01);
        // Which note is meant?
        let middle = self.middle.step(self.calm, seconds);
        self.around = middle;
        let seen = if s.steady {
            middle
        } else if s.hard {
            p
        } else {
            self.calm
        };
        let best = goals.closest(seen);
        let stay = match (self.key, best) {
            (Some(old), Some(new)) if old != new && goals.aim[old] != Aim::Off => {
                // Twice the distance from the border between the two.
                let past = (goals.pitch[old] - seen).abs() - (goals.pitch[new] - seen).abs();
                if s.steady {
                    // The first swing of a vibrato may cross the border for a moment. Whoever
                    // stays there, or goes far, means it.
                    self.doubt += (0.15 + 0.5 * past + 4.0 * (past - 0.5).max(0.0)) * seconds;
                    self.doubt < 0.015
                } else {
                    past < if s.hard { 0.02 } else { 0.12 }
                }
            }
            _ => {
                self.doubt = 0.0;
                false
            }
        };
        if !stay {
            self.doubt = 0.0;
        }
        let key = if stay { self.key } else { best };
        let (aim, mut at) = match (forced, key) {
            (Some(f), _) => (Aim::On, f),
            (None, Some(k)) => (goals.aim[k], goals.pitch[k]),
            (None, None) => (Aim::Leave, p),
        };
        let home = at;
        if s.in_key && forced.is_none() && s.transpose != 0.0 && aim == Aim::On {
            at = goals.closest(home + s.transpose - 0.01).map_or(home + s.transpose, |k| goals.pitch[k]);
        } else {
            at += s.transpose;
        }
        at += bend;
        let new_note = fresh || key != self.key || (forced.is_some() && (at - self.goal).abs() > 0.3 && self.held > 0.02 && s.glide <= 0.0);
        if new_note {
            self.held = 0.0;
        }
        self.key = key;
        self.held += seconds;
        if fresh || s.glide <= 0.001 {
            self.goal = at;
        } else {
            // In a straight line at first, then it settles.
            self.goal += (at - self.goal) * k(s.glide * 0.35);
        }
        let away = p - home;
        // How much of the distance bothers us.
        let mut want = away + (at - self.goal);
        if aim == Aim::Leave {
            want = 0.0;
        } else if forced.is_none() {
            let size = away.abs();
            if s.slack > 0.0 {
                want *= span(size, s.slack, s.slack * 1.5 + 0.01, 0.0, 1.0);
            }
            if s.flex > 0.0 {
                let reach = 1.0 - 0.88 * s.flex;
                want *= span(size, reach * 0.55, reach * 0.95, 1.0, 0.0);
            }
        }
        want *= s.amount;
        // Long notes are allowed to live, short ones have to be right at once.
        let calmer = 1.0 + 9.0 * s.human * span(self.held, 0.12, 0.45, 0.0, 1.0);
        let speed = if s.human > 0.0 { (s.speed * calmer).max(0.035 * s.human * (calmer - 1.0)) } else { s.speed };
        self.slow += (want - self.slow) * k(speed);
        let mut shift = -self.slow;
        shift += match aim {
            Aim::Leave => s.transpose + bend,
            _ => at - home,
        };
        // The singer's own vibrato is what moves quickly around the middle of the note.
        let passes = speed / (speed + 0.03);
        let quick = (p - self.mean).clamp(-1.5, 1.5) * span(self.held, 0.12, 0.3, 0.0, 1.0);
        shift += (s.own - 1.0) * quick * if s.own > 1.0 { passes.max(0.35) } else { passes };
        let wave = self.vibrato(s, seconds);
        shift += wave * s.depth;
        Moved { shift, wave }
    }

    fn vibrato(&mut self, s: &Set, seconds: f32) -> f32 {
        if s.shape == 0 {
            return 0.0;
        }
        let rate = s.rate * (1.0 + 0.35 * s.wander * self.wander[1]);
        self.phase += rate * seconds;
        if self.phase >= 1.0 {
            self.phase -= self.phase.floor();
            self.wander[2] = self.rng.bell();
            self.wander[3] = self.rng.bell();
        }
        for j in 0..2 {
            self.wander[j] += (self.wander[j + 2] - self.wander[j]) * glide(0.12, 1.0 / seconds);
        }
        if self.held < seconds * 1.5 {
            self.phase = 0.0;
        }
        let on = span(self.held, s.delay, s.delay + s.rise.max(0.001), 0.0, 1.0);
        slow([0, 1, 4, 2][(s.shape - 1).min(3)], self.phase) * on * (1.0 + 0.6 * s.wander * self.wander[0])
    }
}
