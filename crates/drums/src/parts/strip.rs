//! One channel of a mixer: filters, compressor, a hand on the attack, drive.

use wright_core::SLICE;
use wright_dsp::dynamics::Comp;
use wright_dsp::filters::{Biquad, Coeffs};
use wright_dsp::{db, glide, soft};

/// What the player has set.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Set {
    pub cut: f32,
    pub low: f32,
    pub mid: f32,
    pub mid_at: f32,
    pub high: f32,
    pub comp: f32,
    /// -1 rounds the attack off, 1 sharpens it.
    pub snap: f32,
    pub drive: f32,
}

#[derive(Clone)]
pub struct Strip {
    eq: [[Biquad; 4]; 2],
    seen: [f32; 5],
    comp: Comp,
    quick: f32,
    slow: f32,
    gain: f32,
    pub level: f32,
}

impl Strip {
    pub fn new() -> Self {
        Self {
            eq: [[Biquad::new(Coeffs::UNITY); 4]; 2],
            seen: [f32::NAN; 5],
            comp: Comp::default(),
            quick: 0.0,
            slow: 0.0,
            gain: 1.0,
            level: 0.0,
        }
    }

    /// `r` is left out for a channel with one microphone.
    pub fn process(&mut self, l: &mut [f32], mut r: Option<&mut [f32]>, s: &Set, rate: f32) {
        let n = l.len().min(SLICE);
        let now = [s.cut, s.low, s.mid, s.mid_at, s.high];
        if now != self.seen {
            self.seen = now;
            let f = rate as f64;
            let c = [
                Coeffs::highpass(s.cut.max(5.0) as f64, 0.707, f),
                Coeffs::low_shelf(110.0, s.low as f64, f),
                Coeffs::peak(s.mid_at as f64, s.mid as f64, 0.9, f),
                Coeffs::high_shelf(6000.0, s.high as f64, f),
            ];
            for side in &mut self.eq {
                for (b, c) in side.iter_mut().zip(c) {
                    b.c = c;
                }
            }
        }
        let used = [s.cut > 10.5, s.low.abs() > 0.05, s.mid.abs() > 0.05, s.high.abs() > 0.05];
        for (k, buf) in [Some(&mut *l), r.as_deref_mut()].into_iter().enumerate() {
            let Some(buf) = buf else { continue };
            for (b, on) in self.eq[k].iter_mut().zip(used) {
                if on {
                    for x in buf.iter_mut() {
                        *x = b.tick(*x as f64) as f32;
                    }
                    b.settle();
                }
            }
        }
        let press = s.comp > 0.005;
        let snap = s.snap.abs() > 0.01;
        let push = 1.0 + s.drive * s.drive * 24.0;
        let calm = push.powf(-0.62);
        let (up, down, lazy) = (glide(0.0006, rate), glide(0.09, rate), glide(0.018, rate));
        let threshold = -8.0 - 28.0 * s.comp;
        let ratio = 1.5 + 5.0 * s.comp;
        let make_up = -threshold * (1.0 - 1.0 / ratio) * 0.42;
        let mut top = 0f32;
        for i in 0..n {
            let (mut a, mut b) = (l[i], r.as_ref().map_or(l[i], |r| r[i]));
            let mut g = 1.0;
            if snap {
                let x = a.abs().max(b.abs());
                self.quick += (x - self.quick) * if x > self.quick { up } else { down };
                self.slow += (x - self.slow) * if x > self.slow { lazy } else { down };
                let way = ((self.quick + 1e-5) / (self.slow + 1e-5)).min(8.0);
                let to = way.powf(0.75 * s.snap);
                self.gain += (to - self.gain) * up * 0.6;
                g = self.gain;
            }
            if press {
                g *= db(self.comp.tick(a * g, b * g, threshold, ratio, 0.012, 0.12, rate) + make_up);
            }
            a *= g;
            b *= g;
            if s.drive > 0.005 {
                a = soft(a * push) * calm;
                b = soft(b * push) * calm;
            }
            top = top.max(a.abs()).max(b.abs());
            l[i] = a;
            if let Some(r) = r.as_deref_mut() {
                r[i] = b;
            }
        }
        self.level = top.max(self.level * 0.97);
    }
}
