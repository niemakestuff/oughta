//! `oughta`: you say what ought to be true; your agents keep it true.

mod audit;
mod cli;
mod command;
mod drift;
mod drill;
mod error;
mod fsutil;
mod hash;
mod help;
mod history;
mod init;
mod lock;
mod lock_cmd;
mod project;
mod report;
mod rig;
mod runner;
mod spec;
mod state;
mod status;
mod verdict;

use std::io::Write;
use std::process::ExitCode;

use clap::Parser;

use crate::cli::{Cli, Command};
use crate::error::Result;

/// Starlark evaluation is deep; every thread that evaluates rigs gets this much stack.
pub const STACK_SIZE: usize = 64 * 1024 * 1024;

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = wants_json(&cli.command);
    command::become_subreaper();
    let result = std::thread::Builder::new()
        .stack_size(STACK_SIZE)
        .spawn(move || dispatch(&cli.command))
        .expect("spawn main thread")
        .join()
        .unwrap_or(Ok(2));
    match result {
        Ok(code) => ExitCode::from(code),
        Err(error::Error::Interrupted) => {
            let _ = writeln!(anstream::stderr(), "{}", error::Error::Interrupted);
            ExitCode::from(130)
        }
        Err(error) => {
            if json {
                let message = error.to_string();
                let doc = serde_json::json!({
                    "error": { "code": error.code(), "message": message[7..].to_string() }
                });
                let _ = writeln!(anstream::stdout(), "{doc}");
            }
            let _ = writeln!(anstream::stderr(), "{error}");
            ExitCode::from(2)
        }
    }
}

/// `--format json` errors include the code, so agents can act on them.
fn wants_json(command: &Command) -> bool {
    let format = match command {
        Command::Run(a) => a.format,
        Command::Drill(a) => a.format,
        Command::Status(a) => a.format,
        Command::History(a) => a.format,
        _ => cli::Format::Human,
    };
    format == cli::Format::Json
}

/// The project around the current directory.
fn project() -> Result<project::Project> {
    let cwd = std::env::current_dir().map_err(|e| error::Error::io(".", e))?;
    project::Project::find(&cwd)
}

/// The project around the current directory, loaded.
fn workspace() -> Result<drift::Workspace> {
    drift::Workspace::load(project()?)
}

fn dispatch(command: &Command) -> Result<u8> {
    let mut out = anstream::stdout();
    match command {
        Command::Init(args) => init::init(args, &mut out).map(|()| 0),
        Command::Help(args) => {
            let text = help::help(args.topic.as_deref())?;
            let _ = write!(out, "{text}");
            Ok(0)
        }
        Command::Status(args) => status::status(&workspace()?, args, &mut out),
        Command::Lock(args) => {
            let ws = workspace()?;
            ws.project.refuse_if_nested("lock")?;
            lock_cmd::lock(&ws, &args.targets, &mut out)
        }
        Command::Run(a) => runner::run(
            project()?,
            &runner::Options {
                targets: a.targets.clone(),
                skip_cue: a.skip_cue,
                drift: a.drift.clone(),
                verbose: a.verbose,
                format: a.format,
                drill: false,
            },
            &mut out,
        ),
        Command::Drill(a) => runner::run(
            project()?,
            &runner::Options {
                targets: a.targets.clone(),
                skip_cue: true,
                drift: a.drift.clone(),
                verbose: a.verbose,
                format: a.format,
                drill: true,
            },
            &mut out,
        ),
        Command::History(args) => history::history(&workspace()?, args, &mut out),
    }
}
