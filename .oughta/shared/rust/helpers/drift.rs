//! Helpers of the native tests from tests/drift.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, drift_of, lock, oughta, read, status_json, write};
use std::path::Path;

pub(crate) const CUE_RIG: &str = "def cue(ctx: CueContext) -> bool:
    return True

def probe(ctx: ProbeContext) -> Verdict:
    return Verdict.Pass

def main() -> Rig:
    return Rig().set_cue(cue).set_probe(probe)
";

pub(crate) const SPEC: &str = "intent: top\none:\n  intent: First thing.\n  when: always\ntwo:\n  intent: Second thing.\n  when: always\n";

/// A project with two concrete oughts, both with rigs, locked.
pub(crate) fn locked_project() -> tempfile::TempDir {
    common::locked_one_and_two(SPEC)
}

pub(crate) fn rig_hash(p: &Path, name: &str) -> String {
    let text = read(p, ".oughta/oughta.lock");
    let start = text.find(&format!("  {name}:\n")).unwrap();
    let line = text[start..]
        .lines()
        .find(|l| l.trim_start().starts_with("rig_hash"))
        .unwrap();
    line.split('"').nth(1).unwrap().to_string()
}
