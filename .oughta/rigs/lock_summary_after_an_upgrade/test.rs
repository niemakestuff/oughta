use crate::common;
use crate::helpers::spec_behaviors::*;
use common::{oughta, write};

#[test]
fn lock_summary_after_an_upgrade() {
    let dir = project_with(&["one", "two"]);
    let p = dir.path();
    write(
        p,
        ".oughta/oughta.lock",
        "version: 1\noughts:\n  one:\n    when_hash: x\n",
    );
    let out = oughta(p).arg("lock").output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert!(
        stdout.contains("✓ locked: one\n✓ locked: two\n"),
        "{stdout}"
    );
    assert!(
        stdout.ends_with(
            "\n\nNo requirement changes to relay: every ought was locked anew after the upgrade (`oughta help upgrade`).\n"
        ),
        "{stdout}"
    );
    assert!(!stdout.contains("Added"), "{stdout}");
    // Once locked under the current format, a lock lists added oughts again.
    write(
        p,
        "oughts/top.yaml",
        "intent: x\none:\n  intent: The one thing.\n  checked: always\ntwo:\n  intent: The two thing.\n  checked: always\nthree:\n  intent: The three thing.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/three/rig.star", common::PASSING_RIG);
    let out = oughta(p).arg("lock").output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.ends_with("  Added:\n    three: The three thing. (checked: always)\n"),
        "{stdout}"
    );
}
