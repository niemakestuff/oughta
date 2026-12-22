//! Helpers of the native tests from tests/rig_checks.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{drift_of, lock, oughta, read, setup, status_text, unlocked, write};
use serde_json::Value;
use std::path::Path;

/// Hides a value's type from the static typechecker, so the check happens at runtime.
pub(crate) const ANY_OF: &str = "def any_of(v: typing.Any) -> typing.Any:\n    return v\n\n";

pub(crate) const PASS_PROBE: &str =
    "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n";

/// A rig for `checked: always` whose probe takes `params` after `ctx` and runs `body`.
pub(crate) fn probe_rig(params: &str, body: &str) -> String {
    format!(
        "{ANY_OF}def probe(ctx: ProbeContext{params}) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// A rig for `checked: always` with a passing probe and the drill probe `case` (`params` after
/// `ctx`, returning `ret`) declared with `cases`.
pub(crate) fn drill_rig(params: &str, ret: &str, cases: &str) -> String {
    format!(
        "{ANY_OF}{PASS_PROBE}\ndef case(ctx: ProbeContext{params}) -> {ret}:\n    return any_of(Verdict.Pass)\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = {cases})\n"
    )
}

/// `oughta run ARGS --format json` with `env`: the row of `x`.
pub(crate) fn row(p: &Path, args: &[&str], env: &[(&str, &str)]) -> Value {
    let mut cmd = oughta(p);
    cmd.args(["run", "x"]).args(args).args(["--format", "json"]);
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
    let r = row(p, &[], env);
    (
        r["verdict"].as_str().unwrap_or("").to_string(),
        r["reason"].as_str().unwrap_or("").to_string(),
    )
}

/// Asserts that a rig makes `x` BROKEN with exactly `why` as the reason status shows.
pub(crate) fn assert_broken(checked: &str, rig: &str, why: &str) {
    let dir = unlocked(checked, rig);
    let p = dir.path();
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{rig}\n{text}");
    assert!(
        text.lines().any(|l| l.ends_with(&format!("  {why}"))),
        "expected `{why}` for:\n{rig}\n{text}"
    );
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
