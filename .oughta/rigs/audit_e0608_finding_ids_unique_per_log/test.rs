use crate::helpers::docs_behaviors::*;

#[test]
fn audit_e0608_finding_ids_unique_per_log() {
    let twice = LOG.replace(
        "  - id: 1",
        "  - id: 1\n    ought: x\n    kind: OK\n    status: new\n    evidence: e\n    suggested_fix: f\n  - id: 1",
    );
    assert_error(
        &[(NAME, &twice)],
        &format!(
            "E0608: .oughta/audits/{NAME}: two findings have `id` 1. Give each finding of a log its own id"
        ),
    );
    // Different logs may use the same ids.
    assert_valid(&[(EARLIER, &earlier_log()), (NAME, LOG)]);
}
