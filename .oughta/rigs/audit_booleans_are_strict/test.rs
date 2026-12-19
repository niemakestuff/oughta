use crate::helpers::docs_behaviors::*;

#[test]
fn audit_booleans_are_strict() {
    for value in ["yes", "no", "on", "off", "y", "1"] {
        let text = LOG.replace("finished: true", &format!("finished: {value}"));
        assert_code(&[(NAME, &text)], "E0601", &[NAME, "finished"]);
    }
}
