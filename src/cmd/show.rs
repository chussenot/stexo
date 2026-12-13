//! `stexo show <run-id>`: read back one run's result and its event ledger
//! from the workspace. Read-only: nothing is re-resolved or re-executed.

use std::fs;
use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};

use crate::cli::ShowArgs;
use crate::cmd::run::print_result;
use crate::execution::result::RunResult;

pub fn run(args: &ShowArgs, json: bool) -> Result<u8> {
    let base = args
        .workspace
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(&args.factory).join(".stexo"));
    let run_dir = base.join("runs").join(&args.run_id);
    if !run_dir.is_dir() {
        return Err(anyhow!(
            "no run {:?} under {} (looked in {})",
            args.run_id,
            base.display(),
            run_dir.display()
        ));
    }
    let result_path = run_dir.join("result.json");
    let text = fs::read_to_string(&result_path)
        .with_context(|| format!("cannot read {}", result_path.display()))?;
    let result: RunResult = serde_json::from_str(&text)
        .with_context(|| format!("cannot parse {}", result_path.display()))?;

    let events_path = run_dir.join("events.jsonl");
    let mut events: Vec<serde_json::Value> = Vec::new();
    if events_path.is_file() {
        for line in fs::read_to_string(&events_path)?.lines() {
            if line.trim().is_empty() {
                continue;
            }
            events.push(
                serde_json::from_str(line)
                    .with_context(|| format!("cannot parse an event line of {}", events_path.display()))?,
            );
        }
    }

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "result": result,
                "events": events,
            }))?
        );
    } else {
        print_result(&result);
        if !events.is_empty() {
            println!("  events:");
            for ev in &events {
                let detail = ev.get("detail").map(|d| d.to_string()).unwrap_or_default();
                let suffix = if detail.is_empty() {
                    String::new()
                } else {
                    format!(" {detail}")
                };
                println!("    {} {}{}", ev["ts"], ev["event"], suffix);
            }
        }
    }
    Ok(crate::cmd::EXIT_OK)
}
