use crate::common;
use crate::helpers::drift::*;
use common::{drift_of, lock, write};

#[test]
fn broken_without_rig_star_or_folder() {
    let dir = locked_project();
    let p = dir.path();
    std::fs::remove_file(p.join(".oughta/rigs/one/rig.star")).unwrap();
    assert_eq!(drift_of(p, "one"), "BROKEN");
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 1);
    assert!(out.contains("not locked: one — BROKEN"), "{out}");
    std::fs::remove_dir_all(p.join(".oughta/rigs/one")).unwrap();
    assert_eq!(drift_of(p, "one"), "BROKEN", "locked, rig folder gone");
    write(p, ".oughta/rigs/two/.gitignore", "rig.star\n");
    assert_eq!(drift_of(p, "two"), "BROKEN", "rig.star ignored");
}
