use crate::helpers::rig_behaviors::*;

#[test]
fn rig_create_context_for_rig_errors() {
    for (call, why) in [
        (
            "ctx.create_context_for_rig(\"t\")",
            "`t` is not a concrete ought in the spec",
        ),
        (
            "ctx.create_context_for_rig(\"nope\")",
            "`nope` is not a concrete ought in the spec",
        ),
        (
            "ctx.create_context_for_rig(\"x\", subject_root = \"copy\")",
            "subject_root must be an absolute path",
        ),
    ] {
        assert_error(
            &probe_rig("", &format!("    {call}\n    return Verdict.Pass")),
            why,
        );
    }
}
