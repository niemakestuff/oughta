use crate::common;
use crate::helpers::rig_behaviors::*;
use common::{lock, unlocked, write};

#[test]
fn rig_functions_defined_with_def() {
    assert_broken(
        "always",
        "def main() -> Rig:\n    return Rig().set_probe(\"probe\")\n",
        "is not a function defined with def",
    );
    // Not a def, as a cue and as a drill probe.
    let cases = "cases = [(1, Verdict.Pass), (2, Verdict.Fail)]";
    for (when, main) in [
        (
            "hourly",
            "Rig().set_cue(\"cue\").set_probe(probe)".to_string(),
        ),
        (
            "always",
            format!("Rig().set_probe(probe).set_drill_probe(\"case\", {cases})"),
        ),
    ] {
        assert_broken(
            when,
            &format!("{PASS_PROBE}\ndef main() -> Rig:\n    return {main}\n"),
            "is not a function defined with def",
        );
    }
    // *args or **kwargs, on a probe, a cue and a drill probe.
    for rest in ["*rest: str", "**rest: str"] {
        assert_broken(
            "always",
            &format!(
                "def probe(ctx: ProbeContext, {rest}) -> Verdict:\n    return Verdict.Pass\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n"
            ),
            "can't take *args or **kwargs",
        );
        assert_broken(
            "hourly",
            &format!(
                "def cue(ctx: CueContext, {rest}) -> bool:\n    return True\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_cue(cue).set_probe(probe)\n"
            ),
            "can't take *args or **kwargs",
        );
        assert_broken(
            "always",
            &format!(
                "def case(ctx: ProbeContext, param: int, {rest}) -> Verdict:\n    return Verdict.Pass\n\n{PASS_PROBE}\ndef main() -> Rig:\n    return Rig().set_probe(probe).set_drill_probe(case, {cases})\n"
            ),
            "can't take *args or **kwargs",
        );
    }
    // A function defined with def in a loaded file is fine.
    let dir = unlocked(
        "always",
        "load(\"lib/p.star\", \"probe\")\n\ndef main() -> Rig:\n    return Rig().set_probe(probe)\n",
    );
    write(dir.path(), ".oughta/rigs/x/lib/p.star", PASS_PROBE);
    assert_eq!(lock(dir.path(), &["x"]).0, 0);
    assert_eq!(verdict(dir.path(), &[]).0, "PASS");
}
