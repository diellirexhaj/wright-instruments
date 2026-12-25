//! Cuts a voice into its swings and puts them together again at other distances. The distance
//! makes the pitch, the speed at which each swing is read makes the size of the throat.

use super::ear::Ear;
use super::matching;
use super::tape::{Sinc, Tape};

/// Enough for a third of a second of the highest notes.
const MARKS: usize = 512;
const GRAINS: usize = 18;

/// The same point in every swing of the vocal cords. Where nothing swings, marks follow each
/// other at a fixed distance.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mark {
    pub at: f64,
    /// Length of the swing, 0 for breath and hiss.
    pub period: f32,
    pub pure: f32,
}

#[derive(Clone)]
pub struct Cycles {
    marks: [Mark; MARKS],
    newest: usize,
    rest: f32,
}

impl Cycles {
    pub fn new(rate: f32) -> Self {
        Self { marks: [Mark::default(); MARKS], newest: 0, rest: rate * 0.005 }
    }

    fn put(&mut self, m: Mark) {
        self.newest = (self.newest + 1) % MARKS;
        self.marks[self.newest] = m;
    }

    pub fn last(&self) -> Mark {
        self.marks[self.newest]
    }

    /// Finds the swings up to the moment `until`.
    pub fn follow(&mut self, ear: &Ear, until: i64) {
        let now = ear.calm.now;
        if self.last().at < (now - (self.rest * 40.0) as i64) as f64 {
            self.put(Mark { at: (now - (self.rest * 20.0) as i64) as f64, ..Mark::default() });
        }
        for _ in 0..64 {
            let last = self.last();
            let f = ear.when(last.at as i64 + (last.period * 0.5) as i64);
            if f.period <= 0.0 {
                let at = last.at + self.rest as f64;
                if at > until as f64 {
                    return;
                }
                self.put(Mark { at, ..Mark::default() });
                continue;
            }
            let p = f.period;
            let w = p as usize;
            let reach = (p * 0.05).ceil() as usize + 1;
            if last.at + (p * 1.6) as f64 + reach as f64 + 2.0 > now as f64 || last.at + p as f64 > until as f64 {
                return;
            }
            let at = if last.period <= 0.0 {
                // A note begins. Its first mark sits on the strongest swing.
                let from = last.at as i64 + (self.rest * 0.3) as i64;
                self.strongest(ear, from, w) as f64
            } else {
                let (lag, alike) = matching(&ear.calm, last.at.round() as i64, w, p, reach);
                let lag = if alike > 0.4 { lag } else { p };
                // The marks should stay near the blows of the vocal cords, or the windows would
                // cut them in half. So slowly that nobody hears it. A tone without overtones has
                // two equal blows, up and down, and would never come to rest.
                let middle = (last.at + lag as f64).round() as i64;
                let off = (self.strongest(ear, middle - w as i64 / 2, w) - middle) as f32 / p;
                last.at + (lag + if off.abs() > 0.22 && f.pure < 0.9 { off.signum() * 0.0012 * p } else { 0.0 }) as f64
            };
            self.put(Mark { at, period: p, pure: f.pure });
        }
    }

    fn strongest(&self, ear: &Ear, from: i64, w: usize) -> i64 {
        let x = ear.calm.slice(from, w);
        let mut best = (0f32, 0usize);
        for (k, v) in x.iter().enumerate() {
            if v.abs() > best.0 {
                best = (v.abs(), k);
            }
        }
        from + best.1 as i64
    }

    pub fn nearest(&self, at: f64) -> Mark {
        let mut best = self.marks[self.newest];
        for k in 1..MARKS {
            let m = self.marks[(self.newest + MARKS - k) % MARKS];
            if (m.at - at).abs() >= (best.at - at).abs() {
                break;
            }
            best = m;
        }
        best
    }
}

/// Half a swing of a cosine: 1 at 0, and 0 at 1.
#[inline]
fn window(t: f32) -> f32 {
    let x = (t.min(1.0) - 0.5) * std::f32::consts::PI;
    let y = x * x;
    0.5 - 0.5 * x * (1.0 + y * (-0.166_666_57 + y * (0.008_333_03 + y * (-0.000_198_07 + y * 2.6e-6))))
}

/// What a voice should do now.
#[derive(Clone, Copy, Debug)]
pub struct Sung {
    /// Samples that the swings are taken from earlier. May change at any time.
    pub back: f64,
    /// A fixed moment to take all swings from, for holding a sound for ever. NaN if not.
    pub place: f64,
    /// Length of a swing that comes out, in samples. 0 leaves the pitch alone.
    pub period: f32,
    /// Size of the throat: 1 is the singer's own, more is smaller.
    pub throat: f32,
    /// How much the throat moves with the pitch, 0 to 1.
    pub loose: f32,
}

impl Default for Sung {
    fn default() -> Self {
        Self { period: 0.0, throat: 1.0, loose: 0.0, back: 0.0, place: f64::NAN }
    }
}

impl Sung {
    /// The moment that is sung at `next`.
    fn from(&self, next: f64) -> f64 {
        if self.place.is_nan() { next - self.back } else { self.place }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Grain {
    out: f64,
    from: f64,
    left: f32,
    right: f32,
    speed: f32,
    gain: f32,
    table: usize,
    on: bool,
}

/// Sings the swings of [`Cycles`] again. Many singers can share one voice.
pub struct Singer {
    grains: [Grain; GRAINS],
    slot: usize,
    next: f64,
    hop: f64,
    rest: f64,
    seed: u32,
}

impl Singer {
    pub fn new(rate: f32) -> Self {
        Self { grains: [Grain::default(); GRAINS], slot: 0, next: 0.0, hop: 0.0, rest: (rate * 0.005) as f64, seed: 77 }
    }

    pub fn clear(&mut self) {
        self.grains = [Grain::default(); GRAINS];
        self.next = 0.0;
    }

    /// How much higher the voice gets, and how fast a swing is read for that.
    fn reading(m: &Mark, how: &Sung) -> (f32, f32) {
        let ratio = (m.period / how.period).clamp(0.12, 8.0);
        // A sound with hardly any overtones has no throat that could be kept, and trying to
        // would only add overtones that were not there.
        let t = ((m.pure - 0.955) / 0.03).clamp(0.0, 1.0);
        let loose = how.loose.max(t * t * (3.0 - 2.0 * t));
        (ratio, ((ratio.ln() * loose).exp() * how.throat).max(ratio / 7.5).min(6.0))
    }

    fn cut(&mut self, cycles: &Cycles, how: &Sung) {
        let mut from = how.from(self.next);
        if !how.place.is_nan() {
            // Never the same swing twice in a row, or it would buzz.
            self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            from += ((self.seed >> 16) as f64 / 65_536.0 - 0.5) * self.rest * if how.period > 0.0 { 5.0 } else { 12.0 };
        }
        let m = cycles.nearest(from);
        let voiced = m.period > 0.0 && how.period > 0.0;
        let (hop, speed, from, wide) = if voiced {
            let (ratio, speed) = Self::reading(&m, how);
            ((m.period / ratio) as f64, speed, m.at, ratio / speed)
        } else {
            let speed = how.throat.clamp(0.4, 2.5);
            (self.rest, speed, from, 1.0)
        };
        let before = if self.hop > 0.0 { self.hop } else { hop };
        self.slot = (self.slot + 1) % GRAINS;
        self.grains[self.slot] = Grain {
            out: self.next,
            from,
            left: (before as f32 * wide).max(8.0),
            right: (hop as f32 * wide).max(8.0),
            speed,
            gain: (1.0 / wide).sqrt(),
            table: Sinc::choose(speed),
            on: true,
        };
        self.hop = hop;
        self.next += hop;
    }

    /// Adds `out.len()` samples, the first of which belongs to the moment `first` of the tapes.
    /// `level` goes from its first to its second value.
    pub fn run<const N: usize>(
        &mut self,
        tapes: [&Tape; N],
        sinc: &Sinc,
        cycles: &Cycles,
        first: i64,
        how: &Sung,
        level: (f32, f32),
        out: [&mut [f32]; N],
    ) {
        let n = out[0].len();
        let end = (first + n as i64) as f64;
        if self.next < first as f64 - 2.0 * self.rest || self.next > end + self.rest * 30.0 {
            self.next = first as f64;
            self.hop = 0.0;
        }
        for _ in 0..64 {
            // Half of the window lies before the middle of a grain.
            let ahead = if self.hop > 0.0 { self.hop * if how.period > 0.0 { self.wide(cycles, how) as f64 } else { 1.0 } } else { 0.0 };
            if self.next - ahead.max(8.0) > end {
                break;
            }
            self.cut(cycles, how);
        }
        let step = (level.1 - level.0) / n as f32;
        let last = (tapes[0].now - super::tape::TAPS as i64 / 2 - 1) as f64;
        let mut out = out;
        for g in &mut self.grains {
            if !g.on {
                continue;
            }
            let start = ((g.out - g.left as f64).ceil() as i64 - first).max(0) as usize;
            let stop = (((g.out + g.right as f64).floor() as i64 - first + 1).max(0) as usize).min(n);
            if g.out + g.right as f64 <= end {
                g.on = false;
            }
            let begin = (first as f64 - g.out) as f32;
            let base = g.from as i64;
            let (part, room) = ((g.from - base as f64) as f32, (last - base as f64) as f32);
            let (left, right) = (1.0 / g.left, 1.0 / g.right);
            for i in start..stop {
                let d = begin + i as f32;
                let w = window(d.abs() * if d < 0.0 { left } else { right });
                let at = (part + d * g.speed).min(room);
                // Rounded down without calling anything.
                let k = at as i64 - (at < 0.0) as i64;
                let a = w * g.gain * (level.0 + step * i as f32);
                for (o, t) in out.iter_mut().zip(&tapes) {
                    o[i] += a * t.between(base + k, at - k as f32, sinc, g.table);
                }
            }
        }
    }

    fn wide(&self, cycles: &Cycles, how: &Sung) -> f32 {
        let m = cycles.nearest(how.from(self.next));
        if m.period <= 0.0 {
            return 1.0;
        }
        let (ratio, speed) = Self::reading(&m, how);
        ratio / speed
    }
}
