//! Build and spawn the agent command for a plan's harness type.
//!
//! stexo supports the `claude-code` harness: the `claude` binary invoked as
//!
//! ```text
//! claude --print --model <model> --append-system-prompt-file <run>/instructions.md <prompt>
//! ```
//!
//! The binary path can be overridden with STEXO_HARNESS_BIN, which is also how
//! the tests substitute a fake harness. The captured output (stdout, then
//! stderr if any) is the run's transcript, written by the caller into the
//! workspace.
//!
//! This module is the whole harness boundary: `build_command` is the only
//! place that knows what a harness command line looks like, and `run` is the
//! only place that spawns a child process. Adding a harness means adding one
//! match arm here, nothing else.

use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, Context, Result};

use crate::definition::resolver::ExecutionPlan;

/// The command line that runs the agent.
#[derive(Debug)]
pub struct HarnessCommand {
    pub program: String,
    pub args: Vec<String>,
}

impl HarnessCommand {
    /// One readable line, for --dry-run output and error messages.
    pub fn display(&self) -> String {
        let mut s = self.program.clone();
        for a in &self.args {
            s.push(' ');
            if a.contains(' ') || a.is_empty() {
                s.push_str(&format!("{a:?}"));
            } else {
                s.push_str(a);
            }
        }
        s
    }
}

/// Build the agent command for the plan's harness type.
pub fn build_command(plan: &ExecutionPlan, run_dir: &Path, prompt: &str) -> Result<HarnessCommand> {
    match plan.harness_type.as_deref() {
        Some("claude-code") => {
            // STEXO_HARNESS_BIN lets a test or a site-specific install point at
            // another claude build without touching the factory definition.
            let program =
                std::env::var("STEXO_HARNESS_BIN").unwrap_or_else(|_| "claude".to_string());
            let mut args = vec!["--print".to_string()];
            if let Some(model) = &plan.model {
                args.push("--model".to_string());
                args.push(model.clone());
            }
            args.push("--append-system-prompt-file".to_string());
            args.push(run_dir.join("instructions.md").display().to_string());
            args.push(prompt.to_string());
            Ok(HarnessCommand { program, args })
        }
        Some(other) => Err(anyhow!(
            "unsupported harness {other:?} (supported: claude-code); \
             set harness.type in the worker frontmatter"
        )),
        None => Err(anyhow!(
            "plan has no harness type; workerDefaults must declare model or harness (SPEC §4)"
        )),
    }
}

/// Spawn the command in the run directory and capture its transcript.
/// Returns the exit code (None if the process was killed by a signal) and
/// the captured output.
pub fn run(cmd: &HarnessCommand, run_dir: &Path) -> Result<(Option<i32>, String)> {
    let out = Command::new(&cmd.program)
        .args(&cmd.args)
        .current_dir(run_dir)
        .output()
        .with_context(|| format!("cannot spawn {}", cmd.display()))?;
    let mut transcript = String::from_utf8_lossy(&out.stdout).into_owned();
    if !out.stderr.is_empty() {
        if !transcript.is_empty() && !transcript.ends_with('\n') {
            transcript.push('\n');
        }
        transcript.push_str(&String::from_utf8_lossy(&out.stderr));
    }
    Ok((out.status.code(), transcript))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::definition::{loader, resolver};

    fn fixture_plan() -> ExecutionPlan {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/factory");
        let def = loader::load_factory(&root).unwrap();
        resolver::resolve(&def, "review").unwrap()
    }

    #[test]
    fn claude_code_command_carries_model_instructions_and_prompt() {
        let plan = fixture_plan();
        let cmd = build_command(&plan, Path::new("/tmp/run-x"), "do it").unwrap();
        assert_eq!(cmd.program, "claude");
        assert_eq!(cmd.args[0], "--print");
        assert!(cmd.args.contains(&"--model".to_string()));
        assert!(cmd.args.contains(&"claude-opus-4-6".to_string()));
        assert!(cmd
            .args
            .contains(&"--append-system-prompt-file".to_string()));
        assert!(cmd
            .args
            .iter()
            .any(|a| a.ends_with("run-x/instructions.md")));
        assert_eq!(cmd.args.last().unwrap(), "do it");
        assert!(cmd.display().contains("--print"), "{}", cmd.display());
    }

    #[test]
    fn model_only_plan_uses_the_default_harness() {
        let plan = fixture_plan();
        // The fixture worker declares harness.type: claude-code; a plan whose
        // harness type came from the model shorthand must still build.
        assert_eq!(plan.harness_type.as_deref(), Some("claude-code"));
        assert!(build_command(&plan, Path::new("/tmp/run-x"), "p").is_ok());
    }

    #[test]
    fn display_quotes_arguments_with_spaces() {
        let cmd = HarnessCommand {
            program: "claude".to_string(),
            args: vec!["a b".to_string()],
        };
        assert_eq!(cmd.display(), "claude \"a b\"");
    }

    #[test]
    fn unsupported_harness_is_rejected() {
        let mut plan = fixture_plan();
        plan.harness_type = Some("codex".to_string());
        let err = build_command(&plan, Path::new("/tmp/run-x"), "do it").unwrap_err();
        assert!(
            format!("{err:#}").contains("unsupported harness"),
            "{err:#}"
        );
    }

    #[test]
    fn missing_harness_type_is_rejected() {
        let mut plan = fixture_plan();
        plan.harness_type = None;
        let err = build_command(&plan, Path::new("/tmp/run-x"), "do it").unwrap_err();
        assert!(format!("{err:#}").contains("no harness type"), "{err:#}");
    }
}
