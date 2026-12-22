use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0312_first_and_second() {
    let concrete = b"intent: x\nsame:\n  intent: y\n  checked: always\n";
    let err = status_error(&[("oughts/b.yaml", concrete), ("oughts/a.yaml", concrete)]);
    assert_eq!(
        err,
        "E0312: ought name `same` is used twice: at oughts/a.yaml:2 and at oughts/b.yaml:2. Names are unique across the whole spec"
    );
    let err = status_error(&[
        (
            "oughts/machines.yaml",
            b"intent: x\nm:\n  intent: y\n  checked: always\n",
        ),
        ("oughts/machines/n.yaml", b"intent: x\nchecked: always\n"),
    ]);
    assert!(
        err.contains("at oughts/machines/ and at oughts/machines.yaml."),
        "{err}"
    );
}
