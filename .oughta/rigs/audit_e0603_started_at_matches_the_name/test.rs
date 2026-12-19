use crate::helpers::docs_behaviors::*;

#[test]
fn audit_e0603_started_at_matches_the_name() {
    assert_error(
        &[("20261217T084701Z-k3f9.yaml", LOG)],
        "E0603: .oughta/audits/20261217T084701Z-k3f9.yaml: `started_at` is 2026-12-17T08:47:00Z, but the file name says another time. Rename the file to `20261217T084700Z-` plus its four characters and `.yaml`",
    );
    let text = LOG.replace("2026-12-17T08:47:00Z", "2026-12-17T08:47:00.900Z");
    assert_valid(&[(NAME, &text)]);
}
