//! Eight numbers at once. The compiler turns the loops over a row into a few instructions.

use wright_dsp::Rng;

pub const WIDE: usize = 8;
pub type Row = [f32; WIDE];

/// The smaller of two numbers. `f32::min` also has to care for what is no number.
#[inline(always)]
pub fn less(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

#[inline(always)]
pub fn more(a: f32, b: f32) -> f32 {
    if a > b { a } else { b }
}

/// The nearest whole number, by two additions. Good up to four million.
#[inline(always)]
pub fn whole(x: f32) -> f32 {
    const M: f32 = 12_582_912.0;
    (x + M) - M
}

/// Two to the power of `x`, right to about one part in ten million.
#[inline(always)]
pub fn two_to(x: f32) -> f32 {
    let x = less(more(x, -120.0), 120.0);
    let i = whole(x);
    let f = x - i;
    let y = 1.0
        + f * (std::f32::consts::LN_2
            + f * (0.240_226_5
                + f * (0.055_504_11 + f * (0.009_618_129 + f * (0.001_333_355_8 + f * (0.000_154_035_3 + f * 0.000_015_252_7))))));
    f32::from_bits(y.to_bits().wrapping_add(((i as i32) << 23) as u32))
}

/// Decibels to a factor.
#[inline(always)]
pub fn loud(db: f32) -> f32 {
    two_to(db * 0.166_096_4)
}

/// A sine for a phase in turns, of any size.
#[inline(always)]
pub fn sine(t: f32) -> f32 {
    let t = t - whole(t);
    let a = if t > 0.25 {
        0.5 - t
    } else if t < -0.25 {
        -0.5 - t
    } else {
        t
    };
    let x = a * std::f32::consts::TAU;
    let y = x * x;
    x * (1.0 + y * (-0.166_666_57 + y * (0.008_333_03 + y * (-0.000_198_07 + y * 2.6e-6))))
}

/// One random number from -1 to 1 for each place, from a source of their own.
#[inline(always)]
pub fn noises(rng: &mut [Rng; WIDE]) -> Row {
    let mut out = [0f32; WIDE];
    for k in 0..WIDE {
        out[k] = rng[k].both();
    }
    out
}

/// What has faded so far that the processor would become slow is set to zero, and so is what is
/// no number.
#[inline(always)]
pub fn quiet(x: f32) -> f32 {
    if x.abs() >= 1e-18 && x.abs() < f32::INFINITY { x } else { 0.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quick_powers_and_sines_are_right() {
        for k in -4000..4000 {
            let x = k as f32 * 0.013;
            assert!((two_to(x) / x.exp2() - 1.0).abs() < 6e-7, "{x}");
            let s = (x as f64 * std::f64::consts::TAU).sin() as f32;
            assert!((sine(x) - s).abs() < 2e-5, "{x}");
        }
    }
}
