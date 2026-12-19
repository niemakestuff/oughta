use crate::common;
use crate::helpers::rig_behaviors::*;
use common::setup;

#[test]
fn rig_builder_call_shapes() {
    let case = "def case(ctx: ProbeContext, param: int) -> Verdict:\n    return Verdict.Pass\n";
    let cue = "def cue(ctx: CueContext) -> bool:\n    return True\n";
    for (when, main) in [
        ("always", "Rig(1).set_probe(probe)"),
        ("always", "Rig(x = 1).set_probe(probe)"),
        ("always", "Rig().set_probe(probe, 5000)"),
        ("always", "Rig().set_probe(function = probe)"),
        ("hourly", "Rig().set_cue(function = cue).set_probe(probe)"),
        ("hourly", "Rig().set_cue(cue, 1).set_probe(probe)"),
        (
            "always",
            "Rig().set_probe(probe).set_drill_probe(case, [(1, Verdict.Pass), (2, Verdict.Fail)])",
        ),
        (
            "always",
            "Rig().set_probe(probe).set_drill_probe(function = case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])",
        ),
    ] {
        assert_broken(
            when,
            &format!("{PASS_PROBE}\n{case}\n{cue}\ndef main() -> Rig:\n    return {main}\n"),
            "BROKEN",
        );
    }
    let dir = setup(
        "always",
        &format!(
            "{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe, timeout_in_ms = 2000)\n"
        ),
    );
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}
