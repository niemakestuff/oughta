//! Helpers of the native tests from tests/init.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{oughta, read, write};
use predicates::prelude::*;
use predicates::str::contains;

/// A terminal for a child's standard input and one for its output, and what keeps it open.
#[cfg(windows)]
pub(crate) fn terminal() -> (
    std::process::Stdio,
    std::process::Stdio,
    Box<dyn std::any::Any>,
) {
    common::ensure_console();
    let open = |name: &str| {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(name)
            .unwrap_or_else(|e| panic!("{name}: {e}"))
    };
    (open("CONIN$").into(), open("CONOUT$").into(), Box::new(()))
}

#[cfg(unix)]
pub(crate) fn terminal() -> (
    std::process::Stdio,
    std::process::Stdio,
    Box<dyn std::any::Any>,
) {
    let pty = nix::pty::openpty(None, None).expect("openpty");
    let input = pty.slave.try_clone().unwrap();
    // The master stays open, so reading the terminal waits instead of ending.
    (input.into(), pty.slave.into(), Box::new(pty.master))
}

pub(crate) const SECTION: &str = "<!-- oughta:start -->\n## oughta\nThis project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.\nEvery request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else. If oughta is a dev dependency, run it through the project: `npx oughta help agents`, `uv run oughta help agents`.\nFound a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.\n<!-- oughta:end -->";

pub(crate) const WORKFLOW: &str = ".github/workflows/oughta.yml";
pub(crate) const RERUN_WORKFLOW: &str = ".github/workflows/oughta-rerun.yml";
