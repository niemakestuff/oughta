use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{drift_of, status_text, unlocked, write};

#[test]
fn rig_ignored_files_not_loaded() {
    let dir = unlocked(
        "always",
        &format!(
            "load(\"lib/local.star\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        ),
    );
    let p = dir.path();
    write(p, ".oughta/rigs/x/lib/local.star", "H = 1\n");
    write(p, ".gitignore", "local.star\n");
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{text}");
    assert!(
        text.contains(
            ".oughta/rigs/x/lib/local.star is matched by a .gitignore, so it's outside the hashed set"
        ),
        "{text}"
    );
}
