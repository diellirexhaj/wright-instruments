//! Drums and percussion.

use wright_core::Spec;

pub mod beat;
pub mod drum;
pub mod mallet;
pub mod palm;
mod parts;
pub mod sub;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&drum::SPEC, &beat::SPEC, &sub::SPEC, &mallet::SPEC, &palm::SPEC];

#[cfg(test)]
mod tests;
