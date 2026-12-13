//! End-to-end tests for `stexo resolve` against the fixture factory.

use std::process::Command;

fn stexo() -> Command {
    Command::new(env!("CARGO_BIN_EXE_stexo"))
}

const FIXTURE: &str = "tests/fixtures/factory";

#[test]
fn resolve_stage_prints_readable_plan() {
    let out = stexo()
        .args(["resolve", "--factory", FIXTURE, "--stage", "triage"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(
        s.contains("no agent launched"),
        "plan says what it does: {s}"
    );
    assert!(s.contains("factory:    acme-engineering"), "{s}");
    assert!(s.contains("stage:      triage"), "{s}");
    assert!(s.contains("worker:     implement (role: implement)"), "{s}");
    // The worker's own frontmatter model wins over workerDefaults.
    assert!(s.contains("model claude-opus-4-6"), "{s}");
    assert!(s.contains("runner:     linux-standard"), "{s}");
    assert!(s.contains("acme-eng/storefront"), "{s}");
    assert!(s.contains("stages/implement.md"), "{s}");
    assert!(s.contains("workers/implement/worker.md (body)"), "{s}");
    // Factory-wide and worker-scoped skills are both listed.
    assert!(s.contains("repo-hygiene"), "{s}");
    assert!(s.contains("pr-flow"), "{s}");
    // The workflow entry point is recorded as unsupported, not executed.
    assert!(s.contains("blueprint.start"), "{s}");
}

#[test]
fn resolve_json_is_structured() {
    let out = stexo()
        .args([
            "resolve",
            "--factory",
            FIXTURE,
            "--stage",
            "review",
            "--json",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["factoryName"], "acme-engineering");
    assert_eq!(v["schemaVersion"], "0.1");
    assert_eq!(v["stageId"], "review");
    assert_eq!(v["workerId"], "implement");
    assert_eq!(v["workerRole"], "implement");
    assert_eq!(v["harnessType"], "claude-code");
    assert_eq!(v["model"], "claude-opus-4-6");
    assert_eq!(v["runner"], "linux-standard");
    assert_eq!(v["repositories"][0], "acme-eng/storefront");
    let instructions = v["instructions"].as_array().unwrap();
    assert!(instructions
        .iter()
        .any(|i| i["source"] == "blueprint stage prompt (inline)"));
    let skills = v["skills"].as_array().unwrap();
    let names: Vec<&str> = skills.iter().map(|s| s["name"].as_str().unwrap()).collect();
    assert!(names.contains(&"repo-hygiene"));
    assert!(names.contains(&"pr-flow"));
    let pr_flow = skills.iter().find(|s| s["name"] == "pr-flow").unwrap();
    assert_eq!(pr_flow["precedence"], "worker");
    assert_eq!(pr_flow["sha256"].as_str().unwrap().len(), 64);
    let hygiene = skills.iter().find(|s| s["name"] == "repo-hygiene").unwrap();
    assert_eq!(hygiene["precedence"], "factory");
    // Contract v1: versioned plan with digests.
    assert_eq!(v["contractVersion"], 1);
    assert_eq!(v["factorySha256"].as_str().unwrap().len(), 64);
    assert_eq!(v["instructions"][0]["sha256"].as_str().unwrap().len(), 64);
    // Constructs stexo does not execute are recorded, not dropped.
    let unsupported = v["unsupported"].as_array().unwrap();
    assert!(
        unsupported
            .iter()
            .any(|u| u.as_str().unwrap().contains("blueprint.start")),
        "{unsupported:?}"
    );
}

#[test]
fn resolve_unknown_stage_fails_with_reason() {
    let out = stexo()
        .args(["resolve", "--factory", FIXTURE, "--stage", "nope"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("no stage"));
}

#[test]
fn resolve_missing_factory_fails_with_reason() {
    let out = stexo()
        .args([
            "resolve",
            "--factory",
            "tests/fixtures/does-not-exist",
            "--stage",
            "triage",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("factory.yaml"));
}

#[test]
fn resolve_missing_prompt_file_fails_with_reason() {
    let out = stexo()
        .args(["resolve", "--factory", FIXTURE, "--stage", "broken"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stderr).contains("not found"));
}

#[test]
fn resolve_gated_stage_fails_explicitly() {
    let out = stexo()
        .args(["resolve", "--factory", FIXTURE, "--stage", "gated"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("gates"),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn resolve_nested_scope_fails_explicitly() {
    let out = stexo()
        .args(["resolve", "--factory", FIXTURE, "--stage", "loop"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("nested"),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn resolve_prompt_file_escaping_the_root_fails() {
    let out = stexo()
        .args(["resolve", "--factory", FIXTURE, "--stage", "escape"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("escapes the factory root"),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn resolve_factory_with_unknown_key_fails() {
    let out = stexo()
        .args([
            "resolve",
            "--factory",
            "tests/fixtures/bad-factory",
            "--stage",
            "anything",
        ])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&out.stderr).contains("unknown key"),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
