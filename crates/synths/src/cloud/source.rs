//! What the clouds are made of: long sounds without an end, calculated once for six places of the
//! keyboard. Pads are drawn as a spectrum whose lines are a little wide and whose phases are left
//! to chance, so that nothing ever repeats audibly; bells and drops are struck one by one.

use std::f32::consts::{PI, TAU};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, Weak};
use wright_core::Shared;
use wright_dsp::realfft::RealFftPlanner;
use wright_dsp::realfft::num_complex::Complex32;
use wright_dsp::store::{Pool, is_live};
use wright_dsp::{Rng, db, hz};

pub const RATE: f32 = 48_000.0;
/// Length of a calculated sound: 5.5 seconds, after which it goes on at its beginning.
pub const LONG: usize = 1 << 18;
/// The pads change their colour in this many stations on the way.
const STATIONS: usize = 8;
const FRAME: usize = LONG / STATIONS * 2;
/// The keys for which everything is calculated. Between them it is read faster or slower.
const ROOTS: [f32; 6] = [36.0, 48.0, 60.0, 72.0, 84.0, 96.0];
/// Nothing stands above this, so that reading a little faster stays clean.
const TOP: f32 = 18_500.0;
pub const OWN: [&str; 2] = ["recording 1", "recording 2"];

/// One key range of a sound while it is made. Behind the end stand a few samples of the beginning.
struct Raw {
    data: Vec<f32>,
    len: usize,
    rate: f32,
    root: f32,
}

/// One key range of a sound as it is read: half as large. The numbers are the roots of the values,
/// so that quiet places are as fine as loud ones: what is left out lies 85 to 95 dB below the sound.
pub struct Zone {
    data: Vec<i16>,
    pub len: usize,
    pub rate: f32,
    pub root: f32,
    scale: f32,
}

impl Zone {
    fn new(z: Raw) -> Self {
        let peak = z.data.iter().fold(1e-9f32, |m, x| m.max(x.abs()));
        let fine = i16::MAX as f32;
        let data = z.data.iter().map(|x| ((x.abs() / peak).sqrt().copysign(*x) * fine).round() as i16).collect();
        Self { data, len: z.len, rate: z.rate, root: z.root, scale: peak.sqrt() / fine }
    }

    #[cfg(test)]
    pub fn test(data: Vec<f32>, len: usize) -> Self {
        Self::new(Raw { data, len, rate: RATE, root: 60.0 })
    }

    /// Whether everything is there that can be read up to the end.
    #[inline]
    pub fn is_whole(&self) -> bool {
        self.data.len() >= self.len + 4
    }

    /// What the values of [`Self::four`] and [`Self::columns`] have to be multiplied with.
    #[inline]
    pub fn gain(&self) -> f32 {
        self.scale * self.scale
    }

    /// Four neighbours.
    #[inline]
    pub fn four(&self, at: usize) -> [f32; 4] {
        let raw: [i16; 4] = self.data.get(at..at + 4).and_then(|p| p.first_chunk()).copied().unwrap_or([0; 4]);
        raw.map(|x| x as f32 * (x as f32).abs())
    }

    /// Four neighbours from each of four places: first the first ones of all, then the second ones
    /// and so on. All together, two in one number, because that is quicker.
    #[inline(always)]
    pub fn columns(&self, at: [usize; 4]) -> [[f32; 4]; 4] {
        let pair = |a: i16, b: i16| (a as u16 as u32 | (b as u16 as u32) << 16) as i32;
        let raw: [[i32; 2]; 4] = at.map(|j| match self.data.get(j..j + 4).and_then(|p| p.first_chunk::<4>()) {
            Some([a, b, c, d]) => [pair(*a, *b), pair(*c, *d)],
            None => [0; 2],
        });
        let (one, two) = (raw.map(|r| r[0]), raw.map(|r| r[1]));
        let low = |p: [i32; 4]| p.map(|p| ((p << 16) >> 16) as f32).map(|x| x * x.abs());
        let high = |p: [i32; 4]| p.map(|p| (p >> 16) as f32).map(|x| x * x.abs());
        [low(one), high(one), low(two), high(two)]
    }
}

pub struct Source {
    /// Those that are there. The others are made when a note asks for them.
    zones: Vec<OnceLock<Zone>>,
    outline: OnceLock<[f32; 128]>,
    /// A recording is read at its own pitch, whatever key is played, unless one asks for it.
    pub own: bool,
    /// Length in seconds at the original pitch.
    pub seconds: f32,
    /// Place in the list of calculated sounds.
    which: usize,
    /// One bit for each zone that a note has missed.
    wanted: AtomicU32,
    /// Stands in for a sound that nobody hears: everything about it is known, but it is not made.
    silent: bool,
}

fn there<T>(x: T) -> OnceLock<T> {
    let cell = OnceLock::new();
    let _ = cell.set(x);
    cell
}

impl Source {
    fn finished(zones: Vec<Raw>, outline: [f32; 128], own: bool) -> Self {
        Self {
            seconds: zones[0].len as f32 / zones[0].rate,
            zones: zones.into_iter().map(|z| there(Zone::new(z))).collect(),
            outline: there(outline),
            own,
            which: 0,
            wanted: AtomicU32::new(0),
            silent: false,
        }
    }

    /// A calculated sound of which no zone is there yet.
    fn planned(which: usize, silent: bool) -> Self {
        Self {
            zones: ROOTS.iter().map(|_| OnceLock::new()).collect(),
            outline: OnceLock::new(),
            own: false,
            seconds: LONG as f32 / RATE,
            which,
            wanted: AtomicU32::new(0),
            silent,
        }
    }

    fn silence() -> Self {
        Self::finished(vec![Raw { data: vec![0.0; 68], len: 64, rate: RATE, root: 60.0 }], [0.0; 128], false)
    }

    /// The zone for a pitch, and how fast it has to be read there, in samples for each second.
    #[inline]
    pub fn at(&self, pitch: f32) -> (usize, f32) {
        // Of recordings there are copies at half the rate, one after the other, so that high notes
        // do not fold back.
        let k = if self.own { ((pitch - 63.0) / 12.0).ceil() } else { number_at(pitch) };
        let k = k.clamp(0.0, (self.zones.len() - 1) as f32) as usize;
        let k = if self.silent || self.zones[k].get().is_some() { k } else { self.missing(k) };
        let (rate, root) = self.zones[k].get().map_or_else(|| (2.0 * RATE, root(self.which, k)), |z| (z.rate, z.root));
        (k, rate * ((pitch - root) / 12.0).exp2())
    }

    /// Samples in this zone, also if it is not there.
    #[inline]
    pub fn len(&self, k: usize) -> usize {
        self.zones[k].get().map_or(2 * LONG, |z| z.len)
    }

    /// The zone with this number. A grain can ask for one that no note has asked for, if it began
    /// with another sound: while somebody plays it gets the next one, else its own. None if this
    /// sound is only planned.
    #[inline]
    pub fn zone(&self, k: usize) -> Option<&Zone> {
        let k = k.min(self.zones.len() - 1);
        self.zones[k].get().or_else(|| self.instead(k))
    }

    #[cold]
    fn instead(&self, k: usize) -> Option<&Zone> {
        if self.silent {
            return None;
        }
        if !is_live() {
            self.fill(1 << k);
        }
        self.zones[k].get().or_else(|| self.nearest(k).and_then(|k| self.zones[k].get()))
    }

    fn nearest(&self, k: usize) -> Option<usize> {
        (0..self.zones.len()).filter(|j| self.zones[*j].get().is_some()).min_by_key(|j| j.abs_diff(k))
    }

    /// Before the sound starts and in files the zone is made here. While somebody plays, the next
    /// one stands in for it until it is there.
    #[cold]
    fn missing(&self, k: usize) -> usize {
        if !is_live() {
            self.fill(1 << k);
            return k;
        }
        self.wanted.fetch_or(1 << k, Relaxed);
        self.nearest(k).unwrap_or(k)
    }

    /// The zones that notes have missed, for the next order.
    pub fn wanted(&self) -> f32 {
        self.wanted.load(Relaxed) as f32
    }

    /// Makes what is not there yet of these zones, two side by side: each takes 5 MB for a moment.
    fn fill(&self, zones: u32) {
        let missing: Vec<usize> = (0..self.zones.len()).filter(|k| zones >> k & 1 == 1 && self.zones[*k].get().is_none()).collect();
        for two in missing.chunks(2) {
            std::thread::scope(|s| {
                for k in two.iter().copied() {
                    s.spawn(move || {
                        let raw = make(self.which, k);
                        if k == MIDDLE {
                            let _ = self.outline.set(outline(&raw));
                        }
                        let _ = self.zones[k].set(Zone::new(splined(raw)));
                    });
                }
            });
        }
    }
}

/// The zone whose sound the window shows.
const MIDDLE: usize = 2;

fn number_at(pitch: f32) -> f32 {
    ((pitch - ROOTS[0] + 8.0) / 12.0).floor()
}

/// The first of the four zones that are made for the start, for a sound that is moved by so many
/// semitones: the keys from 40 to 88. The rest comes with the first note that needs it.
pub fn first_zone(semitones: f32) -> f32 {
    number_at(40.0 + semitones).clamp(0.0, 2.0)
}

/// The spectrum of a station while it is drawn: power for each line of the transform.
struct Sheet<'a> {
    power: &'a mut [f32],
    /// Power of lines that keep their phase from station to station. A narrow partial of a low
    /// note is hardly more than one line; with a new phase at every station it would slide by up
    /// to 0.7 Hz on the way there, and a cloud that stays at such a place would be out of tune.
    still: &'a mut [f32],
    f0: f32,
}

const BIN: f32 = RATE / FRAME as f32;

impl Sheet<'_> {
    /// A partial with a width in cents.
    fn tone(&mut self, f: f32, amp: f32, cents: f32) {
        if f > TOP || amp < 1e-6 || f < 15.0 {
            return;
        }
        let w = (f * cents * 0.000_577_6 / BIN).max(0.7);
        let c = f / BIN;
        let (from, to) = ((c - 3.0 * w).max(1.0) as usize, ((c + 3.0 * w) as usize + 1).min(self.power.len() - 1));
        let g = amp * amp / (w * PI.sqrt());
        for (k, p) in self.power[from..=to].iter_mut().enumerate() {
            let x = ((from + k) as f32 - c) / w;
            *p += g * (-x * x).exp();
        }
        let share = (1.7 - w).clamp(0.0, 1.0);
        let k = c.round() as usize;
        if share > 0.0 && (from..=to).contains(&k) {
            let x = (k as f32 - c) / w;
            let p = share * g * (-x * x).exp();
            self.power[k] = (self.power[k] - p).max(0.0);
            self.still[k] += p;
        }
    }

    /// Partials of the note, with their strength given by number and frequency.
    fn tones(&mut self, cents: f32, amp: impl Fn(f32, f32) -> f32) {
        let mut n = 1.0;
        while n * self.f0 < TOP && n < 400.0 {
            let f = n * self.f0;
            // Higher partials of a group are wider in Hz, but not without limit in cents.
            self.tone(f, amp(n, f), cents);
            n += 1.0;
        }
    }

    /// Noise with a loudness for each frequency.
    fn noise(&mut self, amp: impl Fn(f32) -> f32) {
        let top = (TOP / BIN) as usize;
        for (k, p) in self.power.iter_mut().enumerate().take(top).skip(4) {
            let a = amp(k as f32 * BIN);
            *p += a * a * 0.02;
        }
    }
}

/// A hill over the frequencies, in octaves.
fn hill(f: f32, at: f32, octaves: f32) -> f32 {
    let x = (f / at).log2() / octaves;
    (-x * x).exp()
}

/// Formants of a singer: frequency, width in Hz and strength in dB. a, o, u, e, i, and closed lips.
const VOWELS: [[(f32, f32, f32); 5]; 6] = [
    [(730.0, 90.0, 0.0), (1150.0, 110.0, -4.0), (2800.0, 140.0, -14.0), (3400.0, 160.0, -18.0), (4950.0, 220.0, -28.0)],
    [(450.0, 80.0, 0.0), (800.0, 90.0, -7.0), (2830.0, 130.0, -21.0), (3500.0, 150.0, -25.0), (4950.0, 200.0, -34.0)],
    [(325.0, 60.0, 0.0), (700.0, 80.0, -13.0), (2530.0, 170.0, -30.0), (3500.0, 180.0, -35.0), (4950.0, 200.0, -45.0)],
    [(430.0, 70.0, 0.0), (1900.0, 110.0, -11.0), (2700.0, 140.0, -13.0), (3300.0, 170.0, -18.0), (4950.0, 200.0, -30.0)],
    [(290.0, 60.0, 0.0), (2150.0, 100.0, -14.0), (2950.0, 130.0, -14.0), (3600.0, 160.0, -20.0), (4950.0, 200.0, -30.0)],
    [(260.0, 70.0, 0.0), (1050.0, 160.0, -30.0), (2300.0, 200.0, -38.0), (3400.0, 220.0, -46.0), (4950.0, 260.0, -56.0)],
];

fn vowel(f: f32, v: usize) -> f32 {
    VOWELS[v % 6]
        .iter()
        .map(|(c, w, a)| {
            let x = (f - c) / (w * 1.3);
            db(*a) / (1.0 + x * x).sqrt().powf(1.6)
        })
        .sum()
}

/// From one vowel to the next along a list, `t` from 0 to 1 and around.
fn words(f: f32, list: &[usize], t: f32) -> f32 {
    let x = t * list.len() as f32;
    let (i, r) = (x as usize, x.fract());
    let r = r * r * (3.0 - 2.0 * r);
    vowel(f, list[i % list.len()]) * (1.0 - r) + vowel(f, list[(i + 1) % list.len()]) * r
}

/// Waves up and down once around the whole length.
fn tide(t: f32, turns: f32, shift: f32) -> f32 {
    0.5 + 0.5 * ((t * turns + shift) * TAU).sin()
}

type Pad = fn(&mut Sheet, f32);

fn choir(s: &mut Sheet, list: &[usize], t: f32, breath: f32) {
    let f0 = s.f0;
    // The voices of women and men reach different heights; formants follow a little.
    let shift = (f0 / 260.0).powf(0.16);
    s.tones(16.0, |n, f| words(f / shift, list, t) * n.powf(-0.55));
    s.noise(|f| breath * 0.35 * words(f / shift, list, t) * (f / 3000.0).min(1.0));
}

fn bowed(s: &mut Sheet, bright: f32, bow: f32, cents: f32) {
    // The body of the instruments: hills that stay where they are for every note.
    let body = |f: f32| 0.35 + hill(f, 290.0, 0.35) + 0.8 * hill(f, 480.0, 0.3) + 0.55 * hill(f, 1100.0, 0.5) + 0.7 * hill(f, 2600.0, 0.6);
    s.tones(cents, |n, f| body(f) / n * (1.0 + (f / (2500.0 * bright)).powi(2)).recip().sqrt() * (0.25 + (PI * n * 0.13).sin().abs()));
    s.noise(|f| bow * 0.12 * hill(f, 3400.0, 1.2) * body(f));
}

fn glass(s: &mut Sheet, list: &[(f32, f32)], cents: f32) {
    for (r, a) in list {
        s.tone(s.f0 * r, *a, cents);
    }
}

enum What {
    Pad(Pad),
    /// Struck sounds: how long one rings, how many there are, and the partials: ratio, loudness,
    /// share of the ringing time. The last number is the noise of the hammer.
    Hits {
        ring: f32,
        count: usize,
        parts: &'static [(f32, f32, f32)],
        thud: f32,
    },
    Drops,
    Rain,
}
use What::*;

/// Name, how the sound is made.
const ALL: &[(&str, What)] = &[
    ("Choir, open to closed", Pad(|s, t| choir(s, &[0, 1, 2, 1], t, 0.15))),
    ("Choir, wandering words", Pad(|s, t| choir(s, &[2, 0, 3, 1, 4, 0, 1, 3], t, 0.2))),
    ("Choir, humming", Pad(|s, t| choir(s, &[5, 5, 2, 5], t, 0.04))),
    (
        "Boys in the dome",
        Pad(|s, t| {
            let f0 = s.f0;
            s.tones(9.0, |n, f| words(f / 1.18, &[2, 1, 0, 1], t) * n.powf(-0.9));
            s.noise(|f| 0.10 * hill(f, 2.0 * f0 + 2200.0, 1.0));
        }),
    ),
    (
        "Crowd of whispers",
        Pad(|s, t| {
            let list = [0, 4, 1, 3, 2, 0, 3, 4];
            s.noise(|f| words(f, &list, t) * (0.2 + (f / 1500.0).min(1.6)));
            s.tones(60.0, |n, f| 0.05 * words(f, &list, t) / n);
        }),
    ),
    ("Slow strings", Pad(|s, t| bowed(s, 0.8 + 0.9 * tide(t, 1.0, 0.0), 0.5, 20.0))),
    (
        "Strings near the bridge",
        Pad(|s, t| {
            bowed(s, 3.4, 1.2 + tide(t, 2.0, 0.2), 14.0);
            let f0 = s.f0;
            s.tones(14.0, |n, f| 0.10 * hill(f, 3200.0 + 900.0 * tide(t, 1.0, 0.0), 0.7) * (n * f0 / 900.0).min(1.0));
        }),
    ),
    ("Muted strings", Pad(|s, t| bowed(s, 0.28 + 0.15 * tide(t, 1.0, 0.4), 0.25, 24.0))),
    (
        "Flageolets",
        Pad(|s, t| {
            for (k, n) in [2.0f32, 3.0, 4.0, 5.0, 6.0, 8.0].into_iter().enumerate() {
                let a = tide(t, 1.0 + (k % 3) as f32, k as f32 * 0.37);
                s.tone(s.f0 * n, a * a / (1.0 + 0.6 * k as f32), 10.0);
            }
            s.tone(s.f0, 0.25, 8.0);
            s.noise(|f| 0.05 * hill(f, 4200.0, 1.0));
        }),
    ),
    (
        "Low reeds",
        Pad(|s, t| {
            let w = 0.6 + 0.4 * tide(t, 2.0, 0.0);
            s.tones(9.0, |n, f| if n % 2.0 > 0.5 { 1.0 } else { 0.35 } / n.powf(0.8) * w.powf(0.15 * n) * (0.4 + hill(f, 700.0, 0.9) + 0.4 * hill(f, 2100.0, 0.6)));
        }),
    ),
    (
        "Warm brass far away",
        Pad(|s, t| {
            let b = 700.0 + 1500.0 * tide(t, 1.0, 0.7).powi(2);
            s.tones(13.0, |n, f| (1.0 / (1.0 + (f / b).powi(3))) * n.powf(-0.35) * (0.5 + hill(f, 900.0, 1.0)));
        }),
    ),
    (
        "Church organ",
        Pad(|s, t| {
            let stops = [(0.5f32, 0.5f32), (1.0, 1.0), (2.0, 0.8), (3.0, 0.35), (4.0, 0.55), (6.0, 0.22), (8.0, 0.4)];
            for (k, (r, a)) in stops.into_iter().enumerate() {
                let a = a * (0.55 + 0.45 * tide(t, 1.0 + (k % 2) as f32, k as f32 * 0.21));
                for n in 1..7 {
                    s.tone(s.f0 * r * n as f32, a / (n as f32).powf(1.5), 3.0);
                }
            }
            s.noise(|f| 0.04 * hill(f, 1800.0, 1.0));
        }),
    ),
    (
        "Harmonium",
        Pad(|s, t| {
            let c = 1400.0 + 700.0 * tide(t, 2.0, 0.0);
            s.tones(5.0, |n, f| n.powf(-0.7) * (0.3 + hill(f, c, 0.6) + 0.6 * hill(f, 480.0, 0.7)));
        }),
    ),
    (
        "Glass harp",
        Pad(|s, t| {
            let a = tide(t, 1.0, 0.0);
            glass(s, &[(1.0, 1.0), (2.32, 0.10 + 0.22 * a), (4.25, 0.05 + 0.12 * (1.0 - a)), (6.63, 0.03)], 3.0);
            s.noise(|f| 0.03 * hill(f, 5000.0, 0.8));
        }),
    ),
    (
        "Bowed glass",
        Pad(|s, t| {
            let a = tide(t, 2.0, 0.1);
            glass(s, &[(1.0, 0.8), (2.0, 0.25), (2.756, 0.6 * a), (5.404, 0.45 * (1.0 - a)), (8.93, 0.22 * a), (13.34, 0.12)], 7.0);
        }),
    ),
    (
        "Singing bowls",
        Pad(|s, t| {
            let a = tide(t, 1.0, 0.3);
            glass(s, &[(1.0, 1.0), (1.006, 0.8), (2.71, 0.5 * a + 0.1), (2.722, 0.4), (5.15, 0.3 * (1.0 - a)), (8.2, 0.12 * a)], 1.5);
        }),
    ),
    (
        "Bowed bells",
        Pad(|s, t| {
            let a = tide(t, 1.0, 0.0);
            let b = tide(t, 3.0, 0.5);
            glass(
                s,
                &[
                    (0.5, 0.5),
                    (1.0, 0.9),
                    (1.183, 0.45 * a + 0.1),
                    (1.506, 0.3 * b),
                    (2.0, 0.6),
                    (2.514, 0.25 * a),
                    (3.01, 0.22 * b),
                    (4.17, 0.16),
                    (5.43, 0.10 * a),
                ],
                4.0,
            );
        }),
    ),
    (
        "Gongs from below",
        Pad(|s, t| {
            let mut r = Rng::new(77);
            for k in 0..46 {
                let f = s.f0 * 0.5 * (1.0 + 0.41 * k as f32 + 0.3 * r.unit());
                let a = tide(t, 1.0 + (k % 3) as f32, 0.13 * k as f32);
                s.tone(f, a / (1.0 + 0.16 * k as f32), 8.0);
            }
        }),
    ),
    (
        "Wind over bottles",
        Pad(|s, t| {
            let f0 = s.f0;
            s.tone(f0, 0.7, 14.0);
            s.tone(3.0 * f0, 0.12, 20.0);
            let w = 0.35 + 0.5 * tide(t, 1.0, 0.0);
            s.noise(|f| 1.4 * hill(f, f0, 0.10 + 0.12 * w) + 0.35 * w * hill(f, 3.0 * f0, 0.2) + 0.05 * hill(f, 2600.0, 1.3));
        }),
    ),
    (
        "Sea",
        Pad(|s, t| {
            let w = tide(t, 1.0, 0.0).powi(2);
            s.noise(|f| (300.0 / (f + 120.0)).powf(1.2 - 0.6 * w) * (0.35 + w) + 0.25 * w * hill(f, 5200.0, 1.2));
        }),
    ),
    (
        "Breath",
        Pad(|s, t| {
            let c = 900.0 + 1800.0 * tide(t, 1.0, 0.0);
            let f0 = s.f0;
            s.noise(|f| hill(f, c, 0.5) + 0.7 * hill(f, 2.6 * c, 0.4) + 0.5 * hill(f, f0, 0.08) + 0.35 * hill(f, 2.0 * f0, 0.07));
        }),
    ),
    (
        "Warm saws",
        Pad(|s, t| {
            let c = 900.0 + 4200.0 * tide(t, 1.0, 0.75).powi(2);
            s.tones(15.0, |n, f| 1.0 / n / (1.0 + (f / c).powi(4)).sqrt());
        }),
    ),
    (
        "Hollow squares",
        Pad(|s, t| {
            let w = 0.5 - 0.38 * tide(t, 1.0, 0.75);
            s.tones(12.0, |n, f| (PI * n * w).sin().abs() / n / (1.0 + (f / 5200.0).powi(2)).sqrt());
        }),
    ),
    (
        "Soft sines",
        Pad(|s, t| {
            let a = tide(t, 1.0, 0.0);
            glass(s, &[(1.0, 1.0), (2.0, 0.35 * a), (3.0, 0.22 * (1.0 - a)), (0.5, 0.35)], 11.0);
        }),
    ),
    (
        "Glowing wires",
        Pad(|s, t| {
            for k in 1..34 {
                let n = k as f32;
                let f = s.f0 * n * (1.0 + 0.0009 * n * n).sqrt();
                let a = hill(n, 2.0 + 17.0 * tide(t, 1.0, 0.75), 0.6) + 0.2 / n;
                s.tone(f, a, 4.0);
            }
        }),
    ),
    (
        "Two worlds",
        Pad(|s, t| {
            let a = tide(t, 1.0, 0.75);
            let f0 = s.f0;
            s.tones(12.0, |n, f| (1.0 - a) * words(f, &[1, 0], 0.4) * n.powf(-0.5));
            glass(s, &[(1.0, 0.5 * a), (2.756, 0.5 * a), (5.404, 0.35 * a), (8.93, 0.2 * a)], 5.0);
            s.noise(|f| 0.15 * a * hill(f, 6.0 * f0, 0.7));
        }),
    ),
    (
        "Old radio",
        Pad(|s, t| {
            let c = 1100.0 + 900.0 * tide(t, 3.0, 0.0);
            s.tones(22.0, |n, f| n.powf(-0.4) * hill(f, c, 0.55));
            s.noise(|f| 0.35 * hill(f, 1700.0, 0.7) + 0.08 * hill(f, 6000.0, 1.0));
        }),
    ),
    (
        "Engine under the floor",
        Pad(|s, t| {
            let c = 180.0 + 500.0 * tide(t, 2.0, 0.0);
            s.tones(26.0, |n, f| (0.5 + 0.5 * (n * 2.399).sin()) * hill(f, c, 1.2));
            s.noise(|f| 0.3 * hill(f, c * 1.7, 0.9));
        }),
    ),
    (
        "Bells in the valley",
        Hits {
            ring: 3.2,
            count: 7,
            thud: 0.02,
            parts: &[
                (0.5, 0.45, 1.6),
                (1.0, 0.8, 1.0),
                (1.183, 0.55, 0.75),
                (1.506, 0.35, 0.6),
                (2.0, 0.9, 0.55),
                (2.514, 0.3, 0.38),
                (2.662, 0.25, 0.33),
                (3.011, 0.35, 0.3),
                (4.166, 0.28, 0.2),
                (5.433, 0.2, 0.14),
                (6.796, 0.14, 0.1),
                (8.215, 0.1, 0.07),
            ],
        },
    ),
    (
        "Music box",
        Hits { ring: 1.1, count: 14, thud: 0.05, parts: &[(1.0, 1.0, 1.0), (2.0, 0.15, 0.8), (6.267, 0.28, 0.3), (17.55, 0.09, 0.1)] },
    ),
    (
        "Glass taps",
        Hits {
            ring: 0.6,
            count: 20,
            thud: 0.10,
            parts: &[(1.0, 1.0, 1.0), (2.32, 0.55, 0.7), (4.25, 0.35, 0.45), (6.63, 0.2, 0.3), (9.38, 0.12, 0.2)],
        },
    ),
    (
        "Felt hammers",
        Hits {
            ring: 2.2,
            count: 9,
            thud: 0.12,
            parts: &[
                (1.0, 1.0, 1.0),
                (2.001, 0.55, 0.8),
                (3.004, 0.32, 0.62),
                (4.01, 0.18, 0.5),
                (5.02, 0.11, 0.4),
                (6.034, 0.07, 0.32),
                (7.054, 0.04, 0.26),
                (8.08, 0.03, 0.2),
            ],
        },
    ),
    (
        "Harp strings",
        Hits {
            ring: 1.5,
            count: 12,
            thud: 0.06,
            parts: &[
                (1.0, 0.9, 1.0),
                (2.0, 0.7, 0.75),
                (3.001, 0.5, 0.55),
                (4.002, 0.3, 0.4),
                (5.004, 0.28, 0.32),
                (6.007, 0.18, 0.26),
                (7.011, 0.12, 0.2),
                (8.016, 0.1, 0.17),
                (9.022, 0.08, 0.14),
                (10.03, 0.06, 0.12),
            ],
        },
    ),
    ("Wooden bars", Hits { ring: 0.35, count: 22, thud: 0.2, parts: &[(1.0, 1.0, 1.0), (3.93, 0.4, 0.3), (9.2, 0.14, 0.12)] }),
    ("Drops", Drops),
    ("Rain and wires", Rain),
];

/// Names for the parameter: the calculated sounds, then the player's own two.
pub const NAMES: &[&str] = &{
    let mut out = [""; ALL.len() + 2];
    let mut k = 0;
    while k < ALL.len() {
        out[k] = ALL[k].0;
        k += 1;
    }
    out[k] = "Your recording 1";
    out[k + 1] = "Your recording 2";
    out
};

pub fn number(name: &str) -> f32 {
    NAMES.iter().position(|n| *n == name).unwrap_or_else(|| panic!("there is no source {name:?}")) as f32
}

/// The frequency next to a key that falls onto a line of the transform, and its note number. With
/// it the partials stand evenly around their place, and low notes are in tune too.
fn on_line(root: f32) -> (f32, f32) {
    let f = (hz(root) / BIN).round() * BIN;
    (f, 69.0 + 12.0 * (f / 440.0).log2())
}

fn pad(draw: Pad, root: f32, seed: u32) -> Vec<f32> {
    let mut plan = RealFftPlanner::<f32>::new();
    let back = plan.plan_fft_inverse(FRAME);
    let mut rng = Rng::new(seed);
    let mut out = vec![0f32; LONG];
    let mut power = vec![0f32; FRAME / 2 + 1];
    let mut still = power.clone();
    let mut dice = Rng::new(seed ^ 0x5eed);
    let phases: Vec<f32> = power.iter().map(|_| TAU * dice.unit()).collect();
    let (mut bins, mut time) = (back.make_input_vec(), back.make_output_vec());
    for k in 0..STATIONS {
        power.fill(0.0);
        still.fill(0.0);
        draw(&mut Sheet { power: &mut power, still: &mut still, f0: on_line(root).0 }, k as f32 / STATIONS as f32);
        for (b, p) in bins.iter_mut().zip(&power) {
            // A phase from the dice for every line.
            let a = TAU * rng.unit();
            *b = Complex32::new(a.cos(), a.sin()) * p.sqrt();
        }
        bins[0] = Complex32::default();
        bins[FRAME / 2] = Complex32::default();
        let _ = back.process(&mut bins, &mut time);
        // Stations have nothing to do with each other, so their powers have to add up to one.
        let start = (k * FRAME / 2 + LONG - FRAME / 4) % LONG;
        for (i, y) in time.iter().enumerate() {
            out[(start + i) % LONG] += y * (PI * (i as f32 + 0.5) / FRAME as f32).sin();
        }
        if still.iter().all(|p| *p == 0.0) {
            continue;
        }
        // These go on from station to station, so their loudness has to add up to one.
        for (i, (b, p)) in bins.iter_mut().zip(&still).enumerate() {
            let a = phases[i] + if i * k % 2 == 1 { PI } else { 0.0 };
            *b = Complex32::new(a.cos(), a.sin()) * p.sqrt();
        }
        bins[0] = Complex32::default();
        bins[FRAME / 2] = Complex32::default();
        let _ = back.process(&mut bins, &mut time);
        for (i, y) in time.iter().enumerate() {
            out[(start + i) % LONG] += y * (PI * (i as f32 + 0.5) / FRAME as f32).sin().powi(2);
        }
    }
    out
}

fn ring(out: &mut [f32], from: usize, f: f32, amp: f32, t60: f32, phase: f32) {
    if f > TOP || t60 <= 0.0 {
        return;
    }
    // Two numbers turn around each other and shrink: a ringing partial.
    let w = TAU * f / RATE;
    let d = (-6.9 / (t60 * RATE)).exp();
    let (c, s) = (d * w.cos(), d * w.sin());
    let (mut x, mut y) = (amp * phase.cos(), amp * phase.sin());
    let n = ((t60 * 1.35 * RATE) as usize).min(out.len());
    let soft = (0.0012 * RATE) as usize;
    for i in 0..n {
        let g = if i < soft { i as f32 / soft as f32 } else { 1.0 };
        out[(from + i) % LONG] += y * g;
        (x, y) = (x * c - y * s, x * s + y * c);
    }
}

fn hits(ring_for: f32, count: usize, parts: &[(f32, f32, f32)], thud: f32, root: f32, seed: u32) -> Vec<f32> {
    let mut rng = Rng::new(seed);
    let mut out = vec![0f32; LONG];
    let f0 = hz(root);
    // Small things ring shorter.
    let ring_for = ring_for * (261.6 / f0).powf(0.45);
    for k in 0..count {
        let from = ((k as f32 + 0.35 * rng.both()) / count as f32 * LONG as f32).rem_euclid(LONG as f32) as usize;
        let hard = 0.55 + 0.45 * rng.unit();
        for (r, a, t) in parts {
            let a = a * hard.powf(0.5 + 0.35 * r.log2().max(0.0)) * (0.75 + 0.25 * rng.unit());
            ring(&mut out, from, f0 * r * (1.0 + 0.0008 * rng.both()), a, ring_for * t, TAU * rng.unit());
        }
        let mut low = 0.0;
        for i in 0..(0.03 * RATE) as usize {
            let t = i as f32 / (0.03 * RATE);
            low += (rng.both() - low) * 0.35;
            out[(from + i) % LONG] += 6.0 * thud * hard * low * (1.0 - t) * (1.0 - t) * (t * 30.0).min(1.0);
        }
    }
    out
}

fn drops(root: f32, seed: u32) -> Vec<f32> {
    let mut rng = Rng::new(seed);
    let mut out = vec![0f32; LONG];
    let f0 = hz(root);
    for k in 0..30 {
        let from = ((k as f32 + rng.unit()) / 30.0 * LONG as f32) as usize;
        // A bubble closes and its tone rises while it does.
        let f = f0 * [1.0, 1.5, 2.0, 2.0, 3.0, 4.0][(rng.bits() >> 8) as usize % 6];
        let (long, amp) = (0.05 + 0.12 * rng.unit(), 0.4 + 0.6 * rng.unit());
        let rise = 0.15 + 0.5 * rng.unit();
        let mut turn = 0.0;
        let n = (long * RATE) as usize;
        for i in 0..n {
            let t = i as f32 / n as f32;
            turn += f * (1.0 + rise * t * t) / RATE;
            out[(from + i) % LONG] += amp * (TAU * turn).sin() * (1.0 - t).powi(2) * (t * 60.0).min(1.0);
        }
    }
    out
}

fn rain(root: f32, seed: u32) -> Vec<f32> {
    let mut rng = Rng::new(seed);
    let mut out = pad(
        |s, t| {
            let w = 0.6 + 0.4 * tide(t, 2.0, 0.0);
            s.noise(|f| 0.10 * w * hill(f, 4800.0, 1.4));
        },
        root,
        seed,
    );
    let mean = (out.iter().map(|x| x * x).sum::<f32>() / LONG as f32).sqrt();
    out.iter_mut().for_each(|x| *x *= 0.05 / mean);
    let f0 = hz(root);
    for _ in 0..150 {
        // Drops on thin wires that are tuned to the note.
        let n = [1.0f32, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0][(rng.bits() >> 8) as usize % 7];
        let from = (rng.bits() >> 4) as usize % LONG;
        ring(&mut out, from, f0 * n, 0.5 * rng.unit().powi(2) / n.sqrt(), 0.12 + 0.3 * rng.unit(), 0.0);
    }
    out
}

fn finish(mut data: Vec<f32>, rate: f32, root: f32) -> Raw {
    let len = data.len();
    let mean = data.iter().sum::<f32>() / len as f32;
    let power = (data.iter().map(|x| (x - mean).powi(2)).sum::<f32>() / len as f32).sqrt().max(1e-6);
    // Single strokes have high peaks; they may be softer on average.
    let peak = data.iter().fold(0f32, |m, x| m.max((x - mean).abs())).max(1e-6);
    let g = (0.2 / power).min(1.1 / peak);
    data.iter_mut().for_each(|x| *x = (*x - mean) * g);
    data.extend_from_within(..4);
    Raw { data, len, rate, root }
}

/// The same loop with twice as many samples. Reading between samples leaves mirror images of
/// everything high, and a zone that is read faster folds them down between the partials; with
/// twice the samples they are far weaker.
fn finer(data: &[f32]) -> Vec<f32> {
    let n = data.len();
    let mut plan = RealFftPlanner::<f32>::new();
    let (there, back) = (plan.plan_fft_forward(n), plan.plan_fft_inverse(2 * n));
    let (mut time, mut lines) = (data.to_vec(), there.make_output_vec());
    let _ = there.process(&mut time, &mut lines);
    lines[n / 2] = Complex32::default();
    lines.resize(n + 1, Complex32::default());
    let mut out = back.make_output_vec();
    let _ = back.process(&mut lines, &mut out);
    out.iter_mut().for_each(|x| *x /= n as f32);
    out
}

/// Turns the samples of a loop into the weights of the cubic spline that goes through them, which
/// is what the grains read: with the same four values it leaves mirror images 20 dB weaker than a
/// curve that is laid through the samples themselves.
fn splined(mut z: Raw) -> Raw {
    const POLE: f32 = -0.267_949_2;
    let n = z.len;
    let d = &mut z.data[..n];
    // It is a loop, so what comes before the beginning is the end.
    let mut y = 0.0;
    for x in &d[n.saturating_sub(24)..] {
        y = x + POLE * y;
    }
    for x in d.iter_mut() {
        y = *x + POLE * y;
        *x = y;
    }
    let mut y = 0.0;
    for x in d[..n.min(24)].iter().rev() {
        y = POLE * (y - x);
    }
    for x in d.iter_mut().rev() {
        y = POLE * (y - *x);
        *x = 6.0 * y;
    }
    z.data.copy_within(..4, n);
    z
}

fn outline(z: &Raw) -> [f32; 128] {
    let n = z.len / 128;
    let mut out: [f32; 128] =
        std::array::from_fn(|k| (z.data[k * n..(k + 1) * n].iter().map(|x| x * x).sum::<f32>() / n.max(1) as f32).sqrt());
    let top = out.iter().fold(1e-6f32, |m, x| m.max(*x));
    out.iter_mut().for_each(|x| *x /= top);
    out
}

/// Makes one zone of a calculated sound, not yet as a spline.
fn make(which: usize, k: usize) -> Raw {
    let (root, seed) = (ROOTS[k], (which * 100 + k) as u32 * 7919 + 13);
    let data = match &ALL[which].1 {
        Pad(draw) => pad(*draw, root, seed),
        Hits { ring, count, parts, thud } => hits(*ring, *count, parts, *thud, root, (which * 100) as u32 * 7919 + 13),
        Drops => drops(root, seed),
        Rain => rain(root, seed),
    };
    finish(finer(&data), 2.0 * RATE, self::root(which, k))
}

/// The pitch at which a zone of a calculated sound was made.
fn root(which: usize, k: usize) -> f32 {
    if let Pad(_) = &ALL[which].1 { on_line(ROOTS[k]).1 } else { ROOTS[k] }
}

/// A recording of the player, with copies at lower rates for high notes.
pub fn own(raw: &[f32]) -> Source {
    let [l, r] = wright_core::audio::at_rate(raw, RATE);
    if l.len() < 2048 {
        return Source::silence();
    }
    let mut data: Vec<f32> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect();
    // The end runs into the beginning, so that a grain across the seam does not click.
    let seam = (data.len() / 16).min(4800);
    let n = data.len() - seam;
    for i in 0..seam {
        let t = i as f32 / seam as f32;
        data[i] = data[i] * t.sqrt() + data[n + i] * (1.0 - t).sqrt();
    }
    data.truncate(n);
    let mut zones = vec![finish(data, RATE, 60.0)];
    while zones.len() < 4 {
        let last = &zones[zones.len() - 1];
        let half: Vec<f32> = (0..last.len / 2)
            .map(|k| {
                // A short filter before every second sample is left out.
                (-15i32..=15)
                    .map(|j| {
                        let x = j as f32 / 2.0;
                        let sinc = if j == 0 { 1.0 } else { (PI * x).sin() / (PI * x) };
                        let w = 0.5 + 0.5 * (PI * j as f32 / 16.0).cos();
                        0.5 * 0.96 * sinc * w * last.data[(2 * k as i32 + j).rem_euclid(last.len as i32) as usize]
                    })
                    .sum()
            })
            .collect();
        let len = half.len();
        let mut half = half;
        half.extend_from_within(..4);
        zones.push(Raw { data: half, len, rate: last.rate * 0.5, root: 60.0 });
    }
    let outline = outline(&zones[0]);
    Source::finished(zones.into_iter().map(splined).collect(), outline, true)
}

static CACHE: Mutex<Vec<(u64, Weak<Source>)>> = Mutex::new(Vec::new());

/// Silence, as long as nothing else is there. The clouds already wander through it, and very
/// quickly, because it is so short. That decides where they are when their sound comes.
pub fn nothing() -> Arc<Source> {
    static NONE: Pool<(), Source> = Pool::new();
    NONE.get((), Source::silence)
}

/// The number in the order for a sound that nobody hears. Of calculated ones only the measures are
/// needed, so that its cloud can come back at any time.
pub fn unheard(which: f32) -> f32 {
    if (which as usize) < ALL.len() { -1.0 - which } else { which }
}

/// The sound with this number. Several windows and layers share what is already there.
/// `first` is the first of four zones that have to be there, `wanted` has a bit for each further one.
pub fn get(which: f32, first: f32, wanted: f32, shared: &Shared) -> Arc<Source> {
    if which < 0.0 {
        static PLANNED: Pool<usize, Source> = Pool::new();
        let which = (-1.0 - which) as usize;
        return PLANNED.get(which, || Source::planned(which, true));
    }
    let which = which as usize;
    let zones = 0b1111 << first as u32 | 1 << MIDDLE | wanted as u32;
    let raw = if which >= ALL.len() { shared.array(OWN[(which - ALL.len()).min(1)]).unwrap_or_default() } else { Vec::new() };
    let key = if which < ALL.len() {
        which as u64
    } else {
        raw.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ x.to_bits() as u64).wrapping_mul(0x0100_0000_01b3)) | 1 << 63
    };
    let find = || {
        let mut all = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
        all.retain(|c| c.1.strong_count() > 0);
        all.iter().find(|c| c.0 == key).and_then(|c| c.1.upgrade())
    };
    let s = find().unwrap_or_else(|| {
        let s = Arc::new(if which < ALL.len() { Source::planned(which, false) } else { own(&raw) });
        CACHE.lock().unwrap_or_else(PoisonError::into_inner).push((key, Arc::downgrade(&s)));
        s
    });
    s.fill(zones);
    s
}

/// The outline of a calculated sound for the window, if it is there already.
pub fn peek(which: usize) -> Option<[f32; 128]> {
    let all = CACHE.lock().unwrap_or_else(PoisonError::into_inner);
    all.iter().find(|c| c.0 == which as u64).and_then(|c| c.1.upgrade()).and_then(|s| s.outline.get().copied())
}

/// The outline of a recording, straight from what was loaded.
pub fn peek_own(raw: &[f32]) -> [f32; 128] {
    let n = (raw.len().saturating_sub(1) / 256).max(1);
    let mut out: [f32; 128] =
        std::array::from_fn(|k| raw.iter().skip(1 + 2 * k * n).take(2 * n).step_by(7).fold(0f32, |m, x| m.max(x.abs())));
    let top = out.iter().fold(1e-6f32, |m, x| m.max(*x));
    out.iter_mut().for_each(|x| *x /= top);
    out
}

/// Whether this number is one of the player's own recordings, and which one.
pub fn own_number(which: usize) -> Option<usize> {
    which.checked_sub(ALL.len()).map(|k| k.min(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sound(z: &Zone) -> Raw {
        let data = (0..z.len).map(|i| z.four(i)).map(|p| z.gain() * (p[0] + 4.0 * p[1] + p[2]) / 6.0).collect();
        Raw { data, len: z.len, rate: z.rate, root: z.root }
    }

    #[test]
    fn every_source_is_full_and_has_no_seam() {
        for (k, name) in NAMES.iter().enumerate().take(ALL.len()) {
            let s = get(k as f32, 0.0, 63.0, &Shared::new(1));
            assert_eq!(s.zones.iter().filter(|z| z.get().is_some()).count(), 6, "{name}");
            for z in s.zones.iter().filter_map(OnceLock::get) {
                // The zone holds the weights of a spline; the sound is what goes through them.
                let z = sound(z);
                let power = (z.data[..z.len].iter().map(|x| x * x).sum::<f32>() / z.len as f32).sqrt();
                let peak = z.data.iter().fold(0f32, |m, x| m.max(x.abs()));
                assert!(power > 0.02 && peak < 1.2 && peak.is_finite(), "{name}, key {}: {power} {peak}", z.root);
                // From the last to the first sample it goes on as smoothly as anywhere else.
                let steps = z.data[..z.len].windows(2).fold(0f32, |m, w| m.max((w[1] - w[0]).abs()));
                assert!((z.data[0] - z.data[z.len - 1]).abs() <= steps, "{name}, key {}", z.root);
            }
        }
    }

    #[test]
    fn a_recording_gets_quiet_copies_for_high_notes() {
        // 5 kHz at a rate of 48 kHz: the copy at 6 kHz must not contain it any more.
        let mut raw = vec![RATE];
        for k in 0..48_000 {
            let x = (TAU * 5000.0 * k as f32 / RATE).sin();
            raw.extend([x, x]);
        }
        let s = own(&raw);
        assert!(s.own && s.zones.len() == 4 && s.zone(3).unwrap().rate == 6000.0);
        let level = [0, 1, 2, 3].map(|k| sound(s.zone(k).unwrap()).data.iter().map(|x| x * x).sum::<f32>()).map(f32::sqrt);
        // Each copy has half as many samples as the one before.
        assert!(level[1] > 0.56 * level[0] && level[2] > 0.25 * level[0]);
        assert!(level[3] < 0.0035 * level[0], "{level:?}");
    }
}
