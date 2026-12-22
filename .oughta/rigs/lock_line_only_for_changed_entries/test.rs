use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, lock, write};

#[test]
fn lock_line_only_for_changed_entries() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("{PASSING_RIG}# edited\n"),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("✓ locked: one\n\n"), "{out}");
    assert!(!out.contains("locked: two"), "{out}");
    // A new entry gets its line too.
    write(
        p,
        "oughts/top.yaml",
        &format!("{SPEC}three:\n  intent: Third thing.\n  checked: always\n"),
    );
    write(p, ".oughta/rigs/three/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.starts_with("✓ locked: three\n\n"), "{out}");
    assert!(!out.contains("locked: one"), "{out}");
}
