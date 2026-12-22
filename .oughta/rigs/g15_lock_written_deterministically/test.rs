use crate::common;
use crate::helpers::drift::*;
use common::{lock, read, write};

#[test]
fn g15_lock_written_deterministically() {
    let dir = locked_project();
    let p = dir.path();
    let before = read(p, ".oughta/oughta.lock");
    assert!(before.find("  one:").unwrap() < before.find("  two:").unwrap());
    // Moving oughts around in the spec, or to another file, never rewrites the lock.
    write(
        p,
        "oughts/top.yaml",
        "intent: top\ntwo:\n  intent: Second thing.\n  checked: always\n",
    );
    write(
        p,
        "oughts/other/one.yaml",
        "intent: First thing.\nchecked: always\n",
    );
    lock(p, &[]);
    assert_eq!(read(p, ".oughta/oughta.lock"), before);
    for line in before.lines().skip(2) {
        assert_eq!(
            line.matches(':').count(),
            if line.contains("sha256") { 2 } else { 1 },
            "{line}"
        );
    }
}
