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
mod named_docs;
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

/// In debug builds, a variable that makes any command crash, to test how a crash is reported.
#[cfg(debug_assertions)]
const CRASH_FOR_TESTS: &str = "OUGHTA_CRASH_FOR_TESTS";

/// The location and message of the first panic, in any thread.
static PANIC: OnceLock<String> = OnceLock::new();

fn main() -> ExitCode {
    // A usage error exits 2 through clap; everything after it runs guarded, so a crash exits 3.
    let cli = Cli::parse();
    let json = wants_json(&cli.command);
    ExitCode::from(guarded(json, move || {
        if let Command::Help(args) = &cli.command {
            help::check_arguments(args);
        }
        command::become_subreaper();
        state::raise_open_file_limit();
        dispatch(&cli.command)
    }))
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
        on_own_stack(STACK_SIZE, work)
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
            // A message can quote the project's text: a key or name from a spec, lock or audit
            // file. JSON keeps it whole.
            let shown = report::printable(&error.to_string());
            let _ = writeln!(anstream::stderr(), "{shown}");
            match error {
                error::Error::Crashed(_) => 3,
                _ => 2,
            }
        }
    }
}

/// `work()` on a thread of its own with `stack` bytes of stack, or on the calling thread if the
/// system refuses to start one; an error when the watchdog stops a stuck rig or an interrupt
/// first.
fn on_own_stack(
    stack: usize,
    work: impl FnOnce() -> Result<u8> + Send + 'static,
) -> std::thread::Result<Result<u8>> {
    let main = std::thread::current();
    let work = std::sync::Arc::new(std::sync::Mutex::new(Some(work)));
    let theirs = work.clone();
    let started = std::thread::Builder::new()
        .stack_size(stack)
        .spawn(move || {
            // Wakes `main` however the work ends, a panic included.
            struct Wake(std::thread::Thread);
            impl Drop for Wake {
                fn drop(&mut self) {
                    self.0.unpark();
                }
            }
            let _wake = Wake(main);
            let work = theirs.lock().unwrap().take().expect("work to do");
            work()
        });
    let worker = match started {
        Ok(worker) => worker,
        Err(_) => {
            let work = work.lock().unwrap().take().expect("work to do");
            return Ok(work());
        }
    };
    // A rig stuck where no deadline reaches it (G9) can't be joined: the watchdog sets STUCK,
    // and returning ends the process with it.
    while !worker.is_finished() {
        match rig::STUCK.get() {
            Some(Some(rig::Stuck::Rig(ought))) => {
                return Ok(Err(error::Error::Stuck(
                    format!("`{ought}`: its rig"),
                    format!("oughta lock {ought}"),
                )));
            }
            Some(Some(rig::Stuck::SharedFixture(fixture))) => {
                return Ok(Err(error::Error::Stuck(
                    format!("the shared fixture {fixture}: its function"),
                    "oughta lock".into(),
                )));
            }
            Some(None) => return Ok(Err(error::Error::Interrupted)),
            // Woken when the work ends; the timeout covers the moment between its last wake-up
            // and the thread finishing.
            None => std::thread::park_timeout(std::time::Duration::from_millis(50)),
        }
    }
    worker.join()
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

/// The project around the current directory. Warns on stderr, never stdout, when the project's
/// CI installs another `oughta` version than this one.
fn project() -> Result<project::Project> {
    let cwd = std::env::current_dir().map_err(|e| error::Error::io(".", e))?;
    let project = project::Project::find(&cwd)?;
    if let Some(warning) = init::ci_version_warning(&project.root) {
        let _ = writeln!(anstream::stderr(), "{}", report::printable(&warning));
    }
    Ok(project)
}

/// The project around the current directory, loaded.
fn workspace() -> Result<drift::Workspace> {
    drift::Workspace::load(project()?)
}

/// Standard output that a reader closed early (`oughta run | head`) takes the rest of the output
/// and drops it: the command ends as it would have, with its own exit code.
struct ClosedIsEnd<W>(W);

impl<W: Write> Write for ClosedIsEnd<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        match self.0.write(buf) {
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(buf.len()),
            other => other,
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        match self.0.flush() {
            Err(e) if e.kind() == std::io::ErrorKind::BrokenPipe => Ok(()),
            other => other,
        }
    }
}

/// Standard output, keeping the styles of what's written to it only where `colors` says so.
fn styled_stdout() -> anstream::AutoStream<std::io::Stdout> {
    let raw = std::io::stdout();
    let is_terminal = std::io::IsTerminal::is_terminal(&raw);
    // The environment is read by anstyle-query, as anstream reads it, not by oughta's own code.
    let env = ColorEnv {
        no_color: anstyle_query::no_color(),
        clicolor_force: anstyle_query::clicolor_force(),
        clicolor: anstyle_query::clicolor(),
        term_supports_color: anstyle_query::term_supports_color(),
    };
    let choice = if colors(is_terminal, &env) {
        anstream::ColorChoice::Always
    } else {
        anstream::ColorChoice::Never
    };
    anstream::AutoStream::new(raw, choice)
}

/// What the NO_COLOR and CLICOLOR conventions read from the environment, as anstyle-query reports
/// it: an empty NO_COLOR or CLICOLOR_FORCE counts as unset, and on Windows a missing TERM
/// supports colors.
struct ColorEnv {
    no_color: bool,
    clicolor_force: bool,
    clicolor: Option<bool>,
    term_supports_color: bool,
}

/// Whether output to a terminal or not gets colors, as anstream decides but for CI, which changes
/// nothing (`no_ci_mode`): CLICOLOR=1 turns colors on for a terminal whose TERM has none.
fn colors(is_terminal: bool, env: &ColorEnv) -> bool {
    if env.no_color {
        return false;
    }
    if env.clicolor_force {
        return true;
    }
    if env.clicolor == Some(false) {
        return false;
    }
    is_terminal && (env.term_supports_color || env.clicolor == Some(true))
}

fn dispatch(command: &Command) -> Result<u8> {
    // Only in debug builds, for g26_crash_reported_as_a_bug: a crash where the shipped entry point
    // would have one.
    #[cfg(debug_assertions)]
    if std::env::var_os(CRASH_FOR_TESTS).is_some() {
        panic!("on purpose");
    }
    // JSON goes out as written: the stream that strips colors would also drop characters, such
    // as DEL, from the reasons and output in it.
    let mut out: Box<dyn Write> = if wants_json(command) {
        Box::new(ClosedIsEnd(std::io::stdout()))
    } else {
        Box::new(ClosedIsEnd(styled_stdout()))
    };
    match command {
        Command::Init(args) => init::init(args, &mut out).map(|()| 0),
        Command::Help(args) => {
            let text = match args.topic.as_deref() {
                Some("search") => help::search(&args.term.join(" ")),
                topic => help::help(topic)?,
            };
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

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/colors_only_for_terminals/unit.rs"]
mod colors_only_for_terminals;

#[cfg(all(test, rigs))]
#[path = "../.oughta/rigs/g26_crash_reported_as_a_bug/unit.rs"]
mod g26_crash_reported_as_a_bug;
