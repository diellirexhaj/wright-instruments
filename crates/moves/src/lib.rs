//! What happens between the notes and beside them: risers and hits, sirens and horns, scratches.

use wright_core::Spec;

mod kit;
pub mod rise;
pub mod scratch;

/// Everything in this crate.
pub const ALL: &[&Spec] = &[&rise::SPEC, &scratch::SPEC];

#[cfg(test)]
mod tests;
