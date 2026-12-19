use crate::helpers::rig_behaviors::*;

#[test]
fn rig_drill_probe_returns_verdict() {
    let rig = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: ProbeContext, param: int) -> bool:\n    return param < 10\n\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, cases = [(1, Verdict.Pass), (20, Verdict.Fail)])\n";
    assert_broken("always", rig, "must be declared `-> Verdict`");
}
