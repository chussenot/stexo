//! End-to-end tests: each spawns the real binary cargo built for this crate.

use std::process::Command;

fn stexo() -> Command {
    Command::new(env!("CARGO_BIN_EXE_stexo"))
}

#[test]
fn version_reports_crate_and_version() {
    let out = stexo().arg("--version").output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert!(stdout.contains("stexo"));
    assert!(stdout.contains(env!("CARGO_PKG_VERSION")));
}

#[test]
fn hello_defaults_to_world() {
    let out = stexo().arg("hello").output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        "hello, world!"
    );
}

#[test]
fn hello_prints_greeting() {
    let out = stexo().args(["hello", "--name", "stexo"]).output().unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap().trim(),
        "hello, stexo!"
    );
}

#[test]
fn hello_json_is_valid() {
    let out = stexo()
        .args(["hello", "--name", "stexo", "--json"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["greeting"], "hello, stexo!");
    assert_eq!(v["name"], "stexo");
}

#[test]
fn completion_bash_is_nonempty() {
    let out = stexo().args(["completion", "bash"]).output().unwrap();
    assert!(out.status.success());
    assert!(out.stdout.len() > 100);
}

#[test]
fn unknown_subcommand_is_a_usage_error() {
    let out = stexo().arg("nope").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
}
