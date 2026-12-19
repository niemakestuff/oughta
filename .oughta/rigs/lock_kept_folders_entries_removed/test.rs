use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{lock, read, status_json};

#[test]
fn lock_kept_folders_entries_removed() {
    let dir = locked(&[("keep", "Keep."), ("old", "Old.")]);
    let p = dir.path();
    write_top(p, &[("keep", "Keep."), ("new", "Old.")]);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("! kept orphan rig folder .oughta/rigs/old/: did you rename old to new? rename the rig folder\n"),
        "{out}"
    );
    assert!(
        out.ends_with(
            "Requirement changes to relay to the human, in plain words:\n  Removed:\n    old\n"
        ),
        "{out}"
    );
    assert!(p.join(".oughta/rigs/old/rig.star").is_file());
    assert!(!read(p, ".oughta/oughta.lock").contains("old"));
    let s = status_json(p);
    assert_eq!(s["<orphans>"], serde_json::json!(["old"]));
}
