//! Phase 2 of stexo: execute a resolved stage.
//!
//! `workspace` materializes a run directory (manifest, plan, instructions,
//! skills) under the workspace base, `events` is the append-only lifecycle
//! ledger, `harness` builds and spawns the agent command for the plan's
//! harness type, `validations` checks the finished workspace deterministically,
//! and `result` is the structured, recount-readable run record written next to
//! the transcript. `cmd::run` wires the five together.

pub mod events;
pub mod harness;
pub mod result;
pub mod validations;
pub mod workspace;
