//! Tools for mixing and mastering.

use wright_core::Spec;

pub mod band;
pub mod comp;
pub mod eq;
pub mod kit;
pub mod limit;
pub mod master;

pub const ALL: &[&Spec] = &[&eq::SPEC, &comp::SPEC, &limit::SPEC, &band::SPEC, &master::SPEC];

#[cfg(test)]
mod tests;
