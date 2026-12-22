use crate::common::setup;
use crate::helpers::rig_checks::*;

#[test]
fn verdict_kind_comparison_at_runtime() {
    for op in ["==", "!="] {
        for kind in ["Fail", "Unknown", "Error"] {
            assert_error(
                &probe_rig(
                    "",
                    &format!(
                        "    if any_of(Verdict.Fail(\"x\")) {op} any_of(Verdict.{kind}):\n        return Verdict.Pass\n    return Verdict.Fail(\"compared\")"
                    ),
                ),
                "can't compare a Verdict with a kind using ==: compare its kind instead, as in `v.kind == Verdict.Fail`",
            );
        }
    }
    // Verdict.Pass is a verdict too: a called verdict never equals it, from either side.
    let dir = setup(
        "always",
        &probe_rig(
            "",
            "    f = any_of(Verdict.Fail(\"x\"))\n    p = any_of(Verdict.Pass)\n    return Verdict.Fail(\"%s %s %s %s\" % (f == p, p == f, f != p, p == any_of(Verdict.Pass)))",
        ),
    );
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "False False True True".into())
    );
}
