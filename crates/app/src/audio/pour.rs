//! Decides how much to hand over when there is only an output, which then sets the pace.

use super::bridge::Report;
use std::sync::Arc;

/// Most steps that are kept waiting.
const MOST: usize = 4;

/// After every step that the device takes, it gets the next one. Only if that turns out to be too
/// late, one more is kept waiting.
pub struct Pour {
    report: Arc<Report>,
    rate: f64,
    step: usize,
    /// Steps that lie ready after every turn.
    keep: usize,
    /// When the next sample would be heard if everything went on without a gap.
    expected: Option<f64>,
    turns: u32,
}

impl Pour {
    pub fn new(rate: f64, step: usize, report: Arc<Report>) -> Self {
        Self { report, rate, step: step.max(1), keep: 1, expected: None, turns: 0 }
    }

    pub fn wanted(&self, waiting: usize, room: usize) -> usize {
        (self.keep * self.step).saturating_sub(waiting).min(room)
    }

    /// Takes note of `count` samples that are handed over `now` and heard from `plays` on.
    pub fn poured(&mut self, count: usize, now: f64, plays: f64) {
        let step = self.step as f64 / self.rate;
        self.turns = self.turns.saturating_add(1);
        if let Some(expected) = self.expected
            && plays - expected > 0.5 * step
        {
            // The first moments of a device are never even.
            if self.turns as f64 * step > 0.5 {
                self.report.gap();
                self.keep = (self.keep + 1).min(MOST);
            }
        }
        self.expected = Some(plays + count as f64 / self.rate);
        super::player::tell_without_input(&self.report, now, plays, step);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shared device that takes 480 samples every 10 ms. `late` is how long the thread takes
    /// to wake up for its n-th step. Returns the gaps that are really there.
    fn run(late: fn(usize) -> f64, steps: usize) -> (usize, Arc<Report>) {
        let report = Arc::new(Report::default());
        let mut pour = Pour::new(48_000.0, 480, report.clone());
        let (mut waiting, mut gaps) = (480usize, 0);
        let mut free = 0.0f64;
        for n in 0..steps {
            let time = n as f64 * 0.01;
            // What was not there in time is missing.
            if waiting < 480 {
                gaps += (n > 60) as usize;
                waiting = 0;
            } else {
                waiting -= 480;
            }
            let now = (time + late(n)).max(free);
            if now >= time + 0.01 {
                // The thread sleeps through the next step and finds it later.
                free = now;
                continue;
            }
            let count = pour.wanted(waiting, 4800 - waiting);
            if count > 0 {
                pour.poured(count, now, time + 0.012 + waiting as f64 / 48_000.0);
                waiting += count;
            }
        }
        (gaps, report)
    }

    #[test]
    fn a_calm_computer_needs_a_single_step() {
        let (gaps, report) = run(|n| (n % 7) as f64 * 1e-4, 2000);
        assert_eq!((gaps, report.gaps()), (0, 0));
        // The way behind the step, half a step until a key is seen.
        assert!((report.delay_ms() - 17.0).abs() < 1.0, "{}", report.delay_ms());
    }

    #[test]
    fn a_restless_one_gets_more_and_then_has_peace() {
        let (gaps, report) = run(|n| if n % 97 == 96 { 0.0115 } else { 0.0002 }, 4000);
        assert!((1..=3).contains(&gaps), "{gaps} gaps in 41 late steps");
        assert!(report.gaps() >= 1);
        assert!(report.delay_ms() < 40.0, "{}", report.delay_ms());
    }
}
