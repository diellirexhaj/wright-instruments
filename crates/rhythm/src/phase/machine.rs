//! The machines: phasers, flangers and choruses, each with its own way to delay the sound.

use wright_dsp::delay::Line;
use wright_dsp::soft;

pub const KINDS: &[&str] = &[
    "Smooth phaser",
    "Warm phaser",
    "Dirty phaser",
    "Wide phaser",
    "Lamp phaser",
    "Endless phaser",
    "Clean flanger",
    "Tape flanger",
    "Bucket flanger",
    "Endless flanger",
    "Bucket chorus",
    "Two-sided chorus",
    "Three voices",
    "Ensemble",
    "Cloud",
    "Vibrato",
];

pub const LAMP: usize = 4;
pub const TAPE: usize = 7;
pub const VOICES: usize = 6;

pub fn is_phaser(kind: usize) -> bool {
    kind <= 5
}

pub fn is_endless(kind: usize) -> bool {
    kind == 5 || kind == 9
}

/// How many copies of the sound a machine makes.
pub fn voices(kind: usize) -> usize {
    match kind {
        11 => 2,
        12 | 13 => 3,
        14 => VOICES,
        _ => 1,
    }
}

/// Middle of the phaser for a place from 0 to 1, in Hz.
pub fn middle(place: f32) -> f32 {
    60.0 * 133.0f32.powf(place)
}

/// Delay of the flangers for a place from 0 to 1, in ms. Further up is shorter, so that it sounds
/// higher, as with the phasers.
pub fn delay(place: f32) -> f32 {
    12.0 * 0.0125f32.powf(place)
}

/// The same for the choruses.
pub fn long_delay(place: f32) -> f32 {
    30.0 * 0.1f32.powf(place)
}

/// Octaves that a phaser moves to each side at full depth, and a flanger.
pub const REACH: f32 = 2.5;
pub const FLANGER_REACH: f32 = 2.0;
/// Largest way of the choruses, in ms.
pub const WAY: f32 = 5.0;

/// How the four kinds of stages lie around the middle.
fn ratios(kind: usize) -> [f32; 4] {
    match kind {
        2 => [0.9, 1.08, 0.96, 1.07],
        3 => [0.34, 0.8, 1.3, 2.83],
        // Four different capacitors at four equal light cells: 15, 220, 0.47 and 4.7 nF.
        LAMP => [0.616, 0.042, 19.7, 1.97],
        _ => [1.0; 4],
    }
}

/// Everything that moves fast: coefficients of the stages, or delays in samples. The last one is
/// the delay of the direct sound (tape), the one before how dull the buckets are.
pub type Moves = [f32; 8];

/// Where the machine shall be. `sweep` gives the movement, -1 to 1, for a shift of its phase.
/// `turns` counts the rounds since the start.
pub fn aim(kind: usize, side: usize, place: f32, depth: f32, sweep: &mut dyn FnMut(f64) -> f32, turns: f64, rate: f32) -> Moves {
    let mut v = [0f32; 8];
    let ms = rate / 1000.0;
    v[6] = 1.0;
    match kind {
        0..=5 => {
            let w = if kind == 5 { 0.0 } else { sweep(0.0) };
            let f = middle(place) * (w * depth * REACH).exp2();
            for (v, r) in v.iter_mut().zip(ratios(kind)) {
                let t = (std::f32::consts::PI * (f * r / rate).clamp(0.0002, 0.46)).tan();
                *v = (t - 1.0) / (t + 1.0);
            }
        }
        6 | 8 | 9 => {
            let d = (delay(place) * (-sweep(0.0) * depth * FLANGER_REACH).exp2()).clamp(0.05, 25.0);
            v[0] = d * ms;
            if kind == 8 {
                v[6] = dull(512.0, d, rate);
            }
        }
        TAPE => {
            // Two tape machines: one stays, the other runs before and behind it.
            let d = delay(place);
            v[7] = d * ms;
            v[0] = (d * (1.0 - sweep(0.0) * depth) * ms).max(1.0);
        }
        _ => {
            let base = long_delay(place);
            let way = depth * WAY.min(base * 0.85);
            let n = voices(kind);
            for (k, v) in v.iter_mut().enumerate().take(n) {
                let w = match kind {
                    13 => 0.75 * sweep(k as f64 / 3.0) + 0.25 * turn(turns * 10.0 + k as f64 / 3.0),
                    14 => {
                        // Speeds without a common round, others on each side.
                        let own = [0.61, 1.0, 1.37, 0.83, 1.19, 1.61][k] * if side == 1 { 1.07 } else { 1.0 };
                        turn(turns * own + 0.37 * k as f64 + 0.19 * side as f64)
                    }
                    _ => sweep(k as f64 / n as f64),
                };
                *v = ((base + way * w) * ms).max(1.0);
            }
            if kind == 10 || kind == 11 || kind == 13 {
                v[6] = dull(1024.0, base, rate);
            }
        }
    }
    v
}

fn turn(x: f64) -> f32 {
    wright_dsp::osc::sine(x.rem_euclid(1.0) as f32)
}

/// A chain of `n` buckets that needs `d` ms passes less treble the longer it takes.
fn dull(n: f32, d: f32, rate: f32) -> f32 {
    let clock = n * 500.0 / d;
    1.0 - (-std::f32::consts::TAU * (0.4 * clock).clamp(1500.0, 20_000.0) / rate).exp()
}

/// What moves slowly.
#[derive(Clone, Copy, Debug, Default)]
pub struct Blend {
    pub feed: f32,
    pub heat: f32,
    /// How much of the treble comes round again.
    pub dark: f32,
    pub dry: f32,
    /// How loud each voice is on each side.
    pub wet: [[f32; VOICES]; 2],
}

impl Blend {
    pub fn new(kind: usize, feed: f32, heat: f32, dark: f32, spread: f32, share: f32, turned: bool, rate: f32) -> Self {
        // These two are the moving sound alone as soon as the mix is in the middle.
        let share = if matches!(kind, 13 | 15) { (2.0 * share).min(1.0) } else { share };
        let dry = 1.0 - share;
        // As loud as before, however the two are mixed.
        let even = 1.0 / (dry * dry + share * share + 0.6 * dry * share).sqrt();
        let lost = (1.0 - 0.55 * feed * feed).sqrt();
        let sign = if turned { -1.0 } else { 1.0 };
        let n = voices(kind);
        let mut wet = [[0f32; VOICES]; 2];
        let places: &[f32] = match kind {
            11 => &[-1.0, 1.0],
            12 | 13 => &[-1.0, 0.0, 1.0],
            14 => &[-1.0, 0.6, -0.3, 0.3, -0.6, 1.0],
            _ => &[0.0],
        };
        for (k, p) in places.iter().enumerate() {
            let (l, r) = if n > 1 { ((1.0 - p * spread).max(0.0).sqrt(), (1.0 + p * spread).max(0.0).sqrt()) } else { (1.0, 1.0) };
            let g = share * even * lost * sign / (n as f32).sqrt();
            wet[0][k] = l * g;
            wet[1][k] = r * g;
        }
        if kind == 11 {
            // The voice of the other side comes in turned round, which opens the middle.
            wet[0][1] -= 0.4 * spread * wet[0][0];
            wet[1][0] -= 0.4 * spread * wet[1][1];
        }
        Self {
            feed: feed * 0.97,
            heat,
            dark: 1.0 - (-std::f32::consts::TAU * 20_000.0 * (0.06f32).powf(dark) / rate).exp(),
            dry: dry * even,
            wet,
        }
    }

    pub fn toward(&self, to: &Self, n: f32) -> Self {
        let way = |a: f32, b: f32| (b - a) / n;
        let mut wet = [[0f32; VOICES]; 2];
        for (d, (a, b)) in wet.iter_mut().flatten().zip(self.wet.iter().flatten().zip(to.wet.iter().flatten())) {
            *d = way(*a, *b);
        }
        Self {
            feed: way(self.feed, to.feed),
            heat: way(self.heat, to.heat),
            dark: way(self.dark, to.dark),
            dry: way(self.dry, to.dry),
            wet,
        }
    }

    pub fn step(&mut self, d: &Self) {
        self.feed += d.feed;
        self.heat += d.heat;
        self.dark += d.dark;
        self.dry += d.dry;
        for (w, d) in self.wet.iter_mut().flatten().zip(d.wet.iter().flatten()) {
            *w += d;
        }
    }
}

pub const MOST_STAGES: usize = 24;

/// Two chains whose outputs stay a quarter of a turn apart, for the endless machines.
const QUARTER: [[f32; 4]; 2] =
    [[0.692_387_8, 0.936_065_4, 0.988_229_5, 0.998_748_8], [0.402_192_1, 0.856_171_1, 0.972_290_95, 0.995_288_5]];

#[derive(Clone)]
pub struct Machine {
    s: [f32; MOST_STAGES],
    line: Line,
    direct: Line,
    last: f32,
    low: [f32; 3],
    quarter: [[[f32; 4]; 4]; 2],
    late: f32,
}

impl Machine {
    pub fn new(rate: f32) -> Self {
        let longest = (rate * 0.052) as usize + 16;
        Self {
            s: [0.0; MOST_STAGES],
            line: Line::new(longest),
            direct: Line::new(longest),
            last: 0.0,
            low: [0.0; 3],
            quarter: [[[0.0; 4]; 4]; 2],
            late: 0.0,
        }
    }

    pub fn clear(&mut self) {
        self.s = [0.0; MOST_STAGES];
        self.line.clear();
        self.direct.clear();
        self.last = 0.0;
        self.low = [0.0; 3];
    }

    /// The sound and the same a quarter of a turn later.
    #[inline]
    fn pair(&mut self, x: f32) -> (f32, f32) {
        let mut out = [x; 2];
        for ((y, chain), c) in out.iter_mut().zip(&mut self.quarter).zip(QUARTER) {
            for (m, c) in chain.iter_mut().zip(c) {
                // Second-order all-pass: y = c^2 (x + y before the last) - x before the last.
                let v = c * c * (*y + m[3]) - m[1];
                *m = [*y, m[0], v, m[2]];
                *y = v;
            }
        }
        let first = self.late;
        self.late = out[0];
        (first, out[1])
    }

    /// `wave` is cosine and sine of the endless turn.
    #[inline]
    pub fn tick(&mut self, kind: usize, side: usize, stages: usize, x: f32, v: &Moves, m: &Blend, wave: (f32, f32)) -> f32 {
        let back = {
            // The loop: treble gets lost, and hot loops are bent before they come back.
            self.low[2] += (self.last - self.low[2]) * m.dark;
            let push = 1.0 + 5.0 * m.heat;
            m.feed * soft(self.low[2] * push) / push
        };
        let (dry, input) = if is_endless(kind) {
            let (a, b) = self.pair(x);
            (a, a * wave.0 + b * wave.1)
        } else {
            (x, x)
        };
        if is_phaser(kind) {
            let mut y = input + back;
            match kind {
                1 => {
                    let push = 1.0 + 3.0 * m.heat;
                    for (i, s) in self.s[..stages].iter_mut().enumerate() {
                        let c = v[i & 3];
                        // Each stage is an amplifier that gives way a little.
                        let u = soft(y * push * 0.7) / (push * 0.7);
                        let out = c * u + *s;
                        *s = u - c * out;
                        y = out;
                    }
                }
                2 => {
                    let push = 1.5 + 6.0 * m.heat;
                    for (i, s) in self.s[..stages].iter_mut().enumerate() {
                        let c = v[i & 3];
                        let u = if i % 2 == 0 { soft(y * push) / push } else { y };
                        let out = c * u + *s;
                        *s = u - c * out;
                        y = out;
                    }
                }
                _ => {
                    for (i, s) in self.s[..stages].iter_mut().enumerate() {
                        let c = v[i & 3];
                        let out = c * y + *s;
                        *s = y - c * out;
                        y = out;
                    }
                }
            }
            self.last = y;
            return dry * m.dry + y * m.wet[side][0];
        }
        let n = voices(kind);
        let mut out = 0.0;
        let first = self.line.curve(v[0] - 1.0);
        for k in 0..n {
            let y = if k == 0 { first } else { self.line.curve(v[k] - 1.0) };
            out += y * m.wet[side][k];
        }
        let mut into = input + back;
        if matches!(kind, 8 | 10 | 11 | 13) {
            // Buckets: the treble goes in two places, and full buckets run over softly.
            self.low[0] += (soft(into * 0.8) * 1.25 - self.low[0]) * v[6];
            into = self.low[0];
            self.low[1] += (out - self.low[1]) * v[6];
            out = self.low[1];
        }
        self.line.push(into);
        self.last = first;
        if kind == TAPE {
            let still = self.direct.curve(v[7] - 1.0);
            self.direct.push(x);
            return still * m.dry + out;
        }
        dry * m.dry + out
    }

    pub fn settle(&mut self) {
        for s in self.s.iter_mut().chain(&mut self.low).chain(std::iter::once(&mut self.last)) {
            if s.abs() < 1e-18 || !s.is_finite() {
                *s = 0.0;
            }
        }
        for s in self.quarter.iter_mut().flatten().flatten() {
            if s.abs() < 1e-18 || !s.is_finite() {
                *s = 0.0;
            }
        }
    }
}

/// How much of the tone `f` comes out at this moment, for quiet sound: the picture in the window
/// and what the tests compare with.
pub fn response(kind: usize, side: usize, stages: usize, v: &Moves, m: &Blend, turned: f32, f: f32, rate: f32) -> f32 {
    use wright_dsp::realfft::num_complex::Complex32 as Z;
    let one = Z::new(1.0, 0.0);
    let w = std::f32::consts::TAU * f / rate;
    let back = |samples: f32| Z::from_polar(1.0, -w * samples);
    let z = back(1.0);
    let round = Z::from(m.dark) / (one - z * (1.0 - m.dark)) * m.feed * z;
    let start = if is_endless(kind) { Z::from_polar(1.0, std::f32::consts::TAU * turned) } else { one };
    if is_phaser(kind) {
        let mut chain = one;
        for (i, c) in v[..4].iter().enumerate() {
            let n = (stages + 3 - i) / 4;
            chain *= ((z + *c) / (one + z * *c)).powu(n as u32);
        }
        return (one * m.dry + chain * start / (one - round * chain) * m.wet[side][0]).norm();
    }
    let dull = Z::from(v[6]) / (one - z * (1.0 - v[6]));
    let buckets = matches!(kind, 8 | 10 | 11 | 13);
    let inside = if buckets { dull } else { one };
    let first = back(v[0]) * inside;
    let into = start / (one - round * first);
    let sum: Z = (0..voices(kind)).map(|k| back(v[k]) * m.wet[side][k]).sum();
    let direct = if kind == TAPE { back(v[7]) } else { one };
    (direct * m.dry + sum * inside * inside * into).norm()
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: f32 = 96_000.0;

    fn still(kind: usize, place: f32) -> Moves {
        aim(kind, 0, place, 0.0, &mut |_| 0.0, 0.0, RATE)
    }

    fn measured(kind: usize, stages: usize, v: &Moves, m: &Blend, turned: f32, f: f32) -> f32 {
        let mut machine = Machine::new(RATE);
        let wave = ((std::f32::consts::TAU * turned).cos(), (std::f32::consts::TAU * turned).sin());
        let n = 96_000;
        let x = |k: usize| 0.001 * (std::f64::consts::TAU * f as f64 * k as f64 / RATE as f64).sin() as f32;
        let out: Vec<f64> = (0..n).map(|k| machine.tick(kind, 0, stages, x(k), v, m, wave) as f64 * 1000.0).collect();
        wright_dsp::db_to_gain(wright_dsp::spectrum::tone_level(&out[n / 2..], f as f64, RATE as f64)) as f32
    }

    #[test]
    fn the_picture_shows_what_is_heard() {
        for (kind, name) in KINDS.iter().enumerate() {
            let v = still(kind, 0.5);
            for (feed, heat) in [(0.0, 0.0), (0.6, 0.2), (-0.5, 0.0)] {
                let m = Blend::new(kind, feed, heat, 0.3, 0.7, 0.5, false, RATE);
                for f in [130.0f32, 700.0, 1900.0, 6100.0] {
                    let (drawn, real) = (response(kind, 0, 8, &v, &m, 0.2, f, RATE), measured(kind, 8, &v, &m, 0.2, f));
                    assert!((drawn - real).abs() < 0.03 + 0.03 * real, "{name}, feedback {feed}, {f} Hz: drawn {drawn:.3}, real {real:.3}");
                }
            }
        }
    }

    /// `n` equal stages have `n / 2` notches, at the middle times tan(90° (2k + 1) / n).
    #[test]
    fn notches_are_where_the_circuit_puts_them() {
        for stages in [2usize, 4, 6, 12, 24] {
            let v = still(0, 0.55);
            let m = Blend::new(0, 0.0, 0.0, 0.0, 0.0, 0.5, false, RATE);
            for k in 0..stages / 2 {
                let f = middle(0.55) * (std::f32::consts::FRAC_PI_2 * (2 * k + 1) as f32 / stages as f32).tan();
                // The corners of the stages are exact, other places move a little towards the top.
                let f = RATE / std::f32::consts::PI * ((std::f32::consts::PI * middle(0.55) / RATE).tan() * f / middle(0.55)).atan();
                if f < 20_000.0 {
                    let g = measured(0, stages, &v, &m, 0.0, f);
                    assert!(g < 0.02, "{stages} stages, notch {k} at {f:.0} Hz: {g}");
                }
            }
        }
    }

    #[test]
    fn a_flanger_has_its_notches_at_odd_halves() {
        let v = still(6, 0.4);
        let m = Blend::new(6, 0.0, 0.0, 0.0, 0.0, 0.5, false, RATE);
        let d = delay(0.4) / 1000.0;
        for k in 0..6 {
            assert!(measured(6, 4, &v, &m, 0.0, (k as f32 + 0.5) / d) < 0.03, "{k}");
            assert!(measured(6, 4, &v, &m, 0.0, (k as f32 + 1.0) / d) > 1.0, "{k}");
        }
    }

    #[test]
    fn hot_loops_stay_in_bounds() {
        let mut rng = wright_dsp::Rng::new(9);
        for kind in 0..KINDS.len() {
            for feed in [-1.0f32, 1.0] {
                let mut machine = Machine::new(RATE);
                let m = Blend::new(kind, feed, 1.0, 0.0, 1.0, 1.0, false, RATE);
                let (mut peak, mut v) = (0f32, still(kind, 0.5));
                for k in 0..60_000 {
                    let place = 0.5 + 0.5 * (k as f32 * 1e-3).sin();
                    if k % 16 == 0 {
                        v = still(kind, place);
                    }
                    peak = peak.max(machine.tick(kind, 0, 24, rng.both(), &v, &m, (1.0, 0.0)).abs());
                }
                assert!(peak.is_finite() && peak < 12.0, "{}: {peak}", KINDS[kind]);
            }
        }
    }
}
