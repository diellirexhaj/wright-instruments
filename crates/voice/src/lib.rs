//! Effects for voices and pitch.

use wright_core::Spec;

pub mod bendwright;
pub mod harmonywright;
mod kit;
pub mod pitch;
pub mod scales;
#[cfg(any(test, feature = "pictures"))]
pub mod testing;
pub mod vocodewright;
pub mod voicewright;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&voicewright::SPEC, &harmonywright::SPEC, &vocodewright::SPEC, &bendwright::SPEC];

#[cfg(test)]
mod tests;
