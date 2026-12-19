use crate::common;
use common::{drift_of, status_text, unlocked, write};

#[test]
fn rig_star_missing_or_ignored_wording() {
    let dir = unlocked("always", common::PASSING_RIG);
    let p = dir.path();
    std::fs::remove_file(p.join(".oughta/rigs/x/rig.star")).unwrap();
    write(p, ".oughta/rigs/x/lib.star", "H = 1\n");
    let text = status_text(p);
    assert!(
        text.contains("  .oughta/rigs/x/rig.star is missing\n"),
        "{text}"
    );
    write(p, ".oughta/rigs/x/rig.star", common::PASSING_RIG);
    write(p, ".gitignore", "rig.star\n");
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{text}");
    assert!(
        text.contains(
            "  .oughta/rigs/x/rig.star is matched by a .gitignore, so it can't be hashed\n"
        ),
        "{text}"
    );
}
