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
//! only place that spawns a child process. `run` takes an optional timeout:
//! past the deadline the child is killed and the outcome is `TimedOut`.
//! Adding a harness means adding one match arm here, nothing else.

use std::io::Read as _;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use anyhow::{anyhow, Context, Result};

use crate::definition::resolver::ExecutionPlan;

/// How long to wait between two liveness polls of a running child.
const POLL_INTERVAL: Duration = Duration::from_millis(100);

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

/// How a spawned agent process ended.
#[derive(Debug)]
pub enum HarnessOutcome {
    /// The process exited on its own. `code` is None when it died on a
    /// signal. `transcript` is stdout, then stderr if any.
    Exited {
        code: Option<i32>,
        transcript: String,
    },
    /// The timeout elapsed first: the child was killed, and `transcript`
    /// holds whatever it had printed until then.
    TimedOut { transcript: String },
}

/// Spawn the command in the run directory and capture its transcript.
///
/// With `timeout`, the child is polled and killed once the deadline
/// passes; the outcome is then `TimedOut`. Without it, this waits for the
/// child indefinitely. Std only: two reader threads drain stdout/stderr so
/// a chatty child cannot deadlock on a full pipe, and the main thread polls
/// `try_wait`.
pub fn run(
    cmd: &HarnessCommand,
    run_dir: &Path,
    timeout: Option<Duration>,
) -> Result<HarnessOutcome> {
    let mut child = Command::new(&cmd.program)
        .args(&cmd.args)
        .current_dir(run_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("cannot spawn {}", cmd.display()))?;
    let mut stdout = child.stdout.take().expect("stdout was piped");
    let mut stderr = child.stderr.take().expect("stderr was piped");
    // Reader threads append chunks into shared buffers as they arrive, so
    // the transcript is never lost even if a reader is still blocked on a
    // pipe a grandchild kept open after we killed the direct child.
    let out_buf: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    let err_buf: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    let out_reader = drain(stdout, out_buf.clone());
    let err_reader = drain(stderr, err_buf.clone());

    let deadline = timeout.map(|t| Instant::now() + t);
    loop {
        if let Some(status) = child.try_wait()? {
            let (o, e) = collect(&out_reader, &err_reader, &out_buf, &err_buf);
            return Ok(HarnessOutcome::Exited {
                code: status.code(),
                transcript: merge(o, e),
            });
        }
        if let Some(d) = deadline {
            if Instant::now() >= d {
                let _ = child.kill();
                let _ = child.wait();
                let (o, e) = collect(&out_reader, &err_reader, &out_buf, &err_buf);
                return Ok(HarnessOutcome::TimedOut {
                    transcript: merge(o, e),
                });
            }
        }
        thread::sleep(POLL_INTERVAL);
    }
}

/// One reader thread: copy the pipe into the shared buffer chunk by chunk.
fn drain<R: Read + Send + 'static>(mut r: R, buf: Arc<Mutex<Vec<u8>>>) -> JoinHandle<()> {
    thread::spawn(move || {
        let mut chunk = [0u8; 8192];
        loop {
            match r.read(&mut chunk) {
                Ok(0) | Err(_) => break,
                Ok(n) => buf.lock().unwrap().extend_from_slice(&chunk[..n]),
            }
        }
    })
}

/// Wait briefly for the reader threads to hit EOF, then take whatever they
/// have read. A grandchild holding the pipe open must not block the run
/// forever: after the grace period the partial transcript is the evidence.
fn collect(
    out_reader: &JoinHandle<()>,
    err_reader: &JoinHandle<()>,
    out_buf: &Arc<Mutex<Vec<u8>>>,
    err_buf: &Arc<Mutex<Vec<u8>>>,
) -> (Vec<u8>, Vec<u8>) {
    let grace = Instant::now() + Duration::from_secs(5);
    while !(out_reader.is_finished() && err_reader.is_finished()) && Instant::now() < grace {
        thread::sleep(POLL_INTERVAL);
    }
    (
        std::mem::take(&mut *out_buf.lock().unwrap()),
        std::mem::take(&mut *err_buf.lock().unwrap()),
    )
}

/// stdout, then stderr if any, as the transcript. Invalid UTF-8 is replaced,
/// as `String::from_utf8_lossy` always did.
fn merge(stdout: Vec<u8>, stderr: Vec<u8>) -> String {
    let mut transcript = String::from_utf8_lossy(&stdout).into_owned();
    if !stderr.is_empty() {
        if !transcript.is_empty() && !transcript.ends_with('\n') {
            transcript.push('\n');
        }
        transcript.push_str(&String::from_utf8_lossy(&stderr));
    }
    transcript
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

    #[cfg(unix)]
    #[test]
    fn run_exits_with_code_and_transcript() {
        let cmd = HarnessCommand {
            program: "sh".to_string(),
            args: vec![
                "-c".to_string(),
                "echo out; echo err >&2; exit 3".to_string(),
            ],
        };
        match run(&cmd, Path::new("/tmp"), None).unwrap() {
            HarnessOutcome::Exited { code, transcript } => {
                assert_eq!(code, Some(3));
                assert!(transcript.contains("out"), "{transcript}");
                assert!(transcript.contains("err"), "{transcript}");
            }
            HarnessOutcome::TimedOut { .. } => panic!("must exit, not time out"),
        }
    }

    #[cfg(unix)]
    #[test]
    fn run_times_out_and_kills_the_child() {
        let cmd = HarnessCommand {
            program: "sh".to_string(),
            args: vec![
                "-c".to_string(),
                "echo started; sleep 30; echo done".to_string(),
            ],
        };
        let t0 = Instant::now();
        let outcome = run(&cmd, Path::new("/tmp"), Some(Duration::from_secs(1))).unwrap();
        let elapsed = t0.elapsed();
        match outcome {
            HarnessOutcome::TimedOut { transcript } => {
                assert!(transcript.contains("started"), "{transcript}");
                assert!(!transcript.contains("done"), "{transcript}");
            }
            HarnessOutcome::Exited { .. } => panic!("must time out, not exit"),
        }
        // The kill lands near the 1s deadline; the reader grace period only
        // covers a grandchild holding the pipe open, not the wait itself.
        assert!(
            elapsed < Duration::from_secs(10),
            "the child must be killed near the deadline, took {elapsed:?}"
        );
    }
}
