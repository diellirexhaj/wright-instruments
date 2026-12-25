//! What the synthesizers of this crate share: envelopes, drawn slow waves, a modulation matrix,
//! filters, an arpeggiator, a chain of effects in any order, and the parts of the windows for them.

pub mod arp;
pub mod chain;
pub mod circuit;
pub mod clock;
pub mod env;
pub mod filter;
pub mod hands;
pub mod lfo;
pub mod matrix;
pub mod over;
pub mod pixel;
pub use over::MOST as over_len;
pub mod sound;
pub mod synth;
pub mod ui;

use wright_core::Def;

/// Length of several lists of parameters together.
pub const fn total(groups: &[&[Def]]) -> usize {
    let (mut n, mut k) = (0, 0);
    while k < groups.len() {
        n += groups[k].len();
        k += 1;
    }
    n
}

/// Where a list starts in the joined one.
pub const fn start(groups: &[&[Def]], which: usize) -> usize {
    let (mut n, mut k) = (0, 0);
    while k < which {
        n += groups[k].len();
        k += 1;
    }
    n
}

/// Puts several lists of parameters behind each other.
pub const fn join<const N: usize>(groups: &[&[Def]]) -> [Def; N] {
    let mut out = [Def::switch("", "", false); N];
    let (mut n, mut k) = (0, 0);
    while k < groups.len() {
        let mut j = 0;
        while j < groups[k].len() {
            out[n] = groups[k][j];
            n += 1;
            j += 1;
        }
        k += 1;
    }
    out
}

/// Declares a group of parameters that is there several times: an enum for the places in the
/// group, and a macro that makes the list for one of them from the start of its ids and its page.
macro_rules! rows {
    ($d:tt $E:ident $make:ident { $($name:ident = $kind:ident($id:literal, $($arg:expr),*) $(.$m:ident($($ma:expr),*))* ),* $(,)? }) => {
        #[allow(non_camel_case_types, clippy::upper_case_acronyms, dead_code)]
        #[derive(Clone, Copy, PartialEq, Eq, Debug)]
        #[repr(usize)]
        pub enum $E { $($name),* }
        #[allow(dead_code)]
        impl $E { pub const N: usize = [$(stringify!($name)),*].len(); }
        #[allow(unused_macros)]
        macro_rules! $make {
            ($d x:literal, $d page:expr) => {
                [ $( wright_core::Def::$kind(concat!($d x, $id), $($arg),*)$(.$m($($ma),*))*.on_page($d page) ),* ]
            };
        }
        #[allow(unused_imports)]
        pub(crate) use $make;
    };
}
pub(crate) use rows;

/// Remembers the answer to the last question. Powers, angles and exponentials take long, and from
/// slice to slice most of them are asked the same.
#[derive(Clone, Copy)]
pub struct Last<const N: usize, const M: usize> {
    of: [f32; N],
    is: [f32; M],
}

impl<const N: usize, const M: usize> Default for Last<N, M> {
    fn default() -> Self {
        Self { of: [f32::NAN; N], is: [0.0; M] }
    }
}

impl<const N: usize, const M: usize> Last<N, M> {
    #[inline]
    pub fn get(&mut self, of: [f32; N], answer: impl FnOnce() -> [f32; M]) -> [f32; M] {
        if of != self.of {
            (self.of, self.is) = (of, answer());
        }
        self.is
    }
}

/// The part after the point, for numbers of any sign that are not huge. Quick in long loops.
#[inline(always)]
pub fn frac(x: f32) -> f32 {
    let y = x - (x as i32) as f32;
    if y < 0.0 { y + 1.0 } else { y }
}

/// The sine of `wright_dsp::osc`, with the same values. There the phase is rounded with
/// `f32::floor`, which on ordinary processors is a call into the system library and keeps the
/// compiler from calculating several samples at once; here it is two additions. For phases up to
/// four million.
#[inline]
pub fn sine(t: f32) -> f32 {
    const M: f32 = 12_582_912.0;
    let t = t - ((t + M) - M);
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

/// Length of the steps of the common list of beats, in quarter notes.
pub fn beats(sync: f32) -> f32 {
    wright_core::common::BEATS[(sync as usize).min(12)]
}
