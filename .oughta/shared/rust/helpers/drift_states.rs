//! Helpers of the native tests from tests/drift_states.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, drift_of, lock, oughta, read, status_json, write};
use serde_json::{Value, json};
use std::path::Path;

pub(crate) const CUE_RIG: &str = "def cue(ctx: CueContext) -> bool:\n    return True\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n";

pub(crate) const SPEC: &str = "intent: Top.\none:\n  intent: First thing.\n  checked: always\ntwo:\n  intent: Second thing.\n  checked: always\n";

/// A project with `SPEC` (one and two), both with passing rigs, locked.
pub(crate) fn locked_project() -> tempfile::TempDir {
    common::locked_one_and_two(SPEC)
}

/// `oughta status` as text.
pub(crate) fn status_text(p: &Path) -> String {
    let out = oughta(p).arg("status").output().unwrap();
    assert!(out.status.success(), "{out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// The status line of `name`.
pub(crate) fn line_of(text: &str, name: &str) -> String {
    text.lines()
        .find(|l| l.split_whitespace().any(|w| w == name))
        .unwrap_or_else(|| panic!("{name} missing:\n{text}"))
        .to_string()
}

/// `oughta run ARGS --format json`: exit code, rows by name, and stdout of the human form.
pub(crate) fn run(p: &Path, args: &[&str]) -> (i32, serde_json::Map<String, Value>) {
    let out = oughta(p)
        .arg("run")
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    let v: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|_| panic!("no json: {out:?}"));
    let mut rows = serde_json::Map::new();
    for r in v["oughts"].as_array().unwrap() {
        rows.insert(r["name"].as_str().unwrap().to_string(), r.clone());
    }
    (out.status.code().unwrap(), rows)
}

pub(crate) fn readings(p: &Path, name: &str) -> usize {
    std::fs::read_to_string(p.join(format!(".oughta/rigs/{name}/state/history.jsonl")))
        .map(|t| t.lines().count())
        .unwrap_or(0)
}

/// What a case shows, the ought's `checked`, files in its rig folder, and other project files.
pub(crate) type BrokenCase<'a> = (
    &'a str,
    &'a str,
    Vec<(&'a str, String)>,
    Vec<(&'a str, &'a str)>,
);
