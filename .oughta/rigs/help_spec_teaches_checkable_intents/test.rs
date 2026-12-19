use crate::common;
use common::oughta;
use std::path::Path;

#[test]
fn help_spec_teaches_checkable_intents() {
    let out = oughta(Path::new(env!("CARGO_MANIFEST_DIR")))
        .args(["help", "spec"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    for phrase in [
        "Break it into children",
        "measurable stand-in",
        "Have a person judge it",
        "pinned AI model",
        "`UNKNOWN` when unsure",
        "it's a value",
        "design note",
        "how would we know, afterwards, that the workflow was followed?",
        "check the results of the steps, not the steps",
    ] {
        assert!(
            text.contains(phrase),
            "`{phrase}` missing from oughta help spec"
        );
    }
    // The four ways come in order, then the fallback.
    let at = |phrase: &str| text.find(phrase).unwrap();
    let order = [
        "Break it into children",
        "measurable stand-in",
        "Have a person judge it",
        "pinned AI model",
        "`UNKNOWN` when unsure",
        "it's a value",
        "design note",
    ];
    for pair in order.windows(2) {
        assert!(
            at(pair[0]) < at(pair[1]),
            "`{}` comes before `{}`",
            pair[0],
            pair[1]
        );
    }
}
