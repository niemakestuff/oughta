//! Helpers of the native tests from tests/audit.rs, wherever they live now.
#![allow(dead_code, unused_imports)]

use crate::common;
use crate::common::{oughta, write};
use std::path::Path;

pub(crate) const NAME: &str = "20261217T084700Z-k3f9.yaml";

pub(crate) const EARLIER: &str = "20261102T031500Z-m81q.yaml";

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

/// `LOG`, started at 2026-11-02T03:15:00Z.
pub(crate) fn earlier_log() -> String {
    LOG.replace("2026-12-17T08:47:00Z", "2026-11-02T03:15:00Z")
        .replace("2026-12-17T09:12:41Z", "2026-11-02T03:20:00Z")
}

pub(crate) fn audit(p: &Path, name: &str, text: &str) {
    write(p, &format!(".oughta/audits/{name}"), text);
}

/// `oughta status` fails with `code`, naming the file and `field`.
pub(crate) fn fails(p: &Path, code: &str, file: &str, field: &str) {
    let out = oughta(p).arg("status").output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{err}");
    assert!(err.starts_with(&format!("{code}: ")), "want {code}: {err}");
    assert!(err.contains(file), "want {file}: {err}");
    assert!(err.contains(field), "want {field}: {err}");
}
