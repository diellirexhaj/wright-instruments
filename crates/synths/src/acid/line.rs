//! The pattern of the silver box: up to 64 steps with note, accent, slide, chance and repeats,
//! a machine that makes up new ones, and the player that turns steps into notes.

use crate::kit::arp::Notes;
use crate::kit::clock::Clock;
use crate::kit::synth::PATTERN;
use wright_core::{Ctx, Event};
use wright_dsp::Rng;

pub const STEPS: usize = 64;
pub const PATTERNS: usize = 16;
pub const PARTS: usize = 16;
/// Numbers of a step: gate (0 rest, 1 note, 2 goes on), note above the root, accent, slide,
/// chance and repeats.
pub const FIELD: usize = 6;
pub const LEN: usize = STEPS * FIELD;
pub const TABLES: [&str; PATTERNS] = [
    "pattern 1",
    "pattern 2",
    "pattern 3",
    "pattern 4",
    "pattern 5",
    "pattern 6",
    "pattern 7",
    "pattern 8",
    "pattern 9",
    "pattern 10",
    "pattern 11",
    "pattern 12",
    "pattern 13",
    "pattern 14",
    "pattern 15",
    "pattern 16",
];
pub const ORDER_TABLE: &str = "order";
pub const LOW: f32 = -12.0;
pub const HIGH: f32 = 24.0;

pub mod field {
    pub const GATE: usize = 0;
    pub const NOTE: usize = 1;
    pub const ACCENT: usize = 2;
    pub const SLIDE: usize = 3;
    pub const CHANCE: usize = 4;
    pub const REPEAT: usize = 5;
}
use field::*;

/// A pattern of rests.
pub fn empty() -> Vec<f32> {
    (0..LEN).map(|i| if i % FIELD >= CHANCE { 1.0 } else { 0.0 }).collect()
}

/// Reads a pattern from a line of words: a number is a note above the root, `.` a rest and `-`
/// goes on with the note before. Behind a number, `a` is an accent, `s` a slide, `x2` plays it
/// twice and `%60` only sixty times in a hundred. A short pattern is repeated up to 64 steps.
pub fn read(text: &str) -> Vec<f32> {
    let mut out = empty();
    let words: Vec<&str> = text.split_whitespace().collect();
    for i in 0..STEPS {
        let word = words[i % words.len().max(1)];
        let s = &mut out[i * FIELD..][..FIELD];
        match word {
            "." => {}
            "-" => s[GATE] = 2.0,
            _ => {
                s[GATE] = 1.0;
                let end = word.char_indices().skip(1).find(|(_, c)| !c.is_ascii_digit()).map_or(word.len(), |c| c.0);
                s[NOTE] = word[..end].parse().unwrap_or(0.0);
                let mut rest = word[end..].chars().peekable();
                while let Some(c) = rest.next() {
                    let mut number = || {
                        let mut n = 0.0;
                        while let Some(d) = rest.peek().and_then(|d| d.to_digit(10)) {
                            n = n * 10.0 + d as f32;
                            rest.next();
                        }
                        n
                    };
                    match c {
                        'a' => s[ACCENT] = 1.0,
                        's' => s[SLIDE] = 1.0,
                        'x' => s[REPEAT] = number(),
                        '%' => s[CHANCE] = number() / 100.0,
                        _ => {}
                    }
                }
            }
        }
    }
    out
}

/// Scales for the machine that makes patterns.
pub const SCALES: [(&str, &[i32]); 10] = [
    ("Minor", &[0, 2, 3, 5, 7, 8, 10]),
    ("Dark", &[0, 1, 3, 5, 7, 8, 10]),
    ("Five notes", &[0, 3, 5, 7, 10]),
    ("Blues", &[0, 3, 5, 6, 7, 10]),
    ("Dorian", &[0, 2, 3, 5, 7, 9, 10]),
    ("Major", &[0, 2, 4, 5, 7, 9, 11]),
    ("Desert", &[0, 1, 4, 5, 7, 8, 11]),
    ("Fifths", &[0, 7]),
    ("Octaves", &[0]),
    ("All", &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]),
];

/// What the machine is asked for; everything but the scale from 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Wish {
    pub scale: usize,
    pub notes: f32,
    pub accents: f32,
    pub slides: f32,
    pub leaps: f32,
    pub far: f32,
    pub again: f32,
}

impl Default for Wish {
    fn default() -> Self {
        Self { scale: 0, notes: 0.75, accents: 0.35, slides: 0.3, leaps: 0.35, far: 0.4, again: 0.5 }
    }
}

/// Makes up a pattern: a short idea that comes back with small changes, close to the root, with
/// leaps of an octave.
pub fn make(seed: u32, steps: usize, w: &Wish) -> Vec<f32> {
    let mut rng = Rng::new(seed.wrapping_mul(2_654_435_761) | 1);
    (0..6).for_each(|_| {
        rng.bits();
    });
    let mut chance = move || (rng.bits() >> 8) as f32 / (1 << 24) as f32;
    let scale = SCALES[w.scale.min(SCALES.len() - 1)].1;
    let steps = steps.clamp(1, STEPS);
    let idea = if w.again > 0.7 { 4 } else { 8 }.min(steps);
    let mut out = empty();
    let mut last = 0i32;
    for i in 0..steps {
        let old = i % idea;
        if i >= idea && chance() < 0.35 + 0.6 * w.again {
            let (a, b) = out.split_at_mut(i * FIELD);
            b[..FIELD].copy_from_slice(&a[old * FIELD..][..FIELD]);
            continue;
        }
        let s = &mut out[i * FIELD..][..FIELD];
        // The first step and the beats sound more often than the others.
        let push = if i == 0 {
            1.0
        } else if i % 4 == 0 {
            0.1
        } else {
            0.0
        };
        if chance() > w.notes + push {
            if chance() < 0.25 && i > 0 {
                s[GATE] = 2.0;
            }
            continue;
        }
        s[GATE] = 1.0;
        let reach = 1.0 + w.far * (scale.len() as f32 + 2.0);
        let walk = ((chance() + chance() - 1.0) * reach).round() as i32;
        let step = if chance() < 0.45 { 0 } else { (last + walk).clamp(-2, 2 * scale.len() as i32) };
        last = step;
        let n = scale.len() as i32;
        let mut note = scale[step.rem_euclid(n) as usize] + 12 * step.div_euclid(n);
        if chance() < w.leaps * 0.7 {
            note += if chance() < 0.75 { 12 } else { -12 };
        }
        s[NOTE] = note.clamp(LOW as i32, HIGH as i32) as f32;
        s[ACCENT] = (chance() < w.accents * if i % 4 == 0 { 0.7 } else { 1.0 }) as u8 as f32;
        s[SLIDE] = (chance() < w.slides) as u8 as f32;
    }
    // What stands behind the end repeats the beginning, for longer patterns later on.
    for i in steps..STEPS {
        let (a, b) = out.split_at_mut(i * FIELD);
        b[..FIELD].copy_from_slice(&a[(i % steps) * FIELD..][..FIELD]);
    }
    out
}

/// The same pattern with a few changes.
pub fn vary(p: &[f32], seed: u32, steps: usize, w: &Wish) -> Vec<f32> {
    let other = make(seed, steps, w);
    let mut rng = Rng::new(seed.wrapping_mul(97) | 1);
    (0..4).for_each(|_| {
        rng.bits();
    });
    let mut out = p.to_vec();
    for i in 1..steps.min(STEPS) {
        match rng.bits() >> 16 & 15 {
            0 | 1 => out[i * FIELD..][..FIELD].copy_from_slice(&other[i * FIELD..][..FIELD]),
            2 => out[i * FIELD + ACCENT] = 1.0 - out[i * FIELD + ACCENT],
            3 => out[i * FIELD + SLIDE] = 1.0 - out[i * FIELD + SLIDE],
            4 if out[i * FIELD + NOTE] <= 12.0 => out[i * FIELD + NOTE] += 12.0,
            _ => {}
        }
    }
    out
}

/// A step that has been thrown: what really plays, after chance and humanising.
#[derive(Clone, Copy, Debug, Default)]
pub struct Thrown {
    pub key: u8,
    pub vel: f32,
    pub on: bool,
    /// The note before goes on through this step.
    pub tie: bool,
    pub accent: bool,
    /// The note sounds up to the next step, which glides from it if it slides.
    pub hold: bool,
    pub slide: bool,
    pub repeats: u8,
    pub late: f32,
}

#[derive(Clone, Copy, Debug)]
enum What {
    On(u8, f32, bool),
    Off(u8),
    /// The same for the second box, when it comes later.
    OnTwo(u8, bool, bool),
    OffTwo,
}

/// How the pattern is to be played.
#[derive(Clone, Copy, Debug)]
pub struct Play {
    /// Length of a step in beats.
    pub step: f64,
    pub length: usize,
    pub parts: usize,
    pub pattern: usize,
    pub way: usize,
    pub swing: f32,
    pub gate: f32,
    pub late: f32,
    pub loose: f32,
    pub change: f32,
    pub root: i32,
    /// Steps that the second box comes later, 0 for together.
    pub lag: usize,
    pub send: bool,
    /// Every step gets an accent or a slide, whatever is written.
    pub accents: bool,
    pub slides: bool,
}

/// What the second box plays when it follows some steps behind.
#[derive(Clone, Copy, Debug, Default)]
pub struct Two {
    pub key: u8,
    pub on: bool,
    pub accent: bool,
    pub tied: bool,
    pub count: u32,
}

pub struct Line {
    pub patterns: Box<[[f32; LEN]; PATTERNS]>,
    pub order: [f32; PARTS],
    clock: Clock,
    due: [Option<(f32, What)>; 24],
    /// The key that is held into the next step.
    now: Option<u8>,
    past: [Thrown; 32],
    pub two: Two,
    pub accent: bool,
    /// Step and pattern for the window, -1 for none.
    pub shown: (i32, i32),
    walk: usize,
    rng: Rng,
}

impl Default for Line {
    fn default() -> Self {
        let mut patterns = Box::new([[0f32; LEN]; PATTERNS]);
        let blank = empty();
        patterns.iter_mut().for_each(|p| p.copy_from_slice(&blank));
        Self {
            patterns,
            order: std::array::from_fn(|k| k as f32),
            clock: Clock::default(),
            due: [None; 24],
            now: None,
            past: [Thrown::default(); 32],
            two: Two::default(),
            accent: false,
            shown: (-1, 0),
            walk: 0,
            rng: Rng::new(4242),
        }
    }
}

impl Line {
    pub fn runs(&self) -> bool {
        self.clock.runs()
    }

    pub fn clear(&mut self) {
        self.clock.stop();
        self.due = [None; 24];
        (self.now, self.accent) = (None, false);
        self.past = [Thrown::default(); 32];
        self.two.on = false;
        self.shown = (-1, 0);
    }

    /// Ends the pattern and the note that sounds.
    pub fn stop(&mut self, out: &mut Notes, ctx: &mut Ctx, at: usize, send: bool) {
        if !self.clock.runs() {
            return;
        }
        // A note may be held into the next step, or its end is planned and would be forgotten.
        let planned = self.due.iter().flatten().filter_map(|d| if let What::Off(key) = d.1 { Some(key) } else { None });
        let mut keys = 0u128;
        planned.chain(self.now).for_each(|key| keys |= 1 << (key & 127));
        while keys != 0 {
            let key = keys.trailing_zeros() as u8;
            keys &= keys - 1;
            out.push(Event::Off { key, ch: PATTERN, vel: 0.0 });
            if send {
                tell(ctx, at, Event::Off { key, ch: 0, vel: 0.0 });
            }
        }
        self.clear();
    }

    fn add(&mut self, time: f32, what: What) {
        if let Some(free) = self.due.iter_mut().find(|d| d.is_none()) {
            *free = Some((time, what));
        }
    }

    fn step(&self, pattern: usize, i: usize) -> [f32; FIELD] {
        let p = &self.patterns[pattern.min(PATTERNS - 1)];
        std::array::from_fn(|j| p[(i % STEPS) * FIELD + j])
    }

    /// Throws the dice for step `k` since the start.
    fn throw(&mut self, k: i64, p: &Play) -> Thrown {
        let length = p.length.clamp(1, STEPS) as i64;
        let (round, pos) = (k.div_euclid(length), k.rem_euclid(length) as usize);
        let n = length as usize;
        let place = |pos: usize, k: i64| match p.way {
            1 => n - 1 - pos,
            2 => {
                let span = (2 * length - 2).max(1);
                let q = k.rem_euclid(span) as usize;
                if q < n { q } else { span as usize - q }
            }
            _ => pos,
        };
        let i = match p.way {
            3 => (self.rng.bits() >> 8) as usize % n,
            4 => {
                self.walk = (self.walk + n + [n - 1, 1, 1, 1, 2, 0][(self.rng.bits() >> 8) as usize % 6]) % n;
                self.walk
            }
            _ => place(pos, k),
        };
        let which =
            if p.parts > 1 { self.order[round.rem_euclid(p.parts as i64) as usize].max(0.0) as usize } else { p.pattern }.min(PATTERNS - 1);
        self.shown = (i as i32, which as i32);
        let s = self.step(which, i);
        let next = if p.way < 3 { self.step(which, place((pos + 1) % n, k + 1)) } else { [0.0; FIELD] };
        let mut dice = || (self.rng.bits() >> 8) as f32 / (1 << 24) as f32;
        let mut t = Thrown {
            on: s[GATE] == 1.0 && dice() < s[CHANCE].max(0.0) + 1e-6,
            tie: s[GATE] == 2.0,
            accent: s[ACCENT] > 0.5,
            slide: s[SLIDE] > 0.5,
            repeats: (s[REPEAT] as u8).clamp(1, 4),
            ..Thrown::default()
        };
        let mut note = s[NOTE];
        if t.on && dice() < 0.5 * p.change {
            // It takes the note, the octave or the accent of somewhere else.
            match (dice() * 4.0) as usize {
                0 => note = if note > 11.0 { note - 12.0 } else { note + 12.0 },
                1 => note = next[NOTE],
                2 => t.accent = !t.accent,
                _ => t.slide = !t.slide,
            }
        }
        t.accent |= p.accents;
        t.slide |= p.slides;
        t.key = (p.root + note as i32).clamp(1, 126) as u8;
        t.hold = t.slide || next[GATE] == 2.0;
        t.late = 0.3 * p.late * dice();
        t.vel = if t.accent { 1.0 } else { (0.6 + 0.3 * p.loose * (dice() - 0.5) * 1.1).clamp(0.3, 0.76) };
        t
    }

    /// The next notes. Returns how many samples may pass.
    pub fn next(&mut self, p: &Play, beat: Option<f64>, per: f64, left: usize, ctx: &mut Ctx, at: usize, out: &mut Notes) -> usize {
        let (mut n, new) = self.clock.next(beat, per, p.step, p.swing, left);
        if let Some(k) = new {
            let long = (p.step / per) as f32;
            let t = self.throw(k, p);
            self.past[k.rem_euclid(32) as usize] = t;
            self.plan(&t, long, p);
            if p.lag > 0 {
                let t = self.past[(k - p.lag as i64).rem_euclid(32) as usize];
                self.plan_two(&t, long, p);
            }
        }
        // Everything that is due now, in the order in which it was planned.
        for i in 0..self.due.len() {
            let Some((time, what)) = self.due[i] else {
                continue;
            };
            if time >= 0.5 {
                continue;
            }
            self.due[i] = None;
            match what {
                What::On(key, vel, accent) => {
                    out.push(Event::On { key, ch: PATTERN, vel });
                    self.accent = accent;
                    if p.send {
                        tell(ctx, at, Event::On { key, ch: 0, vel });
                    }
                }
                What::Off(key) => {
                    out.push(Event::Off { key, ch: PATTERN, vel: 0.0 });
                    if p.send {
                        tell(ctx, at, Event::Off { key, ch: 0, vel: 0.0 });
                    }
                }
                What::OnTwo(key, accent, tied) => self.two = Two { key, on: true, accent, tied, count: self.two.count + 1 },
                What::OffTwo => self.two.on = false,
            }
        }
        let soon = self.due.iter().flatten().map(|d| d.0).fold(f32::MAX, f32::min);
        if soon < n as f32 {
            let m = (soon.ceil() as usize).clamp(1, n);
            self.clock.give_back(n - m, per);
            n = m;
        }
        self.due.iter_mut().flatten().for_each(|d| d.0 -= n as f32);
        n
    }

    fn plan(&mut self, t: &Thrown, long: f32, p: &Play) {
        // What is still to come from the step before belongs to it and ends now.
        let mut rest = [None; 24];
        std::mem::swap(&mut rest, &mut self.due);
        for (time, what) in rest.into_iter().flatten() {
            match what {
                What::Off(_) => self.add(time.min(0.0), what),
                What::On(..) => {}
                _ => self.add(time, what),
            }
        }
        let late = t.late * long;
        if t.on {
            let before = self.now.take();
            let sub = long / t.repeats as f32;
            for r in 0..t.repeats {
                self.add(late + r as f32 * sub, What::On(t.key, t.vel, t.accent));
                if r == 0
                    && let Some(old) = before
                    && old != t.key
                {
                    // The new key comes before the old one goes: that is what a slide is.
                    self.add(late, What::Off(old));
                }
                let last = r + 1 == t.repeats;
                if !(last && t.hold) {
                    self.add(late + (r as f32 + p.gate) * sub, What::Off(t.key));
                }
            }
            self.now = t.hold.then_some(t.key);
        } else if t.tie && self.now.is_some() {
            if !t.hold
                && let Some(key) = self.now.take()
            {
                self.add(p.gate * long, What::Off(key));
            }
        } else if let Some(key) = self.now.take() {
            self.add(0.0, What::Off(key));
        }
    }

    fn plan_two(&mut self, t: &Thrown, long: f32, p: &Play) {
        let late = t.late * long;
        if t.on {
            let tied = self.two.on;
            let sub = long / t.repeats as f32;
            for r in 0..t.repeats {
                self.add(late + r as f32 * sub, What::OnTwo(t.key, t.accent, tied && r == 0));
                if !(r + 1 == t.repeats && t.hold) {
                    self.add(late + (r as f32 + p.gate) * sub, What::OffTwo);
                }
            }
        } else if !(t.tie && self.two.on) {
            self.add(0.0, What::OffTwo);
        } else if !t.hold {
            self.add(p.gate * long, What::OffTwo);
        }
    }
}

/// Sends a note to whatever is connected behind the plugin.
fn tell(ctx: &mut Ctx, at: usize, e: Event) {
    // The list must not grow here, that would ask for memory.
    if ctx.out.len() < ctx.out.capacity() {
        ctx.out.push((ctx.now + at as u32, e));
    }
}
