//! Materialize a run workspace on disk from an execution plan.
//!
//! Layout of `<base>/runs/<run-id>/`:
//!
//! ```text
//! plan.json               the resolved execution plan, as JSON
//! instructions.md         worker body + stage prompt: the agent's system context
//! skills/<name>/SKILL.md  a copy of every skill the plan lists
//! transcript.md           the agent's output, written after the run
//! result.json             the structured run record, written after the run
//! ```
//!
//! A run directory is never overwritten: if `<run-id>` is already taken, the
//! next attempt gets `<run-id>-a2`, `-a3`, ... and the attempt number is
//! recorded in the result.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};

use crate::definition::loader;
use crate::definition::resolver::ExecutionPlan;

/// A prepared run workspace.
pub struct Workspace {
    pub dir: PathBuf,
    pub instructions: PathBuf,
    /// The final run id: `<run-id>` for the first attempt, `<run-id>-aN`
    /// when the id was already taken.
    pub run_id: String,
    /// 1 for the first attempt in a directory, 2, 3, ... on collision.
    pub attempt: u32,
}

/// `<YYYYMMDDTHHMMSSZ>-<stage>`, with the stage sanitized to a safe directory
/// name. Second resolution is enough for a CLI run id: readable when sorted,
/// unique between two stages started in the same second.
pub fn run_id(stage: &str, now: DateTime<Utc>) -> String {
    let safe = sanitize(stage);
    format!("{}-{safe}", now.format("%Y%m%dT%H%M%SZ"))
}

/// Stage id -> safe directory name component.
fn sanitize(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// Create `<base>/runs/<run_id>/` and write plan.json, instructions.md and the
/// skills into it. Fails rather than reusing an existing run directory; on a
/// collision the caller-visible id is suffixed with the attempt number.
pub fn prepare(
    factory_root: &Path,
    plan: &ExecutionPlan,
    base: &Path,
    run_id: &str,
) -> Result<Workspace> {
    let runs = base.join("runs");
    fs::create_dir_all(&runs).with_context(|| format!("cannot create {}", runs.display()))?;

    // Never overwrite a previous attempt: suffix -a2, -a3, ... on collision.
    let mut attempt: u32 = 1;
    let mut dir = runs.join(run_id);
    while dir.exists() {
        attempt += 1;
        dir = runs.join(format!("{run_id}-a{attempt}"));
    }
    fs::create_dir(&dir).with_context(|| format!("cannot create {}", dir.display()))?;
    let final_id = dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(run_id)
        .to_string();

    let plan_json = dir.join("plan.json");
    let plan_text = serde_json::to_string_pretty(plan)?;
    fs::write(&plan_json, &plan_text)
        .with_context(|| format!("cannot write {}", plan_json.display()))?;

    let instructions = dir.join("instructions.md");
    fs::write(&instructions, instructions_md(plan))
        .with_context(|| format!("cannot write {}", instructions.display()))?;

    copy_skills(
        factory_root,
        &plan.worker_id,
        &plan.skills,
        &dir.join("skills"),
    )?;

    Ok(Workspace {
        dir,
        instructions,
        run_id: final_id,
        attempt,
    })
}

/// The agent's system context: every instruction of the plan, in order.
pub fn instructions_md(plan: &ExecutionPlan) -> String {
    let mut out = format!(
        "# Instructions for stage `{}` of factory `{}`\n\n",
        plan.stage_id, plan.factory_name
    );
    for (i, ins) in plan.instructions.iter().enumerate() {
        out.push_str(&format!(
            "## {}. {}\n\n{}\n\n",
            i + 1,
            ins.source,
            ins.text.trim_end()
        ));
    }
    out
}

/// Copy each skill the plan lists into the workspace. Worker-scoped skills win
/// over factory-wide ones on name collision (SPEC §4 skills precedence), which
/// is also the order `loader::list_skills` reports them in. Sources are
/// resolved through `safe_join`, so a symlinked or escaping skill fails the
/// copy instead of being read from outside the factory root.
pub fn copy_skills(
    factory_root: &Path,
    worker: &str,
    skills: &[String],
    dest_root: &Path,
) -> Result<Vec<String>> {
    let mut copied = Vec::new();
    for name in skills {
        let worker_skill = loader::safe_join(
            factory_root,
            &format!("workers/{worker}/skills/{name}/SKILL.md"),
        )?;
        let factory_skill =
            loader::safe_join(factory_root, &format!("skills/{name}/SKILL.md"))?;
        let src = if worker_skill.is_file() {
            worker_skill
        } else if factory_skill.is_file() {
            factory_skill
        } else {
            continue;
        };
        let dest = dest_root.join(name).join("SKILL.md");
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("cannot create {}", parent.display()))?;
        }
        fs::copy(&src, &dest)
            .with_context(|| format!("cannot copy {} to {}", src.display(), dest.display()))?;
        copied.push(name.clone());
    }
    Ok(copied)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/factory")
    }

    #[test]
    fn run_id_is_timestamped_and_sanitized() {
        let now = Utc::now();
        let id = run_id("my stage/1", now);
        assert!(id.ends_with("-my_stage_1"), "{id}");
        assert_eq!(id.len(), 16 + 1 + "my_stage_1".len(), "{id}");
    }

    #[test]
    fn prepare_never_overwrites_an_existing_run_dir() {
        let root = fixture();
        let def = crate::definition::loader::load_factory(&root).unwrap();
        let plan = crate::definition::resolver::resolve(&def, "review").unwrap();
        let base = std::env::temp_dir().join(format!("stexo-ws-collide-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);

        let ws1 = prepare(&root, &plan, &base, "20260101T000000Z-review").unwrap();
        assert_eq!(ws1.attempt, 1);
        assert_eq!(ws1.run_id, "20260101T000000Z-review");

        let ws2 = prepare(&root, &plan, &base, "20260101T000000Z-review").unwrap();
        assert_eq!(ws2.attempt, 2);
        assert_eq!(ws2.run_id, "20260101T000000Z-review-a2");
        assert!(ws2.dir.join("plan.json").is_file());
        // The first attempt is untouched.
        assert!(ws1.dir.join("plan.json").is_file());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn copy_skills_copies_worker_and_factory_scope() {
        let root = fixture();
        let dest = std::env::temp_dir().join(format!("stexo-ws-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dest);
        let skills = vec!["pr-flow".to_string(), "repo-hygiene".to_string()];
        let copied = copy_skills(&root, "implement", &skills, &dest).unwrap();
        assert_eq!(copied, skills);
        assert!(dest.join("pr-flow/SKILL.md").is_file());
        assert!(dest.join("repo-hygiene/SKILL.md").is_file());
        let _ = fs::remove_dir_all(&dest);
    }

    #[test]
    fn instructions_md_lists_every_instruction() {
        let root = fixture();
        let def = crate::definition::loader::load_factory(&root).unwrap();
        let plan = crate::definition::resolver::resolve(&def, "review").unwrap();
        let md = instructions_md(&plan);
        assert!(
            md.contains("stage `review` of factory `acme-engineering`"),
            "{md}"
        );
        assert!(md.contains("workers/implement/worker.md (body)"), "{md}");
        assert!(md.contains("blueprint stage prompt (inline)"), "{md}");
        assert!(md.contains("You are the Implementation worker"), "{md}");
        assert!(
            md.contains("Review the diff and run the test suite."),
            "{md}"
        );
    }
}
