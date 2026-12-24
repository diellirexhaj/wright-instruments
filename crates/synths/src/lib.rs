//! Synthesizers.

use wright_core::Spec;

pub mod acid;
pub mod analog;
pub mod chip;
pub mod cloud;
pub mod fm;
mod kit;
pub mod wave;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&wave::SPEC, &analog::SPEC, &fm::SPEC, &chip::SPEC, &acid::SPEC, &cloud::SPEC];

#[cfg(test)]
mod tests;
