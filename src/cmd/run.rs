//! `stexo run`: resolve a stage, prepare a run workspace, invoke the agent,
//! and write a structured result. Phase 2 of the adapter.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::Utc;

use crate::cli::RunArgs;
use crate::definition::{digest, loader, resolver};
use crate::execution::{events, harness, result, result::RunResult, validations, workspace};

pub fn run(args: &RunArgs, json: bool) -> Result<u8> {
    let def = loader::load_factory(Path::new(&args.factory))?;
    let plan = resolver::resolve(&def, &args.stage)?;

    let started = Utc::now();
    let run_id = workspace::run_id(&args.stage, started);
    let base = args
        .workspace
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| def.root.join(".stexo"));
    let ws = workspace::prepare(&def.root, &plan, &base, &run_id)?;
    let run_id = ws.run_id.clone();
    let events_path = ws.dir.join("events.jsonl");
    let emit = |name: &str, detail: Option<serde_json::Value>| {
        let _ = events::append(
            &events_path,
            &events::event(&run_id, ws.attempt, name, detail),
        );
    };

    emit(
        "run.created",
        Some(serde_json::json!({
            "factory": plan.factory_name,
            "factorySha256": plan.factory_sha256,
            "stage": plan.stage_id,
            "workspace": ws.dir.display().to_string(),
        })),
    );
    emit(
        "plan.resolved",
        Some(serde_json::json!({
            "planSha256": ws.plan_sha256,
            "contractVersion": plan.contract_version,
            "unsupported": plan.unsupported,
        })),
    );
    emit(
        "workspace.prepared",
        Some(serde_json::json!({
            "instructions": ws.instructions.display().to_string(),
            "skills": plan.skills.iter().map(|s| &s.name).collect::<Vec<_>>(),
        })),
    );

    let prompt = run_prompt(&plan, args);

    let (status, exit_code, command, transcript) = if args.dry_run {
        let cmd = harness::build_command(&plan, &ws.dir, &prompt)?;
        ("dry-run".to_string(), None, Some(cmd.display()), None)
    } else {
        let cmd = harness::build_command(&plan, &ws.dir, &prompt)?;
        emit(
            "harness.started",
            Some(serde_json::json!({"command": cmd.display()})),
        );
        let timeout = args.timeout.map(std::time::Duration::from_secs);
        match harness::run(&cmd, &ws.dir, timeout)? {
            harness::HarnessOutcome::Exited { code, transcript } => {
                let transcript_path = ws.dir.join("transcript.md");
                fs::write(&transcript_path, &transcript)
                    .with_context(|| format!("cannot write {}", transcript_path.display()))?;
                emit(
                    "harness.stdout",
                    Some(serde_json::json!({
                        "sha256": digest::sha256_hex(transcript.as_bytes()),
                        "bytes": transcript.len(),
                    })),
                );
                if code == Some(0) {
                    emit(
                        "harness.completed",
                        Some(serde_json::json!({"exitCode": 0})),
                    );
                } else {
                    emit(
                        "harness.failed",
                        Some(serde_json::json!({"exitCode": code})),
                    );
                }
                let status = if code == Some(0) { "success" } else { "failed" };
                (
                    status.to_string(),
                    code,
                    Some(cmd.display()),
                    Some(transcript_path.display().to_string()),
                )
            }
            harness::HarnessOutcome::TimedOut { transcript } => {
                // The child was killed after --timeout: keep whatever it
                // printed as evidence, then record the run as cancelled.
                let transcript_path = ws.dir.join("transcript.md");
                fs::write(&transcript_path, &transcript)
                    .with_context(|| format!("cannot write {}", transcript_path.display()))?;
                emit(
                    "harness.stdout",
                    Some(serde_json::json!({
                        "sha256": digest::sha256_hex(transcript.as_bytes()),
                        "bytes": transcript.len(),
                    })),
                );
                emit(
                    "harness.failed",
                    Some(serde_json::json!({
                        "reason": "timeout",
                        "timeoutSecs": args.timeout,
                    })),
                );
                (
                    "cancelled".to_string(),
                    None,
                    Some(cmd.display()),
                    Some(transcript_path.display().to_string()),
                )
            }
        }
    };

    let finished = Utc::now();
    let result = RunResult {
        contract_version: result::RESULT_CONTRACT_VERSION,
        run_id: run_id.clone(),
        attempt_id: ws.attempt,
        factory: plan.factory_name.clone(),
        factory_sha256: plan.factory_sha256.clone(),
        plan_sha256: ws.plan_sha256.clone(),
        schema_version: plan.schema_version.clone(),
        stage_id: plan.stage_id.clone(),
        worker_id: plan.worker_id.clone(),
        worker_role: plan.worker_role.clone(),
        harness_type: plan.harness_type.clone(),
        model: plan.model.clone(),
        runner: plan.runner.clone(),
        repo: args.repo.clone(),
        git_ref: args.git_ref.clone(),
        resolved_commit: None,
        provenance: result::Provenance {
            repo: "reported".to_string(),
            git_ref: "reported".to_string(),
            resolved_commit: "unavailable".to_string(),
        },
        status: status.clone(),
        exit_code,
        command,
        workspace: ws.dir.display().to_string(),
        instructions: ws.instructions.display().to_string(),
        events: events_path.display().to_string(),
        validations: Vec::new(),
        artifacts: Vec::new(),
        transcript,
        started_at: started.to_rfc3339(),
        finished_at: finished.to_rfc3339(),
        duration_ms: (finished - started).num_milliseconds() as u64,
    };

    // Write the result first (with empty validations), then validate the
    // finished workspace against it, record the checks, and rewrite. A
    // blocking failure marks the run failed even when the agent exited 0:
    // broken evidence is not a success.
    let result_json = ws.dir.join("result.json");
    fs::write(&result_json, serde_json::to_string_pretty(&result)?)
        .with_context(|| format!("cannot write {}", result_json.display()))?;

    let mut result = result;
    result.validations = validations::run_validations(&ws.dir);
    for v in &result.validations {
        let event = match v.status.as_str() {
            "pass" => "validation.passed",
            "fail" => "validation.failed",
            _ => "validation.skipped",
        };
        emit(
            event,
            Some(serde_json::json!({
                "name": v.name,
                "severity": v.severity,
                "message": v.message,
            })),
        );
    }
    if validations::has_blocking_failure(&result.validations) {
        result.status = "failed".to_string();
    }
    fs::write(&result_json, serde_json::to_string_pretty(&result)?)
        .with_context(|| format!("cannot write {}", result_json.display()))?;

    emit(
        match result.status.as_str() {
            "success" | "dry-run" => "run.completed",
            "cancelled" => "run.cancelled",
            _ => "run.failed",
        },
        Some(serde_json::json!({
            "status": result.status,
            "exitCode": result.exit_code,
            "result": result_json.display().to_string(),
        })),
    );

    // One JSON line per run, ledger-style, at the workspace base.
    let ledger = base.join("runs.jsonl");
    let mut line = serde_json::to_string(&result)?;
    line.push('\n');
    let mut file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&ledger)
        .with_context(|| format!("cannot append to {}", ledger.display()))?;
    file.write_all(line.as_bytes())
        .with_context(|| format!("cannot write {}", ledger.display()))?;

    if json {
        println!("{}", serde_json::to_string_pretty(&result)?);
    } else {
        print_result(&result);
    }

    Ok(
        if result.status == "success" || result.status == "dry-run" {
            crate::cmd::EXIT_OK
        } else {
            crate::cmd::EXIT_ERROR
        },
    )
}

/// The prompt handed to the agent: the stage inputs when the blueprint
/// declares them, plus the target repo/ref when given on the command line.
fn run_prompt(plan: &resolver::ExecutionPlan, args: &RunArgs) -> String {
    let mut parts: Vec<String> = Vec::new();
    if let Some(inputs) = &plan.stage_inputs {
        parts.push(inputs.clone());
    } else {
        parts.push(format!(
            "Run blueprint stage `{}` of factory `{}`.",
            plan.stage_id, plan.factory_name
        ));
    }
    if let Some(repo) = &args.repo {
        let mut s = format!("Target repository: {repo}");
        if let Some(r) = &args.git_ref {
            s.push_str(&format!(" at ref {r}"));
        }
        parts.push(s);
    }
    parts.join("\n\n")
}

pub(crate) fn print_result(r: &RunResult) {
    println!("run {} (attempt {})", r.run_id, r.attempt_id);
    println!(
        "  factory:    {} (schemaVersion {}, sha256 {}…)",
        r.factory,
        r.schema_version,
        &r.factory_sha256[..12]
    );
    println!("  stage:      {} -> worker {}", r.stage_id, r.worker_id);
    if let Some(m) = &r.model {
        println!("  model:      {m}");
    }
    if let Some(cmd) = &r.command {
        println!("  command:    {cmd}");
    }
    println!("  status:     {}", r.status);
    if let Some(code) = r.exit_code {
        println!("  exit code:  {code}");
    }
    println!("  workspace:  {}", r.workspace);
    println!("  result:     {}/result.json", r.workspace);
    println!("  events:     {}/events.jsonl", r.workspace);
    if let Some(t) = &r.transcript {
        println!("  transcript: {t}");
    }
}
