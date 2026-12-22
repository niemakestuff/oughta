use crate::helpers::rig_checks::*;

#[test]
fn drill_case_wording() {
    for (cases, why) in [
        (
            "((1, Verdict.Pass), (2, Verdict.Fail))",
            "drill_probe cases must be a list of (input, expected) pairs",
        ),
        (
            "[(1, Verdict.Pass), (2, Verdict.Fail, 3)]",
            "drill case 2 must be an (input, expected) pair, not `(2, Verdict.Fail, 3)`",
        ),
        (
            "[(1, Verdict.Pass), (2, Verdict.Error)]",
            "drill case 2: expected must be Verdict.Pass, Verdict.Fail, Verdict.Unknown, Verdict.Fail(\"text\") or Verdict.Unknown(\"text\"), not `Verdict.Error`",
        ),
        (
            "[(\"a\", Verdict.Pass), (2, Verdict.Fail)]",
            "drill case 1: input `\"a\"` doesn't match param's type int",
        ),
        (
            "[(1, Verdict.Pass), (2, Verdict.Unknown)]",
            "drill cases need at least one case expecting Verdict.Pass and one expecting Verdict.Fail, so the rig is shown to be able to fail",
        ),
    ] {
        assert_broken("always", &drill_rig(", param: int", "Verdict", cases), why);
    }
}
