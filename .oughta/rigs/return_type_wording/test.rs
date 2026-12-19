use crate::helpers::rig_checks::*;

#[test]
fn return_type_wording() {
    assert_broken(
        "hourly",
        &format!(
            "def due(ctx: CueContext) -> str:\n    return \"yes\"\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_cue(due).set_probe(probe)\n"
        ),
        "the cue `due` must be declared `-> bool`, not `-> str`",
    );
    assert_broken(
        "always",
        "def probe(ctx: ProbeContext) -> bool:\n    return True\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
        "the probe `probe` must be declared `-> Verdict`, not `-> bool`",
    );
    assert_broken(
        "always",
        &drill_rig(
            ", param: int",
            "str",
            "[(1, Verdict.Pass), (2, Verdict.Fail)]",
        ),
        "the drill probe `case` must be declared `-> Verdict`, not `-> str`",
    );
}
