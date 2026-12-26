//! A spectrum with the same detail at every sample rate, for displays and for comparing sounds.

use std::sync::{Arc, Mutex, PoisonError, TryLockError};
use wright_dsp::realfft::RealToComplex;
use wright_dsp::realfft::num_complex::Complex32;
use wright_dsp::store::{Pool, forth, is_live};

/// Points from 10 Hz to 30 kHz, evenly spaced in octaves.
pub const DOTS: usize = 240;
/// Level of silence.
pub const FLOOR: f32 = -120.0;

pub fn dot_hz(k: f32) -> f32 {
    10.0 * 3000f32.powf(k / (DOTS - 1) as f32)
}

/// Place of a frequency between 0 (10 Hz) and 1 (30 kHz).
pub fn place(f: f32) -> f32 {
    (f / 10.0).ln() / 3000f32.ln()
}

pub fn hz_at(place: f32) -> f32 {
    10.0 * 3000f32.powf(place)
}

/// Where a spectrum is worked out.
struct Desk {
    input: Vec<f32>,
    bins: Vec<Complex32>,
    /// Power of both channels.
    power: Vec<f32>,
    scratch: Vec<Complex32>,
}

/// Everything that is the same for all scopes at one sample rate. They also work on one desk:
/// each needs it for a tenth of a millisecond, thirty times in a second.
struct Kit {
    window: Vec<f32>,
    fft: Arc<dyn RealToComplex<f32>>,
    /// Bins that belong to each point and the place between two bins for the low ones.
    reach: Vec<(usize, usize, f32)>,
    desk: Mutex<Desk>,
}

impl Kit {
    fn new(rate: f32, size: usize) -> Self {
        let fft = forth(size);
        let per_bin = size as f32 / rate;
        let last = size / 2;
        let reach = (0..DOTS)
            .map(|k| {
                let f = dot_hz(k as f32) * per_bin;
                let (a, b) = (f * 0.983, f * 1.017);
                if b - a < 1.0 { ((f as usize).min(last - 1), 0, f.fract()) } else { ((a as usize).min(last), (b as usize).min(last), 0.0) }
            })
            .collect();
        let desk = Mutex::new(Desk {
            input: fft.make_input_vec(),
            bins: fft.make_output_vec(),
            power: vec![0.0; size / 2 + 1],
            scratch: fft.make_scratch_vec(),
        });
        // On macOS a lock asks for memory when it is used for the first time.
        drop(desk.lock());
        Self {
            window: (0..size).map(|i| (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / size as f32).cos()) * 4.0 / size as f32).collect(),
            fft,
            reach,
            desk,
        }
    }
}

static KITS: Pool<u32, Kit> = Pool::new();

pub struct Scope {
    ring: Vec<[f32; 2]>,
    at: usize,
    since: usize,
    every: usize,
    kit: Arc<Kit>,
    /// Peaks in dB (a full sine is 0), falling at `fall` dB per update.
    pub level: [f32; DOTS],
    pub fall: f32,
    /// Sum of powers per point since the last [`Self::forget`].
    pub sum: [f64; DOTS],
    pub count: u32,
    pub adding: bool,
}

impl Scope {
    /// `turn` out of three keeps several of them from working in the same block.
    pub fn new(rate: f32, turn: usize) -> Self {
        let size = ((8192.0 * rate / 48_000.0) as usize).next_power_of_two().max(8192);
        let every = (rate / 30.0) as usize;
        Self {
            ring: vec![[0.0; 2]; size],
            at: 0,
            since: every * (turn % 3) / 3,
            every,
            kit: KITS.get(rate.to_bits(), || Kit::new(rate, size)),
            level: [FLOOR; DOTS],
            fall: 1.2,
            sum: [0.0; DOTS],
            count: 0,
            adding: false,
        }
    }

    pub fn forget(&mut self) {
        self.sum = [0.0; DOTS];
        self.count = 0;
    }

    /// Takes one sample. True when `level` is new, thirty times in a second.
    #[inline]
    pub fn push(&mut self, l: f32, r: f32) -> bool {
        self.ring[self.at] = [l, r];
        self.at += 1;
        if self.at == self.ring.len() {
            self.at = 0;
        }
        self.since += 1;
        if self.since < self.every {
            return false;
        }
        if !self.measure() {
            // Another one is at the desk: again in a moment.
            self.since -= 16;
            return false;
        }
        self.since = 0;
        true
    }

    fn measure(&mut self) -> bool {
        let kit = &*self.kit;
        let mut desk = match kit.desk.try_lock() {
            Ok(desk) => desk,
            Err(TryLockError::Poisoned(desk)) => desk.into_inner(),
            Err(_) if is_live() => return false,
            Err(_) => kit.desk.lock().unwrap_or_else(PoisonError::into_inner),
        };
        let Desk { input, bins, power, scratch } = &mut *desk;
        power.fill(0.0);
        for c in 0..2 {
            let (new, old) = self.ring.split_at(self.at);
            for ((x, r), w) in input.iter_mut().zip(old.iter().chain(new)).zip(&kit.window) {
                *x = r[c] * w;
            }
            if kit.fft.process_with_scratch(input, bins, scratch).is_err() {
                return true;
            }
            for (p, b) in power.iter_mut().zip(bins.iter()) {
                *p += 0.5 * b.norm_sqr();
            }
        }
        let top = power.len() - 1;
        for (k, (a, b, t)) in kit.reach.iter().enumerate() {
            let (most, mean) = if *b == 0 {
                let (x, y) = (power[*a].sqrt(), power[(*a + 1).min(top)].sqrt());
                let m = (x + (y - x) * t).powi(2);
                (m, m)
            } else {
                let part = &power[*a..=*b];
                let (mut most, mut sum) = (0f32, 0f32);
                for p in part {
                    most = most.max(*p);
                    sum += p;
                }
                (most, sum / part.len() as f32)
            };
            let db = (4.342_945 * most.max(1e-12).ln()).max(FLOOR);
            self.level[k] = db.max(self.level[k] - self.fall).max(FLOOR);
            if self.adding {
                self.sum[k] += mean as f64;
            }
        }
        if self.adding {
            self.count += 1;
        }
        true
    }

    /// Mean spectrum since [`Self::forget`] in dB.
    pub fn mean(&self, k: usize) -> f32 {
        (4.342_945 * (self.sum[k] / self.count.max(1) as f64).max(1e-12).ln()) as f32
    }
}

/// The mean spectrum of a stored recording as [`wright_core::audio::read`] gives it.
pub fn spectrum_of(table: &[f32]) -> Option<Vec<f32>> {
    let (rate, data) = table.split_first().filter(|(r, d)| **r > 1000.0 && d.len() > 8192)?;
    let mut s = Scope::new(*rate, 0);
    s.adding = true;
    let silent = data.chunks_exact(2).map(|f| f[0].abs().max(f[1].abs())).fold(0f32, f32::max) < 1e-5;
    if silent {
        return None;
    }
    for f in data.chunks_exact(2) {
        s.push(f[0], f[1]);
    }
    Some((0..DOTS).map(|k| s.mean(k)).collect())
}
