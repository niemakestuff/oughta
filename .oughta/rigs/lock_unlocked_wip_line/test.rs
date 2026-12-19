use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{lock, write};

#[test]
fn lock_unlocked_wip_line() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &spec_with("First thing.", "First thing.\n  wip: true"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("- unlocked: one (WIP)\n\n"), "{out}");
    let (_, out) = lock(p, &[]);
    assert!(
        out.starts_with("Nothing to lock: the lock already matches."),
        "{out}"
    );
}
