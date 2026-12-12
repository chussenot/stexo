//! Loading and parsing of an Open Factory Spec definition tree.
//!
//! OFS is YAML-first: `factory.yaml` is the root manifest and every worker
//! file (`workers/<name>/worker.md`) is Markdown with a YAML frontmatter
//! block. This module turns those files into typed structs. It does not
//! interpret them (that is `resolver`) or judge them (that is `validation`).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context, Result};
use serde::Deserialize;

/// A parsed `factory.yaml`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactoryYaml {
    pub schema_version: String,
    pub name: String,
    /// Parsed for schema completeness; not surfaced in the plan yet.
    #[serde(default)]
    #[allow(dead_code)]
    pub description: Option<String>,
    #[serde(default)]
    pub repositories: Vec<Repository>,
    #[serde(default)]
    pub worker_defaults: Option<WorkerDefaults>,
    #[serde(default)]
    pub blueprint: Option<Blueprint>,
}

#[derive(Debug, Deserialize)]
pub struct Repository {
    pub owner: String,
    pub name: String,
}

#[derive(Debug, Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WorkerDefaults {
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub runner: Option<String>,
    #[serde(default)]
    pub secrets: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Blueprint {
    #[serde(default)]
    pub worker: Option<String>,
    /// Parsed for schema completeness; resolution is stage-driven, not start-driven.
    #[serde(default)]
    #[allow(dead_code)]
    pub start: Option<Start>,
    #[serde(default)]
    pub stages: BTreeMap<String, Stage>,
}

#[derive(Debug, Deserialize)]
pub struct Start {
    #[allow(dead_code)]
    pub to: String,
}

#[derive(Debug, Deserialize)]
pub struct Stage {
    #[serde(default)]
    pub worker: Option<String>,
    #[serde(default)]
    pub prompt: Option<Prompt>,
    #[serde(default)]
    pub inputs: Option<String>,
    #[serde(default)]
    pub outputs: Option<String>,
}

/// A stage prompt: either inline text or a Markdown file under the tree.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Prompt {
    Inline(String),
    File { file: String },
}

/// A parsed `workers/<name>/worker.md`: frontmatter + Markdown body.
#[derive(Debug)]
pub struct WorkerFile {
    pub frontmatter: WorkerFrontmatter,
    pub instructions: String,
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct WorkerFrontmatter {
    /// Parsed for schema completeness; not surfaced in the plan yet.
    #[serde(default)]
    #[allow(dead_code)]
    pub description: Option<String>,
    #[serde(default)]
    pub worker_role: Option<String>,
    #[serde(default)]
    pub harness: Option<Harness>,
    #[serde(default)]
    pub runner: Option<String>,
}

#[derive(Debug, Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Harness {
    #[serde(rename = "type", default)]
    pub harness_type: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
}

/// The root of a factory definition on disk.
pub struct FactoryDefinition {
    pub root: PathBuf,
    pub factory: FactoryYaml,
}

pub fn load_factory(root: &Path) -> Result<FactoryDefinition> {
    let path = root.join("factory.yaml");
    let text =
        fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let factory: FactoryYaml =
        serde_yaml::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))?;
    Ok(FactoryDefinition {
        root: root.to_path_buf(),
        factory,
    })
}

/// Split a Markdown file with YAML frontmatter into (frontmatter, body).
pub fn split_frontmatter(text: &str) -> Result<(serde_yaml::Value, String)> {
    let text = text
        .strip_prefix("---\n")
        .or_else(|| text.strip_prefix("---\r\n"))
        .ok_or_else(|| anyhow!("file does not start with a --- frontmatter block"))?;
    let end = text
        .find("\n---")
        .ok_or_else(|| anyhow!("frontmatter block is not closed by a --- line"))?;
    let (fm, rest) = text.split_at(end);
    let rest = rest
        .strip_prefix("\n---")
        .ok_or_else(|| anyhow!("frontmatter block is not closed by a --- line"))?;
    let body = rest
        .trim_start_matches(['\r', '\n'])
        .trim_end()
        .to_string();
    let value: serde_yaml::Value =
        serde_yaml::from_str(fm).context("cannot parse YAML frontmatter")?;
    Ok((value, body))
}

pub fn load_worker(root: &Path, name: &str) -> Result<WorkerFile> {
    let path = root.join("workers").join(name).join("worker.md");
    let text = fs::read_to_string(&path)
        .with_context(|| format!("cannot read worker file {}", path.display()))?;
    let (fm, instructions) = split_frontmatter(&text)
        .with_context(|| format!("{} is not a worker file", path.display()))?;
    let frontmatter: WorkerFrontmatter = serde_yaml::from_value(fm)
        .with_context(|| format!("cannot parse frontmatter of {}", path.display()))?;
    Ok(WorkerFile {
        frontmatter,
        instructions,
    })
}

/// List the skill names visible to a worker: factory-wide `skills/` plus
/// worker-scoped `workers/<name>/skills/` (worker-scoped wins on collision,
/// SPEC §4 skills precedence, so a duplicate name is listed once).
pub fn list_skills(root: &Path, worker: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let collect = |dir: PathBuf, names: &mut Vec<String>| {
        if let Ok(rd) = fs::read_dir(&dir) {
            for e in rd.flatten() {
                if e.path().join("SKILL.md").is_file() {
                    if let Some(n) = e.file_name().to_str() {
                        if !names.iter().any(|x| x == n) {
                            names.push(n.to_string());
                        }
                    }
                }
            }
        }
    };
    collect(root.join("skills"), &mut names);
    collect(root.join("workers").join(worker).join("skills"), &mut names);
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frontmatter_split() {
        let (v, body) = split_frontmatter("---\nworkerRole: foreman\n---\nHello\n").unwrap();
        assert_eq!(v["workerRole"], "foreman");
        assert_eq!(body, "Hello");
    }

    #[test]
    fn frontmatter_rejects_non_frontmatter() {
        assert!(split_frontmatter("# just markdown\n").is_err());
    }

    #[test]
    fn factory_yaml_parses_minimal() {
        let y: FactoryYaml = serde_yaml::from_str("schemaVersion: \"0.1\"\nname: x\n").unwrap();
        assert_eq!(y.schema_version, "0.1");
        assert!(y.blueprint.is_none());
        assert!(y.repositories.is_empty());
    }

    #[test]
    fn prompt_is_inline_or_file() {
        let inline: Prompt = serde_yaml::from_str("Review the diff.").unwrap();
        assert!(matches!(inline, Prompt::Inline(_)));
        let file: Prompt = serde_yaml::from_str("file: stages/implement.md").unwrap();
        match file {
            Prompt::File { file } => assert_eq!(file, "stages/implement.md"),
            _ => panic!("expected a file prompt"),
        }
    }
}
