use crate::common;
use crate::helpers::drift_behaviors::*;
use common::{PASSING_RIG, lock, write};

#[test]
fn lock_summary_entry_format() {
    let dir = common::project();
    let p = dir.path();
    let spec = "intent: Top.\none:\n  intent: >\n    First\n      thing.\n  when: always\ntwo:\n  intent: Second thing.\n  when: always\nthree:\n  intent: Third.\n  when: always\n";
    write(p, "oughts/top.yaml", spec);
    for n in ["one", "two", "three"] {
        write(p, &format!(".oughta/rigs/{n}/rig.star"), PASSING_RIG);
    }
    write(p, ".oughta/rigs/four/rig.star", CUE_RIG);
    let (code, out) = lock(p, &["one", "two", "three"]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("  Added:\n    one: First thing. (when: always)\n    two: Second thing. (when: always)\n    three: Third. (when: always)\n"),
        "{out}"
    );
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing, changed.\n  when: always\ntwo:\n  intent: Second thing.\n  when: always\n  wip: true\nfour:\n  intent: Fourth.\n  when: >\n    every\n    hour\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.ends_with(
            "Requirement changes to relay to the human, in plain words:\n  Added:\n    four: Fourth. (when: every hour)\n  Changed:\n    one: First thing, changed. (when: always)\n  Deactivated (marked WIP, no longer checked):\n    two: Second thing. (when: always)\n  Removed:\n    three\nIntent or when changed, rig unchanged: one\n"
        ),
        "{out}"
    );
}
