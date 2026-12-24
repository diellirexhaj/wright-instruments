//! Tells an s from a bright tone, a breath from a word and a pop from a low voice.

use super::{AT_CUT, AT_NOW, AT_SOUND, SHOWN, level_of};
use crate::spectral::{Places, Reach, show};
use wright_core::Ctx;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{db, glide, mix, span, to_db};

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub threshold: f32,
    pub range: f32,
    /// Only the peaks of the s itself are cut.
    pub shave: bool,
    pub voice: usize,
    pub sure: f32,
    pub low: f32,
    pub high: f32,
    pub follow: bool,
    pub attack: f32,
    pub release: f32,
    /// Threshold, range, from, to.
    pub harsh: Option<(f32, f32, f32, f32)>,
    /// Finds, range.
    pub breath: Option<(f32, f32)>,
    /// Finds, range, below.
    pub pop: Option<(f32, f32, f32)>,
    pub link: f32,
    pub place: usize,
    pub steer: bool,
    pub hop: usize,
}

/// Where the s of a voice lies compared to a middle one, and how far the highs have to stand above
/// the rest before it can be an s, and to be surely one.
const KNOWN: [(f32, f32, f32); 6] =
    [(0.85, -9.0, 1.0), (1.0, -8.0, 2.0), (1.15, -8.0, 2.0), (1.3, -7.0, 3.0), (1.0, 1.0, 9.0), (1.0, f32::MIN, f32::MIN)];

pub fn shift(voice: usize) -> f32 {
    KNOWN[voice.min(5)].0
}

pub struct Hearing {
    rate: f32,
    size: usize,
    spread: f32,
    bins: usize,
    power: Vec<f32>,
    level: Vec<f32>,
    smooth: Vec<f32>,
    sums: Vec<f64>,
    near: Reach,
    places: Places,
    /// Cut of every bin in dB.
    bin: [Vec<f32>; 2],
    /// Noise in dB below a flat spectrum, slowly followed.
    flat: [f32; 2],
    /// Usual level of the voice, and for how many seconds it was heard.
    usual: f32,
    heard: f32,
    low_key: Svf,
    low_tune: Tune,
    low_freq: f32,
    low_level: f32,
    pub cut: [f32; 2],
    pub breath: f32,
    pub pop: f32,
    pub sure: f32,
    pub shaved: f32,
    highs: f32,
    harsh: f32,
}

/// The level of a voice that needs no correction of the threshold.
pub const NORMAL: f32 = -20.0;

impl Hearing {
    pub fn new(size: usize, rate: f32, spread: f32) -> Self {
        let bins = size / 2 + 1;
        let mut near = Reach::default();
        near.set(bins, |_| 0.12);
        Self {
            rate,
            size,
            spread,
            bins,
            power: vec![0.0; bins],
            level: vec![-120.0; bins],
            smooth: vec![-120.0; bins],
            sums: vec![0.0; bins + 1],
            near,
            places: Places::new(SHOWN, size, rate),
            bin: [vec![0.0; bins], vec![0.0; bins]],
            flat: [-20.0; 2],
            usual: NORMAL,
            heard: 0.0,
            low_key: Svf::default(),
            low_tune: Tune::q(140.0, 0.6, rate),
            low_freq: 140.0,
            low_level: 0.0,
            cut: [0.0; 2],
            breath: 0.0,
            pop: 0.0,
            sure: 0.0,
            shaved: 0.0,
            highs: 0.0,
            harsh: 0.0,
        }
    }

    /// The lowest part is too slow for the spectrum, so that it is followed on its own.
    #[inline]
    pub fn low(&mut self, x: f32) {
        let y = self.low_key.tick(x, &self.low_tune).low.abs();
        self.low_level = if y > self.low_level { y } else { self.low_level * 0.9997 };
    }

    /// Bins from one frequency to another.
    fn part(&self, from: f32, to: f32) -> std::ops::Range<usize> {
        let per_hz = self.size as f32 / self.rate;
        let a = ((from * per_hz).round() as usize).clamp(1, self.bins - 2);
        a..((to * per_hz).round() as usize).clamp(a + 1, self.bins - 1)
    }

    fn sum(&self, from: f32, to: f32) -> f32 {
        level_of(self.power[self.part(from, to)].iter().sum::<f32>() / self.spread)
    }

    /// How far the mean of the levels lies below the level of the mean: about -3 dB for noise,
    /// -20 and less for a tone.
    fn flatness(&self, from: f32, to: f32) -> f32 {
        let part = &self.power[self.part(from, to)];
        let n = part.len() as f32;
        let mean = part.iter().sum::<f32>() / n;
        part.iter().map(|p| level_of(*p)).sum::<f32>() / n - level_of(mean)
    }

    /// How much every bin has to go down so that nothing in a part passes a line that lies `want`
    /// below its highest peak.
    fn shave(&mut self, c: usize, from: f32, to: f32, want: f32, set: impl Fn(&mut f32, f32)) -> f32 {
        let part = self.part(from, to);
        let top = self.smooth[part.clone()].iter().fold(-200f32, |m, x| m.max(*x));
        let mut most = 0f32;
        for k in part {
            let cut = (self.smooth[k] - top + want).max(0.0);
            most = most.max(cut);
            set(&mut self.bin[c][k], cut);
        }
        most
    }

    pub fn look(&mut self, power: &[Vec<f32>; 4], gain: &mut [Vec<f32>; 2], s: &Settings) {
        let first = if s.steer { 2 } else { 0 };
        let per_second = self.rate / s.hop as f32;
        let (shift, unlikely, surely) = KNOWN[s.voice.min(5)];
        let (low, high) = ((s.low * shift).min(self.rate * 0.4), (s.high * shift).min(self.rate * 0.47));
        let (up, down) = (glide(s.attack, per_second), glide(s.release, per_second));
        self.sure = 0.0;
        self.shaved = 0.0;
        let offset = if s.follow { (self.usual - NORMAL).clamp(-40.0, 20.0) } else { 0.0 };
        let mut total = -120f32;
        for c in 0..2 {
            let busy = s.place == 0 || s.place == c + 1;
            if !busy {
                self.cut[c] = 0.0;
                self.bin[c].fill(0.0);
                gain[c].fill(1.0);
                continue;
            }
            let link = if s.place == 0 { s.link * 0.5 } else { 0.0 };
            for ((o, a), b) in self.power.iter_mut().zip(&power[first + c]).zip(&power[first + 1 - c]) {
                *o = mix(*a, *b, link);
            }
            let highs = self.sum(low, high);
            let rest = self.sum(120.0, low * 0.62);
            let all = self.sum(100.0, high);
            total = total.max(all);
            let flat = self.flatness(low, high);
            self.flat[c] += (flat - self.flat[c]) * glide(0.004, per_second);
            let ratio = if unlikely == f32::MIN { 1.0 } else { span(highs - rest, unlikely, surely, 0.0, 1.0) };
            let noise = span(self.flat[c], -13.0, -8.0, 0.0, 1.0);
            let sure = ratio * mix(1.0, noise, s.sure);
            let over = highs - s.threshold - offset;
            let over = if over <= -2.0 {
                0.0
            } else if over >= 2.0 {
                over
            } else {
                (over + 2.0).powi(2) / 8.0
            };
            let want = over.min(s.range) * sure;
            if highs > -80.0 {
                self.sure = self.sure.max(sure);
                self.highs = ratio;
            }
            for (l, p) in self.level.iter_mut().zip(&self.power) {
                *l = level_of(*p);
            }
            if s.shave || s.harsh.is_some() {
                self.near.mean(&self.level, &mut self.sums, &mut self.smooth);
            }
            let follow = |now: &mut f32, cut: f32| *now += (cut - *now) * if cut > *now { up } else { down };
            let harsh = s.harsh.map(|(line, range, from, to)| {
                let over = (self.sum(from, to) - line - offset).clamp(0.0, range);
                (from, to, over)
            });
            // Everything that is not cut now comes back.
            for x in &mut self.bin[c] {
                *x -= *x * down;
            }
            let back = |x: f32| x / (1.0 - down).max(1e-3);
            self.harsh = 0.0;
            if let Some((from, to, want)) = harsh {
                self.harsh = self.shave(c, from, to, want, |now, cut| {
                    *now = back(*now);
                    follow(now, cut)
                });
            }
            if s.shave {
                let most = self.shave(c, low * 0.9, high * 1.1, want, |now, cut| {
                    *now = back(*now);
                    follow(now, cut)
                });
                self.shaved = self.shaved.max(most);
                self.cut[c] = 0.0;
            } else {
                self.cut[c] = want;
            }
            for (g, x) in gain[c].iter_mut().zip(&self.bin[c]) {
                *g = if *x < 0.002 { 1.0 } else { db(-*x) };
            }
        }
        // The usual level only learns from what is loud enough to be the voice.
        // The first words count at once, later ones less and less.
        if total > -70.0 && (self.heard == 0.0 || total > self.usual - 18.0) {
            self.heard += 1.0 / per_second;
            let slowest: f32 = if total > self.usual { 0.5 } else { 1.6 };
            self.usual +=
                (total - self.usual) * if self.heard < 2.0 / per_second { 1.0 } else { glide(slowest.min(self.heard), per_second) };
        } else if total > -70.0 {
            self.usual += (total - self.usual) * glide(12.0, per_second);
        }
        self.breath = s.breath.map_or(0.0, |(find, range)| {
            let ease = (find - 0.5) * 14.0;
            let (bass, mid, top) = (self.sum(90.0, 450.0), self.sum(900.0, 4500.0), self.sum(5500.0, 14_000.0));
            let flat = self.flatness(900.0, 6000.0);
            range
                * span(self.usual - total, 14.0 - ease, 20.0 - ease, 0.0, 1.0)
                * span(total, -84.0, -74.0, 0.0, 1.0)
                * span(mid - bass, -2.0 - ease, 5.0 - ease, 0.0, 1.0)
                * span(mid - top, -9.0 - ease, -3.0 - ease, 0.0, 1.0)
                * span(flat, -16.0, -10.0, 0.0, 1.0)
        });
        self.pop = s.pop.map_or(0.0, |(find, range, freq)| {
            if freq != self.low_freq {
                self.low_freq = freq;
                self.low_tune = Tune::q(freq, 0.6, self.rate);
            }
            let low = to_db(self.low_level);
            let over = low - (self.usual - 1.0 - (find - 0.5) * 20.0);
            (over * 2.0).clamp(0.0, range) * span(low - self.sum(300.0, 4000.0), -6.0, 3.0, 0.0, 1.0) * span(low, -60.0, -50.0, 0.0, 1.0)
        });
    }

    pub fn show(&self, ctx: &Ctx) {
        show(&ctx.shared, AT_SOUND, &self.places, &self.level, 0.4);
        show(&ctx.shared, AT_CUT, &self.places, &self.bin[0], 1.0);
        for (k, x) in [
            self.highs,
            span(self.flat[0].max(self.flat[1]), -13.0, -8.0, 0.0, 1.0),
            self.sure,
            self.cut[0].max(self.shaved),
            self.harsh,
            self.breath,
            self.pop,
        ]
        .into_iter()
        .enumerate()
        {
            ctx.probe(AT_NOW + k, x);
        }
        ctx.probe(AT_NOW + 8, self.usual);
    }
}
