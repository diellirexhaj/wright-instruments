//! The last seconds of the sound, and heads that read them from any place at any speed.

use std::f64::consts::PI;
use std::sync::Arc;
use wright_dsp::store::{Later, Pool};

/// Points on each side of a place that are read. The plugin is late by as many samples, so that
/// the present can be read as exactly as the past.
pub const AHEAD: usize = 8;
const TAPS: usize = 2 * AHEAD;
const PARTS: usize = 512;

pub struct Tape {
    /// As long as somebody looks back.
    data: Later<Vec<[f32; 2]>>,
    /// Samples written since the start. The newest one is `written - 1`.
    pub written: u64,
    /// A curve through 16 points for every 512th of a sample.
    table: Arc<Curves>,
}

type Curves = Vec<[f32; TAPS]>;

fn curves() -> Curves {
    (0..=PARTS)
        .map(|p| {
            let t = p as f64 / PARTS as f64;
            let mut row = [0f64; TAPS];
            for (k, x) in row.iter_mut().enumerate() {
                let d = k as f64 - (AHEAD as f64 - 1.0) - t;
                let sinc = if d.abs() < 1e-9 { 1.0 } else { (PI * d).sin() / (PI * d) };
                let u = d / AHEAD as f64;
                let window = if u.abs() < 1.0 { 0.42 + 0.5 * (PI * u).cos() + 0.08 * (2.0 * PI * u).cos() } else { 0.0 };
                *x = sinc * window;
            }
            // A level that stands still comes out as it is.
            let sum: f64 = row.iter().sum();
            row.map(|x| (x / sum) as f32)
        })
        .collect()
}

impl Tape {
    /// A tape on which one can look back by so many samples. [`Tape::need`] changes that.
    pub fn new(samples: usize) -> Self {
        static CURVES: Pool<(), Curves> = Pool::new();
        let mut tape = Self { data: Later::new(|size| vec![[0.0; 2]; size]), written: 0, table: CURVES.get((), curves) };
        tape.need(samples);
        tape
    }

    /// Says once for every slice how far back somebody looks. When the tape gets longer, what was
    /// already forgotten stays silent.
    pub fn need(&mut self, samples: usize) {
        let written = self.written as usize;
        self.data.need_room((samples + 2 * TAPS).next_power_of_two(), |old, new| {
            let least = old.len().min(new.len());
            // In both of them all of this lies in one or two pieces.
            let from = written.saturating_sub(least);
            let seam = (written & !(least - 1)).max(from);
            for (a, b) in [(from, seam), (seam, written)] {
                let (i, j) = (a & (old.len() - 1), a & (new.len() - 1));
                new[j..j + b - a].copy_from_slice(&old[i..i + b - a]);
            }
            const SOFT: usize = 256;
            if from > 0 && new.len() > old.len() {
                let mask = new.len() - 1;
                (0..SOFT).for_each(|k| new[(from + k) & mask] = new[(from + k) & mask].map(|x| x * k as f32 / SOFT as f32));
            }
        });
    }

    #[inline]
    pub fn push(&mut self, x: [f32; 2]) {
        if let Some(data) = self.data.get() {
            let mask = data.len() - 1;
            data[self.written as usize & mask] = x;
        }
        self.written += 1;
    }

    pub fn clear(&mut self) {
        if let Some(data) = self.data.get() {
            data.fill([0.0; 2]);
        }
    }

    /// What was written as this sample.
    #[inline]
    fn sample(&self, k: usize) -> [f32; 2] {
        self.data.peek().map_or([0.0; 2], |d| d[k & (d.len() - 1)])
    }

    /// The present, as the heads see it.
    #[inline]
    pub fn now(&self) -> f64 {
        self.written as f64 - 1.0 - AHEAD as f64
    }

    /// Longest way back.
    pub fn longest(&self) -> f64 {
        self.data.peek().map_or(0.0, |d| (d.len() - 2 * TAPS) as f64)
    }

    #[inline]
    pub fn read(&self, place: f64) -> [f32; 2] {
        let now = self.now();
        let place = place.clamp((now - self.longest()).max(0.0), now.max(0.0));
        let whole = place as u64;
        let part = place - whole as f64;
        if part < 1e-6 {
            return self.sample(whole as usize);
        }
        let Some(data) = self.data.peek() else { return [0.0; 2] };
        let mask = data.len() - 1;
        let fine = part * PARTS as f64;
        let row = fine as usize;
        let t = (fine - row as f64) as f32;
        let (a, b) = (&self.table[row], &self.table[row + 1]);
        let first = (whole as usize).wrapping_sub(AHEAD - 1);
        let mut out = [0f32; 2];
        for k in 0..TAPS {
            let x = data[first.wrapping_add(k) & mask];
            let g = a[k] + (b[k] - a[k]) * t;
            out[0] += x[0] * g;
            out[1] += x[1] * g;
        }
        out
    }
}

/// What a head does. Times are in samples, `start` is a place on the tape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Way {
    Live,
    /// The first piece again and again, each time `pitch` semitones higher and `less` as loud.
    Repeat {
        len: f64,
        pitch: f64,
        less: f32,
    },
    /// Something that was there `back` samples ago.
    Ago {
        back: f64,
    },
    /// Pieces of this length, each of them backwards.
    Backwards {
        len: f64,
    },
    /// Slows down and stands after `len`.
    Stop {
        len: f64,
    },
    /// Comes up to speed within `len`.
    Start {
        len: f64,
    },
    /// Is pulled back quickly.
    Spin {
        len: f64,
    },
    /// `rate` times the speed; what is faster begins in the past and arrives at the present.
    Speed {
        rate: f64,
        len: f64,
    },
    /// Follows a drawn curve, `reach` samples high.
    Drawn {
        curve: usize,
        reach: f64,
        len: f64,
    },
}

impl Way {
    /// Which repetition is due after this time.
    #[inline]
    pub fn turn(&self, e: f64) -> i64 {
        match self {
            Way::Repeat { len, .. } | Way::Backwards { len } => (e / len).floor().max(0.0) as i64,
            _ => 0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Head {
    pub way: Way,
    /// Where the block began.
    pub start: f64,
    pub turn: i64,
    pub gain: f32,
    /// Where it was a moment ago, and how much of it is heard while it stands: a needle that does
    /// not move gives no sound, only a level that stands still.
    last: f64,
    moves: f32,
}

impl Head {
    /// Place on the tape and level at the present `now`.
    #[inline]
    pub fn place(&self, now: f64, curves: &mut [crate::curve::Curve]) -> (f64, f32) {
        let e = now - self.start;
        match self.way {
            Way::Live => (now, 1.0),
            Way::Repeat { len, pitch, less } => {
                let n = self.turn as f64;
                let x = e - n * len;
                // Nobody can read what has not been played yet.
                let speed = if pitch == 0.0 { 1.0 } else { (pitch * n / 12.0).exp2().min(n + 1.0) };
                (self.start + x * speed, less.powi(self.turn as i32))
            }
            Way::Ago { back } => (now - back, 1.0),
            Way::Backwards { len } => {
                let n = self.turn as f64;
                let x = e - n * len;
                (self.start + n * len - x, 1.0)
            }
            Way::Stop { len } => {
                // Speed 1 - u^1.5: slow at first, as a heavy platter.
                let u = (e / len).clamp(0.0, 1.0);
                let speed = 1.0 - u * u.sqrt();
                (self.start + len * (u - u * u * u.sqrt() / 2.5), (speed * 12.0).min(1.0) as f32)
            }
            Way::Start { len } => {
                let u = (e / len).clamp(0.0, 1.0);
                let speed = 1.0 - (1.0 - u) * (1.0 - u);
                let far = u - (1.0 - (1.0 - u).powi(3)) / 3.0;
                (self.start + len * far + (e - len).max(0.0), (speed * 12.0).min(1.0) as f32)
            }
            Way::Spin { len } => {
                // Three times the speed backwards, then slower until it stands.
                let u = (e / len).clamp(0.0, 1.0);
                (self.start - 1.5 * len * (1.0 - (1.0 - u) * (1.0 - u)), ((1.0 - u) * 9.0).min(1.0) as f32)
            }
            Way::Speed { rate, len } => (self.start + e * rate - (len * (rate - 1.0)).max(0.0), 1.0),
            Way::Drawn { curve, reach, len } => {
                let y = curves[curve].at((e / len).clamp(0.0, 1.0) as f32) as f64;
                (now - (1.0 - y) * reach, 1.0)
            }
        }
    }
}

const HEADS: usize = 6;
/// Samples in one go that count as a jump of a drawn curve.
const JUMP: f64 = 24.0;

/// The heads that are down at the moment. A new one comes in while the others go out, so that
/// nothing jumps.
#[derive(Clone, Debug)]
pub struct Heads {
    all: [Head; HEADS],
    n: usize,
}

impl Default for Heads {
    fn default() -> Self {
        Self { all: [Head { way: Way::Live, start: 0.0, turn: 0, gain: 1.0, last: f64::NAN, moves: 1.0 }; HEADS], n: 1 }
    }
}

impl Heads {
    pub fn newest(&self) -> &Head {
        &self.all[self.n - 1]
    }

    pub fn go(&mut self, way: Way, start: f64, turn: i64) {
        let live = |h: &Head| h.way == Way::Live;
        if way == Way::Live && live(self.newest()) {
            return;
        }
        if self.n == HEADS {
            // Too many at once: the oldest one is the quietest.
            self.all.copy_within(1.., 0);
            self.n -= 1;
        }
        self.all[self.n] = Head { way, start, turn, gain: 0.0, last: f64::NAN, moves: 1.0 };
        self.n += 1;
    }

    /// One sample. `fade` is how much of a head comes or goes in a sample.
    #[inline]
    pub fn tick(&mut self, tape: &Tape, fade: f32, curves: &mut [crate::curve::Curve]) -> [f32; 2] {
        let now = tape.now();
        let newest = *self.newest();
        let due = newest.way.turn(now - newest.start);
        if due > newest.turn {
            self.go(newest.way, newest.start, due);
        }
        if matches!(newest.way, Way::Drawn { .. }) && self.n < 3 {
            // Where the curve jumps, the needle is lifted: the old place plays on while it goes out.
            let place = newest.place(now, curves).0;
            if (place - newest.last).abs() > JUMP {
                self.all[self.n - 1].way = Way::Ago { back: now - 1.0 - newest.last };
                self.all[self.n] = Head { gain: 0.0, last: place, ..newest };
                self.n += 1;
            }
        }
        let mut out = [0f32; 2];
        let mut old = 0.0;
        let last = self.n - 1;
        for h in &mut self.all[..last] {
            h.gain = (h.gain - fade).max(0.0);
            old += h.gain;
        }
        self.all[last].gain = (1.0 - old).max(0.0);
        for h in &mut self.all[..self.n] {
            if h.gain > 0.0 {
                let (place, mut level) = h.place(now, curves);
                if matches!(h.way, Way::Drawn { .. }) {
                    let speed = (place - h.last).abs() as f32;
                    h.moves += ((speed * 12.0).min(1.0) - h.moves) * if speed.is_nan() { 0.0 } else { 0.004 };
                    level = h.moves;
                    h.last = place;
                }
                let x = tape.read(place);
                out[0] += x[0] * h.gain * level;
                out[1] += x[1] * h.gain * level;
            }
        }
        while self.n > 1 && self.all[0].gain <= 0.0 {
            self.all.copy_within(1.., 0);
            self.n -= 1;
        }
        out
    }

    /// How far back the newest head reads, in samples, for the picture.
    pub fn back(&self, now: f64, curves: &mut [crate::curve::Curve]) -> f64 {
        now - self.newest().place(now, curves).0
    }
}

/// Another pitch at the same speed: a head runs away from the present and is put back where the
/// wave looks the same.
pub struct Bend {
    tape: Tape,
    /// Samples behind the present, of the head and of the one that goes out.
    behind: f64,
    old: f64,
    fade: f32,
    grain: f64,
    step: f32,
    ratio: f64,
}

impl Bend {
    pub fn new(rate: f32) -> Self {
        Self {
            // The head is never more than one and a half grains and a fade behind.
            tape: Tape::new((0.06 * rate) as usize),
            behind: 0.0,
            old: 0.0,
            fade: 0.0,
            grain: 0.03 * rate as f64,
            step: 1.0 / (0.006 * rate),
            ratio: 1.0,
        }
    }

    pub fn clear(&mut self) {
        self.tape.clear();
        self.fade = 0.0;
        self.behind = 0.0;
    }

    pub fn set(&mut self, ratio: f64) {
        self.ratio = ratio;
    }

    /// The sound as it came and with its new pitch.
    #[inline]
    pub fn tick(&mut self, x: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        self.tape.push(x);
        let now = self.tape.now();
        self.behind += 1.0 - self.ratio;
        self.old += 1.0 - self.ratio;
        if self.fade <= 0.0 {
            let room = (self.ratio - 1.0).max(0.0) / self.step as f64 + 1.0;
            if self.ratio > 1.0 && self.behind < room {
                self.jump(now, self.grain);
            } else if self.ratio <= 1.0 && self.behind > self.grain * 1.5 {
                self.jump(now, 0.2 * self.grain);
            } else if self.ratio == 1.0 && self.behind != 0.0 {
                self.old = self.behind;
                self.behind = 0.0;
                self.fade = 1.0;
            }
        }
        let mut y = self.tape.read(now - self.behind);
        if self.fade > 0.0 {
            let z = self.tape.read(now - self.old);
            for (y, z) in y.iter_mut().zip(z) {
                *y += (z - *y) * self.fade;
            }
            self.fade -= self.step;
        }
        (self.tape.read(now), y)
    }

    /// Puts the head near `to` samples behind, at the place that fits best to where it is.
    fn jump(&mut self, now: f64, to: f64) {
        const WIN: usize = 48;
        let every = self.grain * 0.28 / WIN as f64;
        let mono = |p: f64| {
            let x = self.tape.sample(p.max(0.0) as usize);
            x[0] + x[1]
        };
        let here = now - self.behind;
        // About 9 ms to look for the same wave, first in large steps, then in single samples.
        let wide = (self.grain * 0.3) as i64;
        let fit = |d: i64| {
            let there = now - (to + d as f64);
            let (mut a, mut b) = (0f32, 1e-9f32);
            for k in 0..WIN {
                let back = k as f64 * every;
                let (u, v) = (mono(here - back), mono(there - back));
                a += u * v;
                b += v * v;
            }
            a / b.sqrt()
        };
        let better = |best: (f32, i64), d: i64| {
            let f = fit(d);
            if f > best.0 { (f, d) } else { best }
        };
        let rough = (0..=wide / 6).map(|d| d * 6).fold((f32::MIN, 0), better);
        let best = ((rough.1 - 5).max(0)..rough.1 + 6).fold(rough, better);
        self.old = self.behind;
        self.behind = to + best.1 as f64;
        self.fade = 1.0;
    }
}
