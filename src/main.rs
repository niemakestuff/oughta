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
use std::sync::OnceLock;

use clap::Parser;

use crate::cli::{Cli, Command};
use crate::error::Result;

/// Starlark evaluation is deep; every thread that evaluates rigs gets this much stack.
pub const STACK_SIZE: usize = 64 * 1024 * 1024;

/// The location and message of the first panic, in any thread.
static PANIC: OnceLock<String> = OnceLock::new();

fn main() -> ExitCode {
    let cli = Cli::parse();
    let json = wants_json(&cli.command);
    command::become_subreaper();
    state::raise_open_file_limit();
    ExitCode::from(guarded(json, move || dispatch(&cli.command)))
}

/// Runs `work` on a thread with oughta's stack, prints its error, if any, and returns the exit
/// code. A panic anywhere is a bug in oughta: instead of Rust's own report, it's E0704 with exit
/// 3, never an answer or a user error.
fn guarded(json: bool, work: impl FnOnce() -> Result<u8> + Send + 'static) -> u8 {
    std::panic::set_hook(Box::new(|info| {
        let message = info.payload_as_str().unwrap_or("no message");
        let text = match info.location() {
            Some(at) => format!("{at}: {message}"),
            None => message.to_string(),
        };
        let _ = PANIC.set(text);
    }));
    let _ = rig::WAITING.set(std::thread::current());
    let joined = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
        let main = std::thread::current();
        let worker = std::thread::Builder::new()
            .stack_size(STACK_SIZE)
            .spawn(move || {
                // Wakes `main` however the work ends, a panic included.
                struct Wake(std::thread::Thread);
                impl Drop for Wake {
                    fn drop(&mut self) {
                        self.0.unpark();
                    }
                }
                let _wake = Wake(main);
                work()
            })
            .expect("spawn the main thread");
        // A rig stuck where no deadline reaches it (G9) can't be joined: the watchdog sets
        // STUCK, and returning ends the process with it.
        while !worker.is_finished() {
            match rig::STUCK.get() {
                Some(Some(ought)) => return Ok(Err(error::Error::Stuck(ought.clone()))),
                Some(None) => return Ok(Err(error::Error::Interrupted)),
                // Woken when the work ends; the timeout covers the moment between its last
                // wake-up and the thread finishing.
                None => std::thread::park_timeout(std::time::Duration::from_millis(50)),
            }
        }
        worker.join()
    }));
    let result = match (joined, PANIC.get()) {
        (Ok(Ok(result)), None) => result,
        (_, panic) => Err(error::Error::Crashed(
            panic.map_or("an unknown place", String::as_str).to_string(),
        )),
    };
    match result {
        Ok(code) => code,
        Err(error::Error::Interrupted) => {
            let _ = writeln!(anstream::stderr(), "{}", error::Error::Interrupted);
            130
        }
        Err(error) => {
            if json {
                let message = error.to_string();
                let doc = serde_json::json!({
                    "error": { "code": error.code(), "message": message[7..].to_string() }
                });
                let _ = writeln!(std::io::stdout(), "{doc}");
            }
            let _ = writeln!(anstream::stderr(), "{error}");
            match error {
                error::Error::Crashed(_) => 3,
                _ => 2,
            }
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
    // JSON goes out as written: the stream that strips colors would also drop characters, such
    // as DEL, from the reasons and output in it.
    let mut out: Box<dyn Write> = if wants_json(command) {
        Box::new(std::io::stdout())
    } else {
        Box::new(anstream::stdout())
    };
    match command {
        Command::Init(args) => init::init(args, &mut out).map(|()| 0),
        Command::Help(args) => {
            let text = help::help(args.topic.as_deref())?;
            let _ = write!(out, "{text}");
            Ok(0)
        }
        Command::Status(args) => status::status(&workspace()?, args, &mut out),
        Command::Lock(args) => lock_cmd::lock(project()?, &args.targets, &mut out),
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

#[cfg(test)]
mod tests {
    /// Nothing in oughta panics on purpose, so the test binary crashes in a process of its own,
    /// through the same `guarded` as `main`.
    fn crash(json: bool) {
        let code = super::guarded(json, || panic!("on purpose"));
        std::process::exit(i32::from(code));
    }

    #[test]
    #[ignore = "crashes its process; run by g26_crash_reported_as_a_bug"]
    fn crash_human() {
        crash(false);
    }

    #[test]
    #[ignore = "crashes its process; run by g26_crash_reported_as_a_bug"]
    fn crash_json() {
        crash(true);
    }

    #[test]
    fn g26_crash_reported_as_a_bug() {
        for (child, json) in [("tests::crash_human", false), ("tests::crash_json", true)] {
            let out = std::process::Command::new(std::env::current_exe().unwrap())
                .args([child, "--exact", "--ignored", "--quiet", "--test-threads=1"])
                .output()
                .unwrap();
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(3), "{child}: {stdout}{stderr}");
            // Rust's own report ("thread ... panicked at") is replaced by this one line.
            let place = stderr
                .strip_prefix("E0704: oughta crashed, a bug in oughta: report it with this message (`oughta help feedback`). Panic at ")
                .and_then(|rest| rest.strip_suffix(": on purpose
"))
                .unwrap_or_else(|| panic!("{child}: {stderr}"));
            assert!(place.contains("main.rs:"), "{child}: {stderr}");
            // Standard output holds only the test harness's lines, and the error as JSON.
            let errors: Vec<&str> = stdout.lines().filter(|l| l.contains("E0704")).collect();
            if json {
                let doc: serde_json::Value = serde_json::from_str(errors[0]).unwrap();
                assert_eq!(doc["error"]["code"], "E0704", "{doc}");
                assert_eq!(
                    doc["error"]["message"].as_str(),
                    stderr.strip_prefix("E0704: ").map(str::trim_end),
                    "{doc}"
                );
                assert_eq!(errors.len(), 1, "{stdout}");
            } else {
                assert!(errors.is_empty(), "{stdout}");
            }
        }
    }
}
