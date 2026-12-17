//! `oughta`: write what ought to be true. Check that it is.
#![allow(dead_code)] // TODO(M1): remove once every module is wired up

mod cli;
mod error;
mod help;
mod init;
mod project;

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

fn dispatch(command: &Command) -> Result<u8> {
    let mut out = anstream::stdout();
    match command {
        Command::Init(args) => init::init(args, &mut out).map(|()| 0),
        Command::Help(args) => {
            let text = help::help(args.topic.as_deref())?;
            let _ = write!(out, "{text}");
            Ok(0)
        }
        Command::Run(_)
        | Command::Drill(_)
        | Command::Status(_)
        | Command::Lock(_)
        | Command::History(_) => {
            let _ = writeln!(anstream::stderr(), "not implemented yet");
            Ok(2)
        }
    }
}
