//! Hears which note a single voice sings, and exactly when.
//!
//! Every length of a swing is tried by comparing one and a half swings of the sound with what
//! came one swing later. The stretch that is looked at grows with the length that is tried, so
//! high notes are heard quickly and low ones safely, and it lies around the same moment for all
//! lengths. First on a thinned out copy, then exactly.

use super::tape::Tape;
use super::{alike, dot};
use wright_dsp::svf::{Svf, Tune};

#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    /// The moment that this is about.
    pub at: i64,
    /// Length of one swing in samples, 0 for hiss, breath and silence.
    pub period: f32,
    /// How well one swing resembles the next, 0 to 1.
    pub clear: f32,
    pub level: f32,
    /// Part of the sound that is only the fundamental: 1 for a sine.
    pub pure: f32,
}

const KEEP: usize = 128;

pub struct Ear {
    rate: f32,
    /// Only one of so many samples is used for the first look.
    thin: usize,
    low: [Svf; 2],
    tune: [Tune; 2],
    /// Without the top of the sound, at the full rate and thinned out.
    pub calm: Tape,
    small: Tape,
    turn: usize,
    /// Shortest and longest swing in thinned samples, and what is used of that.
    room: (usize, usize),
    lags: (usize, usize),
    /// How clear a swing has to be, 0 to 1. More for clean takes, less for breathy ones.
    pub strict: f32,
    hop: usize,
    due: usize,
    /// Looks at the newest sound instead of the middle: less delay, less certain.
    pub quick: bool,
    frames: [Frame; KEEP],
    newest: usize,
    voiced: bool,
    /// Frames since the voice began to swing, and frames that did not fit to the ones before.
    age: u32,
    strange: u32,
    /// The last swing that was heard for long enough to be sure, and how many looks ago.
    last: f32,
    since: u32,
    score: Vec<f32>,
    squares: Vec<f32>,
}

const SPAN: f32 = 1.5;

impl Ear {
    /// Listens for notes between `lowest` and `highest` Hz.
    pub fn new(rate: f32, lowest: f32, highest: f32) -> Self {
        let thin = ((rate / 12_000.0).round() as usize).max(1);
        let slow = rate / thin as f32;
        let lags = (((slow / highest) as usize).max(3), (slow / lowest).ceil() as usize + 1);
        let top = 2600.0;
        let need = ((lags.1 as f32 * (SPAN + 1.0)) as usize + 16) * thin;
        Self {
            rate,
            thin,
            low: Default::default(),
            tune: [Tune::q(top, 0.541, rate), Tune::q(top, 1.307, rate)],
            calm: Tape::new((need * 2).max((rate * 0.12) as usize)),
            small: Tape::new(need / thin * 2),
            turn: 0,
            room: lags,
            lags,
            strict: 0.5,
            hop: (rate / 250.0) as usize,
            due: 8,
            quick: false,
            frames: [Frame::default(); KEEP],
            newest: 0,
            voiced: false,
            age: 0,
            strange: 0,
            last: 0.0,
            since: u32::MAX,
            score: vec![0.0; lags.1 + 3],
            squares: vec![0.0; need / thin + 8],
        }
    }

    /// The same, but it only looks at the newest samples: earlier answers, a little rougher.
    pub fn fast(rate: f32, lowest: f32, highest: f32) -> Self {
        Self { quick: true, ..Self::new(rate, lowest, highest) }
    }

    /// How far the moments that it speaks about are behind.
    pub fn behind(&self) -> i64 {
        ((self.room.1 as f32 * (SPAN + 1.0) * 0.5) as i64 + 3) * self.thin as i64
    }

    /// Looks only for notes between these, within what it was made for.
    pub fn limit(&mut self, lowest: f32, highest: f32) {
        let slow = self.rate / self.thin as f32;
        self.lags = (
            ((slow / highest) as usize).clamp(self.room.0, self.room.1 - 4),
            ((slow / lowest).ceil() as usize + 1).clamp(self.room.0 + 4, self.room.1),
        );
    }

    pub fn frame(&self) -> Frame {
        self.frames[self.newest]
    }

    pub fn older(&self, k: usize) -> Frame {
        self.frames[(self.newest + KEEP - k.min(KEEP - 1)) % KEEP]
    }

    /// What was sung at this moment, between two frames if it has to be.
    pub fn when(&self, at: i64) -> Frame {
        let mut late = self.frame();
        if at >= late.at {
            return late;
        }
        for k in 1..KEEP {
            let early = self.older(k);
            if early.at <= at {
                let t = (at - early.at) as f32 / (late.at - early.at).max(1) as f32;
                let near = if t > 0.5 { late } else { early };
                let mix = |a: f32, b: f32| a + (b - a) * t;
                let period = if early.period > 0.0 && late.period > 0.0 && (early.period / late.period - 1.0).abs() < 0.12 {
                    mix(early.period, late.period)
                } else {
                    near.period
                };
                return Frame {
                    at,
                    period,
                    clear: mix(early.clear, late.clear),
                    level: mix(early.level, late.level),
                    pure: mix(early.pure, late.pure),
                };
            }
            late = early;
        }
        late
    }

    /// Takes one sample. Returns true when there is a new frame.
    #[inline]
    pub fn push(&mut self, x: f32) -> bool {
        let y = self.low[0].tick(x, &self.tune[0]).low;
        let y = self.low[1].tick(y, &self.tune[1]).low;
        self.calm.push(y);
        self.turn += 1;
        if self.turn >= self.thin {
            self.turn = 0;
            self.small.push(y);
        }
        self.due -= 1;
        if self.due > 0 {
            return false;
        }
        self.due = self.hop;
        for s in &mut self.low {
            s.settle();
        }
        self.listen();
        true
    }

    fn listen(&mut self) {
        let (lo, hi) = self.lags;
        let all = (self.room.1 as f32 * (SPAN + 1.0)) as usize + 4;
        let x = self.small.slice(self.small.now - all as i64 + 1, all);
        let mut sum = 0.0;
        self.squares[0] = 0.0;
        for (k, v) in x.iter().enumerate() {
            sum += v * v;
            self.squares[k + 1] = sum;
        }
        let level = (sum / all as f32).sqrt();
        let end = self.calm.now;
        let was = self.frame();
        let at = if self.quick { end } else { end - self.behind() };
        let quiet = Frame { at, level, ..Frame::default() };
        let mut new = quiet;
        if level > 3e-5 {
            let middle = all / 2;
            for lag in 2..=hi + 1 {
                let w = ((lag as f32 * SPAN) as usize).max(40).min(all - lag);
                let from = if self.quick { all - w - lag } else { middle - (w + lag) / 2 };
                let (a, b) = (&x[from..from + w], &x[from + lag..from + lag + w]);
                let both = self.squares[from + w] - self.squares[from] + self.squares[from + lag + w] - self.squares[from + lag];
                let cross = dot(a, b);
                self.score[lag] = 2.0 * cross / (both + 1e-9);
            }
            // Every hill is a candidate. Short swings are preferred, because two of them are as
            // similar as one, and so is what was sung a moment ago.
            let before = if was.period > 0.0 { was.period / self.thin as f32 } else { 0.0 };
            let trust = (self.age as f32 / 8.0).min(1.0);
            let worth = |s: f32, lag: f32| {
                let mut value = s - 0.018 * (lag / lo as f32).log2();
                if before > 0.0 {
                    // Not from the first moment on, which may have been wrong.
                    let far = 12.0 * (lag / before).log2();
                    value += trust * (0.06 * (-far * far * 0.4).exp() - 0.004 * far.abs().min(14.0));
                }
                value
            };
            // Value, place of the hill, and how similar.
            let mut some = [(f32::MIN, 0f32, 0f32); 5];
            // Very short distances always look alike, up to the first fall.
            let mut fallen = false;
            for lag in 3..=hi {
                let (a, s, c) = (self.score[lag - 1], self.score[lag], self.score[lag + 1]);
                fallen |= s < 0.5;
                if lag < lo || s < 0.3 || s < a || s < c || !(fallen || lag > lo * 4) {
                    continue;
                }
                // Thinned out, the top of a narrow hill lies between two samples.
                let bend = a - 2.0 * s + c;
                let shift = if bend < 0.0 { (0.5 * (a - c) / bend).clamp(-0.5, 0.5) } else { 0.0 };
                let top = (s - 0.25 * (a - c) * shift).min(1.0);
                let at = lag as f32 + shift;
                // The shorter the swing, the less of its top can be seen here.
                let value = worth(top, at) + 0.12 * (9.0 / at).min(1.0);
                if let Some(slot) = some.iter_mut().min_by(|p, q| p.0.total_cmp(&q.0))
                    && value > slot.0
                {
                    *slot = (value, at, top);
                }
            }
            // The best of them are looked at again with every sample.
            let mut best = (f32::MIN, 0f32, 0f32);
            // The same, for what is close to the last note, also after a gap of a tenth of a second.
            let mut near = best;
            let past = if self.since < 25 { self.last } else { was.period };
            let close = |period: f32| past > 0.0 && (12.0 * (period / past).log2()).abs() < 3.5;
            for (_, lag, _) in some.iter().filter(|c| c.1 > 0.0) {
                let (period, clear) = self.refine(lag * self.thin as f32, at);
                let value = worth(clear, period / self.thin as f32);
                if value > best.0 {
                    best = (value, period, clear);
                }
                if value > near.0 && close(period) {
                    near = (value, period, clear);
                }
            }
            if best.1 > 0.0 {
                let (mut period, mut clear) = (best.1, best.2);
                let goes_on = self.age >= 4 && was.period > 0.0 && (12.0 * (period / was.period).log2()).abs() < 3.5;
                // Two or three swings together are never more alike than one by itself.
                for part in [4.0, 3.0, 2.0] {
                    if period / part >= lo as f32 * self.thin as f32 {
                        let (p, c) = self.refine(period / part, at);
                        // Breath rings in the throat between 300 and 700 Hz. That spoils high
                        // notes, which lie above, and helps two or three swings of them.
                        // A slide makes every swing unlike the next, and then the ringing of the
                        // throat looks better than the note that has been sung until now.
                        let (room, least) = if p < 14.0 * self.thin as f32 {
                            (0.2, 0.55)
                        } else if goes_on {
                            (0.012, 0.88)
                        } else {
                            (0.03, 0.8)
                        };
                        if c > clear - room && c > least {
                            (period, clear) = (p, c);
                            break;
                        }
                    }
                }
                // A voice does not jump that far in the middle of a tone. If it seems so, it has
                // to stay there for a moment before it is believed.
                let far = past > 0.0 && (12.0 * (period / past).log2()).abs() > 7.0;
                // The throat of a low voice rings within every swing, and in the newest few
                // milliseconds that looks like a high note. Over a whole swing it does not.
                let rings = far
                    && period < past
                    && self.strange < 24
                    && self.lasts(period, past, at) < if near.1 > 0.0 { near.2 - 0.05 } else { 0.8 };
                let mut resumed = false;
                if rings && self.age < 8 {
                    self.strange += 1;
                    (period, clear) = if near.1 > 0.0 { (near.1, near.2) } else { (period, 0.0) };
                    resumed = true;
                } else if far && self.age >= 8 && (self.strange < 6 || rings) {
                    self.strange += 1;
                    (period, clear) =
                        if near.1 > 0.0 && near.2 > 0.45 { (near.1, near.2.max(was.clear * 0.95)) } else { (was.period, was.clear * 0.95) };
                } else {
                    self.strange = 0;
                }
                self.voiced = clear > if self.voiced || resumed { 0.44 + 0.36 * self.strict } else { 0.65 + 0.30 * self.strict };
                new.clear = clear;
                if self.voiced {
                    new.period = period;
                    new.pure = self.purity(period, at);
                }
            } else {
                self.voiced = false;
            }
        } else {
            self.voiced = false;
        }
        self.age = if self.voiced { self.age + 1 } else { 0 };
        self.since = self.since.saturating_add(1);
        if self.age >= 8 {
            (self.last, self.since) = (new.period, 0);
        }
        self.newest = (self.newest + 1) % KEEP;
        self.frames[self.newest] = new;
        // A single frame that disagrees with both neighbours is a slip.
        let (a, b, c) = (self.older(2), self.older(1), new);
        if a.period > 0.0
            && c.period > 0.0
            && (a.period / c.period - 1.0).abs() < 0.05
            && (b.period == 0.0 || (b.period / c.period - 1.0).abs() > 0.2)
        {
            let i = (self.newest + KEEP - 1) % KEEP;
            self.frames[i].period = 0.5 * (a.period + c.period);
        }
    }

    /// How well swings of this length resemble each other over a longer time.
    fn lasts(&self, period: f32, time: f32, at: i64) -> f32 {
        let (w, lag) = (time as usize, period.round() as usize);
        let from = if self.quick { at - (w + lag) as i64 + 1 } else { at - ((w + lag) / 2) as i64 };
        alike(self.calm.slice(from, w), self.calm.slice(from + lag as i64, w))
    }

    /// The exact length of a swing, close to `about`.
    fn refine(&self, about: f32, at: i64) -> (f32, f32) {
        let reach = (self.thin as f32 * 0.8).ceil() as usize + 1;
        let first = (about as usize).saturating_sub(reach).max(2);
        let w = ((about * SPAN) as usize).max(40 * self.thin);
        let score = |lag: usize| {
            let from = if self.quick { at - (w + lag) as i64 + 1 } else { at - ((w + lag) / 2) as i64 };
            alike(self.calm.slice(from, w), self.calm.slice(from + lag as i64, w))
        };
        let mut best = (f32::MIN, first);
        let mut all = [0f32; 48];
        let count = (2 * reach + 2).min(46);
        for k in 0..=count {
            all[k] = score(first + k);
            if all[k] > best.0 && k > 0 && k < count {
                best = (all[k], first + k);
            }
        }
        let k = best.1 - first;
        if k == 0 {
            return (about, all[0].clamp(0.0, 1.0));
        }
        let (a, b, c) = (all[k - 1], all[k], all[k + 1]);
        let bend = a - 2.0 * b + c;
        let shift = if bend < 0.0 { 0.5 * (a - c) / bend } else { 0.0 };
        (best.1 as f32 + shift.clamp(-0.5, 0.5), b.clamp(0.0, 1.0))
    }

    /// How much of the sound is its fundamental.
    fn purity(&self, period: f32, at: i64) -> f32 {
        let n = (period * 2.0).round() as usize;
        let from = if self.quick { at - n as i64 + 1 } else { at - n as i64 / 2 };
        let turn = std::f32::consts::TAU / period;
        let (sin, cos) = turn.sin_cos();
        let (mut c, mut s, mut re, mut im, mut all) = (1f32, 0f32, 0f32, 0f32, 1e-9f32);
        for x in self.calm.slice(from, n) {
            re += x * c;
            im += x * s;
            all += x * x;
            (c, s) = (c * cos - s * sin, c * sin + s * cos);
        }
        ((re * re + im * im) * 2.0 / n as f32 / all).min(1.0)
    }

    pub fn note(&self, period: f32) -> f32 {
        if period > 0.0 { 69.0 + 12.0 * (self.rate / period / 440.0).log2() } else { 0.0 }
    }
}
