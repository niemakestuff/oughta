use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_values_print_readably() {
    let body = "    ok = ctx.run_command([\"git\", \"--version\"])\n    missing = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(\" | \".join([str(Verdict.Fail(\"why\")), str(Verdict.Pass), str(Verdict.Unknown), str(ok), str(missing), str(ctx), str(Rig()), str(ctx.current_time)]))";
    let dir = setup("always", &probe_rig("", body));
    assert_eq!(
        verdict(dir.path(), &[]).1,
        "Verdict.Fail(\"why\") | Verdict.Pass | Verdict.Unknown | Ok(…) | Err(NotFound: command `no-such-command-oughta` not found on PATH) | Context(x) | Rig(…) | Time(…)"
    );
}
