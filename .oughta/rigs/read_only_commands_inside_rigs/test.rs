use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn read_only_commands_work_inside_rigs() {
    let body = "    a = ctx.run_command_as_verdict([OUGHTA_BIN, \"status\", \"--format\", \"json\"])\n    b = ctx.run_command_as_verdict([OUGHTA_BIN, \"history\", \"--format\", \"json\"])\n    c = ctx.run_command([OUGHTA_BIN, \"run\"])\n    return Verdict.Fail(\"%s %s %s\" % (a.kind == Verdict.Pass, b.kind == Verdict.Pass, c.value.exit_code))";
    let dir = setup("always", &probe_rig(", OUGHTA_BIN: str", body));
    let bin = common::bin();
    let (_, reason) = verdict(dir.path(), &[("OUGHTA_BIN", bin.to_str().unwrap())]);
    assert_eq!(reason, "True True 2");
}
