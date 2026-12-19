use crate::helpers::spec_behaviors::*;

#[test]
fn spec_lock_e0503_newer() {
    assert_eq!(
        lock_error("version: 2\noughts: {}\n"),
        "E0503: .oughta/oughta.lock has version 2, but this oughta reads versions up to 1. Install a newer oughta"
    );
    assert!(lock_error("version: 7\nfuture_field: x\n").starts_with("E0503: "));
    // Above what 32 bits hold: still newer, not damaged.
    assert_eq!(
        lock_error("version: 4294967296\n"),
        "E0503: .oughta/oughta.lock has version 4294967296, but this oughta reads versions up to 1. Install a newer oughta"
    );
}
