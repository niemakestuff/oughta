#[path = "../.oughta/shared/rust/common.rs"]
mod common;
#[path = "../.oughta/shared/rust/helpers/audit.rs"]
mod helpers;

use helpers::*;

use common::{oughta, write};
use std::path::Path;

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
    let fixtures =
        Path::new(env!("CARGO_MANIFEST_DIR")).join(".oughta/shared/rust/fixtures/audits");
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
