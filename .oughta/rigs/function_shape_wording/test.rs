use crate::helpers::rig_checks::*;

#[test]
fn function_shape_wording() {
    assert_broken(
        "always",
        "def main() -> Rig:\n    return Rig().set_probe(\"abc\")\n",
        "the probe `\"abc\"` is not a function defined with def",
    );
    assert_broken(
        "hourly",
        &format!(
            "def due(ctx: CueContext, *rest: str) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_cue(due).set_probe(probe)\n"
        ),
        "the cue `due` can't take *args or **kwargs",
    );
    assert_broken(
        "always",
        &drill_rig(", param: int, **rest: str", "Verdict", "[]"),
        "the drill probe `case` can't take *args or **kwargs",
    );
}
