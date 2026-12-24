//! Finds what jumps up at single frequencies, such as the click of a beater inside a boomy drum,
//! and turns only that up or down.

use crate::spectral::Reach;
use wright_dsp::{glide, mix, span, to_db};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub amount: f32,
    pub find: f32,
    pub fine: f32,
    pub decay: f32,
    pub low: f32,
    pub high: f32,
    pub hop: usize,
}

pub struct Clicks {
    rate: f32,
    size: usize,
    slow: [Vec<f32>; 2],
    now: [Vec<f32>; 2],
    jump: Vec<f32>,
    wide: Vec<f32>,
    sums: Vec<f64>,
    reach: Reach,
    reach_for: f32,
    /// The largest change right now, in dB.
    pub most: f32,
}

impl Clicks {
    pub fn new(size: usize, rate: f32) -> Self {
        let bins = size / 2 + 1;
        let row = || vec![0f32; bins];
        Self {
            rate,
            size,
            slow: [vec![-120.0; bins], vec![-120.0; bins]],
            now: [row(), row()],
            jump: row(),
            wide: row(),
            sums: vec![0.0; bins + 1],
            reach: Reach::default(),
            reach_for: f32::NAN,
            most: 0.0,
        }
    }

    pub fn look(&mut self, power: &[Vec<f32>; 4], gain: &mut [Vec<f32>; 2], s: &Settings) {
        self.most *= 0.9;
        if s.amount.abs() < 0.05 && self.most < 0.01 {
            gain.iter_mut().for_each(|g| g.fill(1.0));
            self.now.iter_mut().for_each(|g| g.fill(0.0));
            self.most = 0.0;
            return;
        }
        let bins = self.jump.len();
        if s.fine != self.reach_for {
            self.reach_for = s.fine;
            let width = mix(1.2, 0.08, s.fine.sqrt());
            self.reach.set(bins, |_| width);
        }
        let per_second = self.rate / s.hop as f32;
        let (slow, down) = (glide(0.02, per_second), glide(s.decay, per_second));
        let need = mix(20.0, 5.0, s.find);
        let hz = self.rate / self.size as f32;
        for c in 0..2 {
            for ((j, p), old) in self.jump.iter_mut().zip(&power[c]).zip(&mut self.slow[c]) {
                let now = 0.5 * to_db((*p).max(1e-10));
                if now > *old {
                    let from = old.max(now - 30.0);
                    *old = from + (now - from) * slow;
                } else {
                    // A gap between two waves is no reason to call the next one a click.
                    *old += (now - *old) * 0.35;
                }
                *j = (now - *old).max(0.0);
            }
            self.reach.mean(&self.jump, &mut self.sums, &mut self.wide);
            for (k, ((g, now), jump)) in gain[c].iter_mut().zip(&mut self.now[c]).zip(&self.wide).enumerate() {
                let f = k as f32 * hz;
                let inside = span(f, s.low * 0.8, s.low, 0.0, 1.0) * span(f, s.high, s.high * 1.2, 1.0, 0.0);
                let want = s.amount * super::full(jump - need * 0.5, need * 0.5) * inside;
                if want.abs() > now.abs() {
                    *now = want;
                } else {
                    *now += (want - *now) * down;
                }
                self.most = self.most.max(now.abs());
                *g = if now.abs() < 0.003 { 1.0 } else { (0.115_129_25 * *now).exp() };
            }
        }
    }
}
