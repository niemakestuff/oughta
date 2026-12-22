use crate::common;
use crate::helpers::spec_behaviors::*;
use common::{PASSING_RIG, drift_of, lock, write};

#[test]
fn spec_rig_hash_file_encoding() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\nenc:\n  intent: E.\n  checked: always\n",
    );
    write(
        p,
        ".oughta/rigs/enc/rig.star",
        &PASSING_RIG.replace('\n', "\r\n"),
    );
    write(p, ".oughta/rigs/enc/B.txt", "lone\rcarriage return\r\n");
    write(p, ".oughta/rigs/enc/a.txt", "a\n");
    write(p, ".oughta/rigs/enc/a_/z.txt", "z\r\n\r\n");
    write(p, ".oughta/shared/Z.star", "Z = 1\r\n");
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(
        locked(p, "enc", "rig_hash"),
        encoded_hash(p, &["shared", "rigs/enc"])
    );
    // A lone CR is content: turning it into LF changes the hash.
    write(p, ".oughta/rigs/enc/B.txt", "lone\ncarriage return\r\n");
    assert_eq!(drift_of(p, "enc"), "MODIFIED");
}
