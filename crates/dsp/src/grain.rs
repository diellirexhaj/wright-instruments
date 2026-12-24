//! Changing pitch without changing time.

use crate::delay::Line;

/// Shifts any sound by reading a delay line at another speed with overlapping windows. Made for
/// octaves, detuning and chords, where a little warble is welcome.
#[derive(Clone, Debug)]
pub struct Shift {
    line: Line,
    window: f32,
    phase: f32,
}

impl Shift {
    pub fn new(rate: f32, window_ms: f32) -> Self {
        let window = window_ms * rate / 1000.0;
        Self { line: Line::new(window as usize * 2 + 64), window, phase: 0.0 }
    }

    /// `ratio` 2 is an octave up.
    #[inline]
    pub fn tick(&mut self, x: f32, ratio: f32) -> f32 {
        self.line.push(x);
        self.phase += (1.0 - ratio) / self.window;
        self.phase -= self.phase.floor();
        let mut y = 0.0;
        for k in 0..3 {
            let p = (self.phase + k as f32 / 3.0).fract();
            let w = 0.5 - 0.5 * crate::osc::sine(p + 0.25);
            y += self.line.curve(2.0 + p * self.window) * w;
        }
        y * (2.0 / 3.0)
    }

    pub fn clear(&mut self) {
        self.line.clear();
    }
}

const MARKS: usize = 64;
const RING: usize = 16_384;

#[derive(Clone, Copy, Debug, Default)]
struct Mark {
    at: i64,
    period: f32,
}

/// The analysis half of a voice shifter: remembers the sound and where each swing of the vocal
/// cords starts. Many [`Singer`]s can sing from the same source.
pub struct Source {
    data: Vec<f32>,
    now: i64,
    marks: [Mark; MARKS],
    newest: usize,
    rest: f32,
    longest: f32,
}

impl Source {
    pub fn new(rate: f32, lowest: f32) -> Self {
        Self { data: vec![0.0; RING], now: 0, marks: [Mark::default(); MARKS], newest: 0, rest: rate * 0.005, longest: rate / lowest }
    }

    /// How far the output is behind.
    pub fn latency(&self) -> usize {
        (self.longest * 2.4) as usize
    }

    #[inline]
    fn read(&self, at: f64) -> f32 {
        let i = at.floor();
        let f = (at - i) as f32;
        let i = i as i64 as usize;
        let g = |k: usize| self.data[k & (RING - 1)];
        let (a, b, c, d) = (g(i.wrapping_sub(1)), g(i), g(i.wrapping_add(1)), g(i.wrapping_add(2)));
        let c1 = 0.5 * (c - a);
        let c2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
        let c3 = 0.5 * (d - a) + 1.5 * (b - c);
        ((c3 * f + c2) * f + c1) * f + b
    }

    /// Takes a sample and the length of one swing in samples, 0 for hiss and breath.
    #[inline]
    pub fn push(&mut self, x: f32, period: f32) {
        self.now += 1;
        self.data[self.now as usize & (RING - 1)] = x;
        let last = self.marks[self.newest];
        let voiced = period > 0.0;
        let p = if voiced { period.min(self.longest) } else { self.rest };
        let reach = if voiced { p * 0.22 } else { 0.0 };
        if self.now < last.at + (p + reach) as i64 {
            return;
        }
        let guess = last.at + p as i64;
        let mut at = guess;
        if voiced {
            // The strongest swing close to where it is expected.
            let mut best = f32::MIN;
            let r = reach as i64;
            for k in -r..=r {
                let v = self.data[(guess + k) as usize & (RING - 1)] - 0.02 * (k as f32 / r.max(1) as f32).abs();
                if v > best {
                    best = v;
                    at = guess + k;
                }
            }
        }
        self.newest = (self.newest + 1) % MARKS;
        self.marks[self.newest] = Mark { at, period: if voiced { p } else { -p } };
    }

    fn nearest(&self, at: f64) -> Mark {
        let mut best = self.marks[self.newest];
        for k in 1..MARKS {
            let m = self.marks[(self.newest + MARKS - k) % MARKS];
            if (m.at as f64 - at).abs() >= (best.at as f64 - at).abs() {
                break;
            }
            best = m;
        }
        best
    }
}

/// The other half: puts the swings together again at another distance.
pub struct Singer {
    out: Vec<f32>,
    next: f64,
}

impl Default for Singer {
    fn default() -> Self {
        Self { out: vec![0.0; RING], next: 0.0 }
    }
}

impl Singer {
    /// One sample. `ratio` changes the pitch, `formant` the size of the throat, separately.
    #[inline]
    pub fn tick(&mut self, source: &Source, ratio: f32, formant: f32) -> f32 {
        let time = source.now - source.latency() as i64;
        if self.next < time as f64 - 4.0 * source.longest as f64 {
            self.next = time as f64;
        }
        while self.next <= time as f64 + source.longest as f64 {
            let m = source.nearest(self.next);
            let voiced = m.period > 0.0;
            let p = m.period.abs().max(8.0);
            let (ratio, formant) = if voiced { (ratio.clamp(0.2, 5.0), formant.clamp(0.4, 2.5)) } else { (1.0, 1.0) };
            let half = if formant > 1.0 { p / formant } else { p };
            let gain = if voiced { (1.0 / ratio).sqrt() } else { 1.0 };
            let n = half as i64;
            let centre = self.next.round() as i64;
            for k in -n..=n {
                let w = 0.5 + 0.5 * crate::osc::sine(k as f32 / (2.0 * half) + 0.25);
                let i = centre + k;
                if i > time {
                    self.out[i as usize & (RING - 1)] += source.read(m.at as f64 + (k as f32 * formant) as f64) * w * gain;
                }
            }
            self.next += (p / ratio) as f64;
        }
        let slot = (time + 1).max(0) as usize & (RING - 1);
        std::mem::take(&mut self.out[slot])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::Tracker;

    #[test]
    fn a_voice_moves_by_the_ratio() {
        let rate = 48_000.0;
        for ratio in [0.75f32, 1.0, 1.26, 1.5] {
            let mut source = Source::new(rate, 75.0);
            let mut singer = Singer::default();
            let mut ear = Tracker::new(rate, 60.0, 1000.0, 100.0);
            let f = 196.0;
            for k in 0..48_000 {
                let p = (f * k as f32 / rate).fract();
                let x: f32 = (1..12).map(|h| (std::f32::consts::TAU * p * h as f32).cos() / h as f32).sum::<f32>() * 0.3;
                source.push(x, rate / f);
                ear.push(singer.tick(&source, ratio, 1.0));
            }
            let cents = 1200.0 * (ear.reading.freq / (f * ratio)).log2();
            assert!(cents.abs() < 8.0, "{ratio}: {cents} cents");
            assert!(ear.reading.clarity > 0.9, "{ratio}: {:?}", ear.reading);
        }
    }
}
