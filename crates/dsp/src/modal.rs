//! A bank of ringing modes: strings, bars, plates and bodies are sums of decaying sines.
//!
//! Every mode is a rotating pair of numbers, which stays exact at low frequencies and does not
//! click when its decay changes. Eight modes are calculated at once.

const LANES: usize = 8;
type Eight = [f32; LANES];

#[derive(Clone, Copy)]
struct Lane {
    /// Rotation and loss per sample, without the damper.
    cos: Eight,
    sin: Eight,
    x: Eight,
    y: Eight,
    /// How strongly the mode is driven, and how strongly it is heard.
    drive: Eight,
    left: Eight,
    right: Eight,
    /// Loss per sample from a damper on top.
    damp: Eight,
    awake: bool,
}

const REST: Lane = Lane {
    cos: [0.0; LANES],
    sin: [0.0; LANES],
    x: [0.0; LANES],
    y: [0.0; LANES],
    drive: [0.0; LANES],
    left: [0.0; LANES],
    right: [0.0; LANES],
    damp: [1.0; LANES],
    awake: false,
};

/// Everything that describes one mode.
#[derive(Clone, Copy, Debug, Default)]
pub struct Mode {
    pub freq: f32,
    /// Seconds until the mode has lost 60 dB.
    pub t60: f32,
    pub drive: f32,
    pub left: f32,
    pub right: f32,
}

#[derive(Clone)]
pub struct Modal {
    lanes: Vec<Lane>,
    used: usize,
    rate: f32,
}

impl Modal {
    /// Makes room for `modes`; nothing is allocated afterwards.
    pub fn new(modes: usize, rate: f32) -> Self {
        Self { lanes: vec![REST; modes.div_ceil(LANES)], used: 0, rate }
    }

    pub fn capacity(&self) -> usize {
        self.lanes.len() * LANES
    }

    /// Forgets all modes and what they were doing.
    pub fn clear(&mut self) {
        self.lanes[..self.used].fill(REST);
        self.used = 0;
    }

    /// Stops the sound but keeps the modes.
    pub fn silence(&mut self) {
        for lane in &mut self.lanes[..self.used] {
            lane.x = [0.0; LANES];
            lane.y = [0.0; LANES];
            lane.awake = false;
        }
    }

    /// Describes mode `i` without touching its movement. Modes above the audible range are muted.
    pub fn set(&mut self, i: usize, m: Mode) {
        let (Some(lane), k) = (self.lanes.get_mut(i / LANES), i % LANES) else {
            return;
        };
        self.used = self.used.max(i / LANES + 1);
        let audible = m.freq > 1.0 && m.freq < self.rate * 0.47;
        let loss = (-6.907_755 / (m.t60.max(1e-4) * self.rate)).exp();
        let w = std::f32::consts::TAU as f64 * (m.freq / self.rate) as f64;
        lane.cos[k] = if audible { w.cos() as f32 * loss } else { 0.0 };
        lane.sin[k] = if audible { w.sin() as f32 * loss } else { 0.0 };
        lane.drive[k] = if audible { m.drive } else { 0.0 };
        lane.left[k] = m.left;
        lane.right[k] = m.right;
    }

    /// Changes only how loud a mode is heard.
    pub fn set_gain(&mut self, i: usize, left: f32, right: f32) {
        if let Some(lane) = self.lanes.get_mut(i / LANES) {
            lane.left[i % LANES] = left;
            lane.right[i % LANES] = right;
        }
    }

    /// Lets a damper press on all modes: `t60(i)` is the decay it would cause alone.
    pub fn damp(&mut self, mut t60: impl FnMut(usize) -> f32) {
        for (n, lane) in self.lanes[..self.used].iter_mut().enumerate() {
            for k in 0..LANES {
                lane.damp[k] = (-6.907_755 / (t60(n * LANES + k).max(1e-4) * self.rate)).exp();
            }
        }
    }

    pub fn undamp(&mut self) {
        for lane in &mut self.lanes[..self.used] {
            lane.damp = [1.0; LANES];
        }
    }

    /// Sets a mode moving at once, as a pluck or a tap does.
    pub fn kick(&mut self, i: usize, amount: f32) {
        if let Some(lane) = self.lanes.get_mut(i / LANES) {
            lane.y[i % LANES] += amount * lane.drive[i % LANES].signum() * (lane.sin[i % LANES] != 0.0) as u8 as f32;
            lane.awake = true;
        }
    }

    pub fn is_quiet(&self) -> bool {
        self.lanes[..self.used].iter().all(|l| !l.awake)
    }

    /// Adds the sound of all modes, driven by `input` if there is one.
    pub fn process(&mut self, input: Option<&[f32]>, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        for lane in &mut self.lanes[..self.used] {
            if input.is_none() && !lane.awake {
                continue;
            }
            let (mut cos, mut sin) = (lane.cos, lane.sin);
            for k in 0..LANES {
                cos[k] *= lane.damp[k];
                sin[k] *= lane.damp[k];
            }
            let (mut x, mut y) = (lane.x, lane.y);
            for t in 0..n {
                let drive = input.map_or(0.0, |i| i[t]);
                let mut l = [0f32; LANES];
                let mut r = [0f32; LANES];
                for k in 0..LANES {
                    let nx = cos[k] * x[k] - sin[k] * y[k] + lane.drive[k] * drive;
                    y[k] = sin[k] * x[k] + cos[k] * y[k];
                    x[k] = nx;
                    l[k] = y[k] * lane.left[k];
                    r[k] = y[k] * lane.right[k];
                }
                left[t] += l.iter().sum::<f32>();
                right[t] += r.iter().sum::<f32>();
            }
            let mut loudest = 0f32;
            for k in 0..LANES {
                loudest = loudest.max((x[k] * x[k] + y[k] * y[k]) * (lane.left[k].abs() + lane.right[k].abs() + 0.01));
            }
            // -120 dB below full scale: nobody hears it, and it must not become a denormal.
            lane.awake = loudest > 1e-12;
            if !lane.awake {
                x = [0.0; LANES];
                y = [0.0; LANES];
            }
            lane.x = x;
            lane.y = y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spectrum::tone_level;

    #[test]
    fn a_mode_rings_at_its_frequency_and_fades_in_time() {
        let rate = 48_000.0;
        let mut bank = Modal::new(1, rate);
        bank.set(0, Mode { freq: 440.0, t60: 1.0, drive: 1.0, left: 1.0, right: 1.0 });
        let mut input = vec![0f32; 96_000];
        input[0] = 1.0;
        let (mut l, mut r) = (vec![0f32; 96_000], vec![0f32; 96_000]);
        bank.process(Some(&input), &mut l, &mut r);
        let part = |a: usize| -> Vec<f64> { l[a..a + 4800].iter().map(|x| *x as f64).collect() };
        let start = tone_level(&part(0), 440.0, rate as f64);
        assert!(start > 14.0 + tone_level(&part(0), 500.0, rate as f64));
        let later = tone_level(&part(48_000), 440.0, rate as f64);
        let lost = start - later;
        assert!((lost - 60.0).abs() < 1.0, "{lost}");
        assert_eq!(l, r);
    }
}
