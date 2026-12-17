//! `oughta`: write what ought to be true. Check that it is.
#![allow(dead_code)] // TODO(M1): remove once every module is wired up

mod audit;
mod cli;
mod command;
mod drift;
mod drill;
mod error;
mod fsutil;
mod hash;
mod help;
mod init;
mod lock;
mod lock_cmd;
mod project;
mod report;
mod rig;
mod spec;
mod state;
mod status;
mod verdict;

use std::io::Write;
use std::process::ExitCode;

use clap::Parser;

use crate::cli::{Cli, Command};
use crate::error::Result;

fn main() -> ExitCode {
    let cli = Cli::parse();
    match dispatch(&cli.command) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            let _ = writeln!(anstream::stderr(), "{error}");
            ExitCode::from(2)
        }
    }
}

/// The project around the current directory, loaded.
fn workspace() -> Result<drift::Workspace> {
    let cwd = std::env::current_dir().map_err(|e| error::Error::io(".", e))?;
    drift::Workspace::load(project::Project::find(&cwd)?)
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
        Command::Run(_) | Command::Drill(_) | Command::History(_) => {
            let _ = writeln!(anstream::stderr(), "not implemented yet");
            Ok(2)
        }
    }
}
