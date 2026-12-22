use crate::common;
use crate::helpers::drill::*;
use common::{lock, oughta, write};

#[test]
fn g24_misuse_never_breaks_the_tool() {
    let dir = project_with(&drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]"));
    let p = dir.path();
    assert_eq!(lock(p, &["x"]).0, 0);
    // No override flags exist.
    for args in [
        ["lock", "--force"],
        ["run", "--lenient"],
        ["drill", "--no-verify"],
    ] {
        let out = oughta(p).args(args).output().unwrap();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
    }
    // Hand-editing a rig: visible drift that fails every run.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]").replace("10", "100"),
    );
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&out.stdout).contains("MODIFIED"));
    // Setting a failing ought aside is visible: wip is announced as deactivated.
    write(
        p,
        "oughts/t.yaml",
        &SPEC.replace("checked: always", "checked: always\n  wip: true"),
    );
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(1), "still locked WIP counts");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0);
    assert!(out.contains("Deactivated"), "{out}");
    // Hand-edited garbage in the spec or lock is a parse error naming the file, never a crash.
    write(
        p,
        ".oughta/oughta.lock",
        "format_version: 2\noughts:\n  x: [1, 2]\n",
    );
    let out = oughta(p).arg("run").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    write(p, ".oughta/oughta.lock", "format_version: 2\noughts: {}\n");
    write(p, "oughts/t.yaml", "intent: t\nx: [1\n");
    let out = oughta(p).arg("status").output().unwrap();
    assert_eq!(out.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&out.stderr).contains("oughts/t.yaml"));
    // A freshly cloned project (no state) only lacks previous verdicts.
    write(p, "oughts/t.yaml", SPEC);
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]"),
    );
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).arg("run").assert().success();
    std::fs::remove_dir_all(p.join(".oughta/rigs/x/state")).unwrap();
    oughta(p).arg("run").assert().success();
}
