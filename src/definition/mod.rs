//! Open Factory Spec definition: loading, validation, resolution.
//!
//! Phase 1 of stexo lives here: read a factory definition tree, resolve one
//! blueprint stage into an execution plan, launch nothing.

pub mod loader;
pub mod resolver;
pub mod validation;
