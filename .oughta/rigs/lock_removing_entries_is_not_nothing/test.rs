use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{lock, read};

#[test]
fn lock_removing_entries_is_not_nothing() {
    let dir = locked(&[("keep", "Keep."), ("gone", "Gone.")]);
    let p = dir.path();
    write_top(p, &[("keep", "Keep.")]);
    std::fs::remove_dir_all(p.join(".oughta/rigs/gone")).unwrap();
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        out,
        "Requirement changes to relay to the human, in plain words:\n  Removed:\n    gone\n"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("gone"));
    // Then there's nothing left to do.
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        out,
        "Nothing to lock: the lock already matches.\n\nNo requirement changes.\n"
    );
}
