use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn parameter_names_decide_what_is_passed() {
    assert_broken(
        "always",
        &probe_rig(", OUGHTA_N: int", "    return Verdict.Pass"),
        "must be typed str",
    );
    assert_broken(
        "always",
        &probe_rig(", value: str", "    return Verdict.Pass"),
        "`value`",
    );
    assert_broken(
        "always",
        &probe_rig(", param: int", "    return Verdict.Pass"),
        "`param`",
    );
    assert_broken(
        "hourly",
        &format!(
            "def cue(ctx: CueContext, param: int) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n"
        ),
        "`param`",
    );
    // Order doesn't matter; optional ones have a default.
    let rig = "def probe(OUGHTA_A: str, ctx: ProbeContext, OUGHTA_B: str = \"b\") -> Verdict:\n    return Verdict.Fail(\"%s %s %s\" % (OUGHTA_A, OUGHTA_B, ctx.ought_name))\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n";
    let dir = setup("always", rig);
    assert_eq!(
        verdict(dir.path(), &[("OUGHTA_A", "a")]),
        ("FAIL".into(), "a b x".into())
    );
}
