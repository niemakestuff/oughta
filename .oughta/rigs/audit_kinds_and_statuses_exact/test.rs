use crate::helpers::docs_behaviors::*;

#[test]
fn audit_kinds_and_statuses_exact() {
    for kind in ["formal", "quick"] {
        assert_valid(&[(NAME, &LOG.replace("kind: formal", &format!("kind: {kind}")))]);
    }
    for kind in [
        "OK",
        "WEAKER THAN INTENT",
        "STRICTER THAN INTENT",
        "CAN'T FAIL",
        "CUE MISSES CASES",
        "CONTRACT VIOLATION",
        "INTENT UNCLEAR",
        "INSUFFICIENT CHILDREN",
        "UNRELATED CHILD",
        "UNRECORDED DECISION",
    ] {
        assert_valid(&[(NAME, &LOG.replace("kind: OK", &format!("kind: {kind}")))]);
    }
    let earlier = earlier_log();
    for status in ["still_open", "resolved"] {
        let text = LOG.replace(
            "status: new",
            &format!("status: {status}\n    earlier: 20261102T031500Z-m81q#1"),
        );
        assert_valid(&[(EARLIER, &earlier), (NAME, &text)]);
    }
    for (from, to) in [
        ("kind: formal", "kind: casual"),
        ("kind: formal", "kind: Formal"),
        ("kind: OK", "kind: ok"),
        ("kind: OK", "kind: WEAKER_THAN_INTENT"),
        ("kind: OK", "kind: FINE"),
        ("status: new", "status: open"),
        ("status: new", "status: still-open"),
    ] {
        let wrong = to.split(": ").nth(1).unwrap();
        assert_code(&[(NAME, &LOG.replace(from, to))], "E0601", &[NAME, wrong]);
    }
}
