//! Says when the next step of a pattern begins: with the song when it runs, else by itself.

#[derive(Clone, Copy, Debug)]
pub struct Clock {
    /// Beats since the start, when the song stands still.
    own: f64,
    last: i64,
}

impl Default for Clock {
    fn default() -> Self {
        Self { own: 0.0, last: i64::MIN }
    }
}

impl Clock {
    pub fn stop(&mut self) {
        *self = Self::default();
    }

    pub fn runs(&self) -> bool {
        self.last != i64::MIN
    }

    /// Takes back samples that were promised but not used.
    pub fn give_back(&mut self, n: usize, per: f64) {
        self.own -= n as f64 * per;
    }

    /// `len` is the length of a step in beats, `swing` 0 to 1 how late every second one is. Goes
    /// on by at most `left` samples and returns how many, and the number of the step that begins
    /// just now.
    pub fn next(&mut self, beat: Option<f64>, per: f64, len: f64, swing: f32, left: usize) -> (usize, Option<i64>) {
        // Half a sample of grace, because beats are only nearly exact.
        let now = beat.unwrap_or(self.own) + 0.5 * per;
        let two = 2.0 * len;
        let pair = (now / two).floor();
        let inside = now - pair * two;
        let middle = len * (1.0 + 0.6 * swing as f64);
        let late = inside >= middle;
        let step = 2 * pair as i64 + late as i64;
        let next = if late { two - inside } else { middle - inside };
        let n = ((next / per).ceil().max(1.0) as usize).min(left);
        let new = (step != self.last).then_some(step);
        self.last = step;
        self.own = beat.unwrap_or(self.own) + n as f64 * per;
        (n, new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_come_on_time_and_swing() {
        // Sixteenths at 120 beats and 48 kHz are 6000 samples apart.
        let per = 120.0 / 60.0 / 48_000.0;
        let starts = |swing: f32| {
            let (mut c, mut at, mut out) = (Clock::default(), 0usize, Vec::new());
            while at < 30_000 {
                let (n, new) = c.next(None, per, 0.25, swing, 256);
                if let Some(k) = new {
                    out.push((k, at));
                }
                at += n;
            }
            out
        };
        for (k, at) in starts(0.0) {
            assert!((at as i64 - 6000 * k).abs() <= 1, "{k} {at}");
        }
        let s = starts(0.5);
        assert!((s[1].1 as i64 - 7800).abs() <= 1 && (s[2].1 as i64 - 12_000).abs() <= 1, "{s:?}");
    }
}
