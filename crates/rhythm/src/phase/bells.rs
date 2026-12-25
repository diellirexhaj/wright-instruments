//! Stages of the second order. Each of them turns the sound by a whole round within a band around
//! its middle, so one hole of the phaser belongs to each stage and can be put anywhere, which a
//! chain of simple stages cannot do.

use super::machine::{CROWD, MOST_STAGES, Moves, OCTAVE, OVERTONE, STAIRS, VOWEL};
use wright_dsp::osc::sine;
use wright_dsp::realfft::num_complex::Complex32;

const MOST: usize = MOST_STAGES / 2;
/// Samples between two looks at where the stages shall be.
const LOOK: u32 = 8;
/// Narrower than this a stage does nothing that could be heard.
const NARROW: f32 = 0.01;

/// Where the four stages stand for u, o, a, e and i, in Hz. They push each other a little: the
/// hills come out at 330 and 750, 450 and 850, 750 and 1200, 480 and 1900, 290 and 2250.
const VOWELS: [[f32; 4]; 5] = [
    [351.0, 726.0, 2305.0, 3197.0],
    [491.0, 807.0, 2462.0, 3170.0],
    [865.0, 1101.0, 2523.0, 3345.0],
    [498.0, 2035.0, 2411.0, 3423.0],
    [295.0, 2481.0, 2836.0, 3426.0],
];
const VOWEL_WIDTHS: [f32; 4] = [0.5, 0.35, 0.2, 0.15];

/// Between the vowels, from u at -1 to i at 1.
pub fn vowel(w: f32) -> [f32; 4] {
    let at = (2.0 + 2.0 * w).clamp(0.0, 4.0);
    let k = (at as usize).min(3);
    std::array::from_fn(|i| VOWELS[k][i] * (VOWELS[k + 1][i] / VOWELS[k][i]).powf(at - k as f32))
}

/// Middle, in parts of the rate, and width of each stage.
fn places(kind: usize, stages: usize, v: &Moves) -> ([(f32, f32); MOST], usize) {
    let mut all = [(0.0, 0.0); MOST];
    let n = match kind {
        VOWEL => 4,
        STAIRS => (stages / 2).clamp(3, MOST),
        _ => (stages / 2).clamp(1, MOST),
    };
    let half = 0.5 * (n as f32 - 1.0);
    for (i, to) in all[..n].iter_mut().enumerate() {
        let k = i as f32;
        let (f, width) = match kind {
            OCTAVE => (v[0] * (k - half).exp2(), 0.4),
            OVERTONE => (v[0] * (k + 1.0), 0.4 / (k + 1.0)),
            CROWD => (v[0] * ((k - half) / 6.0).exp2(), 0.12),
            STAIRS => {
                // Each stage climbs through all octaves and is so narrow at both ends that it can
                // start again at the bottom.
                let at = (k + v[0]) / n as f32;
                let open = sine(0.5 * at);
                (v[1] * (n as f32 * (at - 0.5)).exp2(), v[2] * open * open)
            }
            _ => (v[i], VOWEL_WIDTHS[i]),
        };
        // Whatever leaves the top fades out.
        *to = (f.clamp(0.0002, 0.46), (width * ((0.46 - f) * 25.0).clamp(0.0, 1.0)).max(NARROW));
    }
    (all, n)
}

#[derive(Clone, Default)]
pub struct Bells {
    now: [[f32; 4]; MOST],
    way: [[f32; 4]; MOST],
    s: [[f32; 2]; MOST],
    places: [f32; MOST],
    count: usize,
    /// Where the stairs stand.
    phase: f32,
    wait: u32,
}

/// A state-variable filter without its division.
fn numbers((f, width): (f32, f32)) -> [f32; 4] {
    let g = sine(0.5 * f) / sine(0.5 * f + 0.25);
    let a = 1.0 / (1.0 + g * (g + width));
    [a, g * a, g * g * a, 2.0 * width]
}

impl Bells {
    fn look(&mut self, kind: usize, stages: usize, v: &Moves) {
        let (all, n) = places(kind, stages, v);
        if kind == STAIRS && self.count == n {
            // After a round every stage stands where its neighbour stood. What it remembers goes
            // with it.
            let on = (self.phase - v[0]).round();
            if on > 0.5 {
                self.now[..n].rotate_right(1);
                self.s[..n].rotate_right(1);
                self.places[..n].rotate_right(1);
            } else if on < -0.5 {
                self.now[..n].rotate_left(1);
                self.s[..n].rotate_left(1);
                self.places[..n].rotate_left(1);
            }
            self.phase = v[0];
        }
        for (i, place) in all[..n].iter().enumerate() {
            let to = numbers(*place);
            // New ones start where they shall be, and so do those that begin again at the bottom.
            if i >= self.count || place.0 > 4.0 * self.places[i] || self.places[i] > 4.0 * place.0 {
                self.now[i] = to;
                self.s[i] = [0.0; 2];
            }
            self.places[i] = place.0;
            for ((way, to), now) in self.way[i].iter_mut().zip(to).zip(self.now[i]) {
                *way = (to - now) / LOOK as f32;
            }
        }
        self.count = n;
    }

    #[inline]
    pub fn tick(&mut self, kind: usize, stages: usize, v: &Moves, x: f32) -> f32 {
        if self.wait == 0 {
            self.wait = LOOK;
            self.look(kind, stages, v);
        }
        self.wait -= 1;
        let mut y = x;
        for ((c, way), s) in self.now.iter_mut().zip(&self.way).zip(&mut self.s).take(self.count) {
            for (c, way) in c.iter_mut().zip(way) {
                *c += way;
            }
            let d = y - s[1];
            let band = c[0] * s[0] + c[1] * d;
            let low = s[1] + c[1] * s[0] + c[2] * d;
            *s = [2.0 * band - s[0], 2.0 * low - s[1]];
            y -= c[3] * band;
        }
        y
    }

    pub fn settle(&mut self) {
        for s in self.s.iter_mut().flatten() {
            if s.abs() < 1e-18 || !s.is_finite() {
                *s = 0.0;
            }
        }
    }
}

/// What all stages do to a tone; `z` is its way back by one sample.
pub fn response(kind: usize, stages: usize, v: &Moves, z: Complex32) -> Complex32 {
    let (all, n) = places(kind, stages, v);
    let one = Complex32::new(1.0, 0.0);
    all[..n].iter().fold(one, |y, (f, width)| {
        let g = sine(0.5 * f) / sine(0.5 * f + 0.25);
        let s = (one - z) / ((one + z) * g);
        let (even, odd) = (s * s + one, s * *width);
        y * (even - odd) / (even + odd)
    })
}
