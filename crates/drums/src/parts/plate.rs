//! Cymbals. A thin plate of bronze has hundreds of modes, and when it swings widely they push
//! each other: what the stick puts into the slow ones climbs up to the fast ones within some
//! hundredths of a second. Three banks of modes in a row do the same here, each driven by the
//! stick and by the bent movement of the one below.

use super::bank::Bank;
use super::dice;
use wright_core::SLICE;

const LOW: usize = 96;
const MID: usize = 176;
const HIGH: usize = 232;
const BELL: usize = 16;
/// The banks swing widely inside, because the bend depends on it; this makes them as loud as a drum.
const OUT: f32 = 0.045;
/// Ratios of the strong partials of a bell that is formed in the middle of a plate.
const BELLS: [f32; BELL] = [1.0, 1.183, 1.506, 1.74, 2.0, 2.31, 2.514, 2.662, 3.011, 3.37, 3.92, 4.166, 4.72, 5.18, 6.05, 7.1];

/// What a cymbal is like.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Alloy {
    /// Lowest mode in Hz, and the borders between the three banks.
    pub first: f32,
    pub middle: f32,
    pub top: f32,
    /// Seconds until the slow modes have lost 60 dB, and where the faster ones start to lose more.
    pub ring: f32,
    pub dull: f32,
    /// How easily the energy climbs.
    pub wash: f32,
    /// Pitch and strength of the bell.
    pub bell: f32,
    pub bell_level: f32,
    /// Share of the low modes in what is heard. A heavy ride has more, a splash less.
    pub body: f32,
    pub seed: u32,
}

pub struct Plate {
    pub low: Bank,
    pub mid: Bank,
    pub high: Bank,
    pub bell: Bank,
    long: Vec<f32>,
    alloy: Option<Alloy>,
    rate: f32,
    /// Mean square of the slow movement.
    sway: f32,
    /// Decay of each mode when two plates lie on each other, for a hi-hat.
    shut: f32,
}

impl Plate {
    pub fn new(rate: f32) -> Self {
        Self {
            low: Bank::new(LOW, rate),
            mid: Bank::new(MID, rate),
            high: Bank::new(HIGH, rate),
            bell: Bank::new(BELL, rate),
            long: vec![1.0; LOW + MID + HIGH + BELL],
            alloy: None,
            rate,
            sway: 0.0,
            shut: -1.0,
        }
    }

    pub fn is_quiet(&self) -> bool {
        self.low.is_quiet() && self.mid.is_quiet() && self.high.is_quiet() && self.bell.is_quiet()
    }

    pub fn silence(&mut self) {
        for b in [&mut self.low, &mut self.mid, &mut self.high, &mut self.bell] {
            b.silence();
        }
        self.sway = 0.0;
    }

    pub fn shape(&mut self, a: &Alloy) {
        if self.alloy == Some(*a) {
            return;
        }
        let fresh = self.alloy.is_none_or(|b| b.seed != a.seed);
        self.alloy = Some(*a);
        self.shut = -1.0;
        let parts =
            [(LOW, a.first, a.middle, 1.12), (MID, a.middle, a.middle * 3.9, 1.0), (HIGH, a.middle * 3.9, a.top.max(a.middle * 4.5), 0.9)];
        let mut at = 0;
        for (which, (n, from, to, bow)) in parts.into_iter().enumerate() {
            let bank = [&mut self.low, &mut self.mid, &mut self.high].into_iter().nth(which);
            let Some(bank) = bank else { continue };
            for i in 0..n {
                let d = |k: u32| dice(a.seed, at as u32, k);
                let f = from + (to - from) * ((i as f32 + d(0)) / n as f32).powf(bow);
                let t = a.ring / (1.0 + (f / a.dull).powf(1.05)) * (0.8 + 0.4 * d(1));
                self.long[at] = t;
                bank.set(i, f, t);
                if fresh || which == 0 {
                    // Each microphone hears its own mixture, so that the sound is wide.
                    let size = if which == 0 { 0.35 + 1.1 * d(2) * d(2) } else { 0.5 + 0.75 * d(2) * d(2) };
                    let sign = if d(3) > 0.5 { 1.0 } else { -1.0 };
                    let turn = (d(4) - 0.5) * 1.1;
                    let flip = if d(5) > 0.80 { -1.0 } else { 1.0 };
                    let loud = size
                        * sign
                        * match which {
                            0 => (f / 700.0).min(1.0).powf(0.8) * a.body,
                            1 => 1.0,
                            _ => 1.25 * OUT,
                        };
                    bank.gain(i, loud * (0.785 + turn).cos() * 1.41, loud * (0.785 + turn).sin() * 1.41 * flip);
                }
                at += 1;
            }
        }
        for (i, r) in BELLS.iter().enumerate() {
            let d = |k: u32| dice(a.seed, 900 + i as u32, k);
            let f = a.bell * r * (0.985 + 0.03 * d(0));
            let t = 0.55 * a.ring / (1.0 + f / (a.dull * 1.6)) * (0.7 + 0.6 * d(1));
            self.long[at] = t;
            self.bell.set(i, f, t);
            let loud = OUT * a.bell_level * (0.4 + 0.8 * d(2)) / (1.0 + 0.12 * i as f32) * if d(3) > 0.5 { 1.0 } else { -1.0 };
            self.bell.gain(i, loud, loud * (0.75 + 0.5 * d(4)));
            at += 1;
        }
    }

    /// Where the stick lands. `edge` 0 is the bell, 0.5 the middle of the bow, 1 the edge; `seed`
    /// makes every blow a little different.
    pub fn aim(&mut self, edge: f32, seed: u32) {
        let e = edge.clamp(0.0, 1.0);
        let slow = 0.22 + 0.95 * e * e;
        let fast = 1.0 - 0.45 * (e - 0.45).abs();
        let mut at = 0u32;
        for (bank, n, g, touch) in [(&mut self.low, LOW, slow, 0.5), (&mut self.mid, MID, fast, 0.35), (&mut self.high, HIGH, fast, 0.35)] {
            for i in 0..n {
                bank.drive(i, g * (1.0 - touch + 2.0 * touch * dice(seed, at, 7)));
                at += 1;
            }
        }
        let bell = (1.0 - 1.9 * e).max(0.05).powi(2);
        for i in 0..BELL {
            self.bell.drive(i, bell * (0.8 + 0.4 * dice(seed, at + i as u32, 8)));
        }
    }

    /// Two plates that touch: `open` 1 lets them ring, 0 presses them together. `tight` is how
    /// short the closed sound is in seconds.
    pub fn close(&mut self, open: f32, tight: f32) {
        let key = open + 10.0 * tight;
        if (key - self.shut).abs() < 1e-3 {
            return;
        }
        self.shut = key;
        let o = open.clamp(0.0, 1.0).powf(0.8);
        let mut at = 0;
        for (bank, n, own) in
            [(&mut self.low, LOW, 0.45), (&mut self.mid, MID, 0.8), (&mut self.high, HIGH, 1.0), (&mut self.bell, BELL, 0.5)]
        {
            let long = &self.long[at..at + n];
            let rate = self.rate;
            let _ = rate;
            bank.fade(|i| {
                let l = long[i.min(n - 1)];
                let s = (tight * own).min(l);
                s * (l / s).powf(o)
            });
            at += n;
        }
    }

    /// `gap` is the space between two plates as a share of their swing; below it they rattle.
    pub fn process(&mut self, force: Option<&[f32]>, hold: f32, gap: Option<f32>, l: &mut [f32], r: &mut [f32]) {
        let n = l.len().min(r.len());
        let Some(a) = self.alloy else { return };
        if force.is_none() && self.is_quiet() {
            return;
        }
        let per = 48_000.0 / self.rate;
        let some = force.is_some();
        // What climbs is lost below: a hard blow leaves the slow modes sooner.
        let lost = hold * (1.0 - 4e-4 * self.sway.min(4.0)).powf(per);
        let slow = 1.0 - (-0.002 * per).exp();
        let (mut u, mut w) = ([0f32; SLICE], [0f32; SLICE]);
        self.low.process(force, 1.0, lost, &mut u[..n], &mut w[..n]);
        let (mut push, mut climb, mut open) = ([0f32; SLICE], [0f32; SLICE], [0f32; SLICE]);
        let mut most = 0f32;
        for t in 0..n {
            let x = 0.5 * (u[t] + w[t]);
            let m = x * x;
            self.sway += (m - self.sway) * slow;
            open[t] = (2.0 * self.sway).min(1.0);
            let mut p = 0.05 * a.wash * x * m / (1.0 + 4.0 * m);
            if let Some(gap) = gap {
                // The plates meet at the end of every swing.
                p += 0.05 * (x.abs() - gap).clamp(0.0, 2.0) * x.signum();
            }
            push[t] = p;
            most = most.max(p.abs());
            l[t] += u[t] * OUT;
            r[t] += w[t] * OUT;
        }
        let with = |p: &[f32; SLICE], share: f32| -> [f32; SLICE] {
            std::array::from_fn(|t| p[t] * per + if t < n { force.map_or(0.0, |f| f[t] * share) } else { 0.0 })
        };
        let input = with(&push, 1.0);
        let (mut u, mut w) = ([0f32; SLICE], [0f32; SLICE]);
        self.mid.process((some || most > 1e-8).then_some(&input[..n]), 1.0, hold, &mut u[..n], &mut w[..n]);
        let mut most = 0f32;
        for t in 0..n {
            let x = 0.5 * (u[t] + w[t]);
            let m = x * x;
            // Only while the whole plate swings does it go on to the fastest modes.
            let p = (0.10 * a.wash * x * m / (1.0 + 4.0 * m) + 0.1 * push[t]) * open[t];
            climb[t] = p;
            most = most.max(p.abs());
            l[t] += u[t] * OUT;
            r[t] += w[t] * OUT;
        }
        let input = with(&climb, 1.0);
        self.high.process((some || most > 1e-8).then_some(&input[..n]), 1.0, hold, l, r);
        self.bell.process(force, 1.0, hold, l, r);
    }
}
