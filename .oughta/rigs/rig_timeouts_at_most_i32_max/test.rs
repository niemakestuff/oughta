use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_timeouts_at_most_i32_max() {
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 2147483647)\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
    // A larger one, even beyond 64 bits, says so in plain words.
    let limit = "timeout_in_ms must be a positive integer, at most 2147483647";
    for ms in ["2147483648", "100000000000000000000000"] {
        assert_broken(
            "always",
            &format!(
                "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = {ms})\n"
            ),
            &format!("main(): .oughta/rigs/x/rig.star:5: {limit}"),
        );
    }
    let body = |ms: &str| {
        format!(
            "    r = ctx.run_command([\"git\", \"--version\"], timeout_in_ms = {ms})\n    return Verdict.Fail(\"ran %s\" % r.is_ok)"
        )
    };
    let dir = setup("always", &probe_rig("", &body("2147483647")));
    assert_eq!(verdict(dir.path(), &[]), ("FAIL".into(), "ran True".into()));
    for ms in ["2147483648", "100000000000000000000000"] {
        assert_error(
            &probe_rig("", &body(ms)),
            "ctx.run_command: timeout_in_ms must be a positive integer, at most 2147483647",
        );
    }
}
