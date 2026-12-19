use crate::common;
use crate::helpers::rig::*;
use common::{read, setup};

#[test]
fn run_command_as_verdict_maps_results() {
    let body = "    a = ctx.run_command_as_verdict([\"git\", \"--version\"])\n    b = ctx.run_command_as_verdict([\"git\", \"no-such-subcommand\"])\n    c = ctx.run_command_as_verdict([\"no-such-command-oughta\"])\n    print(b.reason)\n    print(c.reason)\n    return Verdict.Fail(\"%s %s %s\" % (a.kind == Verdict.Pass, b.kind == Verdict.Fail, c.kind == Verdict.Unknown))";
    let dir = setup("always", &probe_rig("", body));
    let p = dir.path();
    assert_eq!(verdict(p, &[]), ("FAIL".into(), "True True True".into()));
    let printed = read(p, ".oughta/rigs/x/state/last.output");
    assert!(printed.contains("exit code 1"), "{printed}");
    assert!(printed.contains("no-such-subcommand"), "{printed}");
    assert!(printed.contains("no-such-command-oughta"), "{printed}");
}
