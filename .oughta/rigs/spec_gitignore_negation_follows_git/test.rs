use crate::common;
use common::{PASSING_RIG, drift_of, lock, write};

#[test]
fn spec_gitignore_negation_follows_git() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\nx:\n  intent: X.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/x/rig.star", PASSING_RIG);
    write(
        p,
        ".gitignore",
        ".oughta/rigs/x/*.tmp\n.oughta/rigs/x/scratch/\n",
    );
    write(
        p,
        ".oughta/rigs/x/.gitignore",
        "!keep.tmp\n!scratch/kept.txt\n",
    );
    write(p, ".oughta/rigs/x/keep.tmp", "1\n");
    assert_eq!(lock(p, &[]).0, 0);
    // Re-included by the deeper .gitignore: counts.
    write(p, ".oughta/rigs/x/keep.tmp", "2\n");
    assert_eq!(drift_of(p, "x"), "MODIFIED");
    write(p, ".oughta/rigs/x/keep.tmp", "1\n");
    assert_eq!(drift_of(p, "x"), "OK");
    // Still ignored by the root .gitignore.
    write(p, ".oughta/rigs/x/other.tmp", "x\n");
    assert_eq!(drift_of(p, "x"), "OK");
    // Inside an ignored directory: no pattern brings it back.
    write(p, ".oughta/rigs/x/scratch/kept.txt", "x\n");
    assert_eq!(drift_of(p, "x"), "OK");
}
