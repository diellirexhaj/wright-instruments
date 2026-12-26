//! Cut-up voices, shouts and crowds, and the big percussion of an orchestra.

use wright_core::Spec;

pub mod chant;
mod hall;
mod lanes;
mod paint;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&chant::SPEC];

#[cfg(test)]
mod tests;
