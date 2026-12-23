use crate::common;
use crate::helpers::drift::*;
use common::{lock, oughta, status_json, write};

#[test]
fn g22_abstract_never_looks_better() {
    let dir = locked_project();
    let p = dir.path();
    write(
        p,
        "oughts/w.yaml",
        "intent: w\nwip: true\nonly:\n  intent: x\n  checked: always\n",
    );
    let s = status_json(p);
    assert_eq!(s["w"]["verdict"], "WIP", "only WIP below");
    // Unread oughts count as UNKNOWN, never PASS.
    assert_eq!(s["top"]["verdict"], "UNKNOWN");
}

#[test]
fn g22_worst_descendant_wins_and_pass_needs_all() {
    // Concrete oughts with fixed verdicts, in pairs under abstract oughts.
    let rig = |body: &str| {
        format!(
            "def probe(ctx: ProbeContext) -> Verdict:\n    {body}\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
        )
    };
    let verdicts = [
        ("p", "return Verdict.Pass"),
        ("f", "return Verdict.Fail(\"no\")"),
        ("u", "return Verdict.Unknown(\"offline\")"),
        ("e", "fail(\"boom\")"),
    ];
    let pairs = [
        ("fail_unknown", "f", "u", "FAIL"),
        ("error_unknown", "e", "u", "ERROR"),
        ("error_fail", "e", "f", "FAIL"),
        ("all_pass", "p", "p", "PASS"),
        ("one_modified", "p", "p", "UNKNOWN"),
        ("wip_locked", "p", "p", "UNKNOWN"),
    ];
    let dir = common::project();
    let p = dir.path();
    for (parent, a, b, _) in pairs {
        write(
            p,
            &format!("oughts/{parent}.yaml"),
            &format!(
                "intent: {parent}\n{parent}_a:\n  intent: A.\n  checked: always\n{parent}_b:\n  intent: B.\n  checked: always\n"
            ),
        );
        for (child, kind) in [("a", a), ("b", b)] {
            let body = verdicts.iter().find(|(k, _)| *k == kind).unwrap().1;
            write(
                p,
                &format!(".oughta/rigs/{parent}_{child}/rig.star"),
                &rig(body),
            );
        }
    }
    assert_eq!(lock(p, &[]).0, 0);
    oughta(p).arg("run").output().unwrap();
    // one_modified_b passed, then its rig changed: its stored PASS no longer counts.
    write(
        p,
        ".oughta/rigs/one_modified_b/rig.star",
        &format!("{}# changed\n", rig("return Verdict.Pass")),
    );
    // wip_locked_b passed, then was marked WIP while still in the lock: it counts as UNKNOWN.
    write(
        p,
        "oughts/wip_locked.yaml",
        "intent: wip_locked
wip_locked_a:
  intent: A.
  checked: always
wip_locked_b:
  intent: B.
  checked: always
  wip: true
",
    );
    let s = status_json(p);
    assert_eq!(s["one_modified_b"]["drift"], "MODIFIED");
    for (parent, _, _, expected) in pairs {
        assert_eq!(s[parent]["verdict"], expected, "{parent}");
    }
    // Once its lock entry is gone, the WIP ought no longer counts.
    assert_eq!(lock(p, &["wip_locked_b"]).0, 0);
    assert_eq!(status_json(p)["wip_locked"]["verdict"], "PASS");
}
