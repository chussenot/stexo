//! Append-only lifecycle event ledger of one run: `events.jsonl` in the
//! run directory. Every line is one JSON event with a UTC timestamp, the run
//! id, the attempt number, the event name and an optional detail object.
//!
//! Lifecycle: run.created, plan.resolved, workspace.prepared,
//! harness.started, harness.stdout / harness.stderr (digests of what the
//! agent printed), harness.completed / harness.failed,
//! validation.passed / validation.failed / validation.skipped (the
//! validations pass), artifact.created, and a terminal run.completed /
//! run.failed / run.cancelled.

use std::fs;
use std::io::Write as _;
use std::path::Path;

use anyhow::{Context, Result};
use chrono::Utc;
use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub ts: String,
    pub run_id: String,
    pub attempt: u32,
    pub event: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<serde_json::Value>,
}

pub fn event(run_id: &str, attempt: u32, name: &str, detail: Option<serde_json::Value>) -> Event {
    Event {
        ts: Utc::now().to_rfc3339(),
        run_id: run_id.to_string(),
        attempt,
        event: name.to_string(),
        detail,
    }
}

/// Append one event line. The ledger is never rewritten: a correction is a
/// new event, not an edit.
pub fn append(path: &Path, ev: &Event) -> Result<()> {
    let mut line = serde_json::to_string(ev)?;
    line.push('\n');
    let mut f = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .with_context(|| format!("cannot append to {}", path.display()))?;
    f.write_all(line.as_bytes())
        .with_context(|| format!("cannot write {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_append_as_json_lines() {
        let dir = std::env::temp_dir().join(format!("stexo-events-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let p = dir.join("events.jsonl");
        append(&p, &event("r1", 1, "run.created", None)).unwrap();
        append(
            &p,
            &event(
                "r1",
                1,
                "plan.resolved",
                Some(serde_json::json!({"planSha256": "ab"})),
            ),
        )
        .unwrap();
        let text = fs::read_to_string(&p).unwrap();
        let lines: Vec<serde_json::Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["event"], "run.created");
        assert_eq!(lines[0]["runId"], "r1");
        assert_eq!(lines[1]["detail"]["planSha256"], "ab");
        assert!(lines[0].get("detail").is_none(), "detail omitted when None");
        let _ = fs::remove_dir_all(&dir);
    }
}
