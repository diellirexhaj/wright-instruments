//! Rhythmic effects and amps.

use wright_core::Spec;

pub mod curve;
mod editor;
pub mod filter;
pub mod gate;
pub mod glitch;
mod over;
pub mod phase;
pub mod pump;
pub mod time;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&pump::SPEC, &filter::SPEC, &phase::SPEC, &glitch::SPEC, &gate::SPEC];

#[cfg(test)]
mod tests;
