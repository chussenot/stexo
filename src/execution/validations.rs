//! Deterministic validations of a run workspace, executed by `stexo run`
//! after the harness, recorded in `result.json` (`validations`) and in the
//! event ledger (`validation.passed` / `validation.failed` /
//! `validation.skipped`).
//!
//! Rules of the framework:
//! - every validation reports an explicit status (`pass`, `fail` or
//!   `skipped`) — nothing ever silently passes;
//! - `blocking` failures mark the run `failed` (exit code `1`), even when the
//!   agent itself exited 0: broken evidence is a failed run;
//! - `non-blocking` and `informational` findings are recorded but never
//!   change the outcome.
//!
//! Today's checks are the ones stexo can verify locally, without network:
//! the result contract, the plan digest, and the transcript.

use std::fs;
use std::path::Path;

use super::result::{RunResult, Validation, RESULT_CONTRACT_VERSION};
use crate::definition::digest;

pub const BLOCKING: &str = "blocking";
/// Part of the severity vocabulary; no current check is non-blocking yet.
#[allow(dead_code)]
pub const NON_BLOCKING: &str = "non-blocking";
pub const INFORMATIONAL: &str = "informational";

/// Run every validation against the run directory. The run's `result.json`
/// must already exist on disk: the contract check reads it back.
pub fn run_validations(run_dir: &Path) -> Vec<Validation> {
    vec![
        check_result_contract(run_dir),
        check_plan_digest(run_dir),
        check_transcript(run_dir),
    ]
}

/// Blocking: result.json parses as the versioned RunResult contract.
fn check_result_contract(run_dir: &Path) -> Validation {
    let name = "result-json-contract";
    let path = run_dir.join("result.json");
    let message = match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<RunResult>(&text) {
            Ok(r) if r.contract_version == RESULT_CONTRACT_VERSION => {
                return Validation {
                    name: name.to_string(),
                    severity: BLOCKING.to_string(),
                    status: "pass".to_string(),
                    message: format!(
                        "result.json parses as RunResult contractVersion {}",
                        RESULT_CONTRACT_VERSION
                    ),
                };
            }
            Ok(r) => format!(
                "result.json has contractVersion {}, expected {}",
                r.contract_version, RESULT_CONTRACT_VERSION
            ),
            Err(e) => format!("result.json does not parse as RunResult: {e}"),
        },
        Err(e) => format!("cannot read {}: {e}", path.display()),
    };
    Validation {
        name: name.to_string(),
        severity: BLOCKING.to_string(),
        status: "fail".to_string(),
        message,
    }
}

/// Blocking: the sha256 of the plan.json bytes on disk is the planSha256
/// recorded in manifest.json (and in result.json).
fn check_plan_digest(run_dir: &Path) -> Validation {
    let name = "plan-digest-matches-manifest";
    let (plan_sha, manifest_sha) = match read_plan_and_manifest(run_dir) {
        Ok(v) => v,
        Err(message) => {
            return Validation {
                name: name.to_string(),
                severity: BLOCKING.to_string(),
                status: "fail".to_string(),
                message,
            };
        }
    };
    if plan_sha == manifest_sha {
        Validation {
            name: name.to_string(),
            severity: BLOCKING.to_string(),
            status: "pass".to_string(),
            message: format!("plan.json sha256 matches manifest.planSha256 ({plan_sha})"),
        }
    } else {
        Validation {
            name: name.to_string(),
            severity: BLOCKING.to_string(),
            status: "fail".to_string(),
            message: format!(
                "plan.json sha256 {plan_sha} does not match manifest.planSha256 {manifest_sha}"
            ),
        }
    }
}

fn read_plan_and_manifest(run_dir: &Path) -> Result<(String, String), String> {
    let plan_bytes =
        fs::read(run_dir.join("plan.json")).map_err(|e| format!("cannot read plan.json: {e}"))?;
    let plan_sha = digest::sha256_hex(&plan_bytes);
    let manifest_text = fs::read_to_string(run_dir.join("manifest.json"))
        .map_err(|e| format!("cannot read manifest.json: {e}"))?;
    let manifest: serde_json::Value = serde_json::from_str(&manifest_text)
        .map_err(|e| format!("manifest.json does not parse: {e}"))?;
    let manifest_sha = manifest["planSha256"]
        .as_str()
        .ok_or_else(|| "manifest.json has no planSha256 string".to_string())?
        .to_string();
    Ok((plan_sha, manifest_sha))
}

/// Informational: when a harness ran, the transcript is non-empty. A dry
/// run spawns nothing, so the check is `skipped`, not passed.
fn check_transcript(run_dir: &Path) -> Validation {
    let name = "transcript-nonempty";
    let path = run_dir.join("transcript.md");
    if !path.is_file() {
        return Validation {
            name: name.to_string(),
            severity: INFORMATIONAL.to_string(),
            status: "skipped".to_string(),
            message: "no transcript.md: no harness ran (dry-run)".to_string(),
        };
    }
    match fs::read_to_string(&path) {
        Ok(t) if !t.trim().is_empty() => Validation {
            name: name.to_string(),
            severity: INFORMATIONAL.to_string(),
            status: "pass".to_string(),
            message: format!("transcript.md is non-empty ({} bytes)", t.len()),
        },
        Ok(_) => Validation {
            name: name.to_string(),
            severity: INFORMATIONAL.to_string(),
            status: "fail".to_string(),
            message: "transcript.md exists but is empty".to_string(),
        },
        Err(e) => Validation {
            name: name.to_string(),
            severity: INFORMATIONAL.to_string(),
            status: "fail".to_string(),
            message: format!("cannot read transcript.md: {e}"),
        },
    }
}

/// A blocking failure marks the whole run failed: broken evidence is not a
/// success. Returns true when at least one blocking validation failed.
pub fn has_blocking_failure(validations: &[Validation]) -> bool {
    validations
        .iter()
        .any(|v| v.severity == BLOCKING && v.status == "fail")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn tmp(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("stexo-val-test-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write_result(dir: &Path, contract_version: u32) {
        let r = RunResult {
            contract_version,
            run_id: "r1".to_string(),
            attempt_id: 1,
            factory: "f".to_string(),
            factory_sha256: "0".repeat(64),
            plan_sha256: "0".repeat(64),
            schema_version: "0.1".to_string(),
            stage_id: "s".to_string(),
            worker_id: "w".to_string(),
            worker_role: None,
            harness_type: None,
            model: None,
            runner: None,
            repo: None,
            git_ref: None,
            resolved_commit: None,
            provenance: super::super::result::Provenance {
                repo: "reported".to_string(),
                git_ref: "reported".to_string(),
                resolved_commit: "unavailable".to_string(),
            },
            status: "success".to_string(),
            exit_code: Some(0),
            command: None,
            workspace: dir.display().to_string(),
            instructions: dir.join("instructions.md").display().to_string(),
            events: dir.join("events.jsonl").display().to_string(),
            validations: Vec::new(),
            artifacts: Vec::new(),
            transcript: None,
            started_at: "t0".to_string(),
            finished_at: "t1".to_string(),
            duration_ms: 1,
        };
        fs::write(
            dir.join("result.json"),
            serde_json::to_string_pretty(&r).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn all_pass_on_a_consistent_run_dir() {
        let dir = tmp("ok");
        write_result(&dir, RESULT_CONTRACT_VERSION);
        let plan = b"{\"contractVersion\":1}";
        fs::write(dir.join("plan.json"), plan).unwrap();
        let manifest = serde_json::json!({"planSha256": digest::sha256_hex(plan)});
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_string(&manifest).unwrap(),
        )
        .unwrap();
        fs::write(dir.join("transcript.md"), "agent output\n").unwrap();

        let vs = run_validations(&dir);
        assert_eq!(vs.len(), 3);
        assert!(vs.iter().all(|v| v.status == "pass"), "{vs:?}");
        assert!(!has_blocking_failure(&vs));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn digest_mismatch_is_a_blocking_failure() {
        let dir = tmp("digest");
        write_result(&dir, RESULT_CONTRACT_VERSION);
        fs::write(dir.join("plan.json"), b"tampered").unwrap();
        let manifest = serde_json::json!({"planSha256": digest::sha256_hex(b"original")});
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_string(&manifest).unwrap(),
        )
        .unwrap();

        let vs = run_validations(&dir);
        let pd = vs
            .iter()
            .find(|v| v.name == "plan-digest-matches-manifest")
            .unwrap();
        assert_eq!(pd.status, "fail");
        assert_eq!(pd.severity, BLOCKING);
        assert!(has_blocking_failure(&vs));
        // The dry-run transcript check is skipped, never silently passed.
        let tr = vs.iter().find(|v| v.name == "transcript-nonempty").unwrap();
        assert_eq!(tr.status, "skipped");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn wrong_contract_version_fails_blocking() {
        let dir = tmp("contract");
        write_result(&dir, 99);
        fs::write(dir.join("plan.json"), b"{}").unwrap();
        let manifest = serde_json::json!({"planSha256": digest::sha256_hex(b"{}")});
        fs::write(
            dir.join("manifest.json"),
            serde_json::to_string(&manifest).unwrap(),
        )
        .unwrap();

        let vs = run_validations(&dir);
        let rc = vs
            .iter()
            .find(|v| v.name == "result-json-contract")
            .unwrap();
        assert_eq!(rc.status, "fail");
        assert!(has_blocking_failure(&vs));
        let _ = fs::remove_dir_all(&dir);
    }
}
