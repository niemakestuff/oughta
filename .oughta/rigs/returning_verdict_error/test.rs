use crate::helpers::rig_runtime::*;

#[test]
fn returning_verdict_error() {
    assert_error(
        &probe_rig("", "    return any_of(Verdict.Error)"),
        "returned Verdict.Error, which a rig can't return: return Verdict.Fail(\"reason\") or Verdict.Unknown(\"reason\")",
    );
}
