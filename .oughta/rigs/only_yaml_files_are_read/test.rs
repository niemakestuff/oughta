use crate::helpers::spec_tree::*;

#[test]
fn only_yaml_files_are_read() {
    for file in ["oughts/a.yml", "oughts/a.YAML", "oughts/a.Yml"] {
        let err = rejected(&[(file, "intent: x\nchecked: always\n")], "E0302");
        assert!(err.contains("rename this file to `.yaml`"), "{file}: {err}");
    }
}
