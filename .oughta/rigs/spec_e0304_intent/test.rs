use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0304_intent() {
    let err = file_error("checked: always\n");
    assert_eq!(
        err,
        "E0304: oughts/a.yaml: ought `a` needs an `intent`: a non-empty string"
    );
    let err = file_error("intent: x\nb:\n  checked: always\n");
    assert_eq!(
        err,
        "E0304: oughts/a.yaml:2: ought `b` needs an `intent`: a non-empty string"
    );
    for value in [
        "''", "'  '", "", "5", "1.5", ".inf", "-.inf", ".nan", "[x]", "{k: v}", "true",
    ] {
        let err = file_error(&format!(
            "intent: x\nb:\n  intent: {value}\n  checked: always\n"
        ));
        assert_eq!(
            err, "E0304: oughts/a.yaml:3: ought `b` needs an `intent`: a non-empty string",
            "{value}"
        );
    }
    // The file is the ought: a key with its name at the top level is a common slip.
    let err = file_error("a:\n  intent: x\n  checked: always\n");
    assert_eq!(
        err,
        "E0304: oughts/a.yaml: ought `a` needs an `intent`: a non-empty string. `a.yaml` is already the ought `a`: put its fields at the top level"
    );
    // Only for the file's own name, and only at the top level.
    let err = file_error("b:\n  intent: x\n  checked: always\n");
    assert_eq!(
        err,
        "E0304: oughts/a.yaml: ought `a` needs an `intent`: a non-empty string"
    );
    let err = file_error("intent: x\nb:\n  b:\n    intent: x\n    checked: always\n");
    assert_eq!(
        err,
        "E0304: oughts/a.yaml:2: ought `b` needs an `intent`: a non-empty string"
    );
}
