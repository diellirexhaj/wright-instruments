//! A steep shelf whose height may change with every sample. Poles and zeros lie on two circles as
//! in a Butterworth filter of fourth order, so that it neither rings nor turns the phase more
//! than such a step needs, and at height one it is exactly nothing.

use wright_dsp::svf::{Svf, Tune};

#[derive(Clone, Copy, Debug)]
pub struct Edge([Tune; 2]);

impl Edge {
    pub fn new(freq: f32, rate: f32) -> Self {
        Self([Tune::q(freq, 0.541_196, rate), Tune::q(freq, 1.306_563, rate)])
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Shelf([Svf; 2]);

impl Shelf {
    /// Everything above the edge is multiplied with `gain`.
    #[inline]
    pub fn highs(&mut self, x: f32, edge: &Edge, gain: f32) -> f32 {
        let (half, quarter) = roots(gain);
        self.0.iter_mut().zip(&edge.0).fold(x, |x, (f, t)| {
            let o = f.tick(x, t);
            x + (quarter - 1.0) * o.band + (half - 1.0) * o.high
        })
    }

    /// Everything below the edge is multiplied with `gain`.
    #[inline]
    pub fn lows(&mut self, x: f32, edge: &Edge, gain: f32) -> f32 {
        let (half, quarter) = roots(gain);
        self.0.iter_mut().zip(&edge.0).fold(x, |x, (f, t)| {
            let o = f.tick(x, t);
            x + (quarter - 1.0) * o.band + (half - 1.0) * o.low
        })
    }

    pub fn settle(&mut self) {
        self.0.iter_mut().for_each(Svf::settle);
    }
}

#[inline]
fn roots(gain: f32) -> (f32, f32) {
    let half = gain.max(0.0).sqrt();
    (half, half.sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::{db, to_db};

    #[test]
    fn the_shelf_is_steep_and_nothing_at_one() {
        let level = |f: f32, gain: f32, low: bool| {
            let (mut s, e) = (Shelf::default(), Edge::new(1000.0, 48_000.0));
            let mut most = 0f32;
            for i in 0..20_000 {
                let x = (std::f32::consts::TAU * f * i as f32 / 48_000.0).sin();
                let y = if low { s.lows(x, &e, gain) } else { s.highs(x, &e, gain) };
                if i > 15_000 {
                    most = most.max(y.abs());
                }
            }
            to_db(most)
        };
        let g = db(-12.0);
        assert!(
            level(300.0, g, false).abs() < 0.1 && (level(2500.0, g, false) + 12.0).abs() < 0.5,
            "{} {}",
            level(300.0, g, false),
            level(2500.0, g, false)
        );
        assert!(
            level(3300.0, g, true).abs() < 0.1 && (level(400.0, g, true) + 12.0).abs() < 0.5,
            "{} {}",
            level(3300.0, g, true),
            level(400.0, g, true)
        );
        assert!(level(1000.0, 1.0, true).abs() < 0.001);
    }
}
