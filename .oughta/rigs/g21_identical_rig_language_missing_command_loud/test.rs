use crate::helpers::run::*;

#[test]
fn g21_missing_command_fails_loudly() {
    let body = "    r = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Unknown(r.error.kind + \": \" + r.error.message)";
    let dir = setup("always", &probe_rig("", body, 3000));
    let (_, v, r) = verdict_of(dir.path());
    assert_eq!(v, "UNKNOWN");
    assert!(
        r.starts_with("NotFound: ") && r.contains("no-such-command-oughta"),
        "{r}"
    );
    // A command that ran is Ok whatever its exit code; only one that couldn't run is Err.
    let body = "    a = ctx.run_command([\"git\", \"--version\"])\n    b = ctx.run_command([\"git\", \"no-such-subcommand\"])\n    c = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(\"%s %s %s\" % (a.value.exit_code == 0, b.value.exit_code != 0, c.is_ok))";
    let dir = setup("always", &probe_rig("", body, 10000));
    let (_, _, r) = verdict_of(dir.path());
    assert_eq!(r, "True True False");
}
