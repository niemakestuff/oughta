use crate::common;
use crate::helpers::rig_behaviors::*;
use common::unlocked;

#[test]
fn rig_drill_case_expected_kinds() {
    let body = "    return judge(param)";
    for (cases, why) in [
        (
            "[(3, Verdict.Pass), (42, Verdict.Error)]",
            "drill case 2: expected must be Verdict.Pass, Verdict.Fail or Verdict.Unknown, not `Verdict.Error`",
        ),
        (
            "[(3, Verdict.Pass), (42, Verdict.Fail(\"x\"))]",
            "drill case 2: expected must be Verdict.Pass",
        ),
        (
            "((3, Verdict.Pass), (42, Verdict.Fail))",
            "set_drill_probe cases must be a list of (input, expected) pairs",
        ),
        (
            "[(3, Verdict.Pass), (42, Verdict.Fail, 1)]",
            "drill case 2 must be an (input, expected) pair",
        ),
    ] {
        assert_broken("always", &drill_rig(body, cases), why);
    }
    // Unknown is a kind a case can expect.
    let rig = drill_rig(
        "    if param < 0:\n        return Verdict.Unknown(\"no reading\")\n    return judge(param)",
        "[(3, Verdict.Pass), (42, Verdict.Fail), (-1, Verdict.Unknown)]",
    );
    let dir = unlocked("always", &rig);
    let (_, out) = drill(dir.path(), &["--drift", "MISSING"]);
    assert!(out.contains("DRILL PASS"), "{out}");
}
