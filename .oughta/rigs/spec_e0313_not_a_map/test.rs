use crate::helpers::spec_behaviors::*;

#[test]
fn spec_e0313_not_a_map() {
    for text in ["- intent: x\n", "hello\n", "5\n", "true\n", "~\n", "null\n"] {
        let err = file_error(text);
        assert_eq!(
            err, "E0313: oughts/a.yaml: a spec file must hold a map of fields and child oughts",
            "{text:?}"
        );
    }
}
