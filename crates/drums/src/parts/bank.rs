//! A bank of ringing modes whose pitch can move while they ring. A head that is hit hard is
//! stretched and sounds higher until it calms down; that is what makes a drum a drum.

use wright_core::SLICE;

pub const LANES: usize = 8;
type Eight = [f32; LANES];

#[derive(Clone, Copy)]
struct Lane {
    /// Turns per sample, and what is left of the mode after one.
    turn: Eight,
    loss: Eight,
    cos: Eight,
    sin: Eight,
    x: Eight,
    y: Eight,
    drive: Eight,
    a: Eight,
    b: Eight,
    awake: bool,
}

const REST: Lane = Lane {
    turn: [0.0; LANES],
    loss: [0.0; LANES],
    cos: [0.0; LANES],
    sin: [0.0; LANES],
    x: [0.0; LANES],
    y: [0.0; LANES],
    drive: [0.0; LANES],
    a: [0.0; LANES],
    b: [0.0; LANES],
    awake: false,
};

#[derive(Clone)]
pub struct Bank {
    lanes: Vec<Lane>,
    used: usize,
    rate: f32,
    bend: f32,
    hold: f32,
    stale: bool,
}

/// Sine of `t` turns for -0.25 to 0.25, exact to the last digit: the error adds up 48 000 times
/// in a second.
#[inline(always)]
fn quarter(t: f32) -> f32 {
    let x = t * std::f32::consts::TAU;
    let y = x * x;
    x * (1.0 + y * (-0.166_666_67 + y * (0.008_333_333_3 + y * (-0.000_198_412_7 + y * (2.755_731_9e-6 - y * 2.505_210_8e-8)))))
}

impl Bank {
    /// Room for `modes`; nothing is allocated afterwards.
    pub fn new(modes: usize, rate: f32) -> Self {
        Self { lanes: vec![REST; modes.div_ceil(LANES)], used: 0, rate, bend: 1.0, hold: 1.0, stale: true }
    }

    pub fn capacity(&self) -> usize {
        self.lanes.len() * LANES
    }

    /// Frequency and seconds until 60 dB are lost. What rings goes on ringing.
    pub fn set(&mut self, i: usize, freq: f32, t60: f32) {
        let Some(lane) = self.lanes.get_mut(i / LANES) else {
            return;
        };
        self.used = self.used.max(i / LANES + 1);
        let k = i % LANES;
        let audible = freq > 1.0 && freq < self.rate * 0.46;
        lane.turn[k] = if audible { freq / self.rate } else { 0.0 };
        lane.loss[k] = if audible { (-6.907_755 / (t60.max(1e-4) * self.rate)).exp() } else { 0.0 };
        self.stale = true;
    }

    /// Only the decay, for things that are damped while they ring.
    pub fn fade(&mut self, mut t60: impl FnMut(usize) -> f32) {
        for (n, lane) in self.lanes[..self.used].iter_mut().enumerate() {
            for k in 0..LANES {
                if lane.loss[k] > 0.0 {
                    lane.loss[k] = (-6.907_755 / (t60(n * LANES + k).max(1e-4) * self.rate)).exp();
                }
            }
        }
        self.stale = true;
    }

    /// Modes from `i` on are not used any more.
    pub fn cut(&mut self, i: usize) {
        for k in i..self.capacity() {
            let lane = &mut self.lanes[k / LANES];
            let k = k % LANES;
            lane.loss[k] = 0.0;
            lane.drive[k] = 0.0;
            lane.a[k] = 0.0;
            lane.b[k] = 0.0;
        }
        self.stale = true;
    }

    /// How strongly a mode is driven. A blow has the same sum at every sample rate; whatever drives
    /// the bank all the time has to be divided by the rate.
    #[inline]
    pub fn drive(&mut self, i: usize, x: f32) {
        if let Some(lane) = self.lanes.get_mut(i / LANES) {
            lane.drive[i % LANES] = x;
        }
    }

    /// How loud the two outputs hear a mode.
    #[inline]
    pub fn gain(&mut self, i: usize, a: f32, b: f32) {
        if let Some(lane) = self.lanes.get_mut(i / LANES) {
            lane.a[i % LANES] = a;
            lane.b[i % LANES] = b;
        }
    }

    /// Sets a mode moving at once.
    pub fn kick(&mut self, i: usize, amount: f32) {
        if let Some(lane) = self.lanes.get_mut(i / LANES) {
            lane.y[i % LANES] += amount;
            lane.awake = true;
        }
    }

    pub fn silence(&mut self) {
        for lane in &mut self.lanes {
            lane.x = [0.0; LANES];
            lane.y = [0.0; LANES];
            lane.awake = false;
        }
    }

    pub fn is_quiet(&self) -> bool {
        self.lanes[..self.used].iter().all(|l| !l.awake)
    }

    /// Movement of the lowest modes, squared.
    pub fn swing(&self) -> f32 {
        let l = &self.lanes[0];
        (0..LANES).map(|k| l.x[k] * l.x[k] + l.y[k] * l.y[k]).sum()
    }

    /// How far a mode swings now.
    pub fn level(&self, i: usize) -> f32 {
        self.lanes.get(i / LANES).map_or(0.0, |l| l.x[i % LANES].hypot(l.y[i % LANES]))
    }

    fn tune(&mut self, bend: f32, hold: f32) {
        self.bend = bend;
        self.hold = hold;
        self.stale = false;
        for lane in &mut self.lanes[..self.used] {
            for k in 0..LANES {
                let t = (lane.turn[k] * bend).min(0.48);
                let r = lane.loss[k] * hold;
                lane.sin[k] = quarter(0.25 - (t - 0.25).abs()) * r;
                lane.cos[k] = quarter(0.25 - t) * r;
            }
        }
    }

    /// Adds the sound. `bend` multiplies all frequencies, `hold` is an extra loss per sample.
    pub fn process(&mut self, force: Option<&[f32]>, bend: f32, hold: f32, a: &mut [f32], b: &mut [f32]) {
        let n = a.len().min(b.len()).min(SLICE);
        if force.is_none() && self.is_quiet() {
            return;
        }
        if self.stale || (bend - self.bend).abs() > 1e-5 || hold != self.hold {
            self.tune(bend, hold);
        }
        let mut sums = [[[0f32; LANES]; SLICE]; 2];
        for lane in &mut self.lanes[..self.used] {
            if force.is_none() && !lane.awake {
                continue;
            }
            let (cos, sin, drive, ga, gb) = (lane.cos, lane.sin, lane.drive, lane.a, lane.b);
            let (mut x, mut y) = (lane.x, lane.y);
            let [sa, sb] = &mut sums;
            for t in 0..n {
                let f = force.map_or(0.0, |f| f[t]);
                for k in 0..LANES {
                    let nx = cos[k] * x[k] - sin[k] * y[k] + drive[k] * f;
                    y[k] = sin[k] * x[k] + cos[k] * y[k];
                    x[k] = nx;
                    sa[t][k] += y[k] * ga[k];
                    sb[t][k] += y[k] * gb[k];
                }
            }
            let mut loudest = 0f32;
            for k in 0..LANES {
                loudest = loudest.max((x[k] * x[k] + y[k] * y[k]) * (ga[k].abs() + gb[k].abs() + 0.01));
            }
            // Far below anything audible, and it must not become a denormal.
            lane.awake = loudest > 1e-12;
            if !lane.awake {
                x = [0.0; LANES];
                y = [0.0; LANES];
            }
            lane.x = x;
            lane.y = y;
        }
        for t in 0..n {
            a[t] += sums[0][t].iter().sum::<f32>();
            b[t] += sums[1][t].iter().sum::<f32>();
        }
    }

    /// Like [`Bank::process`], with a bow that drags the modes along: it sticks while they move as
    /// fast as it does and slips when they do not. `grip` is how well each mode feels the bow.
    pub fn bow(&mut self, bow: &Bow, force: Option<&[f32]>, bend: f32, hold: f32, a: &mut [f32], b: &mut [f32]) {
        let n = a.len().min(b.len()).min(SLICE);
        if self.stale || (bend - self.bend).abs() > 1e-5 || hold != self.hold {
            self.tune(bend, hold);
        }
        let used = self.used.min(bow.grip.len());
        let one = 1.0 / bow.speed.max(1e-6);
        for t in 0..n {
            let f = force.map_or(0.0, |f| f[t]);
            let mut at = [0f32; LANES];
            for (lane, grip) in self.lanes[..used].iter_mut().zip(bow.grip) {
                for k in 0..LANES {
                    let nx = lane.cos[k] * lane.x[k] - lane.sin[k] * lane.y[k] + lane.drive[k] * f;
                    lane.y[k] = lane.sin[k] * lane.x[k] + lane.cos[k] * lane.y[k];
                    lane.x[k] = nx;
                    at[k] += nx * grip[k];
                }
            }
            // The less they slip on each other, the better the bow holds, up to a point.
            let slip = (1.0 + bow.rough[t] - at.iter().sum::<f32>() * one).clamp(-4.0, 4.0);
            let pull = bow.press * bow.speed * 4.663 * slip * (-4.0 * slip * slip).exp();
            let (mut sa, mut sb) = ([0f32; LANES], [0f32; LANES]);
            for (lane, grip) in self.lanes[..used].iter_mut().zip(bow.grip) {
                for k in 0..LANES {
                    lane.x[k] += grip[k] * pull;
                    sa[k] += lane.y[k] * lane.a[k];
                    sb[k] += lane.y[k] * lane.b[k];
                }
            }
            a[t] += sa.iter().sum::<f32>();
            b[t] += sb.iter().sum::<f32>();
        }
        self.lanes[..used].iter_mut().for_each(|l| l.awake = true);
    }
}

/// What a bow does during one slice.
pub struct Bow<'a> {
    pub grip: &'a [[f32; LANES]],
    pub press: f32,
    pub speed: f32,
    /// Unevenness of the hair, one number for each sample.
    pub rough: &'a [f32],
}

#[cfg(test)]
mod tests {
    use super::*;
    use wright_dsp::spectrum::tone_level;

    #[test]
    fn a_mode_keeps_its_pitch_and_its_decay() {
        let rate = 48_000.0;
        let mut b = Bank::new(1, rate);
        b.set(0, 60.0, 4.0);
        b.drive(0, 1.0);
        b.gain(0, 1.0, 0.0);
        let mut out = Vec::new();
        for k in 0..3000 {
            let mut force = [0f32; SLICE];
            force[0] = if k == 0 { 1.0 } else { 0.0 };
            let (mut l, mut r) = ([0f32; SLICE], [0f32; SLICE]);
            b.process(if k == 0 { Some(&force) } else { None }, 1.0, 1.0, &mut l, &mut r);
            out.extend(l.map(|x| x as f64));
        }
        let level = |a: usize| tone_level(&out[a..a + 9600], 60.0, 48_000.0);
        let lost = level(0) - level(48_000);
        assert!((lost - 15.0).abs() < 0.3, "{lost}");
        assert!(level(0) > tone_level(&out[..9600], 72.0, 48_000.0) + 15.0);
    }
}
