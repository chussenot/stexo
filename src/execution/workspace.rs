//! Materialize a run workspace on disk from an execution plan.
//!
//! Layout of `<base>/runs/<run-id>/`:
//!
//! ```text
//! manifest.json           run identity + digests (factory, plan), contract v1
//! plan.json               the resolved execution plan, as JSON (digested)
//! instructions.md         worker body + stage prompt: the agent's system context
//! skills/<name>/**         a full copy of every skill the plan resolved
//! events.jsonl            append-only lifecycle event ledger
//! transcript.md           the agent's output, written after the run
//! result.json             the structured run record, written after the run
//! ```
//!
//! A run directory is never overwritten: if `<run-id>` is already taken, the
//! next attempt gets `<run-id>-a2`, `-a3`, ... and the attempt number is
//! recorded in the manifest and the result.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Utc};

use crate::definition::digest;
use crate::definition::loader;
use crate::definition::resolver::{ExecutionPlan, SkillRef};

/// Manifest contract version, recorded in manifest.json.
pub const MANIFEST_CONTRACT_VERSION: u32 = 1;

/// A prepared run workspace.
pub struct Workspace {
    pub dir: PathBuf,
    pub instructions: PathBuf,
    /// The final run id: `<run-id>` for the first attempt, `<run-id>-aN`
    /// when the id was already taken.
    pub run_id: String,
    /// 1 for the first attempt in a directory, 2, 3, ... on collision.
    pub attempt: u32,
    /// sha256 of the exact plan.json bytes written.
    pub plan_sha256: String,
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

/// Create `<base>/runs/<run_id>/` and write manifest.json, plan.json,
/// instructions.md and the skills into it. Fails rather than reusing an
/// existing run directory; on a collision the id is suffixed with the
/// attempt number.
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
    let plan_sha256 = digest::sha256_hex(plan_text.as_bytes());
    fs::write(&plan_json, &plan_text)
        .with_context(|| format!("cannot write {}", plan_json.display()))?;

    let manifest = serde_json::json!({
        "contractVersion": MANIFEST_CONTRACT_VERSION,
        "stexoVersion": env!("CARGO_PKG_VERSION"),
        "runId": final_id,
        "attempt": attempt,
        "factorySha256": plan.factory_sha256,
        "planSha256": plan_sha256,
        "createdAt": Utc::now().to_rfc3339(),
    });
    let manifest_json = dir.join("manifest.json");
    fs::write(&manifest_json, serde_json::to_string_pretty(&manifest)?)
        .with_context(|| format!("cannot write {}", manifest_json.display()))?;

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
        plan_sha256,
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

/// Copy each skill the plan resolved into the workspace, whole directory
/// (a skill is a directory following the SKILL.md convention, not just the
/// one file). Sources come from `loader::skill_source`, which applies the
/// SPEC §4 precedence and `safe_join`, so a symlinked or escaping skill
/// fails the copy instead of being read from outside the factory root.
pub fn copy_skills(
    factory_root: &Path,
    worker: &str,
    skills: &[SkillRef],
    dest_root: &Path,
) -> Result<Vec<String>> {
    let mut copied = Vec::new();
    for s in skills {
        let (src_file, _) = loader::skill_source(factory_root, worker, &s.name)?;
        let src_dir = src_file
            .parent()
            .ok_or_else(|| anyhow!("skill {} has no parent directory", s.name))?;
        copy_dir(src_dir, &dest_root.join(&s.name))?;
        copied.push(s.name.clone());
    }
    Ok(copied)
}

fn copy_dir(src: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest).with_context(|| format!("cannot create {}", dest.display()))?;
    for e in fs::read_dir(src)
        .with_context(|| format!("cannot read {}", src.display()))?
        .flatten()
    {
        let p = e.path();
        let md =
            fs::symlink_metadata(&p).with_context(|| format!("cannot stat {}", p.display()))?;
        if md.file_type().is_symlink() {
            anyhow::bail!(
                "{} is a symlink; a factory tree must not cross symlinks (SPEC §2)",
                p.display()
            );
        }
        let d = dest.join(e.file_name());
        if p.is_dir() {
            copy_dir(&p, &d)?;
        } else {
            fs::copy(&p, &d)
                .with_context(|| format!("cannot copy {} to {}", p.display(), d.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::resolver;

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
    fn prepare_writes_manifest_plan_and_never_overwrites() {
        let root = fixture();
        let def = loader::load_factory(&root).unwrap();
        let plan = resolver::resolve(&def, "review").unwrap();
        let base = std::env::temp_dir().join(format!("stexo-ws-collide-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);

        let ws1 = prepare(&root, &plan, &base, "20260101T000000Z-review").unwrap();
        assert_eq!(ws1.attempt, 1);
        assert_eq!(ws1.run_id, "20260101T000000Z-review");
        assert_eq!(ws1.plan_sha256.len(), 64);

        let ws2 = prepare(&root, &plan, &base, "20260101T000000Z-review").unwrap();
        assert_eq!(ws2.attempt, 2);
        assert_eq!(ws2.run_id, "20260101T000000Z-review-a2");
        assert!(ws1.dir.join("plan.json").is_file());

        for ws in [&ws1, &ws2] {
            let manifest: serde_json::Value =
                serde_json::from_str(&fs::read_to_string(ws.dir.join("manifest.json")).unwrap())
                    .unwrap();
            assert_eq!(manifest["contractVersion"], 1);
            assert_eq!(manifest["runId"], ws.run_id);
            assert_eq!(manifest["planSha256"], ws.plan_sha256);
            assert_eq!(manifest["factorySha256"], plan.factory_sha256);
            assert!(ws.dir.join("skills/pr-flow/SKILL.md").is_file());
            assert!(ws.dir.join("skills/repo-hygiene/SKILL.md").is_file());
        }

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn copy_skills_copies_whole_skill_dirs() {
        let root = fixture();
        let dest = std::env::temp_dir().join(format!("stexo-ws-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dest);
        let def = loader::load_factory(&root).unwrap();
        let plan = resolver::resolve(&def, "review").unwrap();
        let copied = copy_skills(&root, "implement", &plan.skills, &dest).unwrap();
        assert_eq!(
            copied,
            vec!["pr-flow".to_string(), "repo-hygiene".to_string()]
        );
        assert!(dest.join("pr-flow/SKILL.md").is_file());
        assert!(dest.join("repo-hygiene/SKILL.md").is_file());
        let _ = fs::remove_dir_all(&dest);
    }

    #[test]
    fn instructions_md_lists_every_instruction() {
        let root = fixture();
        let def = loader::load_factory(&root).unwrap();
        let plan = resolver::resolve(&def, "review").unwrap();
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
