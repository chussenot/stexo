//! Open Factory Spec definition: loading, validation, resolution.
//!
//! Phase 1 of stexo lives here: read a factory definition tree and resolve one
//! blueprint stage into an execution plan, launching nothing. Turning that
//! plan into a run is `crate::execution`, phase 2.

pub mod digest;
pub mod loader;
pub mod resolver;
pub mod validation;
