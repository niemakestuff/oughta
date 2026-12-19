use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{drift_of, status_text};

#[test]
fn rig_missing_load_is_broken() {
    assert_broken(
        "always",
        &format!(
            "load(\"lib/none.star\", \"H\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        ),
        ".oughta/rigs/x/lib/none.star doesn't exist",
    );
    // A concrete ought whose rig isn't written yet.
    let dir = pair(
        "load(\"rig:meta\", \"probe\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
        PASS_PROBE,
    );
    let p = dir.path();
    std::fs::remove_dir_all(p.join(".oughta/rigs/meta")).unwrap();
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{text}");
    assert!(
        text.contains(".oughta/rigs/meta/rig.star doesn't exist"),
        "{text}"
    );
}
