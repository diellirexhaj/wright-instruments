//! Single reflections: the first ones of a real room, found by mirroring the source at the walls,
//! and dense bursts for echoes whose loudness follows a drawn course instead of a decay.

use super::tank::{BANDS, CENTRES, Fade, Lanes, N};
use crate::eq::Band;
use crate::kit::Ring;
use wright_core::SLICE;
use wright_dsp::{Pole, Rng, corner, mix};

pub const SOUND: f32 = 343.0;
const MOST: usize = 72;

#[derive(Clone, Copy, Debug, Default)]
struct Tap {
    at: u32,
    gain: f32,
}

/// Taps for both ears, grouped by how many walls they have touched.
#[derive(Clone, Debug)]
struct Set {
    taps: [[[Tap; MOST]; 3]; 2],
    count: [[usize; 3]; 2],
}

impl Set {
    fn new() -> Box<Self> {
        Box::new(Self { taps: [[[Tap::default(); MOST]; 3]; 2], count: [[0; 3]; 2] })
    }

    fn put(&mut self, ear: usize, group: usize, t: Tap) {
        let n = &mut self.count[ear][group];
        if *n < MOST {
            self.taps[ear][group][*n] = t;
            *n += 1;
        }
    }
}

/// A room with straight walls, in metres.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub wide: f32,
    pub high: f32,
    pub deep: f32,
    /// Share of the sound that a wall gives back.
    pub walls: f32,
    /// 0 is at the source, 1 far away.
    pub distance: f32,
}

impl Shape {
    /// Where the source and the listener are: across, up, along.
    pub fn places(&self) -> ([f32; 3], [f32; 3]) {
        let ear = 1.7f32.min(self.high * 0.6);
        (
            [self.wide * 0.46, 1.5f32.min(self.high * 0.5), self.deep * 0.12],
            [self.wide * 0.53, ear, self.deep * mix(0.2, 0.86, self.distance)],
        )
    }

    /// Calls `f` with the mirror images up to three walls away: the way in seconds after the
    /// direct sound, the level relative to it, the place from -1 (left) to 1, and the number of
    /// walls.
    pub fn images(&self, mut f: impl FnMut(f32, f32, f32, usize)) {
        let (s, l) = self.places();
        let direct = ((s[0] - l[0]).powi(2) + (s[1] - l[1]).powi(2) + (s[2] - l[2]).powi(2)).sqrt().max(0.5);
        for x in -3i32..=3 {
            for y in -2i32..=2 {
                for z in -3i32..=3 {
                    let order = (x.abs() + y.abs() + z.abs()) as usize;
                    if order == 0 || order > 3 {
                        continue;
                    }
                    let mirror = |k: i32, at: f32, size: f32| if k % 2 == 0 { k as f32 * size + at } else { (k + 1) as f32 * size - at };
                    let d = [mirror(x, s[0], self.wide) - l[0], mirror(y, s[1], self.high) - l[1], mirror(z, s[2], self.deep) - l[2]];
                    let way = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                    let level = direct / way.max(direct) * self.walls.powi(order as i32);
                    let side = d[0] / d[0].hypot(d[2]).max(0.3);
                    // Walls are not flat: every reflection comes a little beside its place.
                    let rough = (((x * 73 + y * 179 + z * 283) & 63) as f32 / 63.0 - 0.5) * 0.0011 * self.deep.min(20.0) / 5.0;
                    f(((way - direct) / SOUND + rough).max(0.0008), level, side, order);
                }
            }
        }
    }
}

pub struct Early {
    rate: f32,
    sets: [Box<Set>; 2],
    now: usize,
    fade: f32,
    shape: Option<Shape>,
    dull: [[Pole; 3]; 2],
}

impl Early {
    pub fn new(rate: f32) -> Self {
        Self { rate, sets: [Set::new(), Set::new()], now: 0, fade: 1.0, shape: None, dull: Default::default() }
    }

    pub fn clear(&mut self) {
        self.dull = Default::default();
    }

    fn build(&mut self, shape: Shape) {
        let set = &mut self.sets[1 - self.now];
        set.count = [[0; 3]; 2];
        let rate = self.rate;
        shape.images(|time, level, side, order| {
            let sign = if (time * 91_000.0) as u32 & 1 == 0 { 1.0 } else { -1.0 };
            for ear in 0..2 {
                let to = if ear == 0 { -side } else { side };
                // The head: later and quieter on the far side.
                let late = 0.00032 * (1.0 - to);
                let gain = level * (0.62 + 0.38 * to) * sign;
                set.put(ear, order - 1, Tap { at: ((time + late) * rate) as u32, gain });
            }
        });
        self.now = 1 - self.now;
        self.fade = 0.0;
        self.shape = Some(shape);
    }

    /// Adds the reflections of what is in the lines, `pre` samples later. The slice has already
    /// been written into them.
    pub fn run(&mut self, lines: &[Ring; 2], pre: usize, shape: Shape, bright: f32, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        if self.shape != Some(shape) && self.fade >= 1.0 {
            let first = self.shape.is_none();
            self.build(shape);
            if first {
                self.fade = 1.0;
            }
        }
        let far = lines[0].longest() - 2 * SLICE;
        let step = n as f32 / (self.rate * 0.03);
        let (g0, g1) = (self.fade, (self.fade + step).min(1.0));
        self.fade = g1;
        for (ear, out) in [l, r].into_iter().enumerate() {
            for order in 0..3 {
                let mut sum = [0f32; SLICE];
                for (which, set) in self.sets.iter().enumerate() {
                    let new = which == self.now;
                    if !new && g0 >= 1.0 {
                        continue;
                    }
                    let mut part = [0f32; SLICE];
                    for t in &set.taps[ear][order][..set.count[ear][order]] {
                        lines[ear].add_after((t.at as usize + pre).min(far), t.gain, &mut part[..n]);
                    }
                    for i in 0..n {
                        let g = g0 + (g1 - g0) * i as f32 / n as f32;
                        sum[i] += part[i] * if new { g } else { 1.0 - g };
                    }
                }
                let k = corner([14_000.0, 8500.0, 5200.0][order] * bright, self.rate);
                let p = &mut self.dull[ear][order];
                for i in 0..n {
                    out[i] += p.low(sum[i], k);
                }
            }
        }
    }
}

/// How a burst gets louder and quieter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Course {
    /// Stays, then stops at once.
    Gate,
    /// Grows, then stops.
    Reverse,
}

const PARTS: usize = N / 2;
const EACH: usize = 72;

#[derive(Clone)]
struct Cloud {
    taps: [[[Tap; EACH]; PARTS]; 2],
}

impl Cloud {
    fn new() -> Box<Self> {
        Box::new(Self { taps: [[[Tap::default(); EACH]; PARTS]; 2] })
    }
}

/// Over a thousand single echoes in eight parts of equal length, each with its own treble.
pub struct Burst {
    rate: f32,
    clouds: [Box<Cloud>; 2],
    now: usize,
    fade: f32,
    length: f32,
    course: Course,
    filter: Fade,
}

impl Burst {
    pub fn new(rate: f32) -> Self {
        Self { rate, clouds: [Cloud::new(), Cloud::new()], now: 0, fade: 1.0, length: 0.0, course: Course::Gate, filter: Fade::new(rate) }
    }

    pub fn clear(&mut self) {
        self.filter.clear();
        self.length = 0.0;
        self.fade = 1.0;
    }

    fn build(&mut self, length: f32, course: Course) {
        let cloud = &mut self.clouds[1 - self.now];
        let mut rng = Rng::new(77);
        let all = PARTS * EACH;
        let mut power = 0.0;
        for ear in 0..2 {
            for k in 0..all {
                // One echo in every little stretch of time, somewhere in it.
                let t = (k as f32 + rng.unit()) / all as f32;
                let level = match course {
                    Course::Gate => wright_dsp::db(-5.0 * t),
                    Course::Reverse => wright_dsp::db(-34.0 * (1.0 - t)),
                };
                // The very start and end are rounded within a few milliseconds.
                let edge = ((1.0 - t) * length / 0.006).min(1.0);
                let gain = level * edge * if rng.bits() & 1 == 0 { 1.0 } else { -1.0 };
                power += gain * gain;
                cloud.taps[ear][k / EACH][k % EACH] = Tap { at: (t * length * self.rate) as u32, gain };
            }
        }
        let g = (2.0 / power.max(1e-9)).sqrt();
        cloud.taps.iter_mut().flatten().flatten().for_each(|t| t.gain *= g);
        self.now = 1 - self.now;
        self.fade = 0.0;
        self.length = length;
        self.course = course;
    }

    /// `loss` is what the bands lose in dB per second beyond the course.
    pub fn run(&mut self, lines: &[Ring; 2], pre: usize, length: f32, course: Course, loss: &[f32; BANDS], l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        if (self.course != course || (length / self.length.max(0.001) - 1.0).abs() > 0.004) && self.fade >= 1.0 {
            let first = self.length == 0.0;
            self.build(length, course);
            if first {
                self.fade = 1.0;
            }
        }
        let step = n as f32 / (self.rate * 0.05);
        let (g0, g1) = (self.fade, (self.fade + step).min(1.0));
        self.fade = g1;
        let far = lines[0].longest() - 2 * SLICE;
        let mut lanes: Lanes = [[0.0; SLICE]; N];
        for (ear, line) in lines.iter().enumerate() {
            for part in 0..PARTS {
                let lane = &mut lanes[ear * PARTS + part];
                for (which, cloud) in self.clouds.iter().enumerate() {
                    let new = which == self.now;
                    if !new && g0 >= 1.0 {
                        continue;
                    }
                    let g = 0.5 * (g0 + g1);
                    let g = if new { g } else { 1.0 - g };
                    for t in &cloud.taps[ear][part] {
                        line.add_after((t.at as usize + pre).min(far), t.gain * g, &mut lane[..n]);
                    }
                }
            }
        }
        // The middle of each part says how long the air has already worked on it.
        let time = std::array::from_fn(|j| (0.5 + (j % PARTS) as f32) / PARTS as f32 * self.length);
        let extra = loss.map(|x| x.clamp(-40.0, 200.0));
        self.filter.set(&extra, &time);
        self.filter.run(&mut lanes, n);
        for part in 0..PARTS {
            for i in 0..n {
                l[i] += lanes[part][i];
                r[i] += lanes[PARTS + part][i];
            }
        }
    }
}

/// Four springs next to each other, two for each side. Their waves run apart: low tones come
/// first, and every round trip draws them out further.
pub struct Springs {
    rate: f32,
    /// Memory of the stretched all-passes.
    chain: Vec<[[f32; 4]; 2]>,
    stretch: usize,
    at: usize,
    lines: [Ring; 4],
    top: [Pole; 4],
    low: [Pole; 4],
    out: [Band; 3],
    filter: Fade,
    drifts: [crate::kit::Drift; 4],
    sway: [f32; 4],
}

const COILS: usize = 72;
/// The most samples that go through a coil at once.
const WIDE: usize = 24;

impl Springs {
    pub fn new(rate: f32) -> Self {
        let stretch = (rate / 8600.0).round().max(1.0) as usize;
        Self {
            rate,
            chain: vec![[[0.0; 4]; 2]; COILS * stretch],
            stretch,
            at: 0,
            lines: [0; 4].map(|_| Ring::new((0.3 * rate) as usize)),
            top: Default::default(),
            low: Default::default(),
            out: Default::default(),
            filter: Fade::new(rate),
            drifts: [1, 2, 3, 4].map(crate::kit::Drift::new),
            sway: [0.0; 4],
        }
    }

    pub fn clear(&mut self) {
        self.chain.fill([[0.0; 4]; 2]);
        self.lines.iter_mut().for_each(Ring::clear);
        self.filter.clear();
    }

    /// `tension` from 0 to 1 is how far the tones run apart, `loss` in dB per second.
    pub fn run(&mut self, l: &mut [f32], r: &mut [f32], size: f32, tension: f32, loss: &[f32; BANDS], wobble: f32) {
        let n = l.len();
        let trip = [0.0327f32, 0.0391, 0.0353, 0.0419].map(|t| t * size.clamp(0.4, 2.5));
        let a = 0.35 + 0.4 * tension;
        // Time that the chain itself needs for low tones.
        let own = COILS as f32 * self.stretch as f32 * (1.0 - a) / (1.0 + a) / self.rate;
        let mut lanes: Lanes = [[0.0; SLICE]; N];
        for (j, line) in self.lines.iter().enumerate() {
            let old = self.sway[j];
            self.sway[j] = self.drifts[j].step(3.0 * n as f32 / self.rate) * wobble * 0.0004 * self.rate;
            let d = (trip[j] * self.rate).round();
            line.bend(d + old, d + self.sway[j], &mut lanes[j][..n]);
        }
        self.filter.set(loss, &std::array::from_fn(|j| trip[j % 4] + own));
        self.filter.run(&mut lanes, n);
        let k_top = corner(13_000.0, self.rate);
        let k_low = corner(12.0, self.rate);
        // A coil only needs what it did `stretch` samples ago, so that many samples go through
        // it side by side.
        let mut i = 0;
        while i < n {
            let m = (self.stretch - self.at).min(n - i).min(WIDE);
            let mut v = [[0f32; 4]; WIDE];
            for (k, v) in v[..m].iter_mut().enumerate() {
                let (x, y) = (l[i + k], r[i + k]);
                // The far end turns the wave over.
                *v = [x - lanes[0][i + k], x - lanes[1][i + k], y - lanes[2][i + k], y - lanes[3][i + k]];
            }
            for coil in self.chain.chunks_exact_mut(self.stretch) {
                for (v, slot) in v[..m].iter_mut().zip(&mut coil[self.at..]) {
                    let [x1, y1] = *slot;
                    let mut y = [0f32; 4];
                    for j in 0..4 {
                        y[j] = a * (v[j] - y1[j]) + x1[j];
                    }
                    *slot = [*v, y];
                    *v = y;
                }
            }
            for (k, v) in v[..m].iter_mut().enumerate() {
                for j in 0..4 {
                    v[j] = self.low[j].high(self.top[j].low(v[j], k_top), k_low);
                    lanes[j][i + k] = v[j];
                }
                l[i + k] = 0.9 * (v[0] + 0.8 * v[1]);
                r[i + k] = 0.9 * (v[2] + 0.8 * v[3]);
            }
            self.at = (self.at + m) % self.stretch;
            i += m;
        }
        for (j, line) in self.lines.iter_mut().enumerate() {
            line.push(&lanes[j][..n]);
        }
        // Above a few kHz a spring carries nothing.
        self.out[0].tune(5, 4300.0, 0.0, 0.6, self.rate);
        self.out[1].tune(5, 4600.0, 0.0, 1.1, self.rate);
        self.out[2].tune(4, 70.0, 0.0, 0.7, self.rate);
        for b in &mut self.out {
            b.run(l, r);
        }
    }
}

/// Which band a frequency belongs to, for tests and for the window.
pub fn band_at(freq: f32) -> usize {
    (0..BANDS).min_by(|a, b| (CENTRES[*a] / freq).ln().abs().total_cmp(&(CENTRES[*b] / freq).ln().abs())).unwrap_or(0)
}
