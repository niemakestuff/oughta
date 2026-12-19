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

#[test]
fn valid_logs_pass() {
    let dir = common::project();
    let p = dir.path();
    oughta(p).arg("status").assert().success();
    audit(p, NAME, LOG);
    audit(p, "notes.txt", "not an audit log");
    oughta(p).arg("status").assert().success();
    std::fs::remove_dir_all(p.join(".oughta/audits")).unwrap();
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
fn fields_are_checked() {
    let unfinished = LOG.replace("finished: true", "finished: false");
    let cases: Vec<(String, &str)> = vec![
        (LOG.replace("summary:", "extra: 1\nsummary:"), "extra"),
        (LOG.replace("summary: Nothing to fix.\n", ""), "summary"),
        (LOG.replace("commit: 4f2a9c1e\n", ""), "commit"),
        (LOG.replace("finished: true", "finished: yes"), "finished"),
        (LOG.replace("kind: formal", "kind: casual"), "casual"),
        (LOG.replace("kind: OK", "kind: FINE"), "FINE"),
        (LOG.replace("status: new", "status: open"), "open"),
        (
            LOG.replace("os: linux", "os: linux, hostname: box"),
            "hostname",
        ),
        (
            LOG.replace(
                "harness: Claude Code",
                "harness: Claude Code\n  temperature: 1",
            ),
            "temperature",
        ),
        (LOG.replace("rig_hash: c", "rig_hash: c, pin: d"), "pin"),
        (
            LOG.replace("    suggested_fix", "    fix: x\n    suggested_fix"),
            "fix",
        ),
        (LOG.replace("summary: Nothing", "summary: [Nothing"), NAME),
        (LOG.replace("scope: [billing]", "scope: billing"), NAME),
        (
            LOG.replace("finished: true", "finished: true\nfinished: true"),
            NAME,
        ),
    ];
    for (text, field) in cases {
        let dir = common::project();
        audit(dir.path(), NAME, &text);
        fails(dir.path(), "E0601", NAME, field);
    }
    for (name, code) in [
        ("audit.yaml", "E0602"),
        ("20261217T084700Z-K3F9.yaml", "E0602"),
        ("20261217T084700Z-k3f.yaml", "E0602"),
        ("20261217T084701Z-k3f9.yaml", "E0603"),
    ] {
        let dir = common::project();
        audit(dir.path(), name, LOG);
        fails(
            dir.path(),
            code,
            name,
            if code == "E0602" { name } else { "started_at" },
        );
    }
    for (text, code, field) in [
        (LOG.replace("2026-12-17T09:12:41Z", "yesterday"), "E0604", "ended_at"),
        (LOG.replace("2026-12-17T08:47:00Z", "2026-12-17"), "E0604", "started_at"),
        (LOG.replace("2026-12-17T09:12:41Z", "2026-12-17T08:46:59Z"), "E0609", "ended_at"),
        (unfinished.clone(), "E0605", "unfinished_reason"),
        (
            LOG.replace("finished: true", "finished: true\nunfinished_reason: none"),
            "E0605",
            "unfinished_reason",
        ),
        (LOG.replace("status: new", "status: still_open"), "E0606", "earlier"),
        (LOG.replace("status: new", "status: resolved"), "E0606", "earlier"),
        (
            LOG.replace("status: new", "status: new\n    earlier: 20261102T031500Z-m81q#1"),
            "E0606",
            "earlier",
        ),
        (
            LOG.replace("status: new", "status: resolved\n    earlier: 20261102T031500Z-m81q"),
            "E0606",
            "earlier",
        ),
        (
            LOG.replace("status: new", "status: resolved\n    earlier: m81q#1"),
            "E0606",
            "earlier",
        ),
        (
            LOG.replace("status: new", "status: resolved\n    earlier: 20261102T031500Z-m81q#1"),
            "E0607",
            "20261102T031500Z-m81q",
        ),
        (
            LOG.replace("  - id: 1", "  - id: 1\n    ought: x\n    kind: OK\n    status: new\n    evidence: e\n    suggested_fix: f\n  - id: 1"),
            "E0608",
            "id",
        ),
    ] {
        let dir = common::project();
        audit(dir.path(), NAME, &text);
        fails(dir.path(), code, NAME, field);
    }
    // An unfinished log with its reason is valid.
    let dir = common::project();
    audit(
        dir.path(),
        NAME,
        &unfinished.replace(
            "commit: 4f2a9c1e",
            "unfinished_reason: ran out of time\ncommit: null",
        ),
    );
    oughta(dir.path()).arg("status").assert().success();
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
