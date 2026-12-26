//! Sounds that resemble what the plugins are put on, all of them calculated: drums, basses,
//! instruments, voices and whole mixes, two bars at 120 beats a minute. Every sound of a plugin is
//! measured with the source it was made for. The crate `polish` uses this file too.

use std::collections::HashMap;
use std::f32::consts::TAU;
use std::sync::{Arc, Mutex, OnceLock};
use wright_core::harness::{Rig, Sound};
use wright_core::{Preset, Spec};
use wright_dsp::svf::{Svf, Tune};
use wright_dsp::{Rng, db, hz};

pub const RATE: f32 = 48_000.0;
pub const LONG: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum From {
    Kick,
    /// A long deep note with some drive.
    Eight,
    Reese,
    Pluck,
    BassGuitar,
    Snare,
    Clap,
    Hats,
    Toms,
    Cymbals,
    Kit,
    Break,
    Piano,
    Tines,
    Acoustic,
    Electric,
    Strings,
    Brass,
    Sax,
    Choir,
    Pad,
    Lead,
    Rap,
    Sung,
    Speech,
    Adlib,
    Backing,
    Vocals,
    /// Trap: deep notes, sparse drums, fast hi-hats, a voice.
    Trap,
    /// Four kicks in a bar, a plucked bass between them, chords.
    Club,
    /// Electric piano, a dusty break, bass guitar.
    Soft,
    /// Drums, guitars, bass and a singer.
    Band,
    /// Strings, brass, choir and big drums.
    Film,
}

/// The sound of a source. It is calculated once.
pub fn hear(from: From) -> Arc<Sound> {
    static ALL: OnceLock<Mutex<HashMap<From, Arc<Sound>>>> = OnceLock::new();
    let all = ALL.get_or_init(Default::default);
    if let Some(s) = all.lock().expect("no test has died here").get(&from) {
        return s.clone();
    }
    let s = Arc::new(make(from));
    all.lock().expect("no test has died here").insert(from, s.clone());
    s
}

struct Desk(Sound);

impl Desk {
    fn new() -> Self {
        let n = (LONG * RATE) as usize;
        Self(Sound { l: vec![0.0; n], r: vec![0.0; n], rate: RATE })
    }

    /// Adds something that begins at a time. `pan` from -1 to 1; `f` gets the seconds since then.
    fn add(&mut self, at: f32, len: f32, pan: f32, mut f: impl FnMut(f32) -> f32) {
        let start = (at * RATE) as usize;
        let n = ((len * RATE) as usize).min(self.0.l.len().saturating_sub(start));
        let (a, b) = ((1.0 - pan).min(1.0), (1.0 + pan).min(1.0));
        for i in 0..n {
            // Nothing ends with a click.
            let fade = ((n - i) as f32 / 240.0).min(1.0);
            let x = f(i as f32 / RATE) * fade;
            self.0.l[start + i] += x * a;
            self.0.r[start + i] += x * b;
        }
    }

    fn lay(&mut self, s: &Sound, gain: f32) {
        self.0.l.iter_mut().zip(&s.l).chain(self.0.r.iter_mut().zip(&s.r)).for_each(|(a, b)| *a += b * gain);
    }

    /// A small room around everything.
    fn room(&mut self, amount: f32, fall: f32) {
        for (c, times) in [(0, [0.0113, 0.0171, 0.0237, 0.0311, 0.0413, 0.0533]), (1, [0.0127, 0.0159, 0.0251, 0.0337, 0.0397, 0.0571])] {
            let dry = if c == 0 { self.0.l.clone() } else { self.0.r.clone() };
            let out = if c == 0 { &mut self.0.l } else { &mut self.0.r };
            for t in times {
                let (d, g) = ((t * RATE) as usize, 10f32.powf(-3.0 * t / fall));
                let (mut ring, mut dull) = (vec![0f32; d], 0f32);
                for i in 0..dry.len() {
                    let old = ring[i % d];
                    dull += (old - dull) * 0.55;
                    ring[i % d] = dry[i] + dull * g;
                    out[i] += old * amount * 0.4;
                }
            }
        }
    }

    /// Neither louder than the peak nor than the average, both in dB, over a very quiet hiss.
    fn done(mut self, peak: f32, mean: f32) -> Sound {
        let k = (db(peak) / self.0.peak()).min(db(mean) / self.0.rms());
        let mut rng = Rng::new(3);
        self.0.l.iter_mut().chain(&mut self.0.r).for_each(|x| *x = *x * k + 0.0002 * rng.both());
        self.0
    }
}

/// A sawtooth without much folding.
#[derive(Clone, Copy, Default)]
struct Saw(f32);

impl Saw {
    fn tick(&mut self, f: f32) -> f32 {
        let step = f / RATE;
        self.0 = (self.0 + step).fract();
        let p = self.0;
        let bent = if p < step {
            let t = p / step;
            t + t - t * t - 1.0
        } else if p > 1.0 - step {
            let t = (p - 1.0) / step;
            t * t + t + t + 1.0
        } else {
            0.0
        };
        2.0 * p - 1.0 - bent
    }
}

fn wave(f: f32, t: f32) -> f32 {
    (TAU * f * t).sin()
}

fn fall(t: f32, speed: f32) -> f32 {
    (-t * speed).exp()
}

/// Noise between two frequencies.
fn hiss(seed: u32, low: f32, high: f32) -> impl FnMut() -> f32 {
    let mut rng = Rng::new(seed);
    let mut f = [Svf::default(); 4];
    let (a, b) = (Tune::q(low, 0.707, RATE), Tune::q(high, 0.707, RATE));
    move || {
        let x = f[0].tick(rng.both(), &a).high;
        let x = f[1].tick(x, &a).high;
        let x = f[2].tick(x, &b).low;
        f[3].tick(x, &b).low
    }
}

fn kick(d: &mut Desk, at: f32, gain: f32) {
    let mut click = hiss(11, 2500.0, 9000.0);
    d.add(at, 0.45, 0.0, |t| {
        let body = (TAU * (50.0 * t + 5.5 * (1.0 - fall(t, 32.0)))).sin() * fall(t, 7.0);
        gain * (body + 0.16 * wave(340.0, t) * fall(t, 26.0) + 0.5 * click() * fall(t, 300.0))
    });
}

fn snare(d: &mut Desk, at: f32, gain: f32) {
    let mut wires = hiss(at.to_bits() ^ 5, 1400.0, 9500.0);
    d.add(at, 0.4, 0.0, |t| {
        let skin = 0.8 * wave(190.0, t) * fall(t, 18.0) + 0.35 * wave(331.0, t) * fall(t, 24.0);
        gain * (skin + 0.14 * wave(880.0, t) * fall(t, 11.0) + 0.75 * wires() * fall(t, 16.0))
    });
}

fn clap(d: &mut Desk, at: f32, gain: f32) {
    let mut n = hiss(at.to_bits() ^ 9, 900.0, 5000.0);
    d.add(at, 0.35, 0.0, |t| {
        let burst: f32 = [0.0, 0.011, 0.023].iter().filter(|s| t >= **s).map(|s| fall(t - s, 220.0)).sum();
        gain * n() * (burst + 0.45 * fall((t - 0.03).max(0.0), 17.0))
    });
}

fn hat(d: &mut Desk, at: f32, gain: f32, speed: f32, pan: f32) {
    let mut n = hiss(at.to_bits() ^ 7, 6500.0, 17_000.0);
    d.add(at, 0.24, pan, |t| {
        // Two hard partials, as cheap cymbals have them.
        let ring = 0.10 * wave(3650.0, t) + 0.10 * wave(5230.0, t) + 0.06 * wave(8110.0, t);
        gain * (n() + ring) * fall(t, speed)
    });
}

fn tom(d: &mut Desk, at: f32, f: f32, pan: f32) {
    let mut stick = hiss(21, 2500.0, 7000.0);
    d.add(at, 1.0, pan, |t| {
        let skin = (TAU * (f * t + 0.8 * (1.0 - fall(t, 25.0)))).sin() * fall(t, 4.0);
        skin + 0.3 * wave(f * 1.59, t) * fall(t, 8.0) + 0.15 * wave(420.0, t) * fall(t, 14.0) + 0.4 * stick() * fall(t, 200.0)
    });
}

/// A string or a hammered note: partials that die away, the high ones first.
fn struck(d: &mut Desk, at: f32, len: f32, key: f32, vel: f32, pan: f32, kind: (usize, f32, f32, f32, f32)) {
    let (count, soft, stiff, slow, step) = kind;
    let f = hz(key);
    let all: Vec<(f32, f32, f32)> = (1..=count)
        .map(|n| {
            let n = n as f32;
            (f * n * (1.0 + stiff * n * n).sqrt(), n.powf(-soft - 0.5 * (1.0 - vel)), slow + step * n)
        })
        .filter(|p| p.0 < 18_000.0)
        .collect();
    d.add(at, len, pan, |t| vel * (1.0 - fall(t, 900.0)) * all.iter().map(|(f, a, s)| a * wave(*f, t) * fall(t, *s)).sum::<f32>());
}

/// Detuned sawtooths with a slow or fast beginning and a filter.
fn bowed(d: &mut Desk, at: f32, len: f32, key: f32, vel: f32, pan: f32, rise: f32, high: f32, detune: f32) {
    let mut saws = [Saw(0.1), Saw(0.45), Saw(0.8)];
    let (mut a, mut b) = (Svf::default(), Svf::default());
    let tune = Tune::q(high, 0.707, RATE);
    let f = hz(key);
    d.add(at, len, pan, |t| {
        let sway = 1.0 + 0.003 * wave(5.3, t + pan.abs()) * (t * 2.0).min(1.0);
        let x: f32 = saws.iter_mut().zip([-1.0, 0.1, 0.9]).map(|(s, k)| s.tick(f * sway * (1.0 + k * detune))).sum();
        let y = b.tick(a.tick(x, &tune).low, &tune).low;
        vel * y * (t / rise).min(1.0) * ((len - t) / 0.08).clamp(0.0, 1.0)
    });
}

struct Talk {
    pitch: f32,
    /// Syllables in a second.
    speed: f32,
    sway: f32,
    /// How loud the syllables are, one after the other.
    loud: [f32; 6],
    /// Level of the s sounds and of the breaths.
    ess: f32,
    breath: f32,
    pops: bool,
}

const VOWELS: [[f32; 3]; 4] = [[710.0, 1150.0, 2500.0], [420.0, 1900.0, 2600.0], [530.0, 1700.0, 2450.0], [340.0, 900.0, 2300.0]];

fn voice(d: &mut Desk, v: &Talk, gain: f32, pan: f32, from: f32) {
    let step = 1.0 / v.speed;
    let count = ((LONG - from) / step) as usize;
    for k in 0..count {
        let loud = v.loud[k % 6];
        if loud == 0.0 {
            continue;
        }
        let at = from + k as f32 * step;
        let mut saw = Saw::default();
        let mut parts = [Svf::default(); 5];
        let [a, b, c] = VOWELS[k % 4];
        let tunes = [(a, 5.0), (b, 7.0), (c, 9.0), (3500.0, 6.0)].map(|(f, q)| Tune::q(f, q, RATE));
        let chest = Tune::q(v.pitch * 1.6, 0.8, RATE);
        let pitch = v.pitch * 2f32.powf([0.0, 3.0, 5.0, -2.0, 2.0, 0.0][k % 6] / 12.0);
        let len = step * 0.86;
        d.add(at, len, pan, |t| {
            let x = saw.tick(pitch * (1.0 + v.sway * wave(5.6, t) * (3.0 * t).min(1.0)));
            let mut y = 0.45 * parts[4].tick(x, &chest).low;
            for ((p, tune), g) in parts.iter_mut().zip(&tunes).zip([1.0, 0.65, 0.4, 0.3]) {
                y += g * p.tick(x, tune).band;
            }
            gain * loud * y * (t / 0.018).min(1.0) * ((len - t) / 0.05).clamp(0.0, 1.0)
        });
        if k % 3 == 1 && v.ess > 0.0 {
            let mut s = hiss(k as u32 + 40, 5200.0, 10_500.0);
            let long = 0.10f32.min(step * 0.5);
            d.add(at + step * 0.72, long, pan, |t| {
                gain * loud.max(0.5) * v.ess * 3.0 * s() * (t / 0.012).min(1.0) * ((long - t) / 0.02).clamp(0.0, 1.0)
            });
        }
        if k % 5 == 3 && v.pops {
            d.add(at, 0.09, pan, |t| gain * 1.3 * wave(55.0, t) * fall(t, 30.0));
        }
    }
    if v.breath > 0.0 {
        for k in 1..3 {
            let mut b = hiss(70 + k, 900.0, 5000.0);
            d.add(k as f32 * 1.7 - 0.25, 0.24, pan, |t| gain * v.breath * b() * (t * 9.0).min(1.0) * ((0.24 - t) * 12.0).clamp(0.0, 1.0));
        }
    }
}

const RAP: Talk = Talk { pitch: 112.0, speed: 6.0, sway: 0.0, loud: [1.0, 0.5, 0.8, 0.35, 0.9, 0.6], ess: 0.5, breath: 0.05, pops: false };
const SUNG: Talk =
    Talk { pitch: 233.0, speed: 1.5, sway: 0.012, loud: [0.45, 0.8, 1.0, 0.35, 0.7, 0.9], ess: 0.4, breath: 0.05, pops: false };
const SPEECH: Talk =
    Talk { pitch: 118.0, speed: 4.0, sway: 0.0, loud: [1.0, 0.6, 0.75, 0.4, 0.85, 0.3], ess: 0.55, breath: 0.06, pops: true };
const SHOUT: Talk = Talk { pitch: 175.0, speed: 3.0, sway: 0.0, loud: [0.0, 1.0, 0.0, 0.25, 0.6, 0.0], ess: 0.4, breath: 0.0, pops: false };

fn make(from: From) -> Sound {
    let mut d = Desk::new();
    let beat = 0.5;
    let chords = [[57.0, 60.0, 64.0, 69.0], [53.0, 57.0, 60.0, 65.0], [48.0, 55.0, 60.0, 64.0], [55.0, 59.0, 62.0, 67.0]];
    match from {
        From::Kick => {
            (0..8).for_each(|k| kick(&mut d, k as f32 * beat, 1.0));
            d.done(-6.0, 0.0)
        }
        From::Eight => {
            for (k, key) in [33.0, 29.0, 31.0, 36.0].into_iter().enumerate() {
                let f = hz(key);
                d.add(k as f32, 0.97, 0.0, |t| {
                    let x = (TAU * (f * t + 0.6 * (1.0 - fall(t, 45.0)))).sin() * fall(t, 0.9);
                    (2.2 * x).tanh() * (t / 0.002).min(1.0)
                });
            }
            d.done(-6.0, -11.0)
        }
        From::Reese => {
            for (k, key) in [33.0, 33.0, 29.0, 31.0].into_iter().enumerate() {
                bowed(&mut d, k as f32, 0.98, key, 1.0, 0.0, 0.01, 1100.0, 0.011);
            }
            d.done(-5.0, -16.0)
        }
        From::Pluck => {
            for k in 0..16 {
                let f = hz([33.0, 33.0, 45.0, 33.0, 36.0, 33.0, 40.0, 38.0][k % 8]);
                let (mut saw, mut a, mut b) = (Saw(0.5), Svf::default(), Svf::default());
                let vel = [1.0, 0.6, 0.85, 0.5][k % 4];
                d.add(k as f32 * 0.25, 0.24, 0.0, |t| {
                    let tune = Tune::q(170.0 + 2800.0 * vel * fall(t, 20.0), 1.2, RATE);
                    vel * b.tick(a.tick(saw.tick(f), &tune).low, &tune).low * fall(t, 6.0) * (t / 0.001).min(1.0)
                });
            }
            d.done(-6.0, -14.0)
        }
        From::BassGuitar => {
            for k in 0..8 {
                let vel = [1.0, 0.65, 0.8, 0.5][k % 4];
                struck(
                    &mut d,
                    k as f32 * beat,
                    0.48,
                    [33.0, 33.0, 36.0, 38.0, 29.0, 31.0, 33.0, 28.0][k],
                    vel,
                    0.0,
                    (14, 1.0, 0.0, 1.2, 0.7),
                );
                let mut finger = hiss(80 + k as u32, 1200.0, 4000.0);
                d.add(k as f32 * beat, 0.03, 0.0, |t| 0.25 * vel * finger() * fall(t, 160.0));
            }
            d.done(-6.0, -16.0)
        }
        From::Snare => {
            (0..4).for_each(|k| snare(&mut d, 0.5 + k as f32, [1.0, 0.8, 1.0, 0.7][k]));
            d.done(-6.0, 0.0)
        }
        From::Clap => {
            (0..4).for_each(|k| clap(&mut d, 0.5 + k as f32, 1.0));
            d.done(-6.0, 0.0)
        }
        From::Hats => {
            for k in 0..32 {
                let open = k % 8 == 6;
                let gain = if open { 0.8 } else { [1.0, 0.35, 0.7, 0.35][k % 4] };
                hat(&mut d, k as f32 * 0.125, gain, if open { 12.0 } else { 65.0 }, 0.1);
            }
            d.done(-10.0, 0.0)
        }
        From::Toms => {
            for (k, (f, pan)) in [(118.0, -0.4), (92.0, 0.0), (74.0, 0.4), (118.0, -0.4)].into_iter().enumerate() {
                tom(&mut d, k as f32, f, pan);
            }
            d.done(-6.0, 0.0)
        }
        From::Cymbals => {
            for (k, at) in [0.0f32, 2.0].into_iter().enumerate() {
                for c in 0..2 {
                    let mut n = hiss(90 + k as u32 * 2 + c, 3500.0, 16_000.0);
                    let mut rng = Rng::new(50 + c);
                    let ring: Vec<(f32, f32)> = (0..16).map(|_| (2600.0 + 7000.0 * rng.unit(), 0.03 + 0.03 * rng.unit())).collect();
                    d.add(at, 1.9, c as f32 * 2.0 - 1.0, |t| {
                        let x = 0.5 * n() + ring.iter().map(|(f, a)| a * wave(*f, t)).sum::<f32>() + 0.22 * wave(3240.0, t);
                        x * fall(t, 1.7) * (t / 0.002).min(1.0)
                    });
                }
            }
            d.done(-9.0, -20.0)
        }
        From::Kit => {
            (0..4).for_each(|k| kick(&mut d, k as f32, 0.9));
            [0.75f32, 2.75].into_iter().for_each(|t| kick(&mut d, t, 0.8));
            (0..4).for_each(|k| snare(&mut d, 0.5 + k as f32, 0.7));
            (0..16).for_each(|k| hat(&mut d, k as f32 * 0.25, [0.3, 0.18][k % 2], 45.0, 0.25));
            d.room(0.05, 0.35);
            d.done(-5.0, 0.0)
        }
        From::Break => {
            for bar in [0.0f32, 2.0] {
                [0.0f32, 0.25, 1.25, 1.36].into_iter().for_each(|t| kick(&mut d, bar + t, 0.8));
                [(0.5f32, 0.8), (0.87, 0.2), (1.12, 0.25), (1.5, 0.8), (1.87, 0.3)]
                    .into_iter()
                    .for_each(|(t, g)| snare(&mut d, bar + t, g));
                (0..8).for_each(|k| hat(&mut d, bar + k as f32 * 0.25, [0.4, 0.3][k % 2], 25.0, -0.2));
            }
            d.room(0.14, 0.5);
            d.done(-6.0, 0.0)
        }
        From::Piano => {
            let kind = (18, 1.1, 0.0004, 0.7, 0.4);
            for (k, c) in chords.iter().enumerate() {
                for (j, key) in c.iter().enumerate() {
                    struck(&mut d, k as f32, 0.98, *key, [0.9, 0.6, 1.0, 0.45][k], 0.5 - 0.3 * j as f32, kind);
                }
                struck(&mut d, k as f32 + 0.5, 0.48, c[3] + 12.0, [0.4, 0.8, 0.5, 0.9][k], -0.3, kind);
                let mut thump = hiss(60, 60.0, 500.0);
                d.add(k as f32, 0.1, 0.0, |t| 0.35 * thump() * fall(t, 45.0));
            }
            d.done(-6.0, -17.0)
        }
        From::Tines => {
            for (k, c) in chords.iter().enumerate() {
                for (j, key) in c.iter().enumerate() {
                    let (f, vel) = (hz(*key), [0.9, 0.55, 1.0, 0.4][k]);
                    d.add(k as f32, 0.98, 0.4 - 0.25 * j as f32, |t| {
                        let x = wave(f, t) + 0.3 * vel * wave(2.0 * f, t);
                        vel * ((1.6 * x).tanh() * fall(t, 1.4) + 0.22 * vel * wave(14.0 * f, t) * fall(t, 11.0)) * (1.0 - fall(t, 1500.0))
                    });
                }
            }
            d.done(-6.0, -17.0)
        }
        From::Acoustic => {
            for k in 0..16 {
                let (at, vel) = (k as f32 * 0.25, [1.0, 0.45, 0.7, 0.55][k % 4]);
                for (j, key) in chords[k / 4].iter().enumerate() {
                    struck(&mut d, at + 0.008 * j as f32, 0.6, *key, vel, 0.3 * j as f32 - 0.45, (14, 0.85, 0.0001, 3.0, 0.6));
                }
                let mut pick = hiss(100 + k as u32, 3500.0, 12_000.0);
                d.add(at, 0.3, 0.0, |t| {
                    vel * (0.9 * wave(108.0, t) * fall(t, 13.0) + 0.7 * wave(196.0, t) * fall(t, 11.0) + 0.8 * pick() * fall(t, 130.0))
                });
                if k % 4 == 3 {
                    d.add(at + 0.17, 0.07, 0.1, |t| 0.3 * (TAU * (2700.0 * t + 9000.0 * t * t)).sin() * (t / 0.01).min(1.0));
                }
            }
            d.done(-6.0, -18.0)
        }
        From::Electric => {
            for c in 0..2 {
                let (mut a, mut b, tune) = (Svf::default(), Svf::default(), Tune::q(5200.0, 0.8, RATE));
                let mut fizz = hiss(130 + c, 3200.0, 7000.0);
                for k in 0..16 {
                    let held = k % 8 == 0;
                    let root = [33.0, 33.0, 36.0, 31.0][k / 4];
                    let mut saws = [0.2, 0.6, 0.4].map(|p| Saw(p + 0.13 * c as f32));
                    let off = 1.0 + 0.003 * c as f32;
                    if (1..4).contains(&(k % 8)) {
                        continue;
                    }
                    d.add(k as f32 * 0.25, if held { 0.99 } else { 0.24 }, c as f32 * 1.6 - 0.8, |t| {
                        let x: f32 = saws.iter_mut().zip([0.0, 7.0, 12.05]).map(|(s, i)| s.tick(off * hz(root + i))).sum();
                        let env = fall(t, if held { 0.7 } else { 11.0 });
                        let y = (5.0 * x * env).tanh() * env.powf(0.3) + if held { 0.0 } else { 1.2 * wave(105.0, t) * fall(t, 14.0) };
                        b.tick(a.tick(y, &tune).low, &tune).low + 0.12 * fizz() * env
                    });
                }
            }
            d.done(-5.0, -16.0)
        }
        From::Strings => {
            for (half, c) in [chords[0], chords[1]].iter().enumerate() {
                for (j, key) in c.iter().enumerate() {
                    for side in [-1.0f32, 1.0] {
                        bowed(
                            &mut d,
                            half as f32 * 2.0,
                            1.99,
                            *key + 0.05 * side,
                            0.6 + 0.4 * half as f32,
                            side * (0.3 + 0.2 * j as f32),
                            1.3,
                            5200.0,
                            0.004,
                        );
                    }
                }
            }
            let mut bow = hiss(140, 2200.0, 5000.0);
            d.add(0.0, LONG, 0.0, |t| 0.16 * bow() * (0.5 + 0.5 * wave(0.5, t)).max(0.2));
            d.done(-6.0, -18.0)
        }
        From::Brass => {
            for (at, len) in [(0.0f32, 0.3), (0.75, 0.22), (1.25, 0.3), (2.0, 1.8)] {
                for (j, key) in [57.0, 60.0, 64.0].into_iter().enumerate() {
                    let (mut saw, mut a, mut b) = ([Saw(0.0), Saw(0.3)], Svf::default(), Svf::default());
                    d.add(at, len, 0.4 * j as f32 - 0.4, |t| {
                        let env = (t / 0.035).min(1.0) * if len > 1.0 { 0.55 + 0.45 * (t / len) } else { 1.0 };
                        let tune = Tune::q(500.0 + 4200.0 * env * env, 0.8, RATE);
                        let x = saw[0].tick(hz(key)) + saw[1].tick(hz(key) * 1.004);
                        env * b.tick(a.tick(x, &tune).low, &tune).low * ((len - t) / 0.04).clamp(0.0, 1.0)
                    });
                }
            }
            d.done(-5.0, -17.0)
        }
        From::Sax => {
            for (k, key) in [57.0, 60.0, 64.0, 62.0, 69.0, 67.0, 64.0, 60.0].into_iter().enumerate() {
                let (mut saw, mut parts) = (Saw(0.0), [Svf::default(); 4]);
                let tunes = [(520.0, 1.6), (1180.0, 3.0), (2750.0, 3.5), (260.0, 0.8)].map(|(f, q)| Tune::q(f, q, RATE));
                let mut air = hiss(150 + k as u32, 1800.0, 7500.0);
                let (len, loud) = (0.47, [1.0, 0.55, 0.85, 0.45, 1.0, 0.7, 0.5, 0.8][k]);
                d.add(k as f32 * beat, len, 0.0, |t| {
                    let x = saw.tick(hz(key) * (1.0 + 0.007 * wave(5.4, t) * (4.0 * t).min(1.0)));
                    let mut y = 0.4 * parts[3].tick(x, &tunes[3]).low;
                    for ((p, tune), g) in parts.iter_mut().zip(&tunes).zip([1.0, 0.75, 0.55]) {
                        y += g * p.tick(x, tune).band;
                    }
                    loud * ((1.4 * y).tanh() + 0.2 * air()) * (t / 0.03).min(1.0) * ((len - t) / 0.05).clamp(0.0, 1.0)
                });
            }
            d.done(-5.0, -17.0)
        }
        From::Choir => {
            let ah = [(700.0, 5.0, 1.0), (1120.0, 6.0, 0.6), (2650.0, 8.0, 0.35), (3400.0, 8.0, 0.25)];
            for (half, c) in [chords[0], chords[3]].iter().enumerate() {
                for (j, key) in c.iter().enumerate() {
                    for s in 0..3 {
                        let (mut saw, mut parts, mut low) = (Saw(0.13 * (j + 3 * s) as f32), [Svf::default(); 4], Svf::default());
                        let tunes = ah.map(|(f, q, _)| Tune::q(f, q, RATE));
                        let chest = Tune::q(500.0, 0.7, RATE);
                        let f = hz(*key) * [0.996, 1.0, 1.0045][s];
                        let pan = [-0.8, 0.0, 0.8][s] * if j % 2 == 0 { 1.0 } else { -0.7 };
                        let sway = 4.8 + 0.4 * s as f32 + 0.1 * j as f32;
                        d.add(half as f32 * 2.0, 1.99, pan, |t| {
                            let x = saw.tick(f * (1.0 + 0.009 * wave(sway, t)));
                            let y: f32 = parts.iter_mut().zip(&tunes).zip(&ah).map(|((p, t), a)| a.2 * p.tick(x, t).band).sum();
                            (y + 0.3 * low.tick(x, &chest).low) * (t / 0.35).min(1.0) * ((1.99 - t) / 0.2).clamp(0.0, 1.0)
                        });
                    }
                }
            }
            let mut air = hiss(170, 3000.0, 11_000.0);
            d.add(0.0, LONG, 0.0, |_| 0.03 * air());
            d.done(-6.0, -19.0)
        }
        From::Pad => {
            for (half, c) in [chords[1], chords[2]].iter().enumerate() {
                for key in c {
                    for side in [-1.0f32, 1.0] {
                        bowed(&mut d, half as f32 * 2.0, 1.99, *key + 0.08 * side, 1.0, 0.9 * side, 0.5, 2600.0, 0.007);
                    }
                }
            }
            d.done(-6.0, -20.0)
        }
        From::Lead => {
            for (k, key) in [69.0, 72.0, 76.0, 74.0, 81.0, 79.0, 76.0, 72.0].into_iter().enumerate() {
                bowed(&mut d, k as f32 * beat, 0.45, key, [1.0, 0.7, 0.9, 0.7][k % 4], 0.0, 0.004, 9000.0, 0.005);
            }
            d.done(-6.0, -17.0)
        }
        From::Rap => {
            voice(&mut d, &RAP, 1.0, 0.0, 0.0);
            d.done(-6.0, -19.0)
        }
        From::Sung => {
            voice(&mut d, &SUNG, 1.0, 0.0, 0.0);
            d.done(-6.0, -19.0)
        }
        From::Speech => {
            voice(&mut d, &SPEECH, 1.0, 0.0, 0.0);
            d.done(-6.0, -20.0)
        }
        From::Adlib => {
            voice(&mut d, &SHOUT, 1.0, 0.0, 0.0);
            d.done(-6.0, -20.0)
        }
        From::Backing => {
            for (pitch, pan) in [(233.0, -0.8), (277.0, 0.8), (349.0, 0.2), (175.0, -0.3)] {
                voice(&mut d, &Talk { pitch, ..SUNG }, 1.0, pan, 0.01 + 0.012 * pan.abs());
            }
            d.done(-6.0, -20.0)
        }
        From::Vocals => {
            d.lay(&hear(From::Rap), 1.0);
            d.lay(&hear(From::Backing), 0.35);
            d.lay(&hear(From::Adlib), 0.3);
            d.done(-6.0, -19.0)
        }
        From::Trap => {
            for (s, g) in
                [(From::Eight, 0.62), (From::Hats, 0.45), (From::Clap, 0.4), (From::Pad, 0.35), (From::Tines, 0.35), (From::Rap, 0.8)]
            {
                d.lay(&hear(s), g);
            }
            [0.0f32, 0.75, 2.0, 2.625].into_iter().for_each(|t| kick(&mut d, t, 0.42));
            d.done(-3.0, -20.0)
        }
        From::Club => {
            for (s, g) in
                [(From::Kick, 0.9), (From::Pluck, 0.45), (From::Hats, 0.4), (From::Clap, 0.4), (From::Pad, 0.6), (From::Lead, 0.3)]
            {
                d.lay(&hear(s), g);
            }
            d.done(-3.0, -20.0)
        }
        From::Soft => {
            for (s, g) in [(From::Tines, 0.9), (From::Break, 0.5), (From::BassGuitar, 0.7), (From::Sax, 0.3)] {
                d.lay(&hear(s), g);
            }
            d.done(-3.0, -20.0)
        }
        From::Band => {
            for (s, g) in [(From::Kit, 0.8), (From::Electric, 0.5), (From::BassGuitar, 0.55), (From::Sung, 0.8), (From::Cymbals, 0.25)] {
                d.lay(&hear(s), g);
            }
            d.done(-3.0, -20.0)
        }
        From::Film => {
            for (s, g) in [(From::Strings, 0.8), (From::Brass, 0.45), (From::Choir, 0.6), (From::Toms, 0.7)] {
                d.lay(&hear(s), g);
            }
            d.room(0.10, 1.4);
            d.done(-3.0, -22.0)
        }
    }
}

/// Power in dB within a third of an octave, both channels together.
pub fn third(s: &Sound, f: f32) -> f32 {
    thirds(s, &[f])[0]
}

pub fn thirds(s: &Sound, at: &[f32]) -> Vec<f32> {
    let n = s.l.len();
    let one = |x: &[f32]| wright_dsp::spectrum::amplitude_spectrum(&x.iter().map(|x| *x as f64).collect::<Vec<_>>());
    let (l, r) = (one(&s.l), one(&s.r));
    at.iter()
        .map(|f| {
            let k = |f: f32| (f * n as f32 / s.rate) as usize;
            let sum: f64 = (k(f * 0.89)..=k(f * 1.12)).map(|k| l[k] * l[k] + r[k] * r[k]).sum();
            10.0 * sum.max(1e-20).log10() as f32
        })
        .collect()
}

// ---- what a sound has to do ----

/// Something that is asked of a sound of a plugin, in dB if nothing else is said. No crate needs
/// all of them.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
pub enum Wish {
    /// At this frequency at least so much louder, or quieter, or nearly as before.
    Up(f32, f32),
    Down(f32, f32),
    Still(f32),
    /// The compressor turns down by a number in this range in the loudest tenth of the time.
    Grip(f32, f32),
    /// Change of the average level.
    Level(f32, f32),
    /// Change of the peak over the average.
    Crest(f32, f32),
    /// How much closer loud and soft moments are.
    Even(f32, f32),
    /// The beginning of the hits against their body.
    Snap(f32, f32),
    /// The end of the hits against their beginning and body.
    Tail(f32, f32),
    /// Change at a frequency in the moments when it is loudest there.
    Loudest(f32, f32, f32),
    /// Change at a frequency while the second input is loud, and the difference to when it is not.
    Bows(f32, f32, f32),
    /// Change of the breaths of a voice.
    Breath(f32, f32),
    /// Level of the sides against the middle at a frequency.
    Wide(f32, f32, f32),
    /// Change of what is left when both channels are added.
    Mono(f32, f32),
    /// Right against left.
    Lean(f32, f32),
    /// Loudness in LUFS.
    Loud(f32, f32),
    /// No true peak above it.
    Peak(f32),
}

use Wish::*;

pub struct Case {
    pub name: &'static str,
    pub from: From,
    pub side: Option<From>,
    pub wishes: &'static [Wish],
}

/// Without a second input.
pub const fn on(name: &'static str, from: From, wishes: &'static [Wish]) -> Case {
    Case { name, from, side: None, wishes }
}

/// The second input is another source.
pub const fn beside(name: &'static str, from: From, side: From, wishes: &'static [Wish]) -> Case {
    Case { name, from, side: Some(side), wishes }
}

/// The sound without the delay of the plugin, and what a probe showed in every block.
pub fn play(spec: &'static Spec, p: &Preset, input: &Sound, side: Option<&Sound>, more: &[(usize, f32)], ask: usize) -> (Sound, Vec<f32>) {
    let mut rig = more.iter().fold(Rig::new(spec, RATE).load(p), |r, (k, v)| r.with(*k, *v));
    let late = rig.run.latency();
    let n = input.l.len() + late;
    let mut out = Sound { l: input.l.clone(), r: input.r.clone(), rate: RATE };
    out.l.resize(n, 0.0);
    out.r.resize(n, 0.0);
    let mut seen = Vec::with_capacity(n / 256 + 1);
    for start in (0..n).step_by(256) {
        let end = (start + 256).min(n);
        let s = side.filter(|s| s.l.len() >= end).map(|s| (&s.l[start..end], &s.r[start..end]));
        rig.run.process(&mut out.l[start..end], &mut out.r[start..end], s, &mut Vec::new());
        seen.push(rig.shared.probe[ask].get());
    }
    out.l.drain(..late);
    out.r.drain(..late);
    (out, seen)
}

/// Levels in dB of a band around a frequency (0 for all of it) in moments of 10 ms.
fn moments(s: &Sound, f: f32) -> Vec<f32> {
    let one = |x: &[f32]| -> Vec<f32> {
        if f == 0.0 {
            return x.to_vec();
        }
        let (mut a, mut b, t) = (Svf::default(), Svf::default(), Tune::q(f, 1.6, RATE));
        x.iter().map(|x| b.tick(a.tick(*x, &t).band * 0.625, &t).band * 0.625).collect()
    };
    let (l, r) = (one(&s.l), one(&s.r));
    let long = (0.010 * RATE) as usize;
    l.chunks(long).zip(r.chunks(long)).map(|(l, r)| mean(l.iter().chain(r).copied())).collect()
}

/// Mean power in dB.
fn mean(x: impl Iterator<Item = f32>) -> f32 {
    let (sum, n) = x.fold((0f64, 0usize), |(s, n), x| (s + (x as f64).powi(2), n + 1));
    10.0 * (sum / n.max(1) as f64).max(1e-14).log10() as f32
}

/// Mean of the power of moments that are given in dB.
fn pool(x: impl Iterator<Item = f32>) -> f32 {
    let (sum, n) = x.fold((0f64, 0usize), |(s, n), x| (s + 10f64.powf(x as f64 / 10.0), n + 1));
    10.0 * (sum / n.max(1) as f64).max(1e-14).log10() as f32
}

fn part(x: &[f32], share: f32) -> f32 {
    let mut s = x.to_vec();
    s.sort_by(f32::total_cmp);
    s[((s.len() - 1) as f32 * share) as usize]
}

/// When the notes or hits of a source begin.
fn hits(from: From) -> Vec<f32> {
    let every = |first: f32, step: f32| (0..).map(|k| first + k as f32 * step).take_while(|t| *t < LONG - 0.12).collect();
    match from {
        From::Kick | From::BassGuitar | From::Sax | From::Lead => every(0.0, 0.5),
        From::Snare | From::Clap => every(0.5, 1.0),
        From::Hats => every(0.0, 0.125),
        From::Pluck | From::Acoustic => every(0.0, 0.25),
        From::Kit | From::Break => every(0.0, 0.5),
        From::Brass => vec![0.0, 0.75, 1.25, 2.0],
        From::Rap | From::Vocals => every(0.0, 1.0 / 6.0),
        From::Strings | From::Pad | From::Choir | From::Cymbals => vec![0.0, 2.0],
        _ => every(0.0, 1.0),
    }
}

/// Everything that can be measured about one sound of a plugin with one source.
struct Heard<'a> {
    from: From,
    input: &'a Sound,
    side: Option<&'a Sound>,
    out: &'a Sound,
    grip: &'a [f32],
    loud: fn(&Sound) -> (f32, f32),
}

impl Heard<'_> {
    fn number(&self, w: Wish) -> f32 {
        let (a, b) = (self.input, self.out);
        let both = |s: &Sound| mean(s.l.iter().chain(&s.r).copied());
        let sum = |s: &Sound, k: f32| mean(s.l.iter().zip(&s.r).map(|(l, r)| 0.5 * (l + k * r)));
        match w {
            Up(f, _) | Down(f, _) | Still(f) => {
                let before = third(a, f);
                assert!(before > -80.0, "{:?} has nothing at {f} Hz", self.from);
                third(b, f) - before
            }
            Grip(..) => -part(self.grip, 0.1),
            Level(..) => both(b) - both(a),
            Crest(..) => 20.0 * (b.peak() / a.peak()).log10() - (both(b) - both(a)),
            Even(..) => {
                // Moments that are long enough for a deep note.
                let long = |s: &Sound| moments(s, 0.0).chunks(4).map(|m| pool(m.iter().copied())).collect::<Vec<f32>>();
                let (x, y) = (long(a), long(b));
                // Pauses do not count.
                let floor = part(&x, 0.95) - 30.0;
                let keep = |v: &[f32]| x.iter().zip(v).filter(|(x, _)| **x > floor).map(|(_, v)| *v).collect::<Vec<_>>();
                let wide = |v: &[f32]| part(v, 0.9) - part(v, 0.1);
                wide(&keep(&x)) - wide(&keep(&y))
            }
            Snap(..) | Tail(..) => {
                let at = hits(self.from);
                let level = |s: &Sound, from: f32, to: f32| {
                    pool(at.iter().filter(|t| **t > 0.05).map(|t| {
                        let s = s.cut(t + from, t + to);
                        mean(s.l.iter().chain(&s.r).copied())
                    }))
                };
                let step = at.windows(2).map(|w| w[1] - w[0]).fold(0.9, f32::min);
                let change = |from: f32, to: f32| level(b, from, to) - level(a, from, to);
                if matches!(w, Snap(..)) {
                    change(0.0, 0.012) - change((0.2 * step).min(0.030), (0.5 * step).min(0.110))
                } else {
                    change(0.4 * step, 0.85 * step) - change(0.0, 0.3 * step)
                }
            }
            Loudest(f, ..) => {
                let (x, y) = (moments(a, f), moments(b, f));
                let line = part(&x, 0.9);
                let pick = |v: &[f32]| pool(x.iter().zip(v).filter(|(x, _)| **x >= line).map(|(_, v)| *v));
                pick(&y) - pick(&x)
            }
            Bows(f, ..) => {
                let side = moments(self.side.expect("a second input"), 0.0);
                let (x, y) = (moments(a, f), moments(b, f));
                let (high, low) = (part(&side, 0.75).max(-60.0), part(&side, 0.35));
                let pick = |v: &[f32], loud: bool| {
                    pool(side.iter().zip(v).filter(|(s, _)| if loud { **s >= high } else { **s <= low }).map(|(_, v)| *v))
                };
                pick(&y, true) - pick(&x, true)
            }
            Breath(..) => {
                let level = |s: &Sound| {
                    pool([1.47f32, 3.17].iter().map(|t| {
                        let s = s.cut(t + 0.04, t + 0.2);
                        mean(s.l.iter().chain(&s.r).copied())
                    }))
                };
                level(b) - level(a)
            }
            Wide(f, ..) => {
                let make = |k: f32| Sound {
                    l: b.l.iter().zip(&b.r).map(|(l, r)| 0.5 * (l + k * r)).collect(),
                    r: vec![0.0; b.l.len()],
                    rate: RATE,
                };
                (third(&make(-1.0), f) - third(&make(1.0), f)).max(-60.0)
            }
            Mono(..) => sum(b, 1.0) - sum(a, 1.0),
            Lean(..) => mean(b.r.iter().copied()) - mean(b.l.iter().copied()),
            Loud(..) => (self.loud)(b).0,
            Peak(_) => (self.loud)(b).1,
        }
    }
}

fn holds(w: Wish, x: f32) -> bool {
    match w {
        Up(_, least) => x >= least,
        Down(_, least) => x <= -least,
        Still(_) => x.abs() <= 1.0,
        Peak(most) => x <= most + 0.1,
        Grip(a, b)
        | Level(a, b)
        | Crest(a, b)
        | Even(a, b)
        | Snap(a, b)
        | Tail(a, b)
        | Breath(a, b)
        | Mono(a, b)
        | Lean(a, b)
        | Loud(a, b) => (a..=b).contains(&x),
        Loudest(_, a, b) | Bows(_, a, b) | Wide(_, a, b) => (a..=b).contains(&x),
    }
}

fn spread<T: Sync, R: Send>(all: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let mut out: Vec<(usize, R)> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..6)
            .map(|_| {
                s.spawn(|| {
                    let mut mine = Vec::new();
                    loop {
                        let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        let Some(x) = all.get(k) else { break mine };
                        mine.push((k, work(x)));
                    }
                })
            })
            .collect();
        threads.into_iter().flat_map(|t| t.join().expect("the sound does not crash")).collect()
    });
    out.sort_by_key(|x| x.0);
    out.into_iter().map(|x| x.1).collect()
}

/// Every sound from `first` on needs a case, here or `elsewhere`, and keeps its wishes.
#[allow(clippy::too_many_arguments)]
pub fn check(
    spec: &'static Spec,
    first: usize,
    elsewhere: &[&str],
    cases: &[Case],
    more: &[(usize, f32)],
    grip: usize,
    loud: fn(&Sound) -> (f32, f32),
) {
    let presets = (spec.presets)();
    let mut faults: Vec<String> = presets[first..]
        .iter()
        .filter(|p| !cases.iter().map(|c| &c.name).chain(elsewhere).any(|n| *n == p.name))
        .map(|p| format!("nobody says what {:?} is for", p.name))
        .collect();
    let show = std::env::var_os("SHOW").is_some();
    let all = spread(cases, |c| {
        let Some(p) = presets.iter().find(|p| p.name == c.name) else {
            return vec![format!("there is no sound {:?}", c.name)];
        };
        let (input, side) = (hear(c.from), c.side.map(hear));
        let (out, seen) = play(spec, p, &input, side.as_deref(), more, grip);
        let heard = Heard { from: c.from, input: &input, side: side.as_deref(), out: &out, grip: &seen, loud };
        let mut faults = Vec::new();
        if !out.is_finite() || out.peak() > 1.12 {
            faults.push(format!("{:?}: peak {:.2}", c.name, out.peak()));
        }
        let mut line = format!("{:?} ({:?})", c.name, c.from);
        for w in c.wishes {
            let x = heard.number(*w);
            line += &format!(" | {w:?} {x:.1}");
            if !holds(*w, x) {
                faults.push(format!("{:?}: {w:?} is {x:.1}", c.name));
            }
        }
        if show {
            println!("{line}");
        }
        faults
    });
    faults.extend(all.into_iter().flatten());
    assert!(faults.is_empty(), "{}, {} faults:\n  {}", spec.name, faults.len(), faults.join("\n  "));
}

/// Music, drums and voices one after the other, and a second input with a kick and a speaker.
fn everything() -> (Sound, Sound) {
    let mut a = Sound { l: Vec::new(), r: Vec::new(), rate: RATE };
    for (from, at, len) in
        [(From::Trap, 0.0, 1.0), (From::Band, 1.0, 1.0), (From::Break, 0.5, 0.5), (From::Vocals, 0.0, 0.75), (From::Choir, 0.5, 0.5)]
    {
        let s = hear(from).cut(at, at + len);
        a.l.extend(&s.l);
        a.r.extend(&s.r);
    }
    let (kick, talk) = (hear(From::Kick), hear(From::Speech));
    let mix = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| 0.7 * a + b).collect();
    let b = Sound { l: mix(&kick.l, &talk.l), r: mix(&kick.r, &talk.r), rate: RATE };
    (a, b)
}

/// Levels in 20 bands and moments of 50 ms, for the middle and the sides.
fn portrait(s: &Sound) -> Vec<f32> {
    let long = (0.05 * RATE) as usize;
    let mut out = Vec::new();
    for k in [1.0f32, -1.0] {
        let x: Vec<f32> = s.l.iter().zip(&s.r).map(|(l, r)| 0.5 * (l + k * r)).collect();
        for b in 0..20 {
            let (mut f, t) = ([Svf::default(); 2], Tune::q(40.0 * 1.37f32.powi(b), 3.0, RATE));
            let y: Vec<f32> = x
                .iter()
                .map(|x| {
                    let y = f[0].tick(*x, &t).band / 3.0;
                    f[1].tick(y, &t).band / 3.0
                })
                .collect();
            out.extend(y.chunks(long).map(|c| mean(c.iter().copied())));
        }
    }
    out
}

/// How different two portraits are, in dB: mostly the shape, a little the level.
fn apart(a: &[f32], b: &[f32]) -> f32 {
    let d: Vec<f32> = a.iter().zip(b).filter(|(a, b)| a.max(**b) > -66.0).map(|(a, b)| a.max(-72.0) - b.max(-72.0)).collect();
    let middle = d.iter().sum::<f32>() / d.len().max(1) as f32;
    let shape = d.iter().map(|x| (x - middle).powi(2)).sum::<f32>() / d.len().max(1) as f32;
    (shape + 0.1 * middle * middle).sqrt()
}

/// Pairs with a sound from `first` on that are nearer than `least`. The music comes in louder by `drive` dB:
/// limiters are all alike while nothing reaches the ceiling.
pub fn near_copies(spec: &'static Spec, first: usize, drive: f32, least: f32) -> Vec<String> {
    let presets = (spec.presets)();
    let (mut a, b) = everything();
    let gain = 10f32.powf(drive / 20.0);
    a.l.iter_mut().chain(&mut a.r).for_each(|x| *x *= gain);
    let faces = spread(&presets, |p| portrait(&play(spec, p, &a, Some(&b), &[], 0).0));
    let mut pairs = Vec::new();
    for i in first..presets.len() {
        for k in 0..i {
            pairs.push((apart(&faces[i], &faces[k]), &presets[i].name, &presets[k].name));
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    pairs.iter().filter(|p| p.0 < least).map(|(d, a, b)| format!("{} {a:?} is like {b:?}, {d:.2} dB", spec.name)).collect()
}
