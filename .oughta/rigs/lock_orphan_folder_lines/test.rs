use crate::common;
use common::{lock, write};

#[test]
fn lock_orphan_folder_lines() {
    let dir = crate::helpers::drift_behaviors::locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  checked: always\n",
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(
        out.contains("- removed orphan rig folder .oughta/rigs/two/\n"),
        "{out}"
    );

    let dir = crate::helpers::drift_behaviors::locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &format!(
            "{}drei:\n  intent: Third.\n  checked: always\n",
            crate::helpers::drift_behaviors::SPEC.replace("two:", "deux:")
        ),
    );
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1, "{out}");
    assert!(
        out.contains("! kept orphan rig folder .oughta/rigs/two/: did you rename two to deux or drei? rename the rig folder\n"),
        "{out}"
    );
    assert!(p.join(".oughta/rigs/two/rig.star").exists());
}

#[test]
fn forgotten_rig_folder_rename_keeps_history() {
    let dir = crate::helpers::drift::locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        &crate::helpers::drift::SPEC.replace("two:", "deux:"),
    );
    write(p, ".oughta/rigs/two/state/history.jsonl", "{}\n");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 1);
    assert!(
        out.contains("did you rename two to deux? rename the rig folder"),
        "{out}"
    );
    assert!(p.join(".oughta/rigs/two/state/history.jsonl").exists());
}
