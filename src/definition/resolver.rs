//! Resolve one blueprint stage into a readable execution plan.
//!
//! No agent is launched here: resolution only reads the definition tree.
//! Inheritance follows SPEC §4: the worker's own frontmatter wins over the
//! factory's `workerDefaults`.

use anyhow::{anyhow, Context, Result};
use serde::Serialize;

use super::loader::{self, FactoryDefinition, Prompt, Stage};
use super::validation;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionPlan {
    pub factory_name: String,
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
    pub skills: Vec<String>,
    pub stage_inputs: Option<String>,
    pub stage_outputs: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Instruction {
    pub source: String,
    pub lines: usize,
    /// The full text, so phase 2 can write it into the run workspace without
    /// re-reading the definition tree.
    pub text: String,
}

pub fn resolve(def: &FactoryDefinition, stage_id: &str) -> Result<ExecutionPlan> {
    validation::validate_factory(def)?;
    let bp = def
        .factory
        .blueprint
        .as_ref()
        .ok_or_else(|| anyhow!("factory.yaml declares no blueprint; there is no stage to resolve"))?;
    let stage: &Stage = bp.stages.get(stage_id).ok_or_else(|| {
        anyhow!(
            "blueprint has no stage {stage_id:?} (declared: {})",
            bp.stages.keys().cloned().collect::<Vec<_>>().join(", ")
        )
    })?;

    let worker_id = stage
        .worker
        .clone()
        .or_else(|| bp.worker.clone())
        .ok_or_else(|| {
            anyhow!("stage {stage_id:?} names no worker and the blueprint has no default worker")
        })?;

    let worker = loader::load_worker(&def.root, &worker_id)
        .with_context(|| format!("stage {stage_id:?} resolves to worker {worker_id:?}"))?;
    let defaults = def.factory.worker_defaults.clone().unwrap_or_default();

    // SPEC §4: worker frontmatter overrides workerDefaults.
    let harness = worker.frontmatter.harness.clone();
    let model = harness
        .as_ref()
        .and_then(|h| h.model.clone())
        .or(defaults.model);
    let harness_type = harness.as_ref().and_then(|h| h.harness_type.clone());
    let runner = worker.frontmatter.runner.clone().or(defaults.runner);

    let mut instructions = vec![Instruction {
        source: format!("workers/{worker_id}/worker.md (body)"),
        lines: worker.instructions.lines().count(),
        text: worker.instructions.clone(),
    }];
    if let Some(prompt) = &stage.prompt {
        match prompt {
            Prompt::Inline(text) => instructions.push(Instruction {
                source: "blueprint stage prompt (inline)".to_string(),
                lines: text.lines().count(),
                text: text.clone(),
            }),
            Prompt::File { file } => {
                let path = def.root.join(file);
                let text = std::fs::read_to_string(&path)
                    .with_context(|| format!("stage prompt file {} not found", path.display()))?;
                instructions.push(Instruction {
                    source: file.clone(),
                    lines: text.lines().count(),
                    text,
                });
            }
        }
    }

    let repositories = def
        .factory
        .repositories
        .iter()
        .map(|r| format!("{}/{}", r.owner, r.name))
        .collect();
    let mut secrets = defaults.secrets;
    secrets.sort();
    secrets.dedup();

    Ok(ExecutionPlan {
        factory_name: def.factory.name.clone(),
        schema_version: def.factory.schema_version.clone(),
        stage_id: stage_id.to_string(),
        worker_role: worker.frontmatter.worker_role,
        worker_id,
        harness_type,
        model,
        runner,
        repositories,
        secrets,
        instructions,
        skills: loader::list_skills(&def.root, &worker_id),
        stage_inputs: stage.inputs.clone(),
        stage_outputs: stage.outputs.clone(),
    })
}
