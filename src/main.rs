//! stexo — a Rust execution adapter for Open Factory Spec stages.
//!
//! This file is the module tree and the dispatch, nothing else: a flat match
//! on the subcommand into `cmd::*`, each of which owns exactly one command.
//!
//! Exit codes, fixed here so every command agrees: `0` answered, `1` a hard
//! error, `2` a usage error from clap.

use std::process::ExitCode;

use clap::Parser;

use crate::cli::{Cli, Command};

mod cli;
mod cmd;
mod definition;
mod execution;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match &cli.command {
        Command::Hello(a) => cmd::hello::run(a, cli.json),
        Command::Completion(a) => cmd::completion::run(a, cli.json),
        Command::Check(a) => cmd::check::run(a, cli.json),
        Command::Resolve(a) => cmd::resolve::run(a, cli.json),
        Command::Run(a) => cmd::run::run(a, cli.json),
        Command::Show(a) => cmd::show::run(a, cli.json),
    };
    match result {
        Ok(code) => ExitCode::from(code),
        Err(err) => {
            eprintln!("stexo: {err:#}");
            ExitCode::from(cmd::EXIT_ERROR)
        }
    }
}
