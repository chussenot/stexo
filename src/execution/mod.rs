//! Phase 2 of stexo: execute a resolved stage.
//!
//! `workspace` materializes a run directory (plan, instructions, skills) under
//! the workspace base, `harness` builds and spawns the agent command for the
//! plan's harness type, and `result` is the structured, recount-readable run
//! record written next to the transcript. `cmd::run` wires the three together.

pub mod harness;
pub mod result;
pub mod workspace;
