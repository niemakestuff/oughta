use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::{lock, oughta, write};
use serde_json::Value;

#[test]
fn unread_ought_makes_parents_unknown() {
    let pass = probe_rig("", "    return Verdict.Pass");
    let fail = probe_rig("", "    return Verdict.Fail(\"no\")");
    let dir = locked(&[("a", "always", &pass), ("b", "always", &pass)]);
    let p = dir.path();
    oughta(p).args(["run", "a"]).assert().success();
    // b is OK but never read: t is UNKNOWN, never PASS.
    let s = common::status_json(p);
    assert_eq!(
        (&s["b"]["drift"], &s["b"]["verdict"]),
        (&"OK".into(), &Value::Null)
    );
    assert_eq!(s["t"]["verdict"], "UNKNOWN");
    let human = oughta(p).arg("status").output().unwrap();
    let text = String::from_utf8_lossy(&human.stdout);
    assert!(
        text.lines().next().unwrap().starts_with("? UNKNOWN  t"),
        "{text}"
    );
    // A worse sibling still wins.
    write(p, ".oughta/rigs/a/rig.star", &fail);
    lock(p, &[]);
    oughta(p).args(["run", "a"]).assert().code(1);
    assert_eq!(common::status_json(p)["t"]["verdict"], "FAIL");
    // Once every one is read and passes, t passes.
    write(p, ".oughta/rigs/a/rig.star", &pass);
    lock(p, &[]);
    oughta(p).arg("run").assert().success();
    assert_eq!(common::status_json(p)["t"]["verdict"], "PASS");
}
