//! Ringing modes, eight at a time. Every eight belong to one player, whose stick drives them, so
//! that twelve drums of twelve players need one bank and no twelve plugins.

use crate::lanes::{Row, WIDE};
use wright_core::SLICE;

/// Columns of force: one for each player of each of the three layers.
pub const HANDS: usize = 36;
pub type Forces = [[f32; SLICE]; HANDS];

#[derive(Clone, Copy)]
pub struct Lane {
    /// Turns per sample, and what is left after one.
    turn: Row,
    loss: Row,
    cos: Row,
    sin: Row,
    x: Row,
    y: Row,
    drive: Row,
    l: Row,
    r: Row,
    /// Which force drives it.
    pub hand: u8,
    pub awake: bool,
    stale: bool,
}

pub const REST: Lane = Lane {
    turn: [0.0; WIDE],
    loss: [0.0; WIDE],
    cos: [0.0; WIDE],
    sin: [0.0; WIDE],
    x: [0.0; WIDE],
    y: [0.0; WIDE],
    drive: [0.0; WIDE],
    l: [0.0; WIDE],
    r: [0.0; WIDE],
    hand: 0,
    awake: false,
    stale: true,
};

/// Sine of `t` turns for -0.25 to 0.25, exact to the last digit: errors add up 48 000 times in a
/// second.
#[inline(always)]
fn quarter(t: f32) -> f32 {
    let x = t * std::f32::consts::TAU;
    let y = x * x;
    x * (1.0 + y * (-0.166_666_67 + y * (0.008_333_333_3 + y * (-0.000_198_412_7 + y * (2.755_731_9e-6 - y * 2.505_210_8e-8)))))
}

/// One mode as the builders describe it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mode {
    pub hz: f32,
    /// Seconds until 60 dB are lost.
    pub t60: f32,
    pub drive: f32,
    pub l: f32,
    pub r: f32,
}

impl Lane {
    pub fn silence(&mut self) {
        self.x = [0.0; WIDE];
        self.y = [0.0; WIDE];
        self.awake = false;
    }

    /// Sets mode `k`. What rings goes on ringing.
    pub fn set(&mut self, k: usize, m: &Mode, rate: f32) {
        let heard = m.hz > 1.0 && m.hz < rate * 0.46;
        self.turn[k] = if heard { m.hz / rate } else { 0.0 };
        self.loss[k] = if heard { (-6.907_755 / (m.t60.max(1e-4) * rate)).exp() } else { 0.0 };
        self.drive[k] = if heard { m.drive } else { 0.0 };
        (self.l[k], self.r[k]) = (m.l, m.r);
        self.stale = true;
    }

    pub fn off(&mut self, k: usize) {
        self.set(k, &Mode::default(), 48_000.0);
        (self.x[k], self.y[k]) = (0.0, 0.0);
    }

    pub fn scale_drive(&mut self, by: &Row) {
        self.drive.iter_mut().zip(by).for_each(|(d, b)| *d *= b);
    }

    fn tune(&mut self, bend: f32, hold: f32) {
        for k in 0..WIDE {
            let t = (self.turn[k] * bend).min(0.48);
            let r = self.loss[k] * hold;
            self.sin[k] = quarter(0.25 - (t - 0.25).abs()) * r;
            self.cos[k] = quarter(0.25 - t) * r;
        }
        self.stale = false;
    }
}

/// How the lanes ring in this slice.
#[derive(Clone, Copy, PartialEq)]
pub struct Way {
    /// Factor for all frequencies, and an extra loss per sample.
    pub bend: f32,
    pub hold: f32,
}

/// Adds the sound of all lanes. `driven` tells which hands do something in this slice.
pub fn ring(lanes: &mut [Lane], forces: &Forces, driven: u64, way: Way, changed: bool, l: &mut [f32], r: &mut [f32]) {
    let n = l.len().min(r.len()).min(SLICE);
    let mut sums = [[[0f32; WIDE]; SLICE]; 2];
    let mut any = false;
    for lane in lanes {
        let hit = driven >> lane.hand & 1 == 1;
        if !hit && !lane.awake {
            lane.stale |= changed;
            continue;
        }
        any = true;
        if lane.stale || changed {
            lane.tune(way.bend, way.hold);
        }
        let (cos, sin, drive, gl, gr) = (lane.cos, lane.sin, lane.drive, lane.l, lane.r);
        let (mut x, mut y) = (lane.x, lane.y);
        let [sl, sr] = &mut sums;
        let force = &forces[lane.hand as usize % HANDS];
        for t in 0..n {
            let f = if hit { force[t] } else { 0.0 };
            for k in 0..WIDE {
                let nx = cos[k] * x[k] - sin[k] * y[k] + drive[k] * f;
                y[k] = sin[k] * x[k] + cos[k] * y[k];
                x[k] = nx;
                sl[t][k] += y[k] * gl[k];
                sr[t][k] += y[k] * gr[k];
            }
        }
        let mut top = 0f32;
        for k in 0..WIDE {
            top = top.max((x[k] * x[k] + y[k] * y[k]) * (gl[k].abs() + gr[k].abs() + 0.01));
        }
        // Far below anything audible, and it must not become a denormal.
        lane.awake = top > 1e-12;
        if lane.awake {
            (lane.x, lane.y) = (x, y);
        } else {
            lane.silence();
        }
    }
    if any {
        for t in 0..n {
            l[t] += sums[0][t].iter().sum::<f32>();
            r[t] += sums[1][t].iter().sum::<f32>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::spectrum::tone_level;

    #[test]
    fn a_mode_keeps_its_pitch_and_loses_what_it_should() {
        let mut lanes = [REST; 1];
        lanes[0].set(3, &Mode { hz: 60.0, t60: 4.0, drive: 1.0, l: 1.0, r: 0.5 }, 48_000.0);
        let mut forces = [[0.0; SLICE]; HANDS];
        forces[0][0] = 1.0;
        let mut out = Vec::new();
        for k in 0..3000 {
            let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
            ring(&mut lanes, &forces, (k == 0) as u64, Way { bend: 1.0, hold: 1.0 }, false, &mut l, &mut r);
            out.extend(l.map(|x| x as f64));
        }
        let level = |a: usize| tone_level(&out[a..a + 9600], 60.0, 48_000.0);
        let lost = level(0) - level(48_000);
        assert!((lost - 15.0).abs() < 0.3, "{lost}");
        assert!(level(0) > tone_level(&out[..9600], 72.0, 48_000.0) + 15.0);
    }

    #[test]
    fn hands_do_not_touch_the_drums_of_others() {
        let mut lanes = [REST; 2];
        let m = Mode { hz: 200.0, t60: 1.0, drive: 1.0, l: 1.0, r: 1.0 };
        lanes[0].set(0, &m, 48_000.0);
        lanes[1].set(0, &m, 48_000.0);
        lanes[1].hand = 5;
        let forces = [[1.0; SLICE]; HANDS];
        let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
        ring(&mut lanes, &forces, 1 << 5, Way { bend: 1.0, hold: 1.0 }, false, &mut l, &mut r);
        assert!(!lanes[0].awake && lanes[1].awake);
    }
}
