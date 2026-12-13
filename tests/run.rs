//! End-to-end tests for `stexo run` against the fixture factory.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn stexo() -> Command {
    Command::new(env!("CARGO_BIN_EXE_stexo"))
}

const FIXTURE: &str = "tests/fixtures/factory";

fn temp_dir(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("stexo-run-test-{}-{tag}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Read back the single run under a workspace: (run_id, result.json).
fn run_result(workspace: &Path) -> (String, serde_json::Value) {
    let runs = workspace.join("runs");
    let entries: Vec<_> = fs::read_dir(&runs).unwrap().flatten().collect();
    assert_eq!(entries.len(), 1, "one run dir under {}", runs.display());
    let run_dir = entries[0].path();
    let run_id = run_dir.file_name().unwrap().to_str().unwrap().to_string();
    let text = fs::read_to_string(run_dir.join("result.json")).unwrap();
    let result: serde_json::Value = serde_json::from_str(&text).unwrap();
    (run_id, result)
}

#[test]
fn dry_run_prepares_workspace_and_prints_command() {
    let ws = temp_dir("dry");
    let out = stexo()
        .args([
            "run",
            "--factory",
            FIXTURE,
            "--stage",
            "review",
            "--workspace",
        ])
        .arg(&ws)
        .arg("--dry-run")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.contains("status:     dry-run"), "{s}");
    assert!(s.contains("attempt 1"), "{s}");
    assert!(s.contains("--append-system-prompt-file"), "{s}");

    let (run_id, result) = run_result(&ws);
    assert!(run_id.ends_with("-review"), "{run_id}");
    assert_eq!(result["status"], "dry-run");
    assert_eq!(result["attemptId"], 1);
    assert_eq!(result["stageId"], "review");
    assert_eq!(result["workerId"], "implement");
    assert_eq!(result["harnessType"], "claude-code");
    assert_eq!(result["model"], "claude-opus-4-6");
    assert_eq!(result["runner"], "linux-standard");
    assert!(result["transcript"].is_null());
    assert!(result["command"].as_str().unwrap().contains("--print"));
    // Contract v1 result: versioned, digested, with provenance.
    assert_eq!(result["contractVersion"], 1);
    assert_eq!(result["planSha256"].as_str().unwrap().len(), 64);
    assert_eq!(result["factorySha256"].as_str().unwrap().len(), 64);
    // Filled by the validations pass; artifacts stay empty until a run
    // produces them.
    assert_eq!(result["validations"].as_array().unwrap().len(), 3);
    assert!(result["artifacts"].as_array().unwrap().is_empty());
    assert!(result["resolvedCommit"].is_null());
    assert_eq!(result["provenance"]["repo"], "reported");
    assert_eq!(result["provenance"]["gitRef"], "reported");
    assert_eq!(result["provenance"]["resolvedCommit"], "unavailable");

    let run_dir = ws.join("runs").join(&run_id);
    let text = fs::read_to_string(run_dir.join("plan.json")).unwrap();
    let plan: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(plan["stageId"], "review");
    assert_eq!(plan["workerId"], "implement");
    assert_eq!(plan["contractVersion"], 1);
    assert!(!plan["unsupported"].as_array().unwrap().is_empty());
    assert_eq!(
        plan["skills"].as_array().unwrap()[0]["sha256"]
            .as_str()
            .unwrap()
            .len(),
        64
    );

    // manifest.json ties the run to the factory and plan digests.
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(run_dir.join("manifest.json")).unwrap()).unwrap();
    assert_eq!(manifest["contractVersion"], 1);
    assert_eq!(manifest["runId"], run_id);
    assert_eq!(manifest["attempt"], 1);
    assert_eq!(manifest["planSha256"], result["planSha256"]);
    assert_eq!(manifest["factorySha256"], result["factorySha256"]);

    // events.jsonl is the append-only lifecycle ledger.
    let events = fs::read_to_string(run_dir.join("events.jsonl")).unwrap();
    let names: Vec<String> = events
        .lines()
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            v["event"].as_str().unwrap().to_string()
        })
        .collect();
    assert_eq!(
        names,
        vec![
            "run.created",
            "plan.resolved",
            "workspace.prepared",
            "validation.passed",
            "validation.passed",
            "validation.skipped",
            "run.completed"
        ]
    );

    let instructions = fs::read_to_string(run_dir.join("instructions.md")).unwrap();
    assert!(
        instructions.contains("You are the Implementation worker"),
        "{instructions}"
    );
    assert!(
        instructions.contains("Review the diff and run the test suite."),
        "{instructions}"
    );
    assert!(run_dir.join("skills/repo-hygiene/SKILL.md").is_file());
    assert!(run_dir.join("skills/pr-flow/SKILL.md").is_file());
    assert!(!run_dir.join("transcript.md").exists());

    let ledger = fs::read_to_string(ws.join("runs.jsonl")).unwrap();
    assert_eq!(ledger.lines().count(), 1, "{ledger}");
    let line: serde_json::Value = serde_json::from_str(ledger.trim()).unwrap();
    assert_eq!(line["runId"], run_id);
    assert_eq!(line["attemptId"], 1);

    let _ = fs::remove_dir_all(&ws);
}

#[test]
fn two_runs_of_the_same_stage_get_distinct_dirs() {
    let ws = temp_dir("collide");
    for _ in 0..2 {
        let out = stexo()
            .args([
                "run",
                "--factory",
                FIXTURE,
                "--stage",
                "review",
                "--workspace",
            ])
            .arg(&ws)
            .arg("--dry-run")
            .output()
            .unwrap();
        assert!(out.status.success());
    }
    let runs = ws.join("runs");
    let entries: Vec<_> = fs::read_dir(&runs).unwrap().flatten().collect();
    // Two runs in the same second must not overwrite each other: the second
    // lands in a suffixed directory.
    assert_eq!(entries.len(), 2, "two run dirs under {}", runs.display());
    let ledger = fs::read_to_string(ws.join("runs.jsonl")).unwrap();
    assert_eq!(ledger.lines().count(), 2, "{ledger}");
    let ids: Vec<String> = ledger
        .lines()
        .map(|l| {
            let v: serde_json::Value = serde_json::from_str(l).unwrap();
            v["runId"].as_str().unwrap().to_string()
        })
        .collect();
    assert_ne!(ids[0], ids[1], "run ids must differ: {ids:?}");

    let _ = fs::remove_dir_all(&ws);
}

#[test]
fn run_json_prints_the_result_with_repo_and_ref() {
    let ws = temp_dir("json");
    let out = stexo()
        .args([
            "run",
            "--factory",
            FIXTURE,
            "--stage",
            "review",
            "--repo",
            "acme-eng/storefront",
            "--ref",
            "main",
            "--workspace",
        ])
        .arg(&ws)
        .arg("--dry-run")
        .arg("--json")
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["status"], "dry-run");
    assert_eq!(v["stageId"], "review");
    assert_eq!(v["repo"], "acme-eng/storefront");
    assert_eq!(v["gitRef"], "main");
    assert!(v["runId"].as_str().unwrap().ends_with("-review"));
    assert!(v["startedAt"].as_str().unwrap().ends_with("+00:00"));

    let _ = fs::remove_dir_all(&ws);
}

#[cfg(unix)]
#[test]
fn run_invokes_the_harness_and_records_the_transcript() {
    use std::os::unix::fs::PermissionsExt;

    let ws = temp_dir("harness-ok");
    let fake = ws.join("fake-claude");
    fs::write(&fake, "#!/bin/sh\necho \"fake transcript for: $@\"\n").unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();

    let out = stexo()
        .args([
            "run",
            "--factory",
            FIXTURE,
            "--stage",
            "review",
            "--workspace",
        ])
        .arg(&ws)
        .env("STEXO_HARNESS_BIN", &fake)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.contains("status:     success"), "{s}");

    let (run_id, result) = run_result(&ws);
    assert_eq!(result["status"], "success");
    assert_eq!(result["exitCode"], 0);
    let run_dir = ws.join("runs").join(&run_id);
    let transcript = fs::read_to_string(run_dir.join("transcript.md")).unwrap();
    assert!(transcript.contains("fake transcript for:"), "{transcript}");
    assert!(
        transcript.contains("--append-system-prompt-file"),
        "{transcript}"
    );

    let _ = fs::remove_dir_all(&ws);
}

#[cfg(unix)]
#[test]
fn run_reports_agent_failure() {
    use std::os::unix::fs::PermissionsExt;

    let ws = temp_dir("harness-ko");
    let fake = ws.join("fake-claude");
    fs::write(&fake, "#!/bin/sh\necho boom >&2\nexit 3\n").unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();

    let out = stexo()
        .args([
            "run",
            "--factory",
            FIXTURE,
            "--stage",
            "review",
            "--workspace",
        ])
        .arg(&ws)
        .env("STEXO_HARNESS_BIN", &fake)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));

    let (run_id, result) = run_result(&ws);
    assert_eq!(result["status"], "failed");
    assert_eq!(result["exitCode"], 3);
    let transcript =
        fs::read_to_string(ws.join("runs").join(&run_id).join("transcript.md")).unwrap();
    assert!(transcript.contains("boom"), "{transcript}");

    let _ = fs::remove_dir_all(&ws);
}

#[test]
fn dry_run_records_validations_with_explicit_statuses() {
    let ws = temp_dir("validations");
    let out = stexo()
        .args([
            "run",
            "--factory",
            FIXTURE,
            "--stage",
            "review",
            "--workspace",
        ])
        .arg(&ws)
        .arg("--dry-run")
        .output()
        .unwrap();
    assert!(out.status.success());

    let (_run_id, result) = run_result(&ws);
    let vals = result["validations"].as_array().unwrap();
    assert_eq!(vals.len(), 3, "{vals:?}");
    for name in ["result-json-contract", "plan-digest-matches-manifest"] {
        let v = vals.iter().find(|v| v["name"] == name).unwrap();
        assert_eq!(v["severity"], "blocking", "{v}");
        assert_eq!(v["status"], "pass", "{v}");
    }
    let tr = vals
        .iter()
        .find(|v| v["name"] == "transcript-nonempty")
        .unwrap();
    assert_eq!(tr["severity"], "informational");
    assert_eq!(tr["status"], "skipped", "{tr}");

    // The checks are in the event ledger too.
    let run_dir = ws.join("runs").join(_run_id);
    let events = fs::read_to_string(run_dir.join("events.jsonl")).unwrap();
    assert!(events.contains("validation.passed"), "{events}");
    assert!(events.contains("validation.skipped"), "{events}");

    let _ = fs::remove_dir_all(&ws);
}

#[cfg(unix)]
#[test]
fn run_timeout_cancels_the_run() {
    use std::os::unix::fs::PermissionsExt;
    use std::time::Instant;

    let ws = temp_dir("timeout");
    let fake = ws.join("fake-claude");
    fs::write(&fake, "#!/bin/sh\necho started\nsleep 30\necho done\n").unwrap();
    fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();

    let t0 = Instant::now();
    let out = stexo()
        .args([
            "run",
            "--factory",
            FIXTURE,
            "--stage",
            "review",
            "--workspace",
        ])
        .arg(&ws)
        .args(["--timeout", "1"])
        .env("STEXO_HARNESS_BIN", &fake)
        .output()
        .unwrap();
    let elapsed = t0.elapsed();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        elapsed < std::time::Duration::from_secs(20),
        "the agent must be killed near the 1s deadline, took {elapsed:?}"
    );

    let (run_id, result) = run_result(&ws);
    assert_eq!(result["status"], "cancelled");
    assert_eq!(result["exitCode"], serde_json::Value::Null);

    let events = fs::read_to_string(ws.join("runs").join(&run_id).join("events.jsonl")).unwrap();
    assert!(events.contains("harness.failed"), "{events}");
    assert!(events.contains("\"reason\":\"timeout\""), "{events}");
    assert!(events.contains("run.cancelled"), "{events}");
    assert!(!events.contains("run.completed"), "{events}");

    // The partial transcript is kept as evidence.
    let transcript =
        fs::read_to_string(ws.join("runs").join(&run_id).join("transcript.md")).unwrap();
    assert!(transcript.contains("started"), "{transcript}");
    assert!(!transcript.contains("done"), "{transcript}");

    let _ = fs::remove_dir_all(&ws);
}

#[test]
fn show_reads_back_a_run_and_its_events() {
    let ws = temp_dir("show");
    let out = stexo()
        .args([
            "run",
            "--factory",
            FIXTURE,
            "--stage",
            "review",
            "--workspace",
        ])
        .arg(&ws)
        .arg("--dry-run")
        .output()
        .unwrap();
    assert!(out.status.success());

    let runs: Vec<_> = fs::read_dir(ws.join("runs")).unwrap().flatten().collect();
    assert_eq!(runs.len(), 1);
    let run_id = runs[0].file_name().to_str().unwrap().to_string();

    let out = stexo()
        .args(["show", &run_id, "--workspace"])
        .arg(&ws)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.contains("status:     dry-run"), "{s}");
    assert!(s.contains("run.created"), "{s}");
    assert!(s.contains("plan.resolved"), "{s}");

    let out = stexo()
        .args(["show", &run_id, "--workspace"])
        .arg(&ws)
        .arg("--json")
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["result"]["status"], "dry-run");
    assert_eq!(v["result"]["runId"], run_id);
    assert!(v["events"].as_array().unwrap().len() >= 4);

    let out = stexo()
        .args(["show", "no-such-run", "--workspace"])
        .arg(&ws)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no run"));

    let _ = fs::remove_dir_all(&ws);
}

#[test]
fn run_unknown_stage_fails_with_reason() {
    let ws = temp_dir("nope");
    let out = stexo()
        .args([
            "run",
            "--factory",
            FIXTURE,
            "--stage",
            "nope",
            "--workspace",
        ])
        .arg(&ws)
        .arg("--dry-run")
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no stage"));

    let _ = fs::remove_dir_all(&ws);
}
