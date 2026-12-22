use crate::common;
use common::{PASSING_RIG, lock, read, write};

#[test]
fn lock_locks_what_it_can() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\nbroken:\n  intent: B.\n  checked: always\ngood:\n  intent: G.\n  checked: always\nnorig:\n  intent: N.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/good/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/broken/rig.star", "def main(:\n");
    for targets in [&[][..], &["broken", "good", "norig"][..]] {
        let (code, out) = lock(p, targets);
        assert_eq!(code, 1, "{out}");
        assert!(out.contains("✗ not locked: broken — BROKEN"), "{out}");
        assert!(
            out.contains("✗ not locked: norig — no rig yet: build .oughta/rigs/norig/rig.star"),
            "{out}"
        );
        let lock_text = read(p, ".oughta/oughta.lock");
        assert!(lock_text.contains("good:"), "{lock_text}");
        assert!(
            !lock_text.contains("broken:") && !lock_text.contains("norig:"),
            "{lock_text}"
        );
    }
    let (code, out) = lock(p, &["good"]);
    assert_eq!(code, 0, "{out}");
}
