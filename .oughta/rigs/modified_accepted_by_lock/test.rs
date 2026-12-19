use crate::common;
use crate::helpers::drift_states::*;
use common::{PASSING_RIG, drift_of, lock, write};

#[test]
fn modified_accepted_by_lock() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# reviewed\n"),
    );
    assert_eq!(drift_of(p, "one"), "MODIFIED");
    assert!(line_of(&status_text(p), "one").contains("rig changed since lock"));
    let (code, out) = lock(p, &["one"]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("Rig changed, intent unchanged: one"), "{out}");
    assert_eq!(drift_of(p, "one"), "OK");
}
