use crate::common;
use crate::helpers::spec_behaviors::*;
use common::write;

#[test]
fn spec_root_needs_a_dot_oughta_directory() {
    let dir = common::project();
    let p = dir.path();
    write(p, "oughts/a.yaml", "intent: x\nchecked: always\n");
    write(p, "inner/.oughta", "not a directory\n");
    let out = status_ok(&p.join("inner"));
    assert!(out.contains(" a "), "{out}");
    let lone = tempfile::tempdir().unwrap();
    write(lone.path(), ".oughta", "not a directory\n");
    let (code, _, err) = run(lone.path(), &["status"]);
    assert_eq!(code, 2);
    assert!(err.starts_with("E0101: "), "{err}");
}
