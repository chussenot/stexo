//! The structured record of one run: `result.json` in the run workspace,
//! appended as one JSON line to `<workspace base>/runs.jsonl`. This is a
//! versioned, serde-generated API contract (contractVersion 1) — never
//! LLM-produced — and the recount-readable output of `stexo run`.
//!
//! Provenance semantics for externally-claimed fields: `reported` means
//! the value comes from the caller and is recorded verbatim; `unavailable`
//! means stexo cannot know it (there is no checkout, so there is no resolved
//! commit); `observed`/`derived` are used for values stexo measured or
//! computed itself.

use serde::{Deserialize, Serialize};

/// Version of the serialized RunResult contract.
pub const RESULT_CONTRACT_VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Validation {
    pub name: String,
    /// "blocking", "non-blocking" or "informational".
    pub severity: String,
    /// "pass", "fail" or "skipped" — never silently empty.
    pub status: String,
    pub message: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Artifact {
    pub path: String,
    pub sha256: String,
    pub kind: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Provenance {
    pub repo: String,
    pub git_ref: String,
    pub resolved_commit: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunResult {
    pub contract_version: u32,
    pub run_id: String,
    /// 1 for the first attempt at a run id, 2, 3, ... when the id was taken.
    /// `run_id` already carries the `-aN` suffix; this is the bare number.
    pub attempt_id: u32,
    pub factory: String,
    /// sha256 of the raw factory.yaml the plan was resolved from.
    pub factory_sha256: String,
    /// sha256 of the exact plan.json bytes written to the run workspace.
    pub plan_sha256: String,
    pub schema_version: String,
    pub stage_id: String,
    pub worker_id: String,
    pub worker_role: Option<String>,
    pub harness_type: Option<String>,
    pub model: Option<String>,
    pub runner: Option<String>,
    /// The target repository as requested on the command line (provenance:
    /// reported). stexo does not check out repositories.
    pub repo: Option<String>,
    /// The git ref as requested (provenance: reported), never resolved.
    pub git_ref: Option<String>,
    /// Always null today: no checkout happens, so no commit is resolved.
    pub resolved_commit: Option<String>,
    pub provenance: Provenance,
    /// "success", "failed", "dry-run" or "cancelled".
    pub status: String,
    pub exit_code: Option<i32>,
    /// The agent command line, shown by --dry-run and recorded either way.
    pub command: Option<String>,
    pub workspace: String,
    pub instructions: String,
    /// Path of the run's append-only event ledger.
    pub events: String,
    pub validations: Vec<Validation>,
    pub artifacts: Vec<Artifact>,
    pub transcript: Option<String>,
    pub started_at: String,
    pub finished_at: String,
    pub duration_ms: u64,
}
