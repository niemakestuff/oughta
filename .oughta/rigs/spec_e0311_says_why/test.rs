use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0311_says_why() {
    let err = file_error("intent: x\ncom1:\n  intent: y\n  checked: always\n");
    assert_eq!(
        err,
        "E0311: oughts/a.yaml:2: `com1` can't be an ought name: it's reserved on Windows, and every name becomes a rig folder"
    );
    let err = status_error(&[("oughts/wip.yaml", b"intent: x\nchecked: always\n")]);
    assert_eq!(
        err,
        "E0311: oughts/wip.yaml: `wip` can't be an ought name: it's a field name, so it can never be a key"
    );
    let err = status_error(&[("oughts/null.yaml", b"intent: x\nchecked: always\n")]);
    assert_eq!(
        err,
        "E0311: oughts/null.yaml: `null` can't be an ought name: YAML reads it as no value, so it can never be a key in the spec or the lock"
    );
    let long = "x".repeat(256);
    let err = file_error(&format!(
        "intent: x\n{long}:\n  intent: y\n  checked: always\n"
    ));
    assert_eq!(
        err,
        format!(
            "E0311: oughts/a.yaml:2: `{long}` can't be an ought name: it's longer than 255 characters, and every name becomes a rig folder"
        )
    );
}
