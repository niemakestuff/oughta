use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0303_not_a_field() {
    for (value, line) in [
        ("text", 3),
        ("5", 3),
        (".inf", 3),
        (".nan", 3),
        ("[a, b]", 3),
        ("", 3),
        ("true", 3),
    ] {
        let err = file_error(&format!("intent: x\nchecked: always\nchild: {value}\n"));
        assert_eq!(
            err,
            format!(
                "E0303: oughts/a.yaml:{line}: `child` is not a field, and a child ought must be a map. The fields are intent, checked and wip"
            )
        );
    }
    assert_eq!(
        file_error("intent: x\nb:\n  intent: y\n  when: always\n"),
        "E0303: oughts/a.yaml:4: `when` is not a field, and a child ought must be a map. The fields are intent, checked and wip. `when` was renamed `checked`: see `oughta help upgrade`"
    );
}
