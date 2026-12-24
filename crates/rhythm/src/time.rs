//! Musical time: lengths, swing, and gains that move without clicks.

/// Lengths to choose from. A bar has four quarters.
pub const LENGTHS: &[&str] = &[
    "Free", "1/128", "1/64", "1/32 T", "1/32", "1/16 T", "1/16", "1/8 T", "1/16 dot", "1/8", "1/4 T", "1/8 dot", "1/4", "1/2 T", "1/4 dot",
    "1/2", "1/2 dot", "1 bar", "2 bars", "3 bars", "4 bars", "8 bars", "16 bars", "32 bars",
];
/// The same in quarters.
pub const QUARTERS: [f64; 24] = [
    0.0,
    1.0 / 32.0,
    1.0 / 16.0,
    1.0 / 12.0,
    1.0 / 8.0,
    1.0 / 6.0,
    0.25,
    1.0 / 3.0,
    0.375,
    0.5,
    2.0 / 3.0,
    0.75,
    1.0,
    4.0 / 3.0,
    1.5,
    2.0,
    3.0,
    4.0,
    8.0,
    12.0,
    16.0,
    32.0,
    64.0,
    128.0,
];

/// Place of a length in the list, for presets and defaults.
pub const fn length(name: &str) -> usize {
    let mut k = 0;
    while k < LENGTHS.len() {
        let (a, b) = (LENGTHS[k].as_bytes(), name.as_bytes());
        let mut same = a.len() == b.len();
        let mut i = 0;
        while same && i < a.len() {
            same = a[i] == b[i];
            i += 1;
        }
        if same {
            return k;
        }
        k += 1;
    }
    panic!("there is no such length")
}

/// Where a straight pattern stands when every second step of `unit` quarters comes late. `share`
/// is how much of a pair the first step gets: 0.5 is straight, 0.667 a triplet.
#[inline]
pub fn swung(beat: f64, unit: f64, share: f64) -> f64 {
    if share <= 0.5001 {
        return beat;
    }
    let pair = beat / (2.0 * unit);
    let whole = pair.floor();
    let t = pair - whole;
    let t = if t < share { 0.5 * t / share } else { 0.5 + 0.5 * (t - share) / (1.0 - share) };
    (whole + t) * 2.0 * unit
}

/// How a curve runs, read once for each slice.
#[derive(Clone, Copy, Debug, Default)]
pub struct Run {
    /// Quarters, 0 if it runs in seconds.
    pub quarters: f64,
    pub seconds: f64,
    pub amount: f32,
    pub shift: f64,
}

/// What does not change within a slice.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pace {
    pub beat: f64,
    pub free: f64,
    /// Quarters and seconds since the last start.
    pub since: Option<(f64, f64)>,
    pub bps: f64,
    pub rate: f64,
    /// 0 follows the beat, everything else waits for a start.
    pub start: usize,
    /// 0 goes round, 1 plays once, 2 goes round while a key is held.
    pub play: usize,
    pub held: bool,
    pub unit: f64,
    pub share: f64,
}

impl Pace {
    /// Place in the curve, `samples` after the start of the slice, and the number of the round.
    #[inline]
    pub fn place(&self, r: &Run, samples: f64) -> (f32, i64) {
        let timed = r.quarters > 0.0;
        let go = |beat: f64, secs: f64| {
            if timed {
                swung(beat + samples * self.bps, self.unit, self.share) / r.quarters
            } else {
                (secs + samples / self.rate) / r.seconds
            }
        };
        let round = |t: f64| {
            let whole = t.floor();
            ((t - whole) as f32, whole as i64)
        };
        if self.start == 0 {
            return round(go(self.beat, self.free) + r.shift);
        }
        let Some((beat, secs)) = self.since else {
            return (1.0, 0);
        };
        let t = go(beat, secs);
        match self.play {
            1 => (((t + r.shift).clamp(0.0, 1.0)) as f32, 0),
            2 if !self.held => (1.0, 0),
            _ => round(t + r.shift),
        }
    }
}

/// Smooths several gains at once with two running averages. The middle of the average lies
/// `len` samples back, so that curves that are asked for `len` samples early arrive on time.
pub struct Soft<const N: usize> {
    rings: [Vec<[f32; N]>; 2],
    sums: [[f64; N]; 2],
    at: usize,
    len: usize,
}

impl<const N: usize> Soft<N> {
    pub fn new(longest: usize, value: [f32; N]) -> Self {
        let size = longest.max(1) + 1;
        Self { rings: [vec![value; size], vec![value; size]], sums: [value.map(|x| x as f64); 2], at: 0, len: 1 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    /// Another length in samples. The sums are taken again from what is still there.
    pub fn set(&mut self, len: usize) {
        let size = self.rings[0].len();
        let len = len.clamp(1, size - 1);
        if len == self.len {
            return;
        }
        self.len = len;
        for (ring, sum) in self.rings.iter().zip(&mut self.sums) {
            *sum = [0.0; N];
            for k in 1..=len {
                let row = &ring[(self.at + size - k) % size];
                for (s, x) in sum.iter_mut().zip(row) {
                    *s += *x as f64;
                }
            }
        }
    }

    #[inline]
    pub fn tick(&mut self, x: [f32; N]) -> [f32; N] {
        let size = self.rings[0].len();
        let old = if self.at >= self.len { self.at - self.len } else { self.at + size - self.len };
        let part = 1.0 / self.len as f64;
        let mut now = x;
        for (ring, sum) in self.rings.iter_mut().zip(&mut self.sums) {
            let gone = ring[old];
            ring[self.at] = now;
            for k in 0..N {
                sum[k] += now[k] as f64 - gone[k] as f64;
                now[k] = (sum[k] * part) as f32;
            }
        }
        self.at += 1;
        if self.at == size {
            self.at = 0;
        }
        now
    }

    /// Everything is at these values, without a way there.
    pub fn jump(&mut self, x: [f32; N]) {
        for ring in &mut self.rings {
            ring.fill(x);
        }
        self.sums = [x.map(|v| v as f64 * self.len as f64); 2];
    }
}

/// Hears where something is struck: a fast and a slow view of the level, compared.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ear {
    fast: f32,
    slow: f32,
    wait: f32,
    armed: bool,
}

impl Ear {
    /// Returns how strong the stroke is if one starts with this sample. `floor` is the least
    /// level, `wait` the seconds in which no other stroke can follow.
    #[inline]
    pub fn tick(&mut self, x: f32, floor: f32, wait: f32, rate: f32) -> Option<f32> {
        let x = x.abs();
        self.fast = if x > self.fast { x } else { self.fast * (1.0 - 90.0 / rate) };
        self.slow += (self.fast - self.slow) * if self.fast > self.slow { 45.0 } else { 16.0 } / rate;
        self.wait -= 1.0;
        if self.fast < 1.35 * self.slow || self.fast < 0.5 * floor {
            self.armed = true;
        }
        if self.armed && self.wait <= 0.0 && self.fast > floor && self.fast > 1.9 * self.slow {
            self.armed = false;
            self.wait = wait * rate;
            return Some(self.fast);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swing_moves_only_the_second_step() {
        assert_eq!(length("1/4"), 12);
        assert_eq!(QUARTERS[length("1 bar")], 4.0);
        assert_eq!(swung(3.25, 0.25, 0.5), 3.25);
        // With a share of two thirds the second sixteenth comes after a third of a quarter.
        assert!((swung(1.0 / 3.0, 0.25, 2.0 / 3.0) - 0.25).abs() < 1e-3);
        assert!((swung(7.5, 0.25, 0.7) - 7.5).abs() < 1e-9);
    }

    #[test]
    fn the_average_has_its_middle_where_it_should() {
        let mut s: Soft<1> = Soft::new(400, [0.0]);
        s.set(100);
        // A ramp comes out unchanged, 99 samples late (the middle between 0 and 198).
        let mut last = 0.0;
        for k in 0..1000 {
            last = s.tick([k as f32])[0];
        }
        assert!((last - (999.0 - 99.0)).abs() < 1e-2, "{last}");
        s.set(20);
        for k in 1000..1400 {
            last = s.tick([k as f32])[0];
        }
        assert!((last - (1399.0 - 19.0)).abs() < 1e-2, "{last}");
    }

    #[test]
    fn strokes_are_heard_once() {
        let rate = 48_000.0;
        let mut ear = Ear::default();
        let mut found = Vec::new();
        for i in 0..96_000 {
            let t = (i % 24_000) as f32 / rate;
            let x = (std::f32::consts::TAU * 55.0 * t).sin() * (-t * 9.0).exp() * 0.7;
            if ear.tick(x, 0.05, 0.05, rate).is_some() {
                found.push(i);
            }
        }
        assert_eq!(found.len(), 4, "{found:?}");
        for (k, i) in found.iter().enumerate() {
            assert!(i - k * 24_000 < 150, "{found:?}");
        }
    }
}
