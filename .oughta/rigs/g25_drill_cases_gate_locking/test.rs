use crate::common;
use crate::helpers::drill::*;
use common::{lock, read, write};

#[test]
fn g25_drill_cases_gate_locking() {
    let dir = project_with(&drill_rig(
        "[(3, Verdict.Pass), (42, Verdict.Pass), (5, Verdict.Fail)]",
    ));
    let p = dir.path();
    let (code, out) = drill(p, &["--drift", "MISSING"]);
    assert_eq!(code, 1);
    assert!(
        out.contains("DRILL FAIL") && out.contains("case 2: expected Pass, got Fail"),
        "{out}"
    );
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(
        out.contains("✗ not locked: x — drill case 2 expected Pass, got Fail"),
        "{out}"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("x:"));
    // A case of the right kind whose reason lacks the text it expects is refused too.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail(\"is under 10\"))]"),
    );
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(
        out.contains(
            "✗ not locked: x — drill case 2 expected Fail containing \"is under 10\", got Fail (42 is over 10)"
        ),
        "{out}"
    );
    assert!(!read(p, ".oughta/oughta.lock").contains("x:"));
    // Fixed cases: locked. A drill probe that errors is refused too.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail(\"is over 10\"))]"),
    );
    assert_eq!(lock(p, &["x"]).0, 0);
    let erroring = drill_rig("[(3, Verdict.Pass), (42, Verdict.Fail)]")
        .replace("return judge(param)", "fail(\"broken logic\")");
    write(p, ".oughta/rigs/x/rig.star", &erroring);
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(out.contains("broken logic"), "{out}");
}
