use crate::helpers::rig_behaviors::*;

#[test]
fn rig_blank_reason_is_error() {
    for (call, why) in [
        (
            "Verdict.Fail(\"   \")",
            "Verdict.Fail needs a non-empty reason, so agents learn why",
        ),
        (
            "Verdict.Unknown(\"\")",
            "Verdict.Unknown needs a non-empty reason, so agents learn why",
        ),
        (
            "Verdict.Fail(any_of(1))",
            "Verdict.Fail takes a reason string",
        ),
        (
            "Verdict.Unknown(\"  \t\")",
            "Verdict.Unknown needs a non-empty reason, so agents learn why",
        ),
        (
            "Verdict.Unknown(any_of(1))",
            "Verdict.Unknown takes a reason string",
        ),
    ] {
        assert_error(&probe_rig("", &format!("    return {call}")), why);
    }
}
