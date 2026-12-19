use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn command_errors_are_values() {
    let body = "    a = ctx.run_command([\"git\", \"no-such-subcommand\"])\n    b = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(\"%s %s %s | %s %s %s\" % (a.is_ok, a.value.exit_code != 0, a.value.standard_error != \"\", b.is_ok, b.error.kind, \"no-such-command-oughta\" in b.error.message))";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(
        verdict(dir.path(), &[]),
        ("FAIL".into(), "True True True | False NotFound True".into())
    );
    // Reading the wrong side of a Result is a bug: ERROR.
    for body in [
        "    r = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(r.value.standard_output)",
        "    r = ctx.run_command([\"git\", \"--version\"])\n    return Verdict.Fail(r.error.message)",
    ] {
        let dir = setup("always", &probe_rig("", body));
        let (v, reason) = verdict(dir.path(), &[]);
        assert_eq!(v, "ERROR", "{body}");
        // It never suggests the very attribute that was read.
        let read = if body.contains(".value") {
            "value"
        } else {
            "error"
        };
        assert!(
            reason.contains(&format!("has no attribute `{read}`"))
                && !reason.contains(&format!("did you mean `{read}`")),
            "{reason}"
        );
    }
}
