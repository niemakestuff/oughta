//! Helpers of the native tests from tests/docs_behaviors.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{assert_has, file, markdown_files, oughta, output, read, root, write};

/// `oughta help TOPIC`'s output.
pub(crate) fn help(topic: &str) -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = output(dir.path(), &["help", topic]);
    assert_eq!(code, 0, "oughta help {topic}: {err}");
    out
}

pub(crate) fn assert_in_order(name: &str, text: &str, phrases: &[&str]) {
    let mut from = 0;
    for phrase in phrases {
        match text[from..].find(phrase) {
            Some(at) => from += at + phrase.len(),
            None => panic!("{name}: `{phrase}` missing or out of order"),
        }
    }
}

pub(crate) fn help_index() -> String {
    let dir = tempfile::tempdir().unwrap();
    let (code, out, err) = output(dir.path(), &["help"]);
    assert_eq!(code, 0, "{err}");
    out
}

pub(crate) const NAME: &str = "20261217T084700Z-k3f9.yaml";

pub(crate) const EARLIER: &str = "20261102T031500Z-m81q.yaml";

/// A valid log, started at 2026-12-17T08:47:00Z, with one new finding (id 1), and no
/// optional fields.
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

/// `LOG`, started at 2026-11-02T03:15:00Z.
pub(crate) fn earlier_log() -> String {
    LOG.replace("2026-12-17T08:47:00Z", "2026-11-02T03:15:00Z")
        .replace("2026-12-17T09:12:41Z", "2026-11-02T03:20:00Z")
}

/// A project holding the audit logs `(file name, text)`.
pub(crate) fn with_logs(logs: &[(&str, &str)]) -> tempfile::TempDir {
    let dir = common::project();
    for (name, text) in logs {
        write(dir.path(), &format!(".oughta/audits/{name}"), text);
    }
    dir
}

/// `oughta status` on a project holding the audit logs: (exit code, stderr).
pub(crate) fn check_logs(logs: &[(&str, &str)]) -> (i32, String) {
    let dir = with_logs(logs);
    let (code, _, err) = output(dir.path(), &["status"]);
    (code, err.trim_end().to_string())
}

pub(crate) fn assert_valid(logs: &[(&str, &str)]) {
    let (code, err) = check_logs(logs);
    assert_eq!(code, 0, "{err}");
}

/// The logs are refused with exactly this error.
pub(crate) fn assert_error(logs: &[(&str, &str)], message: &str) {
    let (code, err) = check_logs(logs);
    assert_eq!(code, 2, "{err}");
    assert_eq!(err, message);
}

/// The logs are refused with `code`, and the message contains every phrase.
pub(crate) fn assert_code(logs: &[(&str, &str)], code: &str, phrases: &[&str]) {
    let (exit, err) = check_logs(logs);
    assert_eq!(exit, 2, "{err}");
    assert!(err.starts_with(&format!("{code}: ")), "want {code}: {err}");
    assert_has("the error", &err, phrases);
}

pub(crate) const SECTION: &str = "<!-- oughta:start -->\n## oughta\nThis project uses oughta. The spec in `oughts/` is the source of truth: every requirement, behavior and decision is an ought there. Rigs and state are in `.oughta/`.\nEvery request, plan or design doc becomes oughts first, test-first, before any code changes. Run `oughta help agents` before doing anything else. If oughta is a dev dependency, run it through the project: `npx oughta help agents`, `uv run oughta help agents`.\nFound a bug, friction, or something oughta could do better? Report it on oughta's GitHub: `oughta help feedback`.\n<!-- oughta:end -->";

pub(crate) const WORKFLOW: &str = ".github/workflows/oughta.yml";
