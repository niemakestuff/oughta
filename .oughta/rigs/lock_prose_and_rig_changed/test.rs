use crate::common;
use crate::helpers::hashing_and_lock_reports::*;
use common::{PASSING_RIG, lock, write};

#[test]
fn lock_prose_and_rig_changed() {
    let dir = locked(&[
        ("both", "Both."),
        ("rig_only", "Rig."),
        ("prose_only", "Prose."),
    ]);
    let p = dir.path();
    write_top(
        p,
        &[
            ("both", "Both, edited."),
            ("rig_only", "Rig."),
            ("prose_only", "Prose, edited."),
        ],
    );
    for name in ["both", "rig_only"] {
        write(
            p,
            &format!(".oughta/rigs/{name}/rig.star"),
            &format!("{PASSING_RIG}# edited\n"),
        );
    }
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    let summary = out.split_once("\n\n").unwrap().1;
    assert_eq!(
        summary,
        "Requirement changes to relay to the human, in plain words:\n  Changed:\n    both: Both, edited. (when: always)\n    prose_only: Prose, edited. (when: always)\nRig changed, intent unchanged: rig_only. Check that each rig still checks its whole intent.\nIntent or when changed, rig unchanged: prose_only\n"
    );
}
