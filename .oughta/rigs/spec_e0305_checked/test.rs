use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0305_checked() {
    for value in [
        "''", "'  '", "", "5", "1.5", ".inf", "-.inf", ".nan", "[x]", "{k: v}", "true",
    ] {
        let err = file_error(&format!("intent: x\nchecked: {value}\n"));
        assert_eq!(
            err, "E0305: oughts/a.yaml:2: `checked` of `a` must be a non-empty string",
            "{value}"
        );
    }
    for value in ["Always", "ALWAYS", "' Always '"] {
        let err = file_error(&format!("intent: x\nchecked: {value}\n"));
        assert_eq!(
            err,
            "E0305: oughts/a.yaml:2: `checked` of `a` must be a non-empty string; write `always` exactly, in lowercase",
            "{value}"
        );
    }
}
