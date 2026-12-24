//! Keyboard instruments.

use wright_core::Spec;

pub mod ens;
pub mod hammer;
pub mod parts;
pub mod pipe;
pub mod reed;
pub mod tine;
pub mod wheel;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&hammer::SPEC, &tine::SPEC, &wheel::SPEC, &pipe::SPEC, &reed::SPEC, &ens::SPEC];

#[cfg(test)]
mod tests;
