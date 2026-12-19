use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{lock, read, write};

#[test]
fn lock_removed_lists_lock_entries() {
    let dir = locked(&[("keep", "Keep."), ("gone", "Gone.")]);
    let p = dir.path();
    write_top(p, &[("keep", "Keep.")]);
    // `gone` keeps its entry but loses its folder; `stray` is a folder with no entry.
    std::fs::remove_dir_all(p.join(".oughta/rigs/gone")).unwrap();
    write(p, ".oughta/rigs/stray/notes.txt", "x\n");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert_eq!(
        out,
        "- removed orphan rig folder .oughta/rigs/stray/\n\nRequirement changes to relay to the human, in plain words:\n  Removed:\n    gone\n"
    );
    assert!(!p.join(".oughta/rigs/stray").exists());
    assert!(!read(p, ".oughta/oughta.lock").contains("gone"));
}
