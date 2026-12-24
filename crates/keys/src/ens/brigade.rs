//! Bucket brigades: chains of small capacitors that pass a voltage on at the beat of a clock.
//! The delay is their number divided by the clock, so a wandering clock bends the pitch. Three of
//! them with clocks a third of a turn apart are the sound of the string machines.

use wright_dsp::delay::Line;
use wright_dsp::osc::sine;
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Pole, Rng, corner, mix, soft};

pub struct Setting {
    pub kind: usize,
    pub slow: f32,
    pub fast: f32,
    pub slow_hz: f32,
    pub fast_hz: f32,
    pub mix: f32,
    pub age: f32,
}

/// Buckets of one chain.
const BUCKETS: f32 = 512.0;
/// Delay in the middle of the wandering, and how far the slow and the fast wave take it, in
/// seconds.
const MIDDLE: f32 = 0.0062;
const SLOW: f32 = 0.0030;
const FAST: f32 = 0.00062;

struct Chain {
    line: Line,
    after: [Svf; 2],
    low: Pole,
}

pub struct Brigades {
    rate: f32,
    chains: [Chain; 3],
    /// All three get the same sound, so one filter in front is enough.
    before: [Svf; 2],
    slow: f32,
    fast: f32,
    on: f32,
    kind: usize,
    /// Delays of the three lines, 0 to 1 over everything they can reach.
    pub shown: [f32; 3],
}

impl Brigades {
    pub fn new(rate: f32) -> Self {
        let chain = || Chain { line: Line::new((rate * 0.02) as usize), after: Default::default(), low: Pole::default() };
        Self {
            rate,
            chains: [chain(), chain(), chain()],
            before: Default::default(),
            slow: 0.0,
            fast: 0.0,
            on: 1.0,
            kind: 2,
            shown: [0.5; 3],
        }
    }

    pub fn clear(&mut self) {
        for c in &mut self.chains {
            c.line.clear();
        }
    }

    /// Seconds of delay of chain `k`, for phases of the two waves in turns.
    fn delay(k: usize, slow: f32, fast: f32, s: &Setting) -> f32 {
        let third = k as f32 / 3.0;
        let fast_deep = if s.kind == 4 { 0.0 } else { s.fast };
        MIDDLE + SLOW * s.slow * sine(slow + third) + FAST * fast_deep * sine(fast + third)
    }

    pub fn process(&mut self, input: &[f32], l: &mut [f32], r: &mut [f32], s: &Setting, rng: &mut Rng) {
        let n = input.len();
        let rate = self.rate;
        // Changes of the kind go through a short silence of the wet side.
        let same = s.kind == self.kind;
        let to = (same && s.kind > 0) as u8 as f32;
        let step = n as f32 / (0.012 * rate);
        let was = self.on;
        self.on += (to - self.on).clamp(-step, step);
        if !same && self.on < 0.01 {
            self.kind = s.kind;
        }
        let worn = if self.kind == 5 { 1.0 } else { s.age };
        // Which line is heard where. A line on both sides has the same share in each.
        let paths: [[f32; 2]; 3] = match self.kind {
            1 => [[0.62, 0.62]; 3],
            3 => [[1.05, 0.0], [0.0, 1.05], [0.0, 0.0]],
            _ => [[0.98, 0.16], [0.60, 0.60], [0.16, 0.98]],
        };
        // The filters keep the clock away, and with it everything above some kilohertz.
        let top = 11_000.0 * 0.42f32.powf(worn);
        let (a, b) = (Tune::q(top, 0.54, rate), Tune::q(top, 1.31, rate));
        let hum = corner(30.0, rate);
        let drive = 1.0 + 3.0 * worn * worn;
        let hiss = worn * worn * 0.0011;
        let (mut slow, mut fast) = (self.slow, self.fast);
        let dry = 1.0 - s.mix;
        // Straight lines between two blocks are close enough to waves of a few hertz.
        let (slow_end, fast_end) = (slow + s.slow_hz * n as f32 / rate, fast + s.fast_hz * n as f32 / rate);
        let ways: [(f32, f32); 3] = std::array::from_fn(|k| {
            let d = Self::delay(k, slow, fast, s) * rate;
            (d, (Self::delay(k, slow_end, fast_end, s) * rate - d) / n as f32)
        });
        for (i, x) in input.iter().enumerate() {
            let on = was + (self.on - was) * i as f32 / n as f32;
            let (mut wl, mut wr) = (0.0, 0.0);
            if on > 0.0 {
                let y = self.before[0].tick(*x, &a).low;
                let y = self.before[1].tick(y, &b).low;
                // The buckets are small: loud signals spill over, more so in old chips.
                let put = if worn > 0.01 { soft(y * drive + 0.05 * worn) / drive } else { y };
                for (k, c) in self.chains.iter_mut().enumerate() {
                    c.line.push(put);
                    let d = ways[k].0 + ways[k].1 * (i + 1) as f32;
                    let mut y = c.line.curve(d);
                    if hiss > 0.0 {
                        // A slow clock leaks more, and hisses louder.
                        y += hiss * rng.both() * (42_000.0 / (0.5 * BUCKETS * rate / d));
                    }
                    let y = c.after[0].tick(y, &a).low;
                    let y = c.after[1].tick(y, &b).low;
                    let y = c.low.high(y, hum);
                    wl += y * paths[k][0];
                    wr += y * paths[k][1];
                }
            }
            let straight = mix(1.0, dry, on);
            l[i] = x * straight + wl * on * s.mix;
            r[i] = x * straight + wr * on * s.mix;
        }
        (slow, fast) = (slow_end.fract(), fast_end.fract());
        (self.slow, self.fast) = (slow, fast);
        for (k, x) in self.shown.iter_mut().enumerate() {
            *x = ((Self::delay(k, slow, fast, s) - MIDDLE) / (SLOW + FAST) * 0.5 + 0.5).clamp(0.0, 1.0);
        }
        self.before.iter_mut().for_each(Svf::settle);
        for c in &mut self.chains {
            c.after.iter_mut().for_each(Svf::settle);
        }
    }
}
