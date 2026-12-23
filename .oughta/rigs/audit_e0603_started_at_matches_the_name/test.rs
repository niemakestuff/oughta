use crate::helpers::docs_behaviors::*;

#[test]
fn audit_e0603_started_at_matches_the_name() {
    assert_error(
        &[("20261217T084701Z-k3f9.yaml", LOG)],
        "E0603: .oughta/audits/20261217T084701Z-k3f9.yaml: `started_at` is 2026-12-17T08:47:00Z, but the file name says another time. Rename the file to `20261217T084700Z-` plus its four characters and `.yaml`",
    );
    // Compared in UTC: 09:47 at +01:00 is 08:47 in UTC.
    let offset = LOG.replace("2026-12-17T08:47:00Z", "2026-12-17T09:47:00+01:00");
    assert_code(
        &[("20261217T094700Z-k3f9.yaml", &offset)],
        "E0603",
        &[
            "`started_at` is 2026-12-17T09:47:00+01:00",
            "`20261217T084700Z-`",
        ],
    );
    assert_valid(&[(NAME, &offset)]);
    let text = LOG.replace("2026-12-17T08:47:00Z", "2026-12-17T08:47:00.900Z");
    assert_valid(&[(NAME, &text)]);
}
