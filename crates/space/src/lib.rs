//! Echoes, rooms, tape and colour.

use wright_core::Spec;

pub mod echo;
pub mod eq;
pub mod fast;
pub mod hall;
pub mod kit;
pub mod long;
pub mod rotor;
pub mod sat;
pub mod shape;
pub mod tape;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&hall::SPEC, &echo::SPEC, &tape::SPEC, &sat::SPEC, &rotor::SPEC];

#[cfg(test)]
mod tests;
