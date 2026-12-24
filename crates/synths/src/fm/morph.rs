//! A square with a sound in each corner. The place in it decides how much of each one is heard:
//! numbers meet in the middle, choices and whole ratios jump to the nearest corner.

use super::{ALL, ARP, O, OPS, P, op_at};
use wright_core::{Curve, Kind, Shared};

pub const CORNERS: [&str; 4] = ["corner 1", "corner 2", "corner 3", "corner 4"];
/// Everything in front of the arpeggiator belongs to the sound of the operators.
pub const N: usize = ARP;

#[derive(Clone, Copy, PartialEq)]
pub enum Way {
    /// Belongs to the whole instrument.
    Stay,
    Line,
    /// Frequencies meet in the middle of their logarithms.
    Log,
    Near,
}

pub fn way(i: usize) -> Way {
    let stays = (P::MODE as usize..=P::MY as usize).contains(&i);
    let ratio = (0..OPS).any(|k| i == op_at(k) + O::COARSE as usize);
    match ALL[i].kind {
        _ if stays => Way::Stay,
        _ if ratio => Way::Near,
        Kind::Num { curve: Curve::Log, .. } => Way::Log,
        Kind::Num { .. } => Way::Line,
        _ => Way::Near,
    }
}

/// How much of each corner is heard at a place.
pub fn weights([x, y]: [f32; 2]) -> [f32; 4] {
    let (x, y) = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
    [(1.0 - x) * (1.0 - y), x * (1.0 - y), (1.0 - x) * y, x * y]
}

pub struct Corners {
    x: [Vec<f32>; 4],
    pub there: [bool; 4],
    /// 1 where a number goes in a straight line, 0 elsewhere.
    line: Vec<f32>,
    logs: Vec<usize>,
    near: Vec<usize>,
}

impl Corners {
    pub fn new() -> Self {
        let all = |w: Way| (0..N).filter(|i| way(*i) == w).collect::<Vec<_>>();
        Self {
            x: std::array::from_fn(|_| vec![0.0; N]),
            there: [false; 4],
            line: (0..N).map(|i| (way(i) == Way::Line) as u8 as f32).collect(),
            logs: all(Way::Log),
            near: all(Way::Near),
        }
    }

    /// Takes the corners the player has kept. Never waits and never asks for memory.
    pub fn read(&mut self, shared: &Shared) -> bool {
        let mut done = true;
        for ((x, there), name) in self.x.iter_mut().zip(&mut self.there).zip(CORNERS) {
            let was = std::mem::replace(&mut x[0], f32::NAN);
            if shared.copy(name, x) {
                *there = !x[0].is_nan();
            } else {
                x[0] = was;
                done = false;
            }
        }
        done
    }

    /// An empty corner stands for the sound as the knobs show it.
    pub fn blend(&self, place: [f32; 2], x: &mut [f32]) {
        let w = weights(place);
        let kept: f32 = (0..4).filter(|c| self.there[*c]).map(|c| w[c]).sum();
        if kept <= 0.0 {
            return;
        }
        let rest = 1.0 - kept;
        let mut sum = [0f32; N];
        for (s, x) in sum.iter_mut().zip(&*x) {
            *s = x * rest;
        }
        let corners = || (0..4).filter(|c| self.there[*c]);
        for c in corners() {
            for (s, y) in sum.iter_mut().zip(&self.x[c]) {
                *s += y * w[c];
            }
        }
        for ((x, s), on) in x.iter_mut().zip(&sum).zip(&self.line) {
            *x += (s - *x) * on;
        }
        for i in &self.logs {
            let mut s = x[*i].max(1e-4).ln() * rest;
            for c in corners() {
                s += self.x[c][*i].max(1e-4).ln() * w[c];
            }
            x[*i] = s.exp();
        }
        let nearest = (0..4).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap_or(0);
        if self.there[nearest] {
            for i in &self.near {
                x[*i] = self.x[nearest][*i];
            }
        }
    }
}

/// One turn of the wave that these values make, roughly: for the pictures in the window.
pub fn picture(x: &[f32], t: f32) -> f32 {
    let mut y = [0f32; OPS];
    let (mut sum, mut all) = (0.0, 0.01);
    for k in (0..OPS).rev() {
        let o = |o: O| x[op_at(k) + o as usize];
        if o(O::ON) < 0.5 {
            continue;
        }
        let ratio = if o(O::FIXED) > 0.5 { 1.0 } else { o(O::COARSE).max(0.5) };
        let push: f32 = (k + 1..OPS).map(|j| x[super::M + j * OPS + k] * y[j]).sum();
        let size = ((o(O::LEVEL) - 99.0) / 12.0).exp2();
        y[k] = super::op::picture(o(O::WAVE) as usize, ratio * t + push) * size;
        sum += y[k] * o(O::OUT);
        all += size * o(O::OUT);
    }
    sum / all
}

/// Another sound of the same family: a few steps away in every number that matters.
pub fn cousin(x: &[f32], seed: u32) -> Vec<f32> {
    let mut rng = wright_dsp::Rng::new(seed | 1);
    rng.bits();
    let mut y = x[..N].to_vec();
    for k in 0..OPS {
        let at = |o: O| op_at(k) + o as usize;
        if y[at(O::ON)] < 0.5 {
            continue;
        }
        if y[at(O::OUT)] <= 0.0 {
            y[at(O::LEVEL)] = (y[at(O::LEVEL)] + 22.0 * rng.both()).clamp(20.0, 99.0);
            if rng.unit() < 0.4 {
                y[at(O::COARSE)] = [0.0, 1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 7.0, 9.0, 14.0][(rng.unit() * 10.0) as usize % 10];
            }
        }
        if rng.unit() < 0.2 {
            y[at(O::WAVE)] = (rng.unit() * 23.0).floor();
        }
        y[at(O::DETUNE)] = (y[at(O::DETUNE)] + 5.0 * rng.both()).clamp(-50.0, 50.0);
        for r in [O::R1, O::R2, O::R3] {
            y[at(r)] = (y[at(r)] + 16.0 * rng.both()).round().clamp(5.0, 99.0);
        }
        for l in [O::L2, O::L3] {
            y[at(l)] = (y[at(l)] + 18.0 * rng.both()).round().clamp(0.0, 99.0);
        }
    }
    for m in &mut y[super::M..super::M + OPS * OPS] {
        if *m > 0.0 {
            *m = (*m * (1.0 + 0.5 * rng.both())).clamp(0.02, 1.0);
        }
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_middle_lies_between_the_corners() {
        let shared = Shared::new(ALL.len());
        let base: Vec<f32> = ALL[..N].iter().map(|d| d.default()).collect();
        let (level, hz, wave) = (op_at(1) + O::LEVEL as usize, P::HZ as usize, op_at(1) + O::WAVE as usize);
        let (mut a, mut b) = (base.clone(), base.clone());
        (a[level], a[hz], a[wave]) = (20.0, 100.0, 3.0);
        (b[level], b[hz], b[wave]) = (60.0, 1600.0, 7.0);
        shared.set_array(CORNERS[0], a);
        shared.set_array(CORNERS[1], b);
        let mut c = Corners::new();
        assert!(c.read(&shared) && c.there == [true, true, false, false]);
        let at = |x: f32, y: f32| {
            let mut v = base.clone();
            c.blend([x, y], &mut v);
            v
        };
        let v = at(0.5, 0.0);
        assert!((v[level] - 40.0).abs() < 0.01 && (v[hz] - 400.0).abs() < 0.5, "{} {}", v[level], v[hz]);
        assert!(at(0.4, 0.0)[wave] == 3.0 && at(0.6, 0.0)[wave] == 7.0);
        // The empty corners below are the sound of the knobs.
        assert!((at(0.0, 1.0)[level] - base[level]).abs() < 0.01);
        // What belongs to the instrument stays.
        assert!(at(0.3, 0.2)[P::COUNT as usize] == base[P::COUNT as usize]);
    }
}
