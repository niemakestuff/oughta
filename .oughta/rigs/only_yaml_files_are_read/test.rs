use crate::common;
use crate::helpers::spec_tree::*;
use common::{status_json, write};

#[test]
fn only_yaml_files_are_read() {
    let err = rejected(&[("oughts/a.yml", "intent: x\nchecked: always\n")], "E0302");
    assert!(err.contains("rename this file to `.yaml`"), "{err}");
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/README.md", "# notes");
    write(p, "oughts/notes.txt", "intent: [broken");
    write(p, "oughts/drafts/idea.txt", "x");
    write(p, "oughts/a.yaml", "intent: x\nchecked: always\n");
    let s = status_json(p);
    assert!(s.contains_key("a"), "{s:?}");
    assert!(
        !s.contains_key("drafts"),
        "a directory with no .yaml is ignored"
    );
    // An empty or missing oughts/ is a valid, empty spec.
    let dir = common::project();
    let p = dir.path();
    assert_eq!(status_json(p).len(), 1);
    std::fs::remove_dir(p.join("oughts")).unwrap();
    assert_eq!(status_json(p).len(), 1);
}
