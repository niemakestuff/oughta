use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, write};

#[test]
fn e0204_modified_message() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let text = run_text(p);
    assert!(
        text.contains("E0204: one is MODIFIED: its rig changed since it was locked. Review the change, then run: oughta lock one"),
        "{text}"
    );
}
