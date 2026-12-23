use crate::helpers::rig_behaviors::*;

#[test]
fn rig_ctx_typed_context() {
    for ty in ["str", "int"] {
        assert_broken(
            "always",
            &format!(
                "def probe(ctx: {ty}) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n"
            ),
            "must be typed ProbeContext or ProbeContext[T]",
        );
    }
    assert_broken(
        "hourly",
        &format!(
            "def cue(ctx: int) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
        ),
        "parameter `ctx` of the cue `cue` must be typed CueContext or CueContext[T], not int",
    );
    assert_broken(
        "always",
        &format!(
            "{PASS_PROBE}\ndef case(ctx: str, param: int) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n"
        ),
        "parameter `ctx` of the drill probe `case` must be typed ProbeContext or ProbeContext[T], not str",
    );
}
