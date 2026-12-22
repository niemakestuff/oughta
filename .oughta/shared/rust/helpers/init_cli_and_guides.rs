//! Helpers of the native tests from tests/init_cli_and_guides.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{assert_has, file, output, read, root, write};
use std::path::Path;

/// `oughta ARGS` in `dir` succeeds; its stdout.
pub(crate) fn stdout(dir: &Path, args: &[&str]) -> String {
    let (code, out, err) = output(dir, args);
    assert_eq!(code, 0, "oughta {args:?}: {err}");
    out
}

/// `oughta help TOPIC`'s output.
pub(crate) fn help(topic: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    stdout(dir.path(), &["help", topic])
}

/// Fails unless `line` is in `text` and the next line is `next`.
pub(crate) fn assert_followed_by(text: &str, line: &str, next: &str) {
    let all: Vec<&str> = text.lines().collect();
    let at = all.iter().position(|l| *l == line);
    assert!(at.is_some(), "no line {line:?}:\n{text}");
    assert_eq!(
        all.get(at.unwrap() + 1).copied(),
        Some(next),
        "after {line:?}:\n{text}"
    );
}

/// The AGENTS.md section init writes, as this repository's AGENTS.md has it, plus a newline.
pub(crate) fn agents_section() -> String {
    let text = file("AGENTS.md");
    let start = text.find("<!-- oughta:start -->").unwrap();
    let end = text.find("<!-- oughta:end -->").unwrap() + "<!-- oughta:end -->".len();
    format!("{}\n", &text[start..end])
}

pub(crate) fn assert_lines(name: &str, text: &str, lines: &[&str]) {
    let all: Vec<&str> = text.lines().collect();
    let missing: Vec<&&str> = lines.iter().filter(|l| !all.contains(*l)).collect();
    assert!(
        missing.is_empty(),
        "{name} lacks the lines {missing:?}:\n{text}"
    );
}

pub(crate) const WORKFLOW: &str = ".github/workflows/oughta.yml";

pub(crate) const HINT: &str = "Agents that read a different file won't see it: point that file at AGENTS.md (CLAUDE.md can import it with the line @AGENTS.md).";

pub(crate) const OUTDATED: &str = "<!-- oughta:start -->\nold\n<!-- oughta:end -->\n";

/// A project with the concrete ought `nested` (checked: always) whose rig has the top-level lines
/// `top`, then a probe whose body is `body` followed by `return Verdict.Pass`.
pub(crate) fn nested_project(top: &str, body: &str) -> tempfile::TempDir {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/deep.yaml",
        "intent: Deep.\n\nnested:\n  intent: Nested.\n  checked: always\n",
    );
    let rig = format!(
        "{top}def probe(ctx: ProbeContext) -> Verdict:\n{body}    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
    );
    write(p, ".oughta/rigs/nested/rig.star", &rig);
    dir
}

/// `    x = [[...]]`: one indentation level plus `count` open brackets.
pub(crate) fn brackets(count: usize) -> String {
    format!("    x = {}{}\n", "[".repeat(count), "]".repeat(count))
}

/// `oughta status`'s line for `nested`.
pub(crate) fn nested_status(p: &Path) -> String {
    let out = stdout(p, &["status"]);
    out.lines()
        .find(|l| l.contains(" nested "))
        .unwrap_or_else(|| panic!("no line for nested:\n{out}"))
        .to_string()
}

pub(crate) const TOO_DEEP: &str = "nested more than 100 levels deep (open brackets and indentation together); flatten it with helper functions or variables";

pub(crate) const TOO_LONG: &str = "chains more than 1000 operators, calls, attribute reads or elifs; split it with helper functions or variables";

pub(crate) const NAME: &str = "20261217T084700Z-k3f9.yaml";

/// A valid log, started at 2026-12-17T08:47:00Z, with one new finding (id 1).
pub(crate) const LOG: &str = "format_version: 1
kind: formal
scope: [billing]
initiated_by: ci
agent:
  model: claude-opus-5-5
  harness: Claude Code
started_at: 2026-12-17T08:47:00Z
ended_at: 2026-12-17T09:12:41Z
finished: true
commit: 4f2a9c1e
environment: { os: linux, architecture: x86_64, oughta_version: 1.4.0 }
oughts:
  login_rate_limited: { intent_hash: a, checked_hash: b, rig_hash: c }
summary: Nothing to fix.
findings:
  - id: 1
    ought: login_rate_limited
    kind: OK
    status: new
    evidence: Checks every part of the intent.
    suggested_fix: \"\"
";

/// The error `oughta status` gives for one log named `name`.
pub(crate) fn audit_error(name: &str, text: &str) -> String {
    let dir = common::project();
    write(dir.path(), &format!(".oughta/audits/{name}"), text);
    let (code, _, err) = output(dir.path(), &["status"]);
    assert_eq!(code, 2, "{err}");
    err
}

pub(crate) fn assert_audit_code(name: &str, text: &str, code: &str, phrase: &str) {
    let err = audit_error(name, text);
    assert!(err.starts_with(&format!("{code}: ")), "want {code}: {err}");
    assert!(err.contains(phrase), "want `{phrase}`: {err}");
}
