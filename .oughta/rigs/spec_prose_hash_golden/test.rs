use crate::common;
use crate::helpers::spec_behaviors::*;
use common::{PASSING_RIG, lock, write};

#[test]
fn spec_prose_hash_golden() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: x\none:\n  intent: >\n    Café   au\n    lait.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    assert_eq!(locked(p, "one", "checked_hash"), ALWAYS_HASH);
    assert_eq!(
        locked(p, "one", "intent_hash"),
        sha256("Café au lait.".as_bytes())
    );
}
