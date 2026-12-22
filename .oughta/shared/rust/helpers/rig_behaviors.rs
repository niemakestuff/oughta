//! Helpers of the native tests from tests/rig_behaviors.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{drift_of, lock, oughta, read, setup, status_text, unlocked, write};
use serde_json::Value;
use std::path::Path;
use std::time::{Duration, Instant};

/// A project with the concrete oughts `x` and `meta` (both `checked: always`), not locked.
pub(crate) fn pair(x: &str, meta: &str) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nx:\n  intent: X.\n  checked: always\nmeta:\n  intent: M.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", x);
    write(p, ".oughta/rigs/meta/rig.star", meta);
    dir
}

/// A rig for `checked: always` whose probe takes `params` after `ctx` and runs `body`.
pub(crate) fn probe_rig(params: &str, body: &str) -> String {
    format!(
        "{ANY_OF}def probe(ctx: ProbeContext{params}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// Hides a value's type from the static typechecker, so the check happens at runtime.
pub(crate) const ANY_OF: &str = "def any_of(v: typing.Any) -> typing.Any:\n    return v\n\n";

pub(crate) const PASS_PROBE: &str =
    "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n";

/// `oughta run ARGS --format json` with `env`: exit code and the row of `name`.
pub(crate) fn run_row(p: &Path, name: &str, args: &[&str], env: &[(&str, &str)]) -> (i32, Value) {
    let mut cmd = oughta(p);
    cmd.arg("run").args(args).args(["--format", "json"]);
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
    let row = v["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == name)
        .cloned()
        .unwrap_or(Value::Null);
    (out.status.code().unwrap_or(-1), row)
}

/// The verdict and reason of `x` after one run.
pub(crate) fn verdict(p: &Path, env: &[(&str, &str)]) -> (String, String) {
    let (_, row) = run_row(p, "x", &[], env);
    (
        row["verdict"].as_str().unwrap_or("").to_string(),
        row["reason"].as_str().unwrap_or("").to_string(),
    )
}

/// Asserts that a rig makes `x` BROKEN with `why` in the status output.
pub(crate) fn assert_broken(checked: &str, rig: &str, why: &str) {
    let dir = unlocked(checked, rig);
    let p = dir.path();
    let text = status_text(p);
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

/// A command that sleeps for 30 seconds, as a Starlark list.
pub(crate) fn sleep_30() -> &'static str {
    if cfg!(windows) {
        "[\"powershell\", \"-NoProfile\", \"-Command\", \"Start-Sleep -Seconds 30\"]"
    } else {
        "[\"sleep\", \"30\"]"
    }
}

pub(crate) fn drill(p: &Path, args: &[&str]) -> (i32, String) {
    let out = oughta(p).arg("drill").args(args).output().unwrap();
    (
        out.status.code().unwrap(),
        String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr),
    )
}

/// A rig whose real probe and drill probe share `judge`; `case_body` is the drill probe's body.
pub(crate) fn drill_rig(case_body: &str, cases: &str) -> String {
    format!(
        "def judge(n: int) -> Verdict:\n    if n <= 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is over 10\" % n)\n\n\
def probe(ctx: ProbeContext) -> Verdict:\n    return judge(3)\n\n\
def case(ctx: ProbeContext, param: int) -> Verdict:\n{case_body}\n\n\
def main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
    )
}

/// The complete rig examples in a help topic: its Python blocks that define `main()`.
pub(crate) fn rig_examples(topic: &str) -> Vec<String> {
    let dir = tempfile::tempdir().unwrap();
    let out = oughta(dir.path()).args(["help", topic]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout).replace("\r\n", "\n");
    text.split("```python\n")
        .skip(1)
        .map(|block| block.split("```").next().unwrap().to_string())
        .filter(|block| block.contains("def main() -> Rig:"))
        .collect()
}

/// `git ARGS` in `dir`, which must succeed.
pub(crate) fn git(dir: &Path, args: &[&str]) {
    let out = std::process::Command::new("git")
        .args([
            "-c",
            "user.name=Test",
            "-c",
            "user.email=test@example.com",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}
