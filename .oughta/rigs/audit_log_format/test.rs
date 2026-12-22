use crate::common;
use crate::helpers::audit::*;
use common::{oughta, write};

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
checked: always
",
    );
    let gone = LOG.replace("login_rate_limited", "removed_long_ago");
    assert!(!gone.contains("app"), "the log names no ought of the spec");
    audit(p, NAME, &gone);
    oughta(p).arg("status").assert().success();
}
