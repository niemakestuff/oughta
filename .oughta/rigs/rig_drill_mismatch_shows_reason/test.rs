use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{lock, unlocked};

#[test]
fn rig_drill_mismatch_shows_reason() {
    let dir = unlocked(
        "always",
        &drill_rig(
            "    return judge(param)",
            "[(3, Verdict.Pass), (42, Verdict.Pass), (5, Verdict.Fail)]",
        ),
    );
    let p = dir.path();
    let (_, out) = drill(p, &["--drift", "MISSING"]);
    assert!(
        out.contains("case 2: expected Pass, got Fail (42 is over 10)"),
        "{out}"
    );
    assert!(out.contains("case 3: expected Fail, got Pass\n"), "{out}");
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(
        out.contains("drill case 2 expected Pass, got Fail (42 is over 10)"),
        "{out}"
    );
    // A case that expects a text shows it after the expected kind.
    let dir = unlocked(
        "always",
        &drill_rig(
            "    return judge(param)",
            "[(3, Verdict.Pass), (42, Verdict.Fail(\"is under\")), (5, Verdict.Fail(\"over\"))]",
        ),
    );
    let p = dir.path();
    let (_, out) = drill(p, &["--drift", "MISSING"]);
    assert!(
        out.contains("case 2: expected Fail containing \"is under\", got Fail (42 is over 10)"),
        "{out}"
    );
    assert!(
        out.contains(
            "case 3: expected Fail containing \"over\", got Pass
"
        ),
        "{out}"
    );
    let (code, out) = lock(p, &["x"]);
    assert_eq!(code, 1);
    assert!(
        out.contains(
            "drill case 2 expected Fail containing \"is under\", got Fail (42 is over 10)"
        ),
        "{out}"
    );
}
