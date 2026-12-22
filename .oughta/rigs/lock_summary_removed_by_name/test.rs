use crate::common;
use crate::helpers::workflow::*;
use common::{lock, write};

#[test]
fn lock_summary_removed_by_name() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: top\none:\n  intent: First thing.\n  checked: always\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains(
            "Requirement changes to relay to the human, in plain words:\n  Removed:\n    two\n"
        ),
        "{out}"
    );
    assert!(
        !out.contains("Second thing"),
        "the old text isn't in the lock: {out}"
    );
}
