//! The complete command-line surface, in one file.

use clap::{Args, Parser, Subcommand};
use clap_complete::Shell;

#[derive(Debug, Parser)]
#[command(
    name = "stexo",
    version,
    about = "stexo — a Rust execution adapter for Open Factory Spec stages",
    long_about = "\
stexo executes one unit of work of a software factory defined with the Open \
Factory Spec: resolve a blueprint stage into an execution plan, prepare a \
workspace, invoke an agent, and return a structured, recount-readable result. \
It does not pilot the whole factory.",
    after_help = "Run `stexo help <command>` for the long form, including exit codes."
)]
pub struct Cli {
    /// Emit machine-readable JSON instead of the human digest.
    #[arg(long, global = true)]
    pub json: bool,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print a greeting.
    Hello(HelloArgs),
    /// Generate shell completions from the command tree.
    Completion(CompletionArgs),
    /// Validate a factory definition and report what stexo does with it.
    Check(CheckArgs),
    /// Resolve an OFS blueprint stage into an execution plan (no agent launched).
    Resolve(ResolveArgs),
    /// Execute an OFS blueprint stage: workspace, agent, structured result.
    Run(RunArgs),
    /// Read back one run's result and event ledger from the workspace.
    Show(ShowArgs),
}

#[derive(Debug, Args)]
pub struct HelloArgs {
    /// Who to greet.
    #[arg(long, default_value = "world")]
    pub name: String,
}

#[derive(Debug, Args)]
pub struct CompletionArgs {
    /// The shell to generate completions for.
    #[arg(value_enum)]
    pub shell: Shell,
}

#[derive(Debug, Args)]
pub struct CheckArgs {
    /// Directory containing factory.yaml.
    #[arg(long, default_value = ".")]
    pub factory: String,
}

#[derive(Debug, Args)]
pub struct ResolveArgs {
    /// Directory containing factory.yaml.
    #[arg(long, default_value = ".")]
    pub factory: String,
    /// Blueprint stage to resolve.
    #[arg(long)]
    pub stage: String,
}

#[derive(Debug, Args)]
pub struct RunArgs {
    /// Directory containing factory.yaml.
    #[arg(long, default_value = ".")]
    pub factory: String,
    /// Blueprint stage to execute.
    #[arg(long)]
    pub stage: String,
    /// Target repository, as owner/name, recorded in the run result.
    #[arg(long)]
    pub repo: Option<String>,
    /// Git ref (branch, tag or commit) the stage runs against.
    #[arg(long = "ref")]
    pub git_ref: Option<String>,
    /// Workspace base directory; the run lives in <DIR>/runs/<run-id>.
    /// Defaults to <factory>/.stexo.
    #[arg(long)]
    pub workspace: Option<String>,
    /// Prepare the workspace and print the agent command without spawning it.
    #[arg(long)]
    pub dry_run: bool,
    /// Kill the agent if it runs longer than this many seconds; the run is
    /// then recorded as `cancelled` (exit code `1`).
    #[arg(long)]
    pub timeout: Option<u64>,
}

#[derive(Debug, Args)]
pub struct ShowArgs {
    /// Run id: the directory name under <workspace>/runs/.
    pub run_id: String,
    /// Directory containing factory.yaml; the workspace base defaults to
    /// <factory>/.stexo.
    #[arg(long, default_value = ".")]
    pub factory: String,
    /// Workspace base directory; overrides <factory>/.stexo.
    #[arg(long)]
    pub workspace: Option<String>,
}
