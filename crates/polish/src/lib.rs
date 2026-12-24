//! Tools for cleaning up and shaping.

use wright_core::Spec;

mod bank;
pub mod clear;
mod crest;
pub mod ess;
pub mod fizz;
mod parts;
pub mod punch;
pub mod room;
mod shelf;
mod spectral;
pub mod wide;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&clear::SPEC, &room::SPEC, &ess::SPEC, &punch::SPEC, &wide::SPEC, &fizz::SPEC];

#[cfg(test)]
mod tests;
