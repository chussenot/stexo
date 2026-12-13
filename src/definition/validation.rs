//! Validation of a loaded factory definition, before any resolution.
//!
//! Two kinds of checks: the invariants the OFS schema states explicitly
//! (schemaVersion, required keys, workerDefaults model XOR harness, stage
//! names, foreman uniqueness, runner existence, spawnableBy vs blueprint),
//! so a factory stexo cannot honor fails loudly here instead of being
//! silently misread at resolve time.

use anyhow::{anyhow, Context, Result};
use std::fs;

use super::loader::{self, FactoryDefinition};

/// schemaVersion values accepted today. The open spec pins `const "0.1"`;
/// Warp's product and its published examples still write "v1alpha1", so both
/// are accepted and the value is carried into the plan so the difference
/// stays visible instead of being silently normalised away.
pub const ACCEPTED_SCHEMA_VERSIONS: [&str; 2] = ["0.1", "v1alpha1"];

/// Stage names reserved by the blueprint schema (SPEC §5.3).
pub const RESERVED_STAGE_NAMES: [&str; 3] = ["start", "end", "foreman"];

/// workerRole values allowed by the worker schema (SPEC §5.2).
pub const WORKER_ROLES: [&str; 7] = [
    "foreman",
    "triage",
    "spec",
    "implement",
    "review",
    "verify",
    "custom",
];

pub fn validate_factory(def: &FactoryDefinition) -> Result<()> {
    validate_manifest(def)?;
    validate_workers(def)
}

/// The pure manifest checks: everything that does not need the filesystem.
pub fn validate_manifest(def: &FactoryDefinition) -> Result<()> {
    let f = &def.factory;
    let v = &f.schema_version;
    if !ACCEPTED_SCHEMA_VERSIONS.contains(&v.as_str()) {
        return Err(anyhow!(
            "factory.yaml: unsupported schemaVersion {v:?} (accepted: 0.1, v1alpha1; \
             the open spec pins const \"0.1\")"
        ));
    }
    if f.name.trim().is_empty() {
        return Err(anyhow!("factory.yaml: name must not be empty"));
    }
    if f.repositories.is_none() {
        return Err(anyhow!(
            "factory.yaml: repositories is required (SPEC §5.1), even if empty"
        ));
    }
    let defaults = f
        .worker_defaults
        .as_ref()
        .ok_or_else(|| anyhow!("factory.yaml: workerDefaults is required (SPEC §5.1)"))?;
    let has_model = defaults.model.is_some();
    let has_harness = defaults.harness.is_some();
    if has_model == has_harness {
        return Err(anyhow!(
            "factory.yaml: workerDefaults must declare exactly one of model or harness (SPEC §4)"
        ));
    }
    if let Some(bp) = &f.blueprint {
        if bp.stages.is_empty() {
            return Err(anyhow!("factory.yaml: blueprint declares no stages"));
        }
        for name in bp.stages.keys() {
            validate_stage_name(name)?;
        }
    }
    Ok(())
}

/// SPEC §5.3: stage names are non-empty, contain no '/', and are not the
/// reserved names start/end/foreman.
pub fn validate_stage_name(name: &str) -> Result<()> {
    if name.trim().is_empty() || name.contains('/') || RESERVED_STAGE_NAMES.contains(&name) {
        return Err(anyhow!(
            "invalid blueprint stage name {name:?}: must be non-empty, contain no '/', \
             and not be one of start/end/foreman (SPEC §5.3)"
        ));
    }
    Ok(())
}

fn check_runner_exists(def: &FactoryDefinition, runner: &str) -> Result<()> {
    loader::validate_name(runner)?;
    let path = loader::safe_join(&def.root, &format!("runners/{runner}.yaml"))?;
    if !path.is_file() {
        return Err(anyhow!(
            "runners/{runner}.yaml does not exist (SPEC §5.2: a referenced runner must be declared)"
        ));
    }
    Ok(())
}

/// SPEC §5.2: at least one worker, exactly one foreman, a valid workerRole
/// enum, no spawnableBy when a blueprint is declared, and every referenced
/// runner must exist.
fn validate_workers(def: &FactoryDefinition) -> Result<()> {
    let workers_dir = def.root.join("workers");
    let rd = fs::read_dir(&workers_dir)
        .with_context(|| format!("cannot read {}", workers_dir.display()))?;
    let mut names: Vec<String> = Vec::new();
    for e in rd.flatten() {
        if e.path().is_dir() {
            if let Some(n) = e.file_name().to_str() {
                names.push(n.to_string());
            }
        }
    }
    if names.is_empty() {
        return Err(anyhow!("factory tree declares no workers (SPEC §5.2)"));
    }
    names.sort();
    let mut foremen = 0;
    for n in &names {
        let w = loader::load_worker(&def.root, n)?;
        if let Some(role) = &w.frontmatter.worker_role {
            if !WORKER_ROLES.contains(&role.as_str()) {
                return Err(anyhow!(
                    "workers/{n}/worker.md: invalid workerRole {role:?} (allowed: {})",
                    WORKER_ROLES.join(", ")
                ));
            }
            if role == "foreman" {
                foremen += 1;
            }
        }
        if def.factory.blueprint.is_some() && w.frontmatter.spawnable_by.is_some() {
            return Err(anyhow!(
                "workers/{n}/worker.md: spawnableBy must not be declared when factory.yaml \
                 defines a blueprint (SPEC §5.2)"
            ));
        }
        if let Some(runner) = &w.frontmatter.runner {
            check_runner_exists(def, runner)?;
        }
    }
    if foremen != 1 {
        return Err(anyhow!(
            "factory tree must declare exactly one worker with workerRole: foreman, \
             found {foremen} (SPEC §5.2)"
        ));
    }
    if let Some(defaults) = &def.factory.worker_defaults {
        if let Some(runner) = &defaults.runner {
            check_runner_exists(def, runner)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::loader::FactoryYaml;
    use std::path::PathBuf;

    fn def(yaml: &str) -> FactoryDefinition {
        let factory: FactoryYaml = serde_yaml::from_str(yaml).unwrap();
        FactoryDefinition {
            root: PathBuf::from("."),
            factory_sha256: String::new(),
            factory,
        }
    }

    const OK: &str =
        "schemaVersion: \"0.1\"\nname: x\nrepositories: []\nworkerDefaults:\n  model: m\n";

    #[test]
    fn rejects_unknown_schema_version() {
        let y = OK.replace("\"0.1\"", "\"9.9\"");
        assert!(validate_manifest(&def(&y)).is_err());
    }

    #[test]
    fn rejects_empty_name() {
        let y = OK.replace("name: x", "name: \"\"");
        assert!(validate_manifest(&def(&y)).is_err());
    }

    #[test]
    fn accepts_both_known_versions() {
        assert!(validate_manifest(&def(OK)).is_ok());
        let legacy = OK.replace("\"0.1\"", "v1alpha1");
        assert!(validate_manifest(&def(&legacy)).is_ok());
    }

    #[test]
    fn requires_repositories_key() {
        let y = OK.replace("repositories: []\n", "");
        assert!(validate_manifest(&def(&y)).is_err());
    }

    #[test]
    fn requires_worker_defaults() {
        let y = OK.replace("workerDefaults:\n  model: m\n", "");
        assert!(validate_manifest(&def(&y)).is_err());
    }

    #[test]
    fn worker_defaults_model_xor_harness() {
        let both = OK.replace(
            "  model: m\n",
            "  model: m\n  harness:\n    type: claude-code\n    model: m\n",
        );
        assert!(validate_manifest(&def(&both)).is_err());
        let harness_only = OK.replace(
            "  model: m\n",
            "  harness:\n    type: claude-code\n    model: m\n",
        );
        assert!(validate_manifest(&def(&harness_only)).is_ok());
    }

    #[test]
    fn rejects_reserved_stage_name() {
        let y = format!("{OK}blueprint:\n  stages:\n    end:\n      worker: w\n");
        assert!(validate_manifest(&def(&y)).is_err());
        let y = format!("{OK}blueprint:\n  stages:\n    a/b:\n      worker: w\n");
        assert!(validate_manifest(&def(&y)).is_err());
    }
}
