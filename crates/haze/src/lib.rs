//! Clouds and frozen sound for any track.

use wright_core::Spec;

pub mod mist;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&mist::SPEC];
