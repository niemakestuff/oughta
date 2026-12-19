use crate::helpers::drift_behaviors::*;

#[test]
fn broken_reason_for_a_missing_rig_folder() {
    let dir = locked_project();
    let p = dir.path();
    std::fs::remove_dir_all(p.join(".oughta/rigs/one")).unwrap();
    let line = status_line(p, &[], "one");
    assert!(line.starts_with("! BROKEN"), "{line}");
    assert!(
        line.ends_with("  it's locked, but its rig folder .oughta/rigs/one/ is missing"),
        "{line}"
    );
}
