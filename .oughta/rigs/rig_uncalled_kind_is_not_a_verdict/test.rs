use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_uncalled_kind_is_not_a_verdict() {
    // Seen by the typechecker: BROKEN.
    for kind in ["Fail", "Unknown"] {
        assert_broken(
            "always",
            &probe_rig("", &format!("    return Verdict.{kind}")),
            "BROKEN",
        );
    }
    assert_broken(
        "always",
        &probe_rig("", "    return Verdict.Fail(Verdict.Unknown.reason)"),
        "BROKEN",
    );
    assert_broken(
        "always",
        &probe_rig(
            "",
            "    if Verdict.Fail.kind == Verdict.Fail:\n        return Verdict.Pass\n    return Verdict.Pass",
        ),
        "BROKEN",
    );
    // Not seen: no .kind or .reason either.
    for read in [
        "any_of(Verdict.Unknown).kind",
        "any_of(Verdict.Fail).reason",
    ] {
        let dir = setup(
            "always",
            &probe_rig(
                "",
                &format!("    v = {read}\n    return Verdict.Fail(\"read %s\" % v)"),
            ),
        );
        assert_eq!(verdict(dir.path(), &[]).0, "ERROR", "{read}");
    }
    // Not seen: ERROR, saying what to return.
    for kind in ["Fail", "Unknown"] {
        assert_error(
            &probe_rig("", &format!("    return any_of(Verdict.{kind})")),
            &format!(
                "returned the kind Verdict.{kind} instead of a verdict: return Verdict.{kind}(\"reason\")"
            ),
        );
    }
}
