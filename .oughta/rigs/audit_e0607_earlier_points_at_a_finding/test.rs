use crate::helpers::docs_behaviors::*;

#[test]
fn audit_e0607_earlier_points_at_a_finding() {
    let file = format!(".oughta/audits/{NAME}");
    let earlier = earlier_log();
    let refer = |reference: &str| {
        LOG.replace(
            "status: new",
            &format!("status: still_open\n    earlier: {reference}"),
        )
    };
    assert_valid(&[
        (EARLIER, &earlier),
        (NAME, &refer("20261102T031500Z-m81q#1")),
    ]);
    // The earlier finding may be about another ought: an ought renamed or split since.
    assert_valid(&[
        (
            EARLIER,
            &earlier.replace("ought: login_rate_limited", "ought: login_throttled"),
        ),
        (NAME, &refer("20261102T031500Z-m81q#1")),
    ]);
    assert_error(
        &[
            (EARLIER, &earlier),
            (NAME, &refer("20261102T031500Z-zzzz#1")),
        ],
        &format!(
            "E0607: {file}: finding 1: `earlier` is 20261102T031500Z-zzzz#1, but there's no audit log with that ID. Point `earlier` at an existing finding, as `<audit id>#<finding id>`"
        ),
    );
    assert_error(
        &[
            (EARLIER, &earlier),
            (NAME, &refer("20261102T031500Z-m81q#2")),
        ],
        &format!(
            "E0607: {file}: finding 1: `earlier` is 20261102T031500Z-m81q#2, but that audit log has no finding with that id. Point `earlier` at an existing finding, as `<audit id>#<finding id>`"
        ),
    );
    // An earlier finding can't be in a log that started later.
    let back = earlier.replace(
        "status: new",
        "status: still_open\n    earlier: 20261217T084700Z-k3f9#1",
    );
    assert_error(
        &[(EARLIER, &back), (NAME, LOG)],
        &format!(
            "E0607: .oughta/audits/{EARLIER}: finding 1: `earlier` is 20261217T084700Z-k3f9#1, but that audit log started later than this one. Point `earlier` at an existing finding, as `<audit id>#<finding id>`"
        ),
    );
    // A log started in the same second counts as earlier, whatever its four characters.
    assert_valid(&[
        ("20261217T084700Z-zzzz.yaml", LOG),
        (NAME, &refer("20261217T084700Z-zzzz#1")),
    ]);
    // A finding can't be its own earlier finding.
    let itself = LOG.replace(
        "status: new",
        "status: resolved\n    earlier: 20261217T084700Z-k3f9#1",
    );
    assert_error(
        &[(NAME, &itself)],
        &format!(
            "E0607: {file}: finding 1: `earlier` is 20261217T084700Z-k3f9#1, but that's this finding itself. Point `earlier` at an existing finding, as `<audit id>#<finding id>`"
        ),
    );
    // A finding may refer to another finding of its own log.
    let own = LOG.replace("  - id: 1", "  - id: 2\n    ought: x\n    kind: OK\n    status: new\n    evidence: e\n    suggested_fix: f\n  - id: 1");
    let own = own.replacen(
        "status: new\n    evidence: Checks",
        "status: resolved\n    earlier: 20261217T084700Z-k3f9#2\n    evidence: Checks",
        1,
    );
    assert_valid(&[(NAME, &own)]);
}
