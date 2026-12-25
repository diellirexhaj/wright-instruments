//! Artificial rooms: early reflections, smearing, and sixteen delay lines that feed each other.

use crate::delay::{BLOCK, Line, Smear};
use crate::osc::sine;
use crate::{Pole, corner};

const N: usize = 16;

/// How a room sounds. Everything can be changed while it rings.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    /// 0.1 is a cupboard, 1 a hall, 2.5 a cave.
    pub size: f32,
    /// Seconds until the echo has lost 60 dB.
    pub decay: f32,
    pub predelay: f32,
    /// Where the treble starts to fade faster, in Hz.
    pub damp: f32,
    /// The same for the bass.
    pub low: f32,
    /// How fast the echo gets dense, 0 to 1.
    pub diffusion: f32,
    /// Slow movement of the lines, 0 to 1.
    pub motion: f32,
    /// Share of the first reflections, 0 to 1.
    pub early: f32,
    pub width: f32,
    /// Keeps the sound for ever.
    pub freeze: bool,
}

impl Default for Room {
    fn default() -> Self {
        Self {
            size: 0.8,
            decay: 1.8,
            predelay: 0.012,
            damp: 6000.0,
            low: 120.0,
            diffusion: 0.8,
            motion: 0.3,
            early: 0.3,
            width: 1.0,
            freeze: false,
        }
    }
}

/// Lengths in milliseconds at size 1, without common factors.
const LENGTHS: [f32; N] = [31.7, 37.1, 41.9, 47.3, 53.9, 59.3, 66.7, 71.3, 78.1, 83.9, 91.3, 97.1, 104.9, 111.7, 119.3, 127.9];
const EARLY: [(f32, f32, f32); 10] = [
    (7.1, 0.84, -0.7),
    (11.3, 0.71, 0.6),
    (14.9, 0.62, -0.2),
    (19.7, 0.55, 0.9),
    (23.3, 0.47, -0.9),
    (29.9, 0.40, 0.3),
    (36.1, 0.34, -0.5),
    (43.7, 0.28, 0.7),
    (52.3, 0.22, 0.0),
    (61.9, 0.18, -0.3),
];

pub struct Space {
    rate: f32,
    pre: Line,
    smear: [[Smear; 4]; 2],
    lines: Vec<Line>,
    damp: [Pole; N],
    low: [Pole; N],
    cut: [Pole; 2],
    phase: f32,
    size: f32,
}

impl Space {
    pub fn new(rate: f32) -> Self {
        let ms = rate / 1000.0;
        let smear = |a: [f32; 4]| a.map(|x| Smear::new(x * ms));
        Self {
            rate,
            pre: Line::new((0.6 * rate) as usize),
            smear: [smear([4.77, 3.59, 12.73, 9.31]), smear([5.13, 3.17, 11.87, 10.03])],
            lines: LENGTHS.iter().map(|x| Line::new((x * ms * 3.0) as usize + 256)).collect(),
            damp: Default::default(),
            low: Default::default(),
            cut: Default::default(),
            phase: 0.0,
            size: 0.8,
        }
    }

    pub fn clear(&mut self) {
        self.pre.clear();
        self.lines.iter_mut().for_each(Line::clear);
        self.smear.iter_mut().flatten().for_each(Smear::clear);
        self.damp = Default::default();
        self.low = Default::default();
    }

    /// Replaces the signal by its echo.
    pub fn process(&mut self, left: &mut [f32], right: &mut [f32], room: &Room) {
        self.process_with(left, right, room, |_| {});
    }

    /// The same, with a hand on the sound that goes around in the room, for shimmer and drive.
    /// It gets the two channels of what is fed back.
    pub fn process_with(&mut self, left: &mut [f32], right: &mut [f32], room: &Room, mut touch: impl FnMut(&mut [f32; 2])) {
        let ms = self.rate / 1000.0;
        let size_step = (room.size.clamp(0.05, 2.9) - self.size) * 0.0002;
        let damp = corner(room.damp.clamp(200.0, 20_000.0), self.rate);
        let low = corner(room.low.clamp(10.0, 1000.0), self.rate);
        let mut gains = [0f32; N];
        let mean = 1.0 - (-6.9 * 0.08 / room.decay.max(0.05)).exp();
        for (g, len) in gains.iter_mut().zip(LENGTHS) {
            let seconds = len * self.size / 1000.0;
            *g = if room.freeze { 1.0 } else { (-6.907_755 * seconds / room.decay.max(0.05)).exp() };
        }
        let feed = if room.freeze { 0.0 } else { 0.32 + 0.25 * mean };
        let g = 0.35 + 0.35 * room.diffusion;
        let depth = room.motion * 0.9 * ms;
        let hall = 1.0 / (N as f32).sqrt();
        let p = room.predelay.min(0.5) * self.rate;
        // Nothing comes back sooner than the shortest line, so a few samples can go through
        // everything together, which is many times quicker than one by one.
        let least = self.size.min(self.size + size_step * left.len() as f32).max(0.0);
        let line = LENGTHS[0] * ms * least - 0.01 * depth;
        let smear = self.smear.iter().flatten().map(|s| s.len).fold(f32::MAX, f32::min) - 1.0 - 0.26 * depth;
        let most = ((line.min(smear) - 2.0).max(1.0) as usize).min(BLOCK);
        for (left, right) in left.chunks_mut(most).zip(right.chunks_mut(most)) {
            let m = left.len();
            let (mut size, mut phase) = ([0f32; BLOCK], [0f32; BLOCK]);
            for i in 0..m {
                self.size += size_step;
                size[i] = self.size;
                self.phase += 0.37 / self.rate;
                if self.phase >= 1.0 {
                    self.phase = self.phase.fract();
                }
                phase[i] = self.phase;
            }
            let (mut x, mut a, mut b) = ([0f32; BLOCK], [0f32; BLOCK], [0f32; BLOCK]);
            for i in 0..m {
                x[i] = 0.5 * (left[i] + right[i]);
            }
            self.pre.pushes(&x[..m]);
            // The line is `m` samples ahead of the first one now.
            for (i, x) in x[..m].iter_mut().enumerate() {
                let d = p.clamp(0.0, self.pre.longest());
                let n = d as usize;
                let (y, z) = (self.pre.at(n + m - 1 - i), self.pre.at(n + m - i));
                *x = y + (z - y) * (d - n as f32);
            }
            let (mut el, mut er) = ([0f32; BLOCK], [0f32; BLOCK]);
            if room.early != 0.0 {
                for (t, e, place) in EARLY {
                    let (gl, gr) = ((1.0 - place).min(1.0), (1.0 + place).min(1.0));
                    let far = |i: usize| (p + t * ms * size[i].max(0.2)) as usize;
                    let mut y = [0f32; BLOCK];
                    if far(0) == far(m - 1) {
                        self.pre.piece(far(0) + m - 1, &mut y[..m]);
                    } else {
                        for (i, y) in y[..m].iter_mut().enumerate() {
                            *y = self.pre.at(far(i) + m - 1 - i);
                        }
                    }
                    for i in 0..m {
                        let y = y[i] * e;
                        el[i] += y * gl;
                        er[i] += y * gr;
                    }
                }
            }
            let (mut wa, mut wb) = ([0f32; BLOCK], [0f32; BLOCK]);
            for i in 0..m {
                let side = 0.5 * (left[i] - right[i]);
                a[i] = x[i] + side * 0.5;
                b[i] = x[i] - side * 0.5;
                wa[i] = (sine(phase[i] * 3.0) * depth * 0.25).min(0.0);
                wb[i] = (sine(phase[i] * 4.0 + 0.3) * depth * 0.25).min(0.0);
            }
            for k in 0..4 {
                self.smear[0][k].run(&mut a[..m], g, &wa[..m]);
                self.smear[1][k].run(&mut b[..m], g, &wb[..m]);
            }
            let mut v = [[0f32; BLOCK]; N];
            for (k, v) in v.iter_mut().enumerate() {
                let mut far = [0f32; BLOCK];
                let long = LENGTHS[k] * ms;
                if k % 2 == 0 {
                    let (speed, start) = (1.0 + (k / 4) as f32, k as f32 * 0.137);
                    for i in 0..m {
                        far[i] = long * size[i] + depth + sine(phase[i] * speed + start) * depth;
                    }
                } else {
                    for i in 0..m {
                        far[i] = long * size[i] + depth + 0.0;
                    }
                }
                self.lines[k].curves(&far[..m], &mut v[..m]);
            }
            if room.freeze {
                v.iter_mut().zip(gains).for_each(|(v, g)| v.iter_mut().for_each(|y| *y *= g));
            } else {
                // Every line waits for its own last sample, but not for the other lines.
                for i in 0..m {
                    let mut y: [f32; N] = std::array::from_fn(|k| v[k][i]);
                    for k in 0..N {
                        let top = self.damp[k].0 + (y[k] - self.damp[k].0) * damp;
                        self.damp[k].0 = if top.abs() < 1e-18 { 0.0 } else { top };
                        let bass = self.low[k].0 + (y[k] - self.low[k].0) * low;
                        self.low[k].0 = if bass.abs() < 1e-18 { 0.0 } else { bass };
                        y[k] = (self.damp[k].0 - self.low[k].0 * 0.35) * gains[k];
                    }
                    for k in 0..N {
                        v[k][i] = y[k];
                    }
                }
            }
            let mut out = [[0f32; BLOCK]; 2];
            for (k, v) in v.iter().enumerate() {
                let sign = if (k / 2) % 2 == 0 { 1.0 } else { -1.0 };
                for (o, v) in out[k % 2][..m].iter_mut().zip(v) {
                    *o += v * sign;
                }
            }
            for i in 0..m {
                let mut now = [out[0][i], out[1][i]];
                touch(&mut now);
                (out[0][i], out[1][i]) = (now[0], now[1]);
            }
            // A fast Hadamard transform: every line reaches every other one, no energy is lost.
            let mut step = 1;
            while step < N {
                for pair in v.chunks_exact_mut(step * 2) {
                    let (one, two) = pair.split_at_mut(step);
                    for (p, q) in one.iter_mut().zip(two) {
                        for (p, q) in p.iter_mut().zip(q) {
                            (*p, *q) = (*p + *q, *p - *q);
                        }
                    }
                }
                step *= 2;
            }
            for (k, v) in v.iter_mut().enumerate() {
                let input = if k % 2 == 0 { &a } else { &b };
                for (v, x) in v.iter_mut().zip(input) {
                    *v = *v * hall + x * feed;
                }
                self.lines[k].pushes(&v[..m]);
            }
            for i in 0..m {
                let (wl, wr) = (out[0][i] * 0.55 + el[i] * room.early * 0.6, out[1][i] * 0.55 + er[i] * room.early * 0.6);
                let wl = self.cut[0].high(wl, 0.002);
                let wr = self.cut[1].high(wr, 0.002);
                let (m, s) = (0.5 * (wl + wr), 0.5 * (wl - wr) * room.width);
                left[i] = m + s;
                right[i] = m - s;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_echo_fades_as_long_as_asked() {
        for decay in [0.6f32, 2.0] {
            let rate = 48_000.0;
            let mut s = Space::new(rate);
            let room = Room { decay, damp: 20_000.0, low: 10.0, motion: 0.0, ..Room::default() };
            let mut l = vec![0f32; rate as usize * 3];
            l[0] = 1.0;
            let mut r = l.clone();
            s.process(&mut l, &mut r, &room);
            let energy = |a: f32| -> f32 { l[(a * rate) as usize..((a + 0.1) * rate) as usize].iter().map(|x| x * x).sum() };
            let slope = 10.0 * (energy(0.2) / energy(0.2 + decay * 0.5)).log10() / (decay * 0.5);
            let measured = 60.0 / slope;
            assert!((measured / decay - 1.0).abs() < 0.25, "{decay}: {measured}");
        }
    }

    #[test]
    fn it_does_not_matter_how_many_samples_come_at_once() {
        let mut rng = crate::Rng::new(3);
        for rate in [8000.0, 44_100.0, 192_000.0] {
            // The room keeps its first size, because it moves a little with every call.
            let room = Room { size: 0.8, ..Room::default() };
            let x: Vec<f32> = (0..6000).map(|k| if k < 3000 { rng.both() } else { 0.0 }).collect();
            let run = |at_once: usize| {
                let mut s = Space::new(rate);
                let (mut l, mut r) = (x.clone(), vec![0f32; x.len()]);
                for (l, r) in l.chunks_mut(at_once).zip(r.chunks_mut(at_once)) {
                    s.process_with(l, r, &room, |x| x[0] *= 0.9);
                }
                [l, r]
            };
            let one = run(1);
            for n in [7, 32, 6000] {
                assert!(run(n) == one, "{rate} {n}");
            }
        }
    }

    #[test]
    fn a_frozen_room_keeps_its_level() {
        let mut s = Space::new(48_000.0);
        let (mut l, mut r) = (vec![0.3f32; 4800], vec![0.1f32; 4800]);
        s.process(&mut l, &mut r, &Room::default());
        let room = Room { freeze: true, ..Room::default() };
        let mut levels = Vec::new();
        for _ in 0..40 {
            let (mut l, mut r) = (vec![0f32; 9600], vec![0f32; 9600]);
            s.process(&mut l, &mut r, &room);
            levels.push(l.iter().map(|x| x * x).sum::<f32>());
        }
        assert!(levels[39] < levels[2] * 1.5, "{levels:?}");
        assert!(levels[39] > levels[2] * 0.05, "{levels:?}");
    }
}
