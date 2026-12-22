//! Helpers of the native tests from tests/run_behaviors.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{PASSING_RIG, lock, names, oughta, sleep_cmd, write};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub(crate) struct Out {
    pub(crate) code: i32,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}

/// `oughta ARGS`: exit code, stdout and stderr.
pub(crate) fn go(p: &Path, args: &[&str]) -> Out {
    let out = oughta(p).args(args).output().unwrap();
    Out {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}

/// `oughta ARGS --format json`: exit code and the document.
pub(crate) fn json(p: &Path, args: &[&str]) -> (i32, Value) {
    let out = oughta(p)
        .args(args)
        .args(["--format", "json"])
        .output()
        .unwrap();
    let v = serde_json::from_slice(&out.stdout).unwrap_or_else(|_| {
        panic!(
            "no json: {}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        )
    });
    (out.status.code().unwrap_or(-1), v)
}

/// The row or entry named `name` of a run, drill or status document.
pub(crate) fn row<'a>(v: &'a Value, name: &str) -> &'a Value {
    v["oughts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["name"] == name)
        .unwrap_or_else(|| panic!("no {name}: {v}"))
}

pub(crate) fn keys(v: &Value) -> Vec<String> {
    v.as_object().unwrap().keys().cloned().collect()
}

/// The line showing `name` with `symbol` and `label`, and the lines after it.
pub(crate) fn line_of<'a>(
    out: &'a str,
    symbol: &str,
    label: &str,
    name: &str,
) -> (&'a str, Vec<&'a str>) {
    let head = format!("{symbol} {label:<8} {name}");
    let lines: Vec<&str> = out.lines().collect();
    let at = lines
        .iter()
        .position(|l| *l == head || l.starts_with(&format!("{head} ")))
        .unwrap_or_else(|| panic!("no line {head:?}: {out}"));
    (lines[at], lines[at + 1..].to_vec())
}

/// A rig for `checked: always` whose probe has `body`.
pub(crate) fn rig(body: &str) -> String {
    format!(
        "def probe(ctx: ProbeContext) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().probe(probe, timeout_in_ms = 30000)\n"
    )
}

/// A rig whose cue fires only when `OUGHTA_FIRE` is `yes`, and whose probe has `body`.
pub(crate) fn cue_rig(body: &str) -> String {
    format!(
        "def cue(ctx: CueContext, OUGHTA_FIRE: str = \"\") -> bool:\n    return OUGHTA_FIRE == \"yes\"\n\ndef probe(ctx: ProbeContext) -> Verdict:\n{body}\n\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
    )
}

/// A rig with a drill probe whose cases pass while `flag.txt` exists in the project root.
pub(crate) const DRILL_RIG: &str = "def judge(n: int) -> Verdict:\n    if n < 10:\n        return Verdict.Pass\n    return Verdict.Fail(\"%d is too big\" % n)\n\ndef probe(ctx: ProbeContext) -> Verdict:\n    return judge(1)\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    if not ctx.read_file(\"flag.txt\").is_ok:\n        return judge(param + 100)\n    return judge(param)\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (50, Verdict.Fail)])\n";

/// A rig whose drill case fails with an error.
pub(crate) const DRILL_ERROR_RIG: &str = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> Verdict:\n    fail(\"case broke\")\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n";

pub(crate) fn fail_rig(reason: &str) -> String {
    rig(&format!("    return Verdict.Fail(\"{reason}\")"))
}

/// A spec file `oughts/t.yaml` with concrete oughts `(name, checked)`, plus `extra` lines.
pub(crate) fn spec(oughts: &[(&str, &str)], extra: &str) -> String {
    let mut s = String::from("intent: t\n");
    for (name, checked) in oughts {
        s.push_str(&format!(
            "{name}:\n  intent: {name}.\n  checked: {checked}\n"
        ));
    }
    s + extra
}

/// A fresh project with `spec` and the given rigs, nothing locked.
pub(crate) fn project(spec: &str, rigs: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = common::project();
    write(dir.path(), "oughts/t.yaml", spec);
    for (name, text) in rigs {
        write(dir.path(), &format!(".oughta/rigs/{name}/rig.star"), text);
    }
    dir
}

pub(crate) fn locked(p: &Path, targets: &[&str]) {
    let (code, out) = lock(p, targets);
    assert_eq!(code, 0, "{out}");
}

/// Appends a comment to a rig, making a locked ought MODIFIED.
pub(crate) fn touch_rig(p: &Path, name: &str) {
    let path = p.join(format!(".oughta/rigs/{name}/rig.star"));
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(&path, text + "# touched\n").unwrap();
}

/// The project root as oughta names it: canonical, without Windows' `\\?\`.
pub(crate) fn canonical(p: &Path) -> PathBuf {
    let c = std::fs::canonicalize(p).unwrap();
    let s = c.to_string_lossy();
    PathBuf::from(s.strip_prefix(r"\\?\").unwrap_or(&s).to_string())
}

/// `/NAME` followed by a part that isn't valid Unicode: a byte that isn't UTF-8 on Unix, an
/// unpaired surrogate on Windows.
pub(crate) fn not_unicode(name: &str) -> std::ffi::OsString {
    #[cfg(unix)]
    {
        use std::os::unix::ffi::OsStringExt;
        let mut bytes = format!("/{name}-").into_bytes();
        bytes.push(0xff);
        std::ffi::OsString::from_vec(bytes)
    }
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        let mut wide: Vec<u16> = format!("/{name}-").encode_utf16().collect();
        wide.push(0xD800);
        std::ffi::OsString::from_wide(&wide)
    }
}

/// `oughta ARGS` in `p`, asserting it exits with `code` and returns how long it took.
pub(crate) fn timed(p: &Path, args: &[&str], code: i32) -> Duration {
    let start = std::time::Instant::now();
    let out = go(p, args);
    let took = start.elapsed();
    assert_eq!(out.code, code, "{args:?}: {}{}", out.stdout, out.stderr);
    took
}

/// A project with `n` oughts whose rigs only pass, 100 to a file.
pub(crate) fn many_oughts(n: usize) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    for f in 0..n.div_ceil(100) {
        let mut yaml = String::from(
            "intent: A group of statements.

",
        );
        for i in f * 100..((f + 1) * 100).min(n) {
            yaml.push_str(&format!(
                "o{i:04}:
  intent: Statement {i} holds.
  checked: always

"
            ));
            write(p, &format!(".oughta/rigs/o{i:04}/rig.star"), PASSING_RIG);
        }
        write(p, &format!("oughts/g{f:02}.yaml"), &yaml);
    }
    dir
}
