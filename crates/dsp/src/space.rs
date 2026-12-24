//! Artificial rooms: early reflections, smearing, and sixteen delay lines that feed each other.

use crate::delay::{Line, Smear};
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
        for (l, r) in left.iter_mut().zip(right.iter_mut()) {
            self.size += size_step;
            self.phase = (self.phase + 0.37 / self.rate).fract();
            let mono = 0.5 * (*l + *r);
            let side = 0.5 * (*l - *r);
            self.pre.push(mono);
            let p = room.predelay.min(0.5) * self.rate;
            let x = self.pre.read(p);
            let (mut el, mut er) = (0.0, 0.0);
            for (t, a, place) in EARLY {
                let e = self.pre.at((p + t * ms * self.size.max(0.2)) as usize) * a;
                el += e * (1.0 - place).min(1.0);
                er += e * (1.0 + place).min(1.0);
            }
            let mut a = x + side * 0.5;
            let mut b = x - side * 0.5;
            let (wa, wb) = (sine(self.phase * 3.0) * depth * 0.25, sine(self.phase * 4.0 + 0.3) * depth * 0.25);
            for k in 0..4 {
                a = self.smear[0][k].tick(a, g, wa.min(0.0));
                b = self.smear[1][k].tick(b, g, wb.min(0.0));
            }
            let mut v = [0f32; N];
            for k in 0..N {
                let sway = if k % 2 == 0 { sine(self.phase * (1.0 + (k / 4) as f32) + k as f32 * 0.137) * depth } else { 0.0 };
                let y = self.lines[k].curve(LENGTHS[k] * ms * self.size + depth + sway);
                let y = if room.freeze { y } else { self.damp[k].low(y, damp) - self.low[k].low(y, low) * 0.35 };
                v[k] = y * gains[k];
            }
            let mut out = [0f32; 2];
            for k in 0..N {
                out[k % 2] += v[k] * if (k / 2) % 2 == 0 { 1.0 } else { -1.0 };
            }
            touch(&mut out);
            // A fast Hadamard transform: every line reaches every other one, no energy is lost.
            let mut step = 1;
            while step < N {
                for i in (0..N).step_by(step * 2) {
                    for j in i..i + step {
                        let (p, q) = (v[j], v[j + step]);
                        v[j] = p + q;
                        v[j + step] = p - q;
                    }
                }
                step *= 2;
            }
            for k in 0..N {
                let input = if k % 2 == 0 { a } else { b };
                self.lines[k].push(v[k] * hall + input * feed);
            }
            let (wl, wr) = (out[0] * 0.55 + el * room.early * 0.6, out[1] * 0.55 + er * room.early * 0.6);
            let wl = self.cut[0].high(wl, 0.002);
            let wr = self.cut[1].high(wr, 0.002);
            let (m, s) = (0.5 * (wl + wr), 0.5 * (wl - wr) * room.width);
            *l = m + s;
            *r = m - s;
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
