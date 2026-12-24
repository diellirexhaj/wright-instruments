//! Guitars, basses and other plucked or struck instruments.

use wright_core::Spec;

pub mod fret;
pub mod low;
pub mod lute;
pub mod parts;
pub mod saddle;
pub mod stack;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&fret::SPEC, &low::SPEC, &lute::SPEC, &stack::SPEC, &saddle::SPEC];

#[cfg(test)]
mod tests;
