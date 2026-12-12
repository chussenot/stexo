//! The structured record of one run.
//!
//! Written as `result.json` in the run workspace and appended as one JSON line
//! to `<workspace base>/runs.jsonl`, ledger-style. This is the
//! recount-readable output of `stexo run`: recount joins session transcripts to
//! coordination records, the transcript of this run is the `transcript.md`
//! next to this file, and this record carries the identity (factory, stage,
//! worker, model, repo/ref) and the outcome (status, exit code, timestamps,
//! duration).

use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunResult {
    pub run_id: String,
    pub factory: String,
    pub schema_version: String,
    pub stage_id: String,
    pub worker_id: String,
    pub worker_role: Option<String>,
    pub harness_type: Option<String>,
    pub model: Option<String>,
    pub runner: Option<String>,
    pub repo: Option<String>,
    pub git_ref: Option<String>,
    /// "success", "failed" or "dry-run".
    pub status: String,
    pub exit_code: Option<i32>,
    /// The agent command line, shown by --dry-run and recorded either way.
    pub command: Option<String>,
    pub workspace: String,
    pub instructions: String,
    pub transcript: Option<String>,
    pub started_at: String,
    pub finished_at: String,
    pub duration_ms: u64,
}
