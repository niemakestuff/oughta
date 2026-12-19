use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{drift_of, status_text, unlocked, write};

#[test]
fn rig_load_loop_names_file() {
    let dir = unlocked(
        "always",
        &format!(
            "load(\"lib/a.star\", \"A\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        ),
    );
    let p = dir.path();
    write(
        p,
        ".oughta/rigs/x/lib/a.star",
        "load(\"lib/b.star\", \"B\")\nA = 1\n",
    );
    write(
        p,
        ".oughta/rigs/x/lib/b.star",
        "load(\"lib/a.star\", \"A\")\nB = 1\n",
    );
    let text = status_text(p);
    assert_eq!(drift_of(p, "x"), "BROKEN", "{text}");
    assert!(
        text.contains("load loop: `lib/a.star` is already being loaded"),
        "{text}"
    );
    // A rig loading itself by name.
    assert_broken(
        "always",
        &format!(
            "load(\"rig:x\", \"H\")\nH = 1\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        ),
        "load loop: `rig:x` is already being loaded",
    );
}
