use crate::helpers::docs_behaviors::*;

#[test]
fn audit_first_invalid_log_by_name() {
    let unknown_field = |text: &str| text.replace("summary:", "extra: 1\nsummary:");
    // Two invalid logs: the error is about the first by file name.
    assert_code(
        &[
            (NAME, &LOG.replace("finished: true", "finished: false")),
            (EARLIER, &unknown_field(&earlier_log())),
        ],
        "E0601",
        &[EARLIER],
    );
    // References are resolved only once every log is valid on its own.
    let dangling = earlier_log().replace(
        "status: new",
        "status: resolved\n    earlier: 20261001T000000Z-zzzz#1",
    );
    assert_code(
        &[(EARLIER, &dangling), (NAME, &unknown_field(LOG))],
        "E0601",
        &[NAME],
    );
}
