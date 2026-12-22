//! Helpers of the native tests from tests/exit_and_output.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, human, json, lock, read, write};
use std::time::Instant;

/// A command that sleeps for `secs` seconds, as a Starlark list.
pub(crate) fn sleep_cmd(secs: &str) -> String {
    if cfg!(windows) {
        // ping, not PowerShell, which can take seconds to start: N echoes take N - 1 seconds.
        format!("[\"ping\", \"-n\", str(int({secs}) + 1), \"127.0.0.1\"]")
    } else {
        format!("[\"sleep\", {secs}]")
    }
}

/// A rig whose cue fires only when `OUGHTA_FIRE` is `yes`, and whose probe passes.
pub(crate) const SOMETIMES_RIG: &str = "def cue(ctx: CueContext, OUGHTA_FIRE: str = \"\") -> bool:\n    return OUGHTA_FIRE == \"yes\"\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";

/// A project with one ought `x` (`checked` as given) whose rig is `rig`, locked.
pub(crate) fn one(checked: &str, rig: &str) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        &format!("intent: t\nx:\n  intent: X.\n  checked: {checked}\n"),
    );
    write(p, ".oughta/rigs/x/rig.star", rig);
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 0, "{out}");
    dir
}
