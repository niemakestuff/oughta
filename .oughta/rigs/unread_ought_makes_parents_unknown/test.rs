use crate::common;
use crate::helpers::design_and_mechanisms::*;
use common::{lock, oughta, write};
use serde_json::Value;

#[test]
fn unread_ought_makes_parents_unknown() {
    let pass = probe_rig("", "    return Verdict.Pass");
    let fail = probe_rig("", "    return Verdict.Fail(\"no\")");
    let error = probe_rig("", "    fail(\"boom\")");
    // Two levels above the concrete oughts: t > g > {a, b}.
    let dir = common::project();
    let p = dir.path();
    write(
        p,
        "oughts/t.yaml",
        "intent: t\ng:\n  intent: g.\n  a:\n    intent: a.\n    checked: always\n  b:\n    intent: b.\n    checked: always\n",
    );
    write(p, ".oughta/rigs/a/rig.star", &pass);
    write(p, ".oughta/rigs/b/rig.star", &pass);
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).args(["run", "a"]).assert().success();
    // b is OK but never read: g and t above it are UNKNOWN, never PASS.
    let s = common::status_json(p);
    assert_eq!(
        (&s["b"]["drift"], &s["b"]["verdict"]),
        (&"OK".into(), &Value::Null)
    );
    assert_eq!(
        (&s["t"]["verdict"], &s["g"]["verdict"]),
        (&"UNKNOWN".into(), &"UNKNOWN".into())
    );
    let human = oughta(p).arg("status").output().unwrap();
    let text = String::from_utf8_lossy(&human.stdout);
    assert!(
        text.lines().next().unwrap().starts_with("? UNKNOWN  t"),
        "{text}"
    );
    // A worse sibling still wins, at every level: FAIL, then ERROR.
    for (rig, worse) in [(&fail, "FAIL"), (&error, "ERROR")] {
        write(p, ".oughta/rigs/a/rig.star", rig);
        assert_eq!(lock(p, &[]).0, 0);
        oughta(p).args(["run", "a"]).assert().code(1);
        let s = common::status_json(p);
        assert_eq!(s["b"]["verdict"], Value::Null, "b is still unread");
        assert_eq!(
            (&s["t"]["verdict"], &s["g"]["verdict"]),
            (&worse.into(), &worse.into())
        );
    }
    // Once every one is read and passes, t and g pass.
    write(p, ".oughta/rigs/a/rig.star", &pass);
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).arg("run").assert().success();
    let s = common::status_json(p);
    assert_eq!(
        (&s["t"]["verdict"], &s["g"]["verdict"]),
        (&"PASS".into(), &"PASS".into())
    );
}
