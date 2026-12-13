//! End-to-end tests for `stexo check`.

use std::process::Command;

fn stexo() -> Command {
    Command::new(env!("CARGO_BIN_EXE_stexo"))
}

const FIXTURE: &str = "tests/fixtures/factory";

#[test]
fn check_fixture_is_ok_and_reports_unsupported_stages() {
    let out = stexo()
        .args(["check", "--factory", FIXTURE])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.contains("ok: the factory definition is valid"), "{s}");
    // The fixture's gated and nested stages are reported, not dropped.
    assert!(s.contains("gated"), "{s}");
    assert!(s.contains("loop"), "{s}");
}

#[test]
fn check_json_is_structured() {
    let out = stexo()
        .args(["check", "--factory", FIXTURE, "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["ok"], true);
    assert!(v["errors"].as_array().unwrap().is_empty());
    let unsupported = v["unsupported"].as_array().unwrap();
    assert!(
        unsupported
            .iter()
            .any(|u| u.as_str().unwrap().contains("gates")),
        "{unsupported:?}"
    );
    assert!(
        unsupported
            .iter()
            .any(|u| u.as_str().unwrap().contains("nested")),
        "{unsupported:?}"
    );
}

#[test]
fn check_bad_factory_fails_with_the_reason() {
    let out = stexo()
        .args(["check", "--factory", "tests/fixtures/bad-factory"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let s = String::from_utf8(out.stdout).unwrap();
    assert!(s.contains("unknown key"), "{s}");
}

#[test]
fn check_missing_factory_fails() {
    let out = stexo()
        .args(["check", "--factory", "tests/fixtures/does-not-exist"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
}
