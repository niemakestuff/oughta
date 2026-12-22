//! Helpers of the native tests from tests/state.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, human, json, lock, oughta, read, write};
use serde_json::Value;
use std::path::Path;
use std::process::Stdio;
use std::time::{Duration, Instant};

pub(crate) fn json_file(p: &Path, rel: &str) -> Value {
    serde_json::from_str(&read(p, rel)).unwrap()
}

pub(crate) fn history(p: &Path) -> Vec<Value> {
    read(p, ".oughta/rigs/x/state/history.jsonl")
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// A command that sleeps for `secs` seconds, as a Starlark expression.
pub(crate) fn sleep_cmd(secs: &str) -> String {
    if cfg!(windows) {
        // ping, not PowerShell, which can take seconds to start: N echoes take N - 1 seconds.
        format!("[\"ping\", \"-n\", str(int({secs}) + 1), \"127.0.0.1\"]")
    } else {
        format!("[\"sleep\", {secs}]")
    }
}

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

/// The lock entry of `x`: intent, checked and rig hash.
pub(crate) fn lock_entry(p: &Path) -> [String; 3] {
    let text = read(p, ".oughta/oughta.lock");
    let field = |key: &str| {
        text.lines()
            .find_map(|l| l.trim().strip_prefix(&format!("{key}: ")))
            .unwrap_or_else(|| panic!("no {key}: {text}"))
            .trim_matches('"')
            .to_string()
    };
    [
        field("intent_hash"),
        field("checked_hash"),
        field("rig_hash"),
    ]
}

/// The cue fires when `OUGHTA_FIRE` is `yes` and counts its runs in the store; the probe
/// prints and passes when `OUGHTA_V` is `pass`.
pub(crate) const RIG: &str = "def cue(ctx: CueContext[int], OUGHTA_FIRE: str = \"\") -> bool:\n    ctx.write_store((ctx.read_store() or 0) + 1)\n    return OUGHTA_FIRE == \"yes\"\n\ndef probe(ctx: ProbeContext[int], OUGHTA_V: str = \"pass\") -> Verdict:\n    print(\"looked at the subject\")\n    if OUGHTA_V == \"pass\":\n        return Verdict.Pass\n    return Verdict.Fail(\"the subject is wrong\")\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";

pub(crate) fn run_with(p: &Path, fire: &str, verdict: &str) -> i32 {
    oughta(p)
        .arg("run")
        .env("OUGHTA_FIRE", fire)
        .env("OUGHTA_V", verdict)
        .output()
        .unwrap()
        .status
        .code()
        .unwrap()
}
