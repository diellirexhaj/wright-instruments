//! One pass through a machine: what recording and playing back once does to the sound.

use super::styles::Style;
use crate::eq::{Band, HIGH_CUT, LOW_CUT, curve};
use crate::kit::{Code, Convert, Drift};
use wright_dsp::clip::{KneeClip, SoftClip};
use wright_dsp::{Pole, db, glide, mix};

pub struct Stage {
    bands: [Band; 4],
    soft: [SoftClip; 2],
    knee: [KneeClip; 2],
    calm: [Pole; 2],
    numbers: Convert,
    quick: f32,
    slow: f32,
    breath: f32,
    gap: Drift,
    /// The machine that `even` was worked out for: gain that keeps its loudest pitch at 0 dB.
    known: &'static str,
    even: f32,
}

impl Stage {
    pub fn new(seed: u32) -> Self {
        Self {
            bands: Default::default(),
            soft: Default::default(),
            knee: Default::default(),
            calm: Default::default(),
            numbers: Convert::default(),
            quick: 0.0,
            slow: 0.0,
            breath: 1.0,
            gap: Drift::new(seed),
            known: "",
            even: 1.0,
        }
    }

    /// `drive` adds to the push of the machine, in dB; `age` says how strong its flaws are.
    pub fn run(&mut self, s: &Style, drive: f32, age: f32, l: &mut [f32], r: &mut [f32], rate: f32) {
        let n = l.len();
        let per = rate / n.max(1) as f32;
        if self.known != s.name {
            self.known = s.name;
            self.even = even(s, rate);
        }
        if s.low > 0.0 {
            self.bands[0].tune(LOW_CUT, s.low, 0.0, 0.7, rate);
            self.bands[0].run(l, r);
        }
        let top = s.high.min(rate * 0.45);
        if s.clock > 0.0 && s.high > 0.0 {
            self.bands[1].tune(HIGH_CUT, top, 0.0, s.edge, rate);
            self.bands[1].run(l, r);
        }
        if s.clock > 0.0 || s.code != Code::None {
            self.numbers.run(s.clock, s.code, 0.0, l, r, rate);
        }
        if s.push > -60.0 || drive > 0.05 {
            let gain = db(s.push.max(0.0) + drive) as f64;
            let (p, q) = s.shape;
            for (ear, x) in [&mut *l, &mut *r].into_iter().enumerate() {
                for v in x.iter_mut() {
                    let u = *v as f64 * gain;
                    let y = if s.knee > 0.0 { self.knee[ear].tick(u, p, q, s.knee) } else { self.soft[ear].tick(u, p, q) };
                    *v = self.calm[ear].high((y / gain) as f32, 0.0009);
                }
            }
        }
        if s.bell.1 != 0.0 {
            self.bands[2].tune(1, s.bell.0, s.bell.1, s.bell.2, rate);
            self.bands[2].run(l, r);
        }
        if self.even != 1.0 {
            l.iter_mut().chain(r.iter_mut()).for_each(|x| *x *= self.even);
        }
        if s.high > 0.0 {
            self.bands[3].tune(HIGH_CUT, top, 0.0, s.edge.min(0.8), rate);
            self.bands[3].run(l, r);
        }
        let mut goal = 1.0;
        if s.breath > 0.0 {
            // Noise reduction that comes too late at both ends.
            let peak = l.iter().chain(r.iter()).fold(0f32, |a, x| a.max(x.abs()));
            self.quick += (peak - self.quick) * if peak > self.quick { glide(0.002, per) } else { glide(0.05, per) };
            self.slow += (peak - self.slow) * if peak > self.slow { glide(0.022, per) } else { glide(0.11, per) };
            goal = ((self.slow + 0.002) / (self.quick + 0.002)).powf(0.8 * s.breath * age.min(1.5)).clamp(0.4, 1.25);
        }
        if s.drops > 0.0 {
            let x = self.gap.step(5.5 / per);
            goal *= 1.0 - (s.drops * age * (x - 0.35).max(0.0)).min(0.92);
        }
        let from = self.breath;
        self.breath += (goal - self.breath) * glide(0.004, per);
        if from != 1.0 || self.breath != 1.0 {
            for i in 0..n {
                let g = mix(from, self.breath, i as f32 / n as f32);
                l[i] *= g;
                r[i] *= g;
            }
        }
    }
}

/// What brings the loudest pitch of a machine back to the level it came in with, so that a loop
/// below 100 % always dies away.
fn even(s: &Style, rate: f32) -> f32 {
    let top = s.high.min(rate * 0.45);
    let most = (0..96)
        .map(|k| {
            let at = 25.0 * (k as f32 / 10.0).exp2();
            let mut db = 0.0;
            if s.low > 0.0 {
                db += curve(LOW_CUT, s.low, 0.0, 0.7, rate, at);
            }
            if s.high > 0.0 {
                db += curve(HIGH_CUT, top, 0.0, s.edge.min(0.8), rate, at);
                if s.clock > 0.0 {
                    db += curve(HIGH_CUT, top, 0.0, s.edge, rate, at);
                }
            }
            if s.bell.1 != 0.0 { db + curve(1, s.bell.0, s.bell.1, s.bell.2, rate, at) } else { db }
        })
        .fold(-60.0, f32::max);
    // What the drops take on the way is given back in part.
    db(0.8 * s.drops - most.max(0.0))
}
