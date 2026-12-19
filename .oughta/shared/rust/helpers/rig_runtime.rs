//! Helpers of the native tests from tests/rig_runtime.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{drift_of, lock, oughta, setup, unlocked, write};
use serde_json::Value;
use std::path::Path;

/// Hides a value's type from the static typechecker, so the check happens at runtime.
pub(crate) const ANY_OF: &str = "def any_of(v: typing.Any) -> typing.Any:\n    return v\n\n";

/// A rig for `when: always` whose probe takes `params` after `ctx` and runs `body`.
pub(crate) fn probe_rig(params: &str, body: &str) -> String {
    format!(
        "{ANY_OF}def probe(ctx: ProbeContext{params}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// `oughta COMMAND x --format json` with `env`: the row of `x`.
pub(crate) fn row(p: &Path, command: &str, args: &[&str], env: &[(&str, &str)]) -> Value {
    let mut cmd = oughta(p);
    cmd.args([command, "x"])
        .args(args)
        .args(["--format", "json"]);
    for (k, v) in env {
        cmd.env(k, v);
    }
    let out = cmd.output().unwrap();
    let v: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "no json: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    v["oughts"][0].clone()
}

/// The verdict and reason of `x` after one run.
pub(crate) fn verdict(p: &Path, env: &[(&str, &str)]) -> (String, String) {
    let r = row(p, "run", &[], env);
    (
        r["verdict"].as_str().unwrap_or("").to_string(),
        r["reason"].as_str().unwrap_or("").to_string(),
    )
}

/// Asserts that a rig makes `x` BROKEN with `why` in the status output.
pub(crate) fn assert_broken(when: &str, rig: &str, why: &str) {
    let dir = unlocked(when, rig);
    let p = dir.path();
    let out = oughta(p).arg("status").output().unwrap();
    let text =
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{rig}\n{text}");
    assert!(text.contains(why), "expected `{why}` for:\n{rig}\n{text}");
}

/// Asserts that a locked rig's reading is ERROR with `why` in its reason.
pub(crate) fn assert_error(rig: &str, why: &str) {
    let dir = setup("always", rig);
    let (v, reason) = verdict(dir.path(), &[]);
    assert_eq!(v, "ERROR", "{rig}\n{reason}");
    assert!(
        reason.contains(why),
        "expected `{why}` for:\n{rig}\n{reason}"
    );
}

pub(crate) const PASS_PROBE: &str =
    "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n";

/// A rig whose drill probe judges `param` (over 10 fails) against `cases`.
pub(crate) fn drill_rig(cases: &str) -> String {
    format!(
        "def judge(n: int) -> Verdict:\n    if n <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is over 10\" % n)\n\n\
{PASS_PROBE}\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n    return judge(param)\n\n\
def main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = {cases})\n"
    )
}

/// A rig whose typechecking grows without end (starlark-rust issue 288: `x` rewrapped in a loop
/// as `[x]` and `{"k": x}`), at about 100 MB a second.
pub(crate) const ENDLESS_TYPECHECK: &str = "def f() -> None:\n    x = 1\n    for i in range(10):\n        if i % 2 == 0:\n            x = [x]\n        else:\n            x = {\"k\": x}\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
