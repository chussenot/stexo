//! Loading and parsing of an Open Factory Spec definition tree.
//!
//! OFS is YAML-first: `factory.yaml` is the root manifest and every worker
//! file (`workers/<name>/worker.md`) is Markdown with a YAML frontmatter
//! block. This module turns those files into typed structs. It does not
//! interpret them (that is `resolver`) or judge them (that is `validation`).
//!
//! Two safety rules live here because every other module builds paths from
//! definition-controlled strings: `safe_join` refuses paths that escape the
//! factory root or cross a symlink (SPEC §2: symlinks SHOULD NOT be
//! followed), and the key checks reject unknown keys so a construct stexo
//! does not understand fails loudly instead of being silently ignored
//! (SPEC §1 tolerates `x-` extension keys only).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::{anyhow, bail, Context, Result};
use serde::Deserialize;

use super::digest;

/// A parsed `factory.yaml`.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FactoryYaml {
    pub schema_version: String,
    pub name: String,
    #[serde(default)]
    #[allow(dead_code)]
    pub description: Option<String>,
    /// Required by SPEC §5.1; `None` means the key was absent, which
    /// `validation` rejects.
    #[serde(default)]
    pub repositories: Option<Vec<Repository>>,
    #[serde(default)]
    pub secrets: Option<Vec<String>>,
    #[serde(default)]
    pub code_forges: Option<Vec<String>>,
    /// Known but not acted on: the resolver records these in the plan's
    /// `unsupported` list.
    #[serde(default)]
    pub mcp_servers: Option<serde_yaml::Value>,
    #[serde(default)]
    pub network_policy: Option<serde_yaml::Value>,
    #[serde(default)]
    pub cloud_providers: Option<serde_yaml::Value>,
    #[serde(default)]
    pub integrations: Option<serde_yaml::Value>,
    #[serde(default)]
    pub scorer_defaults: Option<serde_yaml::Value>,
    #[serde(default)]
    pub worker_defaults: Option<WorkerDefaults>,
    #[serde(default)]
    pub blueprint: Option<Blueprint>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct Repository {
    pub owner: String,
    pub name: String,
    #[serde(default)]
    pub code_forge: Option<String>,
    #[serde(default)]
    pub deferred: Option<bool>,
}

#[derive(Debug, Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct WorkerDefaults {
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub harness: Option<Harness>,
    #[serde(default)]
    pub runner: Option<String>,
    #[serde(default)]
    pub secrets: Vec<String>,
    #[serde(default)]
    pub mcp_servers: Option<serde_yaml::Value>,
}

#[derive(Debug, Deserialize)]
pub struct Blueprint {
    #[serde(default)]
    pub worker: Option<String>,
    /// Known and recorded as unsupported: the workflow entry point. stexo
    /// resolves one stage directly.
    #[serde(default)]
    pub start: Option<Start>,
    #[serde(default)]
    pub stages: BTreeMap<String, Stage>,
}

#[derive(Debug, Deserialize)]
pub struct Start {
    #[allow(dead_code)]
    pub to: serde_yaml::Value,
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
    #[serde(default)]
    #[allow(dead_code)]
    pub display_name: Option<String>,
    #[serde(default)]
    #[allow(dead_code)]
    pub description: Option<String>,
    /// Known constructs stexo records but does not execute.
    #[serde(default)]
    pub to: Option<serde_yaml::Value>,
    #[serde(default)]
    pub gates: Option<serde_yaml::Value>,
    /// A nested scope (`start` + `stages` inside a stage): declared so the
    /// key is known, rejected by the resolver.
    #[serde(default)]
    pub start: Option<serde_yaml::Value>,
    #[serde(default)]
    pub stages: Option<serde_yaml::Value>,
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
    #[serde(default)]
    #[allow(dead_code)]
    pub description: Option<String>,
    #[serde(default)]
    pub worker_role: Option<String>,
    #[serde(default)]
    pub harness: Option<Harness>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub runner: Option<String>,
    /// SPEC §4: a worker's `secrets` list replaces the inherited one.
    #[serde(default)]
    pub secrets: Option<Vec<String>>,
    /// Known but not acted on.
    #[serde(default)]
    pub spawnable_by: Option<Vec<String>>,
    #[serde(default)]
    pub mcp_servers: Option<serde_yaml::Value>,
    #[serde(default)]
    pub required_repos: Option<serde_yaml::Value>,
    #[serde(default)]
    pub network_policy: Option<serde_yaml::Value>,
}

#[derive(Debug, Deserialize, Default, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Harness {
    #[serde(rename = "type", default)]
    pub harness_type: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    /// Known but not passed to the claude-code harness.
    #[serde(default)]
    pub reasoning_level: Option<serde_yaml::Value>,
    #[serde(default)]
    pub auth: Option<serde_yaml::Value>,
}

/// The root of a factory definition on disk. `root` is canonicalized at
/// load time so `safe_join` results can be trusted, and `factory_sha256`
/// is the digest of the raw `factory.yaml` bytes.
#[derive(Debug)]
pub struct FactoryDefinition {
    pub root: PathBuf,
    pub factory_sha256: String,
    pub factory: FactoryYaml,
}

pub fn load_factory(root: &Path) -> Result<FactoryDefinition> {
    let root = root.canonicalize().with_context(|| {
        format!(
            "cannot resolve factory root {} (expected a directory containing factory.yaml)",
            root.display()
        )
    })?;
    let path = root.join("factory.yaml");
    let text =
        fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))?;
    let raw: serde_yaml::Value =
        serde_yaml::from_str(&text).with_context(|| format!("cannot parse {}", path.display()))?;
    check_factory_keys(&raw)?;
    let factory: FactoryYaml =
        serde_yaml::from_value(raw).with_context(|| format!("cannot parse {}", path.display()))?;
    Ok(FactoryDefinition {
        root,
        factory_sha256: digest::sha256_hex(text.as_bytes()),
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
    let body = rest.trim_start_matches(['\r', '\n']).trim_end().to_string();
    let value: serde_yaml::Value =
        serde_yaml::from_str(fm).context("cannot parse YAML frontmatter")?;
    Ok((value, body))
}

pub fn load_worker(root: &Path, name: &str) -> Result<WorkerFile> {
    validate_name(name).with_context(|| format!("worker name {name:?}"))?;
    let path = safe_join(root, &format!("workers/{name}/worker.md"))?;
    let text = fs::read_to_string(&path)
        .with_context(|| format!("cannot read worker file {}", path.display()))?;
    let (fm, instructions) = split_frontmatter(&text)
        .with_context(|| format!("{} is not a worker file", path.display()))?;
    if let Some(m) = fm.as_mapping() {
        check_keys(
            m,
            WORKER_KEYS,
            &format!("workers/{name}/worker.md frontmatter"),
        )?;
    }
    let frontmatter: WorkerFrontmatter = serde_yaml::from_value(fm)
        .with_context(|| format!("cannot parse frontmatter of {}", path.display()))?;
    Ok(WorkerFile {
        frontmatter,
        instructions,
    })
}

/// Resource identity is path-derived (SPEC §2), so a name that is not a
/// single safe path component is rejected before it reaches the filesystem.
pub fn validate_name(name: &str) -> Result<()> {
    if name.is_empty() || name.starts_with('.') {
        bail!("invalid resource name {name:?}");
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        bail!("invalid resource name {name:?}: only [A-Za-z0-9._-] are allowed");
    }
    Ok(())
}

/// Join `rel` onto `root` refusing anything that escapes the root or crosses
/// a symlink (SPEC §2). Every component present on disk is checked with
/// `symlink_metadata`, so a symlink anywhere on the path fails the join.
/// A missing final component is allowed through (reads fail later with a
/// clear error); `..`, absolute paths and symlinks never are.
pub fn safe_join(root: &Path, rel: &str) -> Result<PathBuf> {
    let mut cur = root.to_path_buf();
    for comp in Path::new(rel).components() {
        match comp {
            Component::CurDir => {}
            Component::Normal(c) => {
                let next = cur.join(c);
                match fs::symlink_metadata(&next) {
                    Ok(md) if md.file_type().is_symlink() => {
                        bail!(
                            "{} is a symlink; a factory tree must not cross symlinks (SPEC §2)",
                            next.display()
                        );
                    }
                    _ => {}
                }
                cur = next;
            }
            _ => bail!("{rel:?} escapes the factory root"),
        }
    }
    Ok(cur)
}

/// List the skill names visible to a worker: factory-wide `skills/` plus
/// worker-scoped `workers/<name>/skills/` (worker-scoped wins on collision,
/// SPEC §4 skills precedence, so a duplicate name is listed once).
pub fn list_skills(root: &Path, worker: &str) -> Result<Vec<String>> {
    validate_name(worker)?;
    let mut names: Vec<String> = Vec::new();
    collect_skills(&safe_join(root, "skills")?, &mut names)?;
    collect_skills(
        &safe_join(root, &format!("workers/{worker}/skills"))?,
        &mut names,
    )?;
    names.sort();
    Ok(names)
}

/// Which file backs a skill for a worker: the worker-scoped one wins over
/// the factory-wide one on name collision (SPEC §4 skills precedence).
/// Returns the SKILL.md path and the precedence level ("worker" or
/// "factory").
pub fn skill_source(root: &Path, worker: &str, name: &str) -> Result<(PathBuf, &'static str)> {
    validate_name(name)?;
    let worker_skill = safe_join(root, &format!("workers/{worker}/skills/{name}/SKILL.md"))?;
    if worker_skill.is_file() {
        return Ok((worker_skill, "worker"));
    }
    let factory_skill = safe_join(root, &format!("skills/{name}/SKILL.md"))?;
    if factory_skill.is_file() {
        return Ok((factory_skill, "factory"));
    }
    bail!("skill {name:?} not found for worker {worker:?}");
}

fn collect_skills(dir: &Path, names: &mut Vec<String>) -> Result<()> {
    let rd = match fs::read_dir(dir) {
        Ok(rd) => rd,
        Err(_) => return Ok(()), // no skills directory: not an error
    };
    for e in rd.flatten() {
        let p = e.path();
        let md =
            fs::symlink_metadata(&p).with_context(|| format!("cannot stat {}", p.display()))?;
        if md.file_type().is_symlink() {
            bail!(
                "{} is a symlink; a factory tree must not cross symlinks (SPEC §2)",
                p.display()
            );
        }
        if p.join("SKILL.md").is_file() {
            if let Some(n) = e.file_name().to_str() {
                if !names.iter().any(|x| x == n) {
                    names.push(n.to_string());
                }
            }
        }
    }
    Ok(())
}

const FACTORY_KEYS: &[&str] = &[
    "schemaVersion",
    "name",
    "description",
    "codeForges",
    "repositories",
    "secrets",
    "mcpServers",
    "networkPolicy",
    "cloudProviders",
    "integrations",
    "workerDefaults",
    "scorerDefaults",
    "blueprint",
];
const WORKER_DEFAULTS_KEYS: &[&str] = &["model", "harness", "runner", "secrets", "mcpServers"];
const REPOSITORY_KEYS: &[&str] = &["owner", "name", "codeForge", "deferred"];
const BLUEPRINT_KEYS: &[&str] = &["worker", "start", "stages"];
const STAGE_KEYS: &[&str] = &[
    "displayName",
    "description",
    "worker",
    "inputs",
    "outputs",
    "prompt",
    "gates",
    "to",
    "start",
    "stages",
];
const WORKER_KEYS: &[&str] = &[
    "description",
    "workerRole",
    "spawnableBy",
    "model",
    "harness",
    "runner",
    "secrets",
    "mcpServers",
    "requiredRepos",
    "networkPolicy",
];

/// Reject unknown keys in a mapping. `x-` extension keys are allowed
/// (SPEC §1); anything else fails loudly instead of being silently ignored.
fn check_keys(map: &serde_yaml::Mapping, known: &[&str], path: &str) -> Result<()> {
    for k in map.keys() {
        let Some(s) = k.as_str() else { continue };
        if s.starts_with("x-") {
            continue;
        }
        if !known.contains(&s) {
            bail!(
                "{path}: unknown key {s:?} (stexo rejects keys it does not understand; \
                 x-* extension keys are allowed)"
            );
        }
    }
    Ok(())
}

fn check_factory_keys(raw: &serde_yaml::Value) -> Result<()> {
    let Some(top) = raw.as_mapping() else {
        bail!("factory.yaml: the top level must be a mapping");
    };
    check_keys(top, FACTORY_KEYS, "factory.yaml")?;
    if let Some(m) = raw.get("workerDefaults").and_then(|v| v.as_mapping()) {
        check_keys(m, WORKER_DEFAULTS_KEYS, "factory.yaml workerDefaults")?;
    }
    if let Some(repos) = raw.get("repositories").and_then(|v| v.as_sequence()) {
        for (i, r) in repos.iter().enumerate() {
            if let Some(m) = r.as_mapping() {
                check_keys(
                    m,
                    REPOSITORY_KEYS,
                    &format!("factory.yaml repositories[{i}]"),
                )?;
            }
        }
    }
    if let Some(bp) = raw.get("blueprint") {
        if let Some(m) = bp.as_mapping() {
            check_keys(m, BLUEPRINT_KEYS, "factory.yaml blueprint")?;
            if let Some(stages) = m.get("stages").and_then(|v| v.as_mapping()) {
                for (name, st) in stages {
                    let label = name.as_str().unwrap_or("?");
                    if let Some(sm) = st.as_mapping() {
                        check_keys(sm, STAGE_KEYS, &format!("blueprint stage {label:?}"))?;
                    }
                }
            }
        }
    }
    Ok(())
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
        let y: FactoryYaml =
            serde_yaml::from_str("schemaVersion: \"0.1\"\nname: x\nrepositories: []\n").unwrap();
        assert_eq!(y.schema_version, "0.1");
        assert!(y.blueprint.is_none());
        assert!(y.repositories.is_some());
    }

    #[test]
    fn duplicate_yaml_keys_are_rejected() {
        let r: Result<FactoryYaml, _> =
            serde_yaml::from_str("schemaVersion: \"0.1\"\nschemaVersion: \"0.2\"\nname: x\n");
        assert!(
            r.is_err(),
            "SPEC §3: duplicate mapping keys MUST be rejected"
        );
    }

    #[test]
    fn load_factory_rejects_unknown_keys() {
        let dir = std::env::temp_dir().join(format!("stexo-loader-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("factory.yaml"),
            "schemaVersion: \"0.1\"\nname: x\nrepositories: []\nbogus: 1\n",
        )
        .unwrap();
        let err = load_factory(&dir).unwrap_err();
        assert!(format!("{err:#}").contains("unknown key"), "{err:#}");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_factory_allows_x_extension_keys_and_digests() {
        let dir = std::env::temp_dir().join(format!("stexo-loader-x-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("factory.yaml"),
            "schemaVersion: \"0.1\"\nname: x\nrepositories: []\nx-warp:\n  ui: true\n",
        )
        .unwrap();
        let def = load_factory(&dir).unwrap();
        assert_eq!(def.factory_sha256.len(), 64);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn safe_join_refuses_escape_and_symlinks() {
        let root = Path::new("/tmp/stexo-safe-join");
        assert!(safe_join(root, "../outside.md").is_err());
        assert!(safe_join(root, "/etc/passwd").is_err());
        assert!(safe_join(root, "a/../../b").is_err());
        assert!(safe_join(root, "stages/ok.md").is_ok());
    }

    #[test]
    fn validate_name_rejects_path_tricks() {
        assert!(validate_name("../workers").is_err());
        assert!(validate_name("a/b").is_err());
        assert!(validate_name(".hidden").is_err());
        assert!(validate_name("").is_err());
        assert!(validate_name("implement").is_ok());
        assert!(validate_name("repo_hygiene-2").is_ok());
    }

    #[test]
    fn skill_source_prefers_worker_scope() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/factory");
        let (p, prec) = skill_source(&root, "implement", "pr-flow").unwrap();
        assert_eq!(prec, "worker");
        assert!(p.ends_with("workers/implement/skills/pr-flow/SKILL.md"));
        let (p, prec) = skill_source(&root, "implement", "repo-hygiene").unwrap();
        assert_eq!(prec, "factory");
        assert!(p.ends_with("skills/repo-hygiene/SKILL.md"));
        assert!(skill_source(&root, "implement", "nope").is_err());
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
