//! `stexo resolve`: load a factory definition, resolve one stage, print the
//! execution plan. Phase 1: no agent is launched.

use std::path::Path;

use anyhow::Result;

use crate::cli::ResolveArgs;
use crate::definition::loader;
use crate::definition::resolver::{self, ExecutionPlan};

pub fn run(args: &ResolveArgs, json: bool) -> Result<u8> {
    let def = loader::load_factory(Path::new(&args.factory))?;
    let plan = resolver::resolve(&def, &args.stage)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&plan)?);
    } else {
        print_plan(&plan);
    }
    Ok(crate::cmd::EXIT_OK)
}

fn print_plan(plan: &ExecutionPlan) {
    println!("execution plan (resolve only, no agent launched, contract v1)");
    println!(
        "  factory:    {} (schemaVersion {}, sha256 {}…)",
        plan.factory_name,
        plan.schema_version,
        &plan.factory_sha256[..12]
    );
    println!("  stage:      {}", plan.stage_id);
    let role = plan
        .worker_role
        .as_ref()
        .map(|r| format!(" (role: {r})"))
        .unwrap_or_default();
    println!("  worker:     {}{}", plan.worker_id, role);
    let harness = plan.harness_type.as_deref().unwrap_or("unspecified");
    let model = plan
        .model
        .as_ref()
        .map(|m| format!(", model {m}"))
        .unwrap_or_default();
    println!("  harness:    {harness}{model}");
    if let Some(r) = &plan.runner {
        println!("  runner:     {r}");
    }
    if !plan.repositories.is_empty() {
        println!("  repositories: {}", plan.repositories.join(", "));
    }
    if !plan.secrets.is_empty() {
        println!("  secrets:    {}", plan.secrets.join(", "));
    }
    println!("  instructions:");
    for i in &plan.instructions {
        println!("    - {} ({} lines)", i.source, i.lines);
    }
    if !plan.skills.is_empty() {
        let names: Vec<&str> = plan.skills.iter().map(|s| s.name.as_str()).collect();
        println!("  skills:     {}", names.join(", "));
    }
    if let Some(o) = &plan.stage_outputs {
        println!("  stage outputs: {o}");
    }
    if !plan.unsupported.is_empty() {
        println!("  unsupported (recorded, not executed):");
        for u in &plan.unsupported {
            println!("    - {u}");
        }
    }
}
