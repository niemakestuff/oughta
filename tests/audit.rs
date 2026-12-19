mod common;

use common::{oughta, write};
use std::path::Path;

const NAME: &str = "20261217T084700Z-k3f9.yaml";
const EARLIER: &str = "20261102T031500Z-m81q.yaml";

/// A valid log, started at 2026-12-17T08:47:00Z, with one new finding (id 1).
const LOG: &str = "kind: formal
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
  login_rate_limited: { intent_hash: a, when_hash: b, rig_hash: c }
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
fn earlier_log() -> String {
    LOG.replace("2026-12-17T08:47:00Z", "2026-11-02T03:15:00Z")
        .replace("2026-12-17T09:12:41Z", "2026-11-02T03:20:00Z")
}

fn audit(p: &Path, name: &str, text: &str) {
    write(p, &format!(".oughta/audits/{name}"), text);
}

/// `oughta status` fails with `code`, naming the file and `field`.
fn fails(p: &Path, code: &str, file: &str, field: &str) {
    let out = oughta(p).arg("status").output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{err}");
    assert!(err.starts_with(&format!("{code}: ")), "want {code}: {err}");
    assert!(err.contains(file), "want {file}: {err}");
    assert!(err.contains(field), "want {field}: {err}");
}

/// A log names oughts as they were when it was written: ought names aren't checked against the
/// current spec, so a log naming an ought since removed stays valid.
#[test]
fn ought_names_not_checked_against_the_spec() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/app.yaml",
        "intent: The app.
when: always
",
    );
    let gone = LOG.replace("login_rate_limited", "removed_long_ago");
    assert!(!gone.contains("app"), "the log names no ought of the spec");
    audit(p, NAME, &gone);
    oughta(p).arg("status").assert().success();
}

/// The format only gains optional fields: logs from every released format stay valid.
#[test]
fn fixture_logs_stay_valid() {
    let dir = common::project();
    let p = dir.path();
    let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/audits");
    let mut copied = 0;
    for entry in std::fs::read_dir(fixtures).unwrap() {
        let path = entry.unwrap().path();
        // Only *.yaml files are logs: a fixture named otherwise would never be checked.
        assert_eq!(
            path.extension().and_then(|e| e.to_str()),
            Some("yaml"),
            "{path:?}"
        );
        std::fs::copy(
            &path,
            p.join(".oughta/audits").join(path.file_name().unwrap()),
        )
        .unwrap();
        copied += 1;
    }
    assert!(copied > 0, "no fixture audit logs");
    oughta(p).arg("status").assert().success();
}

#[test]
fn earlier_references_resolve_across_files() {
    let dir = common::project();
    let p = dir.path();
    audit(p, EARLIER, &earlier_log());
    let refer = |reference: &str| {
        LOG.replace(
            "status: new",
            &format!("status: still_open\n    earlier: {reference}"),
        )
    };
    audit(p, NAME, &refer("20261102T031500Z-m81q#1"));
    oughta(p).arg("status").assert().success();
    // Or a finding of its own log, by the same ID.
    let second = "  - id: 2\n    ought: x\n    kind: OK\n    status: new\n    evidence: e\n    suggested_fix: f\n";
    audit(
        p,
        NAME,
        &format!("{}{second}", refer("20261217T084700Z-k3f9#2")),
    );
    oughta(p).arg("status").assert().success();
    audit(p, NAME, &refer("20261102T031500Z-m81q#2"));
    fails(p, "E0607", NAME, "20261102T031500Z-m81q#2");
    audit(p, NAME, &refer("20261102T031500Z-zzzz#1"));
    fails(p, "E0607", NAME, "20261102T031500Z-zzzz#1");
    // An invalid earlier log is reported as itself.
    audit(
        p,
        EARLIER,
        &earlier_log().replace("summary:", "extra: 1\nsummary:"),
    );
    audit(p, NAME, &refer("20261102T031500Z-m81q#1"));
    fails(p, "E0601", EARLIER, "extra");
}

#[test]
fn commands_that_load_the_project_validate_and_help_and_init_dont() {
    let dir = common::project();
    let p = dir.path();
    audit(p, NAME, &LOG.replace("summary:", "extra: 1\nsummary:"));
    for args in [
        &["run"][..],
        &["drill"],
        &["status"],
        &["lock"],
        &["history"],
    ] {
        let out = oughta(p).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2));
        assert!(String::from_utf8_lossy(&out.stderr).starts_with("E0601: "));
    }
    oughta(p).arg("help").assert().success();
    oughta(p)
        .args(["init", "--agents-md", "no", "--ci-setup", "none"])
        .assert()
        .success();
}
