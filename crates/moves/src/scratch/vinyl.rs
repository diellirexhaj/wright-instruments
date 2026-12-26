//! The records: syllables, stabs, horns, drums and noise, all calculated, pressed as 16 bit with
//! three smaller copies for a fast hand. Instances with the same record share it.

use crate::kit::dice;
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex, PoisonError, Weak};
use wright_core::Shared;
use wright_dsp::osc::{Phase, pulse, saw, sine};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, hz, soft};

pub const RECORDS: &[&str] = &[
    "Ahh",
    "Fresh",
    "Hey",
    "Yeah",
    "Oh",
    "Wow",
    "Check",
    "Go",
    "Robot",
    "Crowd",
    "Brass stab",
    "Orchestra hit",
    "Air horn",
    "Siren",
    "Laser",
    "Organ chord",
    "Piano chord",
    "Strings",
    "Wah chord",
    "Bass note",
    "Kick and snare",
    "Drum break",
    "Snare roll",
    "Cymbal",
    "Tone",
    "Two tones",
    "Noise",
    "Metal",
    "Whale",
    "Your own sound",
];
pub const OWN: usize = RECORDS.len() - 1;
/// Samples in a second of a record.
pub const RATE: f32 = 40_000.0;
/// Seconds of an own sound.
pub const LONGEST: f32 = 3.0;
const LEVELS: usize = 4;
/// Where the window finds the shape of the record, as so many levels.
pub const SHAPE: usize = 256;
pub const SHAPES: usize = 160;

pub struct Vinyl {
    levels: [Vec<i16>; LEVELS],
}

impl Vinyl {
    pub fn seconds(&self) -> f32 {
        self.levels[0].len() as f32 / RATE
    }

    /// The groove at a place in seconds. `fast` says how many samples of the record pass in one
    /// of the sound. Outside there is silence, or the record begins again.
    #[inline]
    pub fn read(&self, at: f64, fast: f32, around: bool) -> f32 {
        let place = at * RATE as f64;
        if fast <= 1.0 {
            return self.cubic(0, place, around);
        }
        let l = (fast.log2()).min(LEVELS as f32 - 1.001);
        let (k, t) = (l as usize, l.fract());
        let a = self.cubic(k, place, around);
        // The next copy fades in, or the treble would jump.
        if t < 0.02 { a } else { a + (self.cubic(k + 1, place, around) - a) * t }
    }

    #[inline]
    fn cubic(&self, level: usize, place: f64, around: bool) -> f32 {
        let data = &self.levels[level];
        let n = data.len() as i64;
        let x = place / (1u32 << level) as f64;
        let i = x.floor();
        let t = (x - i) as f32;
        let mut i = i as i64;
        if around {
            i = i.rem_euclid(n);
        } else if i < -2 || i > n + 1 {
            return 0.0;
        }
        let at = |k: i64| {
            let mut j = i + k;
            if around {
                if j < 0 {
                    j += n;
                } else if j >= n {
                    j -= n;
                }
            }
            data.get(j as usize).map_or(0.0, |x| *x as f32)
        };
        let (a, b, c, d) = (at(-1), at(0), at(1), at(2));
        let (p, q) = (0.5 * (c - a), a - 2.5 * b + 2.0 * c - 0.5 * d);
        (((0.5 * (d - a) + 1.5 * (b - c)) * t + q) * t + p) * t * (1.0 / 32768.0) + b * (1.0 / 32768.0)
    }

    fn press(mut x: Vec<f32>) -> Self {
        // Centred, and as loud as it goes.
        let mean = x.iter().sum::<f32>() / x.len().max(1) as f32;
        let peak = x.iter().fold(1e-6f32, |a, x| a.max((x - mean).abs()));
        x.iter_mut().for_each(|x| *x = (*x - mean) * 0.92 / peak);
        let edge = 60.min(x.len() / 4);
        for k in 0..edge {
            let g = k as f32 / edge as f32;
            let n = x.len();
            x[k] *= g;
            x[n - 1 - k] *= g;
        }
        let store = |x: &[f32]| x.iter().map(|x| (x * 32767.0) as i16).collect::<Vec<_>>();
        let mut levels: [Vec<i16>; LEVELS] = Default::default();
        levels[0] = store(&x);
        for l in levels.iter_mut().skip(1) {
            let n = x.len() as i64;
            let at = |i: i64| x[i.clamp(0, n - 1) as usize];
            x = (0..n / 2)
                .map(|k| 2 * k)
                .map(|i| 0.5 * at(i) + 0.28125 * (at(i - 1) + at(i + 1)) - 0.03125 * (at(i - 3) + at(i + 3)))
                .collect();
            *l = store(&x);
        }
        Self { levels }
    }
}

/// An own sound as the project keeps it: one channel at the rate of the records, which is a third
/// of the size of the file. The first value is the rate, negative as a sign.
pub fn slim(table: &[f32]) -> Vec<f32> {
    let [l, r] = wright_core::audio::at_rate(table, RATE);
    let n = l.len().min((LONGEST * RATE) as usize);
    let mut out = Vec::with_capacity(n + 1);
    out.push(-RATE);
    out.extend(l.iter().zip(&r).take(n).map(|(a, b)| 0.5 * (a + b)));
    out
}

static PRESSED: Mutex<[Weak<Vinyl>; OWN]> = Mutex::new([const { Weak::new() }; OWN]);

/// A record, the one that somebody else has already if there is one. Takes some milliseconds.
pub fn record(kind: usize, shared: &Shared) -> Arc<Vinyl> {
    let vinyl = if kind >= OWN {
        let table = shared.array("own").unwrap_or_default();
        // One channel already, or a file as the core reads it.
        let x = if table.first().is_some_and(|x| *x < 0.0) { table[1..].to_vec() } else { slim(&table)[1..].to_vec() };
        // Without one there is a tone, so that nobody looks for a fault.
        if x.len() > 400 { Arc::new(Vinyl::press(x)) } else { pressed(24) }
    } else {
        pressed(kind)
    };
    let data = &vinyl.levels[LEVELS - 1];
    for k in 0..SHAPES {
        let part = &data[k * data.len() / SHAPES..((k + 1) * data.len() / SHAPES).max(k * data.len() / SHAPES + 1)];
        let top = part.iter().fold(0i32, |a, x| a.max((*x as i32).abs()));
        shared.probe[SHAPE + k].set(top as f32 / 32768.0);
    }
    vinyl
}

fn pressed(kind: usize) -> Arc<Vinyl> {
    let mut all = PRESSED.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(v) = all[kind].upgrade() {
        return v;
    }
    let v = Arc::new(Vinyl::press(cut(kind)));
    all[kind] = Arc::downgrade(&v);
    v
}

// ---- a mouth ----

/// A sound of speech: seconds, four formants, voice, breath through the mouth, hiss before the
/// teeth with its place, pitch.
#[derive(Clone, Copy)]
struct Say(f32, [f32; 4], f32, f32, f32, f32, f32);

const AH: [f32; 4] = [760.0, 1180.0, 2550.0, 3500.0];
const EH: [f32; 4] = [560.0, 1780.0, 2500.0, 3500.0];
const EE: [f32; 4] = [300.0, 2250.0, 2950.0, 3650.0];
const OH: [f32; 4] = [560.0, 940.0, 2450.0, 3350.0];
const OO: [f32; 4] = [370.0, 880.0, 2250.0, 3300.0];
const UR: [f32; 4] = [360.0, 1120.0, 1500.0, 3200.0];

fn speak(all: &[Say], key: f32, seed: u32, throat: f32, flat: bool) -> Vec<f32> {
    let total: f32 = all.iter().map(|s| s.0).sum();
    let n = (total * RATE) as usize;
    let mut out = Vec::with_capacity(n);
    let mut rng = Rng::new(seed);
    let mut now = all[0];
    let (mut formants, mut teeth) = ([Svf::default(); 4], Svf::default());
    let (mut phase, mut tilt, mut wander) = (Phase::default(), 0.0f32, 0.0f32);
    let mut tunes = [Tune::default(); 5];
    let (mut at, mut left) = (0, all[0].0);
    let near = 1.0 - (-1.0 / (0.011 * RATE)).exp();
    for i in 0..n {
        left -= 1.0 / RATE;
        if left <= 0.0 && at + 1 < all.len() {
            at += 1;
            left += all[at].0;
        }
        let to = all[at];
        for (a, b) in now.1.iter_mut().zip(to.1) {
            *a += (b - *a) * near * 0.55;
        }
        now.2 += (to.2 - now.2) * near;
        now.3 += (to.3 - now.3) * near;
        // Teeth close and open quickly.
        now.4 += (to.4 - now.4) * near * 2.0;
        now.5 += (to.5 - now.5) * near;
        now.6 += (to.6 - now.6) * near * 0.3;
        if i % 16 == 0 {
            wander += (rng.both() - wander) * 0.02;
            for (k, t) in tunes.iter_mut().take(4).enumerate() {
                *t = Tune::q(now.1[k] * throat, [7.0, 9.0, 11.0, 12.0][k], RATE);
            }
            tunes[4] = Tune::q(now.5, 1.1, RATE);
        }
        let shake = if flat { 0.0 } else { 0.25 * wander + 0.10 * sine(i as f32 / RATE * 5.4) };
        let dt = hz(key + shake) * if flat { 1.0 } else { now.6 } / RATE;
        let glottis = saw(phase.step(dt), dt);
        tilt += (glottis - tilt) * 0.42;
        let noise = rng.both();
        let source = 0.75 * tilt * now.2 + 0.35 * noise * now.3 + 0.03 * noise * now.2;
        let mut y = 0.05 * tilt * now.2;
        for (k, f) in formants.iter_mut().enumerate() {
            y += f.tick(source, &tunes[k]).band * [0.85, 0.95, 0.62, 0.42][k];
        }
        out.push(y + 0.55 * teeth.tick(noise, &tunes[4]).band * now.4);
    }
    out
}

fn word(kind: usize) -> Vec<f32> {
    let hush = |t| Say(t, AH, 0.0, 0.0, 0.0, 3000.0, 0.85);
    match kind {
        // A long open vowel that sinks a little.
        0 => speak(
            &[
                Say(0.05, AH, 0.0, 1.0, 0.0, 3000.0, 1.05),
                Say(0.30, AH, 1.0, 0.1, 0.0, 3000.0, 1.06),
                Say(0.55, AH, 0.85, 0.05, 0.0, 3000.0, 0.97),
                Say(0.12, AH, 0.2, 0.2, 0.0, 3000.0, 0.86),
                hush(0.08),
            ],
            48.0,
            3,
            1.0,
            false,
        ),
        1 => speak(
            &[
                Say(0.10, UR, 0.0, 0.0, 0.50, 8200.0, 1.1),
                Say(0.07, UR, 0.8, 0.0, 0.0, 6000.0, 1.12),
                Say(0.20, EH, 1.0, 0.0, 0.0, 4000.0, 1.10),
                Say(0.03, EH, 0.5, 0.1, 0.4, 2900.0, 1.0),
                Say(0.26, EH, 0.0, 0.0, 2.2, 2700.0, 0.95),
                hush(0.07),
            ],
            50.0,
            5,
            1.03,
            false,
        ),
        2 => speak(
            &[
                Say(0.06, EH, 0.0, 1.3, 0.0, 3000.0, 1.15),
                Say(0.20, EH, 1.0, 0.0, 0.0, 3000.0, 1.22),
                Say(0.22, EE, 0.85, 0.0, 0.0, 3000.0, 1.02),
                Say(0.08, EE, 0.1, 0.2, 0.0, 3000.0, 0.9),
                hush(0.05),
            ],
            52.0,
            7,
            1.05,
            false,
        ),
        3 => speak(
            &[
                Say(0.09, EE, 0.8, 0.0, 0.0, 3000.0, 1.0),
                Say(0.17, EH, 1.0, 0.0, 0.0, 3000.0, 1.15),
                Say(0.34, AH, 0.9, 0.0, 0.0, 3000.0, 1.0),
                Say(0.12, AH, 0.2, 0.25, 0.0, 3000.0, 0.85),
                hush(0.05),
            ],
            47.0,
            9,
            0.98,
            false,
        ),
        4 => speak(
            &[
                Say(0.26, OH, 1.0, 0.0, 0.0, 3000.0, 1.12),
                Say(0.34, OO, 0.8, 0.0, 0.0, 3000.0, 0.95),
                Say(0.1, OO, 0.1, 0.1, 0.0, 3000.0, 0.85),
                hush(0.05),
            ],
            47.0,
            11,
            1.0,
            false,
        ),
        5 => speak(
            &[
                Say(0.09, OO, 0.8, 0.0, 0.0, 3000.0, 0.9),
                Say(0.28, AH, 1.0, 0.0, 0.0, 3000.0, 1.25),
                Say(0.26, OO, 0.8, 0.0, 0.0, 3000.0, 0.95),
                hush(0.08),
            ],
            49.0,
            13,
            1.04,
            false,
        ),
        6 => speak(
            &[
                Say(0.065, EH, 0.0, 0.0, 2.9, 3100.0, 1.0),
                Say(0.015, EH, 0.3, 0.4, 0.8, 3000.0, 1.1),
                Say(0.15, EH, 1.0, 0.0, 0.0, 2500.0, 1.12),
                hush(0.06),
                Say(0.025, EH, 0.0, 0.3, 2.4, 1900.0, 1.0),
                Say(0.05, EH, 0.0, 0.9, 0.5, 2100.0, 1.0),
                hush(0.08),
            ],
            49.0,
            15,
            1.0,
            false,
        ),
        7 => speak(
            &[
                Say(0.05, [250.0, 1400.0, 2000.0, 3200.0], 0.25, 0.0, 0.0, 1500.0, 0.9),
                Say(0.022, [330.0, 1400.0, 2000.0, 3200.0], 0.3, 0.3, 1.5, 1500.0, 0.95),
                Say(0.20, OH, 1.0, 0.0, 0.0, 3000.0, 1.10),
                Say(0.22, [440.0, 860.0, 2350.0, 3300.0], 0.8, 0.0, 0.0, 3000.0, 0.92),
                hush(0.07),
            ],
            45.0,
            17,
            0.95,
            false,
        ),
        _ => {
            // One pitch, and the mouth moves in jerks.
            let mut x = speak(
                &[
                    Say(0.13, UR, 1.0, 0.0, 0.0, 3000.0, 1.0),
                    Say(0.13, OH, 1.0, 0.0, 0.0, 3000.0, 1.0),
                    Say(0.04, OO, 0.3, 0.0, 0.0, 3000.0, 1.0),
                    Say(0.20, AH, 1.0, 0.0, 0.0, 3000.0, 1.0),
                    hush(0.05),
                    Say(0.035, EH, 0.0, 0.3, 2.4, 4200.0, 1.0),
                    hush(0.05),
                ],
                43.0,
                19,
                1.0,
                true,
            );
            x.iter_mut().enumerate().for_each(|(i, x)| *x *= 1.0 + 0.35 * sine(i as f32 / RATE * hz(43.0) * 0.5));
            x
        }
    }
}

// ---- instruments ----

fn make(seconds: f32, mut f: impl FnMut(f32, usize) -> f32) -> Vec<f32> {
    (0..(seconds * RATE) as usize).map(|i| f(i as f32 / RATE, i)).collect()
}

/// Saws of a chord through a filter that opens and shuts.
fn blown(seconds: f32, notes: &[f32], open: impl Fn(f32) -> f32, loud: impl Fn(f32) -> f32, peak: f32, seed: u32) -> Vec<f32> {
    let mut saws: Vec<(Phase, f32)> = notes
        .iter()
        .enumerate()
        .flat_map(|(k, n)| [-1.0f32, 1.0].map(|s| (Phase(dice(seed, 2 * k as u32 + s as u32)), hz(n + 0.07 * s) / RATE)))
        .collect();
    let (mut a, mut b) = (Svf::default(), Svf::default());
    let mut tune = Tune::default();
    make(seconds, |t, i| {
        if i % 16 == 0 {
            tune = Tune::new(open(t).clamp(60.0, 16_000.0), peak, RATE);
        }
        let x: f32 = saws.iter_mut().map(|(p, dt)| saw(p.step(*dt), *dt)).sum();
        let y = a.tick(x * 0.3, &tune).low;
        soft(b.tick(y, &tune).low * 1.4) * loud(t)
    })
}

fn kick(t: f32) -> f32 {
    if t < 0.0 { 0.0 } else { sine(48.0 * t + 5.2 * (1.0 - (-t * 32.0).exp()) / 3.2) * (-t * 9.0).exp() + 0.3 * (-t * 700.0).exp() }
}

struct Drums {
    rng: Rng,
    snare: Svf,
    hat: Svf,
}

impl Drums {
    fn new(seed: u32) -> Self {
        Self { rng: Rng::new(seed), snare: Svf::default(), hat: Svf::default() }
    }
    fn snare(&mut self, t: f32) -> f32 {
        let x = self.snare.tick(self.rng.both(), &Tune::q(2600.0, 0.6, RATE));
        if t < 0.0 {
            return 0.0;
        }
        (0.9 * x.high + 0.5 * x.band) * (-t * 17.0).exp() + 0.65 * (sine(186.0 * t) + 0.6 * sine(331.0 * t)) * (-t * 24.0).exp()
    }
    fn hat(&mut self, t: f32, long: f32) -> f32 {
        let x = self.hat.tick(self.rng.both(), &Tune::q(8200.0, 1.2, RATE)).high;
        if t < 0.0 { 0.0 } else { 0.55 * x * (-t / long).exp() }
    }
}

fn cut(kind: usize) -> Vec<f32> {
    match kind {
        0..=8 => word(kind),
        9 => {
            // Many throats, none of them quite together.
            let mut out = vec![0.0; (0.95 * RATE) as usize];
            for k in 0..9u32 {
                let (late, key) = ((0.05 * dice(k, 1) * RATE) as usize, 45.0 + 13.0 * dice(k, 2));
                let say = [
                    Say(0.05, EH, 0.0, 1.3, 0.0, 3000.0, 1.1),
                    Say(0.24, EH, 1.0, 0.1, 0.0, 3000.0, 1.18),
                    Say(0.36, EE, 0.8, 0.1, 0.0, 3000.0, 0.98),
                    Say(0.1, EE, 0.0, 0.2, 0.0, 3000.0, 0.9),
                ];
                for (o, x) in out[late..].iter_mut().zip(speak(&say, key, 31 + k, 0.92 + 0.25 * dice(k, 3), false)) {
                    *o += x;
                }
            }
            out
        }
        10 => blown(
            0.75,
            &[50.0, 57.0, 62.0, 65.0, 69.0, 74.0],
            |t| 500.0 + 6500.0 * (1.0 - (-t * 40.0).exp()) * (-t * 5.0).exp(),
            |t| (1.0 - (-t * 160.0).exp()) * if t < 0.28 { 1.0 } else { (-(t - 0.28) * 11.0).exp() },
            0.25,
            1,
        ),
        11 => {
            let mut d = Drums::new(4);
            let mut x = blown(
                1.1,
                &[36.0, 48.0, 55.0, 60.0, 63.0, 67.0, 72.0, 79.0, 84.0],
                |t| 900.0 + 9000.0 * (-t * 9.0).exp(),
                |t| (1.0 - (-t * 300.0).exp()) * (-t * 4.4).exp(),
                0.12,
                2,
            );
            for (i, x) in x.iter_mut().enumerate() {
                let t = i as f32 / RATE;
                *x += 0.55 * kick(t) + 0.25 * d.hat(t, 0.10);
            }
            x
        }
        12 => {
            let mut p = [Phase(0.1), Phase(0.4), Phase(0.7)];
            let (mut nose, mut low) = (Svf::default(), Svf::default());
            make(0.9, |t, _| {
                let press = (1.0 - (-t * 60.0).exp()) * if t < 0.72 { 1.0 } else { (-(t - 0.72) * 30.0).exp() };
                let bent = 0.94 + 0.06 * (1.0 - (-t * 45.0).exp());
                let x: f32 = p
                    .iter_mut()
                    .zip([466.2, 554.4, 698.5])
                    .map(|(p, f)| (p, f * bent / RATE))
                    .zip([0.18f32, 0.16, 0.14])
                    .map(|((p, dt), w)| pulse(p.step(dt), dt, w))
                    .sum();
                let y = soft(x * 0.9 * press);
                let n = nose.tick(y, &Tune::q(1900.0, 1.8, RATE)).band;
                low.tick(0.6 * y + 1.1 * n, &Tune::q(5200.0, 0.7, RATE)).low * press
            })
        }
        13 => {
            let mut p = Phase::default();
            make(1.5, |t, _| {
                let f = 760.0 * (0.55 * sine(t / 0.75 - 0.25)).exp2();
                let dt = f / RATE;
                0.7 * sine(p.step(dt)) + 0.25 * pulse(p.0, dt, 0.5)
            })
        }
        14 => {
            let mut p = Phase::default();
            make(0.7, |t, _| {
                let f = 110.0 + 6200.0 * (-t * 9.0).exp();
                sine(p.step(f / RATE) + 0.25 * sine(p.0 * 2.0)) * (-t * 3.0).exp()
            })
        }
        15 => {
            let notes = [48.0, 55.0, 60.0, 63.0, 70.0];
            make(1.2, |t, _| {
                let on = (1.0 - (-t * 400.0).exp()) * (1.0 - ((t - 1.05) / 0.15).clamp(0.0, 1.0));
                let turn = 1.0 + 0.0022 * sine(6.6 * t);
                notes
                    .iter()
                    .map(|n| hz(*n) * turn * t)
                    .map(|x| {
                        [(0.5, 0.7), (1.0, 1.0), (1.5, 0.6), (2.0, 0.5), (4.0, 0.25)].iter().map(|(r, g)| g * sine(x * r)).sum::<f32>()
                    })
                    .sum::<f32>()
                    * on
                    + 0.8 * (-t * 500.0).exp()
            })
        }
        16 => {
            let notes = [45.0, 52.0, 57.0, 60.0, 64.0, 67.0];
            make(1.7, |t, _| {
                let mut y = 0.0;
                for (j, n) in notes.iter().enumerate() {
                    let f = hz(*n);
                    for k in 1..=9 {
                        let h = k as f32;
                        let g = (-t * (1.6 + 0.9 * h)).exp() / h.powf(1.15);
                        if g > 1e-3 {
                            y += g * sine(f * h * (1.0 + 0.00035 * h * h) * t + 0.13 * j as f32);
                        }
                    }
                }
                y * (1.0 - (-t * 900.0).exp())
            })
        }
        17 => blown(
            1.6,
            &[50.0, 57.0, 62.0, 65.0, 69.0, 74.0, 81.0],
            |t| 900.0 + 3800.0 * (t * 2.0).min(1.0),
            |t| (t * 7.0).min(1.0) * (1.0 - ((t - 1.35) / 0.25).clamp(0.0, 1.0)),
            0.05,
            5,
        ),
        18 => blown(
            0.8,
            &[52.0, 56.0, 62.0, 67.0],
            |t| 420.0 + 2600.0 * (0.5 - 0.5 * (TAU * t / 0.42).cos()),
            |t| (1.0 - (-t * 500.0).exp()) * (-t * 3.2).exp(),
            0.82,
            6,
        ),
        19 => blown(
            1.2,
            &[33.0, 45.0],
            |t| 180.0 + 2400.0 * (-t * 7.0).exp(),
            |t| (1.0 - (-t * 400.0).exp()) * (1.0 - ((t - 1.0) / 0.2).clamp(0.0, 1.0)),
            0.45,
            7,
        ),
        20 => {
            let mut d = Drums::new(8);
            make(1.0, |t, _| kick(t) + 0.85 * d.snare(t - 0.5) + 0.2 * d.hat(t - 0.25, 0.03) + 0.2 * d.hat(t - 0.75, 0.05))
        }
        21 => {
            // Two beats that go around.
            let (mut d, mut e) = (Drums::new(10), Drums::new(12));
            let step = 1.25 / 8.0;
            make(1.25, |t, _| {
                let last = |at: &[f32]| {
                    at.iter().map(|a| t - a * step).filter(|x| *x >= 0.0).fold(-1.0f32, |a, x| if a < 0.0 { x } else { a.min(x) })
                };
                let hats = d.hat((t / step).fract() * step, if (t / step) as usize == 7 { 0.08 } else { 0.025 });
                let ghost = 0.22 * e.snare(last(&[3.0, 6.75]));
                soft(1.2 * (kick(last(&[0.0, 2.5, 5.0])) + 0.8 * d.snare(last(&[2.0, 6.0])) + ghost + 0.35 * hats))
            })
        }
        22 => {
            let mut d = Drums::new(14);
            make(1.0, |t, _| d.snare((t / 0.0625).fract() * 0.0625) * (0.35 + 0.65 * t))
        }
        23 => {
            let mut d = Drums::new(16);
            make(1.8, |t, _| {
                let ring: f32 = (0..14)
                    .map(|k| 340.0 * (1.0 + 0.71 * k as f32 + 0.3 * dice(k, 6)))
                    .map(|f| sine(f * t + sine(1.38 * f * t) * 0.35))
                    .sum();
                (d.hat(t, 0.55) + 0.05 * ring * (-t * 2.6).exp()) * (1.0 - ((t - 1.6) / 0.2).clamp(0.0, 1.0))
            })
        }
        24 => make(1.6, |t, _| sine(440.0 * t) + 0.35 * sine(880.0 * t) + 0.2 * sine(1320.0 * t)),
        25 => make(1.6, |t, _| {
            let f = if (t / 0.2) as usize % 2 == 0 { 520.0 } else { 660.0 };
            (sine(f * t) + 0.3 * sine(3.0 * f * t)) * (1.0 - (-(t % 0.2) * 900.0).exp()) * (((0.2 - t % 0.2) * 300.0).min(1.0))
        }),
        26 => {
            let mut rng = Rng::new(18);
            let mut f = Svf::default();
            make(1.4, |t, _| {
                let o = f.tick(rng.both(), &Tune::q(1500.0 * (1.4 * sine(t / 1.4)).exp2(), 1.4, RATE));
                0.3 * o.high + o.band
            })
        }
        27 => make(1.4, |t, i| {
            let ring: f32 = [421.0f32, 787.0, 1130.0, 1693.0, 2389.0, 3110.0, 4270.0, 5563.0]
                .iter()
                .enumerate()
                .map(|(k, f)| sine(f * t) * (-t * (2.0 + 0.9 * k as f32)).exp() / (1.0 + 0.2 * k as f32))
                .sum();
            ring + 0.8 * dice(i as u32, 3) * (-t * 300.0).exp()
        }),
        _ => {
            let mut p = Phase::default();
            make(1.9, |t, _| {
                let f = 210.0 * (0.9 * sine(0.53 * t + 0.1) + 0.35 * sine(1.31 * t)).exp2();
                let a = p.step(f / RATE);
                (sine(a) + 0.5 * sine(2.0 * a + 0.2) + 0.25 * sine(3.0 * a)) * (t * 5.0).min(1.0) * ((1.9 - t) * 5.0).min(1.0)
            })
        }
    }
}
