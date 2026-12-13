//! `stexo check`: validate a factory definition and report what stexo does
//! with it, without resolving a stage or launching anything. Exit `0` when
//! the definition is valid for stexo, `1` when it is not.

use std::path::Path;

use anyhow::Result;
use serde::Serialize;

use crate::cli::CheckArgs;
use crate::definition::{loader, validation};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct CheckJson {
    ok: bool,
    errors: Vec<String>,
    /// Constructs present in the tree that stexo reports but does not
    /// execute. Listed, never silently dropped.
    unsupported: Vec<String>,
}

pub fn run(args: &CheckArgs, json: bool) -> Result<u8> {
    let mut errors: Vec<String> = Vec::new();
    let mut unsupported: Vec<String> = Vec::new();

    let def = match loader::load_factory(Path::new(&args.factory)) {
        Ok(d) => Some(d),
        Err(e) => {
            errors.push(format!("{e:#}"));
            None
        }
    };
    if let Some(def) = &def {
        if let Err(e) = validation::validate_factory(def) {
            errors.push(format!("{e:#}"));
        }
        // Resource kinds stexo does not execute: reported, not ignored.
        for dir in ["automations", "webhooks", "scorers", "benchmarks"] {
            if def.root.join(dir).is_dir() {
                unsupported.push(format!("{dir}/: present, not executed by stexo"));
            }
        }
        if let Some(bp) = &def.factory.blueprint {
            for (name, st) in &bp.stages {
                if st.gates.is_some() {
                    unsupported.push(format!("stage {name}: gates are not executed by stexo"));
                } else if st.start.is_some() || st.stages.is_some() {
                    unsupported.push(format!(
                        "stage {name}: nested scopes are not resolved by stexo"
                    ));
                }
            }
        }
    }

    let ok = errors.is_empty();
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&CheckJson {
                ok,
                errors,
                unsupported,
            })?
        );
    } else {
        println!("check {}", args.factory);
        for e in &errors {
            println!("  x {e}");
        }
        for u in &unsupported {
            println!("  ! {u}");
        }
        if ok {
            println!("  ok: the factory definition is valid for stexo");
        }
    }
    Ok(if ok {
        crate::cmd::EXIT_OK
    } else {
        crate::cmd::EXIT_ERROR
    })
}
