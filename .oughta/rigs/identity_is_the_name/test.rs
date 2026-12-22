use crate::common;
use common::{PASSING_RIG, lock, oughta, read, status_json, write};

#[test]
fn identity_is_the_name() {
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\none:\n  intent: First thing.\n  checked: always\nkeep:\n  intent: Kept.\n  checked: always\n",
    );
    write(p, ".oughta/rigs/one/rig.star", PASSING_RIG);
    write(p, ".oughta/rigs/keep/rig.star", PASSING_RIG);
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).arg("run").assert().success();
    let lock_before = read(p, ".oughta/oughta.lock");
    let history = ".oughta/rigs/one/state/history.jsonl";
    assert_eq!(read(p, history).lines().count(), 1);
    // Move `one` into another directory, as a file ought under a new parent.
    write(
        p,
        "oughts/top.yaml",
        "intent: Top.\nkeep:\n  intent: Kept.\n  checked: always\n",
    );
    write(
        p,
        "oughts/elsewhere/group.yaml",
        "intent: Group.\none:\n  intent: >\n    First\n    thing.\n  checked: always\n",
    );
    let s = status_json(p);
    assert_eq!(s["one"]["parent"], "group");
    assert_eq!(s["one"]["drift"], "OK");
    assert_eq!(s["one"]["verdict"], "PASS", "its last reading still counts");
    let (code, out) = lock(p, &[]);
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("No requirement changes"), "{out}");
    assert_eq!(read(p, ".oughta/oughta.lock"), lock_before);
    oughta(p).arg("run").assert().success();
    assert_eq!(read(p, history).lines().count(), 2, "history continues");
}
