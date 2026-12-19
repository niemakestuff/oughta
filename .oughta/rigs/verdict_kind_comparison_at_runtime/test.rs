use crate::helpers::rig_checks::*;

#[test]
fn verdict_kind_comparison_at_runtime() {
    for op in ["==", "!="] {
        assert_error(
            &probe_rig(
                "",
                &format!(
                    "    if any_of(Verdict.Fail(\"x\")) {op} any_of(Verdict.Fail):\n        return Verdict.Pass\n    return Verdict.Fail(\"compared\")"
                ),
            ),
            "can't compare a Verdict with a kind using ==: compare its kind instead, as in `v.kind == Verdict.Fail`",
        );
    }
}
