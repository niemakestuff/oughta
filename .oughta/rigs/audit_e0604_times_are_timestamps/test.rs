use crate::helpers::docs_behaviors::*;

#[test]
fn audit_e0604_times_are_timestamps() {
    for (field, from, to) in [
        ("started_at", "2026-12-17T08:47:00Z", "2026-12-17"),
        ("started_at", "2026-12-17T08:47:00Z", "2026-12-17T08:47:00"),
        ("ended_at", "2026-12-17T09:12:41Z", "yesterday"),
    ] {
        assert_error(
            &[(NAME, &LOG.replace(from, to))],
            &format!(
                "E0604: .oughta/audits/{NAME}: `{field}` must be a time with a time zone, like `2026-12-17T08:47:00Z`; fix the value"
            ),
        );
    }
    // The same instant with an offset.
    let text = LOG.replace("2026-12-17T08:47:00Z", "2026-12-17T09:47:00+01:00");
    assert_valid(&[(NAME, &text)]);
}
