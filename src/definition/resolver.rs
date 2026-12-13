//! Resolve one blueprint stage into a readable execution plan.
//!
//! No agent is launched here: resolution only reads the definition tree.
//! Inheritance follows SPEC §4: the worker's own frontmatter wins over the
//! factory's `workerDefaults`, and `model` is shorthand for the runtime's
//! default harness (stexo's default harness is claude-code).
//!
//! Constructs stexo cannot honor are never silently ignored: execution-
//! changing ones (gates, nested scopes) fail here, everything else is
//! recorded in the plan's `unsupported` list. The plan is a versioned,
//! serde-generated contract (contractVersion 1): every instruction and skill
//! carries a sha256 digest, and the plan itself is digested when written to
//! the run workspace.

use anyhow::{anyhow, Context, Result};
use serde::Serialize;

use super::digest;
use super::loader::{self, FactoryDefinition, Prompt, Stage};
use super::validation;

/// The harness selected when only a `model` is given (SPEC §4: `model` is
/// shorthand for the runtime's default agent harness).
pub const DEFAULT_HARNESS: &str = "claude-code";

/// Version of the serialized execution plan contract.
pub const PLAN_CONTRACT_VERSION: u32 = 1;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionPlan {
    pub contract_version: u32,
    pub factory_name: String,
    /// Canonical path of the factory root the plan was resolved from.
    pub factory_root: String,
    /// sha256 of the raw factory.yaml bytes.
    pub factory_sha256: String,
    pub schema_version: String,
    pub stage_id: String,
    pub worker_id: String,
    pub worker_role: Option<String>,
    pub harness_type: Option<String>,
    pub model: Option<String>,
    pub runner: Option<String>,
    pub repositories: Vec<String>,
    pub secrets: Vec<String>,
    pub instructions: Vec<Instruction>,
    pub skills: Vec<SkillRef>,
    pub stage_inputs: Option<String>,
    pub stage_outputs: Option<String>,
    /// OFS constructs present in the definition that stexo records but does
    /// not execute. Empty means nothing was ignored.
    pub unsupported: Vec<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Instruction {
    pub source: String,
    pub lines: usize,
    /// sha256 of `text`.
    pub sha256: String,
    /// The full text, so phase 2 can write it into the run workspace without
    /// re-reading the definition tree.
    pub text: String,
}

/// One skill the plan resolves, deterministically: worker-scoped skills win
/// over factory-wide ones (SPEC §4), and the winning file is digested.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkillRef {
    pub name: String,
    /// Path of the SKILL.md that won, relative to the factory root.
    pub source: String,
    /// "worker" or "factory".
    pub precedence: String,
    /// sha256 of the SKILL.md bytes.
    pub sha256: String,
}

pub fn resolve(def: &FactoryDefinition, stage_id: &str) -> Result<ExecutionPlan> {
    validation::validate_factory(def)?;
    let bp = def
        .factory
        .blueprint
        .as_ref()
        .ok_or_else(|| anyhow!("factory.yaml declares no blueprint; no stage to resolve"))?;
    let stage: &Stage = bp.stages.get(stage_id).ok_or_else(|| {
        anyhow!(
            "blueprint has no stage {stage_id:?} (declared: {})",
            bp.stages.keys().cloned().collect::<Vec<_>>().join(", ")
        )
    })?;

    // Execution-changing constructs fail explicitly; the rest are recorded.
    if stage.gates.is_some() {
        return Err(anyhow!(
            "stage {stage_id:?} declares gates: human-in-the-loop pauses are not \
             executed by stexo"
        ));
    }
    if stage.start.is_some() || stage.stages.is_some() {
        return Err(anyhow!(
            "stage {stage_id:?} is a nested blueprint scope: stexo resolves leaf stages only"
        ));
    }
    let mut unsupported: Vec<String> = Vec::new();
    if bp.start.is_some() {
        unsupported.push(
            "blueprint.start: the workflow entry point; stexo resolves one stage directly"
                .to_string(),
        );
    }
    if stage.to.is_some() {
        unsupported.push(format!(
            "stage `{stage_id}`.to: workflow transitions are orchestration, outside stexo's scope"
        ));
    }
    let f = &def.factory;
    if f.mcp_servers.is_some() {
        unsupported.push("factory.yaml mcpServers: not passed to the harness".to_string());
    }
    if f.network_policy.is_some() {
        unsupported.push("factory.yaml networkPolicy: not enforced by stexo".to_string());
    }
    if f.integrations.is_some() {
        unsupported
            .push("factory.yaml integrations: managed by the runtime, not stexo".to_string());
    }
    if f.cloud_providers.is_some() {
        unsupported
            .push("factory.yaml cloudProviders: managed by the runtime, not stexo".to_string());
    }
    if f.scorer_defaults.is_some() {
        unsupported
            .push("factory.yaml scorerDefaults: scorers are outside stexo's scope".to_string());
    }
    if f.code_forges.is_some() {
        unsupported
            .push("factory.yaml codeForges: repositories are recorded as owner/name".to_string());
    }
    if f.secrets.is_some() {
        unsupported.push(
            "factory.yaml secrets: secret values are runtime-managed; only the worker-selected \
             names are recorded"
                .to_string(),
        );
    }
    let repos = f.repositories.clone().unwrap_or_default();
    if repos.iter().any(|r| r.code_forge.is_some()) {
        unsupported.push("repositories[].codeForge: recorded as owner/name only".to_string());
    }
    if repos.iter().any(|r| r.deferred == Some(true)) {
        unsupported
            .push("repositories[].deferred: stexo does not check out repositories".to_string());
    }

    let worker_id = stage
        .worker
        .clone()
        .or_else(|| bp.worker.clone())
        .ok_or_else(|| {
            anyhow!("stage {stage_id:?} has no worker and no blueprint default worker")
        })?;
    loader::validate_name(&worker_id)?;
    let worker = loader::load_worker(&def.root, &worker_id)
        .with_context(|| format!("stage {stage_id:?} resolves to worker {worker_id:?}"))?;
    let defaults = def.factory.worker_defaults.clone().unwrap_or_default();

    // SPEC §4: worker frontmatter overrides workerDefaults.
    let w_harness = worker.frontmatter.harness.clone();
    let d_harness = defaults.harness.clone();
    let model = worker
        .frontmatter
        .model
        .clone()
        .or_else(|| w_harness.as_ref().and_then(|h| h.model.clone()))
        .or_else(|| d_harness.as_ref().and_then(|h| h.model.clone()))
        .or_else(|| defaults.model.clone());
    let harness_type = w_harness
        .as_ref()
        .and_then(|h| h.harness_type.clone())
        .or_else(|| d_harness.as_ref().and_then(|h| h.harness_type.clone()))
        .or_else(|| model.as_ref().map(|_| DEFAULT_HARNESS.to_string()))
        .ok_or_else(|| {
            anyhow!("no harness: workerDefaults must declare model or harness (SPEC §4)")
        })?;
    if let Some(h) = &w_harness {
        if h.reasoning_level.is_some() {
            unsupported.push(format!(
                "workers/{worker_id}/worker.md harness.reasoningLevel: not passed to {DEFAULT_HARNESS}"
            ));
        }
        if h.auth.is_some() {
            unsupported.push(format!(
                "workers/{worker_id}/worker.md harness.auth: authentication is runtime-managed"
            ));
        }
    }
    if worker.frontmatter.mcp_servers.is_some() {
        unsupported.push(format!(
            "workers/{worker_id}/worker.md mcpServers: not passed to the harness"
        ));
    }
    if worker.frontmatter.required_repos.is_some() {
        unsupported.push(format!(
            "workers/{worker_id}/worker.md requiredRepos: stexo does not check out repositories; \
             the target repo is recorded only"
        ));
    }
    if worker.frontmatter.network_policy.is_some() {
        unsupported.push(format!(
            "workers/{worker_id}/worker.md networkPolicy: not enforced by stexo"
        ));
    }
    if worker.frontmatter.spawnable_by.is_some() {
        unsupported.push(format!(
            "workers/{worker_id}/worker.md spawnableBy: child-run spawning is outside stexo's scope"
        ));
    }
    if defaults.mcp_servers.is_some() {
        unsupported
            .push("factory.yaml workerDefaults.mcpServers: not passed to the harness".to_string());
    }

    let runner = worker.frontmatter.runner.clone().or(defaults.runner);
    // SPEC §4: lists replace, they do not merge; a worker's own secrets
    // list replaces the inherited one.
    let mut secrets = worker
        .frontmatter
        .secrets
        .clone()
        .unwrap_or(defaults.secrets);
    secrets.sort();
    secrets.dedup();

    let mut instructions = vec![Instruction {
        source: format!("workers/{worker_id}/worker.md (body)"),
        lines: worker.instructions.lines().count(),
        sha256: digest::sha256_hex(worker.instructions.as_bytes()),
        text: worker.instructions.clone(),
    }];
    if let Some(prompt) = &stage.prompt {
        match prompt {
            Prompt::Inline(text) => instructions.push(Instruction {
                source: "blueprint stage prompt (inline)".to_string(),
                lines: text.lines().count(),
                sha256: digest::sha256_hex(text.as_bytes()),
                text: text.clone(),
            }),
            Prompt::File { file } => {
                let path = loader::safe_join(&def.root, file)
                    .with_context(|| format!("stage prompt file {file:?} of stage {stage_id:?}"))?;
                let text = std::fs::read_to_string(&path)
                    .with_context(|| format!("stage prompt file {} not found", path.display()))?;
                instructions.push(Instruction {
                    source: file.clone(),
                    lines: text.lines().count(),
                    sha256: digest::sha256_hex(text.as_bytes()),
                    text,
                });
            }
        }
    }

    let repositories = repos
        .iter()
        .map(|r| format!("{}/{}", r.owner, r.name))
        .collect();

    // Skills resolve deterministically: worker scope wins, and the winning
    // SKILL.md is digested so the workspace copy can be verified later.
    let mut skills = Vec::new();
    for name in loader::list_skills(&def.root, &worker_id)? {
        let (path, precedence) = loader::skill_source(&def.root, &worker_id, &name)?;
        let bytes = std::fs::read(&path)
            .with_context(|| format!("cannot read skill file {}", path.display()))?;
        let source = path
            .strip_prefix(&def.root)
            .unwrap_or(path.as_path())
            .display()
            .to_string();
        skills.push(SkillRef {
            name,
            source,
            precedence: precedence.to_string(),
            sha256: digest::sha256_hex(&bytes),
        });
    }

    Ok(ExecutionPlan {
        contract_version: PLAN_CONTRACT_VERSION,
        factory_name: def.factory.name.clone(),
        factory_root: def.root.display().to_string(),
        factory_sha256: def.factory_sha256.clone(),
        schema_version: def.factory.schema_version.clone(),
        stage_id: stage_id.to_string(),
        worker_role: worker.frontmatter.worker_role,
        worker_id,
        harness_type: Some(harness_type),
        model,
        runner,
        repositories,
        secrets,
        instructions,
        skills,
        stage_inputs: stage.inputs.clone(),
        stage_outputs: stage.outputs.clone(),
        unsupported,
    })
}
