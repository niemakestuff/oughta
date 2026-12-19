use crate::helpers::rig_behaviors::*;

#[test]
fn rig_drill_probe_returns_verdict() {
    let rig = "def probe(ctx: Context) -> Verdict:\n    return Verdict.Pass\n\ndef case(ctx: Context, param: int) -> bool:\n    return param < 10\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (20, Verdict.Fail)])\n";
    assert_broken("always", rig, "must be declared `-> Verdict`");
}
