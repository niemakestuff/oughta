use crate::common;
use crate::helpers::run_behaviors::*;
use common::{PASSING_RIG, lock, write};
use std::time::Duration;

#[test]
fn status_of_a_target_loads_only_its_rigs() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/s.yaml",
        "intent: Two statements.\n\nquick:\n  intent: Quick holds.\n  checked: always\n\nslow:\n  intent: Slow holds.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/quick/rig.star", PASSING_RIG);
    let (code, text) = lock(p, &[]);
    assert_eq!(code, 1, "only quick is locked: {text}");
    // Loading this rig runs until the 5-second limit.
    write(
        p,
        ".oughta/rigs/slow/rig.star",
        "def main() -> Rig:\n    n = 0\n    for _ in range(100000):\n        for _ in range(100000):\n            n += 1\n    return Rig()\n",
    );
    let all = timed(p, &["status"], 0);
    assert!(
        all >= Duration::from_secs(4),
        "loading slow took only {all:?}"
    );
    let took = timed(p, &["status", "quick"], 0);
    assert!(took < Duration::from_secs(4), "status quick took {took:?}");
}
