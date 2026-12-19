use crate::common;
use crate::helpers::rig_checks::*;
use common::setup;

#[test]
fn more_values_print_readably() {
    let body = "    ok = ctx.run_command([\"git\", \"--version\"])\n    missing = ctx.run_command([\"no-such-command-oughta\"])\n    return Verdict.Fail(\" | \".join([str(ctx.previous_reading), str(ok.value), str(missing.error), str(ctx.run_command), str(Verdict), str(Rig), str(Context), str(CueContext), str(ProbeContext[int])]))";
    let dir = setup("always", &probe_rig("", body));
    let p = dir.path();
    verdict(p, &[]);
    assert_eq!(
        verdict(p, &[]).1,
        "PreviousReading(…) | CommandOutput(…) | CommandError(…) | ctx.run_command | Verdict | Rig | Context | CueContext | ProbeContext[int]"
    );
}
