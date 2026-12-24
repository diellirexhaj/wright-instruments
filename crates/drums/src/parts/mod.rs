//! What the drums of this crate share.

pub mod bank;
pub mod bus;
pub mod clock;
pub mod grains;
pub mod head;
pub mod plate;
pub mod strip;

/// A number from 0 to 1 that depends only on what goes in, for chance that repeats.
pub fn dice(a: u32, b: u32, c: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9E37_79B1) ^ b.wrapping_mul(0x85EB_CA77) ^ c.wrapping_mul(0xC2B2_AE3D) ^ 0x27D4_EB2F;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x >> 8) as f32 / 16_777_216.0
}
