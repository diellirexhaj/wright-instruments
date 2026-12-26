//! Wavetables: up to 64 waves in a row, each kept in ten versions with fewer and fewer overtones,
//! so that no note ever holds one that the sound card cannot play.

use crate::kit::frac;
use std::sync::{Arc, Mutex, PoisonError, Weak};
use wright_core::Shared;
use wright_dsp::Rng;
use wright_dsp::osc::sine;
use wright_dsp::realfft::RealFftPlanner;
use wright_dsp::realfft::num_complex::Complex32;
use wright_dsp::store::Pool;

pub const SIZE: usize = 2048;
pub const LEVELS: usize = 10;
/// Waves in a table that this program has made.
pub const FRAMES: usize = 64;
/// Samples of one wave in a table of the player.
pub const OWN_SIZE: usize = 1024;
const TONES: usize = SIZE / 2;

/// Whole numbers take half the memory. Each wave has its own scale, so what they leave out lies
/// 90 dB below it.
pub type Wave = [i16; SIZE + 1];

pub struct Table {
    /// None for the table of an oscillator that is off.
    pub frames: usize,
    data: Vec<Wave>,
    scale: Vec<f32>,
}

impl Table {
    /// Level 0 has 1024 overtones, each further one half as many. The number is what the values
    /// have to be multiplied with.
    #[inline]
    pub fn wave(&self, frame: usize, level: usize) -> (&Wave, f32) {
        let k = frame * LEVELS + level;
        (&self.data[k], self.scale[k])
    }

    /// One value of a wave.
    #[inline]
    pub fn at(&self, frame: usize, level: usize, place: usize) -> f32 {
        let (wave, scale) = self.wave(frame, level);
        wave[place] as f32 * scale
    }

    pub fn none() -> Self {
        Self { frames: 0, data: Vec::new(), scale: Vec::new() }
    }

    pub fn saw() -> Self {
        build(1, |_, s| harmonics(s, |h| 1.0 / h))
    }
}

/// How a table is made. The first number is the place in the wave or the number of the overtone,
/// the second one the place in the table, both from 0 to 1 (overtones from 1).
pub enum Make {
    Wave(fn(f32, f32) -> f32),
    Tones(fn(f32, f32) -> f32),
}
use Make::{Tones, Wave as Shape};

fn harmonics(s: &mut [Complex32], f: impl Fn(f32) -> f32) {
    for (h, c) in s.iter_mut().enumerate().skip(1) {
        *c = Complex32::new(0.0, -f(h as f32));
    }
}

/// Makes the versions of all waves from their spectra; `fill` writes 1025 numbers.
fn build(frames: usize, mut fill: impl FnMut(f32, &mut [Complex32])) -> Table {
    let mut plan = RealFftPlanner::<f32>::new();
    let back = plan.plan_fft_inverse(SIZE);
    let mut scratch = back.make_scratch_vec();
    let mut time = vec![0f32; SIZE];
    let mut spectrum = vec![Complex32::default(); TONES + 1];
    let mut work = spectrum.clone();
    let mut data: Vec<Wave> = Vec::with_capacity(frames * LEVELS);
    let mut scale = Vec::with_capacity(frames * LEVELS);
    for frame in 0..frames {
        spectrum.fill(Complex32::default());
        fill(if frames > 1 { frame as f32 / (frames - 1) as f32 } else { 0.0 }, &mut spectrum);
        spectrum[0] = Complex32::default();
        spectrum[TONES] = Complex32::default();
        let power: f32 = spectrum.iter().map(|c| c.norm_sqr()).sum();
        let mut gain = 0.0;
        for level in 0..LEVELS {
            let top = TONES >> level;
            for (h, (w, s)) in work.iter_mut().zip(&spectrum).enumerate() {
                // The last few fade out, or the wave would ring at its corners.
                let edge = ((top as f32 - h as f32) / (top as f32 * 0.15 + 0.5)).clamp(0.0, 1.0);
                *w = if h < top || h == 1 { *s * if level == LEVELS - 1 || h == 1 { 1.0 } else { edge } } else { Complex32::default() };
            }
            let _ = back.process_with_scratch(&mut work, &mut time, &mut scratch);
            if level == 0 {
                // Equal loudness for all waves, as long as the peaks are not too high.
                let peak = time.iter().fold(0f32, |m, x| m.max(x.abs()));
                gain = (0.56 / (0.5 * power).sqrt().max(1e-9)).min(1.5 / peak.max(1e-9));
            }
            let step = time.iter().fold(1e-9f32, |m, x| m.max((x * gain).abs())) / i16::MAX as f32;
            let mut wave = [0i16; SIZE + 1];
            for (w, t) in wave.iter_mut().zip(&time) {
                *w = (t * gain / step).round() as i16;
            }
            wave[SIZE] = wave[0];
            data.push(wave);
            scale.push(step);
        }
    }
    Table { frames, data, scale }
}

/// Fine steps in which a formula is read before the overtones above the limit are dropped.
const FINE: usize = 4 * SIZE;

fn from_waves(frames: usize, mut wave: impl FnMut(usize, &mut [f32])) -> Table {
    let mut plan = RealFftPlanner::<f32>::new();
    let fft = plan.plan_fft_forward(FINE);
    let (mut time, mut bins) = (fft.make_input_vec(), fft.make_output_vec());
    let mut frame = 0;
    build(frames, |_, spectrum| {
        wave(frame, &mut time);
        frame += 1;
        let _ = fft.process(&mut time, &mut bins);
        for (s, b) in spectrum.iter_mut().zip(&bins) {
            *s = if b.re.is_finite() && b.im.is_finite() { *b * (2.0 / FINE as f32) } else { Complex32::default() };
        }
    })
}

/// Makes a table of the program.
fn make(which: usize) -> Table {
    match MAKES[which.min(MAKES.len() - 1)] {
        Shape(f) => from_waves(FRAMES, |k, time| {
            let t = k as f32 / (FRAMES - 1) as f32;
            for (i, y) in time.iter_mut().enumerate() {
                *y = f(i as f32 / FINE as f32, t);
            }
        }),
        Tones(f) => build(FRAMES, |t, s| harmonics(s, |h| f(h, t))),
    }
}

/// Makes a table out of waves behind each other: `[size, waves, samples…]`.
fn own(raw: &[f32]) -> Option<Table> {
    let (size, frames) = (*raw.first()? as usize, *raw.get(1)? as usize);
    let data = raw.get(2..2 + size * frames).filter(|_| size >= 4 && frames >= 1)?;
    Some(from_waves(frames.min(FRAMES), |k, time| {
        let w = &data[k * size..(k + 1) * size];
        for (i, y) in time.iter_mut().enumerate() {
            let x = i as f32 * size as f32 / FINE as f32;
            let (j, f) = (x as usize, x.fract());
            *y = w[j] * (1.0 - f) + w[(j + 1) % size] * f;
        }
    }))
}

/// Makes waves out of a recording `[rate, left, right, …]`. Files that hold waves of 2048
/// samples behind each other are taken as they are, a very short one is a single wave, and from
/// everything else single turns are cut out all along the way, as many as fit into a table.
pub fn from_audio(raw: &[f32], size: usize) -> Option<Vec<f32>> {
    let mono: Vec<f32> = raw.get(1..)?.chunks_exact(2).map(|p| 0.5 * (p[0] + p[1])).collect();
    let n = mono.len();
    if n < 16 {
        return None;
    }
    // Start and length of every wave.
    let cuts: Vec<(f32, f32)> = if size > 0 || (n >= 2048 && n % 2048 == 0) {
        let size = if size > 0 { size.min(n) } else { 2048 };
        let all = n / size;
        let take = all.min(FRAMES);
        (0..take).map(|k| ((k * (all - 1) / (take - 1).max(1) * size) as f32, size as f32)).collect()
    } else if n <= 4096 {
        vec![(0.0, n as f32)]
    } else {
        (0..FRAMES)
            .map(|k| {
                let from = (n - 4096) * k / (FRAMES - 1);
                let part = &mono[from..from + 4096];
                let turn = period(part);
                // It begins where the wave goes up through the middle.
                let start = (1..2048).find(|i| part[i - 1] <= 0.0 && part[*i] > 0.0).unwrap_or(0);
                ((from + start) as f32, turn)
            })
            .collect()
    };
    let mut out = vec![OWN_SIZE as f32, cuts.len() as f32];
    for (from, len) in cuts {
        let at = out.len();
        for i in 0..OWN_SIZE {
            let x = from + len * i as f32 / OWN_SIZE as f32;
            let (j, f) = (x as usize, x.fract());
            let (a, b) = (mono[j.min(n - 1)], mono[(j + 1).min(n - 1)]);
            out.push(a + (b - a) * f);
        }
        tidy(&mut out[at..]);
    }
    Some(out)
}

/// Length of one turn in samples, from the similarity of a sound with itself.
fn period(x: &[f32]) -> f32 {
    let half = x.len() / 2;
    let like = |lag: usize| {
        let (mut a, mut b, mut c) = (0f32, 1e-9f32, 1e-9f32);
        for i in 0..half {
            a += x[i] * x[i + lag];
            b += x[i] * x[i];
            c += x[i + lag] * x[i + lag];
        }
        a / (b * c).sqrt()
    };
    let all: Vec<f32> = (0..half).map(|lag| if lag < 32 { -1.0 } else { like(lag) }).collect();
    let top = all.iter().copied().fold(-1.0, f32::max);
    // The first peak that is nearly as good as the best one, or it would be an octave too low.
    let lag = (33..half - 1).find(|k| all[*k] > 0.93 * top && all[*k] >= all[k - 1] && all[*k] >= all[k + 1]).unwrap_or(256);
    let (a, b, c) = (all[lag - 1], all[lag], all[lag + 1]);
    let bow = a - 2.0 * b + c;
    lag as f32 + if bow.abs() > 1e-9 { (0.5 * (a - c) / bow).clamp(-0.5, 0.5) } else { 0.0 }
}

/// Centres a wave, brings it to full height, and rounds it so that the project stays small.
pub fn tidy(wave: &mut [f32]) {
    let mean = wave.iter().sum::<f32>() / wave.len().max(1) as f32;
    let peak = wave.iter().fold(1e-6f32, |m, x| m.max((x - mean).abs()));
    for x in wave {
        *x = ((*x - mean) / peak * 1e4).round() / 1e4;
    }
}

/// Waves of a finished table in the form of an own one, to go on working with them.
pub fn to_own(t: &Table, waves: usize) -> Vec<f32> {
    let waves = waves.clamp(1, t.frames.max(1));
    let mut out = vec![OWN_SIZE as f32, waves as f32];
    for k in 0..waves {
        let frame = k * (t.frames - 1) / (waves - 1).max(1);
        let at = out.len();
        out.extend((0..OWN_SIZE).map(|i| t.at(frame, 0, i * SIZE / OWN_SIZE)));
        tidy(&mut out[at..]);
    }
    out
}

/// Strength (0 to 1) and phase of the first overtones of a wave.
pub fn overtones(wave: &[f32], n: usize) -> Vec<(f32, f32)> {
    let mut plan = RealFftPlanner::<f32>::new();
    let fft = plan.plan_fft_forward(wave.len());
    let (mut x, mut bins) = (wave.to_vec(), fft.make_output_vec());
    let _ = fft.process(&mut x, &mut bins);
    (1..=n).map(|h| bins.get(h).map_or((0.0, 0.0), |c| (c.norm() * 2.0 / wave.len() as f32, c.arg()))).collect()
}

/// Changes the strength of one overtone and leaves everything else alone.
pub fn set_overtone(wave: &mut [f32], h: usize, strength: f32) {
    let (old, phase) = overtones(wave, h)[h - 1];
    let phase = if old < 1e-4 { -std::f32::consts::FRAC_PI_2 } else { phase };
    let n = wave.len() as f32;
    for (i, x) in wave.iter_mut().enumerate() {
        let turn = std::f32::consts::TAU * ((i * h) as f32 / n).fract();
        *x += (strength - old) * (turn + phase).cos();
    }
}

/// Name of the table in the project that belongs to oscillator `k`.
pub const OWN: [&str; 3] = ["wave 1", "wave 2", "wave 3"];

static CACHE: Mutex<Vec<(u64, Weak<Table>)>> = Mutex::new(Vec::new());

/// The number for an oscillator that is off and needs no table.
pub const OFF: f32 = -1.0;

/// The table with this number (0 is the player's own one of oscillator `k`). Several windows and
/// several oscillators share one copy.
pub fn get(which: f32, k: usize, shared: &Shared) -> Arc<Table> {
    if which <= OFF {
        static NONE: Pool<(), Table> = Pool::new();
        return NONE.get((), Table::none);
    }
    let which = which as usize;
    let raw = if which == 0 { shared.array(OWN[k]).unwrap_or_default() } else { Vec::new() };
    let key = if which > 0 {
        which as u64
    } else {
        raw.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ x.to_bits() as u64).wrapping_mul(0x0100_0000_01b3)) | 1 << 63
    };
    let find = || {
        let mut all = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|c| c.1.strong_count() > 0);
        all.iter().find(|c| c.0 == key).and_then(|c| c.1.upgrade())
    };
    if let Some(t) = find() {
        return t;
    }
    let t = Arc::new(if which > 0 { make(which - 1) } else { own(&raw).unwrap_or_else(Table::saw) });
    CACHE.lock().unwrap_or_else(PoisonError::into_inner).push((key, Arc::downgrade(&t)));
    t
}

/// What the oscillators read before anything else is there.
pub fn first() -> Arc<Table> {
    static SAW: Pool<(), Table> = Pool::new();
    SAW.get((), Table::saw)
}

/// Place of a table by its name.
pub fn number(name: &str) -> f32 {
    NAMES.iter().position(|n| *n == name).unwrap_or_else(|| panic!("there is no table {name:?}")) as f32
}

// ---- the parts of the formulas ----

fn s(x: f32) -> f32 {
    sine(x)
}
fn saw(x: f32) -> f32 {
    1.0 - 2.0 * frac(x)
}
fn sq(x: f32) -> f32 {
    if frac(x) < 0.5 { 1.0 } else { -1.0 }
}
fn tri(x: f32) -> f32 {
    1.0 - 4.0 * (frac(x + 0.25) - 0.5).abs()
}
fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
/// Goes through several values in turn.
fn way<const N: usize>(t: f32, v: [f32; N]) -> f32 {
    let x = t.clamp(0.0, 1.0) * (N - 1) as f32;
    let i = (x as usize).min(N - 2);
    mix(v[i], v[i + 1], x - i as f32)
}
fn bump(x: f32, mid: f32, width: f32) -> f32 {
    (-((x - mid) / width).powi(2)).exp()
}
/// Always the same chance for the same numbers, 0 to 1.
fn chance(a: f32, b: f32) -> f32 {
    let mut r = Rng::new((a as i32 as u32).wrapping_mul(7919).wrapping_add((b as i32 as u32).wrapping_mul(104_729)).wrapping_add(17));
    r.bits();
    r.unit()
}
fn odd(h: f32) -> f32 {
    h % 2.0
}
/// Formants in Hz for a note of 110 Hz, with a natural fall above.
fn mouth(h: f32, f: [f32; 3], a: [f32; 3], width: f32) -> f32 {
    let hz = h * 110.0;
    (0..3).map(|k| a[k] * bump(hz, f[k], width * (60.0 + 0.09 * f[k]))).sum::<f32>() + 0.02 / h
}
fn bent(x: f32, knee: f32) -> f32 {
    if x < knee { 0.5 * x / knee } else { 0.5 + 0.5 * (x - knee) / (1.0 - knee) }
}
/// A pole and its resonance on the overtones of a saw.
fn swept(h: f32, top: f32, peak: f32, steep: f32) -> f32 {
    1.0 / (1.0 + (h / top).powf(steep)) + peak * bump(h / top, 1.0, 0.16)
}
/// Partials that a table can only hold on whole numbers.
fn near(h: f32, list: &[(f32, f32)], t: f32) -> f32 {
    list.iter().map(|(n, a)| if (n.round() - h).abs() < 0.5 { a * (1.0 - t).powf((n - list[0].0).max(0.0) / 14.0) } else { 0.0 }).sum()
}

macro_rules! tables {
    ($( $group:literal { $( $name:literal = $make:ident($f:expr) ),* $(,)? } )*) => {
        pub const NAMES: &[&str] = &["Own table", $( $( $name ),* ),*];
        const MAKES: &[Make] = &[ $( $( $make($f) ),* ),* ];
        /// Name of each group and how many tables it has.
        pub const GROUPS: &[(&str, usize)] = &[ $( ($group, [$($name),*].len()) ),* ];
    };
}

#[rustfmt::skip]
tables! {
    "Basic shapes" {
        "Basic shapes" = Shape(|x, t| way(t, [s(x), tri(x), saw(x), sq(x), if x < 0.12 { 1.0 } else { -0.14 }])),
        "Sine to saw" = Tones(|h, t| if h < 1.5 { 1.0 } else { t.powf(0.35 + 0.9 / h) / h }),
        "Saw to square" = Shape(|x, t| 0.5 * (saw(x) - saw(x + 0.5) * t) + 0.5 * saw(x) * (1.0 - t)),
        "Sine to square" = Tones(|h, t| if odd(h) < 0.5 { 0.0 } else if h < 1.5 { 1.0 } else { t.powf(0.35 + 0.9 / h) / h }),
        "Triangle to pulse" = Shape(|x, t| { let w = 0.5 - 0.42 * t; mix(tri(x), if x < w { 1.0 } else { -w / (1.0 - w) }, t) }),
        "Round square" = Shape(|x, t| { let k = 1.0 + 24.0 * t * t; (k * s(x)).tanh() / k.tanh() }),
        "Dull to bright" = Tones(|h, t| h.powf(-3.2 + 2.6 * t)),
        "Saw and octave" = Shape(|x, t| saw(x) + t * saw(2.0 * x)),
        "Two saws" = Shape(|x, t| saw(x) + saw(x + 0.5 * t)),
        "Three saws" = Shape(|x, t| saw(x) + saw(x + 0.33 * t) + saw(x + 0.71 * t)),
        "Parabola" = Shape(|x, t| { let a = 1.0 - 8.0 * (frac(x + 0.5) - 0.5).powi(2); let b = 4.0 * (frac(2.0 * x) - 0.5).powi(2) * if x < 0.5 { 1.0 } else { -1.0 }; mix(a, b, t) }),
        "Trapeze" = Shape(|x, t| (tri(x) * (1.0 + 9.0 * t * t)).clamp(-1.0, 1.0)),
    }
    "Pulse and sync" {
        "Pulse width" = Shape(|x, t| { let w = 0.5 - 0.48 * t; if x < w { 1.0 } else { -w / (1.0 - w) } }),
        "Two pulses" = Shape(|x, t| { let d = 0.06 + 0.44 * t; (if x < 0.06 { 1.0 } else { 0.0 }) + if (d..d + 0.06).contains(&x) { 1.0 } else { 0.0 } }),
        "Pulse train" = Shape(|x, t| { let n = 1.0 + (t * 15.0).round(); if frac(x * n) < 0.5 { 1.0 - 0.8 * x } else { -1.0 + 0.8 * x } }),
        "Sync saw" = Shape(|x, t| saw(x * (1.0 + 7.0 * t))),
        "Sync sine" = Shape(|x, t| s(x * (1.0 + 7.0 * t))),
        "Sync square" = Shape(|x, t| sq(x * (1.0 + 7.0 * t))),
        "Sync triangle" = Shape(|x, t| tri(x * (1.0 + 9.0 * t))),
        "Soft sync" = Shape(|x, t| s(x * (1.0 + 11.0 * t)) * (1.0 - x)),
        "Sync voice" = Shape(|x, t| s(x * (3.0 + 5.0 * t)) * (1.0 - x) + 0.6 * s(x * (9.0 + 13.0 * t)) * (1.0 - x).powi(2)),
        "Spike" = Shape(|x, t| bump(x, 0.5, 0.25 * 0.02f32.powf(t))),
        "Spike and echo" = Shape(|x, t| bump(x, 0.2, 0.02) - 0.8 * bump(x, 0.22 + 0.6 * t, 0.02) + 0.5 * bump(x, 0.24 + 0.72 * t, 0.012)),
        "Click and tone" = Shape(|x, t| s(x) * (1.0 - t) + s(x * 12.0) * (-x * mix(4.0, 26.0, t)).exp()),
    }
    "Bent" {
        "FM 1 to 1" = Shape(|x, t| s(x + 1.3 * t * s(x))),
        "FM 1 to 2" = Shape(|x, t| s(x + 1.1 * t * s(2.0 * x))),
        "FM 1 to 3" = Shape(|x, t| s(x + 0.9 * t * s(3.0 * x))),
        "FM 1 to 5" = Shape(|x, t| s(x + 0.6 * t * s(5.0 * x))),
        "FM 2 to 1" = Shape(|x, t| s(2.0 * x + 1.2 * t * s(x))),
        "FM 3 to 2" = Shape(|x, t| s(3.0 * x + 1.1 * t * s(2.0 * x))),
        "FM 1 to 9" = Shape(|x, t| s(x + 0.35 * t * s(9.0 * x))),
        "FM in a row" = Shape(|x, t| s(x + 0.6 * t * s(2.0 * x + 0.7 * t * s(3.0 * x)))),
        "FM side by side" = Shape(|x, t| s(x + 0.5 * t * s(3.0 * x) + 0.4 * t * s(7.0 * x))),
        "FM of itself" = Shape(|x, t| { let mut y = 0.0; for _ in 0..12 { y = 0.5 * (y + s(x + 0.21 * t * y)); } y }),
        "FM by a saw" = Shape(|x, t| s(x - 1.4 * t * saw(x))),
        "Bent saw" = Shape(|x, t| -s(bent(x, 0.5 - 0.47 * t) + 0.25)),
        "Bent square" = Shape(|x, t| { let k = 0.5 - 0.46 * t; let y = if x < 0.5 { 0.5 * (x / k.max(0.02)).min(1.0) } else { 0.5 + 0.5 * ((x - 0.5) / k.max(0.02)).min(1.0) }; -s(y + 0.25) }),
        "Bent pulse" = Shape(|x, t| -s((x / (1.0 - 0.94 * t)).min(1.0) + 0.25)),
        "Ringing saw" = Shape(|x, t| (1.0 - x) * (1.0 - s(x * (1.0 + 15.0 * t) + 0.25)) - 0.5),
        "Ringing triangle" = Shape(|x, t| (1.0 - (2.0 * x - 1.0).abs()) * (1.0 - s(x * (1.0 + 15.0 * t) + 0.25)) - 0.5),
        "Ringing square" = Shape(|x, t| (2.0 - 2.0 * x).min(1.0) * (1.0 - s(x * (1.0 + 15.0 * t) + 0.25)) - 0.7),
        "Folded sine" = Shape(|x, t| s(0.25 * s(x) * (1.0 + 9.0 * t))),
        "Folded triangle" = Shape(|x, t| tri(0.25 * tri(x) * (1.0 + 7.0 * t))),
        "Folded off centre" = Shape(|x, t| s(0.25 * (s(x) + 0.6 * t) * (1.0 + 7.0 * t))),
        "Climbing powers" = Shape(|x, t| { let n = 1.0 + 15.0 * t; (n * s(x).clamp(-1.0, 1.0).acos()).cos() * (1.0 - 0.3 * t) }),
    }
    "Voices" {
        "Vowels" = Tones(|h, t| mouth(h, [way(t, [730.0, 530.0, 290.0, 500.0, 320.0]), way(t, [1090.0, 1840.0, 2290.0, 870.0, 800.0]), way(t, [2440.0, 2480.0, 3010.0, 2410.0, 2240.0])], [1.0, way(t, [0.6, 0.45, 0.35, 0.45, 0.25]), 0.25], 1.0)),
        "Choir" = Tones(|h, t| mouth(h, [way(t, [600.0, 400.0, 600.0]), way(t, [1000.0, 1700.0, 900.0]), 2700.0], [1.0, 0.45, 0.35], 2.0) * (0.6 + 0.4 * chance(h, 3.0))),
        "Child" = Tones(|h, t| mouth(h, [way(t, [1000.0, 700.0, 400.0]), way(t, [1500.0, 2600.0, 3200.0]), 3900.0], [1.0, 0.6, 0.35], 1.1)),
        "Throat" = Tones(|h, t| mouth(h, [350.0, way(t, [700.0, 1200.0, 2400.0]), 3000.0], [0.8, 1.0, 0.2], 0.6)),
        "Overtone singer" = Tones(|h, t| 0.35 / h + bump(h, 4.0 + 12.0 * t, 0.7) + 0.05 * bump(h, 28.0, 4.0)),
        "Nasal" = Tones(|h, t| mouth(h, [280.0, 1000.0 + 900.0 * t, 2600.0], [0.7, 1.0, 0.7], 0.7) * if (h - 6.0).abs() < 1.5 { 0.2 } else { 1.0 }),
        "Talking saw" = Tones(|h, t| (0.25 + 2.5 * bump(h * 110.0, way(t, [700.0, 300.0, 500.0, 300.0]), 130.0) + 2.0 * bump(h * 110.0, way(t, [1100.0, 2200.0, 1500.0, 800.0]), 200.0)) / h.sqrt() * swept(h, 40.0, 0.0, 3.0)),
        "Talking pulse" = Tones(|h, t| (h * 0.09 * std::f32::consts::PI).sin().abs() / h * (0.2 + 4.0 * bump(h * 110.0, way(t, [300.0, 800.0, 400.0]), 140.0) + 4.0 * bump(h * 110.0, way(t, [2300.0, 1200.0, 900.0]), 230.0))),
        "Whisper" = Tones(|h, t| mouth(h, [way(t, [700.0, 350.0, 500.0]), way(t, [1200.0, 2100.0, 900.0]), 2800.0], [0.7, 0.9, 0.8], 2.6) * (chance(h, 9.0) - 0.4)),
        "Alien" = Shape(|x, t| s(x + 0.3 * s(x * way(t, [3.0, 7.0, 4.0, 9.0]).round())) * (0.55 + 0.45 * s(x * way(t, [8.0, 14.0, 11.0, 20.0]).round()))),
    }
    "Bells and metal" {
        "Bell" = Tones(|h, t| near(h, &[(4.0, 0.6), (8.0, 1.0), (10.0, 0.7), (12.0, 0.6), (16.0, 0.8), (21.0, 0.4), (24.0, 0.35), (33.0, 0.25), (43.0, 0.18), (54.0, 0.1)], t)),
        "Glass" = Tones(|h, t| near(h, &[(3.0, 1.0), (7.0, 0.6), (13.0, 0.5), (21.0, 0.35), (31.0, 0.25), (43.0, 0.2), (57.0, 0.12)], t)),
        "Gong" = Tones(|h, t| if h > 70.0 { 0.0 } else { chance(h, 21.0).powi(4) * bump(h.ln(), 0.7 + 2.6 * t, 1.2) + bump(h, 2.0, 0.4) }),
        "Tines" = Tones(|h, t| near(h, &[(1.0, 1.0), (6.0, 0.5), (17.0, 0.35), (34.0, 0.2), (55.0, 0.1)], t) + 0.1 * bump(h, 2.0, 0.4)),
        "Bowl" = Tones(|h, t| near(h, &[(2.0, 1.0), (5.0, 0.7), (10.0, 0.5), (16.0, 0.4), (24.0, 0.3), (33.0, 0.2)], 0.5 * t) * (0.6 + 0.4 * s(0.13 * h + t))),
        "Plate" = Tones(|h, t| if h > 120.0 { 0.0 } else { (chance(h, 5.0) > mix(0.55, 0.9, t)) as u8 as f32 * h.powf(-0.5) }),
        "Chimes" = Tones(|h, t| near(h, &[(4.0, 0.5), (9.0, 1.0), (16.0, 0.9), (25.0, 0.8), (36.0, 0.5), (49.0, 0.35), (64.0, 0.2)], t)),
        "Struck bar" = Tones(|h, t| near(h, &[(1.0, 1.0), (4.0, 0.6 ), (10.0, 0.45), (18.0, 0.3), (29.0, 0.2)], t)),
        "Rust" = Shape(|x, t| s(x + 0.5 * s(7.0 * x) * t) * s(11.0 * x + 0.3 * s(5.0 * x)) + 0.5 * s(x)),
    }
    "Natural" {
        "Brass" = Tones(|h, t| h.powf(-0.4) / (1.0 + (h / (1.6 + 17.0 * t * t)).powi(2))),
        "Reed" = Tones(|h, t| (if odd(h) > 0.5 { 1.0 } else { 0.35 + 0.5 * t }) * (0.2 / h + bump(h, 5.0 + 5.0 * t, 3.5) * 0.7)),
        "Clarinet" = Tones(|h, t| (if odd(h) > 0.5 { 1.0 } else { 0.04 + 0.03 * h.min(9.0) * t }) * h.powf(-1.7 + 0.8 * t)),
        "Flute" = Tones(|h, t| [1.0, 0.35, 0.12, 0.05, 0.02].get(h as usize - 1).copied().unwrap_or(0.0) * if h > 1.5 { 0.3 + 2.0 * t } else { 1.0 }),
        "Bowed" = Tones(|h, t| (h * std::f32::consts::PI * (0.09 + 0.12 * t)).sin().abs() / h * (0.6 + 0.8 * bump(h * 196.0, 480.0, 160.0) + 0.9 * bump(h * 196.0, 2600.0, 800.0))),
        "Plucked" = Tones(|h, t| (h * std::f32::consts::PI * (0.5 - 0.46 * t)).sin().abs() * h.powf(-1.2)),
        "Strings" = Tones(|h, t| h.powf(-1.0) * (0.35 + 0.65 * chance(h, 1.0 + (t * 6.0).floor())) * swept(h, 12.0 + 40.0 * t, 0.0, 2.0)),
        "Harmonica" = Tones(|h, t| h.powf(-0.5) * (0.35 + 0.65 * odd(h)) * bump(h, 2.0 + 5.0 * t, 7.0)),
        "Bagpipe" = Tones(|h, t| bump(h, 3.0 + 3.0 * t, 1.6) + 0.6 * bump(h, 9.0 + 4.0 * t, 2.5) + 0.25 * bump(h, 17.0, 4.0) + 0.15 / h),
        "Struck string" = Tones(|h, t| (h * std::f32::consts::PI / 7.6).sin().abs() * h.powf(-0.7) * (-h * (0.45 - 0.4 * t)).exp()),
        "Drawbars" = Tones(|h, t| { let k = [1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 10.0, 12.0, 16.0].iter().position(|n| *n == h); k.map_or(0.0, |k| way(t, [[1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0][k], [1.0, 1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0][k], [0.8, 0.8, 0.6, 0.6, 0.5, 0.6, 0.0, 0.0, 0.0][k], [1.0, 0.2, 0.0, 0.0, 0.0, 0.3, 0.5, 0.8, 1.0][k], [1.0; 9][k]])) }),
        "Church organ" = Tones(|h, t| { let two = h.log2(); let on = (two - two.round()).abs() < 1e-3; let mixture = (h % 3.0 == 0.0 && (h / 3.0).log2().fract() == 0.0) as u8 as f32; (on as u8 as f32) * (0.9f32).powf(two) + mixture * t * 0.7 }),
        "Octaves" = Tones(|h, t| { let two = h.log2(); if two.fract() == 0.0 { bump(two, t * 6.0, 1.6) } else { 0.0 } }),
        "Fifths" = Tones(|h, t| { let a = h.log2(); let b = (h / 3.0).log2(); if a.fract() == 0.0 { 0.8f32.powf(a) * (1.0 - 0.5 * t) } else if b.fract() == 0.0 && b >= 0.0 { t * 0.8f32.powf(b) } else { 0.0 } }),
        "Primes" = Tones(|h, t| { let n = h as u32; let prime = n < 90 && (n == 1 || (2..n).take_while(|d| d * d <= n).all(|d| n % d != 0)); if prime { h.powf(-1.3 + 1.0 * t) } else { 0.0 } }),
    }
    "Digital" {
        "Fewer bits" = Shape(|x, t| { let n = 24.0 * 0.05f32.powf(t); (s(x) * n).round() / n }),
        "Fewer steps" = Shape(|x, t| { let n = (64.0 * 0.05f32.powf(t)).round().max(3.0); s((x * n).floor() / n) }),
        "Stepped saw" = Shape(|x, t| { let n = (32.0 * 0.07f32.powf(t)).round().max(2.0); 1.0 - 2.0 * (x * n).floor() / (n - 1.0) }),
        "Crossed bits" = Shape(|x, t| (((x * 64.0) as u32 ^ (t * 63.0) as u32) as f32) / 31.5 - 1.0),
        "Gated bits" = Shape(|x, t| (((x * 64.0) as u32 & (63 - (t * 62.0) as u32)) as f32) / 31.5 - 1.0),
        "Bytes" = Shape(|x, t| { let i = (x * 256.0) as u32; let k = 1 + (t * 15.0) as u32; ((i * (i >> 4 | k)) & 255) as f32 / 127.5 - 1.0 }),
        "Old console" = Shape(|x, t| { let i = (x * 32.0) as usize; let a = [8, 10, 12, 14, 15, 15, 14, 12, 10, 8, 5, 3, 1, 0, 0, 1, 3, 5, 8, 11, 13, 14, 13, 11, 8, 5, 2, 1, 2, 5, 7, 8][i]; let b = [15, 15, 15, 0, 0, 15, 15, 0, 0, 0, 15, 0, 15, 15, 0, 0, 15, 0, 0, 0, 15, 15, 0, 15, 0, 0, 15, 0, 0, 0, 0, 0][i]; mix(a as f32, b as f32, t).round() / 7.5 - 1.0 }),
        "Square family" = Shape(|x, t| { let n = 1 + (t * 30.0) as u32; let i = (x * 32.0) as u32; if (i & (n ^ (n >> 1))).count_ones() % 2 == 0 { 1.0 } else { -1.0 } }),
        "Fractal" = Shape(|x, t| (0..7).map(|k| s(x * 2f32.powi(k)) * (0.35 + 0.6 * t).powi(k)).sum::<f32>()),
        "Coastline" = Shape(|x, t| (0..7).map(|k| tri(x * 3f32.powi(k)) * (0.25 + 0.5 * t).powi(k)).sum::<f32>()),
        "Chirp" = Shape(|x, t| s(x.powf(1.0 + 2.0 * t) * (1.0 + (14.0 * t).round())) * (1.0 - x.powi(8))),
        "Data" = Shape(|x, t| { let n = 16.0; chance((x * n).floor(), 40.0 + (t * 12.0).floor()).round() * 2.0 - 1.0 }),
        "Doubling map" = Shape(|x, t| { let r = 3.2 + 0.79 * t; let mut y = 0.2 + 0.6 * x; for _ in 0..5 { y = r * y * (1.0 - y); } 2.0 * y - 1.0 }),
        "Modem" = Shape(|x, t| s((if frac(x * 4.0) < 0.5 { 8.0 } else { 8.0 + (12.0 * t).round() }) * x) * if x < 0.75 { 1.0 } else { 0.4 }),
    }
    "Growls" {
        "Growl" = Tones(|h, t| h.powf(-0.6) * (0.15 + 1.6 * bump(h, 2.0 + 16.0 * t, 2.0 + 2.0 * t) + 1.1 * bump(h, 30.0 - 18.0 * t, 4.0))),
        "Snarl" = Shape(|x, t| { let y = saw(x) + 0.8 * s(x * (3.0 + 12.0 * t)); (1.0 + 5.0 * t) * y / (1.0 + (1.0 + 5.0 * t) * y.abs()) }),
        "Bite" = Shape(|x, t| s(0.25 * (1.0 + 6.0 * t) * (saw(x) + s(x * 2.0 + 0.6 * t * s(5.0 * x))))),
        "Yawn" = Tones(|h, t| (1.0 / h) * (0.12 + 3.0 * bump(h.ln(), way(t, [0.6, 2.9, 1.2, 3.4]), 0.28) + 2.0 * bump(h.ln(), way(t, [2.6, 3.3, 2.2, 1.5]), 0.2))),
        "Robot" = Shape(|x, t| s(x * 2.0 + 0.8 * t * sq(x * 3.0)) * (0.6 + 0.4 * sq(x * (1.0 + (7.0 * t).round())))),
        "Chainsaw" = Shape(|x, t| (0..5).map(|k| saw(x * (1 + k) as f32 + t * 0.37 * k as f32) * 0.8f32.powi(k)).sum::<f32>()),
        "Grinder" = Shape(|x, t| { let y = s(x + 0.45 * t * s(4.0 * x + 0.35 * t * s(3.0 * x))) * (2.0 + 6.0 * t); (y - 2.0 * (0.5 * y + 0.5).floor()) * 0.9 }),
        "Monster" = Tones(|h, t| (0.4 + 0.6 * s(h * (0.05 + 0.21 * t)).abs()) * h.powf(-0.8) * (0.3 + 1.3 * bump(h, 6.0 + 10.0 * s(0.5 * t), 3.0)) * swept(h, 60.0, 0.0, 4.0)),
        "Yell" = Tones(|h, t| (0.1 + 2.0 * bump(h, 7.0 + 9.0 * t, 2.2) + 1.5 * bump(h, 22.0 + 10.0 * t, 4.0) + bump(h, 44.0, 7.0)) * h.powf(-0.35)),
        "Laser" = Shape(|x, t| s(x + (0.4 + 3.0 * t) * (-x * 9.0).exp() * 2.0) * (1.0 - 0.6 * x)),
        "Engine" = Shape(|x, t| s(x) + (0..4).map(|k| bump(x, 0.12 + 0.25 * k as f32 + 0.05 * t * k as f32, 0.02 + 0.03 * (1.0 - t))).sum::<f32>() * 1.5),
    }
    "Swept" {
        "Low-pass saw" = Tones(|h, t| swept(h, 1.5 * 170f32.powf(t), 1.4, 4.0) / h.powf(0.9)),
        "Low-pass square" = Tones(|h, t| odd(h) * swept(h, 1.5 * 170f32.powf(t), 1.6, 4.0) / h.powf(0.9)),
        "High-pass saw" = Tones(|h, t| (1.0 - 1.0 / (1.0 + (h / (0.7 * 60f32.powf(t))).powi(3))) / h.powf(0.8)),
        "Band of a saw" = Tones(|h, t| bump(h.ln(), 4.4 * t, 0.7) * h.powf(-0.3)),
        "Comb saw" = Tones(|h, t| (0.5 + 0.5 * s(h * (0.02 + 0.46 * t))) / h),
        "Phaser saw" = Tones(|h, t| { let x = h.ln() * 1.1 - 4.0 * t; (0.12 + s(x).abs()) / h.powf(0.85) }),
        "Notch saw" = Tones(|h, t| (1.0 - 0.97 * bump(h.ln(), 0.3 + 4.0 * t, 0.5)) / h.powf(0.8)),
        "Odd and even" = Tones(|h, t| if h < 1.5 { 1.0 } else if odd(h) > 0.5 { (1.0 - t) / h.powf(0.7) } else { t / h.powf(0.7) }),
        "Walking peak" = Tones(|h, t| 0.25 / h + bump(h, 1.0 + 40.0 * t * t, 1.0 + 2.0 * t)),
        "Two peaks cross" = Tones(|h, t| 0.2 / h + bump(h, 2.0 + 30.0 * t, 1.6) + bump(h, 32.0 - 30.0 * t, 1.6)),
        "Every nth" = Tones(|h, t| { let n = 1.0 + (7.0 * t).round(); if h < 1.5 || h % n == 0.0 { 1.0 / h.powf(0.8) } else { 0.0 } }),
        "Thin to thick" = Tones(|h, t| if h > 2.0 + 90.0 * t * t { 0.0 } else { h.powf(-0.5) }),
    }
    "Chance" {
        "Random tones" = Tones(|h, t| { let k = t * 7.0; let i = k.floor(); mix(chance(h, 50.0 + i), chance(h, 51.0 + i), k - i).powi(2) * h.powf(-0.7) * swept(h, 50.0, 0.0, 3.0) }),
        "Random walk" = Shape(|x, t| { let k = x * 24.0; let i = k.floor(); let e = 70.0 + (t * 5.0).floor(); let f = k - i; let f = f * f * (3.0 - 2.0 * f); mix(chance(i, e), chance((i + 1.0) % 24.0, e), f) * 2.0 - 1.0 }),
        "Noise in a loop" = Tones(|h, t| (chance(h, 80.0) - 0.5) * h.powf(-1.0 + t) * swept(h, 400.0, 0.0, 3.0)),
        "Dust" = Shape(|x, t| { let n = 48.0; let i = (x * n).floor(); if chance(i, 90.0) > 0.86 - 0.42 * t { chance(i, 91.0) * 2.0 - 1.0 } else { 0.0 } }),
        "Scattered" = Tones(|h, t| if h > 100.0 { 0.0 } else if chance(h, 95.0) > 0.35 + 0.6 * t { h.powf(-0.4) } else { 0.02 / h }),
        "Storm" = Shape(|x, t| s(x) * (1.0 - t) + s(x + 0.8 * t * (chance((x * 40.0).floor(), 99.0) - 0.5))),
        "Crystal" = Tones(|h, t| if h % 4.0 == 1.0 && h < 220.0 { chance(h, 77.0 + (t * 3.0).floor()) * h.powf(-0.45) } else { 0.0 }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recordings_become_waves() {
        // A hum of 137 Hz with an overtone, louder and louder.
        let rate = 44_100.0f32;
        let turn = |i: usize, h: f32| (std::f32::consts::TAU * (137.0 * h * i as f32 / rate).fract()).sin();
        let mut raw = vec![rate];
        raw.extend((0..60_000).flat_map(|i| {
            let x = (0.2 + i as f32 / 1e5) * (turn(i, 1.0) + 0.5 * turn(i, 2.0));
            [x, x]
        }));
        let own = from_audio(&raw, 0).unwrap();
        assert_eq!((own[0], own[1], own.len()), (OWN_SIZE as f32, FRAMES as f32, 2 + FRAMES * OWN_SIZE));
        for k in [0, 30, 63] {
            let o = overtones(&own[2 + k * OWN_SIZE..2 + (k + 1) * OWN_SIZE], 4);
            assert!((o[1].0 / o[0].0 - 0.5).abs() < 0.06 && o[2].0 < 0.06 * o[0].0, "{k}: {o:?}");
        }
        // Two waves of 2048 samples: a sine and its octave.
        let mut raw = vec![rate];
        raw.extend((0..4096).flat_map(|i| {
            let h = if i < 2048 { 1.0 } else { 2.0 };
            let x = (std::f32::consts::TAU * h * i as f32 / 2048.0).sin();
            [x, x]
        }));
        let own = from_audio(&raw, 0).unwrap();
        assert_eq!(own[1], 2.0);
        assert!(overtones(&own[2..2 + OWN_SIZE], 2)[0].0 > 0.98 && overtones(&own[2 + OWN_SIZE..], 2)[1].0 > 0.98);
        assert!(super::own(&own).is_some() && super::own(&[1024.0, 3.0, 0.0]).is_none() && from_audio(&[rate, 0.0], 0).is_none());
        let mut w = own[2..2 + OWN_SIZE].to_vec();
        set_overtone(&mut w, 5, 0.3);
        assert!((overtones(&w, 5)[4].0 - 0.3).abs() < 1e-3 && (overtones(&w, 5)[0].0 - 1.0).abs() < 1e-2);
    }

    #[test]
    fn every_table_is_clean() {
        assert!(MAKES.len() >= 80 && MAKES.len() + 1 == NAMES.len(), "{}", MAKES.len());
        for (k, name) in NAMES.iter().enumerate() {
            assert!(NAMES[..k].iter().all(|n| n != name), "{name} is there twice");
        }
        let fft = RealFftPlanner::<f32>::new().plan_fft_forward(SIZE);
        let mut faults = Vec::new();
        for (k, name) in NAMES.iter().enumerate().skip(1) {
            let t = make(k - 1);
            assert_eq!(t.frames, FRAMES);
            let floats = |frame, level| (0..=SIZE).map(|j| t.at(frame, level, j)).collect::<Vec<_>>();
            let first = floats(0, 0);
            let mut change = 0f32;
            for frame in 0..FRAMES {
                let w = floats(frame, 0);
                let peak = w.iter().fold(0f32, |m, x| m.max(x.abs()));
                let power = (w.iter().map(|x| x * x).sum::<f32>() / SIZE as f32).sqrt();
                if !(peak.is_finite() && (0.3..=1.6).contains(&peak) && power > 0.05) {
                    faults.push(format!("{name} {frame}: peak {peak}, power {power}"));
                }
                if w.iter().sum::<f32>().abs() / SIZE as f32 >= 1e-3 {
                    faults.push(format!("{name} {frame} is off centre"));
                }
                change = change.max(w.iter().zip(&first).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max));
                if frame % 21 == 0 {
                    // Level 4 must have nothing above its 64 overtones.
                    let mut x = floats(frame, 4)[..SIZE].to_vec();
                    let mut bins = fft.make_output_vec();
                    fft.process(&mut x, &mut bins).unwrap();
                    let above = bins[65..].iter().map(|c| c.norm()).fold(0f32, f32::max) / SIZE as f32;
                    if above >= 1e-5 {
                        faults.push(format!("{name} {frame} has too many overtones: {above}"));
                    }
                }
            }
            if change <= 0.1 {
                faults.push(format!("{name} stands still: {change}"));
            }
        }
        assert!(faults.is_empty(), "\n{}", faults.join("\n"));
    }
}
