use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{status_text, unlocked, write};

#[test]
fn rig_errors_located_by_file_and_line() {
    // In rig.star: the repeated method is on line 5.
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_probe(probe)\n"
        ),
        ".oughta/rigs/x/rig.star:5: ",
    );
    // In a loaded file: its path from the project root, with forward slashes on every platform.
    let dir = unlocked(
        "always",
        &format!(
            "load(\"lib/h.star\", \"h\")\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
        ),
    );
    write(
        dir.path(),
        ".oughta/rigs/x/lib/h.star",
        "def h() -> int:\n    return \"text\"\n",
    );
    let text = status_text(dir.path());
    assert!(text.contains(".oughta/rigs/x/lib/h.star:2: "), "{text}");
    // An error raised while main() runs starts with `main(): `.
    assert_broken(
        "always",
        &format!("{PASS_PROBE}\ndef main() -> Rig:\n    fail(\"no rig today\")\n"),
        "main(): ",
    );
}
