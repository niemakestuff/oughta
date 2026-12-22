use crate::helpers::hashing_and_lock_reports::*;

#[test]
fn e0310_wording() {
    let ought = "intent: x\nchecked: always\n";
    let tail = "is not a valid ought name. Names are lowercase letters, digits and `_`";
    assert_eq!(
        spec_error(&[(
            "oughts/a.yaml",
            "intent: x\nBad-Key:\n  intent: y\n  checked: always\n"
        )]),
        format!("E0310: oughts/a.yaml:2: `Bad-Key` {tail}")
    );
    assert_eq!(
        spec_error(&[("oughts/Bad.yaml", ought)]),
        format!("E0310: oughts/Bad.yaml: `Bad` {tail}")
    );
    assert_eq!(
        spec_error(&[("oughts/my dir/a.yaml", ought)]),
        format!("E0310: oughts/my dir/: `my dir` {tail}")
    );
}
