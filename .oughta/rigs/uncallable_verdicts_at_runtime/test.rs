use crate::helpers::rig_runtime::*;

#[test]
fn uncallable_verdicts_at_runtime() {
    for (call, why) in [
        (
            "any_of(Verdict.Pass)(\"why\")",
            "Verdict.Pass can't be called: return Verdict.Pass",
        ),
        (
            "any_of(Verdict.Error)(\"why\")",
            "Verdict.Error can't be called",
        ),
        (
            "any_of(Verdict.Fail(\"one\"))(\"two\")",
            "Verdict.Fail can't be called",
        ),
    ] {
        assert_error(&probe_rig("", &format!("    return {call}")), why);
    }
}
