use crate::common;
use crate::helpers::lock_format::*;
use common::{PASSING_RIG, drift_of, lock, write};

#[test]
fn rig_hash_composition() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\none:\n  intent: One.\n  checked: always\ntwo:\n  intent: Two.\n  checked: always\nthree:\n  intent: Three.\n  checked: always\nfour:\n  intent: Four.\n  checked: always\n",
    );
    write(p, ".oughta/shared/b.star", "B = 1\n");
    write(p, ".oughta/shared/a/x.star", "X = 1\n");
    // one loads two and three; two loads three. four is loaded by nobody.
    write(
        p,
        ".oughta/rigs/one/rig.star",
        &format!("load(\"rig:two\", \"TWO\")\nload(\"rig:three\", \"THREE\")\n{PASSING_RIG}"),
    );
    write(p, ".oughta/rigs/one/lib/helper.star", "H = 1\n");
    write(p, ".oughta/rigs/one/sample.txt", "data\n");
    write(
        p,
        ".oughta/rigs/two/rig.star",
        &format!("load(\"rig:three\", \"THREE\")\nTWO = THREE + 1\n{PASSING_RIG}"),
    );
    write(
        p,
        ".oughta/rigs/three/rig.star",
        &format!("THREE = 3\n{PASSING_RIG}"),
    );
    write(p, ".oughta/rigs/four/rig.star", PASSING_RIG);
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    // shared/, then the rig folder, then each loaded rig once, in name order.
    for (name, groups) in [
        ("one", &["shared", "rigs/one", "rigs/three", "rigs/two"][..]),
        ("two", &["shared", "rigs/two", "rigs/three"][..]),
        ("three", &["shared", "rigs/three"][..]),
        ("four", &["shared", "rigs/four"][..]),
    ] {
        assert_eq!(
            locked(p, name, "rig_hash"),
            expected_rig_hash(p, groups),
            "{name}"
        );
    }
    // A change to an indirectly loaded rig reaches the loader; an unrelated rig is untouched.
    write(p, ".oughta/rigs/three/notes.txt", "x\n");
    assert_eq!(drift_of(p, "one"), "MODIFIED");
    assert_eq!(drift_of(p, "two"), "MODIFIED");
    assert_eq!(drift_of(p, "four"), "OK");
}
