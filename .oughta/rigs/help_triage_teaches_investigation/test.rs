use crate::helpers::agents::*;

#[test]
fn help_triage_teaches_investigation() {
    let text = help("triage");
    assert_teaches(
        "triage",
        &text,
        &[
            "`FAIL`",
            "`ERROR`",
            "`UNKNOWN`",
            "`last.output`",
            "oughta history NAME",
            "Deciding who is wrong",
            "The subject breaks the intent",
            "The rig checks less, more or something else than the intent",
            "Report",
            "Never quietly change a rig to make it pass",
        ],
    );
}
