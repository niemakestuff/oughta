use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0307_wip() {
    for value in [
        "yes", "no", "on", "off", "1", "0", ".inf", ".nan", "'true'", "", "[true]",
    ] {
        let err = file_error(&format!("intent: x\nchecked: always\nwip: {value}\n"));
        assert_eq!(
            err, "E0307: oughts/a.yaml:3: `wip` of `a` must be true or false",
            "{value}"
        );
    }
}
