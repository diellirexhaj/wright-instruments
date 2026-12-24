//! Building blocks for sound. No dependencies on plugins, windows or audio devices.

pub mod analyse;
pub mod clip;
pub mod convolver;
pub mod delay;
pub mod dynamics;
pub mod env;
pub mod filters;
pub mod grain;
pub mod modal;
pub mod osc;
pub mod oversample;
pub mod pitch;
pub mod smooth;
pub mod space;
pub mod spectrum;
pub mod stft;
pub mod svf;

pub use realfft;

/// Below this magnitude a filter state is set to zero. It is far under anything audible and
/// far above the range where the processor falls back to slow denormal arithmetic.
pub const TINY: f64 = 1e-25;

#[inline]
pub fn flush(x: f64) -> f64 {
    if x.abs() < TINY { 0.0 } else { x }
}

#[inline]
pub fn db_to_gain(db: f64) -> f64 {
    10f64.powf(db / 20.0)
}

#[inline]
pub fn gain_to_db(gain: f64) -> f64 {
    20.0 * gain.max(1e-15).log10()
}

/// Decibels to gain in single precision.
#[inline]
pub fn db(x: f32) -> f32 {
    (x * 0.115_129_25).exp()
}

/// Gain to decibels in single precision.
#[inline]
pub fn to_db(x: f32) -> f32 {
    8.685_89 * x.max(1e-9).ln()
}

/// Coefficient of a one-pole smoother that covers 63 % of a step in `seconds`.
#[inline]
pub fn one_pole_coeff(seconds: f64, rate: f64) -> f64 {
    if seconds <= 0.0 { 1.0 } else { 1.0 - (-1.0 / (seconds * rate)).exp() }
}

/// The same in single precision.
#[inline]
pub fn glide(seconds: f32, rate: f32) -> f32 {
    if seconds <= 0.0 { 1.0 } else { 1.0 - (-1.0 / (seconds * rate)).exp() }
}

/// Audio-taper potentiometer: 0 at 0, about 0.1 at half travel, 1 at full travel.
#[inline]
pub fn audio_taper(x: f64) -> f64 {
    (81f64.powf(x.clamp(0.0, 1.0)) - 1.0) / 80.0
}

/// Frequency of a MIDI note in equal temperament at 440 Hz.
#[inline]
pub fn hz(note: f32) -> f32 {
    440.0 * ((note - 69.0) / 12.0).exp2()
}

#[inline]
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Moves `x` from the range `a..b` to `c..d`, held at the ends.
#[inline]
pub fn span(x: f32, a: f32, b: f32, c: f32, d: f32) -> f32 {
    c + ((x - a) / (b - a)).clamp(0.0, 1.0) * (d - c)
}

/// Equal-power gains for a place between -1 (left) and 1 (right). The middle is 1, 1.
#[inline]
pub fn pan(p: f32) -> (f32, f32) {
    let a = (p.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    (a.cos() * std::f32::consts::SQRT_2, a.sin() * std::f32::consts::SQRT_2)
}

/// A smooth saturation that is linear for small signals and never passes 1.
#[inline]
pub fn soft(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// A small, fast source of noise that gives the same numbers every time.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u32);

impl Rng {
    pub fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(0x9E37_79B9) | 1)
    }

    #[inline]
    pub fn bits(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }

    /// 0 to 1.
    #[inline]
    pub fn unit(&mut self) -> f32 {
        (self.bits() >> 8) as f32 / 16_777_216.0
    }

    /// -1 to 1.
    #[inline]
    pub fn both(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    /// About normal, mostly within -1 to 1.
    #[inline]
    pub fn bell(&mut self) -> f32 {
        (self.unit() + self.unit() + self.unit() + self.unit() - 2.0) * 0.866
    }
}

/// A one-pole low-pass for control signals and tone.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pole(pub f32);

impl Pole {
    #[inline]
    pub fn low(&mut self, x: f32, k: f32) -> f32 {
        self.0 += (x - self.0) * k;
        if self.0.abs() < 1e-18 {
            self.0 = 0.0;
        }
        self.0
    }

    #[inline]
    pub fn high(&mut self, x: f32, k: f32) -> f32 {
        x - self.low(x, k)
    }
}

/// Coefficient of [`Pole`] for a corner frequency.
#[inline]
pub fn corner(freq: f32, rate: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * (freq / rate).min(0.49)).exp()
}
