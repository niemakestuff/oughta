//! Helpers of the native tests from tests/drill.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{lock, oughta, read, write};
use serde_json::Value;

pub(crate) const SPEC: &str = "intent: t\nx:\n  intent: X.\n  when: always\n";

/// A rig whose real probe and drill probe share `judge`; `cases` as Starlark.
pub(crate) fn drill_rig(cases: &str) -> String {
    format!(
        "def judge(n: int) -> Verdict:\n    if n <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is over 10\" % n)\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    return judge(3)\n\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n    return judge(param)\n\n\
def main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = {cases})\n"
    )
}

pub(crate) fn project_with(rig: &str) -> tempfile::TempDir {
    let dir = common::project();
    write(dir.path(), "oughts/t.yaml", SPEC);
    write(dir.path(), ".oughta/rigs/x/rig.star", rig);
    dir
}

pub(crate) fn drill(p: &std::path::Path, args: &[&str]) -> (i32, String) {
    let out = oughta(p).arg("drill").args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

pub(crate) const AT_LEAST_ONE_EACH: &str =
    "drill cases need at least one case expecting Verdict.Pass and one expecting Verdict.Fail";
