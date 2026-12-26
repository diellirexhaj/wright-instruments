//! What the instruments of this crate share.

pub mod hit;
pub mod paint;
pub mod swell;
pub mod tap;
pub mod time;

/// A number from 0 to 1 that depends only on what goes in, for chance that repeats.
pub fn dice(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ 0x27D4_EB2F;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x >> 8) as f32 / 16_777_216.0
}

/// What is left of something after a sample if it loses 60 dB in `seconds`.
#[inline]
pub fn left(seconds: f32, rate: f32) -> f32 {
    (-6.907_755 / (seconds.max(1e-4) * rate)).exp()
}

/// From `a` to `b` in equal steps for the ear.
#[inline]
pub fn way(a: f32, b: f32, t: f32) -> f32 {
    a * (b / a).powf(t)
}

/// Bends a way from 0 to 1: -1 goes early, 1 waits.
#[inline]
pub fn bow(t: f32, bend: f32) -> f32 {
    t.clamp(0.0, 1.0).powf((bend * 2.0).exp2())
}
