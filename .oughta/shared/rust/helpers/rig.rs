//! Helpers of the native tests from tests/rig.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{drift_of, lock, oughta, read, setup, status_text, unlocked, write};
use serde_json::Value;
use std::path::Path;
use std::time::{Duration, Instant};

/// A rig for `checked: always` whose probe takes `params` after `ctx` and runs `body`.
pub(crate) fn probe_rig(params: &str, body: &str) -> String {
    format!(
        "def probe(ctx: ProbeContext{params}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// `oughta run ARGS --format json` with `env`: exit code and the row of `x`.
pub(crate) fn run_x(p: &Path, args: &[&str], env: &[(&str, &str)]) -> (i32, Value) {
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
        .find(|r| r["name"] == "x")
        .cloned()
        .unwrap_or(Value::Null);
    (out.status.code().unwrap_or(-1), row)
}

/// The verdict and reason of `x` after one run.
pub(crate) fn verdict(p: &Path, env: &[(&str, &str)]) -> (String, String) {
    let (_, row) = run_x(p, &[], env);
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

pub(crate) const PASS_PROBE: &str =
    "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n";
