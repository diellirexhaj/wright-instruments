//! Bowed strings, winds and voices.

use wright_core::Spec;

pub mod brass;
pub mod choir;
mod lanes;
mod line;
mod notes;
mod player;
pub mod strings;
pub mod winds;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&strings::SPEC, &winds::SPEC, &brass::SPEC, &choir::SPEC];

#[cfg(test)]
mod tests;
