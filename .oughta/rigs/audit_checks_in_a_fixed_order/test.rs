use crate::helpers::init_cli_and_guides::*;

#[test]
fn audit_checks_in_a_fixed_order() {
    let unfinished = LOG.replace("finished: true", "finished: false");
    let second = "  - id: 1\n    ought: x\n    kind: OK\n    status: new\n    evidence: e\n    suggested_fix: f\n";
    // Not UTF-8 text, before anything else, even another format version.
    let dir = crate::common::project();
    let audits = dir.path().join(".oughta/audits");
    std::fs::create_dir_all(&audits).unwrap();
    let mut latin1 = LOG
        .replace("format_version: 1", "format_version: 2")
        .into_bytes();
    // A Latin-1 é.
    latin1.extend(b"# caf\xE9\n");
    std::fs::write(audits.join("bad.yaml"), latin1).unwrap();
    let (_, _, err) = crate::common::output(dir.path(), &["status"]);
    assert!(
        err.starts_with("E0601: ") && err.contains("not UTF-8 text"),
        "{err}"
    );
    // Not YAML, before another format version.
    let err = audit_error(
        "bad.yaml",
        &LOG.replace("format_version: 1", "format_version: 2")
            .replace("summary: Nothing", "summary: [Nothing"),
    );
    assert!(
        err.starts_with("E0601: ") && !err.contains("`format_version`"),
        "{err}"
    );
    // Another format version, before anything else in a log that is YAML.
    assert_audit_code(
        "bad.yaml",
        &LOG.replace("format_version: 1", "format_version: 2")
            .replace("summary:", "colour: red\nsummary:"),
        "E0610",
        "`format_version` is 2",
    );
    // Not valid as a log, before the file name.
    assert_audit_code(
        "bad.yaml",
        &LOG.replace("summary:", "colour: red\nsummary:"),
        "E0601",
        "colour",
    );
    // The file name, before the times.
    assert_audit_code(
        "bad.yaml",
        &LOG.replace("2026-12-17T08:47:00Z", "yesterday"),
        "E0602",
        "bad.yaml",
    );
    // started_at, then ended_at, before the name's time.
    assert_audit_code(
        NAME,
        &LOG.replace("2026-12-17T08:47:00Z", "soon")
            .replace("2026-12-17T09:12:41Z", "later"),
        "E0604",
        "`started_at`",
    );
    assert_audit_code(
        NAME,
        &LOG.replace("2026-12-17T08:47:00Z", "2026-12-17T08:48:00Z")
            .replace("2026-12-17T09:12:41Z", "later"),
        "E0604",
        "`ended_at`",
    );
    // Then ended_at before started_at, before the name's time.
    assert_audit_code(
        NAME,
        &LOG.replace("2026-12-17T08:47:00Z", "2026-12-17T08:48:00Z")
            .replace("2026-12-17T09:12:41Z", "2026-12-17T08:00:00Z"),
        "E0609",
        "`ended_at` is 2026-12-17T08:00:00Z",
    );
    // The name's time, before finished.
    assert_audit_code(
        NAME,
        &unfinished.replace("2026-12-17T08:47:00Z", "2026-12-17T08:48:00Z"),
        "E0603",
        "2026-12-17T08:48:00Z",
    );
    // finished, before the findings.
    assert_audit_code(
        NAME,
        &format!("{unfinished}{second}"),
        "E0605",
        "unfinished_reason",
    );
    // Findings in order: a first finding's earlier before a second one's repeated id.
    let still_open = LOG.replace("status: new", "status: still_open");
    assert_audit_code(NAME, &format!("{still_open}{second}"), "E0606", "finding 1");
    // A repeated id before that finding's own earlier.
    let repeated = second.replace("status: new", "status: still_open");
    assert_audit_code(NAME, &format!("{LOG}{repeated}"), "E0608", "`id` 1");
}
