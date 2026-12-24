//! How much every band has to move.

use super::{AT_MAIN, AT_MOVE, AT_SIDE, COLUMNS, WEIGHT, WEIGHTS};
use crate::spectral::Reach;
use std::sync::atomic::Ordering::Relaxed;
use wright_core::{Ctx, Shared};
use wright_dsp::{glide, mix, span, to_db};

/// "All" bands: as fine as the ear can use.
pub const BINS: usize = 320;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub amount: f32,
    pub range: f32,
    pub level: f32,
    pub way: usize,
    pub count: usize,
    pub blur: f32,
    pub clash: f32,
    pub together: f32,
    pub attack: f32,
    pub hold: f32,
    pub release: f32,
    pub slow: f32,
    pub low: f32,
    pub high: f32,
    pub link: f32,
    pub focus: f32,
    pub frozen: bool,
    pub hop: usize,
    pub works: bool,
}

#[derive(Clone, Copy, Debug, Default)]
struct Band {
    /// Edges in bins.
    from: f32,
    to: f32,
    weight: f32,
    /// -1 for the lows to 1 for the highs.
    place: f32,
}

pub struct Maker {
    rate: f32,
    spread: f32,
    /// What a tone spills into the bins beside it, see [`crate::spectral::Shaper::skirt`].
    skirt: Vec<f32>,
    clean: Vec<f32>,
    size: usize,
    bins: usize,
    bands: [Band; BINS],
    built: [f32; 4],
    weights: [f32; WEIGHTS],
    seen: u32,
    /// Place of every bin on the scale of the bands, 0 to 1.
    scale: Vec<f32>,
    sums: Vec<f64>,
    raw: Vec<f32>,
    smooth: Vec<f32>,
    blur: Reach,
    blur_for: f32,
    /// Change of every band in dB, and how long it is still held.
    moved: [[f32; BINS]; 2],
    held: [[f32; BINS]; 2],
    side: [[f32; BINS]; 2],
    main: [[f32; BINS]; 2],
}

const BOTTOM: f32 = 25.0;
const TOP: f32 = 20_000.0;

pub fn band_hz(k: usize, count: usize) -> f32 {
    BOTTOM * (TOP / BOTTOM).powf((k as f32 + 0.5) / count as f32)
}

impl Maker {
    pub fn new(size: usize, rate: f32, spread: f32, skirt: Vec<f32>) -> Self {
        let bins = size / 2 + 1;
        Self {
            rate,
            spread,
            skirt,
            clean: vec![0.0; bins],
            size,
            bins,
            bands: [Band::default(); BINS],
            built: [f32::NAN; 4],
            weights: [1.0; WEIGHTS],
            seen: 0,
            scale: (0..bins)
                .map(|k| ((k.max(1) as f32 * rate / size as f32 / BOTTOM).ln() / (TOP / BOTTOM).ln()).clamp(0.0, 1.0))
                .collect(),
            sums: vec![0.0; bins + 1],
            raw: vec![0.0; bins],
            smooth: vec![0.0; bins],
            blur: Reach::room(bins),
            blur_for: f32::NAN,
            moved: [[0.0; BINS]; 2],
            held: [[0.0; BINS]; 2],
            side: [[-120.0; BINS]; 2],
            main: [[-120.0; BINS]; 2],
        }
    }

    /// Reads the bars that the player has drawn.
    pub fn learn(&mut self, shared: &Shared) {
        let now = shared.changed.load(Relaxed);
        if now != self.seen {
            let mut new = [1f32; WEIGHTS];
            if shared.copy(WEIGHT, &mut new) {
                self.seen = now;
                if new != self.weights {
                    self.weights = new;
                    self.built[0] = f32::NAN;
                }
            }
        }
    }

    fn build(&mut self, s: &Settings) {
        let now = [s.count as f32, s.low, s.high, 0.0];
        if now != self.built {
            if now[0] != self.built[0] && !self.built[0].is_nan() {
                self.moved = [[0.0; BINS]; 2];
            }
            self.built = now;
            let per_hz = self.size as f32 / self.rate;
            let half = (TOP / BOTTOM).powf(0.5 / s.count as f32);
            for (k, b) in self.bands[..s.count].iter_mut().enumerate() {
                let f = band_hz(k, s.count);
                // A pure tone fills four bins, so that no band may be narrower.
                let (a, z) = (f / half * per_hz, f * half * per_hz);
                let (mid, wide) = (0.5 * (a + z), (z - a).max(4.0) * 0.5);
                b.from = (mid - wide).max(0.5);
                b.to = (mid + wide).min(self.bins as f32);
                let edge = |x: f32| span(x, -0.33, 0.0, 0.0, 1.0);
                let inside = edge((f / s.low).log2()) * edge((s.high / f).log2());
                let t = (k as f32 + 0.5) / s.count as f32 * WEIGHTS as f32 - 0.5;
                let i = t.clamp(0.0, WEIGHTS as f32 - 1.001);
                let (j, q) = (i as usize, i.fract());
                b.weight = inside * mix(self.weights[j], self.weights[j + 1], q);
                b.place = ((f / 1000.0).log10()).clamp(-1.0, 1.0);
            }
        }
        if s.blur != self.blur_for {
            self.blur_for = s.blur;
            let width = 0.02 + 0.6 * s.blur * s.blur;
            self.blur.set(self.bins, |_| width);
        }
    }

    /// Level of every band in dB.
    fn levels(bands: &[Band], spread: f32, power: &[f32], sums: &mut [f64], out: &mut [f32]) {
        let mut s = 0f64;
        for (to, p) in sums[1..].iter_mut().zip(power) {
            s += *p as f64;
            *to = s;
        }
        // The sum up to a place between two bins.
        let upto = |x: f32| {
            let i = (x as usize).min(sums.len() - 2);
            sums[i] + (sums[i + 1] - sums[i]) * (x - i as f32) as f64
        };
        for (o, b) in out.iter_mut().zip(bands) {
            // A bin covers half a step to both sides.
            let sum = upto((b.to + 0.5).min(power.len() as f32)) - upto(b.from + 0.5);
            *o = 0.5 * to_db((sum as f32 / spread).max(1e-12));
        }
    }

    /// Deep bands are as narrow as the window is sharp. What a loud tone spills into its
    /// neighbours must not count as a sound there.
    fn clean(&mut self, power: &[f32]) {
        const DEEP: usize = 96;
        self.clean.copy_from_slice(power);
        let far = self.skirt.len() - 1;
        for (k, p) in self.clean[..DEEP.min(power.len())].iter_mut().enumerate() {
            let below = (2..=far.min(k)).map(|d| power[k - d] * self.skirt[d]).fold(0f32, f32::max);
            let above = (2..=far.min(power.len() - 1 - k)).map(|d| power[k + d] * self.skirt[d]).fold(0f32, f32::max);
            if *p <= below.max(above) {
                *p = 0.0;
            }
        }
    }

    pub fn look(&mut self, power: &[Vec<f32>; 4], gain: &mut [Vec<f32>; 2], s: &Settings) {
        self.build(s);
        let count = s.count;
        if !s.works {
            self.moved = [[0.0; BINS]; 2];
            self.side = [[-120.0; BINS]; 2];
        }
        for c in 0..2 {
            Self::levels(&self.bands[..count], self.spread, &power[c], &mut self.sums, &mut self.main[c][..count]);
            if s.works {
                self.clean(&power[c + 2]);
                Self::levels(&self.bands[..count], self.spread, &self.clean, &mut self.sums, &mut self.side[c][..count]);
            }
        }
        if s.works && !s.frozen {
            self.decide(s);
        }
        for c in 0..2 {
            let share = if c == 0 { (1.0 - s.focus).min(1.0) } else { (1.0 + s.focus).min(1.0) };
            let row = &self.moved[c];
            let mut any = false;
            for (r, t) in self.raw.iter_mut().zip(&self.scale) {
                let x = (t * count as f32 - 0.5).clamp(0.0, count as f32 - 1.0);
                let i = (x as usize).min(count - 2);
                // Flat within a band, a soft step to the next one.
                let q = span(x - i as f32, 0.3, 0.7, 0.0, 1.0);
                *r = mix(row[i], row[i + 1], q * q * (3.0 - 2.0 * q)) * share;
                any |= r.abs() > 0.001;
            }
            if any {
                self.blur.mean(&self.raw, &mut self.sums, &mut self.smooth);
                for (g, x) in gain[c].iter_mut().zip(&self.smooth) {
                    *g = (0.115_129_25 * x).exp();
                }
            } else {
                gain[c].fill(1.0);
            }
        }
    }

    fn decide(&mut self, s: &Settings) {
        let per_second = self.rate / s.hop as f32;
        let hop = 1.0 / per_second;
        for c in 0..2 {
            let join = |a: f32, b: f32| {
                if s.link > 0.0 {
                    let both = 0.5 * to_db((0.5 * (10f32.powf(a * 0.1) + 10f32.powf(b * 0.1))).max(1e-12));
                    mix(a, both, s.link)
                } else {
                    a
                }
            };
            let mut all = 0f32;
            let mut most = -120f32;
            let mut wanted = [0f32; BINS];
            for k in 0..s.count {
                let level = join(self.side[c][k], self.side[1 - c][k]);
                wanted[k] = level;
                all += 10f32.powf(level * 0.1) * self.bands[k].weight.min(1.0);
                most = most.max(level);
            }
            let bent = |over: f32| {
                if over <= -3.0 {
                    0.0
                } else if over >= 3.0 {
                    over
                } else {
                    (over + 3.0).powi(2) / 12.0
                }
            };
            let wide = bent(0.5 * to_db(all.max(1e-12)) - s.level) * s.amount;
            for k in 0..s.count {
                let b = self.bands[k];
                let level = wanted[k];
                let main = self.main[c][k];
                let want = match s.way {
                    2 => {
                        // The other sound leaves this band alone, though it is playing.
                        let hole = bent(most - level - 12.0) * 0.5 * s.amount;
                        if most > s.level { hole * span(main, -80.0, -60.0, 0.0, 1.0) } else { 0.0 }
                    }
                    w => {
                        let near = mix(1.0, span(main - level, -18.0, 0.0, 0.0, 1.0), s.clash);
                        let x = mix(bent(level - s.level) * s.amount, wide, s.together) * near;
                        if w == 1 { x * span(main, -80.0, -60.0, 0.0, 1.0) } else { -x }
                    }
                } * b.weight;
                let want = want.clamp(-s.range, s.range);
                let slow = 4f32.powf(-s.slow * b.place);
                let now = &mut self.moved[c][k];
                let held = &mut self.held[c][k];
                if want.abs() >= now.abs() || want * *now < 0.0 {
                    *now += (want - *now) * glide(s.attack * slow, per_second);
                    *held = s.hold;
                } else if *held > 0.0 {
                    *held -= hop;
                } else {
                    *now += (want - *now) * glide(s.release * slow, per_second);
                }
            }
        }
    }

    /// Tells the window what goes on, in as many columns as there are bands.
    pub fn show(&self, ctx: &Ctx, past: f32) {
        let count = self.built[0] as usize;
        let columns = count.min(COLUMNS);
        ctx.probe(super::AT_STATE + 1, columns as f32);
        for k in 0..columns {
            let i = if count > columns { k * count / columns } else { k };
            let fall = |at: usize, now: f32| ctx.probe(at, now.max(ctx.shared.probe[at].get() - 45.0 * past));
            fall(AT_SIDE + k, self.side[0][i].max(self.side[1][i]));
            fall(AT_MAIN + k, self.main[0][i].max(self.main[1][i]));
            ctx.probe(AT_MOVE + k, self.moved[0][i]);
            ctx.probe(AT_MOVE + COLUMNS + k, self.moved[1][i]);
        }
    }
}
