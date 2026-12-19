use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{lock, unlocked, write};

#[test]
fn rig_drill_error_stops_the_drill() {
    let dir = unlocked(
        "always",
        &drill_rig(
            "    print(\"case %d\" % param)\n    if param == 3:\n        fail(\"broken logic\")\n    return judge(param)",
            "[(3, Verdict.Pass), (42, Verdict.Fail)]",
        ),
    );
    let p = dir.path();
    let (_, out) = drill(p, &["--drift", "MISSING"]);
    assert!(
        out.contains("ERROR") && out.contains("broken logic"),
        "{out}"
    );
    assert!(!out.contains("DRILL"), "{out}");
    assert!(out.contains("case 3") && !out.contains("case 42"), "{out}");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(out.contains("its drill probe couldn't run: "), "{out}");
    assert!(out.contains("broken logic"), "{out}");
    // Out of time: drill timeout.
    write(
        p,
        ".oughta/rigs/x/rig.star",
        &drill_rig(
            "    n = 0\n    for i in range(1000000000):\n        n += i\n    return judge(param)",
            "[(3, Verdict.Pass), (42, Verdict.Fail)]",
        ),
    );
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(
        out.contains("its drill probe couldn't run: drill timeout"),
        "{out}"
    );
}
