use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0302_yml_anywhere() {
    let err = status_error(&[("oughts/drafts/old.yml", b"intent: x\nchecked: always\n")]);
    assert_eq!(
        err,
        "E0302: oughts/drafts/old.yml: spec files end in `.yaml`; rename this file to `.yaml`"
    );
    // Any other capitalization of .yaml or .yml is the same mistake.
    for name in ["a.YAML", "a.Yaml", "a.YML", "drafts/b.yMl"] {
        let err = status_error(&[(
            &format!("oughts/{name}"),
            b"intent: x
checked: always
",
        )]);
        assert_eq!(
            err,
            format!("E0302: oughts/{name}: spec files end in `.yaml`; rename this file to `.yaml`")
        );
    }
}
