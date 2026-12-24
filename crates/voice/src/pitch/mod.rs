//! Changing the pitch of one voice: hearing it, finding its swings, and singing them again.

pub mod ear;
pub mod grains;
pub mod splice;
pub mod tape;

pub use ear::{Ear, Frame};
pub use grains::{Cycles, Singer, Sung};
pub use splice::Splicer;
pub use tape::{Sinc, Tape};

/// Semitones to a ratio of frequencies.
#[inline]
pub fn ratio(semis: f32) -> f32 {
    (semis / 12.0).exp2()
}

/// Which note a frequency is.
#[inline]
pub fn note_of(hz: f32) -> f32 {
    69.0 + 12.0 * (hz.max(1e-3) / 440.0).log2()
}

/// The sum of all products. Eight at a time by hand, because a compiler may not change the order
/// of a sum by itself.
pub fn dot(x: &[f32], y: &[f32]) -> f32 {
    let n = x.len().min(y.len());
    let (x, y) = (x[..n].chunks_exact(8), y[..n].chunks_exact(8));
    let rest: f32 = x.remainder().iter().zip(y.remainder()).map(|(p, q)| p * q).sum();
    let mut sum = [0f32; 8];
    for (p, q) in x.zip(y) {
        for j in 0..8 {
            sum[j] += p[j] * q[j];
        }
    }
    sum.iter().sum::<f32>() + rest
}

/// How alike two stretches of sound are: 1 if they are the same.
pub fn alike(x: &[f32], y: &[f32]) -> f32 {
    let n = x.len().min(y.len());
    let (x, y) = (x[..n].chunks_exact(8), y[..n].chunks_exact(8));
    let (mut cross, mut both) = (0f32, 1e-9f32);
    for (p, q) in x.remainder().iter().zip(y.remainder()) {
        cross += p * q;
        both += p * p + q * q;
    }
    let (mut c, mut b) = ([0f32; 8], [0f32; 8]);
    for (p, q) in x.zip(y) {
        for j in 0..8 {
            c[j] += p[j] * q[j];
            b[j] += p[j] * p[j] + q[j] * q[j];
        }
    }
    2.0 * (cross + c.iter().sum::<f32>()) / (both + b.iter().sum::<f32>())
}

/// Where the sound around `b` resembles the sound around `a` most: `w` samples are compared,
/// `lag` is where it is expected, `reach` how far off it may be. Returns the exact distance and
/// how similar the two are.
pub fn matching(tape: &Tape, a: i64, w: usize, lag: f32, reach: usize) -> (f32, f32) {
    let from = a - w as i64 / 2;
    let x = tape.slice(from, w);
    let base = lag.round() as i64;
    let score = |d: i64| alike(x, tape.slice(from + base + d, w));
    let reach = reach as i64;
    let mut best = (score(0), 0i64);
    for d in 1..=reach {
        for d in [-d, d] {
            let s = score(d);
            if s > best.0 {
                best = (s, d);
            }
        }
    }
    if best.1.abs() == reach {
        // It was still rising at the edge: whatever this is, it is not the same swing.
        return (lag, best.0);
    }
    let (p, q, r) = (score(best.1 - 1), best.0, score(best.1 + 1));
    let bend = p - 2.0 * q + r;
    let shift = if bend < 0.0 { 0.5 * (p - r) / bend } else { 0.0 };
    ((base + best.1) as f32 + shift.clamp(-0.5, 0.5), best.0)
}
