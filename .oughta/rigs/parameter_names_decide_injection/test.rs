use crate::common;
use crate::helpers::rig::*;
use common::setup;

#[test]
fn parameter_names_decide_what_is_passed() {
    assert_broken(
        "always",
        &probe_rig(", OUGHTA_N: int", "    return Verdict.Pass"),
        "parameter `OUGHTA_N` of `probe` is an environment variable, so it must be typed str",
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
            "def cue(ctx: CueContext, param: int) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().cue(cue).probe(probe)\n"
        ),
        "`param`",
    );
    // Order doesn't matter; optional ones have a default.
    let rig = "def probe(OUGHTA_A: str, ctx: ProbeContext, OUGHTA_B: str = \"b\") -> Verdict:\n    return Verdict.Fail(\"%s %s %s\" % (OUGHTA_A, OUGHTA_B, ctx.ought_name))\n\ndef main() -> Rig:\n    return Rig().probe(probe)\n";
    let dir = setup("always", rig);
    assert_eq!(
        verdict(dir.path(), &[("OUGHTA_A", "a")]),
        ("FAIL".into(), "a b x".into())
    );
    // A drill probe gets its case's input as param, wherever param is.
    let rig = "def probe(ctx: ProbeContext) -> Verdict:\n    return Verdict.Pass\n\ndef case(OUGHTA_A: str, param: int, ctx: ProbeContext) -> Verdict:\n    if OUGHTA_A == \"a\" and param == 1:\n        return Verdict.Pass\n    return Verdict.Fail(\"param %d\" % param)\n\ndef main() -> Rig:\n    return Rig().probe(probe).drill_probe(case, cases = [(1, Verdict.Pass), (2, Verdict.Fail)])\n";
    let dir = common::unlocked("always", rig);
    for command in ["lock", "drill"] {
        let out = common::oughta(dir.path())
            .arg(command)
            .env("OUGHTA_A", "a")
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{command}: {text}");
        assert!(command == "lock" || text.contains("DRILL PASS"), "{text}");
    }
}
